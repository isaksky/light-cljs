(ns verify.history)
(defn start [xs]
  (loop [i 0 s (sorted-set)]
    (if (< i (alength xs))
      (recur (inc i) (conj s (aget xs i)))
      s)))
(defn churn [s xs versions]
  (loop [i 0 v s]
    (if (< i (alength versions))
      (let [x (aget xs i)
            w (conj (disj v x) (inc x))]
        (aset versions i w)
        (recur (inc i) w))
      v)))
(defn checksum [s] (reduce + 0 s))
(aset js/globalThis "historyOps" (array start churn checksum))
