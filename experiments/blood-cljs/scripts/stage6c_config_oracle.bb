#!/usr/bin/env bb
;; Stage 6C-2 Rust-vs-Blood BuildConfiguration, ConfigFile, print_config & CLI oracle.
;; Run from repo root: bb experiments/blood-cljs/scripts/stage6c_config_oracle.bb

(require '[clojure.java.io :as io]
         '[clojure.string :as str])
(import '[java.nio.file Files])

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
    (when (.isDirectory f)
      (doseq [c (.listFiles f)] (delete-tree c)))
    (.delete f)))

(defn write-file [base rel content]
  (let [f (io/file base rel)]
    (.mkdirs (.getParentFile f))
    (spit f content)))

(defn list-files-map [^java.io.File root]
  (let [base (.toPath root)
        out (sorted-map)]
    (if-not (.exists root)
      out
      (reduce (fn [m ^java.io.File f]
                (if (.isFile f)
                  (assoc m (str (.relativize base (.toPath f))) (slurp f))
                  m))
              out
              (file-seq root)))))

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

(def rust-oracle "target/release/examples/blood_stage6c_config_oracle")
(def rust-cli "target/release/light-cljs")
(def blood-cli "experiments/blood-cljs/target/blood_cljs")

(println "Building Rust light-cljs + blood_stage6c_config_oracle...")
(must-ok (run-proc ["cargo" "build" "--release" "--bin" "light-cljs" "--example" "blood_stage6c_config_oracle"])
         "cargo build")

(println "Building Blood binary...")
(must-ok (run-proc ["blood" "build" "-o" "target/blood_cljs"] :dir "experiments/blood-cljs")
         "blood build")

;; ---------- BuildConfiguration suite ----------
(def build-config-cases
  [{:name "empty" :ops []}
   {:name "sorted_keys" :ops [[:insert "z/last" "1"] [:insert "a/first" "2"] [:insert "m" ":ok"]]}
   {:name "set_overrides" :ops [[:insert "a/one" "1"] [:set "a/one" "2"] [:set "b/two" "true"]]}
   {:name "neg_zero" :ops [[:insert "n" "-0.0"] [:insert "p" "0.0"] [:insert "i" "-0"]]}
   {:name "numbers_formats" :ops [[:insert "a" "1.0"] [:insert "b" "1e20"] [:insert "c" "1e21"]
                                  [:insert "d" "0.00001"] [:insert "e" "0.0000001"]
                                  [:insert "f" "-2.5e+3"] [:insert "g" "+42"]]}
   {:name "numbers_neg_exp" :ops [[:insert "a" "1e-6"] [:insert "b" "1e-7"] [:insert "c" "1.23e-10"]]}
   {:name "strings_escapes" :ops [[:insert "s" "\"hello\\n\\t\\\"\\\\\""]
                                  [:insert "u" "\"\\u0041\\u0007\\u007f\""]]}
   {:name "strings_lone_surrogate" :ops [[:insert "l" "\"a\\ud800b\\udc00c\""]]}
   {:name "strings_unicode" :ops [[:insert "u" "\"café 日本 🚀\""]]}
   {:name "collections_nested" :ops [[:insert "m" "{:z 1 :a [true false nil (1 2) #{3 1 2}]}"]]}
   {:name "map_key_ordering" :ops [[:insert "m" "{[2] :b [1] :a :k :c 10 :d 2 :e}"]]}
   {:name "set_ordering" :ops [[:insert "s" "#{:c :a :b 1 \"x\" nil true}"]]}
   {:name "list_vs_vec" :ops [[:insert "l" "(1 2 3)"] [:insert "v" "[1 2 3]"]]}
   {:name "map_neg_zero_distinct_ok" :ops [[:insert "m" "{0 :a 1 :b}"]]}
   {:name "err_colon_key" :ops [[:insert ":a/b" "1"]]}
   {:name "err_double_colon_key" :ops [[:insert "::a/b" "1"]]}
   {:name "err_bad_key" :ops [[:insert "not a key" "1"]]}
   {:name "err_empty_key" :ops [[:insert "" "1"]]}
   {:name "err_dup_key" :ops [[:insert "a/b" "1"] [:insert "a/b" "2"]]}
   {:name "err_empty_val" :ops [[:insert "a/b" "   "]]}
   {:name "err_two_forms" :ops [[:insert "a/b" "1 2"]]}
   {:name "err_bad_syntax" :ops [[:insert "a/b" "[1 2"]]}
   {:name "err_auto_kw" :ops [[:insert "a/b" "::foo"]]}
   {:name "err_leading_zero" :ops [[:insert "a/b" "01"]]}
   {:name "err_hex_num" :ops [[:insert "a/b" "0x10"]]}
   {:name "err_inf_num" :ops [[:insert "a/b" "1e500"]]}
   {:name "err_dup_map_num" :ops [[:insert "a/b" "{1 2 1.0 3}"]]}
   {:name "err_dup_map_neg_zero" :ops [[:insert "a/b" "{0 :a -0.0 :b}"]]}
   {:name "err_dup_set_seq" :ops [[:insert "a/b" "#{[1] (1)}"]]}
   {:name "err_symbol_val" :ops [[:insert "a/b" "foo"]]}])

