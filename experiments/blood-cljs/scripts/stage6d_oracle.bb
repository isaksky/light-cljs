#!/usr/bin/env bb
;; Stage 6D Rust-vs-Blood deps.edn, local resolver, dependency graph,
;; deps_tree, activation/root merging & CLI differential oracle.
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6d_oracle.bb

(require '[clojure.java.io :as io]
         '[clojure.string :as str])
(import '[java.nio.file Files Paths])

(defn hex-encode [^String s]
  (let [bs (.getBytes s "UTF-8")
        sb (StringBuilder. (* 2 (alength bs)))]
    (dotimes [i (alength bs)]
      (.append sb (format "%02x" (bit-and (aget bs i) 0xff))))
    (.toString sb)))

(defn hex-decode [^String h]
  (let [n (quot (count h) 2)
        bs (byte-array n)]
    (dotimes [i n]
      (aset bs i (unchecked-byte (Integer/parseInt (subs h (* 2 i) (+ (* 2 i) 2)) 16))))
    (String. bs "UTF-8")))

(defn run-proc [cmd & {:keys [in dir env]}]
  (let [pb (ProcessBuilder. ^java.util.List (vec cmd))]
    (when dir (.directory pb (io/file dir)))
    (when env
      (let [pe (.environment pb)]
        (doseq [[k v] env]
          (if (nil? v)
            (.remove pe ^String k)
            (.put pe ^String k ^String v)))))
    (let [proc (.start pb)]
      (when in
        (with-open [os (.getOutputStream proc)]
          (.write os (.getBytes ^String in "UTF-8"))))
      (let [out-f (future (slurp (.getInputStream proc)))
            err-f (future (slurp (.getErrorStream proc)))
            code (.waitFor proc)]
        {:exit code :out @out-f :err @err-f}))))

(defn must-ok [res label]
  (when (not= (:exit res) 0)
    (binding [*out* *err*]
      (println (str "FAIL " label " exit=" (:exit res)))
      (when (seq (:err res)) (println (:err res)))
      (when (seq (:out res)) (println (:out res))))
    (System/exit 1))
  (:out res))

(defn delete-tree [^java.io.File f]
  (when (.exists f)
    (let [p (.toPath f)]
      (when (and (.isDirectory f) (not (Files/isSymbolicLink p)))
        (doseq [c (.listFiles f)] (delete-tree c))))
    (.delete f)))

(defn write-file [base rel content]
  (let [f (io/file base rel)]
    (.mkdirs (.getParentFile f))
    (spit f content)
    f))

(defn list-files-map [^java.io.File root]
  (if-not (.exists root)
    (sorted-map)
    (reduce (fn [m ^java.io.File f]
              (if (.isFile f)
                (assoc m (str (.relativize (.toPath root) (.toPath f))) (slurp f))
                m))
            (sorted-map)
            (file-seq root))))

(defn first-diff-line [a b]
  (let [la (str/split-lines a)
        lb (str/split-lines b)
        n (max (count la) (count lb))]
    (loop [i 0]
      (if (>= i n)
        nil
        (if (not= (nth la i nil) (nth lb i nil))
          {:line (inc i) :rust (nth la i "<EOF>") :blood (nth lb i "<EOF>")}
          (recur (inc i)))))))

(defn parse-keyed-lines [out]
  (into {}
        (for [line (str/split-lines out)
              :when (seq line)]
          (let [parts (str/split line #"\t" -1)]
            [(nth parts 1) (vec parts)]))))

(def rust-oracle "target/release/examples/blood_stage6d_oracle")
(def rust-cli "target/release/light-cljs")
(def blood-cli "experiments/blood-cljs/target/blood_cljs")

(println "Building Rust light-cljs + blood_stage6d_oracle...")
(must-ok (run-proc ["cargo" "build" "--release" "--bin" "light-cljs" "--example" "blood_stage6d_oracle"])
         "cargo build")

(println "Building Blood binary...")
(must-ok (run-proc ["blood" "build" "-o" "target/blood_cljs"] :dir "experiments/blood-cljs")
         "blood build")

;; ---------- 1. Manifest suite ----------
(def manifest-cases
  [{:name "minimal_default_paths" :src "{}"}
   {:name "explicit_empty_paths" :src "{:paths []}"}
   {:name "paths_and_local_dep" :src "{:paths [\"src\" \"resources\"] :deps {foo/bar {:local/root \"../bar\"}}}"}
   {:name "git_coord_full" :src "{:deps {a/b {:git/url \"https://example.com/ab.git\" :git/sha \"ABCDEF0123456789\" :git/tag \"v1.0\" :deps/root \"sub/lib\"}}}"}
   {:name "git_coord_64_sha" :src (str "{:deps {a/b {:git/url \"https://example.com/ab.git\" :git/sha \"" (apply str (repeat 64 "A")) "\"}}}")}
   {:name "maven_and_exclusions" :src "{:deps {org.clojure/core.async {:mvn/version \"1.6.681\" :exclusions [org.clojure/clojure org.clojure/*]}}}"}
   {:name "aliases_active_and_inactive"
    :aliases [":dev" "test" "dev"]
    :src "{:paths [\"src\"] :deps {a/b {:local/root \"../b\"}} :aliases {:dev {:extra-paths [\"dev\"] :extra-deps {c/d {:mvn/version \"1.0\"}} :override-deps {a/b {:mvn/version \"2.0\"}}} :test {:extra-paths [\"test\"] :extra-deps {c/d {:mvn/version \"1.1\"}}} :jvm {:extra-deps ^:replace {z/w #inst \"2025-01-01\"}}}}"}
   {:name "inactive_unknown_top_keys" :src "{:paths [\"src\"] :mvn/repos {\"central\" {:url \"https://repo\"}} :tool {:x ^:keep #my/tag {:a 1}}}"}
   {:name "namespaced_map_top_and_nested" :src "#:foo{:_/paths [\"src\"] :_/deps {a/b {:mvn/version \"1.0\"}} :_/aliases {:a {:extra-paths [\"a\"]}}}"}
   {:name "namespaced_map_local_key" :src "{:deps {a/b #:local{:root \"../b\"}}}"}
   {:name "namespaced_map_git_key" :src "{:deps {a/b #:git{:url \"u\" :sha \"abcdef1\" :_/deps/root \"sub\"}}}"}
   {:name "err_empty" :src "  ;; comment\n"}
   {:name "err_two_forms" :src "{} {}"}
   {:name "err_not_map" :src "[]"}
   {:name "err_non_kw_top_key" :src "{foo 1}"}
   {:name "err_prep_lib" :src "{:deps/prep-lib {:alias :build}}"}
   {:name "err_top_extra_deps" :src "{:extra-deps {}}"}
   {:name "err_top_override_deps" :src "{:override-deps {}}"}
   {:name "err_top_replace_deps" :src "{:replace-deps {}}"}
   {:name "err_top_dependencies" :src "{:dependencies []}"}
   {:name "err_top_source_paths" :src "{:source-paths [\"src\"]}"}
   {:name "err_typo_dep" :src "{:dep {}}"}
   {:name "err_typo_path" :src "{:path [\"src\"]}"}
   {:name "err_typo_alias" :src "{:alias {}}"}
   {:name "err_dup_keys_num" :src "{:paths [\"src\"] :tool {1 :a 1.0 :b}}"}
   {:name "err_dup_set" :src "{:tool #{[1 2] (1 2)}}"}
   {:name "err_odd_map" :src "{:paths [\"src\"] :deps}"}
   {:name "err_conditional" :src "{:paths #?(:clj [\"src\"])}"}
   {:name "err_conditional_in_map" :src "{:paths [\"src\"] #?(:clj :deps)}"}
   {:name "err_auto_kw" :src "{::paths [\"src\"]}"}
   {:name "err_auto_ns_map" :src "#::{:paths [\"src\"]}"}
   {:name "err_active_tagged" :src "{:deps #foo {}}"}
   {:name "err_active_meta" :src "{:deps ^:replace {}}"}
   {:name "err_anon_fn" :src "{:paths #()}"}
   {:name "err_prefix_quote" :src "{:paths '[\"src\"]}"}
   {:name "err_read_eval" :src "{:paths #=(+ 1 2)}"}
   {:name "err_mixed_coords" :src "{:deps {a/b {:local/root \"x\" :mvn/version \"1\"}}}"}
   {:name "err_empty_coord" :src "{:deps {a/b {}}}"}
   {:name "err_git_missing_sha" :src "{:deps {a/b {:git/url \"u\"}}}"}
   {:name "err_git_missing_url" :src "{:deps {a/b {:git/sha \"abcdef1\"}}}"}
   {:name "err_git_bad_sha" :src "{:deps {a/b {:git/url \"u\" :git/sha \"xyz\"}}}"}
   {:name "err_git_escape_deps_root" :src "{:deps {a/b {:git/url \"u\" :git/sha \"abcdef1\" :deps/root \"../out\"}}}"}
   {:name "err_git_abs_deps_root" :src "{:deps {a/b {:git/url \"u\" :git/sha \"abcdef1\" :deps/root \"/etc\"}}}"}
   {:name "err_mvn_snapshot" :src "{:deps {a/b {:mvn/version \"1.0-SNAPSHOT\"}}}"}
   {:name "err_mvn_range" :src "{:deps {a/b {:mvn/version \"[1.0,2.0)\"}}}"}
   {:name "err_mvn_latest" :src "{:deps {a/b {:mvn/version \"LATEST\"}}}"}
   {:name "err_coord_sha_typo" :src "{:deps {a/b {:sha \"abcdef1\"}}}"}
   {:name "err_coord_tag_typo" :src "{:deps {a/b {:tag \"v1\"}}}"}
   {:name "err_unqualified_dep" :src "{:deps {foo {:local/root \"x\"}}}"}
   {:name "err_missing_alias" :aliases ["missing"] :src "{:aliases {:b {} :a {}}}"}
   {:name "err_bad_alias_key" :aliases ["dev"] :src "{:aliases {:dev {:replace-deps {}}}}"}])

(def manifest-input
  (let [sb (StringBuilder.)]
    (doseq [{:keys [name path src aliases]} manifest-cases]
      (.append sb (str "CASE\t" name "\t" (or path "deps.edn") "\t" (hex-encode src) "\n"))
      (doseq [a aliases] (.append sb (str "ALIAS\t" a "\n")))
      (.append sb "END\n"))
    (.toString sb)))

(println (str "Running manifest oracle (" (count manifest-cases) " cases)..."))
(let [rm (parse-keyed-lines (must-ok (run-proc [rust-oracle "manifest"] :in manifest-input) "rust manifest"))
      bm (parse-keyed-lines (must-ok (run-proc [blood-cli "stage6d-manifest"] :in manifest-input) "blood manifest"))
      diffs (atom 0)]
  (doseq [{:keys [name]} manifest-cases]
    (let [rv (get rm name) bv (get bm name)]
      (when (not= rv bv)
        (swap! diffs inc)
        (println (str "DIFF manifest " name))
        (if (and (= (first rv) "OK") (= (first bv) "OK"))
          (do (println (str "  rust:  " (pr-str (hex-decode (nth rv 3)))))
              (println (str "  blood: " (pr-str (hex-decode (nth bv 3))))))
          (do (println (str "  rust:  " (pr-str rv)))
              (println (str "  blood: " (pr-str bv))))))))
  (println (str "manifest: " (- (count manifest-cases) @diffs) "/" (count manifest-cases) " PASS, " @diffs " diffs"))
  (when (> @diffs 0) (System/exit 1)))

;; ---------- 2. Local resolver suite ----------
(def tmp-local (.toFile (Files/createTempDirectory "blood-stage6d-local-" (into-array java.nio.file.attribute.FileAttribute []))))
(try
  ;; chain + diamond + source-only + symlink + omitted :paths
  (write-file tmp-local "chain/src/p.cljs" "(ns p)")
  (write-file tmp-local "chain/deps.edn" "{:deps {org/a {:local/root \"../lib-a\"} org/b {:local/root \"../lib-b\"}}}")
  (write-file tmp-local "lib-a/src/a.cljs" "(ns a)")
  (write-file tmp-local "lib-a/deps.edn" "{:deps {org/shared {:local/root \"../shared\"} org/srconly {:local/root \"../srconly\"}}}")
  (write-file tmp-local "lib-b/src/b.cljs" "(ns b)")
  (write-file tmp-local "lib-b/deps.edn" "{:deps {org/shared {:local/root \"../shared-link\"}}}")
  (write-file tmp-local "shared/src/s.cljs" "(ns s)")
  (write-file tmp-local "shared/deps.edn" "{:paths [\"src\"]}")
  (write-file tmp-local "srconly/src/o.cljs" "(ns o)")
  (Files/createSymbolicLink (.toPath (io/file tmp-local "shared-link")) (.toPath (io/file tmp-local "shared")) (into-array java.nio.file.attribute.FileAttribute []))
  ;; absent default src
  (write-file tmp-local "no-src/deps.edn" "{}")
  ;; missing local root
  (write-file tmp-local "miss-root/deps.edn" "{:deps {org/m {:local/root \"../nope\"}}}")
  ;; local root is file
  (write-file tmp-local "file-root/notdir" "x")
  (write-file tmp-local "file-root/deps.edn" "{:deps {org/m {:local/root \"notdir\"}}}")
  ;; missing source-only src
  (write-file tmp-local "empty-lib/keep" "")
  (write-file tmp-local "miss-srconly/deps.edn" "{:deps {org/e {:local/root \"../empty-lib\"}}}")
  ;; missing explicit :paths
  (write-file tmp-local "miss-path/deps.edn" "{:paths [\"nope\"]}")
  ;; explicit :paths is file
  (write-file tmp-local "file-path/f" "")
  (write-file tmp-local "file-path/deps.edn" "{:paths [\"f\"]}")
  ;; cycle
  (write-file tmp-local "cyc-a/deps.edn" "{:deps {org/b {:local/root \"../cyc-b\"}}}")
  (write-file tmp-local "cyc-b/deps.edn" "{:deps {org/a {:local/root \"../cyc-a\"}}}")
  ;; self cycle back to project
  (write-file tmp-local "self-cyc/deps.edn" "{:deps {org/self {:local/root \".\"}}}")
  ;; conflicting local root
  (write-file tmp-local "conf-1/src/c.cljs" "(ns c)")
  (write-file tmp-local "conf-2/src/c.cljs" "(ns c)")
  (write-file tmp-local "conflict/deps.edn" "{:deps {org/a {:local/root \"../conf-a\"} org/b {:local/root \"../conf-b\"}}}")
  (write-file tmp-local "conf-a/deps.edn" "{:deps {org/x {:local/root \"../conf-1\"}}}")
  (write-file tmp-local "conf-b/deps.edn" "{:deps {org/x {:local/root \"../conf-2\"}}}")
  ;; unsupported git / maven
  (write-file tmp-local "unsup-git/deps.edn" "{:deps {org/g {:git/url \"u\" :git/sha \"abcdef1\"}}}")
  (write-file tmp-local "unsup-mvn/deps.edn" "{:deps {org/m {:mvn/version \"1.0\"}}}")

  (def local-cases
    [["chain_diamond_symlink_srconly" "chain/deps.edn"]
     ["absent_default_src" "no-src/deps.edn"]
     ["missing_manifest" "does-not-exist/deps.edn"]
     ["manifest_is_dir" "chain"]
     ["missing_local_root" "miss-root/deps.edn"]
     ["local_root_not_dir" "file-root/deps.edn"]
     ["missing_srconly_src" "miss-srconly/deps.edn"]
     ["missing_explicit_path" "miss-path/deps.edn"]
     ["explicit_path_not_dir" "file-path/deps.edn"]
     ["cycle_ab" "cyc-a/deps.edn"]
     ["cycle_self" "self-cyc/deps.edn"]
     ["conflict_local_root" "conflict/deps.edn"]
     ["unsupported_git" "unsup-git/deps.edn"]
     ["unsupported_mvn" "unsup-mvn/deps.edn"]])

  (def local-input
    (let [root (.getAbsolutePath tmp-local)
          sb (StringBuilder.)]
      (doseq [[name rel] local-cases]
        (.append sb (str "CASE\t" name "\t" root "/" rel "\n")))
      (.toString sb)))

  (println (str "Running local resolver oracle (" (count local-cases) " cases)..."))
  (let [rm (parse-keyed-lines (must-ok (run-proc [rust-oracle "local"] :in local-input) "rust local"))
        bm (parse-keyed-lines (must-ok (run-proc [blood-cli "stage6d-local"] :in local-input) "blood local"))
        diffs (atom 0)]
    (doseq [[name _] local-cases]
      (let [rv (get rm name) bv (get bm name)]
        (when (not= rv bv)
          (swap! diffs inc)
          (println (str "DIFF local " name))
          (if (and (= (first rv) "OK") (= (first bv) "OK"))
            (println (str "  first diff: " (pr-str (first-diff-line (hex-decode (nth rv 3)) (hex-decode (nth bv 3))))))
            (do (println (str "  rust:  " (pr-str rv)))
                (println (str "  blood: " (pr-str bv))))))))
    (println (str "local: " (- (count local-cases) @diffs) "/" (count local-cases) " PASS, " @diffs " diffs"))
    (when (> @diffs 0) (System/exit 1)))
  (finally
    (delete-tree tmp-local)))

;; ---------- 3. Dependency graph + tree suite ----------
(defn mc [v] (str "M:" (hex-encode v)))
(defn lc [p] (str "L:" (hex-encode p)))
(defn gc [url sha tag dr]
  (str "G:" (hex-encode url) ":" sha ":" (if tag (hex-encode tag) "-") ":" (if dr (hex-encode dr) "-")))
(defn ex [xs] (if (seq xs) (str/join "," xs) "-"))

(def graph-cases
  [{:name "empty" :roots []}
   {:name "simple_chain"
    :roots [["g/a" (mc "1.0") []]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/b" (mc "2.0") []]]}]}
   {:name "diamond_same_pin"
    :roots [["g/a" (mc "1.0") []] ["g/b" (mc "1.0") []]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/c" (mc "3.0") []]]}
            {:lib "g/b" :coord (mc "1.0") :edges [["g/c" (mc "3.0") []]]}]}
   {:name "git_tag_ignored_and_deps_root_norm"
    :roots [["g/a" (mc "1.0") []] ["g/b" (mc "1.0") []]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/c" (gc "https://x" "abcdef1" "v1" "./sub/") []]]}
            {:lib "g/b" :coord (mc "1.0") :edges [["g/c" (gc "https://x" "abcdef1" "v1-alt" "sub") []]]}]}
   {:name "root_pin_displaces_transitive"
    :roots [["g/a" (mc "1.0") []] ["g/c" (mc "2.0") []]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/c" (mc "1.0") []]]}]}
   {:name "override_replaces_root_and_transitive_and_unused"
    :roots [["g/a" (mc "1.0") []] ["g/b" (mc "1.0") []]]
    :overrides [["g/a" (mc "9.0") []] ["g/c" (mc "5.0") []] ["g/unused" (mc "0.1") []]]
    :nodes [{:lib "g/a" :coord (mc "9.0") :edges [["g/c" (mc "1.0") []]]}
            {:lib "g/b" :coord (mc "1.0") :edges [["g/c" (mc "2.0") []]]}]}
   {:name "per_path_exclusion_exact"
    :roots [["g/a" (mc "1.0") ["g/c"]] ["g/b" (mc "1.0") []]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/c" (mc "1.0") []]]}
            {:lib "g/b" :coord (mc "1.0") :edges [["g/c" (mc "2.0") []]]}]}
   {:name "per_path_exclusion_wildcards"
    :roots [["g/a" (mc "1.0") ["org.x/*"]] ["g/b" (mc "1.0") ["*/bad"]]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["org.x/one" (mc "1.0") []] ["org.y/ok" (mc "1.0") []]]}
            {:lib "g/b" :coord (mc "1.0") :edges [["z/bad" (mc "1.0") []] ["z/good" (mc "1.0") []]]}]}
   {:name "exclusion_star_star"
    :roots [["g/a" (mc "1.0") ["*/*"]]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/b" (mc "1.0") []]]}]}
   {:name "repeated_branch_unlocks_descendant"
    :roots [["g/a" (mc "1.0") ["g/d"]] ["g/b" (mc "1.0") []]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/c" (mc "1.0") []]]}
            {:lib "g/b" :coord (mc "1.0") :edges [["g/c" (mc "1.0") []]]}
            {:lib "g/c" :coord (mc "1.0") :edges [["g/d" (mc "1.0") []]]}]}
   {:name "repeated_branch_newly_excludes_descendant"
    :roots [["g/a" (mc "1.0") []] ["g/b" (mc "1.0") ["g/d"]]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/c" (mc "1.0") []]]}
            {:lib "g/b" :coord (mc "1.0") :edges [["g/c" (mc "1.0") []]]}
            {:lib "g/c" :coord (mc "1.0") :edges [["g/d" (mc "1.0") []]]}]}
   {:name "transitive_exclusion_and_override_exclusion"
    :roots [["g/a" (mc "1.0") []]]
    :overrides [["g/b" (mc "2.0") ["g/e"]]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/b" (mc "1.0") ["g/d"]]]}
            {:lib "g/b" :coord (mc "2.0") :edges [["g/d" (mc "1.0") []] ["g/e" (mc "1.0") []] ["g/f" (mc "1.0") []]]}]}
   {:name "skipped_platform_dedup_sorted"
    :roots [["g/a" (mc "1.0") []]]
    :nodes [{:lib "g/a" :coord (mc "1.0")
             :edges [["g/b" (mc "1.0") []]]
             :skipped [["org.clojure/clojurescript" "1.11.60" "provided"]
                       ["org.clojure/clojure" "1.11.1" nil]
                       ["org.clojure/clojure" "1.11.1" nil]]}]}
   {:name "err_dup_root"
    :roots [["g/a" (mc "1.0") []] ["g/a" (mc "2.0") []]]}
   {:name "err_version_conflict"
    :roots [["g/a" (mc "1.0") []] ["g/b" (mc "1.0") []]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/c" (mc "1.0") []]]}
            {:lib "g/b" :coord (mc "1.0") :edges [["g/c" (mc "2.0") []]]}]}
   {:name "err_direct_project_cycle"
    :proj "/proj"
    :roots [["g/a" (lc "/proj") []]]}
   {:name "err_indirect_project_cycle"
    :proj "/proj"
    :roots [["g/a" (lc "/a") []]]
    :nodes [{:lib "g/a" :coord (lc "/a") :edges [["g/b" (lc "/proj") []]]}]}
   {:name "err_cycle_across_direct_roots"
    :roots [["g/a" (mc "1.0") []] ["g/b" (mc "1.0") []]]
    :nodes [{:lib "g/a" :coord (mc "1.0") :edges [["g/b" (mc "1.0") []]]}
            {:lib "g/b" :coord (mc "1.0") :edges [["g/a" (mc "1.0") []]]}]}
   {:name "err_cycle_by_local_dir"
    :roots [["g/a" (lc "/shared") []]]
    :nodes [{:lib "g/a" :coord (lc "/shared") :edges [["g/b" (lc "/shared") []]]}]}])

(def graph-input
  (let [sb (StringBuilder.)]
    (doseq [{:keys [name proj roots overrides nodes]} graph-cases]
      (.append sb (str "CASE\t" name "\t" (if proj (hex-encode proj) "-") "\n"))
      (doseq [[lib coord excl] roots]
        (.append sb (str "ROOT\t" lib "\t" coord "\t" (ex excl) "\n")))
      (doseq [[lib coord excl] overrides]
        (.append sb (str "OVERRIDE\t" lib "\t" coord "\t" (ex excl) "\n")))
      (doseq [{:keys [lib coord edges skipped]} nodes]
        (.append sb (str "NODE\t" lib "\t" coord "\n"))
        (doseq [[elib ecoord eexcl] edges]
          (.append sb (str "EDGE\t" elib "\t" ecoord "\t" (ex eexcl) "\n")))
        (doseq [[slib sver sscope] skipped]
          (.append sb (str "SKIP\t" slib "\t" (if sver (hex-encode sver) "-") "\t" (or sscope "-") "\n"))))
      (.append sb "END\n"))
    (.toString sb)))

(println (str "Running dependency graph oracle (" (count graph-cases) " cases)..."))
(let [rm (parse-keyed-lines (must-ok (run-proc [rust-oracle "graph"] :in graph-input) "rust graph"))
      bm (parse-keyed-lines (must-ok (run-proc [blood-cli "stage6d-graph"] :in graph-input) "blood graph"))
      diffs (atom 0)]
  (doseq [{:keys [name]} graph-cases]
    (let [rv (get rm name) bv (get bm name)]
      (when (not= rv bv)
        (swap! diffs inc)
        (println (str "DIFF graph " name))
        (if (and (= (first rv) "OK") (= (first bv) "OK"))
          (let [rt (hex-decode (nth rv 3))
                bt (hex-decode (nth bv 3))]
            (println (str "  first diff: " (pr-str (first-diff-line rt bt))))
            (println (str "  --- rust ---\n" rt "\n  --- blood ---\n" bt)))
          (do (println (str "  rust:  " (pr-str rv)))
              (println (str "  blood: " (pr-str bv))))))))
  (println (str "graph: " (- (count graph-cases) @diffs) "/" (count graph-cases) " PASS, " @diffs " diffs"))
  (when (> @diffs 0) (System/exit 1)))

;; ---------- 4. Activation & root merging suite ----------
(def act-cases
  [{:name "default_off" :cfg 0 :aliases [] :base "/proj" :flags []}
   {:name "cfg_on" :cfg 1 :aliases ["dev" "extra"] :base "/proj" :flags []}
   {:name "cli_deps" :cfg 0 :aliases [] :base "/proj" :flags ["--deps"]}
   {:name "cli_deps_alias_overrides_cfg" :cfg 1 :aliases ["dev"] :base "/proj" :flags ["--deps-alias" ":test" "--deps-alias" "test" "--deps-alias" "prod"]}
   {:name "cli_deps_file_rel" :cfg 0 :aliases [] :base "/proj/sub" :flags ["--deps-file" "../custom.edn"]}
   {:name "cli_deps_file_abs" :cfg 0 :aliases [] :base "/proj" :flags ["--deps-file" "/abs/deps.edn"]}
   {:name "cli_no_deps_wins" :cfg 1 :aliases ["dev"] :base "/proj" :flags ["--no-deps"]}
   {:name "err_deps_and_no_deps" :cfg 0 :aliases [] :base "/proj" :flags ["--deps" "--no-deps"]}
   {:name "err_deps_and_file" :cfg 0 :aliases [] :base "/proj" :flags ["--deps" "--deps-file" "x.edn"]}
   {:name "err_file_twice" :cfg 0 :aliases [] :base "/proj" :flags ["--deps-file" "a.edn" "--deps-file" "b.edn"]}
   {:name "err_alias_and_no_deps" :cfg 0 :aliases [] :base "/proj" :flags ["--deps-alias" "dev" "--no-deps"]}
   {:name "err_bad_alias" :cfg 0 :aliases [] :base "/proj" :flags ["--deps-alias" "::bad"]}
   {:name "merge_dedup_origins" :cfg 1 :aliases [] :base "/proj" :flags []
    :proots [["src" "app"] ["src" "app"] ["shared" "app"]]
    :rroots [["src" "src"] ["lib/src" "lib/src"] ["shared" "shared"]]}])

(def act-input
  (let [sb (StringBuilder.)]
    (doseq [{:keys [name cfg aliases base flags proots rroots]} act-cases]
      (.append sb (str "CASE\t" name "\t" cfg "\t" (if (seq aliases) (str/join "," aliases) "-") "\t" base "\n"))
      (doseq [fl flags] (.append sb (str "FLAG\t" fl "\n")))
      (doseq [[p l] proots] (.append sb (str "PROOT\t" p "\t" l "\n")))
      (doseq [[p l] rroots] (.append sb (str "RROOT\t" p "\t" l "\n")))
      (.append sb "END\n"))
    (.toString sb)))

(println (str "Running activation oracle (" (count act-cases) " cases)..."))
(let [rm (parse-keyed-lines (must-ok (run-proc [rust-oracle "activation"] :in act-input) "rust activation"))
      bm (parse-keyed-lines (must-ok (run-proc [blood-cli "stage6d-activation"] :in act-input) "blood activation"))
      diffs (atom 0)]
  (doseq [{:keys [name]} act-cases]
    (let [rv (get rm name) bv (get bm name)]
      (when (not= rv bv)
        (swap! diffs inc)
        (println (str "DIFF activation " name))
        (println (str "  rust:  " (pr-str rv)))
        (println (str "  blood: " (pr-str bv))))))
  (println (str "activation: " (- (count act-cases) @diffs) "/" (count act-cases) " PASS, " @diffs " diffs"))
  (when (> @diffs 0) (System/exit 1)))

;; ---------- 5. Real CLI binary-vs-binary checks ----------
(def tmp-proj (.toFile (Files/createTempDirectory "blood-stage6d-cli-" (into-array java.nio.file.attribute.FileAttribute []))))
(try
  (write-file tmp-proj "src/app/main.cljs"
              "(ns app.main (:require [lib.greet :as g] [plain.util :as u]))\n(defn message [] (str (g/hello) \" \" (u/tag)))\n(defn start [] (message))\n")
  (write-file tmp-proj "libs/lib-a/deps.edn" "{:paths [\"src\"]}")
  (write-file tmp-proj "libs/lib-a/src/lib/greet.cljs" "(ns lib.greet)\n(defn hello [] \"hi-from-lib\")\n")
  (write-file tmp-proj "libs/lib-b/src/plain/util.cljs" "(ns plain.util)\n(defn tag [] \"source-only\")\n")
  (write-file tmp-proj "libs/lib-dev/deps.edn" "{:paths [\"src\"]}")
  (write-file tmp-proj "libs/lib-dev/src/dev/extra.cljs" "(ns dev.extra)\n(def flag true)\n")
  (write-file tmp-proj "deps.edn"
              "{:paths [\"src\"]\n :deps {my/lib-a {:local/root \"libs/lib-a\"}\n        my/lib-b {:local/root \"libs/lib-b\"}}\n :aliases {:dev {:extra-deps {my/lib-dev {:local/root \"libs/lib-dev\"}}}}}")
  (write-file tmp-proj "alt-deps.edn"
              "{:paths [\"src\"] :deps {my/lib-a {:local/root \"libs/lib-a\"}}}")
  (write-file tmp-proj "standalone/deps.edn"
              "{:paths [\"../src\"] :deps {my/lib-a {:local/root \"../libs/lib-a\"}}}")
  (write-file tmp-proj "light-cljs.edn"
              (str "{:source-paths [\"src\"]\n"
                   " :builds\n"
                   " {:app {:target :esm\n"
                   "        :deps true\n"
                   "        :output-dir \"out/app\"\n"
                   "        :modules {:main {:entries [app.main]\n"
                   "                         :init-fn app.main/start\n"
                   "                         :exports {:default app.main/message}}}\n"
                   "        :release {:output-dir \"dist/app\"\n"
                   "                  :compiler-options {:optimizations :advanced}}}\n"
                   "  :nodeps {:target :esm\n"
                   "           :output-dir \"out/nodeps\"\n"
                   "           :modules {:main {:entries [app.main]}}}}}"))

  (def cli-checks
    [{:name "deps_help" :args ["deps" "--help"] :kind :stdout}
     {:name "deps_standalone" :args ["deps"] :subdir "standalone" :kind :stdout}
     {:name "deps_with_config_inactive" :args ["deps"] :kind :stdout}
     {:name "deps_build_app" :args ["deps" "app"] :kind :stdout}
     {:name "deps_build_app_release" :args ["deps" "app" "--mode" "release"] :kind :stdout}
     {:name "deps_build_app_alias" :args ["deps" "app" "--deps-alias" ":dev"] :kind :stdout}
     {:name "deps_build_nodeps_inactive" :args ["deps" "nodeps"] :kind :stdout}
     {:name "deps_build_app_no_deps" :args ["deps" "app" "--no-deps"] :kind :stdout}
     {:name "deps_build_app_merge" :args ["deps" "app" "--config-merge" "{:deps {:aliases [:dev]}}"] :kind :stdout}
     {:name "deps_alt_file" :args ["deps" "--deps-file" "alt-deps.edn"] :kind :stdout}
     {:name "deps_source_paths" :args ["deps" "--source-paths" "src"] :kind :stdout}
     {:name "compile_print_config_deps_alias" :args ["compile" "nodeps" "--print-config" "--deps" "--deps-alias" ":dev"] :kind :stdout}
     {:name "compile_print_config_no_deps" :args ["compile" "app" "--print-config" "--no-deps"] :kind :stdout}
     {:name "compile_print_config_alt_deps_err" :args ["compile" "app" "--print-config" "--deps-file" "alt-deps.edn"] :kind :exit-stderr}
     {:name "real_dev_build_with_deps" :args ["compile" "app" "--no-cache" "--out-dir"] :out-dir-sub "dev-app" :kind :build-dir}
     {:name "real_release_build_with_deps" :args ["release" "app" "--no-cache" "--out-dir"] :out-dir-sub "rel-app" :kind :build-dir}])

  (println (str "Running real CLI checks (" (count cli-checks) " cases)..."))
  (let [diffs (atom 0)
        root-abs (.getAbsolutePath tmp-proj)
        rbin (.getAbsolutePath (io/file rust-cli))
        bbin (.getAbsolutePath (io/file blood-cli))]
    (doseq [{:keys [name args kind subdir out-dir-sub]} cli-checks]
      (let [cwd (if subdir (str root-abs "/" subdir) root-abs)]
        (case kind
          :stdout
          (let [rr (run-proc (into [rbin] args) :dir cwd)
                br (run-proc (into [bbin] args) :dir cwd)]
            (when (or (not= (:exit rr) (:exit br)) (not= (:out rr) (:out br)))
              (swap! diffs inc)
              (println (str "DIFF cli " name " rust_exit=" (:exit rr) " blood_exit=" (:exit br)))
              (println (str "  first diff: " (pr-str (first-diff-line (:out rr) (:out br)))))
              (when (seq (:err rr)) (println (str "  rust err:  " (:err rr))))
              (when (seq (:err br)) (println (str "  blood err: " (:err br))))))

          :exit-stderr
          (let [rr (run-proc (into [rbin] args) :dir cwd)
                br (run-proc (into [bbin] args) :dir cwd)]
            (when (or (not= (:exit rr) (:exit br)) (not= (:err rr) (:err br)))
              (swap! diffs inc)
              (println (str "DIFF cli " name " rust_exit=" (:exit rr) " blood_exit=" (:exit br)))
              (println (str "  rust err:  " (pr-str (:err rr))))
              (println (str "  blood err: " (pr-str (:err br))))))

          :build-dir
          (let [r-dir (io/file tmp-proj (str "rust-" out-dir-sub))
                b-dir (io/file tmp-proj (str "blood-" out-dir-sub))
                rr (run-proc (into [rbin] (conj args (str "rust-" out-dir-sub))) :dir cwd)
                br (run-proc (into [bbin] (conj args (str "blood-" out-dir-sub))) :dir cwd)]
            (if (or (not= (:exit rr) 0) (not= (:exit br) 0))
              (do
                (swap! diffs inc)
                (println (str "DIFF cli " name " rust_exit=" (:exit rr) " blood_exit=" (:exit br)))
                (println (str "  rust err:  " (:err rr)))
                (println (str "  blood err: " (:err br))))
              (let [rm (list-files-map r-dir)
                    bm (list-files-map b-dir)]
                (when (not= rm bm)
                  (swap! diffs inc)
                  (println (str "DIFF cli build-dir " name))
                  (println (str "  rust files:  " (keys rm)))
                  (println (str "  blood files: " (keys bm)))
                  (doseq [k (sort (set (concat (keys rm) (keys bm))))]
                    (when (not= (get rm k) (get bm k))
                      (println (str "  file " k ": " (pr-str (first-diff-line (get rm k "") (get bm k ""))))))))))))))
    (println (str "cli: " (- (count cli-checks) @diffs) "/" (count cli-checks) " PASS, " @diffs " diffs"))
    (when (> @diffs 0) (System/exit 1)))
  (finally
    (delete-tree tmp-proj)))

;; ---------- 6. Benchmark ----------
(println "Running deps.edn manifest benchmark (50 iters after warmup)...")
(println (str "  rust:  " (str/trim (must-ok (run-proc [rust-oracle "bench"] :in manifest-input) "rust bench"))))
(println (str "  blood: " (str/trim (must-ok (run-proc [blood-cli "stage6d-bench"] :in manifest-input) "blood bench"))))
