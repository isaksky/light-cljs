//! Bundled `cljs.math` (also required as `clojure.math` via the `clojure.*`
//! fallback): upstream `clojure.math-test` (41 tests, 260 assertions) under
//! `light-cljs test` and at `none`, `prepare`, and `advanced`, zero-warning
//! dev and optimized builds with no source root, Var identity across both
//! names, and explicit `--source-paths` overrides for both `clojure/math.cljs`
//! and `cljs/math.cljs` (light-cljs-1196).
use crate::temp_dir::TempDir;
use light_cljs::compiler::analyze_namespace_entry_with_dependencies;
use light_cljs::dependency_manifest::SourceOrigin;
use light_cljs::{MacroHost, analyzer::AnalysisOptions, compile_namespace};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

fn light_cljs(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn stdout(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn write_file(root: &Path, path: &str, source: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, source).unwrap();
}

fn run_node(js: &str) -> String {
    crate::canonical_json::node_stdout(js)
}

fn math_fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cljs-math")
}

fn run_upstream_math_suite_at_level(level: &str) {
    let dir = TempDir::new(&format!("cljs-math-upstream-{level}"));
    let runner_root = dir.join("runner");
    write_file(
        &runner_root,
        "clojure/math_test_runner.cljs",
        "(ns clojure.math-test-runner\n\
           (:require [cljs.test :as t]\n\
                     [clojure.math-test]))\n\
         (enable-console-print!)\n\
         (defmethod t/report [::t/default :end-run-tests] [m]\n\
           (prn :summary (dissoc m :type)))\n\
         (t/run-tests 'clojure.math-test)\n",
    );
    let fixture_root = math_fixture_root();
    let output = light_cljs(
        dir.path(),
        &[
            "compile",
            "--warnings",
            "--optimize",
            level,
            "--entry",
            "clojure.math-test-runner",
            "--source-paths",
            fixture_root.to_str().unwrap(),
            "--source-paths",
            runner_root.to_str().unwrap(),
            "--no-cache",
        ],
        "",
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.is_empty(),
        "--optimize {level} emitted unexpected stderr:\n{stderr}"
    );
    let js = stdout(output);
    let printed = run_node(&js);
    assert_eq!(
        printed,
        "\nTesting clojure.math-test\n\nRan 41 tests containing 260 assertions.\n\
         0 failures, 0 errors.\n:summary {:test 41, :pass 260, :fail 0, :error 0}\n",
        "--optimize {level} test output mismatch"
    );
}

#[test]
fn upstream_math_suite_passes_under_light_cljs_test() {
    let dir = TempDir::new("cljs-math-upstream-test");
    let fixture_root = math_fixture_root();
    let output = light_cljs(
        dir.path(),
        &[
            "test",
            "clojure.math-test",
            "--source-paths",
            fixture_root.to_str().unwrap(),
            "--no-cache",
        ],
        "",
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.is_empty(),
        "light-cljs test emitted unexpected stderr:\n{stderr}"
    );
    assert_eq!(
        stdout(output),
        "\nTesting clojure.math-test\n\nRan 41 tests containing 260 assertions.\n\
         0 failures, 0 errors.\n"
    );
}

#[test]
fn upstream_math_suite_passes_at_none() {
    run_upstream_math_suite_at_level("none");
}

#[test]
fn upstream_math_suite_passes_at_prepare() {
    run_upstream_math_suite_at_level("prepare");
}

#[test]
fn upstream_math_suite_passes_at_advanced() {
    run_upstream_math_suite_at_level("advanced");
}

