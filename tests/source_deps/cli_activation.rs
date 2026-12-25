//! Tests for opt-in dependency activation, config-relative discovery,
//! precedence, and consistent source-root merging across CLI commands.

use std::{
    any::Any,
    ffi::OsString,
    fs,
    io::{BufRead, BufReader, Write},
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::mpsc::{Receiver, RecvTimeoutError, channel},
    time::{Duration, Instant},
};

use light_cljs::{
    canonical_path,
    config_file::{ConfigFile, Setting},
    maven_resolver::MavenResolver,
    source_deps::{
        Activation, DepsConfig, DepsFlag, ResolveOptions, merge_source_roots,
        resolve_and_merge_roots, resolve_manifest, resolve_manifest_with_options,
        select_activation,
    },
};

use crate::temp_dir::TempDir;

fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

fn run_cli(dir: &Path, args: &[&str], env: &[(&str, &str)], stdin_text: Option<&str>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
    cmd.args(args)
        .current_dir(dir)
        .env_remove("LIGHT_CLJS")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in env {
        cmd.env(k, v);
    }
    if stdin_text.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }
    let mut child = cmd.spawn().expect("spawn light-cljs");
    if let Some(input) = stdin_text {
        child
            .stdin
            .as_mut()
            .expect("stdin pipe")
            .write_all(input.as_bytes())
            .unwrap();
    }
    child.wait_with_output().expect("wait light-cljs")
}

fn run_ok(
    dir: &Path,
    args: &[&str],
    env: &[(&str, &str)],
    stdin_text: Option<&str>,
) -> (String, String) {
    let out = run_cli(dir, args, env, stdin_text);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "expected success for {args:?} in {}:\nstdout:\n{stdout}\nstderr:\n{stderr}",
        dir.display()
    );
    (stdout, stderr)
}

fn run_err(dir: &Path, args: &[&str], env: &[(&str, &str)], stdin_text: Option<&str>) -> String {
    let out = run_cli(dir, args, env, stdin_text);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        !out.status.success(),
        "expected failure for {args:?} in {}:\nstdout:\n{stdout}\nstderr:\n{stderr}",
        dir.display()
    );
    stderr
}

fn run_node_module(file: &Path) -> String {
    let out = Command::new("node")
        .arg("--input-type=module")
        .arg("-e")
        .arg(format!(
            "import {{ pathToFileURL }} from 'node:url'; await import(pathToFileURL({:?}).href);",
            file.to_string_lossy()
        ))
        .output()
        .expect("run node");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "node failed for {}:\nstdout:\n{stdout}\nstderr:\n{stderr}",
        file.display()
    );
    stdout.trim().to_owned()
}

/// Build a local workspace with:
/// - `libs/leaf`: source-only local library (no deps.edn, only `src/leaf/core.cljs`)
/// - `libs/greet`: manifest library depending on `acme/leaf`
/// - `app`: application directory with `deps.edn` depending on `acme/greet`
fn setup_workspace(label: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(label);
    let root = canonical_path::canonicalize(&*dir).unwrap();

    write_file(
        &root.join("libs/leaf/src/leaf/core.cljs"),
        "(ns leaf.core)\n(defn suffix [] \"!\")\n",
    );
    write_file(
        &root.join("libs/greet/deps.edn"),
        "{:paths [\"src\"] :deps {acme/leaf {:local/root \"../leaf\"}}}\n",
    );
    write_file(
        &root.join("libs/greet/src/greet/core.cljs"),
        "(ns greet.core (:require [leaf.core :as leaf]))\n\
         (defn hello [who] (str \"hello \" who (leaf/suffix)))\n",
    );

    let app = root.join("app");
    write_file(
        &app.join("deps.edn"),
        "{:paths [\"src\"] :deps {acme/greet {:local/root \"../libs/greet\"}}}\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [greet.core :as g]))\n\
         (defn message [who] (g/hello who))\n\
         (defn init [] (js/console.log (message \"app\")))\n\
         (defn -main [& args] (println (message (or (first args) \"world\"))))\n",
    );
    write_file(
        &app.join("test/app/main_test.cljs"),
        "(ns app.main-test\n\
           (:require [cljs.test :refer [deftest is]]\n\
                     [app.main :as main]))\n\
         (deftest greets-from-local-deps\n\
           (is (= \"hello tester!\" (main/message \"tester\"))))\n",
    );
    (dir, app)
}

// ---------------------------------------------------------------------------
// 1. Unit tests for shared activation, flag parsing, graph resolution & merge

