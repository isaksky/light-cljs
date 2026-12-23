#!/usr/bin/env bb
;; Offline trace checks. No compiler or application sources required.
(require '[babashka.fs :as fs] '[clojure.string :as str] '[clojure.test :refer [deftest is run-tests]])
(load-file (str (fs/path (fs/parent (fs/canonicalize *file*)) "compare-bbp-apps.bb")))
(require '[benchmarks.compare-bbp-apps :as apps])

(def stages ["light-cljs-trace\t2" "stage\ttop-level\t17\t11\t1" "stage\tunit\t13\t7\t1"
             "stage\twait\t5\t0\t0" "stage\tengine-outer\t18\t0\t2"])
(defn ns-row [id n calls deps]
  (str/join "\t" ["namespace" id n 23 0 0 0 0 0 0 0 0 calls 0 deps]))
(defn unit-row [id owner line calls]
  (str/join "\t" ["unit" id owner "a/f" line 1 0 0 0 0 calls 0 0 "drain" owner 0 1]))
(def rows (into stages [(ns-row 0 "a" 1 "b") (ns-row 1 "b" 0 "")
                        (unit-row 2 0 5 2) (unit-row 3 0 6 0)]))
(def stats "namespaces 2\nmacro-calls 3\ntrace.units 2\ntrace.engine.entries 2\n")
(defn verify [dir check filename lines counters]
  (let [file (fs/path dir filename)]
    (spit (fs/file file) (str/join "\n" lines))
    (check file counters)))

(deftest paired-work
  (fs/with-temp-dir [dir {}]
    (let [check (partial verify dir (apps/verify-trace "a"))
          reordered (into (assoc stages 4 "stage\tengine-outer\t47\t0\t8")
                          [(ns-row 0 "b" 0 "") (ns-row 1 "a" 1 "b")
                           (unit-row 9 1 6 0) (unit-row 8 1 5 2) "read\t8\tunit\t9"])
          different (assoc rows 5 (ns-row 0 "a" 1 ""))]
      (is (= {:units 2 :engine-entries 2 :top-level-engine-us 11 :unit-engine-us 7 :coordinator-wait-us 5}
             (check "v8-1.tsv" rows stats)))
      (check "v8-8.tsv" different stats)
      (is (= 8 (:engine-entries (check "bbp-1.tsv" reordered (str/replace stats "entries 2" "entries 8")))))
      (is (= 2 (:units (check "bbp-8.tsv" different stats))))
      (doseq [bad [different (assoc rows 5 (ns-row 0 "a" 0 "b") 6 (ns-row 1 "b" 1 ""))
                   (assoc rows 7 (unit-row 2 0 5 1) 8 (unit-row 3 0 6 1))]]
        (check "v8-1.tsv" rows stats)
        (is (thrown? clojure.lang.ExceptionInfo (check "bbp-1.tsv" bad stats)))))))

(deftest trace-integrity
  (fs/with-temp-dir [dir {}]
    (let [check (partial verify dir (apps/verify-trace "a") "v8-1.tsv")]
      (doseq [bad [(assoc rows 0 "light-cljs-trace\t20") (conj rows (stages 4))
                   (assoc rows 3 "stage\twait\t-1\t0\t0") (assoc rows 4 (stages 1))
                   (assoc rows 7 (unit-row 2 9 5 2)) (assoc rows 7 "unit\t1")
                   (assoc rows 6 (ns-row 1 "a" 0 "")) (assoc rows 5 (ns-row 0 "c" 1 "b"))
                   (assoc rows 7 (unit-row 2 0 5 -1) 8 (unit-row 3 0 6 3))]]
        (is (thrown? clojure.lang.ExceptionInfo (check bad stats))))
      (is (thrown? clojure.lang.ExceptionInfo (check rows (str stats "trace.units 2\n"))))
      (doseq [key ["namespaces" "macro-calls" "trace.units" "trace.engine.entries"]]
        (is (thrown? clojure.lang.ExceptionInfo (check rows (str/replace stats (str key " ") (str key " 9"))))))
      (is (= 0 (:engine-entries
                (verify dir (apps/verify-trace "todomvc.core") "v8-1.tsv"
                        (conj (assoc stages 4 "stage\tengine-outer\t0\t0\t0") (ns-row 0 "todomvc.core" 0 ""))
                        "namespaces 1\nmacro-calls 0\ntrace.units 0\ntrace.engine.entries 0\n")))))))

(let [{:keys [fail error]} (run-tests)]
  (when (pos? (+ fail error)) (System/exit 1)))
