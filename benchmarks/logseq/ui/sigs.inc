;; cljs.core/sigs for the sequence of signatures normalized by parse-sig.
(defn- component-sigs [decls]
  (seq
   (mapv (fn [decl]
           (when-not (and (seq? decl) (vector? (first decl)))
             (throw (js/Error. (str "Invalid component signature " (pr-str decl)))))
           (let [params (first decl)
                 params (if (= '&form (first params)) (subvec params 2) params)
                 body (next decl)]
             (if (and (map? (first body)) (next body))
               (with-meta params (conj (or (meta params) {}) (first body)))
               params)))
         decls)))
