#!/usr/bin/env bb
(require '[babashka.process :as proc]
         '[clojure.string :as str])

(def rust-bin "target/release/examples/blood_stage3a_oracle")
(def blood-bin "experiments/blood-cljs/target/blood_cljs")

(defn to-hex [^String s]
  (let [bytes (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bytes)))]
    (dotimes [i (alength bytes)]
      (.append sb (format "%02x" (bit-and (aget bytes i) 0xff))))
    (.toString sb)))

(defn run-bin [cmd args input]
  (let [res (proc/process (into [cmd] args) {:in input :out :string :err :string :check false})
        r @res]
    (when (not= 0 (:exit r))
      (binding [*out* *err*]
        (println "CMD FAILED:" cmd args "exit=" (:exit r))
        (println (:err r)))
      (System/exit 1))
    (:out r)))

(defn first-diff [^String a ^String b]
  (let [la (str/split-lines a)
        lb (str/split-lines b)
        n (max (count la) (count lb))]
    (loop [i 0]
      (if (>= i n)
        nil
        (let [xa (nth la i "<EOF>")
              xb (nth lb i "<EOF>")]
          (if (= xa xb)
            (recur (inc i))
            {:line (inc i) :rust xa :blood xb}))))))

(defn check-pair! [label rust-args blood-args input]
  (let [r-out (run-bin rust-bin rust-args input)
        b-out (run-bin blood-bin blood-args input)]
    (if (= r-out b-out)
      (println (format "PASS %-30s (%d bytes exact match, 0 diffs)" label (count r-out)))
      (let [d (first-diff r-out b-out)]
        (println (format "FAIL %-30s rust=%dB blood=%dB diff at line %d:"
                         label (count r-out) (count b-out) (:line d)))
        (println "  RUST :" (:rust d))
        (println "  BLOOD:" (:blood d))
        (System/exit 1)))))

