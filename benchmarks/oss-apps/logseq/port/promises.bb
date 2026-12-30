;; Run after ui.bb prepares Promesa.
(require '[babashka.fs :as fs]
         '[clojure.string :as str])

(defn check [ok context]
  (when-not ok (throw (ex-info "Unexpected Promesa input" {:context context}))))

(check (= 3 (count *command-line-args*)) "promises.bb INPUTS DEST CLJS_JAR")
(def inputs (fs/real-path (first *command-line-args*)))
(def dest (fs/real-path (second *command-line-args*)))
(check (not (or (.startsWith dest inputs) (.startsWith inputs dest))) dest)

;; Each let* binding adds a nested callback. For a single symbol and one
;; body form, fn expands directly to fn*. Emit that special form to save one
;; analyzer level per symbol. Keep fn's destructuring and the original chain.
(defn callbacks [source]
  (let [before "(fn [~l] ~acc)"
        after "(~(if (symbol? l) 'fn* 'clojure.core/fn) [~l] ~acc)"]
    (check (and (str/includes? source before)
                (= (str/index-of source before) (str/last-index-of source before)))
           :let-callback)
    (str/replace source before after)))

(let [file (fs/path dest "vendor/funcool--promesa/promesa/core.cljc")]
  (check (and (fs/regular-file? file) (= file (fs/real-path file))) file)
  (let [data (fs/read-all-bytes file)
        sha (.digest (java.security.MessageDigest/getInstance "SHA-256") data)]
    (check (= "70de1e30d2f0c86fb4676c2cd3d76c0773b033360f74f520de3b31bbbcc91bc0"
              (format "%064x" (BigInteger. 1 sha))) file)
    (let [out (callbacks (String. data "UTF-8"))
          tmp (fs/create-temp-file {:dir (fs/parent file)})]
      (try
        (spit (fs/file tmp) out :encoding "UTF-8")
        (fs/move tmp file {:replace-existing true})
        (finally (fs/delete-if-exists tmp))))))
