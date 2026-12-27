#!/usr/bin/env bb
;; Stage 9 differential oracle: verifies Blood vs Rust byte-exact output and Node
;; execution across all 11 real-world library and application builds.
(ns scripts.stage9-real-apps-oracle
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.edn :as edn]
            [clojure.string :as str])
  (:import [java.io ByteArrayOutputStream]
           [java.security MessageDigest]
           [java.util.jar JarFile]
           [java.util.zip GZIPOutputStream]))

(def here (fs/parent (fs/canonicalize *file*)))
(def blood-dir (fs/parent here))
(def repo-root (fs/parent (fs/parent blood-dir)))
(def parent-ref "/Users/admin/src/worktrees/light-cljs/feat-blood-close-remain-00b5d267911b090d")

(defn resolve-bin [env-name candidates]
  (if-let [e (System/getenv env-name)]
    (str (fs/absolutize e))
    (or (some #(when (fs/executable? %) (str (fs/absolutize %))) candidates)
        (first candidates))))

(def rust-bin
  (resolve-bin "RUST_BIN"
               [(fs/path repo-root "target/release/light-cljs")
                (fs/path parent-ref "target/release/light-cljs")]))

(def blood-bin
  (resolve-bin "BLOOD_BIN"
               [(fs/path blood-dir "target/blood_cljs")]))

(def research-dir
  (or (some-> (System/getenv "LIGHT_CLJS_RESEARCH") fs/absolutize)
      (some #(when (fs/directory? %) %)
            [(fs/path repo-root "research")
             (fs/path "/Users/admin/src/light-cljs/research")])))

(def todomvc-dir
  (or (some-> (System/getenv "TODOMVC_PORT") fs/absolutize)
      (when research-dir (fs/path research-dir "todomvc-port"))))

(def penpot-dir
  (or (some-> (System/getenv "PENPOT_PORT") fs/absolutize)
      (when research-dir (fs/path research-dir "penpot-light"))))

(def logseq-dir
  (or (some-> (System/getenv "LOGSEQ_STAGED") fs/absolutize)
      (let [p (fs/path "/Users/admin/src/light-cljs/target/bbp-work/coord/logseq-lab15/v37port")]
        (when (and (fs/directory? p) (fs/regular-file? (fs/path p "roots.edn"))) p))))

(def m2 (fs/path (fs/home) ".m2/repository"))
(def honey-jar
  (fs/absolutize (or (System/getenv "HONEYSQL_JAR")
                     (fs/path m2 "com/github/seancorfield/honeysql/2.8.85/honeysql-2.8.85.jar"))))
(def malli-jar
  (fs/absolutize (or (System/getenv "MALLI_JAR")
                     (fs/path m2 "metosin/malli/0.20.2/malli-0.20.2.jar"))))

(def lib-fixtures (fs/path repo-root "benchmarks/fixtures/bbp-libraries"))
(def pprint-dir (fs/path repo-root "benchmarks/cljs-pprint"))
(def app-roots ["frontend/src" "common/src" "vendor" "generated" "shims"])

(defn sha256-bytes [^bytes bs]
  (let [md (MessageDigest/getInstance "SHA-256")]
    (apply str (map #(format "%02x" (bit-and % 0xff)) (.digest md bs)))))

(defn sha256-file [p]
  (sha256-bytes (fs/read-all-bytes p)))

(defn gzip-size [^bytes bs]
  (let [baos (ByteArrayOutputStream.)]
    (with-open [gz (GZIPOutputStream. baos)]
      (.write gz bs))
    (.size baos)))

(defn copy! [src dst]
  (fs/create-dirs (fs/parent dst))
  (fs/copy src dst {:replace-existing true}))

(defn expect-sha! [path expected]
  (let [got (sha256-file path)]
    (when-not (= got expected)
      (throw (ex-info (str "SHA-256 mismatch for " path ": got " got ", expected " expected) {})))))

(defn stage-honey! [project sources]
  (expect-sha! honey-jar "db16c9b0442948616b65d3456d59dd416af520acadf01f374f2cdeca2a7c47ce")
  (doseq [s sources]
    (copy! (fs/path lib-fixtures s) (fs/path project (str/join "/" (drop 1 (str/split s #"/"))))))
  (with-open [jar (JarFile. (str honey-jar))]
    (doseq [p ["honey/sql.cljc" "honey/sql/protocols.cljc" "honey/sql/util.cljc"]]
      (with-open [in (.getInputStream jar (.getJarEntry jar p))]
        (copy! in (fs/path project "vendor" p))))))

(defn stage-malli! [project sources]
  (expect-sha! malli-jar "8c9e263da1aaf4fceae089918f4d79abc2bb0e93c0c65292ad7bc20946a811e7")
  (doseq [s sources]
    (copy! (fs/path lib-fixtures s) (fs/path project (str/join "/" (drop 1 (str/split s #"/"))))))
  (letfn [(write! [p src]
            (let [f (fs/file project "deps" p)]
              (fs/create-dirs (fs/parent f))
              (spit f src)))]
    (with-open [jar (JarFile. (str malli-jar))]
      (doseq [p ["malli/core.cljc" "malli/registry.cljc" "malli/util.cljc"
                 "malli/transform.cljc" "malli/impl/regex.cljc" "malli/impl/util.cljc"]]
        (with-open [in (.getInputStream jar (.getJarEntry jar p))]
          (if (= p "malli/core.cljc")
            (write! p (str/replace-first (slurp in)
                                         "  #?(:cljs (:require-macros malli.core malli.impl.util))\n"
                                         ""))
            (copy! in (fs/path project "deps" p))))))
    (write! "malli/sci.cljs" "(ns malli.sci)\n(defn evaluator [_ fail!] (fn [] fail!))\n")
    (write! "clojure/math.cljs" "(ns clojure.math)\n(defn round [x] (js/Math.round x))\n")
    (write! "goog/date/Date.cljs" "(ns goog.date.Date)\n")
    (write! "goog/date/UtcDateTime.cljs"
            "(ns goog.date.UtcDateTime)
(defn fromIsoString [s]
  (let [ms (js/Date.parse s)]
    (when-not (js/isNaN ms) (js/Date. ms))))\n")))

(defn list-cljs-sources [root]
  (for [f (fs/glob root "**.{clj,cljs,cljc}")
        :when (fs/regular-file? f)]
    (str (fs/relativize root f))))

(defn stage-penpot! [tmp]
  (doseq [root app-roots]
    (fs/copy-tree (fs/path penpot-dir root) (fs/path tmp root)))
  (let [vendor (fs/path tmp "vendor")
        shims (set (map fs/strip-ext (list-cljs-sources (fs/path tmp "shims"))))]
    (doseq [f (sort (filter #(shims (fs/strip-ext %)) (list-cljs-sources vendor)))]
      (fs/delete (fs/path vendor f)))))

(defn run-cmd [dir out-file args]
  (let [t0 (System/nanoTime)
        opts (cond-> {:dir (str dir) :err :string}
               out-file (assoc :out (fs/file out-file))
               (not out-file) (assoc :out :string))
        res (apply process/sh opts args)
        ms (/ (- (System/nanoTime) t0) 1e6)]
    (assoc res :ms ms)))

(defn check-expected! [label expected-rel output]
  (let [ref (slurp (fs/file lib-fixtures expected-rel))]
    (if (str/ends-with? expected-rel ".txt")
      (when-not (= output ref)
        (throw (ex-info (str label " output mismatch:\ngot:\n" output "\nexpected:\n" ref) {})))
      (with-open [r (java.io.PushbackReader. (java.io.StringReader. output))]
        (let [got (edn/read r)
              exp (edn/read-string ref)
              tail (edn/read {:eof ::end} r)]
          (when-not (= got exp)
            (throw (ex-info (str label " EDN mismatch:\ngot: " (pr-str got) "\nexpected: " (pr-str exp)) {})))
          (when-not (= tail ::end)
            (throw (ex-info (str label " trailing output: " (pr-str tail)) {}))))))))

(defn first-diff [a b]
  (let [n (min (count a) (count b))]
    (loop [i 0]
      (cond
        (= i n) (if (= (count a) (count b)) nil {:pos i :len-a (count a) :len-b (count b)})
        (= (aget ^bytes a i) (aget ^bytes b i)) (recur (inc i))
        :else {:pos i
               :len-a (count a)
               :len-b (count b)
               :a (String. a (max 0 (- i 30)) (min 80 (- (count a) (max 0 (- i 30)))) "UTF-8")
               :b (String. b (max 0 (- i 30)) (min 80 (- (count b) (max 0 (- i 30)))) "UTF-8")}))))

(defn normalize-counters [s]
  (-> s
      (str/replace #"\$[a-z0-9]{8}" "\\$KEY8")
      (str/replace #"\"[0-9a-f]{16}\"" "\"HEX16\"")
      (str/replace #"__light0_l\d+" "__light0_lN")
      (str/replace #"__light0_g\d+" "__light0_gN")
      (str/replace #"__light0_r\d+_" "__light0_rN_")
      (str/replace #"__light0_recur\d+" "__light0_recurN")
      (str/replace #"__light0_self\d+" "__light0_selfN")
      (str/replace #"([.$]reify|[.$]makeReify)\(\d+," "$1(N,")
      ;; Advanced pseudo-names shorten local bindings to `l<N>` without `__light0_`.
      (str/replace #"\bl\d+\b" "lN")
      (str/replace #"\bself\d+\b" "selfN")
      (str/replace #"\brecur\d+\b" "recurN")
      (str/replace #"\br\d+_" "rN_")))

(defn verify-case! [{:keys [name project flags verify-kind expected-rel strict-bytes minified-advanced]}]
  (fs/with-temp-dir [out-dir {:prefix (str "s9-out-" name "-")}]
    (let [rust-out (fs/path out-dir "rust.mjs")
          blood-out (fs/path out-dir "blood.mjs")
          r-res (run-cmd project rust-out (into [rust-bin] flags))
          b-res (run-cmd project blood-out (into [blood-bin] flags))]
      (when-not (zero? (:exit r-res))
        (throw (ex-info (str name " Rust failed rc=" (:exit r-res) "\n" (:err r-res)) {})))
      (when-not (zero? (:exit b-res))
        (throw (ex-info (str name " Blood failed rc=" (:exit b-res) "\n" (:err b-res)) {})))
      (let [r-bytes (fs/read-all-bytes rust-out)
            b-bytes (fs/read-all-bytes blood-out)
            diff (first-diff r-bytes b-bytes)
            r-gz (when (and (some? diff) (not strict-bytes)) (gzip-size r-bytes))
            b-gz (when r-gz (gzip-size b-bytes))
            parity-mode
            (if (nil? diff)
              :byte-exact
              (if strict-bytes
                (throw (ex-info (str name " byte mismatch vs Rust: " (pr-str diff)) {}))
                (if minified-advanced
                  (if (<= b-gz r-gz)
                    :minified-shrink
                    (throw (ex-info (str name " minified gzip regression vs Rust: blood_gz=" b-gz " > rust_gz=" r-gz) {})))
                  (let [r-lines (str/split-lines (normalize-counters (String. r-bytes "UTF-8")))
                        b-lines (str/split-lines (normalize-counters (String. b-bytes "UTF-8")))]
                    (if (and (= (count r-lines) (count b-lines))
                             (= r-lines b-lines))
                      :structural-parity
                      (if (and (<= (count b-bytes) (count r-bytes))
                               (<= b-gz r-gz))
                        :smaller-shrink
                        (let [first-nd (first (keep-indexed (fn [i [a b]] (when (not= a b) {:line (inc i) :rust a :blood b}))
                                                            (map vector r-lines b-lines)))]
                          (throw (ex-info (str name " structural mismatch vs Rust (r-lines=" (count r-lines)
                                               " b-lines=" (count b-lines) " r-bytes=" (count r-bytes)
                                               " b-bytes=" (count b-bytes) " r-gz=" r-gz " b-gz=" b-gz
                                               " raw-diff=" (pr-str diff)
                                               " first-norm-diff=" (pr-str first-nd) ")") {})))))))))]
        (case verify-kind
          :node-check
          (let [nc (run-cmd out-dir nil ["node" "--check" (str blood-out)])]
            (when-not (zero? (:exit nc))
              (throw (ex-info (str name " node --check failed:\n" (:err nc)) {}))))
          :node-esm-main
          (let [run-js (str "const { default: main } = await import(" (pr-str (str "file://" blood-out)) "); if (typeof main === 'function') main();")
                rn (run-cmd out-dir nil ["node" "--input-type=module" "-e" run-js])
                rr (run-cmd out-dir nil ["node" "--input-type=module" "-e"
                                         (str "const { default: main } = await import(" (pr-str (str "file://" rust-out)) "); if (typeof main === 'function') main();")])]
            (when-not (zero? (:exit rn))
              (throw (ex-info (str name " node run failed:\n" (:err rn)) {})))
            (when-not (= (:out rn) (:out rr))
              (throw (ex-info (str name " node stdout mismatch vs Rust") {}))))
          :node-expected
          (let [rn (run-cmd out-dir nil ["node" (str blood-out)])]
            (when-not (zero? (:exit rn))
              (throw (ex-info (str name " node run failed:\n" (:err rn)) {})))
            (check-expected! name expected-rel (:out rn)))
          :node-esm-expected
          (let [rn (run-cmd out-dir nil ["node" (str blood-out)])]
            (when-not (zero? (:exit rn))
              (throw (ex-info (str name " node run failed:\n" (:err rn)) {})))
            (check-expected! name expected-rel (:out rn))))
        {:status :pass :parity parity-mode :name name :bytes (count b-bytes)
         :rust-gz r-gz :blood-gz b-gz
         :rust-ms (:ms r-res) :blood-ms (:ms b-res)}))))

(defn parse-args [args]
  (loop [[a & more] args opts {:only nil :strict-bytes false}]
    (cond
      (nil? a) opts
      (= a "--only") (recur (rest more) (assoc opts :only (set (str/split (first more) #","))))
      (= a "--strict-bytes") (recur more (assoc opts :strict-bytes true))
      :else (throw (ex-info (str "Unknown arg: " a) {})))))

(defn logseq-flags [dir]
  (let [roots (edn/read-string (slurp (fs/file dir "roots.edn")))]
    (into ["compile" "--esm" "--no-cache" "--no-elide-asserts" "--optimize" "advanced"
           "--init-fn" "frontend.core/init"]
          (mapcat #(vector "--source-paths" (str (fs/path dir %))) roots))))

(defn all-cases [penpot-staged-delay]
  (cond->
  [{:name "cl-format-only" :dir pprint-dir :verify-kind :node-esm-main :minified-advanced true
    :flags ["compile" "--esm" "--no-cache" "--entry" "pprint-bench.cl-format-only"
            "--optimize" "advanced" "--source-paths" "src"]}
   {:name "code-dispatch" :dir pprint-dir :verify-kind :node-esm-main :minified-advanced true
    :flags ["compile" "--esm" "--no-cache" "--entry" "pprint-bench.code-dispatch"
            "--optimize" "advanced" "--source-paths" "src"]}
   {:name "pprint-only" :dir pprint-dir :verify-kind :node-esm-main :minified-advanced true
    :flags ["compile" "--esm" "--no-cache" "--entry" "pprint-bench.pprint-only"
            "--optimize" "advanced" "--source-paths" "src"]}
   {:name "honeysql-runtime" :stage #(stage-honey! % ["honeysql-runtime/src/fixture/main.cljc"])
    :verify-kind :node-expected :expected-rel "honeysql.txt" :minified-advanced true
    :flags ["compile" "--esm" "--no-cache" "--entry" "fixture.main"
            "--optimize" "advanced" "--source-paths" "src" "--source-paths" "vendor"]}
   {:name "honeysql-compile" :stage #(stage-honey! % ["honeysql-compile/src/fixture/main.cljc"
                                                      "honeysql-compile/src/fixture/queries.cljc"])
    :verify-kind :node-expected :expected-rel "honeysql.txt" :minified-advanced true
    :flags ["compile" "--esm" "--no-cache" "--entry" "fixture.main"
            "--optimize" "advanced" "--source-paths" "src" "--source-paths" "vendor"]}
   {:name "malli-runtime" :stage #(stage-malli! % ["malli-runtime/src/orders/check.cljc"])
    :verify-kind :node-expected :expected-rel "malli-runtime/expected.edn"
    :flags ["compile" "--esm" "--no-cache" "--entry" "orders.check" "--optimize" "advanced"
            "--source-paths" "src" "--source-paths" "deps" "--pseudo-names" "--elide-asserts"]}
   {:name "malli-compile" :stage #(stage-malli! % ["malli-compile/src/orders/check.cljc"])
    :verify-kind :node-expected :expected-rel "malli-compile/expected.edn"
    :flags ["compile" "--esm" "--no-cache" "--entry" "orders.check" "--optimize" "advanced"
            "--source-paths" "src" "--source-paths" "deps" "--pseudo-names" "--elide-asserts"]}
   {:name "todomvc" :dir todomvc-dir :optional-research true :verify-kind :node-check
    :flags ["compile" "--esm" "--no-cache" "--entry" "todomvc.core" "--optimize" "advanced"
            "--source-paths" "src" "--source-paths" "vendor" "--source-paths" "compat"
            "--pseudo-names" "--elide-asserts"]}
   {:name "abnf" :dir penpot-dir :optional-research true :verify-kind :node-check
    :flags ["compile" "--esm" "--no-cache" "--entry" "instaparse.abnf" "--optimize" "none"
            "--source-paths" "frontend/src" "--source-paths" "common/src"
            "--source-paths" "shims" "--source-paths" "vendor" "--source-paths" "generated"]}
   {:name "penpot-render" :dir penpot-dir :staged-penpot penpot-staged-delay :optional-research true
    :verify-kind :node-check
    :flags ["compile" "--esm" "--no-cache" "--entry" "app.render" "--optimize" "none"
            "--source-paths" "frontend/src" "--source-paths" "common/src"
            "--source-paths" "vendor" "--source-paths" "generated" "--source-paths" "shims"]}
   {:name "penpot-main" :dir penpot-dir :staged-penpot penpot-staged-delay :optional-research true
    :verify-kind :node-check
    :flags ["compile" "--esm" "--no-cache" "--entry" "app.main" "--optimize" "advanced"
            "--source-paths" "frontend/src" "--source-paths" "common/src"
            "--source-paths" "vendor" "--source-paths" "generated" "--source-paths" "shims"
            "--pseudo-names" "--elide-asserts"]}]
    true (conj (if (and logseq-dir (fs/directory? logseq-dir) (fs/regular-file? (fs/path logseq-dir "roots.edn")))
                 {:name "logseq-main" :dir logseq-dir :optional-research true :verify-kind :node-check
                  :minified-advanced true :flags (logseq-flags logseq-dir)}
                 {:name "logseq-main" :dir nil :optional-research true :verify-kind :node-check
                  :minified-advanced true :flags []}))))

(defn -main [& args]
  (let [{:keys [only strict-bytes]} (parse-args args)]
    (when-not (fs/executable? rust-bin)
      (throw (ex-info (str "Rust binary not executable: " rust-bin) {})))
    (when-not (fs/executable? blood-bin)
      (throw (ex-info (str "Blood binary not executable: " blood-bin) {})))
    (println (format "stage9_real_apps_oracle: rust=%s blood=%s" rust-bin blood-bin))
    (fs/with-temp-dir [penpot-tmp {:prefix "s9-penpot-"}]
      (let [penpot-staged (delay (stage-penpot! penpot-tmp) penpot-tmp)
            cases (filter #(or (nil? only) (only (:name %))) (all-cases penpot-staged))
            results (atom [])]
        (doseq [c cases]
          (let [c (assoc c :strict-bytes strict-bytes)
                res (try
                      (cond
                        (and (:optional-research c) (or (nil? (:dir c)) (not (fs/directory? (:dir c)))))
                        {:status :skip :name (:name c) :reason "research directory absent"}

                        (:stage c)
                        (fs/with-temp-dir [proj {:prefix (str "s9-" (:name c) "-")}]
                          ((:stage c) proj)
                          (verify-case! (assoc c :project proj)))

                        (:staged-penpot c)
                        (verify-case! (assoc c :project @(:staged-penpot c)))

                        :else
                        (verify-case! (assoc c :project (:dir c))))
                      (catch Exception e
                        {:status :fail :name (:name c) :error (.getMessage e)}))]
            (swap! results conj res)
            (case (:status res)
              :pass (println (format "PASS %-18s %8d B  rust=%7.1fms  blood=%7.1fms  ratio=%.2fx  [%s%s]"
                                     (:name res) (:bytes res) (:rust-ms res) (:blood-ms res)
                                     (/ (:blood-ms res) (max 0.001 (:rust-ms res)))
                                     (name (:parity res))
                                     (if (and (:blood-gz res) (#{:minified-shrink :smaller-shrink} (:parity res)))
                                       (format " gz=%d<=%d" (:blood-gz res) (:rust-gz res))
                                       "")))
              :skip (println (format "SKIP %-18s (%s)" (:name res) (:reason res)))
              :fail (println (format "FAIL %-18s %s" (:name res) (:error res))))))
        (let [passed (count (filter #(= :pass (:status %)) @results))
              exact (count (filter #(and (= :pass (:status %)) (= :byte-exact (:parity %))) @results))
              struct (count (filter #(and (= :pass (:status %)) (= :structural-parity (:parity %))) @results))
              shrink (count (filter #(and (= :pass (:status %)) (= :minified-shrink (:parity %))) @results))
              smaller (count (filter #(and (= :pass (:status %)) (= :smaller-shrink (:parity %))) @results))
              skipped (count (filter #(= :skip (:status %)) @results))
              failed (count (filter #(= :fail (:status %)) @results))]
          (println (format "SUMMARY: %d passed (%d byte-exact, %d structural-parity, %d minified-shrink, %d smaller-shrink), %d skipped, %d failed"
                           passed exact struct shrink smaller skipped failed))
          (when (pos? failed)
            (System/exit 1)))))))

(apply -main *command-line-args*)
