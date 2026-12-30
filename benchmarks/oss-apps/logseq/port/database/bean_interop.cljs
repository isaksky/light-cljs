(ns logseq-port.bean-interop)

;; Match Closure's inherited enumerable keys and distinguish a missing
;; property from a present property whose value is undefined.
(defn lookup [obj key fallback]
  (if (js* "(~{} !== null && ~{} in ~{})" obj key obj)
    (aget obj key)
    fallback))

(defn for-each [obj f]
  (js* "((o, fn) => { for (const k in o) fn(o[k], k, o); })(~{}, ~{})" obj f))

(defn copy-object [obj]
  (let [result #js {}]
    (for-each obj (fn [v k _] (aset result k v)))
    result))

(deftype EntryIterator [^:mutable entries]
  Object
  (next [_]
    (if (nil? entries)
      #js {:done true :value nil}
      (let [[k v] (first entries)]
        (set! entries (next entries))
        #js {:done false :value #js [k v]}))))
