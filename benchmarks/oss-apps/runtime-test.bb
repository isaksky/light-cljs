#!/usr/bin/env bb
;; Fast mock-based unit tests for benchmarks/oss-apps/runtime.bb.
;; Invokes NO compiler, NO shadow-cljs, and NO Node.
(ns benchmarks.oss-apps.runtime-test
  (:require [babashka.fs :as fs]
            [cheshire.core :as json]
            [clojure.edn :as edn]
            [clojure.string :as str]
            [clojure.test :refer [deftest is testing run-tests]]))

(def here (fs/parent (fs/canonicalize *file*)))
(load-file (str (fs/path here "runtime.bb")))

(alias 'rt 'benchmarks.oss-apps.runtime)
(alias 'policy 'runtime-micro.policy)

(defn quiet [f]
  (let [out (java.io.StringWriter.)
        err (java.io.StringWriter.)]
    (binding [*out* out *err* err]
      {:result (f) :out (str out) :err (str err)})))

(defn approx= [expected actual tol]
  (<= (Math/abs (- (double expected) (double actual))) tol))

;; ---------------------------------------------------------------------------
;; 1. CLI argument parsing

(deftest cli-arg-parsing
  (testing "help and list"
    (is (= {:cmd :help} (rt/parse-args ["--help"])))
    (is (= {:cmd :help} (rt/parse-args ["-h"])))
    (is (= {:cmd :help} (rt/parse-args ["run" "--help"])))
    (let [l1 (rt/parse-args ["--list"])
          l2 (rt/parse-args ["--list" "athens" "--scenarios" "markdown-parse"])]
      (is (= :list (:cmd l1)))
      (is (= ["athens" "logseq" "calva"] (:apps l1)))
      (is (= :list (:cmd l2)))
      (is (= ["athens"] (:apps l2)))
      (is (= ["markdown-parse"] (:scenarios l2)))))

  (testing "build defaults and options"
    (let [b (rt/parse-args ["build" "athens" "calva" "--work" "tmp/w" "--light" "bin/l" "--jobs" "4" "--light-only"])]
      (is (= :build (:cmd b)))
      (is (= ["athens" "calva"] (:apps b)))
      (is (= 4 (:jobs b)))
      (is (true? (:light-only b)))
      (is (false? (:shadow-only b)))))

  (testing "check defaults and overrides"
    (let [c1 (rt/parse-args ["check" "--work" "tmp/w" "--light" "bin/l"])
          c2 (rt/parse-args ["check" "logseq" "--work" "tmp/w" "--light" "bin/l"
                             "--skip-build" "--scale" "0.25" "--scenarios" "calc-grammar,datascript-rules"])]
      (is (= [:check 1 1 1 0.1]
             [(:cmd c1) (:runs c1) (:rounds c1) (:warmup c1) (:scale c1)]))
      (is (= ["athens" "logseq" "calva"] (:apps c1)))
      (is (= ["logseq"] (:apps c2)))
      (is (true? (:skip-build c2)))
      (is (= 0.25 (:scale c2)))
      (is (= ["calc-grammar" "datascript-rules"] (:scenarios c2)))))

  (testing "run defaults and full options"
    (let [r1 (rt/parse-args ["run" "--work" "tmp/w" "--light" "bin/l" "--out" "tmp/o"])
          r2 (rt/parse-args ["run" "athens" "--work" "tmp/w" "--light" "bin/l" "--out" "tmp/o"
                             "--runs" "7" "--rounds" "4" "--warmup" "0" "--scale" "0.5"
                             "--scenarios" "athens/markdown-parse" "--jobs" "8"
                             "--skip-build" "--baseline" "base.edn" "--gate"
                             "--max-load" "2.5" "--load-wait" "60"])]
      (is (= [:run 5 5 2 1.0 false false false]
             [(:cmd r1) (:runs r1) (:rounds r1) (:warmup r1) (:scale r1)
              (:gate r1) (:light-only r1) (:shadow-only r1)]))
      (is (= 7 (:runs r2)))
      (is (= 4 (:rounds r2)))
      (is (= 0 (:warmup r2)))
      (is (= 0.5 (:scale r2)))
      (is (= 8 (:jobs r2)))
      (is (= 2.5 (:max-load r2)))
      (is (= 60 (:load-wait r2)))
      (is (true? (:gate r2)))
      (is (true? (:skip-build r2)))
      (is (= ["athens/markdown-parse"] (:scenarios r2)))))

  (testing "invalid flags, apps, bounds, and conflicts throw"
    (doseq [bad [[]
                 ["bogus"]
                 ["run" "--unknown"]
                 ["run" "unknown-app" "--work" "w" "--out" "o"]
                 ["build" "--work" "w" "--light-only" "--shadow-only"]
                 ["run" "--work" "w" "--out" "o" "--light-only" "--shadow-only"]
                 ["run" "--work" "w" "--out" "o" "--shadow-only" "--gate"]
                 ["run" "--work" "w" "--out" "o" "--shadow-only" "--baseline" "b.edn"]
                 ["build" "--work" "w" "--gate"]
                 ["check" "--work" "w" "--light-only"]
                 ["check" "--work" "w" "--shadow-only"]
                 ["run" "--runs" "0"]
                 ["run" "--runs" "abc"]
                 ["run" "--rounds" "-2"]
                 ["run" "--warmup" "-1"]
                 ["run" "--scale" "0"]
                 ["run" "--scale" "NaN"]
                 ["run" "--jobs" "0"]
                 ["run" "--max-load" "-1.0"]
                 ["run" "--scenarios" ""]
                 ["run" "--scenarios" " , "]
                 ["run" "--work"]
                 ["run" "--work" "--out" "x"]
                 ["run" "--runs" "3" "--runs" "5"]]]
      (is (thrown? Exception (rt/parse-args bad)) (pr-str bad)))))

