#!/usr/bin/env bb
;; Stage 5A Rust-vs-Blood differential oracle & benchmark runner.
;; Usage: bb experiments/blood-cljs/scripts/stage5a_oracle.bb

(require '[babashka.process :as p]
         '[clojure.string :as str])

(def rust-bin "./target/release/examples/blood_stage5a_oracle")
(def blood-bin "./experiments/blood-cljs/target/blood_cljs")
(def suites ["sha256" "js_syntax" "runtime_manifest" "runtime_key" "source_map" "terse" "runtime_slice"])

(defn run-cmd [cmd]
  (let [res (apply p/sh {:out :string :err :string} cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res)))
      (System/exit (:exit res)))
    (:out res)))

(defn first-diff [a b]
  (let [al (str/split-lines a)
        bl (str/split-lines b)
        n (max (count al) (count bl))]
    (loop [i 0]
      (if (>= i n)
        nil
        (let [la (get al i "<EOF>")
              lb (get bl i "<EOF>")]
          (if (not= la lb)
            {:line (inc i) :rust la :blood lb}
            (recur (inc i))))))))

(let [passed (atom 0)
      total-bytes (atom 0)
      total-lines (atom 0)]
  (doseq [s suites]
    (let [ro (run-cmd [rust-bin s])
          bo (run-cmd [blood-bin "stage5a-oracle" s])
          lines (count (str/split-lines ro))
          bytes (count (.getBytes ^String ro "UTF-8"))]
      (swap! total-bytes + bytes)
      (swap! total-lines + lines)
      (if (= ro bo)
        (do (swap! passed inc)
            (println (format "PASS %-18s %4d lines %7d B (0 diffs)" s lines bytes)))
        (let [d (first-diff ro bo)]
          (println (format "FAIL %-18s line %d:" s (:line d)))
          (println "  rust :" (subs (:rust d) 0 (min 220 (count (:rust d)))))
          (println "  blood:" (subs (:blood d) 0 (min 220 (count (:blood d)))))))))
  (println (format "\nSummary: %d/%d suites passed (%d lines, %d B)" @passed (count suites) @total-lines @total-bytes))
  (when (< @passed (count suites))
    (System/exit 1))
  (println "\n--- Benchmark ---")
  (print (run-cmd [rust-bin "--bench"]))
  (print (run-cmd [blood-bin "stage5a-bench"])))
