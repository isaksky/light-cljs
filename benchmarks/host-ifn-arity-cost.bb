#!/usr/bin/env bb
;; Measure the per-call cost of:
;; - correct-count calls on single-arity host IFn extensions (array, default, JS class)
;; - overloaded host IFn extensions (string fixed-multi, number fixed+variadic, JS class)
;; - single-arity non-IFn protocol calls on host types (array, JS class)
;; - deftype protocol and IFn calls
;; across `none` and `advanced`, in isolated programs and one mixed program run
;; in two orders (`fwd` and `rev`), across 11 alternated rounds.
;;
;; Usage:
;;   bb benchmarks/host-ifn-arity-cost.bb --base BIN_A --branch BIN_B [--rounds 11] [--levels none,advanced]
;;
;; Never waits for a quiet machine: records the 1-minute load average before and
;; after every phase so all figures are labelled unreserved.
(ns host-ifn-arity-cost
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.string :as str]))

(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(def cases
  [{:id "host-ifn-single-array"          :n 300000 :warmup 15000
    :let-bind "a arr"                    :body "(-invoke a i)"}
   {:id "host-ifn-single-default"        :n 300000 :warmup 15000
    :let-bind "d true"                   :body "(-invoke d i)"}
   {:id "host-ifn-single-jsclass-call"   :n 400000 :warmup 20000
    :let-bind "b hbox"                   :body "(b i)"}
   {:id "host-ifn-single-jsclass-invoke" :n 300000 :warmup 15000
    :let-bind "b hbox"                   :body "(-invoke b i)"}
   {:id "host-ifn-over-string"           :n 300000 :warmup 15000
    :let-bind "s \"abc\""                :body "(-invoke s i)"}
   {:id "host-ifn-over-number-var"       :n 200000 :warmup 10000
    :let-bind "k 5"                      :body "(-invoke k i 7)"}
   {:id "host-ifn-over-jsclass"          :n 400000 :warmup 20000
    :let-bind "b obox"                   :body "(b i)"}
   {:id "host-proto-single-array"        :n 400000 :warmup 20000
    :let-bind "a arr"                    :body "(-hp-step a i)"}
   {:id "host-proto-single-jsclass"      :n 400000 :warmup 20000
    :let-bind "b pbox"                   :body "(-hp-step b i)"}
   {:id "deftype-proto-call"             :n 500000 :warmup 25000
    :let-bind "d dt-proto"               :body "(-hp-step d i)"}
   {:id "deftype-ifn-call"               :n 500000 :warmup 25000
    :let-bind "d dt-ifn"                 :body "(d i)"}])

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
      (= a "--allow-same-probe") (recur more (assoc opts :allow-same-probe true))
      :else (throw (ex-info (str "Unknown arg: " a) {})))))

(defn scaled-n [n scale]
  (max 100 (long (Math/round (* (double n) (double scale))))))

(defn common-header [ns-name]
  (str
    "(ns " ns-name ")\n"
    "(def seed 1)\n"
    "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
    "(defprotocol IHostProto (-hp-step [this x]))\n"
    "(def HostBox (js/eval \"(class HostBox { constructor(v) { this.v = v; } })\"))\n"
    "(def OverBox (js/eval \"(class OverBox { constructor(v) { this.v = v; } })\"))\n"
    "(def ProtoBox (js/eval \"(class ProtoBox { constructor(v) { this.v = v; } })\"))\n"
    "(extend-type array\n"
    "  IFn (-invoke ([a x] (+ (alength a) x seed)))\n"
    "  IHostProto (-hp-step [a x] (+ (alength a) x seed)))\n"
    "(extend-type default\n"
    "  IFn (-invoke ([v x] (+ (if v 3 1) x seed))))\n"
    "(extend-type string\n"
    "  IFn (-invoke ([s x] (+ (.-length s) x seed)) ([s x y] (+ (.-length s) x y seed))))\n"
    "(extend-type number\n"
    "  IFn (-invoke ([n x] (+ n x seed)) ([n x & xs] (+ n x (if xs (first xs) 0) seed))))\n"
    "(extend-type HostBox\n"
    "  IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
    "(extend-type OverBox\n"
    "  IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
    "(extend-type ProtoBox\n"
    "  IHostProto (-hp-step [b x] (+ (.-v b) x seed)))\n"
    "(deftype StepBox [v]\n"
    "  IHostProto (-hp-step [_ x] (+ v x seed)))\n"
    "(deftype IfnBox [v]\n"
    "  IFn (-invoke [_ x] (+ v x seed)))\n"
    "(def arr #js [10 20 30])\n"
    "(def hbox (HostBox. 11))\n"
    "(def obox (OverBox. 13))\n"
    "(def pbox (ProtoBox. 17))\n"
    "(def dt-proto (StepBox. 19))\n"
    "(def dt-ifn (IfnBox. 23))\n"
    "(defn report [id n warmup f]\n"
    "  (let [w (f warmup)\n"
    "        t0 (js/performance.now)\n"
    "        chk (f n)\n"
    "        t1 (js/performance.now)]\n"
    "    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk \"\\t\" (if (== w -1) 1 0)))))\n"))

