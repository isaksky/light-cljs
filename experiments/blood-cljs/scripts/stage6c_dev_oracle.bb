#!/usr/bin/env bb
;; Stage 6C-1 Rust-vs-Blood reloadable dev build differential oracle & CLI check.
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6c_dev_oracle.bb

(require '[clojure.java.io :as io]
         '[clojure.string :as str])
(import '[java.nio.file Files])

(defn hex-encode [^String s]
  (let [bs (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bs)))]
    (dotimes [i (alength bs)]
      (.append sb (format "%02x" (bit-and (aget bs i) 0xff))))
    (.toString sb)))

(defn run-proc [cmd & {:keys [in dir]}]
  (let [pb (ProcessBuilder. ^java.util.List (vec cmd))]
    (when dir (.directory pb (io/file dir)))
    (let [proc (.start pb)]
      (when in
        (with-open [os (.getOutputStream proc)]
          (.write os (.getBytes ^String in "UTF-8"))))
      (let [out-f (future (slurp (.getInputStream proc)))
            err-f (future (slurp (.getErrorStream proc)))
            code (.waitFor proc)]
        {:exit code :out @out-f :err @err-f}))))

(defn must-ok [res label]
  (when (not= (:exit res) 0)
    (binding [*out* *err*]
      (println (str "FAIL " label " exit=" (:exit res)))
      (when (seq (:err res)) (println (:err res)))
      (when (seq (:out res)) (println (:out res))))
    (System/exit 1))
  (:out res))

(def rust-oracle "target/release/examples/blood_stage6c_dev_oracle")
(def rust-cli "target/release/light-cljs")
(def blood-cli "experiments/blood-cljs/target/blood_cljs")

(println "Building Rust light-cljs + blood_stage6c_dev_oracle...")
(must-ok (run-proc ["cargo" "build" "--release" "--bin" "light-cljs" "--example" "blood_stage6c_dev_oracle"])
         "cargo build")

(println "Building Blood binary...")
(must-ok (run-proc ["blood" "build" "-o" "target/blood_cljs"] :dir "experiments/blood-cljs")
         "blood build")

(def suite-cases
  [{:name "hooks_and_ordering"
    :entry "app.main"
    :build nil
    :files [["app/dep.cljs" "(ns app.dep)\n(defn ^:dev/before-load pre-dep [] 1)\n(defn ^:dev/after-load post-dep [] 2)\n(defn ^:dev/before-load false-ignored ^{:dev/before-load false :dev/after-load nil} [] 3)\n"]
            ["app/main.cljs" "(ns app.main (:require [app.dep :as d]))\n(defn ^{:dev/before-load true :dev/before-load-async true} pre-async [done] (done))\n(defn ^:dev/after-load-async post-async [done] (done))\n(defn ^:dev/after-load post-sync [] (d/post-dep))\n(defn ^:dev/before-load ^:dev/after-load both [] 0)\n"]]}
   {:name "reserved_unit_names"
    :entry "index"
    :build nil
    :files [["runtime.cljs" "(ns runtime) (def r 1)"]
            ["client.cljs" "(ns client (:require [runtime :as r])) (def c r/r)"]
            ["index.cljs" "(ns index (:require [client :as c])) (def i c/c)"]]}
   {:name "module_init_and_exports"
    :entry "app.main"
    :build nil
    :init-fn "app.main/start"
    :exports [["default" "app.main/api"] ["run" "app.main/start"]]
    :files [["app/sub.cljs" "(ns app.sub) (def v 42)"]
            ["app/main.cljs" "(ns app.main (:require [app.sub :as s])) (def api {:v s/v}) (defn start [] (:v api))"]]}
   {:name "packages_upgrade_bare_to_bound"
    :entry "app.main"
    :build nil
    :files [["app/dep.cljs" "(ns app.dep (:require [\"side-fx\"] [\"pkg-a\"])) (def x 1)"]
            ["app/main.cljs" "(ns app.main (:require [app.dep :as d] [\"pkg-a\" :as pa] [\"pkg-b\" :default pb])) [d/x pa/y pb]"]]}
   {:name "explicit_build_name"
    :entry "app.main"
    :build "app"
    :files [["app/main.cljs" "(ns app.main) (def x 10)"]]}
   {:name "two_file_cljc_cljs"
    :entry "app.main"
    :build nil
    :files [["app/main.cljc" "(ns app.main (:require [clojure.string :as s])) (def base (s/upper-case \"hi\"))"]
            ["app/main.cljs" "(ns app.main) (defn greet [] base) (greet)"]]}
   {:name "single_ns_hooks_false_nil"
    :entry "app.main"
    :build "dev"
    :files [["app/main.cljs" "(ns app.main)\n(defn ^{:dev/before-load false} a [] 1)\n(defn ^{:dev/after-load nil} b [] 2)\n(defn ^{:dev/before-load true :dev/before-load-async false} c [] 3)\n"]]}
   {:name "declared_names_with_dots_and_entry"
    :entry "app.main"
    :build nil
    :files [["app/main.cljs" "(ns app.main)\n(declare fwd)\n(def alpha 1)\n(defn beta [] (Math/abs -1))\n(def fwd 2)\n(+ alpha (beta) fwd)\n"]]}])

