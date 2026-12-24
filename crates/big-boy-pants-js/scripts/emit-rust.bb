#!/usr/bin/env bb
;; Sync mechanically emitted Rust modules from Goose BBP into crates/bbp-tables and crates/bbp-vm.
;; Usage: bb crates/big-boy-pants-js/scripts/emit-rust.bb [entry.goose]

(require '[babashka.process :refer [shell]]
         '[clojure.java.io :as io]
         '[clojure.string :as str])

(def goose-bin (or (System/getenv "GOOSE_BIN") "/Users/admin/src/goose/build/goose"))
(def entry (or (first *command-line-args*) "crates/big-boy-pants-js/src/conformance.goose"))
(def tmp-dir "/tmp/bbp-emit-rust")

(def table-set
  #{"export_schema" "regexp_emoji" "regexp_folds" "regexp_properties" "unicode_data"})

;; Leaf layers (SCCs 0-26) + Goose stdlib used by leaf layers
(def leaf-set
  #{"gs_std_binary" "gs_std_math" "gs_std_os" "gs_std_std"
    "program" "vm" "value" "integer" "number_text" "language_tag" "readiness"
    "regexp_case" "regexp_parse" "regexp_sets" "regexp_compile" "regexp_match" "regexp_set_match"
    "js_identifiers" "js_lexer" "js_syntax" "js_parser" "js_image" "js_bind" "js_eval" "js_ops" "js_expr" "js_lower"})

;; Clean tmp dir
(let [d (io/file tmp-dir)]
  (when (.exists d)
    (doseq [f (.listFiles d)] (.delete f)))
  (.mkdirs d))

(shell goose-bin "--emit-rust" tmp-dir entry)

(let [src-dir (io/file tmp-dir)
      files (->> (.listFiles src-dir)
                 (filter #(and (str/ends-with? (.getName %) ".rs") (not= (.getName %) "mod.rs")))
                 (sort-by #(.getName %)))
      tables-dir (io/file "crates/bbp-tables/src")
      vm-dir (io/file "crates/bbp-vm/src")
      leaf-mods (atom [])
      full-mods (atom [])]
  (.mkdirs tables-dir)
  (.mkdirs vm-dir)
  (doseq [f files]
    (let [stem (str/replace (.getName f) #"\.rs$" "")]
      (cond
        (table-set stem)
        (io/copy f (io/file tables-dir (.getName f)))
        (leaf-set stem)
        (do (io/copy f (io/file vm-dir (.getName f)))
            (swap! leaf-mods conj stem))
        :else
        (do (io/copy f (io/file vm-dir (.getName f)))
            (swap! full-mods conj stem)))))
  (spit (io/file vm-dir "lib.rs")
        (str "#![no_std]\n"
             "#![allow(unused_variables, unused_mut, unused_parens, dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::all)]\n\n"
             "pub use bbp_tables::{export_schema, regexp_emoji, regexp_folds, regexp_properties, unicode_data};\n\n"
             "// Leaf layers (SCCs 0-26) + Goose stdlib\n"
             (str/join "\n" (map #(str "pub mod " % ";") @leaf-mods))
             "\n\n// Core VM + JIT + Host layers (SCC 27+, enabled via --features full-vm)\n"
             (str/join "\n" (map #(str "#[cfg(feature = \"full-vm\")]\npub mod " % ";") @full-mods))
             "\n"))
  (println "Synced" (count table-set) "table mods," (count @leaf-mods) "leaf mods," (count @full-mods) "full-vm mods from" entry))
