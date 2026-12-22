(ns persistent-edits.no-edits
  "Canary program with no eligible persistent collection edits, used to verify
  that edit-fusion runtime helpers are sliced out when unused.")

(defn main [& args]
  (let [n (if (seq args) (js/parseInt (first args) 10) 10)
        m {:a 1 :b 2 :c 3}]
    (js/console.log (+ (:a m) (:b m) (:c m) n))))
