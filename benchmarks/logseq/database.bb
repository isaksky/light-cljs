(require '[babashka.fs :as fs]
         '[clojure.edn :as edn]
         '[clojure.string :as str]
         '[rewrite-clj.node :as n]
         '[rewrite-clj.parser :as p])

(when-not (= 3 (count *command-line-args*))
  (throw (ex-info "Usage: database.bb INPUTS DEST CLJS_JAR" {})))

(def inputs (fs/real-path (first *command-line-args*)))
(def dest (fs/real-path (second *command-line-args*)))
(def here (fs/path (fs/parent (fs/absolutize *file*)) "database"))

(defn check [ok details]
  (when-not ok (throw (ex-info "Unexpected database input" details))))

(check (not (or (fs/starts-with? dest inputs) (fs/starts-with? inputs dest)))
       {:inputs inputs :dest dest})

(defn verified [path expected]
  (let [bytes (fs/read-all-bytes path)
        sha (format "%064x" (BigInteger. 1 (.digest (java.security.MessageDigest/getInstance "SHA-256") bytes)))]
    (check (= sha expected) {:file (str path) :actual sha})
    (String. bytes "UTF-8")))
(def libraries
  (:libraries (edn/read-string
               (verified (fs/path inputs "manifest.edn")
                         "6996dc9bd58fd351b5d56eee9ac1fdf2c8d33cdcde916fd867e75ecab6d94ab4"))))
(def coords
  '[datascript/datascript org.clojars.tiensonqin/persistent-sorted-set
    io.github.tonsky/extend-clj cljs-bean/cljs-bean com.cognitect/transit-cljs
    com.cognitect/transit-js datascript-transit/datascript-transit])

(defn resource [file] (slurp (fs/file here file) :encoding "UTF-8"))

(def ^:dynamic *source* nil)
(defn edit
  ([s from to] (edit s from to 1))
  ([s from to expected]
   (let [pattern (if (string? from) (re-pattern (java.util.regex.Pattern/quote from)) from)
         hits (count (re-seq pattern s))]
     (check (= hits expected) {:source *source* :pattern from
                               :expected expected :actual hits})
     (str/replace s pattern (if (string? to) (constantly to) to)))))

;; Use concrete syntax, including syntax quotes and comments. Never evaluate inputs.
(defn parse-at [s start]
  (let [idx (str/index-of s start)]
    (check idx {:source *source* :missing start})
    (p/parse-string (subs s idx))))

(defn specialize [s start choose]
  (let [node (parse-at s start)
        parts (mapv n/string (remove n/printable-only? (n/children node)))]
    (edit s (n/string node) (choose parts))))

