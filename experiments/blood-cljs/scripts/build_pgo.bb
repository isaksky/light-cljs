#!/usr/bin/env bb
;; Build `target/blood_cljs` with `--opt 3 --lto thin` and LLVM PGO profile
;; feedback trained on representative generated (50k + 200k cold/inc) and
;; real-world (todomvc, honeysql) workloads when present.
(ns scripts.build-pgo
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.string :as str])
  (:import [java.util.jar JarFile]))

(def here (fs/parent (fs/canonicalize *file*)))
(def blood-dir (fs/parent here))
(def repo-root (fs/parent (fs/parent blood-dir)))

(def usage
  (str/join "\n"
            ["Usage: bb experiments/blood-cljs/scripts/build_pgo.bb [OPTIONS]"
             ""
             "  --out PATH       Output binary path (default: experiments/blood-cljs/target/blood_cljs)"
             "  --jobs N         Worker count for parallel training runs (default: 24)"
             "  --work-dir DIR   Optional scratch directory (created/cleaned automatically if omitted)"
             "  --skip-200k      Skip 200k cold + 1-file incremental training workloads"
             "  --keep-tmp       Retain temporary profraw/profdata/scratch directory"
             "  --help           Show this help"]))

(defn parse-args [args]
  (loop [[a & more] args
         opts {:out (str (fs/path blood-dir "target/blood_cljs"))
               :jobs 24
               :work-dir nil
               :skip-200k false
               :keep-tmp false
               :help false}]
    (cond
      (nil? a) opts
      (= a "--help") (recur more (assoc opts :help true))
      (= a "--skip-200k") (recur more (assoc opts :skip-200k true))
      (= a "--keep-tmp") (recur more (assoc opts :keep-tmp true))
      (= a "--out")
      (if-let [v (first more)]
        (recur (rest more) (assoc opts :out (str (fs/absolutize v))))
        (throw (ex-info "Missing value for --out" {})))
      (= a "--jobs")
      (let [v (some-> (first more) parse-long)]
        (when-not (and v (pos? v))
          (throw (ex-info "Invalid or missing positive integer for --jobs" {})))
        (recur (rest more) (assoc opts :jobs v)))
      (= a "--work-dir")
      (if-let [v (first more)]
        (recur (rest more) (assoc opts :work-dir (str (fs/absolutize v))))
        (throw (ex-info "Missing value for --work-dir" {})))
      :else (throw (ex-info (str "Unknown option: " a "\n\n" usage) {})))))

(defn sh! [{:keys [dir env label out-file]} & cmd]
  (println (str "==> " label))
  (let [opts (cond-> {:out (if out-file (fs/file out-file) :inherit) :err :inherit}
               dir (assoc :dir (str dir))
               env (assoc :extra-env env))
        res (apply process/sh opts cmd)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str label " failed with exit code " (:exit res)) {})))))

(defn copy! [src dst]
  (fs/create-dirs (fs/parent dst))
  (fs/copy src dst {:replace-existing true}))

(defn ensure-tool! [label cmd]
  (let [res (apply process/sh {:out :string :err :string :continue true} cmd)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "Required tool unavailable: " label " (" (str/trim (:err res)) ")") {})))
    (str/trim (:out res))))

(defn resolve-todomvc []
  (some #(when (and % (fs/directory? %)) (fs/absolutize %))
        [(fs/path repo-root "research/todomvc-port")
         (some-> (System/getenv "TODOMVC_PORT") fs/path)
         (fs/path "/Users/admin/src/light-cljs/research/todomvc-port")]))

(defn resolve-honeysql-jar []
  (let [p (fs/absolutize (or (System/getenv "HONEYSQL_JAR")
                             (fs/path (fs/home) ".m2/repository/com/github/seancorfield/honeysql/2.8.85/honeysql-2.8.85.jar")))]
    (when (fs/regular-file? p) p)))

