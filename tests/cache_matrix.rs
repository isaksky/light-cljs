//! The cache contract matrix of docs/compiler-cache.md, "Validation and
//! performance gates", against the real `compile --entry --cache-dir` path, one
//! process per build. Each test is named after its row: it populates the
//! cache in one process, changes one input, builds again in another and
//! asserts the hits, misses and bypasses `--stats` reports with their
//! reasons, then the output and its execution against a cache-off build of
//! the same inputs. The custom data reader, which the command line cannot
//! register, runs as a child process of this binary ([`child`], driven by
//! `LIGHT_CACHE_MATRIX_CHILD`) through `analyze_namespace_entry_cached`.
//!
//! A namespace that runs a source macro depends on every earlier namespace
//! (the coarse fallback, "Conservative keys and invalidation"), so the
//! fixtures put the namespaces an input change must not reach before the
//! ones it reaches, or keep them free of source macros, and a test that
//! shows the fallback says so.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

#[path = "support/node.rs"]
#[allow(dead_code)]
mod node;
#[path = "support/temp_dir.rs"]
#[allow(dead_code)]
mod temp_dir;
use temp_dir::TempDir;

const CHILD: &str = "LIGHT_CACHE_MATRIX_CHILD";

/// A project of source roots `src` and `src2`, in that order, and a cache.
struct Project {
    dir: TempDir,
    no_assist: bool,
}

/// One build's output and `--stats` report.
struct Build {
    js: String,
    stats: String,
}

impl Build {
    /// The value of the `--stats` line `key`, 0 when absent.
    fn stat(&self, key: &str) -> u64 {
        self.stats
            .lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
            .unwrap_or(0)
    }

    /// The `[cache-misses-and-bypasses]` rows: misses, then bypasses, each
    /// in source order.
    fn rows(&self) -> Vec<&str> {
        self.stats
            .split_once("[cache-misses-and-bypasses]\n")
            .map_or(Vec::new(), |(_, rows)| rows.lines().collect())
    }

    fn run(&self) -> String {
        execute(&self.js)
    }

    /// Every namespace hit: no miss, no bypass, no macro executed.
    #[track_caller]
    fn assert_all_hits(&self, namespaces: u64) {
        assert_eq!(self.stat("cache.hits"), namespaces, "{}", self.stats);
        assert!(self.rows().is_empty(), "{:?}", self.rows());
        assert_eq!(self.stat("macro-calls"), 0, "{}", self.stats);
    }
}