;; ---------------------------------------------------------------------------
;; 2. Bench config resolution, scenario selection, build & node commands

(deftest bench-config-and-selection
  (testing "built-in defaults cover all 3 apps and 15 scenarios"
    (let [plan (rt/select-plan rt/known-apps rt/default-bench-configs nil)]
      (is (= ["athens" "logseq" "calva"] (mapv :app plan)))
      (is (= 15 (reduce + (map (comp count :scenarios) plan))))
      (is (every? :all? plan))))

  (testing "resolve-bench-config falls back to defaults and merges manifest :bench"
    (let [d (rt/resolve-bench-config "athens" {})
          m (rt/resolve-bench-config "athens" {:bench {:build-id :custom-bench
                                                       :assert-no-imports false}})]
      (is (= :build-target (:kind d)))
      (is (= "bench" (:build-id d)))
      (is (true? (:assert-no-imports d)))
      (is (= "custom-bench" (:build-id m)))
      (is (false? (:assert-no-imports m)))
      (is (= (:scenarios d) (:scenarios m)))))

  (testing "scenario selection supports exact and app/scenario forms"
    (let [p1 (rt/select-plan rt/known-apps rt/default-bench-configs
                             ["markdown-parse" "calva/pretty-print"])]
      (is (= ["athens" "calva"] (mapv :app p1)))
      (is (= ["markdown-parse"] (:scenarios (first p1))))
      (is (= ["pretty-print"] (:scenarios (second p1))))
      (is (every? (complement :all?) p1)))
    (is (thrown? Exception (rt/select-plan rt/known-apps rt/default-bench-configs ["nope"])))
    (is (thrown? Exception (rt/select-plan ["logseq"] rt/default-bench-configs ["markdown-parse"])))
    (is (thrown? Exception (rt/select-plan ["athens"] rt/default-bench-configs ["athens/nope"])))
    (is (thrown? Exception (rt/select-plan ["athens"] rt/default-bench-configs ["calva/pretty-print"]))))

  (testing "build and node command construction"
    (is (= ["/bin/light" "release" "bench" "--no-cache" "--jobs" "4"]
           (rt/light-bench-build-cmd "/bin/light" "bench" {:jobs 4})))
    (is (= ["clojure" "-J-XX:ActiveProcessorCount=4" "-M:shadow" "release" "bench"]
           (rt/shadow-bench-build-cmd ["clojure" "-M:shadow"] "bench" {:jobs 4})))
    (is (= ["clojure" "-M:shadow" "release" "calva-lib"]
           (rt/shadow-bench-build-cmd ["clojure" "-M:shadow"] "calva-lib" {})))
    (let [bt-entry {:app "athens"
                    :bench (rt/default-bench-configs "athens")
                    :light-dir "/tmp/w/athens/light"
                    :shadow-dir "/tmp/w/athens/shadow"
                    :light-bundle "/tmp/w/athens/light/out/bench/athens.bench.js"
                    :shadow-bundle "/tmp/w/athens/shadow/out/bench/athens-bench.js"}
          nh-entry {:app "calva"
                    :bench (rt/default-bench-configs "calva")
                    :light-dir "/tmp/w/calva/light"
                    :shadow-dir "/tmp/w/calva/shadow"
                    :light-bundle "/tmp/w/calva/light/out/release/calva.repl.input.evaluate.js"
                    :shadow-bundle "/tmp/w/calva/shadow/out/release/cljs-lib.js"}
          l-cmd (:cmd (rt/node-command-for bt-entry :light))
          s-cmd (:cmd (rt/node-command-for bt-entry :shadow))
          c-cmd (:cmd (rt/node-command-for nh-entry :light))]
      (is (= "node" (first l-cmd)))
      (is (= "--input-type=module" (second l-cmd)))
      (is (str/includes? (nth l-cmd 3) "pathToFileURL"))
      (is (str/ends-with? (last l-cmd) "athens.bench.js"))
      (is (= ["node" "/tmp/w/athens/shadow/out/bench/athens-bench.js"] s-cmd))
      (is (= "node" (first c-cmd)))
      (is (str/ends-with? (second c-cmd) "benchmarks/oss-apps/calva/bench.mjs"))
      (is (= ["--target" "light" "--bundle" "/tmp/w/calva/light/out/release/calva.repl.input.evaluate.js"]
             (vec (drop 2 c-cmd)))))))

