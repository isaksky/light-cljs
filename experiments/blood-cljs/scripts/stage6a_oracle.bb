#!/usr/bin/env bb
;; Stage 6A Rust-vs-Blood differential oracle & benchmark runner.
;; Usage (from repo root): bb experiments/blood-cljs/scripts/stage6a_oracle.bb

(require '[babashka.process :as p]
         '[babashka.fs :as fs]
         '[clojure.string :as str])

(def rust-bin "./target/release/examples/blood_stage6a_oracle")
(def blood-bin "./experiments/blood-cljs/target/blood_cljs")
(def lazy-src (slurp "src/compiler_libraries/light/lazy.cljs"))

(defn to-hex [^String s]
  (let [bs (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bs)))]
    (doseq [b bs]
      (.append sb (format "%02x" (bit-and b 0xff))))
    (.toString sb)))

(defn run-cmd [cmd input]
  (let [res (apply p/shell {:in input :out :string :err :string :continue true} cmd)]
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
            (reset! cur-name (str/trim (str/replace (subs l (count header-prefix)) #"===$" "")))
            (reset! cur-lines []))
        (when @cur-name
          (swap! cur-lines conj l))))
    (when @cur-name
      (swap! blocks conj [@cur-name @cur-lines]))
    @blocks))

(defn compare-blocks [label rust-out blood-out header-prefix]
  (let [rb (split-blocks rust-out header-prefix)
        bb (split-blocks blood-out header-prefix)
        rmap (into {} rb)
        bmap (into {} bb)
        names (mapv first rb)
        diffs (atom [])
        ok (atom 0)
        fail (atom 0)]
    (when (not= (count rb) (count bb))
      (println (format "WARNING: %s block count mismatch rust=%d blood=%d" label (count rb) (count bb))))
    (doseq [nm names]
      (let [rl (get rmap nm [])
            bl (get bmap nm [])
            n (max (count rl) (count bl))]
        (dotimes [i n]
          (let [r (get rl i "<EOF>")
                b (get bl i "<EOF>")]
            (if (= r b)
              (swap! ok inc)
              (do (swap! fail inc)
                  (when (< (count @diffs) 20)
                    (swap! diffs conj {:name nm :line i :rust r :blood b}))))))))
    (println (format "%-10s %4d items  %5d checks passed  %4d diffs"
                     label (count names) @ok @fail))
    (doseq [d @diffs]
      (println (format "  DIFF %s [%d]:" (:name d) (:line d)))
      (println "    rust :" (:rust d))
      (println "    blood:" (:blood d)))
    @fail))

