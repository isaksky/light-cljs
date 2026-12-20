#!/usr/bin/env bb
;; Unit tests for benchmarks/persistent-edits/run.bb and measure-alloc.mjs (no builds).
(require '[babashka.process :as process]
         '[clojure.test :refer [deftest is testing run-tests]])
(load-file (str (.getParent (java.io.File. *file*)) "/run.bb"))

(defn- rejected [options]
  (try (selected-cases options) nil (catch clojure.lang.ExceptionInfo e (ex-message e))))

(deftest case-selection-matches-harness
  (testing "selects all 68 cases in harness order by default"
    (let [cs (selected-cases {})]
      (is (= 68 (count cs)))
      (is (= ["amap-repeat-key-literal-chain" "amap-repeat-key-literal-variadic"
              "amap-repeat-key-literal-transient"]
             (selected-cases {:cases ["amap-repeat-key-literal"]})))
      (is (= ["amap-mixed-chain" "amap-mixed-literal"]
             (selected-cases {:cases ["amap-mixed"]})))
      (is (= ["assoc-in-sibling-3-chain" "assoc-in-sibling-3-literal" "assoc-in-sibling-3-let"]
             (selected-cases {:cases ["assoc-in-sibling-3"]})))
      (is (= ["amap-cond-4-chain" "amap-cond-4-mostly-taken" "amap-cond-4-mostly-skipped"]
             (selected-cases {:cases ["amap-cond-4"]})))
      (is (= ["assoc-in-cond-3-mostly-taken" "assoc-in-cond-3-mostly-skipped"]
             (selected-cases {:cases ["assoc-in-cond-3"]})))
      (is (= "amap-assoc-3-chain" (first cs)))
      (is (= "vec-assoc-4-transient" (last cs)))))
  (testing "exact names and hyphen-delimited prefixes"
    (is (= ["amap-assoc-3-chain" "amap-assoc-3-variadic" "amap-assoc-3-transient"]
           (selected-cases {:cases ["amap-assoc-3"]})))
    (is (= ["hamt-assoc-8-chain" "hamt-assoc-8-variadic" "hamt-assoc-8-transient" "vec-conj-3-chain"]
           (selected-cases {:cases ["vec-conj-3-chain" "hamt-assoc-8"]})))))

(deftest case-selection-rejects-invalid-inputs
  (is (re-find #"Unknown cases nope" (rejected {:cases ["amap-assoc-3-chain" "nope"]})))
  (is (re-find #"Unknown cases amap-assoc-3-ch" (rejected {:cases ["amap-assoc-3-ch"]})))
  (is (re-find #"names no case" (rejected {:cases []}))))

(defn- run-rec [tool & checks]
  {:tool tool
   :rows (zipmap ["amap-assoc-3-chain" "hamt-assoc-3-chain"]
                 (map (fn [c] {:ns-per-op 10.0 :checksum c}) checks))})

(deftest checksum-verification-catches-divergences
  (let [cs ["amap-assoc-3-chain" "hamt-assoc-3-chain"]]
    (is (nil? (check-checksums! [(run-rec :light "11" "22") (run-rec :shadow "11" "22")] cs)))
    (is (thrown-with-msg? clojure.lang.ExceptionInfo #"Checksums of hamt-assoc-3-chain differ"
                          (check-checksums! [(run-rec :light "11" "22") (run-rec :shadow "11" "99")] cs)))
    (is (thrown-with-msg? clojure.lang.ExceptionInfo #"Checksums of amap-assoc-3-chain differ"
                          (check-checksums! [(run-rec :light "11" "22") {:tool :shadow :rows {}}] cs)))))

(deftest option-parsing-handles-flags-and-values
  (let [opts (parse-options ["--runs" "3" "--rounds" "4" "--startup-runs" "5"
                             "--scale" "0.5" "--skip-shadow" "--skip-instrumentation"
                             "--cases" "amap-assoc-3,hamt-assoc-8"])]
    (is (= 3 (:runs opts)))
    (is (= 4 (:rounds opts)))
    (is (= 5 (:startup-runs opts)))
    (is (= 0.5 (:scale opts)))
    (is (true? (:skip-shadow opts)))
    (is (true? (:skip-instrumentation opts)))
    (is (= ["amap-assoc-3" "hamt-assoc-8"] (:cases opts)))))

(deftest measure-alloc-rejects-exhausted-retries
  (let [script (str (.getParent (java.io.File. *file*)) "/measure-alloc.test.mjs")
        res (process/sh "node" script)]
    (is (zero? (:exit res)) (str (:err res) (:out res)))))

(let [{:keys [fail error]} (run-tests)] (System/exit (if (zero? (+ fail error)) 0 1)))
