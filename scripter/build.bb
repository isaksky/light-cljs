#!/usr/bin/env bb
;; Build, verify, lint, and serve light-cljs-scripter (zero-build browser runner).
;;
;;   bb scripter/build.bb build   compile scripter/crate to wasm, run wasm-bindgen,
;;                                and assemble scripter/dist
;;   bb scripter/build.bb check   run scripter/check.mjs (Node) against scripter/dist
;;   bb scripter/build.bb lint    cargo check scripter/crate for wasm32 with
;;                                warnings denied
;;   bb scripter/build.bb serve   serve scripter/dist on http://localhost:8788
;;   bb scripter/build.bb         build, then serve
;;
;; Needs: a Rust toolchain with the wasm32-unknown-unknown target and the
;; wasm-bindgen CLI at the version scripter/crate/Cargo.toml pins.
(ns build
  (:require [babashka.fs :as fs]
            [babashka.process :as p]
            [clojure.string :as str])
  (:import [java.io ByteArrayOutputStream]
           [java.util.zip GZIPOutputStream]))

(def scripter-dir (-> *file* fs/parent fs/absolutize fs/normalize))
(def crate-dir (fs/path scripter-dir "crate"))
(def dist-dir (fs/path scripter-dir "dist"))
(def wasm-name "light_cljs_scripter")
(def static-files ["light-cljs-scripter.js" "compiler-worker.js" "macro-host.js" "index.html" "demo.css"])

(defn fail [& message]
  (binding [*out* *err*] (println (apply str message)))
  (System/exit 1))

(defn brew-prefix [formula]
  (let [{:keys [exit out]} (try (p/sh ["brew" "--prefix" formula]) (catch Exception _ {:exit 1}))]
    (when (zero? exit) (str/trim out))))

(defn first-existing [paths]
  (some #(when (and % (fs/exists? %)) (str %)) paths))

(def isolated-rustup-home (str (fs/path (fs/home) ".rustup-wasm")))

(defn linker-env [sysroot]
  (if (str/includes? (System/getProperty "os.name") "Mac")
    {"DYLD_LIBRARY_PATH" (str sysroot "/lib")}
    {}))

(defn cargo-command []
  (if-let [custom (System/getenv "LIGHT_CLJS_CARGO")]
    {:command (str/split custom #"\s+") :env {}}
    (let [rustup (or (fs/which "rustup")
                     (first-existing [(some-> (brew-prefix "rustup") (str "/bin/rustup"))]))]
      (if (and rustup (fs/directory? isolated-rustup-home))
        (let [env {"RUSTUP_HOME" isolated-rustup-home
                   "CARGO_HOME" (str (fs/path isolated-rustup-home "cargo"))}
              {:keys [exit out]} (p/sh {:extra-env env :continue true} (str rustup) "run" "stable" "rustc" "--print" "sysroot")
              sysroot (when (zero? exit) (str/trim out))]
          (when-not sysroot
            (fail isolated-rustup-home " exists but has no stable toolchain; see playground/README.md"))
          {:command [(str sysroot "/bin/cargo")]
           :env (merge env {"RUSTC" (str sysroot "/bin/rustc")} (linker-env sysroot))})
        (let [{:keys [exit out]} (p/sh ["rustc" "--print" "sysroot"])]
          {:command ["cargo"]
           :env (if (zero? exit) (linker-env (str/trim out)) {})})))))

(defn pinned-wasm-bindgen []
  (let [manifest (slurp (str (fs/path crate-dir "Cargo.toml")))]
    (or (second (re-find #"wasm-bindgen\s*=\s*\"=([0-9.]+)\"" manifest))
        (fail "scripter/crate/Cargo.toml must pin wasm-bindgen = \"=VERSION\""))))

(defn wasm-bindgen-binary []
  (let [binary (or (System/getenv "WASM_BINDGEN") (some-> (fs/which "wasm-bindgen") str)
                   (fail "wasm-bindgen is not on PATH (brew install wasm-bindgen, or cargo install wasm-bindgen-cli --version " (pinned-wasm-bindgen) ")"))
        pinned (pinned-wasm-bindgen)
        installed (-> (p/sh [binary "--version"]) :out str/trim (str/split #"\s+") last)]
    (when (not= installed pinned)
      (fail "wasm-bindgen " installed " is installed but the crate pins " pinned
            "; install that CLI version or change the pin in scripter/crate/Cargo.toml"))
    binary))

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
  (let [{:keys [command env]} (cargo-command)
        wasm-bindgen (wasm-bindgen-binary)]
    (run! {:command (into command ["build" "--release" "--target" "wasm32-unknown-unknown"])
           :env env :dir crate-dir})
    (let [wasm (fs/path crate-dir "target" "wasm32-unknown-unknown" "release" (str wasm-name ".wasm"))
          pkg (fs/path dist-dir "pkg")]
      (fs/create-dirs pkg)
      (run! {:command [wasm-bindgen "--target" "web" "--no-typescript" "--out-dir" (str pkg)
                       "--out-name" wasm-name (str wasm)]
             :env {} :dir scripter-dir})
      (when-let [wasm-opt (fs/which "wasm-opt")]
        (let [bg (str (fs/path pkg (str wasm-name "_bg.wasm")))]
          (run! {:command [(str wasm-opt) "-O2" "--enable-bulk-memory" "--enable-nontrapping-float-to-int" "-o" bg bg]
                 :env {} :dir scripter-dir})))
      (doseq [file static-files]
        (fs/copy (fs/path scripter-dir file) (fs/path dist-dir file) {:replace-existing true}))
      (let [examples-src (fs/path scripter-dir "examples")
            examples-dst (fs/path dist-dir "examples")]
        (when (fs/directory? examples-src)
          (fs/create-dirs examples-dst)
          (fs/copy-tree examples-src examples-dst {:replace-existing true})))
      (let [bg (fs/path pkg (str wasm-name "_bg.wasm"))]
        (println (format "built %s (%.2f MB raw, %.2f MB gzip) into %s"
                         wasm-name
                         (/ (fs/size bg) 1e6)
                         (/ (gzip-size bg) 1e6)
                         dist-dir))))))

(def content-types
  {"html" "text/html; charset=utf-8"
   "js" "text/javascript; charset=utf-8"
   "mjs" "text/javascript; charset=utf-8"
   "css" "text/css; charset=utf-8"
   "svg" "image/svg+xml"
   "wasm" "application/wasm"
   "json" "application/json"
   "map" "application/json"
   "cljs" "text/plain; charset=utf-8"
   "lcljs" "text/plain; charset=utf-8"
   "cljc" "text/plain; charset=utf-8"})

(defn serve [port]
  (when-not (fs/exists? (fs/path dist-dir "index.html"))
    (fail "scripter/dist is not built; run `bb scripter/build.bb build` first"))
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
  (let [{:keys [command env]} (cargo-command)]
    (run! {:command (into command ["check" "--target" "wasm32-unknown-unknown"])
           :env (assoc env "RUSTFLAGS" "-D warnings") :dir crate-dir})))

(defn check []
  (run! {:command ["node" (str (fs/path scripter-dir "check.mjs"))] :env {} :dir scripter-dir}))

(let [[command port] *command-line-args*
      port (if port (parse-long port) 8788)]
  (case command
    "build" (build)
    "check" (check)
    "lint" (lint)
    "serve" (serve port)
    nil (do (build) (serve port))
    (fail "usage: bb scripter/build.bb [build|check|lint|serve [PORT]]")))
