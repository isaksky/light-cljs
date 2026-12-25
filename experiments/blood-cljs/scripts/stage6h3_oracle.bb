#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6h3_oracle")))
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

(defn show-diff [label b-out r-out]
  (println "FAIL" label)
  (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
    (dotimes [i (max (count bl) (count rl))]
      (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
        (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>")))))))

(defn first-byte-diff [p1 p2]
  (let [b1 (fs/read-all-bytes p1)
        b2 (fs/read-all-bytes p2)
        n (min (alength b1) (alength b2))]
    (loop [i 0]
      (cond
        (= i n) (if (= (alength b1) (alength b2)) nil (format "length %d vs %d" (alength b1) (alength b2)))
        (not= (aget b1 i) (aget b2 i)) (format "offset %d: blood=0x%02x rust=0x%02x (lens %d vs %d)"
                                               i (bit-and (aget b1 i) 0xff) (bit-and (aget b2 i) 0xff)
                                               (alength b1) (alength b2))
        :else (recur (inc i))))))

(println "Building Rust oracle & CLI...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs" "--example" "blood_stage6h3_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def tmp (str (fs/real-path (fs/create-temp-dir {:prefix "light-cljs-s6h3-"}))))
(try
  ;; Suite 1: errors (all 16 DecodeError variants)
  (let [b-out (:out (run-checked [blood-bin "stage6h3-errors"] {:dir blood-dir}))
        r-out (:out (run-checked [rust-bin "errors"] {:dir repo-root}))]
    (if (= b-out r-out)
      (println (format "PASS errors      %4d lines, %6d bytes, 0 diffs" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
      (do (show-diff "errors" b-out r-out) (System/exit 1))))

  ;; Suite 2: synthetic (all 59 ExprKind tags, VarMeta, Datum, Bodies, Units, ExternalInput, etc.)
  (let [b-file (str (fs/path tmp "synth-blood.art"))
        r-file (str (fs/path tmp "synth-rust.art"))
        b-out (:out (run-checked [blood-bin "stage6h3-synthetic" b-file] {:dir blood-dir}))
        r-out (:out (run-checked [rust-bin "synthetic" r-file] {:dir repo-root}))
        bd (first-byte-diff b-file r-file)]
    (when bd
      (println "FAIL synthetic raw bytes:" bd)
      (System/exit 1))
    (if (= b-out r-out)
      (println (format "PASS synthetic   %4d lines, %6d bytes, raw=%d B, 0 diffs"
                       (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8")) (fs/size b-file)))
      (do (show-diff "synthetic" b-out r-out) (System/exit 1))))

  ;; Suite 3: real-cache (multi-ns project with protocols, deftype, defrecord, reify, defmacro, try/case/loop/assert)
  (let [proj (str (fs/path tmp "proj"))
        rcache (str (fs/path tmp "rust-real-cache"))]
    (fs/create-dirs (fs/path proj "src" "app"))
    (spit (str (fs/path proj "src" "app" "proto.cljs"))
          (str "(ns app.proto)\n"
               "(defprotocol Greet (greet [this who]))\n"
               "(defrecord Person [name]\n"
               "  Greet (greet [this who] (str name \" hi \" who)))\n"
               "(deftype Counter [^:mutable n]\n"
               "  Greet (greet [this who] (set! n (+ n 1)) (str who \"=\" n)))\n"
               "(defn make-reified [prefix]\n"
               "  (reify Greet (greet [_ who] (str prefix who))))\n"))
    (spit (str (fs/path proj "src" "app" "mac.cljc"))
          (str "(ns app.mac)\n"
               "(defmacro twice [x] `(+ ~x ~x))\n"))
    (spit (str (fs/path proj "src" "app" "main.cljs"))
          (str "(ns app.main (:require [app.proto :as p] [app.mac :as m]))\n"
               "(defn compute [x]\n"
               "  (assert (number? x))\n"
               "  (try\n"
               "    (loop [i 0 acc 0]\n"
               "      (if (< i x) (recur (+ i 1) (+ acc (m/twice i))) acc))\n"
               "    (catch :default e 0)\n"
               "    (finally nil)))\n"
               "(defn dispatch [k]\n"
               "  (case k :a 1 :b 2 3))\n"
               "(println (p/greet (p/->Person \"Ada\") \"Bob\") (compute 4) (dispatch :a))\n"))
    (run-checked [rust-cli "compile" "--entry" "app.main" "--source-paths" "src" "--cache-dir" rcache] {:dir proj})

    (let [obj-files (->> (file-seq (fs/file (str (fs/path rcache "v1" "objects"))))
                         (filter #(.isFile ^java.io.File %))
                         (map #(.getPath ^java.io.File %))
                         sort
                         vec)]
      (when (empty? obj-files)
        (println "FAIL real-cache: no object files generated in" rcache)
        (System/exit 1))
      (let [art-files (filterv (fn [p]
                                 (let [bs (fs/read-all-bytes p)]
                                   (and (>= (alength bs) 8)
                                        (= "LCLJSART" (String. bs 0 8 "UTF-8")))))
                               obj-files)]
        (when (empty? art-files)
          (println "FAIL real-cache: no LCLJSART files found among" obj-files)
          (System/exit 1))
        (doseq [[idx f] (map-indexed vector art-files)]
          (let [re-file (str (fs/path tmp (format "re-%d.art" idx)))
                b-out (:out (run-checked [blood-bin "stage6h3-inspect" f re-file] {:dir blood-dir}))
                r-out (:out (run-checked [rust-bin "inspect" f] {:dir repo-root}))
                bd (first-byte-diff re-file f)
                _ (run-checked [rust-bin "inspect" re-file] {:dir repo-root})]
            (when bd
              (println "FAIL real-cache re-encode" f bd)
              (System/exit 1))
            (when (not= b-out r-out)
              (show-diff (str "real-cache " f) b-out r-out)
              (System/exit 1))))
        (println (format "PASS real-cache  %d/%d LCLJSART objects decoded, validated & re-encoded byte-for-byte, 0 diffs"
                         (count art-files) (count art-files)))

        ;; Benchmarks
        (println "\n--- Stage 6H-3 Benchmarks (Blood vs Rust) ---")
        (defn parse-bench [text]
          (into {}
                (for [ln (str/split-lines text)
                      :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
                      :when m]
                  [(nth m 1) {:ms (Double/parseDouble (nth m 2))
                              :checksum (nth m 3)}])))
        (let [b-bench (parse-bench (:out (run-checked (into [blood-bin "stage6h3-bench"] art-files) {:dir blood-dir})))
              r-bench (parse-bench (:out (run-checked (into [rust-bin "bench"] art-files) {:dir repo-root})))]
          (doseq [k ["artifact-decode" "artifact-encode"]]
            (let [bb (get b-bench k)
                  rr (get r-bench k)]
              (when (not= (:checksum bb) (:checksum rr))
                (binding [*out* *err*]
                  (println (format "CHECKSUM MISMATCH on %s: blood=%s rust=%s" k (:checksum bb) (:checksum rr))))
                (System/exit 1))
              (let [ratio (if (pos? (:ms bb)) (/ (:ms rr) (:ms bb)) 0.0)]
                (println (format "  %-16s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                                 k (:ms bb) (:ms rr) ratio (:checksum bb))))))))))
  (finally
    (fs/delete-tree tmp)))

(println "\nALL STAGE 6H-3 ORACLE CHECKS PASSED (0 diffs)!")