#[test]
fn bundled_cljs_and_clojure_math_compile_without_source_root_and_without_dev_warnings() {
    // Analyze and compile `cljs.math` against an empty source root with warning
    // mode enabled: `^:const` defs, `defonce`, `^boolean` hints on `js/isNaN`
    // and `js/isFinite`, typed arrays (`js/ArrayBuffer`, `js/Float64Array`,
    // `js/Uint32Array`, `js/Uint8Array`), and `Math/...` interop must produce
    // zero warnings.
    let empty = TempDir::new("cljs-math-empty-root");
    let mut warnings = Vec::new();
    let (_, _, manifest) = analyze_namespace_entry_with_dependencies(
        "cljs.math",
        std::slice::from_ref(empty.path()),
        &mut MacroHost::new(),
        AnalysisOptions {
            warning_mode: true,
            ..AnalysisOptions::default()
        },
        &mut warnings,
    )
    .unwrap();
    assert!(
        warnings.is_empty(),
        "unexpected warnings analyzing bundled cljs.math: {warnings:?}"
    );
    let math_id = manifest.id("cljs.math").unwrap();
    assert_eq!(
        manifest.record(math_id).source.origin,
        SourceOrigin::Bundled
    );
    let standalone_js = compile_namespace("cljs.math", std::slice::from_ref(empty.path())).unwrap();
    assert!(!standalone_js.is_empty());

    // Compile `cljs.math` directly as an entry with no source root at every
    // `--optimize` level.
    let empty_text = empty.path().to_str().unwrap();
    for level in ["none", "prepare", "advanced"] {
        let output = light_cljs(
            empty.path(),
            &[
                "compile",
                "--warnings",
                "--optimize",
                level,
                "--entry",
                "cljs.math",
                "--source-paths",
                empty_text,
                "--no-cache",
            ],
            "",
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.is_empty(),
            "cljs.math at {level} emitted unexpected stderr:\n{stderr}"
        );
        let js = stdout(output);
        assert_eq!(run_node(&js), "", "cljs.math at {level} produced output");
    }

    // One program requiring only `cljs.math`, one requiring only `clojure.math`,
    // and one requiring both together (with no source root providing either)
    // compile with zero warnings at every `--optimize` level and in a dev build
    // (`--out-dir`), and `clojure.math/E` and `cljs.math/E` name the same Var.
    let dir = TempDir::new("cljs-math-both-names");
    let root = dir.join("src");
    write_file(
        &root,
        "app/only_cljs.cljs",
        "(ns app.only-cljs (:require [cljs.math :as cm]))\n\
         (js/console.log (pr-str [(= cm/E Math/E) (cm/sqrt 9) (cm/floor-div 7 2)]))\n",
    );
    write_file(
        &root,
        "app/only_clojure.cljs",
        "(ns app.only-clojure (:require [clojure.math :as m]))\n\
         (js/console.log (pr-str [(= m/E Math/E) (m/sqrt 9) (m/floor-div 7 2)]))\n",
    );
    write_file(
        &root,
        "app/main.cljs",
        "(ns app.main\n\
           (:require [cljs.math :as cm]\n\
                     [clojure.math :as m]))\n\
         (js/console.log\n\
           (pr-str [(= #'clojure.math/E #'cljs.math/E)\n\
                    (= (var clojure.math/E) (var cljs.math/E))\n\
                    (= (.-sym #'clojure.math/E) 'cljs.math/E)\n\
                    (= (.-sym #'cljs.math/E) 'cljs.math/E)\n\
                    (= #'clojure.math/sqrt #'cljs.math/sqrt)\n\
                    (identical? clojure.math/sqrt cljs.math/sqrt)\n\
                    (identical? m/sqrt cm/sqrt)\n\
                    (= clojure.math/E cljs.math/E cm/E m/E Math/E)\n\
                    (m/sqrt 9)\n\
                    (cm/floor-div 7 2)\n\
                    (= (m/ulp 0.0) js/Number.MIN_VALUE)\n\
                    (m/IEEE-remainder 5.0 4.0)]))\n",
    );
    let root_text = root.to_str().unwrap();
    let expected = "[true true true true true true true true 3 3 true 1]\n";

    for (entry, expected_out) in [
        ("app.only-cljs", "[true 3 3]\n"),
        ("app.only-clojure", "[true 3 3]\n"),
        ("app.main", expected),
    ] {
        for level in ["none", "prepare", "advanced"] {
            let output = light_cljs(
                dir.path(),
                &[
                    "compile",
                    "--warnings",
                    "--optimize",
                    level,
                    "--entry",
                    entry,
                    "--source-paths",
                    root_text,
                    "--no-cache",
                ],
                "",
            );
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                stderr.is_empty(),
                "{entry} --optimize {level} emitted unexpected warnings/stderr:\n{stderr}"
            );
            let js = stdout(output);
            assert_eq!(run_node(&js), expected_out, "{entry} --optimize {level}");
        }
    }

    // Standalone scripts run with embedded V8 and no `--source-paths` at all.
    let script_cljs = dir.join("script_cljs.cljs");
    fs::write(
        &script_cljs,
        "(ns script.cljs (:require [cljs.math :as cm]))\n[(= cm/E Math/E) (cm/sqrt 9) (cm/floor-div 7 2)]",
    )
    .unwrap();
    let script_clojure = dir.join("script_clojure.cljs");
    fs::write(
        &script_clojure,
        "(ns script.clojure (:require [clojure.math :as m]))\n[(= m/E Math/E) (m/sqrt 9) (m/floor-div 7 2)]",
    )
    .unwrap();
    for script in [&script_cljs, &script_clojure] {
        let output = light_cljs(dir.path(), &[script.to_str().unwrap()], "");
        assert!(
            output.stderr.is_empty(),
            "script {} emitted unexpected stderr:\n{}",
            script.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(stdout(output), "[true 3 3]\n");
    }

    let dev_out = dir.join("dev-out");
    let dev_output = light_cljs(
        dir.path(),
        &[
            "compile",
            "--warnings",
            "--entry",
            "app.main",
            "--source-paths",
            root_text,
            "--out-dir",
            dev_out.to_str().unwrap(),
            "--no-cache",
        ],
        "",
    );
    let dev_stderr = String::from_utf8_lossy(&dev_output.stderr);
    assert!(
        dev_stderr.is_empty(),
        "dev build emitted unexpected warnings/stderr:\n{dev_stderr}"
    );
    assert_eq!(stdout(dev_output), "");
    let node_dev = Command::new("node")
        .arg(dev_out.join("index.js"))
        .output()
        .unwrap();
    assert!(
        node_dev.status.success(),
        "dev build execution failed:\n{}",
        String::from_utf8_lossy(&node_dev.stderr)
    );
    assert_eq!(String::from_utf8(node_dev.stdout).unwrap(), expected);

    // `-e` and `repl` with no `--source-paths` work for both names and share Vars.
    assert_eq!(
        stdout(light_cljs(
            dir.path(),
            &[
                "-e",
                "(require '[clojure.math :as m] '[cljs.math :as cm]) \
                 [(= #'clojure.math/E #'cljs.math/E) (identical? m/sqrt cm/sqrt) \
                  (m/floor-div 7 2) (cm/sqrt 16)]",
            ],
            "",
        )),
        "[true true 3 4]\n"
    );
    let repl_out = light_cljs(
        dir.path(),
        &["repl"],
        "(require '[clojure.math :as m] '[cljs.math :as cm])\n\
         [(= #'clojure.math/E #'cljs.math/E) (identical? m/sqrt cm/sqrt) (m/floor-div -2 5) (cm/cbrt 27)]\n",
    );
    assert!(
        repl_out.stderr.is_empty(),
        "unexpected REPL stderr:\n{}",
        String::from_utf8_lossy(&repl_out.stderr)
    );
    assert_eq!(stdout(repl_out), "nil\n[true true -1 3]\n");
}

