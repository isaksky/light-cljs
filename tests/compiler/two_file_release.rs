//! Release output parity for two-file namespaces (compile-time `.cljc` half +
//! runtime `.cljs`/`.lcljs` half) against the equivalent single-file `.cljc`
//! namespace (light-cljs-1191): byte-identical output across levels (plus the
//! documented exceptions where `(meta #'var)` or an escaped `gensym` literal
//! legitimately differs and changes the per-build runtime key), removal of
//! macro-only helpers/constants/runtime units at `advanced` and `prepare`,
//! top-level side effects in the compile-time half, chunked `--out-dir`
//! placement under `light.lazy/loadable`, and `--size-report` parity including
//! per-half source attribution.

use crate::chunked_execution::{run_directory, run_modules};
use crate::json::Json;
use crate::optimization::{execute, readable};
use crate::temp_dir::TempDir;
use light_cljs::analyzer::AnalysisOptions;
use light_cljs::chunks::plan;
use light_cljs::compiler::{analyze_namespace_entry, analyze_namespace_entry_with_sources};
use light_cljs::runtime_key::RuntimeKey;
use light_cljs::runtime_slice::{Demand, RuntimeName};
use light_cljs::source_map::SourceFile;
use light_cljs::{
    ApplicationOptions, GlobalId, MacroHost, OptimizationLevel, Program, prepare_application,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Write `(relative_path, contents)` pairs under a fresh temp source root.
fn write_root(prefix: &str, files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new(prefix);
    for (rel, content) in files {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }
    dir
}

/// Analyze `entry` from one filesystem source root with no warnings expected.
fn analyze_root(root: &Path, entry: &str) -> Program {
    let mut warnings = Vec::new();
    let program = analyze_namespace_entry(
        entry,
        &[PathBuf::from(root)],
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut warnings,
    )
    .unwrap_or_else(|error| panic!("analyze {entry} in {}: {error}", root.display()));
    assert!(
        warnings.is_empty(),
        "unexpected warnings for {entry}: {warnings:?}"
    );
    program
}

/// Run the `light-cljs` CLI with `args` and return `(success, stdout, stderr)`.
fn run_cli(args: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(args)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// Evaluate an emitted JS expression in Node and return its printed stdout.
fn eval_js(js: &str) -> String {
    execute(&format!("console.log({js});"))
}

/// Look up the exact `GlobalId` of `namespace/name` in `program`.
fn find_global(program: &Program, namespace: &str, name: &str) -> GlobalId {
    program
        .globals
        .iter()
        .enumerate()
        .find_map(|(index, global)| {
            (global.namespace == namespace && global.name == name).then_some(GlobalId(index))
        })
        .unwrap_or_else(|| panic!("missing global {namespace}/{name}"))
}

/// Whether `js` contains `ident` as a standalone JS identifier token (so `g1`
/// never matches `g10` or `g1_0`).
fn contains_ident(js: &str, ident: &str) -> bool {
    let bytes = js.as_bytes();
    let is_id = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    let mut start = 0;
    while let Some(pos) = js[start..].find(ident) {
        let abs = start + pos;
        let before_ok = abs == 0 || !is_id(bytes[abs - 1]);
        let after = abs + ident.len();
        let after_ok = after == bytes.len() || !is_id(bytes[after]);
        if before_ok && after_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

/// Extract a JSON number.
fn json_number(value: &Json) -> f64 {
    let Json::Number(n) = value else {
        panic!("expected JSON number: {value:?}")
    };
    *n
}

/// Sorted filenames inside `dir`.
fn list_dir(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn two_file_advanced_output_matches_one_file_byte_for_byte() {
    // Case A: macros, macro-only helpers/constants/derived def, macro-only
    // required namespace (`clojure.string`), shared helper, auto-gensym macro,
    // `declare` of a runtime fn from the compile-time half, and runtime fns.
    let foo_cljc_half = r#"
(ns foo
  (:require [clojure.string :as str]))

(declare runtime-scale)

(def macro-only-prefix "TWO_FILE_MACRO_ONLY_PREFIX")
(def macro-only-table {:alpha "TWO_FILE_MACRO_ONLY_ENTRY"})
(def macro-only-derived (mapv inc [1 2 3]))

(defn macro-only-compute [k n]
  (+ (count (str/upper-case (str macro-only-prefix "-" (get macro-only-table k))))
     (mod n 7)
     (apply + macro-only-derived)))

(defn shared-add [a b]
  (+ a b))

(defmacro tagged-sum [k n x]
  (let [base (macro-only-compute k n)]
    `(+ ~base (shared-add ~x 1))))

(defmacro with-double [x]
  `(let [v# ~x]
     (+ v# v#)))

(defmacro scaled-plus-one [x]
  `(+ (runtime-scale ~x) 1))
"#;
    let foo_cljs_half = r#"
(ns foo)

(defn runtime-scale [x]
  (* x 3))

(defn run [x]
  [(tagged-sum :alpha 10 x)
   (with-double (shared-add x 2))
   (scaled-plus-one x)])
"#;
    let foo_single_cljc = format!(
        "{}\n{}",
        foo_cljc_half,
        foo_cljs_half.trim_start().strip_prefix("(ns foo)").unwrap()
    );
    let main_cljs = r#"
(ns app.main
  (:require [foo :as f]))

;; Read a host global fallback so `advanced` cannot constant-fold `f/run` away
;; and must keep real runtime calls/expressions from both halves in the output.
(def result (let [x (or (.-__twoFileInput js/globalThis) 10)]
  (pr-str [(f/run x) (f/tagged-sum :alpha 4 x) (f/shared-add x 8)])))
"#;

    let one_dir = write_root(
        "two-file-parity-one",
        &[("foo.cljc", &foo_single_cljc), ("app/main.cljs", main_cljs)],
    );
    let two_dir = write_root(
        "two-file-parity-two",
        &[
            ("foo.cljc", foo_cljc_half),
            ("foo.cljs", foo_cljs_half),
            ("app/main.cljs", main_cljs),
        ],
    );

    // Expected (with x = 10):
    // len("TWO_FILE_MACRO_ONLY_PREFIX-TWO_FILE_MACRO_ONLY_ENTRY") = 26 + 1 + 25 = 52
    // apply + [2 3 4] = 9
    // n=10: mod(10,7)=3 -> base=64, shared-add(10,1)=11 -> 75
    // with-double(shared-add(10,2))=24, scaled-plus-one(10)=31
    // n=4: mod(4,7)=4 -> base=65, shared-add(10,1)=11 -> 76
    // shared-add(10,8)=18
    let expected = "[[75 24 31] 76 18]\n";

    let one_prog = analyze_root(one_dir.path(), "app.main");
    let two_prog = analyze_root(two_dir.path(), "app.main");

    for level in OptimizationLevel::ALL {
        let one_js = prepare_application(&one_prog, ApplicationOptions::new(level)).emit_js();
        let two_js = prepare_application(&two_prog, ApplicationOptions::new(level)).emit_js();
        assert_eq!(eval_js(&one_js), expected, "one-file at {level}");
        assert_eq!(eval_js(&two_js), expected, "two-file at {level}");
        assert_eq!(
            two_js.as_bytes(),
            one_js.as_bytes(),
            "{level} emit_js bytes diverged between two-file and one-file"
        );
    }

    // `--pseudo-names` at `advanced` is also byte-identical between one-file
    // and two-file (including the auto-gensym macro expansion).
    let one_pseudo =
        prepare_application(&one_prog, readable(OptimizationLevel::Advanced)).emit_js();
    let two_pseudo =
        prepare_application(&two_prog, readable(OptimizationLevel::Advanced)).emit_js();
    assert_eq!(
        two_pseudo.as_bytes(),
        one_pseudo.as_bytes(),
        "advanced --pseudo-names bytes diverged"
    );

    // `--esm` output at `advanced` is also byte-identical.
    let one_esm = prepare_application(
        &one_prog,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_esm();
    let two_esm = prepare_application(
        &two_prog,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_esm();
    assert_eq!(
        two_esm.as_bytes(),
        one_esm.as_bytes(),
        "advanced emit_esm bytes diverged"
    );

    // CLI `release --no-cache` matches byte-for-byte too.
    let (ok_one, cli_one, err_one) = run_cli(&[
        "release",
        "--no-cache",
        "--esm",
        "--export",
        "default=app.main/result",
        "--entry",
        "app.main",
        "--source-paths",
        one_dir.path().to_str().unwrap(),
    ]);
    assert!(ok_one, "one-file CLI release failed: {err_one}");
    let (ok_two, cli_two, err_two) = run_cli(&[
        "release",
        "--no-cache",
        "--esm",
        "--export",
        "default=app.main/result",
        "--entry",
        "app.main",
        "--source-paths",
        two_dir.path().to_str().unwrap(),
    ]);
    assert!(ok_two, "two-file CLI release failed: {err_two}");
    assert_eq!(
        cli_two.as_bytes(),
        cli_one.as_bytes(),
        "CLI release bytes diverged"
    );
    assert_eq!(
        eval_js(
            cli_two
                .strip_prefix("export default ")
                .unwrap()
                .trim_end()
                .trim_end_matches(';')
        ),
        expected
    );

    // Divergence guard: commuting `(* x 3)` -> `(* 3 x)` on the two-file side
    // keeps the exact same runtime result but MUST change the emitted bytes.
    let perturbed_cljs = foo_cljs_half.replace("(* x 3)", "(* 3 x)");
    let perturbed_dir = write_root(
        "two-file-parity-perturbed",
        &[
            ("foo.cljc", foo_cljc_half),
            ("foo.cljs", &perturbed_cljs),
            ("app/main.cljs", main_cljs),
        ],
    );
    let perturbed_prog = analyze_root(perturbed_dir.path(), "app.main");
    let perturbed_js = prepare_application(
        &perturbed_prog,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    let one_adv = prepare_application(
        &one_prog,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    assert_ne!(
        perturbed_js.as_bytes(),
        one_adv.as_bytes(),
        "perturbed two-file output must differ from one-file output"
    );

    // `.cljc` + `.lcljs` with `:lcljs` reader conditionals in both halves also
    // matches the equivalent single-file `.cljc` byte-for-byte at `advanced`.
    let lcljs_cljc = r#"
(ns foo)
#?(:lcljs (defn macro-only-offset [] 7)
   :cljs  (defn macro-only-offset [] 999))
(defmacro shifted [x]
  `(+ ~x ~(macro-only-offset)))
"#;
    let lcljs_rt = r#"
(ns foo)
(defn run [x]
  (+ (shifted x) #?(:lcljs 10 :cljs 999)))
"#;
    let lcljs_single = format!(
        "{}\n{}",
        lcljs_cljc,
        lcljs_rt.trim_start().strip_prefix("(ns foo)").unwrap()
    );
    let lcljs_main = "(ns app.main (:require [foo :as f]))\n(f/run 5)\n";
    let lcljs_one_dir = write_root(
        "two-file-lcljs-one",
        &[("foo.cljc", &lcljs_single), ("app/main.cljs", lcljs_main)],
    );
    let lcljs_two_dir = write_root(
        "two-file-lcljs-two",
        &[
            ("foo.cljc", lcljs_cljc),
            ("foo.lcljs", lcljs_rt),
            ("app/main.cljs", lcljs_main),
        ],
    );
    let lcljs_one_js = prepare_application(
        &analyze_root(lcljs_one_dir.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    let lcljs_two_js = prepare_application(
        &analyze_root(lcljs_two_dir.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    assert_eq!(
        lcljs_two_js.as_bytes(),
        lcljs_one_js.as_bytes(),
        ".cljc + .lcljs advanced output diverged from single-file .cljc"
    );
    assert_eq!(eval_js(&lcljs_two_js), "22\n");

    // Case B: protocols, records, and multimethods split across halves match
    // the one-file equivalent byte-for-byte at `advanced`.
    let proto_cljc = r#"
(ns shapes)
(defprotocol Area
  (area [this]))
(defmulti kind-tag :kind)
(defmethod kind-tag :box [_] "box")
(defn macro-only-factor [] 2)
(defmacro doubled-area [shape]
  `(* ~(macro-only-factor) (area ~shape)))
"#;
    let proto_cljs = r#"
(ns shapes)
(defrecord Box [w h]
  Area
  (area [_] (* w h)))
(defmethod kind-tag :wide [_] "wide")
(defn measure [w h]
  [(doubled-area (->Box w h))
   (kind-tag {:kind :box})
   (kind-tag {:kind :wide})])
"#;
    let proto_single = format!(
        "{}\n{}",
        proto_cljc,
        proto_cljs.trim_start().strip_prefix("(ns shapes)").unwrap()
    );
    let proto_main = "(ns app.main (:require [shapes :as s]))\n(pr-str (s/measure 3 4))\n";
    let proto_one_dir = write_root(
        "two-file-proto-one",
        &[
            ("shapes.cljc", &proto_single),
            ("app/main.cljs", proto_main),
        ],
    );
    let proto_two_dir = write_root(
        "two-file-proto-two",
        &[
            ("shapes.cljc", proto_cljc),
            ("shapes.cljs", proto_cljs),
            ("app/main.cljs", proto_main),
        ],
    );
    let proto_one_js = prepare_application(
        &analyze_root(proto_one_dir.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    let proto_two_js = prepare_application(
        &analyze_root(proto_two_dir.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    assert_eq!(
        proto_two_js.as_bytes(),
        proto_one_js.as_bytes(),
        "protocol/record/multimethod two-file advanced output diverged from one-file"
    );
    assert_eq!(eval_js(&proto_two_js), "[24 \"box\" \"wide\"]\n");
}

#[test]
fn macro_only_helper_constants_and_runtime_units_absent_at_advanced_and_prepare() {
    let foo_cljc = r#"
(ns foo
  (:require [clojure.string :as str]))

(def macro-only-lit "MACRO_ONLY_LIT_SENTINEL")
(def macro-only-table {:macro-only-kw "MACRO_ONLY_MAP_SENTINEL"})
(def macro-only-derived (mapv inc [10 20 30]))

(def macro-only-named
  (fn macro_only_named_fn [n]
    (+ (mod n 7) (max n 3))))

(defn macro-only-helper [n]
  (+ (macro-only-named n)
     (count (str/upper-case macro-only-lit))
     (count (:macro-only-kw macro-only-table))
     (apply + macro-only-derived)))

(defn shared-helper [x]
  (+ x 100))

(defmacro make-pair [n]
  (let [computed (macro-only-helper n)]
    `[~computed (shared-helper ~n)]))
"#;
    let foo_cljs = r#"
(ns foo)

(defn entry-fn []
  (make-pair 12))
"#;
    let main_cljs = r#"
(ns app.main
  (:require [foo :as f]))

(def result (let [[a b] (f/entry-fn)]
  (+ a b)))
"#;
    let dir = write_root(
        "two-file-macro-only",
        &[
            ("foo.cljc", foo_cljc),
            ("foo.cljs", foo_cljs),
            ("app/main.cljs", main_cljs),
        ],
    );
    // Expected:
    // mod(12,7)=5, max(12,3)=12 -> 17
    // len("MACRO_ONLY_LIT_SENTINEL")=23, len("MACRO_ONLY_MAP_SENTINEL")=23
    // apply + [11 21 31] = 63
    // computed = 17 + 23 + 23 + 63 = 126
    // shared-helper(12) = 112
    // 126 + 112 = 238
    let expected = "238\n";

    let mut warnings = Vec::new();
    let (program, files) = analyze_namespace_entry_with_sources(
        "app.main",
        &[PathBuf::from(dir.path())],
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut warnings,
    )
    .expect("two-file macro-only program analyzes");
    assert!(warnings.is_empty(), "{warnings:?}");
    let source_files: Vec<SourceFile<'_>> = files
        .iter()
        .map(|(path, text)| SourceFile {
            url: path.to_str().unwrap(),
            text: text.as_str(),
        })
        .collect();
    let lit_id = find_global(&program, "foo", "macro-only-lit");
    let table_id = find_global(&program, "foo", "macro-only-table");
    let derived_id = find_global(&program, "foo", "macro-only-derived");
    let named_id = find_global(&program, "foo", "macro-only-named");
    let helper_id = find_global(&program, "foo", "macro-only-helper");
    assert!(
        !program
            .globals
            .iter()
            .any(|g| g.namespace == "foo" && g.name == "make-pair"),
        "defmacro should not register a runtime global"
    );

    // At `None`, the unoptimized output retains `clojure.string`'s raw `js*`
    // (which triggers `hygienic_js` `__light0_` prefixing) as well as the
    // helper's global, body sentinels, and runtime calls. Every token asserted
    // absent at `Advanced` below is first verified present at `None`.
    let none = prepare_application(&program, readable(OptimizationLevel::None));
    let none_js = none.emit_js();
    let (_, none_map) = none.emit_js_mapped();
    let none_map_json = Json::parse(&none_map.to_json(None, &source_files, false));
    assert!(
        contains_ident(&none_js, &format!("__light0_g{}", helper_id.0)),
        "expected macro-only helper __light0_g{} in none output",
        helper_id.0
    );
    assert!(
        contains_ident(&none_js, &format!("__light0_g{}", named_id.0)),
        "expected macro-only named fn __light0_g{} in none output",
        named_id.0
    );
    assert!(
        none_map_json
            .get("names")
            .items()
            .iter()
            .any(|name| name.str() == "macro-only-helper"),
        "expected macro-only-helper in none source-map names"
    );
    for expected_in_none in [
        "MACRO_ONLY_LIT_SENTINEL",
        "MACRO_ONLY_MAP_SENTINEL",
        "macro-only-kw",
        "toUpperCase",
        "mod",
        "max",
        "mapv",
    ] {
        assert!(
            none_js.contains(expected_in_none),
            "expected `{expected_in_none}` in none output"
        );
    }
    assert_eq!(eval_js(&none_js), expected);

    // At `Prepare`, inert macro-only definitions (literals, scalar map, and fn
    // helpers) are removed, while the non-inert core-call def
    // (`macro-only-derived`) remains because `Prepare` does not evaluate
    // general core-call purity.
    let prep = prepare_application(&program, readable(OptimizationLevel::Prepare));
    let prep_js = prep.emit_js();
    for (label, id) in [
        ("macro-only-lit", lit_id),
        ("macro-only-table", table_id),
        ("macro-only-named", named_id),
        ("macro-only-helper", helper_id),
    ] {
        assert!(
            !contains_ident(&prep_js, &format!("g{}", id.0)),
            "{label} (g{}) should be removed at prepare:\n{prep_js}",
            id.0
        );
    }
    assert!(
        contains_ident(&prep_js, &format!("g{}", derived_id.0)),
        "Prepare keeps unused core-call def initializers (g{})",
        derived_id.0
    );
    assert!(!prep_js.contains("MACRO_ONLY_LIT_SENTINEL"));
    assert!(!prep_js.contains("MACRO_ONLY_MAP_SENTINEL"));
    assert!(!prep_js.contains("macro-only-kw"));
    assert_eq!(eval_js(&prep_js), expected);

    // At `Advanced` (with `--pseudo-names`), every macro-only definition,
    // constant, and runtime unit only it needed is absent.
    let adv_readable = prepare_application(&program, readable(OptimizationLevel::Advanced));
    let adv_readable_js = adv_readable.emit_js();
    let (_, adv_map) = adv_readable.emit_js_mapped();
    let adv_map_json = Json::parse(&adv_map.to_json(None, &source_files, false));
    assert!(
        !adv_map_json
            .get("names")
            .items()
            .iter()
            .any(|name| name.str() == "macro-only-helper"),
        "macro-only-helper leaked into advanced source-map names"
    );
    for (label, id) in [
        ("macro-only-lit", lit_id),
        ("macro-only-table", table_id),
        ("macro-only-derived", derived_id),
        ("macro-only-named", named_id),
        ("macro-only-helper", helper_id),
    ] {
        assert!(
            !contains_ident(&adv_readable_js, &format!("g{}", id.0))
                && !contains_ident(&adv_readable_js, &format!("g{}_0", id.0)),
            "{label} (g{}) leaked into advanced --pseudo-names output:\n{adv_readable_js}",
            id.0
        );
    }
    for forbidden in [
        "MACRO_ONLY_LIT_SENTINEL",
        "MACRO_ONLY_MAP_SENTINEL",
        "macro-only-kw",
        "toUpperCase",
        "rt$mod",
        "rt$max",
        "rt$mapv",
    ] {
        assert!(
            !adv_readable_js.contains(forbidden),
            "forbidden macro-only token `{forbidden}` leaked into advanced --pseudo-names output:\n{adv_readable_js}"
        );
    }
    let retention = adv_readable.retention();
    let unit_names: Vec<&str> = retention.units.iter().map(|u| u.name).collect();
    for forbidden_unit in ["mod", "max", "mapv", "inc"] {
        assert!(
            !unit_names.contains(&forbidden_unit),
            "macro-only runtime unit `{forbidden_unit}` retained at advanced: {unit_names:?}"
        );
    }
    assert_eq!(eval_js(&adv_readable_js), expected);

    // Verify via CLI `compile --no-cache --optimize prepare --pseudo-names` and
    // `release --no-cache --pseudo-names` as well.
    let (ok_prep, cli_prep, err_prep) = run_cli(&[
        "compile",
        "--no-cache",
        "--optimize",
        "prepare",
        "--pseudo-names",
        "--esm",
        "--export",
        "default=app.main/result",
        "--entry",
        "app.main",
        "--source-paths",
        dir.path().to_str().unwrap(),
    ]);
    assert!(
        ok_prep,
        "CLI compile --optimize prepare --pseudo-names failed: {err_prep}"
    );
    let module = light_cljs::compiler::analyze_module(
        &light_cljs::module::Module {
            exports: vec![("default".into(), "app.main/result".into())],
            ..Default::default()
        },
        &[dir.path().to_owned()],
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
    assert_eq!(
        cli_prep,
        prepare_application(&module, readable(OptimizationLevel::Prepare)).emit_esm()
    );

    let (ok, cli_pseudo, err) = run_cli(&[
        "release",
        "--no-cache",
        "--pseudo-names",
        "--esm",
        "--export",
        "default=app.main/result",
        "--entry",
        "app.main",
        "--source-paths",
        dir.path().to_str().unwrap(),
    ]);
    assert!(ok, "CLI release --pseudo-names failed: {err}");
    assert_eq!(
        cli_pseudo,
        prepare_application(&module, readable(OptimizationLevel::Advanced)).emit_esm()
    );
    assert!(
        !cli_pseudo.contains("__light0_"),
        "dropping clojure.string should remove raw-js hygiene prefixing"
    );
    assert_eq!(
        eval_js(
            cli_pseudo
                .strip_prefix("export default ")
                .unwrap()
                .trim_end()
                .trim_end_matches(';')
        ),
        expected
    );

    // And terse `advanced` runs identically and drops all sentinels too.
    let adv_terse = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    for forbidden in [
        "MACRO_ONLY_LIT_SENTINEL",
        "MACRO_ONLY_MAP_SENTINEL",
        "macro-only-kw",
        "toUpperCase",
    ] {
        assert!(
            !adv_terse.contains(forbidden),
            "{forbidden} in terse output"
        );
    }
    assert_eq!(eval_js(&adv_terse), expected);
}

#[test]
fn compile_time_half_top_level_side_effects_match_one_file_semantics() {
    let log_cljs = r#"
(ns app.log)
(def events (atom []))
(defn note! [tag]
  (swap! events conj tag)
  tag)
"#;
    let foo_cljc_half = r#"
(ns foo
  (:require [app.log :as log]))

(def unused-impure-def (log/note! :cljc-impure-def))
(log/note! :cljc-top-call)

(def pure-macro-only-sentinel "PURE_HELPER_DROPPED_DESPITE_SIDE_EFFECTS")
(defn pure-macro-only-helper [] (count pure-macro-only-sentinel))
(defmacro answer [] (pure-macro-only-helper))
"#;
    let foo_cljs_half = r#"
(ns foo
  (:require [app.log :as log]))

(log/note! :cljs-top-call)
(defn run []
  [@log/events (answer)])
"#;
    let foo_single_cljc = format!(
        "{}\n{}",
        foo_cljc_half,
        foo_cljs_half
            .trim_start()
            .strip_prefix("(ns foo\n  (:require [app.log :as log]))")
            .unwrap()
    );
    let main_cljs = r#"
(ns app.main
  (:require [foo :as f]))

(pr-str (f/run))
"#;

    let one_dir = write_root(
        "two-file-effects-one",
        &[
            ("app/log.cljs", log_cljs),
            ("foo.cljc", &foo_single_cljc),
            ("app/main.cljs", main_cljs),
        ],
    );
    let two_dir = write_root(
        "two-file-effects-two",
        &[
            ("app/log.cljs", log_cljs),
            ("foo.cljc", foo_cljc_half),
            ("foo.cljs", foo_cljs_half),
            ("app/main.cljs", main_cljs),
        ],
    );

    // len("PURE_HELPER_DROPPED_DESPITE_SIDE_EFFECTS") = 40
    let expected = "[[:cljc-impure-def :cljc-top-call :cljs-top-call] 40]\n";
    let one_prog = analyze_root(one_dir.path(), "app.main");
    let two_prog = analyze_root(two_dir.path(), "app.main");

    for level in OptimizationLevel::ALL {
        let one_js = prepare_application(&one_prog, ApplicationOptions::new(level)).emit_js();
        let two_js = prepare_application(&two_prog, ApplicationOptions::new(level)).emit_js();
        assert_eq!(eval_js(&one_js), expected, "one-file at {level}");
        assert_eq!(eval_js(&two_js), expected, "two-file at {level}");
        assert_eq!(
            two_js.as_bytes(),
            one_js.as_bytes(),
            "side-effecting compile-time half {level} output diverged from one-file"
        );
        if level == OptimizationLevel::Advanced {
            assert!(
                !two_js.contains("PURE_HELPER_DROPPED_DESPITE_SIDE_EFFECTS"),
                "pure macro-only helper must still be dropped alongside top-level side effects"
            );
        }
    }
}

#[test]
fn two_file_namespace_chunked_build_places_it_in_lazy_chunk_and_matches_one_file() {
    let log_cljs = r#"
(ns app.log)
(def events (atom []))
(defn note! [tag]
  (swap! events conj tag))
"#;
    let feat_cljc_half = r#"
(ns app.feat
  (:require [app.log :as log]))

(log/note! :feat-cljc-loaded)

(def macro-only-secret "LAZY_MACRO_ONLY_SENTINEL")
(defn macro-only-code [n]
  (+ (count macro-only-secret) (mod n 5)))
(defmacro feat-const [n]
  (macro-only-code n))

(defn cljc-runtime [x]
  (max x 10))
"#;
    let feat_cljs_half = r#"
(ns app.feat
  (:require [app.log :as log]))

(log/note! :feat-cljs-loaded)

(defn run [x]
  (+ (feat-const 9) (cljc-runtime x)))
"#;
    let feat_single_cljc = format!(
        "{}\n{}",
        feat_cljc_half,
        feat_cljs_half
            .trim_start()
            .strip_prefix("(ns app.feat\n  (:require [app.log :as log]))")
            .unwrap()
    );
    let main_cljs = r#"
(ns app.main
  (:require [app.log :as log]
            [light.lazy :as lazy]))

(def feat (lazy/loadable app.feat/run))

(js/lightObserve (pr-str [:before @log/events (lazy/loaded? feat)]))
(def result (-> (lazy/load feat)
    (.then (fn [run]
             (let [v (run 7)]
               (js/lightObserve (pr-str [:after @log/events (lazy/loaded? feat) v]))
               v)))))
"#;

    let one_dir = write_root(
        "two-file-chunks-one",
        &[
            ("app/log.cljs", log_cljs),
            ("app/feat.cljc", &feat_single_cljc),
            ("app/main.cljs", main_cljs),
        ],
    );
    let two_dir = write_root(
        "two-file-chunks-two",
        &[
            ("app/log.cljs", log_cljs),
            ("app/feat.cljc", feat_cljc_half),
            ("app/feat.cljs", feat_cljs_half),
            ("app/main.cljs", main_cljs),
        ],
    );

    let analyze_result = |root: &Path| {
        light_cljs::compiler::analyze_module(
            &light_cljs::module::Module {
                exports: vec![("default".into(), "app.main/result".into())],
                ..Default::default()
            },
            &[root.to_owned()],
            &mut MacroHost::new(),
            AnalysisOptions::default(),
            &mut Vec::new(),
        )
        .unwrap()
    };
    // Check chunk-plan invariants across all optimization levels.
    let two_prog = analyze_result(two_dir.path());
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&two_prog, ApplicationOptions::new(level));
        let chunk_plan = plan(&two_prog, &prepared);
        crate::chunks::check(&two_prog, &prepared, &chunk_plan, level);
    }

    // Build both one-file and two-file with CLI `release --no-cache --out-dir`.
    let one_out = TempDir::new("two-file-chunks-out-one");
    let two_out = TempDir::new("two-file-chunks-out-two");
    let (ok_one, stdout_one, stderr_one) = run_cli(&[
        "release",
        "--no-cache",
        "--export",
        "default=app.main/result",
        "--entry",
        "app.main",
        "--source-paths",
        one_dir.path().to_str().unwrap(),
        "--out-dir",
        one_out.path().to_str().unwrap(),
    ]);
    assert!(
        ok_one && stdout_one.is_empty() && stderr_one.is_empty(),
        "{stderr_one}"
    );

    let (ok_two, stdout_two, stderr_two) = run_cli(&[
        "release",
        "--no-cache",
        "--export",
        "default=app.main/result",
        "--entry",
        "app.main",
        "--source-paths",
        two_dir.path().to_str().unwrap(),
        "--out-dir",
        two_out.path().to_str().unwrap(),
    ]);
    assert!(
        ok_two && stdout_two.is_empty() && stderr_two.is_empty(),
        "{stderr_two}"
    );

    let files = list_dir(two_out.path());
    assert_eq!(files, vec!["app.feat.js", "app.main.js", "chunks.json"]);
    assert_eq!(list_dir(one_out.path()), files);

    // Every chunk file and `chunks.json` is byte-identical between one-file and
    // two-file.
    for name in &files {
        let one_bytes = fs::read(one_out.path().join(name)).unwrap();
        let two_bytes = fs::read(two_out.path().join(name)).unwrap();
        assert_eq!(
            two_bytes, one_bytes,
            "chunked --out-dir file {name} diverged between two-file and one-file"
        );
    }

    // Inspect `chunks.json` to verify `app.feat` is in the lazy chunk, NOT
    // startup.
    let manifest_text = fs::read_to_string(two_out.path().join("chunks.json")).unwrap();
    let manifest = Json::parse(&manifest_text);
    assert_eq!(manifest.get("startup").str(), "app.main.js");
    let chunks = manifest.get("chunks").items();
    assert_eq!(chunks.len(), 2);
    let startup = &chunks[0];
    assert_eq!(startup.get("file").str(), "app.main.js");
    let startup_ns: Vec<&str> = startup
        .get("namespaces")
        .items()
        .iter()
        .map(Json::str)
        .collect();
    assert!(
        !startup_ns.contains(&"app.feat"),
        "app.feat leaked into startup namespaces: {startup_ns:?}"
    );
    let lazy_chunk = &chunks[1];
    assert_eq!(lazy_chunk.get("file").str(), "app.feat.js");
    assert_eq!(
        lazy_chunk
            .get("namespaces")
            .items()
            .iter()
            .map(Json::str)
            .collect::<Vec<_>>(),
        vec!["app.feat"]
    );
    assert_eq!(
        lazy_chunk
            .get("roots")
            .items()
            .iter()
            .map(Json::str)
            .collect::<Vec<_>>(),
        vec!["app.feat"]
    );
    let loadables = lazy_chunk.get("loadables").items();
    assert_eq!(loadables.len(), 1);
    assert_eq!(loadables[0].get("namespace").str(), "app.main");
    assert_eq!(loadables[0].get("target").str(), "app.feat/run");

    // Verify with `--pseudo-names --out-dir` that the macro-only helper and
    // `rt$mod` are absent from every chunk while `rt$max` lives only in
    // `app.feat.js`.
    let pseudo_out = TempDir::new("two-file-chunks-out-pseudo");
    let (ok_pseudo, _, stderr_pseudo) = run_cli(&[
        "release",
        "--no-cache",
        "--pseudo-names",
        "--export",
        "default=app.main/result",
        "--entry",
        "app.main",
        "--source-paths",
        two_dir.path().to_str().unwrap(),
        "--out-dir",
        pseudo_out.path().to_str().unwrap(),
    ]);
    assert!(ok_pseudo, "{stderr_pseudo}");
    let main_pseudo = fs::read_to_string(pseudo_out.path().join("app.main.js")).unwrap();
    let feat_pseudo = fs::read_to_string(pseudo_out.path().join("app.feat.js")).unwrap();
    for (chunk_name, text) in [("app.main.js", &main_pseudo), ("app.feat.js", &feat_pseudo)] {
        assert!(
            !text.contains("LAZY_MACRO_ONLY_SENTINEL"),
            "macro-only sentinel leaked into {chunk_name}"
        );
        assert!(
            !text.contains("rt$mod"),
            "macro-only runtime unit rt$mod leaked into {chunk_name}"
        );
    }
    assert!(
        !main_pseudo.contains("rt$max"),
        "app.feat's rt$max leaked into startup app.main.js"
    );
    assert!(
        feat_pseudo.contains("rt$max"),
        "app.feat's rt$max missing from lazy app.feat.js"
    );

    // Execute the chunked `--out-dir` build in Node and compare against the
    // single-file `--esm` oracle: both produce the same return value and load
    // `app.feat`'s top-level effects in order, while `lazy/loaded?` is `false`
    // before load in the chunked build and `true` (resident) in single-file.
    let single_esm = prepare_application(
        &two_prog,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_esm();
    let single_record = run_modules(&[("app.main.js", &single_esm)], "app.main.js")
        .unwrap_or_else(|e| panic!("single-file esm failed: {e}"));
    let chunked_record = run_directory(two_out.path(), "app.main.js")
        .unwrap_or_else(|e| panic!("chunked --out-dir failed: {e}"));
    // len("LAZY_MACRO_ONLY_SENTINEL") = 24, mod(9,5) = 4 -> 28, max(7,10) = 10 -> 38.
    let parsed = Json::parse(&chunked_record);
    assert_eq!(parsed.get("outcome").get("status").str(), "returned");
    assert_eq!(json_number(parsed.get("outcome").get("value")), 38.0);
    let trace: Vec<&str> = parsed.get("trace").items().iter().map(Json::str).collect();
    assert_eq!(
        trace,
        vec![
            "[:before [] false]",
            "[:after [:feat-cljc-loaded :feat-cljs-loaded] true 38]",
        ]
    );
    let single_parsed = Json::parse(&single_record);
    assert_eq!(single_parsed.get("outcome"), parsed.get("outcome"));
    let single_trace: Vec<&str> = single_parsed
        .get("trace")
        .items()
        .iter()
        .map(Json::str)
        .collect();
    assert_eq!(
        single_trace,
        vec![
            "[:before [] true]",
            "[:after [:feat-cljc-loaded :feat-cljs-loaded] true 38]",
        ]
    );

    // `.cljc` + `.lcljs` reached only via `light.lazy/loadable` also lands in
    // its lazy chunk and matches its single-file `.cljc` equivalent byte-for-byte.
    let lcljs_feat_cljc = r#"
(ns app.lfeat)
#?(:lcljs (defn macro-only-k [] 9)
   :cljs  (defn macro-only-k [] 999))
(defmacro add-k [x] `(+ ~x ~(macro-only-k)))
"#;
    let lcljs_feat_rt = r#"
(ns app.lfeat)
(defn run [x] (add-k #?(:lcljs (* x 2) :cljs 999)))
"#;
    let lcljs_feat_single = format!(
        "{}\n{}",
        lcljs_feat_cljc,
        lcljs_feat_rt
            .trim_start()
            .strip_prefix("(ns app.lfeat)")
            .unwrap()
    );
    let lcljs_main = r#"
(ns app.main (:require [light.lazy :as lazy]))
(def lfeat (lazy/loadable app.lfeat/run))
(def result (-> (lazy/load lfeat) (.then (fn [f] (f 6)))))
"#;
    let lcljs_one = write_root(
        "two-file-lcljs-chunk-one",
        &[
            ("app/lfeat.cljc", &lcljs_feat_single),
            ("app/main.cljs", lcljs_main),
        ],
    );
    let lcljs_two = write_root(
        "two-file-lcljs-chunk-two",
        &[
            ("app/lfeat.cljc", lcljs_feat_cljc),
            ("app/lfeat.lcljs", lcljs_feat_rt),
            ("app/main.cljs", lcljs_main),
        ],
    );
    let lcljs_one_chunks = prepare_application(
        &analyze_result(lcljs_one.path()),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_chunks();
    let lcljs_two_chunks = prepare_application(
        &analyze_result(lcljs_two.path()),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_chunks();
    assert_eq!(lcljs_two_chunks.manifest(), lcljs_one_chunks.manifest());
    assert_eq!(lcljs_two_chunks.files, lcljs_one_chunks.files);
    assert_eq!(
        lcljs_two_chunks
            .files
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>(),
        vec!["app.main.js", "app.lfeat.js"]
    );
    assert_eq!(lcljs_two_chunks.files[1].namespaces, vec!["app.lfeat"]);
    let lcljs_chunk_files: Vec<(&str, &str)> = lcljs_two_chunks
        .files
        .iter()
        .map(|f| (f.name.as_str(), f.source.as_str()))
        .collect();
    let lcljs_rec = Json::parse(&run_modules(&lcljs_chunk_files, "app.main.js").unwrap());
    assert_eq!(lcljs_rec.get("outcome").get("status").str(), "returned");
    assert_eq!(json_number(lcljs_rec.get("outcome").get("value")), 21.0);

    // Shared two-file namespace required by two lazy features (not startup) is
    // assigned as one namespace to the shared chunk and matches one-file bytes.
    // Use a recursive shared function so `advanced` keeps it in the shared
    // chunk rather than inlining it into each feature.
    let shared_cljc = r#"
(ns app.shared)
(defn macro-only-bias [] 3)
(defmacro biased [x] `(+ ~x ~(macro-only-bias)))
(defn shared-step [x]
  (if (<= x 0)
    (biased 0)
    (+ x (shared-step (- x 1)))))
"#;
    let shared_cljs = r#"
(ns app.shared)
(defn shared-wrap [x] (+ (shared-step x) 1))
"#;
    let shared_single = format!(
        "{}\n{}",
        shared_cljc,
        shared_cljs
            .trim_start()
            .strip_prefix("(ns app.shared)")
            .unwrap()
    );
    let feat_a = r#"
(ns app.feat-a (:require [app.shared :as s]))
(defn go [x] (+ (s/shared-wrap x) 10))
"#;
    let feat_b = r#"
(ns app.feat-b (:require [app.shared :as s]))
(defn go [x] (+ (s/shared-wrap x) 20))
"#;
    let shared_main = r#"
(ns app.main (:require [light.lazy :as lazy]))
(def a (lazy/loadable app.feat-a/go))
(def b (lazy/loadable app.feat-b/go))
(def result (-> (js/Promise.all #js [(lazy/load a) (lazy/load b)])
    (.then (fn [fns]
             (let [fa (aget fns 0)
                   fb (aget fns 1)]
               (js/lightObserve (pr-str [(fa 5) (fb 5)]))
               (+ (fa 5) (fb 5)))))))
"#;
    let shared_one_dir = write_root(
        "two-file-shared-chunk-one",
        &[
            ("app/shared.cljc", &shared_single),
            ("app/feat_a.cljs", feat_a),
            ("app/feat_b.cljs", feat_b),
            ("app/main.cljs", shared_main),
        ],
    );
    let shared_two_dir = write_root(
        "two-file-shared-chunk-two",
        &[
            ("app/shared.cljc", shared_cljc),
            ("app/shared.cljs", shared_cljs),
            ("app/feat_a.cljs", feat_a),
            ("app/feat_b.cljs", feat_b),
            ("app/main.cljs", shared_main),
        ],
    );
    let shared_one_chunks = prepare_application(
        &analyze_result(shared_one_dir.path()),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_chunks();
    let shared_two_chunks = prepare_application(
        &analyze_result(shared_two_dir.path()),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_chunks();
    assert_eq!(shared_two_chunks.manifest(), shared_one_chunks.manifest());
    assert_eq!(shared_two_chunks.files, shared_one_chunks.files);
    assert_eq!(
        shared_two_chunks
            .files
            .iter()
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>(),
        vec![
            "app.main.js",
            "app.feat-a+app.feat-b.js",
            "app.feat-a.js",
            "app.feat-b.js",
        ]
    );
    assert_eq!(shared_two_chunks.files[1].namespaces, vec!["app.shared"]);
    assert!(
        !shared_two_chunks
            .startup()
            .namespaces
            .iter()
            .any(|ns| ns == "app.shared"),
        "app.shared must not be placed in startup"
    );
    let shared_files: Vec<(&str, &str)> = shared_two_chunks
        .files
        .iter()
        .map(|f| (f.name.as_str(), f.source.as_str()))
        .collect();
    let shared_record = run_modules(&shared_files, "app.main.js").unwrap();
    let shared_json = Json::parse(&shared_record);
    assert_eq!(shared_json.get("outcome").get("status").str(), "returned");
    // shared-step(5) = 5+4+3+2+1+3 = 18, shared-wrap(5) = 19 -> fa=29, fb=39, sum=68
    assert_eq!(json_number(shared_json.get("outcome").get("value")), 68.0);
}

/// Replace only exact `source <digits>, bytes <digits>..<digits>` locations in
/// a `--size-report` table so every other character of every line can be
/// compared verbatim between a one-file build and a two-file build (where the
/// compile-time `.cljc` half has its own source index and each half has its
/// own byte offsets).
fn strip_source_locations(report: &str) -> String {
    let mut out = String::with_capacity(report.len());
    let mut rest = report;
    while let Some(pos) = rest.find("source ") {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + "source ".len()..];
        let src_digits = after.bytes().take_while(|b| b.is_ascii_digit()).count();
        let after_src = &after[src_digits..];
        if src_digits > 0
            && let Some(after_bytes) = after_src.strip_prefix(", bytes ")
        {
            let start_digits = after_bytes
                .bytes()
                .take_while(|b| b.is_ascii_digit())
                .count();
            let after_start = &after_bytes[start_digits..];
            if start_digits > 0
                && let Some(after_dots) = after_start.strip_prefix("..")
            {
                let end_digits = after_dots
                    .bytes()
                    .take_while(|b| b.is_ascii_digit())
                    .count();
                if end_digits > 0 {
                    out.push_str("source <N>, bytes <S>..<E>");
                    rest = &after_dots[end_digits..];
                    continue;
                }
            }
        }
        out.push_str("source ");
        rest = after;
    }
    out.push_str(rest);
    out
}

#[test]
fn two_file_size_report_matches_one_file_totals_and_attributes_namespace() {
    let feat_cljc_half = r#"
(ns app.feat)
(defn macro-only-helper [n] (mod n 3))
(defmacro feat-tag [n] (macro-only-helper n))
(def cljc-val (max 3 (.-length "xyz")))
"#;
    let feat_cljs_half = r#"
(ns app.feat)
(defn run [x] (+ (feat-tag 11) cljc-val (min x 9)))
"#;
    let feat_single_cljc = format!(
        "{}\n{}",
        feat_cljc_half,
        feat_cljs_half
            .trim_start()
            .strip_prefix("(ns app.feat)")
            .unwrap()
    );
    let main_cljs = r#"
(ns app.main (:require [light.lazy :as lazy]))
(def feat (lazy/loadable app.feat/run))
(-> (lazy/load feat) (.then (fn [f] (f 8))))
"#;

    let one_dir = write_root(
        "two-file-size-report-one",
        &[
            ("app/feat.cljc", &feat_single_cljc),
            ("app/main.cljs", main_cljs),
        ],
    );
    let two_dir = write_root(
        "two-file-size-report-two",
        &[
            ("app/feat.cljc", feat_cljc_half),
            ("app/feat.cljs", feat_cljs_half),
            ("app/main.cljs", main_cljs),
        ],
    );

    let one_prep = prepare_application(
        &analyze_root(one_dir.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let mut warnings = Vec::new();
    let (two_prog, two_files) = analyze_namespace_entry_with_sources(
        "app.main",
        &[PathBuf::from(two_dir.path())],
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut warnings,
    )
    .expect("two-file size-report program analyzes");
    assert!(warnings.is_empty(), "{warnings:?}");
    let two_prep = prepare_application(
        &two_prog,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );

    // 1. Single-file `--size-report` totals and retained units match exactly,
    // and each root attributes to the half's own source file (`app/feat.cljc`
    // for `max`, `app/feat.cljs` for `min`).
    let one_ret = one_prep.retention();
    let two_ret = two_prep.retention();
    assert_eq!(two_ret.unit_bytes(), one_ret.unit_bytes());
    let one_units: Vec<&str> = one_ret.units.iter().map(|u| u.name).collect();
    let two_units: Vec<&str> = two_ret.units.iter().map(|u| u.name).collect();
    assert_eq!(two_units, one_units);
    assert!(!two_units.contains(&"mod"));
    assert!(two_units.contains(&"max"));
    assert!(two_units.contains(&"min"));

    for (root_name, expected_file, expected_slice) in [
        ("max", "app/feat.cljc", "max"),
        ("min", "app/feat.cljs", "min"),
    ] {
        let root = two_ret
            .roots
            .iter()
            .find(|r| r.name == RuntimeName::direct(root_name, None))
            .unwrap_or_else(|| panic!("missing root {root_name} in:\n{two_ret}"));
        let Demand::Expression {
            source_index, span, ..
        } = &root.demand
        else {
            panic!(
                "expected expression demand for {root_name}: {:?}",
                root.demand
            );
        };
        let (path, text) = &two_files[*source_index];
        assert!(
            path.ends_with(expected_file),
            "root {root_name} mapped to source {source_index} ({}), expected {expected_file}",
            path.display()
        );
        assert_eq!(&text[span.clone()], expected_slice);
    }

    // 2. Chunked `--size-report` attributes `app.feat`'s bytes and definitions
    // identically to the one-file equivalent, and attributes each half's
    // definition to its own source file (`app/feat.cljc` vs `app/feat.cljs`).
    let (_, one_chunk_ret) = one_prep.emit_chunks_reported();
    let (_, two_chunk_ret) = two_prep.emit_chunks_reported();
    let one_chunk_ret = one_chunk_ret.expect("one-file chunked retention");
    let two_chunk_ret = two_chunk_ret.expect("two-file chunked retention");
    assert_eq!(two_chunk_ret.chunks.len(), 2);
    assert_eq!(one_chunk_ret.chunks.len(), 2);
    assert_eq!(two_chunk_ret.chunks[0].file, "app.main.js");
    assert_eq!(two_chunk_ret.chunks[1].file, "app.feat.js");
    for (two_chunk, one_chunk) in two_chunk_ret.chunks.iter().zip(&one_chunk_ret.chunks) {
        assert_eq!(two_chunk.file, one_chunk.file);
        assert_eq!(two_chunk.bytes, one_chunk.bytes);
        assert_eq!(two_chunk.runtime_bytes, one_chunk.runtime_bytes);
        let two_chunk_units: Vec<&str> = two_chunk.units.iter().map(|u| u.name).collect();
        let one_chunk_units: Vec<&str> = one_chunk.units.iter().map(|u| u.name).collect();
        assert_eq!(two_chunk_units, one_chunk_units);
        let two_defs: Vec<&str> = two_chunk
            .definitions
            .iter()
            .map(|d| d.name.as_str())
            .collect();
        let one_defs: Vec<&str> = one_chunk
            .definitions
            .iter()
            .map(|d| d.name.as_str())
            .collect();
        assert_eq!(two_defs, one_defs);
    }
    let feat_defs: Vec<&str> = two_chunk_ret.chunks[1]
        .definitions
        .iter()
        .map(|d| d.name.as_str())
        .collect();
    assert_eq!(feat_defs, vec!["app.feat/cljc-val", "app.feat/run"]);

    let mut expected_cli_locations = Vec::new();
    for (def_name, expected_file, expected_needle) in [
        ("app.feat/cljc-val", "app/feat.cljc", "cljc-val"),
        ("app.feat/run", "app/feat.cljs", "run"),
    ] {
        let def = two_chunk_ret.chunks[1]
            .definitions
            .iter()
            .find(|d| d.name == def_name)
            .unwrap_or_else(|| panic!("missing definition {def_name} in:\n{two_chunk_ret}"));
        let Demand::Expression {
            source_index, span, ..
        } = &def.demand.1
        else {
            panic!(
                "expected expression demand for {def_name}: {:?}",
                def.demand
            );
        };
        let (path, text) = &two_files[*source_index];
        assert!(
            path.ends_with(expected_file),
            "definition {def_name} mapped to source {source_index} ({}), expected {expected_file}",
            path.display()
        );
        assert!(
            text[span.clone()].contains(expected_needle),
            "definition {def_name} span {span:?} in {} sliced {:?}",
            path.display(),
            &text[span.clone()]
        );
        expected_cli_locations.push(format!(
            "source {source_index}, bytes {}..{}",
            span.start, span.end
        ));
    }

    // 3. CLI `--size-report --out-dir` stderr matches the one-file stderr on
    // every line once the expected per-half `source <N>, bytes <S>..<E>`
    // spans are normalized, and the un-normalized stderr carries the exact
    // per-half source indices and byte ranges verified above.
    let out_one = TempDir::new("two-file-sr-cli-one");
    let out_two = TempDir::new("two-file-sr-cli-two");
    let (ok_one, _, err_one) = run_cli(&[
        "release",
        "--no-cache",
        "--size-report",
        "--entry",
        "app.main",
        "--source-paths",
        one_dir.path().to_str().unwrap(),
        "--out-dir",
        out_one.path().to_str().unwrap(),
    ]);
    assert!(ok_one, "{err_one}");
    let (ok_two, _, err_two) = run_cli(&[
        "release",
        "--no-cache",
        "--size-report",
        "--entry",
        "app.main",
        "--source-paths",
        two_dir.path().to_str().unwrap(),
        "--out-dir",
        out_two.path().to_str().unwrap(),
    ]);
    assert!(ok_two, "{err_two}");
    assert!(!err_two.contains("rt$mod"), "{err_two}");
    assert_eq!(
        strip_source_locations(&err_two),
        strip_source_locations(&err_one),
        "chunked --size-report stderr diverged outside source locations:\none:\n{err_one}\ntwo:\n{err_two}"
    );
    for loc in &expected_cli_locations {
        assert!(
            err_two.contains(loc),
            "expected per-half location `{loc}` in CLI --size-report stderr:\n{err_two}"
        );
    }
}

#[test]
fn macro_only_protocol_record_multimethod_defonce_and_regex_absent_at_advanced() {
    let foo_cljc = r#"
(ns foo)

(defprotocol MacroOnlyProto
  (macro-only-op [this]))

(defrecord MacroOnlyRec [n]
  MacroOnlyProto
  (macro-only-op [_] (+ n 10)))

(defmulti macro-only-mm :kind)
(defmethod macro-only-mm :alpha [m] (+ (:v m) 100))

(defonce macro-only-once {:tag "MACRO_ONLY_ONCE_SENTINEL"})
(def macro-only-re #"^MACRO_ONLY_RE_[0-9]+$")

(defn macro-only-variadic
  ([a] (macro-only-variadic a 1))
  ([a b & more]
   (+ (macro-only-op (->MacroOnlyRec a))
      (macro-only-mm {:kind :alpha :v b})
      (count (:tag macro-only-once))
      (if (re-find macro-only-re "MACRO_ONLY_RE_42") 1 0)
      (apply + more))))

(defmacro baked-number []
  (macro-only-variadic 5 7 2 3))
"#;
    let foo_cljs = r#"
(ns foo)

(defn value []
  (baked-number))
"#;
    let foo_single = format!(
        "{}\n{}",
        foo_cljc,
        foo_cljs.trim_start().strip_prefix("(ns foo)").unwrap()
    );
    let main_cljs = "(ns app.main (:require [foo :as f]))\n(f/value)\n";

    let one_dir = write_root(
        "two-file-macro-complex-one",
        &[("foo.cljc", &foo_single), ("app/main.cljs", main_cljs)],
    );
    let two_dir = write_root(
        "two-file-macro-complex-two",
        &[
            ("foo.cljc", foo_cljc),
            ("foo.cljs", foo_cljs),
            ("app/main.cljs", main_cljs),
        ],
    );

    // (5+10) + (7+100) + len("MACRO_ONLY_ONCE_SENTINEL")=24 + 1 + (2+3) = 152
    let expected = "152\n";
    let one_prog = analyze_root(one_dir.path(), "app.main");
    let two_prog = analyze_root(two_dir.path(), "app.main");

    let none_js = prepare_application(&two_prog, readable(OptimizationLevel::None)).emit_js();
    for present_at_none in [
        "MacroOnlyProto",
        "MacroOnlyRec",
        "MACRO_ONLY_ONCE_SENTINEL",
        "MACRO_ONLY_RE_",
    ] {
        assert!(
            none_js.contains(present_at_none),
            "expected `{present_at_none}` in none output"
        );
    }
    assert_eq!(eval_js(&none_js), expected);

    let adv_one = prepare_application(
        &one_prog,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let adv_two = prepare_application(
        &two_prog,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let adv_one_js = adv_one.emit_js();
    let adv_two_js = adv_two.emit_js();
    assert_eq!(
        adv_two_js.as_bytes(),
        adv_one_js.as_bytes(),
        "complex macro-only two-file advanced output diverged from one-file"
    );
    assert_eq!(eval_js(&adv_two_js), expected);

    let adv_pseudo =
        prepare_application(&two_prog, readable(OptimizationLevel::Advanced)).emit_js();
    for absent_at_adv in [
        "MacroOnlyProto",
        "MacroOnlyRec",
        "MACRO_ONLY_ONCE_SENTINEL",
        "MACRO_ONLY_RE_",
        "rt$defmulti",
        "rt$reFind",
    ] {
        assert!(
            !adv_pseudo.contains(absent_at_adv),
            "macro-only construct `{absent_at_adv}` leaked into advanced output:\n{adv_pseudo}"
        );
    }
    // Because the expanded program reduces to a bare number `152`, the
    // advanced runtime slice should be completely empty (0 units, 0 bytes)!
    let ret = adv_two.retention();
    assert_eq!(
        ret.units.len(),
        0,
        "macro-only compile-time half left runtime units behind: {:?}",
        ret.units.iter().map(|u| u.name).collect::<Vec<_>>()
    );
    assert_eq!(ret.unit_bytes(), 0);

    // Caller that only expands a macro from a two-file namespace and never
    // references any runtime definition in its `.cljs` half drops the entire
    // two-file namespace at `advanced` (0 runtime units, byte-identical to
    // one-file).
    let caller_main = "(ns app.main (:require [foo :as f]))\n(f/baked-number)\n";
    let caller_one = write_root(
        "two-file-macro-only-caller-one",
        &[("foo.cljc", &foo_single), ("app/main.cljs", caller_main)],
    );
    let caller_two = write_root(
        "two-file-macro-only-caller-two",
        &[
            ("foo.cljc", foo_cljc),
            ("foo.cljs", foo_cljs),
            ("app/main.cljs", caller_main),
        ],
    );
    let caller_one_prep = prepare_application(
        &analyze_root(caller_one.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let caller_two_prep = prepare_application(
        &analyze_root(caller_two.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    assert_eq!(
        caller_two_prep.emit_js().as_bytes(),
        caller_one_prep.emit_js().as_bytes()
    );
    assert_eq!(caller_two_prep.retention().units.len(), 0);
    assert_eq!(caller_two_prep.retention().unit_bytes(), 0);
    assert_eq!(eval_js(&caller_two_prep.emit_js()), expected);
}

#[test]
fn var_source_location_metadata_differs_and_names_each_half() {
    let foo_cljc_half = "(ns foo)\n(defn cljc-fn [] 1)\n";
    let foo_cljs_half = "(ns foo)\n(defn rt-fn [] 2)\n";
    let foo_single_cljc = "(ns foo)\n(defn cljc-fn [] 1)\n(defn rt-fn [] 2)\n";
    let main_cljs = r#"
(ns app.main (:require [foo]))
(pr-str [(:file (meta #'foo/cljc-fn))
         (:file (meta #'foo/rt-fn))
         (:line (meta #'foo/cljc-fn))
         (:line (meta #'foo/rt-fn))])
"#;

    let one_dir = write_root(
        "two-file-var-meta-one",
        &[("foo.cljc", foo_single_cljc), ("app/main.cljs", main_cljs)],
    );
    let two_dir = write_root(
        "two-file-var-meta-two",
        &[
            ("foo.cljc", foo_cljc_half),
            ("foo.cljs", foo_cljs_half),
            ("app/main.cljs", main_cljs),
        ],
    );

    let one_js = prepare_application(
        &analyze_root(one_dir.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    let two_js = prepare_application(
        &analyze_root(two_dir.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();

    // Documented exception: `(meta #'var)` embeds each half's own `:file` and
    // `:line`, so the two-file output differs from one-file, and the per-build
    // runtime key (hashed from the emitted text) changes across the file.
    assert_ne!(two_js.as_bytes(), one_js.as_bytes());
    let one_key = RuntimeKey::written(&one_js).expect("one-file output has runtime key");
    let two_key = RuntimeKey::written(&two_js).expect("two-file output has runtime key");
    assert_ne!(two_key.key(), one_key.key());

    let one_out = eval_js(&one_js);
    let two_out = eval_js(&two_js);
    let one_cljc = light_cljs::canonical_path::canonicalize(one_dir.join("foo.cljc")).unwrap();
    let two_cljc = light_cljs::canonical_path::canonicalize(two_dir.join("foo.cljc")).unwrap();
    let two_cljs = light_cljs::canonical_path::canonicalize(two_dir.join("foo.cljs")).unwrap();
    assert_eq!(
        one_out,
        format!(
            "[{:?} {:?} 2 3]\n",
            one_cljc.to_str().unwrap(),
            one_cljc.to_str().unwrap()
        )
    );
    assert_eq!(
        two_out,
        format!(
            "[{:?} {:?} 2 2]\n",
            two_cljc.to_str().unwrap(),
            two_cljs.to_str().unwrap()
        )
    );
}

#[test]
fn escaped_gensym_literal_differs_across_one_and_two_files() {
    let foo_cljc_half = "(ns foo)\n(defmacro escaped-sym [] `'v#)\n";
    let foo_cljs_half = "(ns foo)\n(defn sym-text [] (pr-str (escaped-sym)))\n";
    let foo_single_cljc =
        "(ns foo)\n(defmacro escaped-sym [] `'v#)\n(defn sym-text [] (pr-str (escaped-sym)))\n";
    let main_cljs = "(ns app.main (:require [foo :as f]))\n(f/sym-text)\n";

    let one_dir = write_root(
        "two-file-gensym-one",
        &[("foo.cljc", foo_single_cljc), ("app/main.cljs", main_cljs)],
    );
    let two_dir = write_root(
        "two-file-gensym-two",
        &[
            ("foo.cljc", foo_cljc_half),
            ("foo.cljs", foo_cljs_half),
            ("app/main.cljs", main_cljs),
        ],
    );

    let one_js = prepare_application(
        &analyze_root(one_dir.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    let two_js = prepare_application(
        &analyze_root(two_dir.path(), "app.main"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();

    // Documented exception: an auto-gensym embedded as a quoted symbol literal
    // carries the namespace discriminator (a digest of the namespace's source
    // text), which differs between one file and two files, and changes the
    // per-build runtime key derived from the emitted text.
    assert_ne!(two_js.as_bytes(), one_js.as_bytes());
    let one_key = RuntimeKey::written(&one_js).expect("one-file output has runtime key");
    let two_key = RuntimeKey::written(&two_js).expect("two-file output has runtime key");
    assert_ne!(two_key.key(), one_key.key());

    let one_sym = eval_js(&one_js);
    let two_sym = eval_js(&two_js);
    for sym in [&one_sym, &two_sym] {
        let trimmed = sym.trim();
        assert!(
            trimmed.starts_with("v__") && trimmed.ends_with("__auto__"),
            "unexpected auto-gensym spelling: {trimmed:?}"
        );
    }
    assert_ne!(
        two_sym, one_sym,
        "escaped auto-gensym discriminators should differ across one-file and two-file sources"
    );
}
