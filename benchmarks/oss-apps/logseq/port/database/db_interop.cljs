(ns logseq-port.db-interop)

;; Match JS relational comparison, including arrays and mixed values.
(defn defaultCompare [a b]
  (js* "(~{} > ~{} ? 1 : ~{} < ~{} ? -1 : 0)" a b a b))

;; One identity domain for DB and Conn, with a random own property like
;; Closure's getUid. A value hash here would traverse the entire database.
(defonce ^:private uid-key
  (str "closure_uid_" (unsigned-bit-shift-right (* (js/Math.random) 1e9) 0)))
(defonce ^:private counter (atom 0))

(defn uid [obj]
  (or (and (js* "Object.prototype.hasOwnProperty.call(~{}, ~{})" obj uid-key)
           (aget obj uid-key))
      (aset obj uid-key (swap! counter inc))))

;; Both export paths are fixed public constructor names in browser builds.
(defn- child [obj part]
  (let [existing (aget obj part)]
    (if (js* "!!(~{} && ~{} !== Object.prototype[~{}])" existing existing part)
      existing
      (aset obj part (js-obj)))))

(defn export-symbol! [path ctor]
  (let [parts (.split path ".")
        parent (reduce child js/globalThis (butlast parts))]
    (aset parent (last parts) ctor)))
