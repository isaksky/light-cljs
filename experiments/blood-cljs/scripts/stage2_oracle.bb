#!/usr/bin/env bb
(require '[babashka.process :as p]
         '[babashka.fs :as fs]
         '[clojure.string :as str])

(def repo-root (str (fs/canonicalize ".")))
(def rust-bin (str repo-root "/target/release/examples/blood_stage2_oracle"))
(def blood-bin (str repo-root "/experiments/blood-cljs/target/blood_cljs"))

(defn to-hex [^String s]
  (let [bs (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bs)))]
    (dotimes [i (alength bs)]
      (.append sb (format "%02x" (bit-and (aget bs i) 0xff))))
    (.toString sb)))

(defn run-cmd [cmd args stdin-str]
  (let [res (apply p/shell {:in stdin-str :out :string :err :string :continue true}
                   cmd args)]
    (when (not= 0 (:exit res))
      (binding [*out* *err*]
        (println "FAILED:" cmd (take 5 args) "exit=" (:exit res) "\n" (:err res)))
      (System/exit 1))
    (:out res)))

(defn compare-outputs! [label rust-out blood-out]
  (if (= rust-out blood-out)
    (println (format "[PASS] %-44s (exact match, %d bytes)" label (count rust-out)))
    (let [r-lines (str/split-lines rust-out)
          b-lines (str/split-lines blood-out)
          n (max (count r-lines) (count b-lines))]
      (println (format "[FAIL] %s: Rust %d lines vs Blood %d lines" label (count r-lines) (count b-lines)))
      (loop [i 0 shown 0]
        (when (and (< i n) (< shown 15))
          (let [rl (get r-lines i "<EOF>")
                bl (get b-lines i "<EOF>")]
            (if (not= rl bl)
              (do
                (println (format "  line %d:\n    RUST : %s\n    BLOOD: %s" (inc i) rl bl))
                (recur (inc i) (inc shown)))
              (recur (inc i) shown)))))
      (System/exit 1))))

;; 1. Collect all fixture files + compiler_libraries
(def fixture-files
  (->> (fs/glob (str repo-root "/tests/fixtures") "**.{cljs,cljc}")
       (map str)
       sort
       vec))

(def lib-files
  (->> (fs/glob (str repo-root "/src/compiler_libraries") "**.{cljs,cljc}")
       (map str)
       sort
       vec))

(def all-files (vec (sort (concat fixture-files lib-files))))
(println (format "Stage 2 differential testing across %d files (%d fixtures + %d compiler_libraries)..."
                 (count all-files) (count fixture-files) (count lib-files)))

;; 2. CLJC selection across all files
(compare-outputs!
 (format "select files (%d)" (count all-files))
 (run-cmd rust-bin (into ["dump-select"] all-files) nil)
 (run-cmd blood-bin (into ["stage2-dump-select"] all-files) nil))

;; 3. Lowering across all files
(compare-outputs!
 (format "lower files (%d)" (count all-files))
 (run-cmd rust-bin (into ["dump-lower"] all-files) nil)
 (run-cmd blood-bin (into ["stage2-dump-lower"] all-files) nil))

