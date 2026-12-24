(ns sci.core
  (:require ["logseq-sci-host" :as host]
            [logseq-sci.values :as values]))

(defn- to-host [x] (host/decode (values/encode x)))
(defn- from-host [x] (values/decode (host/encode x)))

(defn- js-dict [f m]
  (reduce-kv (fn [obj k v]
               (aset obj (str k) (f v))
               obj)
             (js/Object.create nil) (or m {})))

(defn- js-options [{:keys [namespaces bindings]}]
  ;; js-opts->cljs-opts always materializes a bindings map. SCI's init
  ;; replaces namespaces.user with it, so pass the user vars there.
  (let [vars (partial js-dict to-host)]
    (js-obj "bindings" (vars (or bindings (get namespaces 'user)))
            "namespaces" (js-dict vars (dissoc namespaces 'user))
            "classes" (js/Object.create nil))))

(defn eval-string
  ([s] (eval-string s nil))
  ([s opts]
   (from-host
    (if (every? #{:namespaces :bindings} (keys opts))
      (host/evalString s (js-options opts))
      ;; The JS convenience API selects only a subset of the options.
      (host/evalWithOptions s (to-host opts))))))

;; Contexts are opaque. Retain identity and the independent env atom of a fork.
(defn init [opts] (host/init (to-host opts)))
(defn fork [ctx] (host/fork ctx))
(defn eval-string* [ctx s] (from-host (host/evalInContext ctx s)))
