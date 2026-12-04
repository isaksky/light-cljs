//! A build from `light-cljs.edn` is the build of its equivalent flags
//! (docs/build-configuration.md, "Cache keys and fingerprints"): for every
//! row of "Flags and keys" that `compile` or `release` reads, the two write
//! the same bytes and share the same cache artifacts, so whichever runs second
//! reports every namespace a hit. Environment values enter the keys exactly as
//! the literals in their place would, and nothing else in the file does. The
//! last test is the Phase 1 exit criterion on examples/features.
//!
//! Each test runs the binary in a temporary copy of
//! tests/fixtures/build-configuration/commands (whose `light-cljs.edn` it
//! replaces) or of examples/features, with the working directory and the
//! environment set explicitly.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use crate::commands::{copy, tree};

const FEATURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/features");
const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/build-configuration/commands"
);

/// Variables the tests set; each run removes them all first, and `LIGHT_CLJS`.
const VARIABLES: [&str; 4] = ["LIGHT_CLJS", "APP_FLAVOR", "APP_LABEL", "APP_UNREAD"];

/// What `--stats` says the persistent cache did.
#[derive(Debug, PartialEq)]
struct Cache {
    namespaces: usize,
    hits: usize,
    misses: usize,
    published: usize,
    /// The `[cache-misses-and-bypasses]` rows.
    rows: Vec<String>,
}

impl Cache {
    /// Every namespace was served from the cache: no miss and no bypass.
    fn all_hits(&self) -> bool {
        self.misses == 0 && self.rows.is_empty() && self.hits == self.namespaces && self.hits > 0
    }

    /// Every namespace but those `stored` bypassed was served from the
    /// cache, and those bypass again with the same rows.
    fn hits_all_but_bypasses_of(&self, stored: &Cache) -> bool {
        let bypasses: Vec<&String> = stored
            .rows
            .iter()
            .filter(|row| row.contains(" bypass "))
            .collect();
        self.misses == 0
            && self.rows.iter().collect::<Vec<_>>() == bypasses
            && self.hits + bypasses.len() == self.namespaces
            && self.hits > 0
    }
}

/// The cache lines of `--stats` in `stderr`, or `None` without a cache.
fn cache(stderr: &str) -> Option<Cache> {
    let value = |name: &str| {
        stderr.lines().find_map(|line| {
            line.strip_prefix(name)
                .and_then(|rest| rest.strip_prefix(' '))
                .map(|number| number.parse::<usize>().unwrap())
        })
    };
    let rows = stderr
        .lines()
        .skip_while(|line| *line != "[cache-misses-and-bypasses]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .map(str::to_owned)
        .collect();
    Some(Cache {
        namespaces: value("namespaces").unwrap(),
        hits: value("cache.hits")?,
        misses: value("cache.misses").unwrap(),
        published: value("cache.published").unwrap(),
        rows,
    })
}

/// Run `light-cljs ARGS` in `dir` with exactly `env` of [`VARIABLES`] set,
/// after removing `out/`, which must succeed. Returns stderr's cache lines.
fn run(project: &Path, dir: &Path, args: &[String], env: &[(&str, &str)]) -> Option<Cache> {
    let _ = fs::remove_dir_all(project.join("out"));
    let mut command = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
    command.args(args).current_dir(dir);
    for name in VARIABLES {
        command.env_remove(name);
    }
    command.envs(env.iter().copied());
    let output = command.output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        output.status.success(),
        "{args:?} in {}: {stderr}",
        dir.display()
    );
    cache(&stderr)
}

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}

/// A build of the fixture, written once as a file and once as its flags.
struct Case {
    command: &'static str,
    entry: &'static str,
    /// `:source-paths`, and as many `--source-paths`.
    paths: &'static [&'static str],
    /// More top-level keys, and more keys of build `:app`.
    top: &'static str,
    build: &'static str,
    /// The flags of `top` and `build`, `{project}` standing for the project
    /// directory. They name the store when they name a cache.
    flags: &'static [&'static str],
}

impl Case {
    const fn new(command: &'static str, entry: &'static str) -> Self {
        Self {
            command,
            entry,
            paths: &["src"],
            top: "",
            build: "",
            flags: &[],
        }
    }

