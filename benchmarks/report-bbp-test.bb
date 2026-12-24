#!/usr/bin/env bb
;; Offline tests for benchmarks/report-bbp.bb. No compiler runs or external paths.
(require '[babashka.fs :as fs]
         '[clojure.string :as str]
         '[clojure.test :refer [deftest is run-tests testing]])

(load-file (str (fs/path (fs/parent (fs/canonicalize *file*)) "report-bbp.bb")))
(require '[benchmarks.report-bbp :as report])

(def sha-a "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
(def sha-b "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
(def bin-v8 "1111111111111111111111111111111111111111111111111111111111111111")
(def bin-bbp "2222222222222222222222222222222222222222222222222222222222222222")

(defn v8-run [{:keys [compiler-bytes tree-bytes samples calls namespaces sha256 trace]
               :or {compiler-bytes 100000000 tree-bytes 95000000 samples 10
                    calls 100 namespaces 12 sha256 sha-a}}]
  (cond-> {:compiler-bytes compiler-bytes
           :child-bytes nil
           :peak-children nil
           :peak-sum compiler-bytes
           :calls calls
           :namespaces namespaces
           :sha256 sha256
           :sampled-tree {:samples samples :pause-ms 25
                          :peak {:bytes tree-bytes :compiler-bytes tree-bytes :children 0}}}
    trace (assoc :trace trace)))

(defn bbp-run [{:keys [compiler-bytes child-bytes peak-children peak-sum
                       tree-bytes tree-compiler-bytes tree-children samples
                       calls namespaces sha256 trace]
                :or {compiler-bytes 50000000 child-bytes 15000000 peak-children 2
                     tree-bytes 75000000 tree-compiler-bytes 45000000 tree-children 2
                     samples 10 calls 100 namespaces 12 sha256 sha-a}}]
  (let [computed (+ compiler-bytes (* child-bytes peak-children))]
    (cond-> {:compiler-bytes compiler-bytes
             :child-bytes child-bytes
             :peak-children peak-children
             :peak-sum (if (some? peak-sum) peak-sum computed)
             :calls calls
             :namespaces namespaces
             :sha256 sha256
             :sampled-tree {:samples samples :pause-ms 25
                            :peak {:bytes tree-bytes
                                   :compiler-bytes tree-compiler-bytes
                                   :children tree-children}}}
      trace (assoc :trace trace))))

(defn make-doc
  ([measurements] (make-doc {} measurements))
  ([meta-map measurements]
   (merge {:fixture "sample"
           :binary-sha256 {:v8 bin-v8 :bbp bin-bbp}
           :platform "Test"
           :measurements measurements}
          meta-map)))

(defn make-meas [{:keys [jobs v8 bbp samples median-ms]
                  :or {jobs 8
                       v8 (v8-run {})
                       bbp (bbp-run {})
                       samples [{:first :v8 :v8 100.0 :bbp 80.0}
                                {:first :bbp :bbp 82.0 :v8 102.0}
                                {:first :v8 :v8 104.0 :bbp 84.0}
                                {:first :bbp :bbp 86.0 :v8 106.0}]}}]
  (cond-> {:jobs jobs
           :memory-runs {:v8 v8 :bbp bbp}
           :samples-ms samples}
    (some? median-ms) (assoc :median-ms median-ms)))

(deftest matched-bbp-faster-and-leaner
  (let [doc (make-doc
             {:fixture "malli-compile"}
             [(make-meas {:jobs 1 :median-ms {:v8 103.0 :bbp 83.0}})
              (make-meas {:jobs 8
                          :bbp (dissoc (bbp-run {:compiler-bytes 50000000
                                                 :child-bytes 15000000
                                                 :peak-children 2
                                                 :tree-bytes 70000000})
                                       :peak-sum)
                          :median-ms {:v8 103.0 :bbp 83.0}})])
        rows (report/analyze-doc doc "malli-compile")
        summary (report/summarize rows)]
    (is (= [1 8] (mapv :jobs rows)))
    (is (every? #(= :bbp-faster-and-leaner (:status %)) rows))
    (is (= :bbp-faster-and-leaner (:overall summary)))
    ;; Peak sum counts child memory once (50M + 2*15M = 80M); sampled tree stays 70M.
    (is (= 80000000 (get-in (second rows) [:peak-sum :bbp :bytes])))
    (is (= 70000000 (get-in (second rows) [:sampled-tree :bbp :bytes])))
    (is (= 4 (:pairs (first rows))))
    (is (= 103.0 (get-in (first rows) [:speed :v8-ms])))
    (is (= 83.0 (get-in (first rows) [:speed :bbp-ms])))))

(deftest single-pair-never-definitive
  (testing "Single-pair BBP win is tentative"
    (let [doc (make-doc
               {:fixture "one-pair-win"}
               [(make-meas {:jobs 8
                            :samples [{:first :v8 :v8 100.0 :bbp 70.0}]
                            :median-ms {:v8 100.0 :bbp 70.0}})])
          [row] (report/analyze-doc doc "one-pair-win")
          summary (report/summarize [row])]
      (is (= :tentative-bbp (:status row)))
      (is (some #{:single-pair} (:caveats row)))
      (is (= :not-met (:overall summary)))
      (is (= 0 (get-in summary [:counts :bbp-faster-and-leaner])))
      (is (= 1 (get-in summary [:counts :tentative-bbp])))))

  (testing "Single-pair V8 win is tentative"
    (let [doc (make-doc
               {:fixture "one-pair-v8-win"}
               [(make-meas {:jobs 8
                            :v8 (v8-run {:compiler-bytes 60000000 :tree-bytes 55000000})
                            :bbp (bbp-run {:compiler-bytes 50000000 :child-bytes 20000000
                                           :peak-children 2 :tree-bytes 70000000})
                            :samples [{:first :v8 :v8 50.0 :bbp 80.0}]
                            :median-ms {:v8 50.0 :bbp 80.0}})])
          [row] (report/analyze-doc doc "one-pair-v8-win")
          summary (report/summarize [row])
          text (report/format-report [row])]
      (is (= :tentative-v8 (:status row)))
      (is (some #{:single-pair} (:caveats row)))
      (is (= :not-met (:overall summary)))
      (is (= 0 (get-in summary [:counts :v8-faster-and-leaner])))
      (is (= 1 (get-in summary [:counts :tentative-v8])))
      (is (str/includes? text "status=tentative-v8"))
      (is (str/includes? text "1 tentative-v8")))))

(deftest mixed-and-memory-disagreement
  (testing "ABNF-shaped counterexample: sampled tree favors BBP while peak sum favors V8"
    (let [doc (make-doc
               {:fixture "abnf"}
               [(make-meas {:jobs 8
                            :v8 (v8-run {:compiler-bytes 137461760 :tree-bytes 130121728
                                         :calls 1826 :namespaces 21})
                            :bbp (bbp-run {:compiler-bytes 51675136 :child-bytes 59195392
                                           :peak-children 2 :tree-bytes 124469248
                                           :tree-compiler-bytes 47366144 :tree-children 2
                                           :calls 1826 :namespaces 21})
                            :samples [{:first :v8 :v8 422.95 :bbp 994.58}]
                            :median-ms {:v8 422.95 :bbp 994.58}})])
          [row] (report/analyze-doc doc "abnf")]
      (is (= :mixed (:status row)))
      (is (= :v8 (get-in row [:speed :winner])))
      (is (= :bbp (get-in row [:sampled-tree :winner])))
      (is (= :v8 (get-in row [:peak-sum :winner])))
      (is (= 170065920 (get-in row [:peak-sum :bbp :bytes])))
      (is (= 124469248 (get-in row [:sampled-tree :bbp :bytes])))
      (is (some #{:single-pair} (:caveats row)))
      (is (some #{:memory-metrics-disagree} (:caveats row)))))

  (testing "BBP faster and leaner on sampled tree, heavier on peak sum is still mixed"
    (let [doc (make-doc
               [(make-meas {:v8 (v8-run {:compiler-bytes 115000000 :tree-bytes 108000000})
                            :bbp (bbp-run {:compiler-bytes 70000000 :child-bytes 28000000
                                           :peak-children 2 :tree-bytes 103000000})})])
          [row] (report/analyze-doc doc "split")]
      (is (= :mixed (:status row)))
      (is (= :bbp (get-in row [:speed :winner])))
      (is (= :bbp (get-in row [:sampled-tree :winner])))
      (is (= :v8 (get-in row [:peak-sum :winner])))
      (is (some #{:memory-metrics-disagree} (:caveats row)))))

  (testing "BBP leaner on both memory metrics but slower is mixed"
    (let [doc (make-doc
               [(make-meas {:samples [{:first :v8 :v8 100.0 :bbp 120.0}
                                      {:first :bbp :bbp 122.0 :v8 102.0}]})])
          [row] (report/analyze-doc doc "slower")]
      (is (= :mixed (:status row)))
      (is (= :v8 (get-in row [:speed :winner])))
      (is (= :bbp (get-in row [:sampled-tree :winner])))
      (is (= :bbp (get-in row [:peak-sum :winner])))))

  (testing "V8 faster and leaner on all three metrics"
    (let [doc (make-doc
               [(make-meas {:v8 (v8-run {:compiler-bytes 60000000 :tree-bytes 55000000})
                            :bbp (bbp-run {:compiler-bytes 50000000 :child-bytes 20000000
                                           :peak-children 2 :tree-bytes 70000000})
                            :samples [{:first :v8 :v8 50.0 :bbp 80.0}
                                      {:first :bbp :bbp 82.0 :v8 52.0}]})])
          [row] (report/analyze-doc doc "v8-win")]
      (is (= :v8-faster-and-leaner (:status row))))))

(deftest ties-are-surfaced
  (testing "Exact tie on all three metrics"
    (let [doc (make-doc
               [(make-meas {:v8 (v8-run {:compiler-bytes 80000000 :tree-bytes 75000000})
                            :bbp (bbp-run {:compiler-bytes 50000000 :child-bytes 15000000
                                           :peak-children 2 :tree-bytes 75000000})
                            :samples [{:first :v8 :v8 100.0 :bbp 100.0}
                                      {:first :bbp :bbp 100.0 :v8 100.0}]})])
          [row] (report/analyze-doc doc "all-tie")]
      (is (= :tie (:status row)))
      (is (= :tie (get-in row [:speed :winner])))
      (is (= :tie (get-in row [:sampled-tree :winner])))
      (is (= :tie (get-in row [:peak-sum :winner])))))

  (testing "Tie on speed plus BBP leaner memory does not collapse into success"
    (let [doc (make-doc
               [(make-meas {:samples [{:first :v8 :v8 100.0 :bbp 100.0}
                                      {:first :bbp :bbp 100.0 :v8 100.0}]})])
          [row] (report/analyze-doc doc "speed-tie")]
      (is (= :mixed (:status row)))
      (is (= :tie (get-in row [:speed :winner]))))))

(deftest missing-and-absent-evidence
  (testing "Missing output sha256"
    (let [doc (make-doc [(make-meas {:v8 (dissoc (v8-run {}) :sha256)
                                     :bbp (dissoc (bbp-run {}) :sha256)})])
          [row] (report/analyze-doc doc "no-sha")]
      (is (= :incomplete (:status row)))
      (is (some #{:missing-output-sha256} (:missing row)))))

  (testing "Missing samples-ms"
    (let [doc (make-doc [(make-meas {:samples []})])
          [row] (report/analyze-doc doc "no-samples")]
      (is (= :incomplete (:status row)))
      (is (some #{:missing-samples} (:missing row)))))

  (testing "Zero sampled-tree samples with nil peak is missing, not crash"
    (let [doc (make-doc
               [(make-meas {:bbp (assoc (bbp-run {}) :sampled-tree
                                        {:samples 0 :pause-ms 25 :peak nil})})])
          [row] (report/analyze-doc doc "no-tree")]
      (is (= :incomplete (:status row)))
      (is (some #{:missing-sampled-tree} (:missing row)))))

  (testing "Missing BBP memory run"
    (let [doc (make-doc [(assoc-in (make-meas {}) [:memory-runs :bbp] nil)])
          [row] (report/analyze-doc doc "no-bbp")]
      (is (= :incomplete (:status row)))
      (is (some #{:missing-bbp-memory-run} (:missing row)))))

  (testing "Absent optional namespace and macro counts are surfaced"
    (let [doc (make-doc [(make-meas {:v8 (dissoc (v8-run {}) :namespaces :calls)
                                     :bbp (dissoc (bbp-run {}) :namespaces :calls)})])
          [row] (report/analyze-doc doc "absent-counts")
          text (report/format-report [row])]
      (is (= :bbp-faster-and-leaner (:status row)))
      (is (some #{:absent-namespaces} (:absent row)))
      (is (some #{:absent-calls} (:absent row)))
      (is (str/includes? text "namespaces=absent"))
      (is (str/includes? text "calls=absent"))))

  (testing "Empty measurements vector"
    (let [[row] (report/analyze-doc (make-doc []) "empty")]
      (is (= :incomplete (:status row)))
      (is (some #{:missing-measurements} (:missing row))))))

(deftest mismatched-and-conflicting-evidence
  (testing "Output SHA-256 mismatch and invalid SHA-256 format"
    (let [[mismatch] (report/analyze-doc
                      (make-doc [(make-meas {:bbp (bbp-run {:sha256 sha-b})})])
                      "sha-mismatch")
          [unknown] (report/analyze-doc
                     (make-doc [(make-meas {:v8 (v8-run {:sha256 "unknown"})
                                            :bbp (bbp-run {:sha256 "unknown"})})])
                     "sha-unknown")
          [non-hex] (report/analyze-doc
                     (make-doc [(make-meas {:v8 (v8-run {:sha256 (apply str (repeat 64 "g"))})
                                            :bbp (bbp-run {:sha256 (apply str (repeat 64 "g"))})})])
                     "sha-non-hex")
          [upper-ok] (report/analyze-doc
                      (make-doc [(make-meas {:v8 (v8-run {:sha256 (str/upper-case sha-a)})
                                             :bbp (bbp-run {:sha256 sha-a})})])
                      "sha-case")
          unknown-text (report/format-report [unknown])]
      (is (= :conflict (:status mismatch)))
      (is (some #{:output-sha256-mismatch} (:conflicts mismatch)))
      (is (= :conflict (:status unknown)))
      (is (some #{:invalid-output-sha256} (:conflicts unknown)))
      (is (str/includes? unknown-text "sha256=INVALID"))
      (is (= :conflict (:status non-hex)))
      (is (some #{:invalid-output-sha256} (:conflicts non-hex)))
      (is (= :bbp-faster-and-leaner (:status upper-ok)))))

  (testing "Cross-job output SHA-256 mismatch within one file"
    (let [rows (report/analyze-doc
                (make-doc [(make-meas {:jobs 1 :v8 (v8-run {:sha256 sha-a}) :bbp (bbp-run {:sha256 sha-a})})
                           (make-meas {:jobs 8 :v8 (v8-run {:sha256 sha-b}) :bbp (bbp-run {:sha256 sha-b})})])
                "cross-job")]
      (is (every? #(= :conflict (:status %)) rows))
      (is (every? #(some #{:cross-job-sha256-mismatch} (:conflicts %)) rows))))

  (testing "Namespace and macro count mismatches and one-sided counts"
    (let [[r1] (report/analyze-doc
                (make-doc [(make-meas {:bbp (bbp-run {:namespaces 13})})]) "ns-diff")
          [r2] (report/analyze-doc
                (make-doc [(make-meas {:bbp (bbp-run {:calls 99})})]) "calls-diff")
          [r3] (report/analyze-doc
                (make-doc [(make-meas {:bbp (dissoc (bbp-run {}) :calls)})]) "one-sided")]
      (is (some #{:namespaces-mismatch} (:conflicts r1)))
      (is (some #{:calls-mismatch} (:conflicts r2)))
      (is (some #{:one-sided-calls} (:conflicts r3)))))

  (testing "Trace setting mismatch and trace unit mismatch vs differing engine-entries"
    (let [[ok] (report/analyze-doc
                (make-doc [(make-meas {:v8 (v8-run {:trace {:units 400 :engine-entries 2000}})
                                       :bbp (bbp-run {:trace {:units 400 :engine-entries 500}})})])
                "trace-ok")
          [bad-set] (report/analyze-doc
                     (make-doc [(make-meas {:v8 (v8-run {:trace {:units 400}})
                                            :bbp (bbp-run {})})])
                     "trace-half")
          [bad-units] (report/analyze-doc
                       (make-doc [(make-meas {:v8 (v8-run {:trace {:units 400}})
                                              :bbp (bbp-run {:trace {:units 399}})})])
                       "trace-diff")]
      (is (= :bbp-faster-and-leaner (:status ok)))
      (is (some #{:trace-setting-mismatch} (:conflicts bad-set)))
      (is (some #{:trace-work-mismatch} (:conflicts bad-units)))))

  (testing "Non-positive durations, unpaired samples, and median mismatch"
    (let [[zero-dur] (report/analyze-doc
                      (make-doc [(make-meas {:samples [{:first :v8 :v8 10.0 :bbp 0.0}
                                                       {:first :bbp :bbp 5.0 :v8 10.0}]})])
                      "zero")
          [neg-dur] (report/analyze-doc
                     (make-doc [(make-meas {:samples [{:first :v8 :v8 -1.0 :bbp 5.0}
                                                      {:first :bbp :bbp 5.0 :v8 10.0}]})])
                     "neg")
          [half-pair] (report/analyze-doc
                       (make-doc [(make-meas {:samples [{:first :v8 :v8 10.0}]})])
                       "half")
          [partial-pair] (report/analyze-doc
                          (make-doc [(make-meas {:samples [{:first :v8 :v8 10.0 :bbp 8.0}
                                                           {:first :bbp :bbp 8.0}]})])
                          "partial")
          [bad-order] (report/analyze-doc
                       (make-doc [(make-meas {:samples [{:first :other :v8 10.0 :bbp 5.0}]})])
                       "bad-order")
          [bad-med] (report/analyze-doc
                     (make-doc [(make-meas {:median-ms {:v8 103.0 :bbp 999.0}})])
                     "bad-med")
          [half-med] (report/analyze-doc
                      (make-doc [(make-meas {:median-ms {:v8 103.0}})])
                      "half-med")
          half-text (report/format-report [half-pair])]
      (is (some #{:non-positive-duration} (:conflicts zero-dur)))
      (is (= 1 (:pairs zero-dur)))
      (is (= 2 (:sample-records zero-dur)))
      (is (some #{:non-positive-duration} (:conflicts neg-dur)))
      (is (= 1 (:pairs neg-dur)))
      (is (= 2 (:sample-records neg-dur)))
      (is (some #{:incomplete-sample-pair} (:conflicts half-pair)))
      (is (= 0 (:pairs half-pair)))
      (is (= 1 (:sample-records half-pair)))
      (is (str/includes? half-text "pairs=0"))
      (is (str/includes? half-text "samples=1"))
      (is (not (str/includes? half-text "pairs=1")))
      (is (some #{:incomplete-sample-pair} (:conflicts partial-pair)))
      (is (= 1 (:pairs partial-pair)))
      (is (= 2 (:sample-records partial-pair)))
      (is (some #{:invalid-sample-order} (:conflicts bad-order)))
      (is (= 0 (:pairs bad-order)))
      (is (= 1 (:sample-records bad-order)))
      (is (some #{:median-mismatch} (:conflicts bad-med)))
      (is (some #{:median-mismatch} (:conflicts half-med)))))

  (testing "Double-counted peak-sum, V8 child counters, invalid sampled tree, same binary, duplicate jobs"
    (let [[dbl-peak] (report/analyze-doc
                      (make-doc [(make-meas {:bbp (bbp-run {:compiler-bytes 50000000
                                                            :child-bytes 15000000
                                                            :peak-children 2
                                                            :peak-sum 110000000})})])
                      "double-child")
          [v8-child] (report/analyze-doc
                      (make-doc [(make-meas {:v8 (assoc (v8-run {}) :child-bytes 1000 :peak-children 1)})])
                      "v8-child")
          [bad-tree] (report/analyze-doc
                      (make-doc [(make-meas {:bbp (bbp-run {:tree-bytes 40000000 :tree-compiler-bytes 45000000})})])
                      "bad-tree")
          [same-bin] (report/analyze-doc
                      (make-doc {:binary-sha256 {:v8 bin-v8 :bbp bin-v8}} [(make-meas {})])
                      "same-bin")
          dup-jobs (report/analyze-doc
                    (make-doc [(make-meas {:jobs 8}) (make-meas {:jobs 8})])
                    "dup-jobs")
          [unbalanced] (report/analyze-doc
                        (make-doc [(make-meas {:samples [{:first :v8 :v8 100.0 :bbp 80.0}
                                                         {:first :v8 :v8 102.0 :bbp 82.0}]})])
                        "unbalanced")
          [bad-mem] (report/analyze-doc
                     (make-doc [(assoc-in (make-meas {}) [:memory-runs :v8] "not-a-map")])
                     "bad-mem")
          [inproc-bbp] (report/analyze-doc
                        (make-doc [(make-meas {:bbp (bbp-run {:compiler-bytes 50000000
                                                              :child-bytes 0
                                                              :peak-children 0
                                                              :peak-sum 50000000})})])
                        "inproc-bbp")
          [half-zero] (report/analyze-doc
                       (make-doc [(make-meas {:bbp (bbp-run {:compiler-bytes 50000000
                                                             :child-bytes 0
                                                             :peak-children 1
                                                             :peak-sum 50000000})})])
                       "half-zero")]
      (is (some #{:peak-sum-mismatch} (:conflicts dbl-peak)))
      (is (some #{:v8-child-counters} (:conflicts v8-child)))
      (is (some #{:sampled-tree-conflict} (:conflicts bad-tree)))
      (is (some #{:same-binary-sha256} (:conflicts same-bin)))
      (is (every? #(some #{:duplicate-jobs} (:conflicts %)) dup-jobs))
      (is (some #{:unbalanced-order} (:caveats unbalanced)))
      (is (= :conflict (:status bad-mem)))
      (is (some #{:invalid-memory-runs} (:conflicts bad-mem)))
      (is (= :ok (:status (:peak-sum inproc-bbp))))
      (is (some #{:invalid-bbp-child-memory} (:conflicts half-zero))))))

(deftest zero-work-and-legitimate-zero-calls
  (testing "Zero namespaces and zero macro calls on ABNF cannot establish a win"
    (let [[abnf-zero] (report/analyze-doc
                       (make-doc {:fixture "abnf"}
                                 [(make-meas {:v8 (v8-run {:namespaces 0 :calls 0})
                                              :bbp (bbp-run {:namespaces 0 :calls 0})})])
                       "abnf")
          [abnf-zero-calls] (report/analyze-doc
                             (make-doc {:fixture "abnf"}
                                       [(make-meas {:v8 (v8-run {:namespaces 21 :calls 0})
                                                    :bbp (bbp-run {:namespaces 21 :calls 0})})])
                             "abnf")
          [entry-abnf] (report/analyze-doc
                        (make-doc {:fixture "custom"
                                   :flags ["compile" "--entry" "instaparse.abnf"]}
                                  [(make-meas {:v8 (v8-run {:namespaces 21 :calls 0})
                                               :bbp (bbp-run {:namespaces 21 :calls 0})})])
                        "custom")
          [logseq-zero] (report/analyze-doc
                         (make-doc {:fixture "logseq-main"}
                                   [(make-meas {:v8 (v8-run {:namespaces 394 :calls 0})
                                                :bbp (bbp-run {:namespaces 394 :calls 0})})])
                         "logseq-main")
          [malli-zero] (report/analyze-doc
                        (make-doc {:fixture "malli-compile"}
                                  [(make-meas {:v8 (v8-run {:namespaces 10 :calls 0})
                                               :bbp (bbp-run {:namespaces 10 :calls 0})})])
                        "malli-compile")
          [todo-zero-ns] (report/analyze-doc
                          (make-doc {:fixture "todo"}
                                    [(make-meas {:v8 (v8-run {:namespaces 0 :calls 0})
                                                 :bbp (bbp-run {:namespaces 0 :calls 0})})])
                          "todo")]
      (is (= :conflict (:status abnf-zero)))
      (is (some #{:zero-namespaces} (:conflicts abnf-zero)))
      (is (some #{:zero-calls} (:conflicts abnf-zero)))
      (is (= :not-met (:overall (report/summarize [abnf-zero]))))
      (is (= :conflict (:status abnf-zero-calls)))
      (is (some #{:zero-calls} (:conflicts abnf-zero-calls)))
      (is (= :conflict (:status entry-abnf)))
      (is (some #{:zero-calls} (:conflicts entry-abnf)))
      (is (= :conflict (:status logseq-zero)))
      (is (some #{:zero-calls} (:conflicts logseq-zero)))
      (is (= :conflict (:status malli-zero)))
      (is (some #{:zero-calls} (:conflicts malli-zero)))
      (is (= :conflict (:status todo-zero-ns)))
      (is (some #{:zero-namespaces} (:conflicts todo-zero-ns)))
      (is (not (some #{:zero-calls} (:conflicts todo-zero-ns))))))

  (testing "Legitimate zero-call fixtures with positive namespaces are preserved"
    (doseq [fixture ["todo" "honeysql-runtime" "no-macros"]]
      (let [[row] (report/analyze-doc
                   (make-doc {:fixture fixture}
                             [(make-meas {:v8 (v8-run {:namespaces 5 :calls 0})
                                          :bbp (bbp-run {:namespaces 5 :calls 0})})])
                   fixture)]
        (is (= :bbp-faster-and-leaner (:status row)) fixture)
        (is (= :matched (get-in row [:match :calls :status])) fixture)
        (is (= 0 (get-in row [:match :calls :v8])) fixture)))))

(deftest cli-and-logseq-format
  (fs/with-temp-dir [dir {:prefix "report-bbp-test-"}]
    (let [logseq-file (fs/path dir "logseq-main.edn")
          abnf-file (fs/path dir "abnf.edn")
          trailing-file (fs/path dir "trailing.edn")]
      (spit (fs/file logseq-file)
            (pr-str (make-doc {:fixture "logseq-main"
                               :workload :literal-grammar
                               :optimize "advanced"
                               :macro-memory-limit 134217728}
                              [(make-meas {:jobs 4})])))
      (spit (fs/file abnf-file)
            (pr-str (make-doc {:fixture "abnf"}
                              [(make-meas {:jobs 8
                                           :v8 (v8-run {:compiler-bytes 137461760 :tree-bytes 130121728})
                                           :bbp (bbp-run {:compiler-bytes 51675136 :child-bytes 59195392
                                                          :peak-children 2 :tree-bytes 124469248})
                                           :samples [{:first :v8 :v8 422.95 :bbp 994.58}]})])))
      (spit (fs/file trailing-file) "{:measurements []} {:extra true}")
      (let [out (with-out-str (report/main [(str logseq-file) (str abnf-file)]))]
        (is (str/includes? out "logseq-main"))
        (is (str/includes? out "workload=literal-grammar"))
        (is (str/includes? out "limit=134217728B"))
        (is (str/includes? out "abnf"))
        (is (str/includes? out "tree:"))
        (is (str/includes? out "peaksum:"))
        (is (str/includes? out "tree/sum disagree"))
        (is (str/includes? out "single-pair (not definitive)"))
        (is (str/includes? out "Overall: NOT MET")))
      (is (str/includes? (with-out-str (report/main ["--help"])) "Usage:"))
      (is (thrown? clojure.lang.ExceptionInfo (report/main [])))
      (is (thrown? clojure.lang.ExceptionInfo (report/read-edn trailing-file))))))

(let [{:keys [fail error]} (run-tests)]
  (when (pos? (+ fail error)) (System/exit 1)))
