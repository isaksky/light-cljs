(ns orders.check
  (:require [malli.core :as m]
            [malli.transform :as mt]))

;; Check a literal order template at expansion time. Schema instances and
;; functions stay in the macro. Only data reaches the application.
(defmacro order-template [raw]
  (let [line [:map {:closed true}
              [:sku string?]
              [:quantity [:int {:min 1}]]]
        order (m/schema [:map
                         [:id :int]
                         [:rush {:optional true} :boolean]
                         [:items [:vector {:min 1} line]]])
        decode (m/decoder order (mt/string-transformer))
        value (decode raw)]
    (if (m/validate order value)
      [:ok value]
      [:errors (mapv (juxt :in :value :type) (:errors (m/explain order value)))])))

(def templates
  [(order-template {:id "42" :rush "false"
                    :items [{:sku "A" :quantity "2"} {:sku "B" :quantity "3"}]})
   (order-template {:id "43" :items [{:sku "C" :quantity "1"}]})
   (order-template {:id "44" :items [{:sku "A" :quantity "2"} {:sku "B" :quantity "many"}]})
   (order-template {:id "45" :items [{:sku "A" :quantity "0"}]})
   (order-template {:id "46" :items [{:sku "A" :quantity "2"} {:quantity "3"}]})
   (order-template {:id "47" :items [{:sku "A" :quantity "2" :extra 7}]})
   (order-template {:id "48" :items []})])

#?(:cljs (js/console.log (pr-str templates))
   :clj (prn templates))
