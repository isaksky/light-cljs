(ns sorted.probe
  (:require [me.tonsky.persistent-sorted-set :as pss]))

(defn build [empty-set xs]
  (loop [i 0 s empty-set]
    (if (< i (alength xs))
      (recur (inc i) (conj s (aget xs i)))
      s)))

(defn remove-half [s xs]
  (loop [i 0 out s]
    (if (< i (alength xs))
      (recur (+ i 2) (disj out (aget xs i)))
      out)))

(defn lookups [s xs]
  (loop [i 0 acc 0]
    (if (< i (alength xs))
      (recur (inc i) (+ acc (get s (aget xs i) -1)))
      acc)))

(defn walks [s]
  (loop [items (seq s) acc 0]
    (if items
      (recur (next items) (+ acc (first items)))
      acc)))

(defn seeks [s xs library?]
  (loop [i 0 acc 0]
    (if (< i (alength xs))
      (let [k (aget xs i)
            items (if library? (pss/slice s k nil) (subseq s >= k))]
        (recur (+ i 16) (+ acc (first items))))
      acc)))

(defn main [& _]
  (aset js/globalThis "sortedOps"
        (array (fn [xs] (build (sorted-set) xs))
               (fn [xs] (build (pss/sorted-set) xs))
               (fn [xs] (apply sorted-set xs))
               (fn [xs] (apply pss/sorted-set xs))
               remove-half lookups walks seeks
               (fn [s] (reduce + 0 s))
               (fn [s] (count s))
               (fn [s] (into-array s)))))
