#!/usr/bin/env bb
;; Unified comparison suite runner for Athens Research, Logseq, and Calva.
;;
;; Subcommands:
;;   bb benchmarks/oss-apps/compare.bb stage [athens logseq calva] --cache DIR --work DIR [--fetch]
;;   bb benchmarks/oss-apps/compare.bb check [athens logseq calva] --work DIR --light BIN [--mode release|dev|both] [--skip-tests]
;;   bb benchmarks/oss-apps/compare.bb run   [athens logseq calva] --work DIR --light BIN --out DIR [options]
(ns benchmarks.oss-apps.compare
  (:require [babashka.fs :as fs]
            [babashka.process :as process]
            [clojure.pprint :as pprint]
            [clojure.string :as str]))

(def here (fs/parent (fs/canonicalize *file*)))
(load-file (str (fs/path here "common.bb")))
(require '[benchmarks.oss-apps.common :as c])

(def known-apps ["athens" "logseq" "calva"])
(def known-app-set (set known-apps))

(def usage
  (str/join
   "\n"
   ["Usage:"
    "  bb benchmarks/oss-apps/compare.bb stage [APPS...] --cache DIR --work DIR [--fetch]"
    "  bb benchmarks/oss-apps/compare.bb check [APPS...] --work DIR --light BIN [--mode release|dev|both] [--skip-tests]"
    "  bb benchmarks/oss-apps/compare.bb run   [APPS...] --work DIR --light BIN --out DIR [options]"
    ""
    "APPS: subset of athens, logseq, calva (defaults to all three)."
    ""
    "Options for run:"
    "  --runs N           rounds per scenario (3)"
    "  --jobs N           parallelism for both compilers (--jobs N / -J-XX:ActiveProcessorCount=N)"
    "  --mode M           release, dev, or both (release)"
    "  --max-load L       wait until 1-minute load average <= L (2.0)"
    "  --load-wait S      max seconds to wait for load gate (900)"
    "  --max-repeats N    max repeats when a build starts above --max-load (3)"
    "  --warm-jvm N       run N shadow-cljs builds in one resident JVM (0)"
    "  --stats            pass --stats to every light-cljs build and store counters"
    "  --light-only       run only light-cljs"
    "  --shadow-only      run only shadow-cljs"
    "  --skip-unchanged   skip timed warm unchanged scenario (still primes cache before leaf)"
    "  --skip-leaf        skip real-code leaf edit scenario"
    "  --verify-tests     run :test-build and :test-cmd outside timings for apps that define one"]))

(defn- num-opt [parse pred what]
  (fn [s]
    (let [v (some-> s parse)]
      (if (and v (pred v)) v (throw (ex-info (str "Expected " what ", got " (pr-str s)) {}))))))

(def abs-str #(str (fs/absolutize %)))

(def value-opts
  {"--cache" [:cache abs-str]
   "--work" [:work abs-str]
   "--light" [:light abs-str]
   "--out" [:out abs-str]
   "--mode" [:mode (fn [s]
                     (if (#{"release" "dev" "both"} s)
                       (keyword s)
                       (throw (ex-info (str "Invalid --mode: " s) {}))))]
   "--runs" [:runs (num-opt parse-long pos? "positive integer")]
   "--jobs" [:jobs (num-opt parse-long pos? "positive integer")]
   "--max-load" [:max-load (num-opt parse-double pos? "positive number")]
   "--load-wait" [:load-wait (num-opt parse-long (complement neg?) "non-negative integer")]
   "--max-repeats" [:max-repeats (num-opt parse-long (complement neg?) "non-negative integer")]
   "--warm-jvm" [:warm-jvm (num-opt parse-long (complement neg?) "non-negative integer")]})

(def flag-opts
  {"--fetch" :fetch
   "--skip-tests" :skip-tests
   "--stats" :stats
   "--light-only" :light-only
   "--shadow-only" :shadow-only
   "--skip-unchanged" :skip-unchanged
   "--skip-leaf" :skip-leaf
   "--verify-tests" :verify-tests})

(defn parse-args [args]
  (when-not (seq args) (throw (ex-info usage {})))
  (let [cmd (first args)]
    (when-not (#{"stage" "check" "run"} cmd)
      (throw (ex-info (str "Unknown subcommand: " cmd "\n\n" usage) {})))
    (loop [[a & more] (rest args)
           opts {:cmd cmd :apps [] :mode :release
                 :runs 3 :max-load 2.0 :load-wait 900 :max-repeats 3 :warm-jvm 0}]
      (cond
        (nil? a)
        (let [apps (if (seq (:apps opts)) (:apps opts) known-apps)]
          (doseq [app apps]
            (when-not (known-app-set app)
              (throw (ex-info (str "Unknown app: " app " (expected athens, logseq, or calva)") {}))))
          (when (and (:light-only opts) (:shadow-only opts))
            (throw (ex-info "Cannot pass both --light-only and --shadow-only" {})))
          (assoc opts :apps (vec apps)))

        (contains? flag-opts a)
        (recur more (assoc opts (flag-opts a) true))

        (contains? value-opts a)
        (let [[k parse] (value-opts a)]
          (when (nil? (first more))
            (throw (ex-info (str a " requires a value") {})))
          (recur (rest more) (assoc opts k (parse (first more)))))

        (str/starts-with? a "-")
        (throw (ex-info (str "Unknown option: " a "\n\n" usage) {}))

        :else
        (recur more (update opts :apps conj a))))))

(defn modes-for [mode]
  (case mode
    :release [:release]
    :dev [:dev]
    :both [:release :dev]))

(defn load-manifest [work app]
  (let [app-dir (fs/path work app)
        mpath (fs/path app-dir "manifest.edn")]
    (when-not (fs/regular-file? mpath)
      (throw (ex-info (str "Missing staged manifest for " app ": run stage first")
                      {:app app :manifest (str mpath)})))
    {:app app
     :app-dir app-dir
     :manifest (c/validate-manifest! (c/read-edn mpath) mpath)}))

(defn light-out-path [app-dir manifest mode]
  (let [l (:light manifest)]
    (fs/path app-dir (:dir l) (if (= mode :release) (:output-dir l) (:dev-output-dir l)))))

(defn shadow-out-path [app-dir manifest mode]
  (let [s (:shadow manifest)]
    (fs/path app-dir (:dir s) (if (= mode :release) (:output-path s) (:dev-output-path s)))))

(defn clean-light! [app-dir manifest mode clear-cache?]
  (let [l (:light manifest)
        ldir (fs/path app-dir (:dir l))]
    (fs/delete-tree (light-out-path app-dir manifest mode))
    (when clear-cache?
      (fs/delete-tree (fs/path ldir ".light-cljs")))))

(defn clean-shadow! [app-dir manifest mode clear-cache?]
  (let [s (:shadow manifest)
        sdir (fs/path app-dir (:dir s))]
    (fs/delete-tree (shadow-out-path app-dir manifest mode))
    (when clear-cache?
      (fs/delete-tree (fs/path sdir ".shadow-cljs")))))

(defn light-build-cmd [light-bin manifest mode {:keys [no-cache? stats? jobs]}]
  (let [l (:light manifest)
        sub (if (= mode :release) "release" "compile")]
    (cond-> [(str light-bin) sub (name (:build l))]
      jobs (conj "--jobs" (str jobs))
      no-cache? (conj "--no-cache")
      stats? (conj "--stats"))))

(defn shadow-base-cmd [manifest jobs]
  (let [cmd (vec (get-in manifest [:shadow :cmd]))]
    (if (and jobs (= "clojure" (first cmd)))
      (into ["clojure" (str "-J-XX:ActiveProcessorCount=" jobs)] (rest cmd))
      cmd)))

(defn shadow-build-cmd [manifest mode {:keys [jobs]}]
  (let [s (:shadow manifest)
        sub (if (= mode :release) "release" "compile")]
    (into (shadow-base-cmd manifest jobs) [sub (name (:build s))])))

(defn extract-test-summary [text]
  (or (some->> (str/split-lines (or text ""))
               (filter #(re-find #"Ran \d+ tests|failures, \d+ errors" %))
               seq
               (str/join " | "))
      (let [lines (remove str/blank? (str/split-lines (or text "")))]
        (last lines))))

(defn run-node-tests! [app-dir manifest light-bin {:keys [tools]}]
  (into {}
        (for [tool tools
              :let [cfg (get manifest tool)
                    tb (:test-build cfg)
                    tcmd (:test-cmd cfg)]
              :when (and tb tcmd)]
          (let [dir (fs/path app-dir (:dir cfg))
                bcmd (if (= tool :light)
                       [(str light-bin) "release" (name tb)]
                       (into (vec (:cmd cfg)) ["release" (name tb)]))]
            (c/log (str "[" (name (:app manifest)) "] building " (name tool) " :" (name tb)))
            (let [build-res (c/timed dir bcmd)
                  _ (c/log (str "[" (name (:app manifest)) "] running " (name tool) " tests: " (str/join " " tcmd)))
                  test-res (apply process/sh {:dir (str dir) :out :string :err :string} (map str tcmd))
                  combined (str (:out test-res) "\n" (:err test-res))]
              [tool {:build tb
                     :cmd tcmd
                     :build-wall-s (:wall-s build-res)
                     :exit (:exit test-res)
                     :ok? (zero? (:exit test-res))
                     :summary (extract-test-summary combined)
                     :output-tail (when-not (zero? (:exit test-res)) (c/tail combined 2000))}])))))

;; ---------------------------------------------------------------------------
;; Subcommand: stage

(defn cmd-stage [{:keys [apps cache work fetch]}]
  (when-not (and cache work)
    (throw (ex-info "stage requires --cache DIR and --work DIR" {})))
  (fs/create-dirs cache)
  (fs/create-dirs work)
  (doseq [app apps]
    (let [stage-script (fs/path here app "stage.bb")
          app-cache (fs/path cache app)
          app-dest (fs/path work app)]
      (when-not (fs/regular-file? stage-script)
        (throw (ex-info "Missing stage script" {:app app :path (str stage-script)})))
      (c/log (str "==> Staging " app " into " app-dest))
      (apply process/shell
             (cond-> ["bb" (str stage-script) (str app-cache) (str app-dest)]
               fetch (conj "--fetch")))
      (load-manifest work app)))
  (println "Staged apps:" (str/join ", " apps) "under" work))

;; ---------------------------------------------------------------------------
;; Subcommand: check (fast single-pass verification, no load gate)

(defn check-release-app! [{:keys [app app-dir manifest]} light-bin {:keys [jobs]}]
  (let [l (:light manifest)
        s (:shadow manifest)
        ldir (fs/path app-dir (:dir l))
        sdir (fs/path app-dir (:dir s))
        single? (boolean (get-in manifest [:fairness :single-bundle?]))
        l-leaf (fs/path ldir (:leaf-file l))
        s-leaf (fs/path sdir (:leaf-file s))
        check-single! (fn [tool out]
                        (when (and single? (not= 1 (:files out)))
                          (throw (ex-info (str app " " (name tool) " expected single-bundle (1 .js file), got " (:files out))
                                          {:app app :tool tool :output out}))))
        ;; light-cljs: clean -> populate -> warm unchanged -> real-code leaf edit
        _ (c/log (str "[" app "] light-cljs clean release"))
        _ (clean-light! app-dir manifest :release true)
        l-clean (c/timed ldir (light-build-cmd light-bin manifest :release {:no-cache? true :stats? true :jobs jobs}))
        l-clean-out (c/measure-js (light-out-path app-dir manifest :release) (:verify-js l))
        _ (check-single! :light l-clean-out)

        _ (c/log (str "[" app "] light-cljs populate cache"))
        _ (clean-light! app-dir manifest :release true)
        l-pop (c/timed ldir (light-build-cmd light-bin manifest :release {:no-cache? false :stats? true :jobs jobs}))
        l-pop-out (c/measure-js (light-out-path app-dir manifest :release) (:verify-js l))
        _ (check-single! :light l-pop-out)

        _ (c/log (str "[" app "] light-cljs warm unchanged"))
        l-warm (c/timed ldir (light-build-cmd light-bin manifest :release {:no-cache? false :stats? true :jobs jobs}))
        l-warm-out (c/measure-js (light-out-path app-dir manifest :release) (:verify-js l))
        _ (check-single! :light l-warm-out)
        _ (let [st (:stats l-warm)
                hits (get st "cache.hits" 0)
                misses (get st "cache.misses" 0)
                reused (get st "cache.output.reused" 0)]
            (when-not (and (zero? misses) (or (pos? reused) (pos? hits)))
              (throw (ex-info (str app " light-cljs warm build did not hit cache")
                              {:stats st})))
            (when-not (= (:sha256 l-pop-out) (:sha256 l-warm-out))
              (throw (ex-info (str app " light-cljs warm build changed output SHA-256")
                              {:populate (:sha256 l-pop-out) :warm (:sha256 l-warm-out)}))))

        _ (c/log (str "[" app "] light-cljs real-code leaf edit"))
        [l-leaf-res l-leaf-out]
        (c/with-restored l-leaf
          (fn [orig]
            (c/apply-leaf-edit! l-leaf orig (:leaf-edit l) 1)
            (let [r (c/timed ldir (light-build-cmd light-bin manifest :release {:no-cache? false :stats? true :jobs jobs}))
                  o (c/measure-js (light-out-path app-dir manifest :release) (:verify-js l))]
              [r o])))
        _ (check-single! :light l-leaf-out)
        _ (let [st (:stats l-leaf-res)
                hits (get st "cache.hits" 0)
                misses (get st "cache.misses" 0)]
            (when-not (and (pos? misses) (pos? hits))
              (throw (ex-info (str app " light-cljs leaf edit did not show incremental hit+miss")
                              {:stats st})))
            (when (= (:sha256 l-warm-out) (:sha256 l-leaf-out))
              (throw (ex-info (str app " light-cljs leaf edit did not change output SHA-256")
                              {:sha256 (:sha256 l-leaf-out)}))))

        ;; shadow-cljs: clean -> warm unchanged -> real-code leaf edit
        _ (c/log (str "[" app "] shadow-cljs clean release"))
        _ (clean-shadow! app-dir manifest :release true)
        s-clean (c/timed sdir (shadow-build-cmd manifest :release {:jobs jobs}))
        s-clean-out (c/measure-js (shadow-out-path app-dir manifest :release) (:verify-js s))
        _ (check-single! :shadow s-clean-out)

        _ (c/log (str "[" app "] shadow-cljs warm unchanged"))
        s-warm (c/timed sdir (shadow-build-cmd manifest :release {:jobs jobs}))
        s-warm-out (c/measure-js (shadow-out-path app-dir manifest :release) (:verify-js s))
        _ (check-single! :shadow s-warm-out)

        _ (c/log (str "[" app "] shadow-cljs real-code leaf edit"))
        [s-leaf-res s-leaf-out]
        (c/with-restored s-leaf
          (fn [orig]
            (c/apply-leaf-edit! s-leaf orig (:leaf-edit s) 1)
            (let [r (c/timed sdir (shadow-build-cmd manifest :release {:jobs jobs}))
                  o (c/measure-js (shadow-out-path app-dir manifest :release) (:verify-js s))]
              [r o])))
        _ (check-single! :shadow s-leaf-out)
        _ (when (= (:sha256 s-warm-out) (:sha256 s-leaf-out))
            (throw (ex-info (str app " shadow-cljs leaf edit did not change output SHA-256")
                            {:sha256 (:sha256 s-leaf-out)})))]
    {:light {:clean l-clean :clean-out l-clean-out
             :populate l-pop :warm l-warm :warm-out l-warm-out
             :leaf l-leaf-res :leaf-out l-leaf-out}
     :shadow {:clean s-clean :clean-out s-clean-out
              :warm s-warm :warm-out s-warm-out
              :leaf s-leaf-res :leaf-out s-leaf-out}}))

(defn check-dev-app! [{:keys [app app-dir manifest]} light-bin {:keys [jobs]}]
  (let [l (:light manifest)
        s (:shadow manifest)
        ldir (fs/path app-dir (:dir l))
        sdir (fs/path app-dir (:dir s))
        res (atom {})]
    (when (:dev-supported? l)
      (c/log (str "[" app "] light-cljs dev compile"))
      (clean-light! app-dir manifest :dev true)
      (let [r (c/timed ldir (light-build-cmd light-bin manifest :dev {:no-cache? true :stats? true :jobs jobs}))
            o (c/measure-js (light-out-path app-dir manifest :dev) :esm)]
        (swap! res assoc :light {:compile r :out o})))
    (when (:dev-supported? s)
      (c/log (str "[" app "] shadow-cljs dev compile"))
      (clean-shadow! app-dir manifest :dev true)
      (let [r (c/timed sdir (shadow-build-cmd manifest :dev {:jobs jobs}))
            o (c/measure-js (shadow-out-path app-dir manifest :dev) (:verify-js s))]
        (swap! res assoc :shadow {:compile r :out o})))
    @res))

(defn cmd-check [{:keys [apps work light mode skip-tests jobs]}]
  (when-not (and work light)
    (throw (ex-info "check requires --work DIR and --light BIN" {})))
  (when-not (and (fs/regular-file? light) (fs/executable? light))
    (throw (ex-info "Compiler binary not found or not executable" {:light light})))
  (let [modes (modes-for mode)
        results (mapv (fn [app]
                        (let [entry (load-manifest work app)
                              manifest (:manifest entry)
                              rel (when (some #{:release} modes)
                                    (check-release-app! entry light {:jobs jobs}))
                              dev (when (some #{:dev} modes)
                                    (check-dev-app! entry light {:jobs jobs}))
                              tests (when-not skip-tests
                                      (run-node-tests! (:app-dir entry) manifest light {:tools [:light :shadow]}))
                              tests-ok? (every? :ok? (vals tests))]
                          {:app app :manifest manifest :release rel :dev dev :tests tests :ok? tests-ok?}))
                      apps)]
    (println)
    (println "| App | Mode | Light clean / warm / leaf | Shadow clean / warm / leaf | Light leaf hits/misses | gzip -9 (light / shadow) | Leaf SHA changed | Node tests |")
    (println "| --- | --- | --- | --- | ---: | --- | --- | --- |")
    (doseq [{:keys [app manifest release dev tests]} results]
      (when release
        (let [l (:light release)
              s (:shadow release)
              lst (:stats (:leaf l))
              test-str (if (seq tests)
                         (str/join ", " (for [[t r] (sort-by key tests)]
                                          (str (name t) ": " (if (:ok? r) "PASS" "FAIL")
                                               (when (:summary r) (str " (" (:summary r) ")")))))
                         "n/a")]
          (println (str "| " (:name manifest)
                        " | release"
                        " | " (format "%.2fs / %.2fs / %.2fs"
                                      (:wall-s (:clean l)) (:wall-s (:warm l)) (:wall-s (:leaf l)))
                        " | " (format "%.2fs / %.2fs / %.2fs"
                                      (:wall-s (:clean s)) (:wall-s (:warm s)) (:wall-s (:leaf s)))
                        " | " (get lst "cache.hits" 0) " / " (get lst "cache.misses" 0)
                        " | " (format "%,d / %,d" (:gzip (:clean-out l)) (:gzip (:clean-out s)))
                        " | " (if (and (not= (:sha256 (:warm-out l)) (:sha256 (:leaf-out l)))
                                       (not= (:sha256 (:warm-out s)) (:sha256 (:leaf-out s))))
                                "PASS" "FAIL")
                        " | " test-str " |"))))
      (when dev
        (let [l (:light dev)
              s (:shadow dev)]
          (println (str "| " (:name manifest)
                        " | dev"
                        " | " (if l (format "%.2fs (%d files)" (:wall-s (:compile l)) (:files (:out l))) "n/a")
                        " | " (if s (format "%.2fs (%d files)" (:wall-s (:compile s)) (:files (:out s))) "n/a")
                        " | - | - | - | - |")))))
    (when (some (complement :ok?) results)
      (doseq [{:keys [app tests]} results
              [tool r] tests
              :when (not (:ok? r))]
        (binding [*out* *err*]
          (println (str "\nFAIL: " app " " (name tool) " :" (name (:build r)) " exit " (:exit r)))
          (when (:output-tail r) (println (:output-tail r)))))
      (System/exit 1))))

;; ---------------------------------------------------------------------------
;; Subcommand: run (alternating head-to-head rounds with load gate & reports)

(defn run-rounds! [options prepare! tools]
  (let [{:keys [runs max-load max-repeats]} options
        attempts (atom -1)
        kept (atom {})
        discarded (atom {})
        record! (fn [store samples]
                  (doseq [[tool sample] samples]
                    (swap! store update tool (fnil conj []) sample)))]
    (doseq [round (range runs)
            :let [order (if (even? round) tools (vec (rseq tools)))]]
      (loop [rep 0]
        (prepare! (swap! attempts inc))
        (let [samples (vec (for [[pos {:keys [tool dir cmd before]}] (map-indexed vector order)]
                             (do
                               (when before (before))
                               (let [load (c/await-load options)
                                     res (c/timed dir cmd)
                                     sample (cond-> {:load load :round round :position pos
                                                     :wall-s (:wall-s res) :user-s (:user-s res)
                                                     :system-s (:system-s res) :cpu-s (:cpu-s res)
                                                     :peak-memory-gb (:peak-memory-gb res)}
                                              (:stats res) (assoc :stats (:stats res)))]
                                 (c/log (name tool) (str/join " " (take-last 3 cmd))
                                        "round" (inc round)
                                        (format "%.2fs %.3fGB load=%.2f"
                                                (:wall-s sample) (:peak-memory-gb sample) (first load)))
                                 [tool sample]))))
              over? (some (fn [[_ s]] (> (first (:load s)) max-load)) samples)]
          (cond
            (not over?) (record! kept samples)
            (< rep max-repeats) (do (c/log "repeating round" (inc round) "due to load >" max-load)
                                    (record! discarded samples)
                                    (recur (inc rep)))
            :else (record! kept (for [[tool s] samples] [tool (assoc s :over-max-load true)]))))))
    (into {} (for [{:keys [tool]} tools]
               [tool (c/summarize-samples (@kept tool) (@discarded tool))]))))

(defn shadow-warm-jvm! [options shadow-dir manifest mode n]
  (let [s (:shadow manifest)
        ;; clj-eval has no watch supervisor for api/compile to query.
        ;; The batch entry points run the builds directly and throw on errors.
        api-fn (if (= mode :release) "api/release!" "api/compile!")
        build-kw (str ":" (name (:build s)))
        {:keys [max-load load-wait]} options
        form (str "(require '[shadow.cljs.devtools.api :as api])"
                  "(let [os (java.lang.management.ManagementFactory/getOperatingSystemMXBean)]"
                  " (dotimes [_ " n "]"
                  "  (let [deadline (+ (System/currentTimeMillis) " (* 1000 (long load-wait)) ")"
                  "        load (loop [] (let [l (.getSystemLoadAverage os)]"
                  "               (if (or (<= l " max-load ") (>= (System/currentTimeMillis) deadline)) l"
                  "                   (do (Thread/sleep 5000) (recur)))))"
                  "        t (System/nanoTime) c (.getProcessCpuTime os)]"
                  "   (" api-fn " " build-kw " {})"
                  "   (println \"RUN\" (/ (- (System/nanoTime) t) 1e9) (/ (- (.getProcessCpuTime os) c) 1e9) load))))")
        load (c/await-load options)
        res (c/timed shadow-dir (concat (shadow-base-cmd manifest (:jobs options)) ["clj-eval" form]))
        builds (mapv (fn [[_ wall cpu l]]
                       (cond-> {:wall-s (parse-double wall)
                                :cpu-s (parse-double cpu)
                                :load-1m (parse-double l)}
                         (> (parse-double l) max-load) (assoc :over-max-load true)))
                     (re-seq #"RUN ([0-9.E-]+) ([0-9.E-]+) ([0-9.E-]+)" (:out res)))]
    ;; shadow's clj-eval can report an exception and still exit successfully.
    (when-not (= n (count builds))
      (throw (ex-info "Incomplete shadow-cljs warm JVM benchmark"
                      {:mode mode :expected n :measured (count builds)
                       :out (c/tail (:out res) 1000) :err (c/tail (:err res) 1000)})))
    (c/log "shadow warm JVM" (pr-str builds))
    {:builds builds
     :process {:wall-s (:wall-s res) :user-s (:user-s res) :system-s (:system-s res)
               :cpu-s (:cpu-s res) :peak-memory-gb (:peak-memory-gb res) :load load}}))

(defn run-mode-app! [{:keys [app app-dir manifest]} mode options active-tools]
  (let [l (:light manifest)
        s (:shadow manifest)
        ldir (fs/path app-dir (:dir l))
        sdir (fs/path app-dir (:dir s))
        light-bin (:light options)
        mk-tools (fn [kind]
                   (vec (for [tool active-tools
                              :when (or (= mode :release) (:dev-supported? (get manifest tool)))]
                          (case tool
                            :light {:tool :light
                                    :dir ldir
                                    :cmd (light-build-cmd light-bin manifest mode
                                                          {:no-cache? (= kind :clean)
                                                           :stats? (:stats options)
                                                           :jobs (:jobs options)})
                                    :before (when (= kind :clean)
                                              #(clean-light! app-dir manifest mode true))
                                    :out-path (light-out-path app-dir manifest mode)
                                    :verify-js (:verify-js l)}
                            :shadow {:tool :shadow
                                     :dir sdir
                                     :cmd (shadow-build-cmd manifest mode {:jobs (:jobs options)})
                                     :before (when (= kind :clean)
                                               #(clean-shadow! app-dir manifest mode true))
                                     :out-path (shadow-out-path app-dir manifest mode)
                                     :verify-js (:verify-js s)}))))
        measure-all (fn [tools]
                      (into {} (for [{:keys [tool out-path verify-js]} tools]
                                 [tool (c/measure-js out-path verify-js)])))
        clean-tools (mk-tools :clean)
        _ (c/log (str "==> [" app " " (name mode) "] clean rounds"))
        clean-res (run-rounds! options (constantly nil) clean-tools)
        clean-out (measure-all clean-tools)
        cached-tools (mk-tools :cached)
        need-prime? (or (not (:skip-unchanged options)) (not (:skip-leaf options)))
        _ (when need-prime?
            (c/log (str "==> [" app " " (name mode) "] priming caches (untimed)"))
            (doseq [{:keys [tool dir cmd]} cached-tools]
              (if (= tool :light)
                (clean-light! app-dir manifest mode true)
                (clean-shadow! app-dir manifest mode true))
              (c/timed dir cmd)))
        unchanged-res (when-not (:skip-unchanged options)
                        (c/log (str "==> [" app " " (name mode) "] warm unchanged rounds"))
                        (run-rounds! options (constantly nil) cached-tools))
        [leaf-res leaf-out]
        (when-not (:skip-leaf options)
          (c/log (str "==> [" app " " (name mode) "] real-code leaf edit rounds"))
          (let [targets (vec (for [{:keys [tool dir]} cached-tools
                                   :let [cfg (get manifest tool)]]
                               {:file (fs/path dir (:leaf-file cfg))
                                :edit (:leaf-edit cfg)}))]
            (c/with-all-restored
              (mapv :file targets)
              (fn [originals]
                (let [r (run-rounds! options
                                     (fn [attempt]
                                       (doseq [{:keys [file edit]} targets]
                                         (c/apply-leaf-edit! file (originals (str file)) edit attempt)))
                                     cached-tools)
                      o (measure-all cached-tools)]
                  [r o])))))
        warm-jvm (when (and (some #{:shadow} active-tools)
                            (pos? (:warm-jvm options))
                            (or (= mode :release) (:dev-supported? s)))
                   (c/log (str "==> [" app " " (name mode) "] shadow warm JVM (" (:warm-jvm options) " builds)"))
                   (shadow-warm-jvm! options sdir manifest mode (:warm-jvm options)))]
    {:scenarios (cond-> {:clean clean-res}
                  unchanged-res (assoc :unchanged unchanged-res)
                  leaf-res (assoc :leaf leaf-res))
     :outputs (cond-> {:clean clean-out}
                leaf-out (assoc :leaf leaf-out))
     :warm-jvm warm-jvm}))

(defn cmd-run [{:keys [apps work light out mode verify-tests light-only shadow-only] :as options}]
  (when-not (and work light out)
    (throw (ex-info "run requires --work DIR, --light BIN, and --out DIR" {})))
  (when-not (and (fs/regular-file? light) (fs/executable? light))
    (throw (ex-info "Compiler binary not found or not executable" {:light light})))
  (fs/create-dirs out)
  (let [active-tools (cond light-only [:light] shadow-only [:shadow] :else [:light :shadow])
        modes (modes-for mode)
        first-entry (load-manifest work (first apps))
        shadow-ver (when (some #{:shadow} active-tools)
                     (c/shadow-version (fs/path (:app-dir first-entry) (get-in first-entry [:manifest :shadow :dir]))
                                       (get-in first-entry [:manifest :shadow :cmd])))
        env (c/environment-info (when (some #{:light} active-tools) light) shadow-ver)
        app-results
        (mapv (fn [app]
                (let [entry (load-manifest work app)
                      mode-map (into {} (for [m modes] [m (run-mode-app! entry m options active-tools)]))
                      tests (when verify-tests
                              (run-node-tests! (:app-dir entry) (:manifest entry) light {:tools active-tools}))
                      result {:app app
                              :manifest (:manifest entry)
                              :environment env
                              :options (dissoc options :light :out :work)
                              :modes mode-map
                              :tests tests}
                      edn-file (fs/path out (str app ".edn"))
                      md-file (fs/path out (str app ".md"))]
                  (spit (str edn-file) (with-out-str (pprint/pprint result)))
                  (spit (str md-file) (c/render-app-markdown result))
                  result))
              apps)
        summary-md (c/render-summary-markdown env app-results)
        summary-edn {:environment env
                     :options (dissoc options :light :out :work)
                     :apps app-results}]
    (spit (str (fs/path out "summary.edn")) (with-out-str (pprint/pprint summary-edn)))
    (spit (str (fs/path out "summary.md")) summary-md)
    (println)
    (println summary-md)
    (println "Wrote reports under" out)
    (when (some (fn [r] (some (complement :ok?) (vals (:tests r)))) app-results)
      (System/exit 1))))

(defn main [args]
  (let [opts (parse-args args)]
    (case (:cmd opts)
      "stage" (cmd-stage opts)
      "check" (cmd-check opts)
      "run" (cmd-run opts))))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
