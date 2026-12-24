(ns logseq-port.exports)

;; Keep the namespace objects visible to the SDK and plugin host. Bind their
;; properties to live vars so profiling and reloading work in both directions.
(defonce ^:private published (js/Object.create nil))

(defn publish! [ns-name]
  (let [obj (reduce (fn [parent segment]
                      (let [k (munge segment)]
                        (or (aget parent k)
                            (aset parent k #js {}))))
                    js/globalThis (.split ns-name "."))]
    (aset published ns-name obj)
    obj))

(defn bind! [obj k getter setter]
  (js/Object.defineProperty obj (munge k)
    #js {:get getter :set setter :configurable true :enumerable true}))

;; The leak detector also profiles these two core functions. They need no
;; public browser namespace.
(let [obj (js/Object.create nil)]
  (aset published "cljs.core" obj)
  (bind! obj "reset!" (fn [] cljs.core/reset!) #(set! cljs.core/reset! %))
  (bind! obj "vreset!" (fn [] cljs.core/vreset!) #(set! cljs.core/vreset! %)))

(defn slot [id]
  (let [ns-name (namespace id)
        k (name id)
        obj (aget published ns-name)
        member (munge k)
        ;; A dev build exposes *all* application vars, keyed by unmunged name.
        ;; Check identity because the last client loaded owns __lightDev.
        roots (some-> (aget js/globalThis "__lightDev") (aget "roots"))
        qualified (str ns-name "/" k)]
    (cond
      (and roots (identical? bind! (aget roots "logseq-port.exports/bind!"))
           (js/Object.hasOwn roots qualified)) [roots qualified]
      (and obj (js/Object.hasOwn obj member)) [obj member])))

(defn lookup [id]
  (when-let [[obj k] (slot id)]
    (aget obj k)))
