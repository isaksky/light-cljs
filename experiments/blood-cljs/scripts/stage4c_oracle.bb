#!/usr/bin/env bb
(require '[babashka.process :as proc]
         '[babashka.fs :as fs]
         '[clojure.string :as str])

(def repo-root (str (fs/absolutize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-bin (str (fs/path repo-root "experiments" "blood-cljs" "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage4c_oracle")))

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
  [;; Scalar & arithmetic folding
   ["fold-add-empty" "(+)"]
   ["fold-mul-empty" "(*)"]
   ["fold-add-nums" "(+ 1 2 3 4)"]
   ["fold-add-prefix" "(defn f [x] (+ 1 2 x)) (f 5)"]
   ["fold-sub-unary" "(- 5)"]
   ["fold-sub-chain" "(- 10 3 2)"]
   ["fold-sub-prefix" "(defn f [x] (- 10 3 x)) (f 1)"]
   ["fold-mul-prefix" "(defn f [x] (* 2 3 x)) (f 4)"]
   ["fold-div-unary" "(/ 4)"]
   ["fold-div-chain" "(/ 20 4 2)"]
   ["fold-div-prefix" "(defn f [x] (/ 20 4 x)) (f 2)"]
   ["fold-inc-dec-abs" "[(inc 4) (dec 4) (abs -7) (abs 7)]"]
   ["fold-max-min" "[(max 1 5 2) (min 1 -3 2) (max ##NaN 1) (min 1 ##NaN)]"]
   ["fold-mod-quot-rem" "[(mod -1 5) (quot -7 2) (rem -7 2) (quot 7 2) (rem 7 2)]"]
   ["fold-cmp-chains" "[(< 1 2 3) (< 1 3 2) (<= 1 1 2) (> 5 2 1) (>= 2 2 1) (== 1 1.0 1)]"]
   ["fold-eq-neq" "[(= 1 1 1.0) (= :a :a) (= :n/a :a) (not= 1 2) (not= 1 1)]"]
   ["fold-identical" "[(identical? nil nil) (identical? 1 1) (identical? :a :a) (identical? 'a 'a)]"]
   ["fold-preds" "[(not nil) (not false) (not 0) (boolean \"\") (nil? nil) (some? 1) (true? true) (false? false) (boolean? true) (number? 1) (string? \"a\") (keyword? :a) (symbol? 'a) (zero? 0) (zero? \"\") (pos? 1) (neg? -1)]"]
   ["fold-str-mix" "(str \"a\" nil true false 123 -1.5 0.000001 1e21 1e-7)"]
   ["fold-str-skip-kw" "(str :a \"b\")"]

   ;; Boolean hints & truthiness
   ["fold-if-true" "(if true (+ 1 2) (js/boom))"]
   ["fold-if-false" "(if false (js/boom) (+ 3 4))"]
   ["fold-if-zero-truthy" "(if 0 :yes :no)"]
   ["fold-if-empty-str-truthy" "(if \"\" :yes :no)"]
   ["fold-if-coll-truthy" "(if [1] :yes :no)"]
   ["fold-hint-zero" "(if ^boolean (do 0) :yes :no)"]
   ["fold-hint-true" "(if ^boolean true :yes :no)"]
   ["fold-hint-empty-str" "(if ^boolean (do \"\") :yes :no)"]
   ["fold-hint-nan" "(if ^boolean ##NaN :yes :no)"]
   ["fold-bool-tag-global" "(def ^boolean flag 0) (if flag 1 2)"]
   ["fold-bool-tag-fn" "(defn ^boolean ok? [] true) (if (ok?) 1 2)"]

   ;; Constant globals, aliases, zero-arg return folding, ordering
   ["fold-const-scalar" "(def ^:const X 42) (+ X 1)"]
   ["fold-const-long-str" "(def ^:const S \"abcdefghijklmnopqrstuvwxyz0123456789\") (count S)"]
   ["fold-nonconst-short-str" "(def S \"hello\") (count S)"]
   ["fold-nonconst-long-str" "(def S \"abcdefghijklmnopqrstuvwxyz0123456789\") S"]
   ["fold-const-alias-chain" "(def A 10) (def B A) (+ B 5)"]
   ["fold-zero-arg-return" "(defn k [] 7) (+ (k) 3)"]
   ["fold-zero-arg-before-def" "(declare k) (def a (k)) (defn k [] 7) a"]
   ["fold-assigned-global" "(def X 1) (set! X 2) (+ X 1)"]
   ["fold-redef-global" "(def X 1) (def X 2) (+ X 1)"]
   ["fold-defonce" "(defonce X 1) (+ X 1)"]
   ["fold-const-collection" "(def ^:const M {:a 1 :b [10 20]}) [(get M :a) (:b M) (get-in M [:b 1])]"]
   ["fold-const-coll-nested-alias" "(def ^:const V [1 2 3]) (let* [a V b a] [(first b) (second b) (last b) (peek b) (nth b 2)])"]

   ;; Let substitution, unused drop, sweep, do simplification
   ["fold-let-const-sub" "(let* [a 1 b (+ a 2) unused 99] (+ b 3))"]
   ["fold-let-truthy-local" "(let* [f (fn* [] 1)] (if f 10 20))"]
   ["fold-let-alias-coll" "(let* [m {:a 1 :b 2} a m] (:a a))"]
   ["fold-let-pinned-capture" "(let* [x 10 f (fn* [] x)] [(f) x])"]
   ["fold-let-effectful-unused" "(let* [x (js/sideEffect)] 42)"]
   ["fold-do-drop-pure" "(do 1 \"hi\" (+ 2 3) (js/log 1) 42)"]
   ["fold-do-all-pure-discarded" "(do 1 2 3) 4"]
   ["fold-do-scoped-js" "(let* [x 1] (js* \"this\"))"]
   ["fold-do-scoped-args" "(defn f [] (let* [x 1] (js-arguments))) (f)"]
   ["fold-case-let-sweep" "(case [1] [(let* [unused [42]] 1)] 7 0)"]
   ["fold-var-skipped-let" "(def g 1) (let* [unused [1]] (var g))"]

   ;; Collections, lookups, select, keyed maps, member sets, entry_lookups
   ["fold-coll-count-empty" "[(count nil) (count \"abc\") (count [1 2]) (count {:a 1 :b 2}) (count #{1 2 3}) (empty? nil) (empty? \"\") (empty? [])]"]
   ["fold-coll-contains" "[(contains? [1 2] 0) (contains? [1 2] 1.5) (contains? [1 2] 2) (contains? {:a 1} :a) (contains? {:a 1} :b) (contains? #{:x} :x)]"]
   ["fold-coll-preds" "[(coll? [1]) (list? '(1)) (seq? '(1)) (seqable? [1]) (sequential? [1]) (vector? [1]) (map? {}) (set? #{}) (associative? {}) (counted? [1])]"]
   ["fold-select-list" "[(first '(1 2 3)) (second '(1 2 3)) (last '(1 2 3)) (peek '(1 2 3)) (rest '(1 2 3)) (next '(1 2 3)) (rest '(1)) (next '(1)) (seq '()) (seq '(1)) (not-empty '()) (not-empty '(1))]"]
   ["fold-select-nth" "[(nth [10 20] 0) (nth [10 20] 1.9) (nth [10 20] 5) (nth [10 20] 5 :nf) (nth '(10 20) 1) (nth '(10 20) 1.5 :nf)]"]
   ["fold-select-get-in" "[(get-in {:a {:b 7}} [:a :b]) (get-in {:a 1} [:a :b] :nf) (get-in {:a 1} [])]"]
   ["fold-select-default-effect" "(get {:a 1} :b (js/fallback))"]
   ["fold-select-found-default-effect" "(get {:a 1} :a (js/fallback))"]
   ["fold-invoke-kw-sym-vec" "[(:a {:a 1}) ('a {'a 2}) ([10 20] 1) ([10 20] 1 :ignored) ([10 20] 1 (js/fx)) (#{:x :y} :x) (#{:x :y} :z :nf)]"]
   ["fold-keyed-map-local" "(defn f [x] (let* [m {:a (inc x) :b 2 :c x}] [(:a m) (:b m) (:c m) (:missing m) (:missing m :nf) (count m) (contains? m :a)])) (f 1)"]
   ["fold-keyed-map-literal-drop" "(defn f [x] (:a {:a (inc x) :b 2})) (f 1)"]
   ["fold-keyed-map-literal-fx" "(defn f [x] (:a {:a (inc x) :b (js/fx)})) (f 1)"]
   ["fold-member-set-kw" "(def ^:const S #{:a :b :c}) (defn f [x] (contains? S x)) (f :a)"]
   ["fold-member-set-prim" "(def ^:const S #{1 \"two\"}) (defn f [x] (S x)) (f 1)"]
   ["fold-member-set-large" "(def ^:const S #{:a :b :c :d :e :f :g :h :i}) (defn f [x] (S x)) (f :a)"]
   ["fold-entry-lookups" "(defn f [x] (let* [m {:a (inc x) :b (dec x)} a m] [(:a m) (get a :b) (m :a :nf) (m :a (js/fx))])) (f 1)"]
   ["fold-keep-built" "(defn f [x] (let* [a (+ 1 2) v [a 4] m {:k a :v 5}] [v m])) (f 1)"]
   ["fold-equiv-by-name" "(set! cljs$core$IEquiv$_equiv$arity$2 (fn* [a b] false)) (= :a :a)"]
   ["fold-fenced-map-key" "(let* [k (if true :a :b)] {k 1 :c 2})"]
   ["fold-fenced-set-member" "(let* [k (if true :a :b)] #{k :c})"]

   ;; Inlining: single-use, pure multi-use, growth budget, direct inline, guards
   ["inl-single-use" "(defn big [x] (let* [a (+ x 1) b (+ a 2) c (+ b 3) d (+ c 4)] (* d 2))) (defn run [] (big 5)) (run)"]
   ["inl-multi-pure" "(defn add1 [x] (+ x 1)) (defn twice [y] (+ (add1 y) (add1 y))) (twice 4)"]
   ["inl-escaped-small" "(defn id [x] x) (def e id) [(id 1) (id 2)]"]
   ["inl-escaped-too-big" "(defn big [x] (+ (+ (+ (+ x 1) 2) 3) 4)) (def e big) [(big 1) (big 2)]"]
   ["inl-variadic-unread-rest" "(defn f [x & _] (+ x 1)) (defn run [] (f 10 (js/fx))) (run)"]
   ["inl-variadic-read-rest" "(defn f [x & xs] xs) (defn run [] (f 1 2 3)) (run)"]
   ["inl-async-skip" "(defn ^:async f [x] (+ x 1)) (defn run [] (f 1)) (run)"]
   ["inl-recur-skip" "(defn f [n] (if (= n 0) 0 (recur (- n 1)))) (defn run [] (f 3)) (run)"]
   ["inl-bool-tag-skip" "(defn ^boolean ok? [x] (= x 1)) (defn run [y] (if (ok? y) 1 2)) (run 1)"]
   ["inl-capture-skip" "(let* [k 1] (defn f [x] (+ x k)) (f 2))"]
   ["inl-direct-move-first-read" "(defn inc2 [x] (+ x 2)) (defn run [] (inc2 (js/getVal))) (run)"]
   ["inl-direct-move-blocked-effect" "(defn f [x] (do (js/pre) (+ x 1))) (defn run [] (f (js/getVal))) (run)"]
   ["inl-direct-move-blocked-await" "(defn f [x] (+ x 1)) (defn ^:async g [p] [(f (await p))]) (g 1)"]
   ["inl-value-pos-let-skip" "(defn f [x] (let* [y (+ x 1)] (+ y y))) (defn run [a] [(f a) (f (+ a 1))]) (run 1)"]
   ["inl-value-pos-bound-skip" "(defn f [x] (+ x x)) (defn run [] [(f (js/getVal)) (f 2)]) (run)"]
   ["inl-block-pos-bound-ok" "(defn f [x] (+ x x)) (defn run [] (f (js/getVal))) (run)"]
   ["inl-host-path-callee-skip" "(defn f [g x] (g x)) (defn run [] (f js/Promise.resolve 1)) (run)"]
   ["inl-self-call-no-infinite" "(defn f [n] (if (= n 0) 0 (f (- n 1)))) (f 3)"]
   ["inl-multi-round-fold-inline" "(defn make [x] {:a (+ x 1) :b 2}) (defn getb [x] (:b (make x))) (defn run [] (getb 10)) (run)"]
   ["inl-fact-site-invalidated" "(defn target [o] (.-x o)) (defn run [o] (set! (target o) 1)) (run (js-obj))"]
   ["inl-dropped-unused-pure" "(defn f [x y] x) (defn run [] (f 1 (+ 2 3))) (run)"]
   ["inl-built-arg-not-dup" "(defn f [v] [v v]) (defn run [x] (f [x 1])) (run 2)"]
   ["inl-fenced-map-key" "(defn k [] :a) {(k) 1 :b 2}"]
   ["inl-fenced-set-member" "(defn k [] :a) #{(k) :b}"]
   ["inl-property-impure-single" "(defn getx [o] (.-x o)) (defn run [o] (getx o)) (run (js-obj))"]
   ["inl-property-impure-multi" "(defn getx [o] (.-x o)) (defn run [o] [(getx o) (getx o)]) (run (js-obj))"]
   ["inl-with-meta-and-ctor" "(defn mk [x] (new js/Date x)) (defn run [] (mk 0)) (run)"]
   ["inl-nested-let-alpha" "(defn f [x] (let* [a (+ x 1)] (+ a a))) (defn run [] (let* [a 10] (+ (f a) a))) (run)"]
   ["inl-declare-before-def" "(declare f) (defn a [] (f 1)) (defn f [x] (+ x 1)) (a)"]
   ["inl-reused-fn-version" "(defn leaf [] 7) (defn mid [] [(leaf)]) (defn run [] [(mid) (mid)]) (run)"]])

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
  (let [r0 (proc/process [rust-bin "dump-js-numbers"] {:out :string :err :string :dir repo-root})
        b0 (proc/process [blood-bin "stage4c-dump-js-numbers"] {:out :string :err :string :dir repo-root})
        rr0 @r0
        br0 @b0
        d0 (if (= (:out rr0) (:out br0))
             (do (println (format "PASS [js_number (%d values)] (%d B exact match, 0 diffs)"
                                  (count (str/split-lines (:out rr0)))
                                  (count (.getBytes (:out rr0) "UTF-8")))) 0)
             (do (println "FAIL [js_number]\n  R:\n" (:out rr0) "\n  B:\n" (:out br0)) 1))
        hex-in (str/join "\n" (map (fn [[lbl src]] (str lbl "\t" (to-hex src))) corpus))
        d1 (run-pair (format "stage4c corpus (%d cases)" (count corpus))
                     ["dump-hex"]
                     ["stage4c-dump-hex"]
                     hex-in)
        disc (discover-standalone-fixtures)
        files (:files disc)
        _ (println (format "Fixture filter: %d total, %d excluded_ns, %d excluded_defmacro, %d included"
                           (+ (:excluded-ns disc) (:excluded-defmacro disc) (count files))
                           (:excluded-ns disc) (:excluded-defmacro disc) (count files)))
        files-in (str/join "\n" files)
        d2 (run-pair (format "standalone fixtures (%d files)" (count files))
                     ["dump-files"]
                     ["stage4c-dump-files"]
                     files-in)
        total-diffs (+ d0 d1 d2)]
    (when (zero? total-diffs)
      (println "\n--- Benchmark (built_literals + ProgramFacts + fold + entry_lookups + CallShapes(inl) + inline + keep_built, 112 analyzable fixtures) ---")
      (let [rb (proc/process [rust-bin "bench-stage4c"] {:in files-in :out :string :err :string :dir repo-root})
            bb (proc/process [blood-bin "stage4c-bench"] {:in files-in :out :string :err :string :dir repo-root})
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
      (do (println "\nALL STAGE 4C ORACLE CHECKS PASSED (0 diffs)!") (System/exit 0))
      (do (println (format "\nSTAGE 4C ORACLE FAILED (%d diffs)" total-diffs)) (System/exit 1)))))

(main)
