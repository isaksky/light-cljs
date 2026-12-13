#!/usr/bin/env bb
;; Hermetic cold vs. warm source-dependency resolution and build benchmark.
;;
;; Measures:
;;   1. `light-cljs deps` cold vs. warm offline (with trap `git` and deleted remote)
;;   2. `light-cljs compile --deps` cold vs. warm offline, local library edit,
;;      gaining a `.lcljs` override, and losing the `.lcljs` override
;;   3. Baseline `light-cljs compile --source-paths` without `:deps`
;;
;; Usage: bb benchmarks/source_deps_cache.bb [RUNS]
;; LIGHT_CLJS_BINARY selects the binary (default target/release/light-cljs).

(require '[babashka.fs :as fs]
         '[babashka.process :as process]
         '[clojure.java.io :as io]
         '[clojure.string :as str])

(import '[java.io ByteArrayOutputStream]
        '[java.util.zip ZipEntry ZipOutputStream])

(def repo (fs/parent (fs/parent (fs/absolutize *file*))))
(def runs (max 1 (parse-long (or (first *command-line-args*) "5"))))
(def binary (or (System/getenv "LIGHT_CLJS_BINARY")
                (str (fs/path repo "target/release/light-cljs"))))

(when-not (fs/exists? binary)
  (throw (ex-info (str "Binary not found: " binary " (run `cargo build --release --bin light-cljs`)")
                  {:binary binary})))

(defn write-file! [path text]
  (fs/create-dirs (fs/parent path))
  (spit (str path) text))

(defn build-jar-bytes [entries]
  (let [baos (ByteArrayOutputStream.)]
    (with-open [zos (ZipOutputStream. baos)]
      (doseq [[entry-name text] entries]
        (.putNextEntry zos (ZipEntry. entry-name))
        (.write zos (.getBytes ^String text "UTF-8"))
        (.closeEntry zos)))
    (.toByteArray baos)))

(defn simple-pom [group artifact version]
  (str "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"
       "<project xmlns=\"http://maven.apache.org/POM/4.0.0\">\n"
       "  <modelVersion>4.0.0</modelVersion>\n"
       "  <groupId>" group "</groupId>\n"
       "  <artifactId>" artifact "</artifactId>\n"
       "  <version>" version "</version>\n"
       "</project>\n"))

(defn install-m2! [m2 group artifact version jar-bytes]
  (let [dir (fs/path m2 (str/replace group "." "/") artifact version)]
    (fs/create-dirs dir)
    (write-file! (fs/path dir (str artifact "-" version ".pom"))
                 (simple-pom group artifact version))
    (io/copy jar-bytes (fs/file (fs/path dir (str artifact "-" version ".jar"))))))

(defn run-git! [dir & args]
  (let [res (apply process/sh {:dir (str dir)
                               :extra-env {"GIT_AUTHOR_NAME" "Bench"
                                           "GIT_AUTHOR_EMAIL" "bench@example.com"
                                           "GIT_COMMITTER_NAME" "Bench"
                                           "GIT_COMMITTER_EMAIL" "bench@example.com"}}
                   "git" args)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "git failed: " (str/join " " args)) res)))
    (str/trim (:out res))))

(defn timed-run! [dir env args]
  (let [start (System/nanoTime)
        res (apply process/sh {:dir (str dir) :extra-env env} binary args)
        elapsed-ms (/ (- (System/nanoTime) start) 1e6)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "light-cljs failed: " (str/join " " args)) res)))
    {:ms (Double/parseDouble (format "%.2f" elapsed-ms))
     :out (:out res)
     :err (:err res)}))

(defn parse-cache-counts [stderr]
  (let [find-int (fn [k]
                   (some-> (re-find (re-pattern (str "(?m)^" (java.util.regex.Pattern/quote k) " (\\d+)$"))
                                    stderr)
                           second parse-long))]
    {:hits (find-int "cache.hits")
     :misses (find-int "cache.misses")
     :output-reused (= 1 (find-int "cache.output.reused"))}))

(defn median [xs]
  (let [sorted (vec (sort xs))
        n (count sorted)]
    (nth sorted (quot n 2))))

