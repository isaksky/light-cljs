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

(defn run-raw [cmd opts]
  (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd))

(println "Building Rust CLI...")
(run-checked ["cargo" "build" "--release" "--bin" "light-cljs"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def tmp (str (fs/real-path (fs/create-temp-dir {:prefix "light-cljs-s6h2-"}))))
(try
  ;; 1. Compare `init --help`
  (let [b (run-checked [blood-bin "init" "--help"] {:dir tmp})
        r (run-checked [rust-cli "init" "--help"] {:dir tmp})]
    (when-not (= (:out b) (:out r))
      (println "FAIL init --help\n  blood:" (:out b) "\n  rust :" (:out r))
      (System/exit 1))
    (println "PASS init-help    0 diffs"))

  ;; 2. Compare fresh `init` scaffold (stdout + light-cljs.edn + src/hello/core.cljs byte-for-byte!)
  (let [bdir (str (fs/path tmp "b-init"))
        rdir (str (fs/path tmp "r-init"))]
    (fs/create-dirs bdir)
    (fs/create-dirs rdir)
    (let [b1 (run-checked [blood-bin "init"] {:dir bdir})
          r1 (run-checked [rust-cli "init"] {:dir rdir})]
      (when-not (and (= (:out b1) (:out r1))
                     (= (slurp (str (fs/path bdir "light-cljs.edn")))
                        (slurp (str (fs/path rdir "light-cljs.edn"))))
                     (= (slurp (str (fs/path bdir "src" "hello" "core.cljs")))
                        (slurp (str (fs/path rdir "src" "hello" "core.cljs")))))
        (println "FAIL init fresh")
        (println "  b-out:" (:out b1))
        (println "  r-out:" (:out r1))
        (System/exit 1)))
    ;; 3. Second `init` keeps existing light-cljs.edn
    (let [b2 (run-checked [blood-bin "init"] {:dir bdir})
          r2 (run-checked [rust-cli "init"] {:dir rdir})]
      (when-not (= (:out b2) (:out r2))
        (println "FAIL init existing config")
        (System/exit 1)))
    ;; 4. Existing source without config
    (let [bs (str (fs/path tmp "b-src"))
          rs (str (fs/path tmp "r-src"))]
      (fs/create-dirs (fs/path bs "src" "hello"))
      (fs/create-dirs (fs/path rs "src" "hello"))
      (spit (str (fs/path bs "src" "hello" "core.cljs")) "(ns hello.core)\n")
      (spit (str (fs/path rs "src" "hello" "core.cljs")) "(ns hello.core)\n")
      (let [b3 (run-checked [blood-bin "init"] {:dir bs})
            r3 (run-checked [rust-cli "init"] {:dir rs})]
        (when-not (and (= (:out b3) (:out r3))
                       (= (slurp (str (fs/path bs "src" "hello" "core.cljs"))) "(ns hello.core)\n"))
          (println "FAIL init existing source")
          (System/exit 1))))
    ;; 5. Extra argument error
    (let [b4 (run-raw [blood-bin "init" "extra"] {:dir bdir})
          r4 (run-raw [rust-cli "init" "extra"] {:dir rdir})]
      (when-not (and (not (zero? (:exit b4))) (not (zero? (:exit r4)))
                     (str/includes? (:err b4) "init takes no arguments")
                     (str/includes? (:err r4) "init takes no arguments"))
        (println "FAIL init extra arg")
        (System/exit 1)))
    (println "PASS init-cli     5/5 cases, byte-for-byte scaffold match, 0 diffs"))

  ;; 6. Run smoke checks for canonical_path, shared, packages, environment_cache, wait_timeline
  (let [sdir (str (fs/path tmp "smoke"))]
    (fs/create-dirs sdir)
    (let [out (:out (run-checked [blood-bin "stage6h2-smoke" sdir] {:dir blood-dir}))
          expected (str "canon_nonempty=1\n"
                        "shared true true false\n"
                        "packages bad=unknown bundler \"webpack\", expected esbuild bundler=esbuild noop_host=true\n"
                        "timeline_var=LIGHT_CLJS_WAIT_TIMELINE len=122\n"
                        "env_cache true true true\n")]
      (when-not (= out expected)
        (println "FAIL stage6h2-smoke\n  got:\n" out "\n  exp:\n" expected)
        (System/exit 1))
      (when-not (= (slurp (str (fs/path sdir "timeline.tsv")))
                   (str "# light-cljs-wait-timeline 1\n"
                        "# thread\tname\n"
                        "# thread\tnanos\tphase\tkind\ta\tb\n"
                        "T\t0\tmain\n"
                        "0\t10\tB\t0\t1\t2\n"
                        "0\t20\tI\t19\t0\t0\n"
                        "0\t30\tE\t0\t1\t2\n"))
        (println "FAIL timeline.tsv mismatch")
        (System/exit 1))
      (println "PASS infra-smoke  5 modules verified, exact timeline.tsv, 0 diffs")))
  (finally
    (fs/delete-tree tmp)))

(println "\nALL STAGE 6H-2 ORACLE CHECKS PASSED (0 diffs)!")
