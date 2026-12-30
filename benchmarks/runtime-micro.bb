#!/usr/bin/env bb
;; Unified Node runtime micro-benchmark suite and performance gate for light-cljs.
;; See benchmarks/runtime-micro/README.md for modes, suites, ceilings, and allowances.
(ns runtime-micro
  (:require [babashka.fs :as fs]
            [clojure.edn :as edn]
            [clojure.string :as str]))

(def bench-dir (fs/parent (fs/absolutize *file*)))
(def support-dir (fs/path bench-dir "runtime-micro"))

(doseq [script ["policy" "build" "suites"]]
  (load-file (str (fs/path support-dir (str script ".bb")))))

(alias 'policy 'runtime-micro.policy)
(alias 'build 'runtime-micro.build)
(alias 'suites 'runtime-micro.suites)

(def mode-defaults
  {:quick  {:runs 3 :rounds 3 :scale 0.25 :seed 7}
   :full   {:runs 5 :rounds 5 :scale 1.0  :seed 7}
   :custom {:runs 5 :rounds 5 :scale 1.0  :seed 7}})

(def usage
  (str/join
   "\n"
   ["Usage: bb benchmarks/runtime-micro.bb [quick|full] [options]"
    ""
    "Modes:"
    "  quick                 fast pass across all 3 suites (3 runs, 3 rounds, scale 0.25)"
    "  full                  full pass across all 3 suites (5 runs, 5 rounds, scale 1.0)"
    "  (omitted)             custom pass (defaults: 5 runs, 5 rounds, scale 1.0)"
    ""
    "Suites: core-ops (80), extend-ops (16), persistent-edits (68 + no-edits canary)"
    ""
    "Options:"
    "  --light BIN           light-cljs binary ($LIGHT_CLJS_BINARY, default target/light-cljs)"
    "  --baseline-bin BIN    second light-cljs binary for paired live baseline comparison"
    "  --baseline FILE.edn   earlier runtime-micro EDN report to compare against"
    "  --skip-shadow         skip shadow-cljs builds and runs"
    "  --reuse-shadow        reuse cached shadow-cljs artifacts under runtime-micro/work/"
    "  --fresh-shadow        rebuild shadow-cljs artifacts fresh and refresh cache"
    "  --suite S1,S2         subset of suites: core-ops,extend-ops,persistent-edits"
    "  --case C1,C2          exact case names, suite/case, or hyphen-delimited prefixes"
    "  --runs N              paired Node processes per tool (mode default)"
    "  --rounds N            timed rounds per case inside each Node process (mode default)"
    "  --scale X             multiply iteration counts by X (mode default)"
    "  --instrument          run separate untimed V8 alloc & copy passes (persistent-edits)"
    "  --profile OP          profile one case under node --cpu-prof and print top self time"
    "  --gate                enforce independent ceilings + focused recheck (exit 0/1/2)"
    "  --out PREFIX          atomically write PREFIX.edn and PREFIX.md"
    "  --list                list selected suites and cases without building or running Node"
    "  -h, --help            show this help"]))

(defn- parse-pos-int [text flag]
  (let [n (some-> text parse-long)]
    (policy/ensure! (and n (pos? n)) (str flag " expects a positive integer") {:flag flag :value text})
    n))

(defn- parse-pos-double [text flag]
  (let [x (some-> text parse-double)]
    (policy/ensure! (and x (policy/positive? x)) (str flag " expects a positive number") {:flag flag :value text})
    x))

