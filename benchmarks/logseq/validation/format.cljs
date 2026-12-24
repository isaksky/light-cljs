(ns logseq-port.reader-format)

(defn- number-field [value kind flags width precision]
  (let [float? (= kind "f")
        v (if float? value (js/parseInt value 10))
        p (if float? precision 0)
        sign (cond (< (js/Number v) 0) "-"
                   (.includes flags "+") "+"
                   (.includes flags " ") " "
                   :else "")
        digits (if (nil? p) (.toString v) (.toFixed (js/parseFloat v) p))
        s (if (>= (js/Number v) 0) (str sign digits) digits)]
    (if (or (nil? width) (>= (count s) width))
      s
      (let [a (js/Math.abs (js/Number v))
            body (if (nil? p) (.toString a) (.toFixed a p))
            n (- width (count body) (count sign))]
        (if (.includes flags "-")
          (str sign body (.repeat " " n))
          (str sign (.repeat (if (.includes flags "0") "0" " ") n) body))))))

(defn format [template & args]
  (when (undefined? template)
    (throw (js/Error. "[goog.string.format] Template required")))
  (let [values (to-array args)]
    (.replace template (js/RegExp. "%([0 +\\-]*)([0-9]+)?(?:\\.([0-9]+))?([%sfdiu])" "g")
              (fn [_ flags width precision kind _offset _input]
                (if (= kind "%")
                  "%"
                  (let [v (.shift values)]
                    (when (undefined? v)
                      (throw (js/Error. "[goog.string.format] Not enough arguments")))
                    (if (= kind "s")
                      (if (or (nil? width) (>= (.-length v) width))
                        v
                        (let [pad (.repeat " " (- width (.-length v)))]
                          (if (.includes flags "-") (str v pad) (str pad v))))
                      (number-field v kind flags width precision))))))))
