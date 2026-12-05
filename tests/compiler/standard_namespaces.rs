//! Cross-mode coverage for the five bundled standard namespaces
//! (`clojure.core.protocols`, `clojure.datafy`, `clojure.data`, `clojure.zip`,
//! and `cljs.math` / `clojure.math`): cached builds, `-e`, standalone `repl`
//! (with `require` after startup), dev builds (`compile --out-dir`), chunked
//! `release --out-dir` with `light.lazy/loadable`, `--jobs 2` vs `--jobs 1`,
//! explicit `--source-paths` overrides (including `clojure/math.cljs` over the
//! bundled `cljs.math` fallback), all five combined with `clojure.set`,
//! `clojure.walk`, and `cljs.pprint` at `advanced`, and the issue #2 example
//! (light-cljs-1197).
use crate::chunked_execution::{run_directory, run_modules};
use crate::json::Json;
use crate::temp_dir::TempDir;
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::Path,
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

fn stdout_no_stderr(output: Output, context: &str) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stderr.is_empty(),
        "{context}: status={} stderr:\n{stderr}",
        output.status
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

fn stats_value(stderr: &str, key: &str) -> String {
    stderr
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key} ")))
        .unwrap_or_else(|| panic!("no {key} in {stderr}"))
        .to_owned()
}

const ALL_FIVE_MAIN: &str = r#"(ns app.main
  (:require [clojure.core.protocols :as p]
            [clojure.datafy :as d]
            [clojure.data :as data]
            [clojure.zip :as zip]
            [cljs.math :as cm]
            [clojure.math :as m]))

(defrecord Box [x]
  p/Datafiable
  (datafy [_] {:box x})
  p/Navigable
  (nav [_ k v] [:nav k v]))