(let [tmp (fs/create-temp-dir {:prefix "light-cljs-deps-bench-"})]
  (try
    (let [root (fs/real-path tmp)
          deps-cache (fs/path root "deps-cache")
          compile-cache (fs/path root "compile-cache")
          base-cache (fs/path root "base-cache")
          m2 (fs/path root "m2")
          app (fs/path root "app")
          loc-lib (fs/path root "loc-lib")
          git-remote (fs/path root "git-remote")
          trap-bin (fs/path root "trap-bin")
          sentinel (fs/path root "git-invoked")]

      ;; Local library
      (write-file! (fs/path loc-lib "deps.edn") "{:paths [\"src\"]}\n")
      (write-file! (fs/path loc-lib "src/loc/api.cljs")
                   "(ns loc.api)\n(defn label [] \"loc-v1\")\n")
      (write-file! (fs/path loc-lib "src/loc/other.cljs")
                   "(ns loc.other)\n(defn tag [] \"other\")\n")

      ;; Pinned local Git library
      (fs/create-dirs git-remote)
      (run-git! git-remote "init" "-b" "main")
      (write-file! (fs/path git-remote "deps.edn") "{:paths [\"src\"]}\n")
      (write-file! (fs/path git-remote "src/gitlib/core.cljs")
                   "(ns gitlib.core)\n(defn msg [] \"git-v1\")\n")
      (run-git! git-remote "add" ".")
      (run-git! git-remote "commit" "-m" "v1")
      (let [sha (run-git! git-remote "rev-parse" "HEAD")
            git-url (str "file://" (str/replace (str git-remote) "\\" "/"))]

        ;; Fixture Maven JAR in isolated m2 repo
        (install-m2! m2 "org.example" "mvnlib" "1.0.0"
                     (build-jar-bytes
                      [["mvnlib/core.cljs" "(ns mvnlib.core)\n(defn msg [] \"mvn-v1\")\n"]]))

        ;; App consuming local + Git + Maven deps
        (write-file! (fs/path app "deps.edn")
                     (str "{:paths [\"src\"]\n"
                          " :deps {acme/loc {:local/root \"../loc-lib\"}\n"
                          "        acme/git {:git/url \"" git-url "\" :git/sha \"" sha "\"}\n"
                          "        org.example/mvnlib {:mvn/version \"1.0.0\"}}}\n"))
        (write-file! (fs/path app "src/app/independent.cljs")
                     "(ns app.independent (:require [loc.other :as o]))\n(defn info [] (o/tag))\n")
        (write-file! (fs/path app "src/app/main.cljs")
                     (str "(ns app.main (:require [loc.api :as l] [gitlib.core :as g] "
                          "[mvnlib.core :as m] [app.independent :as i]))\n"
                          "(js/console.log (pr-str [(l/label) (g/msg) (m/msg) (i/info)]))\n"))

        ;; Trap `git` script on PATH to verify zero Git spawns on warm hits
        (write-file! (fs/path trap-bin "git")
                     (str "#!/bin/sh\necho invoked >> \"" sentinel "\"\nexit 99\n"))
        (fs/set-posix-file-permissions (fs/path trap-bin "git") "rwxr-xr-x")

        (let [cold-env {"LIGHT_CLJS_DEPS_CACHE" (str deps-cache)
                        "LIGHT_CLJS_M2_REPO" (str m2)}
              warm-env (assoc cold-env
                              "PATH" (str trap-bin ":" (System/getenv "PATH")))
              compile-args ["compile" "--deps" "--entry" "app.main"
                            "--cache-dir" (str compile-cache) "--stats"]

              ;; 1. Cold `deps` (populates Git checkout, Maven extraction, resolution cache)
              deps-cold (timed-run! app cold-env ["deps" "--deps"])

              ;; Delete Git remote so any Git fetch would fail immediately
              _ (fs/delete-tree git-remote)

              ;; 2. Warm offline `deps` (resolution cache hit, trap git)
              deps-warm-runs (mapv (fn [_] (:ms (timed-run! app warm-env ["deps" "--deps"])))
                                   (range runs))

              ;; 3. Cold `compile --deps` (resolution warm, compiler cache cold)
              compile-cold (timed-run! app warm-env compile-args)

              ;; 4. Warm offline `compile --deps` (resolution + compiler + output cache hits)
              compile-warm-runs (mapv (fn [_] (timed-run! app warm-env compile-args))
                                      (range runs))

              ;; 5. Local library edit
              _ (write-file! (fs/path loc-lib "src/loc/api.cljs")
                             "(ns loc.api)\n(defn label [] \"loc-v2\")\n")
              compile-local-edit (timed-run! app warm-env compile-args)

              ;; 6. Gain `.lcljs` override
              override-file (fs/path app "src/loc/api.lcljs")
              _ (write-file! override-file
                             "(ns loc.api)\n(defn label [] \"override\")\n")
              compile-gain-override (timed-run! app warm-env compile-args)

              ;; 7. Lose `.lcljs` override
              _ (fs/delete override-file)
              compile-lose-override (timed-run! app warm-env compile-args)

              ;; 8. Baseline non-deps project (explicit --source-paths only)
              base-app (fs/path root "base-app")
              _ (write-file! (fs/path base-app "src/base/main.cljs")
                             "(ns base.main)\n(js/console.log \"ok\")\n")
              base-args ["compile" "--entry" "base.main" "--source-paths" "src"
                         "--cache-dir" (str base-cache) "--stats"]
              base-cold (timed-run! base-app warm-env base-args)
              base-warm-runs (mapv (fn [_] (:ms (timed-run! base-app warm-env base-args)))
                                   (range runs))]

          (when (fs/exists? sentinel)
            (throw (ex-info "Trap git was invoked during warm offline runs!" {:sentinel (str sentinel)})))

          (prn
           {:runs runs
            :warm-git-invocations 0
            :deps {:cold-ms (:ms deps-cold)
                   :warm-median-ms (median deps-warm-runs)
                   :warm-ms deps-warm-runs}
            :compile-deps {:cold-ms (:ms compile-cold)
                           :cold-cache (parse-cache-counts (:err compile-cold))
                           :warm-median-ms (median (mapv :ms compile-warm-runs))
                           :warm-cache (parse-cache-counts (:err (last compile-warm-runs)))
                           :local-edit-ms (:ms compile-local-edit)
                           :local-edit-cache (parse-cache-counts (:err compile-local-edit))
                           :gain-override-ms (:ms compile-gain-override)
                           :gain-override-cache (parse-cache-counts (:err compile-gain-override))
                           :lose-override-ms (:ms compile-lose-override)
                           :lose-override-cache (parse-cache-counts (:err compile-lose-override))}
            :baseline-no-deps {:cold-ms (:ms base-cold)
                               :warm-median-ms (median base-warm-runs)}}))))
    (finally
      (fs/delete-tree tmp))))
