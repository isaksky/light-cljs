(ns app.format
  "Runtime half of the two-file namespace app.format.")

(defn join-line [tag label value]
  (str "[" tag "] " label ": " value))
