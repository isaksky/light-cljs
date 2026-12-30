(ns io.factorhouse.hsx.object
  (:refer-clojure :exclude [get set]))

;; HSX uses only two-argument get and ignores set and extend's results.
(defn get [obj k]
  (if (and (some? obj) (js/Reflect.has obj k))
    (aget obj k)
    js/undefined))

(defn set [obj k v]
  (aset obj k v)
  js/undefined)

;; The sources are object literals and serialized Clojure prop maps.
(defn extend [target source]
  (js/Object.assign target source)
  js/undefined)
