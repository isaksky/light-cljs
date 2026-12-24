(ns fixture.main
  (:require [honey.sql :as sql]))

#?(:cljs (enable-console-print!))

(def orders
  {:select [:o/id :c/display-name :o/total]
   :from [[:purchase-order :o]]
   :join [[:customer :c] [:= :c/id :o/customer-id]]
   :where [:and [:= :c/region :?region]
           [:in :o/status ["paid" "shipped"]]
           [:>= :o/total 125]]
   :order-by [[:o/total :desc]]
   :limit 12})

(def sales
  {:select [:p/category [[:sum :li/quantity] :units]]
   :from [[:product :p]]
   :left-join [[:line-item :li] [:and [:= :p/id :li/product-id]
                                 [:= :li/store-id :?store]]]
   :where [:in :p/id [9 2 17]]
   :group-by [:p/category]
   :having [:> [:sum :li/quantity] 5]})

(def change-status
  {:update :purchase-order
   :set {:status :?next}
   :where [:and [:= :id :?id] [:= :status "pending"]]
   :returning [:id :status]})

(defn check [query opts expected]
  (let [actual (sql/format query opts)]
    (when-not (= expected actual)
      (throw (ex-info (str "Expected " (pr-str expected) ", got " (pr-str actual))
                      {:query query :opts opts})))
    (prn actual)))

(check orders {:params {:region "West"}}
       [(str "SELECT o.id, c.display_name, o.total FROM purchase_order AS o "
             "INNER JOIN customer AS c ON c.id = o.customer_id "
             "WHERE (c.region = ?) AND (o.status IN (?, ?)) AND (o.total >= ?) "
             "ORDER BY o.total DESC LIMIT ?")
        "West" "paid" "shipped" 125 12])

(check sales {:params {:store 44} :quoted true :numbered true}
       [(str "SELECT \"p\".\"category\", SUM(\"li\".\"quantity\") AS \"units\" FROM \"product\" AS \"p\" "
             "LEFT JOIN \"line-item\" AS \"li\" ON (\"p\".\"id\" = \"li\".\"product-id\") "
             "AND (\"li\".\"store-id\" = $1) WHERE \"p\".\"id\" IN ($2, $3, $4) "
             "GROUP BY \"p\".\"category\" HAVING SUM(\"li\".\"quantity\") > $5")
        44 9 2 17 5])

(check change-status {:params {:id 31 :next "approved"}}
       ["UPDATE purchase_order SET status = ? WHERE (id = ?) AND (status = ?) RETURNING id, status"
        "approved" 31 "pending"])

(println "HoneySQL 2.8.85 OK")
