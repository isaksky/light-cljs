#!/usr/bin/env bb
(ns generated-project.profiles
  "Colorado-hunt-code-style composable workload profiles for generate.bb.

  A full hunt code has 7 positional 2-character segments (14 chars, optional hyphens):
    M<0-3> D<0-3> B<0-3> P<0-3> U<0-3> G<0-3> R<0-3>
  Example: M2D2B2P2U3G2R3 (or M2-D2-B2-P2-U3-G2-R3).
  Partial codes like M0D3P0U3 override those segments over the calibrated baseline
  M1D1B1P1U1G1R1 (or over --preset NAME when both are supplied).

  Calibrated from AST scans of 6 real Clojure/CLJS codebases (Penpot 194k LOC,
  ClojureScript 41.6k LOC, SCI 13.9k LOC, Malli+Reitit 9.7k LOC, DataScript 6.1k LOC,
  re-frame+Reagent+TodoMVC 6.9k LOC) plus a 100-library ~/.m2 + ~/.gitlibs census
  (226.7k SLOC, 1,152 files)."
  (:require [clojure.string :as str]))

(def axis-order [:M :D :B :P :U :G :R])

(def axis-meta
  {:M {:name "Macros"
       :levels {0 {:label "Macro Hater"
                   :desc "0 custom defmacros, 0 macro namespaces (reitit-core, bb-cli, honeysql)"}
                1 {:label "Macro Light"
                   :desc "1 macro ns / 16 workers, ~8 custom calls/1k LOC (ecosystem median)"}
                2 {:label "Macro Respecter"
                   :desc "1 macro ns / 6 workers, ~45 custom calls/1k + cond+/unroll macros (Penpot, DataScript)"}
                3 {:label "Macro Maxxer"
                   :desc "Shared macro hub + local macro ns / 4 workers, ~120 calls/1k + recursive/arity-unrolling macros (SCI, persistent-sorted-set, encore)"}}}
   :D {:name "Data Literals"
       :levels {0 {:label "Data Literal Vegan"
                   :desc "Minimal map/vec/set literals; scalars, locals & record fields (cljs-bean, persistent-sorted-set, promesa)"}
                1 {:label "Balanced Literals"
                   :desc "~40 maps/1k (97% <=8 keys array-maps), shallow depth 1-2 (ecosystem median)"}
                2 {:label "Data Respecter"
                   :desc "~90 maps/1k + ~125 vecs/1k incl. depth 3-5 Hiccup/schema trees & 16-32 key tables (Penpot, Malli, re-frame-10x)"}
                3 {:label "Data Literal Maxxer"
                   :desc "~130 maps/1k, depth 4-6 nested trees, dynamic >8-key hash-maps & giant 160-240 key / >1024-node lazy const tables (Portal, SCI, zprint)"}}}
   :B {:name "Behavior (Compute vs. Business Logic)"
       :levels {0 {:label "Compute Maxxer"
                   :desc "Dense loop/recur, 31-bit bitops, arithmetic, transients & mutable accumulators (core.rrb-vector, persistent-sorted-set, cljs.core)"}
                1 {:label "Balanced Mix"
                   :desc "Calibrated blend of collection transforms, map ops, arithmetic & branching (DataScript, cljs overall)"}
                2 {:label "Business Logic"
                   :desc "Heavy assoc/update/cond-> map pipelines, keyword-as-fn (:k m), :keys destructuring & closures (Penpot UI, re-frame, Malli)"}
                3 {:label "Business Logic Maxxer"
                   :desc "Extreme map-edit chains, sibling assoc-in prefix tries, (:k m) & :keys destructuring, near-zero compute (orchard, maestro, shadow-css, meander)"}}}
   :P {:name "Protocols & Types (defprotocol / defrecord / deftype / reify)"
       :levels {0 {:label "Protocol Hater"
                   :desc "0 protocols, 0 records, 0 deftypes, 0 reify, 0 extend-*; plain defns & anonymous closures (re-frame app, honeysql, zprint)"}
                1 {:label "Protocols Light"
                   :desc "1-2 protocols & records per worker, occasional deftype & extend-protocol (ecosystem median)"}
                2 {:label "Protocol Respecter"
                   :desc "Dense protocols, multi-protocol records, deftypes, reify/delay & ~20% multi-arity defns (Malli, Reitit, Penpot)"}
                3 {:label "Protocol & Type Maxxer"
                   :desc "Mega-protocol records (3-6 protos each), 2 mutable deftypes/worker, heavy reify, extend-protocol, satisfies? & ~25% multi-arity/variadic (cljs.core, core.logic, DataScript)"}}}
   :U {:name "Multimethods (defmulti / defmethod / derive)"
       :levels {0 {:label "Defmethod Hater"
                   :desc "0 defmulti, 0 defmethod, 0 derive/isa? (DataScript, cljs.core, Reagent, re-frame app)"}
                1 {:label "Multimethods Light"
                   :desc "Occasional per-worker defmulti (~50% of workers, 2-4 defmethod arms + light derive)"}
                2 {:label "Defmethod Respecter"
                   :desc "Every worker defines & extends defmultis with cross-ns defmethods and derive hierarchies (cljs.compiler)"}
                3 {:label "Defmethod Maxxer"
                   :desc "Mega-fanout shared hub defmulti visitors accumulating 30-150+ defmethod arms across workers + deep derive trees (Malli accept visitors, Penpot common)"}}}
   :G {:name "Graph & File-Size Topology"
       :levels {0 {:label "Flat Leaf Grid"
                   :desc "Shallow depth <=2, 0-1 deps/worker, uniform file sizes (max parallelism baseline; flat SPA modules)"}
                1 {:label "Layered DAG"
                   :desc "Depth ~6-10, 2-4 deps/worker, mild 0.6x-1.6x file-size spread (Malli, Reitit, DataScript)"}
                2 {:label "Heavy-Tail Hub-and-Spoke"
                   :desc "Power-law file sizes (p50 small, p90 4x), central hubs (fan-in 50-60%), deep spine 15-25+ (Penpot, SCI)"}
                3 {:label "Monolith + Wide Facade"
                   :desc "Giant 3x-6x core monolith namespaces (fan-in 60-80%) + wide barrel facades (cljs.core, malli.core, re-frame.alpha)"}}}
   :R {:name "Reload, State & Edit Stress"
       :levels {0 {:label "Static Pure Batch"
                   :desc "Minimal state, pure batch build, no reload harness"}
                1 {:label "Standard Interactive"
                   :desc "Light defonce/atom state + 5-step reload-plan.edn (leaf, mid, hub)"}
                2 {:label "Stateful Reactive"
                   :desc "defonce registries, atom/watch/volatile, ^:dev/before+after-load hooks + 10-step reload-plan.edn"}
                3 {:label "Extensive Reload Maxxer"
                   :desc "Full hot-reload & incremental-cache torture: defonce + ^:dev/once + hooks + 20-step multi-tier reload-plan.edn & reload-bench.bb"}}}})

