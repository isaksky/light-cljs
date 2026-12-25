#!/usr/bin/env bb
(require '[babashka.process :as proc]
         '[babashka.fs :as fs]
         '[clojure.string :as str])

(def repo-root (str (fs/absolutize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-bin (str (fs/path repo-root "experiments" "blood-cljs" "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage3b_oracle")))

(defn to-hex [^String s]
  (let [bytes (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bytes)))]
    (dotimes [i (alength bytes)]
      (.append sb (format "%02x" (bit-and (aget bytes i) 0xff))))
    (.toString sb)))

(defn split-sections [text]
  (let [lines (str/split-lines text)]
    (loop [ls lines
           cur-header nil
           cur-lines []
           acc []]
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
                    (when (and (< j m) (< shown 8))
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

;; ---------------------------------------------------------------------------
;; Corpus: [label scope flags source]
;; ---------------------------------------------------------------------------
(def expr-corpus
  [;; Literals & reader forms
   ["lit-nil" 7 "-" "nil"]
   ["lit-bools" 7 "-" "[true false]"]
   ["lit-ints" 7 "-" "[0 -0 1 -1 42 9007199254740993 0x1a 2r1010 36rzz]"]
   ["lit-floats" 7 "-" "[0.0 -0.0 1.5 -3.25 1e20 1e-10 ##Inf ##-Inf ##NaN]"]
   ["lit-big-dec-ratio" 7 "-" "[10N -5N 1.25M 3/2 1/2 4/2]"]
   ["lit-strings" 7 "-" "[\"\" \"hello\" \"line\\n\\t\\\"\\\\\" \"unicode-αβγ-😀\"]"]
   ["lit-chars" 7 "-" "[\\a \\newline \\space \\tab \\u0041]"]
   ["lit-keywords" 7 "-" "[:a :foo/bar :my-app.core/baz ::local]"]
   ["lit-quote-sym" 7 "-" "'foo 'a/b '(1 2 3) '[a b] '{:a 1 :b 2} '#{1 2 3}"]
   ["lit-collections" 7 "-" "[[1 2] {:a 1 :b 2} #{1 2 3} '() {} #{}]"]
   ["lit-map-order" 7 "-" "{:z 1 :a 2 :m 3 :b 4 :c 5 :d 6 :e 7 :f 8 :g 9}"]
   ["lit-map-order-small" 7 "-" "{:z 1 :a 2 :m 3}"]
   ["lit-set-order" 7 "-" "#{:z :a :m :b :c :d :e :f :g}"]
   ["lit-reader-js-arr" 7 "-" "#js [1 2 (+ 3 4)]"]
   ["lit-reader-js-obj" 7 "-" "#js {:a 1 :b-c 2}"]
   ["lit-reader-js-quoted" 7 "-" "'#js [1 2] '#js {:a 1}"]
   ["lit-reader-inst" 7 "-" "#inst \"2025-01-02T03:04:05.000Z\""]
   ["lit-reader-uuid" 7 "-" "#uuid \"550e8400-e29b-41d4-a716-446655440000\""]
   ["lit-reader-queue" 7 "-" "#queue [1 2 3]"]
   ["lit-discard" 7 "-" "#_ (ignored 1 2) 42"]
   ["lit-meta" 7 "-" "^:dynamic ^:private (def a 1)"]
   ["lit-meta-fn" 7 "-" "(def f ^{:doc \"hi\" :tag 'number} (fn* [x] x))"]
   ["lit-meta-coll" 7 "-" "^{:a 1} [1 2 3] ^{:b 2} {:x 10}"]
   ["lit-anon-fn" 7 "-" "(#(+ %1 %2) 3 4)"]
   ["lit-anon-fn-rest" 7 "-" "(#(vector % %&) 1 2 3)"]
   ["lit-syntax-quote" 7 "-" "`(a ~(+ 1 2) ~@[3 4] x#)"]
   ["lit-deref" 7 "-" "(let* [a (atom 1)] @a)"]
   ["lit-var-quote" 7 "-" "(def v 1) #'v"]
   ["lit-var-special" 7 "-" "(def v 1) (var v)"]
   ["lit-var-local" 7 "-" "(let* [x 1] (var x))"]
   ["lit-var-core" 7 "-" "(var +)"]

   ;; Core special forms
   ["sf-if-2" 7 "-" "(if true 1)"]
   ["sf-if-3" 7 "-" "(if (zero? 0) 1 2)"]
   ["sf-do" 7 "-" "(do 1 2 3)"]
   ["sf-do-empty" 7 "-" "(do)"]
   ["sf-let" 7 "-" "(let* [a 1 b (+ a 2)] [a b])"]
   ["sf-let-shadow" 7 "-" "(let* [x 1] (let* [x (+ x 10)] x))"]
   ["sf-letfn" 7 "-" "(letfn* [even? (fn* [n] (if (= n 0) true (odd? (- n 1)))) odd? (fn* [n] (if (= n 0) false (even? (- n 1))))] (even? 4))"]
   ["sf-loop-recur" 7 "-" "(loop* [i 0 acc 0] (if (< i 5) (recur (+ i 1) (+ acc i)) acc))"]
   ["sf-fn-simple" 7 "-" "(fn* [x y] (+ x y))"]
   ["sf-fn-named-recur" 7 "-" "(fn* fact [n acc] (if (= n 0) acc (recur (- n 1) (* acc n))))"]
   ["sf-fn-variadic" 7 "-" "(fn* [a b & more] [a b more])"]
   ["sf-fn-multi" 7 "-" "(fn* ([] 0) ([a] a) ([a b] (+ a b)) ([a b & r] r))"]
   ["sf-fn-async" 7 "-" "(^:async fn* [p] (await p))"]
   ["sf-fn-capture" 7 "-" "(let* [x 10] (fn* [y] (+ x y)))"]
   ["sf-throw" 7 "-" "(throw (ex-info \"boom\" {:k 1}))"]
   ["sf-try-catch" 7 "-" "(try (/ 1 0) (catch :default e e))"]
   ["sf-try-catch-class" 7 "-" "(try 1 (catch js/Error e (.-message e)) (finally 2))"]
   ["sf-try-finally" 7 "-" "(try 1 (finally 2))"]
   ["sf-case-int" 7 "-" "(case* 2 [[1] [2 3]] [\"one\" \"two-three\"] \"other\")"]
   ["sf-case-str" 7 "-" "(case* \"a\" [[\"a\"] [\"b\"]] [1 2] 3)"]
   ["sf-case-kw" 7 "-" "(case* :a [[:a] [:b]] [1 2] 3)"]
   ["sf-case-sym" 7 "-" "(case* 'x [[x] [y]] [1 2] 3)"]
   ["sf-case-nodef" 7 "-" "(case* 1 [[1]] [10])"]
   ["sf-def-basic" 7 "-" "(def a 1) (def b \"doc\" 2) (def c)"]
   ["sf-defonce" 7 "-" "(defonce x 1)"]
   ["sf-defn-multi" 7 "-" "(defn add ([] 0) ([x] x) ([x y] (+ x y)))"]
   ["sf-goog-define" 7 "-" "(goog-define DEBUG false) (goog-define COUNT 42) (goog-define NAME \"app\")"]
   ["sf-declare" 7 "-" "(declare foo bar) (def foo 1)"]
   ["sf-set-global" 7 "-" "(def ^:dynamic *x* 1) (set! *x* 2)"]
   ["sf-set-prop" 7 "-" "(let* [o (js-obj)] (set! (.-a o) 1) (set! o -b 2) o)"]
   ["sf-binding" 7 "-" "(def ^:dynamic *a* 1) (binding [*a* 2] *a*)"]
   ["sf-with-redefs" 7 "-" "(def a 1) (with-redefs [a 2] a)"]
   ["sf-resolve" 7 "-" "(def a 1) [(resolve 'a) (resolve 'missing)]"]
   ["sf-exists" 7 "-" "(def a 1) [(exists? js/Math) (exists? a)]"]
   ["sf-with-out-str" 7 "-" "(with-out-str (println \"hi\"))"]
   ["sf-this-as" 7 "-" "(this-as self (.-x self))"]
   ["sf-js-arguments" 7 "-" "(fn* [] (js-arguments))"]
   ["sf-copy-arguments" 7 "-" "(fn* [a] (copy-arguments a))"]
   ["sf-new" 7 "-" "(new js/Date 2025 0 1)"]
   ["sf-new-sugar" 7 "-" "(js/Date. 2025 0 1)"]
   ["sf-dot-method" 7 "-" "(.toUpperCase \"hi\") (.slice \"abcd\" 1 3)"]
   ["sf-dot-field" 7 "-" "(.-length \"hi\")"]
   ["sf-dot-special" 7 "-" "(. \"hi\" toUpperCase) (. \"hi\" -length) (. \"abcd\" (slice 1 3))"]
   ["sf-js-template" 7 "-" "(js* \"~{} + ~{}\" 1 2)"]
   ["sf-js-template-obj" 7 "-" "(js* \"({a: ~{}, b: ~{}})\" 1 2)"]
   ["sf-js-globals" 7 "-" "[js/Math.PI (js/parseInt \"42\" 10) js/globalThis]"]
   ["sf-js-global-shadow" 7 "warn" "(let* [Math 1] js/Math.PI)"]
   ["sf-js-delete" 7 "-" "(let* [o (js-obj \"a\" 1)] (js-delete o \"a\"))"]
   ["sf-js-index" 7 "-" "(let* [a #js [1 2 3]] (aget a 0))"]
   ["sf-js-index-set" 7 "-" "(let* [a #js [1 2 3]] (aset a 0 9))"]
   ["sf-instanceof" 7 "-" "(instance? js/Array #js [])"]
   ["sf-loadable-type" 7 "-" "(light.lazy/loadable-type)"]

   ;; Protocols, types, records, reify, specify
   ["proto-def" 7 "-" "(defprotocol IFoo (bar [this x]) (baz [this] [this x y]))"]
   ["proto-extend-type" 7 "-" "(defprotocol IFoo (bar [this x])) (extend-type string IFoo (bar [this x] (str this x)))"]
   ["proto-extend-proto" 7 "-" "(defprotocol IFoo (bar [this x])) (extend-protocol IFoo string (bar [this x] x) number (bar [this x] (+ this x)))"]
   ["proto-extend-object" 7 "-" "(defprotocol IFoo (bar [this])) (extend-type object IFoo (bar [this] 1))"]
   ["proto-extend-default" 7 "-" "(defprotocol IFoo (bar [this])) (extend-type default IFoo (bar [this] 0))"]
   ["proto-extend-nil" 7 "-" "(defprotocol IFoo (bar [this])) (extend-type nil IFoo (bar [this] -1))"]
   ["proto-satisfies" 7 "-" "(defprotocol IFoo (bar [this])) (satisfies? IFoo 1)"]
   ["proto-implements" 7 "-" "(defprotocol IFoo (bar [this])) (implements? IFoo \"s\")"]
   ["proto-builtin-seq" 7 "-" "(defprotocol IFoo (bar [this])) (extend-type js/Array ISeq (-first [a] (aget a 0)))"]
   ["proto-deftype" 7 "-" "(deftype Box [a ^:mutable b] IDeref (-deref [this] b)) (let* [x (Box. 1 2)] (set! (.-b x) 3) @x)"]
   ["proto-deftype-raw" 7 "-" "(deftype* Point [x y] nil nil)"]
   ["proto-defrecord" 7 "-" "(defrecord Point [x y]) (->Point 1 2) (map->Point {:x 1 :y 2})"]
   ["proto-defrecord-proto" 7 "-" "(defprotocol P (sum [this])) (defrecord Point [x y] P (sum [this] (+ x y)))"]
   ["proto-reify" 7 "-" "(let* [k 5] (defprotocol P (val [this])) (reify P (val [this] k)))"]
   ["proto-specify" 7 "-" "(defprotocol P (val [this])) (specify! #js {} P (val [this] 42))"]
   ["proto-delay-lazy" 7 "-" "[(delay (+ 1 2)) (lazy-seq (cons 1 nil))]"]

   ;; Native core macros
   ["mac-let" 7 "-" "(let [[a b] [1 2] {:keys [c d]} {:c 3 :d 4}] (+ a b c d))"]
   ["mac-loop" 7 "-" "(loop [[x & xs] [1 2 3] acc 0] (if x (recur xs (+ acc x)) acc))"]
   ["mac-when-cond" 7 "-" "(when true (cond (= 1 2) :a (= 2 2) :b :else :c))"]
   ["mac-and-or" 7 "-" "[(and 1 2 3) (and) (or nil false 4) (or)]"]
   ["mac-thread" 7 "-" "[(-> 1 (+ 2) (* 3)) (->> [1 2 3] (map inc) (reduce +)) (as-> 1 x (+ x 2) (* x x)) (some-> {:a 1} :a inc)]"]
   ["mac-for-doseq" 7 "-" "(for [x [1 2 3] :when (odd? x)] (* x 2)) (doseq [i (range 3)] (prn i)) (dotimes [i 4] i)"]
   ["mac-case" 7 "-" "(case 2 1 :one 2 :two :other)"]
   ["mac-condp" 7 "-" "(condp = 2 1 :one 2 :two :other)"]
   ["mac-assert-on" 7 "-" "(assert (= 1 1) \"ok\")"]
   ["mac-assert-off" 7 "no-assert" "(assert (= 1 2) \"skipped\")"]
   ["mac-doto" 7 "-" "(doto (js-obj) (aset \"a\" 1) (aset \"b\" 2))"]
   ["mac-if-let-when-some" 7 "-" "[(if-let [x 1] x 2) (when-let [y 3] y) (if-some [z false] z :no) (when-some [w 0] w)]"]
   ["mac-fn-destruct" 7 "-" "(defn f [{:keys [a b] :or {b 10}} [c d]] (+ a b c d))"]
   ["mac-def-named" 7 "name=demo.cljs" "(defn greet [x] (str \"hi \" x))"]

   ;; Diagnostics / Warnings
   ["warn-invalid-arith" 7 "warn" "(+ \"hi\" 2) (- 1 true) (* nil 3)"]
   ["warn-fn-arity" 7 "warn" "(defn f [a b] (+ a b)) (f 1) (f 1 2 3)"]
   ["warn-overload-arity" 7 "warn" "(fn* ([a] a) ([a b] b) ([a & r] r))"]
   ["warn-undeclared" 7 "warn" "missing-sym other.ns/var"]
   ["warn-private" 7 "warn" "(def ^:private p 1) p"]
   ["warn-non-dyn-earmuff" 7 "warn" "(def *foo* 1)"]
   ["warn-dyn-earmuff-ok" 7 "warn" "(def ^:dynamic *foo* 1)"]
   ["warn-declared-arglists" 7 "warn" "(defn f {:arglists '([a] [a b])} [a] a)"]
   ["warn-array-access" 7 "ca" "(aget #js [1 2] \"bad\") (aset #js [1 2] 0 5)"]
   ["warn-array-checks-warn" 7 "ca-warn" "(aget #js [1 2] 0)"]
   ["warn-array-checks-err" 7 "ca-err" "(aget #js [1 2] 0)"]
   ["warn-extend-bad-shape" 7 "warn" "(defprotocol IFoo (bar [this x])) (extend-type string IFoo (bar [this] 1))"]
   ["warn-js-shadow" 7 "warn" "(let* [Promise 1] js/Promise)"]
   ["warn-call-nil" 7 "warn" "(nil 1)"]

   ;; Errors
   ["err-unresolved" 7 "-" "does-not-exist"]
   ["err-dup-param" 7 "-" "(fn* [a a] a)"]
   ["err-invalid-binding" 7 "-" "(let* [a.b 1] a.b)"]
   ["err-def-arity" 7 "-" "(def)"]
   ["err-if-arity" 7 "-" "(if true)"]
   ["err-recur-non-tail" 7 "-" "(loop* [i 0] (+ 1 (recur 1)))"]
   ["err-recur-no-target" 7 "-" "(recur 1)"]
   ["err-recur-arity" 7 "-" "(loop* [i 0] (recur 1 2))"]
   ["err-dup-map-key" 7 "-" "{:a 1 :a 2}"]
   ["err-dup-set-key" 7 "-" "#{:a :a}"]
   ["err-quote-arity" 7 "-" "(quote 1 2)"]
   ["err-defmacro-nested" 7 "-" "(let* [x 1] (defmacro m [y] y))"]
   ["err-set-immutable" 7 "-" "(let* [x 1] (set! x 2))"]
   ["err-await-non-async" 7 "-" "(fn* [p] (await p))"]
   ["err-def-nested-ns" 7 "-" "(let* [x 1] (ns foo.bar))"]
   ["err-call-nil" 7 "-" "(nil 1)"]
   ["err-kw-arity" 7 "-" "(:a {})"]
   ["err-kw-arity-3" 7 "-" "(:a {} 1 2)"]
   ["err-let-odd" 7 "-" "(let* [a] a)"]
   ["err-case-arity" 7 "-" "(case* 1)"]
   ["err-var-arity" 7 "-" "(var)"]
   ["err-dot-arity" 7 "-" "(.)"]
   ["err-new-arity" 7 "-" "(new)"]
   ["err-js-tmpl-non-str" 7 "-" "(js* 123)"]
   ["err-js-tmpl-arg" 7 "-" "(js* \"~{} + ~{}\" 1)"]
   ["err-big-ratio" 7 "-" "1/0"]
   ["err-invalid-sym-slash" 7 "-" "a/b/c"]
   ["err-require-non-top" 7 "-" "(let* [x 1] (require 'foo))"]
   ["err-require-macros" 7 "-" "(require-macros '[foo.m :refer [bar]])"]])

(def ns-corpus
  [{:label "ns-basic-require-alias"
    :flags "-"
    :nss [{:name "app.math" :aliases "-" :requires "-" :refers "-" :excludes "-" :js-refers "-" :rc "0"
           :src "(ns app.math) (defn add [a b] (+ a b)) (def pi 3.14)"}
          {:name "app.main" :aliases "m=app.math" :requires "app.math" :refers "-" :excludes "-" :js-refers "-" :rc "0"
           :src "(ns app.main (:require [app.math :as m])) (def r (m/add 1 m/pi))"}]}
   {:label "ns-refer-and-exclude"
    :flags "-"
    :nss [{:name "lib.a" :aliases "-" :requires "-" :refers "-" :excludes "-" :js-refers "-" :rc "0"
           :src "(ns lib.a) (defn helper [x] (* x 2)) (defn inc [x] (+ x 10))"}
          {:name "app.b" :aliases "-" :requires "lib.a" :refers "helper=lib.a/helper" :excludes "inc" :js-refers "-" :rc "0"
           :src "(ns app.b (:refer-clojure :exclude [inc]) (:require [lib.a :refer [helper]])) (defn inc [x] (+ x 100)) (def y (helper (inc 1)))"}]}
   {:label "ns-js-refer"
    :flags "-"
    :nss [{:name "app.js" :aliases "-" :requires "-" :refers "-" :excludes "-"
           :js-refers "PI=G:Math.PI,React=P:react,useState=P:react:useState" :rc "0"
           :src "(ns app.js) [PI React (useState 0)]"}]}
   {:label "ns-cross-arity-warn"
    :flags "warn"
    :nss [{:name "lib.w" :aliases "-" :requires "-" :refers "-" :excludes "-" :js-refers "-" :rc "0"
           :src "(ns lib.w) (defn greet [a b] (str a b))"}
          {:name "app.w" :aliases "w=lib.w" :requires "lib.w" :refers "-" :excludes "-" :js-refers "-" :rc "0"
           :src "(ns app.w (:require [lib.w :as w])) (w/greet \"only-one\")"}]}
   {:label "ns-reader-cond"
    :flags "-"
    :nss [{:name "app.rc" :aliases "-" :requires "-" :refers "-" :excludes "-" :js-refers "-" :rc "1"
           :src "(ns app.rc) (def v #?(:cljs 42 :clj 0))"}]}
   {:label "ns-invalid-refer"
    :flags "-"
    :nss [{:name "lib.x" :aliases "-" :requires "-" :refers "-" :excludes "-" :js-refers "-" :rc "0"
           :src "(ns lib.x) (def ok 1)"}
          {:name "app.x" :aliases "-" :requires "lib.x" :refers "nope=lib.x/nope" :excludes "-" :js-refers "-" :rc "0"
           :src "(ns app.x (:require [lib.x :refer [nope]])) (def z 1)"}]}])

(defn build-expr-stdin []
  (str/join "\n"
            (map (fn [[lbl scope flags src]]
                   (str lbl "\t" scope "\t" flags "\t" (to-hex src)))
                 expr-corpus)))

(defn build-ns-stdin []
  (str/join "\n"
            (mapcat (fn [{:keys [label flags nss]}]
                      (cons (str "NS_CASE\t" label "\t" (count nss) "\t" flags)
                            (map (fn [{:keys [name aliases requires refers excludes js-refers rc src]}]
                                   (str name "\t" aliases "\t" requires "\t" refers "\t" excludes "\t" js-refers "\t" rc "\t" (to-hex src)))
                                 nss)))
                    ns-corpus)))

(defn discover-standalone-fixtures []
  (let [root (fs/path repo-root "tests" "fixtures")
        all (->> (fs/glob root "**/*.{cljs,cljc,lcljs}")
                 (map str)
                 sort)]
    (loop [fs-seq all
           excl-ns 0
           excl-dm 0
           inc-files []]
      (if (empty? fs-seq)
        {:total (count all)
         :excl-ns excl-ns
         :excl-dm excl-dm
         :files inc-files}
        (let [p (first fs-seq)
              txt (slurp p)]
          (cond
            (re-find #"\(\s*ns[\s\r\n]" txt) (recur (rest fs-seq) (inc excl-ns) excl-dm inc-files)
            (re-find #"\(\s*defmacro[\s\r\n]" txt) (recur (rest fs-seq) excl-ns (inc excl-dm) inc-files)
            :else (recur (rest fs-seq) excl-ns excl-dm (conj inc-files p))))))))

(defn -main []
  (println (format "=== Stage 3B Differential Oracle (Analyzer: Blood vs Rust) ==="))
  (let [d1 (run-pair (format "expr corpus (%d cases)" (count expr-corpus))
                     ["dump-analyze-hex"]
                     ["stage3b-dump-analyze-hex"]
                     (build-expr-stdin))
        d2 (run-pair (format "multi-ns corpus (%d cases)" (count ns-corpus))
                     ["dump-analyze-ns-hex"]
                     ["stage3b-dump-analyze-ns-hex"]
                     (build-ns-stdin))
        fx (discover-standalone-fixtures)]
    (println (format "Fixtures under tests/fixtures/**: total=%d excluded_ns=%d excluded_defmacro=%d included=%d"
                     (:total fx) (:excl-ns fx) (:excl-dm fx) (count (:files fx))))
    (let [d3 (run-pair (format "standalone fixtures (%d files)" (count (:files fx)))
                       (into ["dump-analyze-files"] (:files fx))
                       (into ["stage3b-dump-analyze-files"] (:files fx))
                       "")
          total-diffs (+ d1 d2 d3)]
      (println "\n--- Stage 3B Benchmark (parse + analyze, 5 iters after 1 warmup) ---")
      (let [rb @(proc/process (into [rust-bin "bench-stage3b"] (:files fx)) {:out :string :err :string :dir repo-root})
            bb-res @(proc/process (into [blood-bin "stage3b-bench"] (:files fx)) {:out :string :err :string :dir repo-root})]
        (print (:out rb))
        (print (:out bb-res)))
      (when (pos? total-diffs)
        (println (format "FAILED: %d total diffs" total-diffs))
        (System/exit 1))
      (println "ALL STAGE 3B ORACLE CHECKS PASSED WITH 0 DIFFS"))))

(-main)
