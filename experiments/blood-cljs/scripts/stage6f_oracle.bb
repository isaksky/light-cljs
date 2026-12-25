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
(def rust-oracle (str (fs/path repo-root "target" "release" "examples" "blood_stage6f_oracle")))
(def rust-cli (str (fs/path repo-root "target" "release" "light-cljs")))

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

(defn build-zip [entries]
  (let [body (ByteArrayOutputStream.)
        cd (ByteArrayOutputStream.)]
    (doseq [{:keys [name data method] :or {data "" method 8}} entries]
      (let [^bytes nb (.getBytes (str name) "UTF-8")
            ^bytes raw (if (bytes? data) data (.getBytes (str data) "UTF-8"))
            comp-bytes (if (= method 0) raw (deflate-raw raw))
            crc (crc32-bytes raw)
            local-off (.size body)]
        (.write body (byte-array [0x50 0x4b 0x03 0x04]))
        (put-u16 body 20) (put-u16 body 0) (put-u16 body method)
        (put-u16 body 0) (put-u16 body 0)
        (put-u32 body crc)
        (put-u32 body (alength comp-bytes)) (put-u32 body (alength raw))
        (put-u16 body (alength nb)) (put-u16 body 0)
        (.write body nb) (.write body comp-bytes)
        (.write cd (byte-array [0x50 0x4b 0x01 0x02]))
        (put-u16 cd (bit-shift-left 3 8)) (put-u16 cd 20)
        (put-u16 cd 0) (put-u16 cd method)
        (put-u16 cd 0) (put-u16 cd 0)
        (put-u32 cd crc)
        (put-u32 cd (alength comp-bytes)) (put-u32 cd (alength raw))
        (put-u16 cd (alength nb)) (put-u16 cd 0)
        (put-u16 cd 0) (put-u16 cd 0) (put-u16 cd 0)
        (put-u32 cd (bit-shift-left 0100644 16))
        (put-u32 cd local-off)
        (.write cd nb)))
    (let [cd-off (.size body)
          cd-bytes (.toByteArray cd)
          cnt (count entries)]
      (.write body cd-bytes)
      (.write body (byte-array [0x50 0x4b 0x05 0x06]))
      (put-u16 body 0) (put-u16 body 0)
      (put-u16 body cnt) (put-u16 body cnt)
      (put-u32 body (alength cd-bytes)) (put-u32 body cd-off)
      (put-u16 body 0)
      (.toByteArray body))))

(defn write-bytes [path ^bytes bs]
  (fs/create-dirs (fs/parent path))
  (java.nio.file.Files/write (fs/path path) bs (into-array java.nio.file.OpenOption [])))

