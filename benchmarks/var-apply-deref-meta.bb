#!/usr/bin/env bb
;; Head-to-head benchmark for apply-bench (22 cases: plain/var/keyword/map/record/
;; multimethod across vector/list/lazy 2-arg, 25-arg, and variadic tails) and
;; deref-meta (10 cases: atom, delay, volatile, reduced, const/mutable Var deref,
;; and meta on const/mutable/with-meta/Var-ctor Vars).
;;
;; Usage:
;;   bb benchmarks/var-apply-deref-meta.bb --base BIN_A --branch BIN_B
;;     [--rounds 11] [--levels none,advanced] [--suite all|apply|deref-meta]
;;
;; Never waits for a quiet machine: records the 1-minute load average before and
;; after every phase so all figures are labelled unreserved.
(ns var-apply-deref-meta
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.string :as str]))

(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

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

(def apply-header
  (str
    "(def seed 1)\n"
    "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
    "(defn f2 [a b] (+ a b seed))\n"
    "(defn f25 [a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 a17 a18 a19 a20 a21 a22 a23 a24 a25]\n"
    "  (+ a1 a13 a25 seed))\n"
    "(defn fv [a b & more] (+ a b (if more (first more) 0) seed))\n"
    "(defrecord Rec [a b]\n"
    "  IFn\n"
    "  (-invoke [_ x y] (+ a b x y)))\n"
    "(def rec-val (Rec. 10 20))\n"
    "(def map-val {:a 10 :b 20})\n"
    "(defmulti mm (fn [x y] (bit-and x 1)))\n"
    "(defmethod mm 0 [x y] (+ x y 1))\n"
    "(defmethod mm 1 [x y] (+ x y 2))\n"
    "(def vec2 [3 4])\n"
    "(def list2 '(3 4))\n"
    "(def vec25 [1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25])\n"
    "(def list25 '(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25))\n"
    "(def kw-vec2 [map-val 0])\n"
    "(def kw-list2 (list map-val 0))\n"
    "(def map-vec2 [:a 0])\n"
    "(def map-list2 '(:a 0))\n"
    "(def mm-vec2 [1 5])\n"
    "(def mm-list2 '(1 5))\n"
    "(def var-data {:f2 #'f2 :f25 #'f25 :fv #'fv})\n"
    "(defn report [id n warmup f]\n"
    "  (let [w (f warmup)\n"
    "        t0 (js/performance.now)\n"
    "        chk (f n)\n"
    "        t1 (js/performance.now)]\n"
    "    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk \"\\t\" (if (== w -1) 1 0)))))\n"))

(def apply-cases
  [{:id "plain-vec-2"       :n 500000 :warmup 20000 :body "(apply f2 vec2)"}
   {:id "plain-vec-25"      :n 100000 :warmup 5000  :body "(apply f25 vec25)"}
   {:id "plain-list-2"      :n 500000 :warmup 20000 :body "(apply f2 list2)"}
   {:id "plain-list-25"     :n 100000 :warmup 5000  :body "(apply f25 list25)"}
   {:id "plain-lazy-2"      :n 100000 :warmup 5000  :body "(apply f2 (map inc vec2))"}
   {:id "plain-lazy-25"     :n 100000 :warmup 5000  :body "(apply f25 (map inc vec25))"}
   {:id "plain-var-lazy"    :n 100000 :warmup 5000  :body "(apply fv 1 (map inc vec2))"}
   {:id "var-vec-2"         :n 300000 :warmup 10000 :let-bind "vf (:f2 var-data)" :body "(apply vf vec2)"}
   {:id "var-vec-25"        :n 80000  :warmup 4000  :let-bind "vf (:f25 var-data)" :body "(apply vf vec25)"}
   {:id "var-list-2"        :n 200000 :warmup 10000 :let-bind "vf (:f2 var-data)" :body "(apply vf list2)"}
   {:id "var-list-25"       :n 80000  :warmup 4000  :let-bind "vf (:f25 var-data)" :body "(apply vf list25)"}
   {:id "var-lazy-2"        :n 100000 :warmup 5000  :let-bind "vf (:f2 var-data)" :body "(apply vf (map inc vec2))"}
   {:id "var-lazy-25"       :n 80000  :warmup 4000  :let-bind "vf (:f25 var-data)" :body "(apply vf (map inc vec25))"}
   {:id "var-variadic-lazy" :n 80000  :warmup 4000  :let-bind "vf (:fv var-data)" :body "(apply vf 1 (map inc vec2))"}
   {:id "kw-vec-2"          :n 300000 :warmup 10000 :body "(apply :a kw-vec2)"}
   {:id "kw-list-2"         :n 300000 :warmup 10000 :body "(apply :a kw-list2)"}
   {:id "map-vec-2"         :n 300000 :warmup 10000 :body "(apply map-val map-vec2)"}
   {:id "map-list-2"        :n 300000 :warmup 10000 :body "(apply map-val map-list2)"}
   {:id "rec-vec-2"         :n 300000 :warmup 10000 :body "(apply rec-val vec2)"}
   {:id "rec-list-2"        :n 300000 :warmup 10000 :body "(apply rec-val list2)"}
   {:id "mm-vec-2"          :n 200000 :warmup 10000 :body "(apply mm mm-vec2)"}
   {:id "mm-list-2"         :n 200000 :warmup 10000 :body "(apply mm mm-list2)"}])

(def deref-meta-header
  (str
    "(def seed 1)\n"
    "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
    "(def a-box (atom 7))\n"
    "(def d-box (delay (+ seed 6)))\n"
    "(def v-box (volatile! 7))\n"
    "(def r-box (reduced 7))\n"
    "(def ^{:doc \"const doc\"} const-val 7)\n"
    "(def ^{:doc \"mut doc\"} mut-val 7)\n"
    "(when (= (.-length js/process.argv) 999) (set! mut-val 8))\n"
    "(def held {:c #'const-val :m #'mut-val\n"
    "           :wm (with-meta #'const-val {:tag 7})\n"
    "           :ctor (cljs.core/Var. (fn [] (+ seed 6)) 'bench/ctor {:tag 7})})\n"
    "(defn report [id n warmup f]\n"
    "  (let [w (f warmup)\n"
    "        t0 (js/performance.now)\n"
    "        chk (f n)\n"
    "        t1 (js/performance.now)]\n"
    "    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk \"\\t\" (if (== w -1) 1 0)))))\n"))

(def deref-meta-cases
  [{:id "deref-atom"         :n 1000000 :warmup 50000 :body "@a-box"}
   {:id "deref-delay"        :n 1000000 :warmup 50000 :body "@d-box"}
   {:id "deref-volatile"     :n 1000000 :warmup 50000 :body "@v-box"}
   {:id "deref-reduced"      :n 1000000 :warmup 50000 :body "@r-box"}
   {:id "deref-var-const"    :n 1000000 :warmup 50000 :let-bind "v (:c held)" :body "@v"}
   {:id "deref-var-mut"      :n 1000000 :warmup 50000 :let-bind "v (:m held)" :body "@v"}
   {:id "meta-var-const"     :n 500000  :warmup 20000 :let-bind "v (:c held)" :body "(if (meta v) 1 0)"}
   {:id "meta-var-mut"       :n 500000  :warmup 20000 :let-bind "v (:m held)" :body "(if (meta v) 1 0)"}
   {:id "meta-var-with-meta" :n 500000  :warmup 20000 :let-bind "v (:wm held)" :body "(if (meta v) 1 0)"}
   {:id "meta-var-ctor"      :n 500000  :warmup 20000 :let-bind "v (:ctor held)" :body "(if (meta v) 1 0)"}])

(defn case-fn-src [{:keys [let-bind body]}]
  (let [loop-src (str "(loop [i 0 acc 0]\n"
                      "  (if (< i n)\n"
                      "    (recur (inc i) (bit-and (+ acc " body ") 0x3fffffff))\n"
                      "    acc))")]
    (if let-bind
      (str "(fn [n] (let [" let-bind "]\n" loop-src "))")
      (str "(fn [n]\n" loop-src ")"))))

(defn isolated-src [prefix header c]
  (let [ns-name (str prefix ".iso-" (:id c))]
    (str "(ns " ns-name ")\n" header
         "(report \"" (:id c) "\" " (:n c) " " (:warmup c) " " (case-fn-src c) ")\n")))

(defn mixed-src [prefix header cases]
  (let [fn-defs (for [c cases]
                  (str "(defn run-" (:id c) " [] (report \"" (:id c) "\" "
                       (:n c) " " (:warmup c) " " (case-fn-src c) "))\n"))
        fwd (str/join "\n    " (for [c cases] (str "(run-" (:id c) ")")))
        rev (str/join "\n    " (for [c (reverse cases)] (str "(run-" (:id c) ")")))]
    (str "(ns " prefix ".mixed)\n" header
         (apply str fn-defs)
         "(let [ord (aget js/process.argv 2)]\n"
         "  (if (= ord \"rev\")\n"
         "    (do\n    " rev ")\n"
         "    (do\n    " fwd ")))\n")))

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
    {:median med :min (first s) :max (peek s)}))

