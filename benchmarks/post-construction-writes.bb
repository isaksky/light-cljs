#!/usr/bin/env bb
;; Measure whether post-construction field writes at two pinned sites in
;; src/js_runtime.js cause V8 field-constness deoptimizations or slow readers:
;;   (a) metaFields / setMeta writing meta$LKEY and hash$LKEY
;;   (b) SubvecValue writing meta$LKEY and hash$LKEY on a built SubvecCell
;;
;; Part 1: Runs focused probe programs under `node --trace-deopt` (at both
;; `advanced --pseudo-names` and `advanced`) to record every field-constness
;; deoptimization (count, deopt reason, phase, and reader function).
;;
;; Part 2: Times hash, =, meta, with-meta, and subvec consumers in isolated
;; programs and per-site mixed programs in two orders (plus a no-trigger mixed
;; control to separate late-write effects from multi-consumer polymorphism):
;;   - `iso`: one consumer alone, no late-write trigger
;;   - `mix-ctrl-fwd` / `mix-ctrl-rev`: all consumers in one program, NO trigger
;;   - `mix-fwd`: consumers warm up -> late-write trigger -> consumers timed fwd
;;   - `mix-rev`: late-write trigger first -> consumers warm up + timed rev
;; across alternated rounds.
;;
;; Usage:
;;   Single binary:
;;     bb benchmarks/post-construction-writes.bb [--light BIN] [--rounds 11]
;;       [--levels advanced] [--deopt-only | --time-only | --check-deopts]
;;   Head-to-head comparison:
;;     bb benchmarks/post-construction-writes.bb --base BIN_A --branch BIN_B
;;       [--rounds 11] [--levels advanced] [--deopt-only | --time-only]
;;   Deterministic fixed-site zero-deopt check (exits non-zero if any fixed site deopts):
;;     bb benchmarks/post-construction-writes.bb --check-deopts [--light BIN]
;;
;; Never waits for a quiet machine: records the 1-minute load average before
;; and after every phase so all figures are labelled unreserved.
(ns post-construction-writes
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.string :as str]))

(def here (fs/parent (fs/absolutize *file*)))
(def repo (fs/parent here))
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

(defn command-text [& cmd]
  (try (let [{:keys [out err]} (apply process/sh cmd)]
         (str/trim (str out err)))
       (catch Exception _ nil)))

