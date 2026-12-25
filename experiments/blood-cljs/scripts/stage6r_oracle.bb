#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])
(import '[java.net Socket ServerSocket])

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

(defn free-port []
  (with-open [ss (ServerSocket. 0)]
    (.getLocalPort ss)))

(defn http-get [port path]
  (with-open [sock (Socket. "127.0.0.1" (int port))]
    (.setSoTimeout sock 5000)
    (let [os (.getOutputStream sock)]
      (.write os (.getBytes (str "GET " path " HTTP/1.1\r\nHost: 127.0.0.1:" port "\r\nConnection: close\r\n\r\n") "UTF-8"))
      (.flush os)
      (let [raw (.readAllBytes (.getInputStream sock))
            s (String. raw "UTF-8")
            idx (.indexOf s "\r\n\r\n")]
        {:status (first (str/split (subs s 0 (max 0 idx)) #"\r\n"))
         :body (if (>= idx 0) (subs s (+ idx 4)) "")}))))

(defn wait-ready [port]
  (loop [i 0]
    (let [ok (try (str/starts-with? (:status (http-get port "/")) "HTTP/1.1 200") (catch Exception _ false))]
      (cond
        ok true
        (> i 100) (throw (ex-info (str "Server on port " port " failed to start") {}))
        :else (do (Thread/sleep 50) (recur (inc i)))))))

(println "Building Rust light-cljs and Blood binary...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(run-checked ["blood" "build" "light_cljs.cli.main" "-o" "target/blood_cljs"] {:dir blood-dir})

;; 1. watch ID --print-config (byte-for-byte vs Rust)
(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6r-pc-"}))]
  (try
    (let [cases [{:name "default-http"
                  :edn "{:source-paths [\"src\"] :builds {:app {:target :esm :modules {:main {:entries [demo.app]}} :output-dir \"out\"}}}"
                  :args ["watch" "app" "--print-config"]
                  :expect-exit 0}
                 {:name "custom-watch-settings"
                  :edn "{:source-paths [\"src\"] :http {:port 9700 :host \"127.0.0.1\" :strict true} :nrepl {:port 9800} :fs-watch {:loop-wait 250} :builds {:app {:target :esm :modules {:main {:entries [demo.app]}} :output-dir \"out\" :devtools {:reload-strategy :full}}}}"
                  :args ["watch" "app" "--print-config"]
                  :expect-exit 0}
                 {:name "watch-flag-overrides"
                  :edn "{:source-paths [\"src\"] :builds {:app {:target :esm :modules {:main {:entries [demo.app]}} :output-dir \"out\"}}}"
                  :args ["watch" "app" "--print-config" "--serve" "9710" "--nrepl" "9810" "--poll-ms" "150" "--reload-dependents"]
                  :expect-exit 0}
                 {:name "watch-no-nrepl"
                  :edn "{:source-paths [\"src\"] :nrepl {:port 9800} :builds {:app {:target :esm :modules {:main {:entries [demo.app]}} :output-dir \"out\"}}}"
                  :args ["watch" "app" "--print-config" "--no-nrepl"]
                  :expect-exit 0}
                 {:name "watch-refuses-jobs"
                  :edn "{:source-paths [\"src\"] :builds {:app {:target :esm :modules {:main {:entries [demo.app]}} :output-dir \"out\"}}}"
                  :args ["watch" "app" "--jobs" "2"]
                  :expect-exit 1}]
          total-bytes (atom 0)]
      (doseq [{:keys [name edn args expect-exit]} cases]
        (let [d (str (fs/path tmp name))]
          (fs/create-dirs (fs/path d "src"))
          (spit (str (fs/path d "light-cljs.edn")) edn)
          (let [br (apply p/shell {:dir d :out :string :err :string :continue true} blood-bin args)
                rr (apply p/shell {:dir d :out :string :err :string :continue true} rust-cli args)
                b-ok (= (zero? (:exit br)) (zero? expect-exit))
                r-ok (= (zero? (:exit rr)) (zero? expect-exit))]
            (when (or (not b-ok) (not r-ok)
                      (and (zero? expect-exit) (not= (:out br) (:out rr)))
                      (and (not (zero? expect-exit)) (not= (:err br) (:err rr))))
              (println (format "FAIL watch-print-config (%s):\n  b-exit=%d out=%s err=%s\n  r-exit=%d out=%s err=%s"
                               name (:exit br) (pr-str (:out br)) (pr-str (:err br))
                               (:exit rr) (pr-str (:out rr)) (pr-str (:err rr))))
              (System/exit 1))
            (swap! total-bytes + (count (.getBytes (if (zero? expect-exit) (:out br) (:err br)) "UTF-8"))))))
      (println (format "PASS %-20s %d cases, %d bytes, 0 diffs" "watch-print-config" (count cases) @total-bytes)))
    (finally
      (fs/delete-tree tmp))))

;; 2. :node-test (compile/release + autorun pass/fail) & :browser-test
(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6r-test-"}))
      b-dir (str (fs/path tmp "blood"))
      r-dir (str (fs/path tmp "rust"))]
  (try
    (doseq [d [b-dir r-dir]]
      (fs/create-dirs (fs/path d "src"))
      (fs/create-dirs (fs/path d "test" "demo"))
      (spit (str (fs/path d "test" "demo" "math_test.cljs"))
            "(ns demo.math-test (:require [cljs.test :refer [deftest is]]))\n(deftest add-test (is (= 42 (+ 20 22))))\n")
      (spit (str (fs/path d "test" "demo" "bad_check.cljs"))
            "(ns demo.bad-check (:require [cljs.test :refer [deftest is]]))\n(deftest bad-test (is (= 1 2)))\n")
      (spit (str (fs/path d "light-cljs.edn"))
            (str "{:source-paths [\"src\" \"test\"]\n"
                 " :builds {:unit {:target :node-test :output-dir \"out-unit\" :ns-regexp \"-test$\" :autorun true}\n"
                 "          :unit-fail {:target :node-test :output-dir \"out-fail\" :ns-regexp \"-check$\" :autorun true}\n"
                 "          :btest {:target :browser-test :output-dir \"out-browser\" :ns-regexp \"-test$\"}}}\n")))
    (let [norm (fn [s root]
                 (-> s
                     (str/replace #"\bl\d+\b" "lN")
                     (str/replace #"\bk\d+\b" "kN")
                     (str/replace (str "/private" root) "<ROOT>")
                     (str/replace root "<ROOT>")))]
      ;; compile unit (dev + autorun)
      (let [bc (run-checked [blood-bin "compile" "unit"] {:dir b-dir})
            rc (run-checked [rust-cli "compile" "unit"] {:dir r-dir})
            b-idx (slurp (str (fs/path b-dir "out-unit" "index.js")))
            r-idx (slurp (str (fs/path r-dir "out-unit" "index.js")))
            b-run (norm (slurp (str (fs/path b-dir "out-unit" "light-cljs.test-runner.js"))) b-dir)
            r-run (norm (slurp (str (fs/path r-dir "out-unit" "light-cljs.test-runner.js"))) r-dir)]
        (when (or (not= b-idx r-idx) (not= b-run r-run)
                  (not (str/includes? (:out bc) "Ran 1 tests"))
                  (not= (:out bc) (:out rc)))
          (let [first-diff (fn [a b]
                             (let [n (min (count a) (count b))]
                               (or (first (filter #(not= (.charAt a %) (.charAt b %)) (range n))) n)))]
            (when (not= b-idx r-idx)
              (let [di (first-diff b-idx r-idx)]
                (println "DIFF index.js at" di "b=" (pr-str (subs b-idx (max 0 (- di 20)) (min (count b-idx) (+ di 40))))
                         "r=" (pr-str (subs r-idx (max 0 (- di 20)) (min (count r-idx) (+ di 40)))))))
            (when (not= b-run r-run)
              (let [di (first-diff b-run r-run)]
                (println "DIFF runner.js at" di "b=" (pr-str (subs b-run (max 0 (- di 20)) (min (count b-run) (+ di 40))))
                         "r=" (pr-str (subs r-run (max 0 (- di 20)) (min (count r-run) (+ di 40))))))))
          (println "FAIL node-test dev byte mismatch")
          (System/exit 1))
        (println (format "PASS %-20s dev autorun=0, runner=%d B (norm), 0 diffs" "node-test-compile" (count (.getBytes b-run "UTF-8")))))

      ;; release unit (advanced + autorun)
      (let [br (run-checked [blood-bin "release" "unit"] {:dir b-dir})
            rr (run-checked [rust-cli "release" "unit"] {:dir r-dir})
            b-len (count (.getBytes (slurp (str (fs/path b-dir "out-unit" "light-cljs.test-runner.js"))) "UTF-8"))
            r-len (count (.getBytes (slurp (str (fs/path r-dir "out-unit" "light-cljs.test-runner.js"))) "UTF-8"))]
        (when (or (zero? b-len)
                  (not (str/includes? (:out br) "Ran 1 tests"))
                  (not= (:out br) (:out rr))
                  (> (Math/abs (- b-len r-len)) (max 200 (int (* 0.01 r-len)))))
          (println (format "FAIL node-test release:\n  b-len=%d r-len=%d\n  b-out=%s\n  r-out=%s"
                           b-len r-len (pr-str (:out br)) (pr-str (:out rr))))
          (System/exit 1))
        (println (format "PASS %-20s release autorun=0, js=%d B (rust=%d B), stdout 0 diffs" "node-test-release" b-len r-len)))

      ;; failing test build exits non-zero in both
      (let [bf (p/shell {:dir b-dir :out :string :err :string :continue true} blood-bin "compile" "unit-fail")
            rf (p/shell {:dir r-dir :out :string :err :string :continue true} rust-cli "compile" "unit-fail")]
        (when (or (zero? (:exit bf)) (zero? (:exit rf)))
          (println "FAIL node-test-fail expected nonzero:" (:exit bf) (:exit rf))
          (System/exit 1))
        (println "PASS node-test-fail       both exit nonzero on failing test"))

      ;; browser-test build
      (let [_ (run-checked [blood-bin "compile" "btest"] {:dir b-dir})
            _ (run-checked [rust-cli "compile" "btest"] {:dir r-dir})
            b-run (norm (slurp (str (fs/path b-dir "out-browser" "light-cljs.test-runner.js"))) b-dir)
            r-run (norm (slurp (str (fs/path r-dir "out-browser" "light-cljs.test-runner.js"))) r-dir)]
        (when (not= b-run r-run)
          (let [n (min (count b-run) (count r-run))
                di (or (first (filter #(not= (.charAt b-run %) (.charAt r-run %)) (range n))) n)]
            (println "DIFF browser runner.js at" di "b=" (pr-str (subs b-run (max 0 (- di 20)) (min (count b-run) (+ di 40))))
                     "r=" (pr-str (subs r-run (max 0 (- di 20)) (min (count r-run) (+ di 40))))))
          (println "FAIL browser-test byte mismatch")
          (System/exit 1))
        (println (format "PASS %-20s dev runner=%d B (norm), 0 diffs" "browser-test-compile" (count (.getBytes b-run "UTF-8")))))

      ;; Benchmark: node-test compile (5x Blood vs Rust)
      (println "\n--- Stage 6R Benchmarks (Blood vs Rust) ---")
      (let [bench (fn [bin dir]
                    (let [t0 (System/nanoTime)
                          sum (loop [i 0 acc 0]
                                (if (>= i 5) acc
                                    (do (run-checked [bin "compile" "unit"] {:dir dir})
                                        (recur (inc i) (+ acc (count (.getBytes (norm (slurp (str (fs/path dir "out-unit" "light-cljs.test-runner.js"))) dir) "UTF-8")))))))]
                      {:ms (/ (- (System/nanoTime) t0) 1e6) :checksum sum}))
            bb (bench blood-bin b-dir)
            rr (bench rust-cli r-dir)]
        (when (not= (:checksum bb) (:checksum rr))
          (println "BENCH CHECKSUM MISMATCH:" bb rr)
          (System/exit 1))
        (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%d"
                         "node-test-compile" (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) (:checksum bb)))))
    (finally
      (fs/delete-tree tmp))))

;; 3. Config-driven `watch app` + `cljs-repl app` (no --connect)
(let [tmp (str (fs/create-temp-dir {:prefix "light-cljs-stage6r-watch-"}))
      b-dir (str (fs/path tmp "blood"))
      r-dir (str (fs/path tmp "rust"))
      b-http (free-port)
      r-http (free-port)
      b-nrepl (free-port)
      r-nrepl (free-port)
      b-proc (atom nil)
      r-proc (atom nil)]
  (try
    (doseq [[d hp np] [[b-dir b-http b-nrepl] [r-dir r-http r-nrepl]]]
      (fs/create-dirs (fs/path d "src" "demo"))
      (spit (str (fs/path d "src" "demo" "app.cljs"))
            "(ns demo.app)\n(def answer 42)\n(println answer)\n")
      (spit (str (fs/path d "light-cljs.edn"))
            (format "{:source-paths [\"src\"] :cache-root \".cache\" :http {:port %d :strict true} :nrepl {:port %d} :fs-watch {:loop-wait 50} :builds {:app {:target :esm :modules {:main {:entries [demo.app]}} :output-dir \"out\"}}}\n" hp np)))

    ;; cljs-repl errors before watch starts (byte-for-byte vs Rust modulo temp dir)
    (let [norm-dir (fn [s root] (-> s (str/replace (str "/private" root) "<DIR>") (str/replace root "<DIR>")))
          be (p/shell {:dir b-dir :out :string :err :string :continue true} blood-bin "cljs-repl" "app")
          re (p/shell {:dir r-dir :out :string :err :string :continue true} rust-cli "cljs-repl" "app")]
      (when (or (zero? (:exit be)) (zero? (:exit re)) (not= (norm-dir (:err be) b-dir) (norm-dir (:err re) r-dir)))
        (println "FAIL cljs-repl-stopped:\n  b=" (pr-str (:err be)) "\n  r=" (pr-str (:err re)))
        (System/exit 1))
      (println "PASS cljs-repl-stopped    error byte-for-byte matched, 0 diffs"))

    (let [norm-dir (fn [s root] (-> s (str/replace (str "/private" root) "<DIR>") (str/replace root "<DIR>")))
          bm (p/shell {:dir b-dir :out :string :err :string :continue true} blood-bin "cljs-repl")
          rm (p/shell {:dir r-dir :out :string :err :string :continue true} rust-cli "cljs-repl")]
      (when (or (zero? (:exit bm)) (zero? (:exit rm)) (not= (norm-dir (:err bm) b-dir) (norm-dir (:err rm) r-dir)))
        (println "FAIL cljs-repl-missing:\n  b=" (pr-str (:err bm)) "\n  r=" (pr-str (:err rm)))
        (System/exit 1))
      (println "PASS cljs-repl-missing    error byte-for-byte matched, 0 diffs"))

    (reset! b-proc (p/process [blood-bin "watch" "app"] {:dir b-dir :err :string :out :string}))
    (reset! r-proc (p/process [rust-cli "watch" "app"] {:dir r-dir :err :string :out :string}))
    (wait-ready b-http)
    (wait-ready r-http)

    ;; Port files match exact ports (no trailing newline)
    (let [bhp (slurp (str (fs/path b-dir ".cache" "http.port")))
          rhp (slurp (str (fs/path r-dir ".cache" "http.port")))
          bnp (slurp (str (fs/path b-dir ".nrepl-port")))
          rnp (slurp (str (fs/path r-dir ".nrepl-port")))]
      (when-not (and (= bhp (str b-http)) (= rhp (str r-http)) (= bnp (str b-nrepl)) (= rnp (str r-nrepl)))
        (println "FAIL port-files:" (pr-str [bhp rhp bnp rnp]))
        (System/exit 1))
      (println "PASS watch-port-files     .cache/http.port & .nrepl-port exact match"))

    ;; Mounted HTTP routes byte-for-byte vs Rust
    (doseq [[label path] [["index" "/"] ["mounted-app" "/app/demo.app.js"] ["bundle" "/__light_bundle.js"]]]
      (let [br (http-get b-http path)
            rr (http-get r-http path)]
        (when (or (not= (:status br) (:status rr)) (not= (:body br) (:body rr)))
          (println (format "FAIL watch-http %s: b=%s r=%s" label (:status br) (:status rr)))
          (System/exit 1))))
    (println "PASS config-watch-http    index + /app/demo.app.js + bundle, 0 diffs")

    ;; Auto-discovered `cljs-repl app` (no --connect!)
    (let [cr (p/shell {:dir b-dir :in "(+ 40 2)\n(def k 9)\n(* k 3)\n" :out :string :err :string :continue true}
                      blood-bin "cljs-repl" "app")]
      (when (or (not (zero? (:exit cr))) (not= (:out cr) "42\n9\n27\n"))
        (println "FAIL cljs-repl-app:" cr)
        (System/exit 1))
      (println "PASS cljs-repl-app        auto-discovered http.port -> 42 / 9 / 27"))
    (finally
      (when @b-proc (try (p/destroy-tree @b-proc) (catch Exception _)))
      (when @r-proc (try (p/destroy-tree @r-proc) (catch Exception _)))
      (fs/delete-tree tmp))))

(println "\nALL STAGE 6R ORACLE CHECKS PASSED (0 diffs)!")
