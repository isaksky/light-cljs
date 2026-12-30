#!/usr/bin/env bb
;; Build and serve the browser playground using Blood WebAssembly (wasm32-unknown-unknown).
;;
;;   bb playground/build.bb build   compile playground/wasm to wasm and assemble playground/dist
;;   bb playground/build.bb check   run playground/check.mjs (Node) against dist
;;   bb playground/build.bb lint    run blood check && blood lint in playground/wasm
;;   bb playground/build.bb serve   serve playground/dist on http://localhost:8787
;;   bb playground/build.bb         build, then serve
;;
;; Toolchain discovery, each overridable through the environment:
;;   BLOOD          the blood binary (default: on PATH)
;;   BLOOD_CC       clang with wasm32 support (default: llvm@22 / llvm / clang)
;;   BLOOD_WASM_LD  wasm-ld binary (default: lld@22 / lld / wasm-ld)
;;   WASM_OPT       optional wasm-opt binary
(ns build
  (:require [babashka.fs :as fs]
            [babashka.process :as p]
            [clojure.string :as str])
  (:import [java.io ByteArrayOutputStream]
           [java.util.zip GZIPOutputStream]))

(def playground-dir (-> *file* fs/parent fs/absolutize fs/normalize))
(def wasm-dir (fs/path playground-dir "wasm"))
(def dist-dir (fs/path playground-dir "dist"))
(def wasm-name "light_cljs_playground")
(def static-files ["index.html" "app.js" "compiler.js" "compiler-worker.js" "macro-host.js" "examples.js" "worker.js" "style.css"])

(defn fail [& message]
  (binding [*out* *err*] (println (apply str message)))
  (System/exit 1))

(defn brew-prefix [formula]
  (let [{:keys [exit out]} (try (p/sh ["brew" "--prefix" formula]) (catch Exception _ {:exit 1}))]
    (when (zero? exit) (str/trim out))))

(defn first-existing [paths]
  (some #(when (and % (fs/exists? %)) (str %)) paths))

(defn blood-binary []
  (or (System/getenv "BLOOD")
      (some-> (fs/which "blood") str)
      (fail "blood is not on PATH")))

(defn blood-wasm-env []
  (let [cc (or (System/getenv "BLOOD_CC")
               (first-existing ["/opt/homebrew/opt/llvm@22/bin/clang"
                                (some-> (brew-prefix "llvm@22") (str "/bin/clang"))
                                (some-> (brew-prefix "llvm") (str "/bin/clang"))
                                (some-> (fs/which "clang") str)]))
        ld (or (System/getenv "BLOOD_WASM_LD")
               (first-existing ["/opt/homebrew/opt/lld@22/bin/wasm-ld"
                                (some-> (brew-prefix "lld@22") (str "/bin/wasm-ld"))
                                (some-> (brew-prefix "lld") (str "/bin/wasm-ld"))
                                (some-> (fs/which "wasm-ld") str)]))]
    (cond-> {}
      cc (assoc "BLOOD_CC" cc)
      ld (assoc "BLOOD_WASM_LD" ld))))

(defn run! [{:keys [command env dir]}]
  (println ">" (str/join " " command))
  (let [result (apply p/shell {:dir (str dir) :extra-env env :continue true} command)]
    (when-not (zero? (:exit result))
      (fail "command failed with exit " (:exit result)))))

(defn gzip-size [path]
  (let [baos (ByteArrayOutputStream.)]
    (with-open [gz (GZIPOutputStream. baos)]
      (.write gz (fs/read-all-bytes path)))
    (.size baos)))

(defn build []
  (let [blood (blood-binary)
        env (blood-wasm-env)
        pkg (fs/path dist-dir "pkg")
        bg (fs/path pkg (str wasm-name "_bg.wasm"))]
    (fs/create-dirs pkg)
    (run! {:command [blood "build" "light_cljs_playground.playground_compile"
                     "--target" "wasm32-unknown-unknown"
                     "--emit" "cdylib"
                     "--release"
                     "-o" (str bg)]
           :env env :dir wasm-dir})
    (when-let [wasm-opt (or (System/getenv "WASM_OPT")
                            (some-> (fs/which "wasm-opt") str))]
      (run! {:command [wasm-opt "-O2" "--enable-bulk-memory" "--enable-nontrapping-float-to-int" "--enable-simd" "-o" (str bg) (str bg)]
             :env {} :dir playground-dir}))
    (fs/copy (fs/path playground-dir "wasm-loader.js")
             (fs/path pkg (str wasm-name ".js"))
             {:replace-existing true})
    (doseq [file ["theme.css" "theme.js" "logo.svg" "icons.svg"]]
      (fs/copy (fs/path (fs/parent playground-dir) "site" file) (fs/path dist-dir file) {:replace-existing true}))
    (doseq [file static-files]
      (fs/copy (fs/path playground-dir file) (fs/path dist-dir file) {:replace-existing true}))
    (println (format "built %s (%.2f MB raw, %.2f MB gzip) into %s"
                     wasm-name
                     (/ (fs/size bg) 1e6)
                     (/ (gzip-size bg) 1e6)
                     dist-dir))))

(def content-types
  {"html" "text/html; charset=utf-8"
   "js" "text/javascript; charset=utf-8"
   "css" "text/css; charset=utf-8"
   "svg" "image/svg+xml"
   "wasm" "application/wasm"
   "json" "application/json"
   "map" "application/json"})

(defn serve [port]
  (when-not (fs/exists? (fs/path dist-dir "index.html"))
    (fail "playground/dist is not built; run `bb playground/build.bb build` first"))
  (let [root (fs/canonicalize dist-dir)
        handler (fn [{:keys [uri]}]
                  (let [relative (if (= uri "/") "index.html" (subs uri 1))
                        file (fs/path root relative)]
                    (if (and (fs/regular-file? file)
                             (fs/starts-with? (fs/canonicalize file) root))
                      {:status 200
                       :headers {"Content-Type" (get content-types (fs/extension file) "application/octet-stream")
                                 "Cache-Control" "no-cache"}
                       :body (fs/file file)}
                      {:status 404 :headers {"Content-Type" "text/plain"} :body (str "not found: " uri)})))]
    (require 'org.httpkit.server)
    ((resolve 'org.httpkit.server/run-server) handler {:port port})
    (println (str "serving " root " at http://localhost:" port "/ (Ctrl-C to stop)"))
    @(promise)))

(defn lint []
  (let [blood (blood-binary)
        env (blood-wasm-env)]
    (run! {:command [blood "check" "src/"] :env env :dir wasm-dir})
    (run! {:command [blood "lint" "src/"] :env env :dir wasm-dir})))

(defn check []
  (run! {:command ["node" (str (fs/path playground-dir "check.mjs"))] :env {} :dir playground-dir}))

(let [[command port] *command-line-args*
      port (if port (parse-long port) 8787)]
  (case command
    "build" (build)
    "check" (check)
    "lint" (lint)
    "serve" (serve port)
    nil (do (build) (serve port))
    (fail "usage: bb playground/build.bb [build|check|lint|serve [PORT]]")))
