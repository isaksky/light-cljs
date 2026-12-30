#!/usr/bin/env bb
;; Prepare Logseq (logseq/logseq) for fair light-cljs vs shadow-cljs comparison.
;; Usage: bb benchmarks/oss-apps/logseq/stage.bb CACHE DEST [--fetch]
;; Offline by default. --fetch downloads missing pinned archives into CACHE
;; (verifying SHA-256) and warms shadow-cljs deps outside any timed build.
;; Refuses to overwrite an existing DEST.
(ns benchmarks.oss-apps.logseq.stage
  (:require [babashka.fs :as fs]
            [babashka.process :as p]
            [clojure.edn :as edn]
            [clojure.string :as str])
  (:import [java.nio.file CopyOption Files]
           [java.security MessageDigest]))

(def here (fs/parent (fs/real-path *file*)))
(def repo-root (fs/real-path (fs/path here ".." ".." "..")))
(def legacy-stage (fs/path here "port" "stage.bb"))
(def bench-src (fs/path here "bench" "logseq_bench" "core.cljs"))

(def upstream-repo "logseq/logseq")
(def upstream-commit "fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988")
(def upstream-sha256 "b4fde2082ebac6645373bf5a786bcd4d9538f60ebcaf809419fc9f1891fb97c0")

(def cljs-jar-name "clojurescript-1.12.134.jar")
(def cljs-jar-sha256 "d019b73177e4805748f4ee995c4cfcd14ebf28bff685a84059813fbe4e8c878f")
(def cljs-jar-url
  "https://repo.maven.apache.org/maven2/org/clojure/clojurescript/1.12.134/clojurescript-1.12.134.jar")

(def shadow-cljs-version "3.5.15")
(def shadow-jvm-opts ["-Xmx4g"])
(def light-macro-memory-limit 536870912)

(def build-time "2026-12-22T13:00:15Z")
(def revision upstream-commit)