;; ---------------------------------------------------------------------------
;; 3. __OSS_BENCH_JSON__ stdout parsing

(deftest parse-bench-stdout-tests
  (testing "ignores noisy console.debug lines and parses map-based results"
    (let [stdout (str "console.debug: booting datascript...\n"
                      "some other noisy line\n"
                      "__OSS_BENCH_JSON__ "
                      (json/generate-string
                       {:app "athens"
                        :results {"markdown-parse" {:samples [12.5 12.1 12.3] :checksum "abc123"}
                                  "datalog-queries" {:samples_ms [45.0 44.2] :checksum 987654}}})
                      "\ntrailing log line\n")
          parsed (rt/parse-bench-stdout stdout)]
      (is (= {:samples [12.5 12.1 12.3] :checksum "abc123" :unit :ms}
             (get parsed "markdown-parse")))
      (is (= {:samples [45.0 44.2] :checksum "987654" :unit :ms}
             (get parsed "datalog-queries")))))

  (testing "parses array-based scenarios with rounds_ms (exact Athens/Calva wire format), scalar median_ms, and numeric 0 checksum"
    (let [wire-stdout (str "console.debug: init\n__OSS_BENCH_JSON__ "
                           (json/generate-string
                            {:app "athens"
                             :scenarios [{:name "markdown-parse"
                                          :iters 4
                                          :warmup 2
                                          :rounds_ms [12.3 12.1 12.5]
                                          :median_ms 12.3
                                          :checksum "0123456789abcdef"}]}))
          wire-parsed (rt/parse-bench-stdout wire-stdout)
          stdout (str "__OSS_BENCH_JSON__ "
                      (json/generate-string
                       {:scenarios [{:name "pretty-print" :median_ms 8.75 :checksum 0}
                                    {:scenario "parse-forms" :times_ms [3.1 3.2] :hash "h1"}]}))
          parsed (rt/parse-bench-stdout stdout)]
      (is (= {:samples [12.3 12.1 12.5] :checksum "0123456789abcdef" :unit :ms}
             (get wire-parsed "markdown-parse")))
      (is (= {:samples [8.75] :checksum "0" :unit :ms} (get parsed "pretty-print")))
      (is (= {:samples [3.1 3.2] :checksum "h1" :unit :ms} (get parsed "parse-forms")))))

  (testing "rejects missing marker, duplicate marker, malformed JSON, bad samples/checksums"
    (doseq [bad [""
                 "console.debug: no marker here\n"
                 "__OSS_BENCH_JSON__ {not valid json"
                 "__OSS_BENCH_JSON__ [1,2,3]"
                 (str "__OSS_BENCH_JSON__ {\"results\":{\"a\":{\"samples\":[1],\"checksum\":\"1\"}}}\n"
                      "__OSS_BENCH_JSON__ {\"results\":{\"a\":{\"samples\":[1],\"checksum\":\"1\"}}}\n")
                 "__OSS_BENCH_JSON__ {\"results\":{}}"
                 "__OSS_BENCH_JSON__ {\"results\":{\"a\":{\"samples\":[],\"checksum\":\"1\"}}}"
                 "__OSS_BENCH_JSON__ {\"results\":{\"a\":{\"samples\":[0],\"checksum\":\"1\"}}}"
                 "__OSS_BENCH_JSON__ {\"results\":{\"a\":{\"samples\":[-1.5],\"checksum\":\"1\"}}}"
                 "__OSS_BENCH_JSON__ {\"results\":{\"a\":{\"samples\":[\"1.5\"],\"checksum\":\"1\"}}}"
                 "__OSS_BENCH_JSON__ {\"results\":{\"a\":{\"samples\":[1.5],\"checksum\":\"   \"}}}"
                 "__OSS_BENCH_JSON__ {\"results\":{\"a\":{\"samples\":[1.5],\"checksum\":null}}}"
                 "__OSS_BENCH_JSON__ {\"scenarios\":[{\"name\":\"a\",\"samples\":[1],\"checksum\":\"1\"},{\"name\":\"a\",\"samples\":[2],\"checksum\":\"1\"}]}"]]
      (is (thrown? Exception (rt/parse-bench-stdout bad)) (pr-str bad)))))

