#!/usr/bin/env bb
(require '[babashka.process :as p]
         '[babashka.fs :as fs]
         '[clojure.string :as str])

(def repo-root (str (fs/canonicalize ".")))
(def rust-bin (str repo-root "/target/release/examples/blood_diff_oracle"))
(def blood-bin (str repo-root "/experiments/blood-lexer-parser/target/light_cljs_blood"))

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
        (println "FAILED:" cmd args "exit=" (:exit res) "\n" (:err res)))
      (System/exit 1))
    (:out res)))

(defn compare-outputs! [label rust-out blood-out]
  (if (= rust-out blood-out)
    (println (format "[PASS] %-40s (exact match, %d bytes)" label (count rust-out)))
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

;; 1. All .cljs and .cljc fixture files in tests/fixtures/
(def fixture-files
  (->> (fs/glob (str repo-root "/tests/fixtures") "**.{cljs,cljc}")
       (map str)
       sort
       vec))

(println (format "Differential testing across %d fixture files..." (count fixture-files)))
(compare-outputs!
 (format "fixtures tokens (%d files)" (count fixture-files))
 (run-cmd rust-bin (into ["dump-tokens"] fixture-files) nil)
 (run-cmd blood-bin (into ["dump-tokens"] fixture-files) nil))

(compare-outputs!
 (format "fixtures AST/errors (%d files)" (count fixture-files))
 (run-cmd rust-bin (into ["dump-ast"] fixture-files) nil)
 (run-cmd blood-bin (into ["dump-ast"] fixture-files) nil))

;; 2. Reference parser_literals.tsv (90+ JVM tools.reader reference cases)
(def lit-hexes
  (->> (str/split-lines (slurp (str repo-root "/tests/reference/parser_literals.tsv")))
       (remove #(or (str/blank? %) (str/starts-with? % "#")))
       (map #(first (str/split % #"\t")))
       vec))

(let [stdin-str (str (str/join "\n" lit-hexes) "\n")]
  (compare-outputs!
   (format "parser_literals.tsv tokens (%d)" (count lit-hexes))
   (run-cmd rust-bin ["diff-hex-tokens"] stdin-str)
   (run-cmd blood-bin ["diff-hex-tokens"] stdin-str))
  (compare-outputs!
   (format "parser_literals.tsv AST (%d)" (count lit-hexes))
   (run-cmd rust-bin ["diff-hex-ast"] stdin-str)
   (run-cmd blood-bin ["diff-hex-ast"] stdin-str)))

;; 3. Reference reader-sources.tsv (7 pinned ClojureScript reader sources)
(def reader-src-hexes
  (->> (str/split-lines (slurp (str repo-root "/tests/reference/reader-sources.tsv")))
       (remove #(or (str/blank? %) (str/starts-with? % "#")))
       (map #(nth (str/split % #"\t") 3))
       vec))

(let [stdin-str (str (str/join "\n" reader-src-hexes) "\n")]
  (compare-outputs!
   (format "reader-sources.tsv tokens (%d)" (count reader-src-hexes))
   (run-cmd rust-bin ["diff-hex-tokens"] stdin-str)
   (run-cmd blood-bin ["diff-hex-tokens"] stdin-str))
  (compare-outputs!
   (format "reader-sources.tsv AST (%d)" (count reader-src-hexes))
   (run-cmd rust-bin ["diff-hex-ast"] stdin-str)
   (run-cmd blood-bin ["diff-hex-ast"] stdin-str)))

;; 4. All 63,488 valid BMP scalars (whitespace + digit classification + signed digit)
(def bmp-cases
  (let [sb (StringBuilder.)]
    (doseq [cp (range 0 0x10000)
            :when (not (<= 0xd800 cp 0xdfff))]
      (let [ch (String. (Character/toChars cp))]
        (.append sb (to-hex ch))
        (.append sb "\n")
        (.append sb (to-hex (str ch ":kw")))
        (.append sb "\n")
        (.append sb (to-hex (str "-" ch ":kw")))
        (.append sb "\n")))
    (.toString sb)))

(compare-outputs!
 "exhaustive BMP tokens (190,464 cases)"
 (run-cmd rust-bin ["diff-hex-tokens"] bmp-cases)
 (run-cmd blood-bin ["diff-hex-tokens"] bmp-cases))

;; 5. Every UTF-8 prefix truncation of tests/fixtures/parser_forms.cljs + malformed 3-tuples
(def parser-forms-src (slurp (str repo-root "/tests/fixtures/parser_forms.cljs")))
(def trunc-hexes
  (let [n (.length ^String parser-forms-src)]
    (loop [i 0 acc []]
      (if (> i n)
        acc
        (let [sub (.substring ^String parser-forms-src 0 i)
              next-i (if (< i n)
                       (+ i (Character/charCount (.codePointAt ^String parser-forms-src i)))
                       (inc n))]
          (recur next-i (conj acc (to-hex sub))))))))

(def fragments ["λ" "😀" "1" "0x" ":" "(" ")" "[" "]" "{" "}" "\"" "\\" "#_" "'" "#?" "#(" "%&rest" "," "\n" ";" "#=" "##"])
(def combo-hexes
  (vec (for [a fragments b fragments c fragments]
         (to-hex (str a b c)))))

(let [all-edge (str (str/join "\n" (concat trunc-hexes combo-hexes)) "\n")
      total (+ (count trunc-hexes) (count combo-hexes))]
  (compare-outputs!
   (format "truncations + 3-combos tokens (%d)" total)
   (run-cmd rust-bin ["diff-hex-tokens"] all-edge)
   (run-cmd blood-bin ["diff-hex-tokens"] all-edge))
  (compare-outputs!
   (format "truncations + 3-combos AST (%d)" total)
   (run-cmd rust-bin ["diff-hex-ast"] all-edge)
   (run-cmd blood-bin ["diff-hex-ast"] all-edge)))

(println "\nALL DIFFERENTIAL ORACLE CHECKS PASSED WITH 100% BIT-FOR-BIT PARITY!")
