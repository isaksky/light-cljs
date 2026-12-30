(defn- next-tick [f]
  (if (and (exists? js/queueMicrotask) (fn? js/queueMicrotask))
    (js/queueMicrotask f)
    (if (exists? js/Promise)
      (.then (.resolve js/Promise nil) f)
      (js/setTimeout f 0))))