(defn fmt-ns [x]
  (cond (>= x 1000.0) (format "%.0f" x)
        (>= x 100.0)  (format "%.1f" x)
        :else         (format "%.2f" x)))

(defn run-suite! [suite-name prefix header cases base-bin branch-bin rounds levels]
  (let [tmp-dir (fs/create-temp-dir {:prefix (str "light-cljs-" suite-name "-")})]
    (try
      (let [src-dir (fs/path tmp-dir "src")
            pkg-dir (fs/path src-dir (str/replace prefix "-" "_"))
            _ (fs/create-dirs pkg-dir)
            _ (spit (str (fs/path pkg-dir "mixed.cljs")) (mixed-src prefix header cases))
            _ (doseq [c cases]
                (spit (str (fs/path pkg-dir (str "iso_" (str/replace (:id c) "-" "_") ".cljs")))
                      (isolated-src prefix header c)))
            load0 (load-average)
            _ (log (format "[%s] Compiling %d cases at %s (load %.2f)..."
                           suite-name (count cases) (str/join "," levels) (first load0)))
            build (fn [label bin]
                    (into {}
                          (for [lvl levels]
                            (let [lvl-dir (fs/path tmp-dir (str "out-" label) lvl)
                                  _ (fs/create-dirs lvl-dir)
                                  mixed-js (fs/path lvl-dir "mixed.js")]
                              (compile-ns! bin src-dir (str prefix ".mixed") lvl mixed-js)
                              [lvl {:mixed mixed-js
                                    :iso (into {}
                                               (for [c cases]
                                                 (let [out-js (fs/path lvl-dir (str "iso-" (:id c) ".js"))]
                                                   (compile-ns! bin src-dir (str prefix ".iso-" (:id c)) lvl out-js)
                                                   [(:id c) out-js])))}]))))
            base-c (build "base" base-bin)
            branch-c (build "branch" branch-bin)
            load-run-start (load-average)
            samples (atom {})
            checksums (atom {})
            rec! (fn [k s] (swap! samples update k (fnil conj []) s))
            chk! (fn [id chk]
                   (let [prev (get @checksums id)]
                     (if (nil? prev)
                       (swap! checksums assoc id chk)
                       (when (not= prev chk)
                         (throw (ex-info (str "Checksum mismatch for " id ": " prev " vs " chk) {}))))))]
        (doseq [r (range rounds)]
          (let [pair (if (even? r) [[:base base-c] [:branch branch-c]] [[:branch branch-c] [:base base-c]])
                lvls (if (even? r) levels (reverse levels))
                iso-order (if (even? r) cases (reverse cases))
                mix-orders (if (even? r) ["fwd" "rev"] ["rev" "fwd"])]
            (log (format "[%s] Round %d/%d (load %.2f)" suite-name (inc r) rounds (first (load-average))))
            (doseq [lvl lvls]
              (doseq [c iso-order]
                (doseq [[who cm] pair]
                  (let [res (run-node! (get-in cm [lvl :iso (:id c)]))
                        s (get res (:id c))]
                    (chk! (:id c) (:chk s))
                    (rec! [who lvl :iso (:id c)] s))))
              (doseq [ord mix-orders]
                (doseq [[who cm] pair]
                  (let [res (run-node! (get-in cm [lvl :mixed]) ord)]
                    (doseq [[id s] res]
                      (chk! id (:chk s))
                      (rec! [who lvl (keyword (str "mix-" ord)) id] s))))))))
        (let [load-end (load-average)
              slower-no (atom 0)
              faster-no (atom 0)
              total (atom 0)
              ge102 (atom [])]
          (println (format "## Suite `%s`" suite-name))
          (println (format "Base: %s (SHA-256 %s) | Branch: %s (SHA-256 %s)"
                           base-bin (subs (sha256-file base-bin) 0 16)
                           branch-bin (subs (sha256-file branch-bin) 0 16)))
          (println (format "1-min load average (unreserved): compile %.2f, run %.2f -> %.2f"
                           (first load0) (first load-run-start) (first load-end)))
          (println (format "Checksums: %d/%d identical across base, branch, levels, modes, and rounds"
                           (count @checksums) (count cases)))
          (println)
          (doseq [lvl levels]
            (println (format "### Level `%s` (unreserved, %d alternated rounds)" lvl rounds))
            (println "| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |")
            (println "|---|---:|---:|---:|---:|")
            (doseq [c cases]
              (let [id (:id c)
                    row-for (fn [mode]
                              (let [b0 (stats (map :ns-per-call (get @samples [:base lvl mode id])))
                                    b1 (stats (map :ns-per-call (get @samples [:branch lvl mode id])))
                                    ratio (/ (:median b1) (:median b0))
                                    overlap? (and (<= (:min b0) (:max b1)) (<= (:min b1) (:max b0)))
                                    slower? (and (not overlap?) (> (:min b1) (:max b0)))
                                    faster? (and (not overlap?) (< (:max b1) (:min b0)))]
                                (swap! total inc)
                                (when slower? (swap! slower-no inc))
                                (when faster? (swap! faster-no inc))
                                {:b0 b0 :b1 b1 :ratio ratio :overlap? overlap? :slower? slower? :faster? faster?
                                 :cell (format "`%s (%s-%s) -> %s (%s-%s)` (%s%.3fx%s)"
                                               (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                                               (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                                               (if (or slower? faster?) "**" "") ratio (if (or slower? faster?) "**" ""))}))
                    r-iso (row-for :iso)
                    r-fwd (row-for :mix-fwd)
                    r-rev (row-for :mix-rev)]
                (doseq [[mode r] [[:iso r-iso] [:mix-fwd r-fwd] [:mix-rev r-rev]]]
                  (when (>= (parse-double (format "%.3f" (:ratio r))) 1.02)
                    (swap! ge102 conj {:lvl lvl :mode (name mode) :id id :n (:n c) :r r
                                       :iso (:ratio r-iso) :fwd (:ratio r-fwd) :rev (:ratio r-rev)})))
                (println (format "| `%s` | %d | %s | %s | %s |"
                                 id (:n c) (:cell r-iso) (:cell r-fwd) (:cell r-rev)))))
            (println))
          (println (format "Summary (%s): %d/%d rows non-overlapping slower, %d/%d rows non-overlapping faster, %d/%d rows >= 1.02x."
                           suite-name @slower-no @total @faster-no @total (count @ge102) @total))
          (when (seq @ge102)
            (println "| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Overlap? | `iso` | `mix-fwd` | `mix-rev` |")
            (println "|---|---|---|---:|---:|---:|---:|---|---|---|---|")
            (doseq [{:keys [lvl mode id n r iso fwd rev]} @ge102]
              (let [sign (fn [x] (format "%.3fx (%s)" x (if (>= x 1.0) "slower" "faster")))
                    ov (cond (:slower? r) "SLOWER (no overlap)"
                             (:faster? r) "faster (no overlap)"
                             :else "overlap")]
                (println (format "| `%s` | `%s` | `%s` | %d | %s (%s-%s) | %s (%s-%s) | %.3fx | %s | %s | %s | %s |"
                                 lvl mode id n
                                 (fmt-ns (:median (:b0 r))) (fmt-ns (:min (:b0 r))) (fmt-ns (:max (:b0 r)))
                                 (fmt-ns (:median (:b1 r))) (fmt-ns (:min (:b1 r))) (fmt-ns (:max (:b1 r)))
                                 (:ratio r) ov (sign iso) (sign fwd) (sign rev))))))
          (println)))
      (finally
        (fs/delete-tree tmp-dir)))))

(let [args (loop [[a & more] *command-line-args*
                  opts {:rounds 11 :levels ["none" "advanced"] :suite "all"}]
             (cond
               (nil? a) opts
               (= a "--base")   (recur (rest more) (assoc opts :base (str (fs/absolutize (first more)))))
               (= a "--branch") (recur (rest more) (assoc opts :branch (str (fs/absolutize (first more)))))
               (= a "--rounds") (recur (rest more) (assoc opts :rounds (parse-long (first more))))
               (= a "--levels") (recur (rest more) (assoc opts :levels (str/split (first more) #",")))
               (= a "--suite")  (recur (rest more) (assoc opts :suite (first more)))
               :else (throw (ex-info (str "Unknown arg: " a) {}))))]
  (when (#{"all" "apply"} (:suite args))
    (run-suite! "apply-bench" "apply-bench" apply-header apply-cases (:base args) (:branch args) (:rounds args) (:levels args)))
  (when (#{"all" "deref-meta"} (:suite args))
    (run-suite! "deref-meta" "deref-meta" deref-meta-header deref-meta-cases (:base args) (:branch args) (:rounds args) (:levels args))))