(defn encode-suite [cases]
  (let [sb (StringBuilder.)]
    (doseq [{:keys [name entry build init-fn exports files]} cases]
      (.append sb (str "CASE\t" name "\t" entry "\t" (or build "-") "\n"))
      (when init-fn
        (.append sb (str "INIT\t" init-fn "\n")))
      (doseq [[en target] exports]
        (.append sb (str "EXPORT\t" en "\t" target "\n")))
      (doseq [[p s] files]
        (.append sb (str "FILE\t" p "\t" (hex-encode s) "\n")))
      (.append sb "END\n"))
    (.toString sb)))

(defn compare-lines [label rust-out blood-out]
  (let [r-lines (str/split-lines rust-out)
        b-lines (str/split-lines blood-out)
        n (max (count r-lines) (count b-lines))
        diffs (atom 0)]
    (dotimes [i n]
      (let [r (get r-lines i "<EOF>")
            b (get b-lines i "<EOF>")]
        (when (not= r b)
          (swap! diffs inc)
          (when (<= @diffs 10)
            (println (str "DIFF [" label " row " i "]"))
            (println (str "  rust : " r))
            (println (str "  blood: " b))))))
    {:total n :diffs @diffs}))

(println (str "Running suite (" (count suite-cases) " cases)..."))
(let [payload (encode-suite suite-cases)
      r-out (must-ok (run-proc [rust-oracle "suite"] :in payload) "rust suite")
      b-out (must-ok (run-proc [blood-cli "stage6c-dev-suite"] :in payload) "blood suite")
      {:keys [total diffs]} (compare-lines "suite" r-out b-out)]
  (println (str "suite: " (- total diffs) "/" total " PASS (" diffs " diffs)"))
  (when (pos? diffs) (System/exit 1)))

(def chunk-projects
  ["constants" "definitions" "diamond" "methods" "package"
   "reflection" "requires-loader" "shared-effect" "startup-vars" "sub-feature"])

(def ns-projects
  [["compiler-set-project" "set-project.main" "tests/fixtures/compiler-set-project"]
   ["compiler-string-join" "string-join.main" "tests/fixtures/compiler-string-join"]
   ["two-runtimes-app" "two.app" "tests/fixtures/two-runtimes/src"]
   ["two-runtimes-other" "two.other" "tests/fixtures/two-runtimes/src"]
   ["ns-boundary" "boundary.main" "tests/fixtures/namespaces"]
   ["ns-extensions" "extensions.main" "tests/fixtures/namespaces/extensions"]
   ["ns-lexical" "lexical.main" "tests/fixtures/namespaces"]
   ["ns-order" "order.main" "tests/fixtures/namespaces"]
   ["ns-protocols" "protocols.main" "tests/fixtures/namespaces/protocols"]
   ["ns-records" "records.main" "tests/fixtures/namespaces/records"]
   ["ns-reify" "reify-events.main" "tests/fixtures/namespaces/reify"]
   ["ns-state" "state.main" "tests/fixtures/namespaces/state"]
   ["ns-types" "types.main" "tests/fixtures/namespaces/types"]])

(def all-projects
  (vec (concat ns-projects
               (map (fn [c] [(str "chunk-" c) "app.main" (str "tests/fixtures/chunks/" c)])
                    chunk-projects))))

(defn encode-projects [cases]
  (let [sb (StringBuilder.)]
    (doseq [[name entry root] cases]
      (.append sb (str "PROJ\t" name "\t" entry "\t" root "\n")))
    (.toString sb)))

