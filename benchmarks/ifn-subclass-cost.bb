#!/usr/bin/env bb
;; Measure the per-call cost of IFn lookup/dispatch, the (ifn? x) miss path,
;; and `apply` across three flag-state groups for light-cljs-1237 across `none`
;; and `advanced`, in isolated programs and one mixed program per group run in
;; two orders (`fwd` and `rev`), across 11 alternated rounds:
;;
;; Groups:
;;   1. `off`         — baseline fixture (13 call/miss cases + 22 apply
;;                      cases across plain fn, keyword, map, vector, Var,
;;                      deftype, defrecord, reify fixed & variadic, host class,
;;                      and subclass with vector and list tails; fast path).
;;   2. `reify-array` — 22 apply cases with a `reify IFn` defined before the
;;                      deftypes plus `extend-type js/Array IFn` (expected
;;                      `:fast-path`; asserted at none and advanced).
;;   3. `on`          — 22 apply cases with a subclass extended with IFn before
;;                      its base class (reverse-order shadow propagation; not
;;                      `extend-type js/Object`, because master has bug
;;                      light-cljs-1238 there; asserted at none and advanced).
;;   4. `create`      — `specify!` IFn creation on fresh class instances
;;                      (20,000 instances) and runtime `reify` IFn creation
;;                      (50,000 values) with `extend-type` live so both
;;                      `extendType.ifnSubs` and `extendInstance.ifnSp` stay
;;                      active at none and advanced.
;;
;; Usage:
;;   bb benchmarks/ifn-subclass-cost.bb --base BIN_A --branch BIN_B
;;      [--rounds 11] [--levels none,advanced] [--groups off,reify-array,on]
;;      [--scale 1.0] [--only id1,id2]
;;
;; Never waits for a quiet machine: records the 1-minute load average before and
;; after every phase so all figures are labelled unreserved.
(ns ifn-subclass-cost
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.string :as str]))

(def mac? (str/includes? (System/getProperty "os.name") "Mac"))

(def call-cases
  [{:id "deftype-ifn-call"    :n 400000 :warmup 20000
    :let-bind "d dt-ifn"      :body "(d i)"}
   {:id "reify-ifn-call"      :n 400000 :warmup 20000
    :let-bind "r rf-ifn"      :body "(r i)"}
   {:id "record-ifn-call"     :n 400000 :warmup 20000
    :let-bind "r rec-ifn"     :body "(r i)"}
   {:id "keyword-call"        :n 500000 :warmup 25000
    :let-bind "m m-data"      :body "(:a m)"}
   {:id "map-call"            :n 500000 :warmup 25000
    :let-bind "m m-data"      :body "(m :a)"}
   {:id "metafn-call"         :n 400000 :warmup 20000
    :let-bind "f mfn"         :body "(f i)"}
   {:id "jsclass-single-call" :n 400000 :warmup 20000
    :let-bind "b sbox"        :body "(b i)"}
   {:id "jsclass-over-call"   :n 400000 :warmup 20000
    :let-bind "b obox"        :body "(b i)"}
   {:id "jsclass-invoke"      :n 300000 :warmup 15000
    :let-bind "b obox"        :body "(-invoke b i)"}
   {:id "var-held-call"       :n 300000 :warmup 15000
    :let-bind "v (:f v-data)" :body "(v i)"}
   {:id "ifn-miss-obj"        :n 400000 :warmup 20000
    :let-bind "x plain-obj"   :body "(if (ifn? x) 1 0)"}
   {:id "ifn-miss-num"        :n 400000 :warmup 20000
    :let-bind "x plain-num"   :body "(if (ifn? x) 1 0)"}
   {:id "ifn-miss-cls"        :n 400000 :warmup 20000
    :let-bind "x plain-inst"  :body "(if (ifn? x) 1 0)"}])

