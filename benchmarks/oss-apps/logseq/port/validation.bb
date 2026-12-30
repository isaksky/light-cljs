;; Offline reader, Malli and spec adapters for the pinned browser sources.
(require '[babashka.fs :as fs]
         '[clojure.edn :as edn]
         '[clojure.string :as str]
         '[clojure.walk :as walk]
         '[edamame.core :as e])
(import '[java.security MessageDigest] '[java.util.zip ZipFile])

(defn check [ok info]
  (when-not ok (throw (ex-info "Validation source mismatch" info))))

(check (= 3 (count *command-line-args*)) {:usage "validation.bb INPUTS DEST CLJS_JAR"})
(def inputs (fs/real-path (first *command-line-args*)))
(def dest (fs/real-path (second *command-line-args*)))
(def jar (fs/file (last *command-line-args*)))
(check (not (fs/same-file? inputs dest)) {:destination dest})

(defn resource [name]
  (slurp (fs/file (fs/parent (fs/absolutize *file*)) "validation" name)))

(defn sha [file]
  (format "%064x" (BigInteger. 1 (.digest (MessageDigest/getInstance "SHA-256")
                                          (fs/read-all-bytes file)))))

(defn pinned [file digest]
  (check (= digest (sha file)) {:input (str file)})
  file)

(pinned jar "d019b73177e4805748f4ee995c4cfcd14ebf28bff685a84059813fbe4e8c878f")
(def libraries
  (-> (fs/file inputs "manifest.edn")
      (pinned "6996dc9bd58fd351b5d56eee9ac1fdf2c8d33cdcde916fd867e75ecab6d94ab4")
      slurp edn/read-string :libraries
      (select-keys '[org.clojure/tools.reader borkdude/edamame rewrite-clj/rewrite-clj
                     borkdude/rewrite-edn metosin/malli logseq/logseq-schema
                     borkdude/dynaload meta-merge/meta-merge mvxcvi/arrangement])))

