(ns std-bench.prn)

(enable-console-print!)

(defn main []
  (prn {:a 1 :b [1 2 3]}))

main
