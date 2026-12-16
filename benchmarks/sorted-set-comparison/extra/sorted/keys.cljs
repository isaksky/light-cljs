(ns sorted.keys
  (:require [me.tonsky.persistent-sorted-set :as pss]))

(defn populate [empty-set xs]
  (loop [i 0 s empty-set]
    (if (< i (alength xs))
      (recur (inc i) (conj s (aget xs i)))
      s)))

(defn matches [s xs]
  (loop [i 0 acc 0]
    (if (< i (alength xs))
      (let [x (aget xs i)]
        (recur (inc i) (if (identical? (get s x) x) (inc acc) acc)))
      acc)))

(defn numeric [a b] (- a b))
(defn by-id [a b] (- (aget a "id") (aget b "id")))

(defn main [& _]
  (aset js/globalThis "keyOps"
        (array (fn [xs] (populate (sorted-set) xs))
               (fn [xs] (populate (pss/sorted-set) xs))
               (fn [xs] (populate (sorted-set-by numeric) xs))
               (fn [xs] (populate (pss/sorted-set-by numeric) xs))
               (fn [xs] (populate (sorted-set-by by-id) xs))
               (fn [xs] (populate (pss/sorted-set-by by-id) xs))
               matches)))