(def shared-closure-defines
  {'logseq.common.version/BUILD_TIME build-time
   'logseq.common.version/REVISION revision
   'lambdaisland.glogi.console/colorize "false"
   'lambdaisland.glogi.console/timestamp "true"
   'frontend.config/ENABLE-PLUGINS true
   'frontend.config/ENABLE-DB-SYNC-LOCAL false})

(def shadow-extract-paths
  ["deps.edn"
   "externs.js"
   "package.json"
   "src/main"
   "src/resources"
   "deps/common/deps.edn"
   "deps/common/src"
   "deps/common/resources"
   "deps/db/deps.edn"
   "deps/db/src"
   "deps/db-sync/deps.edn"
   "deps/db-sync/src"
   "deps/graph-parser/deps.edn"
   "deps/graph-parser/src"
   "deps/outliner/deps.edn"
   "deps/outliner/src"
   "deps/publish/deps.edn"
   "deps/publish/src"
   "deps/publishing/deps.edn"
   "deps/publishing/src"
   "deps/shui/deps.edn"
   "deps/shui/src"])

(def manifest-data
  {:app :logseq
   :name "Logseq"
   :upstream {:repo upstream-repo
              :commit upstream-commit
              :sha256 upstream-sha256}
   :light {:dir "light"
           :build :app
           :dev-supported? true
           :output-dir "out/release"
           :dev-output-dir "out/dev"
           :leaf-file "app/src/main/frontend/core.cljs"
           :leaf-edit {:find "Welcome to Logseq!"
                       :template "Welcome to Logseq! [%d]"}
           :verify-js :esm}
   :shadow {:dir "shadow"
            :build :app
            :cmd ["clojure" "-M:shadow"]
            :dev-supported? true
            :output-path "out/release"
            :dev-output-path "out/dev"
            :leaf-file "src/main/frontend/core.cljs"
            :leaf-edit {:find "Welcome to Logseq!"
                        :template "Welcome to Logseq! [%d]"}
            :verify-js :script}
   :bench {:kind :build-target
           :build-id "bench"
           :light-out "out/bench/logseq-bench.core.js"
           :shadow-out "out/bench/logseq-bench.js"
           :assert-no-imports true
           :scenarios ["datascript-rules" "malli-sync-mldoc" "edn-rewrite-pprint" "i18n-and-domain" "calc-grammar"]}
   :fairness {:single-bundle? true
              :source-maps? false
              :external-js? true
              :elide-asserts? true
              :pseudo-names? false
              :shadow-cljs-version shadow-cljs-version
              :notes ["Both builds emit 1 release bundle containing all 394 local CLJS runtime namespaces from :modules {:main {:init-fn frontend.core/init :entries [frontend.extensions.code]}}."
                      "light-cljs retains light.lazy/loadable in lazy_editor.cljs and folds frontend.extensions.code into the single frontend.extensions.code.js chunk because it is listed in :main :entries."
                      "light-cljs release sets :closure-defines exclusively inside :release (dev rejects :closure-defines) and includes frontend.util/DEBUG false and io.factorhouse.hsx.core/DEBUG false to match Closure's release goog.DEBUG = false."
                      "shadow-cljs sets goog.debug.LOGGING_ENABLED true (matching upstream shadow-cljs.edn and light-cljs's retention of glogi log guards); remaining unpatched goog.DEBUG sites in light's staged tree (frontend.config/dev?, frontend.state, frontend.common.thread-api, frontend.db.transact, logseq.shui.util/dev?) stay runtime goog.DEBUG lookups."
                      "shadow-cljs rewrites [bignumber.js :as bn] to [\"bignumber.js\" :as bn] in src/main/frontend/extensions/calc.cljc so :js-provider :external resolves it without node_modules; shadow-cljs still inlines 3 local JS files (frontend/exif.js, frontend/selection.js, frontend/utils.js) required with leading '/' paths, while light-cljs keeps them external."
                      "light-cljs uses benchmarks/oss-apps/logseq/port/stage.bb (with its pinned 51 library archives and source ports, including pre-read i18n dicts, Malli schema discovery, core.async/core.match/promesa/hsx/sci ports, and browser export shims); shadow-cljs uses upstream Logseq deps and ClojureScript 1.12.134 with Closure Compiler v20261021 from shadow-cljs 3.5.15."
                      "light-cljs dev builds always emit .js.map files alongside unit .js files; release builds emit zero source maps on both compilers."
                      "shadow-cljs writes its ESM external-JS index to out/external.js (sibling of out/release and out/dev); both compilers skip npm install, JS bundling, and CSS processing."
                      "frontend.core carries {:dev/always true} metadata (affects watch/reload, not release DCE); display-welcome-message is reachable from frontend.core/init -> start and survives :advanced DCE on both compilers."
                      "light-cljs uses :macro-memory-limit 536870912 (512 MiB); shadow-cljs uses JVM -Xmx4g."]}})

(defn check! [ok msg data]
  (when-not ok (throw (ex-info msg data))))

(defn sha256 [path]
  (let [md (MessageDigest/getInstance "SHA-256")]
    (format "%064x" (BigInteger. 1 (.digest md (fs/read-all-bytes path))))))

(defn verify-sha256! [path expected]
  (check! (and (fs/regular-file? path {:nofollow-links true})
               (not (fs/sym-link? path)))
          "Expected a regular non-symlink file" {:path (str path)})
  (let [actual (sha256 path)]
    (check! (= expected actual) "SHA-256 mismatch"
            {:path (str path) :expected expected :actual actual})
    path))

(defn require-bsdtar! []
  (let [tar (or (fs/which "bsdtar") (fs/which "tar"))]
    (check! (and tar (str/includes? (:out (p/shell {:out :string} (str tar) "--version")) "bsdtar"))
            "Install bsdtar (libarchive)" {})
    (str tar)))

(defn copy-verified! [src dst expected-sha]
  (verify-sha256! src expected-sha)
  (fs/create-dirs (fs/parent dst))
  (let [tmp (fs/create-temp-file {:dir (fs/parent dst) :prefix ".cljs-jar-"})]
    (try
      (fs/copy src tmp {:replace-existing true})
      (verify-sha256! tmp expected-sha)
      (fs/move tmp dst {:replace-existing true :atomic-move true})
      (finally (fs/delete-if-exists tmp)))))

(defn ensure-cljs-jar! [cache fetch?]
  (let [cached (fs/path cache cljs-jar-name)
        m2 (fs/path (fs/home) ".m2" "repository" "org" "clojure" "clojurescript" "1.12.134" cljs-jar-name)]
    (cond
      (fs/exists? cached {:nofollow-links true})
      (verify-sha256! cached cljs-jar-sha256)

      (fs/exists? m2 {:nofollow-links true})
      (do
        (println "Copying verified" cljs-jar-name "from ~/.m2 into cache")
        (copy-verified! m2 cached cljs-jar-sha256)
        cached)

      fetch?
      (do
        (println "Downloading" cljs-jar-name "into cache")
        (fs/create-dirs cache)
        (let [tmp (fs/create-temp-file {:dir cache :prefix ".cljs-jar-"})]
          (try
            (p/shell "curl" "-qgfsS" "--proto" "=https" "--max-time" "120" "--retry" "2"
                     "--max-filesize" "50000000" "-o" (str tmp) "--" cljs-jar-url)
            (verify-sha256! tmp cljs-jar-sha256)
            (fs/move tmp cached {:replace-existing true :atomic-move true})
            (finally (fs/delete-if-exists tmp))))
        cached)

      :else
      (throw (ex-info "Missing clojurescript-1.12.134.jar (pass --fetch or populate CACHE / ~/.m2)"
                      {:cached (str cached) :m2 (str m2)})))))

(defn replace-once! [path from to]
  (let [s (slurp (fs/file path) :encoding "UTF-8")
        i (str/index-of s from)]
    (check! (and i (= i (str/last-index-of s from)))
            "Expected exact single match when patching file"
            {:path (str path) :from from})
    (spit (fs/file path)
          (str (subs s 0 i) to (subs s (+ i (count from))))
          :encoding "UTF-8")))

(defn write-edn! [path data]
  (spit (fs/file path) (str (pr-str data) "\n") :encoding "UTF-8"))

(defn copy-bench-src! [dst]
  (check! (fs/regular-file? bench-src {:nofollow-links true})
          "Missing shared benchmark source" {:path (str bench-src)})
  (fs/create-dirs (fs/parent dst))
  (fs/copy bench-src dst {:replace-existing true}))

(defn stage-light! [empty-config cache light-dir cljs-jar fetch?]
  (apply p/shell
         (cond-> ["bb" "--config" (str empty-config) (str legacy-stage)
                  (str cache) (str light-dir) (str cljs-jar)]
           fetch? (conj "--fetch")))
  (copy-bench-src! (fs/path light-dir "app/src/main/logseq_bench/core.cljs"))
  (let [roots (edn/read-string (slurp (fs/file light-dir "roots.edn") :encoding "UTF-8"))
        light-config
        {:source-paths roots
         :cache-root ".light-cljs"
         :builds
         {:app
          {:target :esm
           :output-dir "out/release"
           :dev {:output-dir "out/dev"}
           :modules {:main {:init-fn 'frontend.core/init
                            :entries ['frontend.extensions.code]}}
           :compiler-options {:macro-memory-limit light-macro-memory-limit}
           :release {:closure-defines
                     (merge shared-closure-defines
                            {'frontend.util/DEBUG false
                             'io.factorhouse.hsx.core/DEBUG false})}}
          :bench
          {:target :esm
           :output-dir "out/bench"
           :modules {:main {:init-fn 'logseq-bench.core/main
                            :entries ['logseq-bench.core]}}
           :compiler-options {:macro-memory-limit light-macro-memory-limit}}}}]
    (check! (and (vector? roots) (seq roots)) "Invalid roots.edn from benchmarks/oss-apps/logseq/port/stage.bb"
            {:roots roots})
    (write-edn! (fs/path light-dir "light-cljs.edn") light-config)))

(defn stage-shadow! [tar cache shadow-dir fetch?]
  (let [tarball (fs/path cache "upstream.tar.gz")
        prefix (str "logseq-" upstream-commit "/")]
    (verify-sha256! tarball upstream-sha256)
    (fs/create-dirs shadow-dir)
    (apply p/shell tar "-xzf" (str tarball) "-C" (str shadow-dir) "--strip-components=1"
           (map #(str prefix %) shadow-extract-paths))
    (copy-bench-src! (fs/path shadow-dir "src/main/logseq_bench/core.cljs"))
    (replace-once! (fs/path shadow-dir "src/main/frontend/extensions/calc.cljc")
                   "[bignumber.js :as bn]"
                   "[\"bignumber.js\" :as bn]")
    (let [upstream-deps (edn/read-string (slurp (fs/file shadow-dir "deps.edn") :encoding "UTF-8"))
          deps-edn {:paths ["src/main" "src/resources"]
                    :deps (assoc (:deps upstream-deps)
                                 'thheller/shadow-cljs {:mvn/version shadow-cljs-version})
                    :aliases {:shadow {:jvm-opts shadow-jvm-opts
                                       :main-opts ["-m" "shadow.cljs.devtools.cli"]}}}
          shadow-edn {:deps true
                      :source-paths ["src/main" "src/resources"]
                      :builds
                      {:app
                       {:target :browser
                        :output-dir "out/release"
                        :dev {:output-dir "out/dev"}
                        :modules {:main {:init-fn 'frontend.core/init
                                         :entries ['frontend.extensions.code]}}
                        :js-options {:js-provider :external
                                     :external-index "out/external.js"
                                     :external-index-format :esm
                                     :ignore-asset-requires true}
                        :compiler-options {:source-map false
                                           :pseudo-names false
                                           :infer-externs :auto
                                           :output-feature-set :es-next-in
                                           :externs ["datascript/externs.js" "externs.js"]
                                           :warnings {:fn-deprecated false
                                                      :redef false}}
                        :closure-defines (assoc shared-closure-defines
                                                'goog.debug.LOGGING_ENABLED true)}
                       :bench
                       {:target :node-script
                        :main 'logseq-bench.core/main
                        :output-to "out/bench/logseq-bench.js"
                        :compiler-options {:optimizations :advanced
                                           :source-map false
                                           :pseudo-names false
                                           :elide-asserts true
                                           :infer-externs :auto
                                           :output-feature-set :es-next-in
                                           :externs ["datascript/externs.js" "externs.js"]
                                           :warnings {:fn-deprecated false
                                                      :redef false}}}}}]
      (write-edn! (fs/path shadow-dir "deps.edn") deps-edn)
      (write-edn! (fs/path shadow-dir "shadow-cljs.edn") shadow-edn))
    (when fetch?
      (println "Warming shadow-cljs dependencies in" (str shadow-dir))
      (p/shell {:dir (str shadow-dir)} "clojure" "-P" "-M:shadow"))))

(defn stage! [cache dest fetch?]
  (check! (not (fs/exists? dest {:nofollow-links true}))
          "Destination must not already exist" {:dest (str dest)})
  (check! (and (not (fs/starts-with? cache dest))
               (not (fs/starts-with? dest (fs/path cache "inputs")))
               (not= dest (fs/path cache "upstream.tar.gz"))
               (not= dest (fs/path cache cljs-jar-name)))
          "Destination overlaps cache" {:cache (str cache) :dest (str dest)})
  (let [tar (require-bsdtar!)
        cljs-jar (ensure-cljs-jar! cache fetch?)
        parent (fs/parent dest)]
    (fs/create-dirs parent)
    (let [work (fs/create-temp-dir {:dir parent :prefix ".logseq-oss-"})
          empty-config (fs/path work "empty.edn")
          out (fs/path work "stage")]
      (try
        (spit (fs/file empty-config) "{}\n" :encoding "UTF-8")
        (fs/create-dir out)
        (stage-light! empty-config cache (fs/path out "light") cljs-jar fetch?)
        (stage-shadow! tar cache (fs/path out "shadow") fetch?)
        (write-edn! (fs/path out "manifest.edn") manifest-data)
        (Files/move out dest (make-array CopyOption 0))
        (println "Staged Logseq oss-apps comparison into" (str dest))
        (finally
          (when (fs/exists? work {:nofollow-links true})
            (fs/delete-tree work)))))))

(let [[cache dest & opts] *command-line-args*]
  (check! (and cache dest
               (not-any? #(or (str/blank? %) (str/starts-with? % "-")) [cache dest])
               (every? #{"--fetch"} opts)
               (<= (count opts) 1))
          "Usage: bb benchmarks/oss-apps/logseq/stage.bb CACHE DEST [--fetch]" {})
  (let [dest-abs (fs/absolutize dest)
        parent (fs/parent dest-abs)]
    (fs/create-dirs parent)
    (let [target (fs/path (fs/real-path parent) (fs/file-name dest-abs))
          cache-abs (fs/canonicalize cache)]
      (stage! cache-abs target (boolean (seq opts))))))