    const fn paths(mut self, paths: &'static [&'static str]) -> Self {
        self.paths = paths;
        self
    }

    const fn keys(
        mut self,
        top: &'static str,
        build: &'static str,
        flags: &'static [&'static str],
    ) -> Self {
        self.top = top;
        self.build = build;
        self.flags = flags;
        self
    }

    fn file(&self) -> String {
        let paths = self
            .paths
            .iter()
            .map(|path| format!("{path:?}"))
            .collect::<Vec<_>>()
            .join(" ");
        format!(
            ";; Written by tests/config_file/equivalence.rs.\n\
             {{:source-paths [{paths}]\n \
             {top}\n \
             :builds\n \
             {{:app {{:target :esm\n        \
             :output-dir \"out/app\"\n        \
             :modules {{:main {{:entries [{entry}]}}}}\n        \
             {build}}}}}}}\n",
            top = self.top,
            entry = self.entry,
            build = self.build,
        )
    }

    /// The flag-defined command line equivalent to the file's build: `compile
    /// --entry ... --out-dir` for dev builds, `release --entry ... --out-dir`
    /// for release builds (adding `--no-elide-asserts` when the build says
    /// `:elide-asserts false`), with every path joined against the project
    /// directory.
    fn flag_args(&self, project: &Path) -> Vec<String> {
        let at = |path: &str| project.join(path).to_str().unwrap().to_owned();
        let given = |flag: &str| self.flags.contains(&flag);
        let mut args = vec![self.command.to_owned()];
        if self.command == "release"
            && !given("--elide-asserts")
            && !given("--no-elide-asserts")
            && self.build.contains(":elide-asserts false")
        {
            args.push("--no-elide-asserts".into());
        }
        args.extend(strings(&["--entry", self.entry]));
        for path in self.paths {
            args.extend(["--source-paths".into(), at(path)]);
        }
        args.extend(["--out-dir".into(), at("out/app")]);
        if !given("--cache-dir") && !given("--no-cache") {
            args.extend(["--cache-dir".into(), at(".light-cljs/cache")]);
        }
        let project = project.to_str().unwrap();
        args.extend(
            self.flags
                .iter()
                .map(|flag| flag.replace("{project}", project)),
        );
        args.push("--stats".into());
        args
    }

    /// Run the file's build and the flags' in both orders, each order with an
    /// empty store: all four write the same bytes, and the second of each
    /// order hits every namespace the first stored.
    fn check(&self) {
        let (_dir, project) = copy("config-equivalence", FIXTURE);
        fs::write(project.join("light-cljs.edn"), self.file()).unwrap();
        let file = strings(&[self.command, "app", "--stats"]);
        let flags = self.flag_args(&project);
        let label = format!("{} {}: {:?}", self.command, self.build, self.flags);
        let mut outputs = Vec::new();
        for (first, second) in [(&file, &flags), (&flags, &file)] {
            for store in [".light-cljs", "state"] {
                let _ = fs::remove_dir_all(project.join(store));
            }
            let stored = run(&project, &project, first, &[]);
            outputs.push(without_identity(tree(&project.join("out/app"))));
            let served = run(&project, &project, second, &[]);
            outputs.push(without_identity(tree(&project.join("out/app"))));
            match (&stored, &served) {
                (Some(stored), Some(served)) => {
                    assert!(stored.published > 0, "{label}: {stored:?}");
                    assert!(
                        served.hits_all_but_bypasses_of(stored),
                        "{label}, {second:?} second: {served:?}"
                    );
                    // Only the blocker case bypasses.
                    assert_eq!(
                        stored.rows.iter().any(|row| row.contains(" bypass ")),
                        self.top.contains(":cache-blockers"),
                        "{label}: {stored:?}"
                    );
                    assert_eq!(served.hits, stored.published, "{label}");
                }
                // `:cache-level :off` and `--no-cache`: nothing is stored.
                (None, None) => {
                    assert!(!project.join(".light-cljs").exists(), "{label}");
                }
                _ => panic!("{label}: one of the two has a cache: {stored:?} {served:?}"),
            }
        }
        assert!(!outputs[0].is_empty(), "{label}");
        for output in &outputs[1..] {
            assert!(*output == outputs[0], "{label}: the outputs differ");
        }
    }
}

/// `files` with a dev build's key and registered identity, as its
/// `runtime.js` writes them, written back as their placeholders in every
/// file: a build of light-cljs.edn has its build id with its entry as its
/// identity, which its flags do not name, and so another key
/// (docs/value-layout.md, section 1), and is otherwise byte for byte what
/// its flags write.
fn without_identity(files: Vec<(PathBuf, Vec<u8>)>) -> Vec<(PathBuf, Vec<u8>)> {
    let key = files
        .iter()
        .find(|(path, _)| path.file_name() == Some("runtime.js".as_ref()))
        .and_then(|(_, bytes)| {
            light_cljs::runtime_key::RuntimeKey::written(std::str::from_utf8(bytes).ok()?)
        });
    let Some(key) = key else {
        return files;
    };
    files
        .into_iter()
        .map(|(path, bytes)| match String::from_utf8(bytes) {
            Ok(text) => (path, key.unapply(&text).into_bytes()),
            Err(error) => (path, error.into_bytes()),
        })
        .collect()
}