(defn iso-header [ns-name id]
  (case id
    "host-proto-single-array"
    (str "(ns " ns-name ")\n"
         "(def seed 1)\n"
         "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
         "(defprotocol IHostProto (-hp-step [this x]))\n"
         "(extend-type array IHostProto (-hp-step [a x] (+ (alength a) x seed)))\n"
         "(def arr #js [10 20 30])\n"
         "(defn report [id n warmup f]\n"
         "  (let [w (f warmup) t0 (js/performance.now) chk (f n) t1 (js/performance.now)]\n"
         "    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk \"\\t\" (if (== w -1) 1 0)))))\n")
    "host-proto-single-jsclass"
    (str "(ns " ns-name ")\n"
         "(def seed 1)\n"
         "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
         "(defprotocol IHostProto (-hp-step [this x]))\n"
         "(def ProtoBox (js/eval \"(class ProtoBox { constructor(v) { this.v = v; } })\"))\n"
         "(extend-type ProtoBox IHostProto (-hp-step [b x] (+ (.-v b) x seed)))\n"
         "(def pbox (ProtoBox. 17))\n"
         "(defn report [id n warmup f]\n"
         "  (let [w (f warmup) t0 (js/performance.now) chk (f n) t1 (js/performance.now)]\n"
         "    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk \"\\t\" (if (== w -1) 1 0)))))\n")
    "deftype-proto-call"
    (str "(ns " ns-name ")\n"
         "(def seed 1)\n"
         "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
         "(defprotocol IHostProto (-hp-step [this x]))\n"
         "(deftype StepBox [v] IHostProto (-hp-step [_ x] (+ v x seed)))\n"
         "(def dt-proto (StepBox. 19))\n"
         "(defn report [id n warmup f]\n"
         "  (let [w (f warmup) t0 (js/performance.now) chk (f n) t1 (js/performance.now)]\n"
         "    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk \"\\t\" (if (== w -1) 1 0)))))\n")
    "deftype-ifn-call"
    (str "(ns " ns-name ")\n"
         "(def seed 1)\n"
         "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
         "(deftype IfnBox [v] IFn (-invoke [_ x] (+ v x seed)))\n"
         "(def dt-ifn (IfnBox. 23))\n"
         "(defn report [id n warmup f]\n"
         "  (let [w (f warmup) t0 (js/performance.now) chk (f n) t1 (js/performance.now)]\n"
         "    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk \"\\t\" (if (== w -1) 1 0)))))\n")
    (common-header ns-name)))

(defn case-fn-src [{:keys [let-bind body]}]
  (let [loop-src (str "(loop [i 0 acc 0]\n"
                      "  (if (< i n)\n"
                      "    (recur (inc i) (bit-and (+ acc " body ") 0x3fffffff))\n"
                      "    acc))")]
    (if let-bind
      (str "(fn [n] (let [" let-bind "]\n" loop-src "))")
      (str "(fn [n]\n" loop-src ")"))))

