(ns std-bench.datafy
  (:require [clojure.datafy :as d]))

(enable-console-print!)

(defn main []
  (let [a (atom {:k 1})
        df (d/datafy a)]
    (prn df (d/nav (first df) :k 1))))

main
