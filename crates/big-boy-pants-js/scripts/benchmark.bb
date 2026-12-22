#!/usr/bin/env bb
(require '[babashka.fs :as fs] '[clojure.edn :as edn] '[clojure.string :as str])
(load-file (str (fs/path (fs/parent (fs/canonicalize *file*)) "macro-bench.bb")))
(require '[bbp.macro-bench :as bench])

(def seed 24301)
;; The actual compiler drains a namespace after six later top-level passes
;; (analyzer::DRAIN_LAG). Requiring batch0 directly can overlap both batches.
;; This ordinary source dependency chain makes the existing batch-order
;; assertion deterministic, including on the unmodified predecessor binary.
(def batch-barriers 6)
(def cases [{:id :small :work 8 :fanout 1 :shape :wide :width 8}
            {:id :medium :work 32 :fanout 4 :shape :wide :width 32}
            {:id :larger :work 100 :fanout 8 :shape :wide :width 100}
            {:id :short :work 32 :fanout 4 :shape :short :width 100}
            {:id :deep :work 32 :fanout 4 :shape :deep :depth 12}
            {:id :plain :work 32 :fanout 4 :shape :plain :width 32}
            {:id :decoded :work 32 :fanout 4 :shape :decoded :width 32}])
;; Adapted from corpus/churn.cljs, originating in benchmarks/native-macros-k.bb.
(def macro-source "(defmacro work [n x] (loop [i 0 v [] m {}] (if (= i n) (loop [s (seq v) total 0] (if s (recur (next s) (+ total (first s) (get m 1 0) (count (rest [1 2 3])))) (list 'quote [total x]))) (recur (+ i 1) (conj v i) (assoc m (count v) (count m))))))\n")
(defn payload [{:keys [shape width depth]}]
  (case shape :wide (str "[" (str/join " " (map #(mod (+ seed (* 17 %)) 101) (range width))) "]")
        :short (str "[" (str/join " " (map #(str "\"v" (mod % 10) "\"") (range width))) "]")
        :deep (str (apply str (repeat depth "[")) "7" (apply str (repeat depth "]")))
        (:plain :decoded) (str "[" (str/join " " (repeat width (if (= shape :plain) "\"café\"" "\"caf\\u00e9\""))) "]")))
(defn fixture! [tmp {:keys [work fanout] :as c}]
  (let [file #(fs/file tmp (str % ".cljs"))
        definitions (str/join "\n" (for [i (range fanout)]
                                     (str "(def result" i " (work " (+ work (mod i 2)) " " (payload c) "))")))
        results (for [batch [0 1] i (range fanout)] (str "b" batch "/result" i))]
    (spit (file "macros") (str "(ns macros) (def shared [11 22])\n"
                                (str/replace macro-source "[total x]" "[total x shared]")))
    (spit (file "main") (str "(ns main (:require [batch1 :as b1] [batch0 :as b0]))\n"
                              "(js/console.log (pr-str [" (str/join " " results) "]))\n"))
    (doseq [stage (range batch-barriers)]
      (spit (file (str "gate" stage))
            (str "(ns gate" stage " (:require [" (if (zero? stage) "batch0" (str "gate" (dec stage))) "]))\n")))
    (doseq [batch [0 1]]
      (spit (file (str "batch" batch))
            (str "(ns batch" batch " (:require " (when (= batch 1) (str "[gate" (dec batch-barriers) "] "))
                 "[macros :refer [work]]))\n" definitions "\n")))
    (bench/describe c tmp)))

(defn expected-output [{:keys [fanout work] :as item}]
  (vec (for [_ (range 2) i (range fanout)
             :let [n (+ work (mod i 2))]]
         [(+ (quot (* n (dec n)) 2) (* 3 n))
          (edn/read-string (payload item)) [11 22]])))

(bench/cli *command-line-args* "bbp-benchmark" cases fixture! expected-output)
