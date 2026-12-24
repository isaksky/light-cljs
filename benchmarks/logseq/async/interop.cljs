(ns clojure.core.async.interop
  (:require [cljs.core.async.interop :as interop]))

(def p->c interop/p->c)

(defmacro <p! [exp]
  `(cljs.core.async.interop/<p! ~exp))
