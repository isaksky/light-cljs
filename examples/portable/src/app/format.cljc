(ns app.format
  "Compile-time half of a two-file namespace: macros and a :lcljs branch.")

(defn dialect-tag []
  #?(:clj "jvm"
     :lcljs "light-cljs"
     :cljs "cljs"))

#?(:clj
   (defmacro with-tag [label & body]
     `(app.format/join-line (dialect-tag) ~label (do ~@body)))
   :lcljs
   (defmacro with-tag [label & body]
     `(join-line (dialect-tag) ~label (do ~@body))))
