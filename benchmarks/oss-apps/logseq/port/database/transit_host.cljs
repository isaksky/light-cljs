(ns logseq-port.transit-host
  (:refer-clojure :exclude [uuid hash])
  (:require ["transit-js" :default transit]))

;; Public CommonJS exports from transit-js 0.8.874. These are the same
;; functions provided through the Closure namespaces in the Maven source.
(def reader (.-reader transit))
(def writer (.-writer transit))
(def tagged (.-tagged transit))
(def hash (.-hash transit))
(def integer (.-integer transit))
(def isInteger (.-isInteger transit))
(def bigInt (.-bigInt transit))
(def isBigInt (.-isBigInt transit))
(def bigDec (.-bigDec transit))
(def isBigDec (.-isBigDec transit))
(def uuid (.-uuid transit))
(def isUUID (.-isUUID transit))
(def uri (.-uri transit))
(def isURI (.-isURI transit))
(def binary (.-binary transit))
(def isBinary (.-isBinary transit))
(def quoted (.-quoted transit))
(def isQuoted (.-isQuoted transit))
(def link (.-link transit))
(def isLink (.-isLink transit))
(def isTaggedValue (.-isTaggedValue transit))

;; This package exports factories but keeps the constructors private.
;; Take the actual constructors so extend-type reaches the same prototypes.
(def TransitUUID (.-constructor (uuid "00000000-0000-0000-0000-000000000000")))
(def TaggedValue (.-constructor (tagged "tag" nil)))
(def Long (.-constructor (integer "9007199254740992")))

;; light-cljs keys and vals share a prototype that inherits the Object
;; constructor. Preserve ordinary object handlers on the same dispatch key.
(def ^:private projection-proto (js/Object.getPrototypeOf (keys {:k nil})))
(defn projection-handler [list-handler object-handler]
  (let [handler (fn [v]
                  (if (js* "Object.prototype.isPrototypeOf.call(~{}, ~{})" projection-proto v)
                    list-handler
                    object-handler))]
    (reify
      Object
      (tag [_ v] (.tag (handler v) v))
      (rep [_ v] (.rep (handler v) v))
      (stringRep [_ v h] (.stringRep (handler v) v h)))))
