//! Tests for explicit root alias selection (`:extra-paths`, `:extra-deps`,
//! `:override-deps`) across `deps.edn` resolution, `light-cljs.edn` config
//! layers, CLI flags, release vs test builds, local checkout overrides of
//! transitive Maven releases, non-activation of library aliases, and
//! multi-build `watch` configuration rereads.

use std::{
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Output, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

use light_cljs::{
    canonical_path,
    config_file::{BuildMode, ConfigFile, ConfigMerge},
    dependency_graph::{ResolvedCoordinate, SelectionReason},
    library_manifest::LibraryName,
    maven_resolver::{MavenResolver, maven_jar_relative_path, maven_pom_relative_path},
    source_deps::{ResolveOptions, resolve_manifest_with_options},
};

use crate::temp_dir::TempDir;

fn lib(name: &str) -> LibraryName {
    LibraryName::parse(name).expect("valid library name")
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

fn write_file(path: &Path, text: &str) {
    write_bytes(path, text.as_bytes());
}

fn build_jar(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for (name, data) in entries {
        let local_offset = out.len() as u32;
        let name_bytes = name.as_bytes();
        let mut hasher = crc32fast::Hasher::new();
        hasher.update(data);
        let crc = hasher.finalize();
        let size = data.len() as u32;

        out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        central.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        central.extend_from_slice(&((3u16 << 8) | 20).to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&(0o100644u32 << 16).to_le_bytes());
        central.extend_from_slice(&local_offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    let count = entries.len() as u16;
    out.extend_from_slice(&central);

    out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn simple_pom(group: &str, artifact: &str, version: &str, deps_xml: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>{group}</groupId>
  <artifactId>{artifact}</artifactId>
  <version>{version}</version>
  <dependencies>
    {deps_xml}
  </dependencies>
</project>
"#
    )
}

fn install_m2_artifact(
    m2_dir: &Path,
    library: &str,
    version: &str,
    pom_xml: &str,
    jar_entries: &[(&str, &[u8])],
) {
    let coord = lib(library);
    let pom_rel = maven_pom_relative_path(&coord, version).expect("valid pom path");
    write_bytes(&m2_dir.join(pom_rel), pom_xml.as_bytes());
    let jar_rel = maven_jar_relative_path(&coord, version).expect("valid jar path");
    write_bytes(&m2_dir.join(jar_rel), &build_jar(jar_entries));
}

fn run_cli(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
    cmd.args(args)
        .current_dir(dir)
        .env_remove("LIGHT_CLJS")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().expect("run light-cljs")
}

fn run_ok(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> (String, String) {
    let out = run_cli(dir, args, env);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "expected success for {args:?} in {}:\nstdout:\n{stdout}\nstderr:\n{stderr}",
        dir.display()
    );
    (stdout, stderr)
}

fn run_err(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> String {
    let out = run_cli(dir, args, env);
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

fn init_git_repo(dir: &Path) -> String {
    let run_git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .output()
            .expect("run git");
        assert!(
            out.status.success(),
            "git {args:?} failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    };
    run_git(&["init", "-b", "main"]);
    run_git(&["add", "."]);
    run_git(&["commit", "-m", "initial"]);
    run_git(&["rev-parse", "HEAD"])
}

// ---------------------------------------------------------------------------
// 1. Test paths and test dependencies stay out of release by default

#[test]
fn test_paths_and_test_deps_stay_out_of_release_by_default() {
    let dir = TempDir::new("alias-test-vs-release");
    let root = canonical_path::canonicalize(&*dir).unwrap();

    // Production local library.
    write_file(
        &root.join("libs/prod/src/prod/core.cljs"),
        "(ns prod.core)\n(defn banner [] \"prod-ok\")\n",
    );

    // Test-only local helper library.
    write_file(
        &root.join("libs/test-helper/src/test_helper/core.cljs"),
        "(ns test-helper.core)\n(defn expected [] \"prod-ok\")\n",
    );

    // Application with :test alias (:extra-paths ["test"] and :extra-deps {acme/test-helper ...}).
    let app = root.join("app");
    write_file(
        &app.join("deps.edn"),
        "{:paths [\"src\"]\n \
          :deps {acme/prod {:local/root \"../libs/prod\"}}\n \
          :aliases\n \
          {:test {:extra-paths [\"test\"]\n \
                  :extra-deps {acme/test-helper {:local/root \"../libs/test-helper\"}}}\n \
           :broken-test {:extra-paths [\"test\"]\n \
                         :extra-deps {acme/missing-test-dep {:local/root \"../does-not-exist\"}}}}}\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [prod.core :as prod]))\n\
         (defn value [] (prod/banner))\n\
         (defn init [] (js/console.log (value)))\n",
    );
    write_file(
        &app.join("test/app/main_test.cljs"),
        "(ns app.main-test\n\
           (:require [cljs.test :refer [deftest is]]\n\
                     [app.main :as main]\n\
                     [test-helper.core :as helper]))\n\
         (deftest release-value-matches-helper\n\
           (is (= (helper/expected) (main/value))))\n",
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps true\n \
          :builds\n \
          {:app {:target :esm\n \
                 :output-dir \"out/app\"\n \
                 :modules {:main {:init-fn app.main/init}}}\n \
           :test {:target :node-test\n \
                  :output-dir \"out/test\"\n \
                  :autorun true\n \
                  :deps {:aliases [:test]}}}}\n",
    );

    // 1) Release build resolves neither :test nor :broken-test.
    run_ok(&app, &["release", "app"], &[]);
    assert_eq!(run_node_module(&app.join("out/app/app.main.js")), "prod-ok");

    // 2) Verify :test deps are truly absent from release: a build whose entry tries
    //    to require test-helper.core fails during release without :test selected.
    let leak_file = app.join("src/app/leaks_helper.cljs");
    write_file(
        &leak_file,
        "(ns app.leaks-helper (:require [test-helper.core :as h]))\n(defn init [] (js/console.log (h/expected)))\n",
    );
    let leak_err = run_err(
        &app,
        &[
            "release",
            "--init-fn",
            "app.leaks-helper/init",
            "--deps",
            "--out-dir",
            "out/leak",
        ],
        &[],
    );
    assert!(
        leak_err.contains("test-helper.core"),
        "expected missing test-helper.core in release without :test alias, got:\n{leak_err}"
    );
    fs::remove_file(&leak_file).unwrap();

    // 3) `light-cljs test` without :test alias does NOT include test/ extra-paths.
    let no_alias_test_err = run_err(&app, &["test"], &[]);
    assert!(
        no_alias_test_err.contains("no test namespaces match"),
        "expected no test namespaces without :test alias, got:\n{no_alias_test_err}"
    );

    // 4) `light-cljs test --deps-alias :test` includes test/ and acme/test-helper and passes!
    let (test_stdout, _) = run_ok(&app, &["test", "--deps-alias", ":test"], &[]);
    assert!(
        test_stdout.contains("Ran 1 tests containing 1 assertions.")
            && test_stdout.contains("0 failures, 0 errors."),
        "unexpected test output:\n{test_stdout}"
    );

    // 5) `light-cljs compile test` uses the :test build's `:deps {:aliases [:test]}`
    //    and runs in Node via `:autorun true` while keeping `:test` out of `:app`!
    let (node_test_stdout, _) = run_ok(&app, &["compile", "test"], &[]);
    assert!(
        node_test_stdout.contains("Ran 1 tests containing 1 assertions.")
            && node_test_stdout.contains("0 failures, 0 errors."),
        "unexpected node-test output:\n{node_test_stdout}"
    );

    // 6) Running `compile app test` in a single command resolves each build's own aliases:
    //    :app without :test, :test with :test.
    let (both_stdout, _) = run_ok(&app, &["compile", "app", "test"], &[]);
    assert!(
        both_stdout.contains("Ran 1 tests containing 1 assertions.")
            && both_stdout.contains("0 failures, 0 errors."),
        "unexpected multi-build output:\n{both_stdout}"
    );
    assert_eq!(run_node_module(&app.join("out/app/index.js")), "prod-ok");
}

// ---------------------------------------------------------------------------
// 2. Application substitutes a local checkout for a transitive Maven release

#[test]
fn override_deps_substitutes_local_checkout_for_transitive_maven_release() {
    let dir = TempDir::new("alias-override-transitive-mvn");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let m2_dir = root.join("m2");
    let deps_cache = root.join("deps-cache");

    // Transitive release dependency: vendor/widgets 1.0.0 -> depends on vendor/release-only 1.0.0.
    install_m2_artifact(
        &m2_dir,
        "vendor/release-only",
        "1.0.0",
        &simple_pom("vendor", "release-only", "1.0.0", ""),
        &[(
            "release_only/core.cljs",
            b"(ns release-only.core)\n(def tag \"from-release-only\")\n",
        )],
    );
    install_m2_artifact(
        &m2_dir,
        "vendor/widgets",
        "1.0.0",
        &simple_pom(
            "vendor",
            "widgets",
            "1.0.0",
            "<dependency><groupId>vendor</groupId><artifactId>release-only</artifactId><version>1.0.0</version></dependency>",
        ),
        &[(
            "widgets/core.cljs",
            b"(ns widgets.core (:require [release-only.core :as ro]))\n\
              (defn label [] (str \"maven-release:\" ro/tag))\n",
        )],
    );
    // Direct Maven dependency: vendor/app-lib 1.0.0 -> transitively depends on vendor/widgets 1.0.0.
    install_m2_artifact(
        &m2_dir,
        "vendor/app-lib",
        "1.0.0",
        &simple_pom(
            "vendor",
            "app-lib",
            "1.0.0",
            "<dependency><groupId>vendor</groupId><artifactId>widgets</artifactId><version>1.0.0</version></dependency>",
        ),
        &[(
            "app_lib/core.cljs",
            b"(ns app-lib.core (:require [widgets.core :as w]))\n\
              (defn greeting [] (str \"app-lib->\" (w/label)))\n",
        )],
    );

    // Local checkout substituting for transitive vendor/widgets 1.0.0 (with its own local helper,
    // and NOT depending on vendor/release-only).
    write_file(
        &root.join("local-helper/src/local_helper/core.cljs"),
        "(ns local-helper.core)\n(def tag \"local-checkout\")\n",
    );
    write_file(
        &root.join("local-widgets/deps.edn"),
        "{:paths [\"src\"]\n :deps {vendor/local-helper {:local/root \"../local-helper\"}}}\n",
    );
    write_file(
        &root.join("local-widgets/src/widgets/core.cljs"),
        "(ns widgets.core (:require [local-helper.core :as h]))\n\
         (defn label [] (str \"override:\" h/tag))\n",
    );

    // Application with :dev alias overriding transitive vendor/widgets AND an unused override
    // pointing to a nonexistent directory (must not be loaded when unreferenced!).
    let app = root.join("app");
    write_file(
        &app.join("deps.edn"),
        "{:paths [\"src\"]\n \
          :deps {vendor/app-lib {:mvn/version \"1.0.0\"}}\n \
          :aliases\n \
          {:dev {:override-deps {vendor/widgets {:local/root \"../local-widgets\"}\n \
                                 vendor/unused-lib {:local/root \"../nonexistent-unused\"}}}}}\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [app-lib.core :as lib]))\n\
         (defn init [] (js/console.log (lib/greeting)))\n",
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps true\n \
          :builds\n \
          {:app {:target :esm\n \
                 :output-dir \"out/app\"\n \
                 :modules {:main {:init-fn app.main/init}}\n \
                 :dev {:deps {:aliases [:dev]}}}}}\n",
    );

    // 1) Graph resolution without :dev selects transitive Maven vendor/widgets + vendor/release-only.
    let base_opts = ResolveOptions::new().with_maven_resolver(
        MavenResolver::new(deps_cache.join("maven"))
            .with_m2_repo(&m2_dir)
            .with_repositories(vec![]),
    );
    let release_graph = resolve_manifest_with_options(&app.join("deps.edn"), &base_opts).unwrap();
    assert!(release_graph.active_aliases().is_empty());
    let rel_widgets = release_graph.graph.get(&lib("vendor/widgets")).unwrap();
    assert_eq!(rel_widgets.selection, SelectionReason::Transitive);
    assert_eq!(rel_widgets.coordinate, ResolvedCoordinate::maven("1.0.0"));
    assert!(release_graph.graph.contains(&lib("vendor/release-only")));
    assert!(!release_graph.graph.contains(&lib("vendor/local-helper")));

    // 2) Graph resolution with :dev overrides transitive vendor/widgets with ../local-widgets,
    //    drops vendor/release-only, pulls vendor/local-helper, and ignores unreferenced vendor/unused-lib.
    let dev_opts = base_opts.clone().with_aliases(["dev"]);
    let dev_graph = resolve_manifest_with_options(&app.join("deps.edn"), &dev_opts).unwrap();
    assert_eq!(dev_graph.active_aliases(), &["dev"]);
    let dev_widgets = dev_graph.graph.get(&lib("vendor/widgets")).unwrap();
    assert_eq!(dev_widgets.selection, SelectionReason::OverridePin);
    assert_eq!(
        dev_widgets.coordinate,
        ResolvedCoordinate::local(root.join("local-widgets"))
    );
    assert_eq!(dev_widgets.displaced.len(), 1);
    assert_eq!(
        dev_widgets.displaced[0].coordinate,
        ResolvedCoordinate::maven("1.0.0")
    );
    assert!(!dev_graph.graph.contains(&lib("vendor/release-only")));
    assert!(dev_graph.graph.contains(&lib("vendor/local-helper")));
    assert!(!dev_graph.graph.contains(&lib("vendor/unused-lib")));

    // 2b) Displaced transitive Maven release is never fetched at all: resolve against an
    //     isolated m2 containing ONLY vendor/app-lib 1.0.0 (no vendor/widgets 1.0.0!).
    let m2_without_widgets = root.join("m2-no-widgets");
    install_m2_artifact(
        &m2_without_widgets,
        "vendor/app-lib",
        "1.0.0",
        &simple_pom(
            "vendor",
            "app-lib",
            "1.0.0",
            "<dependency><groupId>vendor</groupId><artifactId>widgets</artifactId><version>1.0.0</version></dependency>",
        ),
        &[(
            "app_lib/core.cljs",
            b"(ns app-lib.core (:require [widgets.core :as w]))\n\
              (defn greeting [] (str \"app-lib->\" (w/label)))\n",
        )],
    );
    let offline_dev_opts = ResolveOptions::new()
        .with_maven_resolver(
            MavenResolver::new(root.join("empty-maven-cache"))
                .with_m2_repo(&m2_without_widgets)
                .with_repositories(vec![]),
        )
        .with_aliases(["dev"]);
    let offline_dev_graph =
        resolve_manifest_with_options(&app.join("deps.edn"), &offline_dev_opts).unwrap();
    assert_eq!(
        offline_dev_graph
            .graph
            .get(&lib("vendor/widgets"))
            .unwrap()
            .selection,
        SelectionReason::OverridePin
    );

    // 2c) :exclusions attached to :override-deps exclude transitive deps of the overridden checkout.
    write_file(
        &app.join("deps-exclude.edn"),
        "{:paths [\"src\"]\n \
          :deps {vendor/app-lib {:mvn/version \"1.0.0\"}}\n \
          :aliases\n \
          {:dev {:override-deps {vendor/widgets {:local/root \"../local-widgets\"\n \
                                                 :exclusions [vendor/local-helper]}}}}}\n",
    );
    let excluded_dev_graph =
        resolve_manifest_with_options(&app.join("deps-exclude.edn"), &offline_dev_opts).unwrap();
    assert!(excluded_dev_graph.graph.contains(&lib("vendor/widgets")));
    assert!(
        !excluded_dev_graph
            .graph
            .contains(&lib("vendor/local-helper"))
    );

    // 3) End-to-end CLI verification:
    //    - `release app` uses the Maven release (no :dev alias)
    //    - `compile app` uses `:dev {:deps {:aliases [:dev]}}` (local checkout!)
    //    - `release app --deps-alias :dev` explicitly overrides on CLI
    //    - `--deps -e` vs `--deps-alias :dev -e`
    let env_cache = deps_cache.to_string_lossy().into_owned();
    let env_m2 = m2_dir.to_string_lossy().into_owned();
    let env = [
        ("LIGHT_CLJS_DEPS_CACHE", env_cache.as_str()),
        ("LIGHT_CLJS_M2_REPO", env_m2.as_str()),
    ];

    run_ok(&app, &["release", "app"], &env);
    assert_eq!(
        run_node_module(&app.join("out/app/app.main.js")),
        "app-lib->maven-release:from-release-only"
    );

    run_ok(&app, &["compile", "app"], &env);
    assert_eq!(
        run_node_module(&app.join("out/app/index.js")),
        "app-lib->override:local-checkout"
    );

    run_ok(
        &app,
        &[
            "release",
            "app",
            "--deps-alias",
            ":dev",
            "--out-dir",
            "out/app-override",
        ],
        &env,
    );
    assert_eq!(
        run_node_module(&app.join("out/app-override/app.main.js")),
        "app-lib->override:local-checkout"
    );

    let (eval_base, _) = run_ok(
        &app,
        &[
            "--deps",
            "-e",
            "(require '[app-lib.core :as l]) (l/greeting)",
        ],
        &env,
    );
    assert_eq!(
        eval_base.trim(),
        "\"app-lib->maven-release:from-release-only\""
    );

    let (eval_dev, _) = run_ok(
        &app,
        &[
            "--deps-alias",
            ":dev",
            "-e",
            "(require '[app-lib.core :as l]) (l/greeting)",
        ],
        &env,
    );
    assert_eq!(eval_dev.trim(), "\"app-lib->override:local-checkout\"");
}

// ---------------------------------------------------------------------------
// 3. Library aliases never activate implicitly (local and pinned Git libraries)

#[test]
fn library_aliases_do_not_activate_implicitly_even_when_root_selects_same_name() {
    let dir = TempDir::new("alias-library-isolation");
    let root = canonical_path::canonicalize(&*dir).unwrap();

    // Local library defining :dev and :test aliases with extra paths and broken/unwanted deps.
    let local_lib = root.join("local-lib");
    write_file(
        &local_lib.join("deps.edn"),
        "{:paths [\"src\"]\n \
          :aliases\n \
          {:dev {:extra-paths [\"lib-dev\"]\n \
                 :extra-deps {broken/local-dev {:mvn/version \"RELEASE\"}}\n \
                 :override-deps {acme/git-lib {:local/root \"../missing-override\"}}}\n \
           :test {:extra-paths [\"lib-test\"]\n \
                  :extra-deps {broken/local-test {:local/root \"../missing-local-test\"}}}}}\n",
    );
    write_file(
        &local_lib.join("src/local_lib/core.cljs"),
        "(ns local-lib.core)\n(def value \"local-base\")\n",
    );
    write_file(
        &local_lib.join("lib-dev/local_lib/dev_only.cljs"),
        "(ns local-lib.dev-only)\n(def secret \"should-not-load\")\n",
    );
    write_file(
        &local_lib.join("lib-test/local_lib/test_only.cljs"),
        "(ns local-lib.test-only)\n(def secret \"should-not-load\")\n",
    );

    // Pinned Git library also defining :dev and :test aliases with extra paths and broken deps.
    let git_repo = root.join("git-lib-repo");
    write_file(
        &git_repo.join("deps.edn"),
        "{:paths [\"src\"]\n \
          :aliases\n \
          {:dev {:extra-paths [\"git-dev\"]\n \
                 :extra-deps {broken/git-dev {:mvn/version \"LATEST\"}}}\n \
           :test {:extra-paths [\"git-test\"]\n \
                  :extra-deps {broken/git-test {:local/root \"../missing-git-test\"}}}}}\n",
    );
    write_file(
        &git_repo.join("src/git_lib/core.cljs"),
        "(ns git-lib.core)\n(def value \"git-base\")\n",
    );
    write_file(
        &git_repo.join("git-dev/git_lib/dev_only.cljs"),
        "(ns git-lib.dev-only)\n(def secret \"should-not-load\")\n",
    );
    let sha = init_git_repo(&git_repo);

    // Root application selects BOTH :dev and :test aliases.
    let app = root.join("app");
    write_file(
        &app.join("deps.edn"),
        &format!(
            "{{:paths [\"src\"]\n \
               :deps {{acme/local-lib {{:local/root \"../local-lib\"}}\n \
                      acme/git-lib {{:git/url {:?} :git/sha {:?}}}}}\n \
               :aliases\n \
               {{:dev {{:extra-paths [\"dev\"]}}\n \
                 :test {{:extra-paths [\"test\"]}}}}}}\n",
            git_repo.to_string_lossy(),
            sha
        ),
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [local-lib.core :as l] [git-lib.core :as g]))\n\
         (defn summary [] (str l/value \":\" g/value))\n",
    );
    write_file(
        &app.join("dev/app/dev.cljs"),
        "(ns app.dev)\n(def active true)\n",
    );
    write_file(
        &app.join("test/app/main_test.cljs"),
        "(ns app.main-test (:require [cljs.test :refer [deftest is]] [app.main :as m] [app.dev :as d]))\n\
         (deftest root-aliases-only\n\
           (is (= \"local-base:git-base\" (m/summary)))\n\
           (is (true? d/active)))\n",
    );

    let git_cache = root.join("git-cache");
    let opts = ResolveOptions::new()
        .with_git_cache_dir(&git_cache)
        .with_aliases(["dev", "test"]);
    let resolved = resolve_manifest_with_options(&app.join("deps.edn"), &opts).unwrap();

    // Root's :dev and :test paths ARE included; library alias paths and deps are NOT.
    assert!(resolved.source_roots().contains(&app.join("src")));
    assert!(resolved.source_roots().contains(&app.join("dev")));
    assert!(resolved.source_roots().contains(&app.join("test")));
    assert!(resolved.source_roots().contains(&local_lib.join("src")));
    assert!(!resolved.source_roots().contains(&local_lib.join("lib-dev")));
    assert!(
        !resolved
            .source_roots()
            .contains(&local_lib.join("lib-test"))
    );
    assert!(
        !resolved
            .source_roots()
            .iter()
            .any(|p| p.ends_with("git-dev") || p.ends_with("git-test"))
    );
    assert!(!resolved.graph.contains(&lib("broken/local-dev")));
    assert!(!resolved.graph.contains(&lib("broken/local-test")));
    assert!(!resolved.graph.contains(&lib("broken/git-dev")));
    assert!(!resolved.graph.contains(&lib("broken/git-test")));

    // End-to-end CLI test confirms root :dev/:test work and library dev-only ns is unreachable.
    let cache_str = root.join("deps-cache").to_string_lossy().into_owned();
    let env = [("LIGHT_CLJS_DEPS_CACHE", cache_str.as_str())];
    let (test_out, _) = run_ok(
        &app,
        &["test", "--deps-alias", ":dev", "--deps-alias", ":test"],
        &env,
    );
    assert!(
        test_out.contains("Ran 1 tests containing 2 assertions.")
            && test_out.contains("0 failures, 0 errors."),
        "{test_out}"
    );
    let err = run_err(
        &app,
        &[
            "--deps-alias",
            ":dev",
            "-e",
            "(require '[local-lib.dev-only :as d]) d/secret",
        ],
        &env,
    );
    assert!(
        err.contains("local-lib.dev-only"),
        "library :dev alias must not expose local-lib.dev-only, got:\n{err}"
    );
}

// ---------------------------------------------------------------------------
// 4. Config merging, --print-config, deterministic multi-alias order & missing extra-paths

#[test]
fn config_alias_merging_print_config_and_missing_extra_paths() {
    let dir = TempDir::new("alias-config-and-order");
    let root = canonical_path::canonicalize(&*dir).unwrap();

    write_file(
        &root.join("lib-v1/src/dep/core.cljs"),
        "(ns dep.core)\n(def which \"v1\")\n",
    );
    write_file(
        &root.join("lib-v2/src/dep/core.cljs"),
        "(ns dep.core)\n(def which \"v2\")\n",
    );

    let app = root.join("app");
    // Omit :paths (and don't create src/) to verify optional default "src" + required :extra-paths.
    write_file(
        &app.join("deps.edn"),
        "{:deps {acme/dep {:local/root \"../lib-v1\"}}\n \
          :aliases\n \
          {:common {:extra-paths [\"app-src\"]}\n \
           :v1 {:override-deps {acme/dep {:local/root \"../lib-v1\"}}}\n \
           :v2 {:override-deps {acme/dep {:local/root \"../lib-v2\"}}}\n \
           :missing-dir {:extra-paths [\"no-such-dir\"]}}}\n",
    );
    write_file(
        &app.join("app-src/app/main.cljs"),
        "(ns app.main (:require [dep.core :as d]))\n\
         (defn init [] (js/console.log d/which))\n",
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps {:aliases [:common]}\n \
          :builds\n \
          {:app {:target :esm\n \
                 :output-dir \"out/app\"\n \
                 :modules {:main {:init-fn app.main/init}}\n \
                 :dev {:deps {:aliases [:v2]}}\n \
                 :release {:deps {:aliases [:v1]}}}}}\n",
    );

    // 1) ConfigFile merges top-level :deps {:aliases [:common]} with :dev/:release maps.
    let no_env = |_: &str| None;
    let file = ConfigFile::read(&app.join("light-cljs.edn"), &no_env).unwrap();
    let app_id = file.find_build("app").unwrap();
    let dev_settings = file.settings(app_id, BuildMode::Dev, &[]).unwrap();
    assert_eq!(dev_settings.deps_config().aliases, vec!["common", "v2"]);
    let rel_settings = file.settings(app_id, BuildMode::Release, &[]).unwrap();
    assert_eq!(rel_settings.deps_config().aliases, vec!["common", "v1"]);

    // --config-merge overlays :deps {:aliases [...]}.
    let merge =
        ConfigMerge::parse(1, "{:deps {:aliases [:v2]}}", file.project_dir(), &no_env).unwrap();
    let merged_rel = file.settings(app_id, BuildMode::Release, &[merge]).unwrap();
    assert_eq!(merged_rel.deps_config().aliases, vec!["common", "v1", "v2"]);

    // 2) --print-config prints merged :deps {:aliases [...]} and reads back cleanly without
    //    touching deps.edn (even for :missing-dir!).
    let (printed_dev, _) = run_ok(&app, &["compile", "app", "--print-config"], &[]);
    assert!(
        printed_dev.contains(":deps {:aliases [:common :v2]}"),
        "unexpected --print-config output:\n{printed_dev}"
    );
    let reparsed =
        ConfigFile::from_source(&app.join("light-cljs.edn"), printed_dev.clone(), &no_env)
            .expect("printed config with :deps {:aliases [...]} must parse back");
    assert_eq!(reparsed.deps_config().aliases, vec!["common", "v2"]);

    let (printed_cli, _) = run_ok(
        &app,
        &[
            "compile",
            "app",
            "--deps-alias",
            ":missing-dir",
            "--print-config",
        ],
        &[],
    );
    assert!(
        printed_cli.contains(":deps {:aliases [:missing-dir]}"),
        "expected CLI --deps-alias in --print-config:\n{printed_cli}"
    );

    // 3) Deterministic multi-alias ordering on CLI: [:common :v1 :v2] selects v2,
    //    while [:common :v2 :v1] selects v1.
    let (out_v2, _) = run_ok(
        &app,
        &[
            "--deps-alias",
            ":common",
            "--deps-alias",
            ":v1",
            "--deps-alias",
            ":v2",
            "-e",
            "(require '[dep.core :as d]) d/which",
        ],
        &[],
    );
    assert_eq!(out_v2.trim(), "\"v2\"");

    let (out_v1, _) = run_ok(
        &app,
        &[
            "--deps-alias",
            ":common",
            "--deps-alias",
            ":v2",
            "--deps-alias",
            ":v1",
            "-e",
            "(require '[dep.core :as d]) d/which",
        ],
        &[],
    );
    assert_eq!(out_v1.trim(), "\"v1\"");

    // 4) Missing explicit :extra-paths directory reports located error in deps.edn.
    let missing_err = run_err(
        &app,
        &["compile", "app", "--deps-alias", ":missing-dir"],
        &[],
    );
    assert!(
        missing_err.contains("deps.edn:6:30:") && missing_err.contains("no-such-dir"),
        "expected located missing :extra-paths error, got:\n{missing_err}"
    );

    // 5) LIGHT_CLJS overlay adds aliases deterministically.
    let (light_out, _) = run_ok(
        &app,
        &["-e", "(require '[dep.core :as d]) d/which"],
        &[("LIGHT_CLJS", "{:deps {:aliases [:v2]}}")],
    );
    assert_eq!(light_out.trim(), "\"v2\"");
}

// ---------------------------------------------------------------------------
// 5. Multi-build watch rereads resolve each build's own dependency aliases

const WATCH_WAIT_TIMEOUT: Duration = Duration::from_secs(30);

fn save_file(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let temporary = path.with_file_name(".saving");
    fs::write(&temporary, text).unwrap();
    fs::rename(&temporary, path).unwrap();
}

struct WatchProcess {
    child: Child,
    lines: Receiver<String>,
    seen: Vec<String>,
}

impl WatchProcess {
    fn spawn(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Self {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
        cmd.args(args)
            .current_dir(dir)
            .env_remove("LIGHT_CLJS")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        for (k, v) in env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().expect("spawn light-cljs watch");
        let stderr = child.stderr.take().expect("stderr pipe");
        let (send, lines) = mpsc::channel();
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

    fn wait_for(&mut self, needle: &str) -> String {
        self.wait_for_all(&[needle]).pop().unwrap()
    }

    fn wait_for_all(&mut self, needles: &[&str]) -> Vec<String> {
        let deadline = Instant::now() + WATCH_WAIT_TIMEOUT;
        let mut matched: Vec<Option<String>> = vec![None; needles.len()];
        while matched.iter().any(Option::is_none) {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                self.stop();
                panic!(
                    "timed out after {WATCH_WAIT_TIMEOUT:?} waiting for {needles:?}; saw:\n{}",
                    self.seen.join("\n")
                );
            }
            match self.lines.recv_timeout(remaining) {
                Ok(line) => {
                    let trimmed = line.trim_end().to_owned();
                    self.seen.push(trimmed.clone());
                    for (slot, needle) in matched.iter_mut().zip(needles) {
                        if slot.is_none() && trimmed.contains(needle) {
                            *slot = Some(trimmed.clone());
                        }
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.stop();
                    panic!(
                        "timed out after {WATCH_WAIT_TIMEOUT:?} waiting for {needles:?}; saw:\n{}",
                        self.seen.join("\n")
                    );
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.stop();
                    panic!(
                        "watch exited before {needles:?}; saw:\n{}",
                        self.seen.join("\n")
                    );
                }
            }
        }
        matched.into_iter().map(Option::unwrap).collect()
    }

    fn seen_since(&self, mark: usize) -> &[String] {
        &self.seen[mark..]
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

fn mentions_build_restart(line: &str, build: &str) -> bool {
    (line.contains("restarting the build")
        && (line.contains(&format!(":{build};")) || line.contains(&format!(":{build} "))))
        || line.contains(&format!("[:{build}] built"))
}

#[test]
fn watch_reread_resolves_per_build_dependency_aliases_independently() {
    let dir = TempDir::new("alias-watch-reread");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let m2_dir = root.join("m2");
    let deps_cache = root.join("deps-cache");

    // Offline fixture Maven release dependency.
    install_m2_artifact(
        &m2_dir,
        "vendor/widgets",
        "1.0.0",
        &simple_pom("vendor", "widgets", "1.0.0", ""),
        &[(
            "widgets/core.cljs",
            b"(ns widgets.core)\n(defn label [] \"maven-release-1.0.0\")\n",
        )],
    );

    // Local checkout substituting for vendor/widgets under :local-override-a.
    let local_widgets = root.join("local-widgets");
    write_file(&local_widgets.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &local_widgets.join("src/widgets/core.cljs"),
        "(ns widgets.core)\n(defn label [] \"local-override-v1\")\n",
    );

    // Application with two watched builds selecting distinct :deps alias maps.
    // Both builds require `variant.info` which exists only in alias :extra-paths,
    // so dropping aliases on reread fails or loads the wrong extra root.
    let app = root.join("app");
    write_file(
        &app.join("src/app/a.cljs"),
        "(ns app.a (:require [widgets.core :as w] [variant.info :as v]))\n\
         (defn init [] (js/console.log (str \"a:\" (w/label) \":\" (v/tag))))\n",
    );
    write_file(
        &app.join("src/app/b.cljs"),
        "(ns app.b (:require [widgets.core :as w] [variant.info :as v]))\n\
         (defn init [] (js/console.log (str \"b:\" (w/label) \":\" (v/tag))))\n",
    );
    write_file(
        &app.join("extra-a/variant/info.cljs"),
        "(ns variant.info)\n(defn tag [] \"extra-a\")\n",
    );
    write_file(
        &app.join("extra-b/variant/info.cljs"),
        "(ns variant.info)\n(defn tag [] \"extra-b\")\n",
    );
    write_file(
        &app.join("extra-b-alt/variant/info.cljs"),
        "(ns variant.info)\n(defn tag [] \"extra-b-alt\")\n",
    );

    let deps_edn = |alt_b_path: &str| {
        format!(
            "{{:paths [\"src\"]\n \
               :deps {{vendor/widgets {{:mvn/version \"1.0.0\"}}}}\n \
               :aliases\n \
               {{:release-a {{:extra-paths [\"extra-a\"]}}\n \
                 :local-override-a {{:extra-paths [\"extra-a\"]\n \
                                    :override-deps {{vendor/widgets {{:local/root \"../local-widgets\"}}}}}}\n \
                 :release-b {{:extra-paths [\"extra-b\"]}}\n \
                 :alt-b {{:extra-paths [{alt_b_path:?}]}}}}}}\n"
        )
    };
    write_file(&app.join("deps.edn"), &deps_edn("extra-b-alt"));

    let light_config = |a_alias: &str, b_alias: &str| {
        format!(
            "{{:http {{:port 0}}\n \
               :fs-watch {{:loop-wait 40}}\n \
               :builds\n \
               {{:a {{:target :esm\n \
                     :output-dir \"out/a\"\n \
                     :modules {{:main {{:init-fn app.a/init}}}}\n \
                     :deps {{:aliases [:{a_alias}]}}}}\n \
                 :b {{:target :esm\n \
                     :output-dir \"out/b\"\n \
                     :modules {{:main {{:init-fn app.b/init}}}}\n \
                     :deps {{:aliases [:{b_alias}]}}}}}}}}\n"
        )
    };
    write_file(
        &app.join("light-cljs.edn"),
        &light_config("release-a", "release-b"),
    );

    let env_cache = deps_cache.to_string_lossy().into_owned();
    let env_m2 = m2_dir.to_string_lossy().into_owned();
    let env = [
        ("LIGHT_CLJS_DEPS_CACHE", env_cache.as_str()),
        ("LIGHT_CLJS_M2_REPO", env_m2.as_str()),
    ];

    let mut watch = WatchProcess::spawn(&app, &["watch", "a", "b", "--no-nrepl"], &env);

    // 1) Initial startup resolves each build with its own alias map.
    watch.wait_for_all(&["[:a] built app.a", "[:b] built app.b"]);
    assert_eq!(
        run_node_module(&app.join("out/a/index.js")),
        "a:maven-release-1.0.0:extra-a"
    );
    assert_eq!(
        run_node_module(&app.join("out/b/index.js")),
        "b:maven-release-1.0.0:extra-b"
    );

    // 2) Switch :a in light-cljs.edn from the Maven release alias to the local override alias;
    //    only :a restarts and switches behavior while :b keeps its Maven release and extra-b root.
    let mark = watch.seen.len();
    save_file(
        &app.join("light-cljs.edn"),
        &light_config("local-override-a", "release-b"),
    );
    watch.wait_for("light-cljs.edn changed the settings of :a; restarting the build");
    watch.wait_for("[:a] built app.a");
    let step_lines = watch.seen_since(mark);
    assert!(
        !step_lines
            .iter()
            .any(|line| mentions_build_restart(line, "b")),
        "editing :a alias must not restart :b; saw:\n{}",
        step_lines.join("\n")
    );
    assert_eq!(
        run_node_module(&app.join("out/a/index.js")),
        "a:local-override-v1:extra-a"
    );
    assert_eq!(
        run_node_module(&app.join("out/b/index.js")),
        "b:maven-release-1.0.0:extra-b"
    );

    // 3) Live-editing the local override checkout recompiles :a (confirming root replacement)
    //    without affecting :b.
    let mark = watch.seen.len();
    save_file(
        &local_widgets.join("src/widgets/core.cljs"),
        "(ns widgets.core)\n(defn label [] \"local-override-v2-live\")\n",
    );
    watch.wait_for("[:a] recompiled widgets.core");
    let step_lines = watch.seen_since(mark);
    assert!(
        !step_lines
            .iter()
            .any(|line| line.contains("[:b] recompiled") || mentions_build_restart(line, "b")),
        "editing :a's local override must not recompile or restart :b; saw:\n{}",
        step_lines.join("\n")
    );
    assert_eq!(
        run_node_module(&app.join("out/a/index.js")),
        "a:local-override-v2-live:extra-a"
    );
    assert_eq!(
        run_node_module(&app.join("out/b/index.js")),
        "b:maven-release-1.0.0:extra-b"
    );

    // 4) Switch :b in light-cljs.edn to :alt-b (different :extra-paths); only :b restarts while
    //    :a retains its local override checkout and extra-a root.
    let mark = watch.seen.len();
    save_file(
        &app.join("light-cljs.edn"),
        &light_config("local-override-a", "alt-b"),
    );
    watch.wait_for("light-cljs.edn changed the settings of :b; restarting the build");
    watch.wait_for("[:b] built app.b");
    let step_lines = watch.seen_since(mark);
    assert!(
        !step_lines
            .iter()
            .any(|line| mentions_build_restart(line, "a")),
        "editing :b alias must not restart :a; saw:\n{}",
        step_lines.join("\n")
    );
    assert_eq!(
        run_node_module(&app.join("out/b/index.js")),
        "b:maven-release-1.0.0:extra-b-alt"
    );
    assert_eq!(
        run_node_module(&app.join("out/a/index.js")),
        "a:local-override-v2-live:extra-a"
    );

    // 5) Edit deps.edn directly (leaving light-cljs.edn unchanged) to repoint :alt-b's
    //    :extra-paths back to extra-b; config_watch rereads per-build aliases and restarts only :b.
    let mark = watch.seen.len();
    save_file(&app.join("deps.edn"), &deps_edn("extra-b"));
    watch.wait_for("changed the dependencies of :b; restarting the build");
    watch.wait_for("[:b] built app.b");
    let step_lines = watch.seen_since(mark);
    assert!(
        !step_lines
            .iter()
            .any(|line| mentions_build_restart(line, "a")),
        "editing :alt-b in deps.edn must not restart :a; saw:\n{}",
        step_lines.join("\n")
    );
    assert_eq!(
        run_node_module(&app.join("out/b/index.js")),
        "b:maven-release-1.0.0:extra-b"
    );
    assert_eq!(
        run_node_module(&app.join("out/a/index.js")),
        "a:local-override-v2-live:extra-a"
    );
}