/// The rows `compile` and `release` both read.
const BOTH: &[Case] = &[
    // --entry, --out-dir and the default store are in every case.
    Case::new("", "app.main"),
    Case::new("", "app.main").paths(&["alt"]),
    // Two roots, of which app.other resolves in the second.
    Case::new("", "app.other").paths(&["alt", "src"]),
    Case::new("", "app.other").keys(
        "",
        ":compiler-options {:elide-asserts true}",
        &["--elide-asserts"],
    ),
    Case::new("", "app.main").keys(
        "",
        ":compiler-options {:macro-expansions 5000}",
        &["--macro-expansions", "5000"],
    ),
    Case::new("", "app.main").keys(
        "",
        ":compiler-options {:macro-nodes 200000}",
        &["--macro-nodes", "200000"],
    ),
    Case::new("", "app.main").keys(
        "",
        ":compiler-options {:macro-timeout-ms 20000}",
        &["--macro-timeout-ms", "20000"],
    ),
    Case::new("", "app.main").keys(
        "",
        ":compiler-options {:macro-memory-limit 134217728}",
        &["--macro-memory-limit", "134217728"],
    ),
    Case::new("", "app.main").keys(
        "",
        ":compiler-options {:macro-poll-budget 2000000}",
        &["--macro-poll-budget", "2000000"],
    ),
    // The map's canonical text does not depend on the order keys are given.
    Case::new("", "app.main").keys(
        "",
        ":config {:app/flavor :file :app/size [1 \"two\" {:three 3.5}]}",
        &[
            "--config",
            "app/size=[1 \"two\" {:three 3.5}]",
            "--config",
            "app/flavor=:file",
        ],
    ),
    Case::new("", "app.main").keys(":compile-threads 2", "", &["--jobs", "2"]),
    Case::new("", "app.main").keys(
        ":cache-root \"state\"",
        "",
        &["--cache-dir", "{project}/state/cache"],
    ),
    Case::new("", "app.main").keys("", ":build-options {:cache-level :off}", &["--no-cache"]),
    Case::new("", "app.main").keys(
        ":cache-blockers #{app.macros}",
        ":build-options {:cache-blockers #{app.util}}",
        &[
            "--cache-blocker",
            "app.macros",
            "--cache-blocker",
            "app.util",
        ],
    ),
];

/// The rows only `release` reads.
const RELEASE: &[Case] = &[
    Case::new("release", "app.other").keys(
        "",
        ":compiler-options {:optimizations :none}",
        &["--optimize", "none"],
    ),
    Case::new("release", "app.other").keys(
        "",
        ":compiler-options {:optimizations :prepare}",
        &["--optimize", "prepare"],
    ),
    Case::new("release", "app.other").keys(
        "",
        ":compiler-options {:optimizations :advanced}",
        &["--optimize", "advanced"],
    ),
    Case::new("release", "app.other").keys(
        "",
        ":release {:closure-defines {app.other/label \"label-file\"}}",
        &["--define", "app.other/label=label-file"],
    ),
    Case::new("release", "app.other").keys(
        "",
        ":release {:compiler-options {:closure-defines {app.other/label \"label-options\"}}}",
        &["--define", "app.other/label=label-options"],
    ),
    Case::new("release", "app.other").keys(
        "",
        ":compiler-options {:pseudo-names true}",
        &["--pseudo-names"],
    ),
    // Release elides asserts by default; shadow-cljs's `false` keeps them,
    // which is `compile --entry` without `--elide-asserts`.
    Case::new("release", "app.other").keys(
        "",
        ":release {:compiler-options {:elide-asserts false}}",
        &[],
    ),
    Case::new("release", "app.other").keys(
        "",
        ":release {:compiler-options {:checked-arrays :warn}}",
        &["--checked-arrays-warn"],
    ),
    Case::new("release", "app.other").keys(
        "",
        ":release {:compiler-options {:checked-arrays :error}}",
        &["--checked-arrays-error"],
    ),
    // Without warnings, app.broken's undeclared Var is an error.
    Case::new("release", "app.broken").keys(
        "",
        ":compiler-options {:cljs-warnings true}",
        &["--warnings"],
    ),
];

fn check_both(command: &'static str, cases: &[Case]) {
    for case in cases {
        Case { command, ..*case }.check();
    }
}

#[test]
fn compile_rows_equal_their_flags() {
    check_both("compile", BOTH);
}

#[test]
fn release_rows_of_both_modes_equal_their_flags() {
    check_both("release", BOTH);
}

#[test]
fn release_only_rows_equal_their_flags() {
    for case in RELEASE {
        case.check();
    }
}

/// The fixture with build `:app` of app.main and `config` as its `:config`,
/// and a second build, `:other`.
fn config_file(config: &str) -> String {
    format!(
        "{{:source-paths [\"src\"]\n \
         :builds\n \
         {{:app {{:target :esm\n        \
         :output-dir \"out/app\"\n        \
         :modules {{:main {{:entries [app.main]}}}}\n        \
         :config {{:app/flavor {config} :app/size 1}}}}\n  \
         :other {{:target :esm\n          \
         :output-dir \"out/other\"\n          \
         :modules {{:main {{:entries [app.other]}}}}}}}}}}\n"
    )
}

/// The `[cache-misses-and-bypasses]` rows when every namespace of
/// `release app` misses with `reason`.
fn misses(reason: &str) -> Vec<String> {
    ["light.build", "app.macros", "app.util", "app.main"]
        .map(|name| format!("{name} miss {reason}"))
        .to_vec()
}

