#!/usr/bin/env bb
(require '[clojure.string :as str])

(defn blood-str [s]
  (let [sb (StringBuilder. (+ (count s) 8))]
    (.append sb \")
    (dotimes [i (count s)]
      (let [c (.charAt ^String s i)]
        (cond
          (= c \\) (.append sb "\\\\")
          (= c \") (.append sb "\\\"")
          (= c \$) (.append sb "$$")
          (= c \newline) (.append sb "\\n")
          (= c \return) (.append sb "\\r")
          (= c \tab) (.append sb "\\t")
          :else (.append sb c))))
    (.append sb \")
    (.toString sb)))

(defn bucket-key [^String s]
  (if (empty? s) 0 (bit-and (int (.charAt s 0)) 0xff)))

(def analyzer-lines (str/split-lines (slurp "src/analyzer.rs")))

;; 1. Parse enum CoreFnId variants (lines 33..765)
(def variants
  (let [start (first (keep-indexed #(when (str/starts-with? %2 "pub enum CoreFnId {") %1) analyzer-lines))]
    (loop [i (inc start) acc []]
      (let [line (str/trim (nth analyzer-lines i))]
        (if (= line "}")
          acc
          (if-let [m (re-matches #"([A-Z][A-Za-z0-9_]*)," line)]
            (recur (inc i) (conj acc (second m)))
            (recur (inc i) acc)))))))

;; 2. Parse CoreFnId::resolve arms (handles multi-string `|` patterns and multiline blocks)
(def resolve-pairs
  (let [start (first (keep-indexed #(when (str/includes? %2 "fn resolve(name: &str)") %1) analyzer-lines))
        end (first (keep-indexed #(when (and (> %1 start) (str/includes? %2 "_ => return None,")) %1) analyzer-lines))
        body (-> (str/join " " (map str/trim (subvec (vec analyzer-lines) (+ start 2) end)))
                 (str/replace #"}" "},"))]
    (vec (for [arm (str/split body #",")
               :let [t (str/trim arm)]
               :when (str/includes? t "=>")
               :let [[lhs rhs] (str/split t #"=>" 2)
                     v-match (re-find #"Self::([A-Z][A-Za-z0-9_]*)" rhs)]
               :when v-match
               [_ k] (re-seq #"\"((?:\\.|[^\"\\])*)\"" lhs)]
           [k (second v-match)]))))

;; 3. Parse CoreFnId::runtime_name arms (lines 1586..2319)
(def runtime-pairs
  (let [start (first (keep-indexed #(when (str/includes? %2 "fn runtime_name(self)") %1) analyzer-lines))]
    (loop [i (inc start) acc []]
      (let [line (nth analyzer-lines i)]
        (if (= (str/trim line) "}")
          acc
          (if-let [[_ v k] (re-find #"Self::([A-Z][A-Za-z0-9_]*)\s*=>\s*\"((?:\\.|[^\"\\])*)\"" line)]
            (recur (inc i) (conj acc [v k]))
            (recur (inc i) acc)))))))

;; 4. Parse CoreFnId::accepts_direct_arity (lines 1507..1585)
(def arity-block
  (let [start (first (keep-indexed #(when (str/includes? %2 "fn accepts_direct_arity(self") %1) analyzer-lines))
        end (first (keep-indexed #(when (and (> %1 start) (= (str/trim %2) "}")) %1) analyzer-lines))
        body (str/join "\n" (subvec (vec analyzer-lines) (+ start 2) (dec end)))]
    (for [arm (str/split body #",(?![^{]*\})")]
      arm)))

(defn parse-arity-rules [lines]
  (let [start (first (keep-indexed #(when (str/includes? %2 "fn accepts_direct_arity(self") %1) lines))
        text (str/join "\n" (subvec (vec lines) (+ start 2) (+ start 75)))
        raw-arms (str/split text #"(?<=,)\s*(?=Self::|_)")]
    (vec (keep (fn [arm]
                 (let [t (str/trim arm)
                       t (str/replace t #",\s*$" "")]
                   (when (and (not (empty? t)) (str/includes? t "=>"))
                     (let [[lhs rhs] (str/split t #"=>" 2)
                           lhs (str/trim lhs)
                           rhs (str/trim rhs)]
                       (when (not= lhs "_")
                         (let [vs (mapv second (re-seq #"Self::([A-Z][A-Za-z0-9_]*)" lhs))
                               cond-str (cond
                                          (re-matches #"arity == (\d+)" rhs)
                                          (str "arity == " (second (re-matches #"arity == (\d+)" rhs)))
                                          (re-matches #"arity >= (\d+)" rhs)
                                          (str "arity >= " (second (re-matches #"arity >= (\d+)" rhs)))
                                          (re-matches #"arity <= (\d+)" rhs)
                                          (str "arity <= " (second (re-matches #"arity <= (\d+)" rhs)))
                                          (re-matches #"matches!\(arity, (\d+) \| (\d+)\)" rhs)
                                          (let [[_ a b] (re-matches #"matches!\(arity, (\d+) \| (\d+)\)" rhs)]
                                            (str "arity == " a " || arity == " b))
                                          :else "true")]
                           [vs cond-str]))))))
               raw-arms))))

(def arity-rules (parse-arity-rules analyzer-lines))

;; 5. Parse core_operations.tsv row order
(def tsv-variants
  (->> (str/split-lines (slurp "src/core_operations.tsv"))
       (remove #(or (str/blank? %) (str/starts-with? % ";")))
       (mapv #(first (str/split % #"\t")))))

(when (not= (count variants) (count tsv-variants))
  (binding [*out* *err*]
    (println "ERROR: variants count" (count variants) "!= tsv rows" (count tsv-variants)))
  (System/exit 1))

(def sb (StringBuilder.))
(.append sb "// Generated by experiments/blood-cljs/scripts/gen_core_fn_id.bb — do not edit by hand.\n")
(.append sb "namespace light_cljs.core_fn_id\n\n")
(.append sb "@derive(Copy, Eq, Hash, Show)\npub enum CoreFnId {\n")
(doseq [v variants]
  (.append sb (str "    " v "\n")))
(.append sb "}\n\n")

(.append sb (format "pub fn all_count() -> u64 { %d }\n\n" (count tsv-variants)))

;; Sharded resolve(name: str) -> Option<CoreFnId>
(let [groups (sort-by key (group-by #(bucket-key (first %)) resolve-pairs))]
  (doseq [[b xs] groups]
    (.append sb (format "priv fn resolve_b%d(name: str) -> Option<CoreFnId> {\n    match name {\n" b))
    (doseq [[k v] xs]
      (.append sb (format "        %s => .Some(.%s)\n" (blood-str k) v)))
    (.append sb "        _ => .None\n    }\n}\n\n"))
  (.append sb "pub fn CoreFnId.resolve(name: str) -> Option<CoreFnId> {\n")
  (.append sb "    if name.len() == 0 { return .None }\n")
  (.append sb "    match name.byte(0) {\n")
  (doseq [[b _] groups]
    (.append sb (format "        %d => resolve_b%d(name)\n" b b)))
  (.append sb "        _ => .None\n    }\n}\n\n"))

;; Chunked variant_name
(let [chunks (vec (partition-all 150 (map-indexed vector variants)))]
  (.append sb "pub fn CoreFnId.variant_name(id: CoreFnId) -> str {\n    match id {\n")
  (doseq [v variants]
    (.append sb (format "        .%s => %s\n" v (blood-str v))))
  (.append sb "    }\n}\n\n"))

;; runtime_name
(.append sb "pub fn CoreFnId.runtime_name(id: CoreFnId) -> str {\n    match id {\n")
(doseq [[v k] runtime-pairs]
  (.append sb (format "        .%s => %s\n" v (blood-str k))))
(.append sb "    }\n}\n\n")

;; table_row (matching core_operations.tsv exact row order)
(.append sb "pub fn CoreFnId.table_row(id: CoreFnId) -> u64 {\n    match id {\n")
(doseq [[idx v] (map-indexed vector tsv-variants)]
  (.append sb (format "        .%s => %d\n" v idx)))
(.append sb "    }\n}\n\n")

;; from_row (sharded by hundreds to keep functions compact)
(let [groups (vec (partition-all 100 (map-indexed vector tsv-variants)))]
  (doseq [[gi chunk] (map-indexed vector groups)]
    (.append sb (format "priv fn from_row_%d(row: u64) -> Option<CoreFnId> {\n    match row {\n" gi))
    (doseq [[idx v] chunk]
      (.append sb (format "        %d => .Some(.%s)\n" idx v)))
    (.append sb "        _ => .None\n    }\n}\n\n"))
  (.append sb "pub fn CoreFnId.from_row(row: u64) -> Option<CoreFnId> {\n")
  (.append sb "    match row / 100 {\n")
  (doseq [gi (range (count groups))]
    (.append sb (format "        %d => from_row_%d(row)\n" gi gi)))
  (.append sb "        _ => .None\n    }\n}\n\n"))

;; accepts_direct_arity
(.append sb "pub fn CoreFnId.accepts_direct_arity(id: CoreFnId, arity: u64) -> bool {\n    match id {\n")
(doseq [[vs cond-str] arity-rules]
  (.append sb "        ")
  (.append sb (str/join " | " (map #(str "." %) vs)))
  (.append sb (format " => %s\n" cond-str)))
(.append sb "        _ => true\n    }\n}\n")

(spit "experiments/blood-cljs/src/core_fn_id.blood" (.toString sb))
(println (format "Generated core_fn_id.blood: %d variants, %d resolve arms, %d runtime names, %d tsv rows, %d arity rules"
                 (count variants) (count resolve-pairs) (count runtime-pairs) (count tsv-variants) (count arity-rules)))