(println (str "Running projects (" (count all-projects) " real multi-file dev builds)..."))
(let [payload (encode-projects all-projects)
      r-out (must-ok (run-proc [rust-oracle "projects"] :in payload) "rust projects")
      b-out (must-ok (run-proc [blood-cli "stage6c-dev-projects"] :in payload) "blood projects")
      ok-count (count (filter #(str/starts-with? % "OK\t") (str/split-lines r-out)))
      {:keys [total diffs]} (compare-lines "projects" r-out b-out)]
  (println (str "projects: " (- total diffs) "/" total " PASS (" ok-count " OK, " (- total ok-count) " ERR, " diffs " diffs)"))
  (when (pos? diffs) (System/exit 1)))

(defn normalize-dev-map-file [name content r-dir-name b-dir-name]
  (if (str/ends-with? name ".js.map")
    ;; source paths are relative to out_dir (same parent tmp dir -> identical depth!)
    content
    content))

(defn compare-dirs [label r-dir b-dir]
  (let [r-files (sort (map #(.getName %) (.listFiles r-dir)))
        b-files (sort (map #(.getName %) (.listFiles b-dir)))]
    (when (not= r-files b-files)
      (println (str "DIFF [" label "] file list rust=" r-files " blood=" b-files))
      (System/exit 1))
    (doseq [fn r-files]
      (let [rt (normalize-dev-map-file fn (slurp (io/file r-dir fn)) (.getName r-dir) (.getName b-dir))
            bt (normalize-dev-map-file fn (slurp (io/file b-dir fn)) (.getName r-dir) (.getName b-dir))]
        (when (not= rt bt)
          (println (str "DIFF [" label "/" fn "] len rust=" (count rt) " blood=" (count bt)))
          (System/exit 1))))))

(println "Running real CLI binary-vs-binary dev build checks...")
(let [tmp (.toFile (Files/createTempDirectory "blood-s6c-dev-" (into-array java.nio.file.attribute.FileAttribute [])))
      checks (atom 0)]
  (doseq [[label extra-args]
          [["protocols" ["--entry" "protocols.main" "--source-paths" "tests/fixtures/namespaces/protocols"]]
           ["chunk-package" ["--entry" "app.main" "--source-paths" "tests/fixtures/chunks/package"]]
           ["two-app-exports" ["--entry" "two.app" "--source-paths" "tests/fixtures/two-runtimes/src" "--init-fn" "two.shared/register!" "--export" "default=two.app/registry" "--export" "reg=two.app/registry"]]
           ["protocols-jobs-4" ["--entry" "protocols.main" "--source-paths" "tests/fixtures/namespaces/protocols" "--jobs" "4"]]
           ["order-shared-root" ["--entry" "order.main" "--source-paths" "tests/fixtures/namespaces"]]]]
    (let [r-dir (io/file tmp (str "r-" label))
          b-dir (io/file tmp (str "b-" label))
          r-res (run-proc (into [rust-cli "compile" "--out-dir" (str r-dir) "--no-cache"] extra-args))
          b-res (run-proc (into [blood-cli "compile" "--out-dir" (str b-dir) "--no-cache"] extra-args))]
      (when (or (not= (:exit r-res) 0) (not= (:exit b-res) 0))
        (println (str "FAIL cli-dev " label " r=" (:exit r-res) " b=" (:exit b-res)))
        (println "  rust err:" (:err r-res))
        (println "  blood err:" (:err b-res))
        (System/exit 1))
      (compare-dirs label r-dir b-dir)
      (swap! checks inc)))

  ;; Stale index.mjs cleanup check
  (let [d (io/file tmp "stale-facade")
        _ (.mkdirs d)
        facade (io/file d "index.mjs")]
    (spit facade "// Generated by light-cljs for explicit ES module exports.\nexport const old = 1;\n")
    (must-ok (run-proc [blood-cli "compile" "--entry" "protocols.main" "--source-paths" "tests/fixtures/namespaces/protocols" "--out-dir" (str d) "--no-cache"])
             "stale index.mjs cleanup")
    (when (.exists facade)
      (println "FAIL stale index.mjs was not removed")
      (System/exit 1))
    (swap! checks inc))

  ;; Jobs 1 vs 4 byte-identical directory check
  (let [j1 (io/file tmp "det-j1")
        j4 (io/file tmp "det-j4")]
    (must-ok (run-proc [blood-cli "compile" "--entry" "protocols.main" "--source-paths" "tests/fixtures/namespaces/protocols" "--out-dir" (str j1) "--jobs" "1" "--no-cache"]) "det j1")
    (must-ok (run-proc [blood-cli "compile" "--entry" "protocols.main" "--source-paths" "tests/fixtures/namespaces/protocols" "--out-dir" (str j4) "--jobs" "4" "--no-cache"]) "det j4")
    (compare-dirs "det-jobs-1-vs-4" j1 j4)
    (swap! checks inc))

  ;; Refused flags in dev build mode
  (let [d (io/file tmp "refused")
        r-res (run-proc [rust-cli "compile" "--entry" "protocols.main" "--source-paths" "tests/fixtures/namespaces/protocols" "--out-dir" (str d) "--optimize" "advanced" "--no-cache"])
        b-res (run-proc [blood-cli "compile" "--entry" "protocols.main" "--source-paths" "tests/fixtures/namespaces/protocols" "--out-dir" (str d) "--optimize" "advanced" "--no-cache"])]
    (when (or (= (:exit r-res) 0) (= (:exit b-res) 0) (not= (str/trim (:err r-res)) (str/trim (:err b-res))))
      (println "DIFF [refused-optimize-flag]")
      (println "  rust :" (:exit r-res) (:err r-res))
      (println "  blood:" (:exit b-res) (:err b-res))
      (System/exit 1))
    (swap! checks inc))

  (doseq [f (reverse (file-seq tmp))] (.delete f))
  (println (str "cli: " @checks "/" @checks " PASS (0 diffs)")))

(let [payload (encode-projects all-projects)]
  (doseq [jobs [1 4]]
    (println (str "Benchmarking 23 multi-file dev builds (--jobs " jobs ", 5 iters after 1 warmup):"))
    (let [r-out (str/trim (must-ok (run-proc [rust-oracle "bench" (str jobs)] :in payload) "rust bench"))
          b-out (str/trim (must-ok (run-proc [blood-cli "stage6c-dev-bench" (str jobs)] :in payload) "blood bench"))]
      (println (str "  rust : " r-out))
      (println (str "  blood: " b-out)))))
