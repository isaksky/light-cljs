#!/usr/bin/env bb
(require '[babashka.fs :as fs]
         '[babashka.process :as p]
         '[clojure.string :as str])

(def repo-root
  (str (fs/normalize (fs/path (fs/parent *file*) ".." ".." ".."))))
(def blood-dir (str (fs/path repo-root "experiments" "blood-cljs")))
(def blood-bin (str (fs/path blood-dir "target" "blood_cljs")))
(def rust-bin (str (fs/path repo-root "target" "release" "examples" "blood_stage6e1_oracle")))

(defn run-checked [cmd opts]
  (let [res (apply p/shell (merge {:out :string :err :string :continue true} opts) cmd)]
    (when-not (zero? (:exit res))
      (binding [*out* *err*]
        (println "COMMAND FAILED:" cmd)
        (println (:err res))
        (println (:out res)))
      (System/exit 1))
    res))

(println "Building Rust oracle...")
(run-checked ["cargo" "build" "--release" "--example" "blood_stage6e1_oracle"] {:dir repo-root})
(println "Building Blood binary...")
(run-checked ["blood" "build" "-o" "target/blood_cljs"] {:dir blood-dir})

(def tmp (str (fs/real-path (fs/create-temp-dir {:prefix "light-cljs-s6e1-"}))))
(try
  (let [fix (str (fs/path tmp "fixture"))
        src-repo (str (fs/path tmp "src-repo"))
        bare-repo (str (fs/path fix "repo.git"))
        b-cache (str (fs/path tmp "b-git-cache"))
        r-cache (str (fs/path tmp "r-git-cache"))
        work (str (fs/path tmp "cache-work"))
        proj (str (fs/path work "project"))
        loc-a (str (fs/path work "local-a"))
        loc-b (str (fs/path work "local-b"))
        git-env {"GIT_AUTHOR_NAME" "Test"
                 "GIT_AUTHOR_EMAIL" "test@example.com"
                 "GIT_COMMITTER_NAME" "Test"
                 "GIT_COMMITTER_EMAIL" "test@example.com"
                 "GIT_AUTHOR_DATE" "2026-01-01T00:00:00Z"
                 "GIT_COMMITTER_DATE" "2026-01-01T00:00:00Z"}]
    (fs/create-dirs (fs/path src-repo "src"))
    (fs/create-dirs (fs/path src-repo "sublib" "alt-src"))
    (fs/create-dirs (fs/path src-repo "empty-dir"))
    (fs/create-dirs (fs/path src-repo "escape-sub"))
    (spit (str (fs/path src-repo "src" "core.cljs")) "(ns acme.core)\n")
    (spit (str (fs/path src-repo "sublib" "deps.edn")) "{:paths [\"alt-src\"]}\n")
    (spit (str (fs/path src-repo "sublib" "alt-src" "sub.cljs")) "(ns acme.sub)\n")
    (spit (str (fs/path src-repo "empty-dir" "README.md")) "no src here\n")
    (fs/create-sym-link (fs/path src-repo "escape-sub" "deps.edn") (fs/path tmp "outside-deps.edn"))
    (spit (str (fs/path tmp "outside-deps.edn")) "{:paths [\"src\"]}\n")

    (run-checked ["git" "init" "-b" "main"] {:dir src-repo :extra-env git-env})
    (run-checked ["git" "add" "."] {:dir src-repo :extra-env git-env})
    (run-checked ["git" "commit" "-m" "initial"] {:dir src-repo :extra-env git-env})
    (run-checked ["git" "tag" "-a" "v1.0.0" "-m" "release 1"] {:dir src-repo :extra-env git-env})
    (def full-sha (str/trim (:out (run-checked ["git" "rev-parse" "HEAD"] {:dir src-repo}))))
    (def short-sha (subs full-sha 0 12))
    (def wrong-sha (str (if (= (first full-sha) \a) "b" "a") (subs full-sha 1)))
    (fs/create-dirs fix)
    (run-checked ["git" "clone" "--bare" src-repo bare-repo] {:dir tmp :extra-env git-env})
    (spit (str (fs/path fix "meta.txt")) (str full-sha "\n" short-sha "\n" wrong-sha "\n" bare-repo "\n"))

    ;; Setup local-deps project for resolution_cache cross-interop
    (fs/create-dirs (fs/path proj "src"))
    (fs/create-dirs (fs/path proj "dev-src"))
    (fs/create-dirs (fs/path loc-a "src"))
    (fs/create-dirs (fs/path loc-b "src"))
    (spit (str (fs/path proj "deps.edn"))
          (format "{:paths [\"src\"] :aliases {:dev {:extra-paths [\"dev-src\"]}} :deps {com.acme/local-a {:local/root \"%s\"}}}\n" loc-a))
    (spit (str (fs/path loc-a "deps.edn"))
          (format "{:paths [\"src\"] :deps {com.acme/local-b {:local/root \"%s\"}}}\n" loc-b))
    (spit (str (fs/path loc-b "src" "b.cljs")) "(ns acme.b)\n")

    ;; Compare git suite
    (let [b-raw (:out (run-checked [blood-bin "stage6e1-git" fix b-cache] {:dir blood-dir}))
          r-raw (:out (run-checked [rust-bin "git" fix r-cache] {:dir repo-root}))
          b-out (str/replace b-raw b-cache "<CACHE>")
          r-out (str/replace r-raw r-cache "<CACHE>")]
      (if (= b-out r-out)
        (println (format "PASS git      %4d lines, %6d bytes, 0 diffs" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
        (do
          (println "FAIL git")
          (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
            (dotimes [i (max (count bl) (count rl))]
              (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
                (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>"))))))
          (System/exit 1))))

    ;; Compare resolution_cache cross-decode + byte-for-byte re-encode + Rust warm hit on Blood's .res
    (let [r-out (:out (run-checked [rust-bin "cache-emit" work] {:dir repo-root}))
          b-out (:out (run-checked [blood-bin "stage6e1-cache" work] {:dir blood-dir}))]
      (if (= b-out r-out)
        (println (format "PASS cache    %4d lines, %6d bytes, 0 diffs (byte-for-byte .res match!)" (count (str/split-lines b-out)) (count (.getBytes b-out "UTF-8"))))
        (do
          (println "FAIL cache")
          (let [bl (str/split-lines b-out) rl (str/split-lines r-out)]
            (dotimes [i (max (count bl) (count rl))]
              (when (not= (nth bl i "<EOF>") (nth rl i "<EOF>"))
                (println (format "  line %d:\n    blood: %s\n    rust : %s" (inc i) (nth bl i "<EOF>") (nth rl i "<EOF>"))))))
          (System/exit 1))))

    (let [verify-out (:out (run-checked [rust-bin "cache-verify-blood" work] {:dir repo-root}))]
      (if (= (str/trim verify-out) "rust-hit-blood-cache ok=1 status=Hit")
        (println "PASS rust-hit-blood-cache (Rust accepted Blood-encoded .res as warm Hit!)")
        (do
          (println "FAIL rust-hit-blood-cache:" verify-out)
          (System/exit 1))))

    ;; Benchmarks
    (println "\n--- Stage 6E-1 Benchmarks (Blood vs Rust) ---")
    (let [b-txt (:out (run-checked [blood-bin "stage6e1-bench" fix b-cache work] {:dir blood-dir}))
          r-txt (:out (run-checked [rust-bin "bench" fix r-cache work] {:dir repo-root}))
          parse (fn [t]
                  (into {}
                        (for [ln (str/split-lines t)
                              :let [m (re-find #"^bench ([a-z0-9-]+) ms=([0-9.]+) checksum=(\d+)$" ln)]
                              :when m]
                          [(nth m 1) {:ms (Double/parseDouble (nth m 2)) :checksum (nth m 3)}])))
          bm (parse b-txt)
          rm (parse r-txt)]
      (let [bb (get bm "git-warm-hit")
            rr (get rm "git-warm-hit")]
        (when (not= (:checksum bb) (:checksum rr))
          (println "CHECKSUM MISMATCH git-warm-hit:" bb rr)
          (System/exit 1))
        (println (format "  %-14s blood=%8.3f ms  rust=%8.3f ms  ratio=%.2fx  checksum=%s"
                         "git-warm-hit" (:ms bb) (:ms rr) (/ (:ms rr) (:ms bb)) (:checksum bb))))
      (when-let [bc (get bm "cache-codec")]
        (println (format "  %-14s blood=%8.3f ms  (500 encode+decode round-trips)  checksum=%s"
                         "cache-codec" (:ms bc) (:checksum bc))))))
  (finally
    (fs/delete-tree tmp)))

(println "\nALL STAGE 6E-1 ORACLE CHECKS PASSED (0 diffs)!")