(def apply-cases
  [{:id "apply-fn-vec"         :n 250000 :warmup 12000
    :let-bind "f add2 t v1"    :body "(apply f i t)"}
   {:id "apply-fn-list"        :n 250000 :warmup 12000
    :let-bind "f add2 t l1"    :body "(apply f i t)"}
   {:id "apply-kw-vec"         :n 250000 :warmup 12000
    :let-bind "k :a m m-data t v1" :body "(apply k m t)"}
   {:id "apply-kw-list"        :n 250000 :warmup 12000
    :let-bind "k :a m m-data t l1" :body "(apply k m t)"}
   {:id "apply-map-vec"        :n 250000 :warmup 12000
    :let-bind "m m-data t v1"  :body "(apply m :a t)"}
   {:id "apply-map-list"       :n 250000 :warmup 12000
    :let-bind "m m-data t l1"  :body "(apply m :a t)"}
   {:id "apply-vec-vec"        :n 250000 :warmup 12000
    :let-bind "v vec-data t v0" :body "(apply v t)"}
   {:id "apply-vec-list"       :n 250000 :warmup 12000
    :let-bind "v vec-data t l0" :body "(apply v t)"}
   {:id "apply-var-vec"        :n 200000 :warmup 10000
    :let-bind "v (:f2 v-data) t v1" :body "(apply v i t)"}
   {:id "apply-var-list"       :n 200000 :warmup 10000
    :let-bind "v (:f2 v-data) t l1" :body "(apply v i t)"}
   {:id "apply-deftype-vec"    :n 200000 :warmup 10000
    :let-bind "d dt-ifn2 t v1" :body "(apply d i t)"}
   {:id "apply-deftype-list"   :n 200000 :warmup 10000
    :let-bind "d dt-ifn2 t l1" :body "(apply d i t)"}
   {:id "apply-record-vec"     :n 200000 :warmup 10000
    :let-bind "r rec-ifn2 t v1" :body "(apply r i t)"}
   {:id "apply-record-list"    :n 200000 :warmup 10000
    :let-bind "r rec-ifn2 t l1" :body "(apply r i t)"}
   {:id "apply-reify-vec"      :n 200000 :warmup 10000
    :let-bind "r rf-ifn2 t v1" :body "(apply r i t)"}
   {:id "apply-reify-list"     :n 200000 :warmup 10000
    :let-bind "r rf-ifn2 t l1" :body "(apply r i t)"}
   {:id "apply-reify-var-vec"  :n 150000 :warmup 8000
    :let-bind "r rf-var-ifn t v1" :body "(apply r i t)"}
   {:id "apply-reify-var-list" :n 150000 :warmup 8000
    :let-bind "r rf-var-ifn t l1" :body "(apply r i t)"}
   {:id "apply-jsclass-vec"    :n 200000 :warmup 10000
    :let-bind "b obox t v1"    :body "(apply b i t)"}
   {:id "apply-jsclass-list"   :n 200000 :warmup 10000
    :let-bind "b obox t l1"    :body "(apply b i t)"}
   {:id "apply-jssub-vec"      :n 200000 :warmup 10000
    :let-bind "b sub-obox t v1" :body "(apply b i t)"}
   {:id "apply-jssub-list"     :n 200000 :warmup 10000
    :let-bind "b sub-obox t l1" :body "(apply b i t)"}])

(def create-cases
  [{:id "specify-ifn-create"   :n 20000  :warmup 1000
    :let-bind nil
    :body "(let [b (specify! (PlainBox. i) IFn (-invoke ([o x] (+ (.-v o) x seed))))] (b 1))"}
   {:id "reify-ifn-create"     :n 50000  :warmup 2000
    :let-bind nil
    :body "(let [r (reify IFn (-invoke [_ x] (+ i x seed)))] (r 1))"}])

(def group-defs
  {"off"         {:id "off"
                  :label "(i) flag-off (existing fixture)"
                  :expected-flag ":fast-path"
                  :cases (into call-cases apply-cases)}
   "reify-array" {:id "reify-array"
                  :label "(ii) reify IFn before deftypes + extend-type js/Array IFn"
                  :expected-flag ":fast-path"
                  :cases apply-cases}
   "on"          {:id "on"
                  :label "(iii) reverse-order subclass before base class (no applyFixed flag flip)"
                  :expected-flag "[:fast-path :reverse-shadow-ok]"
                  :cases apply-cases}
   "create"      {:id "create"
                  :label "(iv) specify! IFn and runtime reify IFn creation (extend-type live)"
                  :expected-flag ":fast-path"
                  :cases create-cases}})