/// A `:config` value from `#light-cljs/env` enters the key as the value it
/// resolves to, and the variable's name, and every variable the file does
/// not read, enter nothing.
#[test]
fn environment_values_enter_the_key_as_their_values() {
    let (_dir, project) = copy("config-equivalence-env", FIXTURE);
    let release = |config: &str, env: &[(&str, &str)]| {
        fs::write(project.join("light-cljs.edn"), config_file(config)).unwrap();
        let cache = run(
            &project,
            &project,
            &strings(&["release", "app", "--stats"]),
            env,
        )
        .unwrap();
        (cache, tree(&project.join("out/app")))
    };
    let keyword = "#light-cljs/env [\"APP_FLAVOR\" :as :keyword]";
    let dev = [("APP_FLAVOR", "dev")];

    let (stored, output) = release(keyword, &dev);
    assert_eq!(
        stored.rows,
        misses("no-artifact: no artifact was published")
    );
    // The literal it resolves to, and the flag, hit what it stored.
    let (literal, same) = release(":dev", &dev);
    assert!(literal.all_hits(), "{literal:?}");
    assert!(same == output);
    let flags = run(
        &project,
        &project,
        &strings(&[
            "release",
            "--optimize",
            "advanced",
            "--elide-asserts",
            "--no-load-tests",
            "--entry",
            "app.main",
            "--source-paths",
            project.join("src").to_str().unwrap(),
            "--out-dir",
            project.join("out/app").to_str().unwrap(),
            "--cache-dir",
            project.join(".light-cljs/cache").to_str().unwrap(),
            "--config",
            "app/flavor=:dev",
            "--config",
            "app/size=1",
            "--stats",
        ]),
        &[],
    )
    .unwrap();
    assert!(flags.all_hits(), "{flags:?}");
    assert!(tree(&project.join("out/app")) == output);

    // The string form gives the string "dev", a different value.
    let (string, text) = release("#light-cljs/env \"APP_FLAVOR\"", &dev);
    assert_eq!(string.rows, misses("config: config changed"));
    assert!(text != output);

    // A changed variable misses; a variable the file does not read does not.
    let (changed, prod) = release(keyword, &[("APP_FLAVOR", "prod")]);
    assert_eq!(changed.rows, misses("config: config changed"));
    assert!(prod != output);
    let (unread, same) = release(keyword, &[("APP_FLAVOR", "prod"), ("APP_UNREAD", "x")]);
    assert!(unread.all_hits(), "{unread:?}");
    assert!(same == prod);
    let (back, same) = release(keyword, &[("APP_FLAVOR", "dev"), ("APP_UNREAD", "y")]);
    assert!(back.all_hits(), "{back:?}");
    assert!(same == output);
}

/// A `:closure-defines` value from the environment changes the output and
/// no front-end key.
#[test]
fn an_environment_define_changes_no_front_end_key() {
    let (_dir, project) = copy("config-equivalence-define", FIXTURE);
    fs::write(
        project.join("light-cljs.edn"),
        "{:source-paths [\"src\"]\n \
         :builds\n \
         {:other {:target :esm\n          \
         :output-dir \"out/other\"\n          \
         :modules {:main {:entries [app.other]}}\n          \
         :release {:closure-defines {app.other/label #light-cljs/env \"APP_LABEL\"}}}}}\n",
    )
    .unwrap();
    let release = |label: &str| {
        let args = strings(&["release", "other", "--stats"]);
        let cache = run(&project, &project, &args, &[("APP_LABEL", label)]).unwrap();
        let output = tree(&project.join("out/other"));
        let text = String::from_utf8(output.iter().flat_map(|(_, bytes)| bytes.clone()).collect())
            .unwrap();
        assert!(text.contains(label), "{label}: {text}");
        (cache, output)
    };
    let (stored, first) = release("label-first");
    assert!(stored.published > 0 && stored.hits == 0, "{stored:?}");
    let (served, second) = release("label-second");
    assert!(served.all_hits(), "{served:?}");
    assert_eq!(served.hits, stored.published);
    assert!(first != second);
}

/// `release` from a subdirectory of the project hits every artifact the
/// same `release` from the project directory stored, and writes the same
/// bytes.
#[test]
fn a_release_from_a_subdirectory_hits_the_project_directorys_artifacts() {
    let (_dir, project) = copy("config-equivalence-subdirectory", FIXTURE);
    fs::write(project.join("light-cljs.edn"), config_file(":file")).unwrap();
    let args = strings(&["release", "app", "--stats"]);
    let stored = run(&project, &project, &args, &[]).unwrap();
    let output = tree(&project.join("out/app"));
    assert_eq!(
        stored.rows,
        misses("no-artifact: no artifact was published")
    );
    for dir in ["src", "src/app"] {
        let served = run(&project, &project.join(dir), &args, &[]).unwrap();
        assert!(served.all_hits(), "{dir}: {served:?}");
        assert_eq!(served.hits, stored.published, "{dir}");
        assert!(tree(&project.join("out/app")) == output, "{dir}");
    }
    assert!(!project.join("src/.light-cljs").exists());
    assert!(!project.join("src/out").exists());
}

