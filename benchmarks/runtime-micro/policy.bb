(ns runtime-micro.policy
  "Pure, clock-free paired sampling, ceiling decisions, and atomic persistence.
  No dependence on the clock, compiler binaries, or Node."
  (:require [babashka.fs :as fs]
            [clojure.pprint :as pprint]
            [clojure.string :as str]))

;; Exit codes:
;;   0 - pass (including :pass, :warn, :noise, :accepted, or non-gate run)
;;   1 - confirmed performance regression in --gate mode
;;   2 - harness, checksum, validation, build, or argument error
(def exit-pass 0)
(def exit-regression 1)
(def exit-error 2)

;; Default independent ceilings: candidate ns/op divided by reference ns/op.
;; Smaller is better. A lead over shadow cannot hide a regression vs baseline.
(def default-budgets
  {:warn-ratio 1.07
   :fail-ratio 1.15
   :shadow-max-ratio 1.25})

(defn ensure! [ok message data]
  (when-not ok (throw (ex-info message data))))

(defn positive? [n]
  (and (number? n) (Double/isFinite (double n)) (pos? (double n))))

(defn validate-budgets! [{:keys [warn-ratio fail-ratio shadow-max-ratio] :as b}]
  (ensure! (and (map? b)
                (positive? warn-ratio) (> warn-ratio 1.0)
                (positive? fail-ratio) (>= fail-ratio warn-ratio)
                (positive? shadow-max-ratio) (> shadow-max-ratio 1.0))
           "Invalid runtime-micro budgets" {:budgets b})
  b)

