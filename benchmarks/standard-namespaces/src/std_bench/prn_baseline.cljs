(ns std-bench.prn-baseline)

(enable-console-print!)

(defn main []
  (prn {:a 1 :b [1 2 3]}))
