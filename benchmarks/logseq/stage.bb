;; bb --config /absolute/empty.edn stage.bb CACHE DEST CLJS_JAR [--fetch] [--literal-grammar]
;; Run in a trusted directory with a private cache and a fresh destination.
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def here (fs/parent (fs/absolutize *file*)))
(def stages ["frontend" "namespaces" "database" "validation" "ui"
             "members" "calculator" "async" "exports" "promises"])

(defn verify-jar! [jar]
  (when-not (fs/regular-file? jar)
    (throw (ex-info "Expected a local ClojureScript jar" {:jar jar})))
  (let [digest (java.security.MessageDigest/getInstance "SHA-256")
        sha (format "%064x" (BigInteger. 1 (.digest digest (fs/read-all-bytes jar))))]
    (when-not (= "d019b73177e4805748f4ee995c4cfcd14ebf28bff685a84059813fbe4e8c878f" sha)
      (throw (ex-info "Expected org.clojure/clojurescript 1.12.134" {:jar jar :sha256 sha})))))

(def app-roots
  ["app/src/main" "app/src/resources"
   "app/deps/graph-parser/src" "app/deps/outliner/src" "app/deps/db-sync/src"
   "app/deps/publishing/src" "app/deps/shui/src" "app/deps/db/src"
   "app/deps/common/src" "app/deps/common/resources"])

(defn write-roots! [out]
  ;; Validation adds the CLJS spec roots and UI merges HSX with RFX.
  ;; Resolve precedence from the finished vendor tree, not the input manifest.
  (let [vendors (for [dir (fs/list-dir (fs/path out "vendor"))
                      :when (fs/directory? dir)]
                  (str "vendor/" (fs/file-name dir)))
        roots (into app-roots (sort vendors))]
    (doseq [root roots]
      (when-not (fs/directory? (fs/path out root) {:nofollow-links true})
        (throw (ex-info "Missing source root" {:root root}))))
    (fs/write-lines (fs/create-file (fs/path out "roots.edn")) [(pr-str roots)])))

(defn run-script! [config script args]
  (apply p/shell "bb" "--config" (str config) (str (fs/path here (str script ".bb")))
         (map str args)))

(defn stage! [cache dest jar flags]
  (when (fs/exists? dest {:nofollow-links true})
    (throw (ex-info "Destination must be new" {:dest dest})))
  ;; A fetch must never create DEST while populating the cache.
  (when (or (fs/starts-with? cache dest)
            (fs/starts-with? dest (fs/path cache "inputs"))
            (= dest (fs/path cache "upstream.tar.gz")))
    (throw (ex-info "Destination overlaps cache inputs" {:cache cache :dest dest})))
  (verify-jar! jar)
  (let [work (fs/create-temp-dir {:dir (fs/parent dest) :prefix ".logseq-"})
        config (fs/path work "empty.edn")
        inputs (fs/path work "inputs")
        out (fs/path work "output")]
    (fs/delete-on-exit work)
    (fs/write-lines config ["{}"])
    (fs/delete-on-exit config)
    (run-script! config "inputs" (if (flags "--fetch") ["--fetch" cache inputs] [cache inputs]))
    ;; Register only the private extracted inputs for cleanup, parents first.
    (doseq [file (file-seq (fs/file inputs))] (fs/delete-on-exit file))
    (fs/create-dir out)
    (fs/copy-tree (fs/path inputs "original") (fs/path out "app"))
    (fs/copy-tree (fs/path inputs "vendor") (fs/path out "vendor"))
    (doseq [script stages]
      (run-script! config script
                   (cond-> [inputs out jar]
                     (and (= script "calculator") (flags "--literal-grammar"))
                     (conj "--literal-grammar"))))
    (write-roots! out)
    (fs/write-lines (fs/create-file (fs/path out "workload.edn"))
                    [(if (flags "--literal-grammar") ":literal-grammar" ":application")])
    ;; Same filesystem, no replacement or moving inside an existing directory.
    (java.nio.file.Files/move out dest (make-array java.nio.file.CopyOption 0))))

(let [[cache dest jar & options] *command-line-args*]
  (when-not (and jar (not-any? #(or (str/blank? %) (str/starts-with? % "-")) [cache dest jar])
                 (every? #{"--fetch" "--literal-grammar"} options)
                 (= (count options) (count (set options))))
    (throw (ex-info "Usage: stage.bb CACHE DEST CLJS_JAR [--fetch] [--literal-grammar]" {})))
  (let [path (fs/absolutize dest)
        target (fs/path (fs/real-path (fs/parent path)) (fs/file-name path))]
    (stage! (fs/canonicalize cache) target (fs/real-path jar) (set options))))