fn execute(js: &str) -> String {
    let output = node::eval(js).expect("node runs");
    assert!(
        output.status.success(),
        "node fails: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

impl Project {
    fn new(files: &[(&str, &str)]) -> Self {
        let project = Self {
            dir: TempDir::new("cljs-cache-matrix"),
            no_assist: false,
        };
        fs::create_dir_all(project.dir.join("src2")).unwrap();
        for (path, text) in files {
            project.write(path, text);
        }
        project
    }

    fn without_bbp_assist(mut self) -> Self {
        self.no_assist = true;
        self
    }

    /// Write `path`, under `src` unless it starts with `src2/`.
    fn write(&self, path: &str, text: &str) {
        let path = self.path(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn remove(&self, path: &str) {
        fs::remove_file(self.path(path)).unwrap();
    }

    fn path(&self, path: &str) -> PathBuf {
        if path.starts_with("src2/") {
            self.dir.join(path)
        } else {
            self.dir.join("src").join(path)
        }
    }

    fn roots(&self) -> [PathBuf; 2] {
        [self.dir.join("src"), self.dir.join("src2")]
    }

    fn cache(&self) -> PathBuf {
        self.dir.join("cache")
    }

    /// The cache's published artifacts, by name, with their bytes.
    fn objects(&self) -> Vec<(String, Vec<u8>)> {
        let mut objects: Vec<_> = fs::read_dir(self.cache().join("v1/objects"))
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .map(|path| {
                (
                    path.file_name().unwrap().to_string_lossy().into_owned(),
                    path,
                )
            })
            .filter(|(name, _)| !name.starts_with(".tmp"))
            .map(|(name, path)| (name, fs::read(path).unwrap()))
            .collect();
        objects.sort();
        objects
    }

    fn command(&self, entry: &str, extra: &[&str], cached: bool) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
        command.args(["compile", "--entry", entry]);
        for root in self.roots() {
            command.arg("--source-paths").arg(root);
        }
        command.arg("--stats");
        if cached {
            command.arg("--cache-dir").arg(self.cache());
        } else {
            command.arg("--no-cache");
        }
        if self.no_assist {
            command.env("LIGHT_CLJS_BBP_ASSIST", "0");
        }
        command.args(extra);
        command
    }

    fn output(&self, entry: &str, extra: &[&str], cached: bool) -> Result<Build, String> {
        let output = self.command(entry, extra, cached).output().unwrap();
        finish(output)
    }

    /// A build with the cache: the candidate.
    #[track_caller]
    fn cached(&self, entry: &str, extra: &[&str]) -> Build {
        self.output(entry, extra, true)
            .unwrap_or_else(|error| panic!("the cached build fails: {error}"))
    }

    /// A build without the cache: the oracle.
    #[track_caller]
    fn uncached(&self, entry: &str, extra: &[&str]) -> Build {
        self.output(entry, extra, false)
            .unwrap_or_else(|error| panic!("the uncached build fails: {error}"))
    }

    /// A cached build, checked against the cache-off build of the same
    /// inputs: the same bytes and the same execution, which it returns.
    #[track_caller]
    fn checked(&self, entry: &str, extra: &[&str]) -> (Build, String) {
        let cached = self.cached(entry, extra);
        let oracle = self.uncached(entry, extra);
        assert_eq!(
            cached.js, oracle.js,
            "the cached build differs from the uncached one\n{}",
            cached.stats
        );
        let printed = cached.run();
        assert_eq!(printed, oracle.run());
        (cached, printed)
    }
}

fn finish(output: Output) -> Result<Build, String> {
    let stats = String::from_utf8(output.stderr).unwrap();
    if !output.status.success() {
        return Err(stats);
    }
    Ok(Build {
        js: String::from_utf8(output.stdout).unwrap(),
        stats,
    })
}

// -- Timestamp macro ----------------------------------------------------------

const TIMESTAMP: &[(&str, &str)] = &[
    (
        "stamp.cljs",
        "(ns stamp (:require [light.build :as b])) (defmacro now [] (str (.now js/Date) \"-\" (.random js/Math))) (defmacro built [] (str (b/config :build/time)))",
    ),
    (
        "clock.cljs",
        "(ns clock (:require [stamp :refer [now built]])) (def at (now)) (def keyed (built))",
    ),
    (
        "fresh.cljs",
        "(ns ^:light-cljs/no-cache fresh (:require [stamp :refer [now]])) (def at (now))",
    ),
    ("plain.cljs", "(ns plain) (def value 1)"),
    (
        "main.cljs",
        "(ns main (:require [clock] [fresh] [plain])) (js/console.log clock/at clock/keyed fresh/at plain/value)",
    ),
];

/// `main`'s printed `clock/at`, `clock/keyed` and `fresh/at`.
fn stamps(build: &Build) -> (String, String, String) {
    let printed = build.run();
    let fields: Vec<&str> = printed.split_whitespace().collect();
    assert_eq!(fields.len(), 4, "{printed}");
    (fields[0].into(), fields[1].into(), fields[2].into())
}

/// An undeclared `js/Date` read keeps its cached expansion, the documented
/// cost of the contract; the build time passed as `--config` refreshes it
/// when the value changes; `^:light-cljs/no-cache` refreshes it on every
/// build.
#[test]
fn timestamp_macro() {
    let project = Project::new(TIMESTAMP);
    let time = |value: &str| ["--config".to_owned(), format!("build/time={value}")];
    let one = time("1");
    let one = [one[0].as_str(), one[1].as_str()];
    let populating = project.cached("main", &one);
    let (at, keyed, fresh) = stamps(&populating);
    assert_eq!(keyed, "1");
    let warm = project.cached("main", &one);
    assert_eq!(warm.rows(), ["fresh bypass no-cache"]);
    // `light.build` is a namespace of the build too.
    assert_eq!(warm.stat("cache.hits"), 5, "{}", warm.stats);
    let (warm_at, warm_keyed, warm_fresh) = stamps(&warm);
    assert_eq!((&warm_at, &warm_keyed), (&at, &keyed), "the hit is kept");
    assert_ne!(warm_fresh, fresh, "no-cache refreshes");
    // An unrelated edit compiles `main` again; `clock` still hits.
    project.write(
        "main.cljs",
        "(ns main (:require [clock] [fresh] [plain])) (js/console.log clock/at clock/keyed fresh/at plain/value) ; edited",
    );
    let edited = project.cached("main", &one);
    assert_eq!(
        edited.rows(),
        ["main miss source: source changed", "fresh bypass no-cache"]
    );
    let (edited_at, _, edited_fresh) = stamps(&edited);
    assert_eq!(edited_at, at);
    assert_ne!(edited_fresh, warm_fresh);
    // A new build time is a new configuration: every namespace misses, and
    // the undeclared read refreshes with the declared one.
    let two = time("2");
    let two = [two[0].as_str(), two[1].as_str()];
    let rebuilt = project.cached("main", &two);
    assert_eq!(rebuilt.stat("cache.hits"), 0, "{}", rebuilt.stats);
    assert_eq!(rebuilt.stat("cache.miss.config"), 5, "{}", rebuilt.stats);
    let (rebuilt_at, rebuilt_keyed, _) = stamps(&rebuilt);
    assert_eq!(rebuilt_keyed, "2");
    assert_ne!(rebuilt_at, at);
    // The same value again is the same key: the hit returns.
    let again = project.cached("main", &two);
    assert_eq!(again.stat("cache.hits"), 5, "{}", again.stats);
    assert_eq!(stamps(&again).0, rebuilt_at);
}

// -- Resource change ----------------------------------------------------------

/// `inputs` reads resources for its macros; `before` runs one of them
/// first and must keep hitting; `plain` runs none.
fn resource_project(consumer: &str) -> Project {
    Project::new(&[
        (
            "inputs.cljs",
            "(ns inputs (:require [light.build :as b])) (defmacro inline [path] (b/resource path)) (defmacro optional [path] (or (b/resource? path) \"none\"))",
        ),
        (
            "before.cljs",
            "(ns before (:require [inputs :refer [inline]])) (def value (inline \"data/before.txt\"))",
        ),
        ("data/before.txt", "before"),
        ("consumer.cljs", consumer),
        (
            "after.cljs",
            "(ns after (:require [inputs :refer [inline]])) (def value (inline \"data/before.txt\"))",
        ),
        ("plain.cljs", "(ns plain) (def value 42)"),
        (
            "main.cljs",
            "(ns main (:require [before] [consumer] [after] [plain])) (js/console.log before/value consumer/value plain/value)",
        ),
    ])
}

/// The rows of a change that reaches `consumer`'s own input: it and its
/// runtime consumer `main` miss. `after` runs a source macro later, but
/// `consumer` declares nothing a source macro could see, so it hits: not a
/// reader of `consumer`'s input, its manifest does not list it
/// (light-cljs-347).
const CONSUMER_MISSES: [&str; 2] = [
    "consumer miss inputs: external input changed",
    "main miss dependencies: dependency consumer changed",
];

/// For `b/resource`, for `b/resource?` going from absent to present, and
/// for a new file shadowing a resource in an earlier root, exactly the
/// consumers miss.
#[test]
fn resource_change() {
    // `b/resource`.
    let project = resource_project(
        "(ns consumer (:require [inputs :refer [inline]])) (def value (inline \"data/text.txt\"))",
    );
    project.write("data/text.txt", "one");
    let (_, printed) = project.checked("main", &[]);
    assert_eq!(printed, "before one 42\n");
    // `light.build`, `inputs`, `before`, `consumer`, `after`, `plain`,
    // `main`.
    project.cached("main", &[]).assert_all_hits(7);
    project.write("data/text.txt", "two");
    let (changed, printed) = project.checked("main", &[]);
    assert_eq!(printed, "before two 42\n");
    assert_eq!(changed.rows(), CONSUMER_MISSES);
    assert_eq!(changed.stat("cache.hits"), 5);

    // `b/resource?`, absent and then present.
    let project = resource_project(
        "(ns consumer (:require [inputs :refer [optional]])) (def value (optional \"data/extra.txt\"))",
    );
    let (_, printed) = project.checked("main", &[]);
    assert_eq!(printed, "before none 42\n");
    project.cached("main", &[]).assert_all_hits(7);
    project.write("src2/data/extra.txt", "here");
    let (appeared, printed) = project.checked("main", &[]);
    assert_eq!(printed, "before here 42\n");
    assert_eq!(appeared.rows(), CONSUMER_MISSES);
    assert_eq!(appeared.stat("cache.hits"), 5);

    // A resource in the later root, then a file of that path in the earlier
    // root: a path in two roots is an error, which the cached build reports
    // as the uncached one does rather than hitting; once the later copy
    // goes, the earlier root's file is the one read.
    let project = resource_project(
        "(ns consumer (:require [inputs :refer [inline]])) (def value (inline \"data/shared.txt\"))",
    );
    project.write("src2/data/shared.txt", "later");
    let (_, printed) = project.checked("main", &[]);
    assert_eq!(printed, "before later 42\n");
    project.cached("main", &[]).assert_all_hits(7);
    project.write("data/shared.txt", "earlier");
    let error = project.output("main", &[], true).err().expect("ambiguous");
    let oracle = project.output("main", &[], false).err().expect("ambiguous");
    assert!(error.contains("data/shared.txt"), "{error}");
    assert!(error.contains("ambiguous"), "{error}");
    assert_eq!(error.lines().next(), oracle.lines().next());
    project.remove("src2/data/shared.txt");
    let (shadowed, printed) = project.checked("main", &[]);
    assert_eq!(printed, "before earlier 42\n");
    assert_eq!(shadowed.rows(), CONSUMER_MISSES);
    assert_eq!(shadowed.stat("cache.hits"), 5);
}

// -- Config change ------------------------------------------------------------

const PLAIN_FIXTURE: &[(&str, &str)] = &[
    ("util.cljs", "(ns util) (defn helper [x] (str \"h\" x))"),
    (
        "macros.cljs",
        "(ns macros (:require [util])) (defmacro shout [x] (util/helper x)) (defmacro twice [form] `(let [v# ~form] (+ v# v#)))",
    ),
    (
        "shapes.cljs",
        "(ns shapes) (defprotocol Area (area [s])) (defrecord Square [n] Area (area [_] (* n n)))",
    ),
    ("plain.cljs", "(ns plain) (def answer (+ 40 2))"),
    (
        "main.cljs",
        "(ns main (:require [macros :refer [shout twice]] [shapes :as s] [plain] [util])) (js/console.log (shout 1) (s/area (s/->Square 3)) (twice plain/answer) (util/helper 2))",
    ),
];

/// Every namespace misses, as the first implementation's whole-map
/// fingerprint dictates, even though none reads a key. A later precise
/// version changes these counts on purpose.
#[test]
fn config_change() {
    let project = Project::new(PLAIN_FIXTURE);
    let (_, printed) = project.checked("main", &["--config", "app/n=1"]);
    assert_eq!(printed, "h1 9 84 h2\n");
    project
        .cached("main", &["--config", "app/n=1"])
        .assert_all_hits(5);
    for config in [
        &["--config", "app/n=2"][..],
        &["--config", "app/n=2", "--config", "app/other=:x"],
    ] {
        let (changed, printed) = project.checked("main", config);
        assert_eq!(printed, "h1 9 84 h2\n");
        assert_eq!(
            changed.stat("cache.hits"),
            0,
            "{config:?}: {}",
            changed.stats
        );
        assert_eq!(changed.stat("cache.miss.config"), 5, "{config:?}");
        assert!(
            changed
                .rows()
                .iter()
                .all(|row| row.ends_with("miss config: config changed")),
            "{:?}",
            changed.rows()
        );
    }
    // The first configuration's artifacts are still there: retention keeps
    // three per namespace.
    project
        .cached("main", &["--config", "app/n=1"])
        .assert_all_hits(5);
    // No configuration is a configuration too.
    let (unset, _) = project.checked("main", &[]);
    assert_eq!(unset.stat("cache.miss.config"), 5, "{}", unset.stats);
}

// -- Input read through a helper or a custom reader ---------------------------

const HELPER_INPUT: &[(&str, &str)] = &[
    (
        "lib/helpers.cljs",
        "(ns lib.helpers (:require [light.build :as b])) (def reads (atom 0)) (def table (when (exists? js/lightCljsBuild) (swap! reads inc) (b/resource \"lib/table.txt\")))",
    ),
    (
        "lib/macros.cljs",
        "(ns lib.macros (:require [lib.helpers :as h])) (defmacro table [] (str h/table \" #\" @h/reads))",
    ),
    ("app/other.cljs", "(ns app.other) (def value 1)"),
    (
        "app/a.cljs",
        "(ns app.a (:require [lib.macros :refer [table]])) (def value (table))",
    ),
    (
        "app/b.cljs",
        "(ns app.b (:require [lib.macros :refer [table]])) (def value (table))",
    ),
    (
        "app/main.cljs",
        "(ns app.main (:require [app.other] [app.a :as a] [app.b :as b])) (js/console.log (str a/value \",\" b/value))",
    ),
    ("lib/table.txt", "rows"),
];

/// A custom reader that inlines a resource.
const READER: &str = "(fn [path] (.resource js/lightCljsBuild path))";

const READER_INPUT: &[(&str, &str)] = &[
    ("app/plain.cljs", "(ns app.plain) (def value 1)"),
    (
        "app/core.cljs",
        "(ns app.core (:require [app.plain])) (def value (str #app/inline \"./data.txt\" \",\" app.plain/value))",
    ),
    (
        "app/main.cljs",
        "(ns app.main (:require [app.plain] [app.core])) (js/console.log app.core/value)",
    ),
    ("app/data.txt", "local"),
];

/// Every artifact that incorporated a helper's or a custom reader's read
/// misses, including `app.b`, whose macro reused the helper's value in
/// memory during population without reading it again.
#[test]
fn input_read_through_a_helper_or_a_custom_reader() {
    let project = Project::new(HELPER_INPUT);
    let (_, printed) = project.checked("app.main", &[]);
    // One initialization, during `app.a`'s compilation, reused by `app.b`.
    assert_eq!(printed, "rows #1,rows #1\n");
    project.cached("app.main", &[]).assert_all_hits(7);
    project.write("lib/table.txt", "cells");
    let (changed, printed) = project.checked("app.main", &[]);
    assert_eq!(printed, "cells #1,cells #1\n");
    assert_eq!(
        changed.rows(),
        [
            "app.a miss inputs: external input changed",
            "app.b miss inputs: external input changed",
            "app.main miss dependencies: dependency app.a changed",
        ]
    );
    assert_eq!(changed.stat("cache.hits"), 4);
    // With `app.a` hitting, `app.b`'s miss initializes the helper itself.
    project.write(
        "app/b.cljs",
        "(ns app.b (:require [lib.macros :refer [table]])) (def value (table)) ; edited",
    );
    let (edited, printed) = project.checked("app.main", &[]);
    assert_eq!(printed, "cells #1,cells #1\n");
    assert_eq!(
        edited.rows(),
        [
            "app.b miss source: source changed",
            "app.main miss dependencies: dependency app.b changed",
        ]
    );

    // A custom reader, in child processes of this binary.
    let project = Project::new(READER_INPUT);
    let oracle = project.child("app.main", false);
    assert_eq!(oracle.run(), "local,1\n");
    let populating = project.child("app.main", true);
    assert_eq!(populating.js, oracle.js);
    project.child("app.main", true).assert_all_hits(3);
    project.write("app/data.txt", "edited");
    let changed = project.child("app.main", true);
    assert_eq!(changed.js, project.child("app.main", false).js);
    assert_eq!(changed.run(), "edited,1\n");
    assert_eq!(
        changed.rows(),
        [
            "app.core miss inputs: external input changed",
            "app.main miss dependencies: dependency app.core changed",
        ]
    );
    assert_eq!(changed.stat("cache.hits"), 1);
}

impl Project {
    /// A build of `entry` by a child process of this binary with the custom
    /// readers `#app/inline`, `#app/uniq` and `#app/core-target` registered,
    /// with the cache when `cached`.
    fn child(&self, entry: &str, cached: bool) -> Build {
        self.child_with(entry, cached, &[])
    }

    /// [`Self::child`] with the extra environment `env`.
    fn child_with(&self, entry: &str, cached: bool, env: &[(&str, &str)]) -> Build {
        let out = self.dir.join("child.js");
        let report = self.dir.join("child.stats");
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["child", "--exact", "--ignored", "--nocapture", "--quiet"])
            .env(CHILD, entry)
            .env("ROOTS", self.dir.join("src"))
            .env("OUT", &out)
            .env("REPORT", &report)
            .envs(env.iter().copied());
        if cached {
            command.env("CACHE", self.cache());
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "the child fails: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        Build {
            js: fs::read_to_string(out).unwrap(),
            stats: fs::read_to_string(report).unwrap(),
        }
    }
}

/// What a child process does when `LIGHT_CACHE_MATRIX_CHILD` names an
/// entry: compile it from `ROOTS` with the readers `#app/inline`,
/// `#app/uniq` and `#app/core-target`, through the cache in `CACHE` when
/// set, writing
/// the script to `OUT` and the `--stats` report to `REPORT`.
#[test]
#[ignore = "a child process of the other tests"]
fn child() {
    use light_cljs::MacroHost;
    use light_cljs::analyzer::AnalysisOptions;
    use light_cljs::compile_stats::CompileStats;
    use light_cljs::compiler_data::Name;
    let Ok(entry) = std::env::var(CHILD) else {
        return;
    };
    let path = |name: &str| PathBuf::from(std::env::var_os(name).expect(name));
    let roots = [path("ROOTS")];
    let mut host = MacroHost::new();
    host.register_compiler_data_reader(Name::new(Some("app"), "inline"), READER)
        .unwrap();
    host.register_compiler_data_reader(Name::new(Some("app"), "uniq"), UNIQ_READER)
        .unwrap();
    host.register_compiler_data_reader(Name::new(Some("app"), "core-target"), CORE_TARGET_READER)
        .unwrap();
    let mut stats = CompileStats::default();
    let program = match std::env::var_os("CACHE") {
        Some(dir) => {
            light_cljs::compiler::analyze_namespace_entry_cached(
                &entry,
                &roots,
                &mut host,
                AnalysisOptions::default(),
                &mut Vec::new(),
                &light_cljs::compile_cache::CacheOptions {
                    dir: dir.into(),
                    blockers: Vec::new(),
                    retention: Default::default(),
                },
                Some(&mut stats),
                light_cljs::scheduler::Slots::ONE,
            )
            .unwrap()
            .0
        }
        None => light_cljs::compiler::analyze_namespace_entry(
            &entry,
            &roots,
            &mut host,
            AnalysisOptions::default(),
            &mut Vec::new(),
        )
        .unwrap(),
    };
    fs::write(path("OUT"), light_cljs::emit_js(&program)).unwrap();
    fs::write(path("REPORT"), stats.report()).unwrap();
}

// -- Macro or helper implementation edit --------------------------------------

/// An edit to a helper's or a macro's implementation that keeps its
/// signature reaches every transitive compilation consumer; unrelated
/// namespaces hit.
#[test]
fn macro_or_helper_implementation_edit_with_an_unchanged_signature() {
    let project = Project::new(PLAIN_FIXTURE);
    let (_, printed) = project.checked("main", &[]);
    assert_eq!(printed, "h1 9 84 h2\n");
    project.cached("main", &[]).assert_all_hits(5);
    // The helper a macro runs.
    project.write("util.cljs", "(ns util) (defn helper [x] (str \"H\" x))");
    let (helper, printed) = project.checked("main", &[]);
    assert_eq!(printed, "H1 9 84 H2\n");
    assert_eq!(
        helper.rows(),
        [
            "util miss source: source changed",
            "macros miss dependencies: dependency util changed",
            // The first dependency that changed, in source order.
            "main miss dependencies: dependency util changed",
        ]
    );
    assert_eq!(helper.stat("cache.hits"), 2);
    // The macro itself.
    project.write(
        "macros.cljs",
        "(ns macros (:require [util])) (defmacro shout [x] (util/helper (* 10 x))) (defmacro twice [form] `(let [v# ~form] (+ v# v#)))",
    );
    let (macro_edit, printed) = project.checked("main", &[]);
    assert_eq!(printed, "H10 9 84 H2\n");
    assert_eq!(
        macro_edit.rows(),
        [
            "macros miss source: source changed",
            "main miss dependencies: dependency macros changed",
        ]
    );
    assert_eq!(macro_edit.stat("cache.hits"), 3);
}

// -- Resolution and views -----------------------------------------------------

/// A new source file that shadows a namespace, a changed alias, changed
/// reader metadata, and a `b/depend-on! :namespaces` consumer when a
/// namespace is added: the dependent artifacts miss.
#[test]
fn resolution_and_views() {
    // `lib` is `src2/lib.cljs` until `src/lib.lcljs` shadows it, since a
    // `.lcljs` file in any root comes before a `.cljs` one.
    let project = Project::new(&[
        ("src2/lib.cljs", "(ns lib) (def value :cljs)"),
        ("plain.cljs", "(ns plain) (def value 1)"),
        (
            "user.cljs",
            "(ns user (:require [lib])) (def value lib/value)",
        ),
        (
            "main.cljs",
            "(ns main (:require [plain] [user])) (js/console.log plain/value (str user/value))",
        ),
    ]);
    let (_, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 :cljs\n");
    project.cached("main", &[]).assert_all_hits(4);
    project.write(
        "lib.lcljs",
        "(ns lib) (def value #?(:lcljs :lcljs :cljs :cljs))",
    );
    let (lcljs, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 :lcljs\n");
    assert_eq!(
        lcljs.rows(),
        [
            "lib miss source: source changed",
            "user miss dependencies: dependency lib changed",
            "main miss dependencies: dependency user changed",
        ]
    );
    assert_eq!(lcljs.stat("cache.hits"), 1);
    project.cached("main", &[]).assert_all_hits(4);
    project.remove("lib.lcljs");
    let (reverted, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 :cljs\n");
    reverted.assert_all_hits(4);

    // A `.cljc` compile-time half appearing beside unchanged `src2/lib.cljs`
    // makes `lib` a two-file namespace: `lib` and its compilation dependents
    // miss while unrelated `plain` still hits, the following unchanged build
    // hits all four, and removing `.cljc` restores all four hits from the
    // earlier single-file artifacts.
    project.write("lib.cljc", "(ns lib) (js/console.log (str :from-cljc))");
    let (two_file, printed) = project.checked("main", &[]);
    assert_eq!(printed, ":from-cljc\n1 :cljs\n");
    assert_eq!(two_file.stat("cache.hits"), 1, "{}", two_file.stats);
    assert_eq!(two_file.stat("cache.misses"), 3, "{}", two_file.stats);
    assert_eq!(two_file.stat("cache.bypasses"), 0, "{}", two_file.stats);
    assert_eq!(
        two_file.rows(),
        [
            "lib miss source: source changed",
            "user miss dependencies: dependency lib changed",
            "main miss dependencies: dependency user changed",
        ]
    );
    project.cached("main", &[]).assert_all_hits(4);
    project.remove("lib.cljc");
    let (restored, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 :cljs\n");
    restored.assert_all_hits(4);

    // A macro provider's alias names what its expansions call.
    let project = Project::new(&[
        ("impl/one.cljs", "(ns impl.one) (defn f [] :one)"),
        ("impl/two.cljs", "(ns impl.two) (defn f [] :two)"),
        (
            "calls.cljs",
            "(ns calls (:require [impl.one :as impl] [impl.two])) (defmacro call [] `(impl/f))",
        ),
        ("plain.cljs", "(ns plain) (def value 1)"),
        (
            "user.cljs",
            "(ns user (:require [calls :refer [call]])) (def value (call))",
        ),
        (
            "main.cljs",
            "(ns main (:require [plain] [user])) (js/console.log plain/value (str user/value))",
        ),
    ]);
    let (_, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 :one\n");
    project.cached("main", &[]).assert_all_hits(6);
    project.write(
        "calls.cljs",
        "(ns calls (:require [impl.one] [impl.two :as impl])) (defmacro call [] `(impl/f))",
    );
    let (realiased, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 :two\n");
    assert_eq!(
        realiased.rows(),
        [
            "calls miss source: source changed",
            "user miss dependencies: dependency calls changed",
            "main miss dependencies: dependency user changed",
        ]
    );
    assert_eq!(realiased.stat("cache.hits"), 3);

    // A macro reads the reader metadata of a Var its namespace does not
    // require; `doc` loads earlier.
    let project = Project::new(&[
        ("doc.cljs", "(ns doc) (def ^{:doc \"one\"} value 1)"),
        (
            "reflect.cljs",
            "(ns reflect) (defmacro doc-of [] (str (:doc (meta (resolve 'doc/value)))))",
        ),
        ("plain.cljs", "(ns plain) (def value 1)"),
        (
            "user.cljs",
            "(ns user (:require [reflect :refer [doc-of]])) (def value (doc-of))",
        ),
        (
            "main.cljs",
            "(ns main (:require [doc] [plain] [user])) (js/console.log plain/value user/value)",
        ),
    ]);
    let (_, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 one\n");
    project.cached("main", &[]).assert_all_hits(5);
    project.write("doc.cljs", "(ns doc) (def ^{:doc \"two\"} value 1)");
    let (metadata, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 two\n");
    assert_eq!(
        metadata.rows(),
        [
            "doc miss source: source changed",
            // `(resolve 'doc/value)` resolves as `reflect` is analyzed: an
            // observed edge.
            "reflect miss dependencies: dependency doc changed",
            "user miss dependencies: dependency doc changed",
            "main miss dependencies: dependency doc changed",
        ]
    );
    assert_eq!(metadata.stat("cache.hits"), 1);

    // The `:namespaces` view: the build's inventory is not known until it
    // ends, so the persistent cache bypasses its consumers
    // (light-cljs-322); they compile on every build and see an added
    // namespace, while the namespaces before them hit.
    let project = Project::new(&[
        (
            "inventory.cljs",
            "(ns inventory (:require [light.build :as b])) (defmacro names [] (b/depend-on! :namespaces) (count (all-ns)))",
        ),
        ("plain.cljs", "(ns plain) (def value 1)"),
        (
            "counted.cljs",
            "(ns counted (:require [inventory :refer [names]])) (def value (names))",
        ),
        (
            "main.cljs",
            "(ns main (:require [plain] [counted])) (js/console.log plain/value counted/value)",
        ),
    ]);
    let (_, before) = project.checked("main", &[]);
    let rows = [
        "counted bypass non-cacheable-input counted",
        "main bypass non-cacheable-input counted > main",
    ];
    assert_eq!(project.cached("main", &[]).rows(), rows);
    project.write("added.cljs", "(ns added) (def value 2)");
    project.write(
        "main.cljs",
        "(ns main (:require [plain] [added] [counted])) (js/console.log plain/value counted/value)",
    );
    let (added, after) = project.checked("main", &[]);
    {
        assert_ne!(before, after, "the inventory grew");
    }
    assert_eq!(
        added.rows(),
        [
            "added miss no-artifact: no artifact was published",
            "counted bypass non-cacheable-input counted",
            "main bypass non-cacheable-input counted > main",
        ]
    );
    // `light.build`, `inventory` and `plain`.
    assert_eq!(added.stat("cache.hits"), 3);
}

// -- Mixed generated names and source-order generations -----------------------

/// `gen` redefines `inner` between two uses and has gensym-generating
/// macros; `a` and `b` expand them, on both sides of the redefinition, and
/// read their reader context's visible declarations; `c` runs no source
/// macro but generates names with destructuring and `#()`, so it can hit
/// after a miss.
const GENERATIONS: &[(&str, &str)] = &[
    (
        "gen.cljs",
        "(ns gen) (defmacro inner [] 1) (defmacro outer [] (inner)) (defn before [] (inner)) (defmacro inner [] 2) (defmacro nested [] '(inner)) (defmacro wrap [v] `(let [x# ~v] (fn [] [x# (inner)]))) (defmacro pair [a b] `(let [x# ~a y# ~b] (- x# y#))) (defmacro tag [] (list 'quote (gensym \"t\"))) (defmacro visible [] (let [c (:light-cljs/reader-context &env)] (list 'quote [(:visible c) (:names (:declared c))])))",
    ),
    (
        "a.cljs",
        "(ns a (:require [gen :refer [inner outer nested wrap pair tag visible]])) (def early (visible)) (def v [(gen/before) (outer) (inner) (nested) ((wrap 3)) (pair 10 (pair 3 1))]) (def t (tag)) (def late (visible))",
    ),
    (
        "b.cljs",
        "(ns b (:require [gen :refer [inner outer nested wrap pair tag visible]])) (def early (visible)) (def v [(gen/before) (outer) (inner) (nested) ((wrap 4)) (pair 20 (pair 5 1))]) (def t (tag)) (def late (visible))",
    ),
    (
        "c.cljs",
        "(ns c) (defn d [{:keys [x]} [y & more]] (#(+ %1 %2 x y (count more)) 1 2)) (def v (d {:x 1} [2 3 4])) (def t `local#)",
    ),
    (
        "main.cljs",
        "(ns main (:require [a] [b] [c])) (js/console.log (pr-str [a/early a/v a/late b/early b/v b/late c/v]) (count (set [a/t b/t c/t])))",
    ),
];

/// A script with each gensym spelling of `gen/tag` (a string such as `"t12"`,
/// or `"tD_K_1"` in a namespace's scope since light-cljs-332, the
/// only generated name that escapes into the fixture's output) renamed by
/// first occurrence, distinct spellings to distinct names: a hit keeps the
/// spelling it was captured with, so a mixed build may number them
/// differently from an uncached one, and must not otherwise differ.
/// Everything else, other generated names included, compares byte for byte.
fn normalized(js: &str) -> String {
    // The runtime key follows the text, gensyms included.
    let js = &light_cljs::runtime_key::unkeyed(js);
    let mut out = String::with_capacity(js.len());
    let mut seen: Vec<&str> = Vec::new();
    let mut rest = js.as_str();
    while let Some(at) = rest.find("\"t") {
        out.push_str(&rest[..at]);
        let digits = rest[at + 2..]
            .find(|c: char| !c.is_ascii_digit() && c != '_')
            .map_or(rest.len(), |end| at + 2 + end);
        if digits > at + 2 && rest[digits..].starts_with('"') {
            let spelling = &rest[at + 1..digits];
            let index = match seen.iter().position(|seen| *seen == spelling) {
                Some(index) => index,
                None => {
                    seen.push(spelling);
                    seen.len() - 1
                }
            };
            out.push_str(&format!("\"gensym-{index}"));
            rest = &rest[digits..];
        } else {
            out.push_str("\"t");
            rest = &rest[at + 2..];
        }
    }
    out.push_str(rest);
    out
}

#[test]
fn normalized_renames_only_tag_spellings_and_keeps_their_identity() {
    let script = |a: &str, b: &str| format!("f(\"{a}\", \"{b}\", \"t\", \"tx1\", l1, p1__2)");
    assert_eq!(
        normalized(&script("t3", "t4")),
        normalized(&script("t8", "t5"))
    );
    assert_ne!(
        normalized(&script("t3", "t4")),
        normalized(&script("t3", "t3"))
    );
    assert_eq!(
        normalized(&script("t17_2_1", "t17_3_1")),
        normalized(&script("t90_2_1", "t5_3_1"))
    );
    assert_ne!(
        normalized(&script("t17_2_1", "t17_3_1")),
        normalized(&script("t17_2_1", "t17_2_1"))
    );
    assert_ne!(normalized("[l1, l2]"), normalized("[l1, l1]"));
    assert_ne!(normalized("\"value1\""), normalized("\"value2\""));
    assert_ne!(normalized("p1__2"), normalized("p1__3"));
}

/// A build with hits and misses on both sides of a macro redefinition stays
/// hygienic and preserves declaration visibility.
#[test]
fn mixed_generated_names_and_source_order_generations() {
    let project = Project::new(GENERATIONS);
    let oracle = project.uncached("main", &[]);
    let printed = oracle.run();
    assert_eq!(
        printed,
        "[[1 [\"early\"]] [1 1 2 2 [3 2] 8] [4 [\"late\"]] [1 [\"early\"]] [1 1 2 2 [4 2] 16] [4 [\"late\"]] 8] 3\n"
    );
    assert!(
        printed.ends_with(" 3\n"),
        "three distinct gensyms: {printed}"
    );
    let populating = project.cached("main", &[]);
    assert_eq!(populating.js, oracle.js);
    project.cached("main", &[]).assert_all_hits(5);
    // `b` misses between the hits `a` and `c`; then `a` misses before the
    // hits `b` and `c`: `b` runs source macros after it, but `a` declares
    // nothing a source macro could see (light-cljs-347).
    let edits: [(&str, &str, &[&str]); 2] = [
        (
            "b.cljs",
            GENERATIONS[2].1,
            &[
                "b miss source: source changed",
                "main miss dependencies: dependency b changed",
            ],
        ),
        (
            "a.cljs",
            GENERATIONS[1].1,
            &[
                "a miss source: source changed",
                "main miss dependencies: dependency a changed",
            ],
        ),
    ];
    for round in 0..2 {
        for (path, text, expected) in edits {
            project.write(path, &format!("{text} ; edit {round}"));
            let mixed = project.cached("main", &[]);
            let rows = mixed.rows();
            assert_eq!(rows, expected);
            // `gen` and `c`, and `a` while it hits.
            let hits = 5 - expected.len() as u64;
            assert_eq!(mixed.stat("cache.hits"), hits, "{}", mixed.stats);
            assert_eq!(mixed.run(), printed, "{rows:?}");
            assert_eq!(normalized(&mixed.js), normalized(&oracle.js), "{rows:?}");
            let fresh = project.uncached("main", &[]);
            assert_eq!(normalized(&mixed.js), normalized(&fresh.js));
        }
    }
}

/// A custom reader that returns a quoted gensym.
const UNIQ_READER: &str = "(fn [_] (list 'quote (gensym \"r\")))";

const READER_GENSYMS: &[(&str, &str)] = &[
    ("app/a.cljs", "(ns app.a) (def s #app/uniq a)"),
    ("app/b.cljs", "(ns app.b) (def s #app/uniq b)"),
    (
        "app/main.cljs",
        "(ns app.main (:require [app.a :as a] [app.b :as b])) (js/console.log (pr-str [a/s b/s]) (= a/s b/s))",
    ),
];

/// A custom reader's gensyms, in child processes of this binary: a miss
/// after a hit, whose evaluator the hit never started, returns no symbol
/// the hit retains, and the build is the cache-off build's byte for byte
/// (light-cljs-350).
#[test]
fn custom_reader_gensyms_across_processes() {
    let project = Project::new(READER_GENSYMS);
    let oracle = project.child("app.main", false);
    let printed = oracle.run();
    assert!(printed.ends_with("] false\n"), "{printed}");
    assert_eq!(project.child("app.main", true).js, oracle.js);
    project.child("app.main", true).assert_all_hits(3);
    project.write("app/b.cljs", &format!("{} ; edited", READER_GENSYMS[1].1));
    let edited = project.child("app.main", true);
    assert_eq!(
        edited.rows(),
        [
            "app.b miss source: source changed",
            "app.main miss dependencies: dependency app.b changed",
        ]
    );
    assert_eq!(edited.stat("cache.hits"), 1);
    assert_eq!(edited.js, project.child("app.main", false).js);
    let mixed = edited.run();
    assert!(mixed.ends_with("] false\n"), "{mixed}");
    // `app.a`, a hit, keeps its symbol.
    assert_eq!(mixed.split(' ').next(), printed.split(' ').next());
}

/// A custom reader that names a core function.
const CORE_TARGET_READER: &str = "(fn [_] 'cljs.core/even?)";

// -- Declaration view of source-macro users ----------------------------------

/// `user` runs source macros that see what earlier namespaces it does not
/// require declare: a protocol call and `satisfies?` on a number, a
/// multimethod call, the `&env` metadata of `other/foo` and how many macros
/// `&env` lists. `e` and `other` come before it and only `main` requires
/// them.
fn declaration_project(e: &str, other: &str) -> Project {
    Project::new(&[
        (
            "p.cljs",
            "(ns p) (defprotocol P (m [x])) (defmulti mm identity) (defmethod mm :default [_] :none)",
        ),
        (
            "mac.cljs",
            "(ns mac (:require [p])) (defmacro seen [] (pr-str [(when (satisfies? p/P 1) (p/m 1)) (p/mm :k) (get (:light-cljs/macros &env) 'other/foo) (count (:light-cljs/macros &env))]))",
        ),
        ("e.cljs", e),
        ("other.cljs", other),
        (
            "user.cljs",
            "(ns user (:require [mac :refer [seen]])) (def value (seen))",
        ),
        (
            "main.cljs",
            "(ns main (:require [e] [other] [user])) (js/console.log user/value)",
        ),
    ])
}

/// A source-macro user's view covers what earlier namespaces declare, not
/// their whole keys (light-cljs-347): an edit after the last form that
/// registers a declaration bundle, or to a namespace that registers none,
/// keeps it a hit, while a first extension, a multimethod method, a body a
/// bundle calls, a redefinition after the bundles, changed macro metadata,
/// a new macro and a new namespace each make it miss for its view. Every
/// build matches the uncached one, at one job and at four.
#[test]
fn declaration_view_of_source_macro_users() {
    const VIEW: &str = "user miss view: earlier namespaces changed";
    const MAIN: &str = "main miss dependencies: dependency e changed";
    const OTHER: &str = "main miss dependencies: dependency other changed";
    const E: &str = "e miss source: source changed";
    const OTHER_SOURCE: &str = "other miss source: source changed";
    for jobs in ["1", "4"] {
        let options = ["--jobs", jobs];
        let project = declaration_project(
            "(ns e (:require [p])) (defn helper [x] (* x 10))",
            "(ns other) (defmacro foo \"one\" [] 1)",
        );
        let step = |path: &str, text: &str, rows: &[&str], printed: &str| {
            project.write(path, text);
            let (build, output) = project.checked("main", &options);
            assert_eq!(build.rows(), rows, "{jobs} jobs: {text}");
            assert!(output.contains(printed), "{jobs} jobs: {output}");
        };
        let (_, printed) = project.checked("main", &options);
        assert!(printed.starts_with("[nil :none {:doc \"one\""), "{printed}");
        project.cached("main", &options).assert_all_hits(6);
        // A namespace that registers nothing: a body edit, a new `defn`.
        step(
            "e.cljs",
            "(ns e (:require [p])) (defn helper [x] (* x 20)) (defn more [] 1)",
            &[E, MAIN],
            "[nil :none",
        );
        // Its first extension, which the protocol call and `satisfies?` see.
        let extended = "(ns e (:require [p])) (defn helper [x] (* x 20)) (extend-protocol p/P number (m [x] (helper x)))";
        step("e.cljs", extended, &[E, VIEW, MAIN], "[20 :none");
        // A `defn` and a comment after the last bundle: a hit.
        step(
            "e.cljs",
            &format!("{extended} (defn after [] 2) ; edited"),
            &[E, MAIN],
            "[20 :none",
        );
        // The body the extension calls, before it.
        let extended = extended.replace("(* x 20)", "(* x 30)");
        step("e.cljs", &extended, &[E, VIEW, MAIN], "[30 :none");
        // A declared Var the extension calls, defined after it.
        let declared = "(ns e (:require [p])) (declare helper) (extend-protocol p/P number (m [x] (helper x))) (defn helper [x] (* x 40))";
        step("e.cljs", declared, &[E, VIEW, MAIN], "[40 :none");
        step(
            "e.cljs",
            &declared.replace("(* x 40)", "(* x 50)"),
            &[E, VIEW, MAIN],
            "[50 :none",
        );
        // A multimethod method.
        step(
            "e.cljs",
            &format!(
                "{} (defmethod p/mm :k [_] :e)",
                declared.replace("(* x 40)", "(* x 50)")
            ),
            &[E, VIEW, MAIN],
            "[50 :e",
        );
        // Changed macro metadata, then a new macro.
        step(
            "other.cljs",
            "(ns other) (defmacro foo \"two\" [] 1)",
            &[OTHER_SOURCE, VIEW, OTHER],
            "{:doc \"two\"",
        );
        step(
            "other.cljs",
            "(ns other) (defmacro foo \"two\" [] 1) (defmacro bar [] 2)",
            &[OTHER_SOURCE, VIEW, OTHER],
            "{:doc \"two\"",
        );
        // A namespace added before `user`.
        project.write("added.cljs", "(ns added) (def x 1)");
        step(
            "main.cljs",
            "(ns main (:require [e] [other] [added] [user])) (js/console.log user/value)",
            &[
                "added miss no-artifact: no artifact was published",
                VIEW,
                "main miss source: source changed",
            ],
            "[50 :e",
        );
    }
}

/// Six namespaces, so that `e`'s units merge (its drain point) before the
/// macro provider after them is compiled.
const SPACERS: [(&str, &str); 6] = [
    ("s1.cljs", "(ns s1) (def x 1)"),
    ("s2.cljs", "(ns s2) (def x 2)"),
    ("s3.cljs", "(ns s3) (def x 3)"),
    ("s4.cljs", "(ns s4) (def x 4)"),
    ("s5.cljs", "(ns s5) (def x 5)"),
    ("s6.cljs", "(ns s6) (def x 6)"),
];

/// A Var that a function body defines (`(def map 1)` inside `f`) shadows a
/// core name for a code read with `*ns*` bound to its namespace, and the
/// program has it only once the body merges, after the namespace is keyed:
/// the declaration view reads it from the settled unit (light-cljs-347).
#[test]
fn deferred_globals_change_source_macro_reader_views() {
    for jobs in ["1", "4"] {
        let options = ["--jobs", jobs];
        let mut files = vec![("e.cljs", "(ns e) (defn f [] nil)")];
        files.extend(SPACERS);
        files.extend([
            (
                "mac.cljs",
                "(ns mac) (defmacro read-in-e [] (binding [*ns* (the-ns 'e)] (pr-str (read-string \"`map\"))))",
            ),
            (
                "user.cljs",
                "(ns user (:require [mac :refer [read-in-e]])) (def value (read-in-e))",
            ),
            (
                "main.cljs",
                "(ns main (:require [e] [s1] [s2] [s3] [s4] [s5] [s6] [user])) (js/console.log user/value)",
            ),
        ]);
        let project = Project::new(&files);
        let (_, before) = project.checked("main", &options);
        project.cached("main", &options).assert_all_hits(10);
        project.write("e.cljs", "(ns e) (defn f [] (def map 1))");
        let (edited, after) = project.checked("main", &options);
        assert_ne!(before, after, "{jobs} jobs: the read sees e/map");
        assert!(
            edited
                .rows()
                .contains(&"user miss view: earlier namespaces changed"),
            "{jobs} jobs: {:?}",
            edited.rows()
        );
    }
}

/// A source macro that lists `all-ns` and finds namespaces with `find-ns`
/// keeps the uncached build's answer when an earlier namespace that
/// declares nothing is edited, and so keeps its view. A miss of its own
/// with the namespaces before it hits lists what the uncached build lists:
/// `early`, which the uncached build registers when its macro call runs,
/// is registered when its artifact installs (light-cljs-1004). `late`,
/// which no unit or macro call names, is listed by neither.
#[test]
fn declaration_view_preserves_namespace_inventory_on_mixed_hits() {
    for (jobs, options) in [
        ("1", &["--jobs", "1"][..]),
        (
            "4",
            &["--jobs", "4", "--macro-memory-limit", "67108864"][..],
        ),
    ] {
        let mut files = vec![
            (
                "mac.cljs",
                "(ns mac) (defmacro listed [] (pr-str [(sort (map str (all-ns))) (some? (find-ns 'early)) (some? (find-ns 'late)) (map str (all-ns))]))",
            ),
            (
                "early.cljs",
                "(ns early (:require [mac :refer [listed]])) (def x (listed)) (defn g [] 1)",
            ),
        ];
        files.extend(SPACERS);
        files.extend([
            ("late.cljs", "(ns late) (def y 1)"),
            (
                "user.cljs",
                "(ns user (:require [mac :refer [listed]])) (def value (listed))",
            ),
            (
                "main.cljs",
                "(ns main (:require [early] [s1] [s2] [s3] [s4] [s5] [s6] [late] [user])) (js/console.log early/x user/value)",
            ),
        ]);
        let project = Project::new(&files);
        let (cold, listed) = project.checked("main", options);
        let warm = project.cached("main", options);
        warm.assert_all_hits(11);
        assert_eq!(warm.js, cold.js, "{jobs} jobs");
        // `user` misses with every namespace before it a hit, so none of
        // their macro calls runs: it lists what the uncached build lists,
        // in its order.
        project.write(
            "user.cljs",
            "(ns user (:require [mac :refer [listed]])) (def value (listed)) ; edited",
        );
        let (mixed, printed) = project.checked("main", options);
        assert_eq!(
            mixed.rows(),
            [
                "user miss source: source changed",
                "main miss dependencies: dependency user changed"
            ],
            "{jobs} jobs"
        );
        assert_eq!(mixed.js, cold.js, "{jobs} jobs");
        assert_eq!(printed, listed);
        assert!(
            printed.contains("\"early\" \"mac\" \"user\") true false"),
            "{jobs} jobs: {printed}"
        );
        // `early` declares nothing: `user` keeps its view.
        project.write(
            "early.cljs",
            "(ns early (:require [mac :refer [listed]])) (def x (listed)) (defn g [] 2)",
        );
        let (edited, _) = project.checked("main", options);
        assert!(
            !edited
                .rows()
                .contains(&"user miss view: earlier namespaces changed"),
            "{jobs} jobs: {:?}",
            edited.rows()
        );
    }
}

/// A registration adds every namespace of its program the registry lacks,
/// in program order. Where an earlier namespace no longer adds one of them
/// itself, a hit that registered the others adds it with them, in that
/// order, as the uncached build's registration does (light-cljs-1004).
#[test]
fn installed_registrations_keep_the_registry_order() {
    for jobs in ["1", "4"] {
        let options = ["--jobs", jobs];
        let project = Project::new(&[
            ("m0.cljs", "(ns m0) (defmacro one [] 1)"),
            (
                "a.cljs",
                "(ns a (:require [m0 :refer [one]])) (def x (one))",
            ),
            ("b.cljs", "(ns b) (def y 2)"),
            (
                "mac.cljs",
                "(ns mac) (defmacro listed [] (pr-str (map str (all-ns))))",
            ),
            (
                "user.cljs",
                "(ns user (:require [mac :refer [listed]])) (def value (listed))",
            ),
            (
                "main.cljs",
                "(ns main (:require [m0] [a] [b] [mac] [user])) (js/console.log user/value)",
            ),
        ]);
        let (_, before) = project.checked("main", &options);
        project.cached("main", &options).assert_all_hits(6);
        // `a` no longer expands a macro, so `mac`'s registration adds it.
        project.write("a.cljs", "(ns a (:require [m0 :refer [one]])) (def x 1)");
        let (mixed, after) = project.checked("main", &options);
        // `mac` is a hit; `a` and `user` are not.
        assert!(
            !mixed.rows().iter().any(|row| row.starts_with("mac "))
                && mixed.rows().iter().any(|row| row.starts_with("user ")),
            "{jobs} jobs: {:?}",
            mixed.rows()
        );
        assert_eq!(before, after, "{jobs} jobs");
        assert!(
            after.contains("\"m0\" \"a\" \"b\" \"mac\" \"user\""),
            "{after}"
        );
    }
}

/// A cached macro declaration registers its current program. A namespace
/// that used to precede it can disappear or move past the declaration,
/// even when it still precedes the first cache miss (deferred replay).
#[test]
fn installed_registrations_ignore_removed_or_later_namespaces() {
    for jobs in ["1", "4"] {
        let options = ["--jobs", jobs];
        let project = Project::new(&[
            ("p.cljs", "(ns p) (def x 1)"),
            (
                "mac.cljs",
                "(ns mac) (defmacro listed [] (pr-str [(boolean (find-ns 'p)) (map str (all-ns))]))",
            ),
            (
                "user.cljs",
                "(ns user (:require [mac :refer [listed]])) (defn f [] (listed))",
            ),
            (
                "main.cljs",
                "(ns main (:require [p] [mac] [user])) (js/console.log (user/f))",
            ),
        ]);
        let (_, before) = project.checked("main", &options);
        assert!(before.starts_with("[true "), "{before}");
        for (requires, count) in [("[mac] [p] [user]", 4), ("[mac] [user]", 3)] {
            project.write(
                "main.cljs",
                &format!("(ns main (:require {requires})) (js/console.log (user/f))"),
            );
            let (mixed, after) = project.checked("main", &options);
            assert_eq!(
                mixed.rows(),
                [
                    "user miss view: earlier namespaces changed",
                    "main miss source: source changed"
                ],
                "{jobs} jobs, {requires}"
            );
            assert!(
                after.starts_with("[false ") && !after.contains("\"p\""),
                "{after}"
            );
            let warm = project.cached("main", &options);
            warm.assert_all_hits(count);
            assert_eq!(warm.js, mixed.js);
        }
    }
}

/// The observer calls a macro from m0, so evaluating a cached macro from
/// the provider under test cannot repair an incomplete registration.
fn check_known_provider(files: &[(&str, &str)], before: &str, after: &str, expected: &str) {
    for jobs in ["1", "4"] {
        let options = ["--jobs", jobs];
        let project = Project::new(files);
        project.write(
            "user.cljs",
            "(ns user (:require [m0 :refer [listed]])) (js/console.log (listed))",
        );
        let main = |requires: &str| {
            project.write(
                "main.cljs",
                &format!("(ns main (:require [m0] {requires} [user]))"),
            );
        };
        main(before);
        project.checked("main", &options);
        main(after);
        let (mixed, printed) = project.checked("main", &options);
        assert_eq!(
            mixed.rows(),
            [
                "user miss view: earlier namespaces changed",
                "main miss source: source changed"
            ],
            "{jobs} jobs"
        );
        assert_eq!(printed.trim(), expected);
        let warm = project.cached("main", &options);
        warm.assert_all_hits(mixed.stat("cache.hits") + 2);
        assert_eq!(warm.js, mixed.js);
    }
}

#[test]
fn cached_macro_in_preloaded_namespace_registers_new_predecessors() {
    // cljs.user already exists at startup. Originally only p was new.
    check_known_provider(
        &[
            (
                "m0.cljs",
                "(ns m0) (defmacro listed [] (pr-str (map str (all-ns))))",
            ),
            ("p.cljs", "(ns p) (def x 1)"),
            ("q.cljs", "(ns q) (def x 1)"),
            ("cljs/user.cljs", "(ns cljs.user) (defmacro mk [] 1)"),
        ],
        "[p] [cljs.user] [q]",
        "[q] [cljs.user] [p]",
        r#"("cljs.user" "cljs.core" "m0" "q" "user")"#,
    );
}

#[test]
fn cached_macro_registers_its_namespace_after_create_ns_is_removed() {
    // The first build's registration added nothing at all.
    check_known_provider(
        &[
            (
                "m0.cljs",
                "(ns m0) (defmacro prime [] (create-ns 'mac) nil) (defmacro listed [] (boolean (find-ns 'mac)))",
            ),
            ("a.cljs", "(ns a (:require [m0 :refer [prime]])) (prime)"),
            ("mac.cljs", "(ns mac) (defmacro mk [] 1)"),
        ],
        "[a] [mac]",
        "[mac]",
        "true",
    );
}

/// A namespace whose only source macro call is in a function body is added
/// to the registry by that unit's analysis: on the coordinator with one job
/// or an engine-less pool, where installing its artifact adds it too, and
/// in a pool worker's own registry with worker engines, where installing
/// adds it to none (light-cljs-1004). A definition with `:test` metadata is
/// analyzed on the coordinator whatever the pool, so what its unit adds is
/// in the coordinator's registry with worker engines too, and installing
/// adds it there (light-cljs-1005).
#[test]
fn unit_registry_additions_install_where_the_unit_ran() {
    let isolates = ["--jobs", "4", "--macro-memory-limit", "268435456"];
    // One worker isolate: the coordinator keeps the declaration bundles.
    let one_isolate = ["--jobs", "2", "--macro-memory-limit", "134217728"];
    let user = "(ns user (:require [mac :refer [listed]])) (js/console.log (listed))";
    let configurations = [
        &["--jobs", "1"][..],
        &["--jobs", "4", "--macro-memory-limit", "67108864"],
        &isolates,
        &one_isolate,
    ];
    for options in configurations {
        let project = Project::new(&[
            (
                "mac.cljs",
                "(ns mac) (defmacro listed [] (pr-str (map str (all-ns)))) (defmacro mk [] (create-ns 'extra) `(fn [] 1)) (defmacro one [] 1)",
            ),
            (
                "early.cljs",
                "(ns early (:require [mac :refer [listed]])) (defn f [] (listed))",
            ),
            (
                "tested.cljs",
                "(ns tested (:require [mac :refer [mk]])) (def ^{:test (fn [] nil)} t (mk))",
            ),
            (
                "methods.cljs",
                "(ns methods (:require [mac :refer [one]])) (defmulti m identity) (defmethod m :a [_] (one))",
            ),
            ("user.cljs", user),
            (
                "main.cljs",
                "(ns main (:require [early] [tested] [methods] [user])) (js/console.log (early/f) (methods/m :a))",
            ),
        ])
        .without_bbp_assist();
        let (cold, listed) = project.checked("main", options);
        let warm = project.cached("main", options);
        warm.assert_all_hits(6);
        assert_eq!(warm.js, cold.js, "{options:?}");
        project.write("user.cljs", &format!("{user} ; edited"));
        let (mixed, printed) = project.checked("main", options);
        assert_eq!(
            mixed.rows(),
            [
                "user miss source: source changed",
                "main miss dependencies: dependency user changed"
            ],
            "{options:?}"
        );
        assert_eq!(printed, listed, "{options:?}");
        // The `:test` definition's unit adds `tested` and `extra` to the
        // coordinator's registry with every pool.
        assert!(
            printed.contains("\"tested\" \"extra\""),
            "{options:?}: {printed}"
        );
        if options == ["--jobs", "1"]
            || options == ["--jobs", "4", "--macro-memory-limit", "67108864"]
        {
            assert!(
                printed.starts_with("(\"cljs.user\" \"cljs.core\" \"mac\" \"early\" \"tested\""),
                "{printed}"
            );
        }
        // The bundle of `m`'s method adds `methods` where it is analyzed.
        assert_eq!(
            printed.contains("\"methods\""),
            options != isolates,
            "{options:?}: {printed}"
        );
    }
}

/// What a deferred unit adds to the registry is recorded with the rule
/// that places the unit, which its registration decides, so that a project
/// whose output does not depend on `--jobs` publishes the same artifacts
/// with one job and with worker engines: a definition's unit (`early`,
/// whose additions the lister leaves out), a `:test` definition's and the
/// namespace's own analysis. Each build then installs them and a one-file
/// edit matches the uncached build (light-cljs-1005).
#[test]
fn registry_additions_publish_the_same_artifacts_at_every_jobs() {
    let user = "(ns user (:require [mac :refer [listed]])) (js/console.log (listed))";
    let project = Project::new(&[
        (
            "mac.cljs",
            "(ns mac) (defmacro listed [] (pr-str (remove #{\"early\" \"other\"} (map str (all-ns))))) (defmacro mk [n] (create-ns n) `(fn [] 1))",
        ),
        (
            "early.cljs",
            "(ns early (:require [mac :refer [mk]])) (defn f [] ((mk other)))",
        ),
        (
            "tested.cljs",
            "(ns tested (:require [mac :refer [mk]])) (def ^{:test (fn [] nil)} t (mk extra)) (mk top)",
        ),
        ("user.cljs", user),
        (
            "main.cljs",
            "(ns main (:require [early] [tested] [user])) (js/console.log (early/f))",
        ),
    ]);
    let mut published: Option<Vec<(String, Vec<u8>)>> = None;
    for jobs in ["1", "4"] {
        let options = ["--jobs", jobs, "--macro-memory-limit", "268435456"];
        project.write("user.cljs", user);
        let _ = fs::remove_dir_all(project.cache());
        let (cold, listed) = project.checked("main", &options);
        assert!(
            listed.contains("\"tested\" \"top\" \"extra\" \"user\")"),
            "{jobs} jobs: {listed}"
        );
        let objects = project.objects();
        assert_eq!(objects.len(), 5, "{jobs} jobs");
        match &published {
            None => published = Some(objects),
            Some(serial) => assert!(&objects == serial, "the artifacts differ at {jobs} jobs"),
        }
        let warm = project.cached("main", &options);
        warm.assert_all_hits(5);
        assert_eq!(warm.js, cold.js, "{jobs} jobs");
        project.write("user.cljs", &format!("{user} ; edited"));
        let (_, printed) = project.checked("main", &options);
        assert_eq!(printed, listed, "{jobs} jobs");
    }
}

/// With worker engines, a namespace a pool worker's unit made with
/// `create-ns` is in that worker's registry only; a later top-level macro
/// call that makes it on the coordinator still adds it there, and its
/// namespace's artifact records it (light-cljs-1004).
#[test]
fn worker_registry_additions_do_not_hide_coordinator_additions() {
    let options = ["--jobs", "4", "--macro-memory-limit", "268435456"];
    let mut files = vec![
        (
            "mac.cljs",
            "(ns mac) (defmacro listed [] (pr-str (sort (map str (all-ns))))) (defmacro mk [] (create-ns 'extra) nil)",
        ),
        (
            "early.cljs",
            "(ns early (:require [mac :refer [mk]])) (defn f [] (mk))",
        ),
    ];
    files.extend(SPACERS);
    files.extend([
        ("later.cljs", "(ns later (:require [mac :refer [mk]])) (mk)"),
        (
            "user.cljs",
            "(ns user (:require [mac :refer [listed]])) (js/console.log (listed))",
        ),
        (
            "main.cljs",
            "(ns main (:require [early] [s1] [s2] [s3] [s4] [s5] [s6] [later] [user])) (early/f)",
        ),
    ]);
    let project = Project::new(&files).without_bbp_assist();
    let (_, listed) = project.checked("main", &options);
    assert!(listed.contains("\"extra\""), "{listed}");
    project.cached("main", &options).assert_all_hits(11);
    project.write(
        "user.cljs",
        "(ns user (:require [mac :refer [listed]])) (js/console.log (listed)) ; edited",
    );
    let (_, printed) = project.checked("main", &options);
    assert_eq!(printed, listed);
}

/// What `later` adds to the registry after `early`, in
/// [`coordinator_repeats_a_worker_unit_registry_addition`].
enum Later {
    /// A definition with `:test` metadata, which the coordinator keeps.
    TestDefinition,
    /// A top-level macro call.
    TopLevel,
    /// A declaration bundle, which the coordinator keeps with one engine
    /// worker.
    Bundle,
}

/// A namespace a definition's unit in `early` made with `create-ns`, which
/// a placement in a later namespace that the coordinator analyzes makes
/// again ([`Later`]). With worker engines the first addition is in a
/// worker's registry only and the second in the coordinator's; with one
/// job the registry has it from the first. Each namespace's artifact
/// records the second as well, with its placement, so that the artifacts
/// are the same at every `--jobs` and installing them gives each
/// configuration's coordinator registry: cold, all-hit and one-edit builds
/// match the uncached build (light-cljs-1006).
fn coordinator_repeats_a_worker_unit_registry_addition(placement: Later) {
    let user = "(ns user (:require [mac :refer [listed]])) (js/console.log (listed))";
    let later = match placement {
        Later::TestDefinition => {
            "(ns later (:require [mac :refer [mk]])) (def ^{:test (fn [] nil)} t (mk))"
        }
        Later::TopLevel => "(ns later (:require [mac :refer [mk]])) (mk)",
        Later::Bundle => {
            "(ns later (:require [mac :refer [mk]])) (defmulti m identity) (defmethod m :a [_] ((mk)))"
        }
    };
    let bundle = matches!(placement, Later::Bundle);
    let mut files = vec![
        (
            "mac.cljs",
            "(ns mac) (defmacro listed [] (pr-str (sort (remove #{\"early\"} (map str (all-ns)))))) (defmacro mk [] (create-ns 'extra) `(fn [] 1))",
        ),
        (
            "early.cljs",
            "(ns early (:require [mac :refer [mk]])) (defn f [] ((mk)))",
        ),
    ];
    files.extend(SPACERS);
    files.extend([
        ("later.cljs", later),
        ("user.cljs", user),
        (
            "main.cljs",
            "(ns main (:require [early] [s1] [s2] [s3] [s4] [s5] [s6] [later] [user])) (js/console.log (early/f))",
        ),
    ]);
    let project = Project::new(&files).without_bbp_assist();
    let serial = ["--jobs", "1", "--macro-memory-limit", "268435456"];
    let pool = ["--jobs", "4", "--macro-memory-limit", "67108864"];
    let engines = ["--jobs", "4", "--macro-memory-limit", "268435456"];
    // One worker isolate: the coordinator keeps the declaration bundles.
    let one_isolate = ["--jobs", "2", "--macro-memory-limit", "134217728"];
    let mut published: Option<Vec<(String, Vec<u8>)>> = None;
    for options in [&serial[..], &pool, &engines, &one_isolate] {
        project.write("user.cljs", user);
        let _ = fs::remove_dir_all(project.cache());
        let (cold, listed) = project.checked("main", options);
        // `later` adds `extra` to the coordinator's registry in every
        // configuration, a bundle where the coordinator keeps it. The
        // lister leaves out `early`, which the coordinator registers only
        // where its unit runs there, and sorts, so that the output, and
        // `user`'s artifact, are the same at every `--jobs`.
        assert_eq!(
            listed.contains("\"extra\" \"later\""),
            !bundle || options != &engines[..],
            "{options:?}: {listed}"
        );
        let objects = project.objects();
        if !bundle && (options == &serial[..] || options == &engines[..]) {
            match &published {
                None => published = Some(objects),
                Some(serial) => {
                    assert!(&objects == serial, "the artifacts differ at {options:?}")
                }
            }
        }
        let warm = project.cached("main", options);
        warm.assert_all_hits(11);
        assert_eq!(warm.js, cold.js, "{options:?}");
        project.write("user.cljs", &format!("{user} ; edited"));
        let (mixed, printed) = project.checked("main", options);
        assert_eq!(
            mixed.rows(),
            [
                "user miss source: source changed",
                "main miss dependencies: dependency user changed"
            ],
            "{options:?}"
        );
        assert_eq!(printed, listed, "{options:?}");
    }
}

#[test]
fn coordinator_unit_repeats_a_worker_unit_registry_addition() {
    coordinator_repeats_a_worker_unit_registry_addition(Later::TestDefinition);
}

#[test]
fn top_level_call_repeats_a_worker_unit_registry_addition() {
    coordinator_repeats_a_worker_unit_registry_addition(Later::TopLevel);
}

#[test]
fn bundle_repeats_a_worker_unit_registry_addition() {
    coordinator_repeats_a_worker_unit_registry_addition(Later::Bundle);
}

// -- Repeated builds and teardown ---------------------------------------------

/// Ten builds in this process through `analyze_namespace_entry_cached`, the
/// first filling the cache and the others installing every namespace from
/// it, each leave nothing alive once their program, host and warnings are
/// dropped: no artifact, engine, engine handle or bridge payload
/// (`compile_stats::live_counts`), and every warm build makes the same
/// program. The counts are the process's, so this test compiles here while
/// every other test in this binary compiles in child processes. A captured
/// artifact counts while it is held, and `compile --entry --stats` reports the
/// counts at its end, all zero.
#[test]
fn repeated_builds_and_teardown() {
    use light_cljs::MacroHost;
    use light_cljs::analyzer::AnalysisOptions;
    use light_cljs::compile_stats::{CompileStats, LiveCounts, live_counts};
    let project = Project::new(PLAIN_FIXTURE);
    let roots = project.roots();
    let cache = light_cljs::compile_cache::CacheOptions {
        dir: project.cache(),
        blockers: Vec::new(),
        retention: Default::default(),
    };
    assert_eq!(live_counts(), LiveCounts::default());
    let mut tables = None;
    for build in 1..=10 {
        let mut host = MacroHost::new();
        let mut warnings = Vec::new();
        let mut stats = CompileStats::default();
        let (program, files) = light_cljs::compiler::analyze_namespace_entry_cached(
            "main",
            &roots,
            &mut host,
            AnalysisOptions::default(),
            &mut warnings,
            &cache,
            Some(&mut stats),
            light_cljs::scheduler::Slots::ONE,
        )
        .unwrap();
        let counts = stats.cache.take().unwrap();
        if build == 1 {
            assert_eq!((counts.hits, counts.published), (0, 5), "{counts:?}");
            // The macros ran in an engine the host still holds, whose
            // objects still own the provenance of forms they imported.
            let live = live_counts();
            assert!(live.engines > 0 && live.bridge_payloads > 0, "{live:?}");
        } else {
            assert_eq!((counts.hits, counts.misses.len()), (5, 0), "{counts:?}");
            assert_eq!(stats.macro_calls, 0);
            let sizes = (
                program.exprs.len(),
                program.globals.len(),
                program.strings.len(),
            );
            assert_eq!(*tables.get_or_insert(sizes), sizes, "build {build}");
        }
        drop((program, files, host, warnings, stats));
        assert_eq!(live_counts(), LiveCounts::default(), "after build {build}");
    }
    let mut artifacts = Vec::new();
    let mut host = MacroHost::new();
    light_cljs::compiler::analyze_namespace_entry_with_artifacts(
        "main",
        &roots,
        &mut host,
        AnalysisOptions::default(),
        &mut Vec::new(),
        None,
        &mut |capture| artifacts.push(capture.artifact.unwrap()),
    )
    .unwrap();
    drop(host);
    assert_eq!(live_counts().artifacts, 5);
    let copy = artifacts[0].clone();
    assert_eq!(live_counts().artifacts, 6);
    drop((copy, artifacts));
    assert_eq!(live_counts(), LiveCounts::default());
    let report = project.cached("main", &[]).stats;
    assert!(
        report.contains(
            "\nmemory.live.artifacts 0\n\
             memory.live.engines 0\n\
             memory.live.engine-handles 0\n\
             memory.live.bridge-payloads 0\n"
        ),
        "{report}"
    );
}

#[test]
fn requested_namespace_views_survive_cached_macro_helpers() {
    let a = "(ns a (:require [p] [m :refer [probe]])) (def value (probe))";
    let b = "(ns b (:require [x] [m :refer [probe]])) (def value (probe))";
    let project = Project::new(&[
        ("p.cljs", "(ns p) (defmacro v [] 9)"),
        (
            "x.cljs",
            "(ns x (:require [p :refer [v]]) (:import [Math max]))",
        ),
        (
            "m.cljs",
            "(ns m) (defmacro probe [] [(contains? (ns-refers 'x) 'v) (contains? (ns-imports 'x) 'max)])",
        ),
        ("a.cljs", a),
        ("b.cljs", b),
        (
            "main.cljs",
            "(ns main (:require [x] [a] [b])) (js/console.log (pr-str [a/value b/value]))",
        ),
    ]);
    let expected = "[[true true] [true true]]\n";
    assert_eq!(project.checked("main", &[]).1, expected);
    project.cached("main", &[]).assert_all_hits(6);
    // Reuse the provider artifact while both consumers invoke its helper
    // again. Each still sees the loaded namespace's refers and imports.
    project.write("a.cljs", &format!("{a}\n; recompile consumer a"));
    project.write("b.cljs", &format!("{b}\n; recompile consumer b"));
    let (reused, printed) = project.checked("main", &[]);
    assert_eq!(printed, expected);
    assert_eq!(reused.stat("cache.hits"), 3);
}

#[test]
fn cached_unit_registry_drain_ignores_icounted_extensions() {
    let consumer = "(ns consumer (:require [producer] [m :refer [probe]])) (def found (probe))";
    let project = Project::new(&[
        (
            "m.cljs",
            "(ns m)
             (extend-type PersistentVector
               ICounted
               (-count [_] 0))
             (defmacro make-extra []
               (create-ns 'unit.extra)
               1)
             (defmacro probe []
               (some? (find-ns 'unit.extra)))",
        ),
        (
            "producer.cljs",
            "(ns producer (:require [m :refer [make-extra]]))
             (def produced (make-extra))",
        ),
        ("consumer.cljs", consumer),
        (
            "main.cljs",
            "(ns main (:require [producer] [consumer]))
             (js/console.log (pr-str [producer/produced consumer/found]))",
        ),
    ]);
    let (cold, printed) = project.checked("main", &["--jobs", "1"]);
    assert_eq!(printed, "[1 true]\n");
    assert_eq!(cold.stat("cache.hits"), 0);
    // Warm build hits everything.
    project.cached("main", &["--jobs", "1"]).assert_all_hits(4);
    // Recompile only consumer while producer hits the cache: producer's
    // artifact must retain the `unit.extra` registry entry despite the
    // compile-time PersistentVector ICounted override.
    project.write(
        "consumer.cljs",
        &format!("{consumer}\n; recompile consumer"),
    );
    let (mixed, printed) = project.checked("main", &["--jobs", "1"]);
    assert_eq!(printed, "[1 true]\n");
    assert!(
        mixed.stat("cache.hits") >= 2,
        "expected producer and macro namespace to hit cache:\n{}",
        mixed.stats
    );
}

/// Editing either half of a two-file namespace invalidates that namespace and
/// its dependents with `source changed` / `dependencies` while unrelated
/// namespaces hit, and unchanged rebuilds hit all namespaces without
/// re-analyzing.
#[test]
fn two_file_cljc_function_edit_invalidates_cache() {
    for jobs in ["1", "4"] {
        let project = Project::new(&[
            ("foo.cljc", "(ns foo) (defn helper [x] (+ x 100))"),
            ("foo.cljs", "(ns foo) (defn run [] (helper 1))"),
            ("plain.cljs", "(ns plain) (def value 1)"),
            (
                "app.cljs",
                "(ns app (:require [foo] [plain])) (js/console.log (foo/run) plain/value)",
            ),
        ]);
        let (first, printed) = project.checked("app", &["--jobs", jobs]);
        assert_eq!(printed, "101 1\n", "jobs={jobs}");
        assert_eq!(first.stat("cache.hits"), 0, "jobs={jobs}\n{}", first.stats);
        assert_eq!(
            first.stat("cache.misses"),
            3,
            "jobs={jobs}\n{}",
            first.stats
        );
        assert_eq!(
            first.stat("cache.bypasses"),
            0,
            "jobs={jobs}\n{}",
            first.stats
        );

        let (second, printed) = project.checked("app", &["--jobs", jobs]);
        assert_eq!(printed, "101 1\n", "jobs={jobs}");
        second.assert_all_hits(3);
        assert_eq!(second.js, first.js, "jobs={jobs}");

        // Edit only the `.cljc` half.
        project.write("foo.cljc", "(ns foo) (defn helper [x] (+ x 999))");
        let (third, printed) = project.checked("app", &["--jobs", jobs]);
        assert_eq!(printed, "1000 1\n", "jobs={jobs}");
        assert_eq!(third.stat("cache.hits"), 1, "jobs={jobs}\n{}", third.stats);
        assert_eq!(
            third.stat("cache.misses"),
            2,
            "jobs={jobs}\n{}",
            third.stats
        );
        assert_eq!(
            third.stat("cache.bypasses"),
            0,
            "jobs={jobs}\n{}",
            third.stats
        );
        assert_eq!(
            third.rows(),
            [
                "foo miss source: source changed",
                "app miss dependencies: dependency foo changed",
            ],
            "jobs={jobs}"
        );
        project.cached("app", &["--jobs", jobs]).assert_all_hits(3);

        // Edit only the `.cljs` runtime half.
        project.write("foo.cljs", "(ns foo) (defn run [] (helper 2))");
        let (fourth, printed) = project.checked("app", &["--jobs", jobs]);
        assert_eq!(printed, "1001 1\n", "jobs={jobs}");
        assert_eq!(
            fourth.stat("cache.hits"),
            1,
            "jobs={jobs}\n{}",
            fourth.stats
        );
        assert_eq!(
            fourth.stat("cache.misses"),
            2,
            "jobs={jobs}\n{}",
            fourth.stats
        );
        assert_eq!(
            fourth.rows(),
            [
                "foo miss source: source changed",
                "app miss dependencies: dependency foo changed",
            ],
            "jobs={jobs}"
        );
        project.cached("app", &["--jobs", jobs]).assert_all_hits(3);
    }
}

/// Editing a macro in the `.cljc` compile-time half of a two-file namespace
/// invalidates direct `:refer` dependents and transitive dependents two levels
/// away, and unchanged rebuilds hit everything with zero macro calls.
#[test]
fn two_file_cljc_macro_edit_invalidates_dependents() {
    for jobs in ["1", "4"] {
        let project = Project::new(&[
            ("foo.cljc", "(ns foo) (defmacro twice [x] `(* 2 ~x))"),
            ("foo.cljs", "(ns foo) (defn base [] 5)"),
            (
                "mid.cljs",
                "(ns mid (:require [foo :refer [twice]])) (defn calc [] (twice (foo/base)))",
            ),
            (
                "far.cljs",
                "(ns far (:require [mid])) (defn tripled [] (* 3 (mid/calc)))",
            ),
            ("plain.cljs", "(ns plain) (def value 1)"),
            (
                "app.cljs",
                "(ns app (:require [far] [foo :refer [twice]] [plain])) (js/console.log (twice 5) (far/tripled) plain/value)",
            ),
        ]);
        let (first, printed) = project.checked("app", &["--jobs", jobs]);
        assert_eq!(printed, "10 30 1\n", "jobs={jobs}");
        assert_eq!(first.stat("cache.hits"), 0, "jobs={jobs}\n{}", first.stats);
        assert_eq!(
            first.stat("cache.misses"),
            5,
            "jobs={jobs}\n{}",
            first.stats
        );
        assert_eq!(
            first.stat("cache.bypasses"),
            0,
            "jobs={jobs}\n{}",
            first.stats
        );

        let (second, printed) = project.checked("app", &["--jobs", jobs]);
        assert_eq!(printed, "10 30 1\n", "jobs={jobs}");
        second.assert_all_hits(5);
        assert_eq!(second.js, first.js, "jobs={jobs}");

        // Edit only the macro in `.cljc`.
        project.write("foo.cljc", "(ns foo) (defmacro twice [x] `(* 10 ~x))");
        let (third, printed) = project.checked("app", &["--jobs", jobs]);
        assert_eq!(printed, "50 150 1\n", "jobs={jobs}");
        assert_eq!(third.stat("cache.hits"), 1, "jobs={jobs}\n{}", third.stats);
        assert_eq!(
            third.stat("cache.misses"),
            4,
            "jobs={jobs}\n{}",
            third.stats
        );
        assert_eq!(
            third.stat("cache.bypasses"),
            0,
            "jobs={jobs}\n{}",
            third.stats
        );
        assert_eq!(
            third.rows(),
            [
                "foo miss source: source changed",
                "mid miss dependencies: dependency foo changed",
                "far miss dependencies: dependency mid changed",
                "app miss dependencies: dependency foo changed",
            ],
            "jobs={jobs}"
        );
        project.cached("app", &["--jobs", jobs]).assert_all_hits(5);
    }
}

/// Resolution transitions for `.lcljs` and two-file namespaces (adding/removing
/// `.cljc` beside a runtime half, adding/removing `.lcljs` beside `.cljs`,
/// adding a runtime half beside a sole `.cljc`), plus a code-split `--out-dir`
/// build with a two-file lazy target.
#[test]
fn two_file_resolution_transitions_and_code_split() {
    // 1. Sole `.cljc` -> add `.cljs` runtime half -> add `.lcljs` runtime half
    // -> remove `.lcljs` -> remove `.cljs`.
    let project = Project::new(&[
        (
            "lib.cljc",
            "(ns lib) (defmacro wrap [x] `(str \"cljc:\" ~x)) (defn tag [] #?(:lcljs :lcljs :cljs :cljs))",
        ),
        ("plain.cljs", "(ns plain) (def value 1)"),
        (
            "user.cljs",
            "(ns user (:require [lib :refer [wrap]])) (defn out [] (wrap (lib/tag)))",
        ),
        (
            "main.cljs",
            "(ns main (:require [plain] [user])) (js/console.log plain/value (user/out))",
        ),
    ]);
    let (_, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 cljc::lcljs\n");
    project.cached("main", &[]).assert_all_hits(4);

    // Adding `lib.cljs` turns `lib.cljc` into the compile-time half.
    project.write(
        "lib.cljc",
        "(ns lib) (defmacro wrap [x] `(str \"cljc:\" ~x))",
    );
    project.write("lib.cljs", "(ns lib) (defn tag [] :from-cljs)");
    let (added_cljs, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 cljc::from-cljs\n");
    assert_eq!(added_cljs.stat("cache.hits"), 1, "{}", added_cljs.stats);
    assert_eq!(
        added_cljs.rows(),
        [
            "lib miss source: source changed",
            "user miss dependencies: dependency lib changed",
            "main miss dependencies: dependency user changed",
        ]
    );
    project.cached("main", &[]).assert_all_hits(4);

    // Adding `lib.lcljs` beside `lib.cljs` + `lib.cljc` replaces the runtime half.
    project.write(
        "lib.lcljs",
        "(ns lib) (defn tag [] #?(:lcljs :from-lcljs :cljs :nope))",
    );
    let (added_lcljs, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 cljc::from-lcljs\n");
    assert_eq!(added_lcljs.stat("cache.hits"), 1, "{}", added_lcljs.stats);
    assert_eq!(
        added_lcljs.rows(),
        [
            "lib miss source: source changed",
            "user miss dependencies: dependency lib changed",
            "main miss dependencies: dependency user changed",
        ]
    );
    project.cached("main", &[]).assert_all_hits(4);

    // Removing `lib.lcljs` returns to `lib.cljs` + `lib.cljc` (hits stored two-file artifacts).
    project.remove("lib.lcljs");
    let (back_cljs, printed) = project.checked("main", &[]);
    assert_eq!(printed, "1 cljc::from-cljs\n");
    back_cljs.assert_all_hits(4);

    // 2. Starting from a fresh cache with a two-file `.lcljs` + `.cljc` namespace,
    // removing `.cljc` must miss (not hit stale two-file artifacts) and then hit.
    let project2 = Project::new(&[
        ("lib.cljc", "(ns lib) (defn extra [] :with-cljc)"),
        (
            "lib.lcljs",
            "(ns lib) (defn value [] #?(:lcljs (extra) :cljs :wrong))",
        ),
        ("plain.cljs", "(ns plain) (def n 7)"),
        (
            "main.cljs",
            "(ns main (:require [lib] [plain])) (js/console.log plain/n (str (lib/value)))",
        ),
    ]);
    let (_, printed) = project2.checked("main", &[]);
    assert_eq!(printed, "7 :with-cljc\n");
    project2.cached("main", &[]).assert_all_hits(3);

    project2.remove("lib.cljc");
    project2.write(
        "lib.lcljs",
        "(ns lib) (defn value [] #?(:lcljs :without-cljc :cljs :wrong))",
    );
    let (removed, printed) = project2.checked("main", &[]);
    assert_eq!(printed, "7 :without-cljc\n");
    assert_eq!(removed.stat("cache.hits"), 1, "{}", removed.stats);
    assert_eq!(
        removed.rows(),
        [
            "lib miss source: source changed",
            "main miss dependencies: dependency lib changed",
        ]
    );
    project2.cached("main", &[]).assert_all_hits(3);

    // 3. Removing a `.cljc` half when the runtime half text is unchanged (fresh cache).
    let project3 = Project::new(&[
        ("lib.cljc", "(ns lib) (js/console.log \"cljc-init\")"),
        ("lib.cljs", "(ns lib) (def value 42)"),
        ("plain.cljs", "(ns plain) (def p 1)"),
        (
            "main.cljs",
            "(ns main (:require [lib] [plain])) (js/console.log plain/p lib/value)",
        ),
    ]);
    let (_, printed) = project3.checked("main", &[]);
    assert_eq!(printed, "cljc-init\n1 42\n");
    project3.cached("main", &[]).assert_all_hits(3);
    project3.remove("lib.cljc");
    let (removed_only_cljc, printed) = project3.checked("main", &[]);
    assert_eq!(printed, "1 42\n");
    assert_eq!(
        removed_only_cljc.stat("cache.hits"),
        1,
        "{}",
        removed_only_cljc.stats
    );
    assert_eq!(
        removed_only_cljc.rows(),
        [
            "lib miss source: source changed",
            "main miss dependencies: dependency lib changed",
        ]
    );
    project3.cached("main", &[]).assert_all_hits(3);

    // 4. Code-split (`release --out-dir`) build with two-file and `.lcljs`
    // namespaces, including a lazy reference inside a `.cljc` half.
    let split = Project::new(&[
        (
            "lazy/panel.cljc",
            "(ns lazy.panel) (defmacro label [s] `(str \"panel:\" ~s))",
        ),
        (
            "lazy/panel.lcljs",
            "(ns lazy.panel) (defn render [] (label #?(:lcljs \"ok\" :cljs \"no\")))",
        ),
        (
            "host.cljc",
            "(ns host (:require [light.lazy :as lazy])) (defn load-panel [] (lazy/loadable lazy.panel/render))",
        ),
        ("host.cljs", "(ns host) (defn loader [] (load-panel))"),
        ("plain.cljs", "(ns plain) (def tag \"p\")"),
        (
            "app.cljs",
            "(ns app (:require [host] [plain])) (-> (.load (host/loader)) (.then (fn [f] (js/console.log plain/tag (f)))))",
        ),
    ]);
    let read_dir_files = |dir: &std::path::Path| -> Vec<(String, String)> {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| {
                let path = entry.unwrap().path();
                (
                    path.file_name().unwrap().to_string_lossy().into_owned(),
                    fs::read_to_string(&path).unwrap(),
                )
            })
            .collect();
        entries.sort();
        entries
    };
    let run_split = |out: &std::path::Path, cached: bool, jobs: &str| -> String {
        let _ = fs::remove_dir_all(out);
        let mut command = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
        command
            .args([
                "release",
                "--entry",
                "app",
                "--optimize",
                "advanced",
                "--jobs",
                jobs,
                "--out-dir",
            ])
            .arg(out)
            .arg("--stats");
        for root in split.roots() {
            command.arg("--source-paths").arg(root);
        }
        if cached {
            command.arg("--cache-dir").arg(split.cache());
        } else {
            command.arg("--no-cache");
        }
        let output = command.output().unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "release failed:\n{stderr}");
        stderr
    };
    let out_cached = split.dir.join("out-cached");
    let out_uncached = split.dir.join("out-uncached");
    for jobs in ["1", "4"] {
        let _ = fs::remove_dir_all(split.cache());
        let uncached_stats = run_split(&out_uncached, false, jobs);
        let _ = uncached_stats;
        let expected_files = read_dir_files(&out_uncached);
        let cold_stats = run_split(&out_cached, true, jobs);
        let cold = Build {
            js: String::new(),
            stats: cold_stats,
        };
        assert_eq!(
            cold.stat("cache.bypasses"),
            0,
            "jobs={jobs}\n{}",
            cold.stats
        );
        assert_eq!(
            read_dir_files(&out_cached),
            expected_files,
            "cold jobs={jobs}"
        );

        let warm_stats = run_split(&out_cached, true, jobs);
        let warm = Build {
            js: String::new(),
            stats: warm_stats,
        };
        warm.assert_all_hits(5);
        assert_eq!(
            read_dir_files(&out_cached),
            expected_files,
            "warm jobs={jobs}"
        );
    }
    // Edit `.cljc` half of the lazy two-file target: only `lazy.panel` misses.
    split.write(
        "lazy/panel.cljc",
        "(ns lazy.panel) (defmacro label [s] `(str \"panel-v2:\" ~s))",
    );
    let _ = run_split(&out_uncached, false, "4");
    let edited_stats = run_split(&out_cached, true, "4");
    let edited = Build {
        js: String::new(),
        stats: edited_stats,
    };
    assert_eq!(edited.stat("cache.hits"), 4, "{}", edited.stats);
    assert_eq!(
        edited.rows(),
        ["lazy.panel miss source: source changed"],
        "{}",
        edited.stats
    );
    assert_eq!(read_dir_files(&out_cached), read_dir_files(&out_uncached));
    let warm_after = Build {
        js: String::new(),
        stats: run_split(&out_cached, true, "4"),
    };
    warm_after.assert_all_hits(5);
}

/// A warm cached build of a two-file + `.lcljs` project produces byte-identical
/// JS, source maps, and `--size-report` to `--no-cache` at `none`, `prepare`,
/// and `advanced` and across `--jobs 1` and `--jobs 4`, preserving Var `:file`
/// metadata for both halves.
#[test]
fn two_file_warm_parity_across_levels_and_jobs() {
    let project = Project::new(&[
        (
            "two.cljc",
            "(ns two)\n(defmacro wrap [x] `(+ 10 ~x))\n(defn cljc-fn [x] (+ x 1))\n",
        ),
        (
            "two.cljs",
            "(ns two)\n(defn rt-fn [x] (wrap (cljc-fn x)))\n",
        ),
        ("alt.cljc", "(ns alt)\n(defn helper [x] (* x 2))\n"),
        (
            "alt.lcljs",
            "(ns alt)\n(defn pick [x] #?(:lcljs (helper x) :cljs 0))\n",
        ),
        (
            "app.cljs",
            "(ns app (:require [two] [alt]))\n\
             (js/console.log (two/rt-fn 5) (alt/pick 7)\n\
               (:file (meta #'two/cljc-fn))\n\
               (:file (meta #'two/rt-fn))\n\
               (:file (meta #'alt/helper))\n\
               (:file (meta #'alt/pick)))\n",
        ),
    ]);
    let strip_size_report = |stderr: &str| -> String {
        stderr
            .split_once("light-cljs-stats 1")
            .map(|(report, _)| report.to_owned())
            .unwrap_or_else(|| panic!("missing stats delimiter in stderr:\n{stderr}"))
    };
    let build_with = |level: &str,
                      jobs: &str,
                      cached: bool,
                      map_path: &std::path::Path|
     -> (String, String, String, String) {
        let _ = fs::remove_file(map_path);
        let mut command = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
        command
            .args([
                "release",
                "--entry",
                "app",
                "--optimize",
                level,
                "--jobs",
                jobs,
                "--size-report",
                "--stats",
                "--source-map",
            ])
            .arg(map_path);
        for root in project.roots() {
            command.arg("--source-paths").arg(root);
        }
        if cached {
            command.arg("--cache-dir").arg(project.cache());
        } else {
            command.arg("--no-cache");
        }
        let output = command.output().unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            output.status.success(),
            "level={level} jobs={jobs} cached={cached} failed:\n{stderr}"
        );
        let js = String::from_utf8(output.stdout).unwrap();
        let map = fs::read_to_string(map_path).unwrap();
        let size_report = strip_size_report(&stderr);
        (js, map, size_report, stderr)
    };

    for level in ["none", "prepare", "advanced"] {
        for jobs in ["1", "4"] {
            let _ = fs::remove_dir_all(project.cache());
            let map_uncached = project.dir.join("out.js.map");
            let map_cached = project.dir.join("out.js.map");
            let (oracle_js, oracle_map, oracle_size, _) =
                build_with(level, jobs, false, &map_uncached);
            let oracle_out = execute(&oracle_js);
            // Verify Var `:file` metadata distinguishes the `.cljc` and runtime halves.
            assert!(
                oracle_out.contains("two.cljc")
                    && oracle_out.contains("two.cljs")
                    && oracle_out.contains("alt.cljc")
                    && oracle_out.contains("alt.lcljs"),
                "level={level} jobs={jobs}: {oracle_out}"
            );

            // Cold cached build populates the cache.
            let (cold_js, cold_map, cold_size, cold_stderr) =
                build_with(level, jobs, true, &map_cached);
            let cold = Build {
                js: cold_js.clone(),
                stats: cold_stderr,
            };
            assert_eq!(
                cold.stat("cache.bypasses"),
                0,
                "level={level} jobs={jobs}\n{}",
                cold.stats
            );
            assert_eq!(
                cold_js, oracle_js,
                "cold JS differs: level={level} jobs={jobs}"
            );
            assert_eq!(
                cold_map, oracle_map,
                "cold map differs: level={level} jobs={jobs}"
            );
            assert_eq!(
                cold_size, oracle_size,
                "cold size-report differs: level={level} jobs={jobs}"
            );

            // Warm cached build hits every namespace and matches `--no-cache` byte-for-byte.
            let (warm_js, warm_map, warm_size, warm_stderr) =
                build_with(level, jobs, true, &map_cached);
            let warm = Build {
                js: warm_js.clone(),
                stats: warm_stderr,
            };
            warm.assert_all_hits(3);
            assert_eq!(
                warm_js, oracle_js,
                "warm JS differs: level={level} jobs={jobs}"
            );
            assert_eq!(
                warm_map, oracle_map,
                "warm map differs: level={level} jobs={jobs}"
            );
            assert_eq!(
                warm_size, oracle_size,
                "warm size-report differs: level={level} jobs={jobs}"
            );
            assert!(
                warm_map.contains("two.cljc")
                    && warm_map.contains("two.cljs")
                    && warm_map.contains("alt.cljc")
                    && warm_map.contains("alt.lcljs"),
                "warm source map missing half paths: level={level} jobs={jobs}\n{warm_map}"
            );
            assert!(
                warm_size.contains("source 3,") || warm_size.contains("source 4,"),
                "warm size-report missing compile-half source attribution: level={level} jobs={jobs}\n{warm_size}"
            );
            assert_eq!(execute(&warm_js), oracle_out, "level={level} jobs={jobs}");
        }
    }
}

/// An artifact written in the cache directory with the previous schema version
/// (`SCHEMA_VERSION - 1`) is rejected as `undecodable`, never misread, and
/// replaced by a fresh artifact that hits on the next build.
#[test]
fn previous_schema_version_artifact_is_rejected_and_rebuilt() {
    let project = Project::new(&[
        ("foo.cljc", "(ns foo) (defn helper [] 41)"),
        ("foo.cljs", "(ns foo) (defn answer [] (inc (helper)))"),
        (
            "app.cljs",
            "(ns app (:require [foo])) (js/console.log (foo/answer))",
        ),
    ]);
    let (_, printed) = project.checked("app", &[]);
    assert_eq!(printed, "42\n");
    project.cached("app", &[]).assert_all_hits(2);

    // Rewrite every object in `v1/objects` to have `SCHEMA_VERSION - 1`, keeping
    // its object hash valid in the index so the rejection comes from the schema
    // version check (`DecodeError::Version`) rather than a content-hash error.
    let prev_version = light_cljs::artifact_codec::SCHEMA_VERSION - 1;
    let objects_dir = project.cache().join("v1/objects");
    let index_dir = project.cache().join("v1/index");
    let mut rewrites = Vec::new();
    for entry in fs::read_dir(&objects_dir).unwrap() {
        let path = entry.unwrap().path();
        let old_name = path.file_name().unwrap().to_string_lossy().into_owned();
        if old_name.starts_with(".tmp") {
            continue;
        }
        let mut bytes = fs::read(&path).unwrap();
        bytes[8..12].copy_from_slice(&prev_version.to_le_bytes());
        let new_hash = light_cljs::sha256::hex(&light_cljs::sha256::digest(&bytes));
        fs::remove_file(&path).unwrap();
        fs::write(objects_dir.join(&new_hash), &bytes).unwrap();
        rewrites.push((old_name, new_hash));
    }
    assert_eq!(rewrites.len(), 2);
    // Patch the old artifact digest bytes inside each index file so the store's
    // content-hash verification passes and `read_manifest_prefix` rejects the
    // previous schema version.
    let hex_to_bytes = |hex: &str| -> [u8; 32] {
        let mut out = [0u8; 32];
        for (slot, at) in out.iter_mut().zip((0..64).step_by(2)) {
            *slot = u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
        }
        out
    };
    for entry in fs::read_dir(&index_dir).unwrap() {
        let path = entry.unwrap().path();
        let mut index_bytes = fs::read(&path).unwrap();
        for (old_hex, new_hex) in &rewrites {
            let old_digest = hex_to_bytes(old_hex);
            let new_digest = hex_to_bytes(new_hex);
            if let Some(pos) = index_bytes
                .windows(32)
                .position(|window| window == old_digest)
            {
                index_bytes[pos..pos + 32].copy_from_slice(&new_digest);
            }
        }
        // Re-seal the index file's trailing 32-byte SHA-256 checksum.
        let body_len = index_bytes.len() - 32;
        let checksum = light_cljs::sha256::digest(&index_bytes[..body_len]);
        index_bytes[body_len..].copy_from_slice(&checksum);
        fs::write(&path, &index_bytes).unwrap();
    }

    let (rebuilt, printed) = project.checked("app", &[]);
    assert_eq!(printed, "42\n");
    assert_eq!(rebuilt.stat("cache.hits"), 0, "{}", rebuilt.stats);
    assert_eq!(rebuilt.stat("cache.misses"), 2, "{}", rebuilt.stats);
    let expected_reason = format!(
        "schema version {prev_version}, this compiler reads {}",
        light_cljs::artifact_codec::SCHEMA_VERSION
    );
    assert_eq!(
        rebuilt.rows(),
        [
            format!("foo miss undecodable: {expected_reason}"),
            format!("app miss undecodable: {expected_reason}"),
        ]
    );
    project.cached("app", &[]).assert_all_hits(2);
}

#[test]
fn added_namespace_between_cached_and_macro_namespace_sees_full_all_ns_and_find_ns() {
    // A single engine worker forces reuse across app.b and app.n whenever
    // the first unit leaves its isolate available.
    let one_worker = ["--jobs", "2", "--macro-memory-limit", "134217728"];
    let cases = [
        (
            "all-ns",
            "(ns app.a) (defmacro m [] (vec (sort (map (comp str ns-name) (all-ns)))))",
            "[[\"app.a\" \"app.b\" \"cljs.core\" \"cljs.user\"] [\"app.a\" \"app.b\" \"app.n\" \"cljs.core\" \"cljs.user\"] 1]\n",
            "[[\"app.a\" \"app.b\" \"cljs.core\" \"cljs.user\"] [\"app.a\" \"app.n\" \"cljs.core\" \"cljs.user\"] 1]\n",
        ),
        (
            "find-ns",
            "(ns app.a) (defmacro m [] (boolean (find-ns (quote app.b))))",
            "[true true 1]\n",
            "[true false 1]\n",
        ),
    ];
    for (name, app_a, expected_after, expected_worker) in cases {
        for opts in [
            &["--jobs", "1"][..],
            &one_worker[..],
            &["--jobs", "4"][..],
            &[][..],
        ] {
            let project = Project::new(&[
                ("app/a.cljs", app_a),
                ("app/b.cljs", "(ns app.b (:require [app.a :as a])) (defn g [] (a/m))"),
                ("app/n.cljs", "(ns app.n (:require [app.a :as a])) (defn g [] (a/m))"),
                (
                    "app/z.cljs",
                    "(ns app.z (:require [light.build])) (defmacro rr [] 1) (defn h [] (rr))",
                ),
                (
                    "app/core.cljs",
                    "(ns app.core (:require [app.b :as b] [app.z :as z])) (js/console.log (pr-str [(b/g) (z/h)]))",
                ),
            ])
            .without_bbp_assist();
            let (_warm, _) = project.checked("app.core", opts);
            project.write(
                "app/core.cljs",
                "(ns app.core (:require [app.b :as b] [app.n :as n] [app.z :as z])) (js/console.log (pr-str [(b/g) (n/g) (z/h)]))",
            );
            let (_inc1, printed1) = project.checked("app.core", opts);
            let (_inc2, printed2) = project.checked("app.core", opts);
            // At --jobs 1, app.b's deferred unit runs on the coordinator, so
            // app.b must be present in the registry seen by app.n. At --jobs 4
            // (and default CLI when worker isolates are active), app.b's unit
            // runs on a worker isolate with its own registry, so both cached
            // and --no-cache omit it (light-cljs-1004 / 1005).
            if opts == one_worker {
                assert_eq!(printed1, expected_worker, "{name} opts={opts:?} inc1");
                assert_eq!(printed2, expected_worker, "{name} opts={opts:?} inc2");
            } else if opts == ["--jobs", "1"] {
                assert_eq!(printed1, expected_after, "{name} opts={opts:?} inc1");
                assert_eq!(printed2, expected_after, "{name} opts={opts:?} inc2");
            }
        }
    }
}
