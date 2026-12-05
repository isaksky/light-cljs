//! Differential corpus comparing the five bundled standard namespaces
//! (`clojure.core.protocols`, `clojure.datafy`, `clojure.data`, `clojure.zip`,
//! `cljs.math` / `clojure.math`) against outputs captured from Maven
//! ClojureScript 1.12.134 on Node (light-cljs-1198).
//!
//! All 116 corpus expressions are checked at `--optimize none`, `prepare`, and
//! `advanced` with `--warnings` and `--no-cache`. 111 expressions assert exact
//! `pr-str` equality with ClojureScript 1.12.134; 5 `clojure.data` expressions
//! assert both exact `light-cljs` `pr-str` output and EDN value equality with
//! ClojureScript 1.12.134 for the documented `diff-associative` key-order
//! departure (`docs/compiler.md`).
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
const EDN_EQ_PREFIX: &str = "__STD_NS_EDN_EQ__ ";
const EXPECTED_CASE_COUNT: usize = 116;

/// Documented `pr-str` departures where `light-cljs` produces an equal (`=`)
/// value whose printed array-map key order differs from ClojureScript 1.12.134.
///
/// Bundled `clojure.data/diff-associative` wraps `(keys a)` and `(keys b)` with
/// `set` before calling `clojure.set/union` (because bundled `clojure.set/union`
/// rejects non-set seqs). Upstream ClojureScript passes `KeySeq`s directly to
/// `clojure.set/union`, whose `(reduce conj s1 s2)` prepends keys in reverse
/// order. Each entry pins the exact `light-cljs` printed output; the driver
/// also asserts EDN value equality against the upstream `pr-str` in the TSV.
const DOCUMENTED_DEPARTURES: &[(&str, &str)] = &[
    (
        "std-data-nested-maps",
        "({:a {:c [1]}, :only-a 9} {:a {:c [0]}, :only-b 8} {:a {:b 1, :c [nil 2]}})",
    ),
    (
        "std-data-nil-and-false-values",
        "({:a nil} {:a false} {:b false, :c nil})",
    ),
    (
        "std-data-deep-mixed-nesting",
        "({:k [{:s #{1}, :v [nil 20]}]} {:k [{:s #{3}, :v [nil 99]} nil :tail]} {:k [{:s #{2}, :v [10]} :ok]})",
    ),
    (
        "std-data-records-vs-map-and-other",
        "[(nil nil {:x 1, :y 2}) ({:y 2} {:y 9} {:x 1}) (nil nil {:x 1, :y 2})]",
    ),
    ("std-data-record-extra-key", "({:z 3} nil {:x 1, :y 2})"),
];

const PREAMBLE: &str = "\
(ns standard-namespaces.diff-corpus
  (:require [clojure.data :as data]
            [clojure.edn :as edn]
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

fn escape_cljs_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn run_differential_corpus_at_level(level: &str) {
    let cases = parse_differential_corpus();
    assert_eq!(cases.len(), EXPECTED_CASE_COUNT);
    let departures: BTreeMap<&str, &str> = DOCUMENTED_DEPARTURES.iter().copied().collect();
    assert_eq!(
        departures.len(),
        DOCUMENTED_DEPARTURES.len(),
        "duplicate ID in DOCUMENTED_DEPARTURES"
    );

    let mut source = String::from(PREAMBLE);
    for (id, expr, upstream_expected) in &cases {
        if departures.contains_key(id) {
            let upstream_lit = escape_cljs_string(upstream_expected);
            source.push_str(&format!(
                "(let [actual {expr}]\n\
                   (js/console.log \"{DIFF_RESULT_PREFIX}\" (js/JSON.stringify #js [\"{id}\" actual]))\n\
                   (js/console.log \"{EDN_EQ_PREFIX}\" (js/JSON.stringify #js [\"{id}\" (= (edn/read-string actual) (edn/read-string {upstream_lit}))])))\n"
            ));
        } else {
            source.push_str(&format!(
                "(js/console.log \"{DIFF_RESULT_PREFIX}\" (js/JSON.stringify #js [\"{id}\" {expr}]))\n"
            ));
        }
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
    let mut edn_eq = BTreeMap::new();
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
        } else if let Some(payload) = line.strip_prefix(EDN_EQ_PREFIX) {
            match Json::parse(payload.trim()) {
                Json::Array(items) if items.len() == 2 => {
                    let Json::String(id) = &items[0] else {
                        panic!("expected string case id in {payload}");
                    };
                    let Json::Bool(eq) = items[1] else {
                        panic!("expected boolean EDN equality for {id}, got {:?}", items[1]);
                    };
                    edn_eq.insert(id.clone(), eq);
                }
                other => panic!("unexpected EDN equality payload {other:?}"),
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
    assert_eq!(
        edn_eq.len(),
        departures.len(),
        "--optimize {level}: expected {} departure EDN equality checks, got {}",
        departures.len(),
        edn_eq.len()
    );

    let mut seen_departures = 0;
    for (id, _, upstream_expected) in &cases {
        let actual = actuals
            .get(*id)
            .unwrap_or_else(|| panic!("--optimize {level}: missing result for {id}"));
        if let Some(light_expected) = departures.get(id) {
            seen_departures += 1;
            assert_ne!(
                actual, upstream_expected,
                "--optimize {level}: documented departure {id} now matches upstream verbatim; remove it from DOCUMENTED_DEPARTURES"
            );
            assert_eq!(
                actual, light_expected,
                "--optimize {level}: documented departure {id} changed light-cljs output"
            );
            assert_eq!(
                edn_eq.get(*id),
                Some(&true),
                "--optimize {level}: documented departure {id} is not EDN-equal to upstream {upstream_expected}"
            );
        } else {
            assert_eq!(
                actual, upstream_expected,
                "--optimize {level}: differential mismatch for {id}"
            );
        }
    }
    assert_eq!(
        seen_departures,
        departures.len(),
        "every entry in DOCUMENTED_DEPARTURES must appear in the corpus"
    );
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
