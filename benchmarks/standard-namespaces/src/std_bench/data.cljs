(ns std-bench.data
  (:require [clojure.data :as data]))

(enable-console-print!)

(defn main []
  (prn (data/diff {:a 1 :b 2 :c [1 2]}
                  {:a 1 :b 3 :c [1 4]})))

main