;; 4. cljc_prefixes.rs cases + :lcljs warnings + error cases
(def cljc-cases
  ["[#_ #?@(:clj [1 2]) 3]"
   "'[0 ^:private #?@(:clj [x y]) z]"
   "'[0 '#?@(:clj [1 2]) 3]"
   "[#_ #?(:clj 1) 2 3]"
   "[#_ #?(:cljs 1) 2 3]"
   "[#_ #?@(:cljs [1 2]) 3]"
   "[#_ #?@(:cljs [1 2])]"
   "[#_ #?@(:cljs [nil (inc 1)])]"
   "[#_ #?@(:cljs []) 3 4]"
   "'[0 '#?(:clj 1) 2 3]"
   "'[0 '#?(:cljs 1) 2 3]"
   "'[0 '#?@(:cljs [1 2]) 3]"
   "'[0 ''#?@(:clj [1 2]) 3 4]"
   "[#_ '#?@(:clj [1 2]) 3 4]"
   "[#_ #_ #?@(:clj [1 2]) 3 4 5]"
   "[#_ #_ #?@(:clj [1 2]) '#?@(:clj [3]) 4 5 6]"
   "[(meta (first '[^:private #?@(:clj [x y]) z]))]"
   "[(meta (first '[^:private #?@(:cljs [x y]) z]))]"
   "'[^:private #?@(:cljs [x y]) z]"
   "[#?(:clj [#_ #?(:clj 1) 2] :cljs 7) 8]"
   "[#?(:clj #_ #unknown/tag 1 2 :cljs 7) 8]"
   "[#_ [#_ #?@(:clj [1]) 2 3] 4]"
   "'#?(:clj 1) 2"
   "''#?(:clj 1) 2"
   "[(meta '^:private #?(:clj x) z)]"
   "[#?(:lcljs 1) 2]"
   "[#?(:clj 0 :lcljs 1 :cljs 2 :default 3)]"
   "[#?(:clj 0 :cljs 2 :lcljs 1)]"
   "[#?(:default 3 :lcljs 1)]"
   "[#?@(:lcljs [1 2] :cljs [3]) 4]"
   "[#?(:lcljs #_ 0 1 :cljs 2) 3]"
   "[#_ #?(:lcljs 1) 2 3]"
   ;; unreachable :lcljs warnings
   "[#?(:lcljs 1 :lcljs 2)]"
   "[#?(:cljs 1 :lcljs 2)]"
   "[#?(:default 1 :lcljs 2)]"
   "[#_ #?(:cljs 1 :lcljs 2) 3]"
   ;; selection errors
   "[0 '#?@(:cljs 1) 2]"
   "[0 ^:private #?@(:cljs 1) z]"
   "[#_ #?@(:cljs 1) 2]"
   "#_ #?(:clj 1)"
   "'#?(:clj 1)"
   "'[0 '#?@(:clj [1])]"
   "'[0 ^:private #?@(:clj [x])]"
   "{:a #?(:clj 1)}"
   "#?@(:cljs [1 2])"])

(let [stdin-str (str (str/join "\n" (map to-hex cljc-cases)) "\n")]
  (compare-outputs!
   (format "cljc_prefixes select (%d)" (count cljc-cases))
   (run-cmd rust-bin ["diff-hex-select"] stdin-str)
   (run-cmd blood-bin ["stage2-diff-hex-select"] stdin-str))
  (compare-outputs!
   (format "cljc_prefixes lower (%d)" (count cljc-cases))
   (run-cmd rust-bin ["diff-hex-lower"] stdin-str)
   (run-cmd blood-bin ["stage2-diff-hex-lower"] stdin-str)))

