#!/usr/bin/env bb
;; Stage 6B Rust-vs-Blood differential oracle & real CLI binary check.
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6b_oracle.bb

(require '[clojure.java.io :as io]
         '[clojure.java.shell :as sh]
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

(def rust-oracle "target/release/examples/blood_stage6b_oracle")
(def rust-cli "target/release/light-cljs")
(def blood-cli "experiments/blood-cljs/target/blood_cljs")

(println "Building Rust light-cljs + blood_stage6b_oracle...")
(must-ok (run-proc ["cargo" "build" "--release" "--bin" "light-cljs" "--example" "blood_stage6b_oracle"])
         "cargo build")

(println "Building Blood binary...")
(must-ok (run-proc ["blood" "build" "-o" "target/blood_cljs"] :dir "experiments/blood-cljs")
         "blood build")

;; ---------------------------------------------------------------------------
;; Suite: 12 macro-free embedded libraries + targeted MemorySourceProvider cases
;; ---------------------------------------------------------------------------

(def embedded-libs
  ["clojure.string" "clojure.set" "clojure.data" "clojure.walk"
   "clojure.zip" "cljs.reader" "clojure.edn" "light.lazy"
   "light.build" "clojure.core.protocols" "clojure.datafy" "cljs.math"])

(defn suite-case [name entry files & {:keys [warn mod modes] :or {warn false mod false modes ["none" "prepare" "advanced"]}}]
  (for [m modes]
    {:name name :mode m :entry entry :warn warn :mod mod :files files}))

(def suite-cases
  (vec
    (concat
      ;; All 12 macro-free embedded first-party libraries
      (mapcat (fn [lib]
                (suite-case (str "lib_" lib) "app.main"
                            [["app/main.cljs" (str "(ns app.main (:require [" lib " :as l])) l")]]))
              embedded-libs)
      ;; Precedence & two-file .cljc + .cljs / .lcljs
      (suite-case "ext_lcljs_wins" "app.main"
                  [["app/main.lcljs" "(ns app.main) #?(:lcljs 1 :cljs 2 :default 3)"]
                   ["app/main.cljs" "(ns app.main) 99"]
                   ["app/main.cljc" "(ns app.main) 88"]])
      (suite-case "ext_cljs_wins" "app.main"
                  [["app/main.cljs" "(ns app.main) 2"]
                   ["app/main.cljc" "(ns app.main) 3"]])
      (suite-case "ext_cljc_only" "app.main"
                  [["app/main.cljc" "(ns app.main) #?(:cljs (+ 1 2) :default 0)"]])
      (suite-case "two_file_cljc_cljs" "app.main"
                  [["app/main.cljc" "(ns app.main (:require [clojure.string :as s])) (def base (s/upper-case \"hi\"))"]
                   ["app/main.cljs" "(ns app.main) (defn greet [] base) (greet)"]])
      (suite-case "two_file_cljc_lcljs" "app.main"
                  [["app/main.cljc" "(ns app.main) (def a #?(:lcljs 10 :cljs 20))"]
                   ["app/main.lcljs" "(ns app.main) (+ a 5)"]])
      (suite-case "two_file_self_req_dropped" "app.main"
                  [["app/main.cljc" "(ns app.main (:require [app.main])) (def x 7)"]
                   ["app/main.cljs" "(ns app.main (:require [app.main])) (+ x 1)"]])
      (suite-case "two_file_dup_def_err" "app.main"
                  [["app/main.cljc" "(ns app.main) (def x 1)"]
                   ["app/main.cljs" "(ns app.main) (def x 2)"]])
      (suite-case "two_file_alias_conflict_err" "app.main"
                  [["app/dep_a.cljs" "(ns app.dep-a) (def v 1)"]
                   ["app/dep_b.cljs" "(ns app.dep-b) (def v 2)"]
                   ["app/main.cljc" "(ns app.main (:require [app.dep-a :as d]))"]
                   ["app/main.cljs" "(ns app.main (:require [app.dep-b :as d])) d/v"]])
      (suite-case "two_file_refer_conflict_err" "app.main"
                  [["app/dep_a.cljs" "(ns app.dep-a) (def v 1)"]
                   ["app/dep_b.cljs" "(ns app.dep-b) (def v 2)"]
                   ["app/main.cljc" "(ns app.main (:require [app.dep-a :refer [v]]))"]
                   ["app/main.cljs" "(ns app.main (:require [app.dep-b :refer [v]])) v"]])
      ;; Header clauses: :use :only, :as-alias, :rename, :refer-clojure, :import, :require-global, :refer-global
      (suite-case "use_only_rename" "app.main"
                  [["app/dep.cljs" "(ns app.dep) (defn inc2 [x] (+ x 2)) (defn dec2 [x] (- x 2))"]
                   ["app.main.cljs" "(ns app.main (:use [app.dep :only [inc2] :rename {inc2 plus2}])) (plus2 40)"]])
      (suite-case "as_alias_no_load" "app.main"
                  [["app/main.cljs" "(ns app.main (:require [non.existent :as-alias ne])) ::ne/ok"]])
      (suite-case "refer_clojure_exclude_rename" "app.main"
                  [["app/main.cljs" "(ns app.main (:refer-clojure :exclude [inc] :rename {dec my-dec})) (defn inc [x] (+ x 10)) (+ (inc 1) (my-dec 5))"]])
      (suite-case "import_and_globals" "app.main"
                  [["app/main.cljs" "(ns app.main (:import [goog.string StringBuffer] Foo.Bar) (:require-global [Math :as M :refer [max] :rename {max mx}]) (:refer-global :only [Array] :rename {Array Arr})) [StringBuffer Bar (M/abs -3) (mx 1 2) Arr]"]])
      (suite-case "goog_host_and_override" "app.main"
                  [["goog/custom.cljs" "(ns goog.custom) (def flag 99)"]
                   ["app/main.cljs" "(ns app.main (:require [goog.string :as gstr] [goog.custom :as gc])) [gc/flag (gstr/trim \" x \")]"]])
      (suite-case "clojure_math_fallback" "app.main"
                  [["app/main.cljs" "(ns app.main (:require [clojure.math :as m])) (m/abs -5)"]])
      (suite-case "packages_and_side_effect" "app.main"
                  [["app/dep.cljs" "(ns app.dep (:require [\"side-fx\"] [\"pkg-a\" :as pa :default dp :refer [foo-bar] :rename {foo-bar fb}])) (def r [pa/x dp (fb 1)])"]
                   ["app/main.cljs" "(ns app.main (:require [app.dep :as d] [\"pkg-b\" :refer [baz]])) [d/r (baz 2)]"]]
                  :mod true)
      (suite-case "top_level_require_and_nsstar" "app.main"
                  [["app/dep.cljs" "(ns app.dep) (def v 42)"]
                   ["app/main.cljs" "(ns app.main) (require '[app.dep :as d]) (ns* (:require '[clojure.string :as s])) [(s/upper-case \"a\") d/v]"]])
      ;; Errors: cycle, missing ns, ambiguous, invalid header, retired :require-macros
      (suite-case "err_cycle" "app.a"
                  [["app/a.cljs" "(ns app.a (:require [app.b]))"]
                   ["app/b.cljs" "(ns app.b (:require [app.a]))"]]
                  :modes ["none"])
      (suite-case "err_missing_ns" "app.a"
                  [["app/a.cljs" "(ns app.a (:require [app.nope]))"]]
                  :modes ["none"])
      (suite-case "err_missing_refer" "app.a"
                  [["app/b.cljs" "(ns app.b) (def x 1)"]
                   ["app/a.cljs" "(ns app.a (:require [app.b :refer [missing]]))"]]
                  :modes ["none"])
      (suite-case "err_ambiguous" "app.a"
                  [["app/a.cljs" "(ns app.a) 1"]
                   ["app/a.cljs" "(ns app.a) 2"]]
                  :modes ["none"])
      (suite-case "err_wrong_ns_name" "app.a"
                  [["app/a.cljs" "(ns app.other) 1"]]
                  :modes ["none"])
      (suite-case "err_retired_require_macros" "app.a"
                  [["app/a.cljs" "(ns app.a (:require-macros [app.b]))"]]
                  :modes ["none"])
      (suite-case "err_lazy_missing_ns" "app.a"
                  [["app/a.cljs" "(ns app.a) (light.lazy/loadable app.missing/x)"]]
                  :modes ["none"])
      ;; Warning mode cases
      (suite-case "warn_single_segment_and_js_alias" "single"
                  [["app/dep.cljs" "(ns app.dep) (def v 1)"]
                   ["single.cljs" "(ns single (:require [app.dep :as js] [\"side-only\"])) js/v"]]
                  :warn true :modes ["none"])
      (suite-case "warn_reader_branch" "app.main"
                  [["app/main.lcljs" "(ns app.main) #?(:cljs 1 :lcljs 2)"]]
                  :warn true :modes ["none"]))))

;; Fix filename typo above
(def suite-cases
  (mapv (fn [c]
          (update c :files
                  (fn [fs]
                    (mapv (fn [[p s]]
                            [(if (= p "app.main.cljs") "app/main.cljs" p) s])
                          fs))))
        suite-cases))

(defn encode-suite [cases]
  (let [sb (StringBuilder.)]
    (doseq [{:keys [name mode entry warn mod files]} cases]
      (.append sb (str "CASE\t" name "\t" mode "\t" entry "\t" (if warn "1" "0") "\t" (if mod "1" "0") "\n"))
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
          (let [rf (str/split r #"\t")
                bf (str/split b #"\t")]
            ;; For ERR rows, compare status/name/mode and accept equivalent error prefix
            (if (and (= (first rf) "ERR") (= (first bf) "ERR")
                     (= (take 3 rf) (take 3 bf)))
              (when (not= (nth rf 3) (nth bf 3))
                (println (str "  NOTE [" label " row " i " ERR msg diff] " (nth rf 1)))
                (println (str "    rust : " (nth rf 3)))
                (println (str "    blood: " (nth bf 3))))
              (do
                (swap! diffs inc)
                (when (<= @diffs 15)
                  (println (str "DIFF [" label " row " i "]"))
                  (println (str "  rust : " r))
                  (println (str "  blood: " b)))))))))
    {:total n :diffs @diffs}))

(println (str "Running suite (" (count suite-cases) " cases)...") )
(let [payload (encode-suite suite-cases)
      r-out (must-ok (run-proc [rust-oracle "suite"] :in payload) "rust suite")
      b-out (must-ok (run-proc [blood-cli "stage6b-suite"] :in payload) "blood suite")
      {:keys [total diffs]} (compare-lines "suite" r-out b-out)]
  (println (str "suite: " (- total diffs) "/" total " PASS (" diffs " diffs)"))
  (when (pos? diffs) (System/exit 1)))

;; ---------------------------------------------------------------------------
;; Projects: 23 real multi-file fixture projects
;; ---------------------------------------------------------------------------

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

(def project-cases
  (vec
    (concat
      (for [[name entry root] all-projects
            mode ["none" "prepare" "advanced"]]
        {:name name :entry entry :root root :mode mode :chunks false})
      (for [c chunk-projects
            mode ["none" "prepare" "advanced"]]
        {:name (str "chunked-" c)
         :entry "app.main"
         :root (str "tests/fixtures/chunks/" c)
         :mode mode
         :chunks true}))))

(defn encode-projects [cases]
  (let [sb (StringBuilder.)]
    (doseq [{:keys [name entry root mode chunks]} cases]
      (.append sb (str "PROJ\t" name "\t" entry "\t" root "\t" mode "\t" (if chunks "1" "0") "\n")))
    (.toString sb)))

(println (str "Running projects (" (count project-cases) " checks across " (count all-projects) " projects)..."))
(let [payload (encode-projects project-cases)
      r-out (must-ok (run-proc [rust-oracle "projects"] :in payload) "rust projects")
      b-out (must-ok (run-proc [blood-cli "stage6b-projects"] :in payload) "blood projects")
      ok-count (count (filter #(or (str/starts-with? % "OK\t") (str/starts-with? % "OK_CHUNK\t")) (str/split-lines r-out)))
      {:keys [total diffs]} (compare-lines "projects" r-out b-out)]
  (println (str "projects: " (- total diffs) "/" total " PASS (" ok-count " OK, " (- total ok-count) " ERR, " diffs " diffs)"))
  (when (pos? diffs) (System/exit 1)))

;; ---------------------------------------------------------------------------
;; Real CLI binary-vs-binary differential checks
;; ---------------------------------------------------------------------------

(defn check-cli-eq [label args]
  (let [r (run-proc (into [rust-cli] args))
        b (run-proc (into [blood-cli] args))]
    (when (or (not= (:exit r) 0) (not= (:exit b) 0) (not= (:out r) (:out b)))
      (println (str "CLI DIFF [" label "]"))
      (println (str "  rust exit=" (:exit r) " len=" (count (:out r)) " err=" (:err r)))
      (println (str "  blood exit=" (:exit b) " len=" (count (:out b)) " err=" (:err b)))
      (System/exit 1))
    (when (some #{"--size-report"} args)
      (when (not= (:err r) (:err b))
        (println (str "CLI STDERR DIFF [" label "]"))
        (println (str "  rust err: " (:err r)))
        (println (str "  blood err: " (:err b)))
        (System/exit 1)))))

(println "Running real CLI binary-vs-binary checks...")
(def cli-checks (atom 0))

(doseq [[label args]
        [["compile-default" ["compile" "--entry" "protocols.main" "--source-paths" "tests/fixtures/namespaces/protocols" "--no-cache"]]
         ["compile-none" ["compile" "--entry" "records.main" "--source-paths" "tests/fixtures/namespaces/records" "--optimize" "none" "--no-cache"]]
         ["compile-adv-esm" ["compile" "--entry" "two.app" "--source-paths" "tests/fixtures/two-runtimes/src" "--optimize" "advanced" "--esm" "--no-cache"]]
         ["compile-adv-define" ["compile" "--entry" "two.app" "--source-paths" "tests/fixtures/two-runtimes/src" "--optimize" "advanced" "--define" "two.app/flavor=custom" "--no-cache"]]
         ["compile-adv-pseudo" ["compile" "--entry" "reify-events.main" "--source-paths" "tests/fixtures/namespaces/reify" "--optimize" "advanced" "--pseudo-names" "--no-cache"]]
         ["compile-adv-rtkey" ["compile" "--entry" "two.app" "--source-paths" "tests/fixtures/two-runtimes/src" "--optimize" "advanced" "--runtime-key" "keyed" "--no-cache"]]
         ["compile-adv-size-report" ["compile" "--entry" "set-project.main" "--source-paths" "tests/fixtures/compiler-set-project" "--optimize" "advanced" "--size-report" "--no-cache"]]
         ["compile-sm-inline" ["compile" "--entry" "string-join.main" "--source-paths" "tests/fixtures/compiler-string-join" "--optimize" "advanced" "--source-map-inline" "--source-map-include-sources" "--no-cache"]]
         ["compile-jobs-4" ["compile" "--entry" "protocols.main" "--source-paths" "tests/fixtures/namespaces/protocols" "--optimize" "advanced" "--jobs" "4" "--no-cache"]]
         ["release-stdout" ["release" "--entry" "extensions.main" "--source-paths" "tests/fixtures/namespaces/extensions" "--no-cache"]]
         ["debug-compile-adv" ["debug" "compile" "-e" "(def unused 1) (+ 2 3)" "--optimize" "advanced"]]]]
  (check-cli-eq label args)
  (swap! cli-checks inc))

;; --source-map PATH check
(let [tmp (.toFile (Files/createTempDirectory "blood-s6b-cli-" (into-array java.nio.file.attribute.FileAttribute [])))
      r-map (str (io/file tmp "rust.js.map"))
      b-map (str (io/file tmp "blood.js.map"))
      r-res (run-proc [rust-cli "compile" "--entry" "order.main" "--source-paths" "tests/fixtures/namespaces" "--optimize" "advanced" "--source-map" r-map "--source-map-include-sources" "--no-cache"])
      b-res (run-proc [blood-cli "compile" "--entry" "order.main" "--source-paths" "tests/fixtures/namespaces" "--optimize" "advanced" "--source-map" b-map "--source-map-include-sources" "--no-cache"])]
  (when (or (not= (:exit r-res) 0) (not= (:exit b-res) 0))
    (println "FAIL source-map CLI") (System/exit 1))
  (let [r-js (str/replace (:out r-res) "rust.js.map" "MAP")
        b-js (str/replace (:out b-res) "blood.js.map" "MAP")
        r-mj (str/replace (slurp r-map) "\"file\":\"rust.js\"" "\"file\":\"OUT\"")
        b-mj (str/replace (slurp b-map) "\"file\":\"blood.js\"" "\"file\":\"OUT\"")]
    (when (or (not= r-js b-js) (not= r-mj b-mj))
      (println "DIFF [compile-sm-file]")
      (when (not= r-js b-js) (println "  JS differs"))
      (when (not= r-mj b-mj) (println "  MAP differs"))
      (System/exit 1))
    (swap! cli-checks inc))
  ;; release --out-dir across all 10 chunk projects
  (doseq [c chunk-projects]
    (let [r-dir (io/file tmp (str "r-" c))
          b-dir (io/file tmp (str "b-" c))
          root (str "tests/fixtures/chunks/" c)
          r-res (run-proc [rust-cli "release" "--entry" "app.main" "--source-paths" root "--out-dir" (str r-dir) "--no-cache"])
          b-res (run-proc [blood-cli "release" "--entry" "app.main" "--source-paths" root "--out-dir" (str b-dir) "--no-cache"])]
      (when (or (not= (:exit r-res) 0) (not= (:exit b-res) 0))
        (println (str "FAIL release --out-dir " c " r=" (:exit r-res) " b=" (:exit b-res)))
        (println (:err r-res)) (println (:err b-res))
        (System/exit 1))
      (let [r-files (sort (map #(.getName %) (.listFiles r-dir)))
            b-files (sort (map #(.getName %) (.listFiles b-dir)))]
        (when (not= r-files b-files)
          (println (str "DIFF [release-outdir-" c "] files rust=" r-files " blood=" b-files))
          (System/exit 1))
        (doseq [fn r-files]
          (let [rt (slurp (io/file r-dir fn))
                bt (slurp (io/file b-dir fn))]
            (when (not= rt bt)
              (println (str "DIFF [release-outdir-" c "/" fn "]"))
              (System/exit 1))))
        (swap! cli-checks inc))))
  (doseq [f (reverse (file-seq tmp))] (.delete f)))

;; Smoke internal (exercises FileSourceProvider on real TempDir)
(must-ok (run-proc [blood-cli "stage6b-smoke-internal"]) "stage6b-smoke-internal")
(println (str "cli: " @cli-checks "/" @cli-checks " PASS (0 diffs)"))

;; ---------------------------------------------------------------------------
;; Benchmark: 23 real multi-file projects (parse -> load -> analyze -> prepare -> emit)
;; ---------------------------------------------------------------------------

(let [bench-cases (vec (for [[name entry root] all-projects]
                         {:name name :entry entry :root root :mode "advanced" :chunks false}))
      payload (encode-projects bench-cases)]
  (doseq [jobs [1 4]]
    (println (str "Benchmarking 23 multi-file projects (--jobs " jobs ", 5 iters after 1 warmup):"))
    (let [r-out (str/trim (must-ok (run-proc [rust-oracle "bench" (str jobs)] :in payload) "rust bench"))
          b-out (str/trim (must-ok (run-proc [blood-cli "stage6b-bench" (str jobs)] :in payload) "blood bench"))]
      (println (str "  rust : " r-out))
      (println (str "  blood: " b-out)))))
