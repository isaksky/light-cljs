(ns demo.macros)

;; Real ClojureScript macros compiled and expanded in the browser's JS engine.
(defmacro with-timing
  "Evaluate body and return {:value result :ms elapsed}."
  [& body]
  `(let [start# (js/performance.now)
         value# (do ~@body)
         elapsed# (- (js/performance.now) start#)]
     {:value value#
      :ms (.toFixed elapsed# 2)}))

(defmacro def-el
  "Define a tiny DOM element builder function."
  [fn-name tag]
  `(defn ~fn-name
     ([text#] (~fn-name {} text#))
     ([attrs# & children#]
      (let [el# (.createElement js/document ~(name tag))]
        (doseq [[k# v#] attrs#]
          (if (= k# :on-click)
            (.addEventListener el# "click" v#)
            (.setAttribute el# (name k#) (str v#))))
        (doseq [child# children#]
          (when (some? child#)
            (.appendChild el#
                          (if (string? child#)
                            (.createTextNode js/document child#)
                            child#))))
        el#))))
