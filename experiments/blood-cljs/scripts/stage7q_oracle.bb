#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage7q_oracle")))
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

(println "Building Rust Stage 7Q oracle and light-cljs CLI...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7q_oracle" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

;; Suite 1: js-async differential check vs Rust bbp-vm
(let [b-out (:out (run-checked [blood-bin "stage7q-js"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-oracle "js"] {:dir repo-root}))]
  (if (= b-out r-out)
    (println (format "PASS %-14s %4d lines, %6d bytes, 0 diffs"
                     "js-async" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do
      (println "FAIL js-async")
      (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
        (dotimes [i (max (count bl) (count rl))]
          (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
            (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>"))))))
      (System/exit 1))))

;; Suite 2: live ^:async deftest and (cljs.test/async done ...) parity vs Rust CLI
(let [tmp-dir (str (fs/create-temp-dir {:prefix "stage7q-"}))
      cases [["async-deftest-pass"
              "(ns demo.case-test (:require [cljs.test :refer [deftest is]]))\n(deftest ^:async a-pass (let [a (await (js/Promise.resolve 20)) b (await 22)] (is (= 42 (+ a b)))))\n"]
             ["async-deftest-fail"
              "(ns demo.case-test (:require [cljs.test :refer [deftest is]]))\n(deftest ^:async a-fail (let [a (await (js/Promise.resolve 1))] (is (= 2 a))))\n"]
             ["async-done-pass"
              "(ns demo.case-test (:require [cljs.test :refer [deftest is async]]))\n(deftest cb-ok (async done (.then (js/Promise.resolve 42) (fn [v] (is (= 42 v)) (done)))))\n"]
             ["async-rejected"
              "(ns demo.case-test (:require [cljs.test :refer [deftest is]]))\n(deftest ^:async a-rej (await (js/Promise.reject \"boom\")))\n"]
             ["async-unfinished"
              "(ns demo.case-test (:require [cljs.test :refer [deftest async]]))\n(deftest hangs (async done nil))\n"]]
      total-bytes (atom 0)
      diffs (atom 0)]
  (try
    (doseq [[label src] cases]
      (let [pdir (str (fs/path tmp-dir label))
            sdir (str (fs/path pdir "src"))
            ddir (str (fs/path sdir "demo"))]
        (fs/create-dirs ddir)
        (spit (str (fs/path ddir "case_test.cljs")) src)
        (let [b-res (p/shell {:out :string :err :string :continue true :dir pdir}
                             blood-bin "test" "--source-paths" sdir "--no-cache")
              r-res (p/shell {:out :string :err :string :continue true :dir pdir}
                             rust-cli "test" "--source-paths" sdir "--no-cache")]
          (swap! total-bytes + (count (.getBytes (:out b-res) "UTF-8")))
          (when (or (not= (:exit b-res) (:exit r-res))
                    (not= (:out b-res) (:out r-res))
                    (not= (:err b-res) (:err r-res)))
            (swap! diffs inc)
            (println (format "FAIL cli-async-test %s:\n  blood exit=%d out=%s err=%s\n  rust  exit=%d out=%s err=%s"
                             label
                             (:exit b-res) (pr-str (:out b-res)) (pr-str (:err b-res))
                             (:exit r-res) (pr-str (:out r-res)) (pr-str (:err r-res))))))))
    (if (zero? @diffs)
      (println (format "PASS %-14s %4d cases, %6d bytes, 0 diffs" "cli-async-test" (count cases) @total-bytes))
      (System/exit 1))
    (finally
      (fs/delete-tree tmp-dir))))

(println "\n--- Stage 7Q Benchmark (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7q-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-oracle "bench"] {:dir repo-root})))
      bb (get b-bench "vm-promise-chain")
      rr (get r-bench "vm-promise-chain")]
  (when (or (nil? bb) (nil? rr) (not= (:checksum bb) (:checksum rr)))
    (binding [*out* *err*]
      (println (format "CHECKSUM MISMATCH: blood=%s rust=%s" (pr-str bb) (pr-str rr))))
    (System/exit 1))
  (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                   "vm-promise-chain" (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) (:checksum bb))))

(println "\nALL STAGE 7Q ORACLE CHECKS PASSED (0 diffs)!")
