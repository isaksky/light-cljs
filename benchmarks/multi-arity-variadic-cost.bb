#!/usr/bin/env bb
;; Measure the per-call cost of multi-arity variadic functions (at fixed and
;; variadic arities, directly, through a dispatcher, and via `apply`), plus
;; `str`/`conj`/`assoc` core calls at 1, 2, 3, and 5 arguments, at `none` and
;; `advanced`, in isolated programs and one mixed program run in two orders
;; (`fwd` and `rev`), across alternated rounds.
;;
;; Usage:
;;   bb benchmarks/multi-arity-variadic-cost.bb --base BIN_A --branch BIN_B [--rounds 11] [--levels none,advanced]
;;
;; Never waits for a quiet machine: records the 1-minute load average before and
;; after every phase so all figures are labelled unreserved.
(ns multi-arity-variadic-cost
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.string :as str]))

(def here (fs/parent (fs/absolutize *file*)))
(def repo (fs/parent here))
(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(def cases
  [;; Multi-arity variadic function with a gap (arities [a b] and [a b c & xs]),
   ;; called through its dispatcher (stored in a map so `advanced` keeps the
   ;; `arguments.length` switch) and directly.
   {:id "gap-disp-fixed-2"    :group :gap-disp   :n 1000000 :warmup 40000 :uses-data true
    :let-bind "f (:gap fns)"  :body "(f i 7)"}
   {:id "gap-disp-var-3"      :group :gap-disp   :n 500000  :warmup 20000 :uses-data true
    :let-bind "f (:gap fns)"  :body "(f i 7 13)"}
   {:id "gap-disp-var-5"      :group :gap-disp   :n 300000  :warmup 15000 :uses-data true
    :let-bind "f (:gap fns)"  :body "(f i 7 13 19 23)"}
   {:id "gap-direct-fixed-2"  :group :gap-direct :n 1500000 :warmup 50000
    :body "(f-gap i 7)"}
   {:id "gap-direct-var-3"    :group :gap-direct :n 500000  :warmup 20000
    :body "(f-gap i 7 13)"}
   {:id "gap-direct-var-5"    :group :gap-direct :n 300000  :warmup 15000
    :body "(f-gap i 7 13 19 23)"}

   ;; Gapless multi-arity variadic function ([] [a] [a b & xs]) through dispatcher
   {:id "nogap-disp-fixed-1"  :group :nogap-disp :n 1000000 :warmup 40000 :uses-data true
    :let-bind "f (:nogap fns)" :body "(f i)"}
   {:id "nogap-disp-var-5"    :group :nogap-disp :n 300000  :warmup 15000 :uses-data true
    :let-bind "f (:nogap fns)" :body "(f i 7 13 19 23)"}

   ;; Large-gap multi-arity variadic function ([a] and [a b c d e f g & xs],
   ;; 6 uncovered counts 0, 2, 3, 4, 5, 6) through dispatcher
   {:id "wide-disp-fixed-1"   :group :wide-disp  :n 1000000 :warmup 40000 :uses-data true
    :let-bind "f (:wide fns)" :body "(f i)"}
   {:id "wide-disp-var-7"     :group :wide-disp  :n 500000  :warmup 20000 :uses-data true
    :let-bind "f (:wide fns)" :body "(f i 2 3 4 5 6 7)"}
   {:id "wide-disp-var-9"     :group :wide-disp  :n 300000  :warmup 15000 :uses-data true
    :let-bind "f (:wide fns)" :body "(f i 2 3 4 5 6 7 8 9)"}

   ;; `apply` on the gapped multi-arity variadic function
   {:id "apply-gap-fixed-2"   :group :apply      :n 400000  :warmup 20000
    :let-bind "t1 [7]"        :body "(apply f-gap i t1)"}
   {:id "apply-gap-var-3"     :group :apply      :n 300000  :warmup 15000
    :let-bind "t2 [7 13]"     :body "(apply f-gap i t2)"}
   {:id "apply-gap-var-5"     :group :apply      :n 200000  :warmup 10000
    :let-bind "t4 [7 13 19 23]" :body "(apply f-gap i t4)"}

   ;; Core str / conj / assoc calls at 1, 2, 3, and 5 arguments
   {:id "str-1"               :group :core       :n 400000  :warmup 20000
    :body "(.-length (str i))"}
   {:id "str-2"               :group :core       :n 300000  :warmup 15000
    :body "(.-length (str i \"a\"))"}
   {:id "str-5"               :group :core       :n 200000  :warmup 10000
    :body "(.-length (str i \"a\" \"b\" \"c\" \"d\"))"}
   {:id "conj-1"              :group :core       :n 1000000 :warmup 40000
    :let-bind "v [1 2]"       :body "(count (conj v))"}
   {:id "conj-2"              :group :core       :n 400000  :warmup 20000
    :let-bind "v [1 2]"       :body "(count (conj v i))"}
   {:id "conj-5"              :group :core       :n 200000  :warmup 10000
    :let-bind "v [1 2]"       :body "(count (conj v i 3 4 5))"}
   {:id "assoc-3"             :group :core       :n 300000  :warmup 15000
    :let-bind "m {:a 1 :b 2}" :body "(count (assoc m :c i))"}
   {:id "assoc-5"             :group :core       :n 200000  :warmup 10000
    :let-bind "m {:a 1 :b 2}" :body "(count (assoc m :c i :d 4))"}])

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
      (= a "--base")   (recur (rest more) (assoc opts :base (str (fs/absolutize (first more)))))
      (= a "--branch") (recur (rest more) (assoc opts :branch (str (fs/absolutize (first more)))))
      (= a "--rounds") (recur (rest more) (assoc opts :rounds (parse-long (first more))))
      (= a "--levels") (recur (rest more) (assoc opts :levels (str/split (first more) #",")))
      (= a "--scale")  (recur (rest more) (assoc opts :scale (parse-double (first more))))
      (= a "--only")   (recur (rest more) (assoc opts :only (set (str/split (first more) #","))))
      :else (throw (ex-info (str "Unknown arg: " a) {})))))

(defn scaled-n [n scale]
  (max 100 (long (Math/round (* (double n) (double scale))))))

(defn common-header [ns-name include-data?]
  (str
    "(ns " ns-name ")\n"
    "(def seed 1)\n"
    "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
    "(defn f-gap\n"
    "  ([a b] (+ a b seed))\n"
    "  ([a b c & xs] (+ a b c (if xs (first xs) 0) seed)))\n"
    "(defn f-nogap\n"
    "  ([] seed)\n"
    "  ([a] (+ a seed))\n"
    "  ([a b & xs] (+ a b (if xs (first xs) 0) seed)))\n"
    "(defn f-wide\n"
    "  ([a] (+ a seed))\n"
    "  ([a b c d e f g & xs] (+ a b c d e f g (if xs (first xs) 0) seed)))\n"
    (when include-data?
      "(def fns {:gap f-gap :nogap f-nogap :wide f-wide})\n")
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
  (let [ns-name (str "mv-bench.iso-" (str/replace (:id c) #"[^a-zA-Z0-9_-]" "-"))
        n (scaled-n (:n c) scale)
        w (scaled-n (:warmup c) scale)]
    (str (common-header ns-name (:uses-data c))
         "(report \"" (:id c) "\" " n " " w " " (case-fn-src c) ")\n")))

(defn mixed-ns-source [selected-cases scale]
  (let [fn-defs (for [c selected-cases]
                  (str "(defn run-" (:id c) " [] (report \"" (:id c) "\" "
                       (scaled-n (:n c) scale) " " (scaled-n (:warmup c) scale) " "
                       (case-fn-src c) "))\n"))
        fwd-calls (str/join "\n    " (for [c selected-cases] (str "(run-" (:id c) ")")))
        rev-calls (str/join "\n    " (for [c (reverse selected-cases)] (str "(run-" (:id c) ")")))]
    (str (common-header "mv-bench.mixed" true)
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

(defn build-programs! [tmp-dir label bin selected-cases levels scale]
  (let [src-dir (fs/path tmp-dir "src")
        out-dir (fs/path tmp-dir (str "out-" label))]
    (fs/create-dirs (fs/path src-dir "mv_bench"))
    (fs/create-dirs out-dir)
    (when-not (fs/exists? (fs/path src-dir "mv_bench" "mixed.cljs"))
      (spit (str (fs/path src-dir "mv_bench" "mixed.cljs"))
            (mixed-ns-source selected-cases scale))
      (doseq [c selected-cases]
        (let [file-stem (str "iso_" (str/replace (:id c) #"-" "_"))]
          (spit (str (fs/path src-dir "mv_bench" (str file-stem ".cljs")))
                (isolated-ns-source c scale)))))
    (into {}
          (for [lvl levels]
            (let [lvl-dir (fs/path out-dir lvl)]
              (fs/create-dirs lvl-dir)
              (let [mixed-js (fs/path lvl-dir "mixed.js")]
                (compile-ns! bin src-dir "mv-bench.mixed" lvl mixed-js)
                (let [iso-map (into {}
                                    (for [c selected-cases]
                                      (let [ns-name (str "mv-bench.iso-" (:id c))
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

(defn run-compare! [opts selected-cases]
  (let [base-bin (:base opts)
        branch-bin (:branch opts)
        _ (when-not (and base-bin branch-bin (fs/executable? base-bin) (fs/executable? branch-bin))
            (throw (ex-info "Both --base and --branch must be executable binaries" {})))
        tmp-dir (fs/create-temp-dir {:prefix "light-cljs-mv-cmp-"})]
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
              (doseq [c iso-order]
                (doseq [[who comp-map] pair]
                  (let [res (run-node! (get-in comp-map [lvl :iso (:id c)]))
                        s (get res (:id c))]
                    (verify-checksums! checksums (:id c) (:chk s))
                    (record-sample! samples [who lvl :iso (:id c)] s))))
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
              total-rows (atom 0)
              notable (atom [])]
          (println (format "Base: %s (SHA-256 %s)" base-bin (subs (sha256-file base-bin) 0 16)))
          (println (format "Branch: %s (SHA-256 %s)" branch-bin (subs (sha256-file branch-bin) 0 16)))
          (println (format "Node: %s | Babashka: %s | Rounds: %d | Scale: %.2f" node-ver bb-ver rounds (:scale opts)))
          (println (format "1-min load average (unreserved): compile %.2f, run %.2f -> %.2f"
                           (first load0) (first load-run-start) (first load-end)))
          (println (format "Checksums: %d/%d identical across base, branch, levels, modes, and rounds"
                           (count @checksums) (count selected-cases)))
          (println)
          (doseq [lvl (:levels opts)]
            (println (format "### Level `%s` (unreserved, %d alternated rounds)" lvl rounds))
            (println "| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |")
            (println "|---|---:|---:|---:|---:|")
            (doseq [c selected-cases]
              (let [id (:id c)
                    n (scaled-n (:n c) (:scale opts))
                    cell (fn [mode]
                           (let [b0 (stats (map :ns-per-call (get @samples [:base lvl mode id])))
                                 b1 (stats (map :ns-per-call (get @samples [:branch lvl mode id])))
                                 ratio (/ (:median b1) (:median b0))
                                 overlap? (and (<= (:min b0) (:max b1)) (<= (:min b1) (:max b0)))
                                 slower? (and (not overlap?) (> (:min b1) (:max b0)))
                                 sign (cond (> ratio 1.0) "slower" (< ratio 1.0) "faster" :else "same")]
                             (swap! total-rows inc)
                             (when slower? (swap! slower-non-overlap inc))
                             (when (or (>= ratio 1.02) (<= ratio (/ 1.0 1.02)))
                               (swap! notable conj {:lvl lvl :mode (name mode) :id id :n n
                                                    :b0 b0 :b1 b1 :ratio ratio :sign sign
                                                    :overlap (cond slower? "SLOWER (no overlap)"
                                                                   (not overlap?) "faster (no overlap)"
                                                                   :else "overlap")}))
                             (format "`%s (%s-%s) -> %s (%s-%s)` (%.3fx)"
                                     (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                                     (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                                     ratio)))]
                (println (format "| `%s` | %d | %s | %s | %s |"
                                 id n (cell :iso) (cell :mix-fwd) (cell :mix-rev)))))
            (println))
          (println (format "### Rows with point estimate >= 1.02x or <= 0.980x (%d/%d rows)"
                           (count @notable) @total-rows))
          (if (empty? @notable)
            (println "None.")
            (do
              (println "| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |")
              (println "|---|---|---|---:|---:|---:|---:|---|---|")
              (doseq [{:keys [lvl mode id n b0 b1 ratio sign overlap]} @notable]
                (println (format "| `%s` | `%s` | `%s` | %d | %s (%s-%s) | %s (%s-%s) | %.3fx | %s | %s |"
                                 lvl mode id n
                                 (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                                 (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                                 ratio sign overlap)))))
          (println)
          (println (format "Summary: %d/%d rows non-overlapping slower." @slower-non-overlap @total-rows))))
      (finally
        (fs/delete-tree tmp-dir)))))

(let [opts (parse-args *command-line-args*)
      selected (if-let [only (:only opts)]
                 (filterv #(contains? only (:id %)) cases)
                 cases)]
  (run-compare! opts selected))