(defn parse-args [args]
  (loop [[a & more] args
         opts {:rounds 11
               :levels ["advanced"]
               :scale 1.0
               :deopt true
               :time true
               :check-deopts false
               :only nil}]
    (cond
      (nil? a) opts
      (= a "--light")        (recur (rest more) (assoc opts :light (str (fs/absolutize (first more)))))
      (= a "--base")         (recur (rest more) (assoc opts :base (str (fs/absolutize (first more)))))
      (= a "--branch")       (recur (rest more) (assoc opts :branch (str (fs/absolutize (first more)))))
      (= a "--rounds")       (recur (rest more) (assoc opts :rounds (parse-long (first more))))
      (= a "--levels")       (recur (rest more) (assoc opts :levels (str/split (first more) #",")))
      (= a "--scale")        (recur (rest more) (assoc opts :scale (parse-double (first more))))
      (= a "--only")         (recur (rest more) (assoc opts :only (set (str/split (first more) #","))))
      (= a "--sites")        (recur (rest more) (assoc opts :sites (set (str/split (first more) #","))))
      (= a "--groups")       (recur (rest more) (assoc opts :groups (set (map keyword (str/split (first more) #",")))))
      (= a "--deopt-only")   (recur more (assoc opts :deopt true :time false))
      (= a "--time-only")    (recur more (assoc opts :deopt false :time true))
      (= a "--check-deopts") (recur more (assoc opts :check-deopts true :deopt false :time false))
      :else (throw (ex-info (str "Unknown arg: " a) {})))))

(defn compile-ns! [bin src-dir ns-name level out-js & {:keys [pseudo-names]}]
  (let [cmd (cond-> [bin "compile" "--entry" ns-name "--source-paths" (str src-dir)
                     "--optimize" level "--no-cache"]
              pseudo-names (conj "--pseudo-names"))
        res (apply process/sh cmd)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "Compile failed for " ns-name " (" level
                           (when pseudo-names " --pseudo-names") "):\n" (:err res)) {})))
    (spit (str out-js) (:out res))))

;; ---------------------------------------------------------------------------
;; Part 1: --trace-deopt probes for Site (a) and Site (b)
;; ---------------------------------------------------------------------------

(def lazy-const-vec-src
  (str "[" (str/join " " (range 1024)) "]"))

(def lazy-const-list-src
  (str "'(" (str/join " " (range 1024)) ")"))

(def lazy-const-map-src
  (str "{" (str/join " " (for [i (range 512)] (str ":k" i " " i))) "}"))

(def lazy-const-set-src
  (str "#{" (str/join " " (range 1024)) "}"))

(defn deopt-header [ns-name]
  (str
    "(ns " ns-name ")\n"
    "(def seed 1)\n"
    "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
    "(defn dyn-vec [n]\n"
    "  (loop [i 0 v (vector)]\n"
    "    (if (< i n) (recur (inc i) (conj v (+ seed i))) v)))\n"
    "(defn dyn-amap []\n"
    "  (array-map :a seed :b (+ seed 1) :c (+ seed 2) :d (+ seed 3)))\n"
    "(defn dyn-hmap []\n"
    "  (loop [i 0 m (array-map)]\n"
    "    (if (< i 12) (recur (inc i) (assoc m (keyword (str \"k\" i)) (+ seed i))) m)))\n"
    "(defn dyn-hset []\n"
    "  (hash-set seed (+ seed 1) (+ seed 2) (+ seed 3)))\n"
    "(defn dyn-list []\n"
    "  (list seed (+ seed 1) (+ seed 2) (+ seed 3)))\n"
    "(defn dyn-cons []\n"
    "  (cons seed (list (+ seed 1) (+ seed 2) (+ seed 3))))\n"
    "(defn dyn-lazy []\n"
    "  (lazy-seq (cons seed (list (+ seed 1) (+ seed 2)))))\n"
    "(defn dyn-ccons []\n"
    "  (let [b (chunk-buffer 4)]\n"
    "    (chunk-append b seed)\n"
    "    (chunk-append b (+ seed 1))\n"
    "    (chunk-append b (+ seed 2))\n"
    "    (chunk-cons (chunk b) nil)))\n"
    "(defn dyn-uuid [k]\n"
    "  (uuid (str \"00000000-0000-0000-0000-00000000000\" (+ seed k))))\n"
    "(defn dyn-meta []\n"
    "  (array-map :tag seed))\n"
    "(defn phase [label] (js/console.log (str \"===PHASE:\" label \"===\")))\n"))

(def deopt-probes
  [;; Site (a1): setMeta on VectorCell via conjMeta / preserveMeta (conj/assoc/pop on vector with metadata)
   {:id "a1-vec-setmeta"
    :site "a"
    :desc "VectorCell + setMeta: warm meta/with-meta(nil)/=/conj/assoc/hash on plain vectors, then trigger conj/assoc/pop on a metadata-bearing vector"
    :body
    (str
      "(let [v1 (dyn-vec 8)\n"
      "      v2 (dyn-vec 8)\n"
      "      run-readers (fn [v a n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta v)\n"
      "                              w (with-meta v nil)\n"
      "                              eq (= v a)\n"
      "                              c (conj v i)\n"
      "                              u (assoc v 0 i)\n"
      "                              h (hash v)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) (count c) (count u) h (if (identical? w v) 1 0)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers v1 v2 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [mv (with-meta v1 (dyn-meta))\n"
      "          c1 (conj mv 99)\n"
      "          a1 (assoc mv 0 99)\n"
      "          p1 (pop mv)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers v1 v2 40000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count c1) (count a1) (count p1))))))\n")}

   ;; Site (a2): setMeta on VectorCell via with-meta ONLY (VectorCellCopy, not conj/assoc)
   {:id "a2-vec-withmeta-only"
    :site "a"
    :desc "VectorCellCopy + setMeta: warm meta/with-meta(nil)/=/conj/assoc on plain vectors, then trigger only (with-meta v m)"
    :body
    (str
      "(let [v1 (dyn-vec 8)\n"
      "      v2 (dyn-vec 8)\n"
      "      run-readers (fn [v a n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta v)\n"
      "                              w (with-meta v nil)\n"
      "                              eq (= v a)\n"
      "                              c (conj v i)\n"
      "                              u (assoc v 0 i)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) (count c) (count u) (if (identical? w v) 1 0)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers v1 v2 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [mv (with-meta v1 (dyn-meta))]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers v1 v2 40000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (if (meta mv) 1 0))))))\n")}

   ;; Site (a3): setMeta on VectorViewCell via assoc/pop on a metadata-bearing subvec
   {:id "a3-vecview-setmeta"
    :site "a"
    :desc "VectorViewCell + setMeta: warm meta/=/nth/count/assoc/pop on plain VectorViewCells (from (assoc (subvec v 1 9) 0 x)), then trigger assoc/pop on a metadata-bearing subvec"
    :body
    (str
      "(let [v (dyn-vec 16)\n"
      "      sv (subvec v 1 9)\n"
      "      vv1 (assoc sv 0 10)\n"
      "      vv2 (assoc sv 0 10)\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta a)\n"
      "                              w (with-meta a nil)\n"
      "                              eq (= a b)\n"
      "                              x (nth a (bit-and i 7))\n"
      "                              u (assoc a 0 i)\n"
      "                              p (pop a)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) x (count u) (count p) (if (identical? w a) 1 0)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers vv1 vv2 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [msv (with-meta sv (dyn-meta))\n"
      "          a1 (assoc msv 0 99)\n"
      "          p1 (pop msv)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers vv1 vv2 30000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count a1) (count p1))))))\n")}

   ;; Site (a4): setMeta on SymbolCell via with-meta
   {:id "a4-sym-setmeta"
    :site "a"
    :desc "SymbolCell + setMeta: warm meta/=/hash on plain symbols, then trigger (with-meta sym m)"
    :body
    (str
      "(let [s1 (symbol \"ns\" (str \"foo\" seed))\n"
      "      s2 (symbol \"ns\" (str \"foo\" seed))\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (recur (inc i) (bit-and (+ acc (if (meta a) 1 0) (if (= a b) 1 0) (hash a)) 0x3fffffff))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers s1 s2 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [ms (with-meta s1 (dyn-meta))]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers s1 s2 40000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (if (meta ms) 1 0))))))\n")}

   ;; Site (a5): setMeta on VarCell via with-meta
   {:id "a5-var-setmeta"
    :site "a"
    :desc "VarCell + setMeta: warm meta/deref on a Var, then trigger (with-meta v m)"
    :body
    (str
      "(defn f1 [x] (+ x seed))\n"
      "(let [v #'f1\n"
      "      run-readers (fn [vr n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (recur (inc i) (bit-and (+ acc (if (meta vr) 1 0) ((deref vr) i)) 0x3fffffff))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers v 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [mv (with-meta v (dyn-meta))]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers v 40000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (if (meta mv) 1 0))))))\n")}

   ;; Site (a6): metaFields / setMeta on cells WITHOUT meta$LKEY or hash$LKEY in constructor
   ;; (ArrayMapCell, HashMapCell, ListCell, ConsCell, EmptyListCell, RepeatCell, ChunkedSeqCell)
   ;; Note: PersistentHashMap. gets root=hm1 and hasNil=false to match dyn-hmap's field types.
   {:id "a6-metafields-maps-seqs"
    :site "a"
    :desc "metaFields/setMeta on cells without ctor meta/hash (ArrayMap/HashMap/List/Cons/EmptyList/Repeat/ChunkedSeq), no prior hash"
    :body
    (str
      "(let [am1 (dyn-amap) am2 (dyn-amap)\n"
      "      hm1 (dyn-hmap) hm2 (dyn-hmap)\n"
      "      ls1 (dyn-list) ls2 (dyn-list)\n"
      "      cs1 (dyn-cons) cs2 (dyn-cons)\n"
      "      el1 (list) el2 (list)\n"
      "      rp1 (repeat 4 seed) rp2 (repeat 4 seed)\n"
      "      ch1 (seq (dyn-vec 64)) ch2 (seq (dyn-vec 64))\n"
      "      run-readers (fn [n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [a (+ (if (meta am1) 1 0) (if (meta hm1) 1 0) (if (meta ls1) 1 0)\n"
      "                                   (if (meta cs1) 1 0) (if (meta el1) 1 0) (if (meta rp1) 1 0) (if (meta ch1) 1 0))\n"
      "                              b (+ (if (= am1 am2) 1 0) (if (= hm1 hm2) 1 0) (if (= ls1 ls2) 1 0)\n"
      "                                   (if (= cs1 cs2) 1 0) (if (= el1 el2) 1 0) (if (= rp1 rp2) 1 0) (if (= ch1 ch2) 1 0))]\n"
      "                          (recur (inc i) (bit-and (+ acc a b) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers 20000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [m (dyn-meta)\n"
      "          t-am (cljs.core/PersistentArrayMap. m 2 #js [:a seed :b (+ seed 1)] 12345)\n"
      "          t-hm (cljs.core/PersistentHashMap. m 12 hm1 false nil 12345)\n"
      "          t-ls (cljs.core/List. m seed (list (+ seed 1)) 2 12345)\n"
      "          t-cs (cljs.core/Cons. m seed (list (+ seed 1)) 12345)\n"
      "          t-el (cljs.core/EmptyList. m)\n"
      "          t-rp (cljs.core/Repeat. m 4 seed nil 12345)\n"
      "          wm-am (assoc (with-meta am1 m) :z 9)\n"
      "          wm-hm (assoc (with-meta hm1 m) :z 9)\n"
      "          wm-ls (with-meta ls1 m)\n"
      "          wm-cs (with-meta cs1 m)\n"
      "          wm-ch (with-meta ch1 m)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers 20000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count t-am) (count t-hm) (count t-ls) (first t-cs) (count t-el) (first t-rp)\n"
      "                        (count wm-am) (count wm-hm) (count wm-ls) (first wm-cs) (first wm-ch))))))\n")}

   ;; Site (a7): Same as a6 WITH hash warmed up
   {:id "a7-metafields-with-hash"
    :site "a"
    :desc "metaFields/setMeta on ArrayMap/HashMap/List/Cons/EmptyList/Repeat/ChunkedSeq with hash warmed up"
    :body
    (str
      "(let [am1 (dyn-amap) am2 (dyn-amap)\n"
      "      hm1 (dyn-hmap) hm2 (dyn-hmap)\n"
      "      ls1 (dyn-list) ls2 (dyn-list)\n"
      "      cs1 (dyn-cons) cs2 (dyn-cons)\n"
      "      el1 (list) el2 (list)\n"
      "      rp1 (repeat 4 seed) rp2 (repeat 4 seed)\n"
      "      ch1 (seq (dyn-vec 64)) ch2 (seq (dyn-vec 64))\n"
      "      run-readers (fn [n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [a (+ (if (meta am1) 1 0) (if (meta hm1) 1 0) (if (meta ls1) 1 0)\n"
      "                                   (if (meta cs1) 1 0) (if (meta el1) 1 0) (if (meta rp1) 1 0) (if (meta ch1) 1 0))\n"
      "                              b (+ (if (= am1 am2) 1 0) (if (= hm1 hm2) 1 0) (if (= ls1 ls2) 1 0)\n"
      "                                   (if (= cs1 cs2) 1 0) (if (= el1 el2) 1 0) (if (= rp1 rp2) 1 0) (if (= ch1 ch2) 1 0))\n"
      "                              c (+ (hash am1) (hash hm1) (hash ls1) (hash cs1) (hash el1) (hash rp1) (hash ch1))]\n"
      "                          (recur (inc i) (bit-and (+ acc a b c) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers 20000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [m (dyn-meta)\n"
      "          t-am (cljs.core/PersistentArrayMap. m 2 #js [:a seed :b (+ seed 1)] 12345)\n"
      "          t-hm (cljs.core/PersistentHashMap. m 12 hm1 false nil 12345)\n"
      "          t-ls (cljs.core/List. m seed (list (+ seed 1)) 2 12345)\n"
      "          t-cs (cljs.core/Cons. m seed (list (+ seed 1)) 12345)\n"
      "          t-el (cljs.core/EmptyList. m)\n"
      "          t-rp (cljs.core/Repeat. m 4 seed nil 12345)\n"
      "          wm-am (assoc (with-meta am1 m) :z 9)\n"
      "          wm-hm (assoc (with-meta hm1 m) :z 9)\n"
      "          wm-ls (with-meta ls1 m)\n"
      "          wm-cs (with-meta cs1 m)\n"
      "          wm-ch (with-meta ch1 m)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers 20000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count t-am) (count t-hm) (count t-ls) (first t-cs) (count t-el) (first t-rp)\n"
      "                        (count wm-am) (count wm-hm) (count wm-ls) (first wm-cs) (first wm-ch))))))\n")}

   ;; Site (b1): SubvecValue writing non-nil meta and nil hash on built SubvecCell
   {:id "b1-subvec-meta"
    :site "b"
    :desc "SubvecValue (meta only): warm subvec meta/with-meta(nil)/=/nth/count/reduce, then trigger (Subvec. m v 1 9 nil)"
    :body
    (str
      "(let [v (dyn-vec 16)\n"
      "      sv1 (subvec v 1 9)\n"
      "      sv2 (subvec v 1 9)\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta a)\n"
      "                              w (with-meta a nil)\n"
      "                              eq (= a b)\n"
      "                              x (nth a (bit-and i 7))\n"
      "                              c (count a)\n"
      "                              r (reduce + 0 a)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) x c r (if (identical? w a) 1 0)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers sv1 sv2 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [s (cljs.core/Subvec. (dyn-meta) v 1 9 nil)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers sv1 sv2 30000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count s) (if (meta s) 1 0))))))\n")}

   ;; Site (b2): SubvecValue writing nil meta and non-nil hash (no prior hash)
   {:id "b2-subvec-hash-no-prior"
    :site "b"
    :desc "SubvecValue (hash only, no prior hash): warm subvec meta/with-meta(nil)/=/nth/count/reduce, then trigger (Subvec. nil v 1 9 12345)"
    :body
    (str
      "(let [v (dyn-vec 16)\n"
      "      sv1 (subvec v 1 9)\n"
      "      sv2 (subvec v 1 9)\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta a)\n"
      "                              w (with-meta a nil)\n"
      "                              eq (= a b)\n"
      "                              x (nth a (bit-and i 7))\n"
      "                              c (count a)\n"
      "                              r (reduce + 0 a)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) x c r (if (identical? w a) 1 0)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers sv1 sv2 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [s (cljs.core/Subvec. nil v 1 9 12345)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers sv1 sv2 30000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count s) (hash s))))))\n")}

   ;; Site (b3): SubvecValue writing BOTH non-nil meta and non-nil hash, with hash warmed up
   {:id "b3-subvec-both-with-hash"
    :site "b"
    :desc "SubvecValue (meta + hash, hash warmed): warm subvec meta/with-meta(nil)/hash/=/nth/count/reduce, then trigger (Subvec. m v 1 9 12345)"
    :body
    (str
      "(let [v (dyn-vec 16)\n"
      "      sv1 (subvec v 1 9)\n"
      "      sv2 (subvec v 1 9)\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta a)\n"
      "                              w (with-meta a nil)\n"
      "                              h (hash a)\n"
      "                              eq (= a b)\n"
      "                              x (nth a (bit-and i 7))\n"
      "                              c (count a)\n"
      "                              r (reduce + 0 a)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) h (if eq 1 0) x c r (if (identical? w a) 1 0)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers sv1 sv2 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [s (cljs.core/Subvec. (dyn-meta) v 1 9 12345)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers sv1 sv2 30000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count s) (hash s) (if (meta s) 1 0))))))\n")}

   ;; Site (b4): SubvecValue writing nil to both meta and hash
   {:id "b4-subvec-nil-writes"
    :site "b"
    :desc "SubvecValue (nil meta + nil hash): warm subvec meta/with-meta(nil)/=/nth/count/reduce, then trigger (Subvec. nil v 1 9 nil)"
    :body
    (str
      "(let [v (dyn-vec 16)\n"
      "      sv1 (subvec v 1 9)\n"
      "      sv2 (subvec v 1 9)\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta a)\n"
      "                              w (with-meta a nil)\n"
      "                              eq (= a b)\n"
      "                              x (nth a (bit-and i 7))\n"
      "                              c (count a)\n"
      "                              r (reduce + 0 a)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) x c r (if (identical? w a) 1 0)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers sv1 sv2 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [s (cljs.core/Subvec. nil v 1 9 nil)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers sv1 sv2 30000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count s))))))\n")}

   ;; -------------------------------------------------------------------------
   ;; light-cljs-1227 candidates (Sites c, d, e, f) and lazy-cache controls (z)
   ;; -------------------------------------------------------------------------

   ;; Site (c1): hashed(value, cached) on a lazy 1024-element constant vector (no prior hash)
   {:id "c1-hashed-vec-no-hash"
    :site "c"
    :desc "hashed() on lazy 1024-element constant VectorCell (no prior hash): warm meta/with-meta(nil)/=/conj/assoc/nth/count on dynamic vectors, then force lazy constant vector"
    :body
    (str
      "(defn get-const-vec [] " lazy-const-vec-src ")\n"
      "(let [v1 (dyn-vec 8)\n"
      "      v2 (dyn-vec 8)\n"
      "      run-readers (fn [v a n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta v)\n"
      "                              w (with-meta v nil)\n"
      "                              eq (= v a)\n"
      "                              c (conj v i)\n"
      "                              u (assoc v 0 i)\n"
      "                              x (nth v (bit-and i 7))]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) (count c) (count u) x (if (identical? w v) 1 0)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers v1 v2 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [cv (get-const-vec)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers v1 v2 40000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (nth cv seed))))))\n")}

   ;; Site (c2): hashed(value, cached) on a lazy 1024-element constant vector (with hash warmed)
   {:id "c2-hashed-vec-with-hash"
    :site "c"
    :desc "hashed() on lazy 1024-element constant VectorCell (hash warmed): warm meta/=/conj/assoc/nth/hash on dynamic vectors, then force lazy constant vector"
    :body
    (str
      "(defn get-const-vec [] " lazy-const-vec-src ")\n"
      "(let [v1 (dyn-vec 8)\n"
      "      v2 (dyn-vec 8)\n"
      "      run-readers (fn [v a n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta v)\n"
      "                              eq (= v a)\n"
      "                              c (conj v i)\n"
      "                              u (assoc v 0 i)\n"
      "                              x (nth v (bit-and i 7))\n"
      "                              h (hash v)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) (count c) (count u) x h) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers v1 v2 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [cv (get-const-vec)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers v1 v2 40000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (nth cv seed) (hash cv))))))\n")}

   ;; Site (c3): hashed(value, cached) on lazy constant map/list/set
   {:id "c3-hashed-map-list-set"
    :site "c"
    :desc "hashed() on lazy constant HashMap/List/HashSet: warm meta/=/get/first/contains? on dynamic collections, then force lazy constants"
    :body
    (str
      "(defn get-const-list [] " lazy-const-list-src ")\n"
      "(defn get-const-map [] " lazy-const-map-src ")\n"
      "(defn get-const-set [] " lazy-const-set-src ")\n"
      "(let [hm1 (dyn-hmap) hm2 (dyn-hmap)\n"
      "      ls1 (dyn-list) ls2 (dyn-list)\n"
      "      hs1 (dyn-hset) hs2 (dyn-hset)\n"
      "      run-readers (fn [n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [a (+ (if (meta hm1) 1 0) (if (meta ls1) 1 0) (if (meta hs1) 1 0))\n"
      "                              b (+ (if (= hm1 hm2) 1 0) (if (= ls1 ls2) 1 0) (if (= hs1 hs2) 1 0))\n"
      "                              c (+ (get hm1 :k0 0) (first ls1) (if (contains? hs1 seed) 1 0))]\n"
      "                          (recur (inc i) (bit-and (+ acc a b c) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers 20000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [cl (get-const-list)\n"
      "          cm (get-const-map)\n"
      "          cs (get-const-set)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers 20000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (nth cl seed) (get cm (keyword (str \"k\" seed))) (if (contains? cs seed) 1 0))))))\n")}

   ;; Site (d1): Var deferred metadata + with-meta verification (dropped after 1222/1223)
   {:id "d1-var-deferred-meta"
    :site "d"
    :desc "VarCell verification (1222/1223): warm meta/deref/call on constVar and mutable definitionVar, then trigger deferred meta + with-meta on fresh Vars"
    :body
    (str
      "(defn f-const [x] (+ x seed))\n"
      "(def ^:dynamic f-mut (fn [x] (+ x seed)))\n"
      "(when (= (.-length js/process.argv) 999) (set! f-mut (fn [x] x)))\n"
      "(defn ^{:doc \"fresh\"} f-fresh [x] (+ x 2))\n"
      "(let [v1 #'f-const\n"
      "      v2 #'f-mut\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (recur (inc i) (bit-and (+ acc (if (meta a) 1 0) (if (meta b) 1 0) (@a i) (@b i) (a i) (b i)) 0x3fffffff))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers v1 v2 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [vf #'f-fresh\n"
      "          mf (meta vf)\n"
      "          mv1 (with-meta v1 (dyn-meta))\n"
      "          mv2 (with-meta v2 (dyn-meta))]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers v1 v2 30000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (if mf 1 0) (if (meta mv1) 1 0) (if (meta mv2) 1 0))))))\n")}

   ;; Site (e1): Public field setter __hash on UUIDCell (no prior hash)
   {:id "e1-uuid-hash-setter"
    :site "e"
    :desc "UUIDCell .-__hash setter (no prior hash): warm =/.-uuid on UUIDs, then trigger (set! (.-__hash u3) 12345)"
    :body
    (str
      "(let [u1 (dyn-uuid 0)\n"
      "      u2 (dyn-uuid 0)\n"
      "      u3 (dyn-uuid 1)\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (recur (inc i) (bit-and (+ acc (if (= a b) 1 0) (.-length (.-uuid a))) 0x3fffffff))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers u1 u2 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (set! (.-__hash u3) 12345)\n"
      "    (phase \"post\")\n"
      "    (let [w2 (run-readers u1 u2 40000)]\n"
      "      (js/console.log \"CHK\" w1 w2 (.-__hash u3)))))\n")}

   ;; Site (e1b): Public field setter __hash on UUIDCell (with hash warmed)
   {:id "e1b-uuid-hash-setter-hashed"
    :site "e"
    :desc "UUIDCell .-__hash setter (hash warmed): warm =/.-uuid/hash on UUIDs, then trigger (set! (.-__hash u3) 12345)"
    :body
    (str
      "(let [u1 (dyn-uuid 0)\n"
      "      u2 (dyn-uuid 0)\n"
      "      u3 (dyn-uuid 1)\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (recur (inc i) (bit-and (+ acc (if (= a b) 1 0) (.-length (.-uuid a)) (hash a)) 0x3fffffff))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers u1 u2 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (set! (.-__hash u3) 12345)\n"
      "    (phase \"post\")\n"
      "    (let [w2 (run-readers u1 u2 40000)]\n"
      "      (js/console.log \"CHK\" w1 w2 (.-__hash u3)))))\n")}

   ;; Site (e2): Public field setters _hash / _meta on SymbolCell and KeywordCell (no prior hash)
   {:id "e2-sym-kw-setters"
    :site "e"
    :desc "Symbol .-_hash/.-_meta and Keyword .-_hash setters (no prior hash): warm =/name/namespace/meta on Symbols & Keywords, then trigger setters"
    :body
    (str
      "(let [s1 (symbol \"ns\" (str \"foo\" seed))\n"
      "      s2 (symbol \"ns\" (str \"foo\" seed))\n"
      "      s3 (symbol \"ns\" (str \"bar\" seed))\n"
      "      k1 (keyword \"ns\" (str \"foo\" seed))\n"
      "      k2 (keyword \"ns\" (str \"foo\" seed))\n"
      "      k3 (keyword \"ns\" (str \"bar\" seed))\n"
      "      run-readers (fn [n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [a (+ (if (= s1 s2) 1 0) (if (meta s1) 1 0) (.-length (name s1)))\n"
      "                              b (+ (if (= k1 k2) 1 0) (.-length (name k1)))]\n"
      "                          (recur (inc i) (bit-and (+ acc a b) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (set! (.-_hash s3) 12345)\n"
      "    (set! (.-_meta s3) (dyn-meta))\n"
      "    (set! (.-_hash k3) 12345)\n"
      "    (phase \"post\")\n"
      "    (let [w2 (run-readers 40000)]\n"
      "      (js/console.log \"CHK\" w1 w2 (.-_hash s3) (if (meta s3) 1 0) (.-_hash k3)))))\n")}

   ;; Site (e3): Public field setters __hash / meta on Cons, List, EmptyList (no prior hash)
   {:id "e3-cons-list-emptylist-setters"
    :site "e"
    :desc "Cons/List/EmptyList .-__hash and .-meta setters (no prior hash): warm first/rest/count/meta/= on plain instances, then trigger setters"
    :body
    (str
      "(let [c1 (dyn-cons) c2 (dyn-cons) c3 (dyn-cons)\n"
      "      l1 (dyn-list) l2 (dyn-list) l3 (dyn-list)\n"
      "      e1 (list) e2 (list) e3 (cljs.core/EmptyList. nil)\n"
      "      run-readers (fn [n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [a (+ (first c1) (if (meta c1) 1 0) (if (= c1 c2) 1 0))\n"
      "                              b (+ (first l1) (count l1) (if (meta l1) 1 0) (if (= l1 l2) 1 0))\n"
      "                              c (+ (count e1) (if (meta e1) 1 0) (if (= e1 e2) 1 0))]\n"
      "                          (recur (inc i) (bit-and (+ acc a b c) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (set! (.-__hash c3) 12345)\n"
      "    (set! (.-meta c3) (dyn-meta))\n"
      "    (set! (.-__hash l3) 12345)\n"
      "    (set! (.-meta l3) (dyn-meta))\n"
      "    (set! (.-meta e3) (dyn-meta))\n"
      "    (phase \"post\")\n"
      "    (let [w2 (run-readers 30000)]\n"
      "      (js/console.log \"CHK\" w1 w2 (.-__hash c3) (if (meta c3) 1 0) (.-__hash l3) (if (.-meta l3) 1 0) (if (.-meta e3) 1 0)))))\n")}

   ;; Site (e4): Public field setters __hash / meta on LazySeq and ChunkedCons (no prior hash)
   {:id "e4-lazyseq-chunkedcons-setters"
    :site "e"
    :desc "LazySeq .-__hash/.-meta and ChunkedCons .-__hash setters (no prior hash): warm first/rest/meta/= on realized LazySeq & ChunkedCons, then trigger setters"
    :body
    (str
      "(let [lz1 (dyn-lazy) lz2 (dyn-lazy) lz3 (dyn-lazy)\n"
      "      cc1 (dyn-ccons) cc2 (dyn-ccons) cc3 (dyn-ccons)\n"
      "      run-readers (fn [n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [a (+ (first lz1) (if (meta lz1) 1 0) (if (= lz1 lz2) 1 0))\n"
      "                              b (+ (first cc1) (if (meta cc1) 1 0) (if (= cc1 cc2) 1 0))]\n"
      "                          (recur (inc i) (bit-and (+ acc a b) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (set! (.-__hash lz3) 12345)\n"
      "    (set! (.-meta lz3) (dyn-meta))\n"
      "    (set! (.-__hash cc3) 12345)\n"
      "    (phase \"post\")\n"
      "    (let [w2 (run-readers 30000)]\n"
      "      (js/console.log \"CHK\" w1 w2 (.-__hash lz3) (if (meta lz3) 1 0) (.-__hash cc3)))))\n")}

   ;; Site (e5): Public field setter __hash on VectorCell and SubvecCell (no prior hash)
   {:id "e5-vec-subvec-hash-setter"
    :site "e"
    :desc "VectorCell/SubvecCell .-__hash setter (no prior hash): warm meta/=/nth/count/conj/assoc, then trigger (set! (.-__hash v3) 12345) and (set! (.-__hash sv3) 12345)"
    :body
    (str
      "(let [v1 (dyn-vec 16) v2 (dyn-vec 16) v3 (dyn-vec 16)\n"
      "      sv1 (subvec v1 1 9) sv2 (subvec v2 1 9) sv3 (subvec v3 1 9)\n"
      "      run-readers (fn [n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [a (+ (if (meta v1) 1 0) (if (= v1 v2) 1 0) (nth v1 (bit-and i 7)) (count (conj v1 i)) (count (assoc v1 0 i)))\n"
      "                              b (+ (if (meta sv1) 1 0) (if (= sv1 sv2) 1 0) (nth sv1 (bit-and i 7)) (count sv1))]\n"
      "                          (recur (inc i) (bit-and (+ acc a b) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (set! (.-__hash v3) 12345)\n"
      "    (set! (.-__hash sv3) 12345)\n"
      "    (phase \"post\")\n"
      "    (let [w2 (run-readers 30000)]\n"
      "      (js/console.log \"CHK\" w1 w2 (.-__hash v3) (.-__hash sv3)))))\n")}

   ;; Site (f1): subvec adding v$LKEY after SubvecCell construction
   {:id "f1-subvec-v-field"
    :site "f"
    :desc "subvec adding v$LKEY post-construction: warm subvec creation/.-v/meta/nth/count/=/reduce, then trigger Subvec. + with-meta on subvec"
    :body
    (str
      "(let [v (dyn-vec 16)\n"
      "      sv1 (subvec v 1 9)\n"
      "      sv2 (subvec v 1 9)\n"
      "      run-readers (fn [n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [s (subvec v 1 9)\n"
      "                              sn (subvec sv1 1 5)\n"
      "                              m (meta sv1)\n"
      "                              x (nth sv1 (bit-and i 7))\n"
      "                              eq (= sv1 sv2)\n"
      "                              r (reduce + 0 sv1)\n"
      "                              orig (.-v sv1)]\n"
      "                          (recur (inc i) (bit-and (+ acc (count s) (count sn) (if m 1 0) x (if eq 1 0) r (count orig)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [sc (cljs.core/Subvec. (dyn-meta) v 1 9 nil)\n"
      "          sw (with-meta sv1 (dyn-meta))]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers 30000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count sc) (count (.-v sc)) (if (meta sw) 1 0))))))\n")}

   ;; Site (f2): VectorCell adding callerTail$LKEY via PersistentVector. and vectorAssoc
   {:id "f2-vec-callertail"
    :site "f"
    :desc "VectorCell adding callerTail$LKEY: warm plain VectorCell meta/=/hash/nth/count/conj/assoc/apply/vec, then trigger PersistentVector. (40 items) + assoc at index 0 + with-meta"
    :body
    (str
      "(let [v1 (dyn-vec 8)\n"
      "      v2 (dyn-vec 8)\n"
      "      v40 (dyn-vec 40)\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta a)\n"
      "                              eq (= a b)\n"
      "                              h (hash a)\n"
      "                              x (nth a (bit-and i 7))\n"
      "                              c (conj a i)\n"
      "                              u (assoc a 0 i)\n"
      "                              ap (apply + a)\n"
      "                              vc (vec a)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) h x (count c) (count u) ap (count vc)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers v1 v2 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [pv (cljs.core/PersistentVector. nil 40 5 (.-root v40) #js [1 2 3 4 5 6 7 8] nil)\n"
      "          pa (assoc pv 0 99)\n"
      "          pm (with-meta pv (dyn-meta))]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers v1 v2 30000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count pv) (count pa) (if (meta pm) 1 0))))))\n")}

   ;; Site (z1): Control — lazy vectorHash caching (stays by design)
   {:id "z1-lazy-hash-vec-control"
    :site "z"
    :desc "Control (stays by design): warm VectorCell meta/with-meta(nil)/=/conj/assoc/nth/count without hash, then trigger lazy (hash v1)"
    :body
    (str
      "(let [v1 (dyn-vec 8)\n"
      "      v2 (dyn-vec 8)\n"
      "      run-readers (fn [v a n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta v)\n"
      "                              w (with-meta v nil)\n"
      "                              eq (= v a)\n"
      "                              c (conj v i)\n"
      "                              u (assoc v 0 i)\n"
      "                              x (nth v (bit-and i 7))]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) (count c) (count u) x (if (identical? w v) 1 0)) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers v1 v2 40000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [h (hash v1)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers v1 v2 40000)]\n"
      "        (js/console.log \"CHK\" w1 w2 h)))))\n")}

   ;; Site (z2): Control — lazy viewTrie built$LKEY caching (stays by design)
   {:id "z2-lazy-viewtrie-control"
    :site "z"
    :desc "Control (stays by design): warm SubvecCell meta/nth/count/=/reduce, then trigger viewTrie via (conj sv1 99)"
    :body
    (str
      "(let [v (dyn-vec 16)\n"
      "      sv1 (subvec v 1 9)\n"
      "      sv2 (subvec v 1 9)\n"
      "      run-readers (fn [a b n]\n"
      "                    (loop [i 0 acc 0]\n"
      "                      (if (< i n)\n"
      "                        (let [m (meta a)\n"
      "                              eq (= a b)\n"
      "                              x (nth a (bit-and i 7))\n"
      "                              c (count a)\n"
      "                              r (reduce + 0 a)]\n"
      "                          (recur (inc i) (bit-and (+ acc (if m 1 0) (if eq 1 0) x c r) 0x3fffffff)))\n"
      "                        acc)))]\n"
      "  (phase \"warmup\")\n"
      "  (let [w1 (run-readers sv1 sv2 30000)]\n"
      "    (phase \"trigger\")\n"
      "    (let [c1 (conj sv1 99)]\n"
      "      (phase \"post\")\n"
      "      (let [w2 (run-readers sv1 sv2 30000)]\n"
      "        (js/console.log \"CHK\" w1 w2 (count c1))))))\n")}])

(defn parse-deopt-trace [output]
  (let [lines (str/split-lines output)]
    (loop [ls lines
           phase "init"
           events []]
      (if-let [l (first ls)]
        (cond
          (str/starts-with? l "===PHASE:")
          (let [p (second (re-find #"===PHASE:([^=]+)===" l))]
            (recur (rest ls) p events))

          (or (str/includes? l "[deoptimizing")
              (str/includes? l "[dependent deoptimization")
              (str/includes? l "bailout")
              (str/includes? l "constness")
              (str/includes? l "field type")
              (str/includes? l "field representation")
              (str/includes? l "marked for deoptimization")
              (str/includes? l "marking dependent code"))
          (recur (rest ls) phase (conj events {:phase phase :line (str/trim l)}))

          :else
          (recur (rest ls) phase events))
        events))))

(defn summarize-deopts [events]
  (let [constness (filterv #(str/includes? (str/lower-case (:line %)) "constness") events)
        field-type (filterv #(let [s (str/lower-case (:line %))]
                               (and (str/includes? s "dependent")
                                    (not (str/includes? s "constness"))))
                            events)]
    {:total (count events)
     :constness constness
     :field-type field-type}))

(def fixed-site-probe-ids
  #{"a1-vec-setmeta"
    "a3-vecview-setmeta"
    "b1-subvec-meta"
    "b2-subvec-hash-no-prior"
    "b3-subvec-both-with-hash"
    "b4-subvec-nil-writes"
    "c1-hashed-vec-no-hash"
    "e1-uuid-hash-setter"
    "e1b-uuid-hash-setter-hashed"})

(defn check-fixed-site-deopts! [bin tmp-dir]
  (let [src-dir (fs/path tmp-dir "check-deopt-src")
        out-dir (fs/path tmp-dir "check-deopt-out")
        probes (filterv #(contains? fixed-site-probe-ids (:id %)) deopt-probes)
        failures (atom [])]
    (fs/create-dirs (fs/path src-dir "deopt_probe"))
    (fs/create-dirs out-dir)
    (doseq [{:keys [id site body]} probes]
      (let [file-stem (str/replace id #"-" "_")
            ns-name (str "deopt-probe." id)
            cljs-file (fs/path src-dir "deopt_probe" (str file-stem ".cljs"))
            js-file (fs/path out-dir (str id ".js"))]
        (spit (str cljs-file) (str (deopt-header ns-name) body))
        (compile-ns! bin src-dir ns-name "advanced" js-file)
        (let [res (process/sh "node" "--trace-deopt" (str js-file))
              _ (when-not (zero? (:exit res))
                  (throw (ex-info (str "Node failed for " id ":\n" (:err res) "\n" (:out res)) {})))
              events (parse-deopt-trace (str (:out res) "\n" (:err res)))
              {:keys [constness]} (summarize-deopts events)
              n (count constness)]
          (println (format "%s (site %s): %d field-constness deopt(s)" id site n))
          (when (pos? n)
            (swap! failures conj {:id id :count n})))))
    (if (seq @failures)
      (do
        (binding [*out* *err*]
          (println (format "FAIL: field-constness deoptimizations detected in %d/%d fixed-site probe(s): %s"
                           (count @failures) (count probes)
                           (str/join ", " (map #(str (:id %) "=" (:count %)) @failures)))))
        (System/exit 1))
      (println (format "PASS: 0 field-constness deoptimizations across %d fixed-site probes." (count probes))))))

(defn run-deopt-probes! [bin tmp-dir label & {:keys [sites]}]
  (let [src-dir (fs/path tmp-dir "deopt-src")
        out-dir (fs/path tmp-dir (str "deopt-out-" label))
        probes (if sites
                 (filterv #(contains? sites (:site %)) deopt-probes)
                 deopt-probes)]
    (fs/create-dirs (fs/path src-dir "deopt_probe"))
    (fs/create-dirs out-dir)
    (println (format "## Part 1: V8 `--trace-deopt` probes (%s, SHA-256 `%s`)"
                     label (subs (sha256-file bin) 0 16)))
    (println)
    (println "| Probe | Site | Build | Field-constness deopts | Other dependent deopts | Reader functions invalidated (constness) |")
    (println "|---|---|---|---:|---:|---|")
    (let [details (atom [])]
      (doseq [{:keys [id site desc body]} probes]
        (let [file-stem (str/replace id #"-" "_")
              ns-name (str "deopt-probe." id)
              cljs-file (fs/path src-dir "deopt_probe" (str file-stem ".cljs"))]
          (when-not (fs/exists? cljs-file)
            (spit (str cljs-file) (str (deopt-header ns-name) body)))
          (doseq [[tag pseudo?] [["advanced --pseudo-names" true]
                                 ["advanced" false]]]
            (let [js-file (fs/path out-dir (str id (if pseudo? ".pseudo.js" ".js")))]
              (compile-ns! bin src-dir ns-name "advanced" js-file :pseudo-names pseudo?)
              (let [res (process/sh "node" "--trace-deopt" (str js-file))
                    _ (when-not (zero? (:exit res))
                        (throw (ex-info (str "Node failed for " id ":\n" (:err res) "\n" (:out res)) {})))
                    combined (str (:out res) "\n" (:err res))
                    events (parse-deopt-trace combined)
                    {:keys [constness field-type]} (summarize-deopts events)
                    fn-names (mapv (fn [{:keys [line]}]
                                     (let [tier (second (re-find #"<Code ([^>]+)>" line))
                                           sfi (second (re-find #"<SharedFunctionInfo(?: ([^>]+))?>" line))]
                                       (str (or sfi "<anon>") " (" (or tier "?") ")")))
                                   constness)
                    summary-fns (if (seq fn-names)
                                  (str/join ", " (map (fn [[k v]] (if (> v 1) (str k " x" v) k))
                                                      (sort-by key (frequencies fn-names))))
                                  "none")]
                (println (format "| `%s` | %s | `%s` | %d | %d | %s |"
                                 id site tag (count constness) (count field-type) summary-fns))
                (when pseudo?
                  (swap! details conj {:id id :site site :desc desc :constness constness :field-type field-type})))))))
      (println)
      (doseq [{:keys [id site desc constness field-type]} @details]
        (when (or (seq constness) (seq field-type))
          (println (format "- `%s` (Site %s): %s" id site desc))
          (doseq [{:keys [phase line]} (concat constness field-type)]
            (println (format "  - [%s] `%s`" phase line)))))
      (println))))

;; ---------------------------------------------------------------------------
;; Part 2: Timing programs (isolated + per-group mixed control vs triggered)
;; ---------------------------------------------------------------------------
;; Groups keep each collection family separate so multi-type polymorphism in
;; shared `meta`/`hash` does not mask or mimic field-constness effects:
;;   - `:a-vec`  : VectorCell consumers + Site (a) setMeta trigger (conj/assoc/pop on meta vector)
;;   - `:a-map`  : ArrayMapCell consumers + Site (a) metaFields/setMeta trigger
;;   - `:a-list` : ListCell consumers + Site (a) metaFields/setMeta trigger
;;   - `:b-sv`   : SubvecCell consumers + Site (b) SubvecValue trigger
;; Note: `*-with-meta` cases that construct a fresh copy with metadata are
;; timed both isolated and in mixed programs; for `:a-vec` and `:b-sv`,
;; keeping `with-meta` (non-nil) separate from the pure-reader mixed program
;; avoids confounding `VectorCellCopy`/`VectorViewCopy` map polymorphism with
;; `VectorCell`/`SubvecCell` field constness.

(def timing-cases
  [;; Group :a-vec (VectorCell readers)
   {:id "a-vec-meta"           :group :a-vec  :site :a :n 2000000 :warmup 50000
    :let-bind "v (dyn-vec 8)"
    :body "(if (meta v) 1 0)"}
   {:id "a-vec-with-meta-nil"  :group :a-vec  :site :a :n 1000000 :warmup 30000
    :let-bind "v (dyn-vec 8)"
    :body "(if (identical? (with-meta v nil) v) 1 0)"}
   {:id "a-vec-conj"           :group :a-vec  :site :a :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 8)"
    :body "(count (conj v i))"}
   {:id "a-vec-assoc"          :group :a-vec  :site :a :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 8)"
    :body "(count (assoc v 0 i))"}
   {:id "a-vec-hash"           :group :a-vec  :site :a :n 1000000 :warmup 30000
    :let-bind "v (dyn-vec 8)"
    :body "(hash v)"}
   {:id "a-vec-eq"             :group :a-vec  :site :a :n 500000  :warmup 20000
    :let-bind "v1 (dyn-vec 8) v2 (dyn-vec 8)"
    :body "(if (= v1 v2) 1 0)"}
   {:id "a-vec-with-meta"      :group :a-vec-wm :site :a :n 300000 :warmup 15000
    :let-bind "v (dyn-vec 8) m (dyn-meta)"
    :body "(if (meta (with-meta v m)) 1 0)"}

   ;; Group :a-map (ArrayMapCell readers)
   {:id "a-map-meta"           :group :a-map  :site :a :n 2000000 :warmup 50000
    :let-bind "am (dyn-amap)"
    :body "(if (meta am) 1 0)"}
   {:id "a-map-with-meta-nil"  :group :a-map  :site :a :n 1000000 :warmup 30000
    :let-bind "am (dyn-amap)"
    :body "(if (identical? (with-meta am nil) am) 1 0)"}
   {:id "a-map-with-meta"      :group :a-map  :site :a :n 300000  :warmup 15000
    :let-bind "am (dyn-amap) m (dyn-meta)"
    :body "(if (meta (with-meta am m)) 1 0)"}
   {:id "a-map-hash"           :group :a-map  :site :a :n 1000000 :warmup 30000
    :let-bind "am (dyn-amap)"
    :body "(hash am)"}
   {:id "a-map-eq"             :group :a-map  :site :a :n 300000  :warmup 15000
    :let-bind "am1 (dyn-amap) am2 (dyn-amap)"
    :body "(if (= am1 am2) 1 0)"}

   ;; Group :a-list (ListCell readers)
   {:id "a-list-meta"          :group :a-list :site :a :n 2000000 :warmup 50000
    :let-bind "ls (dyn-list)"
    :body "(if (meta ls) 1 0)"}
   {:id "a-list-hash"          :group :a-list :site :a :n 1000000 :warmup 30000
    :let-bind "ls (dyn-list)"
    :body "(hash ls)"}
   {:id "a-list-eq"            :group :a-list :site :a :n 300000  :warmup 15000
    :let-bind "ls1 (dyn-list) ls2 (dyn-list)"
    :body "(if (= ls1 ls2) 1 0)"}

   ;; Group :a-var (VarCell readers)
   {:id "a-var-meta"           :group :a-var  :site :a :n 2000000 :warmup 50000
    :let-bind "vr #'dyn-vec"
    :body "(if (meta vr) 1 0)"}

   ;; Group :a-meta-upd (preserveMeta / preservedMeta update paths on sets, lists, and maps with metadata)
   {:id "a-hset-conj-meta"     :group :a-meta-upd :site :a :n 300000 :warmup 15000
    :let-bind "hs (with-meta (dyn-hset) (dyn-meta))"
    :body "(count (conj hs (+ 100 (bit-and i 7))))"}
   {:id "a-hset-disj-meta"     :group :a-meta-upd :site :a :n 300000 :warmup 15000
    :let-bind "hs (with-meta (dyn-hset) (dyn-meta))"
    :body "(count (disj hs (+ seed (bit-and i 3))))"}
   {:id "a-sset-conj-meta"     :group :a-meta-upd :site :a :n 200000 :warmup 10000
    :let-bind "ss (with-meta (dyn-sset) (dyn-meta))"
    :body "(count (conj ss (+ 100 (bit-and i 7))))"}
   {:id "a-sset-disj-meta"     :group :a-meta-upd :site :a :n 200000 :warmup 10000
    :let-bind "ss (with-meta (dyn-sset) (dyn-meta))"
    :body "(count (disj ss (+ seed (bit-and i 3))))"}
   {:id "a-list-conj-meta"     :group :a-meta-upd :site :a :n 500000 :warmup 20000
    :let-bind "ls (with-meta (dyn-list) (dyn-meta))"
    :body "(count (conj ls i))"}
   {:id "a-map-assoc-meta"     :group :a-meta-upd :site :a :n 300000 :warmup 15000
    :let-bind "am (with-meta (dyn-amap) (dyn-meta))"
    :body "(count (assoc am :e i))"}

   ;; Group :b-sv (SubvecCell readers, pure SubvecCell without VectorViewCopy)
   {:id "b-sv-meta"            :group :b-sv   :site :b :n 2000000 :warmup 50000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(if (meta sv) 1 0)"}
   {:id "b-sv-with-meta-nil"   :group :b-sv   :site :b :n 1000000 :warmup 30000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(if (identical? (with-meta sv nil) sv) 1 0)"}
   {:id "b-sv-hash"            :group :b-sv   :site :b :n 1000000 :warmup 30000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(hash sv)"}
   {:id "b-sv-eq"              :group :b-sv   :site :b :n 300000  :warmup 15000
    :let-bind "v (dyn-vec 16) sv1 (subvec v 1 9) sv2 (subvec v 1 9)"
    :body "(if (= sv1 sv2) 1 0)"}
   {:id "b-sv-nth"             :group :b-sv   :site :b :n 2000000 :warmup 50000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(nth sv (bit-and i 7))"}
   {:id "b-sv-count"           :group :b-sv   :site :b :n 2000000 :warmup 50000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(count sv)"}
   {:id "b-sv-reduce"          :group :b-sv   :site :b :n 300000  :warmup 15000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(reduce + 0 sv)"}
   {:id "b-sv-with-meta"       :group :b-sv-wm :site :b :n 300000 :warmup 15000
    :let-bind "sv (subvec (dyn-vec 16) 1 9) m (dyn-meta)"
    :body "(if (meta (with-meta sv m)) 1 0)"}

   ;; -------------------------------------------------------------------------
   ;; light-cljs-1227 timing groups (Sites c, e, f, z)
   ;; -------------------------------------------------------------------------

   ;; Group :c-hashed (VectorCell readers WITHOUT hash + lazy 1024-elem constant vector trigger)
   {:id "c-vec-meta"           :group :c-hashed :site :c :n 2000000 :warmup 50000
    :let-bind "v (dyn-vec 8)"
    :body "(if (meta v) 1 0)"}
   {:id "c-vec-eq"             :group :c-hashed :site :c :n 500000  :warmup 20000
    :let-bind "v1 (dyn-vec 8) v2 (dyn-vec 8)"
    :body "(if (= v1 v2) 1 0)"}
   {:id "c-vec-conj"           :group :c-hashed :site :c :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 8)"
    :body "(count (conj v i))"}
   {:id "c-vec-assoc"          :group :c-hashed :site :c :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 8)"
    :body "(count (assoc v 0 i))"}
   {:id "c-vec-nth"            :group :c-hashed :site :c :n 2000000 :warmup 50000
    :let-bind "v (dyn-vec 8)"
    :body "(nth v (bit-and i 7))"}

   ;; Group :c-hashed-h (VectorCell hash & build readers + lazy 1024-elem constant vector trigger)
   {:id "c-vec-hash"           :group :c-hashed-h :site :c :n 1000000 :warmup 30000
    :let-bind "v (dyn-vec 8)"
    :body "(hash v)"}
   {:id "c-vec-build-small"    :group :c-hashed-h :site :c :n 500000  :warmup 20000
    :let-bind "a seed b (+ seed 1) c (+ seed 2) d (+ seed 3)"
    :body "(count (vector a b c d))"}
   {:id "c-vec-build-large"    :group :c-hashed-h :site :c :n 100000  :warmup 5000
    :let-bind "xs (vec (range 40))"
    :body "(count (apply vector xs))"}

   ;; Group :e-uuid (UUID readers + .-__hash setter trigger)
   {:id "e-uuid-eq"            :group :e-uuid :site :e :n 1000000 :warmup 30000
    :let-bind "u1 (dyn-uuid 0) u2 (dyn-uuid 0)"
    :body "(if (= u1 u2) 1 0)"}
   {:id "e-uuid-field"         :group :e-uuid :site :e :n 1000000 :warmup 30000
    :let-bind "u1 (dyn-uuid 0)"
    :body "(.-length (.-uuid u1))"}
   {:id "e-uuid-create"        :group :e-uuid :site :e :n 200000  :warmup 10000
    :let-bind "s (str \"00000000-0000-0000-0000-00000000000\" seed)"
    :body "(.-length (.-uuid (uuid s)))"}

   ;; Group :e-uuid-h (UUID hash reader + .-__hash setter trigger)
   {:id "e-uuid-hash"          :group :e-uuid-h :site :e :n 1000000 :warmup 30000
    :let-bind "u1 (dyn-uuid 0)"
    :body "(hash u1)"}

   ;; Group :e-sym-kw (Symbol & Keyword readers + .-_hash/.-_meta setters trigger)
   {:id "e-sym-eq"             :group :e-sym-kw :site :e :n 1000000 :warmup 30000
    :let-bind "s1 (symbol \"ns\" (str \"foo\" seed)) s2 (symbol \"ns\" (str \"foo\" seed))"
    :body "(if (= s1 s2) 1 0)"}
   {:id "e-sym-meta"           :group :e-sym-kw :site :e :n 2000000 :warmup 50000
    :let-bind "s1 (symbol \"ns\" (str \"foo\" seed))"
    :body "(if (meta s1) 1 0)"}
   {:id "e-sym-name"           :group :e-sym-kw :site :e :n 2000000 :warmup 50000
    :let-bind "s1 (symbol \"ns\" (str \"foo\" seed))"
    :body "(.-length (name s1))"}
   {:id "e-kw-eq"              :group :e-sym-kw :site :e :n 2000000 :warmup 50000
    :let-bind "k1 (keyword \"ns\" (str \"foo\" seed)) k2 (keyword \"ns\" (str \"foo\" seed))"
    :body "(if (= k1 k2) 1 0)"}
   {:id "e-kw-name"            :group :e-sym-kw :site :e :n 2000000 :warmup 50000
    :let-bind "k1 (keyword \"ns\" (str \"foo\" seed))"
    :body "(.-length (name k1))"}

   ;; Group :e-seq (Cons/List/LazySeq/ChunkedCons readers + .-__hash/.-meta setters trigger)
   {:id "e-cons-first"         :group :e-seq :site :e :n 2000000 :warmup 50000
    :let-bind "c1 (dyn-cons)"
    :body "(first c1)"}
   {:id "e-cons-meta"          :group :e-seq :site :e :n 2000000 :warmup 50000
    :let-bind "c1 (dyn-cons)"
    :body "(if (meta c1) 1 0)"}
   {:id "e-list-first"         :group :e-seq :site :e :n 2000000 :warmup 50000
    :let-bind "l1 (dyn-list)"
    :body "(first l1)"}
   {:id "e-lazy-first"         :group :e-seq :site :e :n 2000000 :warmup 50000
    :let-bind "lz1 (dyn-lazy)"
    :body "(first lz1)"}
   {:id "e-lazy-meta"          :group :e-seq :site :e :n 2000000 :warmup 50000
    :let-bind "lz1 (dyn-lazy)"
    :body "(if (meta lz1) 1 0)"}
   {:id "e-ccons-first"        :group :e-seq :site :e :n 2000000 :warmup 50000
    :let-bind "cc1 (dyn-ccons)"
    :body "(first cc1)"}

   ;; Group :f-subvec (subvec creation + SubvecCell readers with v$LKEY)
   {:id "f-subvec-create"      :group :f-subvec :site :f :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 16)"
    :body "(count (subvec v 1 9))"}
   {:id "f-subvec-nested"      :group :f-subvec :site :f :n 500000  :warmup 20000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(count (subvec sv 1 5))"}
   {:id "f-subvec-v"           :group :f-subvec :site :f :n 2000000 :warmup 50000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(count (.-v sv))"}
   {:id "f-subvec-nth"         :group :f-subvec :site :f :n 2000000 :warmup 50000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(nth sv (bit-and i 7))"}
   {:id "f-subvec-meta"        :group :f-subvec :site :f :n 2000000 :warmup 50000
    :let-bind "sv (subvec (dyn-vec 16) 1 9)"
    :body "(if (meta sv) 1 0)"}
   {:id "f-subvec-eq"          :group :f-subvec :site :f :n 300000  :warmup 15000
    :let-bind "v (dyn-vec 16) sv1 (subvec v 1 9) sv2 (subvec v 1 9)"
    :body "(if (= sv1 sv2) 1 0)"}

   ;; Group :f-callertail (plain VectorCell readers + PersistentVector. callerTail$LKEY trigger)
   {:id "f-ct-eq"              :group :f-callertail :site :f :n 500000  :warmup 20000
    :let-bind "v1 (dyn-vec 8) v2 (dyn-vec 8)"
    :body "(if (= v1 v2) 1 0)"}
   {:id "f-ct-hash"            :group :f-callertail :site :f :n 1000000 :warmup 30000
    :let-bind "v (dyn-vec 8)"
    :body "(hash v)"}
   {:id "f-ct-conj"            :group :f-callertail :site :f :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 8)"
    :body "(count (conj v i))"}
   {:id "f-ct-assoc"           :group :f-callertail :site :f :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 8)"
    :body "(count (assoc v 0 i))"}
   {:id "f-ct-nth"             :group :f-callertail :site :f :n 2000000 :warmup 50000
    :let-bind "v (dyn-vec 8)"
    :body "(nth v (bit-and i 7))"}
   {:id "f-ct-apply"           :group :f-callertail :site :f :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 8)"
    :body "(apply + v)"}
   {:id "f-ct-vec"             :group :f-callertail :site :f :n 1000000 :warmup 30000
    :let-bind "v (dyn-vec 8)"
    :body "(count (vec v))"}

   ;; Group :z-ctrl (lazy vectorHash control — stays by design)
   {:id "z-vec-meta"           :group :z-ctrl :site :z :n 2000000 :warmup 50000
    :let-bind "v (dyn-vec 8)"
    :body "(if (meta v) 1 0)"}
   {:id "z-vec-eq"             :group :z-ctrl :site :z :n 500000  :warmup 20000
    :let-bind "v1 (dyn-vec 8) v2 (dyn-vec 8)"
    :body "(if (= v1 v2) 1 0)"}
   {:id "z-vec-conj"           :group :z-ctrl :site :z :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 8)"
    :body "(count (conj v i))"}
   {:id "z-vec-assoc"          :group :z-ctrl :site :z :n 500000  :warmup 20000
    :let-bind "v (dyn-vec 8)"
    :body "(count (assoc v 0 i))"}])

(def group-triggers
  {:a-vec
   "(defn trigger! []
      (let [mv (with-meta (dyn-vec 8) (dyn-meta))
            c1 (conj mv 99)
            a1 (assoc mv 0 99)
            p1 (pop mv)]
        (+ (count c1) (count a1) (count p1))))\n"
   :a-vec-wm
   "(defn trigger! []
      (let [mv (with-meta (dyn-vec 8) (dyn-meta))
            c1 (conj mv 99)]
        (count c1)))\n"
   :a-map
   "(defn trigger! []
      (let [m (dyn-meta)
            t-am (cljs.core/PersistentArrayMap. m 2 #js [:a seed :b (+ seed 1)] 12345)
            wm (assoc (with-meta (dyn-amap) m) :z 9)]
        (+ (count t-am) (count wm))))\n"
   :a-list
   "(defn trigger! []
      (let [m (dyn-meta)
            t-ls (cljs.core/List. m seed (list (+ seed 1)) 2 12345)
            wm (with-meta (dyn-list) m)]
        (+ (count t-ls) (count wm))))\n"
   :a-var
   "(defn trigger! []
      (let [mv (with-meta #'dyn-vec (dyn-meta))]
        (if (meta mv) 1 0)))\n"
   :a-meta-upd
   "(defn trigger! []
      (let [m (dyn-meta)
            hs (conj (with-meta (dyn-hset) m) 99)
            ss (disj (with-meta (dyn-sset) m) seed)
            ls (conj (with-meta (dyn-list) m) 99)
            am (assoc (with-meta (dyn-amap) m) :z 99)]
        (+ (count hs) (count ss) (count ls) (count am))))\n"
   :b-sv
   "(defn trigger! []
      (let [v (dyn-vec 16)
            s1 (cljs.core/Subvec. (dyn-meta) v 1 9 12345)
            s2 (cljs.core/Subvec. nil v 1 9 nil)]
        (+ (count s1) (count s2) (hash s1))))\n"
   :b-sv-wm
   "(defn trigger! []
      (let [v (dyn-vec 16)
            s1 (cljs.core/Subvec. (dyn-meta) v 1 9 12345)]
        (+ (count s1) (hash s1))))\n"
   :c-hashed
   (str "(defn get-const-vec [] " lazy-const-vec-src ")\n"
        "(defn trigger! [] (nth (get-const-vec) seed))\n")
   :c-hashed-h
   (str "(defn get-const-vec [] " lazy-const-vec-src ")\n"
        "(defn trigger! [] (+ (nth (get-const-vec) seed) (hash (get-const-vec))))\n")
   :e-uuid
   "(defn trigger! []
      (let [u3 (dyn-uuid 1)]
        (set! (.-__hash u3) 12345)
        (.-__hash u3)))\n"
   :e-uuid-h
   "(defn trigger! []
      (let [u3 (dyn-uuid 1)]
        (set! (.-__hash u3) 12345)
        (.-__hash u3)))\n"
   :e-sym-kw
   "(defn trigger! []
      (let [s3 (symbol \"ns\" (str \"bar\" seed))
            k3 (keyword \"ns\" (str \"bar\" seed))]
        (set! (.-_hash s3) 12345)
        (set! (.-_meta s3) (dyn-meta))
        (set! (.-_hash k3) 12345)
        (+ (.-_hash s3) (.-_hash k3))))\n"
   :e-seq
   "(defn trigger! []
      (let [c3 (dyn-cons)
            l3 (dyn-list)
            e3 (cljs.core/EmptyList. nil)
            lz3 (dyn-lazy)
            cc3 (dyn-ccons)]
        (set! (.-__hash c3) 12345)
        (set! (.-meta c3) (dyn-meta))
        (set! (.-__hash l3) 12345)
        (set! (.-meta l3) (dyn-meta))
        (set! (.-meta e3) (dyn-meta))
        (set! (.-__hash lz3) 12345)
        (set! (.-meta lz3) (dyn-meta))
        (set! (.-__hash cc3) 12345)
        (+ (.-__hash c3) (.-__hash l3) (.-__hash lz3) (.-__hash cc3))))\n"
   :f-subvec
   "(defn trigger! []
      (let [v (dyn-vec 16)
            sc (cljs.core/Subvec. (dyn-meta) v 1 9 nil)
            sw (with-meta (subvec v 1 9) (dyn-meta))]
        (+ (count sc) (count sw))))\n"
   :f-callertail
   "(defn trigger! []
      (let [v40 (dyn-vec 40)
            pv (cljs.core/PersistentVector. nil 40 5 (.-root v40) #js [1 2 3 4 5 6 7 8] nil)
            pa (assoc pv 0 99)
            pm (with-meta pv (dyn-meta))]
        (+ (count pv) (count pa) (if (meta pm) 1 0))))\n"
   :z-ctrl
   "(defn trigger! []
      (hash (dyn-vec 8)))\n"})

(defn scaled-n [n scale]
  (max 100 (long (Math/round (* (double n) (double scale))))))

(defn timing-header [ns-name]
  (str
    "(ns " ns-name ")\n"
    "(def seed 1)\n"
    "(when (= (.-length js/process.argv) 999) (set! seed 2))\n"
    "(defn dyn-vec [n]\n"
    "  (loop [i 0 v (vector)]\n"
    "    (if (< i n) (recur (inc i) (conj v (+ seed i))) v)))\n"
    "(defn dyn-amap []\n"
    "  (array-map :a seed :b (+ seed 1) :c (+ seed 2) :d (+ seed 3)))\n"
    "(defn dyn-list []\n"
    "  (list seed (+ seed 1) (+ seed 2) (+ seed 3)))\n"
    "(defn dyn-cons []\n"
    "  (cons seed (list (+ seed 1) (+ seed 2) (+ seed 3))))\n"
    "(defn dyn-lazy []\n"
    "  (lazy-seq (cons seed (list (+ seed 1) (+ seed 2)))))\n"
    "(defn dyn-ccons []\n"
    "  (let [b (chunk-buffer 4)]\n"
    "    (chunk-append b seed)\n"
    "    (chunk-append b (+ seed 1))\n"
    "    (chunk-append b (+ seed 2))\n"
    "    (chunk-cons (chunk b) nil)))\n"
    "(defn dyn-uuid [k]\n"
    "  (uuid (str \"00000000-0000-0000-0000-00000000000\" (+ seed k))))\n"
    "(defn dyn-hset []\n"
    "  (hash-set seed (+ seed 1) (+ seed 2) (+ seed 3)))\n"
    "(defn dyn-sset []\n"
    "  (sorted-set seed (+ seed 1) (+ seed 2) (+ seed 3)))\n"
    "(defn dyn-meta []\n"
    "  (array-map :tag seed))\n"
    "(defn time-run [id n f]\n"
    "  (let [t0 (js/performance.now)\n"
    "        chk (f n)\n"
    "        t1 (js/performance.now)]\n"
    "    (js/console.log (str id \"\\t\" n \"\\t\" (- t1 t0) \"\\t\" chk))))\n"))

(defn case-fn-src [{:keys [let-bind body]}]
  (str "(let [" let-bind "]\n"
       "  (fn [n]\n"
       "    (loop [i 0 acc 0]\n"
       "      (if (< i n)\n"
       "        (recur (inc i) (bit-and (+ acc " body ") 0x3fffffff))\n"
       "        acc))))"))

(defn isolated-ns-source [c scale]
  (let [ns-name (str "pcw-bench.iso-" (:id c))
        n (scaled-n (:n c) scale)
        w (scaled-n (:warmup c) scale)]
    (str (timing-header ns-name)
         "(let [f " (case-fn-src c) "\n"
         "      w (f " w ")]\n"
         "  (when (== w -1) (js/console.log \"never\"))\n"
         "  (time-run \"" (:id c) "\" " n " f))\n")))

(defn mixed-group-ns-source [group-key group-cases scale]
  (let [ns-name (str "pcw-bench.mixed-" (name group-key))
        trig-src (get group-triggers group-key)
        fn-defs (for [c group-cases]
                  (str "(def fn-" (:id c) " " (case-fn-src c) ")\n"))
        warm-fwd (str/join "\n      " (for [c group-cases]
                                        (str "(fn-" (:id c) " " (scaled-n (:warmup c) scale) ")")))
        run-fwd (str/join "\n      " (for [c group-cases]
                                       (str "(time-run \"" (:id c) "\" " (scaled-n (:n c) scale) " fn-" (:id c) ")")))
        warm-rev (str/join "\n      " (for [c (reverse group-cases)]
                                        (str "(fn-" (:id c) " " (scaled-n (:warmup c) scale) ")")))
        run-rev (str/join "\n      " (for [c (reverse group-cases)]
                                       (str "(time-run \"" (:id c) "\" " (scaled-n (:n c) scale) " fn-" (:id c) ")")))]
    (str (timing-header ns-name)
         trig-src
         (apply str fn-defs)
         "(let [ord (aget js/process.argv 2)]\n"
         "  (cond\n"
         "    (= ord \"ctrl-fwd\")\n"
         "    (do\n      " warm-fwd "\n      " run-fwd ")\n"
         "    (= ord \"ctrl-rev\")\n"
         "    (do\n      " warm-rev "\n      " run-rev ")\n"
         "    (= ord \"rev\")\n"
         "    (let [t (trigger!)]\n"
         "      (when (== t -1) (js/console.log \"never\"))\n"
         "      " warm-rev "\n"
         "      " run-rev ")\n"
         "    :else\n"
         "    (do\n"
         "      " warm-fwd "\n"
         "      (let [t (trigger!)]\n"
         "        (when (== t -1) (js/console.log \"never\")))\n"
         "      " run-fwd ")))\n")))

(defn run-node-timing! [js-file & args]
  (let [res (apply process/sh "node" (str js-file) args)]
    (when-not (zero? (:exit res))
      (throw (ex-info (str "Node failed for " js-file ":\n" (:err res) "\n" (:out res)) {})))
    (into {}
          (for [line (str/split-lines (str/trim (:out res)))
                :when (not (str/blank? line))]
            (let [[id n-s ms-s chk-s] (str/split line #"\t")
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

(defn build-timing-programs! [tmp-dir label bin selected-cases levels scale]
  (let [src-dir (fs/path tmp-dir "time-src")
        out-dir (fs/path tmp-dir (str "time-out-" label))
        by-group (group-by :group selected-cases)]
    (fs/create-dirs (fs/path src-dir "pcw_bench"))
    (fs/create-dirs out-dir)
    (doseq [[grp-k gcases] by-group]
      (let [stem (str "mixed_" (str/replace (name grp-k) #"-" "_"))
            f (fs/path src-dir "pcw_bench" (str stem ".cljs"))]
        (when-not (fs/exists? f)
          (spit (str f) (mixed-group-ns-source grp-k gcases scale)))))
    (doseq [c selected-cases]
      (let [stem (str "iso_" (str/replace (:id c) #"-" "_"))
            f (fs/path src-dir "pcw_bench" (str stem ".cljs"))]
        (when-not (fs/exists? f)
          (spit (str f) (isolated-ns-source c scale)))))
    (into {}
          (for [lvl levels]
            (let [lvl-dir (fs/path out-dir lvl)]
              (fs/create-dirs lvl-dir)
              (let [mixed-map (into {}
                                    (for [grp-k (keys by-group)]
                                      (let [out-js (fs/path lvl-dir (str "mixed-" (name grp-k) ".js"))]
                                        (compile-ns! bin src-dir (str "pcw-bench.mixed-" (name grp-k)) lvl out-js)
                                        [grp-k out-js])))
                    iso-map (into {}
                                  (for [c selected-cases]
                                    (let [out-js (fs/path lvl-dir (str "iso-" (:id c) ".js"))]
                                      (compile-ns! bin src-dir (str "pcw-bench.iso-" (:id c)) lvl out-js)
                                      [(:id c) out-js])))]
                [lvl {:mixed mixed-map :iso iso-map}]))))))

(defn record-sample! [store-atom k sample]
  (swap! store-atom update k (fnil conj []) sample))

(defn verify-checksums! [checksums-atom id chk]
  (let [prev (get @checksums-atom id)]
    (if (nil? prev)
      (swap! checksums-atom assoc id chk)
      (when (not= prev chk)
        (throw (ex-info (str "Checksum mismatch for " id ": expected " prev ", got " chk) {}))))))

(defn run-single-timing! [opts bin tmp-dir selected-cases]
  (let [load0 (load-average)
        by-group (group-by :group selected-cases)
        _ (log (format "Compiling %d isolated + %d mixed group programs at %s (load %.2f)..."
                       (count selected-cases) (count by-group) (str/join "," (:levels opts)) (first load0)))
        compiled (build-timing-programs! tmp-dir "light" bin selected-cases (:levels opts) (:scale opts))
        load-run-start (load-average)
        samples (atom {})
        checksums (atom {})
        rounds (:rounds opts)]
    (doseq [r (range rounds)]
      (let [levels (if (even? r) (:levels opts) (reverse (:levels opts)))
            iso-order (if (even? r) selected-cases (reverse selected-cases))
            mix-orders (if (even? r) ["ctrl-fwd" "fwd" "ctrl-rev" "rev"] ["rev" "ctrl-rev" "fwd" "ctrl-fwd"])
            groups (if (even? r) (keys by-group) (reverse (keys by-group)))]
        (log (format "Timing round %d/%d (load %.2f)" (inc r) rounds (first (load-average))))
        (doseq [lvl levels]
          (let [{:keys [mixed iso]} (get compiled lvl)
                run-iso (fn []
                          (doseq [c iso-order]
                            (let [res (run-node-timing! (get iso (:id c)))
                                  s (get res (:id c))]
                              (verify-checksums! checksums (:id c) (:chk s))
                              (record-sample! samples [lvl :iso (:id c)] s))))
                run-mix (fn []
                          (doseq [grp-k groups
                                  ord mix-orders]
                            (let [res (run-node-timing! (get mixed grp-k) ord)]
                              (doseq [[id s] res]
                                (verify-checksums! checksums id (:chk s))
                                (record-sample! samples [lvl (keyword (str "mix-" ord)) id] s)))))]
            (if (even? r)
              (do (run-iso) (run-mix))
              (do (run-mix) (run-iso)))))))
    (let [load-end (load-average)]
      (println (format "## Part 2: Timing programs (single binary, unreserved, %d alternated rounds)" rounds))
      (println (format "1-min load average (unreserved): compile %.2f, run %.2f -> %.2f"
                       (first load0) (first load-run-start) (first load-end)))
      (println (format "Checksums: %d/%d identical across all modes and rounds"
                       (count @checksums) (count selected-cases)))
      (println)
      (doseq [lvl (:levels opts)]
        (println (format "### Level `%s` (unreserved, %d alternated rounds)" lvl rounds))
        (println "| Site | Case | N | Isolated ns/op (min-max) | Ctrl fwd | Mix fwd (min-max) | Fwd/Ctrl | Ctrl rev | Mix rev (min-max) | Rev/Ctrl |")
        (println "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|")
        (doseq [c selected-cases]
          (let [id (:id c)
                n (scaled-n (:n c) (:scale opts))
                iso-st (stats (map :ns-per-call (get @samples [lvl :iso id])))
                cf-st  (stats (map :ns-per-call (get @samples [lvl :mix-ctrl-fwd id])))
                mf-st  (stats (map :ns-per-call (get @samples [lvl :mix-fwd id])))
                cr-st  (stats (map :ns-per-call (get @samples [lvl :mix-ctrl-rev id])))
                mr-st  (stats (map :ns-per-call (get @samples [lvl :mix-rev id])))]
            (println (format "| %s | `%s` | %d | %s (%s-%s) | %s | %s (%s-%s) | %.2fx | %s | %s (%s-%s) | %.2fx |"
                             (name (:site c)) id n
                             (fmt-ns (:median iso-st)) (fmt-ns (:min iso-st)) (fmt-ns (:max iso-st))
                             (fmt-ns (:median cf-st))
                             (fmt-ns (:median mf-st)) (fmt-ns (:min mf-st)) (fmt-ns (:max mf-st))
                             (/ (:median mf-st) (:median cf-st))
                             (fmt-ns (:median cr-st))
                             (fmt-ns (:median mr-st)) (fmt-ns (:min mr-st)) (fmt-ns (:max mr-st))
                             (/ (:median mr-st) (:median cr-st))))))
        (println)))))

(defn run-compare-timing! [opts base-bin branch-bin tmp-dir selected-cases]
  (let [load0 (load-average)
        by-group (group-by :group selected-cases)
        _ (log (format "Compiling base (%s) and branch (%s) timing programs at %s (load %.2f)..."
                       (subs (sha256-file base-bin) 0 16) (subs (sha256-file branch-bin) 0 16)
                       (str/join "," (:levels opts)) (first load0)))
        base-c (build-timing-programs! tmp-dir "base" base-bin selected-cases (:levels opts) (:scale opts))
        branch-c (build-timing-programs! tmp-dir "branch" branch-bin selected-cases (:levels opts) (:scale opts))
        load-run-start (load-average)
        samples (atom {})
        checksums (atom {})
        rounds (:rounds opts)]
    (doseq [r (range rounds)]
      (let [pair (if (even? r) [[:base base-c] [:branch branch-c]] [[:branch branch-c] [:base base-c]])
            levels (if (even? r) (:levels opts) (reverse (:levels opts)))
            iso-order (if (even? r) selected-cases (reverse selected-cases))
            mix-orders (if (even? r) ["fwd" "rev"] ["rev" "fwd"])
            groups (if (even? r) (keys by-group) (reverse (keys by-group)))]
        (log (format "Compare round %d/%d (load %.2f)" (inc r) rounds (first (load-average))))
        (doseq [lvl levels]
          (doseq [c iso-order
                  [who comp-map] pair]
            (let [res (run-node-timing! (get-in comp-map [lvl :iso (:id c)]))
                  s (get res (:id c))]
              (verify-checksums! checksums (:id c) (:chk s))
              (record-sample! samples [who lvl :iso (:id c)] s)))
          (doseq [grp-k groups
                  ord mix-orders
                  [who comp-map] pair]
            (let [res (run-node-timing! (get-in comp-map [lvl :mixed grp-k]) ord)]
              (doseq [[id s] res]
                (verify-checksums! checksums id (:chk s))
                (record-sample! samples [who lvl (keyword (str "mix-" ord)) id] s)))))))
    (let [load-end (load-average)
          slower-non-overlap (atom 0)
          total-rows (atom 0)]
      (println (format "## Part 2: Head-to-head timing comparison (unreserved, %d alternated rounds)" rounds))
      (println (format "1-min load average (unreserved): compile %.2f, run %.2f -> %.2f"
                       (first load0) (first load-run-start) (first load-end)))
      (println (format "Checksums: %d/%d identical across base, branch, levels, modes, and rounds"
                       (count @checksums) (count selected-cases)))
      (println)
      (doseq [lvl (:levels opts)
              mode [:iso :mix-fwd :mix-rev]]
        (println (format "### Level `%s` — `%s` (unreserved, %d alternated rounds)" lvl (name mode) rounds))
        (println "| Site | Case | N | Base ns/op (min-max) | Branch ns/op (min-max) | Branch/Base | Overlap? |")
        (println "|---|---|---:|---:|---:|---:|---|")
        (doseq [c selected-cases]
          (let [id (:id c)
                n (scaled-n (:n c) (:scale opts))
                b0 (stats (map :ns-per-call (get @samples [:base lvl mode id])))
                b1 (stats (map :ns-per-call (get @samples [:branch lvl mode id])))
                ratio (/ (:median b1) (:median b0))
                overlap? (and (<= (:min b0) (:max b1)) (<= (:min b1) (:max b0)))
                slower? (and (not overlap?) (> (:min b1) (:max b0)))]
            (swap! total-rows inc)
            (when slower? (swap! slower-non-overlap inc))
            (println (format "| %s | `%s` | %d | %s (%s-%s) | %s (%s-%s) | %.3fx | %s |"
                             (name (:site c)) id n
                             (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                             (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                             ratio
                             (cond slower? "SLOWER (no overlap)"
                                   (not overlap?) "faster (no overlap)"
                                   :else "overlap")))))
        (println))
      (println (format "Summary: %d/%d rows non-overlapping slower." @slower-non-overlap @total-rows))
      (let [ge102 (for [lvl (:levels opts)
                        mode [:iso :mix-fwd :mix-rev]
                        c selected-cases
                        :let [id (:id c)
                              n (scaled-n (:n c) (:scale opts))
                              b0 (stats (map :ns-per-call (get @samples [:base lvl mode id])))
                              b1 (stats (map :ns-per-call (get @samples [:branch lvl mode id])))
                              ratio (/ (:median b1) (:median b0))
                              overlap? (and (<= (:min b0) (:max b1)) (<= (:min b1) (:max b0)))
                              order-str (fn [m]
                                          (let [s0 (stats (map :ns-per-call (get @samples [:base lvl m id])))
                                                s1 (stats (map :ns-per-call (get @samples [:branch lvl m id])))
                                                r (/ (:median s1) (:median s0))]
                                            (format "%.3fx (%s)" r (if (>= r 1.0) "slower" "faster"))))]
                        :when (>= ratio 1.02)]
                    {:lvl lvl :mode (name mode) :id id :n n :b0 b0 :b1 b1 :ratio ratio
                     :overlap (if overlap? "overlap" "no-overlap")
                     :iso (order-str :iso) :fwd (order-str :mix-fwd) :rev (order-str :mix-rev)})]
        (println)
        (println (format "Rows >= 1.02x slower: %d/%d" (count ge102) @total-rows))
        (when (seq ge102)
          (println "| Level | Mode | Case | N | Base ns/op (min-max) | Branch ns/op (min-max) | Branch/Base | Overlap? | `iso` | `mix-fwd` | `mix-rev` |")
          (println "|---|---|---|---:|---:|---:|---:|---|---|---|---|")
          (doseq [{:keys [lvl mode id n b0 b1 ratio overlap iso fwd rev]} ge102]
            (println (format "| `%s` | `%s` | `%s` | %d | %s (%s-%s) | %s (%s-%s) | %.3fx | %s | %s | %s | %s |"
                             lvl mode id n
                             (fmt-ns (:median b0)) (fmt-ns (:min b0)) (fmt-ns (:max b0))
                             (fmt-ns (:median b1)) (fmt-ns (:min b1)) (fmt-ns (:max b1))
                             ratio overlap iso fwd rev))))))))

(let [opts (parse-args *command-line-args*)
      selected (cond-> timing-cases
                 (:only opts)   (->> (filterv #(contains? (:only opts) (:id %))))
                 (:sites opts)  (->> (filterv #(contains? (:sites opts) (name (:site %)))))
                 (:groups opts) (->> (filterv #(contains? (:groups opts) (:group %)))))
      tmp-dir (fs/create-temp-dir {:prefix "light-cljs-pcw-"})
      node-ver (command-text "node" "--version")
      bb-ver (command-text "bb" "--version")]
  (try
    (println (format "Node: %s | Babashka: %s | Rounds: %d | Scale: %.2f"
                     node-ver bb-ver (:rounds opts) (:scale opts)))
    (if (or (:base opts) (:branch opts))
      (let [base-bin (:base opts)
            branch-bin (:branch opts)]
        (when-not (and (fs/executable? base-bin) (fs/executable? branch-bin))
          (throw (ex-info "Both --base and --branch must be executable binaries" {})))
        (println (format "Base: %s (SHA-256 %s)" base-bin (subs (sha256-file base-bin) 0 16)))
        (println (format "Branch: %s (SHA-256 %s)" branch-bin (subs (sha256-file branch-bin) 0 16)))
        (println)
        (when (:deopt opts)
          (run-deopt-probes! base-bin tmp-dir "base" :sites (:sites opts))
          (run-deopt-probes! branch-bin tmp-dir "branch" :sites (:sites opts)))
        (when (:time opts)
          (run-compare-timing! opts base-bin branch-bin tmp-dir selected)))
      (let [bin (or (:light opts) (str (fs/path repo "target/release/light-cljs")))]
        (when-not (fs/executable? bin)
          (throw (ex-info (str "No executable binary at " bin) {})))
        (println (format "Binary: %s (SHA-256 %s)" bin (subs (sha256-file bin) 0 16)))
        (println)
        (if (:check-deopts opts)
          (check-fixed-site-deopts! bin tmp-dir)
          (do
            (when (:deopt opts)
              (run-deopt-probes! bin tmp-dir "light" :sites (:sites opts)))
            (when (:time opts)
              (run-single-timing! opts bin tmp-dir selected))))))
    (finally
      (fs/delete-tree tmp-dir))))
