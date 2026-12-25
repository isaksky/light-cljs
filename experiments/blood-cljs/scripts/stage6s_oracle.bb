#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-cli (str (fs/path repo-root "target" "release" "light-cljs")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(defn first-diff-idx [a b]
  (let [n (min (count a) (count b))]
    (or (first (filter #(not= (.charAt a %) (.charAt b %)) (range n))) n)))

(defn fail-diff [label a b]
  (let [di (first-diff-idx a b)]
    (println (format "FAIL %s at byte %d (len b=%d r=%d):\n  b=%s\n  r=%s"
                     label di (count a) (count b)
                     (pr-str (subs a (max 0 (- di 40)) (min (count a) (+ di 80))))
                     (pr-str (subs b (max 0 (- di 40)) (min (count b) (+ di 80))))))
    (System/exit 1)))

(defn extract-reg-bindings [js ns-name]
  (let [needle (str "registerReaderNamespace(\"" ns-name "\"")
        idx (.indexOf js needle)]
    (when (neg? idx)
      (println "MISSING registerReaderNamespace for" ns-name)
      (System/exit 1))
    (let [bidx (.indexOf js "bindings: [" idx)
          bend (.indexOf js "]" bidx)]
      (when (or (neg? bidx) (neg? bend))
        (println "MALFORMED bindings for" ns-name)
        (System/exit 1))
      (subs js bidx (inc bend)))))

(println "Building Rust light-cljs and Blood binary...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(run-checked ["blood" "build" "light_cljs.cli.main" "-o" "target/blood_cljs"] {:dir blood-dir})

;; 1. reader_contexts.macros parity + byte-for-byte :advanced release
(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6s-macros-"}))
      b-dir (str (fs/path tmp "blood"))
      r-dir (str (fs/path tmp "rust"))]
  (try
    (doseq [d [b-dir r-dir]]
      (fs/create-dirs (fs/path d "src" "demo"))
      (spit (str (fs/path d "src" "demo" "macros.cljs"))
            "(ns demo.macros)\n(defmacro wrap-add [a b] `(+ ~a ~b))\n(defmacro tag [] \"m1\")\n")
      (spit (str (fs/path d "src" "demo" "app.cljs"))
            "(ns demo.app\n  (:require [cljs.test :refer [deftest is]]\n            [clojure.template :refer [do-template]]\n            [demo.macros :refer [wrap-add tag]]))\n(defn run [] (str (tag) \":\" (wrap-add 20 22)))\n(js/console.log (run))\n")
      (spit (str (fs/path d "light-cljs.edn"))
            "{:source-paths [\"src\"] :builds {:app {:target :esm :modules {:main {:entries [demo.app]}} :output-dir \"out\"}}}\n"))
    ;; dev build registerReaderNamespace bindings
    (run-checked [blood-bin "compile" "app"] {:dir b-dir})
    (run-checked [rust-cli "compile" "app"] {:dir r-dir})
    (let [total (atom 0)]
      (doseq [[file ns-name] [["clojure.template.js" "clojure.template"]
                              ["cljs.test.js" "cljs.test"]
                              ["demo.macros.js" "demo.macros"]]]
        (let [bb (extract-reg-bindings (slurp (str (fs/path b-dir "out" file))) ns-name)
              rr (extract-reg-bindings (slurp (str (fs/path r-dir "out" file))) ns-name)]
          (when (not= bb rr)
            (fail-diff (str "registerReaderNamespace " ns-name) bb rr))
          (swap! total + (count (.getBytes bb "UTF-8")))))
      (println (format "PASS %-22s 3 ns bindings, %d bytes, 0 diffs" "reader-macros-parity" @total)))

    ;; :advanced release byte-for-byte vs Rust
    (run-checked [blood-bin "release" "app" "--out-dir" "out-rel"] {:dir b-dir})
    (run-checked [rust-cli "release" "app" "--out-dir" "out-rel"] {:dir r-dir})
    (let [b-js (slurp (str (fs/path b-dir "out-rel" "demo.app.js")))
          r-js (slurp (str (fs/path r-dir "out-rel" "demo.app.js")))]
      (when (not= b-js r-js)
        (fail-diff "advanced-release-macros" b-js r-js))
      (let [bn (run-checked ["node" "out-rel/demo.app.js"] {:dir b-dir})
            rn (run-checked ["node" "out-rel/demo.app.js"] {:dir r-dir})]
        (when (not= (:out bn) (:out rn))
          (fail-diff "advanced-release-stdout" (:out bn) (:out rn)))
        (println (format "PASS %-22s %d B byte-for-byte, stdout=%s, 0 diffs"
                         "advanced-macros-exact" (count (.getBytes b-js "UTF-8")) (pr-str (str/trim (:out bn)))))))
    (finally
      (fs/delete-tree tmp))))

;; 2. BuildConfiguration (:config / --config) & :load-tests / --load-tests
(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6s-cfg-"}))
      b-dir (str (fs/path tmp "blood"))
      r-dir (str (fs/path tmp "rust"))]
  (try
    (doseq [d [b-dir r-dir]]
      (fs/create-dirs (fs/path d "src" "demo"))
      (spit (str (fs/path d "src" "demo" "macros.cljs"))
            "(ns demo.macros (:require [light.build :as b]))\n(defmacro cfg-summary [] (str (b/config :app/tag) \":\" (b/config :app/n) \":\" (if (false? (b/config :light-cljs/load-tests)) \"off\" \"on\")))\n")
      (spit (str (fs/path d "src" "demo" "app.cljs"))
            "(ns demo.app\n  (:require [cljs.test :refer [deftest is]]\n            [demo.macros :refer [cfg-summary]]))\n(deftest smoke-t (is (= 1 1)))\n(defn main [] (js/console.log (str (cfg-summary) \":\" (if (exists? smoke-t) \"kept\" \"stripped\"))))\n(main)\n")
      (spit (str (fs/path d "light-cljs.edn"))
            "{:source-paths [\"src\"] :builds {:app {:target :esm :config {:app/tag \"v1\"} :modules {:main {:entries [demo.app]}} :output-dir \"out\"}}}\n"))
    ;; release app (default strips deftest)
    (run-checked [blood-bin "release" "app" "--config" "app/n=7" "--out-dir" "out-def"] {:dir b-dir})
    (run-checked [rust-cli "release" "app" "--config" "app/n=7" "--out-dir" "out-def"] {:dir r-dir})
    (let [bj (slurp (str (fs/path b-dir "out-def" "demo.app.js")))
          rj (slurp (str (fs/path r-dir "out-def" "demo.app.js")))
          bo (:out (run-checked ["node" "out-def/demo.app.js"] {:dir b-dir}))
          ro (:out (run-checked ["node" "out-def/demo.app.js"] {:dir r-dir}))]
      (when (not= bj rj) (fail-diff "release-cfg-default" bj rj))
      (when (or (not= bo ro) (not= bo "v1:7:off:stripped\n")) (fail-diff "release-cfg-default-out" bo ro)))
    ;; release app --load-tests (keeps deftest; run in same dir so :file hash matches byte-for-byte)
    (run-checked [blood-bin "release" "app" "--config" "app/n=7" "--load-tests" "--out-dir" "out-lt-b"] {:dir b-dir})
    (run-checked [rust-cli "release" "app" "--config" "app/n=7" "--load-tests" "--out-dir" "out-lt-r"] {:dir b-dir})
    (let [bj (slurp (str (fs/path b-dir "out-lt-b" "demo.app.js")))
          rj (slurp (str (fs/path b-dir "out-lt-r" "demo.app.js")))
          bo (:out (run-checked ["node" "out-lt-b/demo.app.js"] {:dir b-dir}))
          ro (:out (run-checked ["node" "out-lt-r/demo.app.js"] {:dir b-dir}))]
      (when (not= bj rj) (fail-diff "release-cfg-load-tests" bj rj))
      (when (or (not= bo ro) (not= bo "v1:7:on:kept\n")) (fail-diff "release-cfg-load-tests-out" bo ro)))
    ;; flag-defined compile --entry --config
    (let [bc (:out (run-checked [blood-bin "compile" "--source-paths" "src" "--entry" "demo.app" "--config" "app/tag=\"cli\"" "--config" "app/n=9"] {:dir b-dir}))
          rc (:out (run-checked [rust-cli "compile" "--source-paths" "src" "--entry" "demo.app" "--config" "app/tag=\"cli\"" "--config" "app/n=9"] {:dir r-dir}))
          _ (spit (str (fs/path b-dir "flag-b.js")) bc)
          _ (spit (str (fs/path r-dir "flag-r.js")) rc)
          bn (:out (run-checked ["node" "flag-b.js"] {:dir b-dir}))
          rn (:out (run-checked ["node" "flag-r.js"] {:dir r-dir}))]
      (when (or (not= bn rn) (not= bn "cli:9:on:kept\n")) (fail-diff "flag-compile-config-out" bn rn)))
    ;; test --source-paths --config
    (fs/create-dirs (fs/path b-dir "t" "demo"))
    (fs/create-dirs (fs/path r-dir "t" "demo"))
    (doseq [d [b-dir r-dir]]
      (spit (str (fs/path d "t" "demo" "cfg_test.cljs"))
            "(ns demo.cfg-test (:require [cljs.test :refer [deftest is]] [demo.macros :refer [cfg-summary]]))\n(deftest t-cfg (is (= \"t:3:on\" (cfg-summary))))\n"))
    (let [bt (:out (run-checked [blood-bin "test" "--source-paths" "src" "--source-paths" "t" "--config" "app/tag=\"t\"" "--config" "app/n=3" "--no-cache"] {:dir b-dir}))
          rt (:out (run-checked [rust-cli "test" "--source-paths" "src" "--source-paths" "t" "--config" "app/tag=\"t\"" "--config" "app/n=3" "--no-cache"] {:dir r-dir}))]
      (when (not= bt rt) (fail-diff "test-cli-config" bt rt)))
    (println "PASS build-config-load-tests default/load-tests/compile-flag/test-flag, 0 diffs")
    (finally
      (fs/delete-tree tmp))))

;; 3. Macro cache warm/edit/invalidate + Benchmarks
(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6s-cache-"}))
      b-dir (str (fs/path tmp "blood"))
      r-dir (str (fs/path tmp "rust"))]
  (try
    (doseq [d [b-dir r-dir]]
      (fs/create-dirs (fs/path d "src" "demo"))
      (fs/create-dirs (fs/path d "test" "demo"))
      (spit (str (fs/path d "src" "demo" "macros.cljs"))
            "(ns demo.macros (:require [light.build :as b]))\n(defmacro v [] (let [x (b/config :app/v)] (if x x 1)))\n(defmacro add1 [n] `(+ ~n (v)))\n")
      (spit (str (fs/path d "test" "demo" "math_test.cljs"))
            "(ns demo.math-test (:require [cljs.test :refer [deftest is]] [demo.macros :refer [add1]]))\n(deftest add-test (is (= 42 (add1 41))))\n")
      (spit (str (fs/path d "light-cljs.edn"))
            "{:source-paths [\"src\" \"test\"] :cache-root \".cache\" :builds {:unit {:target :node-test :output-dir \"out-unit\" :ns-regexp \"-test$\" :autorun true} :app {:target :esm :modules {:main {:entries [demo.math-test]}} :output-dir \"out-rel\"}}}\n"))
    (let [norm (fn [s root]
                 (-> s
                     (str/replace #"\bl\d+\b" "lN")
                     (str/replace #"\bk\d+\b" "kN")
                     (str/replace (str "/private" root) "<ROOT>")
                     (str/replace root "<ROOT>")))]
      ;; Cold
      (let [bc (run-checked [blood-bin "compile" "unit"] {:dir b-dir})
            rc (run-checked [rust-cli "compile" "unit"] {:dir r-dir})
            b-cold (norm (slurp (str (fs/path b-dir "out-unit" "demo.math-test.js"))) b-dir)
            r-cold (norm (slurp (str (fs/path r-dir "out-unit" "demo.math-test.js"))) r-dir)]
        (when (or (not= b-cold r-cold) (not= (:out bc) (:out rc)))
          (fail-diff "macro-cache-cold" b-cold r-cold))
        ;; Warm
        (let [bw (run-checked [blood-bin "compile" "unit"] {:dir b-dir})
              rw (run-checked [rust-cli "compile" "unit"] {:dir r-dir})
              b-warm (norm (slurp (str (fs/path b-dir "out-unit" "demo.math-test.js"))) b-dir)]
          (when (or (not= b-warm b-cold) (not= (:out bw) (:out rw)))
            (fail-diff "macro-cache-warm" b-warm b-cold))))
      ;; Edit leaf only (cached demo.macros & cljs.test lazily expand)
      (doseq [d [b-dir r-dir]]
        (spit (str (fs/path d "test" "demo" "math_test.cljs"))
              "(ns demo.math-test (:require [cljs.test :refer [deftest is]] [demo.macros :refer [add1]]))\n(deftest add-test (is (= 100 (add1 99))))\n"))
      (let [be (run-checked [blood-bin "compile" "unit"] {:dir b-dir})
            re (run-checked [rust-cli "compile" "unit"] {:dir r-dir})]
        (when (not= (:out be) (:out re)) (fail-diff "macro-cache-edit-leaf" (:out be) (:out re))))
      ;; Edit macro namespace (invalidates downstream)
      (doseq [d [b-dir r-dir]]
        (spit (str (fs/path d "src" "demo" "macros.cljs"))
              "(ns demo.macros (:require [light.build :as b]))\n(defmacro v [] (let [x (b/config :app/v)] (if x x 2)))\n(defmacro add1 [n] `(+ ~n (v)))\n")
        (spit (str (fs/path d "test" "demo" "math_test.cljs"))
              "(ns demo.math-test (:require [cljs.test :refer [deftest is]] [demo.macros :refer [add1]]))\n(deftest add-test (is (= 101 (add1 99))))\n"))
      (let [bm (run-checked [blood-bin "compile" "unit"] {:dir b-dir})
            rm (run-checked [rust-cli "compile" "unit"] {:dir r-dir})]
        (when (not= (:out bm) (:out rm)) (fail-diff "macro-cache-edit-macro" (:out bm) (:out rm))))
      ;; Change --config app/v=5 (invalidates cache)
      (doseq [d [b-dir r-dir]]
        (spit (str (fs/path d "test" "demo" "math_test.cljs"))
              "(ns demo.math-test (:require [cljs.test :refer [deftest is]] [demo.macros :refer [add1]]))\n(deftest add-test (is (= 104 (add1 99))))\n"))
      (let [bv (run-checked [blood-bin "compile" "unit" "--config" "app/v=5"] {:dir b-dir})
            rv (run-checked [rust-cli "compile" "unit" "--config" "app/v=5"] {:dir r-dir})]
        (when (not= (:out bv) (:out rv)) (fail-diff "macro-cache-config-bump" (:out bv) (:out rv))))
      (println "PASS macro-cache-warm-edit  cold/warm/edit-leaf/edit-macro/config-bump, 0 diffs")

      ;; Benchmarks (5x warm after 1 cold warmup)
      (println "\n--- Stage 6S Benchmarks (Blood vs Rust) ---")
      (let [bench (fn [label cmd-args out-rel use-norm]
                    (let [run-one (fn [bin dir]
                                    (run-checked (into [bin] cmd-args) {:dir dir})
                                    (let [txt (slurp (str (fs/path dir out-rel)))]
                                      (count (.getBytes (if use-norm (norm txt dir) txt) "UTF-8"))))]
                      (run-one blood-bin b-dir)
                      (run-one rust-cli r-dir)
                      (let [t0 (System/nanoTime)
                            b-sum (reduce + (for [_ (range 5)] (run-one blood-bin b-dir)))
                            b-ms (/ (- (System/nanoTime) t0) 1e6)
                            t1 (System/nanoTime)
                            r-sum (reduce + (for [_ (range 5)] (run-one rust-cli r-dir)))
                            r-ms (/ (- (System/nanoTime) t1) 1e6)]
                        (when (not= b-sum r-sum)
                          (println "BENCH CHECKSUM MISMATCH" label b-sum r-sum)
                          (System/exit 1))
                        (println (format "  %-24s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%d"
                                         label b-ms r-ms (/ r-ms b-ms) b-sum)))))]
        (bench "node-test-warm-5x" ["compile" "unit" "--config" "app/v=5"] "out-unit/light-cljs.test-runner.js" true)
        (bench "config-release-warm-5x" ["release" "app" "--config" "app/v=5"] "out-rel/demo.math-test.js" false)))
    (finally
      (fs/delete-tree tmp))))

(println "\nALL STAGE 6S ORACLE CHECKS PASSED (0 diffs)!")
