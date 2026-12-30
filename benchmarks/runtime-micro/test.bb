#!/usr/bin/env bb
;; Fast mock-based unit tests for benchmarks/runtime-micro.bb and support modules.
;; Invokes NO compiler, NO shadow-cljs, and NO Node.
(ns runtime-micro.test
  (:require [babashka.fs :as fs]
            [clojure.edn :as edn]
            [clojure.string :as str]
            [clojure.test :refer [deftest is testing run-tests]]))

(def here (fs/parent (fs/absolutize *file*)))
(def bench-dir (fs/parent here))
(load-file (str (fs/path bench-dir "runtime-micro.bb")))

(alias 'rm 'runtime-micro)
(alias 'policy 'runtime-micro.policy)
(alias 'build 'runtime-micro.build)
(alias 'suites 'runtime-micro.suites)

(def manifest (suites/load-manifest))

(defn quiet [f]
  (let [out (java.io.StringWriter.)
        err (java.io.StringWriter.)]
    (binding [*out* out *err* err]
      {:result (f) :out (str out) :err (str err)})))

;; ---------------------------------------------------------------------------
;; 1. Manifest integrity against actual .cljs benchmark sources

(deftest manifest-matches-cljs-sources
  (testing "manifest declares exact case counts and order matching .cljs sources"
    (is (= {:core-ops 80 :extend-ops 16 :persistent-edits 68}
           (into {} (for [s suites/suite-order]
                      [s (count (get-in manifest [:suites s :cases]))]))))
    (doseq [s suites/suite-order
            :let [adapter (suites/suite-adapters s)
                  src-path (fs/path (:dir adapter) (:source-rel adapter))
                  from-cljs (suites/extract-source-cases src-path)
                  from-manifest (get-in manifest [:suites s :cases])]]
      (is (= from-cljs from-manifest)
          (str "manifest mismatch for " (name s))))))

;; ---------------------------------------------------------------------------
;; 2. CLI parsing

(deftest cli-option-parsing
  (testing "modes and defaults"
    (let [q (rm/parse-options ["quick"])
          f (rm/parse-options ["full"])
          c (rm/parse-options ["--suite" "core-ops"])]
      (is (= [:quick 3 3 0.25 :auto] [(:mode q) (:runs q) (:rounds q) (:scale q) (:shadow-mode q)]))
      (is (= [:full 5 5 1.0 :auto] [(:mode f) (:runs f) (:rounds f) (:scale f) (:shadow-mode f)]))
      (is (= [:custom 5 5 1.0 [:core-ops]] [(:mode c) (:runs c) (:rounds c) (:scale c) (:suites c)]))))
  (testing "all flags and overrides"
    (let [o (rm/parse-options ["quick" "--light" "target/light-cljs"
                               "--baseline-bin" "target/base-cljs"
                               "--reuse-shadow" "--suite" "core-ops,persistent-edits"
                               "--case" "kw-small,amap-assoc-3"
                               "--runs" "7" "--rounds" "4" "--scale" "0.5"
                               "--instrument" "--gate" "--out" "tmp/out"])]
      (is (= :quick (:mode o)))
      (is (= 7 (:runs o)))
      (is (= 4 (:rounds o)))
      (is (= 0.5 (:scale o)))
      (is (= :reuse (:shadow-mode o)))
      (is (true? (:instrument o)))
      (is (true? (:gate o)))
      (is (= [:core-ops :persistent-edits] (:suites o)))
      (is (= ["kw-small" "amap-assoc-3"] (:cases o))))
    (is (true? (:help (rm/parse-options ["--help"]))))
    (is (true? (:help (rm/parse-options ["-h"]))))
    (is (true? (:list (rm/parse-options ["quick" "--list"]))))
    (is (= :fresh (:shadow-mode (rm/parse-options ["--fresh-shadow"]))))
    (is (= :skip (:shadow-mode (rm/parse-options ["--skip-shadow"])))))
  (testing "invalid and conflicting arguments throw"
    (doseq [bad [["bogus"]
                 ["quick" "--unknown"]
                 ["quick" "--runs" "0"]
                 ["quick" "--runs" "abc"]
                 ["quick" "--rounds" "-1"]
                 ["quick" "--scale" "0"]
                 ["quick" "--scale" "NaN"]
                 ["quick" "--out"]
                 ["quick" "--suite" ","]
                 ["quick" "--case" ""]
                 ["quick" "--runs" "3" "--runs" "5"]
                 ["--skip-shadow" "--reuse-shadow"]
                 ["--reuse-shadow" "--fresh-shadow"]
                 ["--baseline" "a.edn" "--baseline-bin" "bin"]
                 ["--profile" "kw-small" "--case" "get-small"]
                 ["--profile" "kw-small" "--gate"]]]
      (is (thrown? Exception (rm/parse-options bad)) (pr-str bad)))))

