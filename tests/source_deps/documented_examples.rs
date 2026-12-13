//! End-to-end CLI verification of the source-library workflows documented in
//! `README.md`, `docs/build-configuration.md`, `docs/cli.md`,
//! `docs/compiler.md`, and `docs/porting.md` (section 8), run in clean
//! temporary projects with isolated caches.

use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};

use light_cljs::{
    canonical_path,
    git_resolver::DEPS_CACHE_ENV,
    library_manifest::LibraryName,
    maven_resolver::{M2_REPO_ENV, maven_jar_relative_path, maven_pom_relative_path},
};

use crate::temp_dir::TempDir;

fn lib(symbol: &str) -> LibraryName {
    LibraryName::parse(symbol).expect("valid library name")
}

fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(path, content).expect("write file");
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(path, bytes).expect("write bytes");
}

fn run_git(repo: &Path, args: &[&str]) -> String {
    let mut cmd = Command::new("git");
    for var in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_INDEX_FILE",
        "GIT_NAMESPACE",
        "GIT_SUPER_PREFIX",
        "GIT_PREFIX",
    ] {
        cmd.env_remove(var);
    }
    let output = cmd
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .expect("spawn git");
    assert!(
        output.status.success(),
        "git -C {} {:?} failed:\nstdout: {}\nstderr: {}",
        repo.display(),
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn init_repo(dir: &Path) {
    fs::create_dir_all(dir).expect("create repo dir");
    run_git(dir, &["init", "-b", "main"]);
    run_git(dir, &["config", "user.email", "test@light-cljs.example"]);
    run_git(dir, &["config", "user.name", "Light CLJS Test"]);
    run_git(dir, &["config", "commit.gpgsign", "false"]);
    run_git(dir, &["config", "tag.gpgsign", "false"]);
}

fn commit_all(repo: &Path, message: &str) -> String {
    run_git(repo, &["add", "-A"]);
    run_git(repo, &["commit", "-m", message]);
    run_git(repo, &["rev-parse", "HEAD"])
}

fn file_url(path: &Path) -> String {
    let canonical = canonical_path::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = canonical.to_string_lossy().replace('\\', "/");
    if text.starts_with('/') {
        format!("file://{text}")
    } else {
        format!("file:///{text}")
    }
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

fn install_maven_artifact(
    m2: &Path,
    group: &str,
    artifact: &str,
    version: &str,
    deps_xml: &str,
    jar_entries: &[(&str, &[u8])],
) {
    let coord = lib(&format!("{group}/{artifact}"));
    let pom = format!(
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
    );
    let pom_rel = maven_pom_relative_path(&coord, version).expect("pom path");
    let jar_rel = maven_jar_relative_path(&coord, version).expect("jar path");
    write_file(&m2.join(pom_rel), &pom);
    write_bytes(&m2.join(jar_rel), &build_jar(jar_entries));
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
        "expected success for light-cljs {args:?} in {}:\nstdout:\n{stdout}\nstderr:\n{stderr}",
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
        "expected failure for light-cljs {args:?} in {}:\nstdout:\n{stdout}\nstderr:\n{stderr}",
        dir.display()
    );
    stderr
}

fn run_node_file(file: &Path) -> String {
    let out = Command::new("node")
        .arg("--input-type=module")
        .arg("-e")
        .arg(format!("await import({:?});", file.to_string_lossy()))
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

fn run_node_stdin(js: &str) -> String {
    let mut child = Command::new("node")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn node");
    child
        .stdin
        .take()
        .expect("node stdin")
        .write_all(js.as_bytes())
        .expect("write js to node stdin");
    let out = child.wait_with_output().expect("wait for node");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "node stdin failed:\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    stdout.trim().to_owned()
}

fn run_node_script(js: &str) -> String {
    let out = Command::new("node")
        .arg("-e")
        .arg(js)
        .output()
        .expect("run node");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "node -e failed:\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    stdout.trim().to_owned()
}

#[test]
fn local_development_example_runs_compile_eval_and_respects_opt_in() {
    let dir = TempDir::new("doc-local-dev");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache = root.join("cache");
    let cache_str = cache.to_string_lossy().into_owned();
    let env = [(DEPS_CACHE_ENV, cache_str.as_str())];

    let lib_dir = root.join("greeter");
    write_file(&lib_dir.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &lib_dir.join("src/acme/greeter.cljs"),
        "(ns acme.greeter)\n(defn hello [who] (str \"Hello, \" who \"!\"))\n",
    );
    assert!(!lib_dir.join("light-cljs.edn").exists());

    let app_dir = root.join("app");
    write_file(
        &app_dir.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {acme/greeter {:local/root \"../greeter\"}}}\n",
    );
    write_file(
        &app_dir.join("light-cljs.edn"),
        "{:deps true\n :builds\n {:app {:target :esm\n        :output-dir \"out/dev\"\n        :modules {:main {:init-fn app.main/start}}}}}\n",
    );
    write_file(
        &app_dir.join("src/app/main.cljs"),
        "(ns app.main\n  (:require [acme.greeter :as g]))\n(defn start [] (js/console.log (g/hello \"light-cljs\")))\n",
    );

    run_ok(&app_dir, &["compile", "app"], &env);
    assert_eq!(
        run_node_file(&app_dir.join("out/dev/index.js")),
        "Hello, light-cljs!"
    );

    let (v8_out, _) = run_ok(&app_dir, &["-m", "app.main/start"], &env);
    assert_eq!(v8_out.trim(), "Hello, light-cljs!");

    let (js, _) = run_ok(
        &app_dir,
        &["compile", "--init-fn", "app.main/start", "--deps"],
        &env,
    );
    assert_eq!(run_node_stdin(&js), "Hello, light-cljs!");

    let err = run_err(
        &app_dir,
        &["compile", "app", "--no-deps", "--source-paths", "src"],
        &env,
    );
    assert!(
        err.contains("acme.greeter"),
        "expected missing acme.greeter with --no-deps, got:\n{err}"
    );

    // Adjacent project with light-cljs.edn omitting :deps never reads deps.edn.
    let inactive_dir = root.join("inactive");
    write_file(
        &inactive_dir.join("deps.edn"),
        "{:deps {bad/not-valid-for-light-cljs {:mvn/version \"1.0-SNAPSHOT\"}}}\n",
    );
    write_file(
        &inactive_dir.join("light-cljs.edn"),
        "{:source-paths [\"src\"]\n :builds {:app {:target :esm :output-dir \"out\" :modules {:main {:entries [app.solo]}}}}}\n",
    );
    write_file(
        &inactive_dir.join("src/app/solo.cljs"),
        "(ns app.solo)\n(js/console.log \"solo\")\n",
    );
    let (deps_out, _) = run_ok(&inactive_dir, &["deps"], &env);
    assert!(
        deps_out.contains("Deps: inactive"),
        "expected inactive deps report, got:\n{deps_out}"
    );
    run_ok(&inactive_dir, &["compile", "app"], &env);
}

#[test]
fn pinned_git_monorepo_publication_and_offline_cache_example() {
    let dir = TempDir::new("doc-git-monorepo");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache = root.join("cache");
    let cache_str = cache.to_string_lossy().into_owned();
    let env = [(DEPS_CACHE_ENV, cache_str.as_str())];

    let repo_dir = root.join("monorepo.git");
    init_repo(&repo_dir);
    write_file(
        &repo_dir.join("libs/greeter/deps.edn"),
        "{:paths [\"src\"]}\n",
    );
    write_file(
        &repo_dir.join("libs/greeter/src/acme/greeter.cljs"),
        "(ns acme.greeter)\n(defn hello [who] (str \"Pinned Git: \" who))\n",
    );
    let sha = commit_all(&repo_dir, "Add libs/greeter");
    run_git(&repo_dir, &["tag", "-a", "v0.1.0", "-m", "v0.1.0"]);
    let url = file_url(&repo_dir);

    let app_dir = root.join("app");
    write_file(
        &app_dir.join("deps.edn"),
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/greeter {{:git/url \"{url}\" :git/sha \"{sha}\" :git/tag \"v0.1.0\" :deps/root \"libs/greeter\"}}}}}}\n"
        ),
    );
    write_file(
        &app_dir.join("light-cljs.edn"),
        "{:deps true\n :builds\n {:app {:target :esm\n        :output-dir \"out/release\"\n        :modules {:main {:init-fn app.main/start}}}}}\n",
    );
    write_file(
        &app_dir.join("src/app/main.cljs"),
        "(ns app.main (:require [acme.greeter :as g]))\n(defn start [] (js/console.log (g/hello \"monorepo\")))\n",
    );

    run_ok(&app_dir, &["release", "app"], &env);
    assert_eq!(
        run_node_file(&app_dir.join("out/release/app.main.js")),
        "Pinned Git: monorepo"
    );

    // Delete origin repo and verify warm build + tree inspection work offline.
    fs::remove_dir_all(&repo_dir).expect("remove git origin");
    let (deps_out, _) = run_ok(&app_dir, &["deps", "app", "--mode", "release"], &env);
    assert!(
        deps_out.contains(":deps/root \"libs/greeter\""),
        "expected :deps/root in deps tree:\n{deps_out}"
    );
    run_ok(&app_dir, &["release", "app", "--no-cache"], &env);
    assert_eq!(
        run_node_file(&app_dir.join("out/release/app.main.js")),
        "Pinned Git: monorepo"
    );
}

#[test]
fn clojars_compat_exclusions_overrides_aliases_print_config_and_offline_example() {
    let dir = TempDir::new("doc-compat-full");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache = root.join("cache");
    let m2 = root.join("m2");

    install_maven_artifact(
        &m2,
        "vendor",
        "util",
        "0.4.0",
        "",
        &[(
            "vendor/util/text.cljs",
            b"(ns vendor.util.text)\n(defn badge [t s] (str \"[\" t \"] \" s))\n",
        )],
    );
    install_maven_artifact(
        &m2,
        "vendor",
        "util",
        "0.5.0",
        "",
        &[(
            "vendor/util/text.cljs",
            b"(ns vendor.util.text)\n(defn badge [t s] (str \"<\" t \"> \" s))\n",
        )],
    );
    install_maven_artifact(
        &m2,
        "vendor",
        "unwanted",
        "1.0.0",
        "",
        &[("vendor/unwanted/bad.cljs", b"(ns vendor.unwanted.bad)\n")],
    );
    install_maven_artifact(
        &m2,
        "vendor",
        "widgets",
        "1.2.3",
        r#"    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojure</artifactId>
      <version>1.12.0</version>
    </dependency>
    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojurescript</artifactId>
      <version>1.12.134</version>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>util</artifactId>
      <version>0.4.0</version>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>unwanted</artifactId>
      <version>1.0.0</version>
    </dependency>"#,
        &[
            (
                "vendor/widgets/clock.cljs",
                b"(ns vendor.widgets.clock (:require [goog.string :as gstring]))\n(defn format-hhmm [h m] (gstring/format \"%02d:%02d\" h m))\n",
            ),
            (
                "vendor/widgets/label.cljc",
                b"(ns vendor.widgets.label)\n#?(:clj (defmacro tag [k s] `(vendor.widgets.label/render ~k ~s))\n   :lcljs (defmacro tag [k s] `(render ~k ~s)))\n",
            ),
            (
                "vendor/widgets/label.cljs",
                b"(ns vendor.widgets.label (:require-macros [vendor.widgets.label]))\n(defn render [k s] (str k \":\" s))\n",
            ),
            (
                "vendor/widgets/summary.cljs",
                b"(ns vendor.widgets.summary (:require [vendor.widgets.clock :as c] [vendor.util.text :as t]))\n(defn line [tag title h m] (t/badge tag (str title \" @ \" (c/format-hhmm h m))))\n",
            ),
        ],
    );

    // Compatibility library published via pinned Git commit.
    let compat_repo = root.join("widgets-compat.git");
    init_repo(&compat_repo);
    write_file(
        &compat_repo.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {vendor/widgets {:mvn/version \"1.2.3\"\n                        :exclusions [vendor/unwanted]}}}\n",
    );
    write_file(
        &compat_repo.join("src/vendor/widgets/clock.lcljs"),
        "(ns vendor.widgets.clock)\n(defn- pad2 [n] (.padStart (str n) 2 \"0\"))\n(defn format-hhmm [h m] (str (pad2 h) \":\" (pad2 m)))\n",
    );
    write_file(
        &compat_repo.join("src/vendor/widgets/label.lcljs"),
        "(ns vendor.widgets.label)\n(defn render [k s] (str k \":\" s))\n",
    );
    let compat_sha = commit_all(&compat_repo, "Initial widgets compatibility library");
    run_git(&compat_repo, &["tag", "-a", "v0.1.0", "-m", "v0.1.0"]);
    let compat_url = file_url(&compat_repo);

    // Local checkout of the compatibility library for :local-compat override alias.
    let compat_local = root.join("widgets-compat-local");
    write_file(
        &compat_local.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {vendor/widgets {:mvn/version \"1.2.3\"\n                        :exclusions [vendor/unwanted]}}}\n",
    );
    write_file(
        &compat_local.join("src/vendor/widgets/clock.lcljs"),
        "(ns vendor.widgets.clock)\n(defn format-hhmm [h m] (str \"LOCAL-\" (.padStart (str h) 2 \"0\") \":\" (.padStart (str m) 2 \"0\")))\n",
    );
    write_file(
        &compat_local.join("src/vendor/widgets/label.lcljs"),
        "(ns vendor.widgets.label)\n(defn render [k s] (str k \":\" s))\n",
    );

    let app_dir = root.join("app");
    write_file(
        &app_dir.join("deps.edn"),
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{compat_sha}\" :git/tag \"v0.1.0\"}}}}\n :aliases\n {{:dev {{:extra-paths [\"dev\"]\n         :override-deps {{vendor/util {{:mvn/version \"0.5.0\"}}}}}}\n  :local-compat {{:override-deps {{acme/widgets-compat {{:local/root \"../widgets-compat-local\"}}}}}}\n  :jvm-only {{:extra-deps ^:replace {{org.clojure/clojure {{:mvn/version \"1.12.0\"}}}}}}}}\n :mvn/repos {{\"ignored\" {{:url \"https://ignored.invalid\"}}}}}}\n"
        ),
    );
    write_file(
        &app_dir.join("alt/deps.edn"),
        "{:paths [\"../src\"]\n :deps {acme/widgets-compat {:local/root \"../../widgets-compat-local\"}}}\n",
    );
    write_file(
        &app_dir.join("light-cljs.edn"),
        "{:deps true\n :builds\n {:app {:target :esm\n        :output-dir \"out/release\"\n        :modules {:main {:init-fn app.main/start}}\n        :dev {:output-dir \"out/dev\"\n              :deps {:aliases [:dev]}}}}}\n",
    );
    write_file(
        &app_dir.join("dev/app/dev_note.cljs"),
        "(ns app.dev-note)\n(def note \"dev\")\n",
    );
    write_file(
        &app_dir.join("src/app/main.cljs"),
        "(ns app.main\n  (:require [vendor.widgets.summary :as summary]\n            [vendor.widgets.label :refer [tag]]))\n(defn start []\n  (js/console.log (tag \"OK\" (summary/line \"UP\" \"standup\" 9 5))))\n",
    );

    let cache_str = cache.to_string_lossy().into_owned();
    let m2_str = m2.to_string_lossy().into_owned();
    let env = [
        (DEPS_CACHE_ENV, cache_str.as_str()),
        (M2_REPO_ENV, m2_str.as_str()),
    ];

    // --print-config reflects :deps true (release) and :deps {:aliases [:dev]} (dev).
    let (print_rel, _) = run_ok(&app_dir, &["release", "app", "--print-config"], &env);
    assert!(
        print_rel.contains(":deps true"),
        "expected :deps true in release --print-config:\n{print_rel}"
    );
    let (print_dev, _) = run_ok(&app_dir, &["compile", "app", "--print-config"], &env);
    assert!(
        print_dev.contains(":deps {:aliases [:dev]}"),
        "expected :deps {{:aliases [:dev]}} in dev --print-config:\n{print_dev}"
    );

    // Tree inspection in release mode (no override, exclusion & skipped platform visible).
    let (deps_rel, _) = run_ok(&app_dir, &["deps", "app", "--mode", "release"], &env);
    for needle in [
        "org.clojure/clojure {:mvn/version \"1.12.0\"} [skipped platform (compile)]",
        "org.clojure/clojurescript {:mvn/version \"1.12.134\"} [skipped platform (compile)]",
        "vendor/unwanted {:mvn/version \"1.0.0\"} [excluded by acme/widgets-compat -> vendor/widgets]",
        "vendor/util {:mvn/version \"0.4.0\"} [transitive]",
        "Source roots (4):",
    ] {
        assert!(
            deps_rel.contains(needle),
            "expected `{needle}` in release deps output:\n{deps_rel}"
        );
    }

    // Tree inspection in dev mode (applies :dev alias with :extra-paths and :override-deps).
    let (deps_dev, _) = run_ok(&app_dir, &["deps", "app"], &env);
    for needle in [
        "Aliases: :dev",
        "vendor/util {:mvn/version \"0.5.0\"} [override; replaced {:mvn/version \"0.4.0\"}]",
        "deps.edn :aliases :dev :extra-paths \"dev\"",
        "Source roots (5):",
    ] {
        assert!(
            deps_dev.contains(needle),
            "expected `{needle}` in dev deps output:\n{deps_dev}"
        );
    }

    // Dev build uses overridden vendor/util 0.5.0 (`<UP>`) and pairs JAR label.cljc + Git label.lcljs.
    run_ok(&app_dir, &["compile", "app"], &env);
    assert_eq!(
        run_node_file(&app_dir.join("out/dev/index.js")),
        "OK:<UP> standup @ 09:05"
    );

    // Release build uses vendor/util 0.4.0 (`[UP]`).
    run_ok(&app_dir, &["release", "app"], &env);
    assert_eq!(
        run_node_file(&app_dir.join("out/release/app.main.js")),
        "OK:[UP] standup @ 09:05"
    );

    // CLI --deps-alias local-compat swaps Git compat lib for local checkout.
    run_ok(
        &app_dir,
        &["compile", "app", "--deps-alias", "local-compat"],
        &env,
    );
    assert_eq!(
        run_node_file(&app_dir.join("out/dev/index.js")),
        "OK:[UP] standup @ LOCAL-09:05"
    );

    // CLI --deps-file alt/deps.edn inspects and builds the alternate manifest.
    let (alt_out, _) = run_ok(
        &app_dir,
        &[
            "deps",
            "app",
            "--mode",
            "release",
            "--deps-file",
            "alt/deps.edn",
        ],
        &env,
    );
    assert!(
        alt_out.contains("widgets-compat-local"),
        "expected widgets-compat-local in --deps-file output:\n{alt_out}"
    );
    run_ok(
        &app_dir,
        &["release", "app", "--deps-file", "alt/deps.edn"],
        &env,
    );
    assert_eq!(
        run_node_file(&app_dir.join("out/release/app.main.js")),
        "OK:[UP] standup @ LOCAL-09:05"
    );

    // Offline cache reuse: remove Git origin and verify warm release + deps run
    // completely offline against the cached Git checkout, extracted JARs, and local m2.
    fs::remove_dir_all(&compat_repo).expect("remove git origin");
    run_ok(&app_dir, &["release", "app", "--no-cache"], &env);
    assert_eq!(
        run_node_file(&app_dir.join("out/release/app.main.js")),
        "OK:[UP] standup @ 09:05"
    );
    let (offline_deps, _) = run_ok(&app_dir, &["deps", "app", "--mode", "release"], &env);
    assert!(
        offline_deps.contains("vendor/widgets (maven jar 1.2.3)"),
        "expected cached maven jar root offline:\n{offline_deps}"
    );
}

#[test]
fn separately_supplied_npm_package_with_source_library_example() {
    let dir = TempDir::new("doc-npm-separate");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache = root.join("cache");
    let cache_str = cache.to_string_lossy().into_owned();
    let env = [(DEPS_CACHE_ENV, cache_str.as_str())];

    let lib_dir = root.join("fmt-lib");
    write_file(&lib_dir.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &lib_dir.join("src/acme/fmt.cljs"),
        "(ns acme.fmt\n  (:require [\"my-formatter\" :as fmt]))\n(defn banner [s] (fmt/shout s))\n",
    );

    let app_dir = root.join("app");
    write_file(
        &app_dir.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {acme/fmt {:local/root \"../fmt-lib\"}}}\n",
    );
    write_file(
        &app_dir.join("src/app/main.cljs"),
        "(ns app.main\n  (:require [acme.fmt :as f]))\n(js/console.log (f/banner \"npm-peer\"))\n",
    );

    let (js, _) = run_ok(
        &app_dir,
        &["compile", "--entry", "app.main", "--deps"],
        &env,
    );
    let wrapped = format!(
        "globalThis.lightCljsPackages = {{\"my-formatter\": {{shout: (s) => s.toUpperCase()}}}};\n{js}"
    );
    assert_eq!(run_node_script(&wrapped), "NPM-PEER");

    let (esm, _) = run_ok(
        &app_dir,
        &["release", "--entry", "app.main", "--deps", "--esm"],
        &env,
    );
    assert!(
        esm.contains("from \"my-formatter\""),
        "expected static ES import for my-formatter in --esm output:\n{esm}"
    );
}
