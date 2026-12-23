(require '[babashka.fs :as fs]
         '[clojure.string :as str])

;; Pin just the files we edit, after package imports and macro requires.
(def pins
  [["deps/shui/src/logseq/shui/ui.cljs" "753c187ae129ed20336e8b50ffcfd4f3b198e74c0132d11b0280bad8decda62b"]
   ["src/main/frontend/core.cljs" "a54f36ece02eb087a92b92dfe8d0f3543e6b983b0297157707da24ef1f2d08d9"]
   ["src/main/frontend/handler/common/developer.cljs" "79a9090b36a800ed7570d1d14b0bb0033051f8e97771584cb43d0716bd7e77a0"]
   ["src/main/frontend/handler/db_based/export.cljs" "fe881122f6ca00366ad172625ca8244ba04586db161d068367900184fcfcdee1"]
   ["src/main/frontend/handler/db_based/import.cljs" "ffb0707b75746dcda1f1a2c51367c34a71868265762ebbd0b9ec921353a368ba"]
   ["src/main/frontend/handler/notification.cljs" "ec0a7a30e5c00c184d6684d4a8657fbdb48c40e223c756bee5a9ded3e1e13a40"]
   ["src/main/frontend/handler/profiler.cljs" "a1951d2a20c746b881b6f80146053401a50373dd30aaae59158555e2d95df243"]
   ["src/main/frontend/handler/user.cljs" "1920d2de0f03dda418c9c517592f648d70718ff23a5f658d2c310f4c3fc2cbda"]
   ["src/main/frontend/modules/layout/core.cljs" "0288497d29586ff7b0a4acaef7452bca2106064efe9cf76efb3c5a79844f4d3e"]
   ["src/main/frontend/modules/shortcut/config.cljs" "b8411a01b6430a65ef7a4cb17d032d9de89f87653431de19edbb0d55ab1d41f6"]
   ["src/main/logseq/api.cljs" "fa3a4958d145c130658093d3b06bdbee888e03430563794d13caa40ec3ebf4dc"]
   ["src/main/logseq/sdk/assets.cljs" "482df8aeedd1c3024e1ba7c443da0ed66f22086e42b565a46122831a095b9ae3"]
   ["src/main/logseq/sdk/core.cljs" "013aad549a42f1b3686d9fff3edd4774b4a0581826589b97be489038532e5107"]
   ["src/main/logseq/sdk/debug.cljs" "169d1aeba5758de2150c26be6209a8792bc9563e55c8d25db86025bb2479efd5"]
   ["src/main/logseq/sdk/experiments.cljs" "7593cd8562da8cab2f7cb00ce61d6deb2332421fde01adeb8685bbef7deffd6b"]
   ["src/main/logseq/sdk/ui.cljs" "427f46d9d467666a68d98044e5a8576142e9fa1961589891c287da14cf45443b"]
   ["src/main/logseq/sdk/utils.cljs" "cdb743a524c945fb645be399a983c3df84768c8107bbb2e1950ee68f94f72072"]])

(defn shortcut [s]
  ;; Resolution stays inside the zero-argument thunk. The bridge munges
  ;; namespace segments individually, including the reserved import/export.
  (str/replace s #"(?s)\(some-> \(namespace keyword-fn\).*?\(aget \(munge \(name keyword-fn\)\)\)\)"
               "(browser/lookup keyword-fn)"))

(defn profiler [s]
  (-> s
      (str/replace "\n            [goog.object :as g]" "")
      (str/replace "(g/getKeys " "(js-keys ")
      (str/replace "(g/set f " "(aset f ")
      (str/replace #"(?s)\(defn- replace-fn-helper!.*?\n\n" "")
      (str/replace #"ns \(namespace fn-sym\)\s+s \(munge \(name fn-sym\)\)"
                   "[obj k] (browser/slot fn-sym)")
      (str/replace "(find-ns-obj (str ns \".\" s))" "(when obj (aget obj k))")
      (str/replace "(replace-fn-helper! ns s fn-sym original-fn custom-key-fn)"
                   "(aset obj k (get-profile-fn fn-sym original-fn custom-key-fn))")
      (str/replace "(some-> (find-ns-obj ns) (g/set s origin-fn))"
                   "(some-> obj (aset k origin-fn))")))

(defn registrations [n s]
  ;; Only real top-level definitions. The SDK includes a commented code
  ;; generator, and the shortcut documentation also mentions ^:export.
  (let [names (map second (re-seq #"(?m)^\(defn? \^:export ([\w!?-]+)\s" s))
        names (if (= n "frontend.handler.notification")
                (cons "clear-all!" names) names)]
    (when (seq names)
      (str "\n(let [owner (browser/publish! " (pr-str n) ")]"
           (apply str (for [v names]
                        (str "\n  (browser/bind! owner " (pr-str v)
                             " (fn [] " v ") #(set! " v " %))")))
           ")\n"))))

(defn port [s]
  (let [n (second (re-find #"^\(ns (?:\^:no-doc )?([\w.-]+)" s))
        body (case n
               "frontend.modules.shortcut.config" (shortcut s)
               "frontend.handler.profiler" (profiler s)
               s)
        bindings (registrations n s)]
    (when (or (not n) (str/includes? body "find-ns-obj")
              (and (nil? bindings) (= s body)))
      (throw (ex-info "Unexpected browser namespace" {:ns n})))
    (str (str/replace-first body "(:require " "(:require [logseq-port.exports :as browser]\n            ")
         bindings)))

(defn prepare [inputs app [rel pin]]
  (let [file (fs/path app rel)]
    (when (or (not= file (fs/real-path file))
              (fs/same-file? file (fs/path inputs "original" rel)))
      (throw (ex-info "Expected a private app source" {:file file})))
    (let [bytes (fs/read-all-bytes file)
          digest (.digest (java.security.MessageDigest/getInstance "SHA-256") bytes)]
      (when-not (= pin (format "%064x" (BigInteger. 1 digest)))
        (throw (ex-info "Unexpected source before browser exports" {:file file})))
      [file (port (String. bytes "UTF-8"))])))

(let [[inputs dest _] *command-line-args*
      dest (fs/real-path dest)
      app (fs/path dest "app")
      root (fs/path app "src/main")
      bridge (fs/path root "logseq_port/exports.cljs")
      resource (fs/path (fs/parent (fs/absolutize *file*)) "exports/exports.cljs")]
  (when (or (fs/same-file? inputs dest) (not= root (fs/real-path root))
            (fs/same-file? root (fs/path inputs "original/src/main"))
            (fs/sym-link? (fs/parent bridge)) (fs/exists? bridge) (fs/sym-link? bridge))
    (throw (ex-info "Expected a fresh private app copy" {:dest dest})))
  (let [edits (mapv (partial prepare inputs app) pins)]
    (fs/create-dirs (fs/parent bridge))
    (fs/copy resource bridge)
    (doseq [[file content] edits]
      (spit (str file) content :encoding "UTF-8"))))