;; ---------------------------------------------------------------------------
;; 3. Static --list and suite/case selection (exact & hyphen-prefix)

(deftest selection-and-list
  (testing "all suites selected by default in canonical order"
    (let [plan (suites/select-plan manifest {})]
      (is (= [:core-ops :extend-ops :persistent-edits] (mapv :suite plan)))
      (is (= [80 16 68] (mapv (comp count :cases) plan)))
      (is (every? :all? plan))))
  (testing "suite filter preserves canonical order"
    (let [plan (suites/select-plan manifest {:suites [:persistent-edits :core-ops]})]
      (is (= [:core-ops :persistent-edits] (mapv :suite plan)))))
  (testing "exact names, hyphen prefixes, and suite-qualified selectors"
    (let [p1 (suites/select-plan manifest {:cases ["assoc-small" "ext-count"]})]
      (is (= [:core-ops :extend-ops] (mapv :suite p1)))
      (is (= ["assoc-small-existing" "assoc-small-new"] (:cases (first p1))))
      (is (= ["ext-count-vec" "ext-count-str" "ext-count-arr"] (:cases (second p1)))))
    (let [p2 (suites/select-plan manifest {:cases ["core-ops/vec-conj"]})]
      (is (= [{:suite :core-ops :id "core-ops" :cases ["vec-conj-64"] :all? false}] p2)))
    (let [p3 (suites/select-plan manifest {:suites [:persistent-edits] :cases ["amap-assoc-3"]})]
      (is (= ["amap-assoc-3-chain" "amap-assoc-3-variadic" "amap-assoc-3-transient"]
             (:cases (first p3)))))
    (let [p4 (suites/select-plan manifest {:profile "seq-walk-vec"})]
      (is (= ["seq-walk-vec-1000"] (:cases (first p4))))))
  (testing "unknown or ambiguous selectors throw"
    (doseq [bad [{:suites [:nope]}
                 {:cases ["nope"]}
                 {:cases ["kw-sma"]}
                 {:cases ["core-ops/nope"]}
                 {:suites [:extend-ops] :cases ["kw-small"]}
                 {:profile "assoc-small"}
                 {:cases ["kw-small"] :profile "kw-small"}]]
      (is (thrown? Exception (suites/select-plan manifest bad)) (pr-str bad))))
  (testing "--list prints suites/cases and exits 0 with zero builds"
    (let [{:keys [result out]} (quiet #(rm/-main ["quick" "--suite" "extend-ops" "--list"]))]
      (is (= 0 result))
      (is (str/includes? out "extend-ops (16)"))
      (is (str/includes? out "ext-count-vec"))
      (is (str/includes? out "Total: 16 cases across 1 suite(s)")))))

;; ---------------------------------------------------------------------------
;; 4. Paired orders and median-of-medians

(deftest paired-orders-and-medians
  (testing "orders reverse each pair and rotate starting position between pairs"
    (let [ord (policy/orders [:baseline :candidate :shadow] 0 6)]
      (is (= [[:baseline :candidate :shadow]
              [:shadow :candidate :baseline]
              [:candidate :shadow :baseline]
              [:baseline :shadow :candidate]
              [:shadow :baseline :candidate]
              [:candidate :baseline :shadow]]
             ord)))
    (let [ord2 (policy/orders [:candidate :shadow] 1 4)]
      (is (= [[:shadow :candidate]
              [:candidate :shadow]
              [:candidate :shadow]
              [:shadow :candidate]]
             ord2))))
  (testing "median and median-of-medians"
    (is (= 5.0 (policy/median [9 1 5])))
    (is (= 4.5 (policy/median [10 4 5 1])))
    (is (= 20.0 (policy/median-of-medians [[10 100 11] [19 20 21] [50 51 52]])))
    (is (thrown? Exception (policy/median [])))
    (is (thrown? Exception (policy/median [1 0 2])))))

;; ---------------------------------------------------------------------------
;; 5. Independent ceilings (vs baseline + vs shadow)

(defn- eval-one [base cand shadow accept gate?]
  (let [roles (cond-> []
                base (conj :baseline)
                true (conj :candidate)
                shadow (conj :shadow))
        vals-map {:baseline base :candidate cand :shadow shadow}
        job {:id "core-ops"
             :roles roles
             :cases ["kw-small"]
             :rounds 3
             :gate? gate?
             :budgets policy/default-budgets
             :measure (fn [role _]
                        {"kw-small" {:ns-per-op (vals-map role) :checksum "42"}})}]
    (first (:rows (:result (quiet #(policy/evaluate! job accept 0)))))))

(deftest independent-ceilings
  (let [{:keys [warn-ratio fail-ratio shadow-max-ratio]} policy/default-budgets]
    (is (= :pass (:status (eval-one 100.0 (* 100.0 warn-ratio) 200.0 {} true))))
    (is (= :warn (:status (eval-one 100.0 (* 100.0 fail-ratio) 200.0 {} true))))
    (is (= [:baseline] (:confirmed (eval-one 100.0 (+ 0.01 (* 100.0 fail-ratio)) 200.0 {} true))))
    ;; Passing vs baseline cannot hide breaching shadow ceiling
    (is (= :pass (:status (eval-one 125.0 125.0 100.0 {} true))))
    (is (= [:shadow] (:confirmed (eval-one 125.0 (+ 0.01 (* 100.0 shadow-max-ratio)) 100.0 {} true))))
    ;; Both ceilings breached simultaneously
    (is (= [:baseline :shadow] (:confirmed (eval-one 100.0 200.0 100.0 {} true))))))

;; ---------------------------------------------------------------------------
;; 6. Scoped :accept allowances (exact row ID, no wildcards, stale/dup rejected)

(deftest scoped-allowances
  (let [valid-ids (suites/all-row-ids manifest)
        entry {:row "core-ops/kw-small" :max-ratio 1.35 :reason "Reviewed tradeoff PR #42"}
        parse-acc #(policy/exceptions (assoc manifest :accept %) {:valid-row-ids valid-ids
                                                                  :baseline-id "abc123"})
        accept (parse-acc [entry])]
    ;; Widens baseline ceiling
    (is (= :accepted (:status (eval-one 100.0 125.0 200.0 accept true))))
    ;; Still fails if shadow ceiling is exceeded (acceptance cannot waive shadow)
    (is (= [:shadow] (:confirmed (eval-one 100.0 130.0 100.0 accept true))))
    ;; Still fails if candidate exceeds widened max-ratio
    (is (= [:baseline] (:confirmed (eval-one 100.0 140.0 200.0 accept true))))
    ;; Unrelated row does not inherit acceptance
    (let [other-acc (parse-acc [(assoc entry :row "core-ops/get-small")])]
      (is (= :fail (:status (eval-one 100.0 125.0 200.0 other-acc true)))))
    ;; Invalid, duplicate, wildcard, non-widening, or stale entries are rejected
    (doseq [bad [[entry entry]
                 [(assoc entry :row "core-ops/*")]
                 [(assoc entry :row "core-ops/kw-?")]
                 [(assoc entry :row "core-ops/nonexistent-op")]
                 [(assoc entry :baseline "stale-sha")]
                 [(assoc entry :reason "   ")]
                 [(assoc entry :max-ratio 1.15)]
                 [(assoc entry :max-ratio 1.0)]
                 [(assoc entry :max-ratio ##Inf)]
                 [(assoc entry :max-ratio ##NaN)]]]
      (is (thrown? Exception (parse-acc bad)) (pr-str bad)))))

;; ---------------------------------------------------------------------------
;; 7. Focused recheck (:noise vs confirmed :fail)

(deftest focused-recheck-noise-vs-fail
  (testing "initial spike on one case rechecks only that case and offending ref; recovers as :noise"
    (let [calls (atom [])
          measure (fn [role ks]
                    (let [n (count (swap! calls conj [role (vec ks)]))]
                      (into {}
                            (for [k ks]
                              [k {:ns-per-op (if (and (= k "get-small") (= role :candidate) (<= n 9))
                                               130.0
                                               100.0)
                                  :checksum (if (= k "kw-small") "11" "22")}]))))
          job {:id "core-ops"
               :roles [:baseline :candidate :shadow]
               :cases ["kw-small" "get-small"]
               :rounds 3
               :gate? true
               :budgets policy/default-budgets
               :measure measure}
          res (:result (quiet #(policy/evaluate! job {} 0)))
          [steady spiked] (:rows res)]
      (is (= [:pass :noise] (mapv :status [steady spiked])))
      ;; 3 rounds * 3 roles = 9 initial calls; recheck breaches BOTH baseline (1.30 > 1.15) and shadow (1.30 > 1.25) -> 9 calls?
      ;; Wait: shadow was 100.0 so 130/100=1.30 > 1.25 too! Let's check recheck calls only requested ["get-small"].
      (is (every? #(= ["get-small"] (second %)) (drop 9 @calls)))
      (is (= 1.0 (get-in spiked [:recheck :ratios :baseline])))))
  (testing "single-ceiling breach rechecks only [:candidate + breached-ref]"
    (let [calls (atom [])
          measure (fn [role ks]
                    (let [n (count (swap! calls conj [role (vec ks)]))]
                      (into {}
                            (for [k ks]
                              [k {:ns-per-op (case role
                                               :shadow 200.0
                                               :baseline 100.0
                                               :candidate (if (and (= k "get-small") (<= n 9)) 120.0 100.0))
                                  :checksum "7"}]))))
          job {:id "core-ops"
               :roles [:baseline :candidate :shadow]
               :cases ["kw-small" "get-small"]
               :rounds 3
               :gate? true
               :budgets policy/default-budgets
               :measure measure}
          res (:result (quiet #(policy/evaluate! job {} 0)))
          [steady spiked] (:rows res)]
      (is (= [:pass :noise] (mapv :status [steady spiked])))
      ;; 9 initial calls + 6 focused recheck calls (only :candidate and :baseline on "get-small")
      (is (= 15 (count @calls)))
      (is (= #{[:candidate ["get-small"]] [:baseline ["get-small"]]}
             (set (drop 9 @calls))))))
  (testing "persistent regression repeats breach on recheck -> :fail"
    (let [job {:id "core-ops"
               :roles [:baseline :candidate :shadow]
               :cases ["kw-small"]
               :rounds 3
               :gate? true
               :budgets policy/default-budgets
               :measure (fn [role _]
                          {"kw-small" {:ns-per-op (if (= role :candidate) 130.0 100.0)
                                       :checksum "99"}})}
          res (:result (quiet #(policy/evaluate! job {} 0)))
          row (first (:rows res))]
      (is (= :fail (:status row)))
      (is (= [:baseline :shadow] (sort (:confirmed row)))))))

;; ---------------------------------------------------------------------------
;; 8. Fail-closed validation (NaN, non-positive, missing/extra cases, checksum mismatch)

(deftest fail-closed-validation
  (testing "invalid samples abort on first bad call"
    (doseq [bad [{}
                 {"kw-small" {:ns-per-op 0.0 :checksum "1"}}
                 {"kw-small" {:ns-per-op -5.0 :checksum "1"}}
                 {"kw-small" {:ns-per-op nil :checksum "1"}}
                 {"kw-small" {:ns-per-op ##NaN :checksum "1"}}
                 {"kw-small" {:ns-per-op ##Inf :checksum "1"}}
                 {"kw-small" {:ns-per-op 10.0 :checksum ""}}
                 {"kw-small" {:ns-per-op 10.0 :checksum nil}}
                 {"kw-small" {:ns-per-op 10.0 :checksum "1"} "extra" {:ns-per-op 1.0 :checksum "2"}}]]
      (let [calls (atom 0)
            job {:id "core-ops"
                 :roles [:candidate :shadow]
                 :cases ["kw-small"]
                 :rounds 3
                 :gate? true
                 :measure (fn [_ _] (swap! calls inc) bad)}]
        (is (thrown? Exception (policy/evaluate! job {} 0)) (pr-str bad))
        (is (= 1 @calls)))))
  (testing "checksum mismatch between roles fails closed"
    (let [job {:id "core-ops"
               :roles [:candidate :shadow]
               :cases ["kw-small"]
               :rounds 3
               :gate? true
               :measure (fn [role _]
                          {"kw-small" {:ns-per-op 10.0
                                       :checksum (if (= role :candidate) "100" "101")}})}]
      (is (thrown-with-msg? Exception #"Checksums of core-ops/kw-small differ"
                            (policy/evaluate! job {} 0)))))
  (testing "checksum mismatch across rounds of same role fails closed"
    (let [n (atom 0)
          job {:id "core-ops"
               :roles [:candidate]
               :cases ["kw-small"]
               :rounds 3
               :gate? true
               :measure (fn [_ _]
                          {"kw-small" {:ns-per-op 10.0
                                       :checksum (str (swap! n inc))}})}]
      (is (thrown-with-msg? Exception #"Checksums of core-ops/kw-small differ"
                            (policy/evaluate! job {} 0)))))
  (testing "output parsers handle valid rows"
    (is (= {"kw-small" {:ns-per-op 12.5 :checksum "999"}}
           (suites/parse-time-rows "kw-small\t12.50\t999\n")))
    (is (= {"amap-assoc-3-chain" {:bytes-per-op 256.0 :batch 1000 :checksum "77"}}
           (suites/parse-alloc-rows "amap-assoc-3-chain\t256\t1000\t77\n")))
    (is (= {"amap-assoc-3-chain" {:slices 1.0 :amap-cells 2.0 :hmap-cells 0.0
                                  :trie-nodes 0.0 :vec-cells 0.0 :transients 0.0 :checksum "77"}}
           (suites/parse-copy-rows "amap-assoc-3-chain\t1.00\t2.00\t0.00\t0.00\t0.00\t0.00\t77\n")))))

;; ---------------------------------------------------------------------------
;; 9. End-to-end -main exit codes (0 / 1 / 2) and atomic EDN/Markdown output

(deftest end-to-end-exit-codes-and-reports
  (fs/with-temp-dir [tmp]
    (let [run-mock
          (fn [label extra-args measure-fn]
            (let [prefix (str (fs/path tmp label))
                  args (into ["quick" "--suite" "core-ops" "--case" "kw-small"
                              "--gate" "--out" prefix]
                             extra-args)
                  {:keys [result]}
                  (with-redefs [rm/exclusive-run! rm/execute!
                                build/resolve-light-binary (constantly "/mock/light-cljs")
                                build/resolve-baseline-binary (fn [{:keys [baseline-bin]}] baseline-bin)
                                build/environment-metadata (constantly {:date "2026-12-29" :os "test" :arch "arm64" :cpus 8})
                                suites/prepare-suite! (fn [s _] {:suite s :sizes {:candidate {:bench {:raw 100 :gzip 50 :brotli 40}}}})
                                suites/measure-suite-role! (fn [_ role cases _ _ & _]
                                                             {:rows (measure-fn role cases) :load [0.5 0.4 0.3]})]
                    (quiet #(rm/-main args)))
                  edn-path (str prefix ".edn")
                  md-path (str prefix ".md")
                  report (when (fs/exists? edn-path) (edn/read-string (slurp edn-path)))]
              {:exit result
               :report report
               :md (when (fs/exists? md-path) (slurp md-path))}))]
      ;; Exit 0: pass
      (let [{:keys [exit report md]}
            (run-mock "pass" [] (fn [_ _] {"kw-small" {:ns-per-op 100.0 :checksum "42"}}))]
        (is (= 0 exit))
        (is (= :pass (:status report)))
        (is (= :pass (get-in report [:groups 0 :rows 0 :status])))
        (is (str/includes? md "# Runtime micro-benchmark report"))
        (is (str/includes? md "kw-small")))

      ;; Exit 1: confirmed regression vs shadow in --gate mode
      (let [{:keys [exit report]}
            (run-mock "fail-shadow" []
                      (fn [role _]
                        {"kw-small" {:ns-per-op (if (= role :candidate) 140.0 100.0)
                                     :checksum "42"}}))]
        (is (= 1 exit))
        (is (= :fail (:status report)))
        (is (= :fail (get-in report [:groups 0 :rows 0 :status]))))

      ;; Exit 0: transient noise recovers on focused recheck
      (let [cand-calls (atom 0)
            {:keys [exit report]}
            (run-mock "noise" []
                      (fn [role _]
                        {"kw-small" {:ns-per-op (if (and (= role :candidate) (<= (swap! cand-calls inc) 3))
                                                  140.0 100.0)
                                     :checksum "42"}}))]
        (is (= 0 exit))
        (is (= :pass (:status report)))
        (is (= :noise (get-in report [:groups 0 :rows 0 :status]))))

      ;; Exit 2: checksum mismatch
      (let [{:keys [exit report]}
            (run-mock "bad-ck" []
                      (fn [role _]
                        {"kw-small" {:ns-per-op 100.0
                                     :checksum (if (= role :candidate) "42" "99")}}))]
        (is (= 2 exit))
        (is (= :error (:status report))))

      ;; Exit 2: NaN sample
      (let [{:keys [exit report]}
            (run-mock "bad-nan" []
                      (fn [role _]
                        {"kw-small" {:ns-per-op (if (= role :candidate) ##NaN 100.0)
                                     :checksum "42"}}))]
        (is (= 2 exit))
        (is (= :error (:status report))))

      ;; Static --baseline FILE.edn comparison (reusing pass.edn as baseline)
      (let [base-edn (str (fs/path tmp "pass.edn"))
            {:keys [exit report]}
            (run-mock "vs-static-fail" ["--baseline" base-edn "--skip-shadow"]
                      (fn [_ _] {"kw-small" {:ns-per-op 125.0 :checksum "42"}}))]
        (is (= 1 exit))
        (is (= :fail (:status report)))
        (is (= [:baseline] (get-in report [:groups 0 :rows 0 :confirmed]))))

      ;; Exit 2: invalid CLI args
      (is (= 2 (:result (quiet #(rm/-main ["invalid-mode"]))))))))

(when (= (fs/absolutize *file*)
         (some-> (System/getProperty "babashka.file") fs/absolutize))
  (let [{:keys [fail error]} (run-tests 'runtime-micro.test)]
    (System/exit (if (zero? (+ fail error)) 0 1))))
