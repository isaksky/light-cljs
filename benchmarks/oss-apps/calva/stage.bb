;; bb benchmarks/oss-apps/calva/stage.bb CACHE DEST [--fetch]
;; Stages Calva (BetterThanTomorrow/calva) for fair light-cljs vs shadow-cljs comparison.
;; Offline by default; --fetch downloads only missing pinned archives into CACHE,
;; installs pinned runtime npm packages into CACHE/npm, and warms shadow-cljs deps.
(ns benchmarks.oss-apps.calva.stage
  (:require [babashka.fs :as fs]
            [babashka.process :as p]
            [cheshire.core :as json]
            [clojure.edn :as edn]
            [clojure.java.io :as io]
            [clojure.string :as str])
  (:import [java.io File]
           [java.nio.file CopyOption Files]
           [java.security MessageDigest]
           [java.util.jar JarFile]))

(def here (fs/parent (fs/canonicalize *file*)))
(def inputs (edn/read-string (slurp (str (fs/path here "inputs.edn")))))
(def shims-dir (fs/path here "shims"))

(defn ednp [x]
  (binding [*print-namespace-maps* false]
    (pr-str x)))

(defn sha256-bytes [^bytes bs]
  (let [md (MessageDigest/getInstance "SHA-256")]
    (format "%064x" (BigInteger. 1 (.digest md bs)))))

(defn sha256-file [path]
  (sha256-bytes (fs/read-all-bytes path)))

(defn verify-sha256! [path expected label]
  (let [actual (sha256-file path)]
    (when-not (= actual expected)
      (throw (ex-info (str "SHA-256 mismatch for " label)
                      {:path (str path) :expected expected :actual actual})))
    actual))

(defn ensure-archive! [cache {:keys [url filename sha256]} fetch? label]
  (let [archives-dir (fs/path cache "archives")
        dest (fs/path archives-dir filename)]
    (when-not (fs/exists? dest)
      (when-not fetch?
        (throw (ex-info (str "Missing cached archive for " label " (pass --fetch)")
                        {:path (str dest) :url url})))
      (fs/create-dirs archives-dir)
      (let [tmp (fs/path archives-dir (str filename ".part"))]
        (p/shell "curl" "-fsSL" url "-o" (str tmp))
        (verify-sha256! tmp sha256 label)
        (Files/move tmp dest (make-array CopyOption 0))))
    (verify-sha256! dest sha256 label)
    dest))

(defn ensure-npm! [cache fetch?]
  (let [npm-dir (fs/path cache "npm")
        nm (fs/path npm-dir "node_modules")
        pkg-json (fs/path npm-dir "package.json")
        desired (json/generate-string
                 {:name "calva-bench-runtime-deps"
                  :private true
                  :dependencies (:npm inputs)}
                 {:pretty true})]
    (when (or (not (fs/exists? nm))
              (not (fs/exists? pkg-json))
              (not= (str/trim (slurp (str pkg-json))) (str/trim desired)))
      (when-not fetch?
        (if (fs/exists? nm)
          (println "WARN: CACHE/npm/package.json differs; continuing offline with existing node_modules")
          (throw (ex-info "Missing CACHE/npm/node_modules (pass --fetch)"
                          {:path (str nm)}))))
      (when fetch?
        (fs/create-dirs npm-dir)
        (spit (str pkg-json) (str desired "\n"))
        (p/shell {:dir (str npm-dir)} "npm" "install" "--no-audit" "--no-fund" "--ignore-scripts")))
    nm))

(defn extract-tar-gz! [archive dest]
  (fs/create-dirs dest)
  (p/shell "tar" "-xzf" (str archive) "-C" (str dest)))

(defn extract-jar-entries! [jar dest pred]
  (fs/create-dirs dest)
  (with-open [jf (JarFile. (str jar))]
    (doseq [e (enumeration-seq (.entries jf))
            :let [n (.getName e)]
            :when (and (not (.isDirectory e)) (pred n))]
      (let [out (fs/path dest n)]
        (fs/create-dirs (fs/parent out))
        (with-open [is (.getInputStream jf e)]
          (io/copy is (io/file (str out))))))))

(defn read-jar-entry [jar name]
  (with-open [jf (JarFile. (str jar))]
    (let [e (.getJarEntry jf name)]
      (when-not e
        (throw (ex-info "Missing jar entry" {:jar (str jar) :entry name})))
      (slurp (.getInputStream jf e) :encoding "UTF-8"))))

(defn replace-exact
  ([s target replacement label] (replace-exact s target replacement 1 label))
  ([s target replacement expected-count label]
   (let [parts (str/split s (re-pattern (java.util.regex.Pattern/quote target)) -1)
         found (dec (count parts))]
     (when-not (= found expected-count)
       (throw (ex-info (str "Edit mismatch in " label)
                       {:expected expected-count :found found :target target})))
     (str/join replacement parts))))

(defn replace-all-if-present [s target replacement]
  (str/replace s target replacement))

(defn write-override! [overrides-dir rel-path content]
  (let [out (fs/path overrides-dir rel-path)]
    (fs/create-dirs (fs/parent out))
    (spit (str out) content)))

(defn cljs->lcljs-path [rel-path]
  (cond
    (str/ends-with? rel-path ".cljc") (str (subs rel-path 0 (- (count rel-path) 5)) ".lcljs")
    (str/ends-with? rel-path ".cljs") (str (subs rel-path 0 (- (count rel-path) 5)) ".lcljs")
    :else (throw (ex-info "Expected .cljs or .cljc path" {:path rel-path}))))

