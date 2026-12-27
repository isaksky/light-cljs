#!/usr/bin/env bb
;; Generate Blood embedded runtime data modules from src/js_runtime.js and
;; target/release/build/light-cljs-*/out/{js_runtime.js,js_dev_runtime.js,runtime-facts.tsv,terse_runtime.rs}.
;; Run from repo root: bb experiments/blood-cljs/scripts/gen_runtime_assets.bb

(require '[clojure.java.io :as io]
         '[clojure.string :as str])
(import '[java.security MessageDigest])

(defn sha256-hex [^bytes bs]
  (let [md (MessageDigest/getInstance "SHA-256")
        dig (.digest md bs)]
    (apply str (map #(format "%02x" (bit-and % 0xff)) dig))))

(defn dev-runtime-key-digest [^bytes runtime]
  ;; runtime_key.blood fingerprints the domain and runtime as tagged,
  ;; length-prefixed UTF-8. Keep the precomputed value with its source.
  (let [domain (.getBytes "light-cljs dev runtime 1" "UTF-8")
        buf (doto (java.nio.ByteBuffer/allocate (+ 18 (alength domain) (alength runtime)))
              (.order java.nio.ByteOrder/LITTLE_ENDIAN)
              (.put (byte 1)) (.putLong (alength domain)) (.put domain)
              (.put (byte 3)) (.putLong (alength runtime)) (.put runtime))
        words (re-seq #".{8}" (sha256-hex (.array buf)))]
    (str "pub const DEV_RUNTIME_KEY_DIGEST: light_cljs.sha256.Digest = light_cljs.sha256.Digest {\n"
         (str/join ",\n" (map-indexed #(str "    d" %1 ": 0x" %2) words))
         "\n}\n\n")))

(defn find-out-dir []
  (let [root (io/file "target/release/build")
        ;; Cargo can group build outputs by package or use flat hash-suffixed dirs.
        dirs (->> (concat (filter #(str/starts-with? (.getName %) "light-cljs-") (.listFiles root))
                          (.listFiles (io/file root "light-cljs")))
                  (filter #(and (.exists (io/file % "out/terse_runtime.rs"))
                                (.exists (io/file % "out/runtime-facts.tsv"))
                                (.exists (io/file % "out/js_runtime.js"))))
                  (sort-by #(.lastModified (io/file % "out/terse_runtime.rs"))))]
    (when (empty? dirs)
      (throw (ex-info "No light-cljs runtime assets under target/release/build" {})))
    (io/file (last dirs) "out")))

(defn blood-escape
  "Encode a Java/Clojure String as a Blood double-quoted string literal body.
   In Blood, $$ escapes literal $, \\$ is NOT an escape."
  [^String s]
  (let [sb (StringBuilder.)
        n (.length s)]
    (loop [i 0]
      (if (>= i n)
        (.toString sb)
        (let [cp (.codePointAt s i)
              step (Character/charCount cp)]
          (cond
            (= cp 0x5c) (.append sb "\\\\")
            (= cp 0x22) (.append sb "\\\"")
            (= cp 0x24) (.append sb "$$")
            (= cp 0x0a) (.append sb "\\n")
            (= cp 0x0d) (.append sb "\\r")
            (= cp 0x09) (.append sb "\\t")
            (= cp 0x01) (.append sb "\\u{0001}")
            (= cp 0x02) (.append sb "\\u{0002}")
            (< cp 0x20) (.append sb (format "\\u{%04x}" cp))
            :else (.appendCodePoint sb cp))
          (recur (+ i step)))))))

(defn blood-str [s]
  (str "\"" (blood-escape s) "\""))

(defn split-chunks [^String s max-bytes]
  (let [lines (str/split s #"\n" -1)
        nlines (count lines)]
    (loop [i 0
           cur (StringBuilder.)
           chunks []]
      (if (>= i nlines)
        (if (pos? (.length cur))
          (conj chunks (.toString cur))
          chunks)
        (let [line (nth lines i)
              piece (if (< (inc i) nlines) (str line "\n") line)
              plen (.length piece)]
          (if (and (pos? (.length cur)) (> (+ (.length cur) plen) max-bytes))
            (recur i (StringBuilder.) (conj chunks (.toString cur)))
            (do (.append cur piece)
                (recur (inc i) cur chunks))))))))

(defn parse-rust-str-at
  "Parse a Rust double-quoted string literal starting at index `start` (pointing at opening quote).
   Returns [decoded-string next-index]."
  [^String s start]
  (assert (= (.charAt s start) \") (str "expected quote at " start))
  (let [sb (StringBuilder.)
        n (.length s)]
    (loop [i (inc start)]
      (when (>= i n)
        (throw (ex-info "unterminated Rust string" {:start start})))
      (let [ch (.charAt s i)]
        (cond
          (= ch \") [(.toString sb) (inc i)]
          (= ch \\)
          (let [esc (.charAt s (inc i))]
            (cond
              (= esc \\) (do (.append sb \\) (recur (+ i 2)))
              (= esc \") (do (.append sb \") (recur (+ i 2)))
              (= esc \') (do (.append sb \') (recur (+ i 2)))
              (= esc \n) (do (.append sb \newline) (recur (+ i 2)))
              (= esc \r) (do (.append sb \return) (recur (+ i 2)))
              (= esc \t) (do (.append sb \tab) (recur (+ i 2)))
              (= esc \0) (do (.append sb (char 0)) (recur (+ i 2)))
              (= esc \x)
              (let [hex (.substring s (+ i 2) (+ i 4))
                    val (Integer/parseInt hex 16)]
                (.append sb (char val))
                (recur (+ i 4)))
              (= esc \u)
              (let [close (.indexOf s "}" (+ i 3))
                    hex (.substring s (+ i 3) close)
                    cp (Integer/parseInt hex 16)]
                (.appendCodePoint sb cp)
                (recur (inc close)))
              :else (throw (ex-info (str "unknown Rust escape \\" esc) {:pos i}))))
          :else (do (.append sb ch) (recur (inc i))))))))

(defn parse-rust-str-array [^String line]
  (let [lb (.indexOf line "[")
        eq (.indexOf line " = [")
        start (+ eq 4)
        rb (.lastIndexOf line "]")]
    (loop [i start
           items []]
      (let [q (.indexOf line "\"" i)]
        (if (or (neg? q) (> q rb))
          items
          (let [[val nxt] (parse-rust-str-at line q)]
            (recur nxt (conj items val))))))))

(defn parse-decl-kind [^String s]
  (cond
    (= s "None") ".None"
    (= s "Some(\"const\")") ".Const"
    (= s "Some(\"let\")") ".Let"
    :else (throw (ex-info (str "unexpected opens/closes: " s) {}))))

(defn parse-terse-unit [^String line]
  (let [tpos (.indexOf line "text: \"")
        [text after-text] (parse-rust-str-at line (+ tpos 6))
        apos (.indexOf line "avoid: &[" after-text)
        aend (.indexOf line "], opens: " apos)
        avoid-body (.substring line (+ apos 9) aend)
        avoid-items (if (empty? avoid-body)
                      []
                      (loop [i 0
                             acc []]
                        (let [lp (.indexOf avoid-body "(" i)]
                          (if (neg? lp)
                            acc
                            (let [comma (.indexOf avoid-body ", " lp)
                                  idx (Long/parseLong (.substring avoid-body (inc lp) comma))
                                  [names nxt] (parse-rust-str-at avoid-body (+ comma 2))
                                  rp (.indexOf avoid-body ")" nxt)]
                              (recur (inc rp) (conj acc [idx names])))))))
        opos (+ aend 10)
        cpos (.indexOf line ", closes: " opos)
        opens (parse-decl-kind (.substring line opos cpos))
        lpos (.indexOf line ", lines: \"" cpos)
        closes (parse-decl-kind (.substring line (+ cpos 10) lpos))
        [lines-str _] (parse-rust-str-at line (+ lpos 9))]
    {:text text :avoid avoid-items :opens opens :closes closes :lines lines-str}))

(defn gen-runtime-source-data [out-dir]
  (let [ann-bytes (java.nio.file.Files/readAllBytes (.toPath (io/file "src/js_runtime.js")))
        ann-str (String. ann-bytes "UTF-8")
        rt-bytes (java.nio.file.Files/readAllBytes (.toPath (io/file out-dir "js_runtime.js")))
        dev-bytes (java.nio.file.Files/readAllBytes (.toPath (io/file out-dir "js_dev_runtime.js")))
        dev-str (String. dev-bytes "UTF-8")
        ann-sha (sha256-hex ann-bytes)
        rt-sha (sha256-hex rt-bytes)
        dev-sha (sha256-hex dev-bytes)
        ann-chunks (split-chunks ann-str 24000)
        dev-chunks (split-chunks dev-str 24000)
        sb (StringBuilder.)]
    (.append sb "// Generated by experiments/blood-cljs/scripts/gen_runtime_assets.bb — do not edit by hand.\n")
    (.append sb "namespace light_cljs.runtime_source_data\n\n")
    (.append sb (str "pub const ANNOTATED_RUNTIME_LEN: u64 = " (alength ann-bytes) "\n"))
    (.append sb (str "pub const ANNOTATED_RUNTIME_SHA256: str = " (blood-str ann-sha) "\n"))
    (.append sb (str "pub const RUNTIME_SHA256: str = " (blood-str rt-sha) "\n"))
    (.append sb (str "pub const DEV_RUNTIME_SHA256: str = " (blood-str dev-sha) "\n\n"))
    (.append sb (dev-runtime-key-digest rt-bytes))
    (doseq [[idx chunk] (map-indexed vector ann-chunks)]
      (.append sb (str "priv fn push_ann_" idx "(mut b: std.bytes.Bytes) {\n"))
      (.append sb (str "    b.push_str(" (blood-str chunk) ")\n"))
      (.append sb "}\n\n"))
    (.append sb "pub fn annotated_runtime() -> str {\n")
    (.append sb (str "    let b = std.bytes.Bytes.with_capacity(" (alength ann-bytes) ")\n"))
    (dotimes [idx (count ann-chunks)]
      (.append sb (str "    push_ann_" idx "(mut b)\n")))
    (.append sb "    b.to_str() ?? \"\"\n")
    (.append sb "}\n\n")
    ;; Derive RUNTIME by stripping //@ header lines from ANNOTATED_RUNTIME.
    (.append sb "priv fn is_header_line(line: view str) -> bool {\n")
    (.append sb "    let lb: [u8] = line\n")
    (.append sb "    let i: u64 = 0\n")
    (.append sb "    while i < lb.len() && (lb[i] == ' ' || lb[i] == '\\t' || lb[i] == '\\r') {\n")
    (.append sb "        i += 1\n")
    (.append sb "    }\n")
    (.append sb "    i + 3 <= lb.len() && lb[i] == '/' && lb[i + 1] == '/' && lb[i + 2] == '@'\n")
    (.append sb "}\n\n")
    (.append sb "pub fn runtime_source() -> str {\n")
    (.append sb "    let src = annotated_runtime()\n")
    (.append sb "    let sb: [u8] = src\n")
    (.append sb "    let n = sb.len()\n")
    (.append sb (str "    let out = std.bytes.Bytes.with_capacity(" (alength rt-bytes) ")\n"))
    (.append sb "    let pos: u64 = 0\n")
    (.append sb "    while pos < n {\n")
    (.append sb "        let end = pos\n")
    (.append sb "        while end < n && sb[end] != '\\n' {\n")
    (.append sb "            end += 1\n")
    (.append sb "        }\n")
    (.append sb "        if end < n {\n")
    (.append sb "            end += 1\n")
    (.append sb "        }\n")
    (.append sb "        let line: view str = src[pos..end]\n")
    (.append sb "        if !is_header_line(line) {\n")
    (.append sb "            out.push_bytes(sb[pos..end])\n")
    (.append sb "        }\n")
    (.append sb "        pos = end\n")
    (.append sb "    }\n")
    (.append sb "    out.to_str() ?? \"\"\n")
    (.append sb "}\n\n")
    (doseq [[idx chunk] (map-indexed vector dev-chunks)]
      (.append sb (str "priv fn push_dev_" idx "(mut b: std.bytes.Bytes) {\n"))
      (.append sb (str "    b.push_str(" (blood-str chunk) ")\n"))
      (.append sb "}\n\n"))
    (.append sb "pub fn dev_runtime_source() -> str {\n")
    (.append sb (str "    let b = std.bytes.Bytes.with_capacity(" (alength dev-bytes) ")\n"))
    (dotimes [idx (count dev-chunks)]
      (.append sb (str "    push_dev_" idx "(mut b)\n")))
    (.append sb "    b.to_str() ?? \"\"\n")
    (.append sb "}\n\n")
    (.append sb "test \"embedded runtime sources match sha256\" {\n")
    (.append sb "    assert light_cljs.sha256.hex(light_cljs.sha256.digest_str(annotated_runtime())) == ANNOTATED_RUNTIME_SHA256\n")
    (.append sb "    assert light_cljs.sha256.hex(light_cljs.sha256.digest_str(runtime_source())) == RUNTIME_SHA256\n")
    (.append sb "    assert light_cljs.sha256.hex(light_cljs.sha256.digest_str(dev_runtime_source())) == DEV_RUNTIME_SHA256\n")
    (.append sb "}\n")
    (spit "experiments/blood-cljs/src/runtime_source_data.blood" (.toString sb))
    (println "wrote runtime_source_data.blood:" (count ann-chunks) "ann chunks," (count dev-chunks) "dev chunks")))

(defn gen-runtime-facts-data [out-dir]
  (let [bytes (java.nio.file.Files/readAllBytes (.toPath (io/file out-dir "runtime-facts.tsv")))
        s (String. bytes "UTF-8")
        sha (sha256-hex bytes)
        chunks (split-chunks s 24000)
        sb (StringBuilder.)]
    (.append sb "// Generated by experiments/blood-cljs/scripts/gen_runtime_assets.bb — do not edit by hand.\n")
    (.append sb "namespace light_cljs.runtime_facts_data\n\n")
    (.append sb (str "pub const RUNTIME_FACTS_SHA256: str = " (blood-str sha) "\n\n"))
    (doseq [[idx chunk] (map-indexed vector chunks)]
      (.append sb (str "priv fn push_facts_" idx "(mut b: std.bytes.Bytes) {\n"))
      (.append sb (str "    b.push_str(" (blood-str chunk) ")\n"))
      (.append sb "}\n\n"))
    (.append sb "pub fn runtime_facts_tsv() -> str {\n")
    (.append sb (str "    let b = std.bytes.Bytes.with_capacity(" (alength bytes) ")\n"))
    (dotimes [idx (count chunks)]
      (.append sb (str "    push_facts_" idx "(mut b)\n")))
    (.append sb "    b.to_str() ?? \"\"\n")
    (.append sb "}\n\n")
    (.append sb "test \"embedded runtime facts match sha256\" {\n")
    (.append sb "    assert light_cljs.sha256.hex(light_cljs.sha256.digest_str(runtime_facts_tsv())) == RUNTIME_FACTS_SHA256\n")
    (.append sb "}\n")
    (spit "experiments/blood-cljs/src/runtime_facts_data.blood" (.toString sb))
    (println "wrote runtime_facts_data.blood:" (count chunks) "chunks")))

(defn gen-terse-runtime-data [out-dir]
  (let [tr-path (io/file out-dir "terse_runtime.rs")
        tr-text (slurp tr-path)
        lines (str/split-lines tr-text)
        ;; line 2: TERSE_PROLOGUE, 3: TERSE_BINDINGS, 4: TERSE_KEPT, 5: TERSE_UNITS [, 6..N-2: units, N-1: TERSE_GLOBALS
        [prologue _] (parse-rust-str-at (nth lines 2) (.indexOf ^String (nth lines 2) "\""))
        bindings (parse-rust-str-array (nth lines 3))
        kept (parse-rust-str-array (nth lines 4))
        globals (parse-rust-str-array (last lines))
        unit-lines (subvec lines 6 (- (count lines) 2))
        units (mapv parse-terse-unit unit-lines)
        sb (StringBuilder.)]
    (.append sb "// Generated by experiments/blood-cljs/scripts/gen_runtime_assets.bb — do not edit by hand.\n")
    (.append sb "namespace light_cljs.terse_runtime_data\n\n")
    (.append sb (str "pub const TERSE_PROLOGUE: str = " (blood-str prologue) "\n\n"))
    (.append sb "@derive(Copy, Eq, Show)\n")
    (.append sb "pub enum DeclKind {\n    None\n    Const\n    Let\n}\n\n")
    (.append sb "@derive(Eq, Show)\n")
    (.append sb "pub struct TerseAvoid {\n    pub binding: u64\n    pub names: str\n}\n\n")
    (.append sb "@derive(Eq, Show)\n")
    (.append sb "pub struct TerseUnit {\n    pub text: str\n    pub avoid: Vec<TerseAvoid>\n    pub opens: DeclKind\n    pub closes: DeclKind\n    pub lines: str\n}\n\n")
    ;; Bindings in chunks of 200
    (let [bchunks (partition-all 200 bindings)]
      (doseq [[idx ch] (map-indexed vector bchunks)]
        (.append sb (str "priv fn push_bindings_" idx "(mut out: Vec<str>) {\n"))
        (doseq [b ch]
          (.append sb (str "    out.push(" (blood-str b) ")\n")))
        (.append sb "}\n\n"))
      (.append sb "pub fn terse_bindings() -> Vec<str> {\n")
      (.append sb (str "    let out: Vec<str> = Vec.with_capacity(" (count bindings) ")\n"))
      (dotimes [idx (count bchunks)]
        (.append sb (str "    push_bindings_" idx "(mut out)\n")))
      (.append sb "    out\n")
      (.append sb "}\n\n"))
    ;; Kept
    (.append sb "pub fn terse_kept() -> Vec<str> {\n")
    (.append sb (str "    let out: Vec<str> = Vec.with_capacity(" (count kept) ")\n"))
    (doseq [k kept]
      (.append sb (str "    out.push(" (blood-str k) ")\n")))
    (.append sb "    out\n")
    (.append sb "}\n\n")
    ;; Globals
    (.append sb "pub fn terse_globals() -> Vec<str> {\n")
    (.append sb (str "    let out: Vec<str> = Vec.with_capacity(" (count globals) ")\n"))
    (doseq [g globals]
      (.append sb (str "    out.push(" (blood-str g) ")\n")))
    (.append sb "    out\n")
    (.append sb "}\n\n")
    ;; Units in chunks of 40 (or smaller if huge text)
    (let [uchunks (loop [rem units
                         cur []
                         cur-bytes 0
                         acc []]
                    (if (empty? rem)
                      (if (seq cur) (conj acc cur) acc)
                      (let [u (first rem)
                            ulen (+ (.length ^String (:text u)) (.length ^String (:lines u)) 40)]
                        (if (and (seq cur) (or (>= (count cur) 40) (> (+ cur-bytes ulen) 24000)))
                          (recur rem [] 0 (conj acc cur))
                          (recur (rest rem) (conj cur u) (+ cur-bytes ulen) acc)))))]
      (doseq [[idx ch] (map-indexed vector uchunks)]
        (.append sb (str "priv fn push_units_" idx "(mut out: Vec<TerseUnit>) {\n"))
        (doseq [u ch]
          (let [avoid-expr (if (empty? (:avoid u))
                             "[]"
                             (str "[" (str/join ", " (map (fn [[bi nm]] (str "TerseAvoid { binding: " bi ", names: " (blood-str nm) " }")) (:avoid u))) "]"))]
            (.append sb (str "    out.push(TerseUnit { text: " (blood-str (:text u))
                             ", avoid: " avoid-expr
                             ", opens: " (:opens u)
                             ", closes: " (:closes u)
                             ", lines: " (blood-str (:lines u)) " })\n"))))
        (.append sb "}\n\n"))
      (.append sb "pub fn terse_units() -> Vec<TerseUnit> {\n")
      (.append sb (str "    let out: Vec<TerseUnit> = Vec.with_capacity(" (count units) ")\n"))
      (dotimes [idx (count uchunks)]
        (.append sb (str "    push_units_" idx "(mut out)\n")))
      (.append sb "    out\n")
      (.append sb "}\n\n")
      (.append sb "test \"terse runtime counts match\" {\n")
      (.append sb (str "    assert terse_bindings().len() == " (count bindings) "\n"))
      (.append sb (str "    assert terse_kept().len() == " (count kept) "\n"))
      (.append sb (str "    assert terse_globals().len() == " (count globals) "\n"))
      (.append sb (str "    assert terse_units().len() == " (count units) "\n"))
      (.append sb "}\n")
      (spit "experiments/blood-cljs/src/terse_runtime_data.blood" (.toString sb))
      (println "wrote terse_runtime_data.blood:" (count bindings) "bindings," (count kept) "kept," (count globals) "globals," (count units) "units in" (count uchunks) "chunks"))))

(let [out-dir (find-out-dir)]
  (println "using OUT_DIR:" (.getPath out-dir))
  (gen-runtime-source-data out-dir)
  (gen-runtime-facts-data out-dir)
  (gen-terse-runtime-data out-dir))
