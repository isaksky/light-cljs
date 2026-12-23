(defn- shuffle-array! [a]
  (loop [i (dec (alength a))]
    (when (pos? i)
      (let [j (js/Math.floor (* (js/Math.random) (inc i)))
            tmp (aget a i)]
        (aset a i (aget a j))
        (aset a j tmp)
        (recur (dec i)))))
  a)
