//! Differential corpus comparing the five bundled standard namespaces
//! (`clojure.core.protocols`, `clojure.datafy`, `clojure.data`, `clojure.zip`,
//! `cljs.math` / `clojure.math`) against outputs captured from Maven
//! ClojureScript 1.12.134 on Node (light-cljs-1198).
//!
//! All 116 corpus expressions are checked at `--optimize none`, `prepare`, and
//! `advanced` with `--warnings` and `--no-cache`, asserting exact `pr-str`
//! equality with ClojureScript 1.12.134.
use crate::{json::Json, temp_dir::TempDir};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const DIFFERENTIAL_CORPUS_TSV: &str =
    include_str!("../fixtures/standard-namespaces/differential-corpus.tsv");
const DIFF_RESULT_PREFIX: &str = "__STD_NS_DIFF_RESULT__ ";
const EXPECTED_CASE_COUNT: usize = 116;

const PREAMBLE: &str = "\
(ns standard-namespaces.diff-corpus
  (:require [clojure.data :as data]
            [clojure.zip :as zip]
            [cljs.math :as m]
            [clojure.math :as cm]
            [clojure.datafy :as d]
            [clojure.core.protocols :as p]))
(defrecord RecA [x y])
(defrecord RecB [x y])
(deftype PairBox [left right]
  data/EqualityPartition
  (equality-partition [_] :pair-box)
  data/Diff
  (diff-similar [a b]
    (data/diff [(.-left a) (.-right a)] [(.-left b) (.-right b)])))
(defrecord DatafyRec [a b]
  p/Datafiable
  (datafy [_] {:sum (+ a b)})
  p/Navigable
  (nav [_ k v] [k (* v 2)]))
(deftype DatafyBox [v]
  p/Datafiable
  (datafy [_] {:boxed v}))
(def ^:custom sample-datafy-var 42)
(defn num-tag [x] (if (js/Object.is x -0.0) :-0.0 x))
(defn catch-ex [f] (try [:ok (f)] (catch :default e [:err (ex-message e) (ex-data e)])))
";

fn light_cljs(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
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

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/standard-namespaces")
}

fn parse_differential_corpus() -> Vec<(&'static str, &'static str, String)> {
    DIFFERENTIAL_CORPUS_TSV
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|row| {
            let fields: [&str; 3] = row
                .split('\t')
                .collect::<Vec<_>>()
                .try_into()
                .unwrap_or_else(|_| panic!("expected 3 columns in differential corpus row: {row}"));
            let expected = match Json::parse(fields[2]) {
                Json::String(s) => s,
                other => panic!("expected JSON string for {}, got {other:?}", fields[0]),
            };
            (fields[0], fields[1], expected)
        })
        .collect()
}

fn run_differential_corpus_at_level(level: &str) {
    let cases = parse_differential_corpus();
    assert_eq!(cases.len(), EXPECTED_CASE_COUNT);

    let mut source = String::from(PREAMBLE);
    for (id, expr, _) in &cases {
        source.push_str(&format!(
            "(js/console.log \"{DIFF_RESULT_PREFIX}\" (js/JSON.stringify #js [\"{id}\" {expr}]))\n"
        ));
    }

    let dir = TempDir::new(&format!("standard-namespaces-diff-{level}"));
    let root = dir.join("src");
    write_file(&root, "standard_namespaces/diff_corpus.cljs", &source);
    let output = light_cljs(
        dir.path(),
        &[
            "compile",
            "--warnings",
            "--optimize",
            level,
            "--entry",
            "standard-namespaces.diff-corpus",
            "--source-paths",
            root.to_str().unwrap(),
            "--no-cache",
        ],
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.is_empty(),
        "--optimize {level} emitted unexpected stderr:\n{stderr}"
    );
    let js = stdout(output);
    let printed = crate::canonical_json::node_stdout(&js);

    let mut actuals = BTreeMap::new();
    for line in printed.lines() {
        if let Some(payload) = line.strip_prefix(DIFF_RESULT_PREFIX) {
            match Json::parse(payload.trim()) {
                Json::Array(items) if items.len() == 2 => {
                    let Json::String(id) = &items[0] else {
                        panic!("expected string case id in {payload}");
                    };
                    let Json::String(val) = &items[1] else {
                        panic!("expected string output for {id}, got {:?}", items[1]);
                    };
                    actuals.insert(id.clone(), val.clone());
                }
                other => panic!("unexpected result payload {other:?}"),
            }
        }
    }
    assert_eq!(
        actuals.len(),
        cases.len(),
        "--optimize {level}: expected {} results, got {}",
        cases.len(),
        actuals.len()
    );

    for (id, _, upstream_expected) in &cases {
        let actual = actuals
            .get(*id)
            .unwrap_or_else(|| panic!("--optimize {level}: missing result for {id}"));
        assert_eq!(
            actual, upstream_expected,
            "--optimize {level}: differential mismatch for {id}"
        );
    }
}

#[test]
fn differential_corpus_matches_upstream_at_none() {
    run_differential_corpus_at_level("none");
}

#[test]
fn differential_corpus_matches_upstream_at_prepare() {
    run_differential_corpus_at_level("prepare");
}

#[test]
fn differential_corpus_matches_upstream_at_advanced() {
    run_differential_corpus_at_level("advanced");
}

/// Live differential check against Maven ClojureScript 1.12.134 via the
/// checked-in babashka script (`tests/fixtures/standard-namespaces/capture_reference.bb`).
#[ignore = "requires bb, Java, Clojure CLI, and Maven ClojureScript 1.12.134"]
#[test]
fn differential_corpus_matches_live_clojurescript_reference() {
    let script = fixture_root().join("capture_reference.bb");
    let output = Command::new("bb")
        .arg(&script)
        .arg("--check")
        .output()
        .expect("run capture_reference.bb");
    assert!(
        output.status.success(),
        "capture_reference.bb --check failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    run_differential_corpus_at_level("none");
}
