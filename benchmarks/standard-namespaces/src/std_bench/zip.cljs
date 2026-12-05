(ns std-bench.zip
  (:require [clojure.zip :as z]))

(enable-console-print!)

(defn main []
  (let [loc (-> (z/vector-zip [1 [2 3] 4])
                z/down
                z/right
                z/down
                (z/replace 20))]
    (prn (z/root loc))))

main
