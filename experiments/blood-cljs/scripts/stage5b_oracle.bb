#!/usr/bin/env bb
;; Stage 5B Rust-vs-Blood differential oracle & full-pipeline benchmark runner.
;; Usage: bb experiments/blood-cljs/scripts/stage5b_oracle.bb

(require '[babashka.process :as p]
         '[babashka.fs :as fs]
         '[clojure.string :as str])

(def rust-bin "./target/release/examples/blood_stage5b_oracle")
(def blood-bin "./experiments/blood-cljs/target/blood_cljs")

(defn to-hex [s]
  (let [bs (.getBytes ^String s "UTF-8")
        sb (StringBuilder. (* 2 (alength bs)))]
    (doseq [b bs]
      (.append sb (format "%02x" (bit-and b 0xff))))
    (.toString sb)))

(def corpus
  [;; literals & scalars
   ["nil" "nil"]
   ["bools" "[true false]"]
   ["numbers" "[0 -0 1 -42 3.14 1e20 1e-7 1e25 9007199254740992 1.5e-20 ##Inf ##-Inf ##NaN]"]
   ["strings" "[\"\" \"abc\" \"a\\\"b\\\\\\n\\r\\t\\u0000\\u001f\\u2028\\u2029\" \"emoji 😀 🚀\" \"\\uD83D\"]"]
   ["keywords" "[:a :foo/bar :a-b? :class :default]"]
   ["symbols" "['a 'foo/bar 'a-b? 'class]"]
   ["reader_lits" "[#uuid \"550e8400-e29b-41d4-a716-446655440000\" #js [1 2 3] #js {:a 1 :b \"x\" \"__proto__\" 2 \"0\" 3 \"10\" 4} #\"foo[a-z]+/bar\" #inst \"2025-01-01T00:00:00Z\"]"]
   ;; collections & shapes
   ["empty_colls" "[() [] {} #{}]"]
   ["small_colls" "[[1 2 3] '(1 2 3) {:a 1 :b 2} #{1 2 3}]"]
   ["big_map_const" (str "{" (str/join " " (map #(str ":k" % " " %) (range 20))) "}")]
   ["shaped_map" "(defn f [x y] {:a x :b y :c (+ x y) :d \"hi\"}) (f 1 2)"]
   ["shaped_set" "(defn f [x y] #{1 2 3 x y}) (f 4 5)"]
   ["dyn_map" "(defn f [k1 v1 k2 v2] {k1 v1 k2 v2}) (f :a 1 :b 2)"]
   ["with_meta_coll" "^{:doc \"hi\"} [1 2 3]"]
   ["with_meta_sym" "^{:tag 'Number} 'foo"]
   ["with_meta_fn" "(defn f [x] (with-meta (fn [y] (+ x y)) {:a 1})) (f 2)"]
   ;; defs, vars, namespace
   ["ns_defs" "(ns my.app.core) (def a 1) (def ^:dynamic *b* 2) (defonce c (+ a *b*)) (defn add [x y] (+ x y)) (add a c)"]
   ["var_expr" "(ns my.vars) (def x 10) (defn f [] [#'x (meta #'x)]) (f)"]
   ["const_var_like" "(ns my.cv) (def ^:const y 42) (def x 1) [x y #'x]"]
   ["set_bang" "(ns my.mut) (def a 1) (set! a 2) a"]
   ;; let, letfn, do, loops
   ["let_shadow" "(let [x 1 x (+ x 2) y (* x 3)] y)"]
   ["let_stmt_val" "(let [x (try 1 (catch :default e 2)) y (if true 3 4)] (+ x y))"]
   ["letfn_rec" "(letfn [(even? [n] (if (= n 0) true (odd? (- n 1)))) (odd? [n] (if (= n 0) false (even? (- n 1))))] [(even? 4) (odd? 3)])"]
   ["loop_val" "(loop [i 0 acc 0] (if (< i 10) (recur (+ i 1) (+ acc i)) acc))"]
   ["loop_stmt" "(defn f [n] (loop [i 0 s 0] (if (< i n) (recur (inc i) (+ s i)) s))) (f 5)"]
   ["loop_nested" "(loop [i 0 a 0] (if (< i 3) (recur (inc i) (+ a (loop [j 0 b 0] (if (< j 3) (recur (inc j) (+ b j)) b)))) a))"]
   ["fn_recur" "(defn f ([n] (f n 0)) ([n acc] (if (= n 0) acc (recur (dec n) (+ acc n))))) (f 10)"]
   ["fn_variadic" "(defn f [a b & more] [a b more]) (f 1 2 3 4 5)"]
   ["fn_named_rec" "(let [f (fn go [n] (if (<= n 1) 1 (* n (go (dec n)))))] (f 5))"]
   ;; control flow & short-circuit
   ["if_expr" "(defn f [x] [(if x 1 2) (if (not x) 3 4) (if (nil? x) 5 6) (if (some? x) 7 8) (if (true? x) 9 10) (if (false? x) 11 12)]) (f true)"]
   ["and_or" "(defn f [a b c] [(and a b) (and a b c) (or a b) (or a b c)]) (f true false 3)"]
   ["case_nums" "(defn f [x] (case x 1 :one (2 3) :few \"four\" :four nil :nil :other)) [(f 1) (f 2) (f 4) (f nil) (f 9)]"]
   ["case_kws" "(defn f [k] (case k :a 1 (:b :c) 2 :d)) [(f :a) (f :c) (f :z)]"]
   ["case_syms" "(defn f [s] (case s a 1 (b c) 2 3)) [(f 'a) (f 'b) (f 'z)]"]
   ["try_catch_finally" "(defn f [x] (try (if x (throw (ex-info \"boom\" {:x x})) 42) (catch :default e (ex-message e)) (finally 99))) [(f false) (f true)]"]
   ["try_nested" "(try (try (throw (js/Error. \"inner\")) (catch :default e (throw e))) (catch :default e2 7))"]
   ["assert_msg" "(defn f [x] (assert x \"must be truthy\") x) (f 1)"]
   ["assert_plain" "(defn f [x] (assert (> x 0)) x) (f 2)"]
   ;; binding & with-out-str
   ["binding_expr" "(ns my.bind) (def ^:dynamic *x* 1) (defn read-x [] *x*) (binding [*x* 2] (read-x))"]
   ["with_out_str" "(with-out-str (print \"hi\") (println \"!\"))"]
   ;; protocols, types, records, reify
   ["defrecord_full" "(ns my.rec) (defrecord Point [x y]) (def p (->Point 3 4)) (def p2 (map->Point {:x 5 :y 6})) [(:x p) (:y p) (.-x p) (assoc p :x 9) (hash p) (= p p2)]"]
   ["deftype_proto" "(ns my.dt) (defprotocol P (m [this a]) (m2 [this a b])) (deftype Box [v] P (m [this a] (+ v a)) (m2 [this a b] (+ v a b))) (let [b (->Box 10)] [(satisfies? P b) (m b 5) (m2 b 1 2)])"]
   ["reify_proto" "(ns my.rf) (defprotocol G (g [this x])) (defn make [k] (reify G (g [this x] (+ k x)))) [(g (make 3) 4) (satisfies? G (make 1))]"]
   ["extend_type" "(ns my.ext) (defprotocol S (s [this])) (extend-type string S (s [this] (str \"s:\" this))) (extend-type number S (s [this] (str \"n:\" this))) (extend-type nil S (s [this] \"nil\")) [(s \"a\") (s 1) (s nil)]"]
   ["proto_meta" "(ns my.pm) (defprotocol M :extend-via-metadata true (pm [this x])) (let [o (with-meta {} {`pm (fn [this x] (+ 1 x))})] [(satisfies? M o) (pm o 2)])"]
   ["reify_object" "(reify Object (toString [this] \"custom\"))"]
   ["deftype_mut" "(deftype Counter [^:mutable n] Object (toString [this] (set! n (inc n)) (str n))) (.toString (->Counter 0))"]
   ;; multimethods
   ["defmulti_basic" "(ns my.mm) (defmulti area :shape) (defmethod area :circle [x] (* 3 (:r x) (:r x))) (defmethod area :rect [x] (* (:w x) (:h x))) (defmethod area :default [_] 0) [(area {:shape :circle :r 2}) (area {:shape :rect :w 3 :h 4}) (area {:shape :tri})]"]
   ;; interop & js*
   ["interop_ops" "(defn f [o a b] [(.-foo o) (aget o 0) (aget o a b) (aset o \"k\" v) (set! (.-foo o) a) (.bar o a b) (js/Math.max a b) (instance? js/Array o) (exists? js/console)])"]
   ["js_star" "(defn f [x y] [(js* \"(~{} + ~{})\" x y) (js* \"globalThis.foo\") (js* \"(function(a){return a + ~{};})(1)\" x)]) (f 2 3)"]
   ["js_hygiene" "(defn f [g0 l0] (js* \"(typeof g0 + typeof l0 + ~{})\" (+ g0 l0))) (f 1 2)"]
   ["js_delete" "(defn f [o k] [(js-delete o k) (js-delete o \"cljs$$core$$foo$$arity$$1\")])"]
   ["js_global_call" "(defn f [x] [(js/parseInt x 10) (js/Array. 1 2 3) (new js/Date 0)]) (f \"42\")"]
   ;; async/await
   ["async_fn" "(defn f ^:async [p] (let [v (js-await p)] (+ v 1)))"]
   ["async_iife" "(defn f ^:async [p x] (if x (try (js-await p) (catch :default e 0)) 1))"]
   ;; core call lowerings
   ["arith_ops" "(defn f [a b c] [(+ a b) (+ a b c) (+ a) (+) (- a b) (- a) (* a b) (* a b c) (* a) (*) (/ a b) (/ a) (mod a b) (quot a b) (rem a b) (inc a) (dec a)]) (f 10 3 2)"]
   ["cmp_ops" "(defn f [a b] [(= a b) (not= a b) (< a b) (<= a b) (> a b) (>= a b) (identical? a b) (compare a b)]) (f 1 2)"]
   ["bit_ops" "(defn f [a b] [(bit-and a b) (bit-or a b) (bit-xor a b) (bit-not a) (bit-shift-left a b) (bit-shift-right a b) (unsigned-bit-shift-right a b)]) (f 13 5)"]
   ["str_call" "(defn f [a b c] [(str) (str a) (str a b) (str a \"-\" b \"-\" c) (str \"x\" 1 true nil)]) (f :a 2 3)"]
   ["count_ops" "(defn f [a] [(count \"abc\") (count [1 2 3]) (count a)]) (f {:x 1})"]
   ["nth_get" "(defn f [v m k] [(nth v 0) (nth v 1 :nf) (get m :a) (get m :b :nf) (get m k) (:a m) (:a m :nf) (m :a) (m k :nf)]) (f [10 20] {:a 1} :b)"]
   ["membership" "(defn f [x] [(contains? #{:a :b :c} x) (if (#{:a :b} x) 1 2) (#{1 2 3} x) (case x (:x :y) 1 2)]) (f :a)"]
   ["pred_calls" "(defn f [x] [(nil? x) (some? x) (boolean x) (not x) (number? x) (string? x) (keyword? x) (symbol? x) (boolean? x) (fn? x) (vector? x) (map? x) (set? x) (seq? x) (array? x) (int? x) (zero? x) (pos? x) (neg? x) (even? x) (odd? x)]) (f 2)"]
   ["seq_ops" "(defn f [v] [(first v) (second v) (rest v) (next v) (last v) (conj v 4) (pop v) (peek v) (assoc v 0 9) (empty? v) (seq v)]) (f [1 2 3])"]
   ["map_edits" "(defn f [a b] (-> {} (assoc :a a) (assoc :b b) (assoc :c 3) (dissoc :b))) (f 1 2)"]
   ["assoc_in_share" "(defn f [m v] [(assoc-in m [:a :b] v) (assoc-in m [:a :c] 2)]) (f {:a {:b 1 :c 0}} 9)"]
   ["cond_edit" "(defn f [c x] (let [m {:a 1}] (let [m (if c (assoc m :b x) m)] (assoc m :c 3)))) (f true 2)"]
   ["repeat_update" "(defn f [x] (assoc {:a 1 :b 2} :a x :c 3)) (f 9)"]
   ;; compiler_collections
   ["comp_fold" "(reduce + 0 (map inc (filter even? (range 10))))"]
   ["comp_zipmap" "(zipmap (range 5) (range 10 15))"]
   ["comp_map_edit" "(loop [i 0 m {}] (if (< i 5) (recur (inc i) (assoc m i (* i 2))) m))"]
   ;; large constant pool (> LAZY_CONSTANT_NODES)
   ["lazy_const" (let [inner (str "[" (str/join " " (repeat 16 "1")) "]")
                       mid (str "[" (str/join " " (repeat 16 inner)) "]")]
                   (str "(def big [" (str/join " " (repeat 5 mid)) "]) big"))]
   ;; hoisted methods & call shapes
   ["hoisted_closures" "(defn mk [a] (let [g (fn [x] (+ x 1)) h (fn [x] (+ x a))] [(g 1) (g 2) (h 3) (h 4)])) (mk 5)"]
   ["multi_slice_big" (str "(ns my.big)\n"
                           (str/join "\n" (map #(str "(defn f" % " [x] (+ x " % " (count [1 2 " % "])))") (range 25)))
                           "\n[" (str/join " " (map #(str "(f" % " " % ")") (range 25))) "]")]
   ["multi_slice_rec" (str "(ns my.bigrec)\n"
                           "(defrecord R [a b])\n"
                           (str/join "\n" (map #(str "(defn r" % " [x] (assoc (->R x " % ") :a (+ x 1)))") (range 20)))
                           "\n[(r0 1) (r19 2)]")]
   ["multi_slice_raw" (str "(ns my.bigraw)\n"
                           (str/join "\n" (map #(str "(defn j" % " [x] (js* \"(~{} + g0 + " % ")\" x))") (range 20)))
                           "\n(j0 1)")]
   ["multi_slice_const" (str "(ns my.bigk)\n"
                             (str/join "\n" (map #(str "(defn k" % " [] {:a " % " :b [" % " " (inc %) "] :c :kw" % "})") (range 20)))
                             "\n[(k0) (k19)]")]
   ["apply_spread" "(defn f [a & xs] (apply + a xs)) (f 1 2 3 4)"]
   ["destructure" "(defn f [{:keys [a b] :or {b 10} :as m} [x y & z]] [a b m x y z]) (f {:a 1} [2 3 4 5])"]
   ["ns_require_alias" "(ns my.demo (:refer-clojure :exclude [get])) (defn get [m k] (clojure.core/get m k :fallback)) (get {:a 1} :b)"]
   ["let_non_fn_wm" "(let [v [1 2 3] m (with-meta v {:x 1})] [(meta m) (vary-meta v assoc :y 2)])"]
   ["obj_ctor_static" "(deftype Pair [a b] IEquiv (-equiv [o other] (and (instance? Pair other) (= a (.-a other)) (= b (.-b other))))) (= (->Pair 1 2) (->Pair 1 2))"]
   ["type_basis" "(defrecord Rec [x y]) (Rec.getBasis)"]
   ["inline_arith_neg" "(defn f [x] (- 0 x)) (f -0)"]
   ["throw_in_expr" "(defn f [x] (+ 1 (if x (throw (js/Error. \"bad\")) 2))) (f false)"]
   ["return_loop_in_try" "(defn f [n] (try (loop [i 0] (if (< i n) (recur (inc i)) i)) (catch :default e -1))) (f 4)"]
   ["def_init_fn_rec" "(def f (fn self [n] (if (= n 0) 0 (+ n (self (dec n)))))) (f 5)"]
   ["keyword_invoke_def" "(defn f [m] [(:a m) (:a m :x) ('b m) ('b m :y)]) (f {:a 1 'b 2})"]
   ["ifn_capture" "(defn make [a] (fn [b] (fn [c] (+ a b c)))) (((make 1) 2) 3)"]
   ["self_alias_method" "(defprotocol SelfP (sp [this])) (deftype SelfT [v] SelfP (sp [this] (fn [] (+ v (if (= this nil) 0 1))))) (((sp (->SelfT 5))))"]
   ["empty_do" "(do)"]
   ["nested_do_ret" "(do (def a 1) (do (def b 2) (+ a b)))"]
   ["comment_discard" "(comment (unknown-sym)) #_(also-ignored) 42"]
   ["unicode_names" "(defn café [α β] (+ α β)) (café 1 2)"]
   ["many_params" "(defn f [a b c d e f g h i j k l m n o p q r s t u] (+ a u)) (f 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21)"]
   ["literal_set_const" "(def s #{:a :b :c :d}) (s :b)"]
   ["literal_set_dyn" "(def s #{[1 2] {:a 1}}) (count s)"]
   ["regexp_escape" "(re-find #\"\\d+\\.\\d+\" \"v1.23\")"]
   ["inst_uuid_eq" "(= #uuid \"550e8400-e29b-41d4-a716-446655440000\" #uuid \"550e8400-e29b-41d4-a716-446655440000\")"]
   ["js_array_nested" "(defn f [x] #js {:items #js [1 x #js {:k \"v\"}]}) (f 2)"]
   ["try_only_finally" "(defn f [x] (try (+ x 1) (finally nil))) (f 5)"]
   ["catch_typed" "(defn f [] (try (throw (js/TypeError. \"t\")) (catch js/TypeError e 1) (catch :default _ 2))) (f)"]
   ["case_default_only" "(defn f [x] (case x 42)) (f 1)"]
   ["case_large_switch" (str "(defn f [x] (case x " (str/join " " (map #(str % " " (inc %)) (range 30))) " -1)) (f 15)")]
   ["recur_to_fn_rest" "(defn f [x & ys] (if (empty? ys) x (recur (+ x (first ys)) (rest ys)))) (f 0 1 2 3)"]
   ["map_entry_lookup" "(defn f [] (get {:a 10 :b 20 :c 30} :b)) (f)"]
   ["map_entry_local" "(defn f [] (let [m {:x 1 :y 2}] [(get m :x) (get m :z 9)])) (f)"]
   ["def_no_init" "(ns my.decl) (declare foo) (def x 1) (defn foo [y] (+ x y)) (foo 2)"]
   ["proto_multi_arity" "(ns my.pma) (defprotocol PA (pa [this] [this a] [this a b])) (deftype TA [v] PA (pa [this] v) (pa [this a] (+ v a)) (pa [this a b] (+ v a b))) (let [t (->TA 1)] [(pa t) (pa t 2) (pa t 2 3)])"]
   ["proto_variadic" "(ns my.pv) (defprotocol PV (pv [this a & more])) (deftype TV [v] PV (pv [this a & more] [v a more])) (pv (->TV 1) 2 3 4)"]
   ["record_with_proto" "(ns my.rp) (defprotocol RP (rp [this])) (defrecord MyR [a] RP (rp [this] (* a 2))) (rp (->MyR 7))"]
   ["record_overwrite" "(ns my.ro) (defrecord Ro [a b]) (let [r (->Ro 1 2)] [(assoc r :a 3 :b 4) (assoc r :c 5) (dissoc r :a)])"]
   ["assoc_in_deep" "(defn f [m] (assoc-in m [:a :b :c :d] 42)) (f {})"]
   ["update_in_deep" "(defn f [m] (update-in m [:a :b] inc)) (f {:a {:b 1}})"]
   ["atom_swap" "(let [a (atom 0)] (swap! a inc) (reset! a 5) @a)"]
   ["lazy_seq_form" "(take 5 (lazy-seq (cons 1 (cons 2 nil))))"]
   ["for_comp" "(vec (for [x (range 3) y (range 2) :when (even? (+ x y))] [x y]))"]
   ["condp_form" "(defn f [x] (condp = x 1 :a 2 :b :c)) (f 2)"]
   ["js_template_multi" "(defn f [a b] (js* \"~{} + ~{} + ~{}\" a b (+ a b))) (f 1 2)"]
   ["nested_reify" "(defprotocol NP (np [this])) (defn mk [x] (reify NP (np [this] (reify NP (np [_] x))))) (np (np (mk 9)))"]
   ["def_metadata_map" "(ns my.md) (def ^{:doc \"d\" :added \"1.0\"} v 123) (meta #'v)"]
   ["global_redef_core" "(ns my.rc) (set! + (fn [a b] (* a b))) (+ 3 4)"]
   ["cond_false_elim" "(if false (unknown-dead) 99)"]
   ["boolean_hint_nest" "(defn f [a b] (if (and (boolean a) (not (boolean b))) 1 2)) (f true false)"]
   ["string_key_js" "(defn f [o] (aget o \"hello-world\"))"]
   ["const_big_int_like" "9007199254740993"]
   ["empty_map_reduce" "(reduce (fn [m x] (assoc m x (inc x))) {} [1 2 3])"]
   ["multi_eval_args" "(defn f [a b] [(+ a b) (- a b) (* a b) (str a b)]) (f 6 3)"]
   ["fn_zero_arg_proto" "(ns my.z) (defprotocol Z (z [this])) (deftype ZT [] Z (z [this] 42)) (z (->ZT))"]
   ["const_quote_nested" "'(a (b [c {:d #{e :f \"g\" 1 true nil}}]))"]
   ["with_meta_const_q" "(with-meta '(1 2) {:k :v})"]])

(defn run-cmd [cmd stdin-str]
  (let [res (apply p/sh {:in stdin-str :out :string :err :string} cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res)))
      (System/exit (:exit res)))
    (:out res)))

(defn split-blocks [txt header-prefix]
  (let [lines (str/split-lines txt)
        blocks (atom [])
        cur-name (atom nil)
        cur-lines (atom [])]
    (doseq [l lines]
      (if (str/starts-with? l header-prefix)
        (do (when @cur-name
              (swap! blocks conj [@cur-name @cur-lines]))
            (reset! cur-name (str/trim (subs l (count header-prefix))))
            (reset! cur-lines []))
        (when @cur-name
          (swap! cur-lines conj l))))
    (when @cur-name
      (swap! blocks conj [@cur-name @cur-lines]))
    @blocks))

(defn compare-suite [label rust-out blood-out header-prefix]
  (let [rb (split-blocks rust-out header-prefix)
        bb (split-blocks blood-out header-prefix)
        rmap (into {} rb)
        bmap (into {} bb)
        names (map first rb)
        diffs (atom [])
        modes-ok (atom 0)
        modes-fail (atom 0)]
    (doseq [nm names]
      (let [rl (get rmap nm [])
            bl (get bmap nm [])
            n (max (count rl) (count bl))]
        (dotimes [i n]
          (let [r (get rl i "<EOF>")
                b (get bl i "<EOF>")]
            (if (= r b)
              (swap! modes-ok inc)
              (do (swap! modes-fail inc)
                  (when (< (count @diffs) 20)
                    (swap! diffs conj {:name nm :rust r :blood b}))))))))
    (println (format "%-10s %4d items  %5d mode-checks passed  %4d diffs"
                     label (count names) @modes-ok @modes-fail))
    (doseq [d @diffs]
      (println (format "  DIFF %s:" (:name d)))
      (println "    rust :" (:rust d))
      (println "    blood:" (:blood d)))
    @modes-fail))

(def hex-stdin
  (str/join "\n" (map (fn [[nm src]] (str nm "\t" (to-hex src))) corpus)))

(def fixture-files
  (->> (fs/glob "tests/fixtures" "**/*.cljs")
       (map str)
       sort
       vec))

(def files-stdin (str/join "\n" fixture-files))

(let [r-hex (run-cmd [rust-bin "dump-hex"] hex-stdin)
      b-hex (run-cmd [blood-bin "stage5b-dump-hex"] hex-stdin)
      d1 (compare-suite "corpus" r-hex b-hex "=== CASE ")
      r-fil (run-cmd [rust-bin "dump-files"] files-stdin)
      b-fil (run-cmd [blood-bin "stage5b-dump-files"] files-stdin)
      d2 (compare-suite "fixtures" r-fil b-fil "=== FILE ")]
  (when (pos? (+ d1 d2))
    (println (format "\nTOTAL DIFFS: %d" (+ d1 d2)))
    (System/exit 1))
  (println "\n--- Full-Pipeline Benchmark (parse -> analyze -> Stage 4A-4D -> emit :advanced terse + sourcemap) ---")
  (print (run-cmd [rust-bin "bench-stage5b"] files-stdin))
  (print (run-cmd [blood-bin "stage5b-bench"] files-stdin)))
