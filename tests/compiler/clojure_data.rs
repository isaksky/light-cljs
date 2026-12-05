//! Bundled `clojure.data` (`src/compiler_libraries/clojure/data.cljs`):
//! upstream `clojure.data-test` (16 assertions) and expanded `clojure.data-extra-test`
//! across `light-cljs test`, `none`, `prepare`, `advanced`, dev builds with warnings,
//! empty-source-root analysis/compilation, cached builds, `-e`, `repl`, and
//! `--source-paths` overrides (light-cljs-1194).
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

fn stderr_on_err(output: Output) -> String {
    assert!(!output.status.success(), "unexpected success");
    String::from_utf8(output.stderr).unwrap()
}

fn write_file(root: &Path, path: &str, source: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, source).unwrap();
}

fn run_node(js: &str) -> String {
    crate::canonical_json::node_stdout(js)
}

fn data_fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/clojure-data")
}

fn stats_value(stderr: &str, key: &str) -> String {
    stderr
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key} ")))
        .unwrap_or_else(|| panic!("no {key} in {stderr}"))
        .to_owned()
}

fn run_data_suites_at_level(level: &str) {
    let dir = TempDir::new(&format!("clojure-data-suites-{level}"));
    let runner_root = dir.join("runner");
    write_file(
        &runner_root,
        "clojure/data_test_runner.cljs",
        "(ns clojure.data-test-runner\n\
           (:require [cljs.test :as t]\n\
                     [clojure.data-test]\n\
                     [clojure.data-extra-test]))\n\
         (enable-console-print!)\n\
         (defmethod t/report [::t/default :end-run-tests] [m]\n\
           (prn :summary (dissoc m :type)))\n\
         (t/run-tests 'clojure.data-test 'clojure.data-extra-test)\n",
    );
    let fixture_root = data_fixture_root();
    let output = light_cljs(
        dir.path(),
        &[
            "compile",
            "--warnings",
            "--optimize",
            level,
            "--entry",
            "clojure.data-test-runner",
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
        "\nTesting clojure.data-test\n\nTesting clojure.data-extra-test\n\n\
         Ran 6 tests containing 130 assertions.\n0 failures, 0 errors.\n\
         :summary {:test 6, :pass 130, :fail 0, :error 0}\n",
        "--optimize {level} test output mismatch"
    );
}

#[test]
fn upstream_data_test_passes_under_light_cljs_test() {
    let dir = TempDir::new("clojure-data-upstream-test");
    let fixture_root = data_fixture_root();
    let output = light_cljs(
        dir.path(),
        &[
            "test",
            "clojure.data-test",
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
        "\nTesting clojure.data-test\n\nRan 1 tests containing 16 assertions.\n\
         0 failures, 0 errors.\n"
    );
}

#[test]
fn all_data_tests_pass_under_light_cljs_test() {
    let dir = TempDir::new("clojure-data-all-tests");
    let fixture_root = data_fixture_root();
    let output = light_cljs(
        dir.path(),
        &[
            "test",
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
        "\nTesting clojure.data-extra-test\n\nTesting clojure.data-test\n\n\
         Ran 6 tests containing 130 assertions.\n0 failures, 0 errors.\n"
    );
}

#[test]
fn data_suites_pass_at_none() {
    run_data_suites_at_level("none");
}

#[test]
fn data_suites_pass_at_prepare() {
    run_data_suites_at_level("prepare");
}

#[test]
fn data_suites_pass_at_advanced() {
    run_data_suites_at_level("advanced");
}

#[test]
fn bundled_clojure_data_compiles_with_no_source_root_and_no_dev_warnings() {
    // Analyze and compile `clojure.data` against an empty source root (no file
    // provides it) with warning mode enabled: `declare diff` and protocol
    // extensions on `nil`, `string`, `number`, `array`, `function`, `boolean`
    // and `default` must produce no warnings.
    let empty = TempDir::new("clojure-data-empty-root");
    let mut warnings = Vec::new();
    let (_, _, manifest) = analyze_namespace_entry_with_dependencies(
        "clojure.data",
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
        "unexpected warnings analyzing bundled clojure.data: {warnings:?}"
    );
    let data_id = manifest.id("clojure.data").unwrap();
    assert_eq!(
        manifest.record(data_id).source.origin,
        SourceOrigin::Bundled
    );
    let standalone_js =
        compile_namespace("clojure.data", std::slice::from_ref(empty.path())).unwrap();
    assert!(!standalone_js.is_empty());

    // Compile an entry requiring `clojure.data` (with no `clojure/data.cljs` in
    // its source root) at every `--optimize` level and as a dev build (`--out-dir`)
    // with `--warnings` enabled.
    let dir = TempDir::new("clojure-data-dev-warnings");
    let root = dir.join("src");
    write_file(
        &root,
        "app/main.cljs",
        "(ns app.main (:require [clojure.data :as data] [clojure.set :as set]))\n\
         (let [set-err (try (set/union '(1 2) '(2 3)) :accepted (catch js/Error e (.-message e)))]\n\
           (js/console.log\n\
             (pr-str [(data/diff {:a 1 :b [1 2 3]} {:a 1 :b [1 5]})\n\
                      (data/diff #js [1 2] [1 3])\n\
                      set-err])))\n",
    );
    let root_text = root.to_str().unwrap();
    let expected = "[({:b [nil 2 3]} {:b [nil 5]} {:a 1, :b [1]}) [[nil 2] [nil 3] [1]] \"expected set or nil\"]\n";

    for level in ["none", "prepare", "advanced"] {
        let output = light_cljs(
            dir.path(),
            &[
                "compile",
                "--warnings",
                "--optimize",
                level,
                "--entry",
                "app.main",
                "--source-paths",
                root_text,
                "--no-cache",
            ],
            "",
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.is_empty(),
            "--optimize {level} emitted unexpected warnings/stderr:\n{stderr}"
        );
        let js = stdout(output);
        assert_eq!(run_node(&js), expected, "--optimize {level}");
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
}

#[test]
fn cached_build_eval_repl_override_and_private_surface() {
    let dir = TempDir::new("clojure-data-modes");
    let root = dir.join("src");
    write_file(
        &root,
        "app/main.cljs",
        "(ns app.main (:require [clojure.data :as data]))\n\
         (js/console.log (pr-str (data/diff {:a 1 :b 2} {:a 1 :b 3})))\n",
    );
    let root_text = root.to_str().unwrap();
    let expected = "({:b 2} {:b 3} {:a 1})\n";
    let uncached = stdout(light_cljs(
        dir.path(),
        &[
            "compile",
            "--entry",
            "app.main",
            "--source-paths",
            root_text,
            "--no-cache",
        ],
        "",
    ));
    assert_eq!(run_node(&uncached), expected);

    let cache = dir.join("cache");
    let cached = || {
        let output = light_cljs(
            dir.path(),
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                root_text,
                "--cache-dir",
                cache.to_str().unwrap(),
                "--stats",
            ],
            "",
        );
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        (
            stdout(output),
            stats_value(&stderr, "cache.install.namespaces"),
        )
    };
    // Cold cache builds clojure.set, clojure.data, app.main; warm cache installs all 3.
    assert_eq!(cached(), (uncached.clone(), "0".into()));
    assert_eq!(cached(), (uncached, "3".into()));

    // `-e` and `repl` with no source root.
    assert_eq!(
        stdout(light_cljs(
            dir.path(),
            &[
                "-e",
                "(require '[clojure.data :as data]) (data/diff {:a 1 :b [1 2 3]} {:a 1 :b [1 5]})",
            ],
            "",
        )),
        "({:b [nil 2 3]} {:b [nil 5]} {:a 1, :b [1]})\n"
    );
    let repl_out = light_cljs(
        dir.path(),
        &["repl"],
        "(require '[clojure.data :as data])\n(data/diff #{1 2} #{2 3})\n",
    );
    assert!(
        repl_out.stderr.is_empty(),
        "unexpected REPL stderr:\n{}",
        String::from_utf8_lossy(&repl_out.stderr)
    );
    assert_eq!(stdout(repl_out), "nil\n[#{1} #{3} #{2}]\n");

    // Private helpers stay private.
    for helper in [
        "atom-diff",
        "vectorize",
        "diff-associative-key",
        "diff-associative",
        "diff-sequential",
        "diff-set",
    ] {
        write_file(
            &root,
            "app/bad.cljs",
            &format!("(ns app.bad (:require [clojure.data :refer [{helper}]]))"),
        );
        let err = stderr_on_err(light_cljs(
            dir.path(),
            &[
                "compile",
                "--entry",
                "app.bad",
                "--source-paths",
                root_text,
                "--no-cache",
            ],
            "",
        ));
        assert!(
            err.contains(&format!("clojure.data/{helper} is private")),
            "expected private error for {helper}, got:\n{err}"
        );
    }

    // Explicit `--source-paths` overrides the bundled `clojure.data`.
    let override_root = dir.join("override");
    write_file(
        &override_root,
        "clojure/data.cljs",
        "(ns clojure.data)\n(defn diff [a b] [:user-override a b])\n",
    );
    write_file(
        &override_root,
        "app/main.cljs",
        "(ns app.main (:require [clojure.data :as data]))\n\
         (js/console.log (pr-str (data/diff 1 2)))\n",
    );
    let override_text = override_root.to_str().unwrap();
    let js = stdout(light_cljs(
        dir.path(),
        &[
            "compile",
            "--entry",
            "app.main",
            "--source-paths",
            override_text,
            "--no-cache",
        ],
        "",
    ));
    assert_eq!(run_node(&js), "[:user-override 1 2]\n");
    assert_eq!(
        stdout(light_cljs(
            dir.path(),
            &[
                "--source-paths",
                override_text,
                "-e",
                "(require '[clojure.data :as d]) (d/diff 1 2)"
            ],
            "",
        )),
        "[:user-override 1 2]\n"
    );
}