(defn isolated-ns-source [c scale]
  (let [ns-name (str "hi-bench.iso-" (str/replace (:id c) #"[^a-zA-Z0-9_-]" "-"))
        n (scaled-n (:n c) scale)
        w (scaled-n (:warmup c) scale)]
    (str (iso-header ns-name (:id c))
         "(report \"" (:id c) "\" " n " " w " " (case-fn-src c) ")\n")))

(defn mixed-ns-source [selected-cases scale]
  (let [fn-defs (for [c selected-cases]
                  (str "(defn run-" (:id c) " [] (report \"" (:id c) "\" "
                       (scaled-n (:n c) scale) " " (scaled-n (:warmup c) scale) " "
                       (case-fn-src c) "))\n"))
        fwd-calls (str/join "\n    " (for [c selected-cases] (str "(run-" (:id c) ")")))
        rev-calls (str/join "\n    " (for [c (reverse selected-cases)] (str "(run-" (:id c) ")")))]
    (str (common-header "hi-bench.mixed")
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

(defn verify-embedded-runtime! [tmp-dir base-bin branch-bin allow-same?]
  (let [src-dir (fs/path tmp-dir "probe-src")
        _ (fs/create-dirs (fs/path src-dir "probe"))
        probe-src "(ns probe.check)\n(extend-type array IFn (-invoke ([a x] [(alength a) x])))\n(def B (js/eval \"(class B { constructor(v) { this.v = v; } })\"))\n(extend-type B IFn (-invoke ([b x] [(.-v b) x])))\n(defn safe [f] (try (f) (catch :default e (.-message e))))\n(js/console.log (pr-str [(safe #(-invoke #js [1] 1 2)) (safe #((B. 1) 1 2))]))\n"
        _ (spit (str (fs/path src-dir "probe" "check.cljs")) probe-src)
        run-probe (fn [label bin]
                    (let [out-js (fs/path tmp-dir (str "probe-" label ".js"))]
                      (compile-ns! bin src-dir "probe.check" "advanced" out-js)
                      (str/trim (:out (process/sh "node" (str out-js))))))
        base-out (run-probe "base" base-bin)
        branch-out (run-probe "branch" branch-bin)]
    (log (format "Runtime embed probe: base=%s | branch=%s" base-out branch-out))
    (when-not (= branch-out "[\"Invalid arity: 2\" \"Invalid arity: 2\"]")
      (throw (ex-info (str "Branch binary did not embed strict host IFn runtime: " branch-out) {})))
    (when (and (not allow-same?) (= base-out branch-out))
      (throw (ex-info (str "Base binary unexpectedly matched branch probe: " base-out) {})))
    {:base base-out :branch branch-out}))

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
    (fs/create-dirs (fs/path src-dir "hi_bench"))
    (fs/create-dirs out-dir)
    (when-not (fs/exists? (fs/path src-dir "hi_bench" "mixed.cljs"))
      (spit (str (fs/path src-dir "hi_bench" "mixed.cljs"))
            (mixed-ns-source selected-cases scale))
      (doseq [c selected-cases]
        (let [file-stem (str "iso_" (str/replace (:id c) #"-" "_"))]
          (spit (str (fs/path src-dir "hi_bench" (str file-stem ".cljs")))
                (isolated-ns-source c scale)))))
    (into {}
          (for [lvl levels]
            (let [lvl-dir (fs/path out-dir lvl)]
              (fs/create-dirs lvl-dir)
              (let [mixed-js (fs/path lvl-dir "mixed.js")]
                (compile-ns! bin src-dir "hi-bench.mixed" lvl mixed-js)
                (let [iso-map (into {}
                                    (for [c selected-cases]
                                      (let [ns-name (str "hi-bench.iso-" (:id c))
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
        tmp-dir (fs/create-temp-dir {:prefix "light-cljs-hi-cmp-"})]
    (try
      (let [probe (verify-embedded-runtime! tmp-dir base-bin branch-bin (:allow-same-probe opts))
            load0 (load-average)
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
          (println (format "Embedded-runtime probe: base=%s | branch=%s" (:base probe) (:branch probe)))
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
          (println "### Sign of all 3 orders for every `host-ifn-*` row")
          (println "| Level | Case | `iso` | `mix-fwd` | `mix-rev` |")
          (println "|---|---|---|---|---|")
          (doseq [lvl (:levels opts)
                  c selected-cases
                  :when (str/starts-with? (:id c) "host-ifn-")]
            (let [id (:id c)
                  fmt-sign (fn [mode]
                             (let [b0 (stats (map :ns-per-call (get @samples [:base lvl mode id])))
                                   b1 (stats (map :ns-per-call (get @samples [:branch lvl mode id])))
                                   ratio (/ (:median b1) (:median b0))
                                   sign (cond (> ratio 1.0) "slower" (< ratio 1.0) "faster" :else "same")]
                               (format "%.3fx (%s)" ratio sign)))]
              (println (format "| `%s` | `%s` | %s | %s | %s |"
                               lvl id (fmt-sign :iso) (fmt-sign :mix-fwd) (fmt-sign :mix-rev)))))
          (println)
          (println (format "Summary: %d/%d rows non-overlapping slower." @slower-non-overlap @total-rows))))
      (finally
        (fs/delete-tree tmp-dir)))))

(let [opts (parse-args *command-line-args*)
      selected (if-let [only (:only opts)]
                 (filterv #(contains? only (:id %)) cases)
                 cases)]
  (run-compare! opts selected))