#[test]
fn activation_precedence_and_flag_validation() {
    let base = Path::new("/proj/app");

    // Default off.
    assert_eq!(
        select_activation(&DepsConfig::disabled(), &DepsFlag::unset(), base),
        Activation::Off
    );
    // Config :deps true activates base/deps.edn with no aliases.
    assert_eq!(
        select_activation(&DepsConfig::enabled(), &DepsFlag::unset(), base),
        Activation::manifest(base.join("deps.edn"), vec![])
    );
    // Config :deps {:aliases [:dev :test]} preserves deterministic alias order.
    assert_eq!(
        select_activation(
            &DepsConfig::with_aliases(["dev", "test"]),
            &DepsFlag::unset(),
            base
        ),
        Activation::manifest(base.join("deps.edn"), vec!["dev".into(), "test".into()])
    );
    // CLI --deps activates over config false.
    assert_eq!(
        select_activation(&DepsConfig::disabled(), &DepsFlag::enabled(), base),
        Activation::manifest(base.join("deps.edn"), vec![])
    );
    // CLI --deps alone preserves configured aliases when config already enables them.
    assert_eq!(
        select_activation(
            &DepsConfig::with_aliases(["dev"]),
            &DepsFlag::enabled(),
            base
        ),
        Activation::manifest(base.join("deps.edn"), vec!["dev".into()])
    );
    // CLI --deps-alias activates over config false and replaces configured aliases.
    assert_eq!(
        select_activation(
            &DepsConfig::disabled(),
            &DepsFlag::unset().with_alias("test"),
            base
        ),
        Activation::manifest(base.join("deps.edn"), vec!["test".into()])
    );
    assert_eq!(
        select_activation(
            &DepsConfig::with_aliases(["dev"]),
            &DepsFlag::unset().with_alias("test").with_alias("local"),
            base
        ),
        Activation::manifest(base.join("deps.edn"), vec!["test".into(), "local".into()])
    );
    // CLI --no-deps disables over config true or :deps {:aliases [...]}.
    assert_eq!(
        select_activation(&DepsConfig::enabled(), &DepsFlag::disabled(), base),
        Activation::Off
    );
    assert_eq!(
        select_activation(
            &DepsConfig::with_aliases(["dev"]),
            &DepsFlag::disabled(),
            base
        ),
        Activation::Off
    );
    // CLI --deps-file resolves relative paths against base_dir.
    assert_eq!(
        select_activation(
            &DepsConfig::enabled(),
            &DepsFlag::file("../alt/deps.edn"),
            base
        ),
        Activation::manifest(PathBuf::from("/proj/alt/deps.edn"), vec![])
    );
    // Absolute --deps-file stays absolute and carries CLI aliases.
    assert_eq!(
        select_activation(
            &DepsConfig::disabled(),
            &DepsFlag::file("/etc/custom.edn").with_alias("dev"),
            base
        ),
        Activation::manifest(PathBuf::from("/etc/custom.edn"), vec!["dev".into()])
    );

    // Flag parsing and mutual exclusions.
    let parse = |args: &[&str]| -> Result<DepsFlag, String> {
        let mut flag = DepsFlag::default();
        let mut iter = args.iter().map(OsString::from);
        while let Some(arg) = iter.next() {
            let s = arg.to_str().unwrap();
            assert!(flag.accept(s, &mut iter)?);
        }
        Ok(flag)
    };
    assert_eq!(parse(&["--deps"]), Ok(DepsFlag::enabled()));
    assert_eq!(parse(&["--deps", "--deps"]), Ok(DepsFlag::enabled()));
    assert_eq!(parse(&["--no-deps"]), Ok(DepsFlag::disabled()));
    assert_eq!(
        parse(&["--deps-file", "other.edn"]),
        Ok(DepsFlag::file("other.edn"))
    );
    assert_eq!(
        parse(&[
            "--deps-alias",
            ":dev",
            "--deps-alias",
            "test",
            "--deps-alias",
            ":dev",
            "--deps-alias",
            ":local/override",
        ]),
        Ok(DepsFlag::unset()
            .with_alias("dev")
            .with_alias("test")
            .with_alias("local/override"))
    );
    assert_eq!(
        parse(&["--deps", "--deps-alias", ":test"]),
        Ok(DepsFlag::enabled().with_alias("test"))
    );
    assert_eq!(
        parse(&["--deps-file", "other.edn", "--deps-alias", "dev"]),
        Ok(DepsFlag::file("other.edn").with_alias("dev"))
    );
    assert!(
        parse(&["--deps", "--no-deps"])
            .unwrap_err()
            .contains("exclude each other")
    );
    assert!(
        parse(&["--no-deps", "--deps"])
            .unwrap_err()
            .contains("exclude each other")
    );
    assert!(
        parse(&["--deps", "--deps-file", "a.edn"])
            .unwrap_err()
            .contains("exclude each other")
    );
    assert!(
        parse(&["--deps-file", "a.edn", "--no-deps"])
            .unwrap_err()
            .contains("exclude each other")
    );
    assert!(
        parse(&["--deps-alias", ":dev", "--no-deps"])
            .unwrap_err()
            .contains("exclude each other")
    );
    assert!(
        parse(&["--no-deps", "--deps-alias", ":dev"])
            .unwrap_err()
            .contains("exclude each other")
    );
    assert!(
        parse(&["--deps-file", "a.edn", "--deps-file", "b.edn"])
            .unwrap_err()
            .contains("only be given once")
    );
    assert!(
        parse(&["--deps-file"])
            .unwrap_err()
            .contains("requires a path")
    );
    assert!(
        parse(&["--deps-alias"])
            .unwrap_err()
            .contains("requires an alias name")
    );
    assert!(
        parse(&["--deps-alias", ""])
            .unwrap_err()
            .contains("non-empty keyword")
    );
    assert!(
        parse(&["--deps-alias", "::dev"])
            .unwrap_err()
            .contains("auto-resolved")
    );
    assert!(
        parse(&["--deps-alias", "bad alias"])
            .unwrap_err()
            .contains("not a valid alias keyword")
    );
}

#[test]
fn merge_source_roots_deduplicates_canonical_and_off_skips_deps() {
    let dir = TempDir::new("merge-roots");
    let src = dir.join("src");
    let extra = dir.join("extra");
    let lib = dir.join("lib/src");
    fs::create_dir_all(&src).unwrap();
    fs::create_dir_all(&extra).unwrap();
    fs::create_dir_all(&lib).unwrap();

    // Overlapping relative/canonical spellings deduplicate while preserving project spelling.
    let canon_src = canonical_path::canonicalize(&src).unwrap();
    let canon_lib = canonical_path::canonicalize(&lib).unwrap();
    let merged = merge_source_roots(
        vec![src.clone(), extra.clone()],
        vec![canon_src, canon_lib.clone()],
    );
    assert_eq!(merged, vec![src.clone(), extra.clone(), canon_lib]);

    // Activation::Off leaves project roots untouched even beside a broken deps.edn.
    write_file(&dir.join("deps.edn"), "{:broken");
    let (roots, resolved) = resolve_and_merge_roots(vec![src.clone()], &Activation::Off).unwrap();
    assert_eq!(roots, vec![src]);
    assert!(resolved.is_none());
}

