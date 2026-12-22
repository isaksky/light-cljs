#!/usr/bin/env bb
;; Measure `apply` throughput across plain functions, held Vars, non-function
;; callables (keywords, maps, fixed records/deftypes/reifies, multimethods),
;; variadic IFn implementations (reify, deftype, defrecord, extend-type host
;; class, specify!), variadic multimethods, and creation cost for reify and
;; specify!, across `none` and `advanced`, in isolated programs and one mixed
;; program run in two orders (`fwd` and `rev`), across 11 alternated rounds.
;;
;; Usage:
;;   bb benchmarks/apply-bench.bb --base BIN_A --branch BIN_B [--rounds 11] [--levels none,advanced]
;;
;; Never waits for a quiet machine: records the 1-minute load average before and
;; after every phase so all figures are labelled unreserved.
(ns apply-bench
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.string :as str]))

(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(def cases
  [;; Plain function apply (22 original cases from light-cljs-1230)
   {:id "plain-vec-2"       :n 500000 :warmup 20000 :uses :plain
    :let-bind "v [1 2]"     :body "(apply f2 v)"}
   {:id "plain-vec-21"      :n 100000 :warmup 5000  :uses :plain
    :let-bind "v vec21"     :body "(apply fv v)"}
   {:id "plain-vec-25"      :n 100000 :warmup 5000  :uses :plain
    :let-bind "v vec25"     :body "(apply fv v)"}
   {:id "plain-list-2"      :n 500000 :warmup 20000 :uses :plain
    :let-bind "l '(1 2)"    :body "(apply f2 l)"}
   {:id "plain-list-21"     :n 100000 :warmup 5000  :uses :plain
    :let-bind "l list21"    :body "(apply fv l)"}
   {:id "plain-list-25"     :n 100000 :warmup 5000  :uses :plain
    :let-bind "l list25"    :body "(apply fv l)"}
   {:id "plain-lazy-2"      :n 100000 :warmup 5000  :uses :plain
    :let-bind "s (lazy-seq [1 2])" :body "(apply f2 s)"}
   {:id "plain-lazy-25"     :n 100000 :warmup 5000  :uses :plain
    :let-bind "s lazy25"    :body "(apply fv s)"}
   {:id "plain-var-lazy"    :n 100000 :warmup 5000  :uses :plain
    :let-bind "s lazy25"    :body "(apply fv 1 2 s)"}

   ;; Held Var apply
   {:id "var-vec-2"         :n 300000 :warmup 15000 :uses :var
    :let-bind "v [1 2] f (:f2 var-data)" :body "(apply f v)"}
   {:id "var-vec-25"        :n 80000  :warmup 4000  :uses :var
    :let-bind "v vec25 f (:fv var-data)" :body "(apply f v)"}
   {:id "var-list-2"        :n 200000 :warmup 10000 :uses :var
    :let-bind "l '(1 2) f (:f2 var-data)" :body "(apply f l)"}
   {:id "var-list-25"       :n 80000  :warmup 4000  :uses :var
    :let-bind "l list25 f (:fv var-data)" :body "(apply f l)"}
   {:id "var-lazy-2"        :n 100000 :warmup 5000  :uses :var
    :let-bind "s (lazy-seq [1 2]) f (:f2 var-data)" :body "(apply f s)"}
   {:id "var-lazy-25"       :n 80000  :warmup 4000  :uses :var
    :let-bind "s lazy25 f (:fv var-data)" :body "(apply f s)"}
   {:id "var-variadic-lazy" :n 80000  :warmup 4000  :uses :var
    :let-bind "s lazy25 f (:fv var-data)" :body "(apply f 1 2 s)"}

   ;; Non-function callables (keyword, map, fixed record/deftype/reify, multimethod)
   {:id "kw-vec-2"          :n 300000 :warmup 15000 :uses :kw
    :let-bind "v [kw-map 9]" :body "(apply :a v)"}
   {:id "kw-list-2"         :n 300000 :warmup 15000 :uses :kw
    :let-bind "l (list kw-map 9)" :body "(apply :a l)"}
   {:id "map-vec-2"         :n 300000 :warmup 15000 :uses :kw
    :let-bind "v [:a 9]"    :body "(apply kw-map v)"}
   {:id "map-list-2"        :n 300000 :warmup 15000 :uses :kw
    :let-bind "l '(:a 9)"   :body "(apply kw-map l)"}
   {:id "rec-vec-2"         :n 300000 :warmup 15000 :uses :rec
    :let-bind "v [1 2] r rec-fix" :body "(apply r v)"}
   {:id "rec-list-2"        :n 300000 :warmup 15000 :uses :rec
    :let-bind "l '(1 2) r rec-fix" :body "(apply r l)"}
   {:id "dt-fix-vec-2"      :n 300000 :warmup 15000 :uses :dt-fix
    :let-bind "v [1 2] d dt-fix" :body "(apply d v)"}
   {:id "dt-fix-list-2"     :n 300000 :warmup 15000 :uses :dt-fix
    :let-bind "l '(1 2) d dt-fix" :body "(apply d l)"}
   {:id "mm-vec-2"          :n 200000 :warmup 10000 :uses :mm
    :let-bind "v [:a 7]"    :body "(apply mm-fix v)"}
   {:id "mm-list-2"         :n 200000 :warmup 10000 :uses :mm
    :let-bind "l '(:a 7)"   :body "(apply mm-fix l)"}

   ;; Variadic IFn implementations and variadic MultiFn (vector and list tails)
   {:id "reify-var-vec-2"    :n 200000 :warmup 10000 :uses :reify-var
    :let-bind "v [1 2] r reify-var" :body "(apply r v)"}
   {:id "reify-var-list-2"   :n 200000 :warmup 10000 :uses :reify-var
    :let-bind "l '(1 2) r reify-var" :body "(apply r l)"}
   {:id "reify-var-vec-3"    :n 200000 :warmup 10000 :uses :reify-var
    :let-bind "v [1 2 3] r reify-var" :body "(apply r v)"}
   {:id "reify-var-list-3"   :n 200000 :warmup 10000 :uses :reify-var
    :let-bind "l '(1 2 3) r reify-var" :body "(apply r l)"}
   {:id "reify-var-vec-6"    :n 200000 :warmup 10000 :uses :reify-var
    :let-bind "v [1 2 3 4 5 6] r reify-var" :body "(apply r v)"}
   {:id "reify-var-list-6"   :n 200000 :warmup 10000 :uses :reify-var
    :let-bind "l '(1 2 3 4 5 6) r reify-var" :body "(apply r l)"}
   {:id "reify-var-vec-21"   :n 100000 :warmup 5000  :uses :reify-var
    :let-bind "v vec21 r reify-var" :body "(apply r v)"}
   {:id "reify-var-list-21"  :n 100000 :warmup 5000  :uses :reify-var
    :let-bind "l list21 r reify-var" :body "(apply r l)"}
   {:id "reify-var-vec-25"   :n 100000 :warmup 5000  :uses :reify-var
    :let-bind "v vec25 r reify-var" :body "(apply r v)"}
   {:id "reify-var-list-25"  :n 100000 :warmup 5000  :uses :reify-var
    :let-bind "l list25 r reify-var" :body "(apply r l)"}
   {:id "deftype-var-vec-2"  :n 200000 :warmup 10000 :uses :dt-var
    :let-bind "v [1 2] d dt-var" :body "(apply d v)"}
   {:id "deftype-var-list-2" :n 200000 :warmup 10000 :uses :dt-var
    :let-bind "l '(1 2) d dt-var" :body "(apply d l)"}
   {:id "deftype-var-vec-3"  :n 200000 :warmup 10000 :uses :dt-var
    :let-bind "v [1 2 3] d dt-var" :body "(apply d v)"}
   {:id "deftype-var-list-3" :n 200000 :warmup 10000 :uses :dt-var
    :let-bind "l '(1 2 3) d dt-var" :body "(apply d l)"}
   {:id "deftype-var-vec-6"  :n 200000 :warmup 10000 :uses :dt-var
    :let-bind "v [1 2 3 4 5 6] d dt-var" :body "(apply d v)"}
   {:id "deftype-var-list-6" :n 200000 :warmup 10000 :uses :dt-var
    :let-bind "l '(1 2 3 4 5 6) d dt-var" :body "(apply d l)"}
   {:id "deftype-var-vec-21" :n 100000 :warmup 5000  :uses :dt-var
    :let-bind "v vec21 d dt-var" :body "(apply d v)"}
   {:id "deftype-var-list-21" :n 100000 :warmup 5000 :uses :dt-var
    :let-bind "l list21 d dt-var" :body "(apply d l)"}
   {:id "deftype-var-vec-25" :n 100000 :warmup 5000  :uses :dt-var
    :let-bind "v vec25 d dt-var" :body "(apply d v)"}
   {:id "deftype-var-list-25" :n 100000 :warmup 5000 :uses :dt-var
    :let-bind "l list25 d dt-var" :body "(apply d l)"}
   {:id "record-var-vec-2"   :n 200000 :warmup 10000 :uses :rec-var
    :let-bind "v [1 2] r rec-var" :body "(apply r v)"}
   {:id "record-var-list-2"  :n 200000 :warmup 10000 :uses :rec-var
    :let-bind "l '(1 2) r rec-var" :body "(apply r l)"}
   {:id "record-var-vec-3"   :n 200000 :warmup 10000 :uses :rec-var
    :let-bind "v [1 2 3] r rec-var" :body "(apply r v)"}
   {:id "record-var-list-3"  :n 200000 :warmup 10000 :uses :rec-var
    :let-bind "l '(1 2 3) r rec-var" :body "(apply r l)"}
   {:id "record-var-vec-6"   :n 200000 :warmup 10000 :uses :rec-var
    :let-bind "v [1 2 3 4 5 6] r rec-var" :body "(apply r v)"}
   {:id "record-var-list-6"  :n 200000 :warmup 10000 :uses :rec-var
    :let-bind "l '(1 2 3 4 5 6) r rec-var" :body "(apply r l)"}
   {:id "host-var-vec-2"    :n 200000 :warmup 10000 :uses :host-var
    :let-bind "v [1 2] h host-var" :body "(apply h v)"}
   {:id "host-var-list-2"   :n 200000 :warmup 10000 :uses :host-var
    :let-bind "l '(1 2) h host-var" :body "(apply h l)"}
   {:id "specify-var-vec-2" :n 200000 :warmup 10000 :uses :sp-var
    :let-bind "v [1 2] s sp-var" :body "(apply s v)"}
   {:id "specify-var-list-2" :n 200000 :warmup 10000 :uses :sp-var
    :let-bind "l '(1 2) s sp-var" :body "(apply s l)"}
   {:id "mm-var-vec-2"      :n 150000 :warmup 8000  :uses :mm-var
    :let-bind "v [:a 7]"    :body "(apply mm-var v)"}
   {:id "mm-var-list-2"     :n 150000 :warmup 8000  :uses :mm-var
    :let-bind "l '(:a 7)"   :body "(apply mm-var l)"}

   ;; Creation cost rows for variadic reify and specify!
   {:id "reify-create"      :n 100000 :warmup 5000  :uses :create
    :body "(let [r (reify IFn (-invoke [_ a & xs] (+ a i (if xs (first xs) 0))))] (if (identical? r r) 1 0))"}
   {:id "specify-create"    :n 50000  :warmup 2500  :uses :create
    :body "(let [s (specify! #js {:v i} IFn (-invoke ([this a & xs] (+ (.-v this) a (if xs (first xs) 0)))))] (.-v s))"}

   ;; Finite lazy-tail ((map identity [...])) rows across existing and new roots (light-cljs-1236)
   {:id "plain-fix-lazy-3"    :n 100000 :warmup 5000 :uses :lazy-plain
    :let-bind "s lazy3"       :body "(apply f3 s)"}
   {:id "plain-var-lazy-3"    :n 100000 :warmup 5000 :uses :lazy-plain
    :let-bind "s lazy3"       :body "(apply fv-lazy s)"}
   {:id "plain-var-lazy-25"   :n 100000 :warmup 5000 :uses :lazy-plain
    :let-bind "s lazy25v"     :body "(apply fv-lazy s)"}
   {:id "kw-lazy-2"           :n 100000 :warmup 5000 :uses :lazy-kw
    :let-bind "s lazy-kw2"    :body "(apply :a s)"}
   {:id "map-lazy-2"          :n 100000 :warmup 5000 :uses :lazy-kw
    :let-bind "s lazy-map2"   :body "(apply kw-map-lazy s)"}
   {:id "vec-lazy-1"          :n 100000 :warmup 5000 :uses :lazy-vec
    :let-bind "s lazy-vec1"   :body "(apply int-vec-lazy s)"}
   {:id "set-lazy-2"          :n 100000 :warmup 5000 :uses :lazy-set
    :let-bind "s lazy-set2"   :body "(apply int-set-lazy s)"}
   {:id "var-fix-lazy-3"      :n 100000 :warmup 5000 :uses :lazy-var
    :let-bind "s lazy3 f (:f3 lazy-var-data)" :body "(apply f s)"}
   {:id "var-var-lazy-3"      :n 100000 :warmup 5000 :uses :lazy-var
    :let-bind "s lazy3 f (:fv lazy-var-data)" :body "(apply f s)"}
   {:id "var-var-lazy-25"     :n 80000  :warmup 4000 :uses :lazy-var
    :let-bind "s lazy25v f (:fv lazy-var-data)" :body "(apply f s)"}
   {:id "meta-fix-lazy-3"     :n 100000 :warmup 5000 :uses :lazy-meta
    :let-bind "s lazy3 f meta-f3" :body "(apply f s)"}
   {:id "meta-var-lazy-3"     :n 100000 :warmup 5000 :uses :lazy-meta
    :let-bind "s lazy3 f meta-fv" :body "(apply f s)"}
   {:id "meta-var-lazy-25"    :n 80000  :warmup 4000 :uses :lazy-meta
    :let-bind "s lazy25v f meta-fv" :body "(apply f s)"}
   {:id "dt-fix-lazy-3"       :n 100000 :warmup 5000 :uses :lazy-dt-fix
    :let-bind "s lazy3 d dt-fix3" :body "(apply d s)"}
   {:id "reify-var-lazy-3"    :n 100000 :warmup 5000 :uses :lazy-reify-var
    :let-bind "s lazy3 r reify-var-lazy" :body "(apply r s)"}
   {:id "reify-var-lazy-25"   :n 80000  :warmup 4000 :uses :lazy-reify-var
    :let-bind "s lazy25v r reify-var-lazy" :body "(apply r s)"}
   {:id "deftype-var-lazy-3"  :n 100000 :warmup 5000 :uses :lazy-dt-var
    :let-bind "s lazy3 d dt-var-lazy" :body "(apply d s)"}
   {:id "deftype-var-lazy-25" :n 80000  :warmup 4000 :uses :lazy-dt-var
    :let-bind "s lazy25v d dt-var-lazy" :body "(apply d s)"}
   {:id "mm-fix-lazy-3"       :n 80000  :warmup 4000 :uses :lazy-mm
    :let-bind "s lazy-mm3"    :body "(apply mm-fix3-lazy s)"}
   {:id "mm-var-lazy-3"       :n 80000  :warmup 4000 :uses :lazy-mm
    :let-bind "s lazy-mm3"    :body "(apply mm-var-lazy s)"}
   {:id "mm-var-lazy-25"      :n 80000  :warmup 4000 :uses :lazy-mm
    :let-bind "s lazy-mm25"   :body "(apply mm-var-lazy s)"}])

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
               :only nil
               :probe "auto"
               :probe-only false
               :allow-same-probe false}]
    (cond
      (nil? a) opts
      (= a "--base")   (recur (rest more) (assoc opts :base (str (fs/absolutize (first more)))))
      (= a "--branch") (recur (rest more) (assoc opts :branch (str (fs/absolutize (first more)))))
      (= a "--rounds") (recur (rest more) (assoc opts :rounds (parse-long (first more))))
      (= a "--levels") (recur (rest more) (assoc opts :levels (str/split (first more) #",")))
      (= a "--scale")  (recur (rest more) (assoc opts :scale (parse-double (first more))))
      (= a "--only")   (recur (rest more) (assoc opts :only (set (str/split (first more) #","))))
      (= a "--probe")  (recur (rest more) (assoc opts :probe (first more)))
      (= a "--probe-only") (recur more (assoc opts :probe-only true))
      (= a "--allow-same-probe") (recur more (assoc opts :allow-same-probe true))
      :else (throw (ex-info (str "Unknown arg: " a) {})))))

(defn scaled-n [n scale]
  (max 100 (long (Math/round (* (double n) (double scale))))))

(defn section-defs [uses-set]
  (let [has? (fn [k] (or (contains? uses-set :all) (contains? uses-set k)))]
    (str
      (when (or (has? :plain) (has? :var) (has? :reify-var) (has? :dt-var))
        (str
          "(def vec21 (vec (range 21)))\n"
          "(def list21 (apply list (range 21)))\n"
          "(def vec25 (vec (range 25)))\n"
          "(def list25 (apply list (range 25)))\n"))
      (when (or (has? :plain) (has? :var))
        (str
          "(defn f2 [a b] (+ a b seed))\n"
          "(defn fv [a b & more] (+ a b (if more (first more) 0) seed))\n"
          "(def lazy25 (map identity (range 25)))\n"))
      (when (has? :var)
        "(def var-data {:f2 #'f2 :fv #'fv})\n")
      (when (has? :kw)
        "(def kw-map {:a 11 :b 22})\n")
      (when (has? :rec)
        (str "(defrecord FixRec [v] IFn (-invoke [_ a b] (+ v a b seed)))\n"
             "(def rec-fix (->FixRec 5))\n"))
      (when (has? :dt-fix)
        (str "(deftype FixDt [v] IFn (-invoke [_ a b] (+ v a b seed)))\n"
             "(def dt-fix (FixDt. 5))\n"))
      (when (has? :mm)
        (str "(defmulti mm-fix (fn [k _] k))\n"
             "(defmethod mm-fix :a [_ x] (+ x seed))\n"))
      (when (has? :reify-var)
        "(def reify-var (let [v 5] (reify IFn (-invoke [_ a & xs] (+ v a (if xs (first xs) 0) seed)))))\n")
      (when (has? :dt-var)
        (str "(deftype VarDt [v] IFn (-invoke [_ a & xs] (+ v a (if xs (first xs) 0) seed)))\n"
             "(def dt-var (VarDt. 5))\n"))
      (when (has? :rec-var)
        (str "(defrecord VarRec [v] IFn (-invoke [_ a & xs] (+ v a (if xs (first xs) 0) seed)))\n"
             "(def rec-var (->VarRec 5))\n"))
      (when (has? :host-var)
        (str "(def VarHostBox (js/eval \"(class VarHostBox { constructor(v) { this.v = v; } })\"))\n"
             "(extend-type VarHostBox IFn (-invoke ([this a & xs] (+ (.-v this) a (if xs (first xs) 0) seed))))\n"
             "(def host-var (VarHostBox. 5))\n"))
      (when (has? :sp-var)
        "(def sp-var (specify! #js {:v 5} IFn (-invoke ([this a & xs] (+ (.-v this) a (if xs (first xs) 0) seed)))))\n")
      (when (has? :mm-var)
        (str "(defmulti mm-var (fn [k & _] k))\n"
             "(defmethod mm-var :a [_ & xs] (+ (if xs (first xs) 0) seed))\n"))
      (when (or (has? :lazy-plain) (has? :lazy-var) (has? :lazy-meta) (has? :lazy-dt-fix) (has? :lazy-reify-var) (has? :lazy-dt-var))
        (str "(def lazy3 (map identity [1 2 3]))\n"
             "(def lazy25v (map identity [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24]))\n"))
      (when (or (has? :lazy-plain) (has? :lazy-var) (has? :lazy-meta))
        (str "(defn f3 [a b c] (+ a b c seed))\n"
             "(defn fv-lazy [a b & more] (+ a b (if more (first more) 0) seed))\n"))
      (when (has? :lazy-kw)
        (str "(def kw-map-lazy {:a 11 :b 22})\n"
             "(def lazy-kw2 (map identity [kw-map-lazy 9]))\n"
             "(def lazy-map2 (map identity [:a 9]))\n"))
      (when (has? :lazy-vec)
        (str "(def int-vec-lazy [10 20 30])\n"
             "(def lazy-vec1 (map identity [1]))\n"))
      (when (has? :lazy-set)
        (str "(def int-set-lazy #{11 22})\n"
             "(def lazy-set2 (map identity [11 9]))\n"))
      (when (has? :lazy-var)
        "(def lazy-var-data {:f3 #'f3 :fv #'fv-lazy})\n")
      (when (has? :lazy-meta)
        (str "(def meta-f3 (with-meta f3 {:m 1}))\n"
             "(def meta-fv (with-meta fv-lazy {:m 1}))\n"))
      (when (has? :lazy-dt-fix)
        (str "(deftype FixDt3 [v] IFn (-invoke [_ a b c] (+ v a b c seed)))\n"
             "(def dt-fix3 (FixDt3. 5))\n"))
      (when (has? :lazy-reify-var)
        "(def reify-var-lazy (let [v 5] (reify IFn (-invoke [_ a & xs] (+ v a (if xs (first xs) 0) seed)))))\n")
      (when (has? :lazy-dt-var)
        (str "(deftype VarDtLazy [v] IFn (-invoke [_ a & xs] (+ v a (if xs (first xs) 0) seed)))\n"
             "(def dt-var-lazy (VarDtLazy. 5))\n"))
      (when (has? :lazy-mm)
        (str "(defmulti mm-fix3-lazy (fn [k _ _] k))\n"
             "(defmethod mm-fix3-lazy :a [_ x y] (+ x y seed))\n"
             "(defmulti mm-var-lazy (fn [k & _] k))\n"
             "(defmethod mm-var-lazy :a [_ & xs] (+ (if xs (first xs) 0) seed))\n"
             "(def lazy-mm3 (map identity [:a 7 8]))\n"
             "(def lazy-mm25 (map identity [:a 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23]))\n")))))

(defn common-header [ns-name uses-set]
  (str
    "(ns " ns-name ")\n"
    "(def seed 1)\n"
    "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
    (section-defs uses-set)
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
  (let [ns-name (str "apply-bench.iso-" (:id c))
        n (scaled-n (:n c) scale)
        w (scaled-n (:warmup c) scale)]
    (str (common-header ns-name #{(:uses c)})
         "(report \"" (:id c) "\" " n " " w " " (case-fn-src c) ")\n")))

(defn mixed-ns-source [selected-cases scale]
  (let [fn-defs (for [c selected-cases]
                  (str "(defn run-" (:id c) " [] (report \"" (:id c) "\" "
                       (scaled-n (:n c) scale) " " (scaled-n (:warmup c) scale) " "
                       (case-fn-src c) "))\n"))
        fwd-calls (str/join "\n    " (for [c selected-cases] (str "(run-" (:id c) ")")))
        rev-calls (str/join "\n    " (for [c (reverse selected-cases)] (str "(run-" (:id c) ")")))]
    (str (common-header "apply-bench.mixed" #{:all})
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

(defn verify-embedded-runtime! [tmp-dir base-bin branch-bin probe-mode allow-same-probe?]
  (let [src-dir (fs/path tmp-dir "probe-src")
        _ (fs/create-dirs (fs/path src-dir "probe"))
        probe-1236-src
        (str "(ns probe.check-lazy)\n"
             "(defn bounded []\n"
             "  (let [n (atom 0)\n"
             "        step (fn step [i]\n"
             "               (lazy-seq\n"
             "                 (let [c (swap! n inc)]\n"
             "                   (when (> c 5) (throw (js/Error. \"over-realized\")))\n"
             "                   (cons i (step (inc i))))))] (step 0)))\n"
             "(def r (reify IFn (-invoke [_ a & xs] [a (first xs)])))\n"
             "(defmulti m (fn [a & _] a))\n"
             "(defmethod m :k [a & xs] [a (first xs)])\n"
             "(defn safe [f] (try (f) (catch :default e (.-message e))))\n"
             "(js/console.log (pr-str [(safe #(apply r 1 (bounded))) (safe #(apply m :k (bounded)))]))\n")
        probe-1240-src
        (str "(ns probe.check-self)\n"
             "(def r (reify IFn (-invoke [_ a b & xs] [a b (count xs)])))\n"
             "(def seen (atom :unset))\n"
             "(let [orig (.-call r)\n"
             "      spy ((js/eval \"(function(orig, setSeen) { return function(s) { setSeen(s); return orig.apply(this, arguments); }; })\")\n"
             "           orig (fn [s] (reset! seen s)))]\n"
             "  (set! (.-call r) spy)\n"
             "  (apply r 0 1 2 (vec (range 30)))\n"
             "  (js/console.log (pr-str [(identical? @seen r) (nil? @seen)])))\n")
        _ (spit (str (fs/path src-dir "probe" "check_lazy.cljs")) probe-1236-src)
        _ (spit (str (fs/path src-dir "probe" "check_self.cljs")) probe-1240-src)
        run-probe (fn [ns-name stem label bin lvl]
                    (let [out-js (fs/path tmp-dir (str "probe-" stem "-" label "-" lvl ".js"))]
                      (compile-ns! bin src-dir ns-name lvl out-js)
                      (str/trim (:out (process/sh "node" (str out-js))))))]
    (when-not (contains? #{"auto" "1236" "1240"} probe-mode)
      (throw (ex-info (str "Unknown --probe mode (expected auto, 1236, or 1240): " probe-mode) {})))
    (into {}
          (for [lvl ["none" "prepare" "advanced"]]
            (let [b0-1236 (run-probe "probe.check-lazy" "1236" "base" base-bin lvl)
                  b1-1236 (run-probe "probe.check-lazy" "1236" "branch" branch-bin lvl)
                  b0-1240 (run-probe "probe.check-self" "1240" "base" base-bin lvl)
                  b1-1240 (run-probe "probe.check-self" "1240" "branch" branch-bin lvl)
                  diff-1236? (and (= b0-1236 "[\"over-realized\" \"over-realized\"]")
                                  (= b1-1236 "[[1 0] [:k 0]]"))
                  diff-1240? (and (= b0-1240 "[false true]")
                                  (= b1-1240 "[true false]"))]
              (log (format "Runtime embed probe 1236 (%s): base=%s | branch=%s" lvl b0-1236 b1-1236))
              (log (format "Runtime embed probe 1240 (%s): base=%s | branch=%s" lvl b0-1240 b1-1240))
              (when-not allow-same-probe?
                (case probe-mode
                  "1236" (when-not diff-1236?
                           (throw (ex-info (str "1236 probe did not distinguish binaries at " lvl
                                                ": base=" b0-1236 " branch=" b1-1236) {})))
                  "1240" (when-not diff-1240?
                           (throw (ex-info (str "1240 probe did not distinguish binaries at " lvl
                                                ": base=" b0-1240 " branch=" b1-1240) {})))
                  "auto" (when-not (or diff-1236? diff-1240?)
                           (throw (ex-info (str "Neither 1236 nor 1240 probe distinguished binaries at " lvl
                                                ": 1236=(" b0-1236 " -> " b1-1236
                                                ") 1240=(" b0-1240 " -> " b1-1240 ")") {})))))
              [lvl {:base-1236 b0-1236 :branch-1236 b1-1236
                    :base-1240 b0-1240 :branch-1240 b1-1240}])))))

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
    (fs/create-dirs (fs/path src-dir "apply_bench"))
    (fs/create-dirs out-dir)
    (when-not (fs/exists? (fs/path src-dir "apply_bench" "mixed.cljs"))
      (spit (str (fs/path src-dir "apply_bench" "mixed.cljs"))
            (mixed-ns-source selected-cases scale))
      (doseq [c selected-cases]
        (let [file-stem (str "iso_" (str/replace (:id c) #"-" "_"))]
          (spit (str (fs/path src-dir "apply_bench" (str file-stem ".cljs")))
                (isolated-ns-source c scale)))))
    (into {}
          (for [lvl levels]
            (let [lvl-dir (fs/path out-dir lvl)]
              (fs/create-dirs lvl-dir)
              (let [mixed-js (fs/path lvl-dir "mixed.js")]
                (compile-ns! bin src-dir "apply-bench.mixed" lvl mixed-js)
                (let [iso-map (into {}
                                    (for [c selected-cases]
                                      (let [ns-name (str "apply-bench.iso-" (:id c))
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
        tmp-dir (fs/create-temp-dir {:prefix "light-cljs-apply-cmp-"})]
    (try
      (let [probe (verify-embedded-runtime! tmp-dir base-bin branch-bin (:probe opts) (:allow-same-probe opts))]
        (if (:probe-only opts)
          (do
            (println (format "Base: %s (SHA-256 %s)" base-bin (sha256-file base-bin)))
            (println (format "Branch: %s (SHA-256 %s)" branch-bin (sha256-file branch-bin)))
            (doseq [lvl ["none" "prepare" "advanced"]]
              (println (format "Embedded-runtime probe 1236 (%s): base=%s | branch=%s"
                               lvl (get-in probe [lvl :base-1236]) (get-in probe [lvl :branch-1236])))
              (println (format "Embedded-runtime probe 1240 (%s): base=%s | branch=%s"
                               lvl (get-in probe [lvl :base-1240]) (get-in probe [lvl :branch-1240])))))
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
              faster-non-overlap (atom 0)
              total-rows (atom 0)
              slower-102 (atom [])]
          (println (format "Base: %s (SHA-256 %s)" base-bin (sha256-file base-bin)))
          (println (format "Branch: %s (SHA-256 %s)" branch-bin (sha256-file branch-bin)))
          (doseq [lvl ["none" "prepare" "advanced"]]
            (println (format "Embedded-runtime probe 1236 (%s): base=%s | branch=%s"
                             lvl (get-in probe [lvl :base-1236]) (get-in probe [lvl :branch-1236])))
            (println (format "Embedded-runtime probe 1240 (%s): base=%s | branch=%s"
                             lvl (get-in probe [lvl :base-1240]) (get-in probe [lvl :branch-1240]))))
          (println (format "Node: %s | Babashka: %s | Rounds: %d | Scale: %.2f" node-ver bb-ver rounds (:scale opts)))
          (println (format "1-min load average (unreserved): compile %.2f, run %.2f -> %.2f"
                           (first load0) (first load-run-start) (first load-end)))
          (println (format "Checksums: %d/%d identical across base, branch, levels, modes, and rounds"
                           (count @checksums) (count selected-cases)))
          (println)
          (doseq [lvl (:levels opts)]
            (println (format "### Level `%s` (unreserved, %d alternated rounds)" lvl rounds))
            (println "| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |")
            (println "|---|---:|---:|---:|---:|")
            (doseq [c selected-cases]
              (let [id (:id c)
                    n (scaled-n (:n c) (:scale opts))
                    mode-stats (fn [mode]
                                 (let [b0 (stats (map :ns-per-call (get @samples [:base lvl mode id])))
                                       b1 (stats (map :ns-per-call (get @samples [:branch lvl mode id])))
                                       ratio (/ (:median b1) (:median b0))
                                       overlap? (and (<= (:min b0) (:max b1)) (<= (:min b1) (:max b0)))
                                       slower? (and (not overlap?) (> (:min b1) (:max b0)))
                                       faster? (and (not overlap?) (< (:max b1) (:min b0)))]
                                   {:b0 b0 :b1 b1 :ratio ratio :overlap? overlap? :slower? slower? :faster? faster?
                                    :sign (cond (> ratio 1.0) "slower" (< ratio 1.0) "faster" :else "same")}))
                    s-iso (mode-stats :iso)
                    s-fwd (mode-stats :mix-fwd)
                    s-rev (mode-stats :mix-rev)
                    cell (fn [{:keys [b0 b1 ratio slower? faster? overlap?]} mode]
                           (swap! total-rows inc)
                           (when slower? (swap! slower-non-overlap inc))
                           (when faster? (swap! faster-non-overlap inc))
                           (when (>= ratio 1.02)
                             (swap! slower-102 conj
                                    {:lvl lvl :mode (name mode) :id id :n n :b0 b0 :b1 b1 :ratio ratio
                                     :overlap (if slower? "SLOWER (no overlap)" "overlap")
                                     :all-three (format "iso=%.3fx (%s), mix-fwd=%.3fx (%s), mix-rev=%.3fx (%s)"
                                                        (:ratio s-iso) (:sign s-iso)
                                                        (:ratio s-fwd) (:sign s-fwd)
                                                        (:ratio s-rev) (:sign s-rev))}))
                           (format "`%s (%s-%s) -> %s (%s-%s)` (%.3fx)"
                                   (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                                   (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                                   ratio))]
                (println (format "| `%s` | %d | %s | %s | %s |"
                                 id n (cell s-iso :iso) (cell s-fwd :mix-fwd) (cell s-rev :mix-rev)))))
            (println))
          (println (format "### Every row at >= 1.02x slower (%d/%d rows)" (count @slower-102) @total-rows))
          (if (empty? @slower-102)
            (println "None.")
            (do
              (println "| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? | All 3 orders |")
              (println "|---|---|---|---:|---:|---:|---:|---|---|")
              (doseq [{:keys [lvl mode id n b0 b1 ratio overlap all-three]} @slower-102]
                (println (format "| `%s` | `%s` | `%s` | %d | %s (%s-%s) | %s (%s-%s) | %.3fx | %s | %s |"
                                 lvl mode id n
                                 (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                                 (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                                 ratio overlap all-three)))))
          (println)
          (println (format "Summary: %d/%d rows non-overlapping slower, %d/%d rows non-overlapping faster."
                           @slower-non-overlap @total-rows @faster-non-overlap @total-rows))))))
      (finally
        (fs/delete-tree tmp-dir)))))

(let [opts (parse-args *command-line-args*)
      selected (if-let [only (:only opts)]
                 (filterv #(contains? only (:id %)) cases)
                 cases)]
  (run-compare! opts selected))