/// Editing a comment, another build's section, settings `release` does not
/// read, or the build's `:output-dir` changes no front-end key.
#[test]
fn edits_that_change_no_compiler_input_hit_every_namespace() {
    let (_dir, project) = copy("config-equivalence-edits", FIXTURE);
    let original = config_file(":file");
    let release = |text: &str, out: &str| {
        fs::write(project.join("light-cljs.edn"), text).unwrap();
        let args = strings(&["release", "app", "--stats"]);
        let cache = run(&project, &project, &args, &[]).unwrap();
        (cache, tree(&project.join(out)))
    };
    let (stored, output) = release(&original, "out/app");
    assert!(stored.published > 0 && stored.hits == 0, "{stored:?}");
    let edit = |from: &str, to: &str| {
        assert!(original.contains(from), "{from}");
        original.replacen(from, to, 1)
    };
    for (label, text, out) in [
        (
            "a comment",
            format!(";; A comment, then another.\n{}\n;; The end.\n", original),
            "out/app",
        ),
        (
            "another build's section",
            edit(
                "[app.other]}}",
                "[app.other]}}\n          :config {:app/flavor :other}\n          \
                 :compiler-options {:elide-asserts true}",
            ),
            "out/app",
        ),
        (
            ":http, :nrepl, :fs-watch and :devtools",
            edit(
                " :builds\n",
                " :http {:port 9631}\n :nrepl {:port 0}\n :fs-watch {:loop-wait 50}\n :builds\n",
            )
            .replacen(
                ":app/size 1}",
                ":app/size 1}\n        :devtools {:reload-strategy :full}",
                1,
            ),
            "out/app",
        ),
        (
            ":output-dir",
            edit("\"out/app\"", "\"out/moved/app\""),
            "out/moved/app",
        ),
    ] {
        let (served, same) = release(&text, out);
        assert!(served.all_hits(), "{label}: {served:?}");
        assert_eq!(served.hits, stored.published, "{label}");
        assert!(same == output, "{label}: the outputs differ");
    }
}

/// The Phase 1 exit criterion: in a copy of examples/features,
/// `light-cljs release features` writes the same files, byte for byte, as
/// the equivalent flags run in the same directory with the same (default)
/// cache, and the second of the two runs is all hits, in either order.
#[test]
fn release_features_equals_its_flags() {
    let (_dir, project) = copy("config-equivalence-features", FEATURES);
    let release = strings(&["release", "features", "--stats"]);
    let flags = strings(&[
        "release",
        "--optimize",
        "advanced",
        "--elide-asserts",
        "--no-load-tests",
        "--entry",
        "app.main",
        "--source-paths",
        ".",
        "--out-dir",
        "out/release",
        "--stats",
    ]);
    let mut outputs: Vec<Vec<(PathBuf, Vec<u8>)>> = Vec::new();
    for (first, second) in [(&release, &flags), (&flags, &release)] {
        let _ = fs::remove_dir_all(project.join(".light-cljs"));
        let stored = run(&project, &project, first, &[]).unwrap();
        outputs.push(tree(&project.join("out/release")));
        assert_eq!(stored.hits, 0, "{first:?}: {stored:?}");
        assert_eq!(stored.published, stored.namespaces, "{first:?}: {stored:?}");
        let served = run(&project, &project, second, &[]).unwrap();
        outputs.push(tree(&project.join("out/release")));
        assert!(served.all_hits(), "{second:?} second: {served:?}");
        assert_eq!(served.hits, stored.published, "{second:?}");
    }
    assert_eq!(
        outputs[0]
            .iter()
            .map(|(path, _)| path.to_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "app.editor+app.reports.js",
            "app.editor.js",
            "app.main.js",
            "app.reports.js",
            "chunks.json"
        ]
    );
    for output in &outputs[1..] {
        assert!(*output == outputs[0], "the outputs differ");
    }
}

