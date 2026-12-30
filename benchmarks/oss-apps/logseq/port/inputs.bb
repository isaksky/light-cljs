;; bb --config /absolute/empty.edn inputs.bb [--fetch] CACHE NEW_DEST
;; Requires bsdtar (libarchive). Only --fetch uses curl. Run from a trusted directory.
;; Populate CACHE/upstream.tar.gz and CACHE/inputs/<group>--<artifact>-<version>.{jar,zip}.
;; Offline by default. --fetch downloads missing files only, never replacing bad pins.
(require '[babashka.fs :as fs] '[babashka.process :as p]
         '[clojure.edn :as edn] '[clojure.string :as str])

(defn check [condition message data]
  (when-not condition (throw (ex-info message data))))
(def fetch? (= "--fetch" (first *command-line-args*)))
(def args (drop (if fetch? 1 0) *command-line-args*))
(check (and (= 2 (count args)) (not-any? #(str/starts-with? % "-") args))
       "Usage: inputs.bb [--fetch] CACHE NEW_DEST" {})
(def cache (fs/absolutize (first args)))
(def dest (fs/absolutize (second args)))
(check (not (or (fs/exists? dest) (fs/sym-link? dest))) "Destination must be new" {:path dest})
(def lock (edn/read-string (fs/slurp (fs/path (fs/parent (fs/absolutize *file*)) "inputs.edn"))))
(def tar (or (fs/which "bsdtar") (fs/which "tar")))
(check (and tar (str/includes? (:out (p/shell {:out :string} (str tar) "--version")) "bsdtar"))
       "Install bsdtar (libarchive)" {})

(defn sha [bytes]
  (let [md (java.security.MessageDigest/getInstance "SHA-256")]
    (format "%064x" (BigInteger. 1 (.digest md bytes)))))
(defn verify [bytes expected path]
  (let [actual (sha bytes)]
    (check (= expected actual) "SHA-256 mismatch" {:path path :actual actual :expected expected})))
(defn id-dir [id] (str (namespace id) "--" (name id)))
(defn archive! [id {:keys [version url sha256 prefixes]}]
  (let [file (if (= :logseq id)
               (fs/path cache "upstream.tar.gz")
               (fs/path cache "inputs" (str (id-dir id) "-" version (if prefixes ".zip" ".jar"))))]
    (when (and fetch? (not (fs/exists? file)))
      (fs/create-dirs (fs/parent file))
      (let [tmp (fs/create-temp-file {:dir (fs/parent file)})]
        (try
          (p/shell "curl" "-qgfsS" "--proto" "=https" "--max-time" "120" "--retry" "2"
                   "--max-filesize" "50000000" "-o" (str tmp) "--" url)
          (verify (fs/read-all-bytes tmp) sha256 url)
          (fs/move tmp file)
          (finally (fs/delete-if-exists tmp)))))
    (check (and (fs/regular-file? file) (not (fs/sym-link? file)))
           "Missing or invalid cache entry" {:file file})
    (verify (fs/read-all-bytes file) sha256 file)
    file))

;; Keep the complete source roots, including the reader overlay's deps/publish input.
(defn frontend? [path]
  (or (#{"LICENSE.md" "shadow-cljs.edn" "deps.edn" "package.json" "externs.js"
         "deps/common/resources/templates/config.edn"
         "src/resources/grammar/calc.bnf" "src/resources/templates/global-config.edn"} path)
      (re-matches #"src/resources/dicts/[a-z-]+\.edn" path)
      (re-matches #"deps/[\w-]+/deps\.edn" path)
      (re-matches #"(?:src/main|deps/[\w-]+/src)/.+\.clj[cs]?" path)
      (re-matches #"src/main/frontend/(?:exif|selection|utils|extensions/pdf/utils)\.js" path)))

;; CLJS and CLJC, plus browser macro helpers and the resources used by these pins.
(defn vendor? [path]
  (and (not (re-find #"^(META-INF|clj-kondo[^/]*|test|tests)/|(^|/)(scratch|demo|bench)\.clj[cs]?$" path))
       (or (re-find #"\.clj[cs]$" path)
           (re-matches #"(?:cljs|instaparse|hiccups|dommy)/.*\.clj" path)
           (re-matches #"(?:malli/instrument(?:/cljs)?|clojure/core/match(?:/protocols)?)\.clj" path)
           (#{"io/factorhouse/hsx/core.clj" "lambdaisland/glogi.clj"
              "clojure/core/rrb_vector/macros.clj" "datascript/inline.clj"} path)
           (re-matches #"com/cognitect/transit(?:/.*)?\.js" path)
           (#{"SCI_VERSION" "EDAMAME_VERSION" "data_readers.clj" "datascript/externs.js"
              "cljsjs/js-joda/common/js-joda-dup.ext.js" "promesa/impl/promise.js"} path))))

;; Read a listing in archive order, then stream only selected regular files to stdout.
;; bsdtar never writes paths or restores modes, links, metadata or special files.
(def hook "src/dev-cljs/shadow/hooks.clj")
(defn select-entry [prefixes wanted? line]
  (let [[mode _ _ _ length _ _ _ description] (str/split line #"\s+" 9)
        ;; Strip link annotations for selection so links at source paths fail explicitly.
        name (some-> description (str/split #" -> | link to " 2) first)]
    (check (and name (not (re-find #"(^/|//|(^|/)\.{1,2}(/|$))" name)))
           "Invalid archive path or bsdtar listing" {:line line})
    (when-let [prefix (some #(when (str/starts-with? name %) %) prefixes)]
      (let [path (subs name (count prefix))]
        (when (wanted? path)
          (check (and (= \- (first mode)) (= name description)
                      (re-matches #"[\w.+/-]+" name) (re-matches #"[\w.+/-]+" path))
                 "Unsafe archive member" {:name name :mode mode})
          [name path (parse-long length)])))))
(defn extract [file prefixes wanted?]
  (let [listing (p/shell {:out :string :extra-env {"LC_ALL" "C"}}
                         (str tar) "-tvf" (str file) "--numeric-owner")
        entries (keep #(select-entry prefixes wanted? %) (str/split-lines (:out listing)))
        paths (map second entries)]
    (check (and (seq entries) (= (count entries) (count (set paths))))
           "Empty or duplicate source paths" {:file file})
    (let [result (apply p/shell {:out :bytes} (str tar) "-xOf" (str file)
                        "--no-recursion" "--" (map first entries))
          stream (java.io.ByteArrayInputStream. (:out result))
          files (into (sorted-map)
                      (for [[name path size] entries
                            :let [bytes (.readNBytes stream size)]]
                        (do (check (= size (alength bytes)) "Short archive member" {:name name})
                            [path bytes])))]
      (check (zero? (.available stream)) "Extra archive data" {:file file})
      files)))

(defn hashes [files] (into (sorted-map) (for [[path data] files] [path (sha data)])))
(defn as-edn [value] (.getBytes (str (pr-str value) "\n") "UTF-8"))
(defn write! [root path data]
  (let [target (fs/path dest root path)]
    (fs/create-dirs (fs/parent target))
    (fs/create-file target)
    (fs/write-bytes target data)))

;; Verify all archives before listing any, and both complete file sets before writing.
(let [app (:logseq lock)
      upstream (archive! :logseq app)
      libraries (into (sorted-map) (:libraries lock))
      archives (into {} (for [[id lib] libraries] [id (archive! id lib)]))
      sources (extract upstream [(str "logseq-" (:version app) "/")] #(or (= hook %) (frontend? %)))
      original (dissoc sources hook)
      vendor (into (sorted-map)
                   (for [[id lib] libraries]
                     [id {:root (str "vendor/" (id-dir id))
                          :files (extract (archives id) (:prefixes lib [""]) vendor?)}]))
      manifest (as-edn {:libraries (into (sorted-map)
                                         (for [[id lib] vendor] [id (update lib :files hashes)]))})]
  ;; Verify Shadow's build metadata input here, without installing the hook.
  (verify (sources hook) (:hook-sha256 app) hook)
  (verify (as-edn (hashes original)) (:original-sha256 lock) "original")
  (verify manifest (:manifest-sha256 lock) "manifest.edn")
  (fs/create-dir dest)
  (doseq [[path data] original] (write! "original" path data))
  (doseq [{:keys [root files]} (vals vendor) [path data] files] (write! root path data))
  (write! "" "manifest.edn" manifest)
  (fs/write-lines (fs/path dest "roots.txt") (sort (map :root (vals vendor))))
  (println (count original) "Logseq files," (count vendor) "vendor roots,"
           (reduce + (map (comp count :files val) vendor)) "vendor files"))
