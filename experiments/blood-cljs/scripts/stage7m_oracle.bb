#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage7m_oracle")))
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

(println "Building Rust Stage 7M oracle and light-cljs CLI...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7m_oracle" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(let [b-out (:out (run-checked [blood-bin "stage7m-js"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-oracle "js"] {:dir repo-root}))
      b-lines (str/split-lines b-out)
      r-lines (str/split-lines r-out)]
  (if (= b-out r-out)
    (println (format "PASS %-10s %4d lines, %6d bytes, 0 diffs" "js" (count b-lines) (count (.getBytes b-out "UTF-8"))))
    (do
      (println (format "FAIL %-10s blood=%d lines (%d B), rust=%d lines (%d B)"
                       "js"
                       (count b-lines) (count (.getBytes b-out "UTF-8"))
                       (count r-lines) (count (.getBytes r-out "UTF-8"))))
      (let [shown (atom 0)]
        (dotimes [i (max (count b-lines) (count r-lines))]
          (let [bl (nth b-lines i "<EOF>")
                rl (nth r-lines i "<EOF>")]
            (when (and (not= bl rl) (< @shown 30))
              (swap! shown inc)
              (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) bl rl))))))
      (System/exit 1))))

(let [tmp-file (str (fs/create-temp-file {:prefix "stage7m-" :suffix ".cljs"}))]
  (try
    (spit tmp-file "(def z 20)\n(+ z 22)\n")
    (let [cli-cases
          [["e-add" ["-e" "(+ 1 2)"] nil]
           ["e-vec-map" ["-e" "(vec (map inc [1 2 3 4 5]))"] nil]
           ["e-map-str" ["-e" "{:a 1, :b \"hi\\n\\\"there\\\"\"}"] nil]
           ["e-def-defn" ["-e" "(def x 10) (defn sq [n] (* n n)) (+ (sq x) 2)"] nil]
           ["e-println" ["-e" "(println \"hello\" 42) :ok"] nil]
           ["e-filter-reduce" ["-e" "(reduce + 0 (filter even? [1 2 3 4 5 6]))"] nil]
           ["e-list" ["-e" "(list 1 2 3)"] nil]
           ["e-set" ["-e" "#{42}"] nil]
           ["e-nil" ["-e" "nil"] nil]
           ["e-map-assoc" ["-e" "(let [m (assoc {:a 1 :b 2} :c 40)] (+ (get m :b) (get m :c)))"] nil]
           ["e-repeat" ["-e" "10" "-e" "20"] nil]
           ["e-print-len" ["--print-length" "3" "-e" "[1 2 3 4 5]"] nil]
           ["e-print-lvl" ["--print-level" "2" "-e" "[1 [2 [3 4]]]"] nil]
           ["e-pr-str" ["-e" "(pr-str \"a\\\\b\\\"c\\nd\")"] nil]
           ["file" [tmp-file] nil]
           ["stdin" ["-"] "(+ 19 23)\n"]]
          total-bytes (atom 0)
          diffs (atom 0)]
      (doseq [[label argv stdin-txt] cli-cases]
        (let [opts (cond-> {:out :string :err :string :continue true :dir blood-dir}
                     stdin-txt (assoc :in stdin-txt))
              b-res (apply p/shell opts (into [blood-bin] argv))
              r-res (apply p/shell opts (into [rust-cli] argv))]
          (swap! total-bytes + (count (.getBytes (:out b-res) "UTF-8")))
          (when (or (not= (:exit b-res) (:exit r-res))
                    (not= (:out b-res) (:out r-res))
                    (not= (:err b-res) (:err r-res)))
            (swap! diffs inc)
            (println (format "FAIL cli-eval %s:\n  blood exit=%d out=%s err=%s\n  rust  exit=%d out=%s err=%s"
                             label
                             (:exit b-res) (pr-str (:out b-res)) (pr-str (:err b-res))
                             (:exit r-res) (pr-str (:out r-res)) (pr-str (:err r-res)))))))
      (if (zero? @diffs)
        (println (format "PASS %-10s %4d cases, %6d bytes, 0 diffs" "cli-eval" (count cli-cases) @total-bytes))
        (System/exit 1)))
    (finally
      (fs/delete-if-exists tmp-file))))

(println "\n--- Stage 7M Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7m-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-oracle "bench"] {:dir repo-root})))]
  (doseq [k ["vm-proxy-get" "vm-str-replace-re"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (not= (:checksum bb) (:checksum rr))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (:checksum bb) (:checksum rr))))
        (System/exit 1))
      (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
        (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) ratio (:checksum bb)))))))

(println "\nALL STAGE 7M ORACLE CHECKS PASSED (0 diffs)!")