/// Flag-defined `compile --entry` and `release --entry` (no build id, no
/// `light-cljs.edn`) produce consistent output across stdout, `--esm`,
/// `--out-dir` (dev and chunked), `--optimize`, `--define`, `--warnings`,
/// `--checked-arrays-*`, `--no-elide-asserts`, and `--load-tests`.
#[test]
fn flag_defined_compile_and_release_modes_and_checked_arrays() {
    let (_dir, project) = copy("flag-defined-equivalence", FIXTURE);
    fs::remove_file(project.join("light-cljs.edn")).unwrap();

    let run_out = |args: &[&str]| -> Vec<u8> {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .current_dir(&project)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    };

    // Single-file stdout equivalences between `compile` and `release` when
    // defaults are aligned.
    let stdout_cases: &[(&str, &[&str], &[&str])] = &[
        (
            "stdout dev defaults",
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--no-cache",
            ],
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--optimize",
                "prepare",
                "--no-elide-asserts",
                "--load-tests",
                "--no-cache",
            ],
        ),
        (
            "stdout --esm",
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--esm",
                "--no-cache",
            ],
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--optimize",
                "prepare",
                "--no-elide-asserts",
                "--load-tests",
                "--esm",
                "--no-cache",
            ],
        ),
        (
            "stdout compile --optimize advanced",
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--optimize",
                "advanced",
                "--no-cache",
            ],
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--optimize",
                "advanced",
                "--no-elide-asserts",
                "--load-tests",
                "--no-cache",
            ],
        ),
        (
            "stdout release defaults",
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--no-cache",
            ],
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--optimize",
                "advanced",
                "--elide-asserts",
                "--no-load-tests",
                "--no-cache",
            ],
        ),
        (
            "stdout release --esm --source-map-inline",
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--esm",
                "--source-map-inline",
                "--no-cache",
            ],
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--optimize",
                "advanced",
                "--elide-asserts",
                "--no-load-tests",
                "--esm",
                "--source-map-inline",
                "--no-cache",
            ],
        ),
        (
            "stdout compile --warnings --checked-arrays-warn",
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--warnings",
                "--checked-arrays-warn",
                "--no-cache",
            ],
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--optimize",
                "prepare",
                "--no-elide-asserts",
                "--load-tests",
                "--warnings",
                "--checked-arrays-warn",
                "--no-cache",
            ],
        ),
    ];
    for (label, lhs_args, rhs_args) in stdout_cases {
        let lhs_bytes = run_out(lhs_args);
        let rhs_bytes = run_out(rhs_args);
        assert!(
            !lhs_bytes.is_empty() && lhs_bytes == rhs_bytes,
            "{label}: output differed ({} vs {} bytes)",
            lhs_bytes.len(),
            rhs_bytes.len()
        );
    }

    // Directory (`--out-dir`) equivalences: whole output trees compared byte
    // for byte.
    let dir_cases: &[(&str, &[&str], &[&str])] = &[
        (
            "chunked release defaults",
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--out-dir",
                "out/lhs",
                "--no-cache",
            ],
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--optimize",
                "advanced",
                "--elide-asserts",
                "--no-load-tests",
                "--out-dir",
                "out/rhs",
                "--no-cache",
            ],
        ),
        (
            "chunked release with define, pseudo-names, runtime-key, config",
            &[
                "release",
                "--entry",
                "app.other",
                "--source-paths",
                "src",
                "--out-dir",
                "out/lhs",
                "--define",
                "app.other/label=hi",
                "--pseudo-names",
                "--runtime-key",
                "k1",
                "--config",
                "app/flavor=:dev",
                "--no-cache",
            ],
            &[
                "release",
                "--entry",
                "app.other",
                "--source-paths",
                "src",
                "--out-dir",
                "out/rhs",
                "--optimize",
                "advanced",
                "--elide-asserts",
                "--no-load-tests",
                "--define",
                "app.other/label=hi",
                "--pseudo-names",
                "--runtime-key",
                "k1",
                "--config",
                "app/flavor=:dev",
                "--no-cache",
            ],
        ),
    ];
    for (label, lhs_args, rhs_args) in dir_cases {
        let _ = fs::remove_dir_all(project.join("out"));
        run_out(lhs_args);
        run_out(rhs_args);
        let lhs_tree = tree(&project.join("out/lhs"));
        let rhs_tree = tree(&project.join("out/rhs"));
        assert!(
            !lhs_tree.is_empty() && lhs_tree == rhs_tree,
            "{label}: directory outputs differed"
        );
    }

    // Undoing release defaults produces a different chunked tree than default
    // release (prepare + asserts kept + tests loaded).
    let _ = fs::remove_dir_all(project.join("out"));
    run_out(&[
        "release",
        "--entry",
        "app.main",
        "--source-paths",
        "src",
        "--out-dir",
        "out/default",
        "--no-cache",
    ]);
    run_out(&[
        "release",
        "--entry",
        "app.main",
        "--source-paths",
        "src",
        "--out-dir",
        "out/undone",
        "--optimize",
        "prepare",
        "--no-elide-asserts",
        "--load-tests",
        "--no-cache",
    ]);
    let default_tree = tree(&project.join("out/default"));
    let undone_tree = tree(&project.join("out/undone"));
    assert!(
        project.join("out/undone/chunks.json").is_file() && undone_tree != default_tree,
        "chunked release with undone defaults matched default release"
    );

    // Flag-defined dev `compile --entry ... --out-dir` matches `compile app`
    // from a `light-cljs.edn` with the same entry, paths and output directory
    // (modulo the dev key identity).
    let (_dev_dir, dev_project) = copy("flag-defined-dev-equivalence", FIXTURE);
    fs::write(
        dev_project.join("light-cljs.edn"),
        "{:source-paths [\"src\"]\n \
         :builds\n \
         {:app {:target :esm\n        \
         :output-dir \"out/cfg\"\n        \
         :modules {:main {:entries [app.main]}}}}}\n",
    )
    .unwrap();
    for args in [
        &["compile", "app", "--no-cache"][..],
        &[
            "compile",
            "--entry",
            "app.main",
            "--source-paths",
            "src",
            "--out-dir",
            "out/flags",
            "--no-cache",
        ][..],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .current_dir(&dev_project)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let cfg_tree = without_identity(tree(&dev_project.join("out/cfg")));
    let flags_tree = without_identity(tree(&dev_project.join("out/flags")));
    assert!(
        !cfg_tree.is_empty() && cfg_tree == flags_tree,
        "flag-defined dev compile differed from light-cljs.edn compile"
    );

    // Dev `compile --entry ... --out-dir` honours both `--checked-arrays-warn`
    // and `--checked-arrays-error`: stderr warnings fire, and output trees
    // differ from unchecked and from each other.
    fs::write(
        project.join("src/app/unchecked_arr.cljs"),
        "(ns app.unchecked-arr)\n(defn read-first [a] (aget a 0))\n(def bad (aget 1 0))\n",
    )
    .unwrap();
    let run_checked = |args: &[&str]| -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .current_dir(&project)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stderr).unwrap()
    };
    let _ = fs::remove_dir_all(project.join("out"));
    let plain_stderr = run_checked(&[
        "compile",
        "--entry",
        "app.unchecked-arr",
        "--source-paths",
        "src",
        "--out-dir",
        "out/plain",
        "--no-cache",
    ]);
    assert!(
        !plain_stderr.contains("[invalid-array-access]"),
        "unchecked build unexpectedly warned: {plain_stderr}"
    );
    let plain_tree = tree(&project.join("out/plain"));

    let mut checked_trees = Vec::new();
    for flag in ["--checked-arrays-warn", "--checked-arrays-error"] {
        let _ = fs::remove_dir_all(project.join("out/new"));
        let new_stderr = run_checked(&[
            "compile",
            "--entry",
            "app.unchecked-arr",
            "--source-paths",
            "src",
            "--out-dir",
            "out/new",
            flag,
            "--no-cache",
        ]);
        assert!(
            new_stderr.contains("[invalid-array-access]"),
            "{flag}: expected [invalid-array-access] warning in {new_stderr:?}"
        );
        let new_tree = tree(&project.join("out/new"));
        assert!(
            new_tree != plain_tree,
            "{flag}: output matched unchecked build"
        );
        checked_trees.push(new_tree);
    }
    assert!(
        checked_trees[0] != checked_trees[1],
        "--checked-arrays-warn and --checked-arrays-error produced identical output"
    );
}

