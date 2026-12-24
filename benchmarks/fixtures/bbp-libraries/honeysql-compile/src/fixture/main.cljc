(ns fixture.main
  (:require [fixture.queries :refer [defquery]]))

#?(:cljs (enable-console-print!))

(defquery orders
  {:select [:o/id :c/display-name :o/total]
   :from [[:purchase-order :o]]
   :join [[:customer :c] [:= :c/id :o/customer-id]]
   :where [:and [:= :c/region :?region]
           [:in :o/status ["paid" "shipped"]]
           [:>= :o/total 125]]
   :order-by [[:o/total :desc]]
   :limit 12}
  {:params {:region "West"}})

(defquery sales
  {:select [:p/category [[:sum :li/quantity] :units]]
   :from [[:product :p]]
   :left-join [[:line-item :li] [:and [:= :p/id :li/product-id]
                                  [:= :li/store-id :?store]]]
   :where [:in :p/id [9 2 17]]
   :group-by [:p/category]
   :having [:> [:sum :li/quantity] 5]}
  {:params {:store 44} :quoted true :numbered true})

(defquery change-status
  {:update :purchase-order
   :set {:status :?next}
   :where [:and [:= :id :?id] [:= :status "pending"]]
   :returning [:id :status]}
  {:params {:id 31 :next "approved"}})

(prn orders)
(prn sales)
(prn change-status)
(println "HoneySQL 2.8.85 OK")
