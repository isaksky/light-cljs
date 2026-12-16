(ns reader-typed-results
  (:require [cljs.reader :as reader]
            [clojure.edn :as edn]))

(defprotocol Payload
  (payload [this]))

(defrecord R [value]
  Payload (payload [_] value))

(def effects (atom []))

(deftype T [value]
  Payload (payload [_] value)
  ISeqable (-seq [_] (swap! effects conj :seq) nil)
  IMeta (-meta [_] (swap! effects conj :meta) nil))

(defn rejection [read-value]
  (try (read-value) :accepted
       (catch js/Error e [(.-category e) (.-source e) (.-line e) (.-column e)])))

(reader/register-tag-parser! 'demo/rec ->R)
(reader/register-tag-parser! 'demo/type ->T)
(reader/register-tag-parser! 'demo/wrap vector)
(reader/register-default-tag-parser! (fn [tag value] (->T [tag value])))

(let [record (reader/read-string "#demo/rec {:a 1}")
      typed (reader/read (reader/string-push-back-reader "#demo/type [2]"))
      deferred (lazy-seq (swap! effects conj :lazy) [3])
      saved-record (->R deferred)
      saved-type (->T deferred)
      opts {:readers {'demo/rec (constantly saved-record)
                      'demo/type (constantly saved-type)}}
      input "[#demo/rec nil {:typed #demo/wrap #demo/type nil}]"
      [string-record string-nested] (reader/read-string opts input)
      [stream-record stream-nested] (reader/read opts (reader/string-push-back-reader input))
      stream-default (reader/read (reader/string-push-back-reader "[#other/stream 4]"))
      string-default (reader/read-string {:default (fn [tag value] (->R [tag value]))} "#other/string 5")
      plain (js* "({get constructor() { throw new Error('constructor getter'); }, get cljs$lang$kind$$LKEY() { throw new Error('kind getter'); }})")
      forged (js* "({__proto__: {cljs$lang$kind$$LKEY: 64}})")
      getter-meta (js* "Object.defineProperty(~{value}, 'meta$LKEY', {get() { throw new Error('metadata getter'); }})" (vector 1))
      deep (loop [n 32 value saved-type] (if (zero? n) value (recur (dec n) [value])))
      realizations (atom 0)
      iterate-result (fn [_] (iterate (fn [n] (swap! realizations inc) (inc n)) 1))
      ;; The leading Cons lets cycle take the source's seq without forcing its tail.
      cycle-result (fn [_] (cycle (cons 1 (lazy-seq (swap! realizations inc) [2]))))]
  (pr-str
    [(and (instance? R record) (record? record) (= {:a 1} (:value record) (payload record)))
     (and (instance? T typed) (= [2] (.-value typed) (payload typed)))
     (identical? saved-record string-record)
     (identical? saved-record stream-record)
     (identical? saved-type (first (:typed string-nested)))
     (identical? saved-type (first (:typed stream-nested)))
     (identical? deferred (payload string-record))
     (identical? deferred (payload (first (:typed stream-nested))))
     (and (instance? T (first stream-default)) (= ['other/stream 4] (payload (first stream-default))))
     (and (instance? R string-default) (= ['other/string 5] (payload string-default)))
     (rejection #(edn/read-string opts "#demo/rec nil"))
     (rejection #(edn/read opts (reader/string-push-back-reader "\n#demo/type nil" "strict.edn")))
     (rejection #(reader/read-string {:readers {'demo/bad (constantly [plain])}} "#demo/bad nil"))
     (rejection #(reader/read-string {:readers {'demo/bad (constantly deferred)}} "#demo/bad nil"))
     (rejection #(reader/read-string {:readers {'demo/bad (constantly (cons saved-type deferred))}} "#demo/bad nil"))
     (rejection #(reader/read-string {:readers {'demo/bad (constantly forged)}} "#demo/bad nil"))
     (rejection #(reader/read-string {:readers {'demo/bad (constantly getter-meta)}} "#demo/bad nil"))
     (rejection #(reader/read-string {:readers {'demo/bad (constantly (with-meta [1] {:host plain}))}} "#demo/bad nil"))
     (rejection #(reader/read-string {:readers {'demo/bad (constantly deep)}} "#demo/bad nil"))
     (identical? saved-type (first (reader/read-string {:readers {'demo/type (constantly (list saved-type))}} "#demo/type nil")))
     (mapv (fn [[kind handler]]
             [kind
              (rejection #(reader/read-string {:readers {'demo/bad handler}} "#demo/bad nil"))
              @realizations
              (rejection #(reader/read {:readers {'demo/bad (fn [value] (cons saved-type (handler value)))}}
                                       (reader/string-push-back-reader "\n#demo/bad nil" "unbounded.edn")))
              @realizations])
           [[:iterate iterate-result] [:cycle cycle-result]])
     @effects]))
