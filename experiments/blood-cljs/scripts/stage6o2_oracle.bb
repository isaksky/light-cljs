#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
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

(println "Building Rust light-cljs CLI...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def tmp (str (fs/real-path (fs/create-temp-dir {:prefix "light-cljs-s6o2-"}))))
(try
  (let [proj (str (fs/path tmp "proj"))
        src-root (str (fs/path proj "src"))
        app-dir (str (fs/path src-root "app"))
        bcache (str (fs/path tmp "bcache"))
        rcache (str (fs/path tmp "rcache"))]
    (fs/create-dirs app-dir)
    (spit (str (fs/path app-dir "leaf.cljs"))
          "(ns app.leaf)\n(defn k [] 10)\n(defn helper [x] (+ x (k)))\n")
    (spit (str (fs/path app-dir "indep.cljs"))
          "(ns app.indep)\n(defn tag [] \"ok\")\n(defn greet [s] (str (tag) \":\" s))\n")
    (spit (str (fs/path app-dir "proto.cljs"))
          "(ns app.proto)\n(defprotocol Greet (hi [this w]))\n(defrecord P [n] Greet (hi [_ w] (str n \":\" w)))\n")
    (spit (str (fs/path app-dir "main.cljs"))
          "(ns app.main (:require [app.leaf :as l] [app.indep :as i] [app.proto :as p]))\n(println (i/greet (p/hi (p/->P \"Ada\") \"Bob\")) (l/helper 7))\n")

    (let [r-ref (:out (run-checked [rust-cli "release" "--entry" "app.main" "--source-paths" "src"] {:dir proj}))
          b-cold (:out (run-checked [blood-bin "release" "--entry" "app.main" "--source-paths" "src" "--cache-dir" bcache] {:dir proj}))
          b-warm (:out (run-checked [blood-bin "release" "--entry" "app.main" "--source-paths" "src" "--cache-dir" bcache] {:dir proj}))
          b-blk (:out (run-checked [blood-bin "release" "--entry" "app.main" "--source-paths" "src" "--cache-dir" bcache "--cache-blocker" "app.leaf"] {:dir proj}))
          b-noc (:out (run-checked [blood-bin "release" "--entry" "app.main" "--source-paths" "src" "--cache-dir" bcache "--no-cache"] {:dir proj}))]
      (doseq [[label out] [["cold" b-cold] ["warm" b-warm] ["blocker" b-blk] ["no-cache" b-noc]]]
        (when (not= out r-ref)
          (println (format "FAIL cli-cache %s: blood=%d B rust=%d B" label (count (.getBytes out "UTF-8")) (count (.getBytes r-ref "UTF-8"))))
          (System/exit 1)))
      ;; Verify warm stats via stage6o2-run
      (let [st-warm (str/trim (:out (run-checked [blood-bin "stage6o2-run" "app.main" src-root bcache] {:dir blood-dir})))
            st-blk (str/trim (:out (run-checked [blood-bin "stage6o2-run" "app.main" src-root bcache "app.leaf"] {:dir blood-dir})))]
        (when-not (str/starts-with? st-warm "cache hits=4 misses=0 bypass=0 published=0 ")
          (println "FAIL warm stats:" st-warm)
          (System/exit 1))
        (when-not (str/starts-with? st-blk "cache hits=2 misses=0 bypass=2 published=0 ")
          (println "FAIL blocker stats:" st-blk)
          (System/exit 1))
        (println (format "PASS cli-cache   4 modes (%d B each) + warm/blocker stats, 0 diffs" (count (.getBytes r-ref "UTF-8"))))
        (println "  " st-warm)
        (println "  " st-blk))

      ;; Edit leaf -> verify partial invalidation & byte-identical JS vs Rust
      (spit (str (fs/path app-dir "leaf.cljs"))
            "(ns app.leaf)\n(defn k [] 42)\n(defn helper [x] (+ x (k)))\n")
      (let [r-ref2 (:out (run-checked [rust-cli "release" "--entry" "app.main" "--source-paths" "src"] {:dir proj}))
            b-edit (:out (run-checked [blood-bin "release" "--entry" "app.main" "--source-paths" "src" "--cache-dir" bcache] {:dir proj}))]
        (when (not= b-edit r-ref2)
          (println (format "FAIL cli-cache edit: blood=%d B rust=%d B" (count (.getBytes b-edit "UTF-8")) (count (.getBytes r-ref2 "UTF-8"))))
          (System/exit 1))
        (println (format "PASS cli-edit    %d B after leaf edit, 0 diffs vs Rust release" (count (.getBytes r-ref2 "UTF-8")))))

      ;; Cold vs Warm benchmark (8-ns project)
      (let [bdir (str (fs/path tmp "bench-proj"))
            bsrc (str (fs/path bdir "src"))
            bbcache (str (fs/path tmp "bbcache"))]
        (fs/create-dirs (fs/path bsrc "b"))
        (dotimes [i 8]
          (spit (str (fs/path bsrc "b" (format "m%d.cljs" i)))
                (if (zero? i)
                  "(ns b.m0)\n(defn f0 [x] (+ x 1))\n"
                  (format "(ns b.m%d (:require [b.m%d :as prev]))\n(defn f%d [x] (+ (prev/f%d x) %d))\n"
                          i (dec i) i (dec i) (inc i)))))
        (let [b-out (:out (run-checked [blood-bin "stage6o2-bench" "b.m7" bsrc bbcache] {:dir blood-dir}))
              t-rc0 (System/nanoTime)
              r-c0 (:out (run-checked [rust-cli "release" "--entry" "b.m7" "--source-paths" "src" "--cache-dir" rcache] {:dir bdir}))
              rcold-ms (/ (- (System/nanoTime) t-rc0) 1000000.0)
              t-rw0 (System/nanoTime)
              _ (:out (run-checked [rust-cli "release" "--entry" "b.m7" "--source-paths" "src" "--cache-dir" rcache] {:dir bdir}))
              rwarm-ms (/ (- (System/nanoTime) t-rw0) 1000000.0)]
          (println "\n--- Stage 6O-2 Benchmarks (8-ns project) ---")
          (print b-out)
          (println (format "  rust-cli cold+emit=%.3f ms  warm+emit=%.3f ms  js_bytes=%d"
                           rcold-ms rwarm-ms (count (.getBytes r-c0 "UTF-8"))))))))
  (finally
    (fs/delete-tree tmp)))

(println "\nALL STAGE 6O-2 ORACLE CHECKS PASSED (0 diffs)!")
