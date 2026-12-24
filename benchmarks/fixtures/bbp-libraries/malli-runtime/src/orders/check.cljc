(ns orders.check
  (:require [malli.core :as m]
            [malli.transform :as mt]))

(def line
  [:map {:closed true}
   [:sku string?]
   [:quantity [:int {:min 1}]]])

(def order
  (m/schema
   [:map
    [:id :int]
    [:rush {:optional true} :boolean]
    [:items [:vector {:min 1} line]]]))

(def valid? (m/validator order))
(def explain (m/explainer order))
(def decode (m/decoder order (mt/string-transformer)))

(def incoming
  {:id "42" :rush "false"
   :items [{:sku "A" :quantity "2"} {:sku "B" :quantity "3"}]})

(defn inspect-order [value]
  [(valid? value)
   (mapv (juxt :in :value :type) (:errors (explain value)))])

(let [accepted (decode incoming)
      rejected (decode (assoc-in incoming [:items 1 :quantity] "many"))
      result [accepted
              (valid? incoming)
              (inspect-order accepted)
              (nil? (explain accepted))
              (inspect-order (dissoc accepted :rush))
              (inspect-order rejected)
              (inspect-order (assoc-in accepted [:items 0 :quantity] 0))
              (inspect-order (update-in accepted [:items 1] dissoc :sku))
              (inspect-order (assoc-in accepted [:items 0 :extra] 7))
              (inspect-order (assoc accepted :items []))]]
  #?(:cljs (js/console.log (pr-str result))
     :clj (prn result)))
