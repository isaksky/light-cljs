#!/usr/bin/env bb
;; Run with bb site/check.bb target/light-cljs after blood build light_cljs.cli.main -o target/light-cljs.
(ns check
  (:require [babashka.classpath :as cp]
            [babashka.fs :as fs]
            [babashka.process :as p]
            [clojure.string :as str]))

(def site (fs/parent (fs/absolutize *file*)))
(cp/add-classpath (str site))
(require '[docs :as docs])

(def compiler (if-let [path (first *command-line-args*)]
                (str (fs/absolutize path))
                "light-cljs"))

(defn snippets [slug]
  (let [page (docs/read-page site [slug nil])]
    (filter #(= :pre (:tag %)) (tree-seq :tag docs/children (:body page)))))

(defn write-examples [root app slug]
  (doseq [snippet (snippets slug)
          :let [file (get-in snippet [:attrs :data-file])]
          :when file]
    (let [dest (fs/normalize (fs/path app file))]
      (when-not (fs/starts-with? dest root)
        (throw (ex-info "Example path is outside the test directory" {:file file})))
      (fs/create-dirs (fs/parent dest))
      (spit (str dest) (docs/text snippet)))))

(defn check [dir expected & args]
  (let [{:keys [exit out err]} (apply p/sh {:dir (str dir)} args)]
    (when-not (and (zero? exit) (some #{expected} (str/split-lines out)))
      (throw (ex-info "Unexpected example result"
                      {:command args :expected expected :exit exit :out out :err err})))))

(defn check-examples [root]
  (let [app (fs/create-dirs (fs/path root "hello"))
        example (first (filter #(get-in % [:attrs :data-example]) (snippets "index")))]
    (check app (pr-str (get-in example [:attrs :data-example])) compiler "-e" (docs/text example))
    (p/shell {:dir (str app)} compiler "init")
    (doseq [slug ["testing" "dependencies" "porting" "differences"]]
      (write-examples root app slug))
    (check app "Hello, world!" compiler "-m" "hello.core/init")
    (check app "0 failures, 0 errors." compiler "test" "--source-paths" "src" "--source-paths" "test")
    (check app "\"Welcome, Ada!\"" compiler "--deps" "-e" "(require '[words.core :as w]) (w/welcome \"Ada\")")
    (check app "\"09\"" compiler "--source-paths" "src" "-e" "(require '[demo.clock :as c]) (c/pad 9)")
    (check app "[ready]" compiler "--source-paths" "src" "src/demo/main.lcljs")
    (check app "ran" compiler "--source-paths" "src" "src/demo/core.cljs")
    (doseq [snippet (snippets "differences")
            :let [result (get-in snippet [:attrs :data-result])]
            :when result]
      (check app result compiler "-e" (docs/text snippet)))
    (let [source (str (fs/path app "src/hello/core.cljs"))]
      (spit source (str/replace (slurp source) "\"world\"" "\"Ada\"")))
    (p/shell {:dir (str app)} compiler "release" "app")
    (check app "Hello, Ada!" "node" "out/release/hello.core.js")
    (write-examples root app "development")
    (write-examples root app "configuration")
    (check app "0 failures, 0 errors." compiler "compile" "test")
    (p/shell {:dir (str app)} compiler "compile" "app")
    (check app "Hello, Ada! 1" "node" "out/dev/index.js")))

(let [root (fs/create-temp-dir {:prefix "light-cljs-docs-"})]
  (try (check-examples root)
       (finally (fs/delete-tree root))))
(println "Documentation examples passed.")