;; --- Targeted Stage 6A Suite ---
(def suite-cases
  [;; basic levels & defines
   {:name "unused_defs" :flags "-" :rt "-"
    :src "(def unused 1) (def unused2 [1 2 3]) (defn dead [x] (inc x)) 42"}
   {:name "defines_valid"
    :flags (str "def=cljs.user/DEBUG:bool:true,def=cljs.user/LIMIT:num:10,def=cljs.user/TAG:str:" (to-hex "prod"))
    :rt "-"
    :src "(ns cljs.user) (goog-define DEBUG false) (goog-define LIMIT 3) (goog-define TAG \"dev\") (if DEBUG [LIMIT TAG] :off)"}
   {:name "defines_rejected"
    :flags (str "def=cljs.user/NOPE:bool:true,def=cljs.user/FLAG:num:7")
    :rt "-"
    :src "(ns cljs.user) (goog-define FLAG false) FLAG"}
   {:name "explicit_exports"
    :flags "export=cljs.user/api"
    :rt "-"
    :src "(ns cljs.user) (defn helper [x] (+ x 1)) (defn api [x] (helper x)) (def dead 99) 0"}
   {:name "no_folding" :flags "no_fold" :rt "-"
    :src "(def a (+ 1 2 3)) (def b (if true a 99)) b"}
   {:name "no_inlining" :flags "no_inline" :rt "-"
    :src "(defn sq [x] (* x x)) [(sq 3) (sq 4)]"}
   {:name "custom_runtime_key" :flags "-" :rt "stage6a-key"
    :src "(def m {:a 1 :b 2}) (assoc m :c 3)"}
   {:name "short_names_ok" :flags "-" :rt "-"
    :src "(defn f [x] (js* \"(~{} + 1)\" x)) (f 41)"}
   {:name "short_names_blocked" :flags "-" :rt "-"
    :src "(defn f [] (js* \"typeof cljs$core$inc$arity$1$LKEY\")) (f)"}
   ;; vary-meta lowering
   {:name "vary_meta_drop_apply" :flags "-" :rt "-"
    :src "(def v [1 2 3]) (meta (vary-meta v assoc :a 1))"}
   {:name "vary_meta_with_meta_only" :flags "-" :rt "-"
    :src "(defn f [x] (if (implements? IWithMeta x) (vary-meta x assoc :k 1) x)) [(f [1]) (f (fn [] 1)) (apply + [1 2])]"}
   {:name "vary_meta_escape" :flags "-" :rt "-"
    :src "(def vm vary-meta) (vm [1] assoc :a 1)"}
   {:name "vary_meta_non_fn_let" :flags "-" :rt "-"
    :src "(let [x (vector 1 2) y (if true x {:a 1}) z (with-meta y {:m 1})] (vary-meta z (fn [m] (assoc m :b 2))))"}
   ;; literal Var lowering, const_vars, pooled_var_symbols
   {:name "var_lower_call" :flags "-" :rt "-"
    :src "(defn add1 [x] (+ x 1)) [(#'add1 5) (@#'add1 6) (apply #'add1 [7])]"}
   {:name "var_lower_forward" :flags "-" :rt "-"
    :src "(declare later) (defn caller [x] (#'later x)) (defn later [x] (* x 2)) (caller 21)"}
   {:name "var_lower_undeclared_err" :flags "-" :rt "-"
    :src "(defn caller [x] (#'later x)) (defn later [x] (* x 2)) (caller 21)"}
   {:name "var_lower_dynamic" :flags "-" :rt "-"
    :src "(def ^:dynamic *f* inc) [(#'*f* 1) (binding [*f* dec] (#'*f* 5)) (apply #'*f* [10])]"}
   {:name "var_lower_extended_ifn" :flags "-" :rt "-"
    :src "(extend-type Var IFn (-invoke ([v] 99) ([v a] (+ a 10)))) (defn g [x] x) [(#'g) (#'g 5)]"}
   {:name "const_and_pooled_vars" :flags "-" :rt "-"
    :src "(def a 10) (defn f [] [#'a #'a 'cljs.user/a]) [(f) #'a #'inc]"}
   ;; Inert initializers
   {:name "inert_regex" :flags "-" :rt "-"
    :src "(def r1 #\"(?i)^foo[a-z]+\\d+$\") (def r2 (re-pattern \"(?:ab|cd)[0-9]*\")) (def r3 #\"[z-a]\") 1"}
   {:name "inert_typed_array" :flags "-" :rt "-"
    :src "(def ab (new js/ArrayBuffer 16)) (def u8 (new js/Uint8Array ab 0 8)) (def v (let [a (new js/Int32Array 4)] (aset a 0 42) (aget a 0))) 1"}
   {:name "inert_math_number" :flags "-" :rt "-"
    :src "(def pi js/Math.PI) (def mx js/Number.MAX_SAFE_INTEGER) (def e js/Math.E) 1"}
   {:name "inert_assert_if" :flags "-" :rt "-"
    :src "(def ok (do (assert true \"fine\") (if 1 10 20))) (def bad (assert false \"boom\")) 1"}
   {:name "inert_pure_helper" :flags "-" :rt "-"
    :src "(defn add [a b] (+ a b)) (def x (add 1 2)) (def y (mapv (fn [n] (add n 1)) [1 2 3])) (def z (group-by keyword? [:a 1 :b])) 1"}
   {:name "inert_defmulti_removed" :flags "-" :rt "-"
    :src "(defmulti area :shape) (defmethod area :circle [m] (* 3 (:r m))) (defmethod area :rect [m] (* (:w m) (:h m))) 42"}
   {:name "inert_defmulti_kept" :flags "-" :rt "-"
    :src "(defmulti area :shape) (defmethod area :circle [m] (* 3 (:r m))) (area {:shape :circle :r 2})"}
   {:name "inert_pinned_print_fn" :flags "-" :rt "-"
    :src "(def pf *print-fn*) (def s (+ 1 2)) 1"}
   {:name "inert_def_test" :flags "-" :rt "-"
    :src "(defn ^{:test (fn [] (assert (= 1 1)))} foo [x] (+ x 1)) 1"}
   ;; specialize
   {:name "specialize_multi_core" :flags "-" :rt "-"
    :src "(def my-inc inc) (defn f ([x] (+ x 1)) ([x y] (+ x y))) [(my-inc 1) (f 2) (f 3 4)]"}
   {:name "specialize_js_escape" :flags "-" :rt "-"
    :src "(def my-inc inc) (defn f ([x] (+ x 1)) ([x y] (+ x y))) (js* \"1\") [(my-inc 1) (f 2)]"}
   ;; folding/inlining/RTA/call_shapes/fusion integration
   {:name "full_pipeline_combo" :flags "-" :rt "-"
    :src "(defprotocol P (m [this x])) (deftype T [a] P (m [this x] (+ a x))) (deftype Unused [z] P (m [this x] z)) (defn add1 [x] (+ x 1)) (defn pipe [m] (-> m (assoc :a 1) (assoc :b 2) (dissoc :c))) [(m (->T 5) (add1 6)) (pipe {:c 3}) (get {:k 10 :j 20} :k)]"}
   {:name "replaced_core_cell" :flags "-" :rt "-"
    :src "(set! inc (fn [x] (+ x 2))) [(inc 1) (+ 1 2)]"}
   {:name "assoc_in_cond_edit" :flags "-" :rt "-"
    :src "(defn f [m c] (let [m2 (assoc-in m [:a :b] 1)] (if c (assoc m2 :x 2) m2))) (f {:a {:b 0}} true)"}
   {:name "equiv_by_name" :flags "-" :rt "-"
    :src "(js* \"cljs$core$IEquiv$_equiv$arity$2$LKEY = null\") (= [1 2] [1 2])"}])