;; The generic namespace pass leaves these complete roots pristine.
(def vendor (fs/path dest "vendor"))
(check (= vendor (fs/real-path vendor)) {:vendor vendor})
(doseq [{:keys [root files]} (vals libraries)
        :let [dir (fs/path dest root)]]
  (check (and (= dir (fs/real-path dir))
              (not (fs/same-file? dir (fs/path inputs root)))) {:root root})
  (let [actual (fs/glob dir "**" {:hidden true})]
    (doseq [f actual] (check (not (fs/sym-link? f)) {:symlink f}))
    (check (= (set (keys files))
              (set (map #(str (fs/relativize dir %)) (filter fs/regular-file? actual))))
           {:file-set root}))
  (doseq [[file digest] files]
    (pinned (fs/path dir file) digest)))

(defn edit
  ([s a b] (edit s a b 1))
  ([s a b n]
   (let [pattern (if (string? a) (re-pattern (java.util.regex.Pattern/quote a)) a)
         hits (count (re-seq pattern s))]
     (check (= hits n) {:expected n :found hits :target a})
     (str/replace s a b))))

;; Read only the five namespaces declaring function schemas in the pinned app.
(def schema-files
  {"deps/common/src/logseq/common/util.cljs" "5174c31f7d313cb8f8a00a082b78b9348fc9cfe4fb489b3f61698482184f3af6"
   "src/main/frontend/state.cljs" "538611e05995e71f50c9d4e28206b4b39fbed6af364ab75b1c308102905cccae"
   "src/main/frontend/util.cljc" "69e1296a7523b467529b36e3827dccc437a90fb125faea7930f1afb92cf43728"
   "src/main/frontend/handler/export/html.cljs" "677e47002a6d9c084d12064d2f1f76c79591fb7166d86957a0bd9494c6bfb77c"
   "src/main/frontend/handler/export/text_impl.cljs" "14965a3bef9f51dca8af5dfa9690c29f6395fd14aac9d5068c8c82d7e74b9067"})

(defn schemas [[path digest]]
  (let [src (slurp (pinned (fs/file inputs "original" path) digest))
        forms (e/parse-string-all src {:all true :read-eval false :read-cond :allow
                                      :features #{:cljs} :auto-resolve identity
                                      :readers {'js identity}})
        [op ns-name & clauses] (first forms)
        aliases (into {} (for [clause clauses :when (and (seq? clause) (= :require (first clause)))
                               spec (rest clause) :when (and (vector? spec) (= :as (second spec)))]
                           [(nth spec 2) (first spec)]))
        qualify (fn [x]
                  (if (qualified-symbol? x)
                    (let [n (aliases (symbol (namespace x)))]
                      (check n {:unknown-alias x})
                      (symbol (str n) (name x)))
                    x))]
    (check (= 'ns op) {:source path})
    (for [[op n & tail] (filter seq? forms)
          :let [attr (first (drop-while string? tail))
                schema (when (and (= op 'defn) (map? attr)) (:malli/schema attr))]
          :when (or schema (= op 'm/=>))]
      [(symbol (str ns-name) (name n)) (walk/postwalk qualify schema)])))

(def targets (into (sorted-map) (mapcat schemas schema-files)))
(check (= {true 6 false 2} (frequencies (map some? (vals targets)))) {:targets targets})

;; Replace the JVM analyzer pass with pinned metadata. Access via actual
;; CLJS bindings so the compiler can rename vars without breaking instrumentation.
(defn collect-form [targets]
  (let [q #(list 'quote %)]
    (list* 'do
           (list 'reset! 'malli.instrument/-accessors
                 (into (sorted-map)
                       (for [sym (keys targets)]
                         [(str sym) [(list 'fn [] sym)
                                     (list 'fn '[v] (list 'set! sym 'v))]])))
           (for [[sym schema] targets :when schema]
             (list 'malli.core/-register-function-schema!
                   (q (symbol (namespace sym))) (q (symbol (name sym))) schema
                   {:metadata-schema? true} :cljs 'identity)))))

(defn port-dev [s]
  (-> s
      (edit "#?(:cljs (:require-macros [malli.dev.cljs]))" "")
      (edit #"#\?\(:clj\s+\(defmacro start!" "(do (defmacro start!")
      (edit #"(?s)\(malli.instrument/collect! \{:ns ~\(if .*?\}\)"
            (fn [_] (str "~'" (pr-str (collect-form targets)))))))

(defn port-instrument [s]
  (-> s
      (edit "(:require-macros [malli.instrument])" "")
      (edit #"(?s)\(defn \^:private -ns-js-path .*?(?=\(defn \^:private -find-var)"
            "(defonce -accessors (atom {}))
(defn- -get-prop [n s]
  (when-let [[read] (get @-accessors (str n \"/\" s))] (read)))
(defn- -set-var! [n s f]
  (let [[_ write] (get @-accessors (str n \"/\" s))] (write f)))
")
      (edit #"\(g/set \(-get-ns n\) (?:s|\(munge \(name s\)\)) " "(-set-var! n s " 4)))

;; The macro is used only at declared Vars in the same namespace.
;; Resolve the schema as normal code in the caller. The runtime registry
;; remains authoritative. The JVM-only analyzer registry is unnecessary.
(defn port-core [s]
  (-> s
      (edit "#?(:cljs (:require-macros malli.core malli.impl.util))" "")
      (edit #"(?s)#\?\(:clj\s+\(defmacro => .*?(?=\(defn -instrument\s)"
            "(defmacro => [given-sym value]
  (let [n (or (some-> (namespace given-sym) symbol) (get-in &env [:ns :name]))
        s (symbol (name given-sym))]
    (when-not n (throw (ex-info \"Unresolved function schema namespace\" {:fn given-sym})))
    `(do (malli.core/-register-function-schema! '~n '~s ~value ~(meta given-sym) :cljs identity)
         '~(symbol (str n) (name s)))))

")))

;; The readers share a small buffer implementation and a single Edamame.
(def buffer-lib "[logseq-port.reader-buffer :refer [buffer]]")

(defn tools-buffer [s n]
  (-> s
      (edit "  (:import goog.string.StringBuffer)" "")
      (edit "(StringBuffer.)" "(buffer)" n)))

(defn tools-map [s]
  (-> s
      (edit "(.-HASHMAP-THRESHOLD cljs.core/PersistentArrayMap)" "(.-HASHMAP_THRESHOLD cljs.core/PersistentArrayMap)")
      (edit "(.fromArray cljs.core/PersistentArrayMap (to-array the-map) true true)" "(apply array-map the-map)")
      (edit "(gstring/startsWith token" "(.startsWith token" 2)))

(defn adapt [path s]
  (case path
    "cljs/tools/reader/impl/utils.cljs"
    (-> s (edit "[goog.string :as gstring]" "")
        (edit "(gstring/isNumeric ch)" "(not (.test #\"[^0-9]\" ch))"))
    "cljs/tools/reader/reader_types.cljs"
    (str (-> s (tools-buffer 2) (edit "[goog.string]" buffer-lib))
         "\n" (edit (slurp (fs/file vendor "org.clojure--tools.reader/cljs/tools/reader/reader_types.clj"))
                     "(ns cljs.tools.reader.reader-types)" "") "\n")
    "cljs/tools/reader.cljs"
    (-> s (tools-buffer 4) tools-map
        (edit "  (:require-macros [cljs.tools.reader.reader-types :refer [log-source]])" "")
        (edit "[read-char unread peek-char" "[log-source read-char unread peek-char")
        (edit "[goog.array :as garray]" "")
        (edit "[goog.string :as gstring]" buffer-lib)
        (edit "(gstring/endsWith " "(.endsWith " 2)
        (edit "(garray/isEmpty pending-forms)" "(zero? (alength pending-forms))")
        (edit "(garray/removeAt pending-forms 0)" "(.shift pending-forms)")
        (edit "(garray/insertArrayAt pending-forms (to-array result) 0)"
              "(.apply (.-unshift pending-forms) pending-forms (to-array result))"))
    "cljs/tools/reader/edn.cljs"
    (-> s (tools-buffer 3) tools-map (edit "[goog.string :as gstring]" buffer-lib))
    "edamame/impl/parser.cljc"
    (-> s
        (edit "#?(:cljs (:import\n            [goog.string StringBuffer]))" "")
        (edit "[edamame.impl.macros :as macros]" (str buffer-lib "\n   [edamame.impl.macros :as macros]"))
        (edit "#?(:cljs (:require-macros [edamame.impl.parser :refer [kw-identical?]]))" "")
        (edit "(StringBuffer.)" "(buffer)" 4))
    "edamame/impl/macros.cljc"
    (-> s
        (edit "#?(:cljs\n     (:require-macros\n      [edamame.impl.macros :refer [deftime ?]]))" "")
        (edit "(when #?(:cljs (when-let" "(when #?(:lcljs true :cljs (when-let"))
    "rewrite_clj/interop.cljc"
    (-> s (edit "[goog.string :as gstring]\n                     goog.string.format" "[logseq-port.reader-format :as fmt]")
        (edit "gstring/format" "fmt/format")
        (edit "(gstring/isNumeric ch)" "(not (.test #\"[^0-9]\" ch))"))
    "rewrite_clj/reader.cljc"
    (-> s
        (edit "[rewrite-clj.interop :as interop]" (str buffer-lib " [rewrite-clj.interop :as interop]"))
        (edit "#?(:cljs (:import [goog.string StringBuffer])\n     :clj" "#?(:clj")
        (edit "(StringBuffer.)" "(buffer)"))
    "rewrite_clj/parser/impl.cljc"
    (-> s (edit "[rewrite-clj.reader :as reader]" (str buffer-lib " [rewrite-clj.reader :as reader]"))
        (edit "#?(:cljs (:import [goog.string StringBuffer]))" "")
        (edit "(StringBuffer.)" "(buffer)"))
    "rewrite_clj/node/whitespace.cljc"
    (-> s (edit "#?(:cljs (:require-macros rewrite-clj.node.whitespace))" "")
        (edit "#?(:clj\n   (defmacro with-" "#?(:cljs\n   (defmacro with-" 2))
    "rewrite_clj/custom_zipper/core.cljc"
    (-> s (edit ":exclude (replace remove next)" ":exclude [replace remove next]")
        (edit "#?(:cljs (:require-macros [rewrite-clj.custom-zipper.switchable :refer [defn-switchable]]))" ""))
    "rewrite_clj/zip.cljc"
    (-> s (edit " #?@(:cljs [:include-macros true])" "")
        (edit "#?(:cljs (:require-macros [rewrite-clj.zip]))" ""))
    "rewrite_clj/zip/subedit.cljc" (edit s "#?(:cljs (:require-macros [rewrite-clj.zip.subedit]))" "")

    "malli/core.cljc" (port-core s)
    "malli/dev/cljs.cljc" (port-dev s)
    "malli/instrument.cljs" (port-instrument s)
    "malli/generator.cljc" (edit s "clojure.spec.gen.alpha" "cljs.spec.gen.alpha")
    "borkdude/dynaload.cljc"
    (edit s "#?(:cljs (:require-macros [borkdude.dynaload :refer [dynaload if-bb]]))" "")
    s))

;; Merge the macros and runtime from the pinned ClojureScript jar.
(defn cut [s start end]
  (let [a (str/index-of s start)
        b (if end (str/index-of s end) (count s))]
    (check (and a b (< a b)) {:start start :end end})
    (subs s a b)))

(defn splice [s start end replacement] (edit s (cut s start end) replacement))

(defn port-spec [m r]
  ;; Share one namespace but keep separate registries for expansion and runtime.
  ;; Resolve description symbols using the caller environment.
  (let [helpers (resource "resolver.inc")
        macros (-> (str (cut m ";   Copyright" "(ns cljs.spec.alpha")
                        helpers "\n" (cut m "(defonce registry-ref" "(defn- ->sym")
                        (cut m "(defn- unfn" nil))
                   (splice "(symbol? form) #?" "(sequential? form)"
                           "(symbol? form) (resolve-form env form)\n    ")
                   (splice "(defn- ns-qualify\n" "(defonce ^:private _speced_vars" "")
                   (edit "(defonce registry-ref" "(defonce ^:private compile-registry-ref")
                   (edit "(swap! registry-ref " "(swap! compile-registry-ref ")
                   ;; The compiler reserves & as a binding. keys* calls it.
                   (edit "(defmacro &\n" "(defmacro amp\n")
                   (edit "cljs.spec.alpha/&" "cljs.spec.alpha/amp")
                   (edit "(:name (resolve &env sym))" "(ns-qualify &env sym)")
                   (splice "(let [compile-asserts" "(defmacro assert" "c/*assert*)\n\n"))]
    (check (= 31 (count (re-seq #"(?m)^\(defmacro " macros))) {:macro-count true})
    (-> r
        (splice "  (:require-macros" "  (:require [goog.object" "")
        (edit "keys merge])" "keys merge assert])")
        (edit "(s/init-compile-asserts)" "(init-compile-asserts)")
        (edit "(s/mres form)" "(mres form)" 2)
        (edit "(assert (" "(c/assert (" 3)
        (edit "(def ^:const MAX_INT" (str macros "\n\n(def ^:const MAX_INT")))))

(defn port-gen [m r]
  ;; The runtime namespace excludes these core functions.
  (let [body (edit (cut m "(defmacro dynaload" nil) #"\((symbol|map|list)\b" "(c/$1" 6)]
    (-> r
        (edit #"(?s)\(:require-macros .*?\]\]\)" "")
        (edit "(deftype LazyVar" (str body "\n\n(deftype LazyVar")))))

(def additions
  (with-open [z (ZipFile. jar)]
    (let [source #(slurp (.getInputStream z (.getEntry z %)))]
      {"borkdude--edamame/cljs/tagged_literals.cljc" (source "cljs/tagged_literals.cljc")
       "org.clojure--tools.reader/logseq_port/reader_buffer.cljs" (resource "buffer.cljs")
       "rewrite-clj--rewrite-clj/logseq_port/reader_format.cljs" (resource "format.cljs")
       "cljs--spec/cljs/spec/alpha.cljs"
       (port-spec (source "cljs/spec/alpha.cljc") (source "cljs/spec/alpha.cljs"))
       "cljs--spec-gen/cljs/spec/gen/alpha.cljs"
       (port-gen (source "cljs/spec/gen/alpha.cljc") (source "cljs/spec/gen/alpha.cljs"))})))

;; Check every transformation before writing. Replace files via sibling paths
;; so even a hard-linked input copy cannot change the original.
(def changes
  (vec (for [{:keys [root files]} (vals libraries)
             file (keys files)
             :let [target (fs/file dest root file)
                   src (slurp target)
                   result (adapt file src)]
             :when (not= src result)]
         [target result])))
(check (= 18 (count changes)) {:changes (count changes)})
(doseq [root ["cljs--spec" "cljs--spec-gen"]]
  (check (not (fs/exists? (fs/path vendor root) {:nofollow-links true})) {:existing root}))
(doseq [[file source] changes]
  (let [tmp (fs/create-file (str file ".new"))]
    (spit (fs/file tmp) source)
    (fs/move tmp file {:replace-existing true})))
(doseq [[path source] additions]
  (let [target (fs/file vendor path)]
    (fs/create-dirs (fs/parent target))
    (fs/create-file target)
    (spit target source)))