(def bc-input
  (let [sb (StringBuilder.)]
    (doseq [{:keys [name ops]} build-config-cases]
      (.append sb (str "CASE\t" name "\n"))
      (doseq [[op k v] ops]
        (.append sb (str (if (= op :insert) "INSERT" "SET") "\t" k "\t" (hex-encode v) "\n")))
      (.append sb "END\n"))
    (.toString sb)))

(defn parse-bc-lines [out]
  (into {}
        (for [line (str/split-lines out)
              :when (seq line)]
          (let [parts (str/split line #"\t" -1)]
            [(nth parts 1) (vec parts)]))))

(println (str "Running build-config oracle (" (count build-config-cases) " cases)..."))
(let [r-out (must-ok (run-proc [rust-oracle "build-config"] :in bc-input) "rust build-config")
      b-out (must-ok (run-proc [blood-cli "stage6c-config-build-config"] :in bc-input) "blood build-config")
      rm (parse-bc-lines r-out)
      bm (parse-bc-lines b-out)
      diffs (atom 0)]
  (doseq [{:keys [name]} build-config-cases]
    (let [rv (get rm name)
          bv (get bm name)]
      (when (not= rv bv)
        (swap! diffs inc)
        (println (str "DIFF build-config " name))
        (println (str "  rust:  " (pr-str rv)))
        (println (str "  blood: " (pr-str bv))))))
  (println (str "build-config: " (- (count build-config-cases) @diffs) "/" (count build-config-cases) " PASS, " @diffs " diffs"))
  (when (> @diffs 0) (System/exit 1)))

;; ---------- ConfigFile + ConfigMerge + print_config suite ----------
(def tmp-merge-dir (.toFile (Files/createTempDirectory "blood-stage6c-merge-" (into-array java.nio.file.attribute.FileAttribute []))))
(def merge-file-path (str (.getAbsolutePath tmp-merge-dir) "/override.edn"))
(write-file tmp-merge-dir "override.edn" "{:output-dir \"out/from-file\" :compiler-options {:closure-defines {app/mode \"merged\"}}}")

(def config-cases
  [{:name "minimal_dev"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "minimal_release"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :release {:compiler-options {:optimizations :advanced :closure-defines {app/x 1} :checked-arrays :error}}}}}"
    :build "app" :mode "release" :watch false}
   {:name "minimal_watch"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}} :dev-http {8080 \"public\"} :nrepl {:port 9000}}"
    :build "app" :mode "dev" :watch true}
   {:name "all_settings_release_watch"
    :src (str "{:source-paths [\"src\" \"shared\"] "
              ":deps {:aliases [:dev]} "
              ":cache-root \".cache\" "
              ":cache-blockers [\"a\" \"b\"] "
              ":cache-retention {:per-namespace 5} "
              ":compile-threads 4 "
              ":dev-http {3000 {:root \"public\" :push-state true}} "
              ":nrepl {:port 7888 :host \"127.0.0.1\"} "
              ":builds {:app {:target :esm :output-dir \"out/app\" "
              ":modules {:main {:entries [app.main] :init-fn app.main/start :exports {:default app.main/api}}} "
              ":cache-blockers [\"b\" \"c\"] "
              ":config {:app/flavor :prod :app/n 1.0 :app/z -0.0} "
              ":compiler-options {:optimizations :simple :pseudo-names true :checked-arrays :warn :closure-defines {foo/bar \"baz\"}} "
              ":release {:output-dir \"dist/app\" :compiler-options {:optimizations :advanced :pseudo-names false :cljs-warnings {:undeclared-var :error} :closure-defines {foo/bar \"rel\"}}}}}}")
    :build "app" :mode "release" :watch true}
   {:name "dev_hides_release_only_settings"
    :src (str "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" "
              ":modules {:main {:entries [app.main]}} "
              ":compiler-options {:optimizations :advanced :pseudo-names true :cljs-warnings {:undeclared-var :warn} :checked-arrays :error :closure-defines {a/b 1}} "
              ":devtools {:preloads [app.dev] :before-load app.dev/pre :after-load app.dev/post}}}}")
    :build "app" :mode "dev" :watch false}
   {:name "deps_true_false_map"
    :src "{:source-paths [\"src\"] :deps true :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "deps_false"
    :src "{:source-paths [\"src\"] :deps false :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "node_test_target"
    :src "{:source-paths [\"src\" \"test\"] :builds {:test {:target :node-test :output-to \"out/test.js\" :ns-regexp \"-test$\"}}}"
    :build "test" :mode "dev" :watch false}
   {:name "browser_test_target"
    :src "{:source-paths [\"src\" \"test\"] :builds {:test {:target :browser-test :test-dir \"out/test\" :ns-regexp \".*-test$\"}}}"
    :build "test" :mode "dev" :watch false}
   {:name "env_all_types"
    :envs [["S" "hello"] ["K" "prod"] ["KW" ":staging"] ["N" "42"] ["F" "3.5"] ["B" "true"] ["E" "{:a 1}"]]
    :src (str "{:source-paths [\"src\"] "
              ":compile-threads #light-cljs/env [\"N\" :as :int] "
              ":builds {:app {:target :esm :output-dir #light-cljs/env [\"S\" :default \"out\"] "
              ":modules {:main {:entries [app.main]}} "
              ":config {:app/k #light-cljs/env [\"K\" :as :keyword] "
              ":app/kw #light-cljs/env [\"KW\" :as :keyword] "
              ":app/f #light-cljs/env [\"F\" :as :number] "
              ":app/b #light-cljs/env [\"B\" :as :boolean] "
              ":app/e #light-cljs/env [\"E\" :as :edn] "
              ":app/d #light-cljs/env [\"MISSING\" :default \"fallback\"]}}}}")
    :build "app" :mode "dev" :watch false}
   {:name "env_unset_default_absent"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :config {:app/x #light-cljs/env \"UNSET_VAR\"}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "env_unset_in_required"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir #light-cljs/env \"UNSET_DIR\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "env_bad_int"
    :envs [["N" "abc"]]
    :src "{:source-paths [\"src\"] :compile-threads #light-cljs/env [\"N\" :as :int] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "env_bad_bool"
    :envs [["B" "yes"]]
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :config {:app/b #light-cljs/env [\"B\" :as :boolean]}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "env_bad_edn"
    :envs [["E" "[1 2"]]
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :config {:app/e #light-cljs/env [\"E\" :as :edn]}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "light_cljs_overlay"
    :envs [["LIGHT_CLJS" "{:compile-threads 8 :builds {:app {:output-dir \"out/env\" :config {:app/v 2}}}}"]]
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :config {:app/v 1 :app/keep true}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "light_cljs_supplies_required"
    :envs [["LIGHT_CLJS" "{:source-paths [\"src\"]}"]]
    :src "{:builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "light_cljs_invalid"
    :envs [["LIGHT_CLJS" "{:bogus 1}"]]
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "merge_inline_deep_maps_vecs_nil"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :config {:app/a 1 :app/b {:x 1 :y 2} :app/c [1 2]}}}}"
    :merges ["{:output-dir \"out/merged\" :config {:app/b {:y 9 :z 3} :app/c [3]}}"]
    :build "app" :mode "dev" :watch false}
   {:name "merge_inline_release_defines"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :release {:compiler-options {:closure-defines {app/a 1}}}}}}"
    :merges ["{:compiler-options {:closure-defines {app/b 2}}}"]
    :build "app" :mode "release" :watch false}
   {:name "merge_inline_dev_refuses_defines"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :merges ["{:closure-defines {app/b 2}}"]
    :build "app" :mode "dev" :watch false}
   {:name "merge_inline_dev_refuses_checked_arrays"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :merges ["{:checked-arrays :error}"]
    :build "app" :mode "dev" :watch false}
   {:name "merge_inline_multiple"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :config {:app/x 1}}}}"
    :merges ["{:config {:app/x 2 :app/y 10}}" "{:config {:app/x 3}}"]
    :build "app" :mode "dev" :watch false}
   {:name "merge_file"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :merges [merge-file-path]
    :build "app" :mode "release" :watch false}
   {:name "merge_classpath_refused"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :merges ["classpath:foo.edn"]
    :build "app" :mode "dev" :watch false}
   {:name "merge_empty_refused"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :merges ["{}"]
    :build "app" :mode "dev" :watch false}
   {:name "merge_dev_section_refused"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :merges ["{:dev {:output-dir \"x\"}}"]
    :build "app" :mode "dev" :watch false}
   {:name "merge_missing_file"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :merges ["/nonexistent/light-cljs-merge-missing.edn"]
    :build "app" :mode "dev" :watch false}
   {:name "err_empty_file"
    :src "   \n;; comment\n"
    :build "app" :mode "dev" :watch false}
   {:name "err_two_top_forms"
    :src "{:source-paths [\"src\"] :builds {}} {:extra true}"
    :build "app" :mode "dev" :watch false}
   {:name "err_auto_resolve_kw"
    :src "{:source-paths [\"src\"] :builds {:app {::target :esm}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_hidden_dup_discard"
    :src "{:source-paths [\"src\"] #_ {:a 1 :a 2} :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_dup_map_key"
    :src "{:source-paths [\"src\"] :source-paths [\"other\"] :builds {}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_unknown_top_key_suggest"
    :src "{:source-path [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_no_equiv_dependencies"
    :src "{:dependencies [[org.clojure/clojurescript \"1.11\"]] :source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_no_equiv_jvm_opts"
    :src "{:jvm-opts [\"-Xmx2g\"] :source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_no_equiv_lein"
    :src "{:lein true :source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_no_equiv_asset_path"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :asset-path \"/js\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_unknown_build_key_suggest"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :out-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_missing_source_paths"
    :src "{:builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_missing_builds"
    :src "{:source-paths [\"src\"]}"
    :build "app" :mode "dev" :watch false}
   {:name "err_missing_target"
    :src "{:source-paths [\"src\"] :builds {:app {:output-dir \"out/app\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_missing_output_dir"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_output_dir_collision"
    :src "{:source-paths [\"src\"] :builds {:a {:target :esm :output-dir \"out/same\" :modules {:main {:entries [app.a]}}} :b {:target :esm :output-dir \"out/same\" :modules {:main {:entries [app.b]}}}}}"
    :build "a" :mode "dev" :watch false}
   {:name "err_output_dir_is_cache_store"
    :src "{:source-paths [\"src\"] :cache-root \".c\" :builds {:app {:target :esm :output-dir \".c/cache\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_output_dir_is_source_path"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"src\" :modules {:main {:entries [app.main]}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_dev_closure_defines"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :dev {:closure-defines {a/b 1}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_dev_checked_arrays"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :dev {:checked-arrays :error}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_invalid_opt_level"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :release {:optimizations :none}}}}"
    :build "app" :mode "release" :watch false}
   {:name "err_bad_modules_shape"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries []}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_bad_reader_syntax"
    :src "{:source-paths [\"src\"]"
    :build "app" :mode "dev" :watch false}
   {:name "err_build_not_map"
    :src "{:source-paths [\"src\"] :builds {:app []}}"
    :build "app" :mode "dev" :watch false}
   {:name "err_config_sym_key"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :config {z/a 1 a/b \"hi\" m/c {:b 2 :a 1}}}}}"
    :build "app" :mode "dev" :watch false}
   {:name "print_config_sorted_config_keys"
    :src "{:source-paths [\"src\"] :builds {:app {:target :esm :output-dir \"out/app\" :modules {:main {:entries [app.main]}} :config {:z/a 1 :a/b \"hi\" :m/c {:b 2 :a 1}}}}}"
    :build "app" :mode "dev" :watch false}])