(def suite-modes ["none" "prep" "adv_r" "adv_t"])

(def suite-stdin
  (str/join "\n"
            (for [c suite-cases
                  m suite-modes]
              (str "CASE\t" (:name c) "__" m "\t" m "\t" (:flags c) "\t"
                   (if (= (:rt c) "-") "-" (to-hex (:rt c))) "\t"
                   (to-hex (:src c))))))

;; --- Multi-namespace chunked cases (same 14 scenarios from Stage 5C, now with FULL prepare_application) ---
(defn ns-spec
  ([name src] (ns-spec name {} [] [] src))
  ([name aliases reqs refers src]
   {:name name :aliases aliases :reqs reqs :refers refers :src src}))

(def lazy-ns (ns-spec "light.lazy" lazy-src))

(defn heavy-defns [prefix]
  (str/join "\n"
            (for [i (range 36)]
              (str "(defn " prefix i " [x]\n"
                   "  (let [a (js* \"(~{} + 1)\" x)\n"
                   "        b (+ a " i ")\n"
                   "        c (js/JSON.stringify\n"
                   "            (array\n"
                   "              (let [p (+ a 1) q (+ p 2) r (+ q 3) s (+ r 4)] (+ p q r s))\n"
                   "              (let [t (+ b 5) u (+ t 6) w (+ u 7) z (+ w 8)] (+ t u w z))\n"
                   "              (+ a b) (+ a 1) (+ b 2) (+ a 3) (+ b 4) (+ a 5) (+ b 6) (+ a 7)\n"
                   "              (+ b 8) (+ a 9) (+ b 10) (+ a 11) (+ b 12) (+ a 13) (+ b 14) (+ a 15)))\n"
                   "        v [:" prefix "k" i " :shared-subdiv (count c) (+ a b)]]\n"
                   "    (+ (count v) (nth v 2) (nth v 3))))"))))

(defn heavy-calls [prefix]
  (str/join " "
            (for [i (range 36)]
              (str "(" prefix i " " (+ i 1) ") (" prefix i " " (+ i 2) ")"))))

(def long-a (str "app." (apply str (repeat 42 "a"))))
(def long-b (str "app." (apply str (repeat 42 "b"))))

