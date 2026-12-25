#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])
(import '[java.io ByteArrayOutputStream]
        '[java.security MessageDigest]
        '[java.util.zip CRC32 Deflater])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6e2_oracle")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(defn put-u16 [baos v]
  (.write baos (bit-and v 0xff))
  (.write baos (bit-and (unsigned-bit-shift-right v 8) 0xff)))

(defn put-u32 [baos v]
  (doseq [s [0 8 16 24]]
    (.write baos (bit-and (unsigned-bit-shift-right v s) 0xff))))

(defn put-u64 [baos v]
  (doseq [s [0 8 16 24 32 40 48 56]]
    (.write baos (bit-and (unsigned-bit-shift-right v s) 0xff))))

(defn crc32-bytes [^bytes bs]
  (let [c (CRC32.)]
    (.update c bs)
    (.getValue c)))

(defn deflate-raw [^bytes bs]
  (let [d (Deflater. -1 true)
        out (ByteArrayOutputStream.)
        buf (byte-array 4096)]
    (.setInput d bs)
    (.finish d)
    (while (not (.finished d))
      (let [n (.deflate d buf)]
        (when (pos? n) (.write out buf 0 n))))
    (.end d)
    (.toByteArray out)))

(defn build-zip
  "Build a crafted ZIP archive with full control over headers, flags, modes, and ZIP64."
  [entries & {:keys [zip64-eocd?]}]
  (let [body (ByteArrayOutputStream.)
        cd (ByteArrayOutputStream.)]
    (doseq [{:keys [name data method flags version-made-by ext-attrs crc-override zip64-entry?]
             :or {data "" method 8 flags 0 version-made-by (bit-shift-left 3 8) ext-attrs (bit-shift-left 0100644 16)}} entries]
      (let [^bytes nb (.getBytes (str name) "UTF-8")
            ^bytes raw (if (bytes? data) data (.getBytes (str data) "UTF-8"))
            comp-bytes (cond
                         (= method 0) raw
                         (= method 8) (deflate-raw raw)
                         :else raw)
            crc (or crc-override (crc32-bytes raw))
            local-off (.size body)
            z64-local (if zip64-entry?
                        (let [e (ByteArrayOutputStream.)]
                          (put-u16 e 1) (put-u16 e 16) (put-u64 e (alength raw)) (put-u64 e (alength comp-bytes))
                          (.toByteArray e))
                        (byte-array 0))
            z64-cd (if zip64-entry?
                     (let [e (ByteArrayOutputStream.)]
                       (put-u16 e 1) (put-u16 e 16) (put-u64 e (alength raw)) (put-u64 e (alength comp-bytes))
                       (.toByteArray e))
                     (byte-array 0))]
        ;; Local header
        (.write body (byte-array [0x50 0x4b 0x03 0x04]))
        (put-u16 body (if zip64-entry? 45 20))
        (put-u16 body flags)
        (put-u16 body method)
        (put-u16 body 0) (put-u16 body 0)
        (put-u32 body crc)
        (put-u32 body (if zip64-entry? 0xffffffff (alength comp-bytes)))
        (put-u32 body (if zip64-entry? 0xffffffff (alength raw)))
        (put-u16 body (alength nb))
        (put-u16 body (alength z64-local))
        (.write body nb)
        (.write body z64-local)
        (.write body comp-bytes)
        ;; Central directory header
        (.write cd (byte-array [0x50 0x4b 0x01 0x02]))
        (put-u16 cd version-made-by)
        (put-u16 cd (if zip64-entry? 45 20))
        (put-u16 cd flags)
        (put-u16 cd method)
        (put-u16 cd 0) (put-u16 cd 0)
        (put-u32 cd crc)
        (put-u32 cd (if zip64-entry? 0xffffffff (alength comp-bytes)))
        (put-u32 cd (if zip64-entry? 0xffffffff (alength raw)))
        (put-u16 cd (alength nb))
        (put-u16 cd (alength z64-cd))
        (put-u16 cd 0) (put-u16 cd 0) (put-u16 cd 0)
        (put-u32 cd ext-attrs)
        (put-u32 cd local-off)
        (.write cd nb)
        (.write cd z64-cd)))
    (let [cd-off (.size body)
          cd-bytes (.toByteArray cd)
          cnt (count entries)]
      (.write body cd-bytes)
      (when zip64-eocd?
        (let [z64-off (.size body)]
          (.write body (byte-array [0x50 0x4b 0x06 0x06]))
          (put-u64 body 44)
          (put-u16 body 45) (put-u16 body 45)
          (put-u32 body 0) (put-u32 body 0)
          (put-u64 body cnt) (put-u64 body cnt)
          (put-u64 body (alength cd-bytes)) (put-u64 body cd-off)
          (.write body (byte-array [0x50 0x4b 0x06 0x07]))
          (put-u32 body 0) (put-u64 body z64-off) (put-u32 body 1)))
      (.write body (byte-array [0x50 0x4b 0x05 0x06]))
      (put-u16 body 0) (put-u16 body 0)
      (put-u16 body (if zip64-eocd? 0xffff cnt))
      (put-u16 body (if zip64-eocd? 0xffff cnt))
      (put-u32 body (if zip64-eocd? 0xffffffff (alength cd-bytes)))
      (put-u32 body (if zip64-eocd? 0xffffffff cd-off))
      (put-u16 body 0)
      (.toByteArray body))))

