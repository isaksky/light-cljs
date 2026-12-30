;; One posted task per callback, as in the modern browser branch of
;; goog.async.nextTick. RFX always passes just a callback.
#?(:cljs
   (defn- make-scheduler []
     (cond
       (fn? (.-setImmediate js/globalThis))
       (fn [cb] (js/setImmediate cb) nil)

       (fn? (.-MessageChannel js/globalThis))
       (let [channel (js/MessageChannel.)
             pending (array)]
         (set! (.-onmessage (.-port1 channel))
               (fn [_] (when (pos? (alength pending)) ((.shift pending)))))
         (fn [cb]
           (.push pending cb)
           (.postMessage (.-port2 channel) 0)))

       :else
       (fn [cb] (js/setTimeout cb 0) nil))))

#?(:cljs (defonce ^:private scheduler (delay (make-scheduler))))
