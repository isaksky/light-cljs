#!/usr/bin/env bb
;; Offline speed and memory report for matched light-cljs benchmark EDN files.
;; Reads existing compare-compilers.bb outputs only; never invokes compilers.
(ns benchmarks.report-bbp
  (:require [babashka.fs :as fs]
            [clojure.edn :as edn]
            [clojure.java.io :as io]
            [clojure.string :as str])
  (:import [java.util Locale]))

(def here (fs/parent (fs/canonicalize *file*)))
(load-file (str (fs/path here "compare-compilers.bb")))
(require '[benchmarks.compare-compilers :as c])

(def usage
  "Usage: bb benchmarks/report-bbp.bb REPORT.edn [REPORT.edn ...]")

(defn read-edn [path]
  (let [file (fs/file path)]
    (when-not (fs/regular-file? file)
      (throw (ex-info "Measurement EDN file not found" {:path (str path)})))
    (with-open [r (java.io.PushbackReader. (io/reader file))]
      (let [doc (edn/read {:eof ::eof} r)]
        (when (= doc ::eof)
          (throw (ex-info "Empty measurement EDN file" {:path (str path)})))
        (when (not= (edn/read {:eof ::eof} r) ::eof)
          (throw (ex-info "Unexpected trailing data in measurement EDN" {:path (str path)})))
        doc))))

(defn- non-blank-str? [x]
  (and (string? x) (not (str/blank? x))))

(defn- pos-finite? [x]
  (and (number? x)
       (let [d (double x)]
         (and (not (Double/isNaN d))
              (not (Double/isInfinite d))
              (pos? d)))))

(defn- compare-values [v8-val bbp-val]
  (let [v8 (double v8-val)
        bbp (double bbp-val)]
    {:ratio (/ bbp v8)
     :delta-pct (* 100.0 (/ (- bbp v8) v8))
     :winner (cond (< bbp-val v8-val) :bbp
                   (> bbp-val v8-val) :v8
                   :else :tie)}))

(defn- workload-name [doc meas file-label]
  (let [fixture (:fixture doc)
        m-work (:workload meas)]
    (cond
      (non-blank-str? fixture) fixture
      (and (map? fixture) (:id fixture)) (name (:id fixture))
      (ident? m-work) (name m-work)
      (non-blank-str? m-work) m-work
      (non-blank-str? file-label) file-label
      :else "unknown")))

(defn- sha256-hex? [x]
  (and (string? x) (boolean (re-matches #"[0-9a-fA-F]{64}" x))))

(def ^:private positive-calls-fixtures
  #{"abnf" "render" "main"
    "logseq-main" "logseq-editor" "logseq-outliner"
    "honeysql-compile" "malli-runtime" "malli-compile"})

(def ^:private positive-calls-entries
  #{"instaparse.abnf" "app.render" "app.main"
    "frontend.core" "frontend.extensions.code" "logseq.outliner.op"})

(defn- doc-entry [doc]
  (or (when (non-blank-str? (:entry doc)) (:entry doc))
      (when (sequential? (:flags doc))
        (let [flags (vec (:flags doc))]
          (some (fn [i]
                  (let [f (nth flags i)
                        v (cond
                            (and (#{"--entry" "--init-fn"} f) (< (inc i) (count flags)))
                            (nth flags (inc i))
                            (and (string? f) (or (str/starts-with? f "--entry=")
                                                 (str/starts-with? f "--init-fn=")))
                            (second (str/split f #"=" 2)))]
                    (when (non-blank-str? v)
                      (first (str/split v #"/" 2)))))
                (range (count flags)))))))

(defn- requires-positive-calls? [doc workload]
  (or (contains? positive-calls-fixtures workload)
      (contains? positive-calls-entries (doc-entry doc))
      (boolean (#{:application :literal-grammar} (:workload doc)))))

(defn- check-sha256 [v8-run bbp-run]
  (let [v8 (:sha256 v8-run)
        bbp (:sha256 bbp-run)
        v8-bad? (and (some? v8) (not (sha256-hex? v8)))
        bbp-bad? (and (some? bbp) (not (sha256-hex? bbp)))]
    (cond
      (or v8-bad? bbp-bad?)
      {:status :conflict :reason :invalid-output-sha256 :v8 v8 :bbp bbp}
      (or (nil? v8-run) (nil? bbp-run) (nil? v8) (nil? bbp))
      {:status :missing :v8 v8 :bbp bbp}
      (not= (str/lower-case v8) (str/lower-case bbp))
      {:status :conflict :reason :output-sha256-mismatch :v8 v8 :bbp bbp}
      :else
      {:status :matched :v8 (str/lower-case v8) :bbp (str/lower-case bbp)})))

(defn- check-count [k v8-run bbp-run {:keys [positive?]}]
  (let [v8 (get v8-run k)
        bbp (get bbp-run k)
        nm (name k)]
    (cond
      (or (nil? v8-run) (nil? bbp-run)) {:status :missing :v8 v8 :bbp bbp}
      (and (nil? v8) (nil? bbp)) {:status :absent :reason (keyword (str "absent-" nm))}
      (or (nil? v8) (nil? bbp)) {:status :conflict :reason (keyword (str "one-sided-" nm)) :v8 v8 :bbp bbp}
      (not (and (nat-int? v8) (nat-int? bbp)))
      {:status :conflict :reason (keyword (str "invalid-" nm)) :v8 v8 :bbp bbp}
      (and positive? (or (zero? v8) (zero? bbp)))
      {:status :conflict :reason (keyword (str "zero-" nm)) :v8 v8 :bbp bbp}
      (not= v8 bbp)
      {:status :conflict :reason (keyword (str nm "-mismatch")) :v8 v8 :bbp bbp}
      :else {:status :matched :v8 v8 :bbp bbp})))

(defn- check-trace [v8-run bbp-run]
  (let [v8 (:trace v8-run)
        bbp (:trace bbp-run)]
    (cond
      (or (nil? v8-run) (nil? bbp-run)) {:status :absent}
      (and (nil? v8) (nil? bbp)) {:status :absent}
      (not= (some? v8) (some? bbp)) {:status :conflict :reason :trace-setting-mismatch}
      (not (and (map? v8) (map? bbp))) {:status :conflict :reason :trace-work-mismatch}
      :else
      (let [shared [:units :local-namespaces :local-requires :source-bytes]
            mismatched (some (fn [k]
                               (when (or (contains? v8 k) (contains? bbp k))
                                 (let [a (get v8 k) b (get bbp k)]
                                   (not (and (nat-int? a) (nat-int? b) (= a b))))))
                             shared)]
        (if mismatched
          {:status :conflict :reason :trace-work-mismatch}
          {:status :matched})))))

(defn- valid-sample-pair? [s]
  (and (map? s)
       (pos-finite? (:v8 s))
       (pos-finite? (:bbp s))
       (or (nil? (:first s)) (#{:v8 :bbp} (:first s)))))

(defn- check-speed [{:keys [samples-ms median-ms]}]
  (cond
    (or (nil? samples-ms) (and (sequential? samples-ms) (empty? samples-ms)))
    (let [bad-med? (and (some? median-ms)
                        (or (not (map? median-ms))
                            (and (some? (:v8 median-ms)) (not (pos-finite? (:v8 median-ms))))
                            (and (some? (:bbp median-ms)) (not (pos-finite? (:bbp median-ms))))))]
      (if bad-med?
        {:status :conflict :reason :non-positive-duration :pairs 0 :sample-records 0}
        {:status :missing :reason :missing-samples :pairs 0 :sample-records 0}))

    (not (sequential? samples-ms))
    {:status :conflict :reason :invalid-samples :pairs 0 :sample-records 0}

    :else
    (let [samples (vec samples-ms)
          sample-records (count samples)
          pairs (count (filter valid-sample-pair? samples))
          bad-shape? (some #(or (not (map? %)) (nil? (:v8 %)) (nil? (:bbp %))) samples)
          bad-dur? (and (not bad-shape?)
                        (some #(or (not (pos-finite? (:v8 %))) (not (pos-finite? (:bbp %)))) samples))
          firsts (keep #(when (map? %) (:first %)) samples)
          bad-first? (some #(not (#{:v8 :bbp} %)) firsts)]
      (cond
        bad-shape? {:status :conflict :reason :incomplete-sample-pair
                    :pairs pairs :sample-records sample-records}
        bad-dur? {:status :conflict :reason :non-positive-duration
                  :pairs pairs :sample-records sample-records}
        bad-first? {:status :conflict :reason :invalid-sample-order
                    :pairs pairs :sample-records sample-records}
        :else
        (let [v8-med (c/median (map :v8 samples))
              bbp-med (c/median (map :bbp samples))
              close? (fn [a b]
                       (<= (Math/abs (- (double a) (double b)))
                           (max 1e-6 (* 1e-9 (max 1.0 (double b))))))
              med-conflict?
              (when (some? median-ms)
                (or (not (map? median-ms))
                    (not (pos-finite? (:v8 median-ms)))
                    (not (pos-finite? (:bbp median-ms)))
                    (not (close? (:v8 median-ms) v8-med))
                    (not (close? (:bbp median-ms) bbp-med))))
              unbalanced?
              (when (and (>= pairs 2) (seq firsts))
                (or (not= (count firsts) pairs)
                    (let [v8-f (count (filter #{:v8} firsts))
                          bbp-f (count (filter #{:bbp} firsts))]
                      (or (zero? v8-f) (zero? bbp-f) (> (Math/abs (- v8-f bbp-f)) 1)))))
              caveats (cond-> []
                        (= pairs 1) (conj :single-pair)
                        unbalanced? (conj :unbalanced-order))]
          (if med-conflict?
            {:status :conflict :reason :median-mismatch
             :pairs pairs :sample-records sample-records
             :v8-ms v8-med :bbp-ms bbp-med :stored-median-ms median-ms :caveats caveats}
            (merge {:status :ok :pairs pairs :sample-records sample-records
                    :v8-ms v8-med :bbp-ms bbp-med :caveats caveats}
                   (compare-values v8-med bbp-med))))))))

(defn- extract-sampled-tree [engine run]
  (let [st (:sampled-tree run)]
    (cond
      (or (nil? run) (nil? st)) {:status :missing :reason :missing-sampled-tree}
      (not (map? st)) {:status :conflict :reason :sampled-tree-conflict}
      :else
      (let [{:keys [samples pause-ms peak]} st]
        (cond
          (and (or (nil? samples) (= samples 0)) (nil? peak))
          {:status :missing :reason :missing-sampled-tree}

          (or (not (pos-int? samples))
              (and (some? pause-ms) (not (pos-int? pause-ms)))
              (not (map? peak)))
          {:status :conflict :reason :sampled-tree-conflict}

          :else
          (let [{:keys [bytes compiler-bytes children]} peak]
            (cond
              (not (pos-int? bytes))
              {:status :conflict :reason :sampled-tree-conflict}

              (and (some? compiler-bytes)
                   (or (not (pos-int? compiler-bytes)) (> compiler-bytes bytes)))
              {:status :conflict :reason :sampled-tree-conflict}

              (and (some? children) (not (nat-int? children)))
              {:status :conflict :reason :sampled-tree-conflict}

              (and (= engine :v8) (some? children) (pos? children))
              {:status :conflict :reason :sampled-tree-conflict}

              (and (= children 0) (some? compiler-bytes) (not= compiler-bytes bytes))
              {:status :conflict :reason :sampled-tree-conflict}

              :else
              {:status :ok :bytes bytes :compiler-bytes compiler-bytes
               :children children :samples samples :pause-ms pause-ms})))))))

(defn- check-sampled-tree [v8-run bbp-run]
  (let [v8 (extract-sampled-tree :v8 v8-run)
        bbp (extract-sampled-tree :bbp bbp-run)]
    (cond
      (or (= :conflict (:status v8)) (= :conflict (:status bbp)))
      {:status :conflict :reason :sampled-tree-conflict :v8 v8 :bbp bbp}
      (or (= :missing (:status v8)) (= :missing (:status bbp)))
      {:status :missing :reason :missing-sampled-tree :v8 v8 :bbp bbp}
      :else
      (merge {:status :ok :v8 v8 :bbp bbp}
             (compare-values (:bytes v8) (:bytes bbp))))))

(defn- extract-peak-sum [engine run]
  (cond
    (nil? run) {:status :missing :reason :missing-peak-sum}
    :else
    (let [{:keys [compiler-bytes child-bytes peak-children peak-sum]} run]
      (cond
        (and (some? peak-sum) (not (pos-int? peak-sum)))
        {:status :conflict :reason :peak-sum-mismatch}

        (and (= engine :v8) (or (some? child-bytes) (some? peak-children)))
        {:status :conflict :reason :v8-child-counters}

        (nil? compiler-bytes)
        {:status :missing :reason :missing-compiler-bytes}

        (not (pos-int? compiler-bytes))
        {:status :conflict :reason :invalid-compiler-bytes}

        (and (= engine :bbp) (or (nil? child-bytes) (nil? peak-children)))
        {:status :missing :reason :missing-bbp-child-memory}

        (and (= engine :bbp)
             (not (or (and (nat-int? child-bytes) (zero? child-bytes)
                           (nat-int? peak-children) (zero? peak-children))
                      (and (pos-int? child-bytes) (pos-int? peak-children)))))
        {:status :conflict :reason :invalid-bbp-child-memory}

        :else
        (let [computed (:peak-sum (c/with-peak engine
                                               (select-keys run [:compiler-bytes :child-bytes :peak-children])))]
          (if (and (some? peak-sum) (not= peak-sum computed))
            {:status :conflict :reason :peak-sum-mismatch :stored peak-sum :expected computed}
            {:status :ok :bytes computed :compiler-bytes compiler-bytes
             :child-bytes child-bytes :peak-children peak-children}))))))

(defn- check-peak-sum [v8-run bbp-run]
  (let [v8 (extract-peak-sum :v8 v8-run)
        bbp (extract-peak-sum :bbp bbp-run)
        conflict-reason (or (when (= :conflict (:status v8)) (:reason v8))
                            (when (= :conflict (:status bbp)) (:reason bbp)))
        missing-reason (or (when (= :missing (:status v8)) (:reason v8))
                           (when (= :missing (:status bbp)) (:reason bbp)))]
    (cond
      conflict-reason {:status :conflict :reason conflict-reason :v8 v8 :bbp bbp}
      missing-reason {:status :missing :reason missing-reason :v8 v8 :bbp bbp}
      :else
      (merge {:status :ok :v8 v8 :bbp bbp}
             (compare-values (:bytes v8) (:bytes bbp))))))

(defn analyze-measurement
  [doc meas {:keys [file-label duplicate-jobs? same-binary? cross-job-sha256-mismatch?]}]
  (let [workload (workload-name doc meas file-label)
        jobs (:jobs meas)
        jobs-status (cond
                      (pos-int? jobs) :ok
                      (and (nil? jobs) (some? (:workload meas))) :absent
                      (nil? jobs) :missing
                      :else :conflict)
        mem (:memory-runs meas)
        raw-v8 (when (map? mem) (:v8 mem))
        raw-bbp (when (map? mem) (:bbp mem))
        v8-run (when (map? raw-v8) raw-v8)
        bbp-run (when (map? raw-bbp) raw-bbp)
        sha (check-sha256 v8-run bbp-run)
        ns-check (check-count :namespaces v8-run bbp-run {:positive? true})
        calls-check (check-count :calls v8-run bbp-run {:positive? (requires-positive-calls? doc workload)})
        trace-check (check-trace v8-run bbp-run)
        speed (check-speed meas)
        tree (check-sampled-tree v8-run bbp-run)
        peak (check-peak-sum v8-run bbp-run)
        mem-disagree? (and (= :ok (:status tree)) (= :ok (:status peak))
                           (not= (:winner tree) (:winner peak)))
        conflicts (vec (distinct
                        (remove nil?
                                [(when same-binary? :same-binary-sha256)
                                 (when (= :conflict jobs-status) :invalid-jobs)
                                 (when duplicate-jobs? :duplicate-jobs)
                                 (when cross-job-sha256-mismatch? :cross-job-sha256-mismatch)
                                 (when (and (some? mem) (not (map? mem))) :invalid-memory-runs)
                                 (when (and (some? raw-v8) (not (map? raw-v8))) :invalid-memory-runs)
                                 (when (and (some? raw-bbp) (not (map? raw-bbp))) :invalid-memory-runs)
                                 (when (= :conflict (:status sha)) (:reason sha))
                                 (when (= :conflict (:status ns-check)) (:reason ns-check))
                                 (when (= :conflict (:status calls-check)) (:reason calls-check))
                                 (when (= :conflict (:status trace-check)) (:reason trace-check))
                                 (when (= :conflict (:status speed)) (:reason speed))
                                 (when (= :conflict (:status tree)) (:reason tree))
                                 (when (= :conflict (:status peak)) (:reason peak))])))
        missing (vec (distinct
                      (remove nil?
                              [(when (= :missing jobs-status) :missing-jobs)
                               (when (and (map? mem) (nil? raw-v8)) :missing-v8-memory-run)
                               (when (and (map? mem) (nil? raw-bbp)) :missing-bbp-memory-run)
                               (when (nil? mem) :missing-memory-runs)
                               (when (= :missing (:status sha)) :missing-output-sha256)
                               (when (= :missing (:status speed)) (:reason speed))
                               (when (= :missing (:status tree)) (:reason tree))
                               (when (= :missing (:status peak)) (:reason peak))])))
        absent (vec (distinct
                     (remove nil?
                             [(when (= :absent jobs-status) :absent-jobs)
                              (when (= :absent (:status ns-check)) (:reason ns-check))
                              (when (= :absent (:status calls-check)) (:reason calls-check))])))
        caveats (vec (distinct
                      (concat (:caveats speed)
                              (when mem-disagree? [:memory-metrics-disagree]))))
        pairs (:pairs speed 0)
        sample-records (:sample-records speed pairs)
        status (cond
                 (seq conflicts) :conflict
                 (seq missing) :incomplete
                 :else
                 (let [winners [(:winner speed) (:winner tree) (:winner peak)]]
                   (cond
                     (every? #{:bbp} winners) (if (< pairs 2) :tentative-bbp :bbp-faster-and-leaner)
                     (every? #{:v8} winners) (if (< pairs 2) :tentative-v8 :v8-faster-and-leaner)
                     (every? #{:tie} winners) :tie
                     :else :mixed)))]
    {:workload workload
     :jobs (when (pos-int? jobs) jobs)
     :qualifiers (cond-> {}
                   (some? (:workload doc)) (assoc :workload (:workload doc))
                   (some? (:optimize doc)) (assoc :optimize (:optimize doc))
                   (some? (:macro-memory-limit doc)) (assoc :macro-memory-limit (:macro-memory-limit doc)))
     :pairs pairs
     :sample-records sample-records
     :match {:sha256 sha :namespaces ns-check :calls calls-check :trace trace-check}
     :speed speed
     :sampled-tree tree
     :peak-sum peak
     :conflicts conflicts
     :missing missing
     :absent absent
     :caveats caveats
     :status status}))

(defn analyze-doc [doc file-label]
  (cond
    (not (map? doc))
    [{:workload (or file-label "unknown") :jobs nil :qualifiers {} :pairs 0 :sample-records 0
      :conflicts [:invalid-document] :missing [] :absent [] :caveats []
      :status :conflict}]

    (or (nil? (:measurements doc)) (and (sequential? (:measurements doc)) (empty? (:measurements doc))))
    [{:workload (workload-name doc nil file-label) :jobs nil :qualifiers {} :pairs 0 :sample-records 0
      :conflicts [] :missing [:missing-measurements] :absent [] :caveats []
      :status :incomplete}]

    (not (sequential? (:measurements doc)))
    [{:workload (workload-name doc nil file-label) :jobs nil :qualifiers {} :pairs 0 :sample-records 0
      :conflicts [:invalid-measurements] :missing [] :absent [] :caveats []
      :status :conflict}]

    :else
    (let [measurements (vec (:measurements doc))
          bin (:binary-sha256 doc)
          same-binary? (and (map? bin)
                            (non-blank-str? (:v8 bin))
                            (non-blank-str? (:bbp bin))
                            (= (str/lower-case (:v8 bin)) (str/lower-case (:bbp bin))))
          valid-maps (filter map? measurements)
          job-freqs (frequencies (keep (fn [m]
                                         (when (pos-int? (:jobs m))
                                           [(workload-name doc m file-label) (:jobs m)]))
                                       valid-maps))
          shas-by-workload (reduce (fn [acc m]
                                     (let [v8 (get-in m [:memory-runs :v8 :sha256])
                                           bbp (get-in m [:memory-runs :bbp :sha256])]
                                       (if (and (sha256-hex? v8) (sha256-hex? bbp)
                                                (= (str/lower-case v8) (str/lower-case bbp)))
                                         (update acc (workload-name doc m file-label) (fnil conj #{}) (str/lower-case v8))
                                         acc)))
                                   {}
                                   valid-maps)]
      (mapv (fn [m]
              (if (map? m)
                (let [w (workload-name doc m file-label)]
                  (analyze-measurement doc m {:file-label file-label
                                              :duplicate-jobs? (> (get job-freqs [w (:jobs m)] 0) 1)
                                              :same-binary? same-binary?
                                              :cross-job-sha256-mismatch? (> (count (get shas-by-workload w)) 1)}))
                {:workload (workload-name doc nil file-label) :jobs nil :qualifiers {} :pairs 0 :sample-records 0
                 :conflicts [:invalid-measurement] :missing [] :absent [] :caveats []
                 :status :conflict}))
            measurements))))

(def ^:private status-order
  [:bbp-faster-and-leaner :tentative-bbp :mixed :v8-faster-and-leaner :tentative-v8 :tie :incomplete :conflict])

(defn summarize [rows]
  (let [counts (merge (zipmap status-order (repeat 0))
                      (frequencies (map :status rows)))
        caveat-counts (frequencies (mapcat :caveats rows))
        all-win? (and (seq rows) (= (count rows) (:bbp-faster-and-leaner counts)))]
    {:rows (count rows)
     :counts counts
     :caveats caveat-counts
     :overall (if all-win? :bbp-faster-and-leaner :not-met)}))

(defn- fmt [pattern & args]
  (String/format Locale/ROOT pattern (object-array args)))

(defn- fmt-mib [bytes]
  (fmt "%.1f MiB" (/ (double bytes) 1048576.0)))

(defn- fmt-cmp [{:keys [ratio delta-pct winner]} better]
  (fmt "%.2fx, %+.1f%%, %s"
       ratio delta-pct
       (case winner
         :bbp (str "BBP " better)
         :v8 (str "V8 " better)
         :tie "tie")))

(def ^:private caveat-labels
  {:single-pair "single-pair (not definitive)"
   :memory-metrics-disagree "tree/sum disagree"
   :unbalanced-order "unbalanced pair order"})

(defn- fmt-match [{:keys [sha256 namespaces calls trace]}]
  (let [sha-str (case (:status sha256)
                  :matched (str "sha256=" (subs (:v8 sha256) 0 (min 8 (count (:v8 sha256)))))
                  :missing "sha256=missing"
                  (if (= :invalid-output-sha256 (:reason sha256))
                    "sha256=INVALID"
                    "sha256=MISMATCH"))
        cnt-str (fn [label {:keys [status reason v8]}]
                  (str label "=" (case status
                                   :matched v8
                                   :absent "absent"
                                   :missing "missing"
                                   (cond
                                     (and reason (str/starts-with? (name reason) "zero-")) "ZERO"
                                     (and reason (str/starts-with? (name reason) "invalid-")) "INVALID"
                                     (and reason (str/starts-with? (name reason) "one-sided-")) "ONE-SIDED"
                                     :else "MISMATCH"))))
        parts (cond-> [sha-str
                       (cnt-str "namespaces" namespaces)
                       (cnt-str "calls" calls)]
                (#{:matched :conflict} (:status trace))
                (conj (str "trace=" (if (= :matched (:status trace)) "matched" "CONFLICT"))))]
    (str/join "  " parts)))

(defn- fmt-speed [{:keys [status v8-ms bbp-ms reason] :as s}]
  (case status
    :ok (str "V8 " (fmt "%.1f ms" v8-ms) "  BBP " (fmt "%.1f ms" bbp-ms)
             "  (" (fmt-cmp s "faster") ")")
    :missing (str "missing (" (name (or reason :missing-samples)) ")")
    (str "CONFLICT (" (name (or reason :invalid-samples))
         (when (and v8-ms bbp-ms)
           (str "; computed V8 " (fmt "%.1f ms" v8-ms) ", BBP " (fmt "%.1f ms" bbp-ms)))
         ")")))

(defn- fmt-tree [{:keys [status v8 bbp reason] :as t}]
  (case status
    :ok (str "V8 " (fmt-mib (:bytes v8)) " (" (:samples v8) "s)"
             "  BBP " (fmt-mib (:bytes bbp)) " (" (:samples bbp) "s"
             (when (some? (:children bbp)) (str ", " (:children bbp) "ch")) ")"
             "  (" (fmt-cmp t "leaner") ")")
    :missing (str "missing (" (name (or reason :missing-sampled-tree)) ")")
    (str "CONFLICT (" (name (or reason :sampled-tree-conflict)) ")")))

(defn- fmt-peak [{:keys [status v8 bbp reason] :as p}]
  (case status
    :ok (str "V8 " (fmt-mib (:bytes v8))
             "  BBP " (fmt-mib (:bytes bbp))
             " (" (fmt "%.1f" (/ (double (:compiler-bytes bbp)) 1048576.0))
             " + " (:peak-children bbp) "x"
             (fmt "%.1f" (/ (double (:child-bytes bbp)) 1048576.0)) ")"
             "  (" (fmt-cmp p "leaner") ")")
    :missing (str "missing (" (name (or reason :missing-peak-sum)) ")")
    (str "CONFLICT (" (name (or reason :peak-sum-conflict)) ")")))

(defn format-row [{:keys [workload jobs qualifiers pairs sample-records match speed sampled-tree peak-sum
                          conflicts missing caveats status]}]
  (let [q-parts (cond-> []
                  (some? (:workload qualifiers))
                  (conj (str "workload=" (let [w (:workload qualifiers)]
                                           (if (ident? w) (name w) w))))
                  (some? (:optimize qualifiers))
                  (conj (str "opt=" (:optimize qualifiers)))
                  (some? (:macro-memory-limit qualifiers))
                  (conj (str "limit=" (:macro-memory-limit qualifiers) "B")))
        header (str workload
                    (when (seq q-parts) (str " [" (str/join ", " q-parts) "]"))
                    "  jobs=" (or jobs "n/a")
                    "  pairs=" pairs
                    (when (and (some? sample-records) (not= pairs sample-records))
                      (str "  samples=" sample-records))
                    "  status=" (name status)
                    (when (seq caveats)
                      (str "  [" (str/join "; " (map #(get caveat-labels % (name %)) caveats)) "]")))
        issues (concat (map #(str "conflict:" (name %)) conflicts)
                       (map #(str "missing:" (name %)) missing))]
    (str/join
     "\n"
     (cond-> [header]
       match (conj (str "  match:   " (fmt-match match)))
       speed (conj (str "  speed:   " (fmt-speed speed)))
       sampled-tree (conj (str "  tree:    " (fmt-tree sampled-tree)))
       peak-sum (conj (str "  peaksum: " (fmt-peak peak-sum)))
       (seq issues) (conj (str "  issues:  " (str/join ", " issues)))))))

(defn format-report [rows]
  (let [{:keys [counts caveats overall] total :rows} (summarize rows)
        count-parts (for [k status-order] (str (counts k) " " (name k)))
        caveat-parts (for [[k n] (sort-by (comp name key) caveats)]
                       (str n " " (get caveat-labels k (name k))))
        overall-line (if (= overall :bbp-faster-and-leaner)
                       (str "Overall: BBP FASTER AND LEANER (" total "/" total " matched rows)")
                       (str "Overall: NOT MET (" (:bbp-faster-and-leaner counts) "/" total
                            " definitive BBP speed+memory wins)"))]
    (str (when (seq rows)
           (str (str/join "\n\n" (map format-row rows)) "\n\n"))
         "Summary: " total " rows (" (str/join ", " count-parts) ")"
         (when (seq caveat-parts)
           (str "\nCaveats: " (str/join ", " caveat-parts)))
         "\n" overall-line "\n")))

(defn analyze-files [paths]
  (into []
        (mapcat (fn [path]
                  (analyze-doc (read-edn path) (fs/strip-ext (fs/file-name path)))))
        paths))

(defn main [args]
  (cond
    (some #{"-h" "--help"} args) (do (println usage) nil)
    (empty? args) (throw (ex-info usage {}))
    :else
    (let [rows (analyze-files args)]
      (print (format-report rows))
      (flush)
      rows)))

(when (= (fs/absolutize *file*) (some-> (System/getProperty "babashka.file") fs/absolutize))
  (main *command-line-args*))