(def chunk-cases
  [{:name "single_chunk" :entry "app.main"
    :nss [(ns-spec "app.util" "(ns app.util)\n(defn inc2 [x] (+ x 2))\n")
          (ns-spec "app.main" {"u" "app.util"} ["app.util"] []
                   "(ns app.main (:require [app.util :as u]))\n(def base 10)\n(u/inc2 base)\n")]}
   {:name "mod_empty" :entry "app.main"
    :mod {:entries ["app.main"] :init-fn nil :exports []}
    :nss [(ns-spec "app.main" "(ns app.main)\n(def x 42)\n(js/console.log x)\n")]}
   {:name "mod_default" :entry "app.main"
    :mod {:entries ["app.main"] :init-fn nil :exports [["default" "app.main/run"]]}
    :nss [(ns-spec "app.main" "(ns app.main)\n(defn run [x] (+ x 1))\n")]}
   {:name "mod_named_init" :entry "app.main"
    :mod {:entries ["app.main"] :init-fn "app.main/init" :exports [["a" "app.main/alpha"] ["b" "app.main/beta"]]}
    :nss [(ns-spec "app.main" "(ns app.main)\n(def state 0)\n(defn init [] (set! state 7))\n(defn alpha [x] (+ x state))\n(defn beta [] (* state 2))\n")]}
   {:name "lazy_var_2chunk" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def ed (lazy/loadable app.editor/start))\n(defn boot [] [(lazy/loaded? ed) (lazy/load ed)])\n(boot)\n")
          (ns-spec "app.editor" "(ns app.editor)\n(defn start [x] (+ x 100))\n")]}
   {:name "lazy_ns_target" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def ed (lazy/loadable app.editor))\n(defn boot [] [(lazy/loaded? ed) (lazy/load ed)])\n(boot)\n")
          (ns-spec "app.editor" "(ns app.editor)\n(def loaded-flag 1)\n(js/console.log loaded-flag)\n")]}
   {:name "lazy_3chunk" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def ea (lazy/loadable app.a/run))\n(def eb (lazy/loadable app.b/run))\n(defn boot [] [(lazy/load ea) (lazy/load eb)])\n(boot)\n")
          (ns-spec "app.a" "(ns app.a)\n(defn run [x] (* x 2))\n")
          (ns-spec "app.b" "(ns app.b)\n(defn run [x] (* x 3))\n")]}
   {:name "diamond_shared" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.a/go))\n(def lb (lazy/loadable app.b/go))\n(defn start [] [(lazy/load la) (lazy/load lb)])\n(start)\n")
          (ns-spec "app.shared"
                   "(ns app.shared)\n(js/console.log \"shared-effect\")\n(def k :shared)\n(defn helper [x] (+ x 1))\n(defprotocol Greeter (greet [this]))\n(deftype Person [nm] Greeter (greet [this] (str \"hi \" nm)))\n(defrecord Pt [x y])\n(defn only-a [x] (* x 10))\n(defn only-b [x] (+ x 20))\n")
          (ns-spec "app.a" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.a (:require [app.shared :as s]))\n(defn go [] [(s/helper 1) (s/only-a 2) (s/greet (s/->Person \"a\")) (s/->Pt 1 2) s/k])\n")
          (ns-spec "app.b" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.b (:require [app.shared :as s]))\n(defn go [] [(s/helper 3) (s/only-b 4) (s/greet (s/->Person \"b\")) (s/->Pt 3 4) s/k])\n")]}
   {:name "three_way_and_long_name" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   (str "(ns app.main (:require [light.lazy :as lazy]))\n"
                        "(def la (lazy/loadable " long-a "/go))\n"
                        "(def lb (lazy/loadable " long-b "/go))\n"
                        "(def lc (lazy/loadable app.c/go))\n"
                        "(defn boot [] [(lazy/load la) (lazy/load lb) (lazy/load lc)])\n(boot)\n"))
          (ns-spec "app.core-shared"
                   "(ns app.core-shared)\n(defn all3 [x] (+ x 3))\n(defn ab [x] (+ x 12))\n(defn bc [x] (+ x 23))\n")
          (ns-spec long-a {"cs" "app.core-shared"} ["app.core-shared"] []
                   (str "(ns " long-a " (:require [app.core-shared :as cs]))\n(defn go [] [(cs/all3 1) (cs/ab 2)])\n"))
          (ns-spec long-b {"cs" "app.core-shared"} ["app.core-shared"] []
                   (str "(ns " long-b " (:require [app.core-shared :as cs]))\n(defn go [] [(cs/all3 3) (cs/ab 4) (cs/bc 5)])\n"))
          (ns-spec "app.c" {"cs" "app.core-shared"} ["app.core-shared"] []
                   "(ns app.c (:require [app.core-shared :as cs]))\n(defn go [] [(cs/all3 6) (cs/bc 7)])\n")]}
   {:name "cross_chunk_set_bind" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.state"
                   "(ns app.state)\n(def counter 0)\n(def ^:dynamic *ctx* 1)\n(defn read-all [] [counter *ctx*])\n")
          (ns-spec "app.main" {"lazy" "light.lazy" "st" "app.state"} ["light.lazy" "app.state"] []
                   "(ns app.main (:require [light.lazy :as lazy] [app.state :as st]))\n(def lf (lazy/loadable app.feat/bump))\n(defn run [] [(st/read-all) (lazy/load lf)])\n(run)\n")
          (ns-spec "app.feat" {"st" "app.state"} ["app.state"] []
                   "(ns app.feat (:require [app.state :as st]))\n(defn bump [] (set! st/counter (+ st/counter 1)) (binding [st/*ctx* 9] (st/read-all)))\n")]}
   {:name "cross_chunk_constants" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def shared-v [:alpha :beta [1 2 3]])\n(def la (lazy/loadable app.a/f))\n(def lb (lazy/loadable app.b/f))\n(defn mk [x] (let [g (fn [y] (+ y 1))] [(g x) shared-v (lazy/load la) (lazy/load lb)]))\n(mk 1)\n")
          (ns-spec "app.common"
                   "(ns app.common)\n(def kvec [:k1 :k2 {:inner [1 2]}])\n(defn shaped [x] {:a x :b 1 :c 2 :d 3 :e 4 :f 5 :g 6 :h 7 :i 8 :j 9})\n")
          (ns-spec "app.a" {"cm" "app.common"} ["app.common"] []
                   "(ns app.a (:require [app.common :as cm]))\n(defn f [x] [[:k1 :k2] cm/kvec (cm/shaped x)])\n")
          (ns-spec "app.b" {"cm" "app.common"} ["app.common"] []
                   "(ns app.b (:require [app.common :as cm]))\n(defn f [x] [[:k1 :k2] cm/kvec (cm/shaped x)])\n")]}
   {:name "kept_spelling_atom" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.feat/run))\n(defn start [] [(js* \"typeof Atom\") (atom 1) (lazy/load la)])\n(start)\n")
          (ns-spec "app.feat" "(ns app.feat)\n(defn run [] (deref (atom 2)))\n")]}
   {:name "silent_chunk_drop" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.a/go))\n(def lb (lazy/loadable app.b/go))\n(defn start [] [(lazy/load la) (lazy/load lb)])\n(start)\n")
          (ns-spec "app.silent" "(ns app.silent)\n(def placeholder)\n")
          (ns-spec "app.a" {"si" "app.silent"} ["app.silent"] []
                   "(ns app.a (:require [app.silent :as si]))\n(defn go [] 1)\n")
          (ns-spec "app.b" {"si" "app.silent"} ["app.silent"] []
                   "(ns app.b (:require [app.silent :as si]))\n(defn go [] 2)\n")]}
   {:name "reflection_fallback" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.a/go))\n(def lb (lazy/loadable app.b/go))\n(defn start [] [*ns* (lazy/load la) (lazy/load lb)])\n(start)\n")
          (ns-spec "app.shared" "(ns app.shared)\n(defn sa [x] (+ x 1))\n(defn sb [x] (+ x 2))\n")
          (ns-spec "app.a" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.a (:require [app.shared :as s]))\n(defn go [] (s/sa 1))\n")
          (ns-spec "app.b" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.b (:require [app.shared :as s]))\n(defn go [] (s/sb 2))\n")]}
   {:name "module_lazy_exports" :entry "app.main"
    :mod {:entries ["app.main"] :init-fn "app.main/init"
          :exports (vec (for [ch "abcdefghijkl"] [(str ch) (str "app.main/v-" ch)]))}
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   (str "(ns app.main (:require [light.lazy :as lazy]))\n"
                        "(def lf (lazy/loadable app.feat/run))\n"
                        "(def ready 0)\n(defn init [] (set! ready 1))\n"
                        (str/join "\n" (for [ch "abcdefghijkl"] (str "(defn v-" ch " [] [ready (lazy/load lf)])")))
                        "\n"))
          (ns-spec "app.feat" "(ns app.feat)\n(defn run [] (+ 40 2))\n")]}
   {:name "subdivided_large" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   (str "(ns app.main (:require [light.lazy :as lazy]))\n"
                        (heavy-defns "s") "\n"
                        "(def lazy-run (lazy/loadable app.heavy/run))\n"
                        "(defn start [] (let [s (+ " (heavy-calls "s") ")] (.then (lazy/load lazy-run) (fn [f] (+ s (f 3))))))\nstart\n"))
          (ns-spec "app.heavy"
                   (str "(ns app.heavy)\n"
                        (heavy-defns "h") "\n"
                        "(defn run [base] (+ base " (heavy-calls "h") "))\n"))]}
   {:name "custom_runtime_key" :entry "app.main" :rt-key "nightly-test-key"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def ed (lazy/loadable app.editor/start))\n(defn boot [] [(keyword \"x\") (lazy/load ed)])\n(boot)\n")
          (ns-spec "app.editor" "(ns app.editor)\n(defn start [] (keyword \"y\"))\n")]}
   {:name "replaced_core_cell" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def lf (lazy/loadable app.patch/go))\n(defn boot [] [(inc 1) (lazy/load lf)])\n(boot)\n")
          (ns-spec "app.patch"
                   "(ns app.patch)\n(defn go [] (set! cljs.core/inc (fn [x] (+ x 2))) (inc 10))\n")]}
   {:name "pinned_print_fn_shared" :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.a/go))\n(def lb (lazy/loadable app.b/go))\n(defn start [] [(lazy/load la) (lazy/load lb)])\n(start)\n")
          (ns-spec "app.shared" "(ns app.shared)\n(def pf *print-fn*)\n(def k :shared)\n")
          (ns-spec "app.a" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.a (:require [app.shared :as s]))\n(defn go [] [s/pf s/k])\n")
          (ns-spec "app.b" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.b (:require [app.shared :as s]))\n(defn go [] [s/k])\n")]}])

