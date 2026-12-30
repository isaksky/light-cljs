#!/usr/bin/env bb
;; Usage: bb benchmarks/oss-apps/athens/stage.bb CACHE DEST [--fetch]
;; Offline by default. --fetch downloads only missing pinned archives into CACHE
;; and verifies every SHA-256 before extraction. Refuses to overwrite DEST.
(ns athens.stage
  (:require [babashka.fs :as fs]
            [babashka.process :as p]
            [clojure.edn :as edn]
            [clojure.string :as str]
            [edamame.core :as reader]
            [rewrite-clj.node :as n]
            [rewrite-clj.parser :as parser])
  (:import [java.io File]
           [java.nio.file CopyOption Files]
           [java.security MessageDigest]
           [java.util.zip ZipFile]))

(def here (fs/parent (fs/absolutize *file*)))
(def shims-dir (fs/path here "shims"))
(def bench-src (fs/path here "bench/athens/bench.cljs"))
(def lock (edn/read-string (slurp (fs/file here "inputs.edn"))))

(defn check [ok msg data]
  (when-not ok (throw (ex-info msg data))))

(defn sha256-bytes [bytes]
  (format "%064x" (BigInteger. 1 (.digest (MessageDigest/getInstance "SHA-256") bytes))))

(defn verify-bytes! [bytes expected label]
  (let [actual (sha256-bytes bytes)]
    (check (= expected actual) "SHA-256 mismatch" {:label label :expected expected :actual actual})
    bytes))

(defn verify-file! [path expected]
  (check (and (fs/regular-file? path) (not (fs/sym-link? path)))
         "Missing or invalid archive" {:path (str path)})
  (verify-bytes! (fs/read-all-bytes path) expected (str path))
  path)

(defn id-name [sym]
  (str (namespace sym) "--" (name sym)))

(defn fetch-or-verify! [cache fetch? file {:keys [url sha256]}]
  (when (and fetch? (not (fs/exists? file)))
    (fs/create-dirs (fs/parent file))
    (let [tmp (fs/create-temp-file {:dir (fs/parent file)})]
      (try
        (println "Fetching" url)
        (p/shell "curl" "-qgfsS" "--proto" "=https" "--max-time" "120" "--retry" "2"
                 "--max-filesize" "100000000" "-o" (str tmp) "--" url)
        (verify-file! tmp sha256)
        (fs/move tmp file)
        (finally (fs/delete-if-exists tmp)))))
  (verify-file! file sha256))

(def tar
  (let [t (or (fs/which "bsdtar") (fs/which "tar"))]
    (check (and t (str/includes? (:out (p/shell {:out :string} (str t) "--version")) "bsdtar"))
           "Install bsdtar (libarchive)" {})
    (str t)))

(defn extract-upstream! [tarball version dest]
  (fs/create-dirs dest)
  (let [prefix (str "athens-" version "/")]
    (p/shell tar "-xzf" (str tarball) "-C" (str dest) "--strip-components=1"
             (str prefix "src/cljs")
             (str prefix "src/cljc")
             (str prefix "src/js")
             (str prefix "LICENSE")
             (str prefix "deps.edn")
             (str prefix "shadow-cljs.edn")
             (str prefix "package.json"))))

