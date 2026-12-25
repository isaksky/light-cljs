#!/usr/bin/env bb
;; Stage 5C Rust-vs-Blood differential oracle & benchmark runner.
;; Usage (from repo root): bb experiments/blood-cljs/scripts/stage5c_oracle.bb

(require '[babashka.process :as p]
         '[clojure.string :as str])

(def rust-bin "./target/release/examples/blood_stage5c_oracle")
(def blood-bin "./experiments/blood-cljs/target/blood_cljs")
(def lazy-src (slurp "src/compiler_libraries/light/lazy.cljs"))

(defn to-hex [^String s]
  (let [bs (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bs)))]
    (doseq [b bs]
      (.append sb (format "%02x" (bit-and b 0xff))))
    (.toString sb)))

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

(def base-cases
  [;; 1. Single-chunk fast path (no lazy namespaces)
   {:name "single_chunk"
    :entry "app.main"
    :nss [(ns-spec "app.util" "(ns app.util)\n(defn inc2 [x] (+ x 2))\n")
          (ns-spec "app.main" {"u" "app.util"} ["app.util"] []
                   "(ns app.main (:require [app.util :as u]))\n(def base 10)\n(u/inc2 base)\n")]}

   ;; 2. Single-chunk with Module.link: empty exports, default export, named + init-fn
   {:name "mod_empty"
    :entry "app.main"
    :mod {:entries ["app.main"] :init-fn nil :exports []}
    :nss [(ns-spec "app.main" "(ns app.main)\n(def x 42)\n(js/console.log x)\n")]}

   {:name "mod_default"
    :entry "app.main"
    :mod {:entries ["app.main"] :init-fn nil :exports [["default" "app.main/run"]]}
    :nss [(ns-spec "app.main" "(ns app.main)\n(defn run [x] (+ x 1))\n")]}

   {:name "mod_named_init"
    :entry "app.main"
    :mod {:entries ["app.main"] :init-fn "app.main/init" :exports [["a" "app.main/alpha"] ["b" "app.main/beta"]]}
    :nss [(ns-spec "app.main" "(ns app.main)\n(def state 0)\n(defn init [] (set! state 7))\n(defn alpha [x] (+ x state))\n(defn beta [] (* state 2))\n")]}

   ;; 3. 2-chunk & 3-chunk light.lazy/loadable (Var target and namespace target)
   {:name "lazy_var_2chunk"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def ed (lazy/loadable app.editor/start))\n(defn boot [] [(lazy/loaded? ed) (lazy/load ed)])\n(boot)\n")
          (ns-spec "app.editor" "(ns app.editor)\n(defn start [x] (+ x 100))\n")]}

   {:name "lazy_ns_target"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def ed (lazy/loadable app.editor))\n(defn boot [] [(lazy/loaded? ed) (lazy/load ed)])\n(boot)\n")
          (ns-spec "app.editor" "(ns app.editor)\n(def loaded-flag 1)\n(js/console.log loaded-flag)\n")]}

   {:name "lazy_3chunk"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def ea (lazy/loadable app.a/run))\n(def eb (lazy/loadable app.b/run))\n(defn boot [] [(lazy/load ea) (lazy/load eb)])\n(boot)\n")
          (ns-spec "app.a" "(ns app.a)\n(defn run [x] (* x 2))\n")
          (ns-spec "app.b" "(ns app.b)\n(defn run [x] (* x 3))\n")]}

   ;; 4. Diamond shared chunk with movable def/defn/defprotocol/deftype/defrecord vs pinned effect
   {:name "diamond_shared"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.a/go))\n(def lb (lazy/loadable app.b/go))\n(defn start [] [(lazy/load la) (lazy/load lb)])\n(start)\n")
          (ns-spec "app.shared"
                   "(ns app.shared)\n(js/console.log \"shared-effect\")\n(def k :shared)\n(defn helper [x] (+ x 1))\n(defprotocol Greeter (greet [this]))\n(deftype Person [nm] Greeter (greet [this] (str \"hi \" nm)))\n(defrecord Pt [x y])\n(defn only-a [x] (* x 10))\n(defn only-b [x] (+ x 20))\n")
          (ns-spec "app.a" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.a (:require [app.shared :as s]))\n(defn go [] [(s/helper 1) (s/only-a 2) (s/greet (s/->Person \"a\")) (s/->Pt 1 2) s/k])\n")
          (ns-spec "app.b" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.b (:require [app.shared :as s]))\n(defn go [] [(s/helper 3) (s/only-b 4) (s/greet (s/->Person \"b\")) (s/->Pt 3 4) s/k])\n")]}

   ;; 5. 3-way overlap & >80-char shared-<fnv1a>.js chunk name
   {:name "three_way_and_long_name"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   (str "(ns app.main (:require [light.lazy :as lazy]))\n"
                        "(def la (lazy/loadable " long-a "/go))\n"
                        "(def lb (lazy/loadable " long-b "/go))\n"
                        "(def lc (lazy/loadable app.c/go))\n"
                        "(defn boot [] [(lazy/load la) (lazy/load lb) (lazy/load lc)])\n"
                        "(boot)\n"))
          (ns-spec "app.core-shared"
                   "(ns app.core-shared)\n(defn all3 [x] (+ x 3))\n(defn ab [x] (+ x 12))\n(defn bc [x] (+ x 23))\n")
          (ns-spec long-a {"cs" "app.core-shared"} ["app.core-shared"] []
                   (str "(ns " long-a " (:require [app.core-shared :as cs]))\n(defn go [] [(cs/all3 1) (cs/ab 2)])\n"))
          (ns-spec long-b {"cs" "app.core-shared"} ["app.core-shared"] []
                   (str "(ns " long-b " (:require [app.core-shared :as cs]))\n(defn go [] [(cs/all3 3) (cs/ab 4) (cs/bc 5)])\n"))
          (ns-spec "app.c" {"cs" "app.core-shared"} ["app.core-shared"] []
                   "(ns app.c (:require [app.core-shared :as cs]))\n(defn go [] [(cs/all3 6) (cs/bc 7)])\n")]}

   ;; 6. Cross-chunk set! and binding (global setter gN$)
   {:name "cross_chunk_set_bind"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.state"
                   "(ns app.state)\n(def counter 0)\n(def ^:dynamic *ctx* 1)\n(defn read-all [] [counter *ctx*])\n")
          (ns-spec "app.main" {"lazy" "light.lazy" "st" "app.state"} ["light.lazy" "app.state"] []
                   "(ns app.main (:require [light.lazy :as lazy] [app.state :as st]))\n(def lf (lazy/loadable app.feat/bump))\n(defn run [] [(st/read-all) (lazy/load lf)])\n(run)\n")
          (ns-spec "app.feat" {"st" "app.state"} ["app.state"] []
                   "(ns app.feat (:require [app.state :as st]))\n(defn bump [] (set! st/counter (+ st/counter 1)) (binding [st/*ctx* 9] (st/read-all)))\n")]}

   ;; 7. Cross-chunk constant pool (keywords, vectors, nested composites, map shape, hoisted method)
   {:name "cross_chunk_constants"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def shared-v [:alpha :beta [1 2 3]])\n(def la (lazy/loadable app.a/f))\n(def lb (lazy/loadable app.b/f))\n(defn mk [x] (let [g (fn [y] (+ y 1))] [(g x) shared-v (lazy/load la) (lazy/load lb)]))\n(mk 1)\n")
          (ns-spec "app.common"
                   "(ns app.common)\n(def kvec [:k1 :k2 {:inner [1 2]}])\n(defn shaped [x] {:a x :b 1 :c 2 :d 3 :e 4 :f 5 :g 6 :h 7 :i 8 :j 9})\n")
          (ns-spec "app.a" {"cm" "app.common"} ["app.common"] []
                   "(ns app.a (:require [app.common :as cm]))\n(defn f [x] [[:k1 :k2] cm/kvec (cm/shaped x)])\n")
          (ns-spec "app.b" {"cm" "app.common"} ["app.common"] []
                   "(ns app.b (:require [app.common :as cm]))\n(defn f [x] [[:k1 :k2] cm/kvec (cm/shaped x)])\n")]}

   ;; 8. names_kept_spelling fallback (js* naming Atom and \u escape)
   {:name "kept_spelling_atom"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.feat/run))\n(defn start [] [(js* \"typeof Atom\") (atom 1) (lazy/load la)])\n(start)\n")
          (ns-spec "app.feat" "(ns app.feat)\n(defn run [] (deref (atom 2)))\n")]}

   {:name "kept_spelling_escape"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.feat/run))\n(defn start [] [(js* \"typeof \\u0041tom\") (atom 1) (lazy/load la)])\n(start)\n")
          (ns-spec "app.feat" "(ns app.feat)\n(defn run [] (deref (atom 2)))\n")]}

   ;; 9. Silent chunk dropping (bare def with no init)
   {:name "silent_chunk_drop"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.a/go))\n(def lb (lazy/loadable app.b/go))\n(defn start [] [(lazy/load la) (lazy/load lb)])\n(start)\n")
          (ns-spec "app.silent" "(ns app.silent)\n(def placeholder)\n")
          (ns-spec "app.a" {"si" "app.silent"} ["app.silent"] []
                   "(ns app.a (:require [app.silent :as si]))\n(defn go [] 1)\n")
          (ns-spec "app.b" {"si" "app.silent"} ["app.silent"] []
                   "(ns app.b (:require [app.silent :as si]))\n(defn go [] 2)\n")]}

   ;; 10. Reflection fallback (*ns* reaches reflection -> namespace_plan)
   {:name "reflection_fallback"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def la (lazy/loadable app.a/go))\n(def lb (lazy/loadable app.b/go))\n(defn start [] [*ns* (lazy/load la) (lazy/load lb)])\n(start)\n")
          (ns-spec "app.shared" "(ns app.shared)\n(defn sa [x] (+ x 1))\n(defn sb [x] (+ x 2))\n")
          (ns-spec "app.a" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.a (:require [app.shared :as s]))\n(defn go [] (s/sa 1))\n")
          (ns-spec "app.b" {"s" "app.shared"} ["app.shared"] []
                   "(ns app.b (:require [app.shared :as s]))\n(defn go [] (s/sb 2))\n")]}

   ;; 11. Module.link with lazy chunks & many single-letter exports (exercises $link0 aliasing)
   {:name "module_lazy_exports"
    :entry "app.main"
    :mod {:entries ["app.main"]
          :init-fn "app.main/init"
          :exports (vec (for [ch "abcdefghijkl"] [(str ch) (str "app.main/v-" ch)]))}
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   (str "(ns app.main (:require [light.lazy :as lazy]))\n"
                        "(def lf (lazy/loadable app.feat/run))\n"
                        "(def ready 0)\n"
                        "(defn init [] (set! ready 1))\n"
                        (str/join "\n" (for [ch "abcdefghijkl"] (str "(defn v-" ch " [] [ready (lazy/load lf)])")))
                        "\n"))
          (ns-spec "app.feat" "(ns app.feat)\n(defn run [] (+ 40 2))\n")]}

   ;; 12. Subdivided large startup & lazy chunks (task subdivision + canonical constant merge)
   {:name "subdivided_large"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   (str "(ns app.main (:require [light.lazy :as lazy]))\n"
                        (heavy-defns "s") "\n"
                        "(def lazy-run (lazy/loadable app.heavy/run))\n"
                        "(defn start [] (let [s (+ " (heavy-calls "s") ")] (.then (lazy/load lazy-run) (fn [f] (+ s (f 3))))))\n"
                        "start\n"))
          (ns-spec "app.heavy"
                   (str "(ns app.heavy)\n"
                        (heavy-defns "h") "\n"
                        "(defn run [base] (+ base " (heavy-calls "h") "))\n"))]}

   ;; 13. Custom runtime_key
   {:name "custom_runtime_key"
    :entry "app.main"
    :rt-key "nightly-test-key"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def ed (lazy/loadable app.editor/start))\n(defn boot [] [(keyword \"x\") (lazy/load ed)])\n(boot)\n")
          (ns-spec "app.editor" "(ns app.editor)\n(defn start [] (keyword \"y\"))\n")]}

   ;; 14. Replaced core cell across chunks (core$inc$)
   {:name "replaced_core_cell"
    :entry "app.main"
    :nss [lazy-ns
          (ns-spec "app.main" {"lazy" "light.lazy"} ["light.lazy"] []
                   "(ns app.main (:require [light.lazy :as lazy]))\n(def lf (lazy/loadable app.patch/go))\n(defn boot [] [(inc 1) (lazy/load lf)])\n(boot)\n")
          (ns-spec "app.patch"
                   "(ns app.patch)\n(defn go [] (set! cljs.core/inc (fn [x] (+ x 2))) (inc 10))\n")]}])

