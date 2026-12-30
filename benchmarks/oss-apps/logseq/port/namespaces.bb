;; Adapt the pinned browser sources without loading the libraries.
(require '[babashka.fs :as fs]
         '[clojure.edn :as edn]
         '[clojure.string :as str]
         '[edamame.core :as reader]
         '[rewrite-clj.node :as n]
         '[rewrite-clj.parser :as parser])
(import '[java.util.zip ZipFile] '[java.security MessageDigest])

(defn check [ok info]
  (when-not ok (throw (ex-info "Unexpected vendor source" info))))

(check (= 3 (count *command-line-args*)) {:usage "namespaces.bb INPUTS DEST CLJS_JAR"})
(def inputs (fs/real-path (first *command-line-args*)))
(def dest (fs/real-path (second *command-line-args*)))
(def jar (last *command-line-args*))
(check (not (.startsWith dest inputs)) {:destination dest})

(defn pinned [file expected]
  (let [data (fs/read-all-bytes file)
        digest (.digest (MessageDigest/getInstance "SHA-256") data)]
    (check (= expected (format "%064x" (BigInteger. 1 digest))) {:sha256 file})
    data))

;; Use the acquisition manifest as the index and content lock. Each selected
;; classpath resource must have one owner. Only read files we actually edit.
(def libraries
  (-> (pinned (fs/path inputs "manifest.edn")
              "6996dc9bd58fd351b5d56eee9ac1fdf2c8d33cdcde916fd867e75ecab6d94ab4")
      (String. "UTF-8") edn/read-string :libraries vals))
(def pending (atom {}))
(defn change! [path f]
  (let [owners (filter #((:files %) path) libraries)
        {:keys [root files]} (first owners)]
    (check (= 1 (count owners)) {:resource path})
    (let [src (fs/path dest root path)
          companion? (str/ends-with? path ".clj")
          target (if companion? (fs/path (str src "c")) src)]
      (check (= src (fs/real-path src)) {:link src})
      (when companion?
        (check (not (fs/exists? target {:nofollow-links true})) {:collision target}))
      (let [source (or (@pending target) (String. (pinned src (files path)) "UTF-8"))]
        (swap! pending assoc target (f source))))))

;; rewrite-clj renders newlines as LF. Match the original line endings when
;; replacing parsed forms. Plain text edits leave surrounding bytes alone.
(defn rewrite! [path f]
  (change! path #(if (str/includes? % "\r\n")
                   (str/replace (f (str/replace % "\r\n" "\n")) "\n" "\r\n")
                   (f %))))

(defn edit
  ([s a b] (edit s a b 1))
  ([s a b expected]
   (let [hits (count (re-seq (re-pattern (java.util.regex.Pattern/quote a)) s))]
     (check (= hits expected) {:expected expected :hits hits :target a})
     (str/replace s a b))))

;; Select one whole form by its unique prefix, leaving comments and layout intact.
(defn node-at [s prefix]
  (let [i (str/index-of s prefix)]
    (check (and i (= i (str/last-index-of s prefix))) {:prefix prefix})
    (parser/parse-string (subs s i))))
(defn form-at [s prefix] (n/string (node-at s prefix)))
(defn forms [node] (remove n/printable-only? (n/children node)))

;; In the combined namespace, discard self-imports and merge external macros
;; into :require. Keep priority-map's two distinct aliases for cljs.core.
(defn libspec [spec] (if (symbol? spec) [spec] spec))
(defn add-spec [specs [lib & {:keys [as refer only] :as opts}]]
  (check (every? #{:as :refer :only :include-macros} (keys opts)) {:lib lib :options opts})
  (let [lib (if (= lib 'cljs.core.async.macros) 'cljs.core.async lib)
        i (first (keep-indexed (fn [i [k alias]]
                                 (when (and (= k lib) (or (nil? as) (nil? alias) (= as alias))) i))
                               specs))
        [_ alias names] (get specs i)]
    (assoc specs (or i (count specs)) [lib (or as alias) (distinct (concat names refer only))])))

(defn requires [specs]
  (let [imports (for [[lib alias names] (reduce add-spec [] (map libspec specs))]
                  (cond-> [lib] alias (conj :as alias) (seq names) (conj :refer (vec names))))]
    (str "(:require " (str/join "\n            " (map pr-str imports)) ")")))

(defn read-header [s]
  (reader/parse-string s {:read-cond :allow :features #{:lcljs :cljs}}))

(defn namespace-edit [source shared?]
  (let [node (first (forms (parser/parse-string-all source)))
        header (n/string node)
        [_ this & body] (read-header header)
        clauses (filter seq? body)
        specs (fn [kinds] (mapcat rest (filter #(kinds (first %)) clauses)))
        macros (specs #{:require-macros :use-macros})
        external (remove #(= this (first (libspec %))) macros)
        req (specs #{:require})
        merged (when (or (seq external) (some #{:include-macros} (flatten req)))
                 (requires (concat req (specs #{:use}) external)))
        render (fn [node]
                 (let [s (n/string node)
                       kind (when (#{:list :reader-macro} (n/tag node))
                              (ffirst (read-header (str "[" s "]"))))]
                   (case kind
                     (:require-macros :use-macros)
                     (if shared? (str "#?@(:lcljs [] :default [" s "])") "")
                     :use ""
                     :require (cond (nil? merged) s
                                    shared? (str "#?(:lcljs " merged " :default " s ")")
                                    :else merged)
                     s)))
        result (str "(" (apply str (map render (n/children node))) ")")]
    (check (and (seq macros) (not-any? #{:require-macros :use-macros :include-macros}
                                       (flatten (read-header result)))) {:namespace this})
    (edit source header result)))

(doseq [path ["camel_snake_kebab/core.cljc" "cljs_http/client.cljs" "cljs_http/core.cljs"
              "lambdaisland/glogi.cljs" "cljc/java_time/extn/calendar_awareness.cljc"
              "instaparse/abnf.cljc" "instaparse/core.cljc" "instaparse/gll.cljc"
              "instaparse/repeat.cljc" "reitit/impl.cljc" "cljs/cache.cljs"
              "clojure/core/rrb_vector.cljs" "clojure/core/rrb_vector/rrbt.cljs"
              "clojure/test/check/generators.cljc" "clojure/test/check/properties.cljc"
              "dommy/core.cljs" "tailrecursion/priority_map.cljs" "tick/core.cljc" "tongue/macro.cljc"]]
  (rewrite! path #(namespace-edit % (str/ends-with? path ".cljc"))))

;; Expose reviewed :clj definitions to the browser macro host as well.
(defn expose [s prefix]
  (let [branch (node-at s (str "#?(:clj" prefix))
        [feature body & more] (forms (second (forms branch)))
        form (n/string body)]
    (check (and (= ":clj" (n/string feature)) (empty? more)) {:branch prefix})
    (edit s (n/string branch) (str "#?(:lcljs " form " :clj " form ")"))))
(doseq [[path prefix] [["instaparse/abnf.cljc" "\n   (defmacro precompile-cljs-grammar"]
                       ["instaparse/core.cljc" "\n   (defmacro defparser"]
                       ["instaparse/gll.cljc" " (do\n\n(defonce PRINT"]
                       ["instaparse/gll.cljc" "\n   (defmacro success"]
                       ["tick/core.cljc" "\n   (defmacro modify-printing-of-time-literals-if-enabled!"]
                       ["tongue/macro.cljc" "\n(defmacro with-spec"]
                       ["tongue/macro.cljc" "\n(defmacro if-some-reduced"]]]
  (rewrite! path #(expose % prefix)))

;; Use the upstream defaults when JVM properties are unavailable.
(change! "tick/core.cljc"
  #(edit % "#?(:clj\n   (defonce\n" "#?(:lcljs (defonce ^:dynamic *time-literals-printing* true) :clj (defonce\n"))
(rewrite! "cljc/java_time/extn/calendar_awareness.cljc"
  #(let [branch (form-at % "#?(:clj (not= \"true\" (System/getProperty")]
     (edit % branch (str "#?(:lcljs true :default " branch ")"))))

;; .clj sources supply shared companions. Dommy defines as-str in both halves.
(doseq [path ["lambdaisland/glogi.clj" "instaparse/macros.clj" "dommy/core.clj"
              "cljs/cache.clj" "clojure/core/rrb_vector/macros.clj"]]
  (change! path identity))
(change! "hiccups/core.clj" #(edit % "(:import [clojure.lang IPersistentVector ISeq])" ""))
(change! "dommy/utils.clj" identity)
(change! "dommy/utils.cljs" #(edit % (form-at % "(defn as-str\n") ""))

;; Use the same CLJS reduction, comparison and array helpers as the pinned core.
(pinned jar "d019b73177e4805748f4ee995c4cfcd14ebf28bff685a84059813fbe4e8c878f")
(def core (with-open [z (ZipFile. jar)]
            (slurp (.getInputStream z (.getEntry z "cljs/core.cljs")) :encoding "UTF-8")))
(defn helper [decl] (form-at core (str "(defn" decl)))

(change! "flatland/ordered/map.cljs"
  #(edit % "(es6-entries-iterator (seq kvs))"
           "(es6-iterator (map (fn [[k v]] (array k v)) (seq kvs)))"))

(change! "tailrecursion/priority_map.cljs"
  #(-> %
       (edit "(deftype PersistentPriorityMap" "(declare empty-priority-map)\n\n(deftype PersistentPriorityMap")
       (edit "tailrecursion.priority-map.PersistentPriorityMap.EMPTY" "empty-priority-map" 4)
       (edit "(set! empty-priority-map" "(def ^:private empty-priority-map")))

(change! "cljs/cache.clj"
  #(-> %
       (edit "(.iterator ~base-field)" "(cljs.core/-iterator ~base-field)")
       (edit "('-conj ~base-field" "(cljs.core/-conj ~base-field")
       (edit "('-empty ~base-field" "(cljs.core/-empty ~base-field")))

(def base "clojure/core/rrb_vector/")
(defn rrb! [file f] (change! (str base file) f))
(rrb! "nodes.cljs"
  #(-> %
       (edit "(def empty-node cljs.core.PersistentVector.EMPTY_NODE)"
             (str (edit (helper "- array-copy\n") "defn-" "defn") "\n\n"
                  "(defn ->VectorNode [edit arr] (js-obj \"edit\" edit \"arr\" arr))\n"
                  "(def empty-node (->VectorNode nil (make-array 32)))"))
       (edit "(VectorNode." "(->VectorNode")))
(rrb! "trees.cljs"
  #(edit % ":refer [regular?" ":refer [->VectorNode regular?"))
(rrb! "transients.cljs"
  #(-> %
       (edit ":refer [regular?" ":refer [->VectorNode array-copy regular?")
       (edit "(VectorNode." "(->VectorNode" 2)))
(rrb! "macros.clj"
  #(-> %
       (edit "(defmacro ^:private gen-vector-method" "(defmacro gen-vector-method")
       (edit "cljs.core/PersistentVector.EMPTY_NODE" "clojure.core.rrb-vector.nodes/empty-node")))
(def helpers (str/join "\n\n" (map helper ["- ci-reduce" "- equiv-sequential"
                                            "- vector-index-out-of-bounds" " ^:private compare-indexed"])))
;; Light-cljs vectors cannot share the private CLJS vector tree. Copy elements
;; and retain metadata when converting to RRB.
(def conversion
  "(defn- from-indexed [v]
  (reduce conj (Vector. 0 5 empty-node (array) (meta v) nil) v))

(extend-protocol AsRRBT
  cljs.core/PersistentVector
  (-as-rrbt [this] (from-indexed this))
  cljs.core/Subvec
  (-as-rrbt [this] (from-indexed this)))")
(rrb! "rrbt.cljs"
  #(-> %
       (edit ":refer [regular?" ":refer [->VectorNode array-copy regular?")
       (edit "(defprotocol IVecImpl" (str helpers "\n\n(defprotocol IVecImpl"))
       (edit "cljs.core.List.EMPTY" "()")
       (edit "cljs.core.PersistentVector.EMPTY" "[]" 2)
       (edit "(RSeq. this (dec cnt) nil)" "(map (fn [i] (nth this i)) (range (dec cnt) -1 -1))")
       (edit "(Box. 0)" "(js-obj \"val\" 0)" 2)
       (edit (form-at % "(extend-protocol AsRRBT") conversion)))

;; Resolve only the four converters used by the pinned defconversion forms.
(defn conversions [source]
  (-> source
      (edit "(:require [camel-snake-kebab.internals.alter-name"
            "(:require #?(:lcljs [clojure.string])\n            [camel-snake-kebab.internals.alter-name")
      (edit "#?(:cljs\n   (defn resolve [sym]"
            "#?(:lcljs\n   (defn resolve [sym]
     (case (str sym)
       \"clojure.string/capitalize\" clojure.string/capitalize
       \"clojure.string/lower-case\" clojure.string/lower-case
       \"clojure.string/upper-case\" clojure.string/upper-case
       \"camel-snake-kebab.internals.misc/capitalize-http-header\" camel-snake-kebab.internals.misc/capitalize-http-header
       (throw (ex-info \"Unknown case converter\" {:symbol sym}))))
   :cljs
   (defn resolve [sym]")))

(def here (fs/parent (fs/absolutize *file*)))
(defn hiccups [source]
  (let [marker "(defmethod compile-element ::all-literal"]
    (-> source
        (edit marker (str (slurp (fs/file here "namespaces" "literal.txt")) "\n" marker))
        (edit "(eval element)" "#?(:lcljs (literal-value element) :default (eval element))"))))

(change! "camel_snake_kebab/internals/macros.cljc" conversions)
(change! "hiccups/core.clj" hiccups)
;; Missing optional captures are JS undefined. Return nil across the macro boundary.
(change! "hiccups/runtime.cljs" #(edit % "{:id id" "{:id (or id nil)"))

;; Expand namespace maps in Clerk metadata.
(doseq [unit ["core" "card" "parameters" "scheduler"]]
  (change! (str "open_spaced_repetition/cljc_fsrs/" unit ".cljc")
    #(edit % "#:nextjournal.clerk{:visibility {:code :show, :result :show}, :toc true}"
             "{:nextjournal.clerk/visibility {:code :show, :result :show}, :nextjournal.clerk/toc true}")))

;; Install protocols at module initialization, when JS-Joda constructors exist.
(change! "java/time.cljs"
  #(str (edit % "(extend-protocol IComparable"
                "(defn- install-protocols! []\n(extend-protocol IComparable")
        "\n)\n(install-protocols!)\n"))

;; Validate every transformation before publishing. Replace files even on
;; hard-linked copies so the source archive tree can never be modified.
(check (= 38 (count @pending)) {:outputs (count @pending)})
(doseq [[target text] @pending]
  (let [tmp (fs/create-temp-file {:dir (fs/parent target)})]
    (try
      (spit (fs/file tmp) text :encoding "UTF-8")
      (fs/move tmp target {:replace-existing true})
      (finally (fs/delete-if-exists tmp)))))
