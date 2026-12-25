#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6j_oracle")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(defn show-diff [label b-out r-out]
  (println "FAIL" label)
  (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
    (dotimes [i (max (count bl) (count rl))]
      (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
        (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>")))))))

(println "Building Rust oracle...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage6j_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

;; Create a temp fixture tree for discover & test-ns
(let [tmp (str (fs/create-temp-dir {:prefix "light-stage6j-"}))]
  (try
    (fs/create-dirs (fs/path tmp "app" "deep_pkg"))
    (fs/create-dirs (fs/path tmp "app" ".hidden_dir"))
    (fs/create-dirs (fs/path tmp "app" "bad-dir"))
    (fs/create-dirs (fs/path tmp "app" "dot.dir"))
    (fs/create-dirs (fs/path tmp "light_cljs"))
    (spit (str (fs/path tmp "app" "only_lcljs_test.lcljs")) "(ns app.only-lcljs-test)")
    (spit (str (fs/path tmp "app" "both_test.lcljs")) "(ns app.both-test)")
    (spit (str (fs/path tmp "app" "both_test.cljs")) "(ns app.both-test)")
    (spit (str (fs/path tmp "app" "alpha_spec.cljs")) "(ns app.alpha-spec)")
    (spit (str (fs/path tmp "app" "shared_test.cljc")) "(ns app.shared-test)")
    (spit (str (fs/path tmp "app" "ignored_test.clj")) "(ns app.ignored-test)")
    (spit (str (fs/path tmp "app" "dot.name.cljs")) "(ns app.dot)")
    (spit (str (fs/path tmp "app" "bad-dash.cljs")) "(ns app.bad-dash)")
    (spit (str (fs/path tmp "app" ".hidden_test.cljs")) "(ns app.hidden-test)")
    (spit (str (fs/path tmp "app" "deep_pkg" "nested_test.cljs")) "(ns app.deep-pkg.nested-test)")
    (spit (str (fs/path tmp "app" ".hidden_dir" "skip_test.cljs")) "(ns app.skip-test)")
    (spit (str (fs/path tmp "app" "bad-dir" "skip_test.cljs")) "(ns app.skip-test)")
    (spit (str (fs/path tmp "app" "dot.dir" "skip_test.cljs")) "(ns app.skip-test)")
    (spit (str (fs/path tmp "light_cljs" "test_runner.cljs")) "(ns light-cljs.test-runner)")
    (spit (str (fs/path tmp "light_cljs" "test_console.cljs")) "(ns light-cljs.test-console)")
    (doseq [[label b-args r-args]
            [["discover" ["stage6j-discover" tmp] ["discover" tmp]]
             ["discover-miss" ["stage6j-discover" (str (fs/path tmp "nope"))] ["discover" (str (fs/path tmp "nope"))]]
             ["test-ns" ["stage6j-test-ns" tmp] ["test-ns" tmp]]
             ["matching" ["stage6j-matching"] ["matching"]]
             ["runner-sources" ["stage6j-runner-sources"] ["runner-sources"]]]]
      (let [b-out (:out (run-checked (into [blood-bin] b-args) {:dir blood-dir}))
            r-out (:out (run-checked (into [rust-bin] r-args) {:dir repo-root}))]
        (if (= b-out r-out)
          (println (format "PASS %-14s %4d lines, %6d bytes, 0 diffs"
                           label (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
          (do (show-diff label b-out r-out) (System/exit 1)))))
    (let [runner-dir (str (fs/path tmp "runner-out"))
          wr-out (str/trim (:out (run-checked [blood-bin "stage6j-write-runner" tmp runner-dir] {:dir blood-dir})))]
      (if (= wr-out "wrote1=2 wrote2=0")
        (println (format "PASS %-14s %s" "write-runner" wr-out))
        (do (println "FAIL write-runner:" wr-out) (System/exit 1))))
    (finally
      (fs/delete-tree tmp))))

(println "\n--- Stage 6J Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))
(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage6j-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-bin "bench"] {:dir repo-root})))]
  (doseq [k ["test-runner-match"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (not= (:checksum bb) (:checksum rr))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (:checksum bb) (:checksum rr))))
        (System/exit 1))
      (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
        (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) ratio (:checksum bb)))))))

(println "\nALL STAGE 6J ORACLE CHECKS PASSED (0 diffs)!")