(defn format-chunk-case [c mode]
  (let [sb (StringBuilder.)
        cname (str (:name c) "__" mode)
        rk (if-let [k (:rt-key c)] (to-hex k) "-")]
    (.append sb (str "CASE\t" cname "\t" mode "\t" (:entry c) "\t" rk "\n"))
    (when-let [m (:mod c)]
      (let [es (if (seq (:entries m)) (str/join "," (:entries m)) "-")
            init (or (:init-fn m) "-")
            exps (if (seq (:exports m)) (str/join "," (map (fn [[k v]] (str k "=" v)) (:exports m))) "-")]
        (.append sb (str "MOD\t" es "\t" init "\t" exps "\n"))))
    (doseq [ns (:nss c)]
      (let [als (if (seq (:aliases ns)) (str/join "," (map (fn [[k v]] (str k "=" v)) (:aliases ns))) "-")
            rqs (if (seq (:reqs ns)) (str/join "," (:reqs ns)) "-")
            rfs (if (seq (:refers ns)) (str/join "," (map (fn [[l q]] (str l "=" q)) (:refers ns))) "-")]
        (.append sb (str "NS\t" (:name ns) "\t" als "\t" rqs "\t" rfs "\t" (to-hex (:src ns)) "\n"))))
    (.append sb "END\n")
    (.toString sb)))

