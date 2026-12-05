(ns std-bench.all-five
  (:require [clojure.core.protocols :as p]
            [clojure.data :as data]
            [clojure.datafy :as d]
            [clojure.math :as m]
            [clojure.zip :as z]))

(enable-console-print!)

(defrecord Item [v]
  p/Datafiable
  (datafy [_] {:v v}))

(defn main []
  (let [base (d/datafy (->Item (m/floor-div 7 2)))
        tree (-> (z/vector-zip [1 [2 (:v base)]])
                 z/down
                 z/right
                 z/down
                 (z/replace (m/sqrt 16))
                 z/root)
        df (data/diff tree [1 [4 9]])]
    (prn (d/nav base :v (:v base)) df)))

main
