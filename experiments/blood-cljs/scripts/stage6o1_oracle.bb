#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6o1_oracle")))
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

(println "Building Rust Stage 6O-1 oracle & CLI...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs" "--example" "blood_stage6o1_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def tmp (str (fs/real-path (fs/create-temp-dir {:prefix "light-cljs-s6o1-"}))))
(try
  (let [proj (str (fs/path tmp "proj"))
        out-dir (str (fs/path tmp "out-blood"))
        rcache (str (fs/path tmp "rust-cache"))
        p0 (str (fs/path proj "src" "app" "proto.cljs"))
        p1 (str (fs/path proj "src" "app" "main.cljs"))]
    (fs/create-dirs (fs/path proj "src" "app"))
    (spit p0 (str "(ns app.proto)\n"
                  "(defprotocol Greet (greet [this who]))\n"
                  "(defrecord Person [name]\n"
                  "  Greet (greet [this who] (str name \" hi \" who)))\n"
                  "(deftype Counter [^:mutable n]\n"
                  "  Greet (greet [this who] (set! n (+ n 1)) (str who \"=\" n)))\n"
                  "(defn make-reified [prefix]\n"
                  "  (reify Greet (greet [_ who] (str prefix who))))\n"))
    (spit p1 (str "(ns app.main (:require [app.proto :as p]))\n"
                  "(defn compute [x]\n"
                  "  (assert (number? x))\n"
                  "  (try\n"
                  "    (loop [i 0 acc 0]\n"
                  "      (if (< i x) (recur (+ i 1) (+ acc i)) acc))\n"
                  "    (catch :default _ 0)\n"
                  "    (finally nil)))\n"
                  "(defn dispatch [k]\n"
                  "  (case k :a 1 :b 2 3))\n"
                  "(println (p/greet (p/->Person \"Ada\") \"Bob\") (compute 4) (dispatch :a))\n"))

    ;; Suite 1: Blood capture -> encode -> decode -> install -> :advanced JS == Rust release JS
    (let [rt-res (run-checked [blood-bin "stage6o1-roundtrip" out-dir p0 p1] {:dir blood-dir})
          rust-rel (:out (run-checked [rust-cli "release" "--entry" "app.main" "--source-paths" "src"] {:dir proj}))
          inst-js (slurp (str (fs/path out-dir "installed.js")))]
      (print (:out rt-res))
      (when (not= inst-js rust-rel)
        (println (format "FAIL roundtrip-e2e vs rust release (blood=%d B rust=%d B)"
                         (count (.getBytes inst-js "UTF-8")) (count (.getBytes rust-rel "UTF-8"))))
        (System/exit 1))
      (println (format "PASS roundtrip-e2e %6d bytes, 0 diffs (vs fresh Blood & Rust release)"
                       (count (.getBytes inst-js "UTF-8"))))

      ;; Suite 2: Feed Blood-captured & encoded LCLJSART files into Rust artifact_codec::decode
      (doseq [idx [0 1]]
        (let [art-file (str (fs/path out-dir (format "ns%d.art" idx)))
              sum-b (slurp (str (fs/path out-dir (format "sum%d.txt" idx))))
              sum-r (:out (run-checked [rust-bin "inspect" art-file] {:dir repo-root}))]
          (when (not= sum-b sum-r)
            (println (format "FAIL blood-art-in-rust ns%d:\n--- blood ---\n%s--- rust ---\n%s" idx sum-b sum-r))
            (System/exit 1))))
      (println "PASS blood-art-in-rust 2/2 LCLJSART v16 files decoded cleanly by Rust, 0 diffs")

      ;; Suite 3: Install real Rust LCLJSART v16 files in Blood (install_ir_only) -> byte-identical :advanced JS
      (run-checked [rust-cli "release" "--entry" "app.main" "--source-paths" "src" "--cache-dir" rcache] {:dir proj})
      (let [obj-files (->> (file-seq (fs/file (str (fs/path rcache "v1" "objects"))))
                           (filter #(.isFile ^java.io.File %))
                           (map #(.getPath ^java.io.File %))
                           sort
                           vec)
            art-files (filterv (fn [p]
                                 (let [bs (fs/read-all-bytes p)]
                                   (and (>= (alength bs) 8)
                                        (= "LCLJSART" (String. bs 0 8 "UTF-8")))))
                               obj-files)
            summaries (for [f art-files]
                        [f (:out (run-checked [rust-bin "inspect" f] {:dir repo-root}))])
            proto-f (first (for [[f s] summaries :when (str/starts-with? s "ns=app.proto ")] f))
            main-f (first (for [[f s] summaries :when (str/starts-with? s "ns=app.main ")] f))]
        (println (format "INFO rust-cache %d LCLJSART files found" (count art-files)))
        (doseq [[_ s] summaries]
          (let [ls (str/split-lines s)]
            (println (str "  " (nth ls 0) " | " (nth ls 3)))))
        (let [out-rust-js (str (fs/path tmp "from-rust.js"))
              rp0 (str (fs/real-path p0))
              rp1 (str (fs/real-path p1))
              ir-res (run-checked [blood-bin "stage6o1-install-rust" proto-f main-f rp0 rp1 out-rust-js] {:dir blood-dir})
              from-rust-js (slurp out-rust-js)]
          (when (not= from-rust-js rust-rel)
            (println (format "FAIL rust-art-in-blood JS mismatch (blood=%d B rust=%d B)"
                             (count (.getBytes from-rust-js "UTF-8")) (count (.getBytes rust-rel "UTF-8"))))
            (System/exit 1))
          (println (format "PASS rust-art-in-blood %s, 0 diffs vs Rust release" (str/trim (:out ir-res)))))))

    ;; Benchmark (Blood decode+install vs Rust decode baseline)
    (println "\n--- Stage 6O-1 Benchmark ---")
    (let [b-out (:out (run-checked [blood-bin "stage6o1-bench" (str (fs/path out-dir "ns0.art")) (str (fs/path out-dir "ns1.art")) p0 p1] {:dir blood-dir}))
          r-out (:out (run-checked [rust-bin "bench" (str (fs/path out-dir "ns0.art")) (str (fs/path out-dir "ns1.art"))] {:dir repo-root}))]
      (print b-out)
      (print r-out)))
  (finally
    (fs/delete-tree tmp)))

(println "\nALL STAGE 6O-1 ORACLE CHECKS DONE!")