(def baseline-code {:M 1 :D 1 :B 1 :P 1 :U 1 :G 1 :R 1})

(def presets
  {"calibrated"        {:code "M1D1B1P1U1G1R1" :desc "Empirical ecosystem median across 100+ CLJS libraries"}
   "macro-hater"       {:code "M0D1B2P0U0G1R1" :desc "Zero custom macros, zero protocols/defmethods, idiomatic map/fn code (reitit-core, bb-cli, honeysql)"}
   "macro-maxxer"      {:code "M3D1B1P2U1G2R2" :desc "Heavy codegen, recursive & arity-unrolling macros + macro hub (SCI, persistent-sorted-set, encore)"}
   "data-vegan"        {:code "M1D0B0P2U0G1R0" :desc "Near-zero data literals; scalar, deftype & numeric focus, 0 defmethods (cljs-bean, persistent-sorted-set)"}
   "data-maxxer"       {:code "M1D3B2P1U1G1R1" :desc "Dense array-maps, deep Hiccup/schema trees, dynamic hash-maps & giant lazy const tables (Portal, Malli, zprint)"}
   "compute-maxxer"    {:code "M1D0B0P3U0G3R0" :desc "Tight loop/recur, 31-bit bitops, transients, mega-protocols/deftypes, 0 defmethods (core.rrb-vector, cljs.core)"}
   "biz-maxxer"        {:code "M0D2B3P0U0G1R2" :desc "Zero macros/protocols/defmethods; chained map pipelines, assoc-in tries, (:k m) & :keys destructuring (orchard, maestro, meander)"}
   "proto-maxxer"      {:code "M1D1B1P3U0G2R1" :desc "Mega-protocol records, mutable deftypes, reify & extend-protocol with 0 defmethods (core.logic, transit-cljs, cljs.core)"}
   "defmethod-maxxer"  {:code "M1D2B2P0U3G2R1" :desc "Mega-fanout hub defmulti/defmethod visitors (30-150+ arms) & derive hierarchies with 0 protocols/records"}
   "spa-penpot"        {:code "M2D2B2P2U3G2R3" :desc "Penpot-calibrated SPA: macro respecter, Hiccup/array-maps, business logic, reify + dense defmethods, hub-and-spoke DAG, extensive reloads"}
   "spa-reframe"       {:code "M0D2B3P0U0G0R3" :desc "re-frame/TodoMVC app-calibrated: 0 macros/protocols/defmethods, Hiccup + small maps, pure business logic + closures, flat app, extensive reloads"}
   "dsl-malli"         {:code "M2D3B2P2U3G2R1" :desc "Malli/Reitit/SCI DSL-calibrated: deep nested schemas + giant tables, reify/delay protocols + mega-defmethod visitors, central hub"}
   "engine-datascript" {:code "M2D0B0P3U0G2R1" :desc "DataScript-calibrated DB engine: perf macros, data vegan, loop/recur + transients, dense records/deftypes, 0 defmethods, hub DAG"}
   "reload-storm"      {:code "M2D1B2P1U1G2R3" :desc "Extensive hot-reload & incremental-cache torture: macro + hub-and-spoke DAG + 20-step multi-tier edit storm"}
   "watch-chaos"       {:code "M2D2B2P2U2G2R3" :watch-steps 25 :watch-errors true
                        :desc "Live watch-mode chaos stream: balanced macros/data/protocols/defmethods + 25 semantic, burst, revert & error-recovery edits"}})

