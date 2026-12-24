#!/usr/bin/env bb
;; Start a new native CLI for every expression. Include startup, compilation,
;; evaluation, printing and shutdown. Both compilers must return the independent
;; expected answer on every invocation, including the untimed memory runs.
(ns benchmarks.compare-eval
  (:require [babashka.fs :as fs] [clojure.pprint :as pp] [clojure.string :as str]))

(load-file (str (fs/path (fs/parent (fs/canonicalize *file*)) "compare-compilers.bb")))
(require '[benchmarks.compare-compilers :as pair])

(def expressions
  [[:cold "(+ 1 2)" 3]
   [:sum "(reduce + (range 1000))" 499500]
   [:map "(defn f [x] (inc x)) (reduce + (map f (range 10000)))" 50005000]
   [:numeric "(loop [i 0 a 0] (if (< i 100000) (recur (inc i) (+ a i)) a))" 4999950000]
   [:range "(reduce + 0 (range 200000))" 19999900000]
   [:mapv "(reduce + (mapv inc (range 10000)))" 50005000]
   [:filter "(reduce + (filter odd? (range 10000)))" 25000000]
   [:pipeline "(reduce + (map inc (filter odd? (range 10000))))" 25005000]
   [:transduce "(transduce (map inc) + 0 (range 10000))" 50005000]
   [:assoc "(loop [i 0 m {}] (if (< i 1000) (recur (inc i) (assoc m i i)) (count m)))" 1000]
   [:atom "(let [a (atom 0)] (dotimes [i 1000] (swap! a + i)) @a)" 499500]])

;; Increase input sizes without changing the timed boundary. Also exercise
;; persistent map reads and non-tail-recursive functions.
(def large-expressions
  [[:large-map "(defn f [x] (inc x)) (reduce + (map f (range 100000)))" 5000050000]
   [:large-filter "(reduce + (filter odd? (range 100000)))" 2500000000]
   [:large-pipeline "(reduce + (map inc (filter odd? (range 100000))))" 2500050000]
   [:large-mapv "(reduce + (mapv inc (range 100000)))" 5000050000]
   [:large-assoc "(loop [i 0 m {}] (if (< i 10000) (recur (inc i) (assoc m i i)) (count m)))" 10000]
   [:large-numeric "(loop [i 0 a 0] (if (< i 1000000) (recur (inc i) (+ a i)) a))" 499999500000]
   [:large-transduce "(transduce (map inc) + 0 (range 500000))" 125000250000]
   [:large-atom "(let [a (atom 0)] (dotimes [i 10000] (swap! a + i)) @a)" 49995000]
   [:large-map-lookup "(let [a (zipmap (range 5000) (range 5000))] (reduce + (map #(get a %) (range 5000))))" 12497500]
   [:large-fib "(defn f [n] (if (< n 2) n (+ (f (- n 1)) (f (- n 2))))) (f 22)" 17711]])

;; Exercise the code emitted by light-cljs, including its loop argument
;; shuffles and numeric runtime helpers. Keep a fractional case to cover
;; floating-point execution alongside the integer specializations.
(def jit-expressions
  [[:jit-sum
    "(loop [i 0 a 0] (if (< i 10000000) (recur (inc i) (+ a i)) a))"
    49999995000000]
   [:jit-indexed
    "(let [xs #js [1 2 3 4 5 6 7 8]] (loop [i 0 s 0] (if (< i 10000000) (recur (inc i) (+ s (aget xs (bit-and i 7)))) s)))"
    45000000]
   [:jit-typed
    "(let [xs (js/Int32Array. #js [1 -2 3 4 5 6 7 8])] (loop [i 0 s 0] (if (< i 10000000) (recur (inc i) (+ s (aget xs (bit-and i 7)))) s)))"
    40000000]
   [:jit-bits
    "(loop [i 0 s 0] (if (< i 10000000) (recur (inc i) (bit-or (+ (- (bit-shift-left s 5) s) (bit-and i 255)) 0)) s))"
    1307953984]
   [:jit-fraction
    "(loop [i 0 a 0] (if (< i 10000000) (recur (inc i) (+ a (* i 0.25))) a))"
    12499998750000]
   [:jit-descending
    "(let [a #js [0 1 2 3 4 5 6 7]] (loop [i 10000000 s 0] (if (> i 0) (recur (dec i) (+ s (aget a (bit-and i 7)))) s)))"
    35000000]])

(defn eval-once [dir bin engine [label form answer] stats? legacy?]
  ;; Older V8 binaries lack --stats for -e. They have no engine child.
  (let [time? (and stats? legacy? (= engine :v8))
        mac? (= "Mac OS X" (System/getProperty "os.name"))
        cmd (cond
              time? (into (if mac? ["/usr/bin/time" "-l"] ["/usr/bin/time" "-f" "rss-kib %M"])
                          [bin "-e" form])
              stats? [bin "--stats" "-e" form]
              :else [bin "-e" form])
        start (System/nanoTime)
        {:keys [err out]} (pair/command dir {} cmd)
        elapsed (- (System/nanoTime) start)]
    (pair/expect (str/trim out) (str answer) [engine label])
    (when (and stats? (not time?))
      (pair/expect (second (re-find #"(?m)^engine (\w+)$" err)) (name engine) [engine label]))
    (if stats?
      (pair/with-peak engine
        (if time?
          {:compiler-bytes (if mac?
                             (some-> (re-find #"(?m)^\s*(\d+) +maximum resident set size" err)
                                     second parse-long)
                             (some-> (pair/counter err "rss-kib") (* 1024)))}
          (pair/memory err)))
      (/ elapsed 1000000.0))))

(defn measure [dir bins rounds legacy? [label form answer :as expr]]
  (let [once (fn [engine stats?] (eval-once dir (bins engine) engine expr stats? legacy?))
        stats (into {} (for [engine [:v8 :bbp]] [engine (once engine true)]))
        samples (mapv (fn [i]
                        (let [order (if (even? i) [:v8 :bbp] [:bbp :v8])]
                          (reduce #(assoc %1 %2 (once %2 false)) {:first (first order)} order)))
                      (range rounds))
        medians (into {} (for [engine [:v8 :bbp]] [engine (pair/median (map engine samples))]))]
    (println (format "%-10s V8 %6.2f ms %5.1f MB   BBP %6.2f ms %5.1f MB"
                     (name label) (:v8 medians) (/ (get-in stats [:v8 :peak-sum]) 1e6)
                     (:bbp medians) (/ (get-in stats [:bbp :peak-sum]) 1e6)))
    (flush)
    {:workload label :expression form :answer answer :memory-runs stats
     :samples-ms samples :median-ms medians}))

(defn main [[v8 bbp output & args]]
  (let [[count-arg flags] (if (and (seq args) (not (str/starts-with? (first args) "--")))
                            [(first args) (next args)] ["10" args])
        rounds (parse-long count-arg)
        options (set flags)
        legacy? (contains? options "--legacy-v8")
        groups (filter options ["--all" "--large" "--jit"])
        group (case (first groups) "--all" :all "--large" :large "--jit" :jit :standard)
        cases (case group
                :all (into expressions (concat large-expressions jit-expressions))
                :large large-expressions
                :jit jit-expressions
                expressions)]
    (when (or (not output) (not (pos-int? rounds))
              (not= (count flags) (count options))
              (not-every? #{"--legacy-v8" "--all" "--large" "--jit"} flags)
              (> (count groups) 1))
      (throw (ex-info "Usage: bb compare-eval.bb V8-BINARY BBP-BINARY OUT.edn [PAIRS=10] [--large|--jit|--all] [--legacy-v8]" {})))
    (let [bins (update-vals {:v8 v8 :bbp bbp} #(str (fs/absolutize %)))]
      (fs/with-temp-dir [tmp {:prefix "bbp-eval-"}]
        (let [report {:binary-sha256 (update-vals bins pair/sha256)
                      :platform (pair/run tmp "uname" "-sm")
                      :group group :pairs rounds
                      :v8-rss (if legacy? :time :stats)
                      :measurements (mapv #(measure tmp bins rounds legacy? %) cases)}]
          (spit output (with-out-str (pp/pprint report))))))))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
