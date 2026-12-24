#!/usr/bin/env bb
;; Selective CI job planner for GitHub Actions (and local dry-runs).
;;
;; Decides which CI jobs to run based on event type, target ref, PR labels, and
;; changed file paths:
;;   - push to master, workflow_dispatch, schedule, or PR labeled `full-ci`
;;     -> run the full suite (all platforms + V8 oracle + wasm + site).
;;   - PR touching build/CI infrastructure (Cargo.toml, Cargo.lock, build.rs,
;;     .config/nextest.toml, ci/, .github/workflows/ci.yml) -> full suite.
;;   - Docs/site-only PRs -> site build & link check only (skip Rust & wasm).
;;   - Wasm-only PRs (playground/, scripter/) -> wasm builds & checks only.
;;   - Rust/BBP/runtime PRs -> lint + 4-platform BBP matrix + relevant subsets
;;     (skips slow V8 download unless V8 code changed or `full-ci` is set).
;;
;; Usage:
;;   bb ci/plan.bb --event pull_request --base SHA --head SHA \
;;                 --labels "bug,full-ci" --github-output "$GITHUB_OUTPUT"
(ns ci.plan
  (:require [babashka.process :as p]
            [clojure.string :as str]))

(defn- normalize-path [path]
  (-> path str/trim (str/replace "\\" "/") (str/replace #"^\./" "")))

(defn- any-match? [files pred]
  (boolean (some pred files)))

(defn- prefix? [p]
  #(str/starts-with? % p))

(defn- exact? [s]
  #(= % s))

(def full-trigger-files
  #{"Cargo.toml"
    "Cargo.lock"
    "build.rs"
    ".config/nextest.toml"
    ".github/workflows/ci.yml"
    "ci/plan.bb"
    "ci/plan-test.bb"})

(defn- rust-path? [f]
  (or (full-trigger-files f)
      (str/starts-with? f "src/")
      (str/starts-with? f "crates/")
      (str/starts-with? f "tests/")
      (str/starts-with? f "benches/")
      (str/starts-with? f "examples/")
      (str/starts-with? f "vendor/")))

(defn- v8-path? [f]
  (or (str/starts-with? f "src/v8")
      (str/starts-with? f "vendor/v8-headers/")
      (= f "Cargo.toml")
      (= f "Cargo.lock")
      (= f "build.rs")))

(defn- wasm-path? [f]
  (or (str/starts-with? f "playground/")
      (str/starts-with? f "scripter/")
      (str/starts-with? f "src/")
      (= f "Cargo.toml")
      (= f "Cargo.lock")
      (= f "build.rs")))

(defn- node-runtime-path? [f]
  (or (= f "src/js_runtime.js")
      (str/starts-with? f "src/compiler_")
      (= f "src/emitter.rs")
      (= f "src/terse.rs")
      (= f "src/runtime_manifest.rs")
      (str/starts-with? f "tests/support/")))

(defn- site-path? [f]
  (or (str/starts-with? f "site/")
      (str/starts-with? f "docs/")
      (= f "README.md")
      (= f "benchmarks/three-way-comparison.md")))

(defn compute-plan
  [{:keys [event ref labels files]}]
  (let [files (->> files (map normalize-path) (remove str/blank?) vec)
        label-set (->> labels (map #(str/lower-case (str/trim %))) (remove str/blank?) set)
        full-reason
        (cond
          (and (= event "push") (= ref "refs/heads/master")) "push to master"
          (= event "workflow_dispatch") "manual workflow_dispatch"
          (= event "schedule") "scheduled run"
          (contains? label-set "full-ci") "PR has full-ci label"
          (empty? files) "no changed files detected (safe fallback to full)"
          (any-match? files full-trigger-files) "build/CI infrastructure changed"
          :else nil)
        full? (boolean full-reason)
        rust? (or full? (any-match? files rust-path?))
        v8? (or full? (any-match? files v8-path?))
        wasm? (or full? (any-match? files wasm-path?))
        node-runtime? (or full? rust? (any-match? files node-runtime-path?))
        site? (or full? (any-match? files site-path?))
        reason (or full-reason
                   (let [selected (cond-> []
                                    rust? (conj "rust/bbp")
                                    v8? (conj "v8")
                                    wasm? (conj "wasm")
                                    site? (conj "site"))]
                     (if (seq selected)
                       (str "selective PR plan (" (str/join ", " selected) ")")
                       "no CI-affecting files changed")))]
    {:full full?
     :rust rust?
     :bbp rust?
     :v8 v8?
     :wasm wasm?
     :node_runtime node-runtime?
     :site site?
     :reason reason}))

(defn changed-files [base head]
  (let [{:keys [exit out err]} (p/sh "git" "diff" "--name-only" (str base "..." head))]
    (if (zero? exit)
      (->> (str/split-lines out) (remove str/blank?) vec)
      (do
        (binding [*out* *err*]
          (println "warning: git diff failed, falling back to full plan:" (str/trim err)))
        []))))

(defn parse-args [args]
  (loop [[a & more] args opts {:event (or (System/getenv "GITHUB_EVENT_NAME") "pull_request")
                               :ref (or (System/getenv "GITHUB_REF") "")
                               :labels []}]
    (if (nil? a)
      opts
      (let [v (first more)]
        (case a
          "--event" (recur (rest more) (assoc opts :event v))
          "--ref" (recur (rest more) (assoc opts :ref v))
          "--base" (recur (rest more) (assoc opts :base v))
          "--head" (recur (rest more) (assoc opts :head v))
          "--labels" (recur (rest more) (assoc opts :labels (if (str/blank? v) [] (str/split v #","))))
          "--files" (recur (rest more) (assoc opts :files (if (str/blank? v) [] (str/split v #","))))
          "--github-output" (recur (rest more) (assoc opts :github-output v))
          (throw (ex-info (str "Unknown argument: " a) {:arg a})))))))

(defn format-outputs [plan]
  (str/join
   "\n"
   (for [k [:full :rust :bbp :v8 :wasm :node_runtime :site :reason]]
     (str (name k) "=" (get plan k)))))

(defn -main [& args]
  (let [{:keys [base head files github-output] :as opts} (parse-args args)
        file-list (cond
                    (some? files) files
                    (and (not (str/blank? base)) (not (str/blank? head))) (changed-files base head)
                    :else [])
        plan (compute-plan (assoc opts :files file-list))
        rendered (format-outputs plan)]
    (println rendered)
    (when (and github-output (not (str/blank? github-output)))
      (spit github-output (str rendered "\n") :append true))))

(when (= (str (java.io.File. *file*))
         (some-> (System/getProperty "babashka.file") java.io.File. str))
  (apply -main *command-line-args*))