(def all-group-order ["off" "reify-array" "on" "create"])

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
               :groups all-group-order
               :scale 1.0
               :only nil}]
    (cond
      (nil? a) opts
      (= a "--base")   (recur (rest more) (assoc opts :base (str (fs/absolutize (first more)))))
      (= a "--branch") (recur (rest more) (assoc opts :branch (str (fs/absolutize (first more)))))
      (= a "--rounds") (recur (rest more) (assoc opts :rounds (parse-long (first more))))
      (= a "--levels") (recur (rest more) (assoc opts :levels (str/split (first more) #",")))
      (= a "--groups") (recur (rest more) (assoc opts :groups (str/split (first more) #",")))
      (= a "--scale")  (recur (rest more) (assoc opts :scale (parse-double (first more))))
      (= a "--only")   (recur (rest more) (assoc opts :only (set (str/split (first more) #","))))
      :else (throw (ex-info (str "Unknown arg: " a) {})))))

(defn scaled-n [n scale]
  (max 100 (long (Math/round (* (double n) (double scale))))))

(def report-fn-src
  "(defn report [id n warmup f]
  (let [w (f warmup)
        t0 (js/performance.now)
        chk (f n)
        t1 (js/performance.now)]
    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk \"\\t\" (if (== w -1) 1 0)))))\n")

(defn group-preamble [group-id]
  (case group-id
    "off" ""
    ;; Defined BEFORE any deftype/defrecord/extend-type, and exercised at startup
    ;; so `:advanced` never dead-code-eliminates either extension.
    "reify-array"
    (str
      "(def early-reify (let [v 5] (reify IFn (-invoke [_ x] (+ v x seed)))))\n"
      "(extend-type js/Array IFn (-invoke ([a x] (+ (alength a) x seed))))\n"
      "(when (== (+ (early-reify 1) (#js [1 2] 1)) -999) (js/console.log \"unreachable\"))\n")
    ;; Subclass extended with IFn BEFORE its base class so extension-time
    ;; reverse-order shadow propagation runs while keeping identical checksums.
    "on"
    (str
      "(def trig-pair (js/eval \"(function(){ class TrigBase { constructor(v) { this.v = v; } } class TrigSub extends TrigBase {} return {TrigBase, TrigSub}; })()\"))\n"
      "(def TrigBase (.-TrigBase trig-pair))\n"
      "(def TrigSub (.-TrigSub trig-pair))\n"
      "(extend-type TrigSub IFn (-invoke ([s x] (+ (.-v s) x seed))))\n"
      "(extend-type TrigBase IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
      "(when (== (+ ((TrigSub. 1) 2) ((TrigBase. 1) 2 3)) -999) (js/console.log \"unreachable\"))\n")
    ;; Keep extend-type live in :advanced so extendType.ifnSubs and extendInstance.ifnSp
    ;; stay active while measuring specify! IFn and runtime reify IFn creation.
    "create"
    (str
      "(def CreateExt (js/eval \"(class CreateExt { constructor(v) { this.v = v; } })\"))\n"
      "(extend-type CreateExt IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
      "(when (== ((CreateExt. 1) 2) -999) (js/console.log \"unreachable\"))\n")
    (throw (ex-info (str "Unknown group: " group-id) {}))))

(defn common-header [ns-name group-id]
  (str
    "(ns " ns-name ")\n"
    "(def seed 1)\n"
    "(def v0 [0])\n"
    "(def l0 '(0))\n"
    "(def v1 [3])\n"
    "(def l1 '(3))\n"
    "(when (= (.-length js/process.argv) 999) (set! seed 2) (set! v0 [1]) (set! l0 '(1)) (set! v1 [4]) (set! l1 '(4)))\n"
    (group-preamble group-id)
    "(deftype DtIfn [v] IFn (-invoke [_ x] (+ v x seed)))\n"
    "(deftype DtIfn2 [v] IFn (-invoke [_ x y] (+ v x y seed)))\n"
    "(defrecord RecIfn [v] IFn (-invoke [_ x] (+ v x seed)))\n"
    "(defrecord RecIfn2 [v] IFn (-invoke [_ x y] (+ v x y seed)))\n"
    "(def SingleBox (js/eval \"(class SingleBox { constructor(v) { this.v = v; } })\"))\n"
    "(def box-pair (js/eval \"(function(){ class OverBox { constructor(v) { this.v = v; } } class SubOverBox extends OverBox {} return {OverBox, SubOverBox}; })()\"))\n"
    "(def OverBox (.-OverBox box-pair))\n"
    "(def SubOverBox (.-SubOverBox box-pair))\n"
    "(def PlainBox (js/eval \"(class PlainBox { constructor(v) { this.v = v; } })\"))\n"
    "(extend-type SingleBox IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
    "(extend-type OverBox IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
    "(defn target-fn [x] (+ x seed 5))\n"
    "(defn add2 [x y] (+ x y seed))\n"
    "(def dt-ifn (DtIfn. 7))\n"
    "(def dt-ifn2 (DtIfn2. 7))\n"
    "(def rf-ifn (let [v 11] (reify IFn (-invoke [_ x] (+ v x seed)))))\n"
    "(def rf-ifn2 (let [v 11] (reify IFn (-invoke [_ x y] (+ v x y seed)))))\n"
    "(def rf-var-ifn (let [v 19] (reify IFn (-invoke [_ x & more] (+ v x (first more) seed)))))\n"
    "(def rec-ifn (RecIfn. 13))\n"
    "(def rec-ifn2 (RecIfn2. 13))\n"
    "(def m-data {:a 17 :b 19 :c 23})\n"
    "(def vec-data [11 22 33 44])\n"
    "(def mfn (with-meta (fn [x] (+ x seed 3)) {:tag :meta}))\n"
    "(def sbox (SingleBox. 29))\n"
    "(def obox (OverBox. 31))\n"
    "(def sub-obox (SubOverBox. 41))\n"
    "(def v-data {:f #'target-fn :f2 #'add2})\n"
    "(def plain-obj #js {:k 1})\n"
    "(def plain-num 42)\n"
    "(def plain-inst (PlainBox. 37))\n"
    report-fn-src))

(defn iso-header [ns-name group-id id]
  (let [head (str "(ns " ns-name ")\n"
                  "(def seed 1)\n"
                  "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
                  (group-preamble group-id))
        tails (str "(def v0 [0])\n(def l0 '(0))\n(def v1 [3])\n(def l1 '(3))\n"
                   "(when (= (.-length js/process.argv) 999) (set! v0 [1]) (set! l0 '(1)) (set! v1 [4]) (set! l1 '(4)))\n")]
    (case id
      "deftype-ifn-call"
      (str head "(deftype DtIfn [v] IFn (-invoke [_ x] (+ v x seed)))\n(def dt-ifn (DtIfn. 7))\n" report-fn-src)
      "reify-ifn-call"
      (str head "(def rf-ifn (let [v 11] (reify IFn (-invoke [_ x] (+ v x seed)))))\n" report-fn-src)
      "record-ifn-call"
      (str head "(defrecord RecIfn [v] IFn (-invoke [_ x] (+ v x seed)))\n(def rec-ifn (RecIfn. 13))\n" report-fn-src)
      "keyword-call"
      (str head "(def m-data {:a 17 :b 19 :c 23})\n" report-fn-src)
      "map-call"
      (str head "(def m-data {:a 17 :b 19 :c 23})\n" report-fn-src)
      "metafn-call"
      (str head "(def mfn (with-meta (fn [x] (+ x seed 3)) {:tag :meta}))\n" report-fn-src)
      "jsclass-single-call"
      (str head
           "(def SingleBox (js/eval \"(class SingleBox { constructor(v) { this.v = v; } })\"))\n"
           "(extend-type SingleBox IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
           "(def sbox (SingleBox. 29))\n" report-fn-src)
      "jsclass-over-call"
      (str head
           "(def OverBox (js/eval \"(class OverBox { constructor(v) { this.v = v; } })\"))\n"
           "(extend-type OverBox IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
           "(def obox (OverBox. 31))\n" report-fn-src)
      "jsclass-invoke"
      (str head
           "(def OverBox (js/eval \"(class OverBox { constructor(v) { this.v = v; } })\"))\n"
           "(extend-type OverBox IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
           "(def obox (OverBox. 31))\n" report-fn-src)
      "var-held-call"
      (str head "(defn target-fn [x] (+ x seed 5))\n(def v-data {:f #'target-fn})\n" report-fn-src)
      "ifn-miss-obj"
      (str head "(def plain-obj #js {:k 1})\n" report-fn-src)
      "ifn-miss-num"
      (str head "(def plain-num 42)\n" report-fn-src)
      "ifn-miss-cls"
      (str head
           "(def PlainBox (js/eval \"(class PlainBox { constructor(v) { this.v = v; } })\"))\n"
           "(def plain-inst (PlainBox. 37))\n" report-fn-src)
      "specify-ifn-create"
      (str head
           "(def PlainBox (js/eval \"(class PlainBox { constructor(v) { this.v = v; } })\"))\n"
           report-fn-src)
      "reify-ifn-create"
      (str head report-fn-src)
      ("apply-fn-vec" "apply-fn-list")
      (str head tails "(defn add2 [x y] (+ x y seed))\n" report-fn-src)
      ("apply-kw-vec" "apply-kw-list" "apply-map-vec" "apply-map-list")
      (str head tails "(def m-data {:a 17 :b 19 :c 23})\n" report-fn-src)
      ("apply-vec-vec" "apply-vec-list")
      (str head tails "(def vec-data [11 22 33 44])\n" report-fn-src)
      ("apply-var-vec" "apply-var-list")
      (str head tails "(defn add2 [x y] (+ x y seed))\n(def v-data {:f2 #'add2})\n" report-fn-src)
      ("apply-deftype-vec" "apply-deftype-list")
      (str head tails "(deftype DtIfn2 [v] IFn (-invoke [_ x y] (+ v x y seed)))\n(def dt-ifn2 (DtIfn2. 7))\n" report-fn-src)
      ("apply-record-vec" "apply-record-list")
      (str head tails "(defrecord RecIfn2 [v] IFn (-invoke [_ x y] (+ v x y seed)))\n(def rec-ifn2 (RecIfn2. 13))\n" report-fn-src)
      ("apply-reify-vec" "apply-reify-list")
      (str head tails "(def rf-ifn2 (let [v 11] (reify IFn (-invoke [_ x y] (+ v x y seed)))))\n" report-fn-src)
      ("apply-reify-var-vec" "apply-reify-var-list")
      (str head tails "(def rf-var-ifn (let [v 19] (reify IFn (-invoke [_ x & more] (+ v x (first more) seed)))))\n" report-fn-src)
      ("apply-jsclass-vec" "apply-jsclass-list")
      (str head tails
           "(def OverBox (js/eval \"(class OverBox { constructor(v) { this.v = v; } })\"))\n"
           "(extend-type OverBox IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
           "(def obox (OverBox. 31))\n" report-fn-src)
      ("apply-jssub-vec" "apply-jssub-list")
      (str head tails
           "(def box-pair (js/eval \"(function(){ class OverBox { constructor(v) { this.v = v; } } class SubOverBox extends OverBox {} return {OverBox, SubOverBox}; })()\"))\n"
           "(def OverBox (.-OverBox box-pair))\n(def SubOverBox (.-SubOverBox box-pair))\n"
           "(extend-type OverBox IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
           "(def sub-obox (SubOverBox. 41))\n" report-fn-src)
      (common-header ns-name group-id))))

(defn case-fn-src [{:keys [let-bind body]}]
  (let [loop-src (str "(loop [i 0 acc 0]\n"
                      "  (if (< i n)\n"
                      "    (recur (inc i) (bit-and (+ acc " body ") 0x3fffffff))\n"
                      "    acc))")]
    (if let-bind
      (str "(fn [n] (let [" let-bind "]\n" loop-src "))")
      (str "(fn [n]\n" loop-src ")"))))

(defn ns-slug [s] (str/replace s #"[^a-zA-Z0-9_-]" "-"))
(defn file-slug [s] (str/replace s #"-" "_"))

(defn isolated-ns-source [group-id c scale]
  (let [ns-name (str "ifn-sub." (ns-slug group-id) "-iso-" (ns-slug (:id c)))
        n (scaled-n (:n c) scale)
        w (scaled-n (:warmup c) scale)]
    (str (iso-header ns-name group-id (:id c))
         "(report \"" (:id c) "\" " n " " w " " (case-fn-src c) ")\n")))

(defn mixed-ns-source [group-id selected-cases scale]
  (let [ns-name (str "ifn-sub." (ns-slug group-id) "-mixed")
        fn-defs (for [c selected-cases]
                  (str "(defn run-" (:id c) " [] (report \"" (:id c) "\" "
                       (scaled-n (:n c) scale) " " (scaled-n (:warmup c) scale) " "
                       (case-fn-src c) "))\n"))
        fwd-calls (str/join "\n    " (for [c selected-cases] (str "(run-" (:id c) ")")))
        rev-calls (str/join "\n    " (for [c (reverse selected-cases)] (str "(run-" (:id c) ")")))]
    (str (common-header ns-name group-id)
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

(defn verify-embedded-runtime! [tmp-dir base-bin branch-bin]
  (let [src-dir (fs/path tmp-dir "probe-src")
        _ (fs/create-dirs (fs/path src-dir "probe"))
        probe-src (str
                    "(ns probe.check)\n"
                    "(def cs (js/eval \"(function(){class B{constructor(v){this.v=v;}} class S1 extends B{} class S2 extends S1{} return {B,S2};})()\"))\n"
                    "(def B (.-B cs))\n"
                    "(def S2 (.-S2 cs))\n"
                    "(extend-type B IFn (-invoke ([b x] [:b1 (.-v b) x]) ([b x y] [:b2 (.-v b) x y])))\n"
                    "(defn safe [f] (try (f) (catch :default e [:err (.-name e) (.-message e)])))\n"
                    "(let [s (S2. 7)]\n"
                    "  (js/console.log (pr-str [(safe #(s 1)) (safe #(-invoke s 1 2))])))\n")
        _ (spit (str (fs/path src-dir "probe" "check.cljs")) probe-src)
        run-probe (fn [label bin lvl]
                    (let [out-js (fs/path tmp-dir (str "probe-" label "-" lvl ".js"))]
                      (compile-ns! bin src-dir "probe.check" lvl out-js)
                      (str/trim (:out (process/sh "node" (str out-js))))))
        results (into {}
                      (for [lvl ["none" "advanced"]]
                        [lvl {:base (run-probe "base" base-bin lvl)
                              :branch (run-probe "branch" branch-bin lvl)}]))]
    (doseq [lvl ["none" "advanced"]]
      (let [{:keys [base branch]} (get results lvl)]
        (log (format "Runtime embed probe (%s): base=%s | branch=%s" lvl base branch))
        (when-not (= branch "[[:b1 7 1] [:b2 7 1 2]]")
          (throw (ex-info (str "Branch binary did not embed subclass IFn runtime (" lvl "): " branch) {})))
        (when (= base branch)
          (throw (ex-info (str "Base binary unexpectedly matched branch probe (" lvl "): " base) {})))))
    results))

;; Black-box probe for `applyFixed` fast path and reverse-order shadowing:
;; extends a fresh ProbeBase, creates a child with a replaced `.call` without
;; going through `installMethods`, and calls `(apply fake [1])` (expecting
;; `:fast-path`, proving no global owner-check flag slowed `applyFixed`). In
;; group `on`, also verifies that reverse-order `TrigSub`-before-`TrigBase`
;; propagated a non-enumerable `null` shadow so `(apply (TrigSub. 1) [2 3])`
;; throws `Invalid arity: 2` while `(apply (TrigBase. 1) [2 3])` returns 7.
(defn flag-probe-tail [gid]
  (str
    "(def ProbeBase (js/eval \"(class ProbeBase { constructor(v) { this.v = v; } })\"))\n"
    "(extend-type ProbeBase IFn (-invoke ([_ x] :fast-path)))\n"
    "(def probe-fake (js/Object.create (.-prototype ProbeBase)))\n"
    "(set! (.-call probe-fake) (fn [_ x] :flag-on))\n"
    (if (= gid "on")
      "(let [r (apply probe-fake [1]) rev (try (apply (TrigSub. 1) [2 3]) :leaked (catch :default e (if (and (= (.-message e) \"Invalid arity: 2\") (= (apply (TrigBase. 1) [2 3]) 7)) :reverse-shadow-ok (.-message e))))] (js/console.log (pr-str [r rev])))\n"
      "(js/console.log (pr-str (apply probe-fake [1])))\n")))

(defn verify-flag-states! [tmp-dir branch-bin group-ids levels]
  (let [src-dir (fs/path tmp-dir "flag-probe-src")]
    (fs/create-dirs (fs/path src-dir "fprobe"))
    (into {}
          (for [gid group-ids
                :let [expected (if (= gid "on") "[:fast-path :reverse-shadow-ok]" ":fast-path")
                      mixed-ns (str "fprobe." (ns-slug gid) "-mixed")
                      iso-ns (str "fprobe." (ns-slug gid) "-iso-deftype")
                      _ (spit (str (fs/path src-dir "fprobe" (str (file-slug gid) "_mixed.cljs")))
                              (str (common-header mixed-ns gid) (flag-probe-tail gid)))
                      _ (spit (str (fs/path src-dir "fprobe" (str (file-slug gid) "_iso_deftype.cljs")))
                              (str (iso-header iso-ns gid "apply-deftype-vec") (flag-probe-tail gid)))]]
            [gid
             (into {}
                   (for [lvl levels]
                     (let [run-one (fn [tag ns-name]
                                     (let [out-js (fs/path tmp-dir (str "fprobe-" gid "-" tag "-" lvl ".js"))
                                           _ (compile-ns! branch-bin src-dir ns-name lvl out-js)
                                           res (process/sh "node" (str out-js))]
                                       (when-not (zero? (:exit res))
                                         (throw (ex-info (str "Flag probe failed for " gid "/" tag "/" lvl ":\n" (:err res)) {})))
                                       (str/trim (:out res))))
                           got-mixed (run-one "mixed" mixed-ns)
                           got-iso (run-one "iso" iso-ns)]
                       (log (format "Flag-state assertion (%s, %s): mixed=%s iso=%s (expected %s)"
                                    gid lvl got-mixed got-iso expected))
                       (when-not (and (= got-mixed expected) (= got-iso expected))
                         (throw (ex-info (format "Flag-state mismatch for group %s (%s): expected %s, got mixed=%s iso=%s"
                                                 gid lvl expected got-mixed got-iso) {})))
                       [lvl {:mixed got-mixed :iso got-iso}])))]))))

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

(defn build-programs! [tmp-dir label bin group-cases levels scale]
  (let [src-dir (fs/path tmp-dir "src")
        out-dir (fs/path tmp-dir (str "out-" label))]
    (fs/create-dirs (fs/path src-dir "ifn_sub"))
    (fs/create-dirs out-dir)
    (doseq [[gid selected-cases] group-cases]
      (let [mixed-file (fs/path src-dir "ifn_sub" (str (file-slug gid) "_mixed.cljs"))]
        (when-not (fs/exists? mixed-file)
          (spit (str mixed-file) (mixed-ns-source gid selected-cases scale))
          (doseq [c selected-cases]
            (let [file-stem (str (file-slug gid) "_iso_" (file-slug (:id c)))]
              (spit (str (fs/path src-dir "ifn_sub" (str file-stem ".cljs")))
                    (isolated-ns-source gid c scale)))))))
    (into {}
          (for [lvl levels]
            [lvl
             (into {}
                   (for [[gid selected-cases] group-cases]
                     (let [grp-dir (fs/path out-dir lvl gid)
                           _ (fs/create-dirs grp-dir)
                           mixed-ns (str "ifn-sub." (ns-slug gid) "-mixed")
                           mixed-js (fs/path grp-dir "mixed.js")]
                       (compile-ns! bin src-dir mixed-ns lvl mixed-js)
                       (let [iso-map (into {}
                                           (for [c selected-cases]
                                             (let [ns-name (str "ifn-sub." (ns-slug gid) "-iso-" (ns-slug (:id c)))
                                                   out-js (fs/path grp-dir (str "iso-" (:id c) ".js"))]
                                               (compile-ns! bin src-dir ns-name lvl out-js)
                                               [(:id c) out-js])))]
                         [gid {:mixed mixed-js :iso iso-map}]))))]))))

(defn record-sample! [store-atom k sample]
  (swap! store-atom update k (fnil conj []) sample))

(defn verify-checksums! [checksums-atom id chk]
  (let [prev (get @checksums-atom id)]
    (if (nil? prev)
      (swap! checksums-atom assoc id chk)
      (when (not= prev chk)
        (throw (ex-info (str "Checksum mismatch for " id ": expected " prev ", got " chk) {}))))))

(defn run-compare! [opts group-cases]
  (let [base-bin (:base opts)
        branch-bin (:branch opts)
        group-ids (mapv first group-cases)
        _ (when-not (and base-bin branch-bin (fs/executable? base-bin) (fs/executable? branch-bin))
            (throw (ex-info "Both --base and --branch must be executable binaries" {})))
        tmp-dir (fs/create-temp-dir {:prefix "light-cljs-ifnsub-cmp-"})]
    (try
      (let [probe (verify-embedded-runtime! tmp-dir base-bin branch-bin)
            flag-probes (verify-flag-states! tmp-dir branch-bin group-ids (:levels opts))
            load0 (load-average)
            _ (log (format "Compiling base (%s) and branch (%s) across groups [%s] at %s (load %.2f)..."
                           (subs (sha256-file base-bin) 0 16)
                           (subs (sha256-file branch-bin) 0 16)
                           (str/join "," group-ids)
                           (str/join "," (:levels opts)) (first load0)))
            base-c (build-programs! tmp-dir "base" base-bin group-cases (:levels opts) (:scale opts))
            branch-c (build-programs! tmp-dir "branch" branch-bin group-cases (:levels opts) (:scale opts))
            load-run-start (load-average)
            samples (atom {})
            checksums (atom {})
            rounds (:rounds opts)]
        (doseq [r (range rounds)]
          (let [pair (if (even? r) [[:base base-c] [:branch branch-c]] [[:branch branch-c] [:base base-c]])
                levels (if (even? r) (:levels opts) (reverse (:levels opts)))
                g-order (if (even? r) group-cases (reverse group-cases))
                mix-orders (if (even? r) ["fwd" "rev"] ["rev" "fwd"])]
            (log (format "Round %d/%d (load %.2f)" (inc r) rounds (first (load-average))))
            (doseq [lvl levels]
              (doseq [[gid selected-cases] g-order]
                (let [iso-order (if (even? r) selected-cases (reverse selected-cases))]
                  (doseq [c iso-order]
                    (doseq [[who comp-map] pair]
                      (let [res (run-node! (get-in comp-map [lvl gid :iso (:id c)]))
                            s (get res (:id c))]
                        (verify-checksums! checksums (:id c) (:chk s))
                        (record-sample! samples [who lvl gid :iso (:id c)] s))))
                  (doseq [ord mix-orders]
                    (doseq [[who comp-map] pair]
                      (let [res (run-node! (get-in comp-map [lvl gid :mixed]) ord)]
                        (doseq [[id s] res]
                          (verify-checksums! checksums id (:chk s))
                          (record-sample! samples [who lvl gid (keyword (str "mix-" ord)) id] s))))))))))
        (let [load-end (load-average)
              node-ver (command-text "node" "--version")
              bb-ver (command-text "bb" "--version")
              slower-non-overlap (atom 0)
              faster-non-overlap (atom 0)
              slower-all-three-102 (atom 0)
              total-rows (atom 0)
              notable (atom [])
              flagged-cases (atom #{})
              unique-case-count (count (set (for [[_ cs] group-cases c cs] (:id c))))]
          (println (format "Base: %s (SHA-256 %s)" base-bin (subs (sha256-file base-bin) 0 16)))
          (println (format "Branch: %s (SHA-256 %s)" branch-bin (subs (sha256-file branch-bin) 0 16)))
          (doseq [lvl ["none" "advanced"]]
            (println (format "Embedded-runtime probe (%s): base=%s | branch=%s"
                             lvl (get-in probe [lvl :base]) (get-in probe [lvl :branch]))))
          (doseq [gid group-ids]
            (let [parts (for [lvl (:levels opts)]
                          (let [{:keys [mixed iso]} (get-in flag-probes [gid lvl])]
                            (format "%s: mixed=%s iso=%s" lvl mixed iso)))]
              (println (format "Flag-state probe [%s] (expected %s): %s"
                               gid (:expected-flag (get group-defs gid)) (str/join " | " parts)))))
          (println (format "Node: %s | Babashka: %s | Rounds: %d | Scale: %.2f | Groups: %s"
                           node-ver bb-ver rounds (:scale opts) (str/join "," group-ids)))
          (println (format "1-min load average (unreserved): compile %.2f, run %.2f -> %.2f"
                           (first load0) (first load-run-start) (first load-end)))
          (println (format "Checksums: %d/%d unique cases identical across base, branch, groups, levels, modes, and rounds"
                           (count @checksums) unique-case-count))
          (println)
          (doseq [[gid selected-cases] group-cases]
            (println (format "## Group `%s` — %s" gid (:label (get group-defs gid))))
            (println)
            (doseq [lvl (:levels opts)]
              (println (format "### Group `%s` / Level `%s` (unreserved, %d alternated rounds)" gid lvl rounds))
              (println "| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |")
              (println "|---|---:|---:|---:|---:|")
              (doseq [c selected-cases]
                (let [id (:id c)
                      n (scaled-n (:n c) (:scale opts))
                      ratios (atom {})
                      cell (fn [mode]
                             (let [b0 (stats (map :ns-per-call (get @samples [:base lvl gid mode id])))
                                   b1 (stats (map :ns-per-call (get @samples [:branch lvl gid mode id])))
                                   ratio (/ (:median b1) (:median b0))
                                   overlap? (and (<= (:min b0) (:max b1)) (<= (:min b1) (:max b0)))
                                   slower? (and (not overlap?) (> (:min b1) (:max b0)))
                                   faster? (and (not overlap?) (< (:max b1) (:min b0)))
                                   sign (cond (> ratio 1.0) "slower" (< ratio 1.0) "faster" :else "same")]
                               (swap! ratios assoc mode ratio)
                               (swap! total-rows inc)
                               (when slower? (swap! slower-non-overlap inc))
                               (when faster? (swap! faster-non-overlap inc))
                               (when (>= ratio 1.02)
                                 (swap! flagged-cases conj [gid lvl id]))
                               (when (or (>= ratio 1.02) (<= ratio (/ 1.0 1.02)))
                                 (swap! notable conj {:gid gid :lvl lvl :mode (name mode) :id id :n n
                                                      :b0 b0 :b1 b1 :ratio ratio :sign sign
                                                      :overlap (cond slower? "SLOWER (no overlap)"
                                                                     faster? "faster (no overlap)"
                                                                     :else "overlap")}))
                               (format "`%s (%s-%s) -> %s (%s-%s)` (%.3fx)"
                                       (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                                       (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                                       ratio)))]
                  (println (format "| `%s` | %d | %s | %s | %s |"
                                   id n (cell :iso) (cell :mix-fwd) (cell :mix-rev)))
                  (let [rs (vals @ratios)]
                    (when (and (every? #(> % 1.0) rs) (some #(>= % 1.02) rs))
                      (swap! slower-all-three-102 inc)))))
              (println)))
          (println (format "### Rows with point estimate >= 1.02x or <= 0.980x (%d/%d rows)"
                           (count @notable) @total-rows))
          (if (empty? @notable)
            (println "None.")
            (do
              (println "| Group | Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |")
              (println "|---|---|---|---|---:|---:|---:|---:|---|---|")
              (doseq [{:keys [gid lvl mode id n b0 b1 ratio sign overlap]} @notable]
                (println (format "| `%s` | `%s` | `%s` | `%s` | %d | %s (%s-%s) | %s (%s-%s) | %.3fx | %s | %s |"
                                 gid lvl mode id n
                                 (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                                 (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                                 ratio sign overlap)))))
          (println)
          (println "### Sign in all 3 orders for every row >= 1.02x in any order")
          (if (empty? @flagged-cases)
            (println "None.")
            (do
              (println "| Group | Level | Case | `iso` | `mix-fwd` | `mix-rev` |")
              (println "|---|---|---|---|---|---|")
              (doseq [[gid selected-cases] group-cases
                      lvl (:levels opts)
                      c selected-cases
                      :when (contains? @flagged-cases [gid lvl (:id c)])]
                (let [id (:id c)
                      fmt-sign (fn [mode]
                                 (let [b0 (stats (map :ns-per-call (get @samples [:base lvl gid mode id])))
                                       b1 (stats (map :ns-per-call (get @samples [:branch lvl gid mode id])))
                                       ratio (/ (:median b1) (:median b0))
                                       overlap? (and (<= (:min b0) (:max b1)) (<= (:min b1) (:max b0)))
                                       slower? (and (not overlap?) (> (:min b1) (:max b0)))
                                       faster? (and (not overlap?) (< (:max b1) (:min b0)))
                                       sign (cond (> ratio 1.0) "slower" (< ratio 1.0) "faster" :else "same")
                                       ov (cond slower? "NO-OVERLAP" faster? "no-overlap" :else "overlap")]
                                   (format "%.3fx (%s, %s)" ratio sign ov)))]
                  (println (format "| `%s` | `%s` | `%s` | %s | %s | %s |"
                                   gid lvl id (fmt-sign :iso) (fmt-sign :mix-fwd) (fmt-sign :mix-rev)))))))
          (println)
          (println (format "Summary: %d/%d rows non-overlapping slower (%d/%d non-overlapping faster); %d (group, level, case) entries slower in all 3 orders with >= 1.02x."
                           @slower-non-overlap @total-rows @faster-non-overlap @total-rows @slower-all-three-102))))
      (finally
        (fs/delete-tree tmp-dir)))))

(let [opts (parse-args *command-line-args*)
      group-cases (vec
                    (for [gid (:groups opts)
                          :let [g (or (get group-defs gid)
                                      (throw (ex-info (str "Unknown group: " gid) {})))
                                cs (if-let [only (:only opts)]
                                     (filterv #(contains? only (:id %)) (:cases g))
                                     (:cases g))]
                          :when (seq cs)]
                      [gid cs]))]
  (run-compare! opts group-cases))
