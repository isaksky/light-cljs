#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "light-cljs")))

(defn run-cmd [cmd opts]
  (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd))

(defn run-checked [cmd opts]
  (let [res (run-cmd cmd opts)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(println "Building Rust light-cljs release binary...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood blood_cljs binary...")
(run-checked ["blood" "build" "--opt" "3" "--lto" "thin" "-o" "target/blood_cljs"] {:dir blood-dir})

(defn write-file! [path content]
  (fs/create-dirs (fs/parent path))
  (spit (str path) content))

(defn eval-js-node [js-file]
  (let [res (run-checked ["node" "-e" (str "console.log(JSON.stringify(require(" (pr-str (str js-file)) ")));")] {})]
    (str/trim (:out res))))

(def tmp (fs/create-temp-dir {:prefix "blood-stage8-build-svc-"}))

(try
  (let [src-dir (fs/path tmp "src")
        r-cache (fs/path tmp "rust-cache")
        b-cache (fs/path tmp "blood-cache")
        r-out   (fs/path tmp "rust-out.js")
        b-out   (fs/path tmp "blood-out.js")]
    (write-file! (fs/path src-dir "data" "greeting.txt") "hello-v1")
    (write-file! (fs/path src-dir "app" "local.txt") "sibling-v1")
    (write-file! (fs/path src-dir "app" "defs.cljs")
                 "(ns app.defs)\n(defn my-fn [x] (+ x 1))\n(def my-val 42)\n(defprotocol Greeter (greet [this]))\n")
    (write-file! (fs/path src-dir "app" "macros.cljs")
                 (str "(ns app.macros (:require [light.build :as build]))\n"
                      "(defmacro embed-root [] (build/resource \"data/greeting.txt\"))\n"
                      "(defmacro embed-rel [] (build/resource \"./local.txt\"))\n"
                      "(defmacro embed-opt [] (or (build/resource? \"data/opt.txt\") \"absent\"))\n"
                      "(defmacro embed-cfg [] (or (build/config :app/flavor) \"default\"))\n"
                      "(defmacro classify-sym [s] (name (build/classify &env s)))\n"
                      "(defmacro track-deps []\n"
                      "  (build/depend! {:resource \"data/greeting.txt\"})\n"
                      "  (build/depend! {:namespace 'app.defs})\n"
                      "  \"tracked\")\n"))
    (write-file! (fs/path src-dir "app" "main.cljs")
                 (str "(ns app.main (:require [app.defs :as defs] [app.macros :as m]))\n"
                      "(def r-root (m/embed-root))\n"
                      "(def r-rel (m/embed-rel))\n"
                      "(def r-opt (m/embed-opt))\n"
                      "(def r-cfg (m/embed-cfg))\n"
                      "(def r-fn (m/classify-sym defs/my-fn))\n"
                      "(def r-val (m/classify-sym defs/my-val))\n"
                      "(def r-mac (m/classify-sym m/embed-root))\n"
                      "(def r-proto (m/classify-sym defs/Greeter))\n"
                      "(def r-tracked (m/track-deps))\n"
                      "(js/console.log (js/JSON.stringify #js [r-root r-rel r-opt r-cfg r-fn r-val r-mac r-proto r-tracked]))\n"))

    (defn compile-both [label jobs flavor]
      (let [common-args (cond-> ["compile" "--entry" "app.main"
                                 "--source-paths" (str src-dir)
                                 "--no-deps"
                                 "--jobs" (str jobs)]
                          flavor (into ["--config" (str "app/flavor=" (pr-str flavor))]))
            r-res (run-checked (into [rust-bin] (concat common-args ["--cache-dir" (str r-cache)])) {:dir repo-root})
            b-res (run-checked (into [blood-bin] (concat common-args ["--cache-dir" (str b-cache)])) {:dir blood-dir})
            _     (spit (str r-out) (:out r-res))
            _     (spit (str b-out) (:out b-res))
            r-run (str/trim (:out (run-checked ["node" (str r-out)] {})))
            b-run (str/trim (:out (run-checked ["node" (str b-out)] {})))]
        (when (not= r-run b-run)
          (binding [*out* *err*]
            (println "DIFF on" label)
            (println "  rust :" r-run)
            (println "  blood:" b-run))
          (System/exit 1))
        (println (format "PASS %-28s jobs=%d out=%s (0 diffs)" label jobs b-run))
        {:rust r-run :blood b-run}))

    ;; 1. Cold compile
    (compile-both "cold-j1" 1 "prod")
    ;; 2. Warm compile
    (compile-both "warm-j1" 1 "prod")
    ;; 3. Edit root resource -> cache invalidates
    (write-file! (fs/path src-dir "data" "greeting.txt") "hello-v2")
    (let [{:keys [blood]} (compile-both "edit-root-resource-j1" 1 "prod")]
      (assert (str/includes? blood "hello-v2")))
    ;; 4. Edit relative resource -> cache invalidates (jobs=4)
    (write-file! (fs/path src-dir "app" "local.txt") "sibling-v2")
    (let [{:keys [blood]} (compile-both "edit-rel-resource-j4" 4 "prod")]
      (assert (str/includes? blood "sibling-v2")))
    ;; 5. Create previously-absent optional resource -> cache invalidates (jobs=4)
    (write-file! (fs/path src-dir "data" "opt.txt") "opt-v1")
    (let [{:keys [blood]} (compile-both "create-opt-resource-j4" 4 "prod")]
      (assert (str/includes? blood "opt-v1")))
    ;; 6. Delete optional resource -> cache invalidates back to absent
    (fs/delete (fs/path src-dir "data" "opt.txt"))
    (let [{:keys [blood]} (compile-both "delete-opt-resource-j4" 4 "prod")]
      (assert (str/includes? blood "absent")))
    ;; 7. Change config entry -> cache invalidates
    (let [{:keys [blood]} (compile-both "config-change-j4" 4 "staging")]
      (assert (str/includes? blood "staging")))

    ;; 8. Error parity: initializer relative path
    (let [err-src (fs/path tmp "err-src")]
      (write-file! (fs/path err-src "app" "local.txt") "hi")
      (write-file! (fs/path err-src "app" "m.cljs")
                   "(ns app.m (:require [light.build :as build]))\n(def bad (build/resource \"./local.txt\"))\n(defmacro use-bad [] bad)\n")
      (write-file! (fs/path err-src "app" "main.cljs")
                   "(ns app.main (:require [app.m :as m]))\n(m/use-bad)\n")
      (let [r-res (run-cmd [rust-bin "compile" "--entry" "app.main" "--source-paths" (str err-src) "--no-deps" "--no-cache"] {:dir repo-root})
            b-res (run-cmd [blood-bin "compile" "--entry" "app.main" "--source-paths" (str err-src) "--no-deps" "--no-cache"] {:dir blood-dir})]
        (assert (not (zero? (:exit r-res))) "Rust should fail on initializer relative path")
        (assert (not (zero? (:exit b-res))) "Blood should fail on initializer relative path")
        (assert (str/includes? (:err r-res) "has no expansion site"))
        (assert (str/includes? (:err b-res) "has no expansion site"))
        (println "PASS init-relative-path-error   both exit non-zero with exact expansion-site diagnostic"))))

  (println "\nALL STAGE 8 BUILD-SERVICES DIFFERENTIAL ORACLE CHECKS PASSED (0 diffs)!")
  (finally
    (fs/delete-tree tmp)))