(defn format-case [c mode]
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

(defn parse-sections [text]
  (loop [lines (str/split-lines text)
         cur nil
         buf []
         out {}]
    (if (empty? lines)
      (if cur (assoc out cur buf) out)
      (let [ln (first lines)]
        (if-let [[_ nm] (re-matches #"=== CASE (.+) ===" ln)]
          (recur (rest lines) nm [] (if cur (assoc out cur buf) out))
          (recur (rest lines) cur (conj buf ln) out))))))

(def all-modes ["none" "adv_r" "adv_t"])
(def payload (str/join (for [c base-cases, m all-modes] (format-case c m))))

(defn run-cmd [cmd args in-str]
  (let [res (apply p/shell {:in in-str :out :string :err :string :continue true} cmd args)]
    (when (not= 0 (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd args "exit=" (:exit res))
        (println (:err res)))
      (System/exit 1))
    (:out res)))

(let [rust-out (run-cmd rust-bin ["summary"] payload)
      blood-out (run-cmd blood-bin ["stage5c-summary"] payload)
      rs (parse-sections rust-out)
      bs (parse-sections blood-out)
      names (for [c base-cases, m all-modes] (str (:name c) "__" m))
      diffs (atom 0)
      checks (atom 0)]
  (doseq [nm names]
    (let [rl (get rs nm)
          bl (get bs nm)]
      (swap! checks inc)
      (when (not= rl bl)
        (swap! diffs inc)
        (when (<= @diffs 10)
          (println "DIFF in" nm)
          (let [n (max (count rl) (count bl))]
            (doseq [i (range n)]
              (let [r (nth rl i "<EOF>")
                    b (nth bl i "<EOF>")]
                (when (not= r b)
                  (println (str "  [" i "] RUST : " r))
                  (println (str "  [" i "] BLOOD: " b))))))))))
  (println (str "stage5c summary: " (- @checks @diffs) "/" @checks " cases PASS (" @diffs " diffs)"))
  (when (zero? @diffs)
    (let [rb (str/trim (run-cmd rust-bin ["bench"] payload))
          bb (str/trim (run-cmd blood-bin ["stage5c-bench"] payload))]
      (println rb)
      (println bb)))
  (when (pos? @diffs)
    (System/exit 1)))
