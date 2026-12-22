(ns demo.main
  (:require ["react" :as react]
            ["react-dom/client" :refer [createRoot]]))

(defonce clicks (atom 0))
(defonce root (createRoot (.appendChild js/document.body
                                        (.createElement js/document "main"))))

(defn ^:dev/after-load render []
  (.render root
    (react/createElement "button"
      (js-obj "onClick" (fn [_] (swap! clicks inc) (render)))
      (str "Clicks: " @clicks))))

(defn init []
  (render))