(defn exceptions
  "Validate scoped :accept allowances. Each entry must name one exact row ID
  ('<suite>/<case>', no wildcards), have a non-blank :reason, and widen the
  baseline ceiling (:max-ratio > fail-ratio). Duplicate, wildcard, stale row,
  or stale baseline entries fail immediately."
  ([config] (exceptions config nil))
  ([{:keys [accept budgets baseline]} {:keys [valid-row-ids baseline-id]}]
   (let [{:keys [fail-ratio]} (validate-budgets! (or budgets default-budgets))
         expected-baseline (or baseline-id baseline)]
     (ensure! (and (vector? accept) (= (count accept) (count (set (map :row accept)))))
              "Expected one acceptance per exact row" {:accept accept})
     (doseq [{:keys [row max-ratio reason] :as entry} accept]
       (ensure! (and (string? row) (not (str/blank? row))
                     (str/includes? row "/")
                     (not (re-find #"[*?]" row))
                     (or (nil? valid-row-ids) (contains? valid-row-ids row))
                     (or (nil? expected-baseline)
                         (nil? (:baseline entry))
                         (= expected-baseline (:baseline entry)))
                     (or (nil? (:baseline entry))
                         (and (string? (:baseline entry))
                              (not (str/blank? (:baseline entry)))
                              (or (nil? expected-baseline)
                                  (= expected-baseline (:baseline entry)))))
                     (positive? max-ratio)
                     (> max-ratio fail-ratio)
                     (string? reason) (not (str/blank? reason)))
                "Invalid or stale runtime-micro acceptance" entry))
     (into {} (map (juxt :row identity) accept)))))

(defn median [xs]
  (ensure! (and (seq xs) (every? positive? xs))
           "Cannot take median of empty or non-positive samples" {:samples xs})
  (let [v (vec (sort (map double xs)))
        n (count v)
        h (quot n 2)]
    (if (odd? n)
      (v h)
      (/ (+ (v (dec h)) (v h)) 2.0))))

(defn median-of-medians
  "Given a sequence of per-round sample vectors [[x ...] ...], return the
  median of the per-round medians."
  [rounds-samples]
  (ensure! (seq rounds-samples) "Empty rounds for median-of-medians" {})
  (median (map median rounds-samples)))

(defn spread
  "Summary statistics {:median :min :max :count} over positive numbers."
  [xs]
  (ensure! (and (seq xs) (every? positive? xs))
           "Cannot compute spread of empty or non-positive samples" {:samples xs})
  (let [v (vec (sort (map double xs)))]
    {:median (median v)
     :min (first v)
     :max (peek v)
     :count (count v)}))

(defn geomean
  "Geometric mean of positive finite numbers, or nil if empty."
  [xs]
  (let [ps (filterv positive? xs)]
    (when (seq ps)
      (Math/exp (/ (reduce + 0.0 (map #(Math/log (double %)) ps)) (count ps))))))

(defn orders
  "Reverse each pair and rotate the starting position between pairs."
  [roles offset rounds]
  (ensure! (and (seq roles) (pos-int? rounds))
           "orders requires non-empty roles and positive rounds"
           {:roles roles :rounds rounds})
  (mapv (fn [i]
          (let [pos (mod (+ offset (quot i 2)) (count roles))
                order (concat (drop pos roles) (take pos roles))]
            (vec (if (even? i) order (reverse order)))))
        (range rounds)))

(defn normalize-case-result
  "Normalize a single case result map to {:samples [pos ...] :checksum str}."
  [entry]
  (when (map? entry)
    (let [samples (cond
                    (contains? entry :samples) (:samples entry)
                    (contains? entry :ns-per-op) [(:ns-per-op entry)]
                    :else nil)]
      {:samples samples
       :checksum (:checksum entry)})))

(defn validate-sample!
  "Fail-closed validation of one process measurement for `suite-id` and `role`.
  Every requested case must be present, with no unexpected cases, positive
  finite sample numbers, and a non-blank string checksum."
  [suite-id role cases result]
  (ensure! (map? result)
           "Measurement did not return a map"
           {:suite suite-id :role role :result result})
  (ensure! (= (set cases) (set (keys result)))
           "Incomplete or unexpected measurement cases"
           {:suite suite-id :role role
            :missing (vec (remove (set (keys result)) cases))
            :unexpected (vec (remove (set cases) (keys result)))})
  (into {}
        (for [c cases
              :let [{:keys [samples checksum] :as norm} (normalize-case-result (get result c))]]
          (do
            (ensure! (and (vector? samples) (seq samples) (every? positive? samples))
                     "Missing, non-positive, or non-finite samples"
                     {:suite suite-id :role role :case c :samples samples})
            (ensure! (and (string? checksum) (not (str/blank? checksum)))
                     "Missing or blank checksum"
                     {:suite suite-id :role role :case c :checksum checksum})
            [c norm]))))

(defn verify-checksums!
  "Fail-closed check that every role and round agrees on the exact checksum for
  every case (including any static baseline checksum when supplied)."
  [suite-id cases raw-by-case static-baseline]
  (into {}
        (for [c cases
              :let [seen (vec (concat
                               (for [[role entries] (get raw-by-case c)
                                     entry entries]
                                 [role (:checksum entry)])
                               (when-let [bck (get-in static-baseline [c :checksum])]
                                 [[:static-baseline bck]])))
                    uniq (set (map second seen))]]
          (do
            (ensure! (= 1 (count uniq))
                     (str "Checksums of " suite-id "/" c " differ")
                     {:suite suite-id :case c :seen seen})
            [c (first uniq)]))))

(defn- sample-rounds
  "Run `measure` across the flattened paired `order`, validating each process
  fail-closed and accumulating per-case samples by role."
  [{:keys [id measure]} cases order]
  (let [loads (atom [])
        collected
        (reduce (fn [acc role]
                  (let [raw (measure role cases)
                        ;; measure may return {:rows {...} :load [...]} or directly {case ...}
                        rows (if (and (map? raw) (contains? raw :rows) (map? (:rows raw)))
                               (:rows raw)
                               raw)
                        load (when (and (map? raw) (contains? raw :load)) (:load raw))
                        valid (validate-sample! id role cases rows)]
                    (when load (swap! loads conj {:role role :load load}))
                    (reduce-kv (fn [m c norm]
                                 (update-in m [c role] (fnil conj []) norm))
                               acc valid)))
                {} (mapcat identity order))]
    {:by-case collected :loads @loads}))

(defn- summarize-case
  [case-entries static-base-median limits]
  (let [samples-by-role (into {} (for [[role entries] case-entries]
                                   [role (mapv :samples entries)]))
        medians (cond-> (into {} (for [[role rs] samples-by-role]
                                   [role (median-of-medians rs)]))
                  (positive? static-base-median) (assoc :baseline (double static-base-median)))
        ranges (into {} (for [[role rs] samples-by-role]
                          [role (spread (map median rs))]))
        ratios (into {} (for [ref (keys limits)
                              :when (contains? medians ref)]
                          [ref (/ (double (:candidate medians)) (double (medians ref)))]))
        over (filterv #(> (ratios %) (limits %)) (keys ratios))]
    {:samples samples-by-role
     :medians medians
     :ranges ranges
     :ratios ratios
     :over over}))

(defn- build-row
  [suite-id case-name checksum case-entries static-base-median budgets accept]
  (let [id (str suite-id "/" case-name)
        {:keys [warn-ratio fail-ratio shadow-max-ratio]} budgets
        exception (get accept id)
        base-limit (or (:max-ratio exception) fail-ratio)
        has-baseline? (or (contains? case-entries :baseline) (positive? static-base-median))
        has-shadow? (contains? case-entries :shadow)
        limits (cond-> {}
                 has-baseline? (assoc :baseline base-limit)
                 has-shadow? (assoc :shadow shadow-max-ratio))]
    (ensure! (or (nil? exception) (> base-limit fail-ratio))
             "Acceptance does not widen the baseline ceiling"
             {:row id :max-ratio base-limit :fail-ratio fail-ratio})
    (cond-> {:id id
             :suite suite-id
             :case case-name
             :unit :ns
             :checksum checksum
             :limits limits
             :warn warn-ratio
             :fail fail-ratio
             :initial (summarize-case case-entries static-base-median limits)}
      exception (assoc :acceptance exception))))

(defn- decide-row
  [{:keys [warn fail initial recheck] :as row} gate?]
  (let [base-ratio (get-in initial [:ratios :baseline])]
    (if gate?
      (let [confirmed (if recheck
                        (filterv (set (:over recheck)) (:over initial))
                        [])
            status (cond
                     (seq confirmed) :fail
                     recheck :noise
                     (and base-ratio (> base-ratio fail)) :accepted
                     (and base-ratio (> base-ratio warn)) :warn
                     :else :pass)]
        (assoc row :confirmed confirmed :status status))
      (let [status (cond
                     (seq (:over initial)) :over
                     (and base-ratio (> base-ratio fail)) :accepted
                     (and base-ratio (> base-ratio warn)) :warn
                     :else :pass)]
        (assoc row :confirmed [] :status status)))))

(defn evaluate!
  "Evaluate one benchmark suite with paired orders, fail-closed validation,
  independent ceilings, and (when :gate? is true) focused recheck of flagged
  cases.

  `job` keys:
    :id              suite id string (e.g. \"core-ops\")
    :roles           ordered live roles to measure, e.g. [:baseline :candidate :shadow]
    :cases           ordered vector of case names
    :rounds          positive integer number of paired rounds
    :measure         (fn [role cases] -> {case {:ns-per-op pos :checksum str}} or {:rows ... :load ...})
    :static-baseline optional {case {:median pos :checksum str}} from --baseline FILE.edn
    :budgets         {:warn-ratio :fail-ratio :shadow-max-ratio}
    :gate?           boolean (when true, recheck flagged rows and confirm failures)"
  [{:keys [id roles cases rounds static-baseline budgets gate?] :as job} accept offset]
  (let [budgets (validate-budgets! (or budgets default-budgets))]
    (ensure! (and (seq cases) (pos-int? rounds) (some #{:candidate} roles))
             "Empty or invalid runtime-micro job"
             {:suite id :roles roles :cases-count (count cases) :rounds rounds})
    (let [order (orders roles offset rounds)
          {:keys [by-case loads]} (sample-rounds job cases order)
          checksums (verify-checksums! id cases by-case static-baseline)
          rows-map (into {}
                         (for [c cases]
                           [c (build-row id c (checksums c) (by-case c)
                                         (get-in static-baseline [c :median])
                                         budgets accept)]))
          flagged (when gate?
                    (filterv #(seq (get-in rows-map [% :initial :over])) cases))
          breached-refs (set (mapcat #(get-in rows-map [% :initial :over]) flagged))
          live-ref-set (disj (set roles) :candidate)
          recheck-roles (when (seq flagged)
                          (into [:candidate] (filter #(and (live-ref-set %) (breached-refs %)) roles)))
          retry-order (when (seq flagged)
                        (orders recheck-roles offset rounds))
          retry (when retry-order
                  (binding [*out* *err*]
                    (println "  Rechecking" id (str/join ", " flagged))
                    (flush))
                  (let [{retry-by-case :by-case retry-loads :loads}
                        (sample-rounds job flagged retry-order)]
                    ;; Re-verify checksums against initial checksums too!
                    (let [merged-for-ck (into {}
                                              (for [c flagged]
                                                [c (merge-with into
                                                               (by-case c)
                                                               (retry-by-case c))]))]
                      (verify-checksums! id flagged merged-for-ck static-baseline))
                    {:by-case retry-by-case :loads retry-loads}))
          final-rows (mapv (fn [c]
                             (let [r (rows-map c)
                                   recheck-entries (get-in retry [:by-case c])
                                   r2 (if recheck-entries
                                        (assoc r :recheck
                                               (summarize-case recheck-entries
                                                               (get-in static-baseline [c :median])
                                                               (:limits r)))
                                        r)]
                               (decide-row r2 gate?)))
                           cases)]
      {:id id
       :roles roles
       :order order
       :recheck-order retry-order
       :loads loads
       :recheck-loads (:loads retry)
       :rows final-rows})))

(defn exit-code
  "Compute CLI exit code from evaluated groups and gate? flag."
  [groups gate?]
  (let [rows (mapcat :rows groups)]
    (if (and gate? (some #(= :fail (:status %)) rows))
      exit-regression
      exit-pass)))

;; ---------------------------------------------------------------------------
;; Atomic persistence and process lockfile

(defn atomic-spit!
  "Write text to `file` via a sibling temp file and atomic rename so no reader
  ever observes a partially written report."
  [file content]
  (let [path (fs/absolutize file)
        parent (fs/parent path)]
    (ensure! (not (fs/directory? path)) "Output path is a directory" {:path (str path)})
    (fs/create-dirs parent)
    (let [tmp (fs/create-temp-file {:dir parent :prefix ".runtime-micro-" :suffix ".tmp"})]
      (try
        (spit (str tmp) content)
        (fs/move tmp path {:replace-existing true :atomic-move true})
        (finally (fs/delete-if-exists tmp))))))

(defn atomic-write-edn!
  "Atomically write pretty-printed EDN data to `file`."
  [file data]
  (atomic-spit! file (with-out-str (pprint/pprint data))))

(defn with-lock!
  "Hold an exclusive OS file lock for the duration of `(f)`. Released even on
  exception or interruption. Prevents two local runs from benchmarking each
  other or clobbering build directories."
  [lock-path f]
  (fs/create-dirs (fs/parent (fs/absolutize lock-path)))
  (with-open [channel (java.nio.channels.FileChannel/open
                       (fs/path lock-path)
                       (into-array java.nio.file.OpenOption
                                   [java.nio.file.StandardOpenOption/CREATE
                                    java.nio.file.StandardOpenOption/WRITE]))]
    (ensure! (.tryLock channel)
             "Another runtime-micro benchmark run is already active"
             {:lock (str lock-path)})
    (f)))
