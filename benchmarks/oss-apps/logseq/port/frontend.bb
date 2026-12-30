;; Adapt the pinned Logseq browser sources in a private copy of original/.
(require '[babashka.fs :as fs]
         '[clojure.edn :as edn]
         '[clojure.string :as str]
         '[edamame.core :as e])

(defn check [ok context]
  (when-not ok (throw (ex-info "Unexpected Logseq frontend input" {:context context}))))

(check (= 3 (count *command-line-args*)) "frontend.bb INPUTS DEST CLJS_JAR")
(def inputs (fs/real-path (first *command-line-args*)))
(def dest (fs/real-path (second *command-line-args*)))
(def app (fs/path dest "app"))
(check (and (not (fs/starts-with? dest inputs)) (not (fs/starts-with? inputs dest))
            (= app (fs/real-path app))) "Expected a separate staging directory")

(defn sha256 [data]
  (format "%064x" (BigInteger. 1 (.digest (java.security.MessageDigest/getInstance "SHA-256") data))))

(defn once [s from to]
  (let [i (str/index-of s from)]
    (check (and i (= i (str/last-index-of s from))) from)
    (str (subs s 0 i) to (subs s (+ i (count from))))))

(defn front [f] (str "src/main/frontend/" f))
(defn resource [f]
  (str (if (= f "templates/config.edn") "deps/common/resources/" "src/resources/") f))

;; Keep the dictionary forms (including translation functions) as data.
(def dict-call #"\(edn-resource \"(dicts/[a-z-]+\.edn)\"\)")
(defn dictionaries [sources]
  (let [s (sources (front "dicts.cljc"))
        start (str/index-of s "#?(:bb (:require")
        body (subs s (str/index-of s "(def ^:private en-dicts"))]
    (str (str/trimr (subs s 0 start)) ")\n\n"
         (str/replace body dict-call
                      (fn [[_ file]]
                        (let [d (edn/read-string (sources (resource file)))]
                          (check (and (map? d) (every? keyword? (keys d))) file)
                          (pr-str d)))))))

;; Direct def initializers only. Keep the calculator's nested rc/inline
;; intact so defparser receives a form and builds its parser at runtime.
(def inlines
  {(front "config.cljs") "templates/config.edn"
   (front "handler/global_config.cljs") "templates/global-config.edn"})

(def version-file "deps/common/src/logseq/common/version.cljs")
(def companions (map front ["handler/events/macros.clj" "handler/profiler.clj" "handler/user.clj"]))

(defn port-macros [sources]
  (merge
   ;; Use the pinned revision and archive time as overridable build defaults.
   {version-file (-> (sources version-file)
                     (once "(goog-define BUILD_TIME \"unknown\")"
                           "(goog-define BUILD_TIME \"2026-12-22T13:00:15Z\")")
                     (once "(goog-define REVISION \"dev\")"
                           "(goog-define REVISION \"fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988\")"))
    (front "dicts.cljc") (dictionaries sources)
    (front "util.cljc")
    (-> (sources (front "util.cljc"))
        (once "#?(:clj\n   (defmacro profile" "(goog-define DEBUG true)\n\n#?(:cljs\n   (defmacro profile")
        (once "(if goog.DEBUG" "(if frontend.util/DEBUG")
        (once "#?(:clj\n   (defmacro with-time" "#?(:cljs\n   (defmacro with-time"))
    (front "components/lazy_editor.cljs")
    (-> (sources (front "components/lazy_editor.cljs"))
        (once "[shadow.loader :as loader]" "[light.lazy :as loader]")
        (once "(loader/load :code-editor)" "(loader/load (loader/loadable frontend.extensions.code))"))}
   (into {} (for [[path file] inlines]
              [path (-> (sources path)
                        (once "[shadow.resource :as rc]" "")
                        (once (str "(rc/inline " (pr-str file) ")") (pr-str (sources (resource file)))))]))
   (into {} (for [path companions]
              [(str path "c") (cond-> (sources path)
                                (= path (front "handler/user.clj"))
                                (once "(<ensure-id&access-token)" "(frontend.handler.user/<ensure-id&access-token)"))]))))

(def reader-files
  (concat ["deps/common/src/logseq/common/defkeywords.cljc"
           "deps/common/src/logseq/common/profile.cljs"
           "deps/outliner/src/logseq/outliner/transaction.cljc"
           "deps/publish/src/logseq/publish/render.cljs"
           "deps/shui/src/logseq/shui/demo.cljs"
           "deps/shui/src/logseq/shui/table/core.cljc"]
          (map front ["common/thread_api.cljc" "components/block.cljs" "components/user/login.cljs"
                      "extensions/calc.cljc" "extensions/srs/handler.cljs"
                      "handler/events.cljs" "handler/events/export.cljs" "handler/events/rtc.cljs"
                      "handler/events/ui.cljs" "handler/export/common_impl.cljs" "handler/export/html.cljs"
                      "handler/export/opml.cljs" "handler/export/text_impl.cljs"
                      "handler/profiler.cljs" "handler/user.cljs" "mobile/intent.cljs"
                      "modules/outliner/ui.cljc" "namespaces.cljc" "util.cljc" "worker_common/util.cljc"])))

(defn header [s]
  (let [h (e/parse-string s {:read-cond :allow :features #{:lcljs :cljs}})]
    (check (= 'ns (first h)) (second h))
    h))

(defn util-imports [s]
  ;; One require clause, retaining the first pprint slot in each branch.
  (-> s
      (once "#?(:cljs (:require [\"/frontend/selection\"" "(:require #?@(:cljs [[\"/frontend/selection\"")
      (once (str "[promesa.core :as p]))\n  #?(:cljs (:import [goog.async Debouncer]))"
                 "\n  (:require\n   [clojure.pprint]")
            "[promesa.core :as p]])\n   #?(:clj [clojure.pprint])")
      (once "[clojure.walk :as walk]))"
            "[clojure.walk :as walk])\n  #?(:cljs (:import [goog.async Debouncer])))")
      (once ":refer [^js StatusBar Style]" ":refer [StatusBar Style]")))

(defn normalize [s path]
  (let [[_ n & clauses] (header s)
        [_ spec :as clause] (some #(when (and (seq? %) (= :require-macros (first %))) %) clauses)
        warning "#?(:cljs (set! *warn-on-infer* false))"]
    (cond-> s
      ;; Self macros come from companions. External macros become ordinary imports.
      (= n (first spec))
      (once (str "\n  " (if (str/ends-with? path ".cljc") (str "#?(:cljs " clause ")") clause)) "")
      (and clause (not= n (first spec)))
      (once (str clause "\n  (:require ") (str "(:require " spec "\n            "))
      (str/includes? s ":refer-macros ")
      (once ":refer-macros " (if (= n 'logseq.shui.table.core)
                               "#?(:cljs :refer :default :refer-macros) " ":refer "))
      (= n 'frontend.util) util-imports
      (= n 'frontend.mobile.intent) (once ":refer [^js Share]" ":refer [Share]")
      (= n 'frontend.mobile.intent) (once ":refer [^js SendIntent]" ":refer [SendIntent]")
      (= n 'frontend.extensions.calc) (once warning (str "#_" warning)))))

;; Only these browser imports consume the module's default export.
(def default-imports
  [["deps/graph-parser/src/logseq/graph_parser/emoji_data.cljc" '["@emoji-mart/data" :as emoji-data]]
   ["deps/graph-parser/src/logseq/graph_parser/exporter.cljs" '["sanitize-filename" :as sanitizeFilename]]
   ["deps/shui/src/logseq/shui/util.cljs" '["uniqolor" :as uniqolor]]
   ["src/main/logseq/api/db_based.cljs" '["@emoji-mart/data" :as emoji-data]]
   [(front "common/search_fuzzy.cljs") '["remove-accents" :as removeAccents]]
   [(front "common/search_fuzzy.cljs") '["tiny-pinyin" :as tp]]
   [(front "components/cmdk/list_item.cljs") '["remove-accents" :as remove-accents]]
   [(front "components/icon.cljs") '["@emoji-mart/data" :as emoji-data]]
   [(front "extensions/code.cljs") '["codemirror" :as CodeMirror]]
   [(front "extensions/graph/pixi/logic.cljs") '["@emoji-mart/data" :as emoji-data]]
   [(front "handler/db_based/import.cljs") '["jszip" :as JSZip]]
   [(front "handler/export/util.cljc") '["jszip" :as JSZip]]
   [(front "modules/instrumentation/posthog.cljs") '["posthog-js" :as posthog]]
   [(front "reaction.cljs") '["@emoji-mart/data" :as emoji-data]]
   [(front "ui.cljs") '["@emoji-mart/data" :as emoji-data]]
   [(front "util.cljc") '["path-complete-extname" :as pathCompleteExtname]]])

(defn use-default [s spec]
  (let [imports (mapcat rest (filter #(and (seq? %) (= :require (first %))) (header s)))]
    (check (= 1 (count (filter #{spec} imports))) spec)
    (once s (pr-str spec) (pr-str (assoc spec 1 :default)))))

(defn read-input [path]
  (let [file (fs/path app path)
        original (fs/path inputs "original" path)]
    (check (and (= file (fs/real-path file)) (fs/regular-file? file)
                (not (fs/same-file? file original))) path)
    (let [bytes (fs/read-all-bytes file)]
      (check (java.util.Arrays/equals bytes (fs/read-all-bytes original)) path)
      bytes)))

;; Pin only the sources and resources consumed here. The acquisition step
;; checks the build hook separately and excludes it from the staged tree.
(def edited-files
  (set (concat [version-file (front "dicts.cljc") (front "util.cljc") (front "components/lazy_editor.cljs")]
               (keys inlines) reader-files (map first default-imports))))

(defn load-sources []
  (let [dicts (String. (read-input (front "dicts.cljc")) "UTF-8")
        files (map second (re-seq dict-call dicts))
        _ (check (= 25 (count files) (count (distinct files))) :dictionaries)
        paths (concat edited-files companions ["shadow-cljs.edn" (resource "grammar/calc.bnf")]
                      (map resource (concat files (vals inlines))))
        data (into {} (for [p paths] [p (read-input p)]))
        hashes (into (sorted-map) (update-vals data sha256))
        pin (sha256 (.getBytes (pr-str hashes) "UTF-8"))]
    (check (= pin "8e10ef8d9ca7e60023a7db73d37ced227569b1405f7aa81f2506b33349506eed") [:sources pin])
    (update-vals data #(String. % "UTF-8"))))

(defn stage [sources]
  (let [macros (merge (select-keys sources edited-files) (port-macros sources))
        normalized (reduce (fn [out path] (update out path normalize path)) macros reader-files)]
    (reduce (fn [out [path spec]] (update out path use-default spec))
            normalized default-imports)))

(doseq [path companions]
  (let [target (fs/path app (str path "c"))]
    (check (not (or (fs/exists? target) (fs/sym-link? target))) target)))
(let [sources (load-sources)
      outputs (stage sources)]
  (check (= 48 (count outputs)) :outputs)
  (doseq [[path text] outputs]
    (check (and (string? text) (not= text (sources path))) path))
  (doseq [[path text] outputs]
    ;; Replace the directory entry so hard links cannot relay writes outside app.
    (let [target (fs/path app path)
          tmp (fs/create-temp-file {:dir (fs/parent target)})]
      (try
        (spit (fs/file tmp) text :encoding "UTF-8")
        (fs/move tmp target {:replace-existing true})
        (finally (fs/delete-if-exists tmp))))))
