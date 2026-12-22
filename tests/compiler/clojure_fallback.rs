//! A `clojure.X` require that no source provides resolves to `cljs.X`, a
//! source's or a bundled library's, and both qualifiers name it
//! (docs/compiler.md, "Namespaces"), in clean and cached `compile --entry`
//! builds. An explicit `clojure.X` source still wins.
use crate::temp_dir::TempDir;
use light_cljs::compiler::analyze_namespace_entry_with_dependencies;
use light_cljs::dependency_manifest::{RequireForm, RequireTarget, SourceOrigin};
use light_cljs::{MacroHost, analyzer::AnalysisOptions};
use std::{fs, path::Path, process::Command};

/// `clojure.reader` falls back to the bundled `cljs.reader` and
/// `clojure.foo` to the source root's `cljs.foo`, through an alias, a
/// refer and the written qualifier.
const MAIN: &str = "(ns app.main (:require [clojure.reader :as r :refer [read-string]] [clojure.foo :as f :refer [v]]))
(js/console.log (pr-str [(r/read-string \"{:a 1}\") (read-string \"[2]\") (clojure.reader/read-string \":k\") f/v v clojure.foo/v]))";
const EXPECTED: &str = "[{:a 1} [2] :k 41 41 41]\n";

fn write(root: &Path, path: &str, source: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, source).unwrap();
}

struct Build {
    js: String,
    hits: u64,
    misses: u64,
}

/// A `compile --entry` of `app.main` in `dir`, with the cache in `dir/cache`.
fn build(dir: &Path) -> Build {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(dir)
        .args(["compile", "--entry", "app.main", "--source-paths", "src"])
        .args(["--stats", "--cache-dir", "cache"])
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    let stat = |key: &str| {
        stderr
            .lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
            .unwrap_or(0)
    };
    Build {
        js: String::from_utf8(output.stdout).unwrap(),
        hits: stat("cache.hits"),
        misses: stat("cache.misses"),
    }
}

fn run(js: &str) -> String {
    crate::canonical_json::node_stdout(js)
}

#[test]
fn clojure_requires_fall_back_to_bundled_and_source_cljs_libraries_in_clean_and_cached_builds() {
    let dir = TempDir::new("clojure-fallback");
    write(dir.path(), "src/cljs/foo.cljs", "(ns cljs.foo) (def v 41)");
    write(dir.path(), "src/app/main.cljs", MAIN);
    let cold = build(dir.path());
    assert_eq!(run(&cold.js), EXPECTED);
    assert!(cold.misses > 0);
    // A warm build installs every namespace and writes the same output.
    let warm = build(dir.path());
    assert_eq!((warm.hits, warm.misses), (cold.misses, 0));
    assert_eq!(warm.js, cold.js);
    // An explicit `clojure.reader` source then replaces the bundled
    // `cljs.reader`, also for the cached build, whose lookup of it saw no
    // file.
    write(
        dir.path(),
        "src/clojure/reader.cljs",
        "(ns clojure.reader) (defn read-string [s] (str \"own \" s))",
    );
    let shadowed = build(dir.path());
    assert!(shadowed.misses > 0);
    assert_eq!(
        run(&shadowed.js),
        "[\"own {:a 1}\" \"own [2]\" \"own :k\" 41 41 41]\n"
    );
    // So does an explicit `clojure.foo` source replace `cljs.foo`.
    write(
        dir.path(),
        "src/clojure/foo.cljs",
        "(ns clojure.foo) (def v 7)",
    );
    let own = build(dir.path());
    assert_eq!(
        run(&own.js),
        "[\"own {:a 1}\" \"own [2]\" \"own :k\" 7 7 7]\n"
    );
}

#[test]
fn a_bundled_rewrite_records_both_lookups_and_the_bundled_target() {
    let dir = TempDir::new("clojure-fallback-manifest");
    write(
        dir.path(),
        "app.cljs",
        "(ns app (:require [clojure.reader :as r])) (js/console.log (r/read-string \"1\") (cljs.reader/read-string \"2\"))",
    );
    let (_, _, manifest) = analyze_namespace_entry_with_dependencies(
        "app",
        std::slice::from_ref(dir.path()),
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
    let app = manifest.record(manifest.id("app").unwrap());
    let require = app
        .requires
        .iter()
        .find(|r| r.written == "clojure.reader")
        .unwrap();
    assert_eq!(require.form, RequireForm::ClojureRewrite);
    let reader = manifest.id("cljs.reader").unwrap();
    assert_eq!(require.target, RequireTarget::Namespace(reader));
    let checked: Vec<_> = require
        .lookups
        .iter()
        .map(|&lookup| {
            let lookup = manifest.lookup(lookup);
            (lookup.namespace.as_str(), lookup.found.is_some())
        })
        .collect();
    assert_eq!(checked, [("clojure.reader", false), ("cljs.reader", false)]);
    assert_eq!(manifest.record(reader).source.origin, SourceOrigin::Bundled);
    assert!(manifest.id("clojure.reader").is_none());
}

#[test]
fn clojure_math_falls_back_to_bundled_cljs_math_in_clean_and_cached_builds() {
    let dir = TempDir::new("clojure-math-fallback");
    write(
        dir.path(),
        "src/app/main.cljs",
        "(ns app.main (:require [clojure.math :as m :refer [sqrt]]))
(js/console.log (pr-str [(m/sqrt 9) (sqrt 16) (clojure.math/sqrt 25) (= #'clojure.math/E #'cljs.math/E) (identical? clojure.math/sqrt cljs.math/sqrt)]))",
    );
    let cold = build(dir.path());
    assert_eq!(run(&cold.js), "[3 4 5 true true]\n");
    assert!(cold.misses > 0);
    let warm = build(dir.path());
    assert_eq!((warm.hits, warm.misses), (cold.misses, 0));
    assert_eq!(warm.js, cold.js);

    // An explicit `cljs/math.cljs` source replaces bundled `cljs.math` for
    // `clojure.math` requires, including in the cached build.
    write(
        dir.path(),
        "src/cljs/math.cljs",
        "(ns cljs.math) (def E 1) (defn sqrt [x] (+ x 100))",
    );
    let cljs_override = build(dir.path());
    assert!(cljs_override.misses > 0);
    assert_eq!(run(&cljs_override.js), "[109 116 125 true true]\n");

    // An explicit `clojure/math.cljs` source then takes precedence over
    // `cljs/math.cljs` for `clojure.math` requires.
    write(
        dir.path(),
        "src/clojure/math.cljs",
        "(ns clojure.math) (def E 2) (defn sqrt [x] (+ x 200))",
    );
    write(
        dir.path(),
        "src/app/main.cljs",
        "(ns app.main (:require [clojure.math :as m :refer [sqrt]]))
(js/console.log (pr-str [(m/sqrt 9) (sqrt 16) (clojure.math/sqrt 25)]))",
    );
    let clojure_override = build(dir.path());
    assert!(clojure_override.misses > 0);
    assert_eq!(run(&clojure_override.js), "[209 216 225]\n");
}

#[test]
fn clojure_math_rewrite_records_both_lookups_and_the_bundled_target() {
    let dir = TempDir::new("clojure-math-fallback-manifest");
    write(
        dir.path(),
        "app.cljs",
        "(ns app (:require [clojure.math :as m :refer [sqrt]])) (js/console.log (m/sqrt 9) (sqrt 16) (clojure.math/sqrt 25) (cljs.math/sqrt 36))",
    );
    let (_, _, manifest) = analyze_namespace_entry_with_dependencies(
        "app",
        std::slice::from_ref(dir.path()),
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
    let app = manifest.record(manifest.id("app").unwrap());
    let require = app
        .requires
        .iter()
        .find(|r| r.written == "clojure.math")
        .unwrap();
    assert_eq!(require.form, RequireForm::ClojureRewrite);
    let math = manifest.id("cljs.math").unwrap();
    assert_eq!(require.target, RequireTarget::Namespace(math));
    let checked: Vec<_> = require
        .lookups
        .iter()
        .map(|&lookup| {
            let lookup = manifest.lookup(lookup);
            (lookup.namespace.as_str(), lookup.found.is_some())
        })
        .collect();
    assert_eq!(checked, [("clojure.math", false), ("cljs.math", false)]);
    assert_eq!(manifest.record(math).source.origin, SourceOrigin::Bundled);
    assert!(manifest.id("clojure.math").is_none());
}
