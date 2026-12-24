(ns logseq-sci.values)

;; Compile this file once on each side. Only native arrays, primitives, JS
;; objects and JS callbacks cross between the two runtimes.
(declare encode decode)

(defn- send-seq [xs]
  (fn []
    (when-let [s (seq xs)]
      (array (encode (first s)) (send-seq (rest s))))))

(defn- receive-seq [pull]
  (lazy-seq
   (when-let [pair (pull)]
     (cons (decode (aget pair 0)) (receive-seq (aget pair 1))))))

(defn- send-fn [f]
  (fn [args]
    (encode (apply f (map decode args)))))

(defn- receive-fn [invoke]
  (fn [& args]
    (decode (invoke (to-array (map encode args))))))

(defn- packet [tag data x]
  (array tag data (when-let [m (meta x)] (encode m))))

;; Logseq's Entity extension implements IMap and IEncodeJS. Walking it as
;; plain data would eagerly follow graph references and lose computed attrs.
#?(:lcljs
   (defn- send-map [x]
     (array "live-map" x
            (send-fn
             (fn [op & args]
               (case op
                 "get" (apply get x args)
                 "invoke" (apply x args)
                 "hash" (hash x)
                 "equiv" (= x (first args))
                 "contains" (contains? x (first args))
                 "assoc" (apply assoc x args)
                 "dissoc" (apply dissoc x args)
                 "conj" (conj x (first args))
                 "count" (count x)
                 "seq" (seq x)
                 "print" (pr-str x))))))
   :cljs
   (deftype LiveMap [origin request]
     ILookup
     (-lookup [_ k] (request "get" k))
     (-lookup [_ k fallback] (request "get" k fallback))
     IFn
     (-invoke [_ k] (request "invoke" k))
     (-invoke [_ k fallback] (request "invoke" k fallback))
     IEquiv
     (-equiv [_ other] (and (instance? LiveMap other) (request "equiv" other)))
     IHash
     (-hash [_] (request "hash"))
     IAssociative
     (-contains-key? [_ k] (request "contains" k))
     (-assoc [_ k v] (request "assoc" k v))
     IMap
     (-dissoc [_ k] (request "dissoc" k))
     ICollection
     (-conj [_ v] (request "conj" v))
     ICounted
     (-count [_] (request "count"))
     ISeqable
     (-seq [_] (seq (request "seq")))
     IPrintWithWriter
     (-pr-writer [_ writer _opts] (-write writer (request "print")))))


(defn encode [x]
  (cond
    (keyword? x) (array "keyword" (namespace x) (name x))
    (symbol? x) (packet "symbol" (array (namespace x) (name x)) x)
    (uuid? x) (array "uuid" (str x))
    (map-entry? x) (array "entry" (encode (key x)) (encode (val x)))
    (vector? x) (packet "vector" (to-array (map encode x)) x)
    (set? x) (packet "set" (to-array (map encode x)) x)
    #?@(:lcljs [(and (map? x) (ifn? x) (satisfies? IEncodeJS x)) (send-map x)]
        :cljs [(instance? LiveMap x) (array "raw" (.-origin x))])
    (map? x) (packet "map" (to-array (map (fn [[k v]] (array (encode k) (encode v))) x)) x)
    (fn? x) (packet "fn" (send-fn x) x)
    (and (list? x) (counted? x)) (packet "list" (to-array (map encode x)) x)
    (sequential? x) (packet "seq" (send-seq x) x)
    :else (array "raw" x)))

(defn decode [p]
  (let [tag (aget p 0)
        data (aget p 1)]
    (case tag
      "raw" data
      "keyword" (keyword data (aget p 2))
      "uuid" (uuid data)
      "entry" (first {(decode data) (decode (aget p 2))})
      #?@(:lcljs [] :cljs ["live-map" (LiveMap. data (receive-fn (aget p 2)))])
      (let [x (case tag
                "symbol" (symbol (aget data 0) (aget data 1))
                "vector" (mapv decode data)
                "set" (into #{} (map decode data))
                "map" (reduce (fn [m pair]
                                (assoc m (decode (aget pair 0)) (decode (aget pair 1))))
                              {} data)
                "fn" (receive-fn data)
                "list" (apply list (map decode data))
                "seq" (receive-seq data)
                (throw (js/Error. (str "Unknown SCI value tag " tag))))]
        (if-let [m (aget p 2)] (with-meta x (decode m)) x)))))
