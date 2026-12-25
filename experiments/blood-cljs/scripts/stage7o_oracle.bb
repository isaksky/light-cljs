#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage7o_oracle")))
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

(println "Building Rust Stage 7O oracle and light-cljs CLI...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7o_oracle" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

;; Check 1: boot oracle (builtins + full DEV_RUNTIME)
(let [b-out (:out (run-checked [blood-bin "stage7o-boot"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-oracle "boot"] {:dir repo-root}))
      b-lines (str/split-lines b-out)
      r-lines (str/split-lines r-out)]
  (if (= b-out r-out)
    (println (format "PASS %-10s %4d lines, %6d bytes, 0 diffs" "boot" (count b-lines) (count (.getBytes b-out "UTF-8"))))
    (do
      (println (format "FAIL %-10s blood=%d lines (%d B), rust=%d lines (%d B)"
                       "boot"
                       (count b-lines) (count (.getBytes b-out "UTF-8"))
                       (count r-lines) (count (.getBytes r-out "UTF-8"))))
      (dotimes [i (max (count b-lines) (count r-lines))]
        (let [bl (nth b-lines i "<EOF>")
              rl (nth r-lines i "<EOF>")]
          (when (not= bl rl)
            (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) bl rl)))))
      (System/exit 1))))

;; Check 2: live CLI repl differential oracle across 3 sessions
(let [tmp-dir (str (fs/create-temp-dir {:prefix "stage7o-"}))
      math-dir (str (fs/path tmp-dir "src" "demo"))]
  (try
    (fs/create-dirs math-dir)
    (spit (str (fs/path math-dir "math.cljs"))
          "(ns demo.math)\n(defn cube [x] (* x x x))\n")
    (spit (str (fs/path math-dir "util.cljs"))
          "(ns demo.util (:require [demo.math :as m]))\n(defn shout [s] (str s \":\" (m/cube 3)))\n")
    (let [src-root (str (fs/path tmp-dir "src"))
          session1-in (str/join "\n"
                                ["(def a 10)"
                                 "(defn sq [x]\n  (* x x))"
                                 "(sq a)"
                                 "(defn make-adder [k] (fn [v] (+ k v)))"
                                 "((make-adder 5) 7)"
                                 "(def ct (atom 0))"
                                 "(swap! ct inc)"
                                 "@ct"
                                 "(deftype Box [v])"
                                 "(.-v (Box. 42))"
                                 "(defrecord Pt [x y])"
                                 "(:x (->Pt 3 4))"
                                 "(defprotocol Greet (hi [this]))"
                                 "(extend-type Box Greet (hi [this] (str \"box:\" (.-v this))))"
                                 "(hi (Box. 9))"
                                 "(defmulti tag :t)"
                                 "(defmethod tag :a [_] \"alpha\")"
                                 "(tag {:t :a})"
                                 "*file*"
                                 "*command-line-args*"
                                 "*ns*"
                                 "(print \"a\" \"b\")"
                                 "(println \"c\")"
                                 "(prn {:k [1 2]})"
                                 "*1"
                                 "*2"
                                 "*3"])
          session2-in (str/join "\n"
                                ["(def base 10)"
                                 "(throw (ex-info \"boom\" {:k 1}))"
                                 "(ex-message *e)"
                                 "(ex-data *e)"
                                 "(/ 1 0)"
                                 "(in-ns 'foo.bar)"
                                 "(def x 99)"
                                 "(+ x cljs.user/base)"
                                 "no-such-sym"
                                 "(in-ns 'cljs.user)"
                                 "(+ base 5)"])
          session3-in (str/join "\n"
                                ["(require '[demo.math :as m])"
                                 "(m/cube 4)"
                                 "(ns app.repl (:require [demo.util :as u :refer [shout]]))"
                                 "(shout \"ok\")"
                                 "(range 20)"])
          cases [["repl-core" ["repl"] (str session1-in "\n") :strict]
                 ["repl-errors-ns" ["repl"] (str session2-in "\n") :diag-count]
                 ["repl-require-print" ["repl" "--source-paths" src-root "--print-length" "5"] (str session3-in "\n") :strict]]
          total-bytes (atom 0)
          diffs (atom 0)]
      (doseq [[label argv stdin-txt err-mode] cases]
        (let [opts {:out :string :err :string :continue true :dir blood-dir :in stdin-txt}
              b-res (apply p/shell opts (into [blood-bin] argv))
              r-res (apply p/shell opts (into [rust-cli] argv))
              b-err-lines (filter seq (str/split-lines (:err b-res)))
              r-err-lines (filter seq (str/split-lines (:err r-res)))
              err-bad? (if (= err-mode :strict)
                         (not= (:err b-res) (:err r-res))
                         (or (not= (count b-err-lines) (count r-err-lines))
                             (not (every? #(str/starts-with? % "light-cljs:") b-err-lines))
                             (not (every? #(str/starts-with? % "light-cljs:") r-err-lines))))]
          (swap! total-bytes + (count (.getBytes (:out b-res) "UTF-8")))
          (when (or (not= (:exit b-res) (:exit r-res))
                    (not= (:out b-res) (:out r-res))
                    err-bad?)
            (swap! diffs inc)
            (println (format "FAIL cli-repl %s:\n  blood exit=%d out=%s err=%s\n  rust  exit=%d out=%s err=%s"
                             label
                             (:exit b-res) (pr-str (:out b-res)) (pr-str (:err b-res))
                             (:exit r-res) (pr-str (:out r-res)) (pr-str (:err r-res)))))))
      (if (zero? @diffs)
        (println (format "PASS %-10s %4d cases, %6d bytes, 0 diffs" "cli-repl" (count cases) @total-bytes))
        (System/exit 1)))
    (finally
      (fs/delete-tree tmp-dir))))

;; Check 3: benchmark
(println "\n--- Stage 7O Benchmark (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7o-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-oracle "bench"] {:dir repo-root})))]
  (doseq [k ["repl-20forms"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (or (nil? bb) (nil? rr) (not= (:checksum bb) (:checksum rr)))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (pr-str bb) (pr-str rr))))
        (System/exit 1))
      (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
        (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) ratio (:checksum bb)))))))

(println "\nALL STAGE 7O ORACLE CHECKS PASSED (0 diffs)!")
