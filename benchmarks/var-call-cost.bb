#!/usr/bin/env bb
;; Measure the per-call cost of invoking a function directly versus through its
;; Var: (#'f ...) with 0, 1, 2, 3 and variadic args, a Var held in data,
;; deref-then-call (@#'f and @v), and (apply ...), at both `none` and `advanced`,
;; in isolated programs and one mixed program run in two orders (fwd and rev),
;; across alternated rounds.
;;
;; Usage:
;;   Single binary:
;;     bb benchmarks/var-call-cost.bb [--light BIN] [--rounds 11] [--levels none,advanced]
;;   Two-binary head-to-head comparison:
;;     bb benchmarks/var-call-cost.bb --base BIN_A --branch BIN_B [--rounds 11] [--levels none,advanced]
;;
;; Never waits for a quiet machine: records the 1-minute load average before and
;; after every phase so all figures are labelled unreserved.
(ns var-call-cost
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.string :as str]))

(def here (fs/parent (fs/absolutize *file*)))
(def repo (fs/parent here))
(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(def cases
  [;; Direct calls
   {:id "direct-0"                :ref "direct-0"        :group :direct   :n 2000000 :warmup 50000
    :body "(f0)"}
   {:id "direct-1"                :ref "direct-1"        :group :direct   :n 2000000 :warmup 50000
    :body "(f1 i)"}
   {:id "direct-2"                :ref "direct-2"        :group :direct   :n 2000000 :warmup 50000
    :body "(f2 i 7)"}
   {:id "direct-3"                :ref "direct-3"        :group :direct   :n 2000000 :warmup 50000
    :body "(f3 i 7 13)"}
   {:id "direct-variadic"         :ref "direct-variadic" :group :direct   :n 500000  :warmup 20000
    :body "(fv i 7 13 19)"}

   ;; Var held in Clojure data (constructed once outside the loop)
   {:id "var-held-0"              :ref "direct-0"        :group :var-held :n 200000  :warmup 10000 :uses-data true
    :let-bind "v0 (:f0 var-data)" :body "(v0)"}
   {:id "var-held-1"              :ref "direct-1"        :group :var-held :n 200000  :warmup 10000 :uses-data true
    :let-bind "v1 (:f1 var-data)" :body "(v1 i)"}
   {:id "var-held-2"              :ref "direct-2"        :group :var-held :n 200000  :warmup 10000 :uses-data true
    :let-bind "v2 (:f2 var-data)" :body "(v2 i 7)"}
   {:id "var-held-3"              :ref "direct-3"        :group :var-held :n 200000  :warmup 10000 :uses-data true
    :let-bind "v3 (:f3 var-data)" :body "(v3 i 7 13)"}
   {:id "var-held-variadic"       :ref "direct-variadic" :group :var-held :n 100000  :warmup 5000  :uses-data true
    :let-bind "vv (:fv var-data)" :body "(vv i 7 13 19)"}

   ;; Deref then call
   {:id "deref-held-1"            :ref "direct-1"        :group :deref    :n 500000  :warmup 20000 :uses-data true
    :let-bind "v1 (:f1 var-data)" :body "(@v1 i)"}
   {:id "deref-lit-1"             :ref "direct-1"        :group :deref    :n 10000   :warmup 1000
    :body "(@#'f1 i)"}

   ;; Literal Var calls (#'f ...)
   {:id "var-lit-0"               :ref "direct-0"        :group :var-lit  :n 10000   :warmup 1000
    :body "(#'f0)"}
   {:id "var-lit-1"               :ref "direct-1"        :group :var-lit  :n 10000   :warmup 1000
    :body "(#'f1 i)"}
   {:id "var-lit-2"               :ref "direct-2"        :group :var-lit  :n 10000   :warmup 1000
    :body "(#'f2 i 7)"}
   {:id "var-lit-3"               :ref "direct-3"        :group :var-lit  :n 10000   :warmup 1000
    :body "(#'f3 i 7 13)"}
   {:id "var-lit-variadic"        :ref "direct-variadic" :group :var-lit  :n 10000   :warmup 1000
    :body "(#'fv i 7 13 19)"}

   ;; apply on direct vs Var (fixed 3-arg and variadic)
   {:id "apply-direct-3"          :ref "direct-3"        :group :apply    :n 500000  :warmup 20000
    :let-bind "t2 [7 13]"         :body "(apply f3 i t2)"}
   {:id "apply-var-held-3"        :ref "apply-direct-3"  :group :apply    :n 200000  :warmup 10000 :uses-data true
    :let-bind "v3 (:f3 var-data) t2 [7 13]" :body "(apply v3 i t2)"}
   {:id "apply-var-lit-3"         :ref "apply-direct-3"  :group :apply    :n 10000   :warmup 1000
    :let-bind "t2 [7 13]"         :body "(apply #'f3 i t2)"}
   {:id "apply-direct-variadic"   :ref "direct-variadic" :group :apply    :n 300000  :warmup 10000
    :let-bind "t3 [7 13 19]"      :body "(apply fv i t3)"}
   {:id "apply-var-held-variadic" :ref "apply-direct-variadic" :group :apply :n 100000 :warmup 5000 :uses-data true
    :let-bind "vv (:fv var-data) t3 [7 13 19]" :body "(apply vv i t3)"}
   {:id "apply-var-lit-variadic"  :ref "apply-direct-variadic" :group :apply :n 10000 :warmup 1000
    :let-bind "t3 [7 13 19]"      :body "(apply #'fv i t3)"}

   ;; Escaping literal Var in a loop (not lowered by 1228; pools symbol at advanced)
   {:id "var-escape-call-1"       :ref "direct-1"        :group :var-escape :n 100000 :warmup 10000 :uses-escape true
    :body "(escape-call #'f1 i)"}
   {:id "var-escape-sym-hash"     :ref "direct-1"        :group :var-escape :n 100000 :warmup 10000 :uses-escape true
    :body "(escape-hash #'f1)"}])

(def case-by-id (into {} (map (juxt :id identity) cases)))

(defn log [& parts]
  (binding [*out* *err*]
    (apply println parts)
    (flush)))

(defn load-average []
  (let [text (if mac? (:out (process/sh "sysctl" "-n" "vm.loadavg")) (slurp "/proc/loadavg"))]
    (mapv parse-double (take 3 (re-seq #"[0-9]+(?:\.[0-9]+)?" text)))))

(defn sha256-file [file]
  (let [digest (java.security.MessageDigest/getInstance "SHA-256")]
    (with-open [in (java.io.FileInputStream. (str file))]
      (let [buf (byte-array 65536)]
        (loop []
          (let [n (.read in buf)]
            (when (pos? n)
              (.update digest buf 0 n)
              (recur))))))
    (apply str (map #(format "%02x" %) (.digest digest)))))

(defn command-text [& cmd]
  (try (let [{:keys [out err]} (apply process/sh cmd)]
         (str/trim (str out err)))
       (catch Exception _ nil)))

(defn parse-args [args]
  (loop [[a & more] args
         opts {:rounds 11
               :levels ["none" "advanced"]
               :scale 1.0
               :only nil}]
    (cond
      (nil? a) opts
      (= a "--light")  (recur (rest more) (assoc opts :light (str (fs/absolutize (first more)))))
      (= a "--base")   (recur (rest more) (assoc opts :base (str (fs/absolutize (first more)))))
      (= a "--branch") (recur (rest more) (assoc opts :branch (str (fs/absolutize (first more)))))
      (= a "--rounds") (recur (rest more) (assoc opts :rounds (parse-long (first more))))
      (= a "--levels") (recur (rest more) (assoc opts :levels (str/split (first more) #",")))
      (= a "--scale")  (recur (rest more) (assoc opts :scale (parse-double (first more))))
      (= a "--only")   (recur (rest more) (assoc opts :only (set (str/split (first more) #","))))
      :else (throw (ex-info (str "Unknown arg: " a) {})))))

(defn scaled-n [n scale]
  (max 100 (long (Math/round (* (double n) (double scale))))))

(defn common-header [ns-name include-data? include-escape?]
  (str
    "(ns " ns-name ")\n"
    "(def seed 1)\n"
    "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
    "(defn f0 [] (+ seed 1))\n"
    "(defn f1 [a] (+ a seed))\n"
    "(defn f2 [a b] (+ a b))\n"
    "(defn f3 [a b c] (+ a b c))\n"
    "(defn fv [a b & more] (+ a b (if more (first more) 0)))\n"
    (when include-data?
      "(def var-data {:f0 #'f0 :f1 #'f1 :f2 #'f2 :f3 #'f3 :fv #'fv})\n")
    (when include-escape?
      (str "(def escape-call (fn [v a] (v a)))\n"
           "(when (= (.-length js/process.argv) 999) (set! escape-call (fn [_ a] (+ a 1))))\n"
           "(def escape-hash (fn [v] (if (== (hash (.-sym v)) 0) 0 1)))\n"
           "(when (= (.-length js/process.argv) 999) (set! escape-hash (fn [_] 2)))\n"))
    "(defn report [id n warmup f]\n"
    "  (let [w (f warmup)\n"
    "        t0 (js/performance.now)\n"
    "        chk (f n)\n"
    "        t1 (js/performance.now)]\n"
    "    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk \"\\t\" (if (== w -1) 1 0)))))\n"))

(defn case-fn-src [{:keys [let-bind body]}]
  (let [loop-src (str "(loop [i 0 acc 0]\n"
                      "  (if (< i n)\n"
                      "    (recur (inc i) (bit-and (+ acc " body ") 0x3fffffff))\n"
                      "    acc))")]
    (if let-bind
      (str "(fn [n] (let [" let-bind "]\n" loop-src "))")
      (str "(fn [n]\n" loop-src ")"))))

(defn isolated-ns-source [c scale]
  (let [ns-name (str "var-bench.iso-" (str/replace (:id c) #"[^a-zA-Z0-9_-]" "-"))
        n (scaled-n (:n c) scale)
        w (scaled-n (:warmup c) scale)]
    (str (common-header ns-name (:uses-data c) (:uses-escape c))
         "(report \"" (:id c) "\" " n " " w " " (case-fn-src c) ")\n")))

(defn mixed-ns-source [selected-cases scale]
  (let [fn-defs (for [c selected-cases]
                  (str "(defn run-" (:id c) " [] (report \"" (:id c) "\" "
                       (scaled-n (:n c) scale) " " (scaled-n (:warmup c) scale) " "
                       (case-fn-src c) "))\n"))
        fwd-calls (str/join "\n    " (for [c selected-cases] (str "(run-" (:id c) ")")))
        rev-calls (str/join "\n    " (for [c (reverse selected-cases)] (str "(run-" (:id c) ")")))]
    (str (common-header "var-bench.mixed" true (boolean (some :uses-escape selected-cases)))
         (apply str fn-defs)
         "(let [ord (aget js/process.argv 2)]\n"
         "  (if (= ord \"rev\")\n"
         "    (do\n    " rev-calls ")\n"
         "    (do\n    " fwd-calls ")))\n")))

(defn compile-ns! [bin src-dir ns-name level out-js]
  (let [res (process/sh bin "compile" "--entry" ns-name "--source-paths" (str src-dir)
                        "--optimize" level "--no-cache")]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "Compile failed for " ns-name " (" level "):\n" (:err res)) {})))
    (spit (str out-js) (:out res))))

(defn run-node! [js-file & args]
  (let [res (apply process/sh "node" (str js-file) args)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "Node failed for " js-file ":\n" (:err res) "\n" (:out res)) {})))
    (into {}
          (for [line (str/split-lines (str/trim (:out res)))
                :when (not (str/blank? line))]
            (let [[id n-s ms-s chk-s _] (str/split line #"\t")
                  n (parse-long n-s)
                  ms (parse-double ms-s)
                  chk (parse-long chk-s)]
              [id {:n n :ms ms :ns-per-call (/ (* ms 1e6) (double n)) :chk chk}])))))

(defn stats [xs]
  (let [s (vec (sort xs))
        cnt (count s)
        med (if (odd? cnt)
              (nth s (quot cnt 2))
              (/ (+ (nth s (dec (quot cnt 2))) (nth s (quot cnt 2))) 2.0))]
    {:median med :min (first s) :max (peek s) :samples s}))

(defn fmt-ns [x]
  (cond
    (>= x 1000.0) (format "%.0f" x)
    (>= x 100.0)  (format "%.1f" x)
    :else         (format "%.2f" x)))

(defn fmt-ms [x] (format "%.2f" x))

(defn build-programs! [tmp-dir label bin selected-cases levels scale]
  (let [src-dir (fs/path tmp-dir "src")
        out-dir (fs/path tmp-dir (str "out-" label))]
    (fs/create-dirs (fs/path src-dir "var_bench"))
    (fs/create-dirs out-dir)
    ;; Write sources once
    (when-not (fs/exists? (fs/path src-dir "var_bench" "mixed.cljs"))
      (spit (str (fs/path src-dir "var_bench" "mixed.cljs"))
            (mixed-ns-source selected-cases scale))
      (doseq [c selected-cases]
        (let [file-stem (str "iso_" (str/replace (:id c) #"-" "_"))]
          (spit (str (fs/path src-dir "var_bench" (str file-stem ".cljs")))
                (isolated-ns-source c scale)))))
    ;; Compile every level
    (into {}
          (for [lvl levels]
            (let [lvl-dir (fs/path out-dir lvl)]
              (fs/create-dirs lvl-dir)
              (let [mixed-js (fs/path lvl-dir "mixed.js")]
                (compile-ns! bin src-dir "var-bench.mixed" lvl mixed-js)
                (let [iso-map (into {}
                                    (for [c selected-cases]
                                      (let [ns-name (str "var-bench.iso-" (:id c))
                                            out-js (fs/path lvl-dir (str "iso-" (:id c) ".js"))]
                                        (compile-ns! bin src-dir ns-name lvl out-js)
                                        [(:id c) out-js])))]
                  [lvl {:mixed mixed-js :iso iso-map}])))))))

(defn record-sample! [store-atom k sample]
  (swap! store-atom update k (fnil conj []) sample))

(defn verify-checksums! [checksums-atom id chk]
  (let [prev (get @checksums-atom id)]
    (if (nil? prev)
      (swap! checksums-atom assoc id chk)
      (when (not= prev chk)
        (throw (ex-info (str "Checksum mismatch for " id ": expected " prev ", got " chk) {}))))))

(defn run-single-mode! [opts selected-cases]
  (let [bin (or (:light opts) (str (fs/path repo "target/release/light-cljs")))
        _ (when-not (fs/executable? bin)
            (throw (ex-info (str "No executable binary at " bin) {})))
        tmp-dir (fs/create-temp-dir {:prefix "light-cljs-var-bench-"})]
    (try
      (let [load0 (load-average)
            _ (log (format "Compiling %d isolated + 1 mixed program at %s with %s (SHA-256 %s, load %.2f)..."
                           (count selected-cases) (str/join "," (:levels opts)) bin
                           (subs (sha256-file bin) 0 16) (first load0)))
            compiled (build-programs! tmp-dir "light" bin selected-cases (:levels opts) (:scale opts))
            load-run-start (load-average)
            samples (atom {})
            checksums (atom {})
            rounds (:rounds opts)]
        (doseq [r (range rounds)]
          (let [levels (if (even? r) (:levels opts) (reverse (:levels opts)))
                iso-order (if (even? r) selected-cases (reverse selected-cases))
                mix-orders (if (even? r) ["fwd" "rev"] ["rev" "fwd"])]
            (log (format "Round %d/%d (load %.2f)" (inc r) rounds (first (load-average))))
            (doseq [lvl levels]
              (let [{:keys [mixed iso]} (get compiled lvl)]
                ;; Alternate isolated vs mixed across rounds
                (let [run-iso (fn []
                                (doseq [c iso-order]
                                  (let [res (run-node! (get iso (:id c)))
                                        s (get res (:id c))]
                                    (verify-checksums! checksums (:id c) (:chk s))
                                    (record-sample! samples [lvl :iso (:id c)] s))))
                      run-mix (fn []
                                (doseq [ord mix-orders]
                                  (let [res (run-node! mixed ord)]
                                    (doseq [[id s] res]
                                      (verify-checksums! checksums id (:chk s))
                                      (record-sample! samples [lvl (keyword (str "mix-" ord)) id] s)))))]
                  (if (even? r)
                    (do (run-iso) (run-mix))
                    (do (run-mix) (run-iso))))))))
        (let [load-end (load-average)
              node-ver (command-text "node" "--version")
              bb-ver (command-text "bb" "--version")]
          (println (format "Binary: %s (SHA-256 %s)" bin (subs (sha256-file bin) 0 16)))
          (println (format "Node: %s | Babashka: %s | Rounds: %d | Scale: %.2f" node-ver bb-ver rounds (:scale opts)))
          (println (format "1-min load average (unreserved): compile %.2f, run %.2f -> %.2f"
                           (first load0) (first load-run-start) (first load-end)))
          (println (format "Checksums: %d/%d identical across all modes and rounds"
                           (count @checksums) (count selected-cases)))
          (println)
          (doseq [lvl (:levels opts)]
            (println (str "### Level: `" lvl "` (unreserved, " rounds " alternated rounds)"))
            (println "| Case | N | Isolated ns/call (min-max) | Iso vs ref | Mixed fwd ns/call (min-max) | Fwd vs ref | Mixed rev ns/call (min-max) | Rev vs ref |")
            (println "|---|---:|---:|---:|---:|---:|---:|---:|")
            (let [med-of (fn [mode id] (:median (stats (map :ns-per-call (get @samples [lvl mode id])))))]
              (doseq [c selected-cases]
                (let [id (:id c)
                      ref-id (:ref c)
                      n (scaled-n (:n c) (:scale opts))
                      iso-st (stats (map :ns-per-call (get @samples [lvl :iso id])))
                      fwd-st (stats (map :ns-per-call (get @samples [lvl :mix-fwd id])))
                      rev-st (stats (map :ns-per-call (get @samples [lvl :mix-rev id])))
                      iso-ratio (/ (:median iso-st) (med-of :iso ref-id))
                      fwd-ratio (/ (:median fwd-st) (med-of :mix-fwd ref-id))
                      rev-ratio (/ (:median rev-st) (med-of :mix-rev ref-id))]
                  (println (format "| `%s` | %d | %s (%s-%s) | %.2fx | %s (%s-%s) | %.2fx | %s (%s-%s) | %.2fx |"
                                   id n
                                   (fmt-ns (:median iso-st)) (fmt-ns (:min iso-st)) (fmt-ns (:max iso-st)) iso-ratio
                                   (fmt-ns (:median fwd-st)) (fmt-ns (:min fwd-st)) (fmt-ns (:max fwd-st)) fwd-ratio
                                   (fmt-ns (:median rev-st)) (fmt-ns (:min rev-st)) (fmt-ns (:max rev-st)) rev-ratio)))))
            (println))))
      (finally
        (fs/delete-tree tmp-dir)))))

(defn run-compare-mode! [opts selected-cases]
  (let [base-bin (:base opts)
        branch-bin (:branch opts)
        _ (when-not (and (fs/executable? base-bin) (fs/executable? branch-bin))
            (throw (ex-info "Both --base and --branch must be executable binaries" {})))
        tmp-dir (fs/create-temp-dir {:prefix "light-cljs-var-cmp-"})]
    (try
      (let [load0 (load-average)
            _ (log (format "Compiling base (%s) and branch (%s) at %s (load %.2f)..."
                           (subs (sha256-file base-bin) 0 16)
                           (subs (sha256-file branch-bin) 0 16)
                           (str/join "," (:levels opts)) (first load0)))
            base-c (build-programs! tmp-dir "base" base-bin selected-cases (:levels opts) (:scale opts))
            branch-c (build-programs! tmp-dir "branch" branch-bin selected-cases (:levels opts) (:scale opts))
            load-run-start (load-average)
            samples (atom {})
            checksums (atom {})
            rounds (:rounds opts)]
        (doseq [r (range rounds)]
          (let [pair (if (even? r) [[:base base-c] [:branch branch-c]] [[:branch branch-c] [:base base-c]])
                levels (if (even? r) (:levels opts) (reverse (:levels opts)))
                iso-order (if (even? r) selected-cases (reverse selected-cases))
                mix-orders (if (even? r) ["fwd" "rev"] ["rev" "fwd"])]
            (log (format "Round %d/%d (load %.2f)" (inc r) rounds (first (load-average))))
            (doseq [lvl levels]
              ;; Alternate isolated case-by-case between base and branch
              (doseq [c iso-order]
                (doseq [[who comp-map] pair]
                  (let [res (run-node! (get-in comp-map [lvl :iso (:id c)]))
                        s (get res (:id c))]
                    (verify-checksums! checksums (:id c) (:chk s))
                    (record-sample! samples [who lvl :iso (:id c)] s))))
              ;; Alternate mixed fwd/rev between base and branch
              (doseq [ord mix-orders]
                (doseq [[who comp-map] pair]
                  (let [res (run-node! (get-in comp-map [lvl :mixed]) ord)]
                    (doseq [[id s] res]
                      (verify-checksums! checksums id (:chk s))
                      (record-sample! samples [who lvl (keyword (str "mix-" ord)) id] s))))))))
        (let [load-end (load-average)
              node-ver (command-text "node" "--version")
              bb-ver (command-text "bb" "--version")
              slower-non-overlap (atom 0)
              total-rows (atom 0)]
          (println (format "Base: %s (SHA-256 %s)" base-bin (subs (sha256-file base-bin) 0 16)))
          (println (format "Branch: %s (SHA-256 %s)" branch-bin (subs (sha256-file branch-bin) 0 16)))
          (println (format "Node: %s | Babashka: %s | Rounds: %d | Scale: %.2f" node-ver bb-ver rounds (:scale opts)))
          (println (format "1-min load average (unreserved): compile %.2f, run %.2f -> %.2f"
                           (first load0) (first load-run-start) (first load-end)))
          (println (format "Checksums: %d/%d identical across base, branch, levels, modes, and rounds"
                           (count @checksums) (count selected-cases)))
          (println)
          (doseq [lvl (:levels opts)
                  mode [:iso :mix-fwd :mix-rev]]
            (println (format "### Level `%s` — `%s` (unreserved, %d alternated rounds)" lvl (name mode) rounds))
            (println "| Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Branch vs ref | Overlap? |")
            (println "|---|---:|---:|---:|---:|---:|---|")
            (let [branch-med (fn [id] (:median (stats (map :ns-per-call (get @samples [:branch lvl mode id])))))]
              (doseq [c selected-cases]
                (let [id (:id c)
                      ref-id (:ref c)
                      n (scaled-n (:n c) (:scale opts))
                      b0 (stats (map :ns-per-call (get @samples [:base lvl mode id])))
                      b1 (stats (map :ns-per-call (get @samples [:branch lvl mode id])))
                      ratio (/ (:median b1) (:median b0))
                      vs-ref (/ (:median b1) (branch-med ref-id))
                      overlap? (and (<= (:min b0) (:max b1)) (<= (:min b1) (:max b0)))
                      slower? (and (not overlap?) (> (:min b1) (:max b0)))]
                  (swap! total-rows inc)
                  (when slower? (swap! slower-non-overlap inc))
                  (println (format "| `%s` | %d | %s (%s-%s) | %s (%s-%s) | %.3fx | %.2fx | %s |"
                                   id n
                                   (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                                   (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                                   ratio vs-ref
                                   (cond slower? "SLOWER (no overlap)"
                                         (not overlap?) "faster (no overlap)"
                                         :else "overlap"))))))
            (println))
          (println (format "Summary: %d/%d rows non-overlapping slower." @slower-non-overlap @total-rows))))
      (finally
        (fs/delete-tree tmp-dir)))))

(let [opts (parse-args *command-line-args*)
      selected (if-let [only (:only opts)]
                 (filterv #(contains? only (:id %)) cases)
                 cases)]
  (if (or (:base opts) (:branch opts))
    (run-compare-mode! opts selected)
    (run-single-mode! opts selected)))