(defn then-branch [s start] (specialize s start #(nth % 2)))
(defn macros [s cnt]
  (edit s #"#\?\(:clj(\s+\(defmacro )" (fn [[_ rest]] (str "#?(:lcljs" rest)) cnt))
(defn enable-helper
  ([s prefix] (enable-helper s prefix 1))
  ([s prefix cnt]
   (edit s (str "#?(:clj\n   " prefix) (str "#?(:lcljs\n   " prefix) cnt)))

(defn self-import [s]
  (edit s #"#\?\(:cljs\s+\(:require-macros\s+[^\)]+\)\)" ""))

(defn transit [s]
  (-> s
      (edit #"\[com\.cognitect\.transit :as t\][\s\S]*?\(:import \[goog\.math Long\]\)"
            "[logseq-port.transit-host :as t :refer [Long]])")
      (edit "ty/UUID" "t/TransitUUID" 7)
      (edit "ty/TaggedValue" "t/TaggedValue" 2)
      (edit "eq/hashCode" "t/hash" 2)
      (edit "ty/taggedValue" "t/tagged")
      (edit "ty/intValue" "t/integer")
      (edit "ty/bigInteger" "t/bigInt")
      (edit "ty/isBigInteger" "t/isBigInt")
      (edit "ty/bigDecimalValue" "t/bigDec")
      (edit "ty/isBigDecimal" "t/isBigDec")
      (edit "ty/" "t/" 12)
      (edit "gobj/get" "aget")
      (edit "gobj/set" "aset")
      ;; Queue seqs already dispatch through IndexedSeq or the concat seq.
      (edit #"cljs\.core/PersistentQueueSeq +list-handler\s+" "")
      (edit #"cljs\.core/KeySeq +list-handler\s+cljs\.core/ValSeq +list-handler"
            "js/Object                       (t/projection-handler list-handler map-handler)")
      ;; The no-clone/no-check path of PersistentArrayMap.fromArray.
      (edit "(cljs.core/PersistentArrayMap.fromArray arr true true)"
            "(PersistentArrayMap. nil (/ (alength arr) 2) arr nil)")
      (edit "(cljs.core/PersistentVector.fromArray arr true)" "(vec arr)")))

(defn bean [s]
  (-> s
      (edit "[goog.object :as gobj]" "[logseq-port.bean-interop :as interop]")
      (edit "gobj/get" "interop/lookup" 5)
      (edit "gobj/clone" "interop/copy-object" 3)
      (edit "gobj/forEach" "interop/for-each" 2)
      (edit "(.. js/cljs -core -PersistentArrayMap -EMPTY)" "(.-EMPTY PersistentArrayMap)" 2)
      (edit "(.. js/cljs -core -PersistentVector -EMPTY)" "(.-EMPTY PersistentVector)")
      (edit "(es6-entries-iterator (seq coll))" "(interop/EntryIterator. (seq coll))")
      (edit #"\(caching-hash coll (hash-(?:un)?ordered-coll) __hash\)"
            (fn [[_ f]] (str "(if (nil? __hash) (set! __hash (" f " coll)) __hash)")) 2)))

;; Entity and Bean expose identical JS iterators in separate namespaces.
(def entry-iterator (n/string (parse-at (resource "bean_interop.cljs") "(deftype EntryIterator ")))

(defn port [path s]
  (case path
    "me/tonsky/persistent_sorted_set.cljs"
    (-> s
        (edit "(deftype Iter [" "(defn- equiv-sequential [x y]
  (and (sequential? y)
       (loop [a (seq x) b (seq y)]
         (cond
           (nil? a) (nil? b)
           (nil? b) false
           (= (first a) (first b)) (recur (next a) (next b))
           :else false))))

(deftype Iter [")
        (edit "\n  (:require-macros\n   [me.tonsky.persistent-sorted-set.arrays :as arrays])" "")
        (edit "(Math/floor " "(js/Math.floor " 3))

    "me/tonsky/persistent_sorted_set/arrays.cljc"
    (-> (reduce then-branch s (repeat 5 "(if-cljs &env"))
        self-import (macros 7)
        (specialize "(if (identical? *target*" last))

    "extend_clj/core.cljc"
    (-> s self-import (macros 1)
        (then-branch "(if (cljs-env? &env)")
        (edit "[clojure.string :as str]" "[clojure.string :as str]\n    [logseq-port.db-interop]")
        (edit "goog/getUid" "logseq-port.db-interop/uid"))

    "datascript/util.cljc"
    (-> s (macros 5)
        (enable-helper "(def ^:private ^:dynamic *if+-syms")
        (enable-helper "(defn- " 3)
        (edit "(ns datascript.util" "(ns datascript.util\n  (:require [light.build :as build])")
        (edit "(System/getProperty \"datascript.debug\")" "(build/config :datascript.debug)")
        (edit "(util/" "(datascript.util/" 5))

    "datascript/db.cljc"
    (-> s self-import (macros 10)
        (edit "#?(:cljs [goog.array :as garray])" "[logseq-port.db-interop :as garray]\n    [clojure.string]")
        (edit "goog/exportSymbol" "garray/export-symbol!")
        (edit "(defn class-compare" "(defn- type->str [t]
  (or (.-cljs$lang$ctorStr t) (.join #js [t] \"\")))

(defn class-compare")
        (enable-helper "(defn patch-tag")
        (then-branch "(if cljs-env?\n       meta")
        (enable-helper "(defn- make-record-updatable-cljs")
        (enable-helper "(defn- -case-tree")
        ;; Call the CLJS generator without expanding the JVM generator.
        (edit "`(if-cljs
        ~(apply make-record-updatable-cljs name fields impls)
        ~(apply make-record-updatable-clj  name fields impls))"
              "(apply make-record-updatable-cljs name fields impls)")
        (edit "(num 0)" "0"))

    "datascript/parser.cljc" (-> s self-import (macros 1))

    "datascript/serialize.cljc"
    (-> (reduce then-branch s (repeat 2 "(if-cljs &env"))
        self-import (macros 2)
        (edit ":exclude [amap array?]" ":exclude [amap array? array]"))

    "datascript/impl/entity.cljc"
    (-> s (edit "[datascript.db :as db]" "[datascript.db :as db]\n    [logseq-port.db-interop :as db-interop]")
        (edit "goog/getUid" "db-interop/uid")
        (edit "(deftype Entity ["
              (str entry-iterator "\n\n"
                   "(defn- es6-entries-iterator [xs] (EntryIterator. (seq xs)))\n\n"
                   "(deftype Entity ["))
        (edit "goog/exportSymbol" "db-interop/export-symbol!"))

    "cognitect/transit.cljs" (transit s)

    "cljs_bean/core.cljs" (bean s)

    "cljs_bean/transit.cljs"
    ;; Keep the optional Transit dependency. A no-resolve call here would
    ;; target a browser global instead of the later CLJS namespace binding.
    (edit s #"\(\^:cljs\.analyzer/no-resolve (cognitect\.transit/->\w+Handler)\)"
          (fn [[_ handler]] (str "(@(resolve '" handler "))")) 3)
    s))

(defn check-host [js]
  (let [module (last (str/split js #"module\.exports = "))
        exports (set (map second (re-seq #"(?m)^\s+(\w+):\s+" module)))
        host (resource "transit_host.cljs")
        used (map second (re-seq #"\(\.-(\w+) transit\)" host))]
    (check (= 21 (count used) (count (set used))) {:bindings used})
    (doseq [name used]
      (check (exports name) {:missing-transit-export name}))))

(defn vendor-root [coord] (fs/path dest (:root (libraries coord))))

;; Validate the full file set before editing any of the seven copied roots.
(defn changes [coord]
  (let [dir (vendor-root coord)
        {:keys [root files]} (libraries coord)]
    (check (= dir (fs/real-path dir)) {:root dir})
    (let [paths (fs/glob dir "**" {:hidden true})]
      (check (and (not-any? fs/sym-link? paths)
                  (= (set (map #(fs/path dir %) (keys files)))
                     (set (remove fs/directory? paths))))
             {:root dir}))
    (for [[path sha] files
          :let [file (fs/path dir path)
                source (verified (fs/path inputs root path) sha)
                _ (verified file sha)
                result (binding [*source* path] (port path source))]
          :when (not= source result)]
      [file result])))

(def edits (into {} (mapcat changes coords)))
(def transit-root (vendor-root 'com.cognitect/transit-js))
(check-host (slurp (fs/file transit-root "com/cognitect/transit.js") :encoding "UTF-8"))

;; Keep the verified Maven JS off the classpath. The host supplies transit-js.
(def old (fs/path dest "old"))
(check (not (fs/sym-link? old)) {:old old})
(fs/create-dirs old)
(def backup (fs/path old (fs/file-name transit-root)))
(check (not (fs/exists? backup {:nofollow-links true})) {:backup backup})
(fs/move transit-root backup)
(fs/create-dir transit-root)

(doseq [[coord file] [['io.github.tonsky/extend-clj "db_interop.cljs"]
                      ['cljs-bean/cljs-bean "bean_interop.cljs"]
                      ['com.cognitect/transit-js "transit_host.cljs"]]]
  (let [dir (fs/create-dir (fs/path (vendor-root coord) "logseq_port"))]
    (fs/copy (fs/path here file) (fs/path dir file))))

;; Replace files by rename so even hard-linked copies leave inputs untouched.
(doseq [[file source] edits]
  (let [tmp (fs/create-temp-file {:dir (fs/parent file)})]
    (fs/write-bytes tmp (.getBytes source "UTF-8"))
    (fs/move tmp file {:replace-existing true})))
