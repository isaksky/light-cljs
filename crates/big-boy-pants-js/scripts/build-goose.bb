#!/usr/bin/env bb
;; Install BBP's compiler and standard library under the checkout's target/.
;; Cargo never downloads an engine or changes the user's Goose installation.
(ns build-goose
  (:require [babashka.fs :as fs]
            [babashka.process :as p]
            [clojure.string :as str]))

(def revision "5c0acb398f50f6c10e6665bc02cfdd543540c493")
(def repository (or (System/getenv "GOOSE_REPOSITORY") "https://github.com/aardappel/goose.git"))
(def root (-> (fs/canonicalize *file*) fs/parent fs/parent fs/parent fs/parent))
(def prefix (fs/path root "target" "bbp-tools"))
(def source (fs/path prefix (str "goose-" revision)))
(def build (fs/path prefix (str "build-" revision)))

(when (seq *command-line-args*)
  (throw (ex-info "Run bb crates/big-boy-pants-js/scripts/build-goose.bb without arguments" {})))

(fs/create-dirs prefix)
(when-not (fs/exists? source)
  (fs/with-temp-dir [tmp {:dir (str prefix)}]
    (let [checkout (fs/path tmp "source")]
      (p/shell "git" "init" "--quiet" (str checkout))
      (p/shell "git" "-C" (str checkout) "fetch" "--depth=1" "--no-tags" repository revision)
      (p/shell "git" "-C" (str checkout) "checkout" "--quiet" "--detach" revision)
      (fs/move checkout source))))

(let [head (p/shell {:out :string} "git" "-C" (str source) "rev-parse" "HEAD")]
  (when-not (= revision (str/trim (:out head)))
    (throw (ex-info "Unexpected Goose revision" {:source (str source) :expected revision}))))
(p/shell "cmake" "-S" (str source) "-B" (str build) "-DCMAKE_BUILD_TYPE=Release")
(p/shell "cmake" "--build" (str build) "--config" "Release" "--parallel"
         (or (System/getenv "CMAKE_BUILD_PARALLEL_LEVEL") "3"))
(p/shell "cmake" "--install" (str build) "--config" "Release" "--prefix" (str prefix))
(let [bin (fs/path prefix "bin")]
  (p/shell (str (fs/path bin (if (fs/windows?) "goose.exe" "goose"))) "version")
  (println "Goose binaries are in" (str bin)))
