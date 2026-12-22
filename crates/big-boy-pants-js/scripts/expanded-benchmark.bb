#!/usr/bin/env bb
(require '[babashka.fs :as fs] '[clojure.edn :as edn] '[clojure.string :as str])
(load-file (str (fs/path (fs/parent (fs/canonicalize *file*)) "macro-bench.bb")))
(require '[bbp.macro-bench :as bench])

(def cases [{:id :light :work 16} {:id :medium :work 256} {:id :heavier :work 8192}])
(def seed 24301)
(def width 32)
(def namespaces-per-wave 7)
(def calls-per-namespace 8)
(def deferred-calls-per-namespace 7)
(def drain-lag 6)
(def phase-counts [56 8 56])
(def macro-source
  "(ns macros) (def shared [11 22])\n(defmacro work [n x target]\n  (loop [i 0 v [] m {}]\n    (if (= i 32)\n      (loop [s (seq v) initial 0]\n        (if s (recur (next s) (+ initial (first s) (get m 1 0) (count (rest [1 2 3]))))\n          (loop [j 0 k 0 total initial]\n            (if (= j n) (if target (list 'def target (list 'quote [total x shared])) (list 'quote [total x shared]))\n              (recur (+ j 1) (if (= k 31) 0 (+ k 1)) (+ total (+ (+ (get v k 0) (get m k 0)) (count v))))))))\n      (recur (+ i 1) (conj v i) (assoc m (count v) (count m))))))\n")
(defn payload [marker] (str "[" marker " " (str/join " " (map #(mod (+ seed (* 17 %)) 101) (range width))) "]"))
(defn expected-output [c]
  (let [result (fn [marker call]
                 (let [n (+ (:work c) (mod call 2))]
                   [(+ 592 (* (quot n 32) 2016) (* (mod n 32) 32) (* (mod n 32) (dec (mod n 32))))
                    (edn/read-string (payload (+ marker call))) [11 22]]))
        wave (fn [w] (vec (for [i (range namespaces-per-wave) call (range calls-per-namespace)]
                                      (result (+ (* w 1000) (* i calls-per-namespace)) call))))]
    (into (into [(wave 0)] (map #(result 2000 %) (range calls-per-namespace))) (wave 1))))
(defn require-wave [wave] (str/join " " (for [i (range namespaces-per-wave)] (str "[wave" wave "_" i " :as w" i "]"))))
(defn wave-values [wave] (str/join " " (for [i (range namespaces-per-wave) call (range calls-per-namespace)] (str (if (= wave 0) "w" "r") i "/result" call))))
(defn fixture! [target c]
  (let [dir (fs/path target (name (:id c)))
        _ (fs/create-dirs dir)
        definitions (fn [marker] (str/join "\n" (for [call (range calls-per-namespace)]
                                   (if (< call deferred-calls-per-namespace)
                                     (str "(def result" call " (work " (+ (:work c) (mod call 2)) " " (payload (+ marker call)) " nil))")
                                     (str "(work " (+ (:work c) (mod call 2)) " " (payload (+ marker call)) " result" call ")")))))]
    (spit (str (fs/path dir "input.cljs")) "")
    (spit (str (fs/path dir "macros.cljs")) macro-source)
    (doseq [wave [0 1] i (range namespaces-per-wave)]
      (spit (str (fs/path dir (str "wave" wave "_" i ".cljs")))
            (str "(ns wave" wave "_" i " (:require " (when (= wave 1) "[reusegate5] ") "[macros :refer [work]]))\n" (definitions (+ (* wave 1000) (* i calls-per-namespace))) "\n")))
    ;; These ordinary require chains enforce phase boundaries at DRAIN_LAG.
    ;; They are excluded from the substantive namespace count.
    (doseq [prefix ["coldgate" "reusegate"] i (range drain-lag)]
      (spit (str (fs/path dir (str prefix i ".cljs")))
            (str "(ns " prefix i " (:require " (if (zero? i) (if (= prefix "coldgate") (require-wave 0) "[join]") (str "[" prefix (dec i) "]")) "))\n")))
    (spit (str (fs/path dir "join.cljs"))
          (str "(ns join (:require [coldgate5] " (require-wave 0) " [macros :refer [work]]))\n"
               (definitions 2000) "\n(def inputs [" (wave-values 0) "])\n"))
    (spit (str (fs/path dir "main.cljs"))
          (str "(ns main (:require [join :as j] " (str/join " " (for [i (range namespaces-per-wave)] (str "[wave1_" i " :as r" i "]"))) "))\n"
               "(js/console.log (pr-str [j/inputs " (str/join " " (map #(str "j/result" %) (range calls-per-namespace))) " " (wave-values 1) "]))\n"))
    (bench/describe c dir)))

(bench/cli *command-line-args* "expanded-benchmark" cases fixture! expected-output)
