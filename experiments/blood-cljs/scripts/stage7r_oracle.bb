#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage7r_oracle")))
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

(println "Building Rust Stage 7R oracle and light-cljs CLI...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7r_oracle" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

;; Suite 1: js-gen-ta differential check vs Rust bbp-vm
(let [b-out (:out (run-checked [blood-bin "stage7r-js"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-oracle "js"] {:dir repo-root}))]
  (if (= b-out r-out)
    (println (format "PASS %-14s %4d lines, %6d bytes, 0 diffs"
                     "js-gen-ta" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do
      (println "FAIL js-gen-ta")
      (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
        (dotimes [i (max (count bl) (count rl))]
          (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
            (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>"))))))
      (System/exit 1))))

;; Suite 2: live -e CLI parity for Promise/async/unhandled-rejection/TypedArray
(let [cases [["e-promise" ["-e" "(do (.then (js/Promise.resolve 42) #(println %)) :done)"]]
             ["e-async" ["-e" "(do ((^:async fn [] (println (await (js/Promise.resolve 99))))) :ok)"]]
             ["e-unhandled" ["-e" "(do (js/Promise.reject \"bad\") :done)"]]
             ["e-typed-array" ["-e" "(let [a (js/Int32Array. #js [10 -20 30])] [(.at a -1) (.reduce a #(+ %1 %2) 0)])"]]]
      total-bytes (atom 0)
      diffs (atom 0)]
  (doseq [[label argv] cases]
    (let [b-res (apply p/shell {:out :string :err :string :continue true :dir blood-dir} (into [blood-bin] argv))
          r-res (apply p/shell {:out :string :err :string :continue true :dir repo-root} (into [rust-cli] argv))]
      (swap! total-bytes + (count (.getBytes (:out b-res) "UTF-8")))
      (when (or (not= (:exit b-res) (:exit r-res))
                (not= (:out b-res) (:out r-res))
                (not= (:err b-res) (:err r-res)))
        (swap! diffs inc)
        (println (format "FAIL cli-async-eval %s:\n  blood exit=%d out=%s err=%s\n  rust  exit=%d out=%s err=%s"
                         label
                         (:exit b-res) (pr-str (:out b-res)) (pr-str (:err b-res))
                         (:exit r-res) (pr-str (:out r-res)) (pr-str (:err r-res)))))))
  (if (zero? @diffs)
    (println (format "PASS %-14s %4d cases, %6d bytes, 0 diffs" "cli-async-eval" (count cases) @total-bytes))
    (System/exit 1)))

(println "\n--- Stage 7R Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7r-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-oracle "bench"] {:dir repo-root})))]
  (doseq [k ["vm-gen-sum" "vm-typed-array"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (or (nil? bb) (nil? rr) (not= (:checksum bb) (:checksum rr)))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (pr-str bb) (pr-str rr))))
        (System/exit 1))
      (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                       k (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) (:checksum bb))))))

(println "\nALL STAGE 7R ORACLE CHECKS PASSED (0 diffs)!")