;; ---------------------------------------------------------------------------
;; 4. assert-no-imports! check

(deftest assert-no-imports-tests
  (testing "light ESM rejects external imports and accepts clean bundles"
    (is (true? (rt/check-no-imports-text!
                :light
                "const importFoo = 1;\nconst s = \"import x from 'y'\";\nexport function run() { return importFoo; }\n"
                "clean.js")))
    (doseq [bad ["import React from 'react';\nconsole.log(React);\n"
                 "const a = 1;\nimport { foo } from './bar.js';\n"
                 "import\"side-effect\";\n"
                 "import*as ns from\"pkg\";\n"]]
      (is (thrown-with-msg? Exception #"external import"
                            (rt/check-no-imports-text! :light bad "bad.js"))
          (pr-str bad))))

  (testing "shadow JS rejects shadow$bridge and accepts clean bundles"
    (is (true? (rt/check-no-imports-text!
                :shadow
                "var shadow_ok = 1; console.log('__OSS_BENCH_JSON__ {}');\n"
                "clean-shadow.js")))
    (is (thrown-with-msg? Exception #"shadow\$bridge"
                          (rt/check-no-imports-text!
                           :shadow
                           "var m = shadow$bridge('react');\n"
                           "bad-shadow.js"))))

  (testing "file-backed assert-no-imports! checks disk and rejects missing files"
    (fs/with-temp-dir [tmp]
      (let [clean-l (fs/path tmp "light-clean.js")
            bad-l (fs/path tmp "light-bad.js")
            bad-s (fs/path tmp "shadow-bad.js")]
        (spit (str clean-l) "const x = 42;\n")
        (spit (str bad-l) "import fs from 'node:fs';\n")
        (spit (str bad-s) "globalThis.shadow$bridge = {};\n")
        (is (true? (rt/assert-no-imports! :light clean-l)))
        (is (thrown? Exception (rt/assert-no-imports! :light bad-l)))
        (is (thrown? Exception (rt/assert-no-imports! :shadow bad-s)))
        (is (thrown? Exception (rt/assert-no-imports! :light (fs/path tmp "missing.js"))))))))

