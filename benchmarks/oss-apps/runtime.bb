#!/usr/bin/env bb
;; Unified steady-state runtime benchmark runner for OSS apps
;; (Athens Research, Logseq, Calva).
;;
;; Subcommands:
;;   bb benchmarks/oss-apps/runtime.bb build [APPS...] --work DIR --light BIN [--jobs N] [--light-only|--shadow-only]
;;   bb benchmarks/oss-apps/runtime.bb check [APPS...] --work DIR --light BIN [--jobs N] [--skip-build] [--scale 0.1] [--scenarios s1,s2]
;;   bb benchmarks/oss-apps/runtime.bb run   [APPS...] --work DIR --light BIN --out PREFIX [options]
;;   bb benchmarks/oss-apps/runtime.bb --list [APPS...] [--scenarios s1,s2]
;;   bb benchmarks/oss-apps/runtime.bb --help
(ns benchmarks.oss-apps.runtime
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [cheshire.core :as json]
            [clojure.edn :as edn]
            [clojure.string :as str]))

(def here (fs/parent (fs/canonicalize *file*)))
(def repo-root (fs/parent (fs/parent here)))
(def policy-path (fs/path (fs/parent here) "runtime-micro" "policy.bb"))
(def common-path (fs/path here "common.bb"))

(load-file (str policy-path))
(load-file (str common-path))

(alias 'policy 'runtime-micro.policy)
(alias 'c 'benchmarks.oss-apps.common)

(def known-apps ["athens" "logseq" "calva"])
(def known-app-set (set known-apps))
(def json-marker "__OSS_BENCH_JSON__")

(def default-bench-configs
  {"athens"
   {:kind :build-target
    :build-id "bench"
    :light-out "out/bench/athens.bench.js"
    :shadow-out "out/bench/athens-bench.js"
    :assert-no-imports true
    :scenarios ["markdown-parse"
                "graph-transactions"
                "datalog-queries"
                "ops-and-schema"
                "event-sync-undo"]}

   "logseq"
   {:kind :build-target
    :build-id "bench"
    :light-out "out/bench/logseq-bench.core.js"
    :shadow-out "out/bench/logseq-bench.js"
    :assert-no-imports true
    :scenarios ["datascript-rules"
                "malli-sync-mldoc"
                "edn-rewrite-pprint"
                "i18n-and-domain"
                "calc-grammar"]}

   "calva"
   {:kind :node-harness
    :harness "benchmarks/oss-apps/calva/bench.mjs"
    :build-id "calva-lib"
    :light-out "out/release/calva.repl.input.evaluate.js"
    :shadow-out "out/release/cljs-lib.js"
    :assert-no-imports false
    :scenarios ["pretty-print"
                "format-text"
                "dart2clj"
                "parse-forms"
                "html2hiccup"]}})

(def usage
  (str/join
   "\n"
   ["Usage:"
    "  bb benchmarks/oss-apps/runtime.bb build [APPS...] --work DIR --light BIN [--jobs N] [--light-only|--shadow-only]"
    "  bb benchmarks/oss-apps/runtime.bb check [APPS...] --work DIR --light BIN [--jobs N] [--skip-build] [--scale 0.1] [--scenarios s1,s2]"
    "  bb benchmarks/oss-apps/runtime.bb run   [APPS...] --work DIR --light BIN --out PREFIX [options]"
    "  bb benchmarks/oss-apps/runtime.bb --list [APPS...] [--scenarios s1,s2]"
    "  bb benchmarks/oss-apps/runtime.bb --help"
    ""
    "APPS: subset of athens, logseq, calva (defaults to all three)."
    ""
    "Common options:"
    "  --work DIR          staged OSS apps directory (created by compare.bb stage)"
    "  --light BIN         light-cljs binary (required unless --shadow-only)"
    "  --jobs N            compiler parallelism (--jobs N / -J-XX:ActiveProcessorCount=N)"
    "  --skip-build        reuse existing built bench bundles if already present"
    "  --scenarios s1,s2   comma-separated exact scenario names or app/scenario"
    "  --light-only        build/run only light-cljs (build, run)"
    "  --shadow-only       build/run only shadow-cljs (build, run)"
    ""
    "Options for run:"
    "  --out PREFIX        atomically write PREFIX.edn and PREFIX.md (required)"
    "  --runs N            paired Node processes per tool (default: 5)"
    "  --rounds N          timed rounds inside each Node process (default: 5)"
    "  --warmup N          warmup rounds inside each Node process (default: 2)"
    "  --scale X           workload scale factor > 0 (default: 1.0; check default: 0.1)"
    "  --baseline FILE.edn earlier runtime EDN report for baseline ceiling checks"
    "  --gate              enforce ceilings (warn 1.07x, fail 1.15x vs baseline; max 1.25x vs shadow)"
    "                      with focused recheck on flagged scenarios (exit 0/1/2)"
    "  --max-load L        wait for 1-minute load average <= L before each Node run"
    "  --load-wait S       max seconds to wait for --max-load (default: 300)"
    ""
    "Exit codes:"
    "  0  pass (including :pass, :warn, :noise, :accepted, or non-gate run)"
    "  1  confirmed performance regression in --gate mode"
    "  2  argument, build, import-assertion, harness, validation, or checksum error"]))

;; ---------------------------------------------------------------------------
;; CLI argument parsing

(defn- parse-pos-int [text flag]
  (let [n (some-> text parse-long)]
    (policy/ensure! (and n (pos? n))
                    (str flag " expects a positive integer, got " (pr-str text))
                    {:flag flag :value text})
    n))

(defn- parse-non-neg-int [text flag]
  (let [n (some-> text parse-long)]
    (policy/ensure! (and n (not (neg? n)))
                    (str flag " expects a non-negative integer, got " (pr-str text))
                    {:flag flag :value text})
    n))

(defn- parse-pos-double [text flag]
  (let [x (some-> text parse-double)]
    (policy/ensure! (and x (policy/positive? x))
                    (str flag " expects a positive finite number, got " (pr-str text))
                    {:flag flag :value text})
    x))

