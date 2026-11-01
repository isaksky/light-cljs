#!/usr/bin/env bb
(require '[clojure.test :refer [deftest is run-tests]])
(load-file (str (.getParent (java.io.File. *file*)) "/mmtk-compare.bb"))

(deftest process-records-real-exit-and-timeout
  (let [dir (fs/create-temp-dir {:dir (fs/path repo "target") :prefix "mmtk-test-"})]
    (try
      (let [run #(timed {:timeout-ms %1} %2 (fs/path dir "out") (fs/path dir "err") {})
            success (run 2000 ["sh" "-c" "printf checked"])
            failed (run 2000 ["sh" "-c" "exit 7"])
            timeout (run 50 ["sh" "-c" "sleep 10"])]
        (is (= 0 (:exit success)))
        (is (number? (:user_s success)))
        (is (pos? (:peak_rss_bytes success)))
        (is (= 7 (:exit failed)))
        (is (not (:timeout failed)))
        (is (:timeout timeout))
        (is (not= 0 (:exit timeout))))
      (finally (fs/delete-tree dir)))))

(deftest report-excludes-missing-failed-diagnostic-and-different-output
  (let [dir (fs/create-temp-dir {:dir (fs/path repo "target") :prefix "mmtk-test-"})
        manifest {:matrix "test-only" :options {:runs 5} :cells [["200k" 1]]
                  :configurations [{:name "a"} {:name "b"}]}
        records (vec (for [cfg ["a" "b"] r (range 1 6)]
                       {:configuration cfg :workload "200k" :threads 1 :round r :status "ok"
                        :output_sha256 "js" :validation {:map_sha256 "map" :result "42"}
                        :wall_s 1.0 :user_s 1.0 :peak_rss_bytes 1000}))
        check (fn [m rs]
                (json! (fs/path dir "manifest.json") m)
                (spit (str (fs/path dir "raw.jsonl")) (str/join "\n" (map json/generate-string rs)))
                (let [before (sha (fs/path dir "raw.jsonl"))]
                  (report dir)
                  (is (= before (sha (fs/path dir "raw.jsonl")))))
                (json/parse-string (read-text (fs/path dir "summary.json")) true))]
    (try
      (is (every? :eligible (check manifest records)))
      (is (every? (complement :eligible) (check manifest (assoc-in records [0 :output_sha256] "different"))))
      (is (every? (complement :eligible) (check (assoc-in manifest [:options :diagnostic] true) records)))
      (let [summaries (check manifest (take 4 records))]
        (is (= 2 (count summaries)))
        (is (every? (complement :eligible) summaries))
        (is (= {:missing 5} (:statuses (second summaries)))))
      (let [summaries (check manifest (assoc-in records [0 :status] "failed"))]
        (is (false? (:eligible (first summaries))))
        (is (:eligible (second summaries))))
      (finally (fs/delete-tree dir)))))

(deftest quantiles-require-enough-samples
  (is (nil? (:p95 (distribution [1 2 3 4 5]))))
  (is (= 3.0 (:median (distribution [1 2 3 4 5]))))
  (is (= 19 (:p95 (distribution (range 1 21))))))

(let [{:keys [fail error]} (run-tests)] (System/exit (if (zero? (+ fail error)) 0 1)))
