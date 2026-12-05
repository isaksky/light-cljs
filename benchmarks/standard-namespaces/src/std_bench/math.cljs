(ns std-bench.math
  (:require [clojure.math :as m]))

(enable-console-print!)

(defn main []
  (prn (m/sqrt 9) (m/floor-div 7 2)))

main
