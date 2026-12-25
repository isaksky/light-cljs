#!/usr/bin/env bb
(require '[babashka.process :as proc]
         '[babashka.fs :as fs]
         '[clojure.string :as str])

(def repo-root (str (fs/absolutize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-bin (str (fs/path repo-root "experiments" "blood-cljs" "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage4b_oracle")))

(defn to-hex [^String s]
  (let [bytes (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bytes)))]
    (dotimes [i (alength bytes)]
      (.append sb (format "%02x" (bit-and (aget bytes i) 0xff))))
    (.toString sb)))

(defn split-sections [text]
  (let [lines (str/split-lines text)]
    (loop [ls lines cur-header nil cur-lines [] acc []]
      (if (empty? ls)
        (if cur-header (conj acc [cur-header cur-lines]) acc)
        (let [line (first ls)]
          (if (or (str/starts-with? line "=== CASE ")
                  (str/starts-with? line "=== FILE "))
            (recur (rest ls) line [] (if cur-header (conj acc [cur-header cur-lines]) acc))
            (recur (rest ls) cur-header (conj cur-lines line) acc)))))))

(defn compare-outputs [label rust-out blood-out]
  (let [rs (split-sections rust-out)
        bs (split-sections blood-out)
        n (max (count rs) (count bs))]
    (loop [i 0 diffs 0]
      (if (>= i n)
        (do
          (if (zero? diffs)
            (println (format "PASS [%s] (%d cases, %d B exact match, 0 diffs)"
                             label (count rs) (count (.getBytes rust-out "UTF-8"))))
            (println (format "FAIL [%s] %d / %d cases differed" label diffs n)))
          diffs)
        (let [[rh rl] (nth rs i ["<missing>" []])
              [bh bl] (nth bs i ["<missing>" []])]
          (if (and (= rh bh) (= rl bl))
            (recur (inc i) diffs)
            (do
              (when (< diffs 5)
                (println (format "  DIFF in %s (rust=%s, blood=%s):" label rh bh))
                (let [m (max (count rl) (count bl))]
                  (loop [j 0 shown 0]
                    (when (and (< j m) (< shown 10))
                      (let [a (nth rl j "<eof>")
                            b (nth bl j "<eof>")]
                        (if (= a b)
                          (recur (inc j) shown)
                          (do
                            (println (format "    line %d:\n      R: %s\n      B: %s" j a b))
                            (recur (inc j) (inc shown)))))))))
              (recur (inc i) (inc diffs)))))))))

(defn run-pair [label rust-args blood-args stdin-str]
  (let [r (proc/process (into [rust-bin] rust-args) {:in stdin-str :out :string :err :string :dir repo-root})
        b (proc/process (into [blood-bin] blood-args) {:in stdin-str :out :string :err :string :dir repo-root})
        rr @r
        br @b]
    (when (not= 0 (:exit rr))
      (println (format "RUST FAILED [%s] exit=%d stderr=%s" label (:exit rr) (:err rr)))
      (System/exit 1))
    (when (not= 0 (:exit br))
      (println (format "BLOOD FAILED [%s] exit=%d stderr=%s" label (:exit br) (:err br)))
      (System/exit 1))
    (compare-outputs label (:out rr) (:out br))))

(def corpus
  [;; CallShapes
   ["cs-single-global" "(defn f [x] (+ x 1)) (f 2)"]
   ["cs-single-escape" "(defn f [x] (+ x 1)) (def g f) (f 2)"]
   ["cs-multi-closed" "(defn f ([x] x) ([x y] (+ x y)) ([x y z] (+ x y z))) [(f 1) (f 2 3)]"]
   ["cs-multi-escape" "(defn f ([x] x) ([x y] (+ x y))) (def g f) (f 1)"]
   ["cs-multi-rerun" "(let* [d (defn f ([x] x) ([x y] (+ x y)))] (def g f) (f 1))"]
   ["cs-variadic" "(defn f [x & xs] [x xs]) [(f 1) (f 1 2 3)]"]
   ["cs-self-named-multi" "(defn f ([n] (f n 1)) ([n a] (if (= n 0) a (f (- n 1) (+ a 1))))) (f 3)"]
   ["cs-self-named-escape" "(defn f ([n] (def leak f) n) ([n a] a)) (f 1)"]
   ["cs-local-hoisted" "(let* [f (fn* ([x] (+ x 1)) ([x y] (+ x y)) ([x y z] z))] [(f 1) (f 2 3)])"]
   ["cs-local-scoped-cap" "(let* [k 10 f (fn* ([x] (+ x k)) ([x y] (+ x y)))] [(f 1) (f 2 3)])"]
   ["cs-local-scoped-trans" "(let* [k 10 f (fn* ([x] (+ x k)) ([x y] (f x)))] (f 1 2))"]
   ["cs-local-scoped-js" "(let* [f (fn* ([x] (js* \"this\")) ([x y] (+ x y)))] [(f 1) (f 2 3)])"]
   ["cs-local-nested-js" "(defn f [x] (fn* [] (js* \"this\"))) (f 1)"]
   ["cs-local-reify-cap" "(defprotocol P (m [this])) (let* [k 1 f (fn* ([x] (reify P (m [this] k))) ([x y] y))] [(f 1) (f 2 3)])"]
   ["cs-local-letfn" "(letfn* [g (fn* ([x] x) ([x y] (+ x y)))] [(g 1) (g 2 3)])"]
   ["cs-inferred-local" "(let* [f (fn* [x] (+ x 1))] (f 2))"]
   ["cs-inferred-literal" "((fn* [x] (+ x 1)) 2)"]
   ["cs-inferred-nil" "(let* [f (if true (fn* [x] x) nil)] (f 1))"]
   ["cs-wrong-arity-global" "(defn f ([x] x) ([x y] y)) (f 1 2 3)"]
   ["cs-defined-once-dyn" "(def ^:dynamic f (fn* [x] x)) (f 1)"]
   ["cs-defined-once-set" "(defn f [x] x) (set! f (fn* [x] (+ x 1))) (f 1)"]
   ["cs-entry-unused-local" "(let* [f (fn* ([x] 1) ([x y] 2) ([x y z] 3))] (f 1))"]
   ["cs-local-escape" "(let* [f (fn* ([x] 1) ([x y] 2))] (def g f) (f 1))"]
   ["cs-receiver-js" "(defn f [x] (js* \"this + ~{}\" x)) (f 1)"]
   ["cs-receiver-pure" "(defn f [x] (+ x 1)) (f 1)"]
   ["cs-receiver-cached" "(let* [f (fn* [x] (js* \"this\"))] [(f 1) (f 2)])"]

   ;; RTA: types, protocols, devirtualization, method dropping
   ["rta-devirt-basic" "(defprotocol P (m [this x])) (deftype T [a] P (m [this x] (+ a x))) (def t (->T 1)) (m t 2)"]
   ["rta-uninst-dropped" "(defprotocol P (m [this])) (deftype Unused [a] P (m [this] a)) 42"]
   ["rta-uninst-instanceof" "(deftype Bare [a]) (defn f [x] (instance? Bare x)) (f 1)"]
   ["rta-map-ctor-dropped" "(defrecord R [a b]) (def r (->R 1 2)) (:a r)"]
   ["rta-map-ctor-kept" "(defrecord R [a b]) (def r (map->R {:a 1 :b 2})) (:a r)"]
   ["rta-method-dropped" "(defprotocol P (used [this]) (unused [this])) (deftype T [] P (used [this] 1) (unused [this] 2)) (used (->T))"]
   ["rta-proto-dropped" "(defprotocol P (unused [this])) 1"]
   ["rta-proto-via-meta" "(defprotocol ^:extend-via-metadata P (m [this])) (deftype T [] P (m [this] 1)) (m (->T))"]
   ["rta-proto-order-reversed" "(declare m) (deftype T [] P (m [this] 1)) (defprotocol P (m [this])) (m (->T))"]
   ["rta-proto-reify" "(defprotocol P (m [this]) (n [this])) (let* [o (reify P (m [this] 1) (n [this] 2))] (m o))"]
   ["rta-proto-named-slot" "(defprotocol P (m [this])) (deftype T [] P (m [this] 1)) (def s \"cljs$user$P$m$arity$1\") (->T)"]
   ["rta-proto-named-marker" "(defprotocol P (m [this])) (deftype T [] P (m [this] 1)) (def s \"cljs$user$P$\") (->T)"]
   ["rta-proto-satisfies" "(defprotocol P (m [this])) (deftype T [] P (m [this] 1)) (satisfies? P (->T))"]
   ["rta-proto-dispatched" "(defprotocol P (m [this])) (deftype T [] P (m [this] 1)) (def f m) (f (->T))"]
   ["rta-proto-variadic" "(defprotocol P (m [this x] [this x & ys])) (deftype T [] P (m [this x] x) (m [this x & ys] ys)) (m (->T) 1)"]

   ;; RTA: quiet extensions & targets
   ["rta-quiet-type" "(defprotocol P (m [this])) (deftype T []) (extend-type T P (m [this] 1)) (->T)"]
   ["rta-quiet-string" "(defprotocol P (m [this])) (extend-type string P (m [this] 1)) 0"]
   ["rta-quiet-builtin-js" "(defprotocol P (m [this])) (extend-type js/Error P (m [this] 1)) 0"]
   ["rta-quiet-builtin-arr" "(defprotocol P (m [this])) (extend-type js/Array P (m [this] 1)) 0"]
   ["rta-nonquiet-custom-js" "(defprotocol P (m [this])) (extend-type js/Custom P (m [this] 1)) 0"]
   ["rta-nonquiet-used-ret" "(defprotocol P (m [this])) (def x (extend-type string P (m [this] 1))) x"]
   ["rta-quiet-core-ctor" "(defprotocol P (m [this])) (extend-type PersistentVector P (m [this] 1)) 0"]
   ["rta-nonquiet-core-rep" "(defprotocol P (m [this])) (set! PersistentVector nil) (extend-type PersistentVector P (m [this] 1)) 0"]

   ;; RTA: post-walk scans (getBasis, EMPTY, members, record methods, decls, loadable, multi, filter/remove)
   ["rta-basis" "(.-getBasis js/Object)"]
   ["rta-empty" "\"EMPTY\""]
   ["rta-member-prop" "(.-tail (js-obj))"]
   ["rta-member-str" "\"HASHMAP_THRESHOLD\""]
   ["rta-member-js-escape" "(js* \"o['\\\\x45MPTY']\")"]
   ["rta-member-js-unicode" "(js* \"o['\\\\u0045MPTY']\")"]
   ["rta-member-js-brace" "(js* \"o['\\\\u{45}MPTY']\")"]
   ["rta-member-js-cont" "(js* \"o.EM\\\\\nPTY\")"]
   ["rta-member-js-crlf" "(js* \"o.EM\\\\\r\nPTY\")"]
   ["rta-record-slot" "(defrecord R [a]) (def r (->R 1)) \"cljs$core$ILookup$_lookup$arity$2\""]
   ["rta-record-slot-3" "(defrecord R [a]) (def r (->R 1)) \"cljs$core$ILookup$_lookup$arity$3\""]
   ["rta-decl-mask" "\"cljs$lang$protocol_mask$partition0$\""]
   ["rta-decl-iseqable" "\"cljs$core$ISeqable$\""]
   ["rta-decl-ichunked" "\"cljs$core$IChunkedSeq$\""]
   ["rta-decl-isequential" "\"cljs$core$ISequential$\""]
   ["rta-loadable-deref" "(def x light.lazy/Loadable) \"cljs$core$IDeref$\""]
   ["rta-loadable-ctor" "(def x light.lazy/Loadable) \"cljs$lang$ctorStr\""]
   ["rta-loadable-mask" "(def x light.lazy/Loadable) \"cljs$lang$protocol_mask$partition0$\""]

   ;; RTA: multimethods
   ["rta-multi-lean" "(defmulti mm identity) (defmethod mm :a [x] 1) (mm :a)"]
   ["rta-multi-name-blocked" "(defmulti mm identity) (defmethod mm :a [x] 1) (name :a)"]
   ["rta-multi-derive" "(defmulti mm identity) (defmethod mm :a [x] 1) (derive :b :a) (mm :b)"]
   ["rta-multi-table-field" "(defmulti mm identity) (.-method_table mm)"]
   ["rta-multi-hash-field" "(defmulti mm identity) (.-_hash mm)"]
   ["rta-multi-many-methods" "(defmulti mm identity) (defmethod mm 1 [x] 1) (defmethod mm 2 [x] 2) (defmethod mm 3 [x] 3) (defmethod mm 4 [x] 4) (defmethod mm 5 [x] 5) (defmethod mm 6 [x] 6) (defmethod mm 7 [x] 7) (defmethod mm 8 [x] 8) (defmethod mm 9 [x] 9) (mm 1)"]
   ["rta-multi-non-top-method" "(defmulti mm identity) (defn reg [] (defmethod mm :a [x] 1)) (reg) (mm :a)"]
   ["rta-multi-proto-ext" "(defmulti mm identity) (extend-type string IEquiv (-equiv [a b] false)) (mm :a)"]
   ["rta-multi-core-op" "(defmulti mm identity) (defmethod mm :a [x] 1) (assoc {} :a 1)"]
   ["rta-multi-def-hash" "(defmulti mm identity) (deftype T [] IHash (-hash [this] 1)) (mm :a)"]

   ;; RTA: filter / remove specialization
   ["rta-filter-direct2" "(filter even? [1 2 3])"]
   ["rta-filter-value" "(def f filter) (f even? [1 2 3])"]
   ["rta-filter-1arity" "(filter even?)"]
   ["rta-filter-flatten" "(flatten [[1 2] [3]])"]
   ["rta-filter-random-sample" "(random-sample 0.5 [1 2])"]
   ["rta-remove-direct2" "(remove even? [1 2 3])"]
   ["rta-remove-1arity" "(remove even?)"]
   ["rta-remove-replaced" "(set! remove filter) (remove even? [1 2])"]

   ;; RTA: candidate def removal & defprotocol/deftype dead code
   ["rta-cand-removed" "(def unused 123) 1"]
   ["rta-cand-chain" "(def a 1) (def b (+ a 1)) 2"]
   ["rta-deftype-reify-drop" "(defprotocol P (a [this]) (b [this])) (def r (reify P (a [this] 1) (b [this] 2))) (a r)"]])

(defn discover-standalone-fixtures []
  (let [root (fs/path repo-root "tests" "fixtures")
        files (->> (fs/glob root "**/*.{cljs,cljc}")
                   (map str)
                   sort)]
    (reduce (fn [acc path]
              (let [src (slurp path)]
                (cond
                  (re-find #"(?m)^\s*\(ns[\s\n]" src) (update acc :excluded-ns inc)
                  (re-find #"\(defmacro\b" src) (update acc :excluded-defmacro inc)
                  :else (update acc :files conj (str (fs/relativize repo-root path))))))
            {:excluded-ns 0 :excluded-defmacro 0 :files []}
            files)))

(defn main []
  (let [r0 (proc/process [rust-bin "dump-multi-table-ops"] {:out :string :err :string :dir repo-root})
        b0 (proc/process [blood-bin "stage4b-dump-multi-table-ops"] {:out :string :err :string :dir repo-root})
        rr0 @r0
        br0 @b0
        d0 (if (= (:out rr0) (:out br0))
             (do (println (format "PASS [multi-table-ops (721 rows)] (%d B exact match, 0 diffs)"
                                  (count (.getBytes (:out rr0) "UTF-8")))) 0)
             (do (println "FAIL [multi-table-ops]\n  R:" (:out rr0) "\n  B:" (:out br0)) 1))
        hex-in (str/join "\n" (map (fn [[lbl src]] (str lbl "\t" (to-hex src))) corpus))
        d1 (run-pair (format "stage4b corpus (%d cases)" (count corpus))
                     ["dump-hex"]
                     ["stage4b-dump-hex"]
                     hex-in)
        disc (discover-standalone-fixtures)
        files (:files disc)
        _ (println (format "Fixture filter: %d total, %d excluded_ns, %d excluded_defmacro, %d included"
                           (+ (:excluded-ns disc) (:excluded-defmacro disc) (count files))
                           (:excluded-ns disc) (:excluded-defmacro disc) (count files)))
        files-in (str/join "\n" files)
        d2 (run-pair (format "standalone fixtures (%d files)" (count files))
                     ["dump-files"]
                     ["stage4b-dump-files"]
                     files-in)
        total-diffs (+ d0 d1 d2)]
    (when (zero? total-diffs)
      (println "\n--- Benchmark (RTA + CallShapes full + CallShapes inlining, 112 analyzable fixtures) ---")
      (let [rb (proc/process [rust-bin "bench-stage4b"] {:in files-in :out :string :err :string :dir repo-root})
            bb (proc/process [blood-bin "stage4b-bench"] {:in files-in :out :string :err :string :dir repo-root})
            rres @rb
            bres @bb]
        (when (not= 0 (:exit rres))
          (println "RUST BENCH FAILED:" (:err rres)) (System/exit 1))
        (when (not= 0 (:exit bres))
          (println "BLOOD BENCH FAILED:" (:err bres)) (System/exit 1))
        (print (:out rres))
        (print (:out bres))
        (let [rc (second (re-find #"checksum=(\d+)" (:out rres)))
              bc (second (re-find #"checksum=(\d+)" (:out bres)))]
          (when (not= rc bc)
            (println (format "CHECKSUM MISMATCH: rust=%s blood=%s" rc bc))
            (System/exit 1)))))
    (if (zero? total-diffs)
      (do (println "\nALL STAGE 4B ORACLE CHECKS PASSED (0 diffs)!") (System/exit 0))
      (do (println (format "\nSTAGE 4B ORACLE FAILED (%d diffs)" total-diffs)) (System/exit 1)))))

(main)