(defn hex-digest [alg ^bytes bs]
  (let [md (MessageDigest/getInstance alg)]
    (.update md bs)
    (apply str (map #(format "%02x" (bit-and % 0xff)) (.digest md)))))

(defn show-diff [label b-out r-out]
  (println "FAIL" label)
  (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
    (dotimes [i (max (count bl) (count rl))]
      (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
        (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>")))))))

(println "Building Rust oracle & CLI...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs" "--example" "blood_stage6f_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def tmp (str (fs/real-path (fs/create-temp-dir {:prefix "light-cljs-s6f-"}))))
(try
  (let [work (str (fs/path tmp "work"))
        app (str (fs/path work "app"))
        loc-lib (str (fs/path work "loc-lib"))
        src-repo (str (fs/path work "src-repo"))
        bare-repo (str (fs/path work "repo.git"))
        outside-lib (str (fs/path work "outside-lib"))
        esc-proj (str (fs/path work "escape-proj"))
        exc-proj (str (fs/path work "escape-excluded-proj"))
        m2-dir (str (fs/path tmp "m2"))
        b-git (str (fs/path tmp "b-git"))
        r-git (str (fs/path tmp "r-git"))
        b-mvn (str (fs/path tmp "b-mvn"))
        r-mvn (str (fs/path tmp "r-mvn"))
        b-res (str (fs/path tmp "b-res"))
        r-res (str (fs/path tmp "r-res"))
        b-deps-env (str (fs/path tmp "b-env-deps"))
        r-deps-env (str (fs/path tmp "r-env-deps"))
        git-env {"GIT_AUTHOR_NAME" "Test"
                 "GIT_AUTHOR_EMAIL" "test@example.com"
                 "GIT_COMMITTER_NAME" "Test"
                 "GIT_COMMITTER_EMAIL" "test@example.com"
                 "GIT_AUTHOR_DATE" "2026-01-01T00:00:00Z"
                 "GIT_COMMITTER_DATE" "2026-01-01T00:00:00Z"}]
    ;; 1. Local library
    (fs/create-dirs (fs/path loc-lib "src" "acme"))
    (spit (str (fs/path loc-lib "deps.edn")) "{:paths [\"src\"]}\n")
    (spit (str (fs/path loc-lib "src" "acme" "local.cljs"))
          "(ns acme.local)\n(defn greet [who] (str \"hi \" who))\n")

    ;; 2. Outside library (for confinement escape tests)
    (fs/create-dirs (fs/path outside-lib "src" "acme"))
    (spit (str (fs/path outside-lib "deps.edn")) "{:paths [\"src\"]}\n")
    (spit (str (fs/path outside-lib "src" "acme" "esc.cljs")) "(ns acme.esc)\n(def bad 99)\n")

    ;; 3. Git repository with confined nested :local/root and escaping subdir
    (fs/create-dirs (fs/path src-repo "shared" "src" "acme"))
    (fs/create-dirs (fs/path src-repo "sublib" "src" "acme"))
    (fs/create-dirs (fs/path src-repo "escape-sub" "src" "acme"))
    (spit (str (fs/path src-repo "shared" "deps.edn")) "{:paths [\"src\"]}\n")
    (spit (str (fs/path src-repo "shared" "src" "acme" "shared.cljs"))
          "(ns acme.shared)\n(def base 7)\n")
    (spit (str (fs/path src-repo "sublib" "deps.edn"))
          "{:paths [\"src\"] :deps {com.acme/git-shared {:local/root \"../shared\"}}}\n")
    (spit (str (fs/path src-repo "sublib" "src" "acme" "git.cljs"))
          "(ns acme.git (:require [acme.shared :as sh]))\n(defn tag [] (+ sh/base 3))\n")
    (spit (str (fs/path src-repo "escape-sub" "deps.edn"))
          "{:paths [\"src\"] :deps {com.acme/esc-child {:local/root \"../../outside-lib\"}}}\n")
    (spit (str (fs/path src-repo "escape-sub" "src" "acme" "safe.cljs"))
          "(ns acme.safe)\n(def ok true)\n")
    (run-checked ["git" "init" "-b" "main"] {:dir src-repo :extra-env git-env})
    (run-checked ["git" "add" "."] {:dir src-repo :extra-env git-env})
    (run-checked ["git" "commit" "-m" "initial"] {:dir src-repo :extra-env git-env})
    (run-checked ["git" "tag" "-a" "v1.0.0" "-m" "v1.0.0"] {:dir src-repo :extra-env git-env})
    (def full-sha (str/trim (:out (run-checked ["git" "rev-parse" "HEAD"] {:dir src-repo}))))
    (run-checked ["git" "clone" "--bare" src-repo bare-repo] {:dir tmp :extra-env git-env})

    ;; 4. Offline ~/.m2/repository with parent POM + BOM + transitive JAR + skipped platform + POM-only + source-free JAR
    (let [put-art (fn [group artifact ver ext content]
                    (let [dir (apply fs/path m2-dir (concat (str/split group #"\.") [artifact ver]))
                          fname (str artifact "-" ver "." ext)
                          ^bytes bs (if (bytes? content) content (.getBytes (str content) "UTF-8"))]
                      (write-bytes (str (fs/path dir fname)) bs)
                      (write-bytes (str (fs/path dir (str fname ".sha1")))
                                   (.getBytes (str (hex-digest "SHA-1" bs) "\n") "UTF-8"))))]
      (put-art "com.acme" "parent" "1.0.0" "pom"
               "<project><modelVersion>4.0.0</modelVersion><groupId>com.acme</groupId><artifactId>parent</artifactId><version>1.0.0</version><packaging>pom</packaging><dependencyManagement><dependencies><dependency><groupId>com.acme</groupId><artifactId>bom</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency></dependencies></dependencyManagement></project>")
      (put-art "com.acme" "bom" "1.0.0" "pom"
               "<project><modelVersion>4.0.0</modelVersion><groupId>com.acme</groupId><artifactId>bom</artifactId><version>1.0.0</version><packaging>pom</packaging><dependencyManagement><dependencies><dependency><groupId>com.acme</groupId><artifactId>pom-only</artifactId><version>1.0.0</version></dependency><dependency><groupId>com.acme</groupId><artifactId>no-cljs</artifactId><version>1.0.0</version></dependency></dependencies></dependencyManagement></project>")
      (put-art "com.acme" "pom-only" "1.0.0" "pom"
               "<project><modelVersion>4.0.0</modelVersion><groupId>com.acme</groupId><artifactId>pom-only</artifactId><version>1.0.0</version><packaging>pom</packaging></project>")
      (put-art "com.acme" "no-cljs" "1.0.0" "pom"
               "<project><modelVersion>4.0.0</modelVersion><groupId>com.acme</groupId><artifactId>no-cljs</artifactId><version>1.0.0</version><packaging>jar</packaging></project>")
      (put-art "com.acme" "no-cljs" "1.0.0" "jar"
               (build-zip [{:name "acme/NoCljs.class" :data "CAFEBABE" :method 0}]))
      (put-art "com.acme" "mvn-lib" "1.0.0" "pom"
               "<project><modelVersion>4.0.0</modelVersion><parent><groupId>com.acme</groupId><artifactId>parent</artifactId><version>1.0.0</version></parent><artifactId>mvn-lib</artifactId><version>1.0.0</version><dependencies><dependency><groupId>org.clojure</groupId><artifactId>clojure</artifactId><version>1.12.0</version></dependency><dependency><groupId>com.acme</groupId><artifactId>pom-only</artifactId></dependency><dependency><groupId>com.acme</groupId><artifactId>no-cljs</artifactId></dependency></dependencies></project>")
      (put-art "com.acme" "mvn-lib" "1.0.0" "jar"
               (build-zip [{:name "acme/mvn.cljs" :data "(ns acme.mvn)\n(defn scale [n] (* n 4))\n" :method 8}
                           {:name "acme/data.edn" :data "{:k 1}\n" :method 0}
                           {:name "acme/Mvn.class" :data "CAFEBABE" :method 0}])))

    ;; 5. Main multi-source app + dev alias + escape projects
    (fs/create-dirs (fs/path app "src" "acme"))
    (fs/create-dirs (fs/path app "dev"))
    (spit (str (fs/path app "deps.edn"))
          (format "{:paths [\"src\"] :aliases {:dev {:extra-paths [\"dev\"]}} :deps {com.acme/local {:local/root \"../loc-lib\"} com.acme/gitlib {:git/url \"%s\" :git/sha \"%s\" :git/tag \"v1.0.0\" :deps/root \"sublib\"} com.acme/mvn-lib {:mvn/version \"1.0.0\"}}}\n"
                  bare-repo full-sha))
    (spit (str (fs/path app "src" "acme" "app.cljs"))
          "(ns acme.app (:require [acme.local :as loc] [acme.git :as g] [acme.mvn :as m]))\n(println (loc/greet (m/scale (g/tag))))\n")

    (fs/create-dirs (fs/path esc-proj "src"))
    (spit (str (fs/path esc-proj "deps.edn"))
          (format "{:paths [\"src\"] :deps {com.acme/esc {:git/url \"%s\" :git/sha \"%s\" :deps/root \"escape-sub\"}}}\n"
                  bare-repo full-sha))
    (fs/create-dirs (fs/path exc-proj "src"))
    (spit (str (fs/path exc-proj "deps.edn"))
          (format "{:paths [\"src\"] :deps {com.acme/esc {:git/url \"%s\" :git/sha \"%s\" :deps/root \"escape-sub\" :exclusions [com.acme/esc-child]}}}\n"
                  bare-repo full-sha))

    ;; Suite 1: Multi-source resolve (cold + warm + escape error + excluded escape)
    (let [b-out (:out (run-checked [blood-bin "stage6f-resolve" work b-git b-mvn m2-dir b-res] {:dir blood-dir}))
          r-out (:out (run-checked [rust-oracle "resolve" work r-git r-mvn m2-dir r-res] {:dir repo-root}))]
      (if (= b-out r-out)
        (println (format "PASS resolve      %4d lines, %6d bytes, 0 diffs" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
        (do (show-diff "resolve" b-out r-out) (System/exit 1))))

    ;; Suite 2: Bidirectional cross-cache verification (Rust hits Blood .res, Blood hits Rust .res)
    (let [r-hit (str/trim (:out (run-checked [rust-oracle "cross-read" work b-git b-mvn m2-dir b-res] {:dir repo-root})))
          b-hit (str/trim (:out (run-checked [blood-bin "stage6f-cross-read" work r-git r-mvn m2-dir r-res] {:dir blood-dir})))]
      (if (and (str/starts-with? r-hit "rust-hit-blood-cache ok=1 status=Hit ")
               (str/starts-with? b-hit "blood-hit-rust-cache ok=1 status=Hit "))
        (println (format "PASS cross-cache  %s | %s" r-hit b-hit))
        (do (println "FAIL cross-cache" {:rust r-hit :blood b-hit}) (System/exit 1))))

    ;; Suite 3: Real `deps` CLI parity (with LIGHT_CLJS_DEPS_CACHE & LIGHT_CLJS_M2_REPO)
    (let [b-out (:out (run-checked [blood-bin "deps" "--deps-alias" "dev"]
                                   {:dir app :extra-env {"LIGHT_CLJS_DEPS_CACHE" b-deps-env "LIGHT_CLJS_M2_REPO" m2-dir}}))
          r-out (:out (run-checked [rust-cli "deps" "--deps-alias" "dev"]
                                   {:dir app :extra-env {"LIGHT_CLJS_DEPS_CACHE" r-deps-env "LIGHT_CLJS_M2_REPO" m2-dir}}))
          bn (str/replace b-out b-deps-env "<DEPS_CACHE>")
          rn (str/replace r-out r-deps-env "<DEPS_CACHE>")]
      (if (= bn rn)
        (println (format "PASS deps-cli     %4d lines, %6d bytes, 0 diffs" (count (str/split-lines bn)) (count (.getBytes bn "UTF-8"))))
        (do (show-diff "deps-cli" bn rn) (System/exit 1))))

    ;; Suite 4: End-to-end `release` (:advanced JS) compiling local + Git + Maven JAR roots byte-for-byte
    (let [b-code (:out (run-checked [blood-bin "release" "--deps" "--deps-alias" "dev" "--entry" "acme.app" "--source-paths" "src"]
                                    {:dir app :extra-env {"LIGHT_CLJS_DEPS_CACHE" b-deps-env "LIGHT_CLJS_M2_REPO" m2-dir}}))
          r-code (:out (run-checked [rust-cli "release" "--deps" "--deps-alias" "dev" "--entry" "acme.app" "--source-paths" "src"]
                                    {:dir app :extra-env {"LIGHT_CLJS_DEPS_CACHE" r-deps-env "LIGHT_CLJS_M2_REPO" m2-dir}}))]
      (if (and (pos? (count b-code)) (= b-code r-code))
        (println (format "PASS e2e-release  %6d bytes :advanced JS, 0 diffs" (count (.getBytes b-code "UTF-8"))))
        (do (show-diff "e2e-release" b-code r-code) (System/exit 1))))

    ;; Benchmarks
    (println "\n--- Stage 6F Benchmarks (Blood vs Rust) ---")
    (let [b-txt (:out (run-checked [blood-bin "stage6f-bench" work b-git b-mvn m2-dir b-res] {:dir blood-dir}))
          r-txt (:out (run-checked [rust-oracle "bench" work r-git r-mvn m2-dir r-res] {:dir repo-root}))
          parse (fn [t]
                  (into {}
                        (for [ln (str/split-lines t)
                              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
                              :when m]
                          [(nth m 1) {:ms (Double/parseDouble (nth m 2)) :checksum (nth m 3)}])))
          bm (parse b-txt)
          rm (parse r-txt)]
      (doseq [k ["resolve-warm-hit" "resolve-cold-graph"]]
        (let [bb (get bm k) rr (get rm k)]
          (when (not= (:checksum bb) (:checksum rr))
            (println "CHECKSUM MISMATCH" k bb rr)
            (System/exit 1))
          (println (format "  %-20s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                           k (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) (:checksum bb)))))))
  (finally
    (fs/delete-tree tmp)))

(println "\nALL STAGE 6F ORACLE CHECKS PASSED (0 diffs)!")
