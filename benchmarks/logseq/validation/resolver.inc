(defmacro ^:private core-names [] (set (map str (c/keys (ns-publics 'cljs.core)))))
(defn- ns-qualify [env s]
  (let [n (:ns env)]
    (if-let [a (namespace s)]
      (symbol (str (get (:requires n) (symbol a) a)) (name s))
      (symbol (str (:name n)) (name s)))))

(def ^{:private true :arglists '([env s])} resolve-form
  (let [names (core-names)] ; Build the set once per resolver initialization.
    (fn [env s]
      (cond (namespace s) (ns-qualify env s)
            (c/or (= s '%) (contains? (:locals env) s)) s
            (get-in env [:ns :uses s]) (symbol (str (get-in env [:ns :uses s])) (name s))
            (contains? names (name s)) (symbol "cljs.core" (name s))
            :else (ns-qualify env s)))))
