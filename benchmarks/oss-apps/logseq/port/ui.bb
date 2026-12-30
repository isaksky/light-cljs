#!/usr/bin/env bb
(ns ui
  (:require [babashka.fs :as fs]
            [clojure.edn :as edn]
            [clojure.string :as str]))

(def resources (fs/path (fs/parent (fs/absolutize *file*)) "ui"))
(defn resource [name] (slurp (fs/file resources name) :encoding "UTF-8"))

(defn check [ok message data]
  (when-not ok (throw (ex-info message data))))

(defn checked-source [path sha]
  (check (fs/regular-file? path {:nofollow-links true}) "Expected a regular file" {:path path})
  (let [bytes (fs/read-all-bytes path)
        md (java.security.MessageDigest/getInstance "SHA-256")]
    (check (= sha (format "%064x" (BigInteger. 1 (.digest md bytes))))
           "Unexpected source digest" {:file (str path)})
    (String. bytes "UTF-8")))

;; The match macro supports the pinned callers' pattern language. SCI's
;; option conversion is specific to the frontend wrapper.
(def callers
  {"components/block.cljs" "2e6c9a6fbbc6f10b51d4defa02e0bac4f8d8b94f7eb7bd2522e4a9e5d31b0760"
   "extensions/html_parser.cljs" "501dc288e7a46350666cef265265506e34f7584cc6b29392b59ed09e411699a7"
   "handler/export/common_impl.cljs" "5e39bcc9b1c29aebabceb4f5e18c292f8a0da3737e23e18b1e353e8e15d451d0"
   "extensions/sci.cljs" "4bcd181631b47c2cc0d0670882586b9dd2e2c4751569f67e0b37e2202cf348bd"})

(def libraries '[io.factorhouse/hsx io.github.logseq/rfx funcool/promesa
                 org.babashka/sci org.clojure/core.match])

(defn library-sources [inputs dest {:keys [root files]}]
  (let [dir (fs/path dest root)]
    (check (fs/directory? dir {:nofollow-links true}) "Expected a vendor directory" {:root root})
    (check (= (set (keys files))
              (set (for [p (fs/glob dir "**" {:hidden true})
                         :when (not (fs/directory? p {:nofollow-links true}))]
                     (fs/unixify (fs/relativize dir p)))))
           "Expected a clean vendor copy" {:root root})
    (doseq [[file sha] files]
      (checked-source (fs/path dir file) sha))
    [root (into {} (for [[file sha] files]
                     [file (checked-source (fs/path inputs root file) sha)]))]))