(def chunks-stdin
  (str/join "" (for [c chunk-cases m suite-modes] (format-chunk-case c m))))

(def fixture-files
  (->> (fs/glob "tests/fixtures" "**/*.cljs")
       (map str)
       sort
       vec))

(def files-stdin (str/join "\n" fixture-files))

(when-not (fs/exists? rust-bin)
  (println "Building Rust oracle...")
  (apply p/shell {} ["cargo" "build" "--release" "--example" "blood_stage6a_oracle"]))

(let [r-suite (run-cmd [rust-bin "suite"] suite-stdin)
      b-suite (run-cmd [blood-bin "stage6a-suite"] suite-stdin)
      d1 (compare-blocks "suite" r-suite b-suite "=== CASE ")
      r-chunks (run-cmd [rust-bin "chunks"] chunks-stdin)
      b-chunks (run-cmd [blood-bin "stage6a-chunks"] chunks-stdin)
      d2 (compare-blocks "chunks" r-chunks b-chunks "=== CASE ")
      r-corpus (run-cmd [rust-bin "corpus"] files-stdin)
      b-corpus (run-cmd [blood-bin "stage6a-corpus"] files-stdin)
      d3 (compare-blocks "corpus" r-corpus b-corpus "=== FILE ")]
  (when (pos? (+ d1 d2 d3))
    (println (format "\nTOTAL DIFFS: %d" (+ d1 d2 d3)))
    (System/exit 1))
  (println "\n--- Stage 6A Benchmark (prepare_application + emit_js, :prepare + :advanced) ---")
  (print (run-cmd [rust-bin "bench" "5"] files-stdin))
  (print (run-cmd [blood-bin "stage6a-bench" "5"] files-stdin)))
