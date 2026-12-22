#!/usr/bin/env bb
;; Repeatable Node benchmark for persistent collection edits: short and long
;; chains vs handwritten variadics, transients, and shadow-cljs.
;;
;; Records:
;;   1. Compressed bundle bytes (raw, gzip -9, brotli -q 11) for :bench and :no-edits
;;   2. Fresh Node startup + module init latency (ms)
;;   3. Steady-state throughput (ns/op) with zero instrumentation in timed runs
;;   4. Separate instrumentation pass:
;;      - V8 nursery allocation proxy (bytes/op) on unmodified :advanced outputs
;;      - Structural copy counts/op on a separate instrumented :profile copy
;;
;; Usage:
;;   bb benchmarks/persistent-edits/run.bb [--light BIN] [--cases A,B]
;;       [--runs 5] [--rounds 5] [--startup-runs 9] [--scale 1.0]
;;       [--skip-shadow] [--skip-instrumentation]
;;       [--out PREFIX] [--baseline FILE.edn]
(require '[babashka.fs :as fs]
         '[babashka.process :as process]
         '[clojure.pprint :as pprint]
         '[clojure.string :as str])

(def here (fs/parent (fs/absolutize *file*)))
(def repo (fs/parent (fs/parent here)))

(load-file (str (fs/path repo "benchmarks/generated-project/compare.bb")))
(alias 'compare 'generated-project.compare)

(def usage
  (str/join
   "\n"
   ["Usage: bb benchmarks/persistent-edits/run.bb [options]"
    "  --light BINARY          light-cljs binary (LIGHT_CLJS_BINARY, else target/release/light-cljs)"
    "  --light-commit SHA      the commit the binary was built from"
    "  --cases A,B,...         only these cases (all); prefixes match up to a hyphen"
    "  --runs N                timed Node processes per compiler, alternated (5)"
    "  --rounds N              timed rounds per case in a process (5)"
    "  --startup-runs N        fresh Node startup runs per compiler, alternated (9)"
    "  --scale X               multiply iteration counts by X (1.0)"
    "  --skip-shadow           build and run light-cljs only"
    "  --skip-instrumentation  skip separate allocation and copy-count passes"
    "  --out PREFIX            write PREFIX.edn and PREFIX.md (out/persistent-edits-result)"
    "  --baseline FILE         compare against an earlier result EDN"]))

(def defaults
  {:runs 5
   :rounds 5
   :startup-runs 9
   :scale 1.0
   :seed 7
   :skip-shadow false
   :skip-instrumentation false})

(defn- positive [parse what]
  (fn [text]
    (let [n (some-> text parse)]
      (if (and n (pos? n)) n (throw (ex-info (str "Expected " what ", got " (pr-str text)) {}))))))

(def ^:private absolute #(str (fs/absolutize %)))

(def value-options
  {"--light" [:light absolute]
   "--light-commit" [:light-commit identity]
   "--cases" [:cases #(vec (remove str/blank? (str/split % #",")))]
   "--runs" [:runs (positive parse-long "a positive integer")]
   "--rounds" [:rounds (positive parse-long "a positive integer")]
   "--startup-runs" [:startup-runs (positive parse-long "a positive integer")]
   "--scale" [:scale (positive parse-double "a positive number")]
   "--out" [:out absolute]
   "--baseline" [:baseline absolute]})

(def flag-options
  {"--skip-shadow" :skip-shadow
   "--skip-instrumentation" :skip-instrumentation})

(defn parse-options [args]
  (loop [[arg & more] args options defaults]
    (cond
      (nil? arg) options
      (#{"-h" "--help"} arg) (do (println usage) (System/exit 0))
      (flag-options arg) (recur more (assoc options (flag-options arg) true))
      (value-options arg) (let [[k parse] (value-options arg)]
                            (when (nil? (first more))
                              (throw (ex-info (str arg " needs a value\n" usage) {})))
                            (recur (rest more) (assoc options k (parse (first more)))))
      :else (throw (ex-info (str "Unknown argument " arg "\n" usage) {})))))

(defn light-binary [options]
  (let [binary (or (:light options) (System/getenv "LIGHT_CLJS_BINARY")
                   (str (fs/path repo "target/release/light-cljs")))]
    (when-not (fs/executable? binary)
      (throw (ex-info (str "No light-cljs binary at " binary "; build one or pass --light") {})))
    (absolute binary)))

(def harness-source (fs/path here "src/persistent_edits/main.cljs"))

(defn all-cases
  "The benchmark case names in `benches` order."
  []
  (vec (keep #(second (re-find #"^\s+\[\[?\"([^\"]+)\"\s+b-" %))
             (str/split-lines (slurp (str harness-source))))))

(defn selected-cases
  "Selects exact case names or hyphen-delimited prefixes in harness order."
  [options]
  (let [known (all-cases)
        asked (:cases options)
        matches (fn [name]
                  (if (some #{name} known)
                    [name]
                    (filter #(str/starts-with? % (str name "-")) known)))
        unknown (remove (comp seq matches) asked)
        selected (if asked (set (mapcat matches asked)) (set known))]
    (when (and asked (empty? asked))
      (throw (ex-info "--cases names no case" {})))
    (when (seq unknown)
      (throw (ex-info (str "Unknown cases " (str/join ", " unknown)
                           "; known: " (str/join ", " known)) {})))
    (filterv selected known)))

;; Shell & build helpers

(defn sh!
  [opts & cmd]
  (let [r (apply process/sh (merge {:dir (str here)} opts) (map str cmd))]
    (when-not (zero? (:exit r))
      (let [err (str (:err r) (:out r))]
        (throw (ex-info (str "Failed: " (str/join " " cmd) "\n"
                             (subs err (max 0 (- (count err) 3000)))) {}))))
    (:out r)))

(defn sh-bytes!
  [opts & cmd]
  (let [r (apply process/sh (merge {:dir (str here) :out :bytes} opts) (map str cmd))]
    (when-not (zero? (:exit r))
      (throw (ex-info (str "Failed: " (str/join " " cmd) "\n" (:err r)) {})))
    (:out r)))

(defn bundle-sizes
  "Raw, gzip -9, and brotli -q 11 byte counts for `js-file`."
  [js-file]
  (let [p (str js-file)
        raw (fs/size p)
        gz (alength ^bytes (sh-bytes! {} "gzip" "-9" "-c" p))
        br (alength ^bytes (sh-bytes! {} "brotli" "-q" "11" "-c" p))]
    {:raw raw :gzip gz :brotli br}))

(defn build-all! [light {:keys [skip-shadow skip-instrumentation]}]
  (doseq [d ["out/light" "out/light-profile" "out/light-no-edits" "out/light-instrumented"]]
    (fs/delete-tree (fs/path here d)))
  (when-not skip-shadow
    (doseq [f ["out/shadow.js" "out/shadow-no-edits.js"]]
      (fs/delete-if-exists (fs/path here f))))

  (compare/log "light-cljs release bench")
  (sh! {} light "release" "bench")
  (spit (str (fs/path here "out/light/package.json")) "{\"type\":\"module\"}\n")

  (compare/log "light-cljs release no-edits")
  (sh! {} light "release" "no-edits")
  (spit (str (fs/path here "out/light-no-edits/package.json")) "{\"type\":\"module\"}\n")

  (when-not skip-instrumentation
    (compare/log "light-cljs release profile")
    (sh! {} light "release" "profile")
    (spit (str (fs/path here "out/light-profile/package.json")) "{\"type\":\"module\"}\n"))

  (when-not skip-shadow
    (let [scmd (compare/default-shadow-cmd (str here))]
      (compare/log "shadow-cljs release bench")
      (apply sh! {} (concat scmd ["release" "bench"]))
      (compare/log "shadow-cljs release no-edits")
      (apply sh! {} (concat scmd ["release" "no-edits"])))))

(defn measure-sizes [{:keys [skip-shadow]}]
  (let [light-bench (bundle-sizes (fs/path here "out/light/persistent-edits.main.js"))
        light-no-edits (bundle-sizes (fs/path here "out/light-no-edits/persistent-edits.no-edits.js"))]
    (cond-> {:light {:bench light-bench :no-edits light-no-edits}}
      (not skip-shadow)
      (assoc :shadow {:bench (bundle-sizes (fs/path here "out/shadow.js"))
                      :no-edits (bundle-sizes (fs/path here "out/shadow-no-edits.js"))}))))

;; Startup measurement

(defn run-startup-once [tool]
  (let [script (if (= tool :light) "run-light.mjs" "out/shadow.js")
        t0 (System/nanoTime)
        out (sh! {} "node" script "startup")
        ms (/ (- (System/nanoTime) t0) 1e6)
        line (first (filter #(str/starts-with? % "startup\t") (str/split-lines out)))
        checksum (some-> line (str/split #"\t") second)]
    (when-not checksum
      (throw (ex-info (str (name tool) " startup printed no checksum: " out) {})))
    {:tool tool :ms ms :checksum checksum}))

(defn measure-startup [{:keys [startup-runs skip-shadow]}]
  (let [tools (if skip-shadow [:light] [:light :shadow])
        runs (vec (for [r (range startup-runs)
                        tool (if (or skip-shadow (even? r)) tools (reverse tools))]
                    (run-startup-once tool)))
        checks (set (map :checksum runs))]
    (when (< 1 (count checks))
      (throw (ex-info (str "Startup checksums differ: " (pr-str runs)) {})))
    (let [of-tool (fn [t] (compare/spread (keep #(when (= t (:tool %)) (:ms %)) runs)))
          light (of-tool :light)
          shadow (when-not skip-shadow (of-tool :shadow))]
      {:checksum (first checks)
       :light light
       :shadow shadow
       :ratio (when (and shadow (pos? (:median shadow)))
                (/ (:median light) (:median shadow)))
       :runs runs})))

;; Throughput timing (zero instrumentation)

(defn parse-time-rows [out]
  (into {}
        (for [line (str/split-lines out)
              :let [[op ns-per-op checksum] (str/split line #"\t")]
              :when checksum]
          [op {:ns-per-op (parse-double ns-per-op) :checksum checksum}])))

(defn run-time-once [tool {:keys [seed rounds scale]} cases all?]
  (let [load (compare/load-average)
        script (if (= tool :light) "run-light.mjs" "out/shadow.js")
        out (sh! {} "node" script "time" seed rounds
                 (if all? "all" (str/join "," cases)) scale)
        rows (parse-time-rows out)
        missing (remove rows cases)]
    (when (seq missing)
      (throw (ex-info (str (name tool) " missed cases: " (str/join ", " missing)) {:out out})))
    {:tool tool :load load :rows rows}))

(defn check-checksums! [runs cases]
  (doseq [c cases
          :let [seen (map (fn [r] [(:tool r) (get-in r [:rows c :checksum])]) runs)]]
    (when (< 1 (count (set (map second seen))))
      (throw (ex-info (str "Checksums of " c " differ: " (pr-str seen)) {})))))

(defn summarize-timing [runs cases skip-shadow]
  (into {}
        (for [c cases
              :let [of-tool (fn [t] (keep #(when (= t (:tool %)) (get-in % [:rows c :ns-per-op])) runs))
                    light (compare/spread (of-tool :light))
                    shadow (when-not skip-shadow (compare/spread (of-tool :shadow)))]]
          [c {:light light
              :shadow shadow
              :ratio (when (and shadow (pos? (:median shadow)))
                       (/ (:median light) (:median shadow)))
              :checksum (get-in (first runs) [:rows c :checksum])}])))

;; Separate instrumentation passes (never part of timed runs)

(defn parse-alloc-rows [out]
  (into {}
        (for [line (str/split-lines out)
              :let [[op bytes batch checksum] (str/split line #"\t")]
              :when checksum]
          [op {:bytes-per-op (parse-double bytes)
               :batch (parse-long batch)
               :checksum checksum}])))

(defn parse-copy-rows [out]
  (into {}
        (for [line (str/split-lines out)
              :let [[op slices amap hmap trie vec-c trans checksum] (str/split line #"\t")]
              :when checksum]
          [op {:slices (parse-double slices)
               :amap-cells (parse-double amap)
               :hmap-cells (parse-double hmap)
               :trie-nodes (parse-double trie)
               :vec-cells (parse-double vec-c)
               :transients (parse-double trans)
               :checksum checksum}])))

(defn measure-instrumentation [{:keys [seed skip-shadow]} cases all?]
  (let [ops-arg (if all? "all" (str/join "," cases))
        light-mod (str (fs/path here "out/light/persistent-edits.main.js"))
        shadow-mod (str (fs/path here "out/shadow.js"))
        profile-mod (str (fs/path here "out/light-profile/persistent-edits.main.js"))
        inst-dir (str (fs/path here "out/light-instrumented"))
        _ (compare/log "instrumentation: V8 alloc proxy (light)")
        light-alloc (parse-alloc-rows
                     (sh! {} "node" "--expose-gc" "--min-semi-space-size=64" "--max-semi-space-size=64"
                          "measure-alloc.mjs" "light" light-mod seed ops-arg))
        shadow-alloc (when-not skip-shadow
                       (compare/log "instrumentation: V8 alloc proxy (shadow)")
                       (parse-alloc-rows
                        (sh! {} "node" "--expose-gc" "--min-semi-space-size=64" "--max-semi-space-size=64"
                             "measure-alloc.mjs" "shadow" shadow-mod seed ops-arg)))
        _ (compare/log "instrumentation: structural copy counts (light :profile)")
        light-copies (parse-copy-rows
                      (sh! {} "node" "measure-copies.mjs" profile-mod inst-dir seed ops-arg))]
    ;; Verify every instrumentation pass agrees on checksums for each case.
    (doseq [c cases
            :let [checks (cond-> [(get-in light-alloc [c :checksum])
                                  (get-in light-copies [c :checksum])]
                           shadow-alloc (conj (get-in shadow-alloc [c :checksum])))]]
      (when (or (some nil? checks) (< 1 (count (set checks))))
        (throw (ex-info (str "Instrumentation checksum mismatch for " c ": " (pr-str checks)) {}))))
    {:alloc (into {} (for [c cases]
                       [c {:light (get-in light-alloc [c :bytes-per-op])
                           :shadow (when shadow-alloc (get-in shadow-alloc [c :bytes-per-op]))
                           :batch (get-in light-alloc [c :batch])}]))
     :copies light-copies}))

;; Formatting & report

(defn ns-text [x]
  (if (nil? x)
    "-"
    (let [x (double x)]
      (cond (< x 10) (format "%.2f" x)
            (< x 1000) (format "%.1f" x)
            :else (format "%,.0f" x)))))

(defn ms-text [x]
  (if (nil? x) "-" (format "%.1f" (double x))))

(defn range-text [s fmt]
  (if s (str (fmt (:min s)) "-" (fmt (:max s))) "-"))

(defn ratio-text [r]
  (if r (format "%.2f" (double r)) "-"))

(defn pct-delta [after before]
  (if (and after before (pos? (double before)))
    (format "%+d%%" (Math/round (* 100.0 (- (/ (double after) (double before)) 1.0))))
    "-"))

(defn bytes-table [sizes baseline-sizes skip-shadow]
  (let [rows (for [[build label] [[:bench "bench (`:advanced`)"]
                                  [:no-edits "no-edits canary (`:advanced`)"]]
                   :let [l (get-in sizes [:light build])
                         s (get-in sizes [:shadow build])
                         bl (get-in baseline-sizes [:light build])]]
               (str "| " label
                    " | " (format "%,d" (:raw l))
                    " | " (format "%,d" (:gzip l))
                    " | " (format "%,d" (:brotli l))
                    (when-not skip-shadow
                      (str " | " (format "%,d" (:raw s))
                           " | " (format "%,d" (:gzip s))
                           " | " (format "%,d" (:brotli s))))
                    (when baseline-sizes
                      (str " | " (pct-delta (:gzip l) (:gzip bl))
                           " | " (pct-delta (:brotli l) (:brotli bl))))
                    " |"))]
    (concat
     [(str "| build | light raw | light gzip | light brotli |"
           (when-not skip-shadow " shadow raw | shadow gzip | shadow brotli |")
           (when baseline-sizes " gzip vs base | brotli vs base |"))
      (str "| --- | ---: | ---: | ---: |"
           (when-not skip-shadow " ---: | ---: | ---: |")
           (when baseline-sizes " ---: | ---: |"))]
     rows)))

(defn startup-table [startup baseline-startup skip-shadow]
  (let [l (:light startup)
        s (:shadow startup)
        bl (:light baseline-startup)]
    [(str "| metric | light ms | light range |"
          (when-not skip-shadow " shadow ms | shadow range | light/shadow |")
          (when baseline-startup " light before | change |"))
     (str "| --- | ---: | ---: |"
          (when-not skip-shadow " ---: | ---: | ---: |")
          (when baseline-startup " ---: | ---: |"))
     (str "| Node startup + module init | " (ms-text (:median l)) " | " (range-text l ms-text) " |"
          (when-not skip-shadow
            (str " " (ms-text (:median s)) " | " (range-text s ms-text) " | " (ratio-text (:ratio startup)) " |"))
          (when baseline-startup
            (str " " (ms-text (:median bl)) " | " (pct-delta (:median l) (:median bl)) " |")))]))

(defn timing-table [summary cases baseline-summary skip-shadow]
  (concat
   [(str "| case | light ns/op | light range |"
         (when-not skip-shadow " shadow ns/op | shadow range | light/shadow |")
         (when baseline-summary " light before | change |"))
    (str "| --- | ---: | ---: |"
         (when-not skip-shadow " ---: | ---: | ---: |")
         (when baseline-summary " ---: | ---: |"))]
   (for [c cases
         :let [{:keys [light shadow ratio]} (summary c)
               b (get-in baseline-summary [c :light :median])]]
     (str "| " c " | " (ns-text (:median light)) " | " (range-text light ns-text) " |"
          (when-not skip-shadow
            (str " " (ns-text (:median shadow)) " | " (range-text shadow ns-text) " | " (ratio-text ratio) " |"))
          (when baseline-summary
            (str " " (ns-text b) " | " (pct-delta (:median light) b) " |"))))))

(defn instrumentation-table [inst cases baseline-inst skip-shadow]
  (let [{:keys [alloc copies]} inst
        base-alloc (:alloc baseline-inst)]
    (concat
     [(str "| case | light B/op |"
           (when-not skip-shadow " shadow B/op | B ratio |")
           " slices | amap | hmap | trie | vec | trans |"
           (when base-alloc " B/op before | B change |"))
      (str "| --- | ---: |"
           (when-not skip-shadow " ---: | ---: |")
           " ---: | ---: | ---: | ---: | ---: | ---: |"
           (when base-alloc " ---: | ---: |"))]
     (for [c cases
           :let [a (alloc c)
                 cp (copies c)
                 la (:light a)
                 sa (:shadow a)
                 ba (get-in base-alloc [c :light])]]
       (str "| " c " | " (format "%.0f" (double la)) " |"
            (when-not skip-shadow
              (str " " (format "%.0f" (double sa)) " | "
                   (ratio-text (when (pos? (double sa)) (/ (double la) (double sa)))) " |"))
            (format " %.2f | %.2f | %.2f | %.2f | %.2f | %.2f |"
                    (double (:slices cp))
                    (double (:amap-cells cp))
                    (double (:hmap-cells cp))
                    (double (:trie-nodes cp))
                    (double (:vec-cells cp))
                    (double (:transients cp)))
            (when base-alloc
              (str " " (if ba (format "%.0f" (double ba)) "-") " | " (pct-delta la ba) " |")))))))

(defn render-report
  [{:keys [options environment sizes startup timing-runs summary instrumentation cases baseline-file baseline]}]
  (let [skip-shadow (:skip-shadow options)
        loads (map (comp first :load) timing-runs)
        top (apply max loads)
        env-line (#'compare/environment-line environment)]
    (str/join
     "\n"
     (concat
      ["# Persistent collection edit baselines"
       ""
       env-line
       (str "- Options: `--runs " (:runs options) " --rounds " (:rounds options)
            " --startup-runs " (:startup-runs options) " --scale " (:scale options) "`"
            (when skip-shadow " (`--skip-shadow`)")
            (when (:skip-instrumentation options) " (`--skip-instrumentation`)"))
       (str "- Load average before timed runs: "
            (format "%.2f-%.2f" (double (apply min loads)) (double top))
            (when (> top 2.0) " (unreserved)"))
       "- Every timed, startup, and instrumented run verified identical observable checksums."
       (when baseline-file
         (str "- Compared against baseline `" baseline-file "`"
              (when-let [c (get-in baseline [:environment :light-cljs :commit])]
                (str " (light-cljs `" c "`)"))))
       ""
       "## Compressed bundle bytes"
       ""]
      (bytes-table sizes (:sizes baseline) skip-shadow)
      [""
       "## Startup latency (fresh Node process)"
       ""]
      (startup-table startup (:startup baseline) skip-shadow)
      [""
       "## Steady-state throughput (uninstrumented timed runs)"
       ""]
      (timing-table summary cases (:summary baseline) skip-shadow)
      (when instrumentation
        (concat
         [""
          "## Allocation proxy and structural copy counts (separate un-timed passes)"
          ""
          "V8 `B/op` uses `node --expose-gc --min-semi-space-size=64 --max-semi-space-size=64` with finite-difference `(alloc(2K) - alloc(K)) / K` and 0-GC verification on unmodified `:advanced` bundles. Structural counts (`slices`, `amap`, `hmap`, `trie`, `vec`, `trans`) come from a separate instrumented copy of light-cljs `:profile` (`--pseudo-names`)."
          ""]
         (instrumentation-table instrumentation cases (:instrumentation baseline) skip-shadow)))
      [""]))))

(defn main [args]
  (let [options (parse-options args)
        light (light-binary options)
        cases (selected-cases options)
        all? (nil? (:cases options))
        baseline (some-> (:baseline options) compare/read-edn)
        environment (compare/environment (assoc options :light light)
                                         (compare/find-version (compare/read-edn (fs/file here "deps.edn"))))
        _ (build-all! light options)
        sizes (measure-sizes options)
        _ (compare/log "measuring startup")
        startup (measure-startup options)
        tools (if (:skip-shadow options) [:light] [:light :shadow])
        timing-runs (vec (for [r (range (:runs options))
                               tool (if (or (:skip-shadow options) (even? r)) tools (reverse tools))]
                           (let [res (run-time-once tool options cases all?)]
                             (compare/log "run" (inc r) "of" (:runs options) (name tool)
                                          "load" (first (:load res)))
                             res)))
        _ (check-checksums! timing-runs cases)
        summary (summarize-timing timing-runs cases (:skip-shadow options))
        instrumentation (when-not (:skip-instrumentation options)
                          (measure-instrumentation options cases all?))
        prefix (or (:out options) (str (fs/path here "out/persistent-edits-result")))
        payload {:environment environment
                 :options (dissoc options :light)
                 :cases cases
                 :sizes sizes
                 :startup (dissoc startup :runs)
                 :runs timing-runs
                 :summary summary
                 :instrumentation instrumentation}
        report (render-report {:options options
                               :environment environment
                               :sizes sizes
                               :startup startup
                               :timing-runs timing-runs
                               :summary summary
                               :instrumentation instrumentation
                               :cases cases
                               :baseline-file (:baseline options)
                               :baseline baseline})]
    (fs/create-dirs (fs/parent prefix))
    (spit (str prefix ".edn") (with-out-str (pprint/pprint payload)))
    (spit (str prefix ".md") report)
    (println report)
    (println "Wrote" (str prefix ".edn") "and" (str prefix ".md"))))

(when (= (fs/absolutize *file*)
         (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
