;; Run after frontend.bb and namespaces.bb expose the browser macros.
(require '[babashka.fs :as fs]
         '[clojure.string :as str])

(defn check [ok context]
  (when-not ok (throw (ex-info "Unexpected calculator input" {:context context}))))

(def literal-grammar? (= ["--literal-grammar"] (drop 3 *command-line-args*)))
(check (or (= 3 (count *command-line-args*)) literal-grammar?)
       "calculator.bb INPUTS DEST CLJS_JAR [--literal-grammar]")
(def inputs (fs/real-path (first *command-line-args*)))
(def dest (fs/real-path (second *command-line-args*)))
(check (not (or (.startsWith dest inputs) (.startsWith inputs dest))) dest)

(defn pinned [path pin]
  (let [file (fs/path dest path)]
    (check (= file (fs/real-path file)) path)
    (let [data (fs/read-all-bytes file)
          digest (.digest (java.security.MessageDigest/getInstance "SHA-256") data)
          source (String. data "UTF-8")]
      (check (= pin (format "%064x" (BigInteger. 1 digest))) path)
      source)))

(defn edit [path pin transform]
  (let [source (pinned path pin)
        out (transform source)]
    (check (not= out source) path)
    [(fs/path dest path) out]))

;; The JS macro host already anchored the RegExp. Stringifying it like a
;; JVM Pattern adds / delimiters and trailing flags to the pattern itself.
;; Rebuild it from source and flags, keeping reductions and hide metadata.
(defn preserve-regexp [source]
  (let [pattern #"`\(merge \((?:c/)?regexp ~\(str \(:regexp form\)\)\)\s+~\(dissoc form :tag :regexp\)\)"
        [browser jvm] (str/split source #" :clj \(defmacro " 2)]
    (check (and jvm (= 1 (count (re-seq pattern browser)))) :regexp)
    (str (str/replace browser pattern
                      "(assoc form :regexp `(js/RegExp. ~(.-source (:regexp form)) ~(.-flags (:regexp form))))")
         " :clj (defmacro " jvm)))

(defn instaparse [file pin]
  (edit (str "vendor/instaparse--instaparse/instaparse/" file) pin preserve-regexp))

(def grammar
  (pinned "app/src/resources/grammar/calc.bnf"
          "5294f0c2a66d625882f42ae98a25d41c6a0ebab13e7b1b37706e5798fc04c8ac"))

(defn calculator [source]
  ;; Only the explicit stress case gives defparser a string at macro time.
  (cond-> (str/replace source "[bignumber.js :as bn]" "[\"bignumber.js\" :as bn]")
    literal-grammar? (str/replace "#?(:cljs [shadow.resource :as rc])" "")
    literal-grammar? (str/replace "(rc/inline \"grammar/calc.bnf\")" (pr-str grammar))))

(def changes
  [(edit "app/src/main/frontend/extensions/calc.cljc"
         "865ab6af4cdfd8e0d32ff89bd52b65f92230eab28fbfd2e3b15cffd017015458"
         calculator)
   (instaparse "core.cljc" "d0f2fb4bed37655d873d2d037d696ee0a6e1321e5c66ba5ef2522e293c9d92a0")
   (instaparse "abnf.cljc" "7ba0e996ba600b11a818b0530828df95437dfc171dff6610113588bb11a1a0a2")])

;; defparser emits (parser (rc/inline ...)). Only then expand the pinned text.
(when-not literal-grammar?
  (let [root (fs/path dest "app/src/main")
        dir (fs/path root "shadow")]
    (check (= root (fs/real-path root)) root)
    (fs/create-dir dir)
    (spit (fs/file dir "resource.lcljs")
          (str "(ns shadow.resource)\n\n"
               "(defmacro inline [path]\n"
               "  (if (= path \"grammar/calc.bnf\")\n"
               "    " (pr-str grammar) "\n"
               "    (throw (js/Error. (str \"Unknown resource: \" path)))))\n")
          :encoding "UTF-8")))

(doseq [[file text] changes]
  (let [tmp (fs/create-temp-file {:dir (fs/parent file)})]
    (try
      (spit (fs/file tmp) text :encoding "UTF-8")
      (fs/move tmp file {:replace-existing true})
      (finally (fs/delete-if-exists tmp)))))