(defn extract-jar! [jar dest keep?]
  (fs/create-dirs dest)
  (with-open [z (ZipFile. (str jar))]
    (doseq [e (enumeration-seq (.entries z))
            :when (not (.isDirectory e))
            :let [name (.getName e)]
            :when (and (not (re-find #"(^/|//|(^|/)\.{1,2}(/|$))" name))
                       (keep? name))]
      (let [target (fs/path dest name)]
        (fs/create-dirs (fs/parent target))
        (with-open [in (.getInputStream z e)]
          (fs/write-bytes target (.readAllBytes in)))))))

(defn component-requires [src-root]
  (let [files (concat (fs/glob (fs/path src-root "src/cljs") "**.{cljs,cljc}")
                      (fs/glob (fs/path src-root "src/cljc") "**.{cljs,cljc}"))]
    (->> files
         (mapcat #(re-seq #"\[\s*\"(/components/[^\"]+)\"" (slurp (str %))))
         (map second)
         distinct
         sort
         vec)))

(defn write-component-stubs! [gen-dir comps]
  (doseq [c comps
          :let [target (fs/path gen-dir (str (subs c 1) ".js"))]]
    (fs/create-dirs (fs/parent target))
    (spit (str target) "// External component stub (upstream TypeScript/Babel build omitted).\nexport default {};\n")))

(defn edit-str
  ([s from to] (edit-str s from to nil))
  ([s from to expected]
   (let [re (if (string? from) (re-pattern (java.util.regex.Pattern/quote from)) from)
         hits (count (re-seq re s))]
     (when (some? expected)
       (check (= expected hits) "Unexpected edit count"
              {:pattern (str from) :expected expected :actual hits}))
     (str/replace s re (if (string? to) (constantly to) to)))))

(defn port-edit-file! [path f]
  (let [p (fs/path path)]
    (when (fs/regular-file? p)
      (let [orig (str/replace (slurp (str p)) "\r\n" "\n")
            updated (f orig)]
        (when (not= orig updated)
          (spit (str p) updated))))))

(defn cut [s start end]
  (let [a (str/index-of s start)
        b (if end (str/index-of s end) (count s))]
    (check (and a b (< a b)) "Missing marker" {:start start :end end})
    (subs s a b)))

(defn splice [s start end replacement]
  (let [a (str/index-of s start)
        b (str/index-of s end)]
    (check (and a b (< a b)) "Missing splice markers" {:start start :end end})
    (str (subs s 0 a) replacement (subs s b))))

(defn port-core-async! [root]
  (let [rd #(slurp (str (fs/path root "cljs/core" %)))
        macros (rd "async.clj")
        rt (rd "async.cljs")
        ioc (rd "async/impl/ioc_macros.clj")
        interop (rd "async/interop.clj")
        promise (subs interop (str/index-of interop "(defmacro <p!"))
        shim (rd "async/macros.clj")
        sup #(slurp (str (fs/path shims-dir "athens_port/async" %)))
        alts (cut rt "(defn ioc-alts!" "(defn mix")
        go (-> (cut macros "(defmacro go\n" "(defn do-alt")
               (splice "(-> (f#)" "]\n          (cljs.core.async.impl.ioc-helpers/run"
                       "(let [s# (f#)]\n                       (aset s# cljs.core.async.impl.ioc-helpers/USER-START-IDX c#)\n                       s#)")
               str/trimr)
        alt (-> (cut macros "(defmacro alt!" "(defmacro go-loop")
                (splice "block.\n\n  Each clause" "  [& clauses]" "block.\"\n")
                (edit-str "(do-alt 'alts!" "(ioc/do-alt 'cljs.core.async/alts!")
                str/trimr)
        go-loop (-> (subs macros (str/index-of macros "(defmacro go-loop"))
                    (edit-str "`(go (loop" "`(cljs.core.async/go (loop")
                    str/trimr)
        new-rt (-> rt
                   (splice "[goog.array" "(defn- fn-handler" "[cljs.core.async.impl.ioc-macros :as ioc]))\n\n")
                   (edit-str "(defn- random-array" (str (sup "shuffle.cljs") "\n(defn- random-array"))
                   (edit-str "garray/shuffle" "shuffle-array!")
                   (edit-str alts "")
                   (edit-str ";;;;;;; channel ops"
                             (str alts go "\n\n" alt "\n\n" go-loop "\n\n;;;;;;; channel ops")))
        inline-writes (fn [s]
                        (-> s
                            (edit-str "(defmacro aset-all!" "(defn- emit-aset-all")
                            (edit-str "`(let [~arr-sym" "`(let* [~arr-sym")
                            (edit-str ";; State monad stuff"
                                      "(defmacro aset-all! [arr & more]\n  (apply emit-aset-all arr more))\n\n;; State monad stuff")
                            (edit-str "`(aset-all! ~state-sym ~@results)" "(apply emit-aset-all state-sym results)")
                            (edit-str "(aset-all! ~state-sym ~EXCEPTION-FRAMES ("
                                      "~(emit-aset-all state-sym EXCEPTION-FRAMES `(")
                            (splice " ` (aset-all! ~state-sym" "]]\n              i)"
                                    "\n                     (emit-aset-all state-sym STATE-IDX handler-idx CURRENT-EXCEPTION nil)")
                            (edit-str "state-val-sym (gensym \"state_val_\")"
                                      "state-val-sym (gensym \"state_val_\")\n        state-machine-sym (gensym \"state_machine_\")\n        ex-sym (gensym \"ex_\")")
                            (edit-str "state-machine#" "~state-machine-sym")
                            (edit-str "ex#" "~ex-sym")
                            (splice "(aset-all! (make-array" "\n         ([~state-sym]"
                                    "~(emit-aset-all `(make-array ~state-arr-size)\n                             FN-IDX state-machine-sym\n                             STATE-IDX (:start-block machine)))")
                            (str/replace #"\(aset-all! ~state-sym\s+~STATE-IDX \(first \(aget ~state-sym ~EXCEPTION-FRAMES\)\)\)"
                                         "~(emit-aset-all state-sym STATE-IDX `(first (aget ~state-sym ~EXCEPTION-FRAMES)))")
                            (str/replace #"\(aset-all! ~state-sym\s+([^()]+)\)"
                                         (fn [[_ args]]
                                           (str "~(emit-aset-all state-sym "
                                                (-> args (str/replace #"\s+" " ") (str/replace "~" "")) ")")))))
        new-ioc (-> ioc
                    (splice "  (:require [clojure.pprint" "(def ^:const FN-IDX"
                            "  (:require [clojure.set :refer [intersection]]\n            [clojure.string :as str]\n            [light.build :as build]))\n\n")
                    (splice "(defn print-plan" "(defn set-block" "")
                    (edit-str "(list? assignee)" "(seq? assignee)")
                    (edit-str "(Exception." "(js/Error.")
                    (splice "(let [^clojure.lang.MultiFn" "(defn default-sexpr"
                            "(get-method sexpr-to-ssa x))\n\n")
                    (edit-str "(instance? JSValue x) :js-value"
                              "(array? x) :js-array\n                          (object? x) :js-object")
                    (splice "(defmethod -item-to-ssa :js-value" "(defmethod -item-to-ssa :set" "")
                    (edit-str "(:blocks machine)))))" "(sort-by key (:blocks machine))))))")
                    inline-writes
                    (splice "(defmethod sexpr-to-ssa 'fn*" "(defn terminate-custom" "")
                    (splice "(defn fixup-aliases" "(defmethod -item-to-ssa :default"
                            (str (cut macros "(defn do-alt" "(defmacro alt!")
                                 (edit-str promise "(defmacro <p!" "(defn- expand-promise") "\n"
                                 (sup "expand.cljs") "\n")))
        alias-ns (str "(ns clojure.core.async\n  "
                      (cut new-rt "(:refer-clojure" "\n    (:require")
                      "\n  (:require [cljs.core.async :as a]))\n\n"
                      (apply str (for [[_ f] (re-seq #"(?m)^\(defn (\S+)" new-rt)]
                                   (str "(def " f " a/" f ")\n")))
                      "\n" (sup "forward.cljs"))
        files {"cljs/core/async.cljs" new-rt
               "cljs/core/async/impl/ioc_macros.cljs" new-ioc
               "cljs/core/async/impl/ioc_helpers.cljs"
               (edit-str (rd "async/impl/ioc_helpers.cljs") "])\n  (:require-macros " "]\n            ")
               "cljs/core/async/impl/dispatch.cljs"
               (-> (rd "async/impl/dispatch.cljs")
                   (edit-str "\n            [goog.async.nextTick]))" (str "))\n\n" (str/trimr (sup "next_tick.cljs"))))
                   (edit-str "goog.async.nextTick" "next-tick"))
               "cljs/core/async/interop.cljs"
               (str (edit-str (rd "async/interop.cljs") "  (:require-macros [cljs.core.async.interop])\n" "") "\n\n" promise)
               "cljs/core/async/macros.cljs"
               (str (subs shim 0 (str/index-of shim ";; Idea taken")) (sup "forward.cljs"))
               "clojure/core/async.cljs" alias-ns
               "clojure/core/async/interop.cljs" (sup "interop.cljs")}]
    (doseq [old ["cljs/core/async.clj" "cljs/core/async/impl/ioc_macros.clj"
                 "cljs/core/async/interop.clj" "cljs/core/async/macros.clj"]]
      (fs/delete-if-exists (fs/path root old)))
    (doseq [[rel content] files
            :let [p (fs/path root rel)]]
      (fs/create-dirs (fs/parent p))
      (spit (str p) content))))

(defn port-spec! [cljs-jar out-root]
  (let [helpers (slurp (str (fs/path shims-dir "athens_port/spec_resolver.inc")))]
    (with-open [z (ZipFile. (str cljs-jar))]
      (let [rd #(slurp (.getInputStream z (.getEntry z %)))
            m (rd "cljs/spec/alpha.cljc")
            r (rd "cljs/spec/alpha.cljs")
            macros (-> (str (cut m ";   Copyright" "(ns cljs.spec.alpha")
                            helpers "\n" (cut m "(defonce registry-ref" "(defn- ->sym")
                            (cut m "(defn- unfn" nil))
                       (splice "(symbol? form) #?" "(sequential? form)"
                               "(symbol? form) (resolve-form env form)\n    ")
                       (splice "(defn- ns-qualify\n" "(defonce ^:private _speced_vars" "")
                       (edit-str "(defonce registry-ref" "(defonce ^:private compile-registry-ref")
                       (edit-str "(swap! registry-ref " "(swap! compile-registry-ref ")
                       (edit-str "(defmacro &\n" "(defmacro amp\n")
                       (edit-str "cljs.spec.alpha/&" "cljs.spec.alpha/amp")
                       (edit-str "(:name (resolve &env sym))" "(ns-qualify &env sym)")
                       (splice "(let [compile-asserts" "(defmacro assert" "c/*assert*)\n\n"))
            spec-js (-> r
                        (splice "  (:require-macros" "  (:require [goog.object" "")
                        (edit-str "keys merge])" "keys merge assert])")
                        (edit-str "(s/init-compile-asserts)" "(init-compile-asserts)")
                        (edit-str "(s/mres form)" "(mres form)")
                        (edit-str "(assert (" "(c/assert (")
                        (edit-str "(def ^:const MAX_INT" (str macros "\n\n(def ^:const MAX_INT")))
            gm (rd "cljs/spec/gen/alpha.cljc")
            gr (rd "cljs/spec/gen/alpha.cljs")
            gbody (edit-str (cut gm "(defmacro dynaload" nil) #"\((symbol|map|list)\b" (fn [[_ s]] (str "(c/" s)))
            gen-js (-> gr
                       (edit-str #"(?s)\(:require-macros .*?\]\]\)" "")
                       (edit-str "(deftype LazyVar" (str gbody "\n\n(deftype LazyVar")))
            spec-out (fs/path out-root "cljs/spec/alpha.cljs")
            gen-out (fs/path out-root "cljs/spec/gen/alpha.cljs")]
        (fs/create-dirs (fs/parent spec-out))
        (spit (str spec-out) spec-js)
        (fs/create-dirs (fs/parent gen-out))
        (spit (str gen-out) gen-js)))))

(defn read-header [s]
  (reader/parse-string s {:read-cond :allow :features #{:lcljs :cljs} :readers {'js identity}}))

(defn libspec [spec] (if (symbol? spec) [spec] spec))

(defn add-spec [specs [lib & args]]
  (let [lib (if (= lib 'cljs.core.async.macros) 'cljs.core.async lib)
        pairs (partition 2 args)
        as (some (fn [[k v]] (when (= k :as) v)) pairs)
        refers (mapcat (fn [[k v]] (when (#{:refer :only} k) v)) pairs)
        ren (apply merge (keep (fn [[k v]] (when (= k :rename) v)) pairs))
        i (first (keep-indexed (fn [i [k alias]]
                                 (when (and (= k lib) (or (nil? as) (nil? alias) (= as alias))) i))
                               specs))
        [_ alias names old-ren] (get specs i)]
    (assoc specs (or i (count specs))
           [lib (or as alias) (distinct (concat names refers)) (merge old-ren ren)])))

(defn render-requires [specs]
  (let [imports (for [[lib alias names ren] (reduce add-spec [] (map libspec specs))]
                  (cond-> [lib]
                    alias (conj :as alias)
                    (seq names) (conj :refer (vec names))
                    (seq ren) (conj :rename ren)))]
    (str "(:require " (str/join "\n            " (map pr-str imports)) ")")))

(defn normalize-ns-source [source shared?]
  (let [all (parser/parse-string-all source)
        top (first (remove n/printable-only? (n/children all)))
        header (n/string top)]
    (if-not (re-find #":(require-macros|use-macros|refer-macros|include-macros)" header)
      source
      (let [parsed (read-header header)
            [_ this & body] parsed
            clauses (filter seq? body)
            specs (fn [kinds] (mapcat rest (filter #(kinds (first %)) clauses)))
            macros (specs #{:require-macros :use-macros})
            req (specs #{:require})
            external (remove #(= this (first (libspec %))) macros)
            has-req-clause? (some #(= :require (first %)) clauses)
            needs-merge? (or (seq external)
                             (some #{:include-macros :refer-macros} (flatten req)))
            merged (when needs-merge?
                     (let [clean-req (map (fn [spec]
                                            (if (vector? spec)
                                              (vec (loop [xs (seq spec) out []]
                                                     (if-let [x (first xs)]
                                                       (cond
                                                         (= x :include-macros) (recur (nnext xs) out)
                                                         (= x :refer-macros) (recur (rest xs) (conj out :refer))
                                                         :else (recur (rest xs) (conj out x)))
                                                       out)))
                                              spec))
                                          req)]
                       (render-requires (concat clean-req external))))
            render (fn [node]
                     (let [s (n/string node)
                           kind (when (#{:list :reader-macro} (n/tag node))
                                  (let [h (read-header (str "[" s "]"))]
                                    (when (and (seq? (first h))) (ffirst h))))]
                       (case kind
                         (:require-macros :use-macros)
                         (if shared? (str "#?@(:lcljs [] :default [" s "])") "")
                         :require (cond (nil? merged) s
                                        shared? (str "#?(:lcljs " merged " :default " s ")")
                                        :else merged)
                         s)))
            updated-header (str "(" (apply str (map render (n/children top))) ")")
            updated-header (if (and merged (not has-req-clause?))
                             (str/replace updated-header #"\)\s*\z" (str "\n  " merged ")"))
                             updated-header)
            ;; Also handle inline reader-conditional :refer-macros / :include-macros inside :require
            updated-header (-> updated-header
                               (str/replace #":refer-macros\s+" ":refer ")
                               (str/replace #"\s+:include-macros\s+(?:true|false)" ""))]
        (edit-str source header updated-header)))))

(defn normalize-all-ns! [root]
  (doseq [f (sort (fs/glob root "**.{cljs,cljc}"))
          :let [p (str f)
                orig (slurp p)]
          :when (re-find #":(require-macros|use-macros|refer-macros|include-macros)" orig)]
    (let [shared? (str/ends-with? p ".cljc")
          orig-lf (if (str/includes? orig "\r\n") (str/replace orig "\r\n" "\n") orig)
          updated (normalize-ns-source orig-lf shared?)]
      (when (not= orig-lf updated)
        (spit p updated)))))

(defn port-light-app! [app-dir]
  (normalize-all-ns! app-dir)
  ;; athens.macros: use cljs.spec.alpha on :lcljs and ensure core.specs.alpha is initialized in macro host
  ;; (core.specs.alpha 0.4.74 uses :fn-name/:fn-tail/:param-list keys)
  (port-edit-file! (fs/path app-dir "src/cljc/athens/macros.cljc")
                   #(-> %
                        (edit-str "[clojure.spec.alpha :as s]"
                                  "#?(:lcljs [cljs.spec.alpha :as s] :default [clojure.spec.alpha :as s])")
                        (edit-str "(s/def ::specs/arg-list"
                                  "(defonce ^:private _arg-list-init\n  (do #?(:lcljs specs/initialized? :default nil)\n      (s/def #?(:lcljs ::specs/param-list :default ::specs/arg-list)")
                        (edit-str ":varargs (s/? (s/cat :amp #{'&} :form ::specs/binding-form)))))"
                                  ":varargs (s/? (s/cat :amp #{'&} :form ::specs/binding-form)))))\n      true))")
                        (edit-str "(let [conf  (s/conform ::specs/defn-args args)\n        name  (:name conf)"
                                  "(let [_#    #?(:lcljs _arg-list-init :default nil)\n        conf  (s/conform ::specs/defn-args args)\n        name  (#?(:lcljs :fn-name :default :name) conf)")
                        (edit-str "  [{[arity] :bs :as conf} body-update-fn]\n  (case arity\n    :arity-1 (update-in conf [:bs 1 :body] body-update-fn)\n    :arity-n (update-in conf [:bs 1 :bodies]"
                                  "  [{[arity] #?(:lcljs :fn-tail :default :bs) :as conf} body-update-fn]\n  (case arity\n    :arity-1 (update-in conf [#?(:lcljs :fn-tail :default :bs) 1 :body] body-update-fn)\n    :arity-n (update-in conf [#?(:lcljs :fn-tail :default :bs) 1 :bodies]")))
  ;; athens.config: replace goog.DEBUG with false for release/dev parity without Closure
  (port-edit-file! (fs/path app-dir "src/cljs/athens/config.cljs")
                   #(edit-str % "^boolean goog.DEBUG" "false")))

(defn port-light-vendor! [vendor-dir cljs-jar]
  (let [v #(fs/path vendor-dir %)]
    ;; Copy .clj macro companions to .cljc first so subsequent edits target them
    (doseq [[jar-dir rel] [["reagent--reagent" "reagent/core.clj"]
                           ["reagent--reagent" "reagent/debug.clj"]
                           ["reagent--reagent" "reagent/interop.clj"]
                           ["reagent--reagent" "reagent/ratom.clj"]
                           ["instaparse--instaparse" "instaparse/macros.clj"]
                           ["com.rpl--specter" "com/rpl/specter/macros.clj"]
                           ["com.rpl--specter" "com/rpl/specter/util_macros.clj"]
                           ["org.clojure--core.specs.alpha" "clojure/core/specs/alpha.clj"]]
            :let [src (v (str jar-dir "/" rel))
                  dst (fs/path (str src "c"))]]
      (when (and (fs/regular-file? src) (not (fs/exists? dst)))
        (fs/copy src dst)
        (fs/delete src)))
    ;; core.async
    (port-core-async! (v "org.clojure--core.async"))
    ;; cljs.spec.alpha + cljs.spec.gen.alpha
    (port-spec! cljs-jar (v "cljs--spec"))
    ;; day8.re-frame/tracing: shims/day8/re_frame/tracing.lcljs supplies the tracing-stubs equivalent;
    ;; remove tracing.cljc so light-cljs does not pair it as a compile-time half pulling in debux.
    (let [tr-dir (v "day8.re-frame--tracing")]
      (when (fs/exists? tr-dir) (fs/delete-tree tr-dir)))
    ;; transit-js: keep off classpath; host supplies "transit-js"
    (let [tj (v "com.cognitect--transit-js")]
      (when (fs/exists? tj) (fs/delete-tree tj)))
    ;; transit-cljs
    (port-edit-file! (v "com.cognitect--transit-cljs/cognitect/transit.cljs")
                     #(-> %
                          (edit-str #"\[com\.cognitect\.transit :as t\][\s\S]*?\(:import \[goog\.math Long\]\)"
                                    "[athens-port.transit-host :as t :refer [Long]])")
                          (edit-str "ty/UUID" "t/TransitUUID")
                          (edit-str "ty/TaggedValue" "t/TaggedValue")
                          (edit-str "eq/hashCode" "t/hash")
                          (edit-str "ty/taggedValue" "t/tagged")
                          (edit-str "ty/intValue" "t/integer")
                          (edit-str "ty/bigInteger" "t/bigInt")
                          (edit-str "ty/isBigInteger" "t/isBigInt")
                          (edit-str "ty/bigDecimalValue" "t/bigDec")
                          (edit-str "ty/isBigDecimal" "t/isBigDec")
                          (edit-str "ty/" "t/")
                          (edit-str "gobj/get" "aget")
                          (edit-str "gobj/set" "aset")
                          (edit-str #"cljs\.core/PersistentQueueSeq +list-handler\s+" "")
                          (edit-str #"cljs\.core/KeySeq +list-handler\s+cljs\.core/ValSeq +list-handler"
                                    "js/Object                       (t/projection-handler list-handler map-handler)")
                          (edit-str "(cljs.core/PersistentArrayMap.fromArray arr true true)"
                                    "(PersistentArrayMap. nil (/ (alength arr) 2) arr nil)")
                          (edit-str "(cljs.core/PersistentVector.fromArray arr true)" "(vec arr)")))
    ;; persistent-sorted-set
    (port-edit-file! (v "persistent-sorted-set--persistent-sorted-set/me/tonsky/persistent_sorted_set.cljs")
                     #(-> %
                          (edit-str "(deftype Iter ["
                                    "(defn- equiv-sequential [x y]\n  (and (sequential? y)\n       (loop [a (seq x) b (seq y)]\n         (cond\n           (nil? a) (nil? b)\n           (nil? b) false\n           (= (first a) (first b)) (recur (next a) (next b))\n           :else false))))\n\n(deftype Iter [")
                          (edit-str "(Math/floor " "(js/Math.floor ")))
    (port-edit-file! (v "persistent-sorted-set--persistent-sorted-set/me/tonsky/persistent_sorted_set/arrays.cljc")
                     #(-> %
                          (edit-str "(defmacro aget [arr i]" "(defmacro aget [arr i]")
                          (splice "#?(:clj\n  (defmacro aget" "(defn aclone"
                                  (str "#?(:lcljs\n   (defmacro aget [arr i] (list 'js* \"(~{}[~{}])\" arr i))\n"
                                       "   :lcljs-2 nil)\n"
                                       "#?(:lcljs\n   (defmacro alength [arr] (list 'js* \"~{}.length\" arr))\n"
                                       "   :lcljs-2 nil)\n"
                                       "#?(:lcljs\n   (defmacro aset [arr i v] (list 'js* \"(~{}[~{}] = ~{})\" arr i v))\n"
                                       "   :lcljs-2 nil)\n"
                                       "#?(:lcljs\n   (defmacro array [& args] (list* 'js* (str \"[\" (str/join \",\" (repeat (count args) \"~{}\")) \"]\") args))\n"
                                       "   :lcljs-2 nil)\n"
                                       "#?(:lcljs\n   (defmacro acopy [from from-start from-end to to-start]\n"
                                       "     `(let [l# (- ~from-end ~from-start)]\n"
                                       "        (dotimes [i# l#]\n"
                                       "          (aset ~to (+ i# ~to-start) (aget ~from (+ i# ~from-start))))))\n"
                                       "   :lcljs-2 nil)\n\n"))
                          (edit-str #"#\?\(:clj(\s+\(defmacro )" (fn [[_ rest]] (str "#?(:lcljs" rest)))
                          (edit-str "(if (identical? *target* \"nodejs\")" "(if false")))
    ;; datascript
    (port-edit-file! (v "datascript--datascript/datascript/db.cljc")
                     #(-> %
                          (edit-str #"#\?\(:clj(\s+\(defmacro )" (fn [[_ rest]] (str "#?(:lcljs" rest)))
                          (edit-str "#?(:cljs [goog.array :as garray])" "[athens-port.db-interop :as garray]\n    [clojure.string]")
                          (edit-str "goog/exportSymbol" "garray/export-symbol!")
                          (edit-str "(defn class-compare" "(defn- type->str [t]\n  (or (.-cljs$lang$ctorStr t) (.join #js [t] \"\")))\n\n(defn class-compare")
                          (edit-str "#?(:clj\n   (defn- make-record-updatable-cljs" "#?(:lcljs\n   (defn- make-record-updatable-cljs")
                          (edit-str "#?(:clj\n   (defn- -case-tree" "#?(:lcljs\n   (defn- -case-tree")
                          (edit-str "#?(:clj\n   (defn patch-tag" "#?(:lcljs\n   (defn patch-tag")
                          (edit-str "`(if-cljs\n       ~(apply make-record-updatable-cljs name fields impls)\n       ~(apply make-record-updatable-clj  name fields impls))"
                                    "(apply make-record-updatable-cljs name fields impls)")
                          (edit-str "(num 0)" "0")))
    (port-edit-file! (v "datascript--datascript/datascript/parser.cljc")
                     #(edit-str % #"#\?\(:clj(\s+\(defmacro )" (fn [[_ rest]] (str "#?(:lcljs" rest))))
    (port-edit-file! (v "datascript--datascript/datascript/serialize.cljc")
                     #(-> %
                          (edit-str #"#\?\(:clj(\s+\(defmacro )" (fn [[_ rest]] (str "#?(:lcljs" rest)))
                          (edit-str ":exclude [amap array?]" ":exclude [amap array? array]")))
    (port-edit-file! (v "datascript--datascript/datascript/impl/entity.cljc")
                     #(-> %
                          (edit-str "[datascript.db :as db]" "[datascript.db :as db]\n    [athens-port.db-interop :as db-interop]")
                          (edit-str "goog/getUid" "db-interop/uid")
                          (edit-str "goog/exportSymbol" "db-interop/export-symbol!")))
    ;; specter: expose CLJS-compatible macro definitions under :lcljs
    (port-edit-file! (v "com.rpl--specter/com/rpl/specter/impl.cljc")
                     #(-> %
                          (edit-str "#?(\n   :clj\n   (defmacro throw-illegal [& args]"
                                    "#?(:lcljs\n   (do (defn throw-illegal* [& args] (throw (js/Error. (apply str args))))\n       (defmacro throw-illegal [& args]\n         `(com.rpl.specter.impl/throw-illegal* ~@args)))\n   :clj\n   (defmacro throw-illegal [& args]")
                          (edit-str "#?(\n   :clj\n   (defmacro exec-select*"
                                    "#?(:lcljs\n   (defmacro exec-select* [this & args] `(p/select* ~this ~@args))\n   :clj\n   (defmacro exec-select*")
                          (edit-str "#?(\n   :clj\n   (defmacro exec-transform*"
                                    "#?(:lcljs\n   (defmacro exec-transform* [this & args] `(p/transform* ~this ~@args))\n   :clj\n   (defmacro exec-transform*")
                          (edit-str "#?(\n   :clj\n   (defmacro compiled-traverse-with-vals*"
                                    "#?(:lcljs\n   (defmacro compiled-traverse-with-vals* [path result-fn vals structure]\n     `(exec-select* ~path ~vals ~structure (fn [_# v#] (~result-fn v#))))\n   :clj\n   (defmacro compiled-traverse-with-vals*")))
    (port-edit-file! (v "com.rpl--specter/com/rpl/specter.cljc")
                     #(-> %
                          (edit-str "[clojure.set :as set]"
                                    "[clojure.set :as set]\n            [com.rpl.specter.macros :as macros]")
                          (edit-str "#?(:clj\n   (do"
                                    "#?(:lcljs\n   (do")
                          (edit-str "(defmacroalias richnav macros/richnav)\n     (defmacroalias nav macros/nav)\n     (defmacroalias defnav macros/defnav)\n     (defmacroalias defrichnav macros/defrichnav)"
                                    "(defmacro richnav [& args] `(macros/richnav ~@args))\n     (defmacro nav [& args] `(macros/nav ~@args))\n     (defmacro defnav [& args] `(macros/defnav ~@args))\n     (defmacro defrichnav [& args] `(macros/defrichnav ~@args))")
                          (splice "     (defn- ic-prepare-path" "\n     (defmacro path\n" "")
                          (splice "(defmacro path\n" "\n     (defmacro select\n"
                                  "(defmacro path [& path] `(i/comp-paths* [~@path]))\n")
                          (splice "     (defn extend-protocolpath*" "\n     (defmacro extend-protocolpath\n" "")
                          (edit-str "(binding [*compile-files* false]" "(do")
                          (edit-str "(eval `(fn ~params (path ~path-code))))" "nil)")))
    ;; reagent
    (port-edit-file! (v "reagent--reagent/reagent/debug.cljc")
                     #(-> %
                          (edit-str "  (:require [cljs.analyzer :as analyzer])" "")
                          (edit-str "analyzer/*cljs-ns*" "(get-in &env [:ns :name])")))
    (doseq [rel ["reagent/core.cljs" "reagent/impl/component.cljs" "reagent/impl/template.cljs"]]
      (port-edit-file! (v (str "reagent--reagent/" rel))
                       #(edit-str % "[react :as react]" "[\"react\" :as react]")))
    (port-edit-file! (v "reagent--reagent/reagent/dom.cljs")
                     #(edit-str % "[react-dom :as react-dom]" "[\"react-dom\" :as react-dom]"))
    ;; clojure.core.specs.alpha -> use cljs.spec.alpha on :lcljs and tie top-level s/def
    ;; registrations to a referenced defonce so light-cljs's demand-driven macro host runs them.
    (port-edit-file! (v "org.clojure--core.specs.alpha/clojure/core/specs/alpha.cljc")
                     #(let [s (-> %
                                  (edit-str "[clojure.spec.alpha :as s]" "[cljs.spec.alpha :as s]")
                                  (edit-str "clojure.core/" "cljs.core/"))
                            idx (str/index-of s ";;;; destructure")
                            mid (str/index-of s "(defmacro ^:private quotable")]
                        (str (subs s 0 idx)
                             "(defonce initialized?\n  (do\n"
                             (subs s idx mid)
                             "\n    true))\n\n"
                             (subs s mid))))
    (port-edit-file! (v "reagent--reagent/reagent/impl/util.cljs")
                     #(edit-str % "(goog/typeOf x)" "(js* \"(Array.isArray(~{}) ? 'array' : ~{} === null ? 'null' : typeof ~{})\" x x x)"))
    (port-edit-file! (v "reagent--reagent/reagent/ratom.cljs")
                     #(-> %
                          (edit-str "[goog.object :as obj]"
                                    "[goog.object :as obj]\n            [athens-port.db-interop :as db-interop]")
                          (edit-str "goog/getUid" "db-interop/uid")))
    ;; re-frame
    (port-edit-file! (v "re-frame--re-frame/re_frame/interop.cljs")
                     #(edit-str % "^boolean goog/DEBUG" "false"))
    ;; flatland/ordered
    (port-edit-file! (v "org.flatland--ordered/flatland/ordered/map.cljs")
                     #(edit-str % "(es6-entries-iterator (seq kvs))"
                                "(es6-iterator (map (fn [[k v]] (array k v)) (seq kvs)))"))
    ;; tools.reader
    (let [tr #(v (str "org.clojure--tools.reader/cljs/tools/" %))
          buf-lib "[athens-port.reader-buffer :refer [buffer]]"
          fix-buf (fn [s] (-> s
                              (edit-str "  (:import goog.string.StringBuffer)" "")
                              (edit-str "(StringBuffer.)" "(buffer)")))
          fix-map (fn [s] (-> s
                              (edit-str "(.-HASHMAP-THRESHOLD cljs.core/PersistentArrayMap)" "(.-HASHMAP_THRESHOLD cljs.core/PersistentArrayMap)")
                              (edit-str "(.fromArray cljs.core/PersistentArrayMap (to-array the-map) true true)" "(apply array-map the-map)")
                              (edit-str "(gstring/startsWith token" "(.startsWith token")))]
      (port-edit-file! (tr "reader/impl/utils.cljs")
                       #(-> %
                            (edit-str "[goog.string :as gstring]" "")
                            (edit-str "(gstring/isNumeric ch)" "(not (.test #\"[^0-9]\" ch))")))
      (let [rt-clj (slurp (str (tr "reader/reader_types.clj")))]
        (port-edit-file! (tr "reader/reader_types.cljs")
                         #(str (-> % fix-buf (edit-str "[goog.string]" buf-lib))
                               "\n" (edit-str rt-clj "(ns cljs.tools.reader.reader-types)" "") "\n")))
      (port-edit-file! (tr "reader.cljs")
                       #(-> % fix-buf fix-map
                            (edit-str "  (:require-macros [cljs.tools.reader.reader-types :refer [log-source]])" "")
                            (edit-str "[read-char unread peek-char" "[log-source read-char unread peek-char")
                            (edit-str "[goog.array :as garray]" "")
                            (edit-str "[goog.string :as gstring]" buf-lib)
                            (edit-str "(gstring/endsWith " "(.endsWith ")
                            (edit-str "(garray/isEmpty pending-forms)" "(zero? (alength pending-forms))")
                            (edit-str "(garray/removeAt pending-forms 0)" "(.shift pending-forms)")
                            (edit-str "(garray/insertArrayAt pending-forms (to-array result) 0)"
                                      "(.apply (.-unshift pending-forms) pending-forms (to-array result))")))
      (port-edit-file! (tr "reader/edn.cljs")
                       #(-> % fix-buf fix-map (edit-str "[goog.string :as gstring]" buf-lib))))
    ;; com.stuartsierra/component: provide type->str helper (cljs.core internal absent in light-cljs)
    (port-edit-file! (v "com.stuartsierra--component/com/stuartsierra/component/platform.cljs")
                     #(edit-str % "(defn type-name"
                                "(defn- type->str [t]\n  (or (.-cljs$lang$ctorStr t) (.join #js [t] \"\")))\n\n(defn type-name" 1))
    ;; metosin/spec-tools & reitit-spec: drop cljs.analyzer.api and point clojure.spec.alpha to cljs.spec.alpha
    (port-edit-file! (v "metosin--spec-tools/spec_tools/impl.cljc")
                     #(-> %
                          (edit-str "    #?(:cljs [cljs.analyzer.api])\n" "")
                          (edit-str "(clojure.spec.alpha/every-impl" "(s/every-impl" 2)))
    (doseq [dir ["metosin--spec-tools" "metosin--reitit-spec"]
            f (fs/glob (v dir) "**.cljc")]
      (port-edit-file! f #(edit-str % "[clojure.spec.alpha " "[cljs.spec.alpha ")))
    ;; cljs.java-time
    (port-edit-file! (v "cljs.java-time--cljs.java-time/java/time.cljs")
                     #(str (edit-str % "(extend-protocol IComparable"
                                     "(defn- install-protocols! []\n(extend-protocol IComparable")
                           "\n)\n(install-protocols!)\n"))
    ;; re-frame / macrovich: expose deftime & usetime in light-cljs's unified namespace
    (port-edit-file! (v "net.cgrand--macrovich/net/cgrand/macrovich.cljc")
                     #(-> %
                          (edit-str "(when #?(:clj (not (:ns &env)) :cljs (re-matches #\".*\\$macros\" (name (ns-name *ns*))))"
                                    "(when #?(:lcljs true :clj (not (:ns &env)) :cljs (re-matches #\".*\\$macros\" (name (ns-name *ns*))))")
                          (edit-str "(when #?(:clj true :cljs (not (re-matches #\".*\\$macros\" (name (ns-name *ns*)))))"
                                    "(when #?(:lcljs true :clj true :cljs (not (re-matches #\".*\\$macros\" (name (ns-name *ns*)))))")))
    (port-edit-file! (v "re-frame--re-frame/re_frame/trace.cljc")
                     #(edit-str % "(is-trace-enabled?)" "trace-enabled?"))
    ;; instaparse: expose :lcljs macro definitions (matching benchmarks/logseq/namespaces.bb)
    (doseq [[rel prefix] [["instaparse/abnf.cljc" "\n   (defmacro precompile-cljs-grammar"]
                          ["instaparse/core.cljc" "\n   (defmacro defparser"]
                          ["instaparse/gll.cljc" " (do\n\n(defonce PRINT"]
                          ["instaparse/gll.cljc" "\n   (defmacro success"]]]
      (port-edit-file! (v (str "instaparse--instaparse/" rel))
                       #(edit-str % (str "#?(:clj" prefix) (str "#?(:lcljs" prefix) 1)))
    ;; instaparse: preserve RegExp source & flags in JS macro host (avoid (str re) adding /.../ delimiters)
    (doseq [rel ["instaparse/core.cljc" "instaparse/abnf.cljc"]]
      (port-edit-file! (v (str "instaparse--instaparse/" rel))
                       #(edit-str %
                                  #"`\(merge \((?:c/)?regexp ~\(str \(:regexp form\)\)\)\s+~\(dissoc form :tag :regexp\)\)"
                                  "(assoc form :regexp `(js/RegExp. ~(.-source (:regexp form)) ~(.-flags (:regexp form))))"
                                  1)))
    ;; posh: expose add-plugin macro under :lcljs
    (port-edit-file! (v "denistakeda--posh/posh/plugin_base.cljc")
                     #(edit-str % #"#\?\(:clj(\s+\(defmacro add-plugin)" (fn [[_ rest]] (str "#?(:lcljs" rest)) 1))
    ;; tick: expose :lcljs macro definitions
    (port-edit-file! (v "tick--tick/tick/core.cljc")
                     #(-> %
                          (edit-str "#?(:clj\n   (defonce\n" "#?(:lcljs (defonce ^:dynamic *time-literals-printing* true) :clj (defonce\n")
                          (edit-str "#?(:clj\n   (defmacro modify-printing-of-time-literals-if-enabled!"
                                    "#?(:lcljs\n   (defmacro modify-printing-of-time-literals-if-enabled!")))
    ;; Normalize retired macro clauses across all vendor .cljs/.cljc
    (normalize-all-ns! vendor-dir)
    ;; specter: break navs -> specter cycle by importing macros directly from com.rpl.specter.macros
    (port-edit-file! (v "com.rpl--specter/com/rpl/specter/navs.cljc")
                     #(edit-str % "[com.rpl.specter :refer [defnav defrichnav]]"
                                "[com.rpl.specter.macros :refer [defnav defrichnav]]"))))

(defn write-configs! [out comps]
  (let [light-dir (fs/path out "light")
        shadow-dir (fs/path out "shadow")
        vendor-roots (->> (fs/list-dir (fs/path light-dir "vendor"))
                          (filter fs/directory?)
                          (map #(str "vendor/" (fs/file-name %)))
                          sort
                          vec)
        source-paths (into ["shims" "app/src/cljs" "app/src/cljc"] vendor-roots)
        light-edn {:source-paths source-paths
                   :cache-root ".light-cljs"
                   :builds
                   {:app {:target :esm
                          :output-dir "out/release"
                          :dev {:output-dir "out/dev"}
                          :modules {:main {:init-fn 'athens.core/init}}
                          :release {:closure-defines {'re-frame.trace/trace-enabled? false}}}
                    :bench {:target :esm
                            :output-dir "out/bench"
                            :modules {:main {:init-fn 'athens.bench/main}}}}}
        shadow-deps {:paths ["src/cljs" "src/cljc" "src/js" "src/gen"]
                     :deps
                     {'thheller/shadow-cljs {:mvn/version "3.5.15"}
                      'reagent/reagent {:mvn/version "1.0.0"}
                      're-frame/re-frame {:mvn/version "1.2.0"}
                      'day8.re-frame/async-flow-fx {:mvn/version "0.3.0"}
                      'day8.re-frame/tracing {:mvn/version "0.6.2"}
                      'datascript/datascript {:mvn/version "1.3.10"}
                      'datascript-transit/datascript-transit {:mvn/version "0.3.0"}
                      'denistakeda/posh {:mvn/version "0.5.8"}
                      'cljs-http/cljs-http {:mvn/version "0.1.46"}
                      'metosin/reitit-core {:mvn/version "0.5.13"}
                      'metosin/reitit-frontend {:mvn/version "0.5.13"}
                      'metosin/reitit-spec {:mvn/version "0.5.13"}
                      'metosin/komponentit {:mvn/version "0.3.10"}
                      'instaparse/instaparse {:mvn/version "1.4.10"}
                      'tick/tick {:mvn/version "0.5.0-RC5"}
                      'cljc.java-time/cljc.java-time {:mvn/version "0.1.9"}
                      'com.rpl/specter {:mvn/version "1.1.3"}
                      'org.flatland/ordered {:mvn/version "1.15.10"}
                      'io.homebase/datalog-console {:mvn/version "0.3.2"}
                      'com.stuartsierra/component {:mvn/version "1.0.0"}
                      'metosin/malli {:mvn/version "0.5.1"}}
                     :aliases
                     {:shadow {:jvm-opts ["-Xmx4g" "-Xss4m"]
                               :main-opts ["-m" "shadow.cljs.devtools.cli"]}}}
        shadow-edn {:deps {:aliases [:shadow]}
                    :npm-deps {:install false}
                    :builds
                    {:app {:target :browser
                           :output-dir "out/release"
                           :asset-path "js/compiled"
                           :modules {:app {:init-fn 'athens.core/init}}
                           :js-options {:js-provider :external
                                        :external-index "out/external.js"
                                        :external-index-format :esm
                                        :ignore-asset-requires true}
                           :compiler-options {:closure-warnings {:global-this :off}
                                              :infer-externs :auto
                                              :output-feature-set :es-next
                                              :source-map false
                                              :pseudo-names false}
                           :dev {:output-dir "out/dev"
                                 :build-options {:ns-aliases {'day8.re-frame.tracing 'day8.re-frame.tracing-stubs}}
                                 :compiler-options {:warnings {:redef false}}}
                           :release {:build-options {:ns-aliases {'day8.re-frame.tracing 'day8.re-frame.tracing-stubs}}
                                     :compiler-options {:closure-defines {'re-frame.trace.trace-enabled? false}
                                                        :source-map false
                                                        :pseudo-names false}}}
                     :bench {:target :node-script
                             :main 'athens.bench/main
                             :output-to "out/bench/athens-bench.js"
                             :compiler-options {:optimizations :advanced
                                                :externs ["datascript/externs.js"]
                                                :closure-warnings {:global-this :off}
                                                :infer-externs :auto
                                                :output-feature-set :es-next
                                                :source-map false
                                                :pseudo-names false
                                                :elide-asserts true}}}}
        manifest {:app :athens
                  :name "Athens Research"
                  :upstream {:repo (get-in lock [:athens :repo])
                             :commit (get-in lock [:athens :commit])
                             :sha256 (get-in lock [:athens :sha256])}
                  :bench {:kind :build-target
                          :build-id "bench"
                          :light-out "out/bench/athens.bench.js"
                          :shadow-out "out/bench/athens-bench.js"
                          :assert-no-imports true
                          :scenarios ["markdown-parse" "graph-transactions" "datalog-queries" "ops-and-schema" "event-sync-undo"]}
                  :light {:dir "light"
                          :build :app
                          :dev-supported? true
                          :output-dir "out/release"
                          :dev-output-dir "out/dev"
                          :leaf-file "app/src/cljs/athens/views/app_toolbar.cljs"
                          :leaf-edit {:find ":home \"Daily Notes\""
                                      :template ":home \"Daily Notes [%d]\""}
                          :verify-js :esm}
                  :shadow {:dir "shadow"
                           :build :app
                           :cmd ["clojure" "-M:shadow"]
                           :dev-supported? true
                           :output-path "out/release"
                           :dev-output-path "out/dev"
                           :leaf-file "src/cljs/athens/views/app_toolbar.cljs"
                           :leaf-edit {:find ":home \"Daily Notes\""
                                       :template ":home \"Daily Notes [%d]\""}
                           :verify-js :script}
                  :fairness {:single-bundle? true
                             :source-maps? false
                             :external-js? true
                             :elide-asserts? true
                             :pseudo-names? false
                             :shadow-cljs-version "3.5.15"
                             :notes [(str "Stubbed " (count comps) " upstream /components/* TS/TSX modules as empty ES modules in shadow/src/gen/components/ (no Babel/npm install).")
                                     "shadow-cljs keeps upstream src/js/theme/theme.js, src/js/theme/spacing.js, and src/js/timeAgo.js (~25 KB raw JS) on classpath and bundles com/cognitect/transit.js from transit-js JAR; light-cljs leaves /theme/theme, /timeAgo.js, /components/*, and transit-js as external ESM imports."
                                     "Both builds alias/stub day8.re-frame.tracing to tracing-stubs behavior and define re-frame.trace/trace-enabled? false (dot form in shadow-cljs, qualified symbol in light-cljs) in release."
                                     "light-cljs staging ties clojure.core.specs.alpha top-level s/def calls to a referenced defonce for demand-driven macro-host initialization."
                                     "Excluded JVM backend deps (src/clj/, Fluree, Clerk, Ring, Logback), Electron (:renderer, :main), and :karma-test."]}}]
    (binding [*print-namespace-maps* false]
      (spit (str (fs/path light-dir "light-cljs.edn")) (str (pr-str light-edn) "\n"))
      (spit (str (fs/path shadow-dir "deps.edn")) (str (pr-str shadow-deps) "\n"))
      (spit (str (fs/path shadow-dir "shadow-cljs.edn")) (str (pr-str shadow-edn) "\n"))
      (spit (str (fs/path out "manifest.edn")) (str (pr-str manifest) "\n")))))

(defn vendor-keep? [name]
  (and (not (re-find #"^(META-INF|clj-kondo[^/]*|test|tests)/|(^|/)(scratch|demo|bench)\.clj[cs]?$" name))
       (or (re-find #"\.(cljs|cljc|clj)$" name))))

(defn stage! [cache dest fetch?]
  (check (not (fs/exists? dest {:nofollow-links true}))
         "Destination must not already exist" {:dest (str dest)})
  (check (not (fs/starts-with? dest cache))
         "Destination must not lie inside cache" {:cache (str cache) :dest (str dest)})
  (fs/create-dirs (fs/parent dest))
  (let [athens-tar (fetch-or-verify! cache fetch? (fs/path cache "upstream.tar.gz") (:athens lock))
        libs (into (sorted-map) (:libraries lock))
        lib-jars (into (sorted-map)
                       (for [[sym spec] libs]
                         [sym (fetch-or-verify! cache fetch?
                                                (fs/path cache "inputs" (str (id-name sym) "-" (:version spec) ".jar"))
                                                spec)]))
        work (fs/create-temp-dir {:dir (fs/parent dest) :prefix ".athens-"})
        out (fs/path work "stage")]
    (try
      (let [upstream (fs/path work "upstream")
            light-dir (fs/path out "light")
            shadow-dir (fs/path out "shadow")
            vendor-dir (fs/path light-dir "vendor")]
        (extract-upstream! athens-tar (get-in lock [:athens :commit]) upstream)
        (let [comps (component-requires upstream)]
          ;; Shadow tree
          (fs/create-dirs shadow-dir)
          (fs/copy-tree (fs/path upstream "src") (fs/path shadow-dir "src"))
          (fs/copy bench-src (fs/path shadow-dir "src/cljs/athens/bench.cljs") {:replace-existing true})
          (write-component-stubs! (fs/path shadow-dir "src/gen") comps)
          ;; Light tree
          (fs/create-dirs (fs/path light-dir "app/src"))
          (fs/copy-tree (fs/path upstream "src/cljs") (fs/path light-dir "app/src/cljs"))
          (fs/copy-tree (fs/path upstream "src/cljc") (fs/path light-dir "app/src/cljc"))
          (fs/copy bench-src (fs/path light-dir "app/src/cljs/athens/bench.cljs") {:replace-existing true})
          (fs/copy-tree shims-dir (fs/path light-dir "shims"))
          (doseq [[sym jar] lib-jars
                  :when (not= sym 'org.clojure/clojurescript)]
            (extract-jar! jar (fs/path vendor-dir (id-name sym)) vendor-keep?))
          (port-light-app! (fs/path light-dir "app"))
          (port-light-vendor! vendor-dir (lib-jars 'org.clojure/clojurescript))
          (write-configs! out comps)
          (when fetch?
            (println "Warming shadow-cljs deps in" (str shadow-dir))
            (p/shell {:dir (str shadow-dir)} "clojure" "-P" "-M:shadow")))
        (Files/move out dest (make-array CopyOption 0))
        (println "Staged Athens Research into" (str dest)))
      (finally
        (fs/delete-tree work)))))

(let [args *command-line-args*
      fetch? (some #{"--fetch"} args)
      pos (vec (remove #{"--fetch"} args))
      unknown (filter #(str/starts-with? % "-") pos)]
  (check (and (= 2 (count pos)) (empty? unknown))
         "Usage: bb benchmarks/oss-apps/athens/stage.bb CACHE DEST [--fetch]" {:args args})
  (stage! (fs/absolutize (pos 0)) (fs/absolutize (pos 1)) (boolean fetch?)))
