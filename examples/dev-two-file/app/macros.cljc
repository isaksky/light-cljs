(ns app.macros
  "Compile-time half of a two-file namespace: macros and a shared helper.")

(defn tag
  "Prefix rendered labels with a tag from the compile-time half."
  []
  #?(:lcljs "lcljs"
     :cljs "cljs"))

(defmacro labeled
  "Format `label` and `body` using the runtime half's `bracket` helper."
  [label & body]
  `(str (tag) "/" ~label ": " (bracket (str ~@body))))