(defn stage-honey! [lib-fixtures honey-jar project sources]
  (doseq [s sources]
    (copy! (fs/path lib-fixtures s)
           (fs/path project (str/join "/" (drop 1 (str/split s #"/"))))))
  (with-open [jar (JarFile. (str honey-jar))]
    (doseq [p ["honey/sql.cljc" "honey/sql/protocols.cljc" "honey/sql/util.cljc"]]
      (with-open [in (.getInputStream jar (.getJarEntry jar p))]
        (copy! in (fs/path project "vendor" p))))))

(defn collect-profraw [pgo-gen-path]
  (let [p (fs/path pgo-gen-path)]
    (cond
      (fs/regular-file? p) [(str p)]
      (fs/directory? p)
      (->> (fs/glob p "**.profraw")
           (filter fs/regular-file?)
           (map str)
           sort
           vec)
      :else [])))

(defn ensure-gen-project! [preferred-path fallback-dir lines label]
  (if (and preferred-path (fs/regular-file? (fs/path preferred-path "light-cljs.edn")))
    (fs/path preferred-path)
    (do
      (when (fs/exists? fallback-dir) (fs/delete-tree fallback-dir))
      (sh! {:dir repo-root :label (str "Generate " label " project")}
           "bb" (str (fs/path repo-root "benchmarks/generated-project/generate.bb"))
           (str fallback-dir) "--lines" lines)
      fallback-dir)))

(defn -main [& args]
  (let [{:keys [out jobs work-dir skip-200k keep-tmp help]} (parse-args args)]
    (when help
      (println usage)
      (System/exit 0))
    (when-not (fs/which "blood")
      (throw (ex-info "Required tool unavailable: blood" {})))
    (let [profdata-bin (ensure-tool! "xcrun llvm-profdata" ["xcrun" "-f" "llvm-profdata"])
          _ (println (str "Using llvm-profdata: " profdata-bin))
          own-tmp? (nil? work-dir)
          tmp (if work-dir
                (do (fs/create-dirs work-dir) (fs/path work-dir))
                (fs/create-temp-dir {:prefix "blood-cljs-pgo-"}))]
      (try
        (let [profraw-dir (fs/path tmp "profraw")
              _ (fs/create-dirs profraw-dir)
              gen-bin (fs/path tmp "blood_cljs_gen")
              merged-profdata (fs/path tmp "blood_cljs.profdata")
              train-env {"LLVM_PROFILE_FILE" (str (fs/path profraw-dir "run_%p_%m.profraw"))}
              t0 (System/nanoTime)]
          (sh! {:dir blood-dir :label "Build PGO-instrumented compiler (--opt 3 --lto thin --pgo generate)"}
               "blood" "build" "light_cljs.cli.main"
               "--opt" "3" "--lto" "thin"
               "--pgo" (str "generate=" profraw-dir)
               "-o" (str gen-bin))

          ;; 1. Generated 50k (j=1 and j=<jobs>)
          (let [proj50 (ensure-gen-project! (System/getenv "PGO_50K_DIR") (fs/path tmp "proj50") "50k" "50k")]
            (sh! {:dir proj50 :env train-env :label "Train: 50k (j=1)"}
                 (str gen-bin) "release" "bench" "--jobs" "1" "--no-cache"
                 "--out-dir" (str (fs/path tmp "out50_j1")))
            (sh! {:dir proj50 :env train-env :label (str "Train: 50k (j=" jobs ")")}
                 (str gen-bin) "release" "bench" "--jobs" (str jobs) "--no-cache"
                 "--out-dir" (str (fs/path tmp "out50_jN"))))

          ;; 2. Generated 200k cold + 1-file incremental (on a temp copy)
          (when-not skip-200k
            (let [proj200 (ensure-gen-project! (System/getenv "PGO_200K_DIR") (fs/path tmp "proj200") "200k" "200k")
                  inc-proj (fs/path tmp "inc_proj")
                  inc-cache (fs/path tmp "inc_cache")]
              (sh! {:dir proj200 :env train-env :label (str "Train: 200k cold (j=" jobs ")")}
                   (str gen-bin) "release" "bench" "--jobs" (str jobs) "--no-cache"
                   "--out-dir" (str (fs/path tmp "out200_cold")))
              (fs/create-dirs (fs/path inc-proj "src"))
              (fs/copy-tree (fs/path proj200 "src") (fs/path inc-proj "src"))
              (copy! (fs/path proj200 "light-cljs.edn") (fs/path inc-proj "light-cljs.edn"))
              (when (fs/regular-file? (fs/path proj200 "deps.edn"))
                (copy! (fs/path proj200 "deps.edn") (fs/path inc-proj "deps.edn")))
              (when (fs/directory? (fs/path proj200 "macros"))
                (fs/copy-tree (fs/path proj200 "macros") (fs/path inc-proj "macros")))
              (sh! {:dir inc-proj :env train-env :label (str "Train: 200k prime cache (j=" jobs ")")}
                   (str gen-bin) "release" "bench" "--jobs" (str jobs)
                   "--cache-dir" (str inc-cache)
                   "--out-dir" (str (fs/path tmp "out200_inc1")))
              (spit (fs/file inc-proj "src/workload/main.cljs") "\n;; pgo_touch\n" :append true)
              (sh! {:dir inc-proj :env train-env :label (str "Train: 200k 1-file inc (j=" jobs ")")}
                   (str gen-bin) "release" "bench" "--jobs" (str jobs)
                   "--cache-dir" (str inc-cache)
                   "--out-dir" (str (fs/path tmp "out200_inc2")))))

          ;; 3. TodoMVC (if present)
          (if-let [todomvc (resolve-todomvc)]
            (sh! {:dir todomvc :env train-env :out-file (fs/path tmp "out_todomvc.mjs") :label "Train: todomvc"}
                 (str gen-bin) "compile" "--esm" "--no-cache"
                 "--entry" "todomvc.core" "--optimize" "advanced"
                 "--source-paths" "src" "--source-paths" "vendor" "--source-paths" "compat"
                 "--pseudo-names" "--elide-asserts")
            (println "==> Skipping todomvc (not present)"))

          ;; 4. HoneySQL runtime + compile (if jar and fixtures present)
          (let [lib-fixtures (fs/path repo-root "benchmarks/fixtures/bbp-libraries")
                honey-jar (resolve-honeysql-jar)]
            (if (and honey-jar (fs/directory? lib-fixtures))
              (do
                (let [hr (fs/path tmp "honey_rt")]
                  (stage-honey! lib-fixtures honey-jar hr ["honeysql-runtime/src/fixture/main.cljc"])
                  (sh! {:dir hr :env train-env :out-file (fs/path tmp "out_honey_rt.mjs") :label "Train: honeysql-runtime"}
                       (str gen-bin) "compile" "--esm" "--no-cache"
                       "--entry" "fixture.main" "--optimize" "advanced"
                       "--source-paths" "src" "--source-paths" "vendor"))
                (let [hc (fs/path tmp "honey_comp")]
                  (stage-honey! lib-fixtures honey-jar hc ["honeysql-compile/src/fixture/main.cljc"
                                                           "honeysql-compile/src/fixture/queries.cljc"])
                  (sh! {:dir hc :env train-env :out-file (fs/path tmp "out_honey_comp.mjs") :label "Train: honeysql-compile"}
                       (str gen-bin) "compile" "--esm" "--no-cache"
                       "--entry" "fixture.main" "--optimize" "advanced"
                       "--source-paths" "src" "--source-paths" "vendor")))
              (println "==> Skipping honeysql (jar or fixtures absent)")))

          ;; 5. Merge .profraw -> .profdata
          (let [raw-files (collect-profraw profraw-dir)]
            (when (empty? raw-files)
              (throw (ex-info (str "No .profraw files produced under " profraw-dir) {})))
            (println (str "==> Merging " (count raw-files) " .profraw file(s)"))
            (apply sh! {:dir blood-dir :label "Merge LLVM PGO profiles"}
                   profdata-bin "merge" "-sparse" "-o" (str merged-profdata) raw-files))

          ;; 6. Final PGO build
          (fs/create-dirs (fs/parent (fs/path out)))
          (sh! {:dir blood-dir :label (str "Build PGO-optimized compiler -> " out)}
               "blood" "build" "light_cljs.cli.main"
               "--opt" "3" "--lto" "thin"
               "--pgo" (str "use=" merged-profdata)
               "-o" out)
          (println (format "ok: built PGO binary %s in %.1fs"
                           out (/ (- (System/nanoTime) t0) 1e9))))
        (finally
          (when (and own-tmp? (not keep-tmp) (fs/exists? tmp))
            (fs/delete-tree tmp)))))))

(apply -main *command-line-args*)
