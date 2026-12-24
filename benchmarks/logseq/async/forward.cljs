(defmacro go [& body]
  `(cljs.core.async/go ~@body))

(defmacro go-loop [bindings & body]
  `(cljs.core.async/go-loop ~bindings ~@body))

(defmacro alt! [& clauses]
  `(cljs.core.async/alt! ~@clauses))
