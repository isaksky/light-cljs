//! Bundled `clojure.zip` (`src/compiler_libraries/clojure/zip.cljs`):
//! comprehensive `clojure.zip-test` suite across `light-cljs test`, `none`,
//! `prepare`, `advanced`, dev builds with warnings (including checking that
//! `(:refer-clojure :exclude (replace remove next))` emits no shadowing
//! warnings), empty-source-root analysis/compilation, cached builds, `-e`,
//! `repl`, and `--source-paths` overrides (light-cljs-1195).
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

fn zip_fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/clojure-zip")
}

fn stats_value(stderr: &str, key: &str) -> String {
    stderr
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key} ")))
        .unwrap_or_else(|| panic!("no {key} in {stderr}"))
        .to_owned()
}

const EXPECTED_TESTS: usize = 7;
const EXPECTED_ASSERTIONS: usize = 196;

fn run_zip_suite_at_level(level: &str) {
    let dir = TempDir::new(&format!("clojure-zip-suite-{level}"));
    let runner_root = dir.join("runner");
    write_file(
        &runner_root,
        "clojure/zip_test_runner.cljs",
        "(ns clojure.zip-test-runner\n\
           (:require [cljs.test :as t]\n\
                     [clojure.zip-test]))\n\
         (enable-console-print!)\n\
         (defmethod t/report [::t/default :end-run-tests] [m]\n\
           (prn :summary (dissoc m :type)))\n\
         (t/run-tests 'clojure.zip-test)\n",
    );
    let fixture_root = zip_fixture_root();
    let output = light_cljs(
        dir.path(),
        &[
            "compile",
            "--warnings",
            "--optimize",
            level,
            "--entry",
            "clojure.zip-test-runner",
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
        format!(
            "\nTesting clojure.zip-test\n\n\
             Ran {EXPECTED_TESTS} tests containing {EXPECTED_ASSERTIONS} assertions.\n\
             0 failures, 0 errors.\n\
             :summary {{:test {EXPECTED_TESTS}, :pass {EXPECTED_ASSERTIONS}, :fail 0, :error 0}}\n"
        ),
        "--optimize {level} test output mismatch"
    );
}

#[test]
fn zip_suite_passes_under_light_cljs_test() {
    let dir = TempDir::new("clojure-zip-test");
    let fixture_root = zip_fixture_root();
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
        format!(
            "\nTesting clojure.zip-test\n\n\
             Ran {EXPECTED_TESTS} tests containing {EXPECTED_ASSERTIONS} assertions.\n\
             0 failures, 0 errors.\n"
        )
    );
}

#[test]
fn zip_suite_passes_at_none() {
    run_zip_suite_at_level("none");
}

#[test]
fn zip_suite_passes_at_prepare() {
    run_zip_suite_at_level("prepare");
}

#[test]
fn zip_suite_passes_at_advanced() {
    run_zip_suite_at_level("advanced");
}

#[test]
fn bundled_clojure_zip_compiles_with_no_source_root_and_no_dev_warnings() {
    // Analyze and compile `clojure.zip` against an empty source root (no file
    // provides it) with warning mode enabled: its `(:refer-clojure :exclude
    // (replace remove next))` clause must suppress shadowing warnings.
    let empty = TempDir::new("clojure-zip-empty-root");
    let mut warnings = Vec::new();
    let (_, _, manifest) = analyze_namespace_entry_with_dependencies(
        "clojure.zip",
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
        "unexpected warnings analyzing bundled clojure.zip: {warnings:?}"
    );
    let zip_id = manifest.id("clojure.zip").unwrap();
    assert_eq!(manifest.record(zip_id).source.origin, SourceOrigin::Bundled);
    let standalone_js =
        compile_namespace("clojure.zip", std::slice::from_ref(empty.path())).unwrap();
    assert!(!standalone_js.is_empty());

    // Compile an entry requiring `clojure.zip` (with no `clojure/zip.cljs` in
    // its source root) at every `--optimize` level and as a dev build (`--out-dir`)
    // with `--warnings` enabled.
    let dir = TempDir::new("clojure-zip-dev-warnings");
    let root = dir.join("src");
    write_file(
        &root,
        "app/main.cljs",
        "(ns app.main (:require [clojure.zip :as zip]))\n\
         (let [z (zip/vector-zip [1 [2 3]])\n\
               leaf (-> z zip/down zip/right zip/down)\n\
               edited (-> leaf (zip/replace 20) zip/root)]\n\
           (js/console.log\n\
             (pr-str [(zip/node leaf) edited (vec (remove odd? [1 2 3])) (next [1 2])])))\n",
    );
    let root_text = root.to_str().unwrap();
    let expected = "[2 [1 [20 3]] [2] (2)]\n";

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
fn cached_build_eval_repl_and_override() {
    let dir = TempDir::new("clojure-zip-modes");
    let root = dir.join("src");
    write_file(
        &root,
        "app/main.cljs",
        "(ns app.main (:require [clojure.zip :as zip]))\n\
         (js/console.log (pr-str (-> (zip/vector-zip [1 [2 3]]) zip/down zip/right zip/down zip/node)))\n",
    );
    let root_text = root.to_str().unwrap();
    let expected = "2\n";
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
    // Cold cache builds clojure.zip and app.main; warm cache installs both.
    assert_eq!(cached(), (uncached.clone(), "0".into()));
    assert_eq!(cached(), (uncached, "2".into()));

    // `-e` and `repl` with no source root.
    assert_eq!(
        stdout(light_cljs(
            dir.path(),
            &[
                "-e",
                "(require '[clojure.zip :as zip]) (-> (zip/vector-zip [1 [2 3]]) zip/down zip/right zip/down zip/node)",
            ],
            "",
        )),
        "2\n"
    );
    let repl_out = light_cljs(
        dir.path(),
        &["repl"],
        "(require '[clojure.zip :as zip])\n(-> (zip/vector-zip [1 2]) zip/down (zip/replace 9) zip/root)\n",
    );
    assert!(
        repl_out.stderr.is_empty(),
        "unexpected REPL stderr:\n{}",
        String::from_utf8_lossy(&repl_out.stderr)
    );
    assert_eq!(stdout(repl_out), "nil\n[9 2]\n");

    // Explicit `--source-paths` overrides the bundled `clojure.zip`.
    let override_root = dir.join("override");
    write_file(
        &override_root,
        "clojure/zip.cljs",
        "(ns clojure.zip)\n(defn vector-zip [x] [:user-override x])\n",
    );
    write_file(
        &override_root,
        "app/main.cljs",
        "(ns app.main (:require [clojure.zip :as zip]))\n\
         (js/console.log (pr-str (zip/vector-zip [1 2])))\n",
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
    assert_eq!(run_node(&js), "[:user-override [1 2]]\n");
    assert_eq!(
        stdout(light_cljs(
            dir.path(),
            &[
                "--source-paths",
                override_text,
                "-e",
                "(require '[clojure.zip :as zip]) (zip/vector-zip [1 2])"
            ],
            "",
        )),
        "[:user-override [1 2]]\n"
    );
}
