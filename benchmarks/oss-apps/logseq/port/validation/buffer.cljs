(ns logseq-port.reader-buffer)

;; One mutable UTF-16 string per buffer. Each append returns the same object.
(defn buffer []
  (let [b (js-obj)
        text (volatile! "")]
    (aset b "append" (fn [ch] (vswap! text str (js/String ch)) b))
    (aset b "toString" (fn [] @text))
    (aset b "getLength" (fn [] (.-length @text)))
    (aset b "clear" (fn [] (vreset! text "")))
    (aset b "set" (fn [s] (vreset! text (js/String s))))
    b))