(defn format-code [segments]
  (apply str (for [k axis-order] (str (name k) (get segments k 1)))))

(defn parse-code
  "Parse a Colorado-style hunt code string (e.g. \"M2D3B2P2U3G2R3\", \"M2-D3-B2-P2-U3-G2-R3\",
  or partial override \"M0D3P0U3\") layered onto BASE (defaults to baseline-code)."
  ([s] (parse-code s baseline-code))
  ([s base]
   (when (or (nil? s) (str/blank? s))
     (throw (ex-info "Hunt code cannot be empty" {})))
   (let [cleaned (-> s str/trim str/upper-case (str/replace #"[-_\s]+" ""))]
     (when (or (odd? (count cleaned)) (empty? cleaned))
       (throw (ex-info (str "Invalid hunt code " (pr-str s)
                            ": expected pairs of [MDBPUGR][0-3], e.g. M2D3B2P2U3G2R3 or M0D3P0U3")
                       {:code s})))
     (loop [pairs (partition 2 cleaned) seen #{} acc (merge baseline-code base)]
       (if-let [[ch dg] (first pairs)]
         (let [axis (keyword (str ch))
               lvl (- (int dg) (int \0))]
           (when-not (contains? axis-meta axis)
             (throw (ex-info (str "Unknown axis " ch " in hunt code " (pr-str s)
                                  "; valid axes are M, D, B, P, U, G, R")
                             {:code s :axis ch})))
           (when-not (<= 0 lvl 3)
             (throw (ex-info (str "Invalid level " dg " for axis " (name axis) " in " (pr-str s)
                                  "; must be 0..3")
                             {:code s :axis axis :level dg})))
           (when (contains? seen axis)
             (throw (ex-info (str "Duplicate axis " (name axis) " in hunt code " (pr-str s))
                             {:code s :axis axis})))
           (recur (rest pairs) (conj seen axis) (assoc acc axis lvl)))
         acc)))))

(defn resolve-profile
  "Given optional :preset and :code strings, returns a compiled profile map or nil
  (returning nil preserves byte-identical legacy plain behavior)."
  [{:keys [preset code]}]
  (when (or preset code)
    (let [preset-spec (when preset
                        (or (get presets (str/lower-case preset))
                            (throw (ex-info (str "Unknown --preset " (pr-str preset)
                                                 ". Valid presets: " (str/join ", " (sort (keys presets))))
                                            {:preset preset}))))
          base (if preset-spec (parse-code (:code preset-spec)) baseline-code)
          segs (if code (parse-code code base) base)]
      (cond-> {:code (format-code segs)
               :preset (when preset (str/lower-case preset))
               :segments segs
       :macro {:level (:M segs)
               :enabled? (pos? (:M segs))
               :hub? (= 3 (:M segs))
               :ns-every (case (:M segs) 0 nil 1 16 2 6 3 4)
               :op-weight (case (:M segs) 0 0 1 1 2 4 3 10)
               :def-wrap-p (case (:M segs) 0 0.0 1 0.12 2 0.40 3 0.72)
               :extra-macros? (>= (:M segs) 2)
               :heavy-macros? (= 3 (:M segs))}
       :data {:level (:D segs)
              :lit-mult (case (:D segs) 0 0.08 1 1.0 2 2.4 3 3.6)
              :large-map-p (case (:D segs) 0 0.0 1 0.03 2 0.06 3 0.18)
              :hiccup-w (case (:D segs) 0 0 1 1 2 8 3 14)
              :hiccup-depth (case (:D segs) 0 0 1 2 2 4 3 5)
              :const-table-size (case (:D segs) 0 0 1 0 2 20 3 64)
              :giant-table-every (when (= 3 (:D segs)) 4)
              :giant-table-keys (if (= 3 (:D segs)) 160 0)
              :dyn-hashmap-w (case (:D segs) 0 0 1 0 2 2 3 8)}
       :behavior {:level (:B segs)
                  :compute-mult (case (:B segs) 0 4.5 1 1.0 2 0.35 3 0.12)
                  :biz-mult (case (:B segs) 0 0.15 1 1.0 2 2.8 3 4.5)
                  :bitops-w (case (:B segs) 0 12 1 2 2 0 3 0)
                  :map-pipe-w (case (:B segs) 0 0 1 2 2 10 3 18)
                  :assoc-in-trie-w (case (:B segs) 0 0 1 0 2 3 3 10)
                  :kw-as-fn-p (case (:B segs) 0 0.25 1 0.50 2 0.72 3 0.82)
                  :closure-mult (case (:B segs) 0 0.6 1 1.0 2 1.8 3 2.4)}
       :proto {:level (:P segs)
               :enabled? (pos? (:P segs))
               :protos-range (case (:P segs) 0 [0 0] 1 [1 2] 2 [1 3] 3 [2 4])
               :records-range (case (:P segs) 0 [0 0] 1 [1 2] 2 [1 2] 3 [2 3])
               :record-max-protos (case (:P segs) 0 0 1 2 2 3 3 5)
               :deftype-p (case (:P segs) 0 0.0 1 0.45 2 0.75 3 1.0)
               :deftype-count (case (:P segs) 3 2 1)
               :reify-w (case (:P segs) 0 0 1 1 2 6 3 10)
               :reify-delay-p (case (:P segs) 3 0.35 2 0.45 0.15)
               :proto-call-mult (case (:P segs) 0 0.0 1 1.0 2 1.8 3 3.0)
               :multi-arity-w (case (:P segs) 0 1 1 3 2 5 3 7)
               :variadic-w (case (:P segs) 0 0 1 1 2 2 3 3)
               :extend-p (case (:P segs) 0 0.0 1 0.30 2 0.50 3 0.75)}
       :multi {:level (:U segs)
               :enabled? (pos? (:U segs))
               :multi-p (case (:U segs) 0 0.0 1 0.55 2 0.90 3 0.75)
               :extend-p (case (:U segs) 0 0.0 1 0.40 2 0.80 3 0.60)
               :hub-multi? (= 3 (:U segs))
               :hub-multi-arms (case (:U segs) 3 3 0)
               :op-mult (case (:U segs) 0 0.0 1 1.0 2 2.2 3 4.0)
               :waste-method? (pos? (:U segs))}
       :graph {:level (:G segs)
               :max-deps (case (:G segs) 0 1 1 3 2 6 3 8)
               :hub-count (case (:G segs) 0 0 1 1 2 3 3 2)
               :hub-p (case (:G segs) 0 0.0 1 0.20 2 0.55 3 0.75)
               :spine-p (case (:G segs) 0 0.0 1 0.35 2 0.75 3 0.80)
               :size-mode (case (:G segs) 0 :uniform 1 :mild 2 :power-law 3 :monolith)
               :facades? (= 3 (:G segs))}
       :reload {:level (:R segs)
                :stateful? (>= (:R segs) 2)
                :hooks? (>= (:R segs) 2)
                :dev-once? (= 3 (:R segs))
                :plan-steps (case (:R segs) 0 0 1 5 2 10 3 20)
                :state-mult (case (:R segs) 0 0.25 1 1.0 2 2.2 3 3.0)}}
        (:watch-steps preset-spec) (assoc :default-watch-steps (:watch-steps preset-spec))
        (:watch-errors preset-spec) (assoc :default-watch-errors (:watch-errors preset-spec))))))

(defn describe-profile [profile]
  (let [segs (:segments profile)]
    (str (:code profile)
         (when (:preset profile) (str " (preset: " (:preset profile) ")"))
         " — "
         (str/join ", "
                   (for [k axis-order]
                     (str (name k) (segs k) "=" (get-in axis-meta [k :levels (segs k) :label])))))))

(defn codes-help []
  (str/join
   "\n"
   (concat
    ["Colorado-style Workload Hunt Codes (--code / --preset)"
     "======================================================"
     "Format: M<0-3>D<0-3>B<0-3>P<0-3>U<0-3>G<0-3>R<0-3> (hyphens optional, e.g. M2-D2-B2-P2-U3-G2-R3)."
     "Partial codes (e.g. --code M0D3P0U3) override those segments over baseline M1D1B1P1U1G1R1"
     "(or over --preset NAME when both are supplied)."
     ""
     "Axes:"]
    (mapcat (fn [k]
              (let [{:keys [name levels]} (axis-meta k)]
                (cons (str "  " (clojure.core/name k) " — " name)
                      (for [lvl (range 4) :let [{:keys [label desc]} (levels lvl)]]
                        (format "      %s%d  %-26s %s" (clojure.core/name k) lvl label desc)))))
            axis-order)
    ["" "Named Presets (--preset NAME):"]
    (for [[nm {:keys [code desc]}] (sort-by key presets)]
      (format "  %-18s %-16s %s" nm code desc))
    ["" "Examples:"
     "  bb benchmarks/generated-project/generate.bb /tmp/w --lines 50k --preset spa-penpot"
     "  bb benchmarks/generated-project/generate.bb /tmp/w --lines 50k --code M0D3B3P0U0G1R2"
     "  bb benchmarks/generated-project/generate.bb /tmp/w --lines 50k --code P3U0"
     "  bb benchmarks/generated-project/generate.bb /tmp/w --lines 50k --preset spa-penpot --code M0U0"])))
