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

(defn elapsed-ms [f]
  (let [t0 (System/nanoTime)
        v (f)
        t1 (System/nanoTime)]
    [(/ (- t1 t0) 1000000.0) v]))

(println "Building Rust light-cljs CLI...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(let [tmp-dir (str (fs/create-temp-dir {:prefix "stage6p-"}))
      proj-pass (str (fs/path tmp-dir "pass"))
      proj-fail (str (fs/path tmp-dir "fail"))
      cache-b (str (fs/path tmp-dir "cache-b"))
      cache-r (str (fs/path tmp-dir "cache-r"))]
  (try
    (fs/create-dirs (str (fs/path proj-pass "src" "demo")))
    (fs/create-dirs (str (fs/path proj-fail "src" "demo")))
    (spit (str (fs/path proj-pass "src" "demo" "util.cljs"))
          "(ns demo.util)\n(defn add [a b] (+ a b))\n(defn mul [a b] (* a b))\n")
    (spit (str (fs/path proj-pass "src" "demo" "alpha_test.cljs"))
          "(ns demo.alpha-test (:require [cljs.test :refer [deftest is testing]] [demo.util :as u]))\n(deftest add-works (testing \"sum\" (is (= 7 (u/add 3 4))) (is (= 0 (u/add -2 2)))))\n")
    (spit (str (fs/path proj-pass "src" "demo" "beta_test.cljs"))
          "(ns demo.beta-test (:require [cljs.test :refer [deftest is]] [demo.util :as u]))\n(deftest mul-works (is (= 12 (u/mul 3 4))))\n")
    (spit (str (fs/path proj-pass "src" "demo" "extra_spec.cljs"))
          "(ns demo.extra-spec (:require [cljs.test :refer [deftest is]]))\n(deftest spec-ok (is (= [1 2 3] (mapv inc [0 1 2]))))\n")
    (spit (str (fs/path proj-pass "light-cljs.edn"))
          "{:source-paths [\"src\"]}\n")
    (spit (str (fs/path proj-fail "src" "demo" "bad_test.cljs"))
          "(ns demo.bad-test (:require [cljs.test :refer [deftest is]]))\n(deftest bad-eq (is (= 5 (+ 2 2))))\n")

    (let [pass-src (str (fs/path proj-pass "src"))
          fail-src (str (fs/path proj-fail "src"))
          cases [["pass-suite" proj-pass ["test" "--source-paths" pass-src "--no-cache"]]
                 ["fail-suite" proj-fail ["test" "--source-paths" fail-src "--no-cache"]]
                 ["explicit-ns" proj-pass ["test" "--source-paths" pass-src "--no-cache" "demo.alpha-test"]]
                 ["ns-regexp" proj-pass ["test" "--source-paths" pass-src "--no-cache" "--ns-regexp" "spec$"]]
                 ["no-match-err" proj-pass ["test" "--source-paths" pass-src "--no-cache" "--ns-regexp" "zzz$"]]
                 ["config-edn" proj-pass ["test" "--no-cache"]]]
          total-bytes (atom 0)
          diffs (atom 0)]
      (doseq [[label cwd argv] cases]
        (let [b-res (apply p/shell {:out :string :err :string :continue true :dir cwd} (into [blood-bin] argv))
              r-res (apply p/shell {:out :string :err :string :continue true :dir cwd} (into [rust-cli] argv))]
          (swap! total-bytes + (count (.getBytes (:out b-res) "UTF-8")))
          (when (or (not= (:exit b-res) (:exit r-res))
                    (not= (:out b-res) (:out r-res))
                    (not= (:err b-res) (:err r-res)))
            (swap! diffs inc)
            (println (format "FAIL cli-test %s:\n  blood exit=%d out=%s err=%s\n  rust  exit=%d out=%s err=%s"
                             label
                             (:exit b-res) (pr-str (:out b-res)) (pr-str (:err b-res))
                             (:exit r-res) (pr-str (:out r-res)) (pr-str (:err r-res)))))))
      ;; Cold + warm cached runs
      (let [[b-cold-ms bc] (elapsed-ms #(p/shell {:out :string :err :string :continue true :dir proj-pass}
                                                 blood-bin "test" "--source-paths" pass-src "--cache-dir" cache-b))
            [b-warm-ms bw] (elapsed-ms #(p/shell {:out :string :err :string :continue true :dir proj-pass}
                                                 blood-bin "test" "--source-paths" pass-src "--cache-dir" cache-b))
            [r-cold-ms rc] (elapsed-ms #(p/shell {:out :string :err :string :continue true :dir proj-pass}
                                                 rust-cli "test" "--source-paths" pass-src "--cache-dir" cache-r))
            [r-warm-ms rw] (elapsed-ms #(p/shell {:out :string :err :string :continue true :dir proj-pass}
                                                 rust-cli "test" "--source-paths" pass-src "--cache-dir" cache-r))]
        (swap! total-bytes + (count (.getBytes (:out bw) "UTF-8")))
        (doseq [[tag b r] [["cached-cold" bc rc] ["cached-warm" bw rw]]]
          (when (or (not= (:exit b) (:exit r))
                    (not= (:out b) (:out r))
                    (not= (:err b) (:err r)))
            (swap! diffs inc)
            (println (format "FAIL cli-test %s:\n  blood exit=%d out=%s err=%s\n  rust  exit=%d out=%s err=%s"
                             tag
                             (:exit b) (pr-str (:out b)) (pr-str (:err b))
                             (:exit r) (pr-str (:out r)) (pr-str (:err r))))))
        (if (zero? @diffs)
          (do
            (println (format "PASS %-12s %4d cases, %6d bytes, 0 diffs" "cli-test" (+ 2 (count cases)) @total-bytes))
            (println "\n--- Stage 6P Benchmark (CLI end-to-end incl. spawn) ---")
            (println (format "  test-cold          blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx"
                             b-cold-ms r-cold-ms (if (pos? b-cold-ms) (/ r-cold-ms b-cold-ms) 0.0)))
            (println (format "  test-warm          blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx"
                             b-warm-ms r-warm-ms (if (pos? b-warm-ms) (/ r-warm-ms b-warm-ms) 0.0))))
          (System/exit 1))))
    (finally
      (fs/delete-tree tmp-dir))))

(println "\nALL STAGE 6P ORACLE CHECKS PASSED (0 diffs)!")