;; ---------------------------------------------------------------------------
;; 5. Static --list and --help via -main (zero builds, zero Node)

(deftest main-list-and-help
  (testing "--help exits 0 and prints usage"
    (let [{:keys [result out]} (quiet #(rt/-main ["--help"]))]
      (is (= 0 result))
      (is (str/includes? out "Usage:"))
      (is (str/includes? out "runtime.bb run"))))

  (testing "--list prints all 3 apps and 15 scenarios and exits 0"
    (let [{:keys [result out]} (quiet #(rt/-main ["--list"]))]
      (is (= 0 result))
      (doseq [app rt/known-apps
              sc (get-in rt/default-bench-configs [app :scenarios])]
        (is (str/includes? out app) (str "missing app " app))
        (is (str/includes? out sc) (str "missing scenario " sc)))
      (is (str/includes? out "Total: 15 scenarios across 3 app(s)")))))

;; ---------------------------------------------------------------------------
;; 6. Mock helpers for end-to-end check & run tests (zero compiler / Node)

(defn- mock-entry [tmp app]
  (let [bench (rt/default-bench-configs app)
        l-dir (fs/path tmp app "light")
        s-dir (fs/path tmp app "shadow")]
    {:app app
     :app-dir (fs/path tmp app)
     :manifest {:app (keyword app) :name app}
     :bench bench
     :light-dir l-dir
     :shadow-dir s-dir
     :light-bundle (fs/path l-dir (:light-out bench))
     :shadow-bundle (fs/path s-dir (:shadow-out bench))
     :shadow-cmd ["clojure" "-M:shadow"]}))

(def ^:private mock-env
  {:date "2026-12-29"
   :light-cljs {:binary "/mock/light-cljs" :sha256 "abcdef0123456789abcdef"}
   :shadow-cljs "3.5.15"
   :node "v22.0.0"
   :babashka "1.12.0"
   :os "macOS 15.0"
   :machine {:cpu "Apple M3 Max" :cpus 16 :memory-gib 64}})

(defn- with-mock-runtime [tmp run-node-fn f]
  (with-redefs [rt/exclusive-run! (fn [_ body] (body))
                rt/load-app-entry (fn [_ app] (mock-entry tmp app))
                rt/ensure-built! (fn [_ tools _]
                                   (into {} (for [t tools]
                                              [t {:path (str "/mock/" (name t) ".js")
                                                  :bytes 100000 :gzip 25000}])))
                rt/environment-metadata (constantly mock-env)
                rt/run-node-bench! run-node-fn]
    (quiet f)))

;; ---------------------------------------------------------------------------
;; 7. Checksum verification in `check` and `run`

(deftest checksum-verification-tests
  (fs/with-temp-dir [tmp]
    (testing "check passes (exit 0) when light and shadow checksums match"
      (let [calls (atom [])
            {:keys [result out]}
            (with-mock-runtime tmp
              (fn [entry tool scenarios opts]
                (swap! calls conj [(:app entry) tool scenarios (:warmup opts) (:rounds opts) (:scale opts)])
                {:rows (into {} (for [sc scenarios]
                                  [sc {:samples [(if (= tool :light) 10.0 12.0)]
                                       :checksum (str "ck-" sc)
                                       :unit :ms}]))
                 :load [0.5 0.4 0.3]})
              #(rt/-main ["check" "athens" "--work" (str tmp) "--light" "/mock/light"
                          "--scenarios" "markdown-parse,datalog-queries"]))]
        (is (= 0 result))
        (is (= [["athens" :light ["markdown-parse" "datalog-queries"] 1 1 0.1]
                ["athens" :shadow ["markdown-parse" "datalog-queries"] 1 1 0.1]]
               @calls))
        (is (str/includes? out "markdown-parse"))
        (is (str/includes? out "PASS"))))

    (testing "check fails closed (exit 2) on light vs shadow checksum mismatch"
      (let [{:keys [result err]}
            (with-mock-runtime tmp
              (fn [_ tool scenarios _]
                {:rows (into {} (for [sc scenarios]
                                  [sc {:samples [10.0]
                                       :checksum (if (= tool :light) "ck-light" "ck-shadow")
                                       :unit :ms}]))
                 :load [0.5 0.4 0.3]})
              #(rt/-main ["check" "athens" "--work" (str tmp) "--light" "/mock/light"
                          "--scenarios" "markdown-parse"]))]
        (is (= 2 result))
        (is (str/includes? err "Checksums of athens/markdown-parse differ"))))

    (testing "run fails closed (exit 2) on cross-run checksum drift within same tool"
      (let [n (atom 0)
            prefix (str (fs/path tmp "drift"))
            {:keys [result err]}
            (with-mock-runtime tmp
              (fn [_ _ scenarios _]
                (let [i (swap! n inc)]
                  {:rows (into {} (for [sc scenarios]
                                    [sc {:samples [10.0 10.2]
                                         :checksum (str "ck-" i)
                                         :unit :ms}]))
                   :load [0.5 0.4 0.3]}))
              #(rt/-main ["run" "athens" "--work" (str tmp) "--light" "/mock/light"
                          "--out" prefix "--runs" "3" "--light-only"
                          "--scenarios" "markdown-parse"]))]
        (is (= 2 result))
        (is (str/includes? err "Checksums of athens/markdown-parse differ"))
        (is (= :error (:status (edn/read-string (slurp (str prefix ".edn"))))))))))

