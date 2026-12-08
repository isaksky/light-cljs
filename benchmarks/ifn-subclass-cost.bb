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
;;                      its base class (reverse-order guarded-slot dispatch; not
;;                      `extend-type js/Object`, because master has bug
;;                      light-cljs-1238 there; asserted at none and advanced).
;;   4. `create`      — `specify!` IFn creation on fresh instances of (i) a
;;                      class with no IFn, (ii) an IFn-extended class, (iii) a
;;                      subclass under it, (iv) a deftype, (v) plain `{}` (20,000
;;                      instances), plus compiled `reify` IFn creation (50,000
;;                      values) with `extend-type` live at none and advanced;
;;                      plus full-runtime Node probes (`--probes-only` or when
;;                      `create` is selected) at 20k/200k `specify!` (all 5
;;                      target kinds including deftype & defrecord), 50k/200k
;;                      runtime `makeReify`, heap per kept `makeReify` &
;;                      `specify!` value (plus own-key count and shared `call`
;;                      identity checks), and extending 2,000 & 20,000
;;                      subclasses under one extended class + extending the
;;                      parent afterwards.
;;
;; Usage:
;;   bb benchmarks/ifn-subclass-cost.bb --base BIN_A --branch BIN_B
;;      [--rounds 11] [--levels none,advanced] [--groups off,reify-array,on,create]
;;      [--scale 1.0] [--only id1,id2] [--probes-only | --no-probes | --guard-probes]
;;
;; Never waits for a quiet machine: records the 1-minute load average before and
;; after every phase so all figures are labelled unreserved.
(ns ifn-subclass-cost
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [cheshire.core]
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
  [{:id "specify-no-ifn-class" :n 20000 :warmup 1000
    :let-bind nil
    :body "(let [b (specify! (PlainBox. i) IFn (-invoke ([o x] (+ (.-v o) x seed))))] (b 1))"}
   {:id "specify-ext-class"    :n 20000 :warmup 1000
    :let-bind nil
    :body "(let [b (specify! (OverBox. i) IFn (-invoke ([o x] (+ (.-v o) x seed))))] (b 1))"}
   {:id "specify-ext-sub"      :n 20000 :warmup 1000
    :let-bind nil
    :body "(let [b (specify! (SubOverBox. i) IFn (-invoke ([o x] (+ (.-v o) x seed))))] (b 1))"}
   {:id "specify-deftype"      :n 20000 :warmup 1000
    :let-bind nil
    :body "(let [b (specify! (DtIfn. i) IFn (-invoke ([o x] (+ (.-v o) x seed))))] (b 1))"}
   {:id "specify-plain-obj"    :n 20000 :warmup 1000
    :let-bind nil
    :body "(let [b (specify! #js {:v i} IFn (-invoke ([o x] (+ (.-v o) x seed))))] (b 1))"}
   {:id "reify-ifn-create"     :n 50000 :warmup 2000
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
               :probe-rounds 5
               :levels ["none" "advanced"]
               :groups all-group-order
               :scale 1.0
               :only nil
               :probes-only false
               :guard-probes false
               :no-probes false}]
    (cond
      (nil? a) opts
      (= a "--base")         (recur (rest more) (assoc opts :base (str (fs/absolutize (first more)))))
      (= a "--branch")       (recur (rest more) (assoc opts :branch (str (fs/absolutize (first more)))))
      (= a "--rounds")       (recur (rest more) (assoc opts :rounds (parse-long (first more))))
      (= a "--probe-rounds") (recur (rest more) (assoc opts :probe-rounds (parse-long (first more))))
      (= a "--levels")       (recur (rest more) (assoc opts :levels (str/split (first more) #",")))
      (= a "--groups")       (recur (rest more) (assoc opts :groups (str/split (first more) #",")))
      (= a "--scale")        (recur (rest more) (assoc opts :scale (parse-double (first more))))
      (= a "--only")         (recur (rest more) (assoc opts :only (set (str/split (first more) #","))))
      (= a "--probes-only")  (recur more (assoc opts :probes-only true))
      (= a "--guard-probes") (recur more (assoc opts :guard-probes true))
      (= a "--no-probes")    (recur more (assoc opts :no-probes true))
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
    ;; Subclass extended with IFn BEFORE its base class so reverse-order
    ;; guarded-slot dispatch is exercised while keeping identical checksums.
    "on"
    (str
      "(def trig-pair (js/eval \"(function(){ class TrigBase { constructor(v) { this.v = v; } } class TrigSub extends TrigBase {} return {TrigBase, TrigSub}; })()\"))\n"
      "(def TrigBase (.-TrigBase trig-pair))\n"
      "(def TrigSub (.-TrigSub trig-pair))\n"
      "(extend-type TrigSub IFn (-invoke ([s x] (+ (.-v s) x seed))))\n"
      "(extend-type TrigBase IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
      "(when (== (+ ((TrigSub. 1) 2) ((TrigBase. 1) 2 3)) -999) (js/console.log \"unreachable\"))\n")
    ;; Keep extend-type live in :advanced while measuring specify! IFn and
    ;; compiled reify IFn creation across target shapes.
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
      "specify-no-ifn-class"
      (str head
           "(def PlainBox (js/eval \"(class PlainBox { constructor(v) { this.v = v; } })\"))\n"
           report-fn-src)
      "specify-ext-class"
      (str head
           "(def OverBox (js/eval \"(class OverBox { constructor(v) { this.v = v; } })\"))\n"
           "(extend-type OverBox IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
           report-fn-src)
      "specify-ext-sub"
      (str head
           "(def box-pair (js/eval \"(function(){ class OverBox { constructor(v) { this.v = v; } } class SubOverBox extends OverBox {} return {OverBox, SubOverBox}; })()\"))\n"
           "(def OverBox (.-OverBox box-pair))\n(def SubOverBox (.-SubOverBox box-pair))\n"
           "(extend-type OverBox IFn (-invoke ([b x] (+ (.-v b) x seed)) ([b x y] (+ (.-v b) x y seed))))\n"
           report-fn-src)
      "specify-deftype"
      (str head "(deftype DtIfn [v] IFn (-invoke [_ x] (+ v x seed)))\n" report-fn-src)
      "specify-plain-obj"
      (str head report-fn-src)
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

;; Black-box probe for `applyFixed` fast path and reverse-order subclass dispatch:
;; creates a child of an inline deftype `ProbeDT` with a replaced `.call` and calls
;; `(apply probe-fake [1])` (expecting `:fast-path`, proving `applyFixed` has no
;; global owner-check flag). In group `on`, also verifies reverse-order
;; `TrigSub`-before-`TrigBase` throws `Invalid arity: 2` on `(apply (TrigSub. 1) [2 3])`
;; while `(apply (TrigBase. 1) [2 3])` returns 7.
(defn flag-probe-tail [gid]
  (str
    "(deftype ProbeDT [v] IFn (-invoke [_ x] :fast-path))\n"
    "(def probe-fake (js/Object.create (.-prototype ProbeDT)))\n"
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

(def creation-probe-js
  "const fs = require('fs'), vm = require('vm');
const [,, baseFile, branchFile, roundsArg] = process.argv;
const rounds = Number(roundsArg) || 5;
const baseSrc = fs.readFileSync(baseFile, 'utf8');
const branchSrc = fs.readFileSync(branchFile, 'utf8');

function loadRuntime(src) {
  const ctx = vm.createContext({});
  const patched = src.replace('return rt.extendInstance', 'globalThis.__rt = rt; return rt.extendInstance');
  if (patched === src) throw new Error('failed to expose embedded runtime');
  vm.runInContext(patched, ctx);
  return { rt: ctx.__rt, ctx };
}

function makeTargets({rt, ctx}) {
  const cls = vm.runInContext(`(function(){
    class NoIfn { constructor(v){ this.v = v; } }
    class Ext { constructor(v){ this.v = v; } }
    class Sub extends Ext {}
    return {NoIfn, Ext, Sub};
  })()`, ctx);
  rt.extendType(cls.Ext, [
    ['IFn', 0, null],
    ['IFn/-invoke', 2, (s, x) => s.v + x],
    ['IFn/-invoke', 3, (s, x, y) => s.v + x + y]
  ]);
  const DT = rt.makeType(['v'], [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => s.v + x]], false, null, 'P/DT', null, function (v) { this.v = v; });
  const Rec = rt.makeType(['v'], [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => s.v + x]], true, null, 'P/Rec', null, function (v, m, e, h) { this.v = v; this.__meta = m; this.__extmap = e; this.__hash = h; });
  return { ...cls, DT, Rec, rt, ctx };
}

function runTimed(fn) {
  global.gc();
  const t0 = performance.now();
  const chk = fn();
  const ms = performance.now() - t0;
  return { ms, chk };
}

const timeSpecs = [
  ['specify-no-ifn-20k',   20000,  (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.NoIfn(i),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-no-ifn-200k',  200000, (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.NoIfn(i),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-ext-20k',      20000,  (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.Ext(i),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-ext-200k',     200000, (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.Ext(i),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-sub-20k',      20000,  (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.Sub(i),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-sub-200k',     200000, (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.Sub(i),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-deftype-20k',  20000,  (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.DT(i),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-deftype-200k', 200000, (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.DT(i),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-record-20k',   20000,  (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.Rec(i,null,null,null),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-record-200k',  200000, (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance(new s.Rec(i,null,null,null),[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-plain-20k',    20000,  (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance({v:i},[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['specify-plain-200k',   200000, (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.extendInstance({v:i},[['IFn',0,null],['IFn/-invoke',2,(x,y)=>x.v+y]],true); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['makeReify-50k',        50000,  (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.makeReify([['IFn',0,null],['IFn/-invoke',2,(_x,y)=>i+y]]); a=(a+o.call(null,1))&0x3fffffff; } return a; }],
  ['makeReify-200k',       200000, (s, n) => { let a=0; for (let i=0;i<n;i++){ const o=s.rt.makeReify([['IFn',0,null],['IFn/-invoke',2,(_x,y)=>i+y]]); a=(a+o.call(null,1))&0x3fffffff; } return a; }]
];

// Warmup once per runtime
{
  const wb = makeTargets(loadRuntime(baseSrc)), wc = makeTargets(loadRuntime(branchSrc));
  for (const [, , fn] of timeSpecs) { fn(wb, 500); fn(wc, 500); }
}

const timeSamples = {};
for (const [id] of timeSpecs) timeSamples[id] = { base: [], branch: [] };
for (const id of ['extend-subs-2k', 'extend-parent-after-2k', 'extend-subs-20k', 'extend-parent-after-20k']) {
  timeSamples[id] = { base: [], branch: [] };
}

for (let r = 0; r < rounds; r++) {
  const order = r % 2 === 0 ? [['base', baseSrc], ['branch', branchSrc]] : [['branch', branchSrc], ['base', baseSrc]];
  for (const [id, n, fn] of timeSpecs) {
    for (const [who, src] of order) {
      const s = makeTargets(loadRuntime(src));
      const { ms } = runTimed(() => fn(s, n));
      timeSamples[id][who].push(ms);
    }
  }
  for (const [label, n] of [['2k', 2000], ['20k', 20000]]) {
    for (const [who, src] of order) {
      const { rt, ctx } = loadRuntime(src);
      const { Anc, mkSub } = vm.runInContext(`(function(){ class Anc { constructor(v){ this.v=v; } } return { Anc, mkSub: () => class extends Anc {} }; })()`, ctx);
      rt.extendType(Anc, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => s.v + x], ['IFn/-invoke', 3, (s, x, y) => s.v + x + y]]);
      const subs = Array.from({length: n}, () => mkSub());
      const subR = runTimed(() => {
        for (let i = 0; i < n; i++) rt.extendType(subs[i], [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => s.v + x]]);
        return subs.length;
      });
      const parR = runTimed(() => {
        rt.extendType(Anc, [['IFn', 0, null], ['IFn/-invoke', 2, (s, x) => s.v + x + 1], ['IFn/-invoke', 4, (s, x, y, z) => s.v + x + y + z]]);
        return 1;
      });
      timeSamples['extend-subs-' + label][who].push(subR.ms);
      timeSamples['extend-parent-after-' + label][who].push(parR.ms);
    }
  }
}

function measureHeap(src, kind, count) {
  const s = makeTargets(loadRuntime(src));
  global.gc(); global.gc();
  const h0 = process.memoryUsage().heapUsed;
  const keep = new Array(count);
  if (kind === 'makeReify') {
    for (let i = 0; i < count; i++) keep[i] = s.rt.makeReify([['IFn', 0, null], ['IFn/-invoke', 2, (_x, y) => y]]);
  } else if (kind === 'specify-ext') {
    for (let i = 0; i < count; i++) keep[i] = s.rt.extendInstance(new s.Ext(i), [['IFn', 0, null], ['IFn/-invoke', 2, (x, y) => x.v + y]], true);
  } else if (kind === 'specify-plain') {
    for (let i = 0; i < count; i++) keep[i] = s.rt.extendInstance({v: i}, [['IFn', 0, null], ['IFn/-invoke', 2, (x, y) => x.v + y]], true);
  }
  global.gc(); global.gc();
  const h1 = process.memoryUsage().heapUsed;
  const keys = Object.getOwnPropertyNames(keep[0]).length;
  const sharedCall = keep[0].call === keep[1].call;
  const sampleVal = keep[count - 1].call(null, 1);
  return { bytesPerVal: (h1 - h0) / count, mb: (h1 - h0) / 1e6, keys, sharedCall, sampleVal };
}

const heapResults = {};
for (const kind of ['makeReify', 'specify-ext', 'specify-plain']) {
  const bs = [], cs = [];
  let bMeta, cMeta;
  for (let r = 0; r < 3; r++) {
    const ord = r % 2 === 0 ? ['base', 'branch'] : ['branch', 'base'];
    for (const who of ord) {
      const res = measureHeap(who === 'base' ? baseSrc : branchSrc, kind, 100000);
      if (who === 'base') { bs.push(res.bytesPerVal); bMeta = res; }
      else { cs.push(res.bytesPerVal); cMeta = res; }
    }
  }
  heapResults[kind] = { base: bs, branch: cs, bKeys: bMeta.keys, cKeys: cMeta.keys, bShared: bMeta.sharedCall, cShared: cMeta.sharedCall };
}

console.log(JSON.stringify({ timeSamples, heapResults }));
")

(defn run-creation-probes! [tmp-dir base-bin branch-bin probe-rounds]
  (let [src-dir (fs/path tmp-dir "cprobe-src")
        _ (fs/create-dirs (fs/path src-dir "cprobe"))
        _ (spit (str (fs/path src-dir "cprobe" "rt.cljs"))
                "(ns cprobe.rt)\n(specify! #js {} IFn (-invoke ([_ x] x)))\n")
        base-rt (fs/path tmp-dir "cprobe-base-rt.js")
        branch-rt (fs/path tmp-dir "cprobe-branch-rt.js")
        runner-js (fs/path tmp-dir "cprobe-runner.js")
        _ (compile-ns! base-bin src-dir "cprobe.rt" "none" base-rt)
        _ (compile-ns! branch-bin src-dir "cprobe.rt" "none" branch-rt)
        _ (spit (str runner-js) creation-probe-js)
        load0 (load-average)
        _ (log (format "Running full-runtime Node creation/heap/subclass probes (%d alternated rounds, load %.2f)..."
                       probe-rounds (first load0)))
        res (process/sh "node" "--expose-gc" (str runner-js) (str base-rt) (str branch-rt) (str probe-rounds))
        load1 (load-average)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "Creation probes failed:\n" (:err res) "\n" (:out res)) {})))
    (let [data (cheshire.core/parse-string (str/trim (:out res)) true)
          ts (:timeSamples data)
          hr (:heapResults data)
          order [:specify-no-ifn-20k :specify-no-ifn-200k
                 :specify-ext-20k :specify-ext-200k
                 :specify-sub-20k :specify-sub-200k
                 :specify-deftype-20k :specify-deftype-200k
                 :specify-record-20k :specify-record-200k
                 :specify-plain-20k :specify-plain-200k
                 :makeReify-50k :makeReify-200k
                 :extend-subs-2k :extend-subs-20k
                 :extend-parent-after-2k :extend-parent-after-20k]]
      (println (format "## Full-runtime Node creation, heap, and subclass probes (%d alternated rounds, unreserved load %.2f -> %.2f)"
                       probe-rounds (first load0) (first load1)))
      (println)
      (println "| Probe | Base ms (min-max) | Branch ms (min-max) | Branch/Base |")
      (println "|---|---:|---:|---:|")
      (doseq [k order]
        (let [b0 (stats (get-in ts [k :base]))
              b1 (stats (get-in ts [k :branch]))
              ratio (/ (:median b1) (:median b0))]
          (println (format "| `%s` | `%.2f (%.2f-%.2f)` | `%.2f (%.2f-%.2f)` | %.3fx |"
                           (name k) (:median b0) (:min b0) (:max b0)
                           (:median b1) (:min b1) (:max b1) ratio))))
      (println)
      (println "| Linearity check | Base scale | Branch scale | Expected |")
      (println "|---|---:|---:|---:|")
      (doseq [[lbl lo hi exp] [["specify-no-ifn 200k/20k" :specify-no-ifn-20k :specify-no-ifn-200k "10x"]
                               ["specify-ext 200k/20k"    :specify-ext-20k    :specify-ext-200k    "10x"]
                               ["specify-sub 200k/20k"    :specify-sub-20k    :specify-sub-200k    "10x"]
                               ["specify-deftype 200k/20k" :specify-deftype-20k :specify-deftype-200k "10x"]
                               ["specify-record 200k/20k" :specify-record-20k :specify-record-200k "10x"]
                               ["specify-plain 200k/20k"  :specify-plain-20k  :specify-plain-200k  "10x"]
                               ["makeReify 200k/50k"      :makeReify-50k      :makeReify-200k      "4x"]
                               ["extend-subs 20k/2k"      :extend-subs-2k     :extend-subs-20k     "10x"]]]
        (let [bs (/ (:median (stats (get-in ts [hi :base]))) (:median (stats (get-in ts [lo :base]))))
              cs (/ (:median (stats (get-in ts [hi :branch]))) (:median (stats (get-in ts [lo :branch]))))]
          (println (format "| %s | %.2fx | %.2fx | %s |" lbl bs cs exp))))
      (println)
      (println "| Kept-value heap (100,000 values) | Base B/val (min-max) | Branch B/val (min-max) | Ratio | Own keys (base vs branch) | Shared `call` (base vs branch) |")
      (println "|---|---:|---:|---:|---|---|")
      (doseq [k [:makeReify :specify-ext :specify-plain]]
        (let [e (get hr k)
              b0 (stats (:base e))
              b1 (stats (:branch e))]
          (println (format "| `%s` | `%.1f (%.1f-%.1f)` | `%.1f (%.1f-%.1f)` | %.3fx | %d vs %d | %s vs %s |"
                           (name k) (:median b0) (:min b0) (:max b0)
                           (:median b1) (:min b1) (:max b1) (/ (:median b1) (:median b0))
                           (:bKeys e) (:cKeys e) (:bShared e) (:cShared e)))))
      (println))))

(defn run-guard-probes! [base-bin branch-bin levels rounds]
  (let [tmp (fs/create-temp-dir {:prefix "light-cljs-ifnsub-gp-"})
        run-js (fn [js & args]
                 (let [r (apply process/sh "node" (str js) args)]
                   (when-not (zero? (:exit r)) (throw (ex-info (str "node failed: " (:err r)) {})))
                   (into {} (for [l (str/split-lines (str/trim (:out r))) :when (not (str/blank? l))]
                              (let [[id n ms chk _] (str/split l #"\t")]
                                [id {:ns (/ (* (parse-double ms) 1e6) (double (parse-long n)))
                                     :n (parse-long n)
                                     :chk (parse-long chk)}])))))
        bench-probe
        (fn [title header-base header-branch case-specs]
          (let [sb (fs/path tmp "sb") sc (fs/path tmp "sc")
                _ (do (fs/delete-tree sb) (fs/delete-tree sc)
                      (fs/create-dirs (fs/path sb "p")) (fs/create-dirs (fs/path sc "p")))
                mk-mixed (fn [hdr]
                           (str hdr
                                (apply str
                                  (for [{:keys [id n w letb body]} case-specs]
                                    (str "(defn run-" id " [] (report \"" id "\" " n " " w " (fn [n] (let [" letb "] (loop [i 0 acc 0] (if (< i n) (recur (inc i) (bit-and (+ acc " body ") 0x3fffffff)) acc))))))\n")))
                                "(if (= (aget js/process.argv 2) \"rev\") (do "
                                (str/join " " (for [{:keys [id]} (reverse case-specs)] (str "(run-" id ")")))
                                ") (do "
                                (str/join " " (for [{:keys [id]} case-specs] (str "(run-" id ")")))
                                "))\n"))
                mk-iso (fn [hdr {:keys [id n w letb body]}]
                         (str hdr
                              "(report \"" id "\" " n " " w " (fn [n] (let [" letb "] (loop [i 0 acc 0] (if (< i n) (recur (inc i) (bit-and (+ acc " body ") 0x3fffffff)) acc)))))\n"))
                load-c (load-average)
                _ (spit (str (fs/path sb "p" "mix.cljs")) (mk-mixed header-base))
                _ (spit (str (fs/path sc "p" "mix.cljs")) (mk-mixed header-branch))
                mix-bins (into {}
                               (for [lvl levels [who bin sd] [[:base base-bin sb] [:branch branch-bin sc]]]
                                 (let [out (fs/path tmp (str "mix-" (name who) "-" lvl ".js"))]
                                   (compile-ns! bin sd "p.mix" lvl out)
                                   [[who lvl] out])))
                iso-bins (into {}
                               (for [{:keys [id] :as c} case-specs
                                     :let [ns-s (str "p.iso-" id)
                                           file-s (str "iso_" (str/replace id "-" "_") ".cljs")
                                           hb (str/replace-first header-base "(ns p.mix)" (str "(ns " ns-s ")"))
                                           hc (str/replace-first header-branch "(ns p.mix)" (str "(ns " ns-s ")"))
                                           _ (spit (str (fs/path sb "p" file-s)) (mk-iso hb c))
                                           _ (spit (str (fs/path sc "p" file-s)) (mk-iso hc c))]
                                     lvl levels [who bin sd] [[:base base-bin sb] [:branch branch-bin sc]]]
                                 (let [out (fs/path tmp (str "iso-" id "-" (name who) "-" lvl ".js"))]
                                   (compile-ns! bin sd ns-s lvl out)
                                   [[who lvl id] out])))
                samples (atom {})
                chks (atom {})
                load0 (load-average)]
            (doseq [r (range rounds)]
              (let [whos (if (even? r) [:base :branch] [:branch :base])
                    ords (if (even? r) ["fwd" "rev"] ["rev" "fwd"])]
                (doseq [lvl levels]
                  (doseq [{:keys [id]} case-specs who whos]
                    (let [s (get (run-js (get iso-bins [who lvl id])) id)]
                      (swap! samples update [who lvl :iso id] (fnil conj []) (:ns s))
                      (swap! chks update id (fnil conj #{}) (:chk s))))
                  (doseq [ord ords who whos]
                    (let [m (if (= ord "fwd") :mix-fwd :mix-rev)]
                      (doseq [[id s] (run-js (get mix-bins [who lvl]) ord)]
                        (swap! samples update [who lvl m id] (fnil conj []) (:ns s))
                        (swap! chks update id (fnil conj #{}) (:chk s))))))))
            (let [load1 (load-average)
                  ok-chks (count (filter #(= 1 (count (val %))) @chks))]
              (assert (= ok-chks (count case-specs)) (str "Checksum mismatch in " title ": " @chks))
              (println (format "### %s (%d rounds, unreserved load compile %.2f, run %.2f -> %.2f; checksums %d/%d)"
                               title rounds (first load-c) (first load0) (first load1) ok-chks (count case-specs)))
              (println)
              (doseq [lvl levels]
                (println (format "#### Level `%s`" lvl))
                (println "| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |")
                (println "|---|---:|---:|---:|---:|")
                (doseq [{:keys [id n]} case-specs]
                  (let [cell (fn [m]
                               (let [b0 (stats (get @samples [:base lvl m id]))
                                     b1 (stats (get @samples [:branch lvl m id]))
                                     rat (/ (:median b1) (:median b0))
                                     ov (and (<= (:min b0) (:max b1)) (<= (:min b1) (:max b0)))
                                     tag (cond (and (not ov) (> (:min b1) (:max b0))) " SLOWER!"
                                               (and (not ov) (< (:max b1) (:min b0))) " faster"
                                               :else "")]
                                 (format "`%s (%s-%s) -> %s (%s-%s)` (%.3fx%s)"
                                         (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                                         (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1)) rat tag)))]
                    (println (format "| `%s` | %d | %s | %s | %s |"
                                     id n (cell :iso) (cell :mix-fwd) (cell :mix-rev)))))
                (println)))))]
    (try
      (let [probe (verify-embedded-runtime! tmp base-bin branch-bin)
            base-sha (sha256-file base-bin)
            branch-sha (sha256-file branch-bin)]
        (println (format "Base: %s (SHA-256 %s)" base-bin base-sha))
        (println (format "Branch: %s (SHA-256 %s)" branch-bin branch-sha))
        (doseq [lvl ["none" "advanced"]]
          (println (format "Embedded-runtime probe (%s): base=%s | branch=%s"
                           lvl (get-in probe [lvl :base]) (get-in probe [lvl :branch]))))
        (println))
      (let [p1-specs [{:id "call-0" :n 400000 :w 20000 :letb "b obox" :body "(b)"}
                      {:id "call-1" :n 400000 :w 20000 :letb "b obox" :body "(b i)"}
                      {:id "call-2" :n 400000 :w 20000 :letb "b obox" :body "(b i 2)"}
                      {:id "call-3" :n 400000 :w 20000 :letb "b obox" :body "(b i 2 3)"}
                      {:id "call-4" :n 400000 :w 20000 :letb "b obox" :body "(b i 2 3 4)"}
                      {:id "apply-vec-0" :n 300000 :w 15000 :letb "b obox t v0" :body "(apply b t)"}
                      {:id "apply-vec-1" :n 300000 :w 15000 :letb "b obox t v1" :body "(apply b t)"}
                      {:id "apply-vec-2" :n 300000 :w 15000 :letb "b obox t v2" :body "(apply b t)"}
                      {:id "apply-vec-3" :n 300000 :w 15000 :letb "b obox t v3" :body "(apply b t)"}
                      {:id "apply-vec-4" :n 300000 :w 15000 :letb "b obox t v4" :body "(apply b t)"}
                      {:id "apply-list-0" :n 300000 :w 15000 :letb "b obox t l0" :body "(apply b t)"}
                      {:id "apply-list-1" :n 300000 :w 15000 :letb "b obox t l1" :body "(apply b t)"}
                      {:id "apply-list-2" :n 300000 :w 15000 :letb "b obox t l2" :body "(apply b t)"}
                      {:id "apply-list-3" :n 300000 :w 15000 :letb "b obox t l3" :body "(apply b t)"}
                      {:id "apply-list-4" :n 300000 :w 15000 :letb "b obox t l4" :body "(apply b t)"}]
            mk-p1-hdr (fn [use-sub?]
                        (str "(ns p.mix)\n"
                             "(def seed 1) (def v0 []) (def v1 [1]) (def v2 [1 2]) (def v3 [1 2 3]) (def v4 [1 2 3 4])\n"
                             "(def l0 '()) (def l1 '(1)) (def l2 '(1 2)) (def l3 '(1 2 3)) (def l4 '(1 2 3 4))\n"
                             "(when (= (.-length js/process.argv) 999) (set! seed 2) (set! v0 [0]) (set! v1 [9]) (set! v2 [9 8]) (set! v3 [9 8 7]) (set! v4 [9 8 7 6]) (set! l0 '(0)) (set! l1 '(9)) (set! l2 '(9 8)) (set! l3 '(9 8 7)) (set! l4 '(9 8 7 6)))\n"
                             "(def cs (js/eval \"(function(){ class OverBox{constructor(v){this.v=v;}} class Sub extends OverBox{} return {OverBox,Sub}; })()\"))\n"
                             "(def OverBox (.-OverBox cs)) (def Sub (.-Sub cs))\n"
                             "(extend-type OverBox IFn (-invoke ([b] (+ (.-v b) seed)) ([b a] (+ (.-v b) a seed)) ([b a c] (+ (.-v b) a c seed)) ([b a c d] (+ (.-v b) a c d seed)) ([b a c d e] (+ (.-v b) a c d e seed))))\n"
                             "(def obox " (if use-sub? "(Sub. 31)" "(OverBox. 31)") ")\n"
                             report-fn-src))
            p3-hdr (str "(ns p.mix)\n"
                        "(def seed 1) (def v1 [1])\n"
                        "(when (= (.-length js/process.argv) 999) (set! seed 2) (set! v1 [9]))\n"
                        "(def cs (js/eval \"(function(){ class C1{constructor(v){this.v=v;}} class C2{constructor(v){this.v=v;}} class C3{constructor(v){this.v=v;}} class C4{constructor(v){this.v=v;}} class C5{constructor(v){this.v=v;}} class C6{constructor(v){this.v=v;}} return {C1,C2,C3,C4,C5,C6}; })()\"))\n"
                        "(def C1 (.-C1 cs)) (def C2 (.-C2 cs)) (def C3 (.-C3 cs)) (def C4 (.-C4 cs)) (def C5 (.-C5 cs)) (def C6 (.-C6 cs))\n"
                        "(extend-type C1 IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
                        "(extend-type C2 IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
                        "(extend-type C3 IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
                        "(extend-type C4 IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
                        "(extend-type C5 IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
                        "(extend-type C6 IFn (-invoke ([b x] (+ (.-v b) x seed))))\n"
                        "(def i1 (C1. 1)) (def i2 (C2. 2)) (def i3 (C3. 3)) (def i4 (C4. 4)) (def i5 (C5. 5)) (def i6 (C6. 6))\n"
                        report-fn-src)
            p3-specs [{:id "c1-apply" :n 300000 :w 15000 :letb "b i1 t v1" :body "(apply b t)"}
                      {:id "c2-apply" :n 300000 :w 15000 :letb "b i2 t v1" :body "(apply b t)"}
                      {:id "c3-apply" :n 300000 :w 15000 :letb "b i3 t v1" :body "(apply b t)"}
                      {:id "c4-apply" :n 300000 :w 15000 :letb "b i4 t v1" :body "(apply b t)"}
                      {:id "c5-apply" :n 300000 :w 15000 :letb "b i5 t v1" :body "(apply b t)"}
                      {:id "c6-apply" :n 300000 :w 15000 :letb "b i6 t v1" :body "(apply b t)"}]]
        (bench-probe "Probe 1A: Single OverBox host instance (base OverBox vs branch OverBox)" (mk-p1-hdr false) (mk-p1-hdr false) p1-specs)
        (bench-probe "Probe 1B: Subclass instance vs master host instance (base OverBox vs branch Sub)" (mk-p1-hdr false) (mk-p1-hdr true) p1-specs)
        (bench-probe "Probe 3: Six extended host classes calling (apply b [1]) (all work on master)" p3-hdr p3-hdr p3-specs))
      (finally (fs/delete-tree tmp)))))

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
  (cond
    (:guard-probes opts)
    (run-guard-probes! (:base opts) (:branch opts) (:levels opts) (:rounds opts))
    (:probes-only opts)
    (let [tmp-dir (fs/create-temp-dir {:prefix "light-cljs-ifnsub-probes-"})]
      (try
        (verify-embedded-runtime! tmp-dir (:base opts) (:branch opts))
        (run-creation-probes! tmp-dir (:base opts) (:branch opts) (:probe-rounds opts))
        (finally (fs/delete-tree tmp-dir))))
    :else
    (do
      (run-compare! opts group-cases)
      (when (and (not (:no-probes opts)) (some #(= "create" (first %)) group-cases))
        (let [tmp-dir (fs/create-temp-dir {:prefix "light-cljs-ifnsub-probes-"})]
          (try
            (run-creation-probes! tmp-dir (:base opts) (:branch opts) (:probe-rounds opts))
            (finally (fs/delete-tree tmp-dir))))))))