#[test]
fn explicit_source_root_overrides_bundled_cljs_and_clojure_math() {
    let dir = TempDir::new("cljs-math-override");

    // 1. Explicit `clojure/math.cljs` overrides `clojure.math`.
    let clojure_override = dir.join("override-clojure");
    write_file(
        &clojure_override,
        "clojure/math.cljs",
        "(ns clojure.math)\n(def E :custom-clojure-E)\n(defn sqrt [x] [:custom-clojure x])\n",
    );
    write_file(
        &clojure_override,
        "app/main.cljs",
        "(ns app.main (:require [clojure.math :as m]))\n\
         (js/console.log (pr-str [m/E (m/sqrt 9) clojure.math/E]))\n",
    );
    let clojure_override_text = clojure_override.to_str().unwrap();
    let expected_clojure = "[:custom-clojure-E [:custom-clojure 9] :custom-clojure-E]\n";
    for level in ["none", "prepare", "advanced"] {
        let js = stdout(light_cljs(
            dir.path(),
            &[
                "compile",
                "--optimize",
                level,
                "--entry",
                "app.main",
                "--source-paths",
                clojure_override_text,
                "--no-cache",
            ],
            "",
        ));
        assert_eq!(
            run_node(&js),
            expected_clojure,
            "clojure override at {level}"
        );
    }
    assert_eq!(
        stdout(light_cljs(
            dir.path(),
            &[
                "--source-paths",
                clojure_override_text,
                "-e",
                "(require '[clojure.math :as m]) [m/E (m/sqrt 9)]",
            ],
            "",
        )),
        "[:custom-clojure-E [:custom-clojure 9]]\n"
    );

    // 2. Explicit `cljs/math.cljs` overrides both `cljs.math` and `clojure.math`
    // (through the `clojure.*` -> `cljs.*` fallback) and keeps them as one Var.
    let cljs_override = dir.join("override-cljs");
    write_file(
        &cljs_override,
        "cljs/math.cljs",
        "(ns cljs.math)\n(def E :custom-cljs-E)\n(defn sqrt [x] [:custom-cljs x])\n",
    );
    write_file(
        &cljs_override,
        "app/main.cljs",
        "(ns app.main (:require [cljs.math :as cm] [clojure.math :as m]))\n\
         (js/console.log (pr-str [(= #'clojure.math/E #'cljs.math/E)\n\
                                  (identical? cm/sqrt m/sqrt)\n\
                                  cm/E m/E (cm/sqrt 4) (m/sqrt 9)]))\n",
    );
    let cljs_override_text = cljs_override.to_str().unwrap();
    let expected_cljs =
        "[true true :custom-cljs-E :custom-cljs-E [:custom-cljs 4] [:custom-cljs 9]]\n";
    for level in ["none", "prepare", "advanced"] {
        let js = stdout(light_cljs(
            dir.path(),
            &[
                "compile",
                "--optimize",
                level,
                "--entry",
                "app.main",
                "--source-paths",
                cljs_override_text,
                "--no-cache",
            ],
            "",
        ));
        assert_eq!(run_node(&js), expected_cljs, "cljs override at {level}");
    }
    assert_eq!(
        stdout(light_cljs(
            dir.path(),
            &[
                "--source-paths",
                cljs_override_text,
                "-e",
                "(require '[clojure.math :as m] '[cljs.math :as cm]) \
                 [(= #'clojure.math/E #'cljs.math/E) (identical? cm/sqrt m/sqrt) m/E (cm/sqrt 4)]",
            ],
            "",
        )),
        "[true true :custom-cljs-E [:custom-cljs 4]]\n"
    );
}
