#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage7p_oracle")))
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

(println "Building Rust Stage 7P oracle and light-cljs CLI...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage7p_oracle" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(let [tmp-dir (str (fs/create-temp-dir {:prefix "stage7p-"}))
      demo-dir (str (fs/path tmp-dir "src" "demo"))
      out-b (str (fs/path tmp-dir "out-b"))
      out-r (str (fs/path tmp-dir "out-r"))]
  (try
    (fs/create-dirs demo-dir)
    (spit (str (fs/path demo-dir "macros.cljs"))
          "(ns demo.macros)\n(defn factor [] 7)\n(defmacro times-factor [x] `(* ~(factor) ~x))\n(defmacro wrap-vec [& xs] `[~@xs])\n")
    (spit (str (fs/path demo-dir "app.cljs"))
          "(ns demo.app (:require [demo.macros :as m :refer [wrap-vec]]))\n(defn -main [& _] (println (m/times-factor 6) (wrap-vec 1 2 3)))\n")
    (let [src-root (str (fs/path tmp-dir "src"))
          repl-in (str/join "\n"
                            ["(defn f [n] (+ n 1))"
                             "(defmacro m [x] `(+ ~(f 9) ~x))"
                             "(m 5)"
                             "(macroexpand-1 '(m 5))"
                             "(defmacro m [x] `(* ~(f 9) ~x))"
                             "(m 5)"])
          cases [["e-twice" ["-e" "(defmacro twice [x] `(+ ~x ~x)) (twice 21)"] nil]
                 ["e-variadic" ["-e" "(defmacro my-when [t & body] `(if ~t (do ~@body))) [(my-when true 1 2 3) (my-when false 9)]"] nil]
                 ["e-helper" ["-e" "(defn scale [n] (* n 10)) (defmacro scaled-add [a b] `(+ ~(scale 3) ~a ~b)) (scaled-add 5 7)"] nil]
                 ["e-env-form" ["-e" "(defmacro env-info [x] `(vector ~(contains? (:locals &env) 'a) '~(:name (:ns &env)) '~(first &form) ~x)) (let [a 1] (env-info 9))"] nil]
                 ["e-multi-arity" ["-e" "(defmacro pick ([a] a) ([a b] `(+ ~a ~b))) [(pick 7) (pick 3 4)]"] nil]
                 ["e-nested-expand" ["-e" "(defmacro m1 [x] `(m2 ~x)) (defmacro m2 [y] `(* ~y 3)) [(macroexpand-1 '(m1 5)) (macroexpand '(m1 5)) (m1 5)]"] nil]
                 ["e-gensym" ["-e" "(defmacro swap-pair [a b] `(let [tmp# ~a] [~b tmp#])) (swap-pair 1 2)"] nil]
                 ["m-cross-ns" ["--source-paths" src-root "-m" "demo.app"] nil]
                 ["repl-macros" ["repl"] (str repl-in "\n")]]
          total-bytes (atom 0)
          diffs (atom 0)]
      (doseq [[label argv stdin-txt] cases]
        (let [opts (cond-> {:out :string :err :string :continue true :dir blood-dir}
                     stdin-txt (assoc :in stdin-txt))
              b-res (apply p/shell opts (into [blood-bin] argv))
              r-res (apply p/shell opts (into [rust-cli] argv))]
          (swap! total-bytes + (count (.getBytes (:out b-res) "UTF-8")))
          (when (or (not= (:exit b-res) (:exit r-res))
                    (not= (:out b-res) (:out r-res))
                    (not= (:err b-res) (:err r-res)))
            (swap! diffs inc)
            (println (format "FAIL cli-macros %s:\n  blood exit=%d out=%s err=%s\n  rust  exit=%d out=%s err=%s"
                             label
                             (:exit b-res) (pr-str (:out b-res)) (pr-str (:err b-res))
                             (:exit r-res) (pr-str (:out r-res)) (pr-str (:err r-res)))))))
      ;; Case 10: release --entry demo.app with cross-ns macros (checks exact JS + execution via blood_cljs)
      (let [b-cmp (p/shell {:out :string :err :string :continue true :dir blood-dir}
                           blood-bin "release" "--entry" "demo.app" "--source-paths" src-root)
            r-cmp (p/shell {:out :string :err :string :continue true :dir repo-root}
                           rust-cli "release" "--entry" "demo.app" "--source-paths" src-root)]
        (if (or (not (zero? (:exit b-cmp))) (not (zero? (:exit r-cmp))))
          (do
            (swap! diffs inc)
            (println (format "FAIL cli-macros compile-adv-macros:\n  blood exit=%d err=%s\n  rust  exit=%d err=%s"
                             (:exit b-cmp) (pr-str (:err b-cmp))
                             (:exit r-cmp) (pr-str (:err r-cmp)))))
          (let [b-js (:out b-cmp)
                r-js (:out r-cmp)]
            (swap! total-bytes + (count (.getBytes b-js "UTF-8")))
            (when-not (and (pos? (count b-js)) (pos? (count r-js)))
              (swap! diffs inc)
              (println "FAIL cli-macros compile-adv-macros: empty release JS"))
            (when-not (= b-js r-js)
              (swap! diffs inc)
              (println (format "FAIL cli-macros compile-adv-macros: JS mismatch (blood=%d B rust=%d B)"
                               (count (.getBytes b-js "UTF-8"))
                               (count (.getBytes r-js "UTF-8"))))))))
      (if (zero? @diffs)
        (println (format "PASS %-12s %4d cases, %6d bytes, 0 diffs" "cli-macros" (inc (count cases)) @total-bytes))
        (System/exit 1)))
    (finally
      (fs/delete-tree tmp-dir))))

(println "\n--- Stage 7P Benchmark (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(-?\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))

(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage7p-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-oracle "bench"] {:dir repo-root})))]
  (doseq [k ["macro-50x"]]
    (let [bb (get b-bench k)
          rr (get r-bench k)]
      (when (or (nil? bb) (nil? rr) (not= (:checksum bb) (:checksum rr)))
        (binding [*out* *err*]
          (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (pr-str bb) (pr-str rr))))
        (System/exit 1))
      (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
        (println (format "  %-18s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         k (:ms bb) (:ms rr) ratio (:checksum bb)))))))

(println "\nALL STAGE 7P ORACLE CHECKS PASSED (0 diffs)!")
