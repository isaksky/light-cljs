(ns demo.counter
  (:require [demo.macros :refer [def-el with-timing]]))

(def-el div :div)
(def-el button :button)
(def-el span :span)

(defonce state (atom {:count 0 :history [0]}))

(defn render! [root {:keys [count history]}]
  (set! (.-innerHTML root) "")
  (.appendChild
   root
   (div {:class "counter-widget"}
        (div {:class "counter-row"}
             (button {:class "btn" :on-click #(swap! state (fn [s] (-> s (update :count dec) (update :history conj (dec (:count s))))))} "−")
             (span {:class "counter-value"} (str count))
             (button {:class "btn" :on-click #(swap! state (fn [s] (-> s (update :count inc) (update :history conj (inc (:count s))))))} "+")
             (button {:class "btn secondary" :on-click #(reset! state {:count 0 :history [0]})} "Reset"))
        (div {:class "counter-history"}
             (str "History (persistent vector): " (pr-str history))))))

(defn mount! [element-id]
  (when-let [root (.getElementById js/document element-id)]
    (let [{:keys [ms]} (with-timing (render! root @state))]
      (add-watch state ::render (fn [_ _ _ next-state] (render! root next-state)))
      (when-let [status (.getElementById js/document "mount-status")]
        (set! (.-textContent status) (str "Mounted from examples/counter.cljs in " ms " ms"))))))
