(ns runtime-micro.suites
  "Uniform registry, static selection, output parsers, and build/execution
  adapters for the 3 active Node runtime micro-benchmark suites:
    1. core-ops          (benchmarks/core-ops, 80 ops)
    2. extend-ops        (benchmarks/gap-bench/extend-ops, 16 ops)
    3. persistent-edits  (benchmarks/persistent-edits, 68 ops + no-edits canary)"
  (:require [babashka.fs :as fs]
            [clojure.edn :as edn]
            [clojure.string :as str]
            [runtime-micro.build :as build]
            [runtime-micro.policy :as policy]))

(def manifest-path (fs/path build/here "manifest.edn"))

(defn load-manifest
  ([] (load-manifest manifest-path))
  ([path]
   (edn/read-string (slurp (str path)))))

(def suite-order [:core-ops :extend-ops :persistent-edits])

(def suite-adapters
  {:core-ops
   {:id "core-ops"
    :dir (fs/path build/repo-root "benchmarks/core-ops")
    :source-rel "src/core_ops/main.cljs"
    :light-script "run-light.mjs"
    :light-env-var "CORE_OPS_LIGHT_OUT"
    :light-out-rel "out/light"
    :light-baseline-out-rel "out/light-baseline"
    :light-entry "core-ops.main.js"
    :shadow-out-rel "out/shadow.js"
    :shadow-build "bench"
    :has-light-profile? true
    :light-profile-out-rel "out/light-profile"
    :has-shadow-profile? true
    :shadow-profile-out-rel "out/shadow-profile.js"
    :time-subcmd nil
    :supports-instrument? false}

   :extend-ops
   {:id "extend-ops"
    :dir (fs/path build/repo-root "benchmarks/gap-bench/extend-ops")
    :source-rel "src/extend_ops/main.cljs"
    :light-script "run-light.mjs"
    :light-env-var "EXTEND_OPS_LIGHT_OUT"
    :light-out-rel "out/light"
    :light-baseline-out-rel "out/light-baseline"
    :light-entry "extend-ops.main.js"
    :shadow-out-rel "out/shadow.js"
    :shadow-build "bench"
    :has-light-profile? false
    :has-shadow-profile? false
    :time-subcmd nil
    :supports-instrument? false}

   :persistent-edits
   {:id "persistent-edits"
    :dir (fs/path build/repo-root "benchmarks/persistent-edits")
    :source-rel "src/persistent_edits/main.cljs"
    :canary-source-rel "src/persistent_edits/no_edits.cljs"
    :light-script "run-light.mjs"
    :light-env-var "PERSISTENT_EDITS_LIGHT_OUT"
    :light-out-rel "out/light"
    :light-baseline-out-rel "out/light-baseline"
    :light-entry "persistent-edits.main.js"
    :shadow-out-rel "out/shadow.js"
    :shadow-build "bench"
    :has-light-profile? true
    :light-profile-out-rel "out/light-profile"
    :has-shadow-profile? false
    :time-subcmd "time"
    :canary {:build "no-edits"
             :light-out-rel "out/light-no-edits"
             :light-baseline-out-rel "out/light-no-edits-baseline"
             :light-entry "persistent-edits.no-edits.js"
             :shadow-out-rel "out/shadow-no-edits.js"}
    :supports-instrument? true}})

;; ---------------------------------------------------------------------------
;; Static discovery and selection (zero builds, zero Node)

(defn extract-source-cases
  "Extract the ordered op/case names from a suite's `benches` table in `.cljs`."
  [cljs-path]
  (vec (keep #(second (re-find #"^\s+\[\[?\"([^\"]+)\"\s+b-" %))
             (str/split-lines (slurp (str cljs-path))))))

(defn all-row-ids
  "Return the set of all exact '<suite>/<case>' row IDs declared in `manifest`."
  [manifest]
  (into #{}
        (for [s suite-order
              c (get-in manifest [:suites s :cases])]
          (str (name s) "/" c))))

