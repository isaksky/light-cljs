(require '[babashka.fs :as fs]
         '[clojure.string :as str])

(defn port [source]
  ;; A threaded value is the first argument after the receiver. Keep nil
  ;; short-circuiting and evaluate get-ls-dotdir-root only once.
  (-> source
      (str/replace "(-> basename util/node-path.name)" "(.name util/node-path basename)")
      (str/replace "(some-> url util/node-path.normalize)"
                   "(some->> url (.normalize util/node-path))")
      (str/replace "(some-> (get-ls-dotdir-root) util/node-path.normalize)"
                   "(some->> (get-ls-dotdir-root) (.normalize util/node-path))")
      (str/replace "(some-> url (util/node-path.join \"package.json\"))"
                   "(when-some [path url] (.join util/node-path path \"package.json\"))")
      (str/replace "(some-> dotroot (util/node-path.join \"plugins\"))"
                   "(when-some [path dotroot] (.join util/node-path path \"plugins\"))")
      ;; mapv receives the function itself. All remaining sites are calls.
      (str/replace "(mapv util/node-path.normalize " "(mapv (.-normalize util/node-path) ")
      (str/replace #"\(util/node-path\.(join|basename|dirname|normalize)(?=\s)" "(.$1 util/node-path")
      (str/replace "(util/sem-ver.lt " "(.lt util/sem-ver ")))

;; Pin the complete pre-edit files so these textual replacements are limited
;; to audited code sites, including the already adapted mobile imports.
(def sources
  {
   "frontend/components/assets.cljs" "53f8e8e6513ba5aee9753d5cd6e6cb454b40c3213e5ce3a98321348fa55280ea"
   "frontend/extensions/handbooks/core.cljs" "8998f05cd3a6de3a8a03f08d63ddf5f890e4dbd684187571509d211735df36e2"
   "frontend/extensions/pdf/assets.cljs" "567582801024a28200c63059a82863a9089d1febbebf549aa245f872d4c565dc"
   "frontend/extensions/zotero.cljs" "c86ca29bb6039d3aab06754e0d9901b3d603b1e9591485884aaf15c683940f65"
   "frontend/handler/assets.cljs" "683b195420efd4a0ffc4608aae3e42af212dd8455c6464b0666625cb67a85b53"
   "frontend/handler/common/plugin.cljs" "ab9261625b62ab76f0094fbbc93b638d5db02f21e05bd351345582b78b4968dd"
   "frontend/handler/plugin.cljs" "0a3ba14d87bc9f3b815f70b8d922c80e68d9edb346e15d1b6891aebcaa7c4062"
   "frontend/mobile/intent.cljs" "0beb77980e732d0854916dd8cfbd35c37dec5e730ae68ed6f7635e69933b1387"
   "logseq/api/app.cljs" "3b350bd10be69d24e085c10d1b29b602b2b34fd1c88e26b0f2d7a666d1de3dde"
   "logseq/api/plugin.cljs" "6f926ee4e34b849579046181b163f71ee5be21267f9d239c6d191950f2f74a2c"
   })

(defn prepare [inputs app [name pin]]
  (let [rel (fs/path "src/main" name)
        file (fs/path app rel)]
    (when (or (not= file (fs/real-path file))
              (fs/same-file? file (fs/path inputs "original" rel)))
      (throw (ex-info "Expected a private source file" {:file file})))
    (let [bytes (fs/read-all-bytes file)
          hash (.digest (java.security.MessageDigest/getInstance "SHA-256") bytes)]
      (when-not (= pin (format "%064x" (BigInteger. 1 hash)))
        (throw (ex-info "Unexpected source before member access edits" {:file file})))
      [file (port (String. bytes "UTF-8"))])))

(let [[inputs dest _] *command-line-args*
      dest (fs/real-path dest)
      app (fs/path dest "app")]
  (when (or (fs/same-file? inputs dest) (not= app (fs/real-path app)))
    (throw (ex-info "Expected a private app copy" {:dest dest})))
  (doseq [[file source] (mapv (partial prepare inputs app) sources)]
    (spit (str file) source :encoding "UTF-8")))