;; 5. Comprehensive reader lowering corpus
(def reader-cases
  ["nil"
   "true"
   "false"
   "0"
   "-0"
   "+42"
   "0x2a"
   "0XFF"
   "077"
   "16rff"
   "2r1010"
   "36rz"
   "9223372036854775807"
   "-9223372036854775808"
   "9223372036854775808"
   "123456789012345678901234567890N"
   "42N"
   "10/2"
   "-10/5"
   "1/2"
   "#_ 1/2 3"
   "#_ -2/4 3"
   "#_ 999999999999999999999999999999/3 1"
   "1.5"
   "+1.5"
   "1."
   "1.e5"
   "-0.0"
   "1e309"
   "1e-400"
   "1.25M"
   "0.00M"
   "1e-3M"
   "##Inf"
   "##-Inf"
   "##NaN"
   "\"hello\\n\\t\\r\\b\\f\\\"\\\\\""
   "\"\\ud800\\udc00\\udfff\""
   "\"😀\""
   "\\newline"
   "\\space"
   "\\a"
   ":kw"
   ":ns/kw"
   "::local"
   "::a/x"
   "::missing/x"
   "#"
   "#\"abc\\d+\""
   "#inst \"1970-01-01T00:00:00Z\""
   "#inst \"2024-02-29T12:34:56.789+05:30\""
   "#inst \"0000-01-01T00:00:00Z\""
   "#inst \"bad\""
   "#uuid \"00000000-0-0-0-a\""
   "#uuid \"550E8400-E29B-41D4-A716-446655440000\""
   "#uuid \"not-a-uuid\""
   "#js [1 2 3]"
   "#js {:a 1 \"b\" 2}"
   "#js {1 2}"
   "#queue [1 2]"
   "#unknown/tag 1"
   "#:foo{:a 1 :_/b 2 c 3}"
   "#::{:a 1 :_/b 2}"
   "#::a{:x 1 :a/x 2}"
   "#:foo{1 2 1 3}"
   "{1 2 1.0 3}"
   "{1 2 1N 3}"
   "{1 2 2/2 3}"
   "{1 2 1.0M 3}"
   "{#_ 1/2 :a #_ 2/4 :b}"
   "^:outer ^{:inner 2} [1]"
   "^\"Type\" foo"
   "^String foo"
   "^:k 42"
   "^123 foo"
   "`[a/x + same r inc Exception Foo. local]"
   "`[x# x# ~y ~@zs]"
   "`(if ~a ~b ~c)"
   "`#js [1 2]"
   "`^{:tag t} (a b)"
   "`()"
   "`{}"
   "`#{}"
   "`~@x"
   "#(vector % #_ %3 %&)"
   "#(+ %1 %2/1 %0 %-1)"
   "#(do #(+ %1 %2))"
   "%1"
   "#(+ %1025)"
   "#(+ %1/2)"
   "#=(+ 1 2 3)"
   "#=(cljs.core/- 10 3 2)"
   "#=(- 5)"
   "#=(* 6 7)"
   "#=(inc 9)"
   "#=(dec 9)"
   "#=(+ #=(* 2 3) 4)"
   "#=()"
   "#=42"
   "#=(/ 1 2)"
   "#=(inc 1 2)"
   "#=(-)"
   "#=(+ 1.5 2)"
   "#=(+ 9007199254740991 1)"
   "#=(+ 999999999999999999 0)"
   "#=(1 2)"
   "#_ #=(/ 1 2) 7"
   "'a"
   "@x"
   "#'y"
   "~x"
   "~@xs"
   "[#_ 1 #_ 2 3]"
   "{:a #_ 1 2}"
   "(#_ 1)"
   ""])

(let [stdin-str (str (str/join "\n" (map to-hex reader-cases)) "\n")]
  (compare-outputs!
   (format "reader corpus lower default (%d)" (count reader-cases))
   (run-cmd rust-bin ["diff-hex-lower"] stdin-str)
   (run-cmd blood-bin ["stage2-diff-hex-lower"] stdin-str))
  (compare-outputs!
   (format "reader corpus lower ctx (%d)" (count reader-cases))
   (run-cmd rust-bin ["diff-hex-lower-ctx"] stdin-str)
   (run-cmd blood-bin ["stage2-diff-hex-lower-ctx"] stdin-str)))

;; 6. value_hash, compiler_names, core_metadata, NamespaceView::qualify
(compare-outputs!
 "hashes, names, metadata, qualify"
 (run-cmd rust-bin ["dump-hashes"] nil)
 (run-cmd blood-bin ["stage2-dump-hashes"] nil))

;; 7. Head-to-head Stage 2 benchmark across all files
(println "\nBenchmarking Stage 2 (parse + select + lower)...")
(let [rust-bench (str/trim (run-cmd rust-bin (into ["bench-stage2"] all-files) nil))
      blood-bench (str/trim (run-cmd blood-bin (into ["stage2-bench"] all-files) nil))]
  (println " " rust-bench)
  (println " " blood-bench))

(println "\nALL STAGE 2 DIFFERENTIAL ORACLE CHECKS PASSED WITH 100% PARITY!")