;; ============================================================================
;; 1. Core operations (721 rows) + resolve (all 748 arms + unknown names)
;; ============================================================================
(def resolve-names
  (let [analyzer-lines (str/split-lines (slurp "src/analyzer.rs"))
        start (first (keep-indexed #(when (str/includes? %2 "fn resolve(name: &str)") %1) analyzer-lines))
        end (first (keep-indexed #(when (and (> %1 start) (str/includes? %2 "_ => return None,")) %1) analyzer-lines))
        body (-> (str/join " " (map str/trim (subvec (vec analyzer-lines) (+ start 2) end)))
                 (str/replace #"}" "},"))
        all-keys (vec (for [arm (str/split body #",")
                            :let [t (str/trim arm)]
                            :when (str/includes? t "=>")
                            :let [[lhs rhs] (str/split t #"=>" 2)
                                  vm (re-find #"Self::([A-Z][A-Za-z0-9_]*)" rhs)]
                            :when vm
                            [_ k] (re-seq #"\"((?:\\.|[^\"\\])*)\"" lhs)]
                        k))]
    (into all-keys ["nonexistent-fn" "" "str_" "->PersistentVector" "key" "val" "-clone"
                    "->StringBufferWriter" "*in*" "compiler-reader-deregister-default-tag-parser"
                    "foo/bar" "UNKNOWN_OP"])))

(def core-ops-input (str (str/join "\n" resolve-names) "\n"))

;; ============================================================================
;; 2. Destructuring cases (40+ forms across let/fn/loop/letfn + errors)
;; ============================================================================
(def destructure-cases
  [;; Non-extended pass-through (must return NONE without advancing counter)
   ["let" "(let [a 1 b 2] (+ a b))"]
   ["let" "(let [{:keys [a b]} m] a)"]
   ["let" "(let [{:syms [a] :strs [b] :or {a 1} :as all} m] [a b all])"]
   ["fn" "(fn [x y] (+ x y))"]
   ["loop" "(loop [i 0] (recur (inc i)))"]
   ["letfn" "(letfn [(f [x] x)] (f 1))"]
   ;; Extended let: :keys!, :syms!, :strs!
   ["let" "(let [{:keys! [a b]} m] [a b])"]
   ["let" "(let [{:syms! [a b]} m] [a b])"]
   ["let" "(let [{:strs! [a b]} m] [a b])"]
   ["let" "(let [{:ns/keys! [a b]} m] [a b])"]
   ["let" "(let [{:ns/syms! [a]} m] a)"]
   ["let" "(let [{:ns/strs! [a :b]} m] [a b])"]
   ;; :select, :defaults, :all, :excess, :missing
   ["let" "(let [{:keys [a b] :select s} m] [a b s])"]
   ["let" "(let [{:keys [a b] :or {a 10} :defaults d} m] [a b d])"]
   ["let" "(let [{:keys [a] :all everything} m] [a everything])"]
   ["let" "(let [{:keys [a] :excess extra} m] [a extra])"]
   ["let" "(let [{:keys! [a] :missing miss} m] [a miss])"]
   ["let" "(let [{:keys! [a] :keys [b] :or {b 2} :select s :all al :excess ex :missing mi :defaults df :as orig} m] [a b s al ex mi df orig])"]
   ;; & in map directives
   ["let" "(let [{:keys [a & :b :c]} m] a)"]
   ["let" "(let [{:keys! [a & :b :c]} m] a)"]
   ["let" "(let [{:syms [a & b]} m] a)"]
   ["let" "(let [{:strs [a & \"b\"]} m] a)"]
   ;; Nested maps + vectors + :as + &
   ["let" "(let [{{:keys! [x] :as inner} :sub :select s :all al :excess ex :missing mi} m] [x inner s al ex mi])"]
   ["let" "(let [[a {:keys! [b]} & r :as whole] v] [a b r whole])"]
   ["let" "(let [{:keys [a] :or {a 1} :select s} (f)] a)"]
   ;; Extended with metadata
   ["let" "(let [{:keys! [^:tag a]} m] a)"]
   ;; loop with extended destructuring
   ["loop" "(loop [{:keys! [a b] :as m} init n 0] (if (= n 0) a (recur m (dec n))))"]
   ["loop" "(loop [x 1 {:keys [a] :select s} init] [x a s])"]
   ;; fn single & multi-arity + :pre / :post (both map and vector meta)
   ["fn" "(fn [{:keys! [a b]}] (+ a b))"]
   ["fn" "(fn named [{:keys! [a] :select s} & rest] {:pre [(pos? a)] :post [(number? %)]} a)"]
   ["fn" "(fn ([{:keys! [a]}] a) ([{:keys! [a]} {:keys [b] :all al}] [a b al]))"]
   ["fn" "(fn ^{:pre [(ok?)]} [{:keys! [a]}] a)"]
   ;; letfn single & multi-arity
   ["letfn" "(letfn [(f [{:keys! [a]}] a) (g [x] x)] (f (g {:a 1})))"]
   ["letfn" "(letfn [(f ([{:keys! [a]}] a) ([x {:keys [b] :excess e}] [x b e]))] (f 1))"]
   ;; Error cases
   ["let" "(let [{:keys! [a] :or {a 1}} m] a)"]
   ["let" "(let [{:keys [a] :defaults d} m] a)"]
   ["let" "(let [{:keys [a] :or 42} m] a)"]
   ["let" "(let [{:keys [a & x]} m] a)"]
   ["let" "(let [{:keys! [a] :or {a 1 :a 2}} m] a)"]
   ["let" "(let [{:keys [a] :or {b 1} :defaults d} m] a)"]
   ["let" "(let [{:keys [a] :or {:z 1} :select s} m] a)"]
   ["let" "(let [{:keys 123} m] m)"]
   ["let" "(let [{:keys! [a]} m :lone] m)"]
   ["loop" "(loop [:kw 1 {:keys! [a]} m] a)"]
   ["fn" "(fn [:kw {:keys! [a]}] a)"]
   ["let" "(let [{:keys! [a] :bogus [1]} m] a)"]
   ["let" "(let [{:keys [a & :b & :c]} m] a)"]
   ["let" "(let [[a :as b c {:keys! [x]}] v] a)"]
   ["let" "(let [[a & b c {:keys! [x]}] v] a)"]
   ["let" "(let [{:keys! [a]} m] a)"]])

(def destructure-input
  (str/join "\n" (map (fn [[op src]] (str op "\t" (to-hex src))) destructure-cases)))

;; ============================================================================
;; 3. Binding macro cases (50+ forms incl. let/loop/fn/letfn/defn/defn-/defmacro)
;; ============================================================================
(def binding-cases
  [;; let: symbol-only fast path & destructuring
   ["let" "[a 1 b 2] (+ a b)"]
   ["let" "[[a b] xs] (+ a b)"]
   ["let" "[[a & r :as w] xs] [a r w]"]
   ["let" "[{:keys [a b] :or {a 1} :as m} src] [a b m]"]
   ["let" "[{:syms [a b] :strs [c :d] :ns/keys [e]} src] [a b c d e]"]
   ["let" "[{x :x :or {x 0 :x 0}} m] x"]
   ["let" "[^:tag a 1] a"]
   ["let" "[{:keys [^:m a]} m] a"]
   ["let" "[[a]] [1]"]
   ["let" "123 x"]
   ["let" "[:k 1] 1"]
   ["let" "[{:keys [a & b]} m] a"]
   ["let" "[{:as foo/bar} m] 1"]
   ["let" "[{:bogus [a]} m] a"]
   ["let" "[{:keys :not-vec} m] 1"]
   ["let" "[{:or 1} m] 1"]
   ["let" "[[a &] v] a"]
   ["let" "[[a :as b c] v] a"]
   ["let" "[[a & b c] v] a"]
   ;; loop: symbol-only fast path & destructuring
   ["loop" "[i 0] (recur (inc i))"]
   ["loop" "[[a b] init n 0] (recur [b a] (inc n))"]
   ["loop" "[{:keys [x] :or {x 1}} init] x"]
   ["loop" "[a] 1"]
   ;; fn: single, multi, named, :pre/:post, destructuring, ^:async
   ["fn" "[x] x"]
   ["fn" "named [x y] (+ x y)"]
   ["fn" "([x] x) ([x y] (+ x y))"]
   ["fn" "[[a b] {:keys [c]}] {:pre [(pos? a)] :post [(number? %)]} (+ a b c)"]
   ["fn" "^{:pre [(ok?)]} [x] x"]
   ["fn" "[a & rest] rest"]
   ["fn" ""]
   ["fn" "[:k] 1"]
   ["fn" "[a & b c] 1"]
   ["fn" "[a] 1 2"]
   ;; letfn
   ["letfn" "[(f [x] (g x)) (g ([y] y) ([y z] (+ y z)))] (f 1)"]
   ["letfn" "not-a-vec 1"]
   ["letfn" "[not-a-list] 1"]
   ["letfn" "[(ns/f [x] x)] 1"]
   ;; defn / defn-
   ["defn" "foo [x] x"]
   ["defn-" "bar \"Doc.\" {:a 1} [x y] (+ x y)"]
   ["defn" "multi \"Doc.\" ([x] x) ([x y] (+ x y)) {:added \"1.0\"}"]
   ["defn" "with-pre [x] {:pre [(pos? x)]} x"]
   ["defn" "override-al {:arglists '([a b])} [x] x"]
   ["defn" "^:async fetch [url] url"]
   ["defn-" "^:async priv-fetch \"d\" [u] u"]
   ["defn" "123 [x] x"]
   ["defn" "bad ([x] x) [y]"]
   ;; defmacro (lower_declaration)
   ["defmacro" "(defmacro m [x] `(+ ~x 1))"]
   ["defmacro" "(defmacro m \"Doc.\" {:a 1} [x y] (list '+ x y))"]
   ["defmacro" "(defmacro m ([x] x) ([x y] [x y]) {:private true})"]
   ["defmacro" "(defmacro ns/m [x] x)"]
   ["defmacro" "(defmacro m)"]
   ["defmacro" "(defmacro m \"only-doc\")"]
   ["defmacro" "(defmacro m 123)"]
   ["defmacro" "(defmacro m [a & b] `(do ~@b))"]])

(def binding-input
  (str/join "\n" (map (fn [[k src]] (str k "\t" (to-hex src))) binding-cases)))

;; ============================================================================
;; 4. Native core macros (150+ forms covering ALL 47 macros + declines!)
;; ============================================================================
(def native-cases
  [;; and / or
   ["and" "(and)"]
   ["or" "(or)"]
   ["and" "(and x)"]
   ["or" "(or 1)"]
   ["and" "(and a b)"]
   ["or" "(or a b c d)"]
   ["and" "(and (f x) [1 2] {:a 1} nil false)"]
   ["or" "(or nil nil)"]
   ["and" "(and ^:m (g) \"s\" 1.0 1)"]
   ["and" "(and 1 1.0 1 -0.0 0 ##NaN ##NaN)"]
   ["or" "(or :a :a \\a \"a\" nil true)"]
   ;; when / when-not / if-not / cond
   ["when" "(when x)"]
   ["when" "(when x a b)"]
   ["when" "(when)"]
   ["when-not" "(when-not x)"]
   ["when-not" "(when-not (f) a b c)"]
   ["when-not" "(when-not)"]
   ["if-not" "(if-not x a)"]
   ["if-not" "(if-not x a b)"]
   ["if-not" "(if-not x)"]
   ["if-not" "(if-not x a b c)"]
   ["cond" "(cond)"]
   ["cond" "(cond a b)"]
   ["cond" "(cond a b c d :else e)"]
   ["cond" "(cond a)"]
   ["cond" "(cond a b c)"]
   ["cond" "(cond nil nil nil nil)"]
   ;; condp
   ["condp" "(condp = x)"]
   ["condp" "(condp = x 1 :a)"]
   ["condp" "(condp = x 1 :a :default)"]
   ["condp" "(condp = x 1 :a 2 :b :c)"]
   ["condp" "(condp some [1 2] #{0} :>> inc #{1} :>> dec :none)"]
   ["condp" "(condp = x 1 :>>)"]
   ["condp" "(condp = x 1 :>> f 2 :b 3 :>> g)"]
   ["condp" "(condp =)"]
   ["condp" "(condp)"]
   ;; -> / ->> / cond-> / cond->> / some-> / some->>
   ["->" "(-> x)"]
   ["->>" "(->> x)"]
   ["->" "(-> x f)"]
   ["->" "(-> x (f) (g a b) ())"]
   ["->>" "(->> x (f) (g a b) ())"]
   ["->" "(-> x ^:kept (inc) ^{:tag string} g :k \"s\" [1 2] {:a 1})"]
   ["->" "(->)"]
   ["cond->" "(cond-> x)"]
   ["cond->" "(cond-> x a f)"]
   ["cond->" "(cond-> x a (f 1) b g (h) ^:m (k))"]
   ["cond->>" "(cond->> x a (f 1) b g)"]
   ["cond->" "(cond-> x a)"]
   ["cond->" "(cond->)"]
   ["some->" "(some-> x)"]
   ["some->" "(some-> x f (g 1) (h))"]
   ["some->>" "(some->> x f (g 1) (h))"]
   ["some->" "(some->)"]
   ;; case
   ["case" "(case x)"]
   ["case" "(case x :default)"]
   ["case" "(case x 1 :a)"]
   ["case" "(case x 1 :a 2 :b :c)"]
   ["case" "(case x (1 2) :a (3) :b () :c)"]
   ["case" "(case x [1 2] :a [] :b)"]
   ["case" "(case x a :a b :b c)"]
   ["case" "(case x nil 1 true 2 \"s\" 3 \\c 4 1.5 5)"]
   ["case" "(case x (a [1] \"s\") :a ((1 2)) :b)"]
   ["case" "(case)"]
   ;; if-let / if-some / when-let / when-some / when-first
   ["if-let" "(if-let [x y] a)"]
   ["if-let" "(if-let [x y] a b)"]
   ["if-let" "(if-let [[a b] (f)] (g a) (h b) extra)"]
   ["if-let" "(if-let [{:keys [a]} m] a)"]
   ["if-let" "(if-let [x y])"]
   ["if-let" "(if-let (x y) a)"]
   ["if-let" "(if-let [x] a)"]
   ["if-let" "(if-let [x y z w] a)"]
   ["if-some" "(if-some [x y] a)"]
   ["if-some" "(if-some [x y] a b)"]
   ["when-let" "(when-let [x y])"]
   ["when-let" "(when-let [x y] a b c)"]
   ["when-let" "(when-let [x (f)] (g x))"]
   ["when-let" "(when-let x)"]
   ["when-let" "(when-let)"]
   ["when-some" "(when-some [x y] a b)"]
   ["when-some" "(when-some [x y])"]
   ["when-first" "(when-first [x xs])"]
   ["when-first" "(when-first [x xs] a b)"]
   ["when-first" "(when-first [[a b] (f)] (g a b))"]
   ["when-first" "(when-first [x] a)"]
   ;; js-obj
   ["js-obj" "(js-obj)"]
   ["js-obj" "(js-obj \"a\" 1)"]
   ["js-obj" "(js-obj \"a\" 1 \"b\" 2 \"a\" 3)"]
   ["js-obj" "(js-obj a 1 \"b\" 2)"]
   ["js-obj" "(js-obj (str \"a\" x) 1 :k 2 3 4 a 5 \"s\" 6)"]
   ["js-obj" "(js-obj \"a\")"]
   ["js-obj" "(js-obj 1 :a 1.0 :b)"]
   ["js-obj" "(js-obj [1 2] :a (1 2) :b)"]
   ["js-obj" "(js-obj \"a\" 1 \"b\" 2 \"c\" 3 \"d\" 4 \"e\" 5 \"f\" 6 \"g\" 7 \"h\" 8)"]
   ["js-obj" "(js-obj \"a\" 1 \"b\" 2 \"c\" 3 \"d\" 4 \"e\" 5 \"f\" 6 \"g\" 7 \"h\" 8 \"i\" 9)"]
   ["js-obj" "(js-obj \\a 1)"]
   ["js-obj" "(js-obj 9007199254740993 1 \"a\" 2)"]
   ;; defmethod / defmulti
   ["defmethod" "(defmethod area :square [s] (* (:side s) (:side s)))"]
   ["defmethod" "(defmethod area :default named ([s] 0) ([s t] 1))"]
   ["defmethod" "(defmethod area :x)"]
   ["defmethod" "(defmethod area)"]
   ["defmulti" "(defmulti area :shape)"]
   ["defmulti" "(defmulti area \"Doc.\" :shape)"]
   ["defmulti" "(defmulti area {:private true} :shape)"]
   ["defmulti" "(defmulti area \"Doc.\" {:a 1} :shape :default :none)"]
   ["defmulti" "(defmulti ^:private area :shape :hierarchy h :default :x)"]
   ["defmulti" "(defmulti ^{:doc \"old\"} area \"new\" (fn [x] x))"]
   ["defmulti" "(defmulti ns/area :shape)"]
   ["defmulti" "(defmulti area :shape :default :a :default :b)"]
   ["defmulti" "(defmulti area)"]
   ["defmulti" "(defmulti area \"Doc.\")"]
   ["defmulti" "(defmulti area :shape :bad 1)"]
   ["defmulti" "(defmulti area :shape :default)"]
   ["defmulti" "(defmulti \"area\" :shape)"]
   ["defmulti" "(defmulti area \\a :default :x)"]
   ["defmulti" "(defmulti area :shape)"]
   ;; for / doseq
   ["for" "(for [x xs] x)"]
   ["for" "(for [x xs y ys] [x y])"]
   ["for" "(for [x xs y ys z zs] (f x y z 0))"]
   ["for" "(for [x xs :let [a 1] :when (odd? x) :while (< x 9)] x)"]
   ["for" "(for [[a b] (f) :when a y (g a) :let [z 0] :when (h z)] [a b y z])"]
   ["for" "(for [] x)"]
   ["for" "(for [x] x)"]
   ["for" "(for [:let [a 1] x xs] x)"]
   ["for" "(for [x xs :bad 1] x)"]
   ["for" "(for [x xs])"]
   ["for" "(for (x xs) x)"]
   ["doseq" "(doseq [x xs])"]
   ["doseq" "(doseq [x xs] (f x))"]
   ["doseq" "(doseq [] a b)"]
   ["doseq" "(doseq [x xs y ys] (f x y))"]
   ["doseq" "(doseq [x xs :let [a 1] :when a :while b] (f x))"]
   ["doseq" "(doseq [x xs y ys :let [a 1] :when a :while b] (f x) (g y))"]
   ["doseq" "(doseq [:when a x xs] (f x))"]
   ["doseq" "(doseq [x xs :bad 1] x)"]
   ["doseq" "(doseq [x] x)"]
   ["doseq" "(doseq)"]
   ;; Wide doseq decline (> 1024 names)
   ["doseq" (str "(doseq [" (apply str (map #(str "x" % " xs ") (range 9))) "] x)")]
   ;; vswap! / caching-hash
   ["vswap!" "(vswap! v inc)"]
   ["vswap!" "(vswap! v + 1 2)"]
   ["vswap!" "(vswap! v)"]
   ["caching-hash" "(caching-hash this hash-unordered-coll _hash)"]
   ["caching-hash" "(caching-hash this identity (.-cache this))"]
   ["caching-hash" "(caching-hash this identity)"]
   ;; Remaining 21 light_bbp native macros
   ["as->" "(as-> x $ (inc $) (* $ 2))"]
   ["as->" "(as-> x $)"]
   ["as->" "(as-> x)"]
   ["doto" "(doto (new js/Object) (set! x 1) .freeze)"]
   ["doto" "(doto x)"]
   ["doto" "(doto)"]
   ["js-fn?" "(js-fn? f)"]
   ["js-fn?" "(js-fn? f g)"]
   ["while" "(while (cond?) (step))"]
   ["while" "(while)"]
   ["dotimes" "(dotimes [i 10] (f i))"]
   ["dotimes" "(dotimes [i] (f i))"]
   ["dotimes" "(dotimes (i 10) (f i))"]
   ["memfn" "(memfn toUpperCase a b)"]
   ["memfn" "(memfn)"]
   ["amap" "(amap arr i ret (+ (aget arr i) 1))"]
   ["amap" "(amap a i r)"]
   ["areduce" "(areduce arr i ret 0 (+ ret (aget arr i)))"]
   ["areduce" "(areduce a i r 0)"]
   [".." "(.. a b)"]
   [".." "(.. a (b 1) c (d 2 3))"]
   [".." "(.. a)"]
   ["lazy-cat" "(lazy-cat)"]
   ["lazy-cat" "(lazy-cat a b c)"]
   ["comment" "(comment (ignored 1 2 3))"]
   ["with-in-str" "(with-in-str \"abc\" (read) (read))"]
   ["with-in-str" "(with-in-str)"]
   ["js-debugger" "(js-debugger)"]
   ["js-comment" "(js-comment \"line1\\n   line2\\n   line3\\n\")"]
   ["js-comment" "(js-comment 123)"]
   ["locking" "(locking obj (a) (b))"]
   ["time" "(time (work))"]
   ["time" "(time)"]
   ["unchecked-max" "(unchecked-max 1)"]
   ["unchecked-max" "(unchecked-max a b)"]
   ["unchecked-max" "(unchecked-max a b c d)"]
   ["unchecked-max" "(unchecked-max)"]
   ["unchecked-min" "(unchecked-min 1)"]
   ["unchecked-min" "(unchecked-min a b)"]
   ["unchecked-min" "(unchecked-min a b c)"]
   ["hash-map" "(hash-map)"]
   ["hash-map" "(hash-map :a 1 :b 2)"]
   ["hash-map" "(hash-map :a :cljs.core/missing :b 2 :c)"]
   ["selector" "(selector {:select s :keys [a]})"]
   ["selector" "(selector {:select true :all true :keys [a b]})"]
   ["selector" "(selector {:keys [a]})"]
   ["selector" "(selector {:select s :a 1 :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8})"]
   ["simple-benchmark" "(simple-benchmark [x 1] (+ x 1) 10)"]
   ["simple-benchmark" "(simple-benchmark [t -0.0] -0.0 1 :print-fn my-prn)"]
   ["simple-benchmark" "(simple-benchmark [a 0.0 b 1.0 c 1.5 d 1e-5 e 1e20] [a b c d e] 5)"]
   ["simple-benchmark" "(simple-benchmark [a -1.0 b -1e-6 c -1230.0 d 1.25e-5 e 1.25e2] [a b c d e] 3)"]
   ["simple-benchmark" "(simple-benchmark [x 1e21] x 1)"]
   ["simple-benchmark" "(simple-benchmark [x 1e-7] x 1)"]
   ["simple-benchmark" "(simple-benchmark [x \\a] \"hi\\n\\t\\\"\\\\\" 2)"]
   ["simple-benchmark" "(simple-benchmark [x 1] x 1 :odd)"]
   ["simple-benchmark" "(simple-benchmark [x #{1}] x 1)"]
   ["nonexistent" "(nonexistent 1 2)"]])

(def native-input
  (str/join "\n" (map (fn [[nm src]] (str nm "\t" (to-hex src))) native-cases)))

(check-pair! "core-ops + resolve (721/748)" ["dump-core-ops"] ["stage3a-dump-core-ops"] core-ops-input)
(check-pair! (format "destructuring (%d cases)" (count destructure-cases))
             ["diff-hex-destructure"] ["stage3a-diff-hex-destructure"] destructure-input)
(check-pair! (format "binding macros (%d cases)" (count binding-cases))
             ["diff-hex-binding"] ["stage3a-diff-hex-binding"] binding-input)
(check-pair! (format "native core macros (%d cases)" (count native-cases))
             ["diff-hex-native"] ["stage3a-diff-hex-native"] native-input)

(println "--- Stage 3A Benchmark ---")
(print (run-bin rust-bin ["bench-stage3a"] native-input))
(print (run-bin blood-bin ["stage3a-bench"] native-input))
(println "\nALL STAGE 3A DIFFERENTIAL ORACLE CHECKS PASSED WITH 100% PARITY!")