/// `release --entry ...` and `compile --entry ...` run in a directory
/// containing `light-cljs.edn` (valid or malformed) do not read it.
#[test]
fn flag_defined_builds_do_not_read_light_cljs_edn() {
    let (_dir, project) = copy("flag-defined-no-config-read", FIXTURE);
    // Baseline with no light-cljs.edn.
    fs::remove_file(project.join("light-cljs.edn")).unwrap();
    let run_stdout = |args: &[&str]| -> Vec<u8> {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .current_dir(&project)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    };
    let release_args = [
        "release",
        "--entry",
        "app.main",
        "--source-paths",
        "src",
        "--no-cache",
    ];
    let compile_args = [
        "compile",
        "--entry",
        "app.main",
        "--source-paths",
        "src",
        "--no-cache",
    ];
    let expected_release = run_stdout(&release_args);
    let expected_compile = run_stdout(&compile_args);

    // Malformed light-cljs.edn in the working directory must be ignored.
    fs::write(project.join("light-cljs.edn"), "{:broken [unclosed").unwrap();
    assert!(run_stdout(&release_args) == expected_release);
    assert!(run_stdout(&compile_args) == expected_compile);

    // Valid light-cljs.edn with conflicting :config must also be ignored.
    fs::write(
        project.join("light-cljs.edn"),
        config_file(":from-config-file"),
    )
    .unwrap();
    assert!(run_stdout(&release_args) == expected_release);
    assert!(run_stdout(&compile_args) == expected_compile);
}

/// `--no-elide-asserts` keeps assertions in `release` (both flag-defined and
/// config-file builds), and the last of `--elide-asserts` and
/// `--no-elide-asserts` wins.
#[test]
fn no_elide_asserts_undoes_release_default() {
    let (_dir, project) = copy("flag-defined-no-elide-asserts", FIXTURE);
    fs::write(
        project.join("src/app/check.cljs"),
        "(ns app.check)\n(defn run [x] (assert x \"boom-sentinel\") x)\n(run true)\n",
    )
    .unwrap();

    let run_str = |args: &[&str]| -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .current_dir(&project)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };

    let elided = run_str(&[
        "release",
        "--entry",
        "app.check",
        "--source-paths",
        "src",
        "--no-cache",
    ]);
    assert!(
        !elided.contains("boom-sentinel"),
        "release default should elide asserts"
    );

    let kept = run_str(&[
        "release",
        "--entry",
        "app.check",
        "--source-paths",
        "src",
        "--no-elide-asserts",
        "--no-cache",
    ]);
    assert!(
        kept.contains("boom-sentinel"),
        "--no-elide-asserts should keep asserts in release"
    );

    let last_elide = run_str(&[
        "release",
        "--entry",
        "app.check",
        "--source-paths",
        "src",
        "--no-elide-asserts",
        "--elide-asserts",
        "--no-cache",
    ]);
    assert!(!last_elide.contains("boom-sentinel"));

    let last_keep = run_str(&[
        "release",
        "--entry",
        "app.check",
        "--source-paths",
        "src",
        "--elide-asserts",
        "--no-elide-asserts",
        "--no-cache",
    ]);
    assert!(last_keep.contains("boom-sentinel"));

    // Config-file `release ID --no-elide-asserts --print-config` reflects it too.
    let printed = run_str(&["release", "app", "--no-elide-asserts", "--print-config"]);
    assert!(
        printed.contains(":elide-asserts false") && printed.contains("--no-elide-asserts"),
        "{printed}"
    );
}

