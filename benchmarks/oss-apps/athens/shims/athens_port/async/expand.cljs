;; The AOT macro host has no analyzer macroexpand-1. Lower the binding and
;; control forms that surround parking operations before building IOC blocks.
(defn- resolve-op [env locals s]
  (when (and (symbol? s) (not (contains? locals s)) (not (contains? (:locals env) s)))
    (let [ns-env (:ns env)
          ctx (:light-cljs/reader-context env)
          n (name s)
          [target op]
          (if-let [q (namespace s)]
            [(get (:requires ns-env) (symbol q) q) n]
            (or (some (fn [[local target original]]
                        (when (= n local) [target original]))
                      (:refers ctx))
                [(or (get (:uses ns-env) s)
                     (when (some #{n} (:excludes ctx)) (:name ns-env))) n]))
          q (when target (name target))]
      (cond
        (or (nil? q) (= q "clojure.core") (= q "cljs.core")) (symbol nil op)
        (= q "clojure.core.async") (symbol "cljs.core.async" op)
        :else (symbol q op)))))

(defn- bind-pair [[pattern init]]
  (cond
    (symbol? pattern) [pattern init]

    (vector? pattern)
    (let [v (gensym "vec__")
          items (take-while #(not= :as %) pattern)
          tail (drop (count items) pattern)]
      (when (or (some #{'&} items)
                (not (every? symbol? items))
                (and (seq tail) (not (and (= 2 (count tail)) (symbol? (second tail))))))
        (throw (ex-info "Unsupported vector binding in go" {:pattern pattern})))
      (concat [v init]
              (mapcat (fn [i x] [x (list 'cljs.core/nth v i nil)]) (range (count items)) items)
              (when (seq tail) [(second tail) v])))

    (and (map? pattern) (every? #{:keys :as} (keys pattern))
         (every? simple-symbol? (:keys pattern)))
    (let [m (gensym "map__")]
      (concat [m init m `(if (cljs.core/seq? ~m)
                           (cljs.core/seq-to-map-for-destructuring ~m) ~m)]
              (when-let [a (:as pattern)] [a m])
              (mapcat (fn [x] [x (list 'cljs.core/get m (keyword x))]) (:keys pattern))))

    :else (throw (ex-info "Unsupported binding in go" {:pattern pattern}))))

(defn- expand-loop [bindings body]
  (cond
    (every? symbol? (take-nth 2 bindings)) (list* 'loop* bindings body)
    (= 2 (count bindings))
    (let [v (gensym "loop_")]
      (list 'loop* [v (second bindings)]
            (list* 'cljs.core/let [(first bindings) v] body)))
    :else (throw (ex-info "Unsupported loop bindings in go" {:bindings bindings}))))

(defn- short-circuit [op args]
  (if (seq args)
    (reduce (fn [result x]
              (let [v (gensym "logic_")]
                (list 'let* [v x] (if (= op 'or)
                                    (list 'if v v result)
                                    (list 'if v result v)))))
            (last args) (reverse (butlast args)))
    (when (= op 'and) true)))

(defn- expand-iteration [op bindings body]
  (when-not (and (vector? bindings) (= 2 (count bindings)))
    (throw (ex-info "Expected one binding in go iteration" {:bindings bindings})))
  (let [[x xs] bindings]
    (if (= op 'dotimes)
      `(cljs.core/let [limit# ~xs]
         (cljs.core/loop [~x 0]
           (cljs.core/when (cljs.core/< ~x limit#)
             ~@body
             (recur (cljs.core/inc ~x)))))
      `(cljs.core/loop [s# (cljs.core/seq ~xs)]
         (cljs.core/when s#
           (cljs.core/let [~x (cljs.core/first s#)] ~@body)
           (recur (cljs.core/next s#)))))))

(defn- expand-control [env op form]
  (let [[s x & body] form
        args (next form)
        n (name s)]
    (when (and (contains? '#{let loop} op) (not (and (vector? x) (even? (count x)))))
      (throw (ex-info "Expected binding pairs in go" {:form form})))
    (cond
      (= op 'let) (list* 'let* (vec (mapcat bind-pair (partition 2 x))) body)
      (= op 'loop) (expand-loop x body)
      (or (= op 'and) (= op 'or)) (short-circuit op args)
      (= op 'when) (list 'if x (cons 'do body) nil)
      (= op 'when-not) (list 'if x nil (cons 'do body))
      (= op 'when-let)
      `(cljs.core/let [v# ~(second x)]
         (if v# (cljs.core/let [~(first x) v#] ~@body) nil))
      (= op 'if-some)
      `(cljs.core/let [v# ~(second x)]
         (if (cljs.core/nil? v#) ~(second body)
             (cljs.core/let [~(first x) v#] ~(first body))))
      (= op 'cond)
      (when (seq args)
        (when-not (seq body) (throw (js/Error. "Unpaired cond test in go")))
        (list 'if x (first body) (cons 'cljs.core/cond (next body))))
      (= op 'condp)
      (let [[pred expr & clauses] args
            gpred (gensym "pred__")
            gexpr (gensym "expr__")
            emit (fn emit [cs]
                   (cond
                     (empty? cs) `(throw (js/Error. (cljs.core/str "No matching clause: " ~gexpr)))
                     (= 1 (count cs)) (first cs)
                     :else `(if (~gpred ~(first cs) ~gexpr)
                              ~(second cs)
                              ~(emit (nnext cs)))))]
        `(cljs.core/let [~gpred ~pred ~gexpr ~expr] ~(emit clauses)))
      (= op '..)
      (reduce (fn [acc step] (list '. acc step)) x body)
      (= op '->)
      (reduce (fn [v step]
                (if (seq? step)
                  (with-meta (list* (first step) v (next step)) (meta step))
                  (list step v))) x body)
      (or (= op 'dotimes) (= op 'doseq)) (expand-iteration op x body)
      (= op 'assert)
      `(cljs.core/when cljs.core/*assert*
         (cljs.core/when-not ~x
           (throw (js/Error. ~(if (seq body)
                                `(cljs.core/str "Assert failed: " ~(first body) "\n" ~(pr-str x))
                                (str "Assert failed: " (pr-str x)))))))

      (and (nil? (namespace s)) (str/starts-with? n ".") (not= n ".."))
      (list* '. x (symbol nil (subs n 1)) body)
      (and (str/ends-with? n ".") (not= n ".."))
      (list* 'new (symbol (namespace s) (subs n 0 (dec (count n)))) args)

      (contains? '#{cljs.core.async/alt! cljs.core.async.macros/alt!} op)
      (do-alt 'cljs.core.async/alts! args)
      (contains? '#{cljs.core.async.interop/<p! clojure.core.async.interop/<p!} op)
      (expand-promise x)

      (contains? '#{aget aset alength make-array array js-obj} op) form
      (= :macro (build/classify env s))
      (throw (ex-info "cljs.core.async/go cannot expand unsupported macro inside go block" {:macro s :form form}))
      :else form)))

;; Let the caller compile function bodies and nested go blocks in their
;; own scope. Restore lexical names from IOC locals in a stable order.
(defn- capture-locals [form]
  (gen-plan
   [locals (get-binding :locals)
    ks (fn [p] [(vec (sort-by str (keys locals))) p])
    id (add-instruction (->Fn (list form) ks (mapv locals ks)))]
   id))

(defmethod sexpr-to-ssa 'fn* [form] (capture-locals form))
(defmethod sexpr-to-ssa 'fn [form] (capture-locals form))

(defn- list-plan [env locals terminators form]
  (let [op (resolve-op env locals (first form))]
    (cond
      (nil? op) (default-sexpr form)
      (is-special? op) (sexpr-to-ssa (cons op (rest form)))
      (contains? terminators op) (terminate-custom (next form) (get terminators op))
      (contains? '#{cljs.core.async/go cljs.core.async/go-loop
                    cljs.core.async.macros/go cljs.core.async.macros/go-loop} op)
      (capture-locals form)
      :else (let [expanded (expand-control env op form)]
              (if (= expanded form)
                (default-sexpr form)
                (item-to-ssa expanded))))))

(defmethod -item-to-ssa :list [form]
  (gen-plan
   [env (get-binding :env)
    locals (get-binding :locals)
    terminators (get-binding :terminators)
    id (list-plan env locals terminators form)]
   id))

(defmethod -item-to-ssa :js-array [x]
  (-item-to-ssa `(cljs.core/array ~@(vec x))))

(defmethod -item-to-ssa :js-object [x]
  (-item-to-ssa `(cljs.core/js-obj ~@(mapcat (fn [k] [k (aget x k)]) (js-keys x)))))