(defn write-bytes [path ^bytes bs]
  (fs/create-dirs (fs/parent path))
  (java.nio.file.Files/write (fs/path path) bs (into-array java.nio.file.OpenOption [])))

(defn hex-digest [alg ^bytes bs]
  (let [md (MessageDigest/getInstance alg)]
    (.update md bs)
    (apply str (map #(format "%02x" (bit-and % 0xff)) (.digest md)))))

(println "Building Rust oracle...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage6e2_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def tmp (str (fs/real-path (fs/create-temp-dir {:prefix "light-cljs-s6e2-"}))))
(try
  (let [jar-dir (str (fs/path tmp "jars"))
        m2-dir (str (fs/path tmp "m2"))
        b-jar-cache (str (fs/path tmp "b-jar-cache"))
        r-jar-cache (str (fs/path tmp "r-jar-cache"))
        b-m2-cache (str (fs/path tmp "b-m2-cache"))
        r-m2-cache (str (fs/path tmp "r-m2-cache"))]
    ;; Crafted JAR fixtures
    (write-bytes (str (fs/path jar-dir "valid-mixed.jar"))
                 (build-zip [{:name "vendor/core.cljs" :data "(ns vendor.core)\n(defn add [a b] (+ a b))\n" :method 8}
                             {:name "vendor/util.cljc" :data "(ns vendor.util)\n" :method 0}
                             {:name "vendor/config.edn" :data "{:ok true}\n" :method 8}
                             {:name "vendor/Core.class" :data "CAFEBABE" :method 0}
                             {:name "META-INF/MANIFEST.MF" :data "Manifest-Version: 1.0\n" :method 0}]))
    (write-bytes (str (fs/path jar-dir "source-free.jar"))
                 (build-zip [{:name "vendor/Core.class" :data "CAFEBABE" :method 0}
                             {:name "vendor/core.clj" :data "(ns vendor.core)" :method 8}]))
    (write-bytes (str (fs/path jar-dir "empty.jar")) (build-zip []))
    (write-bytes (str (fs/path jar-dir "symlink.jar"))
                 (build-zip [{:name "vendor/link.cljs" :data "x" :ext-attrs (bit-shift-left 0120777 16)}]))
    (write-bytes (str (fs/path jar-dir "special-fifo.jar"))
                 (build-zip [{:name "vendor/pipe.cljs" :data "" :method 0 :ext-attrs (bit-shift-left 0010644 16)}]))
    (write-bytes (str (fs/path jar-dir "traversal-dotdot.jar"))
                 (build-zip [{:name "../evil.cljs" :data "x"}]))
    (write-bytes (str (fs/path jar-dir "traversal-abs.jar"))
                 (build-zip [{:name "/etc/evil.cljs" :data "x"}]))
    (write-bytes (str (fs/path jar-dir "traversal-bslash.jar"))
                 (build-zip [{:name "a\\b.cljs" :data "x"}]))
    (write-bytes (str (fs/path jar-dir "traversal-colon.jar"))
                 (build-zip [{:name "C:/evil.cljs" :data "x"}]))
    (write-bytes (str (fs/path jar-dir "dup-ci.jar"))
                 (build-zip [{:name "vendor/A.cljs" :data "1"} {:name "vendor/a.cljs" :data "2"}]))
    (write-bytes (str (fs/path jar-dir "file-dir-collision.jar"))
                 (build-zip [{:name "vendor/x.cljs" :data "1"} {:name "vendor/x.cljs/" :data "" :method 0}]))
    (write-bytes (str (fs/path jar-dir "ancestor-collision.jar"))
                 (build-zip [{:name "vendor/x.cljs" :data "1"} {:name "vendor/x.cljs/y.cljs" :data "2"}]))
    (write-bytes (str (fs/path jar-dir "encrypted.jar"))
                 (build-zip [{:name "vendor/e.cljs" :data "x" :flags 1}]))
    (write-bytes (str (fs/path jar-dir "bad-method.jar"))
                 (build-zip [{:name "vendor/m.cljs" :data "x" :method 12}]))
    (write-bytes (str (fs/path jar-dir "bad-crc.jar"))
                 (build-zip [{:name "vendor/c.cljs" :data "hello" :crc-override 0xdeadbeef}]))
    (write-bytes (str (fs/path jar-dir "corrupt-magic.jar"))
                 (.getBytes "NOT_A_ZIP_ARCHIVE_AT_ALL_1234567890" "UTF-8"))
    (write-bytes (str (fs/path jar-dir "zip64-valid.jar"))
                 (build-zip [{:name "vendor/z64.cljs" :data "(ns vendor.z64)\n" :zip64-entry? true}] :zip64-eocd? true))
    (write-bytes (str (fs/path jar-dir "bench-mixed.jar"))
                 (build-zip (for [i (range 30)]
                              {:name (format "bench/ns_%02d.cljs" i)
                               :data (apply str (repeat 200 (format "(defn f%d [x] (+ x %d))\n" i i)))
                               :method 8})))

    ;; ~/.m2/repository fixtures
    (let [pom-bs (.getBytes "<project><modelVersion>4.0.0</modelVersion><groupId>com.acme</groupId><artifactId>good</artifactId><version>1.0.0</version></project>" "UTF-8")
          jar-bs (build-zip [{:name "acme/good.cljs" :data "(ns acme.good)\n"}])
          good-dir (str (fs/path m2-dir "com" "acme" "good" "1.0.0"))]
      (write-bytes (str (fs/path good-dir "good-1.0.0.pom")) pom-bs)
      (write-bytes (str (fs/path good-dir "good-1.0.0.pom.sha1")) (.getBytes (str (hex-digest "SHA-1" pom-bs) "\n") "UTF-8"))
      (write-bytes (str (fs/path good-dir "good-1.0.0.jar")) jar-bs)
      (write-bytes (str (fs/path good-dir "good-1.0.0.jar.sha256")) (.getBytes (str (hex-digest "SHA-256" jar-bs) "\n") "UTF-8")))
    (let [bad-sha-dir (str (fs/path m2-dir "com" "acme" "bad-sha" "1.0.0"))]
      (write-bytes (str (fs/path bad-sha-dir "bad-sha-1.0.0.pom")) (.getBytes "<project/>" "UTF-8"))
      (write-bytes (str (fs/path bad-sha-dir "bad-sha-1.0.0.pom.sha1")) (.getBytes (str (apply str (repeat 40 "0")) "\n") "UTF-8")))
    (write-bytes (str (fs/path m2-dir "com" "acme" "bad-xml" "1.0.0" "bad-xml-1.0.0.pom")) (.getBytes "<html>404</html>" "UTF-8"))
    (write-bytes (str (fs/path m2-dir "com" "acme" "bad-jar" "1.0.0" "bad-jar-1.0.0.jar")) (.getBytes "not-a-jar-at-all-0123456789" "UTF-8"))

    (defn check-suite [label b-args r-args]
      (let [b-out (:out (run-checked (into [blood-bin] b-args) {:dir blood-dir}))
            r-out (:out (run-checked (into [rust-bin] r-args) {:dir repo-root}))]
        (if (= b-out r-out)
          (println (format "PASS %-8s %4d lines, %6d bytes, 0 diffs" label (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
          (do
            (println "FAIL" label)
            (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
              (dotimes [i (max (count bl) (count rl))]
                (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
                  (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>"))))))
            (System/exit 1)))))

    (check-suite "jar" ["stage6e2-jar" jar-dir b-jar-cache] ["jar" jar-dir r-jar-cache])
    (check-suite "pom" ["stage6e2-pom"] ["pom"])
    (check-suite "maven" ["stage6e2-maven" m2-dir b-m2-cache] ["maven" m2-dir r-m2-cache])

    (let [xv (:out (run-checked [rust-bin "cross-verify" jar-dir b-jar-cache] {:dir repo-root}))]
      (if (str/starts-with? (str/trim xv) "rust-hit-blood-jar ok=1")
        (println "PASS cross-verify:" (str/trim xv))
        (do (println "FAIL cross-verify:" xv) (System/exit 1))))

    (println "\n--- Stage 6E-2 Benchmarks (Blood vs Rust) ---")
    (let [b-txt (:out (run-checked [blood-bin "stage6e2-bench" jar-dir m2-dir b-jar-cache] {:dir blood-dir}))
          r-txt (:out (run-checked [rust-bin "bench" jar-dir m2-dir r-jar-cache] {:dir repo-root}))
          parse (fn [t]
                  (into {}
                        (for [ln (str/split-lines t)
                              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
                              :when m]
                          [(nth m 1) {:ms (Double/parseDouble (nth m 2)) :checksum (nth m 3)}])))
          bm (parse b-txt)
          rm (parse r-txt)]
      (doseq [k ["jar-warm-hit" "pom-resolve" "maven-m2-reuse"]]
        (let [bb (get bm k) rr (get rm k)]
          (when (not= (:checksum bb) (:checksum rr))
            (println "CHECKSUM MISMATCH" k bb rr)
            (System/exit 1))
          (println (format "  %-16s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                           k (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) (:checksum bb)))))))
  (finally
    (fs/delete-tree tmp)))

(println "\nALL STAGE 6E-2 ORACLE CHECKS PASSED (0 diffs)!")