(defn- match-in-cases
  "Match `query` against `cases`: exact match first, else hyphen-delimited prefix."
  [cases query]
  (if (some #{query} cases)
    [query]
    (filterv #(str/starts-with? % (str query "-")) cases)))

(defn select-plan
  "Statically resolve {:suites [...] :cases [...] :profile op} against `manifest`.
  Returns a vector of {:suite kw :id string :cases [str ...] :all? bool} in
  canonical suite and harness order. Throws ex-info on unknown or empty
  selections."
  [manifest {:keys [suites cases profile]}]
  (policy/ensure! (not (and cases profile))
                  "Cannot combine --case and --profile"
                  {:cases cases :profile profile})
  (let [valid-suites (set suite-order)
        chosen-suites (if (seq suites)
                        (do
                          (let [bad (remove valid-suites suites)]
                            (policy/ensure! (empty? bad)
                                            (str "Unknown suite(s): " (str/join ", " (map name bad))
                                                 "; valid: " (str/join ", " (map name suite-order)))
                                            {:unknown (vec bad)}))
                          (filterv (set suites) suite-order))
                        suite-order)
        queries (cond
                  profile [profile]
                  (some? cases) cases
                  :else nil)]
    (when (some? queries)
      (policy/ensure! (seq queries) "Case selection is empty" {}))
    (if (nil? queries)
      (mapv (fn [s]
              (let [all-cs (vec (get-in manifest [:suites s :cases]))]
                (policy/ensure! (seq all-cs) "Manifest has no cases for suite" {:suite s})
                {:suite s :id (name s) :cases all-cs :all? true}))
            chosen-suites)
      (let [selected-by-suite (atom (into {} (map (fn [s] [s #{}]) chosen-suites)))
            resolve-one
            (fn [q]
              (if (str/includes? q "/")
                (let [[sname cname] (str/split q #"/" 2)
                      skw (keyword sname)]
                  (policy/ensure! (and (contains? (set chosen-suites) skw) (not (str/blank? cname)))
                                  (str "Unknown or unselected suite in case selector: " q)
                                  {:selector q :suites chosen-suites})
                  (let [ms (match-in-cases (get-in manifest [:suites skw :cases]) cname)]
                    (policy/ensure! (seq ms)
                                    (str "Unknown case selector: " q)
                                    {:selector q :suite skw})
                    (swap! selected-by-suite update skw into ms)))
                (let [all-matches
                      (vec (for [s chosen-suites
                                 :let [ms (match-in-cases (get-in manifest [:suites s :cases]) q)]
                                 :when (seq ms)]
                             [s ms]))]
                  (policy/ensure! (seq all-matches)
                                  (str "Unknown case selector: " q)
                                  {:selector q :suites chosen-suites})
                  (doseq [[s ms] all-matches]
                    (swap! selected-by-suite update s into ms)))))]
        (doseq [q queries] (resolve-one q))
        (let [plan (vec (for [s chosen-suites
                              :let [all-cs (vec (get-in manifest [:suites s :cases]))
                                    chosen (@selected-by-suite s)
                                    ordered (filterv chosen all-cs)]
                              :when (seq ordered)]
                          {:suite s
                           :id (name s)
                           :cases ordered
                           :all? (= (count ordered) (count all-cs))}))]
          (policy/ensure! (seq plan) "Selection matched no cases" {:suites suites :cases cases :profile profile})
          (when profile
            (let [total (reduce + 0 (map (comp count :cases) plan))]
              (policy/ensure! (= 1 total)
                              (str "--profile must select exactly one operation; " (pr-str profile)
                                   " matched " total ": "
                                   (str/join ", " (for [{:keys [id cases]} plan c cases] (str id "/" c))))
                              {:profile profile :matched total})))
          plan)))))

;; ---------------------------------------------------------------------------
;; Pure output parsers

(defn parse-time-rows
  "Parse `op TAB ns-per-op TAB checksum` lines from Node stdout."
  [stdout]
  (into {}
        (for [line (str/split-lines (or stdout ""))
              :let [parts (str/split line #"\t")]
              :when (= 3 (count parts))
              :let [[op ns-str ck] parts
                    ns-val (parse-double ns-str)]]
          [op {:ns-per-op ns-val :checksum ck}])))

(defn parse-alloc-rows
  "Parse `op TAB bytes-per-op TAB batch TAB checksum` lines from measure-alloc.mjs."
  [stdout]
  (into {}
        (for [line (str/split-lines (or stdout ""))
              :let [parts (str/split line #"\t")]
              :when (= 4 (count parts))
              :let [[op bytes-str batch-str ck] parts]]
          [op {:bytes-per-op (parse-double bytes-str)
               :batch (parse-long batch-str)
               :checksum ck}])))

(defn parse-copy-rows
  "Parse `op TAB slices TAB amap TAB hmap TAB trie TAB vec TAB trans TAB checksum`
  lines from measure-copies.mjs."
  [stdout]
  (into {}
        (for [line (str/split-lines (or stdout ""))
              :let [parts (str/split line #"\t")]
              :when (= 8 (count parts))
              :let [[op slices amap hmap trie vec-c trans ck] parts]]
          [op {:slices (parse-double slices)
               :amap-cells (parse-double amap)
               :hmap-cells (parse-double hmap)
               :trie-nodes (parse-double trie)
               :vec-cells (parse-double vec-c)
               :transients (parse-double trans)
               :checksum ck}])))

;; ---------------------------------------------------------------------------
;; Build, execution, instrumentation, and profiling

(defn- shadow-source-files [adapter include-canary?]
  (let [dir (:dir adapter)]
    (cond-> [(fs/path dir "shadow-cljs.edn")
             (fs/path dir "deps.edn")
             (fs/path dir (:source-rel adapter))]
      (and include-canary? (:canary-source-rel adapter))
      (conj (fs/path dir (:canary-source-rel adapter))))))

(defn prepare-suite!
  "Build candidate light-cljs, optional baseline light-cljs, and optional
  shadow-cljs (fresh or cached) for `suite-kw`. Returns artifact paths and
  bundle size measurements."
  [suite-kw {:keys [light-bin baseline-bin skip-shadow shadow-mode instrument]}]
  (let [adapter (suite-adapters suite-kw)
        dir (:dir adapter)
        canary (:canary adapter)
        _ (build/log "== Preparing suite:" (:id adapter))

        ;; Optional live baseline binary build (built first and copied aside)
        base-out (when baseline-bin
                   (build/build-light! dir baseline-bin "bench" (:light-out-rel adapter)
                                       :copy-to-rel (:light-baseline-out-rel adapter))
                   (when canary
                     (build/build-light! dir baseline-bin (:build canary) (:light-out-rel canary)
                                         :copy-to-rel (:light-baseline-out-rel canary)))
                   (:light-baseline-out-rel adapter))

        ;; Candidate light-cljs build
        _ (build/build-light! dir light-bin "bench" (:light-out-rel adapter))
        _ (when canary
            (build/build-light! dir light-bin (:build canary) (:light-out-rel canary)))
        _ (when (and instrument (:supports-instrument? adapter) (:has-light-profile? adapter))
            (build/build-light! dir light-bin "profile" (:light-profile-out-rel adapter)))

        ;; Shadow-cljs build or cached artifact reuse
        shadow-bench (when-not skip-shadow
                       (build/ensure-shadow-artifact!
                        (:id adapter) dir (:shadow-build adapter) (:shadow-out-rel adapter)
                        (shadow-source-files adapter false) shadow-mode))
        shadow-canary (when (and (not skip-shadow) canary)
                        (build/ensure-shadow-artifact!
                         (:id adapter) dir (:build canary) (:shadow-out-rel canary)
                         (shadow-source-files adapter true) shadow-mode))

        ;; Bundle sizes (raw, gzip -9, brotli -q 11)
        cand-js (fs/path dir (:light-out-rel adapter) (:light-entry adapter))
        base-js (when base-out (fs/path dir base-out (:light-entry adapter)))
        sizes (cond-> {:candidate {:bench (build/compressed-sizes cand-js)}}
                canary
                (assoc-in [:candidate :no-edits]
                          (build/compressed-sizes (fs/path dir (:light-out-rel canary) (:light-entry canary))))
                base-js
                (assoc-in [:baseline :bench] (build/compressed-sizes base-js))
                (and base-js canary)
                (assoc-in [:baseline :no-edits]
                          (build/compressed-sizes (fs/path dir (:light-baseline-out-rel canary) (:light-entry canary))))
                shadow-bench
                (assoc-in [:shadow :bench] (build/compressed-sizes (:path shadow-bench)))
                shadow-canary
                (assoc-in [:shadow :no-edits] (build/compressed-sizes (:path shadow-canary))))]
    {:suite suite-kw
     :dir (str dir)
     :candidate-out-rel (:light-out-rel adapter)
     :baseline-out-rel base-out
     :shadow-path (:path shadow-bench)
     :shadow-cached? (:cached? shadow-bench)
     :sizes sizes}))

(defn measure-suite-role!
  "Execute one Node process for `suite-kw` and `role` (`:candidate`, `:baseline`,
  or `:shadow`) over `cases`, returning {:rows {case {:ns-per-op :checksum}} :load [1m 5m 15m]}."
  [suite-kw role cases {:keys [seed rounds scale]} artifacts & {:keys [all? node-flags]}]
  (let [adapter (suite-adapters suite-kw)
        dir (:dir adapter)
        load (build/load-average)
        script (case role
                 :shadow (:shadow-out-rel adapter)
                 (:light-script adapter))
        env (case role
              :candidate {(:light-env-var adapter) (:candidate-out-rel artifacts)}
              :baseline {(:light-env-var adapter) (:baseline-out-rel artifacts)}
              :shadow nil)
        ops-arg (if all? "all" (str/join "," cases))
        script-args (cond-> []
                      (:time-subcmd adapter) (conj (:time-subcmd adapter))
                      true (into [seed rounds ops-arg scale]))
        cmd (concat ["node"] (or node-flags []) [script] script-args)
        stdout (apply build/sh! {:dir (str dir) :extra-env env} cmd)
        rows (parse-time-rows stdout)]
    {:rows rows :load load}))

(defn run-instrumentation!
  "Run separate untimed V8 allocation proxy (measure-alloc.mjs) and structural
  copy-count (measure-copies.mjs) passes for persistent-edits. Verifies that
  every instrumentation pass matches the timed checksums."
  [cases {:keys [seed skip-shadow]} timed-checksums & {:keys [all?]}]
  (let [adapter (:persistent-edits suite-adapters)
        dir (:dir adapter)
        ops-arg (if all? "all" (str/join "," cases))
        light-mod (str (fs/path dir "out/light/persistent-edits.main.js"))
        shadow-mod (str (fs/path dir "out/shadow.js"))
        profile-mod (str (fs/path dir "out/light-profile/persistent-edits.main.js"))
        inst-dir (str (fs/path dir "out/light-instrumented"))
        _ (fs/delete-tree inst-dir)
        _ (build/log "  instrumentation: V8 alloc proxy (light)")
        light-alloc (parse-alloc-rows
                     (build/sh! {:dir (str dir)}
                                "node" "--expose-gc" "--min-semi-space-size=64" "--max-semi-space-size=64"
                                "measure-alloc.mjs" "light" light-mod seed ops-arg))
        shadow-alloc (when-not skip-shadow
                       (build/log "  instrumentation: V8 alloc proxy (shadow)")
                       (parse-alloc-rows
                        (build/sh! {:dir (str dir)}
                                   "node" "--expose-gc" "--min-semi-space-size=64" "--max-semi-space-size=64"
                                   "measure-alloc.mjs" "shadow" shadow-mod seed ops-arg)))
        _ (build/log "  instrumentation: structural copy counts (light :profile)")
        light-copies (parse-copy-rows
                      (build/sh! {:dir (str dir)}
                                 "node" "measure-copies.mjs" profile-mod inst-dir seed ops-arg))]
    (doseq [c cases
            :let [checks (cond-> [(get timed-checksums c)
                                  (get-in light-alloc [c :checksum])
                                  (get-in light-copies [c :checksum])]
                           shadow-alloc (conj (get-in shadow-alloc [c :checksum])))]]
      (policy/ensure! (and (every? string? checks) (= 1 (count (set checks))))
                      (str "Instrumentation checksum mismatch for persistent-edits/" c)
                      {:case c :checksums checks}))
    {:alloc (into {} (for [c cases]
                       [c {:light (get-in light-alloc [c :bytes-per-op])
                           :shadow (when shadow-alloc (get-in shadow-alloc [c :bytes-per-op]))
                           :batch (get-in light-alloc [c :batch])}]))
     :copies light-copies}))

(defn profile-op!
  "Build readable (:profile when available, else :bench) outputs and run `op`
  once per tool under `node --cpu-prof`, verifying checksums and printing the
  top-self summary."
  [suite-kw op {:keys [light-bin skip-shadow shadow-mode seed rounds scale] :as opts}]
  (let [adapter (suite-adapters suite-kw)
        dir (:dir adapter)
        light-build (if (:has-light-profile? adapter) "profile" "bench")
        light-out-rel (if (:has-light-profile? adapter)
                        (:light-profile-out-rel adapter)
                        (:light-out-rel adapter))
        shadow-build (if (:has-shadow-profile? adapter) "profile" (:shadow-build adapter))
        shadow-out-rel (if (:has-shadow-profile? adapter)
                         (:shadow-profile-out-rel adapter)
                         (:shadow-out-rel adapter))
        _ (build/build-light! dir light-bin light-build light-out-rel)
        _ (when-not skip-shadow
            (build/ensure-shadow-artifact!
             (:id adapter) dir shadow-build shadow-out-rel
             (shadow-source-files adapter false) shadow-mode))
        tools (if skip-shadow [:candidate] [:candidate :shadow])
        results
        (vec (for [role tools
                   :let [prof-dir (fs/path build/work-dir "prof" (:id adapter) op (name role))
                         _ (fs/delete-tree prof-dir)
                         _ (fs/create-dirs prof-dir)
                         _ (build/log "  profiling" (str (:id adapter) "/" op) (name role))
                         script (if (= role :shadow) shadow-out-rel (:light-script adapter))
                         env (when (= role :candidate) {(:light-env-var adapter) light-out-rel})
                         script-args (cond-> []
                                       (:time-subcmd adapter) (conj (:time-subcmd adapter))
                                       true (into [seed rounds op scale]))
                         stdout (apply build/sh! {:dir (str dir) :extra-env env}
                                       (concat ["node" "--cpu-prof" "--cpu-prof-interval" "100"
                                                "--cpu-prof-dir" (str prof-dir) script]
                                               script-args))
                         rows (parse-time-rows stdout)
                         valid (policy/validate-sample! (:id adapter) role [op] rows)
                         profile-file (first (fs/glob prof-dir "*.cpuprofile"))]]
               {:role role
                :ns-per-op (first (get-in valid [op :samples]))
                :checksum (get-in valid [op :checksum])
                :profile profile-file}))]
    (let [cks (set (map :checksum results))]
      (policy/ensure! (= 1 (count cks))
                      (str "Profile checksums differ for " (:id adapter) "/" op)
                      {:results results}))
    (doseq [{:keys [role ns-per-op profile]} results]
      (println (format "## %s: %s/%s %.2f ns/op (%s build, under --cpu-prof)"
                       (if (= role :shadow) "shadow-cljs" "light-cljs")
                       (:id adapter) op (double ns-per-op)
                       (if (= role :shadow) shadow-build light-build)))
      (when profile
        (println (str (fs/relativize build/repo-root profile)))
        (doseq [line (build/profile-summary profile 25)]
          (println line)))
      (println))
    results))