(defn- parse-csv [text flag]
  (let [xs (vec (remove str/blank? (map str/trim (str/split text #"," -1))))]
    (policy/ensure! (seq xs) (str flag " requires at least one value") {:flag flag :value text})
    xs))

(def value-flags
  {"--light"        [:light #(str (fs/absolutize %))]
   "--baseline-bin" [:baseline-bin #(str (fs/absolutize %))]
   "--baseline"     [:baseline #(str (fs/absolutize %))]
   "--suite"        [:suites (fn [v] (mapv keyword (parse-csv v "--suite")))]
   "--case"         [:cases (fn [v] (parse-csv v "--case"))]
   "--runs"         [:runs #(parse-pos-int % "--runs")]
   "--rounds"       [:rounds #(parse-pos-int % "--rounds")]
   "--scale"        [:scale #(parse-pos-double % "--scale")]
   "--profile"      [:profile identity]
   "--out"          [:out #(str (fs/absolutize %))]})

(def bool-flags
  {"--skip-shadow"  :skip-shadow
   "--reuse-shadow" :reuse-shadow
   "--fresh-shadow" :fresh-shadow
   "--instrument"   :instrument
   "--gate"         :gate
   "--list"         :list})

(defn parse-options
  "Parse CLI args into a validated options map."
  [args]
  (if (some #{"-h" "--help"} args)
    {:help true}
    (let [[mode rest-args]
          (if (and (seq args) (not (str/starts-with? (first args) "-")))
            (let [m (first args)]
              (policy/ensure! (#{"quick" "full"} m)
                              (str "Unknown mode " (pr-str m) "; expected quick or full\n" usage)
                              {:mode m})
              [(keyword m) (rest args)])
            [:custom args])
          parsed
          (loop [[a & more] rest-args opts {}]
            (cond
              (nil? a) opts
              (bool-flags a) (recur more (assoc opts (bool-flags a) true))
              (value-flags a)
              (let [[k parser] (value-flags a)
                    v (first more)]
                (policy/ensure! (and (some? v) (not (str/blank? v)) (not (str/starts-with? v "--")))
                                (str "Missing or invalid value for " a)
                                {:option a :value v})
                (policy/ensure! (not (contains? opts k))
                                (str "Repeated option " a)
                                {:option a})
                (recur (rest more) (assoc opts k (parser v))))
              :else
              (throw (ex-info (str "Unknown argument: " a "\n" usage) {:arg a}))))
          shadow-flags (count (filter parsed [:skip-shadow :reuse-shadow :fresh-shadow]))]
      (policy/ensure! (<= shadow-flags 1)
                      "Conflicting shadow flags: pass at most one of --skip-shadow, --reuse-shadow, --fresh-shadow"
                      (select-keys parsed [:skip-shadow :reuse-shadow :fresh-shadow]))
      (policy/ensure! (not (and (:baseline parsed) (:baseline-bin parsed)))
                      "Cannot combine --baseline and --baseline-bin"
                      (select-keys parsed [:baseline :baseline-bin]))
      (policy/ensure! (not (and (:profile parsed) (:cases parsed)))
                      "Cannot combine --profile and --case"
                      (select-keys parsed [:profile :cases]))
      (policy/ensure! (not (and (:profile parsed) (:gate parsed)))
                      "Cannot combine --profile and --gate"
                      (select-keys parsed [:profile :gate]))
      (let [shadow-mode (cond
                          (:skip-shadow parsed) :skip
                          (:fresh-shadow parsed) :fresh
                          (:reuse-shadow parsed) :reuse
                          :else :auto)]
        (merge (mode-defaults mode)
               {:mode mode
                :shadow-mode shadow-mode
                :skip-shadow (boolean (:skip-shadow parsed))
                :instrument (boolean (:instrument parsed))
                :gate (boolean (:gate parsed))
                :list (boolean (:list parsed))}
               parsed)))))

;; ---------------------------------------------------------------------------
;; Static baseline extraction & coverage validation

(defn extract-static-baseline
  "Extract {suite-kw {case {:median num :checksum str}}} from an earlier
  runtime-micro EDN report."
  [edn-data]
  (policy/ensure! (and (map? edn-data) (seq (:groups edn-data)))
                  "Baseline EDN has no :groups; expected a runtime-micro report"
                  {:keys (when (map? edn-data) (keys edn-data))})
  (into {}
        (for [g (:groups edn-data)
              :let [skw (keyword (:id g))
                    by-case (into {}
                                  (for [r (:rows g)
                                        :let [med (get-in r [:initial :medians :candidate])]]
                                    [(:case r) {:median med :checksum (:checksum r)}]))]]
          [skw by-case])))

(defn validate-static-baseline-coverage!
  [baseline-map plan]
  (doseq [{:keys [suite id cases]} plan
          :let [avail (get baseline-map suite {})
                missing (vec (remove #(policy/positive? (get-in avail [% :median])) cases))]]
    (policy/ensure! (empty? missing)
                    (str "Baseline EDN is missing cases for " id ": " (str/join ", " (take 5 missing)))
                    {:suite id :missing missing})))

(defn validate-coverage!
  "Verify every planned suite and case was measured and recorded."
  [plan groups]
  (let [want-suites (mapv :id plan)
        got-suites (mapv :id groups)
        want-rows (for [{:keys [id cases]} plan c cases] (str id "/" c))
        got-rows (map :id (mapcat :rows groups))]
    (policy/ensure! (= (frequencies want-suites) (frequencies got-suites))
                    "Incomplete suite coverage"
                    {:expected want-suites :actual got-suites})
    (policy/ensure! (= (frequencies want-rows) (frequencies got-rows))
                    "Incomplete row coverage"
                    {:expected (vec want-rows) :actual (vec got-rows)})))

;; ---------------------------------------------------------------------------
;; Formatting & Markdown rendering

(defn- fmt-ns [x]
  (if (number? x)
    (let [x (double x)]
      (cond (< x 10.0) (format "%.2f" x)
            (< x 1000.0) (format "%.1f" x)
            :else (format "%,.0f" x)))
    "-"))

(defn- fmt-ratio [r]
  (if (number? r) (format "%.2fx" (double r)) "-"))

(defn- fmt-bytes [n]
  (if (number? n) (format "%,d" (long n)) "-"))

(defn print-row! [{:keys [id initial recheck status acceptance]}]
  (let [fmt-ratios (fn [s]
                     (let [cand (get-in s [:medians :candidate])
                           rs (for [[ref r] (sort-by key (:ratios s))]
                                (format "%s %.3fx" (name ref) (double r)))]
                       (str (format "%8s ns" (fmt-ns cand))
                            (when (seq rs) (str "  " (str/join "  " rs))))))]
    (printf "%-8s %-48s %s%s%s\n"
            (str/upper-case (name status))
            id
            (fmt-ratios initial)
            (if recheck (str "  ->  " (fmt-ratios recheck)) "")
            (if acceptance (str "  [" (:reason acceptance) "]") ""))))

(defn suite-summary [group]
  (let [rows (:rows group)
        shadow-ratios (keep #(get-in % [:initial :ratios :shadow]) rows)
        base-ratios (keep #(get-in % [:initial :ratios :baseline]) rows)
        counts (frequencies (map :status rows))]
    {:id (:id group)
     :cases (count rows)
     :counts counts
     :shadow-geomean (policy/geomean shadow-ratios)
     :shadow-parity (when (seq shadow-ratios) (count (filter #(<= % 1.05) shadow-ratios)))
     :baseline-geomean (policy/geomean base-ratios)}))

(defn render-markdown [report]
  (let [{:keys [status mode options environment groups sizes instrumentation counts budgets]} report
        all-loads (keep (comp first :load) (concat (mapcat :loads groups) (mapcat :recheck-loads groups)))
        has-base? (some #(contains? (get-in % [:initial :ratios]) :baseline) (mapcat :rows groups))
        has-shadow? (some #(contains? (get-in % [:initial :ratios]) :shadow) (mapcat :rows groups))
        sb (StringBuilder.)]
    (.append sb "# Runtime micro-benchmark report\n\n")
    (.append sb (format "- Status: **%s** (`%s` mode%s)\n"
                        (str/upper-case (name (or status :unknown)))
                        (name (or mode :custom))
                        (if (:gate options) ", `--gate`" "")))
    (.append sb (format "- Options: `--runs %d --rounds %d --scale %s`%s%s\n"
                        (:runs options) (:rounds options) (:scale options)
                        (if (:skip-shadow options) " `--skip-shadow`" "")
                        (if (:instrument options) " `--instrument`" "")))
    (when environment
      (.append sb (format "- Environment: %s (%s, %s CPUs), Node %s, %s, git `%s`, %s\n"
                          (:os environment) (:arch environment) (:cpus environment)
                          (or (:node environment) "unknown")
                          (or (:babashka environment) "bb")
                          (or (:git-commit environment) "unknown")
                          (:date environment)))
      (when-let [lc (:light-cljs environment)]
        (.append sb (format "- Candidate binary: `%s` (SHA-256 `%s`)\n"
                            (:path lc) (subs (or (:sha256 lc) "unknown") 0 (min 16 (count (or (:sha256 lc) "")))))))
      (when-let [bc (:baseline-cljs environment)]
        (.append sb (format "- Baseline binary: `%s` (SHA-256 `%s`)\n"
                            (:path bc) (subs (or (:sha256 bc) "unknown") 0 (min 16 (count (or (:sha256 bc) ""))))))))
    (when budgets
      (.append sb (format "- Ceilings: warn `%.2fx`, fail `%.2fx` vs baseline; max `%.2fx` vs shadow\n"
                          (double (:warn-ratio budgets))
                          (double (:fail-ratio budgets))
                          (double (:shadow-max-ratio budgets)))))
    (when (seq all-loads)
      (let [lo (apply min all-loads) hi (apply max all-loads)]
        (.append sb (format "- 1-minute load average: %.2f–%.2f%s\n"
                            (double lo) (double hi)
                            (if (> hi 2.0) " (unreserved)" "")))))
    (when (seq counts)
      (.append sb (format "- Row counts: %s\n" (pr-str counts))))

    (.append sb "\n## Suite summary\n\n")
    (.append sb "| suite | cases | vs baseline geomean | vs shadow geomean | shadow parity (<=1.05x) | statuses |\n")
    (.append sb "| --- | ---: | ---: | ---: | ---: | --- |\n")
    (doseq [g groups
            :let [s (suite-summary g)]]
      (.append sb (format "| %s | %d | %s | %s | %s | %s |\n"
                          (:id s) (:cases s)
                          (fmt-ratio (:baseline-geomean s))
                          (fmt-ratio (:shadow-geomean s))
                          (if (:shadow-parity s) (format "%d/%d" (:shadow-parity s) (:cases s)) "-")
                          (str/join ", " (for [[k v] (sort-by key (:counts s))] (str (name k) "=" v))))))

    (when (seq sizes)
      (.append sb "\n## Bundle sizes (bytes)\n\n")
      (.append sb "| suite | build | candidate raw | candidate gzip | candidate brotli | shadow raw | shadow gzip | shadow brotli |\n")
      (.append sb "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |\n")
      (doseq [[suite-id s-map] (sort-by key sizes)
              build-k (sort (distinct (concat (keys (:candidate s-map)) (keys (:shadow s-map)))))
              :let [c (get-in s-map [:candidate build-k])
                    sh (get-in s-map [:shadow build-k])]]
        (.append sb (format "| %s | %s | %s | %s | %s | %s | %s | %s |\n"
                            suite-id (name build-k)
                            (fmt-bytes (:raw c)) (fmt-bytes (:gzip c)) (fmt-bytes (:brotli c))
                            (fmt-bytes (:raw sh)) (fmt-bytes (:gzip sh)) (fmt-bytes (:brotli sh))))))

    (doseq [g groups]
      (.append sb (format "\n## %s\n\n" (:id g)))
      (.append sb (str "| case | light ns/op |"
                       (when has-base? " baseline ns/op | vs base |")
                       (when has-shadow? " shadow ns/op | light/shadow |")
                       " status |\n"))
      (.append sb (str "| --- | ---: |"
                       (when has-base? " ---: | ---: |")
                       (when has-shadow? " ---: | ---: |")
                       " --- |\n"))
      (doseq [r (:rows g)
              :let [m (get-in r [:initial :medians])
                    rs (get-in r [:initial :ratios])]]
        (.append sb (str "| " (:case r) " | " (fmt-ns (:candidate m)) " |"
                         (when has-base?
                           (str " " (fmt-ns (:baseline m)) " | " (fmt-ratio (:baseline rs)) " |"))
                         (when has-shadow?
                           (str " " (fmt-ns (:shadow m)) " | " (fmt-ratio (:shadow rs)) " |"))
                         " " (name (:status r)) " |\n"))))

    (when-let [inst (get instrumentation "persistent-edits")]
      (.append sb "\n## persistent-edits instrumentation (untimed)\n\n")
      (.append sb "| case | light B/op | shadow B/op | slices | amap | hmap | trie | vec | trans |\n")
      (.append sb "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n")
      (doseq [[c a] (sort-by key (:alloc inst))
              :let [cp (get-in inst [:copies c])]]
        (.append sb (format "| %s | %.0f | %s | %.2f | %.2f | %.2f | %.2f | %.2f | %.2f |\n"
                            c (double (:light a))
                            (if (:shadow a) (format "%.0f" (double (:shadow a))) "-")
                            (double (:slices cp)) (double (:amap-cells cp))
                            (double (:hmap-cells cp)) (double (:trie-nodes cp))
                            (double (:vec-cells cp)) (double (:transients cp))))))
    (str sb)))

;; ---------------------------------------------------------------------------
;; Execution orchestration

(defn active-roles [{:keys [baseline-bin skip-shadow]}]
  (cond-> []
    baseline-bin (conj :baseline)
    true (conj :candidate)
    (not skip-shadow) (conj :shadow)))

(defn run-plan!
  [opts manifest plan static-baseline record!]
  (let [budgets (policy/validate-budgets! (or (:budgets manifest) policy/default-budgets))
        accept (policy/exceptions manifest {:valid-row-ids (suites/all-row-ids manifest)})
        roles (active-roles opts)
        groups (atom [])
        sizes (atom {})
        instrumentation (atom {})]
    (doseq [[idx {:keys [suite id cases all?]}] (map-indexed vector plan)]
      (let [artifacts (suites/prepare-suite! suite opts)
            _ (when (:sizes artifacts) (swap! sizes assoc id (:sizes artifacts)))
            job {:id id
                 :roles roles
                 :cases cases
                 :rounds (:runs opts)
                 :static-baseline (get static-baseline suite)
                 :budgets budgets
                 :gate? (:gate opts)
                 :measure (fn [role req-cases]
                            (let [r (suites/measure-suite-role!
                                     suite role req-cases opts artifacts
                                     :all? (and all? (= req-cases cases)))]
                              r))}
            group (policy/evaluate! job accept idx)]
        (doseq [row (:rows group)] (print-row! row))
        (flush)
        (swap! groups conj group)
        (when (and (:instrument opts) (= suite :persistent-edits))
          (let [timed-cks (into {} (map (juxt :case :checksum) (:rows group)))
                inst (suites/run-instrumentation! cases opts timed-cks :all? all?)]
            (swap! instrumentation assoc id inst)))
        (record! {:groups @groups
                  :sizes @sizes
                  :instrumentation @instrumentation})))
    (validate-coverage! plan @groups)
    (let [rows (mapcat :rows @groups)
          counts (frequencies (map :status rows))
          code (policy/exit-code @groups (:gate opts))
          status (if (= code policy/exit-regression) :fail :pass)]
      (println (format "Runtime-micro %s - %d rows %s"
                       (name status) (count rows) (pr-str counts)))
      (record! {:status status :counts counts})
      code)))

(defn execute! [opts manifest plan]
  (let [out-prefix (or (:out opts)
                       (str (fs/path support-dir "out" (name (:mode opts)))))
        edn-file (str out-prefix ".edn")
        md-file (str out-prefix ".md")
        static-baseline (when-let [bf (:baseline opts)]
                          (policy/ensure! (fs/exists? bf)
                                          (str "Baseline EDN not found: " bf)
                                          {:baseline bf})
                          (let [b (extract-static-baseline (edn/read-string (slurp bf)))]
                            (validate-static-baseline-coverage! b plan)
                            b))
        light-bin (build/resolve-light-binary opts)
        baseline-bin (build/resolve-baseline-binary opts)
        run-opts (assoc opts :light-bin light-bin :baseline-bin baseline-bin)
        env (build/environment-metadata run-opts)
        report (atom {:schema-version 1
                      :status :running
                      :mode (:mode opts)
                      :options (dissoc opts :light :baseline-bin)
                      :environment env
                      :budgets (or (:budgets manifest) policy/default-budgets)
                      :plan (mapv #(select-keys % [:id :cases :all?]) plan)
                      :groups []
                      :sizes {}
                      :instrumentation {}})
        record! (fn [data]
                  (let [next-report (swap! report merge data)]
                    (policy/atomic-write-edn! edn-file next-report)
                    next-report))]
    (record! {})
    (try
      (let [code (run-plan! run-opts manifest plan static-baseline record!)
            md (render-markdown @report)]
        (policy/atomic-spit! md-file md)
        (println "Wrote" edn-file "and" md-file)
        code)
      (catch Exception e
        (record! {:status :error :error (ex-message e) :details (pr-str (ex-data e))})
        (throw e)))))

(defn exclusive-run! [opts manifest plan]
  (let [lock-path (fs/path (System/getProperty "java.io.tmpdir")
                           (str "light-cljs-runtime-micro-" (System/getProperty "user.name") ".lock"))]
    (policy/with-lock! lock-path #(execute! opts manifest plan))))

(defn print-list! [manifest plan]
  (let [total (reduce + 0 (map (comp count :cases) plan))]
    (doseq [{:keys [suite id cases]} plan
            :let [desc (get-in manifest [:suites suite :description])]]
      (println (format "%s (%d): %s" id (count cases) desc))
      (println (str "  " (str/join ", " cases))))
    (println (format "Total: %d cases across %d suite(s)" total (count plan)))))

(defn -main [args]
  (try
    (let [opts (parse-options args)]
      (if (:help opts)
        (do (println usage) policy/exit-pass)
        (let [manifest (suites/load-manifest)
              _ (policy/exceptions manifest {:valid-row-ids (suites/all-row-ids manifest)})
              plan (suites/select-plan manifest opts)]
          (cond
            (:list opts)
            (do (print-list! manifest plan) policy/exit-pass)

            (:profile opts)
            (let [light-bin (build/resolve-light-binary opts)
                  {:keys [suite cases]} (first plan)]
              (suites/profile-op! suite (first cases) (assoc opts :light-bin light-bin))
              policy/exit-pass)

            :else
            (exclusive-run! opts manifest plan)))))
    (catch Exception e
      (binding [*out* *err*]
        (println "Runtime-micro error:" (ex-message e) (pr-str (ex-data e))))
      policy/exit-error)))

(when (= (fs/absolutize *file*)
         (some-> (System/getProperty "babashka.file") fs/absolutize))
  (System/exit (-main *command-line-args*)))
