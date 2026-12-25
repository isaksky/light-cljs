#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6i_oracle")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(defn show-diff [label b-out r-out]
  (println "FAIL" label)
  (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
    (dotimes [i (max (count bl) (count rl))]
      (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
        (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>")))))))

(println "Building Rust oracle...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage6i_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

;; Suite 1: BUILD_OBJECT exact byte-for-byte match with src/build_services.js
(let [b-out (:out (run-checked [blood-bin "stage6i-build-object"] {:dir blood-dir}))
      js-src (slurp (str (fs/path repo-root "src" "build_services.js")))]
  (if (= b-out js-src)
    (println (format "PASS build-object %4d lines, %6d bytes, 0 diffs" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do (show-diff "build-object" b-out js-src) (System/exit 1))))

;; Suite 2: public-api vs Rust oracle
(let [b-out (:out (run-checked [blood-bin "stage6i-public-api"] {:dir blood-dir}))
      r-out (:out (run-checked [rust-bin "public-api"] {:dir repo-root}))]
  (if (= b-out r-out)
    (println (format "PASS public-api   %4d lines, %6d bytes, 0 diffs" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do (show-diff "public-api" b-out r-out) (System/exit 1))))

;; Suite 3: exact-smoke
(let [b-out (:out (run-checked [blood-bin "stage6i-exact"] {:dir blood-dir}))
      expected (str/join "\n" ["nil=true"
                               "zero=false"
                               "nan=false/true"
                               "lone=true/false"
                               "coll=false/false"
                               "lit=true/false"
                               "meta=false/true"
                               ""])]
  (if (= b-out expected)
    (println (format "PASS exact-smoke  %4d lines, %6d bytes, 0 diffs" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do (show-diff "exact-smoke" b-out expected) (System/exit 1))))

;; Suite 4: protocol-smoke (exact Rust build_services error/response strings)
(let [b-out (:out (run-checked [blood-bin "stage6i-protocol"] {:dir blood-dir}))
      expected (str/join "\n" ["r1=vtext"
                               "r2=n"
                               "r3=elight.build/resource: relative resource path ./x.txt has no expansion site: code that runs outside any macro expansion, such as a def's initializer, must use a path relative to the source roots"
                               "r4=elight.build/resource: ambiguous resource amb.txt: a/amb.txt, b/amb.txt"
                               "r5=n"
                               "r6=n"
                               "r7=v:prod"
                               "r8=n"
                               "r9=vvar"
                               "r10=elight.build/resource is only available at compile time, while namespaces compile: in macros, the helper code they run and custom data readers"
                               "r11=elight.build/resource: the source provider of this compilation supplies no resources"
                               "r12=n"
                               "r13=elight.build: malformed service request"
                               "r14=elight.build/resource: invalid resource path \"a\\\\b\""
                               "reader_caller=() => 'r\\u0000'"
                               "inputs=8 named=1"
                               ""])]
  (if (= b-out expected)
    (println (format "PASS protocol     %4d lines, %6d bytes, 0 diffs" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
    (do (show-diff "protocol" b-out expected) (System/exit 1))))

;; Also run Rust's own build_services unit tests
(run-checked ["cargo" "test" "--lib" "build_services" "--quiet"] {:dir repo-root})
(println "PASS rust-unit    cargo test --lib build_services")

;; Benchmarks
(println "\n--- Stage 6I Benchmarks (Blood vs Rust) ---")
(defn parse-bench [text]
  (into {}
        (for [ln (str/split-lines text)
              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
              :when m]
          [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                      :checksum (nth m 3)}])))
(let [b-bench (parse-bench (:out (run-checked [blood-bin "stage6i-bench"] {:dir blood-dir})))
      r-bench (parse-bench (:out (run-checked [rust-bin "bench"] {:dir repo-root})))]
  (let [bb (get b-bench "build-config-ops")
        rr (get r-bench "build-config-ops")]
    (when (not= (:checksum bb) (:checksum rr))
      (binding [*out* *err*]
        (println (format "CHECKSUM MISMATCH on build-config-ops: blood=%s rust=%s" (:checksum bb) (:checksum rr))))
      (System/exit 1))
    (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
      (println (format "  %-22s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                       "build-config-ops" (:ms bb) (:ms rr) ratio (:checksum bb)))))
  (let [bs (get b-bench "build-services-serve")]
    (println (format "  %-22s blood=%8.3f ms  (Blood only)        checksum=%s"
                     "build-services-serve" (:ms bs) (:checksum bs)))))

(println "\nALL STAGE 6I ORACLE CHECKS PASSED (0 diffs)!")
