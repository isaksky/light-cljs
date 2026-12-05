(ns std-bench.core-protocols
  (:require [clojure.core.protocols :as p]))

(enable-console-print!)

(defrecord Point [x y]
  p/Datafiable
  (datafy [_] {:x x :y y}))

(defn main []
  (prn (p/datafy (->Point 3 4))
       (p/nav {:x 3 :y 4} :x 3)))

main