(defn sources [inputs dest]
  (let [manifest (checked-source (fs/path inputs "manifest.edn")
                                 "6996dc9bd58fd351b5d56eee9ac1fdf2c8d33cdcde916fd867e75ecab6d94ab4")
        lock (:libraries (edn/read-string manifest))]
    (doseq [[file sha] callers]
      (checked-source (fs/path inputs "original/src/main/frontend" file) sha))
    (into {} (map #(library-sources inputs dest (lock %)) libraries))))

(defn edit [s n pattern replacement]
  (let [re (if (string? pattern) (re-pattern (java.util.regex.Pattern/quote pattern)) pattern)
        hits (count (re-seq re s))]
    (check (= n hits) "Unexpected edit count" {:expected n :actual hits :pattern (str pattern)})
    (str/replace s pattern replacement)))

;; Merge HSX's macro and runtime namespaces. Replace only the JVM signature
;; helper and Closure calls. The two deps.cljs files only declare npm inputs.
(defn components [hsx rfx]
  (let [macros (-> (hsx "io/factorhouse/hsx/core.clj")
                   (edit 1 "(ns io.factorhouse.hsx.core\n  (:require [cljs.core :as core]))\n"
                         (str (resource "sigs.inc") "\n"))
                   (edit 1 "(#'core/sigs fdecl)" "(component-sigs fdecl)"))
        runtime (dissoc hsx "deps.cljs" "io/factorhouse/hsx/core.clj")]
    (merge
     (-> (update-vals runtime #(edit % 1 "[goog.object :as obj]" "[io.factorhouse.hsx.object :as obj]"))
         (assoc "io/factorhouse/hsx/object.cljs" (resource "object.cljs"))
         (update "io/factorhouse/hsx/tag.cljs" edit 1 "goog.object/get" "obj/get")
         (update "io/factorhouse/hsx/props.cljs" edit 1 "goog.object/get" "obj/get")
         (update "io/factorhouse/hsx/core.cljs"
                 #(-> %
                      (edit 1 "  (:require-macros [io.factorhouse.hsx.core])\n" "")
                      (edit 1 "(goog-define USE_MEMO true)"
                            "(goog-define USE_MEMO true)\n(goog-define DEBUG true)")
                      (edit 3 "js/goog.DEBUG" "DEBUG")
                      (str "\n" macros))))
     (-> (dissoc rfx "deps.cljs")
         (update "io/factorhouse/rfx/queues/stable.cljc"
                 #(-> %
                      (edit 1 "\n            #?(:cljs [goog.async.nextTick])" "")
                      (edit 1 "(def next-tick" (str (resource "tick.inc") "\n(def next-tick"))
                      (edit 1 "#?(:cljs goog.async.nextTick" "#?(:cljs (fn [cb] (@scheduler cb))")))))))

;; Retain the promise implementation, including scheduling and cancellation.
;; Only debug formatting needs object IDs.
(defn promise-module [s]
  (let [exports (map second (re-seq #"(?m)^  self\.(\w+) = " s))]
    (check (= 13 (count exports) (count (set exports))) "Unexpected promise exports" {:exports exports})
    (-> s
        (edit 1 #"(?s)goog\.provide\(\"promesa\.impl\.promise\"\);.*?const root = goog\.global;"
              "const self = {};
{
  const root = globalThis;
  const ids = new WeakMap();
  let lastId = 0;
  function getUid(o) {
    if (!ids.has(o)) ids.set(o, ++lastId);
    return ids.get(o);
  }")
        (edit 15 "goog.getUid(" "getUid(")
        (edit 1 "goog.isObject(o)" "(o !== null && typeof o === \"object\") || typeof o === \"function\"")
        (edit 1 #"\}\);\s*\z" (str "}\nexport const { " (str/join ", " exports) " } = self;\n")))))

(defn promise-import [s]
  ;; ESM imports resolve relative to the emitted program in the destination.
  (edit s 1 "[promesa.impl.promise :as impl]"
        "[\"./vendor/funcool--promesa/promesa/impl/promise.js\" :as impl]"))

(defn promesa [src]
  (-> (select-keys src ["promesa/core.cljc" "promesa/exec.cljc" "promesa/impl.cljc"
                        "promesa/protocols.cljc" "promesa/util.cljc" "promesa/impl/promise.js"])
      (update "promesa/impl/promise.js" promise-module)
      (update "promesa/core.cljc"
              #(-> %
                   (edit 1 "  #?(:cljs (:require-macros [promesa.core]))\n" "")
                   (edit 1 "(goog/inherits TimeoutException js/Error)"
                         "(js/Object.setPrototypeOf (.-prototype TimeoutException) (.-prototype js/Error))")))
      (update "promesa/exec.cljc" edit 1 "   #?(:cljs [goog.object :as gobj])\n" "")
      (update "promesa/exec.cljc" promise-import)
      (update "promesa/impl.cljc" promise-import)))

(defn replacements [src]
  (let [codec {"logseq_sci/values.cljc" (resource "values.cljc")}]
    {"vendor/hsx-and-rfx" (components (src "vendor/io.factorhouse--hsx")
                                     (src "vendor/io.github.logseq--rfx"))
     "vendor/funcool--promesa" (promesa (src "vendor/funcool--promesa"))
     "vendor/org.clojure--core.match" {"cljs/core/match.lcljs" (resource "match.lcljs")}
     "vendor/org.babashka--sci" (assoc codec "sci/core.cljs" (resource "sci.cljs"))
     ;; Separate stock CLJS source root for the external logseq-sci-host module.
     "host" (assoc codec "exports.edn" (resource "exports.edn"))}))

(defn stage! [inputs dest]
  (check (not (or (fs/starts-with? dest inputs) (fs/starts-with? inputs dest)))
         "Use separate input and destination trees" {})
  (doseq [subdir ["vendor" "old" "old/vendor"]]
    (check (not (fs/sym-link? (fs/path dest subdir))) "Unexpected link" {:dir subdir}))
  (let [src (sources inputs dest)
        outputs (replacements src)]
    (doseq [p (concat (for [root (keys src)] (fs/path dest "old" root))
                      [(fs/path dest "host") (fs/path dest "vendor/hsx-and-rfx")])]
      (check (not (fs/exists? p {:nofollow-links true})) "Destination conflict" {:path p}))
    (fs/create-dirs (fs/path dest "old/vendor"))
    (doseq [root (keys src)]
      (fs/move (fs/path dest root) (fs/path dest "old" root)))
    (doseq [[root files] outputs [rel content] files]
      (let [file (fs/file dest root rel)]
        (fs/create-dirs (fs/parent file))
        (spit file content :encoding "UTF-8")))))

(let [[inputs dest _jar] *command-line-args*]
  (check (= 3 (count *command-line-args*)) "Usage: ui.bb INPUTS DEST CLJS_JAR" {})
  (stage! (fs/real-path inputs) (fs/real-path dest)))