#[test]
fn resolve_manifest_applies_graph_pins_exclusions_conflicts_and_cycles() {
    let dir = TempDir::new("source-deps-graph");
    let root = canonical_path::canonicalize(&*dir).unwrap();

    // shared-v1 pulls in an unsupported Maven coordinate; shared-v2 does not.
    write_file(
        &root.join("shared-v1/deps.edn"),
        "{:paths [\"src\"] :deps {vendor/only-v1 {:mvn/version \"1.0.0\"}}}\n",
    );
    write_file(
        &root.join("shared-v1/src/shared/core.cljs"),
        "(ns shared.core) (def v 1)\n",
    );
    write_file(&root.join("shared-v2/deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &root.join("shared-v2/src/shared/core.cljs"),
        "(ns shared.core) (def v 2)\n",
    );

    // lib-a wants shared-v1 and an excluded Maven dep.
    write_file(
        &root.join("lib-a/deps.edn"),
        "{:paths [\"src\"] :deps {acme/shared {:local/root \"../shared-v1\"} \
         vendor/unwanted {:mvn/version \"9.9.9\"}}}\n",
    );
    write_file(&root.join("lib-a/src/a/core.cljs"), "(ns a.core)\n");

    // lib-b wants shared-v2.
    write_file(
        &root.join("lib-b/deps.edn"),
        "{:paths [\"src\"] :deps {acme/shared {:local/root \"../shared-v2\"}}}\n",
    );
    write_file(&root.join("lib-b/src/b/core.cljs"), "(ns b.core)\n");

    // 1) Root pins acme/shared to shared-v2 AND excludes vendor/unwanted -> succeeds!
    let pinned_manifest = root.join("app-pinned/deps.edn");
    write_file(
        &root.join("app-pinned/src/app/core.cljs"),
        "(ns app.core)\n",
    );
    write_file(
        &pinned_manifest,
        "{:paths [\"src\"]\n \
          :deps {acme/a {:local/root \"../lib-a\" :exclusions [vendor/unwanted]}\n \
                 acme/b {:local/root \"../lib-b\"}\n \
                 acme/shared {:local/root \"../shared-v2\"}}}\n",
    );
    let resolved = resolve_manifest(&pinned_manifest).unwrap();
    assert!(
        resolved
            .source_roots()
            .contains(&root.join("shared-v2/src"))
    );
    assert!(
        !resolved
            .source_roots()
            .contains(&root.join("shared-v1/src"))
    );

    // 2) Without root pin, lib-a and lib-b conflict on acme/shared with both chains.
    let conflict_manifest = root.join("app-conflict/deps.edn");
    write_file(
        &root.join("app-conflict/src/app/core.cljs"),
        "(ns app.core)\n",
    );
    write_file(
        &conflict_manifest,
        "{:paths [\"src\"]\n \
          :deps {acme/a {:local/root \"../lib-a\" :exclusions [vendor/unwanted]}\n \
                 acme/b {:local/root \"../lib-b\"}}}\n",
    );
    let conflict_err = resolve_manifest(&conflict_manifest)
        .unwrap_err()
        .to_string();
    assert!(
        conflict_err.contains("conflicting transitive coordinates for acme/shared")
            && conflict_err.contains("project -> acme/a -> acme/shared")
            && conflict_err.contains("project -> acme/b -> acme/shared"),
        "{conflict_err}"
    );

    // 3) Unexcluded missing Maven coordinate reports a clear offline not-found error.
    let maven_manifest = root.join("app-maven/deps.edn");
    write_file(
        &maven_manifest,
        "{:paths [] :deps {vendor/widgets {:mvn/version \"1.2.3\"}}}\n",
    );
    let offline_maven = ResolveOptions::new().with_maven_resolver(
        MavenResolver::new(root.join("maven-cache")).with_repositories(vec![]),
    );
    let maven_err = resolve_manifest_with_options(&maven_manifest, &offline_maven)
        .unwrap_err()
        .to_string();
    assert!(
        maven_err.contains("Maven pom artifact for vendor/widgets 1.2.3 was not found"),
        "{maven_err}"
    );

    // 4) Cycle back to project directory is rejected.
    let cycle_manifest = root.join("app-cycle/deps.edn");
    write_file(
        &cycle_manifest,
        "{:paths [] :deps {acme/self {:local/root \".\"}}}\n",
    );
    let cycle_err = resolve_manifest(&cycle_manifest).unwrap_err().to_string();
    assert!(cycle_err.contains("dependency cycle"), "{cycle_err}");
}

// ---------------------------------------------------------------------------
// 2. ConfigFile :deps parsing & omission rules

#[test]
fn config_file_deps_allows_omitting_source_paths_and_respects_light_cljs_env() {
    let no_env = |_: &str| None;
    let file = ConfigFile::from_source(
        Path::new("light-cljs.edn"),
        "{:deps true :builds {:app {:target :esm :output-dir \"out\" :modules {:main {:entries [app.main]}}}}}".into(),
        &no_env,
    )
    .unwrap();
    assert!(file.deps_enabled());
    assert!(file.setting(Setting::SourcePaths).is_none());

    // :deps false without :source-paths is rejected.
    let err = ConfigFile::from_source(
        Path::new("light-cljs.edn"),
        "{:deps false :builds {:app {:target :esm :output-dir \"out\" :modules {:main {:entries [app.main]}}}}}".into(),
        &no_env,
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("has no :source-paths"), "{err}");

    // LIGHT_CLJS {:deps true} enables :deps over a file omitting :source-paths.
    let enable_env = |name: &str| (name == "LIGHT_CLJS").then(|| "{:deps true}".to_owned());
    let file = ConfigFile::from_source(
        Path::new("light-cljs.edn"),
        "{:builds {:app {:target :esm :output-dir \"out\" :modules {:main {:entries [app.main]}}}}}".into(),
        &enable_env,
    )
    .unwrap();
    assert!(file.deps_enabled());

    // LIGHT_CLJS {:deps false} over a file with only :deps true fails completeness.
    let disable_env = |name: &str| (name == "LIGHT_CLJS").then(|| "{:deps false}".to_owned());
    let err = ConfigFile::from_source(
        Path::new("light-cljs.edn"),
        "{:deps true :builds {:app {:target :esm :output-dir \"out\" :modules {:main {:entries [app.main]}}}}}".into(),
        &disable_env,
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("has no :source-paths"), "{err}");

    // #light-cljs/env works on :deps.
    let bool_env = |name: &str| (name == "USE_DEPS").then(|| "true".to_owned());
    let file = ConfigFile::from_source(
        Path::new("light-cljs.edn"),
        "{:deps #light-cljs/env [\"USE_DEPS\" :as :bool :default false] :builds {:app {:target :esm :output-dir \"out\" :modules {:main {:entries [app.main]}}}}}".into(),
        &bool_env,
    )
    .unwrap();
    assert!(file.deps_enabled());
}

// ---------------------------------------------------------------------------
// 3. Unchanged behavior beside an unrelated / broken deps.edn

#[test]
fn unrelated_deps_edn_is_ignored_without_explicit_activation() {
    let dir = TempDir::new("unrelated-deps");
    let app = canonical_path::canonicalize(&*dir).unwrap();

    // Syntactically broken deps.edn that would fail immediately if ever read.
    write_file(
        &app.join("deps.edn"),
        "{:deps {org.clojure/clojure {:mvn/version \"LATEST\"}",
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:source-paths [\"src\" \"test\"]\n \
          :builds {:app {:target :esm :output-dir \"out/dev\" :modules {:main {:init-fn app.main/init}}\n \
                         :release {:output-dir \"out/rel\"}}}}\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main)\n\
         (defn value [] 42)\n\
         (defn init [] (js/console.log (value)))\n\
         (defn -main [& args] (println (str \"ok:\" (first args) \":\" (value))))\n",
    );
    write_file(
        &app.join("test/app/main_test.cljs"),
        "(ns app.main-test (:require [cljs.test :refer [deftest is]] [app.main :as m]))\n\
         (deftest works (is (= 42 (m/value))))\n",
    );
    write_file(
        &app.join("script.cljs"),
        "(require '[app.main :as m]) (m/value)\n",
    );

    // Config-file compile, release, test
    run_ok(&app, &["compile", "app"], &[], None);
    assert_eq!(run_node_module(&app.join("out/dev/index.js")), "42");
    run_ok(&app, &["release", "app"], &[], None);
    assert_eq!(run_node_module(&app.join("out/rel/app.main.js")), "42");
    let (stdout, _) = run_ok(&app, &["test"], &[], None);
    assert!(stdout.contains("0 failures, 0 errors."), "{stdout}");

    // Scripts, evaluation, -m, stdin, REPL
    let (stdout, _) = run_ok(
        &app,
        &["-e", "(require '[app.main :as m]) (m/value)"],
        &[],
        None,
    );
    assert_eq!(stdout.trim(), "42");
    let (stdout, _) = run_ok(&app, &["-m", "app.main", "hi"], &[], None);
    assert_eq!(stdout.trim(), "ok:hi:42");
    let (stdout, _) = run_ok(&app, &["script.cljs"], &[], None);
    assert_eq!(stdout.trim(), "42");
    let (stdout, _) = run_ok(
        &app,
        &["-"],
        &[],
        Some("(require '[app.main :as m]) (m/value)\n"),
    );
    assert_eq!(stdout.trim(), "42");
    let (stdout, _) = run_ok(
        &app,
        &["repl"],
        &[],
        Some("(require '[app.main :as m])\n(m/value)\n"),
    );
    assert!(stdout.contains("42"), "{stdout}");

    // Flag-defined compile & release
    let (stdout, _) = run_ok(
        &app,
        &["compile", "--entry", "app.main", "--source-paths", "src"],
        &[],
        None,
    );
    assert!(!stdout.is_empty());
    let (stdout, _) = run_ok(
        &app,
        &["release", "--entry", "app.main", "--source-paths", "src"],
        &[],
        None,
    );
    assert!(!stdout.is_empty());
}

// ---------------------------------------------------------------------------
// 4. Config-file :deps true + config-relative discovery across every command

#[test]
fn config_deps_true_and_config_relative_discovery_work_across_all_commands() {
    let (_dir, app) = setup_workspace("config-deps-all");

    // Put :deps true and ONLY extra "test" in :source-paths; "src" and local libs come from deps.edn.
    write_file(
        &app.join("light-cljs.edn"),
        "{:source-paths [\"test\"]\n \
          :deps true\n \
          :builds {:app {:target :esm\n \
                         :output-dir \"out/dev\"\n \
                         :modules {:main {:init-fn app.main/init}}\n \
                         :release {:output-dir \"out/rel\"}}\n \
                   :node-tests {:target :node-test\n \
                                :output-dir \"out/node-tests\"\n \
                                :autorun true}}}\n",
    );
    write_file(
        &app.join("script.cljs"),
        "(require '[app.main :as m]) (m/message \"script\")\n",
    );

    // Run from a subdirectory that ALSO contains a bogus unrelated deps.edn
    // to prove config-relative discovery resolves app/deps.edn, NOT sub/deps.edn!
    let sub = app.join("sub/nested");
    write_file(&sub.join("deps.edn"), "{:broken-sub-manifest");

    // compile ID (dev)
    run_ok(&sub, &["compile", "app"], &[], None);
    assert_eq!(run_node_module(&app.join("out/dev/index.js")), "hello app!");

    // release ID (advanced)
    run_ok(&sub, &["release", "app"], &[], None);
    assert_eq!(
        run_node_module(&app.join("out/rel/app.main.js")),
        "hello app!"
    );

    // :node-test build with :autorun true
    let (stdout, _) = run_ok(&sub, &["compile", "node-tests"], &[], None);
    assert!(stdout.contains("0 failures, 0 errors."), "{stdout}");

    // light-cljs test
    let (stdout, _) = run_ok(&sub, &["test"], &[], None);
    assert!(stdout.contains("0 failures, 0 errors."), "{stdout}");

    // -e evaluation
    let (stdout, _) = run_ok(
        &sub,
        &["-e", "(require '[app.main :as m]) (m/message \"eval\")"],
        &[],
        None,
    );
    assert_eq!(stdout.trim(), "\"hello eval!\"");

    // -m main
    let (stdout, _) = run_ok(&sub, &["-m", "app.main", "cli"], &[], None);
    assert_eq!(stdout.trim(), "hello cli!");

    // script file
    let script_path = app.join("script.cljs");
    let (stdout, _) = run_ok(&sub, &[script_path.to_str().unwrap()], &[], None);
    assert_eq!(stdout.trim(), "\"hello script!\"");

    // stdin script (-)
    let (stdout, _) = run_ok(
        &sub,
        &["-"],
        &[],
        Some("(require '[greet.core :as g]) (g/hello \"stdin\")\n"),
    );
    assert_eq!(stdout.trim(), "\"hello stdin!\"");

    // embedded REPL
    let (stdout, _) = run_ok(
        &sub,
        &["repl"],
        &[],
        Some("(require '[greet.core :as g])\n(g/hello \"repl\")\n"),
    );
    assert!(stdout.contains("\"hello repl!\""), "{stdout}");

    // Also test light-cljs.edn with :deps true and NO :source-paths at all.
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps true\n \
          :builds {:app {:target :esm\n \
                         :output-dir \"out/no-src-paths\"\n \
                         :modules {:main {:init-fn app.main/init}}}}}\n",
    );
    run_ok(&sub, &["compile", "app"], &[], None);
    assert_eq!(
        run_node_module(&app.join("out/no-src-paths/index.js")),
        "hello app!"
    );
}

// ---------------------------------------------------------------------------
// 5. Precedence, --print-config, output-dir collision, and overrides

#[test]
fn precedence_and_print_config_and_output_collision() {
    let (_dir, app) = setup_workspace("precedence-deps");
    write_file(
        &app.join("light-cljs.edn"),
        "{:source-paths [\"src\"]\n \
          :builds {:app {:target :esm :output-dir \"out/dev\" :modules {:main {:init-fn app.main/init}}}}}\n",
    );

    // Without :deps true, compile fails to find greet.core.
    let err = run_err(&app, &["compile", "app"], &[], None);
    assert!(err.contains("greet.core"), "{err}");

    // LIGHT_CLJS {:deps true} enables deps.edn.
    run_ok(
        &app,
        &["compile", "app"],
        &[("LIGHT_CLJS", "{:deps true}")],
        None,
    );
    assert_eq!(run_node_module(&app.join("out/dev/index.js")), "hello app!");

    // CLI --deps overrides omitted/:deps false in file.
    write_file(
        &app.join("light-cljs.edn"),
        "{:source-paths [\"src\"]\n \
          :deps false\n \
          :builds {:app {:target :esm :output-dir \"out/dev\" :modules {:main {:entries [app.main]}}}}}\n",
    );
    run_ok(&app, &["compile", "app", "--deps"], &[], None);

    // CLI --no-deps overrides :deps true (and does not touch deps.edn).
    write_file(
        &app.join("light-cljs.edn"),
        "{:source-paths [\"standalone\"]\n \
          :deps true\n \
          :builds {:solo {:target :esm :output-dir \"out/solo\" :modules {:main {:entries [solo.main]}}}}}\n",
    );
    write_file(
        &app.join("standalone/solo/main.cljs"),
        "(ns solo.main) (js/console.log \":solo\")\n",
    );
    let saved_deps = fs::read_to_string(app.join("deps.edn")).unwrap();
    write_file(&app.join("deps.edn"), "{:broken");
    // Without --no-deps, broken deps.edn fails.
    let err = run_err(&app, &["compile", "solo"], &[], None);
    assert!(err.contains("deps.edn"), "{err}");
    // With --no-deps, broken deps.edn is never read and compile succeeds!
    run_ok(&app, &["compile", "solo", "--no-deps"], &[], None);
    assert_eq!(run_node_module(&app.join("out/solo/index.js")), ":solo");
    // --print-config does not read broken deps.edn and prints :deps origin!
    let (printed, stderr) = run_ok(&app, &["compile", "solo", "--print-config"], &[], None);
    assert_eq!(stderr, "");
    assert!(printed.contains(":deps true"), "{printed}");
    assert!(printed.contains("light-cljs.edn:2:8"), "{printed}");
    let (printed_off, _) = run_ok(
        &app,
        &["compile", "solo", "--no-deps", "--print-config"],
        &[],
        None,
    );
    assert!(printed_off.contains(":deps false"), "{printed_off}");
    assert!(
        printed_off.contains("--no-deps, over true at light-cljs.edn:2:8"),
        "{printed_off}"
    );

    // --deps-file pointing to another manifest is resolved config-relatively, and refused by --print-config.
    write_file(
        &app.join("alt/deps.edn"),
        &saved_deps
            .replace("../libs/greet", "../../libs/greet")
            .replace("\"src\"", "\"../src\""),
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps true\n \
          :builds {:app {:target :esm :output-dir \"out/alt\" :modules {:main {:init-fn app.main/init}}}}}\n",
    );
    let sub = app.join("sub");
    fs::create_dir_all(&sub).unwrap();
    run_ok(
        &sub,
        &["compile", "app", "--deps-file", "alt/deps.edn"],
        &[],
        None,
    );
    assert_eq!(run_node_module(&app.join("out/alt/index.js")), "hello app!");
    let err = run_err(
        &sub,
        &[
            "compile",
            "app",
            "--deps-file",
            "alt/deps.edn",
            "--print-config",
        ],
        &[],
        None,
    );
    assert!(
        err.contains("--print-config cannot print another manifest path"),
        "{err}"
    );

    // --no-deps when :source-paths is omitted fails clearly (both compile and --print-config).
    let err = run_err(&app, &["compile", "app", "--no-deps"], &[], None);
    assert!(err.contains("no source paths"), "{err}");
    let err = run_err(
        &app,
        &["compile", "app", "--no-deps", "--print-config"],
        &[],
        None,
    );
    assert!(err.contains("no source paths"), "{err}");

    // Output directory colliding with a resolved deps.edn source root fails clearly.
    write_file(&app.join("deps.edn"), &saved_deps);
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps true\n \
          :builds {:app {:target :esm :output-dir \"src\" :modules {:main {:entries [app.main]}}}}}\n",
    );
    let err = run_err(&app, &["compile", "app"], &[], None);
    assert!(err.contains("resolved source path"), "{err}");
}

// ---------------------------------------------------------------------------
// 6. Buildless / flag-defined activation (no light-cljs.edn)

#[test]
fn buildless_cli_activation_works_without_light_cljs_edn() {
    let (_dir, app) = setup_workspace("buildless-deps");
    // Ensure there is NO light-cljs.edn!
    assert!(!app.join("light-cljs.edn").exists());
    write_file(
        &app.join("script.cljs"),
        "(require '[app.main :as m]) (m/message \"buildless\")\n",
    );

    // Flag-defined compile --entry --deps (no --source-paths!)
    let (js, _) = run_ok(
        &app,
        &["compile", "--entry", "app.main", "--deps"],
        &[],
        None,
    );
    let out_script = app.join("compiled.js");
    write_file(&out_script, &format!("{js}\n"));
    // Run compile --out-dir dev build as well
    run_ok(
        &app,
        &[
            "compile",
            "--init-fn",
            "app.main/init",
            "--deps",
            "--out-dir",
            "out/dev",
        ],
        &[],
        None,
    );
    assert_eq!(run_node_module(&app.join("out/dev/index.js")), "hello app!");

    // Flag-defined release --init-fn --deps
    run_ok(
        &app,
        &[
            "release",
            "--init-fn",
            "app.main/init",
            "--deps",
            "--out-dir",
            "out/rel",
        ],
        &[],
        None,
    );
    assert_eq!(
        run_node_module(&app.join("out/rel/app.main.js")),
        "hello app!"
    );

    // light-cljs test --source-paths test --deps (merges --source-paths with deps.edn!)
    let (stdout, _) = run_ok(
        &app,
        &["test", "--source-paths", "test", "--deps"],
        &[],
        None,
    );
    assert!(stdout.contains("0 failures, 0 errors."), "{stdout}");

    // light-cljs test --deps alone when deps.edn includes "test" in :paths (no light-cljs.edn, no --source-paths!)
    write_file(
        &app.join("deps-with-test.edn"),
        "{:paths [\"src\" \"test\"] :deps {acme/greet {:local/root \"../libs/greet\"}}}\n",
    );
    let (stdout, _) = run_ok(
        &app,
        &["test", "--deps-file", "deps-with-test.edn"],
        &[],
        None,
    );
    assert!(stdout.contains("0 failures, 0 errors."), "{stdout}");

    // -e, -m, script file, stdin, repl with --deps (no light-cljs.edn)
    let (stdout, _) = run_ok(
        &app,
        &[
            "--deps",
            "-e",
            "(require '[app.main :as m]) (m/message \"e\")",
        ],
        &[],
        None,
    );
    assert_eq!(stdout.trim(), "\"hello e!\"");

    let (stdout, _) = run_ok(&app, &["--deps", "-m", "app.main", "m-arg"], &[], None);
    assert_eq!(stdout.trim(), "hello m-arg!");

    let (stdout, _) = run_ok(&app, &["--deps", "script.cljs"], &[], None);
    assert_eq!(stdout.trim(), "\"hello buildless!\"");

    let (stdout, _) = run_ok(
        &app,
        &["--deps", "-"],
        &[],
        Some("(require '[greet.core :as g]) (g/hello \"pipe\")\n"),
    );
    assert_eq!(stdout.trim(), "\"hello pipe!\"");

    let (stdout, _) = run_ok(
        &app,
        &["repl", "--deps"],
        &[],
        Some("(require '[greet.core :as g])\n(g/hello \"repl-buildless\")\n"),
    );
    assert!(stdout.contains("\"hello repl-buildless!\""), "{stdout}");

    // Even with an INVALID light-cljs.edn present, --source-paths + --deps skips light-cljs.edn!
    write_file(&app.join("light-cljs.edn"), "{:invalid");
    let (stdout, _) = run_ok(
        &app,
        &[
            "--source-paths",
            "src",
            "--deps",
            "-e",
            "(require '[app.main :as m]) (m/message \"skip-bad-config\")",
        ],
        &[],
        None,
    );
    assert_eq!(stdout.trim(), "\"hello skip-bad-config!\"");
    let (stdout, _) = run_ok(
        &app,
        &["test", "--source-paths", "test", "--deps"],
        &[],
        None,
    );
    assert!(stdout.contains("0 failures, 0 errors."), "{stdout}");
    let (stdout, _) = run_ok(
        &app,
        &["compile", "--entry", "app.main", "--deps"],
        &[],
        None,
    );
    assert!(!stdout.is_empty());
}

// ---------------------------------------------------------------------------
// 7. Watch + connected cljs-repl + config reload

const WATCH_WAIT_TIMEOUT: Duration = Duration::from_secs(30);

struct WatchProcess {
    child: Child,
    lines: Receiver<String>,
    seen: Vec<String>,
}

impl WatchProcess {
    fn from_child(mut child: Child) -> Self {
        let stderr = child.stderr.take().expect("stderr pipe");
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                let Ok(line) = line else { break };
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            lines,
            seen: Vec::new(),
        }
    }

    fn spawn(dir: &Path, args: &[&str]) -> Self {
        let child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .current_dir(dir)
            .env_remove("LIGHT_CLJS")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn watch");
        Self::from_child(child)
    }

    fn wait_for(&mut self, needle: &str) -> String {
        self.wait_for_within(needle, WATCH_WAIT_TIMEOUT)
    }

    fn wait_for_within(&mut self, needle: &str, timeout: Duration) -> String {
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                self.stop();
                panic!(
                    "timed out after {timeout:?} waiting for {needle:?}; saw:\n{}",
                    self.seen.join("\n")
                );
            }
            match self.lines.recv_timeout(remaining) {
                Ok(line) => {
                    let trimmed = line.trim_end().to_owned();
                    let matched = trimmed.contains(needle);
                    self.seen.push(trimmed.clone());
                    if matched {
                        return trimmed;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.stop();
                    panic!(
                        "timed out after {timeout:?} waiting for {needle:?}; saw:\n{}",
                        self.seen.join("\n")
                    );
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.stop();
                    panic!(
                        "watch exited before {needle:?}; saw:\n{}",
                        self.seen.join("\n")
                    );
                }
            }
        }
    }

    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for WatchProcess {
    fn drop(&mut self) {
        self.stop();
    }
}

fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "<non-string panic>".to_owned()
    }
}

#[cfg(unix)]
fn process_exists(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("run kill -0")
        .success()
}

fn spawn_node_stderr_script(script: &str) -> WatchProcess {
    let child = Command::new("node")
        .args(["-e", script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn node child");
    WatchProcess::from_child(child)
}

#[test]
fn watch_process_wait_for_bounds_silent_and_missing_event_children_and_reaps_them() {
    let deadline = Duration::from_millis(250);
    let upper_bound = Duration::from_secs(5);

    // 1) A live, completely silent child must fail within the helper deadline and get killed/reaped.
    {
        let mut watch = spawn_node_stderr_script("setTimeout(() => {}, 60000);");
        let pid = watch.child.id();
        let started = Instant::now();
        let err = catch_unwind(AssertUnwindSafe(|| {
            watch.wait_for_within("never-emitted", deadline);
        }))
        .expect_err("silent live child must time out");
        let elapsed = started.elapsed();
        let msg = panic_message(err);
        assert!(
            elapsed < upper_bound,
            "silent child waited {elapsed:?}, exceeding bound {upper_bound:?}"
        );
        assert!(msg.contains("timed out"), "{msg}");
        assert!(msg.contains("never-emitted"), "{msg}");
        assert!(
            watch.child.try_wait().expect("try_wait").is_some(),
            "silent child must be killed and reaped on timeout"
        );
        drop(watch);
        #[cfg(unix)]
        assert!(
            !process_exists(pid),
            "silent child pid {pid} still exists after timeout cleanup"
        );
    }

    // 2) A live child emitting unrelated lines faster than the deadline must still fail at the
    //    remaining deadline, report lines already seen, and get killed/reaped.
    {
        let mut watch = spawn_node_stderr_script(
            "console.error('line-1\\nline-2'); setInterval(() => console.error('tick'), 40);",
        );
        let pid = watch.child.id();
        assert_eq!(watch.wait_for("line-1"), "line-1");
        let started = Instant::now();
        let err = catch_unwind(AssertUnwindSafe(|| {
            watch.wait_for_within("expected-event", deadline);
        }))
        .expect_err("chatty child omitting expected event must time out");
        let elapsed = started.elapsed();
        let msg = panic_message(err);
        assert!(
            elapsed < upper_bound,
            "chatty child waited {elapsed:?}, exceeding bound {upper_bound:?}"
        );
        assert!(msg.contains("timed out"), "{msg}");
        assert!(msg.contains("expected-event"), "{msg}");
        assert!(msg.contains("line-1"), "{msg}");
        assert!(msg.contains("line-2"), "{msg}");
        assert!(
            watch.child.try_wait().expect("try_wait").is_some(),
            "chatty child must be killed and reaped on timeout"
        );
        drop(watch);
        #[cfg(unix)]
        assert!(
            !process_exists(pid),
            "chatty child pid {pid} still exists after timeout cleanup"
        );
    }

    // 3) A live `light-cljs watch` that omits the expected event must fail within the helper
    //    deadline, report the lines already seen (including initial build output), and get reaped.
    {
        let (_dir, app) = setup_workspace("watch-timeout");
        let mut watch = WatchProcess::spawn(
            &app,
            &[
                "watch",
                "--init-fn",
                "app.main/init",
                "--deps",
                "--out-dir",
                "out/flag-watch",
                "--poll-ms",
                "50",
            ],
        );
        let pid = watch.child.id();
        let built = watch.wait_for("built app.main");
        let started = Instant::now();
        let err = catch_unwind(AssertUnwindSafe(|| {
            watch.wait_for_within("recompiled leaf.core", deadline);
        }))
        .expect_err("watch omitting expected event must time out");
        let elapsed = started.elapsed();
        let msg = panic_message(err);
        assert!(
            elapsed < upper_bound,
            "watch waited {elapsed:?}, exceeding bound {upper_bound:?}"
        );
        assert!(msg.contains("timed out"), "{msg}");
        assert!(msg.contains("recompiled leaf.core"), "{msg}");
        assert!(msg.contains(&built), "{msg}");
        assert!(
            watch.child.try_wait().expect("try_wait").is_some(),
            "watch child must be killed and reaped on timeout"
        );
        drop(watch);
        #[cfg(unix)]
        assert!(
            !process_exists(pid),
            "watch child pid {pid} still exists after timeout cleanup"
        );
    }

    // 4) A child that exits before emitting the expected line reports seen lines and gets reaped.
    {
        let mut watch =
            spawn_node_stderr_script("console.error('about-to-exit'); process.exit(1);");
        let pid = watch.child.id();
        let err = catch_unwind(AssertUnwindSafe(|| {
            watch.wait_for_within("never-emitted", upper_bound);
        }))
        .expect_err("exiting child must fail wait_for");
        let msg = panic_message(err);
        assert!(msg.contains("watch exited before"), "{msg}");
        assert!(msg.contains("never-emitted"), "{msg}");
        assert!(msg.contains("about-to-exit"), "{msg}");
        assert!(
            watch.child.try_wait().expect("try_wait").is_some(),
            "exited child must be reaped on disconnect"
        );
        drop(watch);
        #[cfg(unix)]
        assert!(
            !process_exists(pid),
            "exited child pid {pid} still exists after cleanup"
        );
    }
}

#[test]
fn watch_and_flag_watch_use_merged_dependency_roots() {
    let (_dir, app) = setup_workspace("watch-deps");

    // 1) Flag-defined watch --init-fn app.main/init --deps --out-dir out/flag-watch (no light-cljs.edn, no --source-paths!)
    {
        let mut watch = WatchProcess::spawn(
            &app,
            &[
                "watch",
                "--init-fn",
                "app.main/init",
                "--deps",
                "--out-dir",
                "out/flag-watch",
                "--poll-ms",
                "50",
            ],
        );
        watch.wait_for("built app.main");
    }
    assert_eq!(
        run_node_module(&app.join("out/flag-watch/index.js")),
        "hello app!"
    );

    // 2) Config-file watch ID with :deps true, live local-dependency edit, plus toggling :deps in light-cljs.edn restarts build!
    write_file(
        &app.join("light-cljs.edn"),
        "{:source-paths [\"src\"]\n \
          :deps true\n \
          :http {:port 0}\n \
          :fs-watch {:loop-wait 50}\n \
          :builds {:app {:target :esm :output-dir \"out/watch\" :modules {:main {:init-fn app.main/init}}}}}\n",
    );
    {
        let mut watch = WatchProcess::spawn(&app, &["watch", "app", "--no-nrepl"]);
        watch.wait_for("[:app] built app.main");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "hello app!"
        );
        assert!(app.join("out/watch/leaf.core.js").is_file());
        assert!(app.join("out/watch/greet.core.js").is_file());

        // Verify http.port was written so cljs-repl can find the watch.
        assert!(app.join(".light-cljs/http.port").is_file());

        // Editing a file inside a resolved local library triggers a live watch recompile!
        let leaf_file = app.parent().unwrap().join("libs/leaf/src/leaf/core.cljs");
        write_file(&leaf_file, "(ns leaf.core)\n(defn suffix [] \"?\")\n");
        watch.wait_for("recompiled leaf.core");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "hello app?"
        );

        // Toggle :deps true -> false in light-cljs.edn (switching entry to a standalone ns)
        // to prove config_watch detects :deps change and restarts the build!
        write_file(
            &app.join("src/app/solo.cljs"),
            "(ns app.solo) (js/console.log \":restarted-no-deps\")\n",
        );
        write_file(
            &app.join("light-cljs.edn"),
            "{:source-paths [\"src\"]\n \
              :deps false\n \
              :http {:port 0}\n \
              :fs-watch {:loop-wait 50}\n \
              :builds {:app {:target :esm :output-dir \"out/watch\" :modules {:main {:entries [app.solo]}}}}}\n",
        );
        watch.wait_for("restarting the build");
        watch.wait_for("[:app] built app.solo");
    }
    assert_eq!(
        run_node_module(&app.join("out/watch/index.js")),
        ":restarted-no-deps"
    );
}

// ---------------------------------------------------------------------------
// 8. Source resolution invariants across merged project + dependency roots

#[test]
fn merged_roots_preserve_lcljs_override_cljc_pairing_and_duplicate_errors() {
    let dir = TempDir::new("merged-invariants");
    let root = canonical_path::canonicalize(&*dir).unwrap();

    // Upstream library provides widget.core (.cljc + .cljs) and dup.ns (.cljs).
    write_file(&root.join("lib/deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &root.join("lib/src/widget/core.cljc"),
        "(ns widget.core)\n(defmacro wrap [x] `[:paired ~x])\n",
    );
    write_file(
        &root.join("lib/src/widget/core.cljs"),
        "(ns widget.core)\n(defn origin [] :upstream-cljs)\n",
    );
    write_file(
        &root.join("lib/src/dup/ns.cljs"),
        "(ns dup.ns)\n(def v :lib)\n",
    );

    // Project lists "src" in BOTH light-cljs.edn and deps.edn (must deduplicate cleanly!),
    // provides widget/core.lcljs overriding upstream widget/core.cljs while pairing lib's .cljc!
    let app = root.join("app");
    write_file(
        &app.join("deps.edn"),
        "{:paths [\"src\"] :deps {vendor/widget {:local/root \"../lib\"}}}\n",
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:source-paths [\"src\"]\n \
          :deps true\n \
          :builds {:app {:target :esm :output-dir \"out/dev\" :modules {:main {:entries [app.main]}}}}}\n",
    );
    write_file(
        &app.join("src/widget/core.lcljs"),
        "(ns widget.core)\n\
         (defn origin [] (wrap :project-lcljs))\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [widget.core :as w]))\n\
         (js/console.log (pr-str (w/origin)))\n",
    );

    // 1) .lcljs wins over dependency .cljs and pairs with dependency .cljc; overlapping "src" deduplicates!
    let (stdout, _) = run_ok(
        &app,
        &["-e", "(require '[widget.core :as w]) (w/origin)"],
        &[],
        None,
    );
    assert_eq!(stdout.trim(), "[:paired :project-lcljs]");
    run_ok(&app, &["compile", "app"], &[], None);
    assert_eq!(
        run_node_module(&app.join("out/dev/index.js")),
        "[:paired :project-lcljs]"
    );

    // 2) Duplicate winning .cljs across project root and dependency root fails as ambiguous!
    write_file(&app.join("src/dup/ns.cljs"), "(ns dup.ns) (def v :app)\n");
    let err = run_err(&app, &["-e", "(require '[dup.ns :as d]) d/v"], &[], None);
    assert!(
        err.to_lowercase().contains("ambiguous") || err.contains("multiple"),
        "{err}"
    );
}