(let [b (->Box 7)
      df (d/datafy b)
      z (-> (zip/vector-zip [1 [2 3]]) zip/down zip/right zip/down (zip/edit * 10) zip/root)]
  (js/console.log
    (pr-str {:datafy df
             :obj? (identical? b (:clojure.datafy/obj (meta df)))
             :nav (d/nav b :box 7)
             :atom (d/datafy (atom :ok))
             :diff (data/diff {:a 1 :b [1 2 3]} {:a 1 :b [1 5]})
             :zip z
             :math [(m/floor-div 7 2) (cm/sqrt 16) (= #'clojure.math/E #'cljs.math/E)]})))
"#;

const EXPECTED_ALL_FIVE: &str = "{:datafy {:box 7}, :obj? true, :nav [:nav :box 7], :atom [:ok], :diff ({:b [nil 2 3]} {:b [nil 5]} {:a 1, :b [1]}), :zip [1 [20 3]], :math [3 4 true]}\n";

/// The issue #2 example `(ns a.core (:require [clojure.data :as d])) (d/diff 1 2)`
/// runs directly as a script and via stdin printing `[1 2 nil]`, and compiles
/// cleanly at `none`, `prepare`, and `advanced`.
#[test]
fn issue_example_compiles_and_prints_diff_vector() {
    let dir = TempDir::new("std-ns-issue-example");
    let source = "(ns a.core (:require [clojure.data :as d])) (d/diff 1 2)\n";
    let root = dir.join("src");
    write_file(&root, "a/core.cljs", source);
    let script_path = root.join("a/core.cljs");
    let root_text = root.to_str().unwrap();

    // Direct script execution and stdin execution print the final value `[1 2 nil]`.
    assert_eq!(
        stdout_no_stderr(
            light_cljs(dir.path(), &[script_path.to_str().unwrap()], ""),
            "issue example script"
        ),
        "[1 2 nil]\n"
    );
    assert_eq!(
        stdout_no_stderr(
            light_cljs(dir.path(), &["-"], source),
            "issue example stdin"
        ),
        "[1 2 nil]\n"
    );

    // Compiling the exact entry at every optimization level produces zero
    // warnings and evaluates to `[1 2 nil]`.
    for level in ["none", "prepare", "advanced"] {
        let js = stdout_no_stderr(
            light_cljs(
                dir.path(),
                &[
                    "compile",
                    "--warnings",
                    "--optimize",
                    level,
                    "--entry",
                    "a.core",
                    "--source-paths",
                    root_text,
                    "--no-cache",
                ],
                "",
            ),
            &format!("compile issue example at {level}"),
        );
        // Wrap in Node to inspect the program's return value (at `none`/`prepare`,
        // `String(val)` formats as `[1 2 nil]`; at `advanced` without a printer,
        // inspect the returned vector's elements via `Array.from`).
        let probe = if level == "advanced" {
            format!(
                "const v = (0, eval)({}); console.log(JSON.stringify(Array.from(v)));",
                serde_json_string(&js)
            )
        } else {
            format!(
                "const v = (0, eval)({}); console.log(String(v));",
                serde_json_string(&js)
            )
        };
        let expected = if level == "advanced" {
            "[1,2,null]\n"
        } else {
            "[1 2 nil]\n"
        };
        assert_eq!(run_node(&probe), expected, "issue example at {level}");
    }

    // With explicit printing, all three optimization levels print `[1 2 nil]`.
    write_file(
        &root,
        "a/print_core.cljs",
        "(ns a.print-core (:require [clojure.data :as d])) (enable-console-print!) (prn (d/diff 1 2))\n",
    );
    for level in ["none", "prepare", "advanced"] {
        let js = stdout_no_stderr(
            light_cljs(
                dir.path(),
                &[
                    "compile",
                    "--warnings",
                    "--optimize",
                    level,
                    "--entry",
                    "a.print-core",
                    "--source-paths",
                    root_text,
                    "--no-cache",
                ],
                "",
            ),
            &format!("compile printed issue example at {level}"),
        );
        assert_eq!(
            run_node(&js),
            "[1 2 nil]\n",
            "printed issue example at {level}"
        );
    }
}

fn serde_json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// For each of the five bundled namespaces (and `clojure.math` via the
/// `clojure.*` fallback), a cached build misses on the first run, installs all
/// namespaces from artifacts on the second run with identical JS and stdout,
/// and still installs the bundled namespace(s) from cache after editing the
/// entry namespace.
#[test]
fn cached_builds_install_each_bundled_namespace_from_artifact() {
    struct Case {
        label: &'static str,
        bundled_count: &'static str,
        total_count: &'static str,
        v1: &'static str,
        expected_v1: &'static str,
        v2: &'static str,
        expected_v2: &'static str,
    }
    let cases = [
        Case {
            label: "clojure-core-protocols",
            bundled_count: "1",
            total_count: "2",
            v1: "(ns app.main (:require [clojure.core.protocols :as p]))\n\
                 (defrecord R [x] p/Datafiable (datafy [_] {:x x}))\n\
                 (js/console.log (pr-str [(p/datafy (->R 1)) (p/nav {:a 1} :a 1)]))\n",
            expected_v1: "[{:x 1} 1]\n",
            v2: "(ns app.main (:require [clojure.core.protocols :as p]))\n\
                 (defrecord R [x] p/Datafiable (datafy [_] {:x (* 2 x)}))\n\
                 (js/console.log (pr-str [(p/datafy (->R 4)) (p/nav {:a 2} :a 2)]))\n",
            expected_v2: "[{:x 8} 2]\n",
        },
        Case {
            label: "clojure-datafy",
            // clojure.core.protocols + clojure.datafy
            bundled_count: "2",
            total_count: "3",
            v1: "(ns app.main (:require [clojure.datafy :as d]))\n\
                 (js/console.log (pr-str [(d/datafy (atom 1)) (d/nav [10 20] 1 20)]))\n",
            expected_v1: "[[1] 20]\n",
            v2: "(ns app.main (:require [clojure.datafy :as d]))\n\
                 (js/console.log (pr-str [(d/datafy (atom :two)) (d/nav {:k :v} :k :v)]))\n",
            expected_v2: "[[:two] :v]\n",
        },
        Case {
            label: "clojure-data",
            // clojure.set + clojure.data
            bundled_count: "2",
            total_count: "3",
            v1: "(ns app.main (:require [clojure.data :as data]))\n\
                 (js/console.log (pr-str (data/diff {:a 1 :b 2} {:a 1 :b 3})))\n",
            expected_v1: "({:b 2} {:b 3} {:a 1})\n",
            v2: "(ns app.main (:require [clojure.data :as data]))\n\
                 (js/console.log (pr-str (data/diff [1 2 3] [1 4 3])))\n",
            expected_v2: "[[nil 2] [nil 4] [1 nil 3]]\n",
        },
        Case {
            label: "clojure-zip",
            bundled_count: "1",
            total_count: "2",
            v1: "(ns app.main (:require [clojure.zip :as zip]))\n\
                 (js/console.log (pr-str (-> (zip/vector-zip [1 [2 3]]) zip/down zip/right zip/down (zip/replace 9) zip/root)))\n",
            expected_v1: "[1 [9 3]]\n",
            v2: "(ns app.main (:require [clojure.zip :as zip]))\n\
                 (js/console.log (pr-str (-> (zip/vector-zip [1 [2 3]]) zip/down (zip/insert-left 0) zip/root)))\n",
            expected_v2: "[0 1 [2 3]]\n",
        },
        Case {
            label: "cljs-math",
            bundled_count: "1",
            total_count: "2",
            v1: "(ns app.main (:require [cljs.math :as cm]))\n\
                 (js/console.log (pr-str [(cm/sqrt 9) (cm/floor-div 7 2)]))\n",
            expected_v1: "[3 3]\n",
            v2: "(ns app.main (:require [cljs.math :as cm]))\n\
                 (js/console.log (pr-str [(cm/cbrt 27) (cm/hypot 3 4)]))\n",
            expected_v2: "[3 5]\n",
        },
        Case {
            label: "clojure-math",
            bundled_count: "1",
            total_count: "2",
            v1: "(ns app.main (:require [clojure.math :as m]))\n\
                 (js/console.log (pr-str [(m/sqrt 16) (m/floor-div -2 5)]))\n",
            expected_v1: "[4 -1]\n",
            v2: "(ns app.main (:require [clojure.math :as m]))\n\
                 (js/console.log (pr-str [(m/floor-mod -2 5) (m/IEEE-remainder 5.0 4.0)]))\n",
            expected_v2: "[3 1]\n",
        },
    ];

    let dir = TempDir::new("std-ns-cache");
    for case in cases {
        let case_dir = dir.join(case.label);
        let root = case_dir.join("src");
        let cache = case_dir.join("cache");
        write_file(&root, "app/main.cljs", case.v1);
        let root_text = root.to_str().unwrap();
        let cache_text = cache.to_str().unwrap();

        let uncached = stdout_no_stderr(
            light_cljs(
                &case_dir,
                &[
                    "compile",
                    "--warnings",
                    "--entry",
                    "app.main",
                    "--source-paths",
                    root_text,
                    "--no-cache",
                ],
                "",
            ),
            &format!("{} uncached", case.label),
        );
        assert_eq!(run_node(&uncached), case.expected_v1, "{}", case.label);

        let run_cached = || {
            let output = light_cljs(
                &case_dir,
                &[
                    "compile",
                    "--entry",
                    "app.main",
                    "--source-paths",
                    root_text,
                    "--cache-dir",
                    cache_text,
                    "--stats",
                ],
                "",
            );
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
            (
                stdout(output),
                stats_value(&stderr, "cache.install.namespaces"),
                stats_value(&stderr, "cache.hits"),
                stats_value(&stderr, "cache.misses"),
            )
        };

        // Cold build stores artifacts without installing any.
        assert_eq!(
            run_cached(),
            (
                uncached.clone(),
                "0".into(),
                "0".into(),
                case.total_count.into()
            ),
            "{} cold",
            case.label
        );
        // Warm build installs every namespace from cache with identical JS.
        let (warm_js, installed, hits, misses) = run_cached();
        assert_eq!(
            (installed.as_str(), hits.as_str(), misses.as_str()),
            (case.total_count, case.total_count, "0"),
            "{} warm",
            case.label
        );
        assert_eq!(warm_js, uncached, "{} warm js", case.label);
        assert_eq!(
            run_node(&warm_js),
            case.expected_v1,
            "{} warm run",
            case.label
        );

        // Editing app.main still installs the bundled namespace(s) from cache.
        write_file(&root, "app/main.cljs", case.v2);
        let (edited_js, installed, hits, misses) = run_cached();
        assert_eq!(
            (installed.as_str(), hits.as_str(), misses.as_str()),
            (case.bundled_count, case.bundled_count, "1"),
            "{} after edit",
            case.label
        );
        assert_eq!(
            run_node(&edited_js),
            case.expected_v2,
            "{} after edit run",
            case.label
        );
    }
}

/// `-e` and standalone `repl` (with `require` typed after startup) can require
/// and call every bundled namespace with no `--source-paths`.
#[test]
fn eval_and_standalone_repl_require_and_call_each_bundled_namespace() {
    let dir = TempDir::new("std-ns-eval-repl");

    let eval_cases = [
        (
            "clojure.core.protocols",
            "(require '[clojure.core.protocols :as p]) [(p/datafy 7) (p/nav {:a 1} :a 1)]",
            "[7 1]\n",
        ),
        (
            "clojure.datafy",
            "(require '[clojure.datafy :as d]) [(d/datafy (atom 5)) (d/nav [10 20] 1 20)]",
            "[[5] 20]\n",
        ),
        (
            "clojure.data",
            "(require '[clojure.data :as data]) (data/diff {:a 1 :b 2} {:a 1 :b 3})",
            "({:b 2} {:b 3} {:a 1})\n",
        ),
        (
            "clojure.zip",
            "(require '[clojure.zip :as z]) (-> (z/vector-zip [1 [2 3]]) z/down z/right z/down (z/edit inc) z/root)",
            "[1 [3 3]]\n",
        ),
        (
            "cljs.math",
            "(require '[cljs.math :as cm]) [(cm/sqrt 25) (cm/floor-div 7 2)]",
            "[5 3]\n",
        ),
        (
            "clojure.math",
            "(require '[clojure.math :as m]) [(m/cbrt 64) (m/floor-div -2 5)]",
            "[4 -1]\n",
        ),
    ];
    for (label, expr, expected) in eval_cases {
        assert_eq!(
            stdout_no_stderr(light_cljs(dir.path(), &["-e", expr], ""), label),
            expected,
            "-e {label}"
        );
    }

    // Standalone REPL: evaluate a form first so startup has completed, then
    // type `require` for each namespace and call it.
    let repl_input = "(+ 1 2)\n\
                      (require '[clojure.core.protocols :as p])\n\
                      [(p/datafy nil) (p/nav {:k 9} :k 9)]\n\
                      (require '[clojure.datafy :as d])\n\
                      (d/datafy (atom :ready))\n\
                      (require '[clojure.data :as data])\n\
                      (data/diff 1 2)\n\
                      (require '[clojure.zip :as z])\n\
                      (-> (z/vector-zip [1 2]) z/down (z/replace 10) z/root)\n\
                      (require '[cljs.math :as cm])\n\
                      (cm/sqrt 81)\n\
                      (require '[clojure.math :as m])\n\
                      [(m/floor-div 7 2) (= #'clojure.math/E #'cljs.math/E)]\n";
    let repl_out = stdout_no_stderr(
        light_cljs(dir.path(), &["repl"], repl_input),
        "standalone repl",
    );
    assert_eq!(
        repl_out,
        "3\n\
         nil\n\
         [nil 9]\n\
         nil\n\
         [:ready]\n\
         nil\n\
         [1 2 nil]\n\
         nil\n\
         [10 2]\n\
         nil\n\
         9\n\
         nil\n\
         [3 true]\n"
    );
}

/// A dev build (`compile --entry ... --out-dir`) requiring all five bundled
/// namespaces emits each one as its own unit in `manifest.json` with `.js` and
/// `.js.map` files on disk (`clojure.math` resolves to the single `cljs.math`
/// unit), produces zero warnings, and runs in Node with the same output as
/// `--optimize none`.
#[test]
fn dev_build_loads_all_five_bundled_namespaces_as_units() {
    let dir = TempDir::new("std-ns-dev-build");
    let root = dir.join("src");
    let out = dir.join("dev-out");
    write_file(&root, "app/main.cljs", ALL_FIVE_MAIN);
    let root_text = root.to_str().unwrap();
    let out_text = out.to_str().unwrap();

    let dev_stdout = stdout_no_stderr(
        light_cljs(
            dir.path(),
            &[
                "compile",
                "--warnings",
                "--entry",
                "app.main",
                "--source-paths",
                root_text,
                "--out-dir",
                out_text,
                "--no-cache",
            ],
            "",
        ),
        "dev build",
    );
    assert_eq!(dev_stdout, "");

    let manifest = Json::parse(&fs::read_to_string(out.join("manifest.json")).unwrap());
    assert_eq!(manifest.get("entry").str(), "app.main");
    let units: Vec<(String, String)> = manifest
        .get("namespaces")
        .items()
        .iter()
        .map(|entry| {
            (
                entry.get("name").str().to_owned(),
                entry.get("file").str().to_owned(),
            )
        })
        .collect();
    let expected_units: BTreeSet<(String, String)> = [
        ("clojure.core.protocols", "clojure.core.protocols.js"),
        ("clojure.datafy", "clojure.datafy.js"),
        ("clojure.set", "clojure.set.js"),
        ("clojure.data", "clojure.data.js"),
        ("clojure.zip", "clojure.zip.js"),
        ("cljs.math", "cljs.math.js"),
        ("app.main", "app.main.js"),
    ]
    .into_iter()
    .map(|(n, f)| (n.to_owned(), f.to_owned()))
    .collect();
    let actual_units: BTreeSet<(String, String)> = units.iter().cloned().collect();
    assert_eq!(actual_units, expected_units);
    assert_eq!(units.len(), expected_units.len());
    assert_eq!(units.last().unwrap().0, "app.main");
    assert!(!out.join("clojure.math.js").exists());
    for (_, file) in &units {
        assert!(out.join(file).is_file(), "missing dev unit {file}");
        assert!(
            out.join(format!("{file}.map")).is_file(),
            "missing source map {file}.map"
        );
    }

    // Running `index.js` in Node matches `--optimize none` and the exact expected output.
    let node_dev = Command::new("node")
        .arg(out.join("index.js"))
        .output()
        .unwrap();
    assert!(
        node_dev.status.success(),
        "dev index.js failed:\n{}",
        String::from_utf8_lossy(&node_dev.stderr)
    );
    let dev_printed = String::from_utf8(node_dev.stdout).unwrap();
    assert_eq!(dev_printed, EXPECTED_ALL_FIVE);

    let none_js = stdout_no_stderr(
        light_cljs(
            dir.path(),
            &[
                "compile",
                "--warnings",
                "--optimize",
                "none",
                "--entry",
                "app.main",
                "--source-paths",
                root_text,
                "--no-cache",
            ],
            "",
        ),
        "none oracle",
    );
    assert_eq!(run_node(&none_js), dev_printed);
}

fn chunk_namespaces(manifest: &Json, file: &str) -> Vec<String> {
    let chunk = manifest
        .get("chunks")
        .items()
        .iter()
        .find(|chunk| chunk.get("file").str() == file)
        .unwrap_or_else(|| panic!("no chunk {file} in {manifest:?}"));
    chunk
        .get("namespaces")
        .items()
        .iter()
        .map(|ns| ns.str().to_owned())
        .collect()
}

fn chunk_loadables(manifest: &Json, file: &str) -> Vec<String> {
    let chunk = manifest
        .get("chunks")
        .items()
        .iter()
        .find(|chunk| chunk.get("file").str() == file)
        .unwrap_or_else(|| panic!("no chunk {file} in {manifest:?}"));
    chunk
        .get("loadables")
        .items()
        .iter()
        .map(|site| site.get("target").str().to_owned())
        .collect()
}

/// A chunked `release --out-dir` build where each `light.lazy/loadable` target
/// is the sole user of a bundled standard namespace places that bundled
/// namespace in the target's chunk (not in startup), and runs in Node with the
/// same result as the single-file `--esm` build.
#[test]
fn chunked_release_places_lazy_only_bundled_namespaces_in_target_chunks() {
    let dir = TempDir::new("std-ns-chunked-release");

    // 1. Four independent lazy targets covering `clojure.core.protocols` +
    // `clojure.datafy`, `clojure.data` (+ `clojure.set`), `clojure.zip`, and
    // `clojure.math` (resolved to `cljs.math`).
    let multi_root = dir.join("multi-src");
    let multi_out = dir.join("multi-out");
    write_file(
        &multi_root,
        "app/lazy_datafy.cljs",
        "(ns app.lazy-datafy\n\
           (:require [clojure.core.protocols :as p]\n\
                     [clojure.datafy :as d]))\n\
         (defrecord Tag [v] p/Datafiable (datafy [_] {:tag v}))\n\
         (defn run [] (pr-str (d/datafy (->Tag :ok))))\n",
    );
    write_file(
        &multi_root,
        "app/lazy_data.cljs",
        "(ns app.lazy-data (:require [clojure.data :as data]))\n\
         (defn run [] (pr-str (data/diff {:a 1 :b 2} {:a 1 :b 3})))\n",
    );
    write_file(
        &multi_root,
        "app/lazy_zip.cljs",
        "(ns app.lazy-zip (:require [clojure.zip :as zip]))\n\
         (defn run [] (pr-str (-> (zip/vector-zip [1 [2 3]]) zip/down zip/right zip/down (zip/replace 9) zip/root)))\n",
    );
    write_file(
        &multi_root,
        "app/lazy_math.cljs",
        "(ns app.lazy-math (:require [clojure.math :as math]))\n\
         (defn run [] (str (math/floor-div 7 2) \":\" (math/sqrt 16)))\n",
    );
    write_file(
        &multi_root,
        "app/main.cljs",
        "(ns app.main (:require [light.lazy :as lazy]))\n\
         (def df (lazy/loadable app.lazy-datafy/run))\n\
         (def da (lazy/loadable app.lazy-data/run))\n\
         (def zp (lazy/loadable app.lazy-zip/run))\n\
         (def ma (lazy/loadable app.lazy-math/run))\n\
         (defn start []\n\
           (-> (lazy/load df)\n\
               (.then (fn [f] (js/console.log \"datafy\" (f)) (lazy/load da)))\n\
               (.then (fn [f] (js/console.log \"data\" (f)) (lazy/load zp)))\n\
               (.then (fn [f] (js/console.log \"zip\" (f)) (lazy/load ma)))\n\
               (.then (fn [f] (let [r (f)] (js/console.log \"math\" r) (str \"done:\" r))))))\n\
         start\n",
    );
    let multi_root_text = multi_root.to_str().unwrap();
    let multi_out_text = multi_out.to_str().unwrap();

    assert_eq!(
        stdout_no_stderr(
            light_cljs(
                dir.path(),
                &[
                    "release",
                    "--warnings",
                    "--entry",
                    "app.main",
                    "--source-paths",
                    multi_root_text,
                    "--out-dir",
                    multi_out_text,
                    "--no-cache",
                ],
                "",
            ),
            "chunked release multi"
        ),
        ""
    );

    let manifest = Json::parse(&fs::read_to_string(multi_out.join("chunks.json")).unwrap());
    assert_eq!(manifest.get("startup").str(), "app.main.js");
    let startup_ns = chunk_namespaces(&manifest, "app.main.js");
    assert_eq!(startup_ns, ["light.lazy", "app.main"]);
    for (file, expected_ns, expected_target) in [
        (
            "app.lazy-datafy.js",
            vec![
                "clojure.core.protocols",
                "clojure.datafy",
                "app.lazy-datafy",
            ],
            "app.lazy-datafy/run",
        ),
        (
            "app.lazy-data.js",
            vec!["clojure.set", "clojure.data", "app.lazy-data"],
            "app.lazy-data/run",
        ),
        (
            "app.lazy-zip.js",
            vec!["clojure.zip", "app.lazy-zip"],
            "app.lazy-zip/run",
        ),
        (
            "app.lazy-math.js",
            vec!["cljs.math", "app.lazy-math"],
            "app.lazy-math/run",
        ),
    ] {
        assert_eq!(
            chunk_namespaces(&manifest, file),
            expected_ns,
            "namespaces in {file}"
        );
        assert_eq!(
            chunk_loadables(&manifest, file),
            [expected_target],
            "loadables in {file}"
        );
    }

    let expected_record = r#"{"id":"app.main.js","outcome":{"status":"returned","value":"done:3:4"},"trace":[],"stdout":"datafy {:tag :ok}\ndata ({:b 2} {:b 3} {:a 1})\nzip [1 [9 3]]\nmath 3:4\n"}"#;
    let chunked_record = run_directory(&multi_out, "app.main.js").unwrap();
    assert_eq!(chunked_record, expected_record);

    let single_esm = stdout_no_stderr(
        light_cljs(
            dir.path(),
            &[
                "compile",
                "--optimize",
                "advanced",
                "--esm",
                "--entry",
                "app.main",
                "--source-paths",
                multi_root_text,
                "--no-cache",
            ],
            "",
        ),
        "single esm multi",
    );
    let oracle_record = run_modules(&[("app.main.js", &single_esm)], "app.main.js").unwrap();
    assert_eq!(chunked_record, oracle_record);

    // 2. A lazy target that is the sole user of `clojure.core.protocols` alone
    // (without `clojure.datafy`) places `clojure.core.protocols` in its chunk.
    let proto_root = dir.join("proto-src");
    let proto_out = dir.join("proto-out");
    write_file(
        &proto_root,
        "app/lazy_protocols.cljs",
        "(ns app.lazy-protocols (:require [clojure.core.protocols :as p]))\n\
         (defrecord Wrap [v] p/Datafiable (datafy [_] (str \"wrap:\" v)))\n\
         (defn run [] (p/datafy (->Wrap 42)))\n",
    );
    write_file(
        &proto_root,
        "app/main.cljs",
        "(ns app.main (:require [light.lazy :as lazy]))\n\
         (def proto (lazy/loadable app.lazy-protocols/run))\n\
         (defn start [] (.then (lazy/load proto) (fn [f] (f))))\n\
         start\n",
    );
    let proto_root_text = proto_root.to_str().unwrap();
    let proto_out_text = proto_out.to_str().unwrap();
    assert_eq!(
        stdout_no_stderr(
            light_cljs(
                dir.path(),
                &[
                    "release",
                    "--warnings",
                    "--entry",
                    "app.main",
                    "--source-paths",
                    proto_root_text,
                    "--out-dir",
                    proto_out_text,
                    "--no-cache",
                ],
                "",
            ),
            "chunked release protocols"
        ),
        ""
    );
    let proto_manifest = Json::parse(&fs::read_to_string(proto_out.join("chunks.json")).unwrap());
    assert_eq!(
        chunk_namespaces(&proto_manifest, "app.main.js"),
        ["light.lazy", "app.main"]
    );
    assert_eq!(
        chunk_namespaces(&proto_manifest, "app.lazy-protocols.js"),
        ["clojure.core.protocols", "app.lazy-protocols"]
    );
    assert_eq!(
        chunk_loadables(&proto_manifest, "app.lazy-protocols.js"),
        ["app.lazy-protocols/run"]
    );
    let proto_record = run_directory(&proto_out, "app.main.js").unwrap();
    assert_eq!(
        proto_record,
        r#"{"id":"app.main.js","outcome":{"status":"returned","value":"wrap:42"},"trace":[],"stdout":""}"#
    );
}

/// `--jobs 2` produces the same runtime result as `--jobs 1` for a program
/// requiring all five bundled namespaces, at both `none` and `advanced`,
/// uncached and cached.
#[test]
fn jobs_two_matches_jobs_one_for_all_five_bundled_namespaces() {
    let dir = TempDir::new("std-ns-jobs");
    let root = dir.join("src");
    write_file(&root, "app/main.cljs", ALL_FIVE_MAIN);
    let root_text = root.to_str().unwrap();

    for level in ["none", "advanced"] {
        for jobs in ["1", "2"] {
            let js = stdout_no_stderr(
                light_cljs(
                    dir.path(),
                    &[
                        "compile",
                        "--warnings",
                        "--optimize",
                        level,
                        "--jobs",
                        jobs,
                        "--entry",
                        "app.main",
                        "--source-paths",
                        root_text,
                        "--no-cache",
                    ],
                    "",
                ),
                &format!("--optimize {level} --jobs {jobs} uncached"),
            );
            assert_eq!(
                run_node(&js),
                EXPECTED_ALL_FIVE,
                "--optimize {level} --jobs {jobs} uncached"
            );
        }

        // Cached `--jobs 2` matches `--jobs 1` on both cold and warm runs.
        let cache = dir.join(format!("cache-{level}"));
        let cache_text = cache.to_str().unwrap();
        for run_label in ["cold", "warm"] {
            let js = stdout_no_stderr(
                light_cljs(
                    dir.path(),
                    &[
                        "compile",
                        "--warnings",
                        "--optimize",
                        level,
                        "--jobs",
                        "2",
                        "--entry",
                        "app.main",
                        "--source-paths",
                        root_text,
                        "--cache-dir",
                        cache_text,
                    ],
                    "",
                ),
                &format!("--optimize {level} --jobs 2 {run_label}"),
            );
            assert_eq!(
                run_node(&js),
                EXPECTED_ALL_FIVE,
                "--optimize {level} --jobs 2 {run_label}"
            );
        }
    }
}

/// An explicit `--source-paths` file overrides each bundled namespace, and an
/// explicit `clojure/math.cljs` wins over the bundled `cljs.math` fallback
/// while leaving `cljs.math` itself resolved to the bundled library, across
/// `compile --entry` (`none` and `advanced`), `-e`, and `repl`.
#[test]
fn source_root_overrides_win_over_bundled_namespaces_and_math_fallback() {
    struct OverrideCase {
        label: &'static str,
        file: &'static str,
        source: &'static str,
        require_clause: &'static str,
        eval_require: &'static str,
        expr: &'static str,
        expected: &'static str,
    }
    let cases = [
        OverrideCase {
            label: "clojure-core-protocols",
            file: "clojure/core/protocols.cljs",
            source: "(ns clojure.core.protocols)\n\
                     (defn datafy [x] [:custom-proto-datafy x])\n\
                     (defn nav [c k v] [:custom-proto-nav c k v])\n",
            require_clause: "[clojure.core.protocols :as p]",
            eval_require: "(require '[clojure.core.protocols :as p])",
            expr: "[(p/datafy 1) (p/nav {} :a 2)]",
            expected: "[[:custom-proto-datafy 1] [:custom-proto-nav {} :a 2]]\n",
        },
        OverrideCase {
            label: "clojure-datafy",
            file: "clojure/datafy.cljs",
            source: "(ns clojure.datafy)\n\
                     (defn datafy [x] [:custom-datafy x])\n\
                     (defn nav [c k v] [:custom-nav c k v])\n",
            require_clause: "[clojure.datafy :as d]",
            eval_require: "(require '[clojure.datafy :as d])",
            expr: "[(d/datafy :x) (d/nav {:a 1} :a 1)]",
            expected: "[[:custom-datafy :x] [:custom-nav {:a 1} :a 1]]\n",
        },
        OverrideCase {
            label: "clojure-data",
            file: "clojure/data.cljs",
            source: "(ns clojure.data)\n(defn diff [a b] [:custom-diff a b])\n",
            require_clause: "[clojure.data :as d]",
            eval_require: "(require '[clojure.data :as d])",
            expr: "(d/diff 1 2)",
            expected: "[:custom-diff 1 2]\n",
        },
        OverrideCase {
            label: "clojure-zip",
            file: "clojure/zip.cljs",
            source: "(ns clojure.zip)\n(defn vector-zip [x] [:custom-zip x])\n",
            require_clause: "[clojure.zip :as z]",
            eval_require: "(require '[clojure.zip :as z])",
            expr: "(z/vector-zip [1 2])",
            expected: "[:custom-zip [1 2]]\n",
        },
        OverrideCase {
            label: "cljs-math",
            file: "cljs/math.cljs",
            source: "(ns cljs.math)\n(defn sqrt [x] [:custom-cljs-math x])\n",
            require_clause: "[cljs.math :as cm] [clojure.math :as m]",
            eval_require: "(require '[cljs.math :as cm] '[clojure.math :as m])",
            expr: "[(cm/sqrt 4) (m/sqrt 9)]",
            expected: "[[:custom-cljs-math 4] [:custom-cljs-math 9]]\n",
        },
        OverrideCase {
            label: "clojure-math-over-fallback",
            file: "clojure/math.cljs",
            source: "(ns clojure.math)\n(defn sqrt [x] [:custom-clojure-math x])\n",
            require_clause: "[clojure.math :as m] [cljs.math :as cm]",
            eval_require: "(require '[clojure.math :as m] '[cljs.math :as cm])",
            expr: "[(m/sqrt 9) (cm/sqrt 9)]",
            expected: "[[:custom-clojure-math 9] 3]\n",
        },
    ];

    let dir = TempDir::new("std-ns-overrides");
    for case in cases {
        let root = dir.join(case.label);
        write_file(&root, case.file, case.source);
        write_file(
            &root,
            "app/main.cljs",
            &format!(
                "(ns app.main (:require {}))\n(js/console.log (pr-str {}))\n",
                case.require_clause, case.expr
            ),
        );
        let root_text = root.to_str().unwrap();

        for level in ["none", "advanced"] {
            let js = stdout_no_stderr(
                light_cljs(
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
                ),
                &format!("override {} compile {level}", case.label),
            );
            assert_eq!(
                run_node(&js),
                case.expected,
                "override {} compile {level}",
                case.label
            );
        }

        let eval_expr = format!("{} {}", case.eval_require, case.expr);
        assert_eq!(
            stdout_no_stderr(
                light_cljs(
                    dir.path(),
                    &["--source-paths", root_text, "-e", &eval_expr],
                    ""
                ),
                &format!("override {} -e", case.label)
            ),
            case.expected,
            "override {} -e",
            case.label
        );

        let repl_input = format!("(+ 1 1)\n{}\n{}\n", case.eval_require, case.expr);
        assert_eq!(
            stdout_no_stderr(
                light_cljs(
                    dir.path(),
                    &["repl", "--source-paths", root_text],
                    &repl_input
                ),
                &format!("override {} repl", case.label)
            ),
            format!("2\nnil\n{}", case.expected),
            "override {} repl",
            case.label
        );
    }
}

/// One program requiring all five new bundled namespaces plus `clojure.set`,
/// `clojure.walk`, and `cljs.pprint` compiles with zero warnings at `none`,
/// `prepare`, and `advanced`, and runs with exact identical output.
#[test]
fn all_bundled_standard_namespaces_together_at_advanced() {
    let dir = TempDir::new("std-ns-all-together");
    let root = dir.join("src");
    write_file(
        &root,
        "app/main.cljs",
        r#"(ns app.main
  (:require [clojure.core.protocols :as p]
            [clojure.datafy :as d]
            [clojure.data :as data]
            [clojure.zip :as zip]
            [cljs.math :as cm]
            [clojure.math :as m]
            [clojure.set :as set]
            [clojure.walk :as walk]
            [cljs.pprint :as pp]))

(enable-console-print!)

(defrecord Node [k v]
  p/Datafiable
  (datafy [_] {:k k :v v})
  p/Navigable
  (nav [_ key val] [key (inc val)]))

(let [node (->Node :score 9)
      df (d/datafy node)
      walked (walk/postwalk #(if (number? %) (inc %) %) df)
      [only-a only-b both] (data/diff df walked)
      edited (-> (zip/vector-zip [1 [2 3]])
                 zip/down zip/right zip/down
                 (zip/edit #(* % (m/floor-div 7 2)))
                 zip/root)
      common (set/intersection #{:a :b :c} #{:b :c :d})
      summary (sorted-map
                :both both
                :common (vec (sort common))
                :edited edited
                :math [(m/floor-div 7 2) (cm/sqrt 16) (= #'clojure.math/E #'cljs.math/E)]
                :nav (d/nav node :v 9)
                :obj? (identical? node (:clojure.datafy/obj (meta df)))
                :only-a only-a
                :only-b only-b)]
  (println (pp/cl-format nil "score:~:r" (cm/round (m/sqrt 9))))
  (print (pp/write summary :stream nil :right-margin 45)))
"#,
    );
    let root_text = root.to_str().unwrap();
    let expected = "score:third\n\
{:both {:k :score},\n \
:common [:b :c],\n \
:edited [1 [6 3]],\n \
:math [3 4 true],\n \
:nav [:v 10],\n \
:obj? true, \n \
:only-a {:v 9}, \n \
:only-b {:v 10}}\n";

    for level in ["none", "prepare", "advanced"] {
        let js = stdout_no_stderr(
            light_cljs(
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
            ),
            &format!("all bundled namespaces at {level}"),
        );
        assert_eq!(run_node(&js), expected, "all bundled namespaces at {level}");
    }
}