(defn patch-calva-overrides! [src-dir test-dir overrides-dir]
  ;; 1. Copy hand-maintained shims (reader_buffer, reader_format, etc.)
  (when (fs/exists? shims-dir)
    (doseq [f (fs/glob shims-dir "**")
            :when (and (fs/regular-file? f)
                       (re-find #"\.(lcljs|cljs|cljc)$" (str f)))]
      (let [rel (str (fs/relativize shims-dir f))
            dest (fs/path overrides-dir rel)]
        (fs/create-dirs (fs/parent dest))
        (fs/copy f dest {:replace-existing true}))))
  ;; 2. Patch copy_button.cljs (:refer-macros [defalias] -> :refer [defalias])
  (let [rel "calva/repl/webview/copy_button.cljs"
        s (slurp (str (fs/path src-dir rel)))
        patched (replace-exact s
                               "[replicant.alias :refer-macros [defalias]]"
                               "[replicant.alias :refer [defalias]]"
                               rel)]
    (write-override! overrides-dir (cljs->lcljs-path rel) patched))
  ;; 3. Patch all Calva test files that use cljs.test :refer-macros or :include-macros
  (doseq [f (sort (fs/glob test-dir "**/*.cljs"))
          :let [rel (str (fs/relativize test-dir f))
                s (slurp (str f))]]
    (when (re-find #"cljs\.test.*(?::refer-macros|:include-macros)" s)
      (let [patched (-> s
                        (str/replace #":refer-macros\s*\[" ":refer [")
                        (str/replace #":include-macros\s+true\s+" ""))]
        (write-override! overrides-dir (cljs->lcljs-path rel) patched))))
  ;; 4. Patch js/require("crypto") in core.cljs, sidebar.cljs, core_test.cljs for ESM
  (let [core-rel "calva/repl/webview/core.cljs"
        core-s (slurp (str (fs/path src-dir core-rel)))
        core-p (-> core-s
                   (replace-exact "(:require\n"
                                  "(:require\n   [\"crypto\" :default node-crypto]\n"
                                  core-rel)
                   (replace-exact "(js/require \"crypto\")" "node-crypto" core-rel))]
    (write-override! overrides-dir (cljs->lcljs-path core-rel) core-p))
  (let [sb-rel "calva/repl/webview/sidebar.cljs"
        sb-s (slurp (str (fs/path src-dir sb-rel)))
        sb-p (-> sb-s
                 (replace-exact "(:require\n"
                                "(:require\n   [\"crypto\" :default node-crypto]\n"
                                sb-rel)
                 (replace-exact "(js/require \"crypto\")" "node-crypto" sb-rel))]
    (write-override! overrides-dir (cljs->lcljs-path sb-rel) sb-p))
  (let [ct-rel "calva/repl/webview/core_test.cljs"
        ct-s (slurp (str (fs/path overrides-dir (cljs->lcljs-path ct-rel))))
        ct-p (-> ct-s
                 (replace-exact "(:require\n"
                                "(:require\n   [\"crypto\" :default node-crypto]\n"
                                ct-rel)
                 (replace-exact "(js/require \"crypto\")" "node-crypto" ct-rel))]
    (write-override! overrides-dir (cljs->lcljs-path ct-rel) ct-p))
  ;; 5. calva/dartclojure.cljs uses :as dart->clj (now supported directly by light-cljs).
  ;; 6. Workaround for Node ESM refusing named imports from CJS-only UMD modules
  ;; (parinfer, vscode-oniguruma, vscode-textmate): use :default import and property access.
  (let [inf-rel "calva/fmt/inferer.cljs"
        inf-s (slurp (str (fs/path src-dir inf-rel)))
        inf-p (-> inf-s
                  (replace-exact "[\"parinfer\" :as parinfer]" "[\"parinfer\" :default parinfer]" inf-rel)
                  (replace-exact "(parinfer/indentMode " "(.indentMode parinfer " 2 inf-rel)
                  (replace-exact "(parinfer/smartMode " "(.smartMode parinfer " 2 inf-rel)
                  (replace-exact "(parinfer/parenMode " "(.parenMode parinfer " 3 inf-rel))]
    (write-override! overrides-dir (cljs->lcljs-path inf-rel) inf-p))
  (let [hl-rel "calva/repl/input/highlighting.cljs"
        hl-s (slurp (str (fs/path src-dir hl-rel)))
        hl-p (-> hl-s
                 (replace-exact "[\"vscode-oniguruma\" :as onig]" "[\"vscode-oniguruma\" :default onig]" hl-rel)
                 (replace-exact "[\"vscode-textmate\" :as tm]" "[\"vscode-textmate\" :default tm]" hl-rel)
                 (replace-exact "(new onig/OnigScanner patterns)" "(js/Reflect.construct (.-OnigScanner onig) #js [patterns])" hl-rel)
                 (replace-exact "(new onig/OnigString s)" "(js/Reflect.construct (.-OnigString onig) #js [s])" hl-rel)
                 (replace-exact "(new tm/Registry #js {:onigLib" "(js/Reflect.construct (.-Registry tm) #js [#js {:onigLib" hl-rel)
                 (replace-exact "grammar-file)))})" "grammar-file)))}])" hl-rel)
                 (replace-exact "(tm/parseRawGrammar " "(.parseRawGrammar tm " hl-rel)
                 (replace-exact "(onig/loadWASM " "(.loadWASM onig " hl-rel))]
    (write-override! overrides-dir (cljs->lcljs-path hl-rel) hl-p)))

(defn cut-range [s start end]
  (let [a (str/index-of s start)
        b (if end (str/index-of s end) (count s))]
    (when-not (and a b (< a b))
      (throw (ex-info "cut-range failed" {:start start :end end})))
    (subs s a b)))

(defn splice-range [s start end replacement]
  (replace-exact s (cut-range s start end) replacement (str "splice:" start)))

(defn port-cljs-spec [m r]
  (let [helpers (slurp (str (fs/path shims-dir "resolver.inc")))
        macros (-> (str (cut-range m ";   Copyright" "(ns cljs.spec.alpha")
                        helpers "\n"
                        (cut-range m "(defonce registry-ref" "(defn- ->sym")
                        (cut-range m "(defn- unfn" nil))
                   (splice-range "(symbol? form) #?" "(sequential? form)"
                                 "(symbol? form) (resolve-form env form)\n    ")
                   (splice-range "(defn- ns-qualify\n" "(defonce ^:private _speced_vars" "")
                   (replace-exact "(defonce registry-ref" "(defonce ^:private compile-registry-ref" "spec reg")
                   (replace-exact "(swap! registry-ref " "(swap! compile-registry-ref " "spec swap")
                   (replace-exact "(defmacro &\n" "(defmacro amp\n" "spec amp macro")
                   (replace-exact "cljs.spec.alpha/&" "cljs.spec.alpha/amp" "spec amp ref")
                   (replace-exact "(:name (resolve &env sym))" "(ns-qualify &env sym)" "spec ns-qualify")
                   (splice-range "(let [compile-asserts" "(defmacro assert" "c/*assert*)\n\n"))]
    (-> r
        (splice-range "  (:require-macros" "            [cljs.core :as c]" "  (:require ")
        (replace-exact "keys merge])" "keys merge assert])" "spec exclude")
        (replace-exact "(s/init-compile-asserts)" "(init-compile-asserts)" "spec init")
        (replace-exact "(s/mres form)" "(mres form)" 2 "spec mres")
        (replace-exact "(assert (" "(c/assert (" 3 "spec assert")
        (replace-exact "(instance? goog.math.Long val)" "false" "spec goog.math.Long")
        (replace-exact "(instance? goog.math.Integer val)" "false" "spec goog.math.Integer")
        (replace-exact "(def ^:const MAX_INT" (str macros "\n\n(def ^:const MAX_INT") "spec inject"))))

(defn port-cljs-spec-gen [m r]
  (let [body (-> (cut-range m "(defmacro dynaload" nil)
                 (str/replace #"\((symbol|map|list)\b" "(c/$1"))]
    (-> r
        (str/replace #"(?s)\(:require-macros .*?\]\]\)" "")
        (replace-exact "(deftype LazyVar" (str body "\n\n(deftype LazyVar") "spec-gen inject"))))

(defn patch-vendor-overrides! [vendor-dir jars cljs-jar overrides-dir]
  (let [buf-req "[calva-port.reader-buffer :refer [buffer]]"
        fmt-req "[calva-port.reader-format :as calva-fmt]"
        vpath (fn [lib rel] (slurp (str (fs/path vendor-dir lib rel))))
        write-lcljs! (fn [rel s] (write-override! overrides-dir rel s))
        write-cljc! (fn [lib rel s]
                      (let [out (fs/path vendor-dir lib rel)]
                        (fs/create-dirs (fs/parent out))
                        (spit (str out) s)))]

    ;; --- org.clojure/tools.reader 1.6.0 ---
    (write-lcljs! "cljs/tools/reader/impl/utils.lcljs"
                  (-> (vpath "org.clojure--tools.reader" "cljs/tools/reader/impl/utils.cljs")
                      (replace-exact "[goog.string :as gstring]" "" "tools.reader utils")
                      (replace-exact "(gstring/isNumeric ch)" "(not (.test #\"[^0-9]\" ch))" "tools.reader isNumeric")))
    (let [rt-clj (read-jar-entry (jars 'org.clojure/tools.reader) "cljs/tools/reader/reader_types.clj")
          rt-macros (replace-exact rt-clj "(ns cljs.tools.reader.reader-types)" "" "reader_types.clj")]
      (write-lcljs! "cljs/tools/reader/reader_types.lcljs"
                    (str (-> (vpath "org.clojure--tools.reader" "cljs/tools/reader/reader_types.cljs")
                             (replace-exact "  (:import goog.string.StringBuffer)" "" "reader_types import")
                             (replace-exact "(StringBuffer.)" "(buffer)" 2 "reader_types StringBuffer")
                             (replace-exact "[goog.string]" buf-req "reader_types req"))
                         "\n" rt-macros "\n")))
    (write-lcljs! "cljs/tools/reader.lcljs"
                  (-> (vpath "org.clojure--tools.reader" "cljs/tools/reader.cljs")
                      (replace-exact "  (:import goog.string.StringBuffer)" "" "tools.reader import")
                      (replace-exact "(StringBuffer.)" "(buffer)" 4 "tools.reader StringBuffer")
                      (replace-exact "  (:require-macros [cljs.tools.reader.reader-types :refer [log-source]])" "" "tools.reader rm")
                      (replace-exact "[read-char unread peek-char" "[log-source read-char unread peek-char" "tools.reader refer")
                      (replace-exact "[goog.array :as garray]" "" "tools.reader garray")
                      (replace-exact "[goog.string :as gstring]" buf-req "tools.reader gstring")
                      (replace-exact "(.-HASHMAP-THRESHOLD cljs.core/PersistentArrayMap)" "(.-HASHMAP_THRESHOLD cljs.core/PersistentArrayMap)" "tools.reader threshold")
                      (replace-exact "(.fromArray cljs.core/PersistentArrayMap (to-array the-map) true true)" "(apply array-map the-map)" "tools.reader fromArray")
                      (replace-exact "(gstring/startsWith token" "(.startsWith token" 2 "tools.reader startsWith")
                      (replace-exact "(gstring/endsWith " "(.endsWith " 2 "tools.reader endsWith")
                      (replace-exact "(garray/isEmpty pending-forms)" "(zero? (alength pending-forms))" "tools.reader isEmpty")
                      (replace-exact "(garray/removeAt pending-forms 0)" "(.shift pending-forms)" "tools.reader removeAt")
                      (replace-exact "(garray/insertArrayAt pending-forms (to-array result) 0)"
                                     "(.apply (.-unshift pending-forms) pending-forms (to-array result))"
                                     "tools.reader insertArrayAt")))
    (write-lcljs! "cljs/tools/reader/edn.lcljs"
                  (-> (vpath "org.clojure--tools.reader" "cljs/tools/reader/edn.cljs")
                      (replace-exact "  (:import goog.string.StringBuffer)" "" "tools.reader.edn import")
                      (replace-exact "(StringBuffer.)" "(buffer)" 3 "tools.reader.edn StringBuffer")
                      (replace-exact "[goog.string :as gstring]" buf-req "tools.reader.edn gstring")
                      (replace-exact "(.-HASHMAP-THRESHOLD cljs.core/PersistentArrayMap)" "(.-HASHMAP_THRESHOLD cljs.core/PersistentArrayMap)" "tools.reader.edn threshold")
                      (replace-exact "(.fromArray cljs.core/PersistentArrayMap (to-array the-map) true true)" "(apply array-map the-map)" "tools.reader.edn fromArray")
                      (replace-exact "(gstring/startsWith token" "(.startsWith token" 2 "tools.reader.edn startsWith")))

    ;; --- rewrite-clj/rewrite-clj 1.3.59 ---
    (write-cljc! "rewrite-clj--rewrite-clj" "rewrite_clj/interop.cljc"
                  (-> (vpath "rewrite-clj--rewrite-clj" "rewrite_clj/interop.cljc")
                      (replace-exact "[goog.string :as gstring]\n                     goog.string.format" fmt-req "rewrite_clj interop req")
                      (replace-exact "gstring/format" "calva-fmt/format" "rewrite_clj interop format")
                      (replace-exact "(gstring/isNumeric ch)" "(not (.test #\"[^0-9]\" ch))" "rewrite_clj interop isNumeric")))
    (write-cljc! "rewrite-clj--rewrite-clj" "rewrite_clj/reader.cljc"
                  (-> (vpath "rewrite-clj--rewrite-clj" "rewrite_clj/reader.cljc")
                      (replace-exact "[rewrite-clj.interop :as interop]" (str buf-req " [rewrite-clj.interop :as interop]") "rewrite_clj reader req")
                      (replace-exact "#?(:cljs (:import [goog.string StringBuffer])\n     :clj" "#?(:clj" "rewrite_clj reader import")
                      (replace-exact "(StringBuffer.)" "(buffer)" "rewrite_clj reader buf")))
    (write-cljc! "rewrite-clj--rewrite-clj" "rewrite_clj/parser/impl.cljc"
                  (-> (vpath "rewrite-clj--rewrite-clj" "rewrite_clj/parser/impl.cljc")
                      (replace-exact "[rewrite-clj.reader :as reader]" (str buf-req " [rewrite-clj.reader :as reader]") "rewrite_clj parser/impl req")
                      (replace-exact "#?(:cljs (:import [goog.string StringBuffer]))" "" "rewrite_clj parser/impl import")
                      (replace-exact "(StringBuffer.)" "(buffer)" "rewrite_clj parser/impl buf")))
    (write-cljc! "rewrite-clj--rewrite-clj" "rewrite_clj/parser/token.cljc"
                  (-> (vpath "rewrite-clj--rewrite-clj" "rewrite_clj/parser/token.cljc")
                      (replace-exact "#?@(:cljs [(:import [goog.string StringBuffer])]\n      :default []))" ")" "rewrite_clj token import")
                      (str/replace #"\(StringBuffer\.\)" "(buffer)")
                      (replace-exact "[rewrite-clj.reader :as r]" (str buf-req "\n            [rewrite-clj.reader :as r]") "rewrite_clj token req")))
    (write-cljc! "rewrite-clj--rewrite-clj" "rewrite_clj/parser/whitespace.cljc"
                  (-> (vpath "rewrite-clj--rewrite-clj" "rewrite_clj/parser/whitespace.cljc")
                      (replace-exact "#?@(:cljs [(:import [goog.string StringBuffer])])" "" "rewrite_clj ws import")
                      (replace-exact "[rewrite-clj.reader :as reader]" (str buf-req "\n            [rewrite-clj.reader :as reader]") "rewrite_clj ws req")
                      (str/replace #"\(StringBuffer\.\)" "(buffer)")))
    (write-cljc! "rewrite-clj--rewrite-clj" "rewrite_clj/node/whitespace.cljc"
                  (-> (vpath "rewrite-clj--rewrite-clj" "rewrite_clj/node/whitespace.cljc")
                      (replace-exact "#?(:cljs (:require-macros rewrite-clj.node.whitespace))" "" "rewrite_clj node/ws rm")
                      (replace-exact "#?(:clj\n   (defmacro with-" "#?(:lcljs\n   (defmacro with-" 2 "rewrite_clj node/ws defmacro")))
    (write-cljc! "rewrite-clj--rewrite-clj" "rewrite_clj/custom_zipper/core.cljc"
                  (-> (vpath "rewrite-clj--rewrite-clj" "rewrite_clj/custom_zipper/core.cljc")
                      (replace-exact ":exclude (replace remove next)" ":exclude [replace remove next]" "rewrite_clj cz exclude")
                      (replace-exact "#?(:cljs (:require-macros [rewrite-clj.custom-zipper.switchable :refer [defn-switchable]]))" "" "rewrite_clj cz rm")))
    (write-cljc! "rewrite-clj--rewrite-clj" "rewrite_clj/zip.cljc"
                  (-> (vpath "rewrite-clj--rewrite-clj" "rewrite_clj/zip.cljc")
                      (replace-exact " #?@(:cljs [:include-macros true])" "" "rewrite_clj zip im")
                      (replace-exact "#?(:cljs (:require-macros [rewrite-clj.zip]))" "" "rewrite_clj zip rm")))
    (write-cljc! "rewrite-clj--rewrite-clj" "rewrite_clj/zip/subedit.cljc"
                  (-> (vpath "rewrite-clj--rewrite-clj" "rewrite_clj/zip/subedit.cljc")
                      (replace-exact "#?(:cljs (:require-macros [rewrite-clj.zip.subedit]))" "" "rewrite_clj subedit rm")))

    ;; --- dev.weavejester/cljfmt 0.16.4 (inline 5 static EDN resource maps) ---
    (let [cljfmt-jar (jars 'dev.weavejester/cljfmt)
          inline-res (fn [path] (str "'" (str/trim (read-jar-entry cljfmt-jar path))))
          s (-> (vpath "dev.weavejester--cljfmt" "cljfmt/core.cljc")
                (replace-exact "#?(:clj (:import java.util.regex.Pattern)\n     :cljs (:require-macros [cljfmt.core :refer [read-resource]]))" "" "cljfmt rm")
                (replace-exact "(read-resource \"cljfmt/indents/clojure.clj\")" (inline-res "cljfmt/indents/clojure.clj") "cljfmt indents clj")
                (replace-exact "(read-resource \"cljfmt/indents/compojure.clj\")" (inline-res "cljfmt/indents/compojure.clj") "cljfmt indents compojure")
                (replace-exact "(read-resource \"cljfmt/indents/fuzzy.clj\")" (inline-res "cljfmt/indents/fuzzy.clj") "cljfmt indents fuzzy")
                (replace-exact "(read-resource \"cljfmt/aligned_forms/clojure.clj\")" (inline-res "cljfmt/aligned_forms/clojure.clj") "cljfmt aligned")
                (replace-exact "(read-resource \"cljfmt/blank_line_forms/clojure.clj\")" (inline-res "cljfmt/blank_line_forms/clojure.clj") "cljfmt blank"))]
      (write-cljc! "dev.weavejester--cljfmt" "cljfmt/core.cljc" s))

    ;; --- borkdude/edamame 1.3.22 ---
    (write-cljc! "borkdude--edamame" "edamame/impl/macros.cljc"
                  (-> (vpath "borkdude--edamame" "edamame/impl/macros.cljc")
                      (replace-exact "#?(:cljs\n     (:require-macros\n      [edamame.impl.macros :refer [deftime ?]]))" "" "edamame macros rm")
                      (replace-exact "(when #?(:clj (not (:ns &env))" "(when #?(:lcljs true :clj (not (:ns &env))" "edamame macros deftime")))
    (write-cljc! "borkdude--edamame" "edamame/impl/parser.cljc"
                  (-> (vpath "borkdude--edamame" "edamame/impl/parser.cljc")
                      (replace-exact "#?(:cljs (:import [goog.string StringBuffer]))" "" "edamame parser import")
                      (replace-exact "[edamame.impl.macros :as macros]" (str buf-req "\n   [edamame.impl.macros :as macros]") "edamame parser req")
                      (replace-exact "#?(:cljs (:require-macros [edamame.impl.parser :refer [kw-identical?]]))" "" "edamame parser rm")
                      (str/replace #"\(StringBuffer\.\)" "(buffer)")))

    ;; --- org.babashka/sci 0.8.40 ---
    (let [sci-dir (fs/path vendor-dir "org.babashka--sci")]
      (doseq [f (fs/glob sci-dir "**/*.{cljc,cljs}")
              :let [rel (str (fs/relativize sci-dir f))
                    s (slurp (str f))]]
        (when (and (not= rel "sci/impl/js.cljs")
                   (or (re-find #":require-macros|goog[./]|StringBuffer" s)
                       (= rel "sci/impl/macros.cljc")
                       (= rel "sci/impl/cljs.cljc")))
          (let [p (case rel
                    "sci/impl/macros.cljc"
                    (-> s
                        (replace-exact "#?(:cljs\n     (:require-macros\n      [sci.impl.macros :refer [deftime ?]]))" "" "sci macros rm")
                        (replace-exact "(when #?(:clj (not (:ns &env))" "(when #?(:lcljs true :clj (not (:ns &env))" "sci macros deftime")
                        (replace-exact "(when #?(:clj true :cljs (not (re-matches #\".*\\$macros\" (name (ns-name *ns*)))))"
                                       "(when #?(:lcljs true :clj true :cljs (not (re-matches #\".*\\$macros\" (name (ns-name *ns*)))))"
                                       "sci macros usetime"))
                    "sci/impl/cljs.cljc"
                    (-> s
                        (replace-exact "#?(:cljs (:require-macros [sci.impl.cljs :refer [require-cljs-analyzer-api when-not-var-exists]]))" "" "sci cljs rm")
                        (replace-exact "resolved (resolver {} var)" "resolved (when resolver (resolver {} var))" "sci cljs resolver")
                        (replace-exact "#?(:cljs (require-cljs-analyzer-api))" "" "sci cljs init"))
                    "sci/core.cljc"
                    (-> s
                        (replace-exact "  #?(:cljs (:require-macros\n            [sci.core :refer [with-bindings with-out-str copy-var\n                              copy-ns]]\n            [sci.impl.cljs]))" "" "sci core rm")
                        (replace-exact "(cljs.analyzer.api/ns-publics ns-sym)" "{}" "sci core copy-ns")
                        (str/replace #"goog\.string/StringBuffer" "calva-port.reader-buffer/buffer")
                        (str/replace-first "(:require" (str "(:require\n   " buf-req)))
                    "sci/impl/io.cljc"
                    (-> s
                        (replace-exact "#?(:cljs [goog.string])" buf-req "sci io buf")
                        (replace-exact "`(let [s# (new #?(:clj java.io.StringWriter\n                   :cljs goog.string.StringBuffer))]"
                                       "`(let [s# #?(:lcljs (calva-port.reader-buffer/buffer) :clj (new java.io.StringWriter) :cljs (new goog.string.StringBuffer))]"
                                       "sci io sb"))
                    "sci/impl/opts.cljc"
                    (-> s
                        (replace-exact "#?(:cljs [goog.string])" buf-req "sci opts buf")
                        (replace-exact "'goog.string.StringBuffer {:class goog.string/StringBuffer\n                                       :constructor #(goog.string/StringBuffer. %)}"
                                       "'goog.string.StringBuffer {:class js/Object\n                                       :constructor #(buffer %)}"
                                       "sci opts sb"))
                    "sci/impl/copy_vars.cljc"
                    (-> s
                        (replace-exact ":cljs (let [r (cljs-resolve &env fqsym)"
                                       ":cljs (let [r (when cljs-resolve (cljs-resolve &env fqsym))"
                                       "sci copy-vars cljs-resolve")
                        (str/replace #"#\?\(:cljs\s*\(:require-macros[\s\S]*?\)\)" ""))
                    "sci/impl/types.cljc"
                    (-> s
                        (replace-exact "#?(:clj (:require [sci.impl.macros :as macros]))"
                                       "(:require [sci.impl.macros :as macros])" "sci types macros")
                        (str/replace #"#\?\(:cljs\s*\(:require-macros[\s\S]*?\)\)" ""))
                    "sci/impl/namespaces.cljc"
                    (-> s
                        (replace-exact "#?(:clj [sci.impl.copy-vars :refer [copy-core-var copy-var macrofy new-var]]\n      :cljs [sci.impl.copy-vars :refer [new-var]])"
                                       "[sci.impl.copy-vars :refer [copy-core-var copy-var macrofy new-var]]" "sci ns copy-vars")
                        (str/replace #"#\?\(:cljs\s*\(:require-macros[\s\S]*?\)\)" ""))
                    "sci/impl/analyzer.cljc"
                    (-> s
                        (replace-exact "#?(:cljs [goog.object :as gobj])" "" "sci analyzer gobj")
                        (replace-exact "#?(:cljs [sci.impl.types :as t :refer [->constant]])"
                                       "#?(:lcljs [sci.impl.types :as t :refer [->Node ->constant]] :cljs [sci.impl.types :as t :refer [->constant]])" "sci analyzer types")
                        (str/replace #"#\?\@?\(:cljs\s*\[\[:require-macros[\s\S]*?\]\]\)|#\?\(:cljs\s*\(:require-macros[\s\S]*?\)\)" "")
                        (replace-exact "(gobj/set obj k v)" "(aset obj k v)" "sci analyzer aset"))
                    "sci/impl/test.cljc"
                    (-> s
                        (replace-exact "#?(:cljs [goog.object :as gobj])" "" "sci test gobj")
                        (str/replace #"#\?\(:cljs\s*\(:require-macros[\s\S]*?\)\)" ""))
                    ;; default sci file with :require-macros
                    (-> s
                        (str/replace #"#\?\(:cljs\s*\(:require-macros[\s\S]*?\)\)" "")
                        (str/replace #"#\?\@?\(:cljs\s*\[\(:require-macros[\s\S]*?\)\]\)" "")))]
            (if (str/ends-with? rel ".cljc")
              (write-cljc! "org.babashka--sci" rel p)
              (write-lcljs! (cljs->lcljs-path rel) p))))))

    ;; --- zprint/zprint 1.2.9 ---
    (let [zp-dir (fs/path vendor-dir "zprint--zprint")]
      (doseq [f (fs/glob zp-dir "**/*.cljc")
              :let [rel (str (fs/relativize zp-dir f))
                    s (slurp (str f))]]
        (when (re-find #":require-macros" s)
          (let [p (-> s
                      (str/replace #"(?s)#\?@\(:cljs \[\[:require-macros\s*\[.*?\]\]\]\)" "")
                      (str/replace #"(?s)#\?@\(:cljs \[\[:require-macros\s*\[.*?\]\s*\]\]\)" ""))
                p (if (str/includes? p "#?@(:clj [[zprint.macros")
                    (str/replace p "#?@(:clj [[zprint.macros" "#?@(:lcljs [[zprint.macros")
                    p)
                p (if (= rel "zprint/spec.cljc")
                    (replace-exact p
                                   "(:require"
                                   "(:require\n   [zprint.smacros :refer [only-keys]]"
                                   "zprint spec req")
                    p)]
            (when (str/includes? p ":require-macros")
              (when (re-find #"\(:require-macros(?:\s|\[)" p)
                (throw (ex-info "Leftover :require-macros in zprint" {:file rel}))))
            (write-cljc! "zprint--zprint" rel p)))))

    ;; --- better-cond/better-cond 2.1.4 ---
    ;; Drop clojure.core.specs.alpha / clojure.spec.alpha macro-arg specs so light-cljs
    ;; expands defnc/defnc- without JVM spec namespaces; behavior matches upstream.
    (let [bc (str/replace (vpath "better-cond--better-cond" "better_cond/core.cljc") "\r\n" "\n")
          bc-lcljs (-> bc
                       (replace-exact "#?(:cljs (:require-macros [better-cond.core :refer [cond when-let if-let when-some if-some defnc defnc-]]))"
                                      "" "better_cond rm")
                       (replace-exact "  (:require [clojure.core.specs.alpha]\n            [clojure.spec.alpha :as spec])\n"
                                      "" "better_cond spec req")
                       (splice-range "(defmacro defnc " "(spec/fdef defnc-"
                                     (str "(defn- wrap-cond-body [form]\n"
                                          "  (if (and (seq? form) (vector? (first form)))\n"
                                          "    (let [[args & body] form]\n"
                                          "      (if (and (> (count body) 1) (map? (first body)))\n"
                                          "        `(~args ~(first body) (better-cond.core/cond ~@(rest body)))\n"
                                          "        `(~args (better-cond.core/cond ~@body))))\n"
                                          "    form))\n\n"
                                          "(defn- expand-defnc [def-sym defn-args]\n"
                                          "  (let [[nm & more] defn-args\n"
                                          "        [doc more] (if (string? (first more)) [(first more) (rest more)] [nil more])\n"
                                          "        [attr more] (if (map? (first more)) [(first more) (rest more)] [nil more])\n"
                                          "        head (cond-> [def-sym nm] doc (conj doc) attr (conj attr))\n"
                                          "        tails (if (vector? (first more))\n"
                                          "                (wrap-cond-body more)\n"
                                          "                (map wrap-cond-body more))]\n"
                                          "    (apply list (concat head tails))))\n\n"
                                          "(defmacro defnc \"defn with implicit cond\" [& defn-args]\n"
                                          "  (expand-defnc 'clojure.core/defn defn-args))\n\n"
                                          "(defmacro defnc- \"defn- with implicit cond\" [& defn-args]\n"
                                          "  (expand-defnc 'clojure.core/defn- defn-args))\n\n")))]
      (write-cljc! "better-cond--better-cond" "better_cond/core.cljc"
                   (replace-exact bc-lcljs "(spec/fdef defnc-\n           :args ::defn-args\n           :ret any?)" "" "better_cond fdef-")))

    ;; --- instaparse/instaparse 1.4.12 (matches benchmarks/logseq/namespaces.bb) ---
    (write-cljc! "instaparse--instaparse" "instaparse/macros.cljc"
                 (read-jar-entry (jars 'instaparse/instaparse) "instaparse/macros.clj"))
    (doseq [path ["instaparse/core.cljc" "instaparse/abnf.cljc" "instaparse/gll.cljc" "instaparse/repeat.cljc" "instaparse/combinators.cljc"]]
      (let [s (str/replace (vpath "instaparse--instaparse" path) "\r\n" "\n")
            p (case path
                "instaparse/core.cljc"
                (-> s
                    (replace-exact "  (#?(:clj :require :cljs :require-macros)\n    [instaparse.macros :refer [defclone\n                               set-global-var!]])\n  (:require "
                                   "  (:require [instaparse.macros :refer [defclone set-global-var!]]\n            "
                                   "instaparse core rm")
                    (str/replace #"(?s)\(:require-macros\s*\[[^\]]+\]\)" "")
                    (str/replace #"#\?\(:cljs\s*\(:require-macros\s*\[[^\]]+\]\)\)" "")
                    (str/replace "#?(:clj\n   (defmacro defparser" "#?(:lcljs\n   (defmacro defparser")
                    (replace-exact "`(merge (c/regexp ~(str (:regexp form)))"
                                   "`(merge (c/regexp ~(let [s (.-source (:regexp form))] (if (.startsWith s \"^\") (subs s 1) s)))"
                                   "instaparse core regexp source"))
                "instaparse/abnf.cljc"
                (-> s
                    (replace-exact "            #?(:cljs [goog.string.format])\n" "" "instaparse abnf fmt")
                    (replace-exact "  #?(:cljs (:require-macros [instaparse.abnf :refer [precompile-cljs-grammar]])))" ")" "instaparse abnf rm")
                    (str/replace "#?(:clj\n   (defmacro precompile-cljs-grammar" "#?(:lcljs\n   (defmacro precompile-cljs-grammar")
                    (replace-exact "`(merge (regexp ~(str (:regexp form)))"
                                   "`(merge (regexp ~(let [s (.-source (:regexp form))] (if (.startsWith s \"^\") (subs s 1) s)))"
                                   "instaparse abnf regexp source"))
                "instaparse/gll.cljc"
                (-> s
                    (replace-exact "    ;; Unicode utilities for char-range\n    #?(:cljs\n       [goog.i18n.uChar :as u]))" ")" "instaparse gll uchar req")
                    (replace-exact "  #?(:cljs\n     (:use-macros\n       [instaparse.gll :only\n        [log profile dprintln dpprint success\n         attach-diagnostic-meta trace-or-false]])))" ")" "instaparse gll um")
                    (replace-exact "(u/getCodePointAround text (int index))"
                                   "(let [i (int index) c (.charCodeAt text i)] (if (and (>= c 0xDC00) (<= c 0xDFFF) (> i 0)) (.codePointAt text (dec i)) (.codePointAt text i)))"
                                   "instaparse gll cp")
                    (replace-exact "(u/fromCharCode code-point)" "(js/String.fromCodePoint code-point)" "instaparse gll fromcp")
                    (str/replace "#?(:clj (do\n\n(defonce PRINT" "#?(:lcljs (do\n\n(defonce PRINT")
                    (str/replace "#?(:clj\n   (defmacro success" "#?(:lcljs\n   (defmacro success"))
                "instaparse/repeat.cljc"
                (-> s
                    (replace-exact "[instaparse.gll :as gll\n             #?@(:clj [:refer [profile]])]"
                                   "[instaparse.gll :as gll :refer [profile]]"
                                   "instaparse repeat req")
                    (replace-exact "  #?(:cljs\n     (:require-macros [instaparse.gll :refer [profile]])))" ")" "instaparse repeat rm"))
                "instaparse/combinators.cljc"
                (replace-exact s
                               "  #?(:clj (:use instaparse.macros)\n     :cljs (:require-macros\n            [instaparse.macros :refer [defclone]]))"
                               "  (:require [instaparse.macros :refer [defclone]])"
                               "instaparse combinators rm"))]
        (write-cljc! "instaparse--instaparse" path p)))

    ;; --- dartclojure (immutable jar) ---
    ;; defparser precompiles a literal string, but emits (parser <form> ...)
    ;; for an expression. Keep the nested macro call, as in the CLJS source,
    ;; so both bundles construct the parser at module initialization.
    (let [bnf (read-jar-entry (jars 'org.clojars.liverm0r/dartclojure) "widget-parser.bnf")]
      (write-cljc! "org.clojars.liverm0r--dartclojure" "dumch/parse.cljc"
                    (-> (vpath "org.clojars.liverm0r--dartclojure" "dumch/parse.cljc")
                        (replace-exact "[dumch.util :refer [ws nl maps mapn mapcats mapcatn]]\n    #?(:cljs [dumch.util :refer-macros [inline-resource]])"
                                       "[dumch.util :refer [ws nl maps mapn mapcats mapcatn inline-resource]]"
                                       "dartclojure resource macro")
                        (replace-exact "#?(:clj [instaparse.core :as insta :refer [defparser]]\n       :cljs [instaparse.core :as insta :refer-macros [defparser]])"
                                       "[instaparse.core :as insta :refer [defparser]]"
                                       "dartclojure parse rm2")))
      (write-cljc! "org.clojars.liverm0r--dartclojure" "dumch/util.cljc"
                    (-> (vpath "org.clojars.liverm0r--dartclojure" "dumch/util.cljc")
                        (replace-exact "#?(:cljs (:require-macros [dumch.util]))" "" "dartclojure util rm")
                        (replace-exact "(slurp (clojure.java.io/resource resource-path))"
                                       (str "(if (= resource-path \"widget-parser.bnf\")\n"
                                            "       " (pr-str bnf) "\n"
                                            "       (throw (js/Error. (str \"Unknown resource: \" resource-path))))")
                                       "dartclojure pinned resource")
                        (replace-exact "#?(:clj\n   (defmacro inline-resource" "#?(:lcljs\n   (defmacro inline-resource"
                                       "dartclojure inline-resource"))))

    ;; --- vvvvalvalval/supdate 0.2.3 ---
    (write-cljc! "vvvvalvalval--supdate" "vvvvalvalval/supdate/api.cljc"
                  (replace-exact (vpath "vvvvalvalval--supdate" "vvvvalvalval/supdate/api.cljc")
                                 "#?(:cljs (:require-macros vvvvalvalval.supdate.api))" "" "supdate rm"))

    ;; --- camel-snake-kebab/camel-snake-kebab 0.4.3 ---
    (write-cljc! "camel-snake-kebab--camel-snake-kebab" "camel_snake_kebab/internals/macros.cljc"
                  (-> (vpath "camel-snake-kebab--camel-snake-kebab" "camel_snake_kebab/internals/macros.cljc")
                      (replace-exact "(:require [camel-snake-kebab.internals.alter-name"
                                     "(:require #?(:lcljs [clojure.string])\n            [camel-snake-kebab.internals.alter-name"
                                     "csk macros clojure.string")
                      (replace-exact "#?(:cljs\n   (defn resolve [sym]"
                                     "#?(:lcljs\n   (defn resolve [sym]\n     (case (str sym)\n       \"clojure.string/capitalize\" clojure.string/capitalize\n       \"clojure.string/lower-case\" clojure.string/lower-case\n       \"clojure.string/upper-case\" clojure.string/upper-case\n       \"camel-snake-kebab.internals.misc/capitalize-http-header\" camel-snake-kebab.internals.misc/capitalize-http-header\n       (throw (ex-info \"Unknown case converter\" {:symbol sym}))))\n   :cljs\n   (defn resolve [sym]"
                                     "csk macros resolve")))
    (write-cljc! "camel-snake-kebab--camel-snake-kebab" "camel_snake_kebab/core.cljc"
                  (-> (vpath "camel-snake-kebab--camel-snake-kebab" "camel_snake_kebab/core.cljc")
                      (replace-exact "#?(:cljs (:require-macros [camel-snake-kebab.internals.macros :refer [defconversion]]))" "" "csk rm")
                      (replace-exact "#?(:clj [camel-snake-kebab.internals.macros :refer [defconversion]]\n               :cljs [camel-snake-kebab.internals.alter-name])"
                                     "[camel-snake-kebab.internals.macros :refer [defconversion]]\n            [camel-snake-kebab.internals.alter-name]"
                                     "csk macros")))

    ;; --- no.cjohansen/replicant 2026.07.1 ---
    (let [rep-dir (fs/path vendor-dir "no.cjohansen--replicant")]
      (doseq [f (fs/glob rep-dir "**/*.{cljc,cljs}")
              :let [rel (str (fs/relativize rep-dir f))
                    s (slurp (str f))]]
        (when (re-find #":require-macros" s)
          (let [p (case rel
                    "replicant/env.cljc"
                    "(ns ^:no-doc replicant.env)\n\n(defmacro with-dev-key [hiccup _k] hiccup)\n"
                    (-> s
                        (str/replace #"(?s)#\?\(:cljs\s*\(:require-macros\s*\[?[^\)\]]+\]?\)?\)" "")
                        (str/replace #"(?s)#\?\(:cljs\s*\(:require-macros\s+[^\)]+\)\)" "")))]
            (if (str/ends-with? rel ".cljc")
              (write-cljc! "no.cjohansen--replicant" rel p)
              (write-lcljs! (cljs->lcljs-path rel) p))))))

    ;; --- com.lambdaisland/garden 1.10.609 ---
    (write-cljc! "com.lambdaisland--garden" "garden/util.cljc"
                  (-> (vpath "com.lambdaisland--garden" "garden/util.cljc")
                      (replace-exact "#?@(:cljs\n       [[goog.string]\n        [goog.string.format]])" fmt-req "garden util req")
                      (replace-exact "(apply goog.string/format fmt args)" "(apply calva-fmt/format fmt args)" "garden util fmt")))
    (write-lcljs! "garden/def.lcljs"
                  (replace-exact (read-jar-entry (jars 'com.lambdaisland/garden) "garden/def.clj")
                                 "  (:import garden.types.CSSFunction\n           garden.types.CSSAtRule))"
                                 ")"
                                 "garden def.clj"))
    (write-cljc! "com.lambdaisland--garden" "garden/units.cljc"
                  (-> (vpath "com.lambdaisland--garden" "garden/units.cljc")
                      (replace-exact "       (:require-macros\n        [garden.units :refer [defunit]])]))" "]))" "garden units rm")
                      (replace-exact "#?(:clj\n   (defmacro defunit" "#?(:lcljs\n   (defmacro defunit" "garden units macro")))
    (write-cljc! "com.lambdaisland--garden" "garden/selectors.cljc"
                  (-> (vpath "com.lambdaisland--garden" "garden/selectors.cljc")
                      (replace-exact "  #?(:cljs\n     (:require-macros\n      [garden.selectors :refer [defselector\n                                defid\n                                defpseudoclass\n                                defpseudoelement\n                                gen-type-selector-defs\n                                gen-pseudo-class-defs]])))" ")" "garden selectors rm")
                      (str/replace "#?(:clj\n   (defmacro " "#?(:lcljs\n   (defmacro ")
                      (replace-exact "#?(:clj\n   (defn- gen-pseudo-class-def" "#?(:lcljs\n   (defn- gen-pseudo-class-def" "garden sel helper")
                      ;; Workaround for light-cljs Error: macroexpand service is not installed inside defmacro.
                      (replace-exact "(let [[_ sym v] (macroexpand `(def ~sym (selector ~strval)))\n            sym (vary-meta sym assoc :arglists `'([~'& ~'selectors]))]\n        `(def ~sym ~v))"
                                     "`(def ~(vary-meta sym assoc :arglists `'([~'& ~'selectors])) (selector ~strval))"
                                     "garden defselector macroexpand")
                      (replace-exact "(let [fn1 (macroexpand `(fn ~fn-tail))\n             arglists (clojure.core/map clojure.core/first (rest fn1))\n             [_ sym fn2] (macroexpand\n                          `(defn ~sym [& args#]\n                             (let [v# (apply ~fn1 args#)\n                                   v# (if (selector? v#)\n                                        (css-selector v#)\n                                        v#)]\n                               (selector (str \\: ~(name sym) \"(\" v# \")\")))))\n             sym (vary-meta sym assoc :arglists `'~arglists)]\n         `(def ~sym ~fn2))"
                                     "(let [fn1 (if (vector? (clojure.core/first fn-tail)) (list 'fn fn-tail) (cons 'fn fn-tail))\n             arglists (if (vector? (clojure.core/first fn-tail)) (list (clojure.core/first fn-tail)) (clojure.core/map clojure.core/first fn-tail))\n             sym (vary-meta sym assoc :arglists `'~arglists)]\n         `(def ~sym (fn [& args#]\n                      (let [v# (apply ~fn1 args#)\n                            v# (if (selector? v#)\n                                 (css-selector v#)\n                                 v#)]\n                        (selector (str \\: ~(name sym) \"(\" v# \")\"))))))"
                                     "garden defpseudoclass macroexpand")))
    (write-cljc! "com.lambdaisland--garden" "garden/compiler.cljc"
                  (replace-exact (vpath "com.lambdaisland--garden" "garden/compiler.cljc")
                                 "  #?(:cljs\n     (:require-macros\n      [garden.compiler :refer [with-media-query-context with-selector-context]]))"
                                 "" "garden compiler rm"))
    (write-cljc! "com.lambdaisland--garden" "garden/color.cljc"
                  (-> (vpath "com.lambdaisland--garden" "garden/color.cljc")
                      (replace-exact "  #?(:cljs\n     (:require-macros\n      [garden.color :refer [defcolor-operation]]))" "" "garden color rm")
                      (replace-exact "#?(:clj\n   (defmacro ^:private defcolor-operation" "#?(:lcljs\n   (defmacro ^:private defcolor-operation" "garden color macro")))

    ;; --- tortue/spy 2.15.0 ---
    (write-cljc! "tortue--spy" "spy/test.cljc"
                  (-> (vpath "tortue--spy" "spy/test.cljc")
                      (replace-exact "#?(:clj (:require [clojure.test :as t]))" "(:require [cljs.test :as t])" "spy test req")
                      (replace-exact "#?(:clj\n   (do" "#?(:lcljs\n   (do" "spy test macros")))
    (let [spy-cljs-clj (read-jar-entry (jars 'tortue/spy) "spy/test/cljs.clj")
          spy-assert-methods (-> spy-cljs-clj
                                 (replace-exact "(ns spy.test.cljs\n  (:require [cljs.test :as t]\n            [spy.test :refer [assert-called-n-times\n                              assert-not-called\n                              assert-called-once\n                              assert-called-with-args\n                              assert-call-matching]]))"
                                                "" "spy test/cljs ns"))]
      (write-cljc! "tortue--spy" "spy/core.cljc"
                    (-> (vpath "tortue--spy" "spy/core.cljc")
                        (replace-exact "#?(:cljs (:require-macros [spy.test.cljs]))" "" "spy core rm")
                        (replace-exact "(:require [spy.test])"
                                       "(:require [cljs.test :as t]\n            [spy.test :refer [assert-called-n-times assert-not-called assert-called-once assert-called-with-args assert-call-matching]])"
                                       "spy core req")
                        (str "\n" spy-assert-methods "\n"))))

    ;; --- cljs.spec.alpha, cljs.spec.gen.alpha, cljs.tagged-literals (from pinned clojurescript 1.12.145) ---
    (write-lcljs! "cljs/spec/alpha.lcljs"
                  (port-cljs-spec (read-jar-entry cljs-jar "cljs/spec/alpha.cljc")
                                  (read-jar-entry cljs-jar "cljs/spec/alpha.cljs")))
    (write-lcljs! "cljs/spec/gen/alpha.lcljs"
                  (port-cljs-spec-gen (read-jar-entry cljs-jar "cljs/spec/gen/alpha.cljc")
                                      (read-jar-entry cljs-jar "cljs/spec/gen/alpha.cljs")))
    (write-override! overrides-dir "cljs/tagged_literals.cljc"
                     (read-jar-entry cljs-jar "cljs/tagged_literals.cljc"))

    ;; --- nubank/matcher-combinators 3.9.1 ---
    (write-cljc! "nubank--matcher-combinators" "matcher_combinators/core.cljc"
                  (-> (vpath "nubank--matcher-combinators" "matcher_combinators/core.cljc")
                      (replace-exact ":cljs (instance? goog.Uri x)" ":lcljs false :cljs (instance? goog.Uri x)" "mc core uri")))
    (write-cljc! "nubank--matcher-combinators" "matcher_combinators/parser.cljc"
                  (-> (vpath "nubank--matcher-combinators" "matcher_combinators/parser.cljc")
                      (replace-exact "#?(:cljs (:import goog.Uri)" "#?@(:lcljs [] :cljs [(:import goog.Uri)]" "mc parser import")
                      (replace-exact "  goog.Uri\n  (-match [this actual]\n    (core/match (matchers/cljs-uri this) actual))\n  (-matcher-for\n    ([_this] matchers/cljs-uri)\n    ([this t->m] (matchers/lookup-matcher this t->m)))\n"
                                     "" "mc parser goog.Uri")))
    (write-cljc! "nubank--matcher-combinators" "matcher_combinators/cljs_test.cljc"
                  (-> (vpath "nubank--matcher-combinators" "matcher_combinators/cljs_test.cljc")
                      (replace-exact "#?(:cljs\n     (:require-macros [matcher-combinators.cljs-test]))" "" "mc cljs_test rm")
                      (replace-exact "[cljs.test :as t :refer-macros [deftest is]]" "[cljs.test :as t :refer [deftest is]]" "mc cljs_test t")
                      (replace-exact "#?(:clj (do" "#?(:lcljs (do" "mc cljs_test macros")))
    (write-cljc! "nubank--matcher-combinators" "matcher_combinators/test.cljc"
                  (-> (vpath "nubank--matcher-combinators" "matcher_combinators/test.cljc")
                      (replace-exact "#?(:cljs [cljs.test    :as t :refer-macros [is are deftest testing]]"
                                     "#?(:lcljs [cljs.test   :as t :refer [is are deftest testing]]\n       :cljs [cljs.test    :as t :refer-macros [is are deftest testing]]"
                                     "mc test refer")))))

(defn stage! [cache dest fetch?]
  (when (fs/exists? dest {:nofollow-links true})
    (throw (ex-info "Destination already exists; refusing to overwrite" {:dest (str dest)})))
  (let [calva-arc (ensure-archive! cache (:calva inputs) fetch? "calva")
        dc-jar (ensure-archive! cache (:dartclojure inputs) fetch? "dartclojure")
        cljs-jar (ensure-archive! cache (:clojurescript inputs) fetch? "clojurescript")
        jars (into {}
                   (for [[coord info] (assoc (:libraries inputs)
                                             (:coord (:dartclojure inputs)) (:dartclojure inputs))]
                     [coord (if (= coord (:coord (:dartclojure inputs)))
                              dc-jar
                              (ensure-archive! cache info fetch? (str coord)))]))
        nm-dir (ensure-npm! cache fetch?)
        work (fs/create-temp-dir {:dir (fs/parent dest) :prefix ".calva-stage-"})
        unpack (fs/path work "unpack")
        calva-root (fs/path unpack (str "calva-" (:commit (:calva inputs))))
        shadow-dir (fs/path work "shadow")
        light-dir (fs/path work "light")]
    (try
      (extract-tar-gz! calva-arc unpack)
      (when-not (fs/directory? (fs/path calva-root "src/cljs-lib"))
        (throw (ex-info "Unexpected Calva tarball layout" {:calva-root (str calva-root)})))
      (let [upstream-shadow (edn/read-string (slurp (str (fs/path calva-root "shadow-cljs.edn"))))
            exports (get-in upstream-shadow [:builds :calva-lib :exports])]
        (when-not (seq exports)
          (throw (ex-info "No :exports found in upstream shadow-cljs.edn" {})))

        ;; ---- shadow-dir ----
        (fs/create-dirs (fs/path shadow-dir "src"))
        (fs/copy-tree (fs/path calva-root "src/cljs-lib") (fs/path shadow-dir "src/cljs-lib"))
        (let [dc-root (fs/path shadow-dir "vendor/dartclojure")]
          (extract-jar-entries! dc-jar (fs/path dc-root "src") #(str/starts-with? % "dumch/"))
          (extract-jar-entries! dc-jar (fs/path dc-root "resources") #(= % "widget-parser.bnf"))
          (spit (str (fs/path dc-root "deps.edn"))
                (pr-str {:paths ["src" "resources"]
                         :deps {'better-cond/better-cond {:mvn/version "2.1.4"}
                                'org.clojure/tools.cli {:mvn/version "1.0.206"}
                                'rewrite-clj/rewrite-clj {:mvn/version "1.1.47"}
                                'instaparse/instaparse {:mvn/version "1.4.12"}
                                'zprint/zprint {:mvn/version "1.2.7"}}})))
        (spit (str (fs/path shadow-dir "deps.edn"))
              (pr-str {:deps {'org.clojure/clojure {:mvn/version "1.12.4"}
                              'org.clojure/clojurescript {:mvn/version "1.12.145"}
                              'rewrite-clj/rewrite-clj {:mvn/version "1.3.59"}
                              'zprint/zprint {:mvn/version "1.2.9" :exclusions ['rewrite-clj/rewrite-clj]}
                              'dev.weavejester/cljfmt {:mvn/version "0.16.4" :exclusions ['rewrite-clj/rewrite-clj]}
                              'thheller/shadow-cljs {:mvn/version (:shadow-cljs-version inputs)}
                              'org.clojars.liverm0r/dartclojure {:local/root "vendor/dartclojure"}
                              'vvvvalvalval/supdate {:mvn/version "0.2.3"}
                              'camel-snake-kebab/camel-snake-kebab {:mvn/version "0.4.3"}
                              'no.cjohansen/replicant {:mvn/version "2026.07.1"}
                              'com.lambdaisland/garden {:mvn/version "1.10.609"}}
                       :aliases {:shadow {:extra-deps {'tortue/spy {:mvn/version "2.15.0"}
                                                       'nubank/matcher-combinators {:mvn/version "3.9.1"}
                                                       'no.cjohansen/lookup {:mvn/version "2026.07.1"}}
                                          :jvm-opts ["-Xmx4g"]
                                          :main-opts ["-m" "shadow.cljs.devtools.cli"]}
                                 :test {:extra-deps {'tortue/spy {:mvn/version "2.15.0"}
                                                     'nubank/matcher-combinators {:mvn/version "3.9.1"}
                                                     'no.cjohansen/lookup {:mvn/version "2026.07.1"}}}}
                       :paths ["src/cljs-lib/src" "src/cljs-lib/test"]}))
        (spit (str (fs/path shadow-dir "shadow-cljs.edn"))
              (pr-str {:deps true
                       :builds {:calva-lib {:target :node-library
                                            :output-to "out/release/cljs-lib.js"
                                            :dev {:output-to "out/dev/cljs-lib.js"}
                                            :exports exports
                                            :compiler-options {:source-map false :pseudo-names false}}
                                :test {:target :node-test
                                       :output-to "out/test/cljs-lib-tests.js"
                                       :ns-regexp "-test$"
                                       :autorun false
                                       :closure-defines {(symbol "calva.trail/enabled?") false}
                                       :compiler-options {:source-map false}}}}))
        (when (fs/exists? nm-dir)
          (Files/createSymbolicLink (fs/path shadow-dir "node_modules") (fs/real-path nm-dir)
                                    (make-array java.nio.file.attribute.FileAttribute 0)))

        ;; ---- light-dir ----
        (fs/create-dirs (fs/path light-dir "src"))
        (fs/copy-tree (fs/path calva-root "src/cljs-lib") (fs/path light-dir "src/cljs-lib"))
        (let [vendor-dir (fs/path light-dir "vendor")
              overrides-dir (fs/path light-dir "overrides")
              vendor-roots (atom [])]
          (doseq [[coord jar] (sort-by (comp str key) jars)
                  :let [dir-name (str (namespace coord) "--" (name coord))
                        vdir (fs/path vendor-dir dir-name)]]
            (extract-jar-entries! jar vdir
                                  (fn [n]
                                    (and (not (re-find #"^(META-INF|clj-kondo)" n))
                                         (re-find #"\.(cljs|cljc|clj|bnf)$" n))))
            (swap! vendor-roots conj (str "vendor/" dir-name)))
          (patch-calva-overrides! (fs/path light-dir "src/cljs-lib/src")
                                  (fs/path light-dir "src/cljs-lib/test")
                                  overrides-dir)
          (patch-vendor-overrides! vendor-dir jars cljs-jar overrides-dir)
          (spit (str (fs/path light-dir "light-cljs.edn"))
                (ednp {:source-paths (into ["overrides" "src/cljs-lib/src" "src/cljs-lib/test"]
                                             (sort @vendor-roots))
                         :builds {:calva-lib {:target :esm
                                              :output-dir "out/release"
                                              :dev {:output-dir "out/dev"}
                                              :modules {:main {:exports exports}}
                                              :compiler-options {:pseudo-names false}}
                                  :test {:target :node-test
                                         :output-dir "out/test"
                                         :ns-regexp "-test$"
                                         :autorun false
                                         :release {:closure-defines {(symbol "calva.trail/enabled?") false}}}}})))
        (when (fs/exists? nm-dir)
          (Files/createSymbolicLink (fs/path light-dir "node_modules") (fs/real-path nm-dir)
                                    (make-array java.nio.file.attribute.FileAttribute 0)))

        ;; ---- manifest.edn ----
        (spit (str (fs/path work "manifest.edn"))
              (pr-str {:app :calva
                       :name "Calva"
                       :upstream {:repo (:repo (:calva inputs))
                                  :commit (:commit (:calva inputs))
                                  :sha256 (:sha256 (:calva inputs))}
                       :light {:dir "light"
                               :build :calva-lib
                               :dev-supported? true
                               :output-dir "out/release"
                               :dev-output-dir "out/dev"
                               :leaf-file "src/cljs-lib/src/calva/repl/webview/greeting.cljs"
                               :leaf-edit {:find ":heading \"This is the Calva REPL Output view.\""
                                           :template ":heading \"This is the Calva REPL Output view. [%d]\""}
                               :verify-js :esm
                               :test-build :test
                               :test-cmd ["node" "out/test/light-cljs.test-runner.js"]}
                       :shadow {:dir "shadow"
                                :build :calva-lib
                                :cmd ["clojure" "-M:shadow"]
                                :dev-supported? true
                                :output-path "out/release/cljs-lib.js"
                                :dev-output-path "out/dev/cljs-lib.js"
                                :leaf-file "src/cljs-lib/src/calva/repl/webview/greeting.cljs"
                                :leaf-edit {:find ":heading \"This is the Calva REPL Output view.\""
                                            :template ":heading \"This is the Calva REPL Output view. [%d]\""}
                                :verify-js :script
                                :test-build :test
                                :test-cmd ["node" "out/test/cljs-lib-tests.js"]}
                       :bench {:kind :node-harness
                               :harness "benchmarks/oss-apps/calva/bench.mjs"
                               :build-id "calva-lib"
                               :light-out "out/release/calva.repl.input.evaluate.js"
                               :shadow-out "out/release/cljs-lib.js"
                               :scenarios ["pretty-print" "format-text" "dart2clj" "parse-forms" "html2hiccup"]}
                       :fairness {:single-bundle? true
                                  :source-maps? false
                                  :external-js? true
                                  :elide-asserts? true
                                  :pseudo-names? false
                                  :shadow-cljs-version (:shadow-cljs-version inputs)
                                  :notes ["dartclojure pinned to immutable snapshot 0.2.23-20230930.231403-1 on both compilers via :local/root / vendored sources"
                                          "Exact same 76 :exports from upstream shadow-cljs.edn :calva-lib"
                                          "Runtime npm deps (13 pinned packages matching package-lock.json) symlinked via node_modules for Node execution of :calva-lib and :test"
                                          "JVM-only deps (tools.cli, diffutils, text-diff, sci.impl.reflector, sci.impl.types, resources-optimizer-maven-plugin) omitted from light-cljs vendor roots; sci and cljs.spec.alpha (from pinned clojurescript 1.12.145) are faithfully ported (not stubbed)"
                                          "Both bundles construct the Dart parser at module load. The light-cljs inline-resource macro returns the pinned widget-parser.bnf text."
                                          "cljfmt static EDN resource tables are inlined in light-cljs vendor sources"
                                          "Workarounds for remaining light-cljs gaps (see README.md): CJS :default imports for parinfer/vscode-oniguruma/vscode-textmate, garden.selectors macroexpand removal, csk resolve lookup table, sci cljs.analyzer.api guards"]}}))

        ;; Clean unpack dir before atomic move
        (fs/delete-tree unpack)
        (when fetch?
          (println "Warming shadow-cljs Maven deps...")
          (p/shell {:dir (str shadow-dir)} "clojure" "-P" "-M:shadow"))
        (Files/move work dest (make-array CopyOption 0))
        (println (str "Staged Calva at " dest)))
      (catch Throwable t
      (when (fs/exists? work)
        (fs/delete-tree work))
      (throw t)))))

(let [[cache dest & opts] *command-line-args*]
  (when-not (and cache dest
                 (every? #{"--fetch"} opts)
                 (<= (count opts) 1))
    (binding [*out* *err*]
      (println "Usage: bb benchmarks/oss-apps/calva/stage.bb CACHE DEST [--fetch]"))
    (System/exit 2))
  (let [cache-path (fs/canonicalize cache)
        dest-abs (fs/absolutize dest)
        _ (fs/create-dirs (fs/parent dest-abs))
        dest-path (fs/path (fs/real-path (fs/parent dest-abs)) (fs/file-name dest-abs))]
    (stage! cache-path dest-path (boolean (some #{"--fetch"} opts)))))
