#!/usr/bin/env bb
;; Exercise the same native Goose executable used by a BBP-only compiler.
(require '[babashka.fs :as fs] '[babashka.process :as p])
(def root (fs/parent (fs/parent (fs/canonicalize *file*))))
(def repository (fs/canonicalize (fs/path root "../..")))
(def goose (or (System/getenv "GOOSE") "goose"))
(defn run [env & command]
  (apply p/shell {:dir (str repository) :extra-env env} command))
(defn source [stem] (str (fs/path root "src" (str stem ".goose"))))
(assert (every? #{"--debug" "--goose-build"} *command-line-args*) "Usage: bb compiler.bb [--debug]")
(let [tmp (fs/create-temp-dir {:prefix "bbp-compiler-"})
      exe (str (fs/path tmp "compiler-session"))
      debug (when (some #{"--debug"} *command-line-args*) ["--debug"])]
  (try
    (run {} goose "version")
    (doseq [stem ["compiler_session" "readiness" "readiness_tests"]]
      (run {} goose "format" "--check" (source stem)))
    (doseq [stem ["readiness_tests" "compiler_session"]]
      (run {} goose "check" "--offline" "--stacks" (source stem))
      (apply run {} goose "build" "--offline" (source stem) "-o" exe debug)
      (when (= stem "readiness_tests") (run {} exe)))
    (run {"GOOSE_COMPILER_RUNNER" exe "LIGHT_CLJS_BBP_BINARY" exe "BBP_RESET_CHECK" "1"}
         "cargo" "test" "--locked" "--no-default-features" "--features" "bbp-macros"
         "--lib" "goose" "--" "--include-ignored" "--nocapture" "--test-threads=1")
    (finally (fs/delete-tree tmp))))
