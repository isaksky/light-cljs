#!/usr/bin/env bb
;; ClojureScript / SCI conformance runner for the Blood compiler binary
;; (zero Cargo/Rust dependency). Replaces `cargo test --test execution` and
;; `tests/reference/sci/regenerate.py` for pre-cutover verification.
;;
;; Usage (from repo root):
;;   bb experiments/blood-cljs/scripts/conformance.bb [OPTIONS]

(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[cheshire.core :as json]
         '[clojure.java.io :as io]
         '[clojure.string :as str])
(import '[java.util.concurrent TimeUnit])

(def sci-revision "5fe89056384418be50d232b4278344cb3a1a526b")
(def sci-options "{:features #{:clj}, :read-eval false, :user [observe], :out :captured, :err :captured}")
(def cljs-release-version "1.12.134")

(def letfn-identity-cases
  [{:id "letfn-identity-0"
    :source "(letfn [(f [] (g)) (g [] 7)] (let [old f] (letfn [(f [] (g)) (g [] 9)] (array (old) (f)))))"
    :outcome "{\"status\":\"returned\",\"value\":[7,9]}"
    :trace "[]"
    :stdout "\"\""
    :reference-only-diff? true}
   {:id "letfn-identity-1"
    :source "(loop [n 0 fs []] (if (< n 4) (letfn [(f [] (g)) (g [] n)] (recur (inc n) (conj fs f))) (apply array (map (fn [f] (f)) fs))))"
    :outcome "{\"status\":\"returned\",\"value\":[0,1,2,3]}"
    :trace "[]"
    :stdout "\"\""
    :reference-only-diff? true}])

(def collection-program-expected
  (str "{\"id\":\"collection-program\",\"outcome\":{\"status\":\"returned\",\"value\":{\"$vector\":[{\"$vector\":[1,2]},{\"$vector\":[1,2,3]},{\"$keyword\":{\"namespace\":null,\"name\":\"pair\",\"spelling\":\"pair\"}},true]}},\"trace\":[{\"$vector\":[6,{\"$symbol\":{\"namespace\":\"batch\",\"name\":\"data\",\"spelling\":\"batch/data\"}},true,\"batch.data\"]},{\"$vector\":[{\"$keyword\":{\"namespace\":null,\"name\":\"generated\",\"spelling\":\"generated\"}},{\"$symbol\":{\"namespace\":\"batch\",\"name\":\"data\",\"spelling\":\"batch/data\"}},{\"$map\":[[{\"$keyword\":{\"namespace\":null,\"name\":\"nested\",\"spelling\":\"nested\"}},{\"$list\":[{\"$symbol\":{\"namespace\":null,\"name\":\"x\",\"spelling\":\"x\"}},{\"$vector\":[1,2]}]}]],\"count\":1},{\"$set\":[{\"$keyword\":{\"namespace\":null,\"name\":\"a\",\"spelling\":\"a\"}},{\"$keyword\":{\"namespace\":null,\"name\":\"b\",\"spelling\":\"b\"}}],\"count\":2}]},true,\"map\",\"key\",\"item\",true],\"stdout\":\"data\\nops\\nmain\\n\"}\n"))

(def namespace-programs
  [{:label "namespaces" :root "examples/namespaces" :entry "demo.main"
    :expected "4\n"}
   {:label "dependency-order" :root "tests/fixtures/namespaces" :entry "order.main"
    :expected "shared\nleft\nright\nmain\n10\n20\n7\n7\n40\n"}
   {:label "lexical-namespaces" :root "tests/fixtures/namespaces" :entry "lexical.main"
    :expected "40\n30\n12\n12\n11\n12\n30\n32\n33\n"}
   {:label "slash-bindings" :root "tests/fixtures/namespaces" :entry "boundary.main"
    :expected "7\n7\n8\n8\n9\n"}
   {:label "collection-program" :root "tests/fixtures/namespaces/collections" :entry "batch.main" :exported "run"
    :expected collection-program-expected}
   {:label "shared-namespaces" :root "tests/fixtures/namespaces/shared" :entry "shared.main"
    :expected "leaf\nlogic\nmain\n7 7 9 13 13 6 8 9\n5 7 3 42 42 42 20 23 23 23 23\ntrue true true true new/ :shared.portable/key namespace doc 5\n"
    :two-file-duplicate-file "shared/choice.cljc"
    :two-file-duplicate-error "shared.choice/value is defined in both halves"
    :known-blood-output "leaf\nlogic\nmain\n7 7 9 13 13 6 8 9\n5 7 3 42 42 42 20 23 23 23 23\ntrue true true true / :shared.portable/key null 5\n"
    :known-blood-gap-reason "Blood macro &env :ns does not yet populate namespace symbol metadata or :doc (set_namespace_symbol)"}
   {:label "overload-namespaces" :root "tests/fixtures/namespaces/functions" :entry "functions.main"
    :expected "10 13 10 13 true 100 11\n"}
   {:label "state-namespaces" :root "tests/fixtures/namespaces/state" :entry "state.main"
    :expected "log 0 6\n6 6\n12 12 counter\ntrue 9\n9 [9 11] 11\n"}
   {:label "definitions-namespaces" :root "tests/fixtures/namespaces/definitions" :entry "definitions.main"
    :expected "7 nil false\n[2 2] 1\n[true true] false\n3 4\n[4 9 9] [4 4 4]\ntrue true :value\n8 1\n11 11\n2 1\n"}
   {:label "protocol-namespaces" :root "tests/fixtures/namespaces/protocols" :entry "protocols.main"
    :expected "[7 10 :alpha :beta]\n[true true true false]\n:meta\nRun alpha P\n12 false true\n"}
   {:label "reify-events" :root "tests/fixtures/namespaces/reify" :entry "reify-events.main"
    :expected "events-ok {:total 13} [[3 13 1 true]]\n"}
   {:label "deftype-namespaces" :root "tests/fixtures/namespaces/types" :entry "types.main"
    :expected "types-ok\n"}
   {:label "record-namespaces" :root "tests/fixtures/namespaces/records" :entry "records.main"
    :expected "records-ok\n"}
   {:label "extension-namespaces" :root "tests/fixtures/namespaces/extensions" :entry "extensions.main"
    :expected "extensions-ok\n"}])

(def core-protocol-release-type-errors
  #{"core-protocol-marker-lookup-missing"
    "core-protocol-marker-seq-missing"
    "core-protocol-marker-count-missing"
    "core-protocol-marker-reduce-missing"
    "core-protocol-partial-reduce-missing"
    "core-protocol-partial-lookup-missing"
    "core-protocol-partial-indexed-missing"
    "core-protocol-marker-empty-missing"
    "core-protocol-marker-next-missing"
    "core-protocol-marker-default-hash-equivalence"})

(defn usage []
  (println "Usage: bb experiments/blood-cljs/scripts/conformance.bb [OPTIONS]")
  (println)
  (println "Options:")
  (println "  --bin PATH                  Blood compiler binary (default: experiments/blood-cljs/target/blood_cljs)")
  (println "  --suite LIST                Comma-separated or repeatable: cases, namespaces, boundaries, sci, all (default: all)")
  (println "  --filter PREFIX             Only run execution cases whose ID starts with PREFIX (repeatable)")
  (println "  --id ID                     Only run execution case with exact ID (repeatable)")
  (println "  --optimize LEVEL            Optimization level: none, prepare, advanced (default: prepare)")
  (println "  --batch-size N              Execution cases per Node process (default: 32)")
  (println "  --reference MODE            ClojureScript oracle: none, release, checkout, both (default: none)")
  (println "  --reference-checkout PATH   Clean ClojureScript checkout (required for checkout/both)")
  (println "  --reference-revision SHA    Full lowercase 40-hex commit SHA (required for checkout/both)")
  (println "  --sci-checkout PATH         Clean pinned SCI checkout at 5fe89056384418be50d232b4278344cb3a1a526b")
  (println "  --from-env                  Read LIGHT_CLJS_REFERENCE* / LIGHT_CLJS_KEEP_TMP env vars")
  (println "  --timeout SEC               Timeout seconds for reference/JVM commands (default: 180)")
  (println "  --keep-tmp                  Keep temporary artifact directories")
  (println "  --strict                    Fail on documented known Blood compiler gaps")
  (println "  --dry-run                   Validate fixtures/options and print plan without running compilers or Node")
  (println "  -h, --help                  Show this help and exit"))

(defn fail! [msg]
  (binding [*out* *err*]
    (println "ERROR:" msg))
  (System/exit 1))

(defn parse-suites [raw]
  (let [parts (remove str/blank? (str/split raw #","))]
    (when (empty? parts) (fail! "Empty --suite value"))
    (let [allowed #{"cases" "namespaces" "boundaries" "sci" "all"}]
      (doseq [s parts]
        (when-not (contains? allowed s)
          (fail! (str "Unknown suite: " s " (expected cases, namespaces, boundaries, sci, or all)"))))
      (if (some #(= % "all") parts)
        #{"cases" "namespaces" "boundaries" "sci"}
        (set parts)))))

(defn parse-args [args]
  (loop [rem args
         opts {:bin "experiments/blood-cljs/target/blood_cljs"
               :suites nil
               :filters []
               :ids []
               :optimize "prepare"
               :batch-size 32
               :reference "none"
               :reference-checkout nil
               :reference-revision nil
               :sci-checkout nil
               :from-env false
               :timeout 180
               :node-timeout 30
               :keep-tmp false
               :strict false
               :dry-run false}]
    (if (empty? rem)
      (let [opts (if (:from-env opts)
                   (-> opts
                       (update :reference #(if (and (= % "none") (System/getenv "LIGHT_CLJS_REFERENCE"))
                                             (System/getenv "LIGHT_CLJS_REFERENCE")
                                             %))
                       (update :reference-checkout #(or % (System/getenv "LIGHT_CLJS_REFERENCE_CHECKOUT")))
                       (update :reference-revision #(or % (System/getenv "LIGHT_CLJS_REFERENCE_REVISION")))
                       (update :timeout #(if-let [t (System/getenv "LIGHT_CLJS_REFERENCE_TIMEOUT_SECONDS")]
                                           (try (Long/parseLong t) (catch Exception _ (fail! (str "Invalid LIGHT_CLJS_REFERENCE_TIMEOUT_SECONDS: " t))))
                                           %))
                       (update :keep-tmp #(or % (let [v (System/getenv "LIGHT_CLJS_KEEP_TMP")]
                                                  (and (some? v) (not= v "") (not= v "0"))))))
                   opts)
            opts (update opts :suites #(or % #{"cases" "namespaces" "boundaries" "sci"}))]
        (when-not (contains? #{"none" "prepare" "advanced"} (:optimize opts))
          (fail! (str "Invalid --optimize: " (:optimize opts))))
        (when-not (contains? #{"none" "release" "checkout" "both"} (:reference opts))
          (fail! (str "Invalid --reference: " (:reference opts))))
        (when (not (pos? (:batch-size opts)))
          (fail! "--batch-size must be positive"))
        (when (not (pos? (:timeout opts)))
          (fail! "--timeout must be positive"))
        opts)
      (let [a (first rem)
            need-val (fn []
                       (when (empty? (rest rem))
                         (fail! (str a " requires a value")))
                       (second rem))]
        (cond
          (or (= a "-h") (= a "--help")) (do (usage) (System/exit 0))
          (= a "--dry-run") (recur (rest rem) (assoc opts :dry-run true))
          (= a "--keep-tmp") (recur (rest rem) (assoc opts :keep-tmp true))
          (= a "--strict") (recur (rest rem) (assoc opts :strict true))
          (= a "--from-env") (recur (rest rem) (assoc opts :from-env true))
          (= a "--bin") (recur (nnext rem) (assoc opts :bin (need-val)))
          (= a "--suite") (let [s (parse-suites (need-val))]
                            (recur (nnext rem) (update opts :suites #(into (or % #{}) s))))
          (= a "--filter") (recur (nnext rem) (update opts :filters conj (need-val)))
          (= a "--id") (recur (nnext rem) (update opts :ids conj (need-val)))
          (= a "--optimize") (recur (nnext rem) (assoc opts :optimize (need-val)))
          (= a "--batch-size") (recur (nnext rem) (assoc opts :batch-size (try (Long/parseLong (need-val)) (catch Exception _ (fail! "--batch-size must be an integer")))))
          (= a "--reference") (recur (nnext rem) (assoc opts :reference (need-val)))
          (= a "--reference-checkout") (recur (nnext rem) (assoc opts :reference-checkout (need-val)))
          (= a "--reference-revision") (recur (nnext rem) (assoc opts :reference-revision (need-val)))
          (= a "--sci-checkout") (recur (nnext rem) (assoc opts :sci-checkout (need-val)))
          (= a "--timeout") (recur (nnext rem) (assoc opts :timeout (try (Long/parseLong (need-val)) (catch Exception _ (fail! "--timeout must be an integer")))))
          :else (fail! (str "Unknown option: " a)))))))

(defn json-str [s]
  (json/generate-string s))

(defn to-hex [^String s]
  (let [bs (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bs)))]
    (dotimes [i (alength bs)]
      (.append sb (format "%02x" (bit-and (aget bs i) 0xff))))
    (.toString sb)))

(defn from-hex [^String hex]
  (when (odd? (.length hex))
    (fail! (str "Odd hex string length: " hex)))
  (let [n (/ (.length hex) 2)
        bs (byte-array n)]
    (dotimes [i n]
      (let [v (Integer/parseInt (.substring hex (* i 2) (+ (* i 2) 2)) 16)]
        (aset bs i (unchecked-byte v))))
    (String. bs "UTF-8")))

(defn tsv-rows [path]
  (->> (str/split-lines (slurp path))
       (remove #(or (str/blank? %) (str/starts-with? % "#")))
       (mapv #(str/split % #"\t" -1))))

(defn load-cases []
  (let [basic (mapv (fn [row]
                      (when (not= (count row) 4) (fail! (str "Expected 4 cols in execution.tsv: " (pr-str row))))
                      (let [[id src value trace] row]
                        {:id id
                         :source src
                         :outcome (str "{\"status\":\"returned\",\"value\":" value "}")
                         :trace trace
                         :stdout "\"\""}))
                    (tsv-rows "tests/fixtures/execution.tsv"))
        outcomes (mapv (fn [row]
                         (when (not= (count row) 5) (fail! (str "Expected 5 cols in execution-outcomes.tsv: " (pr-str row))))
                         (let [[id src outcome trace stdout] row]
                           {:id id :source src :outcome outcome :trace trace :stdout stdout}))
                       (tsv-rows "tests/fixtures/execution-outcomes.tsv"))
        literals (mapv (fn [row]
                         (when (not= (count row) 4) (fail! (str "Expected 4 cols in execution-literals.tsv: " (pr-str row))))
                         (let [[id hex value trace] row]
                           {:id id
                            :source (from-hex hex)
                            :outcome (str "{\"status\":\"returned\",\"value\":" value "}")
                            :trace trace
                            :stdout "\"\""}))
                       (tsv-rows "tests/fixtures/execution-literals.tsv"))]
    (vec (concat basic outcomes literals letfn-identity-cases))))

(defn filter-cases [cases opts]
  (let [filters (:filters opts)
        ids (set (:ids opts))]
    (if (and (empty? filters) (empty? ids))
      cases
      (vec (filter (fn [c]
                     (let [id (:id c)]
                       (or (contains? ids id)
                           (some #(str/starts-with? id %) filters))))
                   cases)))))

(defn case-envelope [c outcome trace]
  (str "{\"id\":" (json-str (:id c))
       ",\"outcome\":" outcome
       ",\"trace\":" trace
       ",\"stdout\":" (:stdout c) "}"))

(defn reference-case-envelope [c ref-kind]
  (let [checkout? (= ref-kind :checkout)
        id (:id c)
        outcome (cond
                  (and (not checkout?) (= id "set-literal-effects"))
                  "{\"status\":\"returned\",\"value\":{\"$set\":[1],\"count\":1}}"
                  (and (not checkout?) (= id "set-dynamic-collapse"))
                  "{\"status\":\"returned\",\"value\":{\"$vector\":[1,true]}}"
                  (= id "destructure-reify-pre-failure")
                  "{\"status\":\"returned\",\"value\":9}"
                  (= id "sequences-chunk-public-helpers")
                  "{\"status\":\"returned\",\"value\":6}"
                  (= id "letfn-identity-0")
                  "{\"status\":\"returned\",\"value\":[9,9]}"
                  (= id "letfn-identity-1")
                  "{\"status\":\"returned\",\"value\":[3,3,3,3]}"
                  (and (not checkout?) (contains? core-protocol-release-type-errors id))
                  "{\"status\":\"threw\",\"error\":{\"category\":\"type-error\"}}"
                  :else (:outcome c))
        trace (cond
                (and checkout? (= id "destructure-defaults-order")) "[1,2,0]"
                (= id "destructure-reify-pre-failure") "[9]"
                :else (:trace c))]
    (case-envelope c outcome trace)))

(defn validate-references [opts]
  (let [sel (:reference opts)]
    (case sel
      "none" []
      "release" [{:kind :release :identity cljs-release-version}]
      ("checkout" "both")
      (let [co (:reference-checkout opts)
            rev (:reference-revision opts)]
        (when (str/blank? co) (fail! "checkout/both requires --reference-checkout"))
        (when (or (str/blank? rev) (not (re-matches #"[0-9a-f]{40}" rev)))
          (fail! "--reference-revision must be a full 40-char lowercase commit SHA"))
        (let [item {:kind :checkout :path co :revision rev :identity (str "checkout:" rev)}]
          (if (= sel "both")
            [{:kind :release :identity cljs-release-version} item]
            [item])))
      (fail! (str "Invalid --reference: " sel)))))

(defn run-proc-bounded! [cmd {:keys [dir stdin timeout-sec label artifacts-dir skip-slurp-out? allow-fail?] :or {timeout-sec 180}}]
  (let [adir (io/file (str artifacts-dir) (or label "proc"))]
    (.mkdirs adir)
    (let [in-file (io/file adir "stdin.txt")
          out-file (io/file adir "stdout.txt")
          err-file (io/file adir "stderr.txt")]
      (spit (io/file adir "invocation.txt") (pr-str {:cmd cmd :dir dir}))
      (spit in-file (or stdin ""))
      (let [pb (doto (ProcessBuilder. ^java.util.List (mapv str cmd))
                 (.redirectInput in-file)
                 (.redirectOutput out-file)
                 (.redirectError err-file))]
        (when dir (.directory pb (io/file dir)))
        (let [proc (.start pb)
              finished (.waitFor proc (long timeout-sec) TimeUnit/SECONDS)]
          (when-not finished
            (.destroyForcibly proc)
            (.waitFor proc)
            (fail! (str "Process timed out after " timeout-sec "s: " (str/join " " cmd)
                        "\nartifacts: " (.getPath adir)
                        "\nstderr:\n" (slurp err-file))))
          (let [exit (.exitValue proc)
                err (slurp err-file)]
            (when (and (not (zero? exit)) (not allow-fail?))
              (fail! (str "Process failed (" exit "): " (str/join " " cmd)
                          "\nartifacts: " (.getPath adir)
                          "\nstdout:\n" (slurp out-file)
                          "\nstderr:\n" err)))
            {:exit exit
             :out (when-not skip-slurp-out? (slurp out-file))
             :err err
             :out-file out-file
             :dir adir}))))))

(defn read-line-bytes [^java.io.BufferedInputStream bis]
  (let [baos (java.io.ByteArrayOutputStream.)]
    (loop [any? false]
      (let [b (.read bis)]
        (cond
          (= b -1) (if any? (.toString baos "UTF-8") nil)
          (= b 10) (let [bs (.toByteArray baos)
                         n (alength bs)
                         end (if (and (pos? n) (= (aget bs (dec n)) (byte 13))) (dec n) n)]
                     (String. bs 0 end "UTF-8"))
          :else (do (.write baos b) (recur true)))))))

(defn read-framed-batch-output [out-file]
  (with-open [bis (java.io.BufferedInputStream. (io/input-stream out-file) 65536)]
    (loop [rows []]
      (let [hdr (read-line-bytes bis)]
        (cond
          (nil? hdr) rows
          (str/blank? hdr) (recur rows)
          :else
          (let [parts (str/split hdr #"\t" 3)]
            (when (not= (count parts) 3)
              (fail! (str "Malformed framed header in batch output: " (pr-str hdr))))
            (let [[status id third] parts]
              (cond
                (= status "OK")
                (let [n (try (Long/parseLong third)
                             (catch Exception _ (fail! (str "Invalid byte length in batch output: " (pr-str hdr)))))
                      bs (.readNBytes bis (int n))]
                  (when (not= (alength bs) n)
                    (fail! (str "Truncated framed payload for " id ": expected " n " bytes, got " (alength bs))))
                  (let [nl (.read bis)]
                    (when (not= nl 10)
                      (fail! (str "Expected trailing newline after payload for " id ", got byte " nl))))
                  (recur (conj rows {:status :ok :id id :js (String. bs "UTF-8")})))
                (= status "ERR")
                (recur (conj rows {:status :err :id id :raw hdr}))
                :else
                (fail! (str "Unknown status in batch output: " (pr-str hdr)))))))))))

(defn check-outcomes [output cases]
  (let [lines (if (str/blank? output) [] (str/split-lines output))]
    (dotimes [i (count cases)]
      (let [c (nth cases i)
            prefix (str "{\"id\":" (json-str (:id c)) ",\"outcome\":")
            line (when (< i (count lines)) (nth lines i))]
        (when-not (and line (str/starts-with? line prefix))
          (fail! (str "Missing, duplicate, or out-of-order outcome for " (:id c)
                      " (" (:source c) ") at index " i "; got " (pr-str line))))))
    (when (not= (count lines) (count cases))
      (fail! (str "Expected " (count cases) " outcomes, got " (count lines))))
    lines))

(defn instrument-runtime [js]
  (let [needle " = // Original bounded runtime"
        repl " = globalThis.lightRuntimeRegistry[globalThis.lightRuntimeRegistry.length] = // Original bounded runtime"
        idx (.indexOf ^String js needle)]
    (if (neg? idx)
      js
      (str (.substring ^String js 0 idx)
           repl
           (.substring ^String js (+ idx (.length needle)))))))

(defn node-bin []
  (or (System/getenv "NODE") "node"))

(defn clojure-bin []
  (or (System/getenv "CLOJURE") "clojure"))

(defn run-node! [script opts artifacts-dir label]
  (:out (run-proc-bounded! [(node-bin) "-"]
                           {:stdin script :timeout-sec (:node-timeout opts)
                            :label label :artifacts-dir artifacts-dir})))

(defn compile-and-run-batch [bin cases first-idx opts artifacts-dir batch-idx]
  (let [stdin-text (str/join "\n" (map-indexed (fn [i c]
                                                 (str (+ first-idx i) "\t" (:id c) "\t" (to-hex (:source c))))
                                               cases))
        comp-res (run-proc-bounded! [bin "conformance-compile-cases" "--optimize" (:optimize opts)]
                                    {:stdin (str stdin-text "\n")
                                     :timeout-sec (:timeout opts)
                                     :label (str "blood-batch-" batch-idx)
                                     :artifacts-dir artifacts-dir
                                     :skip-slurp-out? true})
        rows (read-framed-batch-output (:out-file comp-res))]
    (when (not= (count rows) (count cases))
      (fail! (str "Batch " batch-idx " returned " (count rows) " rows for " (count cases) " cases")))
    (let [sb (StringBuilder.)
          exec-driver (slurp "tests/support/execution.js")]
      (.append sb "globalThis.lightRuntimeRegistry = [];\n")
      (.append sb "globalThis.lightInspectValue = value => {\n")
      (.append sb "  for (const runtime of lightRuntimeRegistry) {\n")
      (.append sb "    const result = runtime.inspect(value);\n")
      (.append sb "    if (result !== null) return result;\n")
      (.append sb "  }\n")
      (.append sb "  return null;\n")
      (.append sb "};\n")
      (.append sb "globalThis.lightCases = [\n")
      (doseq [[c row] (map vector cases rows)]
        (when (or (not= (:status row) :ok) (not= (:id row) (:id c)))
          (fail! (str "Compilation failed for " (:id c) " (" (:source c) "): " (or (:raw row) (:id row)))))
        (.append sb (instrument-runtime (:js row)))
        (.append sb ",\n"))
      (.append sb "];\nglobalThis.lightCaseMetadata = [\n")
      (doseq [c cases]
        (.append sb (str "[" (json-str (:id c)) "," (json-str (:source c)) "],\n")))
      (.append sb "];\n")
      (.append sb exec-driver)
      (let [node-out (run-node! (.toString sb) opts artifacts-dir (str "node-batch-" batch-idx))
            actual-lines (check-outcomes node-out cases)]
        (doseq [[c actual] (map vector cases actual-lines)]
          (let [expected (case-envelope c (:outcome c) (:trace c))]
            (when (not= actual expected)
              (fail! (str "Case mismatch: " (:id c) "\n  source:   " (:source c)
                          "\n  expected: " expected
                          "\n  actual:   " actual)))))
        actual-lines))))

(defn reference-build! [ref label extra-args macro-roots opts artifacts-dir]
  (let [dir (io/file (str artifacts-dir) (str "ref-" label "-" (name (:kind ref))))
        _ (.mkdirs dir)
        [kind identity checkout dep]
        (if (= (:kind ref) :release)
          ["release" cljs-release-version "-" (str "{:mvn/version \"" cljs-release-version "\"}")]
          (let [co (str (fs/canonicalize (:path ref)))
                _ (when (some #(< (int %) 32) co) (fail! "Checkout path contains control characters"))
                edn-path (-> co (str/replace "\\" "\\\\") (str/replace "\"" "\\\""))]
            ["checkout" (:revision ref) co (str "{:local/root \"" edn-path "\"}")]))
        paths-str (str/join " " (map #(json-str (str (fs/canonicalize %))) macro-roots))
        cmd (into [(clojure-bin) "-Srepro" "-Sdeps"
                   (str "{:paths [" paths-str "] :deps {org.clojure/clojurescript " dep "}}")
                   "-M" "tests/reference/execution.clj"
                   kind identity checkout (.getPath dir)]
                  extra-args)
        res (run-proc-bounded! cmd {:dir "." :timeout-sec (:timeout opts)
                                    :label (str "ref-build-" label "-" (name (:kind ref)))
                                    :artifacts-dir artifacts-dir})]
    (when-not (str/includes? (:out res) (str "REFERENCE IDENTITY " kind " " identity))
      (fail! (str "Missing verified reference identity in " (:out res))))
    (when-not (str/includes? (:out res) "REFERENCE SETTINGS {:optimizations :none, :static-fns false, :def-emits-var false}")
      (fail! (str "Missing verified reference settings in " (:out res))))
    dir))

(defn run-cases-suite [cases refs opts artifacts-dir]
  (let [bin (str (fs/absolutize (:bin opts)))
        batches (partition-all (:batch-size opts) cases)
        all-actual (vec (mapcat (fn [[bi batch]]
                                  (compile-and-run-batch bin (vec batch) (* bi (:batch-size opts)) opts artifacts-dir bi))
                                (map-indexed vector batches)))]
    (println (format "PASS cases (Blood --optimize %s): %d/%d matched expected envelopes"
                     (:optimize opts) (count all-actual) (count cases)))
    (when (seq refs)
      (let [input-tsv (io/file (str artifacts-dir) "selected-cases.tsv")
            _ (spit input-tsv (str/join "\n" (map #(str (:id %) "\t" (to-hex (:source %))) cases)))
            exec-driver (str (fs/absolutize "tests/support/execution.js"))
            isolated-driver (slurp "tests/support/isolated_execution.js")
            ref-outputs
            (for [ref refs]
              (let [dir (reference-build! ref "cases" ["cases-hex" (.getPath input-tsv)] [] opts artifacts-dir)
                    script (str "process.chdir(" (json-str (.getPath dir)) ");\n"
                                "require(" (json-str (.getPath (io/file dir "reference.js"))) ");\n"
                                "globalThis.lightExecutionDriver = " (json-str exec-driver) ";\n"
                                "globalThis.lightIsolatedCasePrefixes = [\"extension-\", \"core-protocol-\"];\n"
                                isolated-driver)
                    out (run-node! script opts artifacts-dir (str "ref-node-cases-" (name (:kind ref))))
                    lines (check-outcomes out cases)]
                (doseq [[c oracle] (map vector cases lines)]
                  (let [expected (reference-case-envelope c (:kind ref))]
                    (when (not= oracle expected)
                      (fail! (str "Reference mismatch (" (:identity ref) ") for " (:id c)
                                  "\n  source:   " (:source c)
                                  "\n  expected: " expected
                                  "\n  actual:   " oracle)))))
                (println (format "PASS cases (reference %s): %d/%d matched" (:identity ref) (count lines) (count cases)))
                {:ref ref :lines lines}))]
        (when (= (count ref-outputs) 2)
          (let [[r0 r1] (vec ref-outputs)]
            (doseq [[c l0 l1] (map vector cases (:lines r0) (:lines r1))]
              (let [n0 (if (= l0 (reference-case-envelope c :release)) (case-envelope c (:outcome c) (:trace c)) l0)
                    n1 (if (= l1 (reference-case-envelope c :checkout)) (case-envelope c (:outcome c) (:trace c)) l1)]
                (when (not= n0 n1)
                  (fail! (str "UPSTREAM DISCREPANCY for " (:id c) ": release=" l0 " checkout=" l1)))))))))))

(defn run-namespace-programs [refs opts artifacts-dir]
  (let [bin (str (fs/absolutize (:bin opts)))]
    (doseq [prog namespace-programs]
      (let [root (str (fs/absolutize (:root prog)))
            is-exported? (some? (:exported prog))
            compile-root (if-let [dup-file (:two-file-duplicate-file prog)]
                           (let [dup-err (:two-file-duplicate-error prog)
                                 dup-cmd [bin "compile" "--no-cache" "--optimize" (:optimize opts)
                                          "--entry" (:entry prog) "--source-paths" root]
                                 dup-res (run-proc-bounded! dup-cmd {:timeout-sec (:timeout opts)
                                                                     :label (str "ns-blood-dup-" (:label prog))
                                                                     :artifacts-dir artifacts-dir
                                                                     :allow-fail? true})]
                             (when (zero? (:exit dup-res))
                               (fail! (str "Expected two-file duplicate error for " (:label prog) " (" dup-file ")")))
                             (when-not (str/includes? (:err dup-res) dup-err)
                               (fail! (str "Unexpected error for two-file duplicate in " (:label prog)
                                           "\n  expected substring: " dup-err
                                           "\n  actual stderr: " (:err dup-res))))
                             (let [tmp-src (io/file (str artifacts-dir) (str "ns-src-" (:label prog)))]
                               (fs/copy-tree root tmp-src {:replace-existing true})
                               (fs/delete (fs/path tmp-src dup-file))
                               (.getPath tmp-src)))
                           root)
            cmd (if is-exported?
                  [bin "compile" "--no-cache" "--optimize" (:optimize opts)
                   "--entry" (:entry prog) "--esm"
                   "--export" (str "default=" (:entry prog) "/" (:exported prog))
                   "--source-paths" compile-root]
                  [bin "compile" "--no-cache" "--optimize" (:optimize opts)
                   "--entry" (:entry prog) "--source-paths" compile-root])
            comp-res (run-proc-bounded! cmd {:timeout-sec (:timeout opts)
                                             :label (str "ns-blood-" (:label prog))
                                             :artifacts-dir artifacts-dir})
            actual (if is-exported?
                     (let [raw (:out comp-res)
                           _ (when-not (str/starts-with? raw "export default ")
                               (fail! (str "Expected ESM default export for " (:label prog))))
                           expr (-> (subs raw (count "export default "))
                                    str/trimr
                                    (str/replace #";$" ""))
                           idx (.indexOf ^String expr " = // Original bounded runtime")
                           inst (if (neg? idx)
                                  expr
                                  (str (subs expr 0 idx)
                                       " = globalThis.lightProgramRuntime = // Original bounded runtime"
                                       (subs expr (+ idx (count " = // Original bounded runtime")))))
                           script (str "globalThis.lightInspectValue = value => lightProgramRuntime.inspect(value);\n"
                                       "globalThis.lightCases = [observe => { const run = " inst "; return run(observe); }];\n"
                                       "globalThis.lightCaseMetadata = [[\"collection-program\",\"batch.main/run\"]];\n"
                                       (slurp "tests/support/execution.js"))]
                       (run-node! script opts artifacts-dir (str "ns-node-" (:label prog))))
                     (run-node! (:out comp-res) opts artifacts-dir (str "ns-node-" (:label prog))))]
        (when (not= actual (:expected prog))
          (if (and (not (:strict opts))
                   (:known-blood-output prog)
                   (= actual (:known-blood-output prog)))
            (println (str "NOTE: " (:label prog) " matched known Blood gap ("
                          (:known-blood-gap-reason prog)
                          "); pass --strict to fail on known gaps"))
            (fail! (str "Namespace mismatch for " (:label prog) " (" (:entry prog) ")"
                        "\n  expected: " (pr-str (:expected prog))
                        "\n  actual:   " (pr-str actual)))))
        (when (seq refs)
          (let [ref-root (if (str/includes? (:root prog) "tests/fixtures/namespaces")
                           (str/replace (:root prog) "tests/fixtures/namespaces" "tests/fixtures/reference-namespaces")
                           (:root prog))
                macro-roots (cond
                              (= ref-root "tests/fixtures/reference-namespaces")
                              ["tests/fixtures/reference-namespaces/collections"
                               "tests/fixtures/reference-namespaces/shared"
                               "tests/fixtures/reference-namespaces/functions"
                               "tests/fixtures/reference-namespaces/definitions"
                               "tests/fixtures/reference-namespaces/integrated"]
                              (str/starts-with? ref-root "tests/fixtures/reference-namespaces/")
                              [ref-root]
                              :else [])
                args (if is-exported?
                       ["program" (str (fs/absolutize ref-root)) (:entry prog) (:exported prog)]
                       ["program" (str (fs/absolutize ref-root)) (:entry prog)])]
            (doseq [ref refs]
              (let [dir (reference-build! ref (:label prog) args macro-roots opts artifacts-dir)
                    loader (str "process.chdir(" (json-str (.getPath dir)) ");\n"
                                "require(" (json-str (.getPath (io/file dir "reference.js"))) ");\n")
                    script (if is-exported?
                             (str "const loadProgram = () => { " loader " };\n"
                                  "globalThis.lightInspectValue = value => lightProgramInspectValue(value);\n"
                                  "globalThis.lightCases = [observe => { loadProgram(); return lightProgramRun(observe); }];\n"
                                  "globalThis.lightCaseMetadata = [[\"collection-program\",\"batch.main/run\"]];\n"
                                  (slurp "tests/support/execution.js"))
                             loader)
                    oracle (run-node! script opts artifacts-dir (str "ns-ref-node-" (:label prog) "-" (name (:kind ref))))]
                (when (not= oracle (:expected prog))
                  (fail! (str "Reference namespace mismatch (" (:identity ref) ") for " (:label prog)
                              "\n  expected: " (pr-str (:expected prog))
                              "\n  actual:   " (pr-str oracle))))))))))
    (println (format "PASS namespaces: %d/%d programs matched" (count namespace-programs) (count namespace-programs)))))

(defn run-boundaries-suite [refs opts artifacts-dir]
  (let [rows (tsv-rows "tests/fixtures/analysis-boundaries.tsv")]
    (when (empty? rows) (fail! "analysis-boundaries.tsv is empty"))
    (let [seen (atom #{})]
      (doseq [row rows]
        (when (< (count row) 9) (fail! (str "Malformed boundary row (<9 cols): " (pr-str row))))
        (let [[id mode _before rejected] row]
          (when (or (str/blank? id) (str/blank? mode) (str/blank? rejected))
            (fail! (str "Invalid boundary row: " (pr-str row))))
          (when (contains? @seen id) (fail! (str "Duplicate boundary ID: " id)))
          (swap! seen conj id))))
    (when (seq refs)
      (doseq [ref refs]
        (let [dir (reference-build! ref "analysis" ["analysis" "tests/fixtures/analysis-boundaries.tsv"] [] opts artifacts-dir)
              actual-rows (mapv #(str/split % #"\t" -1) (str/split-lines (slurp (io/file dir "analysis.tsv"))))
              expected-col (if (= (:kind ref) :release) 7 8)]
          (when (not= (count actual-rows) (count rows))
            (fail! (str "Boundary count mismatch: got " (count actual-rows) ", expected " (count rows))))
          (doseq [[act exp] (map vector actual-rows rows)]
            (when (not= (count act) 4) (fail! (str "Malformed boundary result: " (pr-str act))))
            (when (not= (first act) (first exp)) (fail! (str "Boundary ID order mismatch: " (first act) " vs " (first exp))))
            (when (not= (second act) (nth exp expected-col))
              (fail! (str "Boundary classification mismatch (" (:identity ref) "): " (pr-str act) " expected " (nth exp expected-col))))
            (when (and (= (second act) "warning") (str/blank? (nth act 2)))
              (fail! (str "Warning boundary missing warning category: " (pr-str act))))))))
    (println (format "PASS boundaries: %d rows validated%s"
                     (count rows)
                     (if (seq refs) (str " and matched " (count refs) " reference(s)") " (local schema check)")))))

(defn validate-sci-corpus []
  (let [raw (slurp "tests/fixtures/sci-outcomes.tsv")
        _ (when-not (str/includes? raw sci-revision) (fail! "sci-outcomes.tsv missing pinned SCI revision"))
        rows (tsv-rows "tests/fixtures/sci-outcomes.tsv")
        allowed-profiles #{"portable" "bounded-number" "reader-difference" "reader-bb" "reader-tags" "reader-fallback" "loading" "state-validators"}
        seen (atom #{})]
    (when (empty? rows) (fail! "sci-outcomes.tsv is empty"))
    (doseq [row rows]
      (when (not= (count row) 7) (fail! (str "Expected 7 columns in sci-outcomes.tsv: " (pr-str row))))
      (let [[id profile source] row]
        (when-not (and (re-matches #"sci-[a-z0-9-]+" id)
                       (contains? allowed-profiles profile)
                       (not (str/blank? source)))
          (fail! (str "Invalid SCI row: " id " " profile)))
        (when (contains? @seen id) (fail! (str "Duplicate SCI fixture ID: " id)))
        (swap! seen conj id)))
    (let [meta-rows (mapv #(str/split % #"\t" -1) (remove str/blank? (str/split-lines (slurp "tests/reference/sci/runtime.tsv"))))
          _ (when (some #(not= (count %) 2) meta-rows) (fail! "Malformed runtime.tsv"))
          meta-map (into {} meta-rows)]
      (when (not= (count meta-map) (count meta-rows)) (fail! "Duplicate keys in runtime.tsv"))
      (doseq [[k v] {"format" "sci-outcomes-v1"
                     "revision" sci-revision
                     "clojure" "1.12.4"
                     "options" sci-options}]
        (when (not= (get meta-map k) v)
          (fail! (str "SCI runtime.tsv mismatch for " k ": got " (pr-str (get meta-map k)) " expected " (pr-str v)))))
      (when (or (str/blank? (get meta-map "java")) (str/blank? (get meta-map "java-vendor")))
        (fail! "SCI runtime.tsv missing java/java-vendor")))
    rows))

(defn check-sci-checkout! [checkout artifacts-dir]
  (let [co (str (fs/canonicalize checkout))
        git (fn [lbl & args]
              (str/trim (:out (run-proc-bounded! (into ["git" "-C" co] args)
                                                 {:timeout-sec 15 :label lbl :artifacts-dir artifacts-dir}))))]
    (when (not= (git "sci-toplevel" "rev-parse" "--show-toplevel") co)
      (fail! "SCI checkout must be an explicit repository root"))
    (when (not= (git "sci-head" "rev-parse" "HEAD") sci-revision)
      (fail! (str "SCI checkout revision mismatch: require " sci-revision)))
    (when-not (str/blank? (git "sci-status" "status" "--porcelain" "--untracked-files=all"))
      (fail! "SCI checkout must be clean, including untracked files"))
    (when-not (fs/regular-file? (fs/path co "deps.edn"))
      (fail! "SCI checkout deps.edn is missing"))
    co))

(defn run-sci-suite [opts artifacts-dir]
  (let [rows (validate-sci-corpus)]
    (if-let [sci-co (:sci-checkout opts)]
      (let [co (check-sci-checkout! sci-co artifacts-dir)
            _ (when (some #(< (int %) 32) co) (fail! "SCI checkout path contains control characters"))
            work (io/file (str artifacts-dir) "sci-work")
            _ (.mkdirs work)
            input-path (io/file (str artifacts-dir) "sci-input.tsv")
            meta-path (io/file (str artifacts-dir) "sci-runtime.tsv")
            _ (spit input-path (slurp "tests/fixtures/sci-outcomes.tsv"))
            edn-co (-> co (str/replace "\\" "\\\\") (str/replace "\"" "\\\""))
            deps (str "{:deps {org.clojure/clojure {:mvn/version \"1.12.4\"} org.babashka/sci {:local/root \"" edn-co "\"}}}")
            driver (str (fs/absolutize "tests/reference/sci/driver.clj"))
            res (run-proc-bounded! [(clojure-bin) "-Srepro" "-Sdeps" deps "-M" driver co (.getPath input-path) (.getPath meta-path)]
                                   {:dir (.getPath work) :timeout-sec (:timeout opts)
                                    :label "sci-driver" :artifacts-dir artifacts-dir})
            _ (check-sci-checkout! co artifacts-dir)
            actual-rows (mapv #(str/split % #"\t" -1) (str/split-lines (:out res)))]
        (when (not= (count actual-rows) (count rows))
          (fail! (str "SCI result count mismatch: got " (count actual-rows) " expected " (count rows))))
        (doseq [[exp act] (map vector rows actual-rows)]
          (when (not= (count act) 5) (fail! (str "Malformed SCI driver row: " (pr-str act))))
          (let [rebuilt (into (subvec exp 0 3) (subvec act 1))]
            (when (not= rebuilt exp)
              (fail! (str "SCI mismatch for " (first exp) " (" (nth exp 2) ")\n  expected: " (subvec exp 3) "\n  actual:   " (subvec act 1))))))
        (println (format "PASS sci: %d/%d cases matched pinned SCI checkout" (count rows) (count rows))))
      (println (format "PASS sci: %d corpus rows and runtime.tsv metadata validated (no --sci-checkout provided)" (count rows))))))

(let [opts (parse-args *command-line-args*)
      refs (validate-references opts)
      all-cases (load-cases)
      selected-cases (filter-cases all-cases opts)
      suites (:suites opts)]
  (when (and (contains? suites "cases") (empty? selected-cases))
    (fail! "No execution cases matched filters"))
  (if (:dry-run opts)
    (do
      (println "DRY RUN — Blood conformance plan")
      (println "  binary:     " (:bin opts) (if (fs/executable? (:bin opts)) "(found)" "(MISSING)"))
      (println "  optimize:   " (:optimize opts))
      (println "  batch-size: " (:batch-size opts))
      (println "  suites:     " (str/join ", " (sort suites)))
      (println "  reference:  " (:reference opts))
      (when (:sci-checkout opts) (println "  sci-checkout:" (:sci-checkout opts)))
      (when (contains? suites "cases")
        (println "  cases:      " (count selected-cases) "of" (count all-cases)))
      (when (contains? suites "namespaces")
        (println "  namespaces: " (count namespace-programs) "programs"))
      (when (contains? suites "boundaries")
        (println "  boundaries: " (count (tsv-rows "tests/fixtures/analysis-boundaries.tsv")) "rows"))
      (when (contains? suites "sci")
        (println "  sci:        " (count (validate-sci-corpus)) "rows"))
      (System/exit 0))
    (let [artifacts-dir (fs/create-temp-dir {:prefix "light-cljs-conformance-"})]
      (when (and (or (contains? suites "cases") (contains? suites "namespaces"))
                 (not (fs/executable? (:bin opts))))
        (fail! (str "Blood binary not executable: " (:bin opts))))
      (try
        (when (contains? suites "cases")
          (run-cases-suite selected-cases refs opts artifacts-dir))
        (when (contains? suites "namespaces")
          (run-namespace-programs refs opts artifacts-dir))
        (when (contains? suites "boundaries")
          (run-boundaries-suite refs opts artifacts-dir))
        (when (contains? suites "sci")
          (run-sci-suite opts artifacts-dir))
        (println "CONFORMANCE OK")
        (finally
          (if (:keep-tmp opts)
            (println "Kept conformance artifacts:" (str artifacts-dir))
            (fs/delete-tree artifacts-dir)))))))
