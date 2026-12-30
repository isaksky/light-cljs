#!/usr/bin/env bb
;; Unit tests for ci/plan.bb.
(ns ci.plan-test
  (:require [babashka.fs :as fs]
            [clojure.test :refer [deftest is run-tests]]))

(load-file (str (fs/path (fs/parent *file*) "plan.bb")))
(require '[ci.plan :as plan])

(deftest master-push-runs-everything
  (let [p (plan/compute-plan {:event "push"
                              :ref "refs/heads/master"
                              :labels []
                              :files ["README.md"]})]
    (is (true? (:full p)))
    (is (true? (:blood p)))
    (is (true? (:wasm p)))
    (is (true? (:node_runtime p)))
    (is (true? (:site p)))))

(deftest full-ci-label-forces-full-suite
  (let [p (plan/compute-plan {:event "pull_request"
                              :ref "refs/pull/12/merge"
                              :labels ["docs" "full-ci"]
                              :files ["site/pages/index.html"]})]
    (is (true? (:full p)))
    (is (true? (:blood p)))
    (is (true? (:wasm p)))
    (is (true? (:node_runtime p)))
    (is (true? (:site p)))))

(deftest docs-only-pr-skips-blood-and-wasm
  (let [p (plan/compute-plan {:event "pull_request"
                              :ref "refs/pull/13/merge"
                              :labels []
                              :files ["docs/cli.md" "site/pages/cli.html" "README.md"]})]
    (is (false? (:full p)))
    (is (false? (:blood p)))
    (is (false? (:wasm p)))
    (is (false? (:node_runtime p)))
    (is (true? (:site p)))))

(deftest wasm-only-pr-runs-wasm-only
  (let [p (plan/compute-plan {:event "pull_request"
                              :ref "refs/pull/14/merge"
                              :labels []
                              :files ["scripter/light-cljs-scripter.js" "playground/wasm/src/lib.blood"]})]
    (is (false? (:full p)))
    (is (false? (:blood p)))
    (is (true? (:wasm p)))
    (is (false? (:node_runtime p)))
    (is (false? (:site p)))))

(deftest c-host-pr-runs-blood-and-skips-wasm
  (let [p (plan/compute-plan {:event "pull_request"
                              :ref "refs/pull/15/merge"
                              :labels []
                              :files ["c/host_linux.c" "c/host_windows.c"]})]
    (is (false? (:full p)))
    (is (true? (:blood p)))
    (is (false? (:wasm p)))
    (is (true? (:node_runtime p)))
    (is (false? (:site p)))))

(deftest cli-and-shared-library-changes
  (doseq [[file wasm?] [["cli/src/cli.blood" false]
                        ["katamari/syntax/src/parser.blood" true]
                        ["katamari/prims/src/integer.blood" true]]]
    (let [p (plan/compute-plan {:event "pull_request" :files [file]})]
      (is (:blood p) file)
      (is (= wasm? (:wasm p)) file))))

(deftest compiler-src-pr-runs-blood-and-wasm
  (let [p (plan/compute-plan {:event "pull_request"
                              :ref "refs/pull/16/merge"
                              :labels []
                              :files ["src/emitter.blood"]})]
    (is (false? (:full p)))
    (is (true? (:blood p)))
    (is (true? (:wasm p)))
    (is (true? (:node_runtime p)))
    (is (false? (:site p)))))

(deftest runtime-js-pr-runs-blood-wasm-and-node
  (let [p (plan/compute-plan {:event "pull_request"
                              :ref "refs/pull/17/merge"
                              :labels []
                              :files ["runtime/js_runtime.js"]})]
    (is (false? (:full p)))
    (is (true? (:blood p)))
    (is (true? (:wasm p)))
    (is (true? (:node_runtime p)))
    (is (false? (:site p)))))

(deftest package-blood-triggers-full
  (let [p (plan/compute-plan {:event "pull_request"
                              :ref "refs/pull/18/merge"
                              :labels []
                              :files ["package.blood"]})]
    (is (true? (:full p)))
    (is (true? (:blood p)))
    (is (true? (:wasm p)))
    (is (true? (:node_runtime p)))
    (is (true? (:site p)))))

(deftest benchmarks-only-pr-skips-everything-safely
  (let [p (plan/compute-plan {:event "pull_request"
                              :ref "refs/pull/19/merge"
                              :labels []
                              :files ["benchmarks/README.md"]})]
    (is (false? (:full p)))
    (is (false? (:blood p)))
    (is (false? (:wasm p)))
    (is (false? (:node_runtime p)))
    (is (false? (:site p)))))

(let [{:keys [fail error]} (run-tests 'ci.plan-test)]
  (when (pos? (+ fail error))
    (System/exit 1)))