(defn- parse-csv [text flag]
  (let [xs (vec (remove str/blank? (map str/trim (str/split text #"," -1))))]
    (policy/ensure! (seq xs)
                    (str flag " requires at least one non-blank value")
                    {:flag flag :value text})
    xs))

(def ^:private abs-str #(str (fs/absolutize %)))

(def value-opts
  {"--work"      [:work abs-str]
   "--light"     [:light abs-str]
   "--out"       [:out abs-str]
   "--baseline"  [:baseline abs-str]
   "--jobs"      [:jobs #(parse-pos-int % "--jobs")]
   "--runs"      [:runs #(parse-pos-int % "--runs")]
   "--rounds"    [:rounds #(parse-pos-int % "--rounds")]
   "--warmup"    [:warmup #(parse-non-neg-int % "--warmup")]
   "--scale"     [:scale #(parse-pos-double % "--scale")]
   "--scenarios" [:scenarios #(parse-csv % "--scenarios")]
   "--max-load"  [:max-load #(parse-pos-double % "--max-load")]
   "--load-wait" [:load-wait #(parse-non-neg-int % "--load-wait")]})

(def flag-opts
  {"--skip-build"  :skip-build
   "--light-only"  :light-only
   "--shadow-only" :shadow-only
   "--gate"        :gate
   "--list"        :list})

(def ^:private allowed-opts-by-cmd
  {:build #{:work :light :jobs :light-only :shadow-only}
   :check #{:work :light :jobs :skip-build :scale :scenarios :warmup :rounds}
   :run   #{:work :light :out :runs :rounds :warmup :scale :scenarios :jobs
            :skip-build :light-only :shadow-only :baseline :gate :max-load :load-wait}
   :list  #{:scenarios :list}})

(def ^:private cmd-defaults
  {:build {}
   :check {:runs 1 :rounds 1 :warmup 1 :scale 0.1}
   :run   {:runs 5 :rounds 5 :warmup 2 :scale 1.0 :load-wait 300}
   :list  {}})

(defn parse-args
  "Parse CLI arguments into a validated options map."
  [args]
  (cond
    (some #{"-h" "--help"} args)
    {:cmd :help}

    (empty? args)
    (throw (ex-info (str "Missing subcommand or flag.\n\n" usage) {:args []}))

    :else
    (let [[cmd rest-args]
          (let [first-arg (first args)]
            (cond
              (= "--list" first-arg) [:list (rest args)]
              (#{"build" "check" "run"} first-arg) [(keyword first-arg) (rest args)]
              (some #{"--list"} args) [:list (remove #{"--list"} args)]
              :else (throw (ex-info (str "Unknown subcommand: " (pr-str first-arg) "\n\n" usage)
                                    {:subcommand first-arg}))))
          parsed
          (loop [[a & more] rest-args
                 opts {:apps []}]
            (cond
              (nil? a) opts

              (contains? flag-opts a)
              (let [k (flag-opts a)]
                (recur more (assoc opts k true)))

              (contains? value-opts a)
              (let [[k parser] (value-opts a)
                    v (first more)]
                (policy/ensure! (and (some? v) (not (str/blank? v)) (not (str/starts-with? v "--")))
                                (str "Missing or invalid value for " a)
                                {:option a :value v})
                (policy/ensure! (not (contains? opts k))
                                (str "Repeated option " a)
                                {:option a})
                (recur (rest more) (assoc opts k (parser v))))

              (str/starts-with? a "-")
              (throw (ex-info (str "Unknown option: " a "\n\n" usage) {:option a}))

              :else
              (recur more (update opts :apps conj a))))
          ;; If --list appeared after a subcommand (e.g. `run --list`), treat as :list
          effective-cmd (if (:list parsed) :list cmd)
          allowed (allowed-opts-by-cmd effective-cmd)
          provided-opt-keys (disj (set (keys parsed)) :apps)
          disallowed (remove allowed provided-opt-keys)]
      (when (seq disallowed)
        (throw (ex-info (str "Option(s) not allowed for " (name effective-cmd) ": "
                             (str/join ", " (map #(str "--" (name %)) (sort disallowed))))
                        {:cmd effective-cmd :disallowed (vec (sort disallowed))})))
      (let [raw-apps (:apps parsed)
            apps (if (seq raw-apps) (vec (distinct raw-apps)) known-apps)]
        (doseq [app apps]
          (policy/ensure! (known-app-set app)
                          (str "Unknown app: " (pr-str app) " (expected one of: "
                               (str/join ", " known-apps) ")")
                          {:app app :known known-apps}))
        (policy/ensure! (not (and (:light-only parsed) (:shadow-only parsed)))
                        "Cannot pass both --light-only and --shadow-only"
                        (select-keys parsed [:light-only :shadow-only]))
        (policy/ensure! (not (and (:shadow-only parsed) (:gate parsed)))
                        "Cannot combine --shadow-only and --gate"
                        (select-keys parsed [:shadow-only :gate]))
        (policy/ensure! (not (and (:shadow-only parsed) (:baseline parsed)))
                        "Cannot combine --shadow-only and --baseline"
                        (select-keys parsed [:shadow-only :baseline]))
        (merge (cmd-defaults effective-cmd)
               {:cmd effective-cmd
                :apps apps
                :skip-build (boolean (:skip-build parsed))
                :light-only (boolean (:light-only parsed))
                :shadow-only (boolean (:shadow-only parsed))
                :gate (boolean (:gate parsed))}
               (dissoc parsed :apps :list))))))

;; ---------------------------------------------------------------------------
;; Per-app :bench config resolution & scenario selection

(defn resolve-bench-config
  "Merge built-in defaults for `app` with an optional `:bench` map from
  `manifest.edn`, normalizing keyword/string fields."
  [app manifest]
  (let [base (get default-bench-configs app)]
    (policy/ensure! (map? base) (str "Unknown app for bench config: " app) {:app app})
    (let [override (when (map? (:bench manifest)) (:bench manifest))
          merged (merge base override)
          kind (keyword (:kind merged))
          build-id (some-> (:build-id merged) name)
          scenarios (vec (:scenarios merged))]
      (policy/ensure! (#{:build-target :node-harness} kind)
                      (str "Invalid :bench :kind for " app ": " (pr-str (:kind merged)))
                      {:app app :kind (:kind merged)})
      (policy/ensure! (and (string? build-id) (not (str/blank? build-id)))
                      (str "Invalid :bench :build-id for " app)
                      {:app app :build-id (:build-id merged)})
      (policy/ensure! (and (seq scenarios) (every? #(and (string? %) (not (str/blank? %))) scenarios))
                      (str "Invalid :bench :scenarios for " app)
                      {:app app :scenarios scenarios})
      (when (= kind :node-harness)
        (policy/ensure! (and (string? (:harness merged)) (not (str/blank? (:harness merged))))
                        (str "Missing :bench :harness for node-harness app " app)
                        {:app app :bench merged}))
      (assoc merged
             :kind kind
             :build-id build-id
             :assert-no-imports (boolean (:assert-no-imports merged))
             :scenarios scenarios))))

(defn load-app-entry
  "Load `<work>/<app>/manifest.edn` and resolve paths and `:bench` config."
  [work app]
  (let [app-dir (fs/path work app)
        mpath (fs/path app-dir "manifest.edn")]
    (policy/ensure! (fs/regular-file? mpath)
                    (str "Missing staged manifest for " app " at " mpath " (run compare.bb stage first)")
                    {:app app :manifest (str mpath)})
    (let [manifest (c/validate-manifest! (c/read-edn mpath) mpath)
          bench (resolve-bench-config app manifest)
          light-dir (fs/path app-dir (or (get-in manifest [:light :dir]) "light"))
          shadow-dir (fs/path app-dir (or (get-in manifest [:shadow :dir]) "shadow"))
          light-bundle (fs/path light-dir (:light-out bench))
          shadow-bundle (fs/path shadow-dir (:shadow-out bench))
          shadow-cmd (vec (or (get-in manifest [:shadow :cmd]) ["clojure" "-M:shadow"]))]
      {:app app
       :app-dir app-dir
       :manifest manifest
       :bench bench
       :light-dir light-dir
       :shadow-dir shadow-dir
       :light-bundle light-bundle
       :shadow-bundle shadow-bundle
       :shadow-cmd shadow-cmd})))

(defn select-plan
  "Resolve requested `apps` and optional `scenarios` (exact name or `app/scenario`)
  against `bench-configs-by-app` (map of app -> bench config).
  Returns a vector of `{:app str :bench map :scenarios [str ...] :all? bool}`."
  [apps bench-configs-by-app scenarios]
  (let [app-set (set apps)]
    (if (empty? scenarios)
      (mapv (fn [app]
              (let [cfg (get bench-configs-by-app app)]
                (policy/ensure! (map? cfg) (str "Missing bench config for " app) {:app app})
                {:app app
                 :bench cfg
                 :scenarios (vec (:scenarios cfg))
                 :all? true}))
            apps)
      (let [selected (atom (into {} (map (fn [a] [a #{}]) apps)))]
        (doseq [sel scenarios]
          (if (str/includes? sel "/")
            (let [[app-part sc-part] (str/split sel #"/" 2)]
              (policy/ensure! (and (contains? app-set app-part)
                                   (not (str/blank? sc-part)))
                              (str "Unknown or unselected app in scenario selector: " (pr-str sel))
                              {:selector sel :apps apps})
              (let [avail (set (get-in bench-configs-by-app [app-part :scenarios]))]
                (policy/ensure! (contains? avail sc-part)
                                (str "Unknown scenario " (pr-str sc-part) " for app " app-part)
                                {:selector sel :app app-part :available (vec (sort avail))})
                (swap! selected update app-part conj sc-part)))
            (let [matches (vec (for [app apps
                                     :let [avail (set (get-in bench-configs-by-app [app :scenarios]))]
                                     :when (contains? avail sel)]
                                 app))]
              (policy/ensure! (seq matches)
                              (str "Unknown scenario selector: " (pr-str sel)
                                   " for app(s): " (str/join ", " apps))
                              {:selector sel :apps apps})
              (policy/ensure! (= 1 (count matches))
                              (str "Ambiguous scenario selector " (pr-str sel)
                                   " matched multiple apps: " (str/join ", " matches)
                                   " (qualify as app/scenario)")
                              {:selector sel :matches matches})
              (swap! selected update (first matches) conj sel))))
        (let [plan (vec (for [app apps
                              :let [picked (@selected app)
                                    cfg (get bench-configs-by-app app)
                                    ordered (filterv picked (:scenarios cfg))]
                              :when (seq ordered)]
                          {:app app
                           :bench cfg
                           :scenarios ordered
                           :all? (= (count ordered) (count (:scenarios cfg)))}))]
          (policy/ensure! (seq plan)
                          "Scenario selection matched zero scenarios"
                          {:apps apps :scenarios scenarios})
          plan)))))

;; ---------------------------------------------------------------------------
;; Bundle import/bridge assertions, size reporting & building

(defn check-no-imports-text!
  "Pure check verifying bundle source text is self-contained:
  - :light  -> zero lines beginning with `import` statement
  - :shadow -> zero `shadow$bridge` references"
  [tool text path]
  (let [src (or text "")]
    (case tool
      :light
      (let [matches (vec (re-seq #"(?m)^import(?:\s|[\{\"'\*]).*$" src))]
        (policy/ensure! (empty? matches)
                        (str "Light bench bundle contains external import statement(s): "
                             (first matches))
                        {:tool :light :path (str path)
                         :count (count matches)
                         :samples (vec (take 5 matches))}))

      :shadow
      (let [hits (count (re-seq #"shadow\$bridge" src))]
        (policy/ensure! (zero? hits)
                        (str "Shadow bench bundle contains shadow$bridge reference(s) ("
                             hits " found)")
                        {:tool :shadow :path (str path) :count hits}))

      (throw (ex-info (str "Unknown tool for assert-no-imports!: " (pr-str tool))
                      {:tool tool}))))
  true)

(defn assert-no-imports!
  "Read bundle at `path` and fail-closed if external imports (:light) or
  `shadow$bridge` references (:shadow) are found."
  [tool path]
  (policy/ensure! (fs/regular-file? path)
                  (str "Expected " (name tool) " bench bundle does not exist: " path)
                  {:tool tool :path (str path)})
  (check-no-imports-text! tool (slurp (str path) :encoding "UTF-8") path))

(defn bundle-size-info
  "Return {:path :bytes :gzip} for a built JS bundle."
  [path]
  (policy/ensure! (fs/regular-file? path)
                  (str "Expected bundle file not found: " path)
                  {:path (str path)})
  {:path (str path)
   :bytes (long (fs/size path))
   :gzip (long (c/gzip-bytes path))})

(defn light-bench-build-cmd
  [light-bin build-id {:keys [jobs]}]
  (cond-> [(str light-bin) "release" (name build-id) "--no-cache"]
    jobs (conj "--jobs" (str jobs))))

(defn shadow-bench-build-cmd
  [shadow-cmd build-id {:keys [jobs]}]
  (let [base (vec (or shadow-cmd ["clojure" "-M:shadow"]))
        with-jobs (if (and jobs (= "clojure" (first base)))
                    (into ["clojure" (str "-J-XX:ActiveProcessorCount=" jobs)] (rest base))
                    base)]
    (into with-jobs ["release" (name build-id)])))

(defn build-app-tool!
  "Build the bench target for one app and one tool (:light or :shadow), enforce
  :assert-no-imports when enabled, and return {:bytes :gzip :path}."
  [entry tool {:keys [light jobs]}]
  (let [{:keys [app bench light-dir shadow-dir light-bundle shadow-bundle shadow-cmd]} entry
        build-id (:build-id bench)
        [dir cmd bundle]
        (case tool
          :light
          (do
            (policy/ensure! (and light (fs/regular-file? light) (fs/executable? light))
                            "light-cljs binary not found or not executable"
                            {:light light})
            [light-dir (light-bench-build-cmd light build-id {:jobs jobs}) light-bundle])

          :shadow
          [shadow-dir (shadow-bench-build-cmd shadow-cmd build-id {:jobs jobs}) shadow-bundle])]
    (c/log (str "[" app "] building " (name tool) " :" build-id " -> " (str/join " " cmd)))
    (c/run-checked dir cmd)
    (policy/ensure! (fs/regular-file? bundle)
                    (str "Build succeeded but expected bundle is missing: " bundle)
                    {:app app :tool tool :bundle (str bundle)})
    (when (:assert-no-imports bench)
      (assert-no-imports! tool bundle))
    (bundle-size-info bundle)))

(defn ensure-built!
  "Build active tools for `entry`, or reuse existing bundles when `:skip-build`
  is set and outputs already exist. Always enforces `:assert-no-imports`."
  [entry tools {:keys [skip-build] :as opts}]
  (let [{:keys [app bench light-bundle shadow-bundle]} entry]
    (into {}
          (for [tool tools
                :let [bundle (if (= tool :light) light-bundle shadow-bundle)]]
            [tool
             (if (and skip-build (fs/regular-file? bundle))
               (do
                 (c/log (str "[" app "] reusing existing " (name tool) " bundle: " bundle))
                 (when (:assert-no-imports bench)
                   (assert-no-imports! tool bundle))
                 (bundle-size-info bundle))
               (build-app-tool! entry tool opts))]))))

;; ---------------------------------------------------------------------------
;; Node process invocation & __OSS_BENCH_JSON__ parsing

(def ^:private esm-import-loader
  "import { pathToFileURL } from 'node:url'; await import(pathToFileURL(process.argv[1]).href);")

(defn node-command-for
  "Build the Node argv vector and working directory for running `entry` under `tool`."
  [entry tool]
  (let [{:keys [bench light-dir shadow-dir light-bundle shadow-bundle]} entry
        bundle (str (fs/absolutize (if (= tool :light) light-bundle shadow-bundle)))
        work-dir (str (fs/absolutize (if (= tool :light) light-dir shadow-dir)))]
    (case (:kind bench)
      :build-target
      {:dir work-dir
       :cmd (case tool
              :light  ["node" "--input-type=module" "-e" esm-import-loader bundle]
              :shadow ["node" bundle])}

      :node-harness
      (let [harness-path (str (fs/absolutize (fs/path repo-root (:harness bench))))]
        {:dir work-dir
         :cmd ["node" harness-path "--target" (name tool) "--bundle" bundle]}))))

(defn bench-env-opts
  "Serialize the OSS_BENCH_OPTS JSON payload for one Node invocation."
  [app tool scenarios {:keys [warmup rounds scale]}]
  (json/generate-string
   {:app app
    :target (name tool)
    :warmup warmup
    :rounds rounds
    :scale scale
    :scenarios (vec scenarios)}))

(defn- normalize-checksum [raw scenario]
  (cond
    (string? raw)
    (do
      (policy/ensure! (not (str/blank? raw))
                      (str "Blank checksum for scenario " (pr-str scenario))
                      {:scenario scenario :checksum raw})
      raw)

    (and (number? raw) (Double/isFinite (double raw)))
    (str raw)

    :else
    (throw (ex-info (str "Missing or invalid checksum for scenario " (pr-str scenario))
                    {:scenario scenario :checksum raw}))))

(defn- normalize-samples [entry scenario]
  (let [sample-keys ["samples" "samples_ms" "samples-ms" "samplesMs"
                     "rounds_ms" "rounds-ms" "roundsMs"
                     "times_ms" "times-ms" "timesMs" "ms_samples"]
        scalar-keys ["median_ms" "median-ms" "medianMs" "ms"
                     "elapsed_ms" "elapsed-ms" "elapsedMs"
                     "ns_per_op" "ns-per-op" "nsPerOp"]
        raw-samples (or (some #(when (contains? entry %) (get entry %)) sample-keys)
                        (some #(when (contains? entry %) [(get entry %)]) scalar-keys))]
    (policy/ensure! (and (sequential? raw-samples) (seq raw-samples)
                         (every? policy/positive? raw-samples))
                    (str "Missing, empty, non-positive, or non-finite samples for scenario "
                         (pr-str scenario))
                    {:scenario scenario :samples raw-samples})
    (mapv double raw-samples)))

(defn- normalize-unit [u]
  (case (some-> u name str/lower-case)
    "ns" :ns
    "us" :us
    "ms" :ms
    :ms))

(defn- extract-scenario-entries [parsed]
  (let [container (cond
                    (contains? parsed "results") (get parsed "results")
                    (contains? parsed "scenarios") (get parsed "scenarios")
                    (contains? parsed "cases") (get parsed "cases")
                    :else parsed)]
    (cond
      (map? container)
      (do
        (policy/ensure! (seq container)
                        "__OSS_BENCH_JSON__ contains no scenario results"
                        {:parsed parsed})
        (into {}
              (for [[k v] container]
                (do
                  (policy/ensure! (and (string? k) (not (str/blank? k)) (map? v))
                                  (str "Invalid scenario entry in __OSS_BENCH_JSON__: " (pr-str k))
                                  {:scenario k :entry v})
                  [k v]))))

      (sequential? container)
      (do
        (policy/ensure! (seq container)
                        "__OSS_BENCH_JSON__ contains an empty scenario list"
                        {:parsed parsed})
        (reduce (fn [acc item]
                  (policy/ensure! (map? item)
                                  "Scenario list item in __OSS_BENCH_JSON__ is not an object"
                                  {:item item})
                  (let [sc (or (get item "scenario") (get item "name") (get item "id"))]
                    (policy/ensure! (and (string? sc) (not (str/blank? sc)))
                                    "Scenario list item missing name/scenario/id"
                                    {:item item})
                    (policy/ensure! (not (contains? acc sc))
                                    (str "Duplicate scenario in __OSS_BENCH_JSON__: " sc)
                                    {:scenario sc})
                    (assoc acc sc item)))
                {} container))

      :else
      (throw (ex-info "Invalid scenario results container in __OSS_BENCH_JSON__"
                      {:parsed parsed})))))

(defn parse-bench-stdout
  "Parse the `__OSS_BENCH_JSON__ {...}` line from Node stdout, ignoring
  preceding/trailing log lines (e.g. `console.debug`).
  Returns `{scenario-name {:samples [pos-double ...] :checksum str :unit kw}}`."
  [stdout]
  (let [lines (str/split-lines (or stdout ""))
        marker-re #"^\s*__OSS_BENCH_JSON__\s+(.*)$"
        matches (vec (keep #(second (re-find marker-re %)) lines))]
    (policy/ensure! (seq matches)
                    "Missing __OSS_BENCH_JSON__ marker line in benchmark stdout"
                    {:stdout-tail (c/tail stdout 1000)})
    (policy/ensure! (= 1 (count matches))
                    (str "Expected exactly one __OSS_BENCH_JSON__ line, found " (count matches))
                    {:count (count matches)})
    (let [raw-json (str/trim (first matches))
          parsed (try
                   (json/parse-string raw-json false)
                   (catch Exception e
                     (throw (ex-info (str "Malformed JSON after __OSS_BENCH_JSON__: " (ex-message e))
                                     {:raw raw-json} e))))]
      (policy/ensure! (map? parsed)
                      "__OSS_BENCH_JSON__ payload must be a JSON object"
                      {:parsed parsed})
      (let [top-unit (get parsed "unit")
            entries (extract-scenario-entries parsed)]
        (into {}
              (for [[sc entry] entries]
                [sc {:samples (normalize-samples entry sc)
                     :checksum (normalize-checksum (or (get entry "checksum") (get entry "hash")) sc)
                     :unit (normalize-unit (or (get entry "unit") top-unit))}]))))))

(defn run-node-bench!
  "Execute one isolated Node process for `entry` and `tool` (`:light` or `:shadow`),
  waiting on `--max-load` if configured, and return `{:rows {...} :load [...]}`."
  [entry tool scenarios opts]
  (let [load (if-let [ml (:max-load opts)]
               (c/await-load {:max-load ml :load-wait (or (:load-wait opts) 300)})
               (c/load-average))
        {:keys [dir cmd]} (node-command-for entry tool)
        env-json (bench-env-opts (:app entry) tool scenarios opts)
        res (apply process/sh
                   {:dir dir
                    :extra-env {"OSS_BENCH_OPTS" env-json}
                    :out :string
                    :err :string}
                   (map str cmd))]
    (policy/ensure! (zero? (:exit res))
                    (str "Node benchmark failed for " (:app entry) " " (name tool)
                         " (exit " (:exit res) ")")
                    {:app (:app entry) :tool tool :cmd cmd :dir dir :exit (:exit res)
                     :stdout-tail (c/tail (:out res) 1500)
                     :stderr-tail (c/tail (:err res) 1500)})
    {:rows (parse-bench-stdout (:out res))
     :load load}))

;; ---------------------------------------------------------------------------
;; Static baseline extraction, evaluation & aggregation

(defn extract-static-baseline
  "Extract `{app-str {scenario {:median num :checksum str}}}` from an earlier
  runtime EDN report."
  [edn-data]
  (policy/ensure! (and (map? edn-data) (seq (:groups edn-data)))
                  "Baseline EDN has no :groups; expected a runtime.bb EDN report"
                  {:keys (when (map? edn-data) (vec (keys edn-data)))})
  (into {}
        (for [g (:groups edn-data)
              :let [app-id (:id g)
                    by-sc (into {}
                                (for [r (:rows g)
                                      :let [med (get-in r [:initial :medians :candidate])]]
                                  [(:case r) {:median med :checksum (:checksum r)}]))]]
          [app-id by-sc])))

(defn validate-static-baseline-coverage!
  [baseline-map plan]
  (doseq [{:keys [app scenarios]} plan
          :let [avail (get baseline-map app {})
                missing (vec (remove #(policy/positive? (get-in avail [% :median])) scenarios))]]
    (policy/ensure! (empty? missing)
                    (str "Baseline EDN is missing scenarios for " app ": "
                         (str/join ", " missing))
                    {:app app :missing missing})))

(defn- role->tool [role]
  (case role
    :candidate :light
    :shadow :shadow
    (throw (ex-info (str "Unknown benchmark role: " (pr-str role)) {:role role}))))

(defn- apply-row-units [group unit-by-scenario]
  (update group :rows
          (fn [rows]
            (mapv (fn [r]
                    (assoc r :unit (get unit-by-scenario (:case r) :ms)))
                  rows))))

(defn evaluate-shadow-only!
  "Evaluate `--shadow-only` runs using the same policy validation, checksum
  verification, median-of-medians, and spread helpers."
  [{:keys [id cases rounds measure]} offset]
  (let [order (policy/orders [:shadow] offset rounds)
        loads (atom [])
        by-case (reduce (fn [acc role]
                          (let [raw (measure role cases)
                                rows (if (and (map? raw) (map? (:rows raw))) (:rows raw) raw)
                                ld (when (map? raw) (:load raw))
                                valid (policy/validate-sample! id role cases rows)]
                            (when ld (swap! loads conj {:role role :load ld}))
                            (reduce-kv (fn [m sc norm]
                                         (update-in m [sc role] (fnil conj []) norm))
                                       acc valid)))
                        {} (mapcat identity order))
        checksums (policy/verify-checksums! id cases by-case nil)
        rows (mapv (fn [sc]
                     (let [rs (mapv :samples (get-in by-case [sc :shadow]))
                           med (policy/median-of-medians rs)
                           rng (policy/spread (map policy/median rs))]
                       {:id (str id "/" sc)
                        :suite id
                        :case sc
                        :unit :ms
                        :checksum (checksums sc)
                        :limits {}
                        :warn (:warn-ratio policy/default-budgets)
                        :fail (:fail-ratio policy/default-budgets)
                        :initial {:samples {:shadow rs}
                                  :medians {:shadow med}
                                  :ranges {:shadow rng}
                                  :ratios {}
                                  :over []}
                        :confirmed []
                        :status :pass}))
                   cases)]
    {:id id
     :roles [:shadow]
     :order order
     :recheck-order nil
     :loads @loads
     :recheck-loads nil
     :rows rows}))

(defn evaluate-app!
  "Run paired Node processes for one app and evaluate with `policy/evaluate!`
  (or `evaluate-shadow-only!` when `:shadow-only`)."
  [entry scenarios roles opts static-baseline accept offset]
  (let [app (:app entry)
        units (atom {})
        measure (fn [role req-scenarios]
                  (let [tool (role->tool role)
                        res (run-node-bench! entry tool req-scenarios opts)]
                    (doseq [[sc v] (:rows res)]
                      (when-let [u (:unit v)]
                        (swap! units assoc sc u)))
                    res))
        job {:id app
             :roles roles
             :cases scenarios
             :rounds (:runs opts)
             :static-baseline static-baseline
             :budgets (or (:budgets opts) policy/default-budgets)
             :gate? (boolean (:gate opts))
             :measure measure}
        group (if (= roles [:shadow])
                (evaluate-shadow-only! job offset)
                (policy/evaluate! job accept offset))]
    (apply-row-units group @units)))

(defn app-summary
  "Compute per-app geometric means and status counts for an evaluated group."
  [group]
  (let [rows (:rows group)
        light-meds (keep #(get-in % [:initial :medians :candidate]) rows)
        shadow-meds (keep #(get-in % [:initial :medians :shadow]) rows)
        base-meds (keep #(get-in % [:initial :medians :baseline]) rows)
        shadow-ratios (keep #(get-in % [:initial :ratios :shadow]) rows)
        base-ratios (keep #(get-in % [:initial :ratios :baseline]) rows)]
    {:app (:id group)
     :scenarios (count rows)
     :counts (frequencies (map :status rows))
     :light-geomean (policy/geomean light-meds)
     :shadow-geomean (policy/geomean shadow-meds)
     :baseline-geomean (policy/geomean base-meds)
     :shadow-ratio-geomean (policy/geomean shadow-ratios)
     :baseline-ratio-geomean (policy/geomean base-ratios)}))

(defn overall-summary
  "Compute overall geometric means across all apps and scenarios."
  [groups]
  (let [rows (vec (mapcat :rows groups))
        light-meds (keep #(get-in % [:initial :medians :candidate]) rows)
        shadow-meds (keep #(get-in % [:initial :medians :shadow]) rows)
        base-meds (keep #(get-in % [:initial :medians :baseline]) rows)
        shadow-ratios (keep #(get-in % [:initial :ratios :shadow]) rows)
        base-ratios (keep #(get-in % [:initial :ratios :baseline]) rows)]
    {:apps (count groups)
     :scenarios (count rows)
     :counts (frequencies (map :status rows))
     :light-geomean (policy/geomean light-meds)
     :shadow-geomean (policy/geomean shadow-meds)
     :baseline-geomean (policy/geomean base-meds)
     :shadow-ratio-geomean (policy/geomean shadow-ratios)
     :baseline-ratio-geomean (policy/geomean base-ratios)}))

;; ---------------------------------------------------------------------------
;; Markdown rendering

(defn- fmt-time [x]
  (if (number? x)
    (let [x (double x)]
      (cond
        (< x 10.0) (format "%.2f" x)
        (< x 1000.0) (format "%.1f" x)
        :else (format "%,.0f" x)))
    "-"))

(defn- fmt-ratio [r]
  (if (number? r) (format "%.2fx" (double r)) "-"))

(defn- fmt-bytes [n]
  (if (number? n) (format "%,d" (long n)) "-"))

(defn- fmt-counts [counts]
  (if (seq counts)
    (str/join ", " (for [[k v] (sort-by key counts)] (str (name k) "=" v)))
    "-"))

(defn render-markdown
  "Render a complete Markdown report from the structured EDN report map."
  [report]
  (let [{:keys [status options environment groups sizes budgets counts summary]} report
        app-sums (or (:apps summary) (mapv app-summary groups))
        overall (or (:overall summary) (overall-summary groups))
        all-rows (vec (mapcat :rows groups))
        has-light? (boolean (some #(contains? (get-in % [:initial :medians]) :candidate) all-rows))
        has-shadow? (boolean (some #(contains? (get-in % [:initial :medians]) :shadow) all-rows))
        has-base? (boolean (some #(contains? (get-in % [:initial :medians]) :baseline) all-rows))
        all-loads (keep (comp first :load)
                        (concat (mapcat :loads groups) (mapcat :recheck-loads groups)))
        sb (StringBuilder.)]
    (.append sb "# OSS Apps Steady-State Runtime Benchmark Report\n\n")
    (.append sb (format "- Status: **%s**%s\n"
                        (str/upper-case (name (or status :unknown)))
                        (if (:gate options) " (`--gate`)" "")))
    (.append sb (format "- Options: `--runs %d --rounds %d --warmup %d --scale %s`%s%s%s\n"
                        (:runs options) (:rounds options) (:warmup options) (:scale options)
                        (if (:light-only options) " `--light-only`" "")
                        (if (:shadow-only options) " `--shadow-only`" "")
                        (if (:max-load options) (format " `--max-load %s`" (:max-load options)) "")))
    (when environment
      (let [m (:machine environment)]
        (.append sb (format "- Environment: %s, Node %s, Babashka %s, %s%s, %s\n"
                            (or (:os environment) "unknown")
                            (or (:node environment) "unknown")
                            (or (:babashka environment) "unknown")
                            (or (:cpu m) "unknown")
                            (if (:cpus m) (str " (" (:cpus m) " CPUs)") "")
                            (or (:date environment) "unknown"))))
      (when-let [lc (:light-cljs environment)]
        (let [sha (or (:sha256 lc) "unknown")]
          (.append sb (format "- light-cljs: `%s` (SHA-256 `%s`)\n"
                              (:binary lc) (subs sha 0 (min 12 (count sha)))))))
      (when-let [sv (:shadow-cljs environment)]
        (.append sb (format "- shadow-cljs: %s\n" sv))))
    (when (and budgets (or (:gate options) has-base?))
      (.append sb (format "- Ceilings: warn `%.2fx`, fail `%.2fx` vs baseline; max `%.2fx` vs shadow\n"
                          (double (:warn-ratio budgets))
                          (double (:fail-ratio budgets))
                          (double (:shadow-max-ratio budgets)))))
    (when (seq all-loads)
      (let [lo (apply min all-loads)
            hi (apply max all-loads)
            ml (:max-load options)]
        (.append sb (format "- 1-minute load average: %.2f-%.2f%s\n"
                            (double lo) (double hi)
                            (if (and ml (> hi ml)) (format " (exceeded --max-load %s)" ml) "")))))
    (when (seq counts)
      (.append sb (format "- Scenario counts: %s\n" (fmt-counts counts))))

    (.append sb "\n## Summary\n\n")
    (.append sb (str "| App | Scenarios |"
                     (when has-light? " Light geomean (ms) |")
                     (when has-shadow? " Shadow geomean (ms) |")
                     (when (and has-light? has-shadow?) " light/shadow geomean |")
                     (when has-base? " vs baseline geomean |")
                     " Statuses |\n"))
    (.append sb (str "| --- | ---: |"
                     (when has-light? " ---: |")
                     (when has-shadow? " ---: |")
                     (when (and has-light? has-shadow?) " ---: |")
                     (when has-base? " ---: |")
                     " --- |\n"))
    (doseq [s app-sums]
      (.append sb (str "| " (:app s) " | " (:scenarios s) " |"
                       (when has-light? (str " " (fmt-time (:light-geomean s)) " |"))
                       (when has-shadow? (str " " (fmt-time (:shadow-geomean s)) " |"))
                       (when (and has-light? has-shadow?) (str " " (fmt-ratio (:shadow-ratio-geomean s)) " |"))
                       (when has-base? (str " " (fmt-ratio (:baseline-ratio-geomean s)) " |"))
                       " " (fmt-counts (:counts s)) " |\n")))
    (.append sb (str "| **Overall** | **" (:scenarios overall) "** |"
                     (when has-light? (str " **" (fmt-time (:light-geomean overall)) "** |"))
                     (when has-shadow? (str " **" (fmt-time (:shadow-geomean overall)) "** |"))
                     (when (and has-light? has-shadow?) (str " **" (fmt-ratio (:shadow-ratio-geomean overall)) "** |"))
                     (when has-base? (str " **" (fmt-ratio (:baseline-ratio-geomean overall)) "** |"))
                     " " (fmt-counts (:counts overall)) " |\n"))

    (when (seq sizes)
      (.append sb "\n## Bundle sizes (bytes)\n\n")
      (.append sb "| App | Light raw | Light gzip -9 | Shadow raw | Shadow gzip -9 | light/shadow gzip -9 |\n")
      (.append sb "| --- | ---: | ---: | ---: | ---: | ---: |\n")
      (doseq [[app s-map] (sort-by key sizes)
              :let [l (:light s-map)
                    sh (:shadow s-map)
                    ratio (when (and (:gzip l) (:gzip sh) (pos? (:gzip sh)))
                            (/ (double (:gzip l)) (double (:gzip sh))))]]
        (.append sb (format "| %s | %s | %s | %s | %s | %s |\n"
                            app
                            (fmt-bytes (:bytes l)) (fmt-bytes (:gzip l))
                            (fmt-bytes (:bytes sh)) (fmt-bytes (:gzip sh))
                            (fmt-ratio ratio)))))

    (doseq [g groups
            :let [unit-label (name (or (:unit (first (:rows g))) :ms))]]
      (.append sb (format "\n## %s\n\n" (:id g)))
      (.append sb (str "| Scenario |"
                       (when has-light? (str " Light (" unit-label ") |"))
                       (when has-shadow? (str " Shadow (" unit-label ") |"))
                       (when (and has-light? has-shadow?) " light/shadow |")
                       (when has-base? (str " Baseline (" unit-label ") | vs base |"))
                       " Checksum | Status |\n"))
      (.append sb (str "| --- |"
                       (when has-light? " ---: |")
                       (when has-shadow? " ---: |")
                       (when (and has-light? has-shadow?) " ---: |")
                       (when has-base? " ---: | ---: |")
                       " --- | --- |\n"))
      (doseq [r (:rows g)
              :let [m (get-in r [:initial :medians])
                    rs (get-in r [:initial :ratios])
                    recheck (:recheck r)
                    status-txt (if recheck
                                 (str (name (:status r)) " (recheck: "
                                      (str/join ", "
                                                (for [[k v] (sort-by key (:ratios recheck))]
                                                  (str (name k) " " (fmt-ratio v))))
                                      ")")
                                 (name (:status r)))]]
        (.append sb (str "| " (:case r) " |"
                         (when has-light? (str " " (fmt-time (:candidate m)) " |"))
                         (when has-shadow? (str " " (fmt-time (:shadow m)) " |"))
                         (when (and has-light? has-shadow?) (str " " (fmt-ratio (:shadow rs)) " |"))
                         (when has-base?
                           (str " " (fmt-time (:baseline m)) " | " (fmt-ratio (:baseline rs)) " |"))
                         " `" (:checksum r) "` | " status-txt " |\n"))))
    (str sb)))

;; ---------------------------------------------------------------------------
;; Locking & environment metadata

(defn exclusive-run!
  "Hold an exclusive lockfile for the duration of `(f)`."
  [lock-name f]
  (let [lock-path (fs/path (System/getProperty "java.io.tmpdir")
                           (str "light-cljs-" lock-name "-" (System/getProperty "user.name") ".lock"))]
    (policy/with-lock! lock-path f)))

(defn environment-metadata
  "Collect machine, compiler, and Node metadata."
  [entries active-tools light-bin]
  (let [first-entry (first entries)
        shadow-ver (when (and (some #{:shadow} active-tools) first-entry)
                     (try
                       (c/shadow-version (:shadow-dir first-entry) (:shadow-cmd first-entry))
                       (catch Exception _ "unknown")))
        lbin (when (and (some #{:light} active-tools) light-bin (fs/regular-file? light-bin))
               light-bin)]
    (c/environment-info lbin shadow-ver)))

;; ---------------------------------------------------------------------------
;; Subcommands

(defn cmd-list [{:keys [apps scenarios]}]
  (let [plan (select-plan apps default-bench-configs scenarios)
        total (reduce + 0 (map (comp count :scenarios) plan))]
    (doseq [{:keys [app bench scenarios]} plan]
      (println (format "%s (%d) [%s :%s]:"
                       app (count scenarios) (name (:kind bench)) (:build-id bench)))
      (println (str "  " (str/join ", " scenarios))))
    (println (format "Total: %d scenarios across %d app(s)" total (count plan)))
    policy/exit-pass))

(defn- active-tools-for [{:keys [light-only shadow-only]}]
  (cond
    light-only [:light]
    shadow-only [:shadow]
    :else [:light :shadow]))

(defn- active-roles-for [{:keys [light-only shadow-only]}]
  (cond
    light-only [:candidate]
    shadow-only [:shadow]
    :else [:candidate :shadow]))

(defn cmd-build [{:keys [apps work light] :as opts}]
  (policy/ensure! (some? work) "build requires --work DIR" {})
  (let [tools (active-tools-for opts)]
    (when (some #{:light} tools)
      (policy/ensure! (some? light) "build requires --light BIN (unless --shadow-only)" {}))
    (exclusive-run!
     "oss-apps-runtime"
     (fn []
       (let [results (mapv (fn [app]
                             (let [entry (load-app-entry work app)
                                   sizes (into {} (for [tool tools]
                                                    [tool (build-app-tool! entry tool opts)]))]
                               {:app app :sizes sizes}))
                           apps)]
         (println)
         (println "| App | Tool | Raw bytes | gzip -9 bytes | Bundle |")
         (println "| --- | --- | ---: | ---: | --- |")
         (doseq [{:keys [app sizes]} results
                 tool tools
                 :let [s (get sizes tool)]]
           (println (format "| %s | %s | %s | %s | `%s` |"
                            app (name tool)
                            (fmt-bytes (:bytes s))
                            (fmt-bytes (:gzip s))
                            (:path s))))
         policy/exit-pass)))))

(defn cmd-check [{:keys [apps work light scenarios skip-build] :as opts}]
  (policy/ensure! (some? work) "check requires --work DIR" {})
  (when-not skip-build
    (policy/ensure! (some? light) "check requires --light BIN (unless --skip-build with existing bundles)" {}))
  (exclusive-run!
   "oss-apps-runtime"
   (fn []
     (let [entries-by-app (into {} (for [app apps] [app (load-app-entry work app)]))
           bench-by-app (into {} (for [[a e] entries-by-app] [a (:bench e)]))
           plan (select-plan apps bench-by-app scenarios)
           rows (atom [])]
       (doseq [{:keys [app scenarios]} plan
               :let [entry (get entries-by-app app)]]
         (ensure-built! entry [:light :shadow] opts)
         (let [l-res (run-node-bench! entry :light scenarios opts)
               s-res (run-node-bench! entry :shadow scenarios opts)
               l-valid (policy/validate-sample! app :candidate scenarios (:rows l-res))
               s-valid (policy/validate-sample! app :shadow scenarios (:rows s-res))
               by-sc (into {} (for [sc scenarios]
                                [sc {:candidate [(get l-valid sc)]
                                     :shadow [(get s-valid sc)]}]))
               checksums (policy/verify-checksums! app scenarios by-sc nil)]
           (doseq [sc scenarios
                   :let [l-ms (policy/median (:samples (get l-valid sc)))
                         s-ms (policy/median (:samples (get s-valid sc)))]]
             (swap! rows conj {:app app :scenario sc
                               :light-ms l-ms :shadow-ms s-ms
                               :ratio (/ l-ms s-ms)
                               :checksum (checksums sc)}))))
       (println)
       (println "| App | Scenario | Light (ms) | Shadow (ms) | light/shadow | Checksum | Status |")
       (println "| --- | --- | ---: | ---: | ---: | --- | --- |")
       (doseq [{:keys [app scenario light-ms shadow-ms ratio checksum]} @rows]
         (println (format "| %s | %s | %s | %s | %s | `%s` | PASS |"
                          app scenario
                          (fmt-time light-ms)
                          (fmt-time shadow-ms)
                          (fmt-ratio ratio)
                          checksum)))
       policy/exit-pass))))

(defn execute-run!
  "Core execution body for `run` (separated from `exclusive-run!` for testability)."
  [{:keys [apps work light out scenarios baseline gate skip-build] :as opts}]
  (policy/ensure! (some? work) "run requires --work DIR" {})
  (policy/ensure! (some? out) "run requires --out PREFIX" {})
  (let [tools (active-tools-for opts)
        roles (active-roles-for opts)]
    (when (and (some #{:light} tools) (not skip-build))
      (policy/ensure! (some? light) "run requires --light BIN (unless --shadow-only or --skip-build)" {}))
    (let [entries-by-app (into {} (for [app apps] [app (load-app-entry work app)]))
          bench-by-app (into {} (for [[a e] entries-by-app] [a (:bench e)]))
          plan (select-plan apps bench-by-app scenarios)
          static-baseline (when baseline
                            (policy/ensure! (fs/regular-file? baseline)
                                            (str "Baseline EDN not found: " baseline)
                                            {:baseline baseline})
                            (let [b (extract-static-baseline (c/read-edn baseline))]
                              (validate-static-baseline-coverage! b plan)
                              b))
          edn-file (str out ".edn")
          md-file (str out ".md")
          budgets (policy/validate-budgets! policy/default-budgets)
          planned-entries (mapv #(get entries-by-app (:app %)) plan)
          env (environment-metadata planned-entries tools light)
          report (atom {:schema-version 1
                        :status :running
                        :options (dissoc opts :work :light :out)
                        :environment env
                        :budgets budgets
                        :plan (mapv #(select-keys % [:app :scenarios :all?]) plan)
                        :sizes {}
                        :groups []
                        :summary nil
                        :counts {}})
          record! (fn [data]
                    (let [next-rep (swap! report merge data)]
                      (policy/atomic-write-edn! edn-file next-rep)
                      next-rep))]
      (record! {})
      (try
        (let [groups (atom [])
              sizes (atom {})]
          (doseq [[idx {:keys [app scenarios]}] (map-indexed vector plan)
                  :let [entry (get entries-by-app app)]]
            (let [sz (ensure-built! entry tools opts)]
              (swap! sizes assoc app sz))
            (let [group (evaluate-app! entry scenarios roles opts
                                       (get static-baseline app) {} idx)]
              (swap! groups conj group)
              (record! {:groups @groups
                        :sizes @sizes})))
          (let [final-groups @groups
                all-rows (mapcat :rows final-groups)
                counts (frequencies (map :status all-rows))
                code (policy/exit-code final-groups (boolean gate))
                status (if (= code policy/exit-regression) :fail :pass)
                summary {:apps (mapv app-summary final-groups)
                         :overall (overall-summary final-groups)}
                final-report (record! {:status status
                                       :counts counts
                                       :summary summary})
                md (render-markdown final-report)]
            (policy/atomic-spit! md-file md)
            (println)
            (println md)
            (c/log "Wrote" edn-file "and" md-file)
            code))
        (catch Exception e
          (record! {:status :error :error (ex-message e) :details (pr-str (ex-data e))})
          (throw e))))))

(defn cmd-run [opts]
  (exclusive-run! "oss-apps-runtime" #(execute-run! opts)))

(defn -main [args]
  (try
    (let [opts (parse-args args)]
      (case (:cmd opts)
        :help  (do (println usage) policy/exit-pass)
        :list  (cmd-list opts)
        :build (cmd-build opts)
        :check (cmd-check opts)
        :run   (cmd-run opts)))
    (catch Exception e
      (binding [*out* *err*]
        (println "OSS-apps runtime error:" (ex-message e)
                 (when-let [d (ex-data e)] (pr-str d))))
      policy/exit-error)))

(when (= (fs/absolutize *file*)
         (some-> (System/getProperty "babashka.file") fs/absolutize))
  (System/exit (-main *command-line-args*)))
