#!/usr/bin/env bb
;; Exercise the helper packaged with the BBP-only compiler.
(require '[babashka.fs :as fs] '[babashka.process :as p]
         '[cheshire.core :as json] '[clojure.string :as str])
(def root (fs/parent (fs/parent (fs/canonicalize *file*))))
(def repository (fs/canonicalize (fs/path root "../..")))
(def goose (or (System/getenv "GOOSE") "goose"))
(defn goose-source [stem] (str (fs/path root "src" (str stem ".goose"))))
(defn run [& command] (apply p/shell {:dir (str repository)} command))

;; Use Cargo's own OUT_DIR, including on a cache hit. A target directory
;; can contain several old runners built with different features.
(defn packaged-runner [messages]
  (or (some (fn [line]
              (let [{:keys [reason cfgs out_dir]} (json/parse-string line true)]
                (when (and (= "build-script-executed" reason) (some #{"light_bbp"} cfgs))
                  (str (fs/path out_dir "bbp-runner")))))
            (str/split-lines messages))
      (throw (ex-info "Cargo did not build the default BBP engine" {}))))

;; --goose-build is retained for callers from before BBP became the default.
(assert (every? #{"--debug" "--goose-build"} *command-line-args*) "Usage: bb compiler.bb [--debug]")
(let [tmp (fs/create-temp-dir {:prefix "bbp-compiler-"})
      readiness (str (fs/path tmp "readiness-tests"))
      debug (some #{"--debug"} *command-line-args*)]
  (try
    (run goose "version")
    (doseq [stem ["compiler_session" "readiness" "readiness_tests"]]
      (run goose "format" "--check" (goose-source stem)))
    (doseq [stem ["readiness_tests" "compiler_session"]]
      (run goose "check" "--offline" "--stacks" (goose-source stem)))
    (apply run goose "build" "--offline" (goose-source "readiness_tests") "-o" readiness (when debug [debug]))
    (run readiness)
    ;; A prebuilt override disables native linking and service freezing in
    ;; build.rs. Only the explicit Goose debug run needs that override.
    (let [env (cond-> (dissoc (into {} (System/getenv)) "LIGHT_CLJS_BBP_BINARY")
                debug (assoc "LIGHT_CLJS_BBP_BINARY" (str (fs/path tmp "compiler-session"))))
          opts {:dir (str repository) :env env}
          test ["cargo" "test" "--locked" "--lib"]]
      (when debug
        (run goose "build" "--offline" (goose-source "compiler_session") debug "-o" (env "LIGHT_CLJS_BBP_BINARY")))
      (let [result (apply p/shell (assoc opts :out :string)
                          (into test ["--no-run" "--message-format=json-render-diagnostics"]))
            runner (packaged-runner (:out result))]
        (assert (fs/executable? runner) (str "Missing packaged BBP runner: " runner))
        (apply p/shell (update opts :env assoc "GOOSE_COMPILER_RUNNER" runner "BBP_RESET_CHECK" "1")
               (into test ["goose" "--" "--include-ignored" "--nocapture" "--test-threads=1"]))))
    (finally (fs/delete-tree tmp))))
