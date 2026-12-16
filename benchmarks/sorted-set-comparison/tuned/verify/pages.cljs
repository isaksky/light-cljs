(ns verify.pages)
(defn populate [xs]
  (loop [s (sorted-set) i 0]
    (if (< i (alength xs))
      (recur (conj s (aget xs i)) (inc i))
      s)))
(defn hits [s qs n]
  (loop [i 0 acc 0]
    (if (< i n)
      (recur (inc i) (+ acc (get s (aget qs (bit-and i 4095)) -1)))
      acc)))
(defn remove-one [s qs n]
  (loop [i 0 acc 0]
    (if (< i n)
      (recur (inc i) (+ acc (count (disj s (aget qs (bit-and i 4095))))))
      acc)))
(aset js/globalThis "pagesOps" (array populate hits remove-one (fn [s] (into-array s))))
