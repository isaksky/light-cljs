#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage7n_oracle")))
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

(println "Building Rust Stage 7N oracle and light-cljs CLI...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7n_oracle" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(let [b-out (:out (run-checked [blood-bin "stage7n-session"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-oracle "session"] {:dir repo-root}))
      b-lines (str/split-lines b-out)
      r-lines (str/split-lines r-out)]
  (if (= b-out r-out)
    (println (format "PASS %-10s %4d lines, %6d bytes, 0 diffs" "session" (count b-lines) (count (.getBytes b-out "UTF-8"))))
    (do
      (println (format "FAIL %-10s blood=%d lines (%d B), rust=%d lines (%d B)"
                       "session"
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

(let [tmp-dir (str (fs/create-temp-dir {:prefix "stage7n-"}))
      tmp-file (str (fs/path tmp-dir "script.cljs"))
      demo-dir (str (fs/path tmp-dir "src" "demo"))]
  (try
    (fs/create-dirs demo-dir)
    (spit tmp-file "[*file* *command-line-args*]\n")
    (spit (str (fs/path demo-dir "math.cljs"))
          "(ns demo.math)\n(defn square [x] (* x x))\n")
    (spit (str (fs/path demo-dir "app.cljs"))
          "(ns demo.app (:require [demo.math :as m]))\n(defn -main [& _args] (println (m/square 7)))\n(defn greet [who n] (println \"hello\" who n))\n(defn args-check [& xs] (println (pr-str *command-line-args*) (pr-str xs)))\n")
    (let [src-root (str (fs/path tmp-dir "src"))
          cli-cases
          [["e-file-empty" ["-e" "[*file* *command-line-args*]"] nil]
           ["e-file-args" ["-e" "[*file* *command-line-args*]" "a" "--" "--b"] nil]
           ["file-args" [tmp-file "foo" "bar"] nil]
           ["stdin-args" ["-" "x" "y"] "[*file* *command-line-args*]\n"]
           ["m-default" ["--source-paths" src-root "-m" "demo.app"] nil]
           ["m-greet" ["--source-paths" src-root "-m" "demo.app/greet" "world" "42"] nil]
           ["m-args-check" ["--source-paths" src-root "-m" "demo.app/args-check" "alpha" "--" "--beta"] nil]
           ["m-invalid" ["-m" "bad/ns/extra"] nil]]
          total-bytes (atom 0)
          diffs (atom 0)]
      (doseq [[label argv stdin-txt] cli-cases]
        (let [opts (cond-> {:out :string :err :string :continue true :dir blood-dir}
                     stdin-txt (assoc :in stdin-txt))
              b-res (apply p/shell opts (into [blood-bin] argv))
              r-res (apply p/shell opts (into [rust-cli] argv))]
          (swap! total-bytes + (count (.getBytes (:out b-res) "UTF-8")))
          (let [bad? (if (= label "m-invalid")
                       (not (and (not (zero? (:exit b-res))) (not (zero? (:exit r-res)))))
                       (or (not= (:exit b-res) (:exit r-res))
                           (not= (:out b-res) (:out r-res))
                           (not= (:err b-res) (:err r-res))))]
            (when bad?
              (swap! diffs inc)
              (println (format "FAIL cli-eval-n %s:\n  blood exit=%d out=%s err=%s\n  rust  exit=%d out=%s err=%s"
                               label
                               (:exit b-res) (pr-str (:out b-res)) (pr-str (:err b-res))
                               (:exit r-res) (pr-str (:out r-res)) (pr-str (:err r-res))))))))
      (if (zero? @diffs)
        (println (format "PASS %-10s %4d cases, %6d bytes, 0 diffs" "cli-eval-n" (count cli-cases) @total-bytes))
        (System/exit 1)))
    (finally
      (fs/delete-tree tmp-dir))))

(println "\n--- Stage 7N Benchmark (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7n-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-oracle "bench"] {:dir repo-root})))]
  (doseq [k ["vm-session-multi"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (not= (:checksum bb) (:checksum rr))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (:checksum bb) (:checksum rr))))
        (System/exit 1))
      (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
        (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) ratio (:checksum bb)))))))

(println "\nALL STAGE 7N ORACLE CHECKS PASSED (0 diffs)!")