;; ---------------------------------------------------------------------------
;; 8. Paired process ordering, median-of-medians, geomean, reports, & --gate recheck

(deftest paired-aggregation-reports-and-gate
  (fs/with-temp-dir [tmp]
    (testing "paired alternating orders, median-of-medians, geomeans, EDN + Markdown output"
      (let [calls (atom [])
            ;; 3 runs per tool:
            ;;   athens/markdown-parse:
            ;;     light runs:  [10, 12, 14] (med 12), [20, 22, 24] (med 22), [14, 16, 18] (med 16) -> mom = 16.0
            ;;     shadow runs: [32, 32, 32] -> mom = 32.0 => ratio = 0.5x
            ;;   athens/datalog-queries:
            ;;     light runs:  [20, 20, 20] -> mom = 20.0
            ;;     shadow runs: [10, 10, 10] -> mom = 10.0 => ratio = 2.0x
            ;;   app shadow-ratio-geomean = sqrt(0.5 * 2.0) = 1.0x!
            ;;   calva/pretty-print:
            ;;     light = 9.0, shadow = 9.0 => ratio = 1.0x
            ;;   overall shadow-ratio-geomean = cbrt(0.5 * 2.0 * 1.0) = 1.0x!
            light-mp-seq (atom [[10.0 12.0 14.0] [20.0 22.0 24.0] [14.0 16.0 18.0]])
            prefix (str (fs/path tmp "paired-report"))
            {:keys [result out]}
            (with-mock-runtime tmp
              (fn [entry tool scenarios _]
                (swap! calls conj [(:app entry) tool (vec scenarios)])
                {:rows (into {}
                             (for [sc scenarios]
                               [sc {:samples
                                    (case [sc tool]
                                      ["markdown-parse" :light]
                                      (let [s (first @light-mp-seq)]
                                        (swap! light-mp-seq rest)
                                        s)
                                      ["markdown-parse" :shadow] [32.0 32.0 32.0]
                                      ["datalog-queries" :light] [20.0 20.0 20.0]
                                      ["datalog-queries" :shadow] [10.0 10.0 10.0]
                                      ["pretty-print" :light] [9.0 9.0 9.0]
                                      ["pretty-print" :shadow] [9.0 9.0 9.0])
                                    :checksum (str "ok-" sc)
                                    :unit :ms}]))
                 :load [0.8 0.7 0.6]})
              #(rt/-main ["run" "athens" "calva" "--work" (str tmp) "--light" "/mock/light"
                          "--out" prefix "--runs" "3" "--rounds" "3"
                          "--scenarios" "athens/markdown-parse,athens/datalog-queries,calva/pretty-print"]))]
        (is (= 0 result))
        ;; Verify strict alternating/reversing paired orders (athens offset 0, calva offset 1)
        (let [athens-tools (mapv second (filter #(= "athens" (first %)) @calls))
              calva-tools (mapv second (filter #(= "calva" (first %)) @calls))]
          (is (= [:light :shadow :shadow :light :shadow :light] athens-tools))
          (is (= [:shadow :light :light :shadow :light :shadow] calva-tools)))
        ;; Verify EDN report metrics
        (let [edn-path (str prefix ".edn")
              md-path (str prefix ".md")
              rep (edn/read-string (slurp edn-path))
              md (slurp md-path)
              athens-rows (get-in rep [:groups 0 :rows])
              mp-row (first athens-rows)
              dq-row (second athens-rows)]
          (is (= :pass (:status rep)))
          (is (= :ms (:unit mp-row)))
          (is (approx= 16.0 (get-in mp-row [:initial :medians :candidate]) 1e-9))
          (is (approx= 32.0 (get-in mp-row [:initial :medians :shadow]) 1e-9))
          (is (approx= 0.5 (get-in mp-row [:initial :ratios :shadow]) 1e-9))
          (is (approx= 2.0 (get-in dq-row [:initial :ratios :shadow]) 1e-9))
          (is (approx= 1.0 (get-in rep [:summary :apps 0 :shadow-ratio-geomean]) 1e-9))
          (is (approx= 1.0 (get-in rep [:summary :overall :shadow-ratio-geomean]) 1e-9))
          ;; Markdown report written atomically AND printed to stdout
          (is (str/includes? md "# OSS Apps Steady-State Runtime Benchmark Report"))
          (is (str/includes? md "## Summary"))
          (is (str/includes? md "| **Overall** | **3** |"))
          (is (str/includes? md "markdown-parse"))
          (is (str/includes? md "pretty-print"))
          (is (str/includes? out "## Summary")))))

    (testing "--gate transient spike recovers on focused recheck -> :noise, exit 0"
      (let [calls (atom [])
            prefix (str (fs/path tmp "gate-noise"))
            {:keys [result]}
            (with-mock-runtime tmp
              (fn [_ tool scenarios _]
                (let [n (count (swap! calls conj [tool (vec scenarios)]))]
                  {:rows (into {}
                               (for [sc scenarios]
                                 [sc {:samples [(cond
                                                  (and (= tool :light) (= sc "datalog-queries") (<= n 6))
                                                  140.0
                                                  :else 100.0)]
                                      :checksum (str "ck-" sc)
                                      :unit :ms}]))
                   :load [0.5 0.4 0.3]}))
              #(rt/-main ["run" "athens" "--work" (str tmp) "--light" "/mock/light"
                          "--out" prefix "--runs" "3" "--gate"
                          "--scenarios" "markdown-parse,datalog-queries"]))]
        (is (= 0 result))
        ;; 6 initial calls (3 runs * 2 tools) + 6 focused recheck calls on ONLY datalog-queries
        (is (= 12 (count @calls)))
        (is (every? #(= ["datalog-queries"] (second %)) (drop 6 @calls)))
        (let [rep (edn/read-string (slurp (str prefix ".edn")))
              statuses (mapv :status (get-in rep [:groups 0 :rows]))]
          (is (= :pass (:status rep)))
          (is (= [:pass :noise] statuses)))))

    (testing "--gate confirmed regression vs shadow -> :fail, exit 1"
      (let [prefix (str (fs/path tmp "gate-fail-shadow"))
            {:keys [result]}
            (with-mock-runtime tmp
              (fn [_ tool scenarios _]
                {:rows (into {}
                             (for [sc scenarios]
                               [sc {:samples [(if (= tool :light) 130.0 100.0)]
                                    :checksum (str "ck-" sc)
                                    :unit :ms}]))
                 :load [0.5 0.4 0.3]})
              #(rt/-main ["run" "athens" "--work" (str tmp) "--light" "/mock/light"
                          "--out" prefix "--runs" "3" "--gate"
                          "--scenarios" "markdown-parse"]))]
        (is (= 1 result))
        (let [rep (edn/read-string (slurp (str prefix ".edn")))
              row (get-in rep [:groups 0 :rows 0])]
          (is (= :fail (:status rep)))
          (is (= :fail (:status row)))
          (is (= [:shadow] (:confirmed row))))))

    (testing "--gate confirmed regression vs --baseline FILE.edn -> :fail, exit 1"
      (let [base-prefix (str (fs/path tmp "base-pass"))
            _ (with-mock-runtime tmp
                (fn [_ _ scenarios _]
                  {:rows (into {} (for [sc scenarios]
                                    [sc {:samples [100.0] :checksum "ck-base" :unit :ms}]))
                   :load [0.4 0.4 0.4]})
                #(rt/-main ["run" "athens" "--work" (str tmp) "--light" "/mock/light"
                            "--out" base-prefix "--runs" "2" "--light-only"
                            "--scenarios" "markdown-parse"]))
            cand-prefix (str (fs/path tmp "cand-fail-base"))
            {:keys [result]}
            (with-mock-runtime tmp
              (fn [_ _ scenarios _]
                {:rows (into {} (for [sc scenarios]
                                  [sc {:samples [120.0] :checksum "ck-base" :unit :ms}]))
                 :load [0.4 0.4 0.4]})
              #(rt/-main ["run" "athens" "--work" (str tmp) "--light" "/mock/light"
                          "--out" cand-prefix "--runs" "2" "--light-only"
                          "--baseline" (str base-prefix ".edn") "--gate"
                          "--scenarios" "markdown-parse"]))]
        (is (= 1 result))
        (let [rep (edn/read-string (slurp (str cand-prefix ".edn")))
              row (get-in rep [:groups 0 :rows 0])]
          (is (= :fail (:status rep)))
          (is (= [:baseline] (:confirmed row))))))

    (testing "--shadow-only mode runs cleanly and writes report (exit 0)"
      (let [prefix (str (fs/path tmp "shadow-only"))
            {:keys [result]}
            (with-mock-runtime tmp
              (fn [_ tool scenarios _]
                (is (= :shadow tool))
                {:rows (into {} (for [sc scenarios]
                                  [sc {:samples [15.0 16.0 17.0] :checksum "ck-s" :unit :ms}]))
                 :load [0.3 0.3 0.3]})
              #(rt/-main ["run" "logseq" "--work" (str tmp) "--out" prefix
                          "--runs" "2" "--shadow-only" "--scenarios" "calc-grammar"]))]
        (is (= 0 result))
        (let [rep (edn/read-string (slurp (str prefix ".edn")))
              md (slurp (str prefix ".md"))]
          (is (= :pass (:status rep)))
          (is (approx= 16.0 (get-in rep [:groups 0 :rows 0 :initial :medians :shadow]) 1e-9))
          (is (str/includes? md "calc-grammar")))))

    (testing "invalid CLI args via -main exit 2"
      (is (= 2 (:result (quiet #(rt/-main ["invalid-subcmd"]))))))))

;; ---------------------------------------------------------------------------
;; 9. Lockfile exclusivity via policy/with-lock!

(deftest lockfile-exclusivity
  (fs/with-temp-dir [tmp]
    (let [lock-path (fs/path tmp "test.lock")]
      (policy/with-lock! lock-path
        (fn []
          ;; Re-acquiring the same lock in a nested call throws immediately
          ;; (OverlappingFileLockException on same JVM or ex-info across processes)
          (is (thrown? Exception (policy/with-lock! lock-path (fn [] :unreachable)))))))))

(when (= (fs/absolutize *file*)
         (some-> (System/getProperty "babashka.file") fs/absolutize))
  (let [{:keys [fail error]} (run-tests 'benchmarks.oss-apps.runtime-test)]
    (System/exit (if (zero? (+ fail error)) 0 1))))
