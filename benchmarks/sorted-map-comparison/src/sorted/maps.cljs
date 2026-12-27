(ns sorted.maps)

(defn build [xs]
  (loop [i 0 m (sorted-map)]
    (if (< i (alength xs)) (recur (inc i) (assoc m (aget xs i) i)) m)))

(defn lookup [m xs]
  (loop [i 0 acc 0]
    (if (< i (alength xs))
      (recur (inc i) (+ acc (get m (aget xs i) -1))) acc)))

(defn update-all [m xs]
  (loop [i 0 m m]
    (if (< i (alength xs)) (recur (inc i) (assoc m (aget xs i) (inc i))) m)))

(defn remove-half [m xs]
  (loop [i 0 m m]
    (if (< i (alength xs)) (recur (+ i 2) (dissoc m (aget xs i))) m)))

(defn scan [m lo hi]
  (loop [s (subseq m >= lo <= hi) acc 0]
    (if s (recur (next s) (+ acc (val (first s)))) acc)))

(defn comparator-pages []
  (let [cmp (fn [a b] (- (quot b 10) (quot a 10)))
        m (loop [i 0 m (sorted-map-by cmp)]
            (if (< i 1100) (recur (inc i) (assoc m (* i 10) i)) m))
        changed (assoc m 5139 :new) e (find changed 5132)]
    [(key e) (val e) (get m 5135) (count changed)
     (count (dissoc changed 5131)) (key (first (subseq m >= 5138)))
     (key (first (rsubseq m <= 5138)))]))

(defn foreign-root []
  (let [node #js {:key 7 :val :given :left nil :right nil}
        m (cljs.core/PersistentTreeMap. compare node 9 nil 17)
        updated (assoc m 8 :added)]
    [(identical? node (.-tree m)) (identical? node (find m 7))
     (count m) (.-__hash m) (get m 7) (get updated 8) (count updated)
     (identical? m (dissoc m 8)) (get m 8)]))

(defn verify []
  (let [by-length (fn [a b] (- (.-length a) (.-length b)))
        m (sorted-map-by by-length "aa" [1] "bb" [2] "z" nil)
        e (find m "cc") old (seq m)
        added (assoc m "ccc" 3) removed (dissoc added "bb")
        t (.-tree m) rebuilt (cljs.core/PersistentTreeMap. by-length t 2 {:x 1} 77)]
    (pr-str [(key e) (val e) (map-entry? e) (identical? e (second old))
             (identical? m (assoc m "dd" [2])) (identical? m (dissoc m ""))
             (vec old) (vec (rseq added)) (vec removed) (vec (rsubseq added <= "xx"))
             (reduce-kv (fn [_ k _] (reduced k)) nil m)
             (identical? t (.-tree rebuilt)) (vec rebuilt) (meta rebuilt)
             (.-cnt rebuilt) (.-__hash rebuilt) (vec (assoc rebuilt "xyz" 7))
             (vec (sorted-map-by > 1 :a 3 :c 2 :b))
             (instance? cljs.core/PersistentTreeMapSeq old) (count old)
             (vec (cljs.core/PersistentTreeMapSeq. nil (.-stack old) true -1 nil))
             (vec (sorted-map :odd)) (comparator-pages) (foreign-root)])))

(defn main [& _]
  (aset js/globalThis "mapOps"
        (array build (fn [pairs] (apply sorted-map pairs)) lookup update-all remove-half
               (fn [m] (reduce-kv (fn [acc _ v] (+ acc v)) 0 m))
               scan count (fn [m k v] (assoc m k v)) verify
               (fn [m k] (get m k)) (fn [m k] (dissoc m k)) keyword
               (fn []
                 (let [m (sorted-map 1 :a 2 :b) e (find m 1)
                       wide (sorted-map 1 1 2 2 3 3 4 4 5 5 6 6 7 7)]
                   (pr-str [(key (.-tree m)) (identical? (.-tree m) e)
                            (identical? (find wide 1) (find (assoc wide 7 :changed) 1))]))))))