/// A flag-defined `release --entry ...` produces the same directory tree,
/// byte for byte, as an equivalent `light-cljs.edn` `release ID`.
#[test]
fn flag_defined_release_equals_config_file_release() {
    let (_dir, project) = copy("flag-defined-equals-config", FIXTURE);
    fs::write(
        project.join("light-cljs.edn"),
        "{:source-paths [\"src\"]\n \
         :builds\n \
         {:app {:target :esm\n        \
         :output-dir \"out/cfg\"\n        \
         :modules {:main {:entries [app.main]}}}}}\n",
    )
    .unwrap();

    for args in [
        &["release", "app", "--no-cache"][..],
        &[
            "release",
            "--entry",
            "app.main",
            "--source-paths",
            "src",
            "--out-dir",
            "out/new",
            "--no-cache",
        ][..],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .current_dir(&project)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    assert!(
        tree(&project.join("out/cfg")) == tree(&project.join("out/new")),
        "flag-defined release differed from light-cljs.edn release"
    );
}

/// `watch --entry ...` runs without reading `light-cljs.edn` and writes the
/// same dev build as `compile --entry ... --out-dir`.
#[test]
fn flag_defined_watch_ignores_light_cljs_edn_and_matches_compile_dev_build() {
    use std::{
        io::{BufRead, BufReader},
        process::Stdio,
        sync::mpsc,
        time::{Duration, Instant},
    };

    let (_dir, project) = copy("flag-defined-watch", FIXTURE);
    // Malformed light-cljs.edn must not be read by `watch --entry ...`.
    fs::write(project.join("light-cljs.edn"), "{:broken [unclosed").unwrap();

    let run_watch_startup = |args: &[&str]| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .current_dir(&project)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let stderr = child.stderr.take().unwrap();
        let (tx, rx) = mpsc::channel::<String>();
        let reader = std::thread::spawn(move || {
            let mut buf = BufReader::new(stderr);
            let mut line = String::new();
            while buf.read_line(&mut line).unwrap_or(0) > 0 {
                if tx.send(std::mem::take(&mut line)).is_err() {
                    break;
                }
            }
        });

        let deadline = Instant::now() + Duration::from_secs(30);
        let mut ready = false;
        let mut seen = String::new();
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            match rx.recv_timeout(remaining) {
                Ok(line) => {
                    seen.push_str(&line);
                    if line.contains("built ") {
                        ready = true;
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout)
                | Err(mpsc::RecvTimeoutError::Disconnected) => {
                    break;
                }
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        drop(rx);
        let _ = reader.join();
        assert!(ready, "{args:?} did not finish startup build:\n{seen}");
    };

    run_watch_startup(&[
        "watch",
        "--entry",
        "app.main",
        "--source-paths",
        "src",
        "--out-dir",
        "out/watch",
        "--no-cache",
    ]);
    let ref_out = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "compile",
            "--entry",
            "app.main",
            "--source-paths",
            "src",
            "--out-dir",
            "out/ref",
            "--no-cache",
        ])
        .current_dir(&project)
        .output()
        .unwrap();
    assert!(
        ref_out.status.success(),
        "compile --entry failed: {}",
        String::from_utf8_lossy(&ref_out.stderr)
    );
    assert!(
        tree(&project.join("out/watch")) == tree(&project.join("out/ref")),
        "watch --entry startup output differed from compile --entry --out-dir"
    );
}

/// Flag-defined builds refuse `compile --out-dir`, `--print-config`,
/// `--config-merge`, watch-only flags on compile/release, and release-only
/// flags on `compile --entry ... --out-dir`.
#[test]
fn flag_defined_builds_refuse_invalid_flags() {
    let (_dir, project) = copy("flag-defined-refused", FIXTURE);
    let cases: &[(&[&str], &str)] = &[
        (
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--reloadable",
            ],
            "give no --reloadable",
        ),
        (
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--reloadable",
            ],
            "give no --reloadable",
        ),
        (
            &[
                "watch",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--out-dir",
                "out/watch",
                "--reloadable",
            ],
            "give no --reloadable",
        ),
        (
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--print-config",
            ],
            "flag-defined builds read no light-cljs.edn",
        ),
        (
            &[
                "release",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--config-merge",
                "{}",
            ],
            "flag-defined builds read no light-cljs.edn",
        ),
        (
            &[
                "watch",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--out-dir",
                "out/watch",
                "--print-config",
            ],
            "flag-defined builds read no light-cljs.edn",
        ),
        (
            &[
                "watch",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--out-dir",
                "out/watch",
                "--config-merge",
                "{}",
            ],
            "flag-defined builds read no light-cljs.edn",
        ),
        (
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--out-dir",
                "out/dev",
                "--esm",
            ],
            "compile --entry ... --out-dir DIR writes the dev build",
        ),
        (
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--out-dir",
                "out/dev",
                "--optimize",
                "none",
            ],
            "compile --entry ... --out-dir DIR writes the dev build",
        ),
        (
            &[
                "compile",
                "--entry",
                "app.main",
                "--source-paths",
                "src",
                "--serve",
                "0",
            ],
            "is a flag of light-cljs watch",
        ),
    ];
    for (args, expected) in cases {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(*args)
            .current_dir(&project)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{args:?} unexpectedly succeeded");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            stderr.contains(expected),
            "{args:?}: expected {expected:?} in {stderr:?}"
        );
        if args.first() == Some(&"compile")
            && args.contains(&"--out-dir")
            && !args.contains(&"--reloadable")
        {
            assert!(
                !stderr.contains("--reloadable"),
                "{args:?}: unexpected mention of --reloadable in {stderr:?}"
            );
        }
    }
}