(def cf-input
  (let [sb (StringBuilder.)]
    (doseq [{:keys [name path src envs merges build mode watch]} config-cases]
      (.append sb (str "CASE\t" name "\n"))
      (.append sb (str "FILE\t" (or path "light-cljs.edn") "\t" (hex-encode src) "\n"))
      (doseq [[k v] envs]
        (.append sb (str "ENV\t" k "\t" (hex-encode v) "\n")))
      (doseq [m merges]
        (.append sb (str "MERGE\t" (hex-encode m) "\n")))
      (.append sb (str "RUN\t" build "\t" mode "\t" (if watch "1" "0") "\n"))
      (.append sb "END\n"))
    (.toString sb)))

(defn parse-cf-lines [out]
  (into {}
        (for [line (str/split-lines out)
              :when (seq line)]
          (let [parts (str/split line #"\t" -1)]
            [(nth parts 1) (vec parts)]))))

(println (str "Running config-file oracle (" (count config-cases) " cases)..."))
(let [r-out (must-ok (run-proc [rust-oracle "config-file"] :in cf-input) "rust config-file")
      b-out (must-ok (run-proc [blood-cli "stage6c-config-file"] :in cf-input) "blood config-file")
      rm (parse-cf-lines r-out)
      bm (parse-cf-lines b-out)
      diffs (atom 0)]
  (doseq [{:keys [name]} config-cases]
    (let [rv (get rm name)
          bv (get bm name)]
      (when (not= rv bv)
        (swap! diffs inc)
        (println (str "DIFF config-file " name))
        (if (and (= (first rv) "OK") (= (first bv) "OK"))
          (let [rt (hex-decode (nth rv 3))
                bt (hex-decode (nth bv 3))]
            (println (str "  rust sha=" (nth rv 2) " blood sha=" (nth bv 2)))
            (println (str "  first diff: " (pr-str (first-diff-line rt bt))))
            (println (str "  --- rust ---\n" rt "\n  --- blood ---\n" bt)))
          (do
            (println (str "  rust:  " (pr-str rv)))
            (println (str "  blood: " (pr-str bv))))))))
  (println (str "config-file: " (- (count config-cases) @diffs) "/" (count config-cases) " PASS, " @diffs " diffs"))
  (when (> @diffs 0)
    (delete-tree tmp-merge-dir)
    (System/exit 1)))

;; ---------- Real CLI binary-vs-binary checks ----------
(def tmp-proj (.toFile (Files/createTempDirectory "blood-stage6c-cli-" (into-array java.nio.file.attribute.FileAttribute []))))
(try
  (write-file tmp-proj "src/app/shared.cljs"
              "(ns app.shared)\n(goog-define FLAVOR \"default\")\n(def label (str \"flavor:\" FLAVOR))\n")
  (write-file tmp-proj "src/app/main.cljs"
              "(ns app.main (:require [app.shared :as s]))\n(def message s/label)\n(defn start [] message)\n")
  (write-file tmp-proj "src/app/worker.cljs"
              "(ns app.worker (:require [app.shared :as s]))\n(def work s/label)\n")
  (write-file tmp-proj "sub/keep.txt" "ok\n")
  (write-file tmp-proj "merge.edn" "{:compiler-options {:closure-defines {app.shared/FLAVOR \"from-merge\"}}}")
  (write-file tmp-proj "light-cljs.edn"
              (str "{:source-paths [\"src\"]\n"
                   " :builds\n"
                   " {:app {:target :esm\n"
                   "        :output-dir \"out/app\"\n"
                   "        :modules {:main {:entries [app.main]\n"
                   "                         :init-fn app.main/start\n"
                   "                         :exports {:default app.main/message}}}\n"
                   "        :config {:app/mode :dev}\n"
                   "        :release {:output-dir \"dist/app\"\n"
                   "                  :compiler-options {:optimizations :advanced\n"
                   "                                     :pseudo-names true\n"
                   "                                     :closure-defines {app.shared/FLAVOR \"prod\"}}}}\n"
                   "  :worker {:target :esm\n"
                   "           :output-dir \"out/worker\"\n"
                   "           :modules {:main {:entries [app.worker]}}}}}"))

  (def cli-checks
    [{:name "compile_print_config" :args ["compile" "app" "--print-config"] :kind :stdout}
     {:name "release_print_config" :args ["release" "app" "--print-config"] :kind :stdout}
     {:name "multi_build_print_config" :args ["compile" "app" "worker" "--print-config"] :kind :stdout}
     {:name "print_config_flags"
      :args ["release" "app" "--print-config" "--config-merge" "merge.edn" "--define" "app.shared/FLAVOR=\"flag\""
             "--config" "app/mode=:prod" "--optimize" "simple" "--out-dir" "alt/app" "--jobs" "2"
             "--cache-blocker" "v1" "--no-cache"]
      :kind :stdout}
     {:name "print_config_light_cljs_env"
      :args ["compile" "app" "--print-config"]
      :env {"LIGHT_CLJS" "{:compile-threads 3 :builds {:app {:config {:app/env true}}}}"}
      :kind :stdout}
     {:name "subdir_discovery_print_config"
      :args ["compile" "app" "--print-config"]
      :subdir "sub"
      :kind :stdout}
     {:name "unknown_build_suggestion"
      :args ["compile" "ap"]
      :kind :exit-stderr}
     {:name "refused_flag_esm"
      :args ["compile" "app" "--esm"]
      :kind :exit-stderr}
     {:name "refused_flag_opt_none"
      :args ["compile" "app" "--optimize" "none"]
      :kind :exit-stderr}
     {:name "refused_flag_source_map"
      :args ["release" "app" "--source-map" "x.map"]
      :kind :exit-stderr}
     {:name "real_dev_build_app"
      :args ["compile" "app" "--no-cache" "--out-dir"]
      :out-dir-sub "dev-app"
      :kind :build-dir}
     {:name "real_release_build_app"
      :args ["release" "app" "--no-cache" "--config-merge" "merge.edn" "--out-dir"]
      :out-dir-sub "rel-app"
      :kind :build-dir}])

  (println (str "Running real CLI checks (" (count cli-checks) " cases)..."))
  (let [diffs (atom 0)
        root-abs (.getAbsolutePath tmp-proj)]
    (doseq [{:keys [name args kind env subdir out-dir-sub]} cli-checks]
      (let [cwd (if subdir (str root-abs "/" subdir) root-abs)
            r-abs (str (.getAbsolutePath (io/file (.getParentFile tmp-proj) "dummy")))
            _ r-abs]
        (case kind
          :stdout
          (let [rr (run-proc (into [(.getAbsolutePath (io/file rust-cli))] args) :dir cwd :env env)
                br (run-proc (into [(.getAbsolutePath (io/file blood-cli))] args) :dir cwd :env env)]
            (when (or (not= (:exit rr) (:exit br)) (not= (:out rr) (:out br)))
              (swap! diffs inc)
              (println (str "DIFF cli " name " rust_exit=" (:exit rr) " blood_exit=" (:exit br)))
              (println (str "  first diff: " (pr-str (first-diff-line (:out rr) (:out br)))))
              (when (seq (:err rr)) (println (str "  rust err:  " (:err rr))))
              (when (seq (:err br)) (println (str "  blood err: " (:err br))))))

          :exit-stderr
          (let [rr (run-proc (into [(.getAbsolutePath (io/file rust-cli))] args) :dir cwd :env env)
                br (run-proc (into [(.getAbsolutePath (io/file blood-cli))] args) :dir cwd :env env)]
            (when (or (not= (:exit rr) (:exit br)) (not= (:err rr) (:err br)))
              (swap! diffs inc)
              (println (str "DIFF cli " name " rust_exit=" (:exit rr) " blood_exit=" (:exit br)))
              (println (str "  rust err:  " (pr-str (:err rr))))
              (println (str "  blood err: " (pr-str (:err br))))))

          :build-dir
          (let [r-dir (io/file tmp-proj (str "rust-" out-dir-sub))
                b-dir (io/file tmp-proj (str "blood-" out-dir-sub))
                rr (run-proc (into [(.getAbsolutePath (io/file rust-cli))] (conj args (str "rust-" out-dir-sub))) :dir cwd :env env)
                br (run-proc (into [(.getAbsolutePath (io/file blood-cli))] (conj args (str "blood-" out-dir-sub))) :dir cwd :env env)]
            (if (or (not= (:exit rr) 0) (not= (:exit br) 0))
              (do
                (swap! diffs inc)
                (println (str "DIFF cli " name " rust_exit=" (:exit rr) " blood_exit=" (:exit br)))
                (println (str "  rust err:  " (:err rr)))
                (println (str "  blood err: " (:err br))))
              (let [rm (list-files-map r-dir)
                    bm (list-files-map b-dir)
                    ;; Normalize rust-<sub/blood-<sub directory name in printed JSON/maps if present
                    norm (fn [s prefix] (str/replace s prefix "<OUT>"))
                    rm-n (into (sorted-map) (for [[k v] rm] [k (norm v (str "rust-" out-dir-sub))]))
                    bm-n (into (sorted-map) (for [[k v] bm] [k (norm v (str "blood-" out-dir-sub))]))]
                (when (not= rm-n bm-n)
                  (swap! diffs inc)
                  (println (str "DIFF cli build-dir " name))
                  (println (str "  rust files:  " (keys rm-n)))
                  (println (str "  blood files: " (keys bm-n)))
                  (doseq [k (sort (set (concat (keys rm-n) (keys bm-n))))]
                    (when (not= (get rm-n k) (get bm-n k))
                      (println (str "  file " k ": " (pr-str (first-diff-line (get rm-n k "") (get bm-n k ""))))))))))))))
    (println (str "cli: " (- (count cli-checks) @diffs) "/" (count cli-checks) " PASS, " @diffs " diffs"))
    (when (> @diffs 0) (System/exit 1)))

  ;; ---------- Benchmark ----------
  (println "Running config-file benchmark (50 iters after warmup)...")
  (let [r-bench (str/trim (must-ok (run-proc [rust-oracle "bench"] :in cf-input) "rust bench"))
        b-bench (str/trim (must-ok (run-proc [blood-cli "stage6c-config-bench"] :in cf-input) "blood bench"))]
    (println (str "  rust:  " r-bench))
    (println (str "  blood: " b-bench)))
  (finally
    (delete-tree tmp-merge-dir)
    (delete-tree tmp-proj)))
