;; Adapt the pinned core.async sources to light-cljs's single macro/runtime namespace.
(require '[babashka.fs :as fs]
         '[clojure.string :as str])

(def artifact "org.clojure--core.async")
(def resources (fs/path (fs/parent (fs/absolutize *file*)) "async"))

(defn support [file]
  (slurp (fs/file resources file)))

(defn sha256 [bytes]
  (let [digest (.digest (java.security.MessageDigest/getInstance "SHA-256") bytes)]
    (apply str (map #(format "%02x" (bit-and 255 %)) digest))))

(defn fingerprint [root]
  (let [files (fs/glob root "**" {:hidden true})]
    (when (some fs/sym-link? files)
      (throw (ex-info "Unexpected link in core.async" {:root root})))
    (-> (into (sorted-map)
              (for [f files :when (fs/regular-file? f)]
                [(fs/unixify (fs/relativize root f)) (sha256 (fs/read-all-bytes f))]))
        pr-str (.getBytes "UTF-8") sha256)))

(defn check-pin! [root]
  (when-not (= "d9798e6d3cecd5b40b62350f80c68ea5f0c0e997f3b47200172cfff3833d5868"
               (fingerprint root))
    (throw (ex-info "Expected the complete core.async 1.8.741 source set" {:root root}))))

;; Slice text at named boundaries. Never read or evaluate upstream forms.
(defn position [s marker]
  (or (str/index-of s marker)
      (throw (ex-info "Missing core.async source marker" {:marker marker}))))

(defn section [s start end]
  (subs s (position s start) (position s end)))

(defn splice [s start end replacement]
  (str (subs s 0 (position s start)) replacement (subs s (position s end))))

(defn edit [s marker replacement]
  (position s marker)
  (str/replace s marker replacement))

(defn runtime [s macros]
  (let [alts (section s "(defn ioc-alts!" "(defn mix")
        go (-> (section macros "(defmacro go\n" "(defn do-alt")
               (splice "(-> (f#)" "]\n          (cljs.core.async.impl.ioc-helpers/run"
                       "(let [s# (f#)]
                       (aset s# cljs.core.async.impl.ioc-helpers/USER-START-IDX c#)
                       s#)")
               str/trimr)
        alt (-> (section macros "(defmacro alt!" "(defmacro go-loop")
                (splice "block.\n\n  Each clause" "  [& clauses]" "block.\"\n")
                (edit "(do-alt 'alts!" "(ioc/do-alt 'cljs.core.async/alts!")
                str/trimr)
        go-loop (-> (subs macros (position macros "(defmacro go-loop"))
                    (edit "`(go (loop" "`(cljs.core.async/go (loop")
                    str/trimr)]
    (-> s
        (splice "[goog.array" "(defn- fn-handler" "[cljs.core.async.impl.ioc-macros :as ioc]))\n\n")
        (edit "(defn- random-array" (str (support "shuffle.cljs") "\n(defn- random-array"))
        (edit "garray/shuffle" "shuffle-array!")
        (edit alts "")
        (edit ";;;;;;; channel ops"
              (str alts go "\n\n" alt "\n\n" go-loop "\n\n;;;;;;; channel ops")))))

(defn alias-ns [runtime forwards]
  (str "(ns clojure.core.async\n  "
       (section runtime "(:refer-clojure" "\n    (:require")
       "\n  (:require [cljs.core.async :as a]))\n\n"
       (apply str (for [[_ f] (re-seq #"(?m)^\(defn (\S+)" runtime)]
                    (str "(def " f " a/" f ")\n")))
       "\n" forwards))

;; Inline writes where the generated form will be compiled in the calling
;; namespace. Only the library itself has the ioc/aset-all! macro in scope.
(defn inline-writes [s]
  (-> s
      (edit "(defmacro aset-all!" "(defn- emit-aset-all")
      (edit "`(let [~arr-sym" "`(let* [~arr-sym")
      (edit ";; State monad stuff"
            "(defmacro aset-all! [arr & more]
  (apply emit-aset-all arr more))

;; State monad stuff")
      (edit "`(aset-all! ~state-sym ~@results)" "(apply emit-aset-all state-sym results)")
      (edit "(aset-all! ~state-sym ~EXCEPTION-FRAMES ("
            "~(emit-aset-all state-sym EXCEPTION-FRAMES `(")
      (splice " ` (aset-all! ~state-sym" "]]\n              i)"
              "\n                     (emit-aset-all state-sym STATE-IDX handler-idx CURRENT-EXCEPTION nil)")
      (edit "state-val-sym (gensym \"state_val_\")"
            "state-val-sym (gensym \"state_val_\")
        state-machine-sym (gensym \"state_machine_\")
        ex-sym (gensym \"ex_\")")
      (edit "state-machine#" "~state-machine-sym")
      (edit "ex#" "~ex-sym")
      (splice "(aset-all! (make-array" "\n         ([~state-sym]"
              "~(emit-aset-all `(make-array ~state-arr-size)
                             FN-IDX state-machine-sym
                             STATE-IDX (:start-block machine)))")
      (str/replace #"\(aset-all! ~state-sym\s+~STATE-IDX \(first \(aget ~state-sym ~EXCEPTION-FRAMES\)\)\)"
                   "~(emit-aset-all state-sym STATE-IDX `(first (aget ~state-sym ~EXCEPTION-FRAMES)))")
      ;; The remaining writes take only symbols and keywords.
      (str/replace #"\(aset-all! ~state-sym\s+([^()]+)\)"
                   (fn [[_ args]]
                     (str "~(emit-aset-all state-sym "
                          (-> args (str/replace #"\s+" " ") (str/replace "~" "")) ")")))))

(defn ioc [s macros promise]
  (-> s
      (splice "  (:require [clojure.pprint" "(def ^:const FN-IDX"
              "  (:require [clojure.set :refer [intersection]]
            [clojure.string :as str]
            [light.build :as build]))

")
      (splice "(defn print-plan" "(defn set-block" "")
      (edit "(list? assignee)" "(seq? assignee)")
      (edit "(Exception." "(js/Error.")
      (splice "(let [^clojure.lang.MultiFn" "(defn default-sexpr"
              "(get-method sexpr-to-ssa x))\n\n")
      (edit "(instance? JSValue x) :js-value"
            "(array? x) :js-array
                          (object? x) :js-object")
      (splice "(defmethod -item-to-ssa :js-value" "(defmethod -item-to-ssa :set" "")
      ;; Give state dispatch a stable order across engines.
      (edit "(:blocks machine)))))" "(sort-by key (:blocks machine))))))")
      inline-writes
      (splice "(defmethod sexpr-to-ssa 'fn*" "(defn terminate-custom" "")
      (splice "(defn fixup-aliases" "(defmethod -item-to-ssa :default"
              (str (section macros "(defn do-alt" "(defmacro alt!")
                   (edit promise "(defmacro <p!" "(defn- expand-promise") "\n"
                   (support "expand.cljs") "\n"))))

(defn stage [root]
  (let [source #(slurp (fs/file root "cljs/core" %))
        macros (source "async.clj")
        runtime (runtime (source "async.cljs") macros)
        interop (source "async/interop.clj")
        promise (subs interop (position interop "(defmacro <p!"))
        shim (source "async/macros.clj")
        forwards (support "forward.cljs")]
    (merge
     (into {} (for [name ["protocols" "buffers" "channels" "timers"]
                    :let [file (str "async/impl/" name ".cljs")]]
                [(str "cljs/core/" file) (source file)]))
     {"cljs/core/async.cljs" runtime
      "cljs/core/async/impl/ioc_macros.cljs" (ioc (source "async/impl/ioc_macros.clj") macros promise)
      "cljs/core/async/impl/ioc_helpers.cljs"
      (edit (source "async/impl/ioc_helpers.cljs") "])\n  (:require-macros " "]\n            ")
      "cljs/core/async/impl/dispatch.cljs"
      (-> (source "async/impl/dispatch.cljs")
          (edit "\n            [goog.async.nextTick]))" (str "))\n\n" (str/trimr (support "next_tick.cljs"))))
          (edit "goog.async.nextTick" "next-tick"))
      "cljs/core/async/interop.cljs"
      (str (edit (source "async/interop.cljs") "  (:require-macros [cljs.core.async.interop])\n" "")
           "\n\n" promise)
      "cljs/core/async/macros.cljs"
      (str (subs shim 0 (position shim ";; Idea taken")) forwards)
      "clojure/core/async.cljs" (alias-ns runtime forwards)
      "clojure/core/async/interop.cljs" (support "interop.cljs")})))

(let [[inputs dest _] *command-line-args*]
  (when-not (= 3 (count *command-line-args*))
    (throw (ex-info "Usage: async.bb INPUTS DEST CLJS_JAR" {})))
  (let [src (fs/path inputs "vendor" artifact)
        dest (fs/real-path dest)
        vendor (fs/path dest "vendor")
        root (fs/path vendor artifact)
        old (fs/path dest "old")
        backup (fs/path old artifact)]
    (when (or (fs/starts-with? dest (fs/real-path inputs)) (fs/same-file? src root)
              (some fs/sym-link? [vendor root old backup])
              (fs/exists? backup))
      (throw (ex-info "Expected a private core.async destination" {:dest dest})))
    (check-pin! src)
    (check-pin! root)
    (let [files (stage src)]
      (fs/create-dirs old)
      (fs/move root backup)
      (doseq [[path content] files]
        (let [out (fs/file root path)]
          (fs/create-dirs (fs/parent out))
          (spit out content))))))
