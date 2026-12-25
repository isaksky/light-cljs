//! Tests for `light-cljs deps` inspection, deterministic mixed-graph tree
//! rendering (local, Git, Maven), overrides, exclusions, skipped platform
//! coordinates, repeated nodes, source root origins, and missing-dependency
//! diagnostics.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use light_cljs::{
    canonical_path,
    dependency_graph::{
        CoordinateMetadata, DependencyEdge, DependencyTreeNode, ExclusionOrigin, MetadataProvider,
        OverridePin, ResolvedCoordinate, RootSpec, SkippedPlatformEdge, resolve_graph,
    },
    deps_tree::DepsInspectionReport,
    git_resolver::DEPS_CACHE_ENV,
    library_manifest::{GitCoordinate, LibraryName},
    maven_resolver::{
        M2_REPO_ENV, MavenResolver, maven_jar_relative_path, maven_pom_relative_path,
    },
    source_deps::{ResolveOptions, resolve_manifest_with_options},
};

use crate::temp_dir::TempDir;

// ---------------------------------------------------------------------------
// Fixture helpers

fn lib(name: &str) -> LibraryName {
    LibraryName::parse(name).expect("valid library name")
}

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(path, contents).expect("write fixture file");
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(path, bytes).expect("write fixture bytes");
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

fn simple_pom(
    group: &str,
    artifact: &str,
    version: &str,
    packaging: Option<&str>,
    deps_xml: &str,
) -> String {
    let packaging_tag = packaging
        .map(|p| format!("  <packaging>{p}</packaging>\n"))
        .unwrap_or_default();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>{group}</groupId>
  <artifactId>{artifact}</artifactId>
  <version>{version}</version>
{packaging_tag}  <dependencies>
{deps_xml}
  </dependencies>
</project>
"#
    )
}

fn install_m2_pom(m2_dir: &Path, library: &str, version: &str, pom_xml: &str) {
    let coord = lib(library);
    let rel = maven_pom_relative_path(&coord, version).expect("valid pom path");
    write_bytes(&m2_dir.join(rel), pom_xml.as_bytes());
}

fn install_m2_artifact(
    m2_dir: &Path,
    library: &str,
    version: &str,
    pom_xml: &str,
    jar_entries: &[(&str, &[u8])],
) {
    install_m2_pom(m2_dir, library, version, pom_xml);
    let coord = lib(library);
    let jar_rel = maven_jar_relative_path(&coord, version).expect("valid jar path");
    write_bytes(&m2_dir.join(jar_rel), &build_jar(jar_entries));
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

fn run_cli(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
    cmd.args(args)
        .current_dir(dir)
        .env_remove("LIGHT_CLJS")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().expect("run light-cljs")
}

fn run_ok(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> String {
    let out = run_cli(dir, args, env);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "expected success for {args:?} in {}:\nstdout:\n{stdout}\nstderr:\n{stderr}",
        dir.display()
    );
    assert!(
        stderr.is_empty(),
        "expected empty stderr for {args:?}, got:\n{stderr}"
    );
    stdout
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
    assert!(
        stdout.is_empty(),
        "expected empty stdout on failure for {args:?}, got:\n{stdout}"
    );
    stderr
}

// ---------------------------------------------------------------------------
// 1. Deterministic mixed local, Git, and Maven graph inspection via CLI

#[test]
fn mixed_local_git_and_maven_graph_is_deterministic_without_compiling() {
    let tmp = TempDir::new("deps-tree-mixed");
    let root = canonical_path::canonicalize(&*tmp).expect("canonical temp root");
    let cache_dir = root.join("deps-cache");
    let m2_dir = root.join("m2");

    // Local source-only library (no deps.edn, only src/).
    let source_only_dir = root.join("libs").join("source-only");
    write_file(
        &source_only_dir.join("src/so/core.cljs"),
        "(ns so.core)\n(def v 1)\n",
    );

    // Local manifest library with two :paths and two dependencies (one overridden).
    let local_ui_dir = root.join("libs").join("local-ui");
    write_file(
        &local_ui_dir.join("deps.edn"),
        r#"{:paths ["src" "extra"]
 :deps {acme/source-only {:local/root "../source-only"}
        vendor/shared {:mvn/version "1.0.0"}}}
"#,
    );
    write_file(
        &local_ui_dir.join("src/ui/core.cljs"),
        "(ns ui.core)\n(def ok true)\n",
    );
    write_file(
        &local_ui_dir.join("extra/ui/extra.cljs"),
        "(ns ui.extra)\n(def extra true)\n",
    );

    // Local override replacing vendor/shared {:mvn/version "1.0.0"}.
    let shared_override_dir = root.join("libs").join("shared-override");
    write_file(
        &shared_override_dir.join("deps.edn"),
        "{:paths [\"src\"]}\n",
    );
    write_file(
        &shared_override_dir.join("src/vendor/shared.lcljs"),
        "(ns vendor.shared)\n(def patched true)\n",
    );

    // Fixture Maven artifacts installed in isolated ~/.m2:
    // - vendor/leaf 0.5.0 (JAR with .cljs)
    // - vendor/jvm-only 1.0.0 (JAR with only .clj, no CLJS sources)
    // - vendor/bom-agg 1.0.0 (POM-only aggregator depending on vendor/jvm-only)
    // - vendor/direct 2.0.0 (JAR depending on vendor/leaf 0.5.0)
    // - vendor/widgets 1.2.3 (JAR depending on org.clojure/clojure,
    //   org.clojure/clojurescript, vendor/excluded-dep, vendor/shared 1.0.0,
    //   vendor/leaf 0.5.0, vendor/bom-agg 1.0.0)
    install_m2_artifact(
        &m2_dir,
        "vendor/leaf",
        "0.5.0",
        &simple_pom("vendor", "leaf", "0.5.0", None, ""),
        &[("vendor/leaf.cljs", b"(ns vendor.leaf)\n(def leaf 1)\n")],
    );
    install_m2_artifact(
        &m2_dir,
        "vendor/jvm-only",
        "1.0.0",
        &simple_pom("vendor", "jvm-only", "1.0.0", None, ""),
        &[(
            "vendor/jvm_only.clj",
            b"(ns vendor.jvm-only)\n(def jvm 1)\n",
        )],
    );
    install_m2_pom(
        &m2_dir,
        "vendor/bom-agg",
        "1.0.0",
        &simple_pom(
            "vendor",
            "bom-agg",
            "1.0.0",
            Some("pom"),
            r#"    <dependency>
      <groupId>vendor</groupId>
      <artifactId>jvm-only</artifactId>
      <version>1.0.0</version>
    </dependency>"#,
        ),
    );
    install_m2_artifact(
        &m2_dir,
        "vendor/direct",
        "2.0.0",
        &simple_pom(
            "vendor",
            "direct",
            "2.0.0",
            None,
            r#"    <dependency>
      <groupId>vendor</groupId>
      <artifactId>leaf</artifactId>
      <version>0.5.0</version>
    </dependency>"#,
        ),
        &[("vendor/direct.cljs", b"(ns vendor.direct)\n(def v 2)\n")],
    );
    install_m2_artifact(
        &m2_dir,
        "vendor/widgets",
        "1.2.3",
        &simple_pom(
            "vendor",
            "widgets",
            "1.2.3",
            None,
            r#"    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojure</artifactId>
      <version>1.12.0</version>
    </dependency>
    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojurescript</artifactId>
      <version>1.11.132</version>
      <scope>runtime</scope>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>excluded-dep</artifactId>
      <version>0.1.0</version>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>shared</artifactId>
      <version>1.0.0</version>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>leaf</artifactId>
      <version>0.5.0</version>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>bom-agg</artifactId>
      <version>1.0.0</version>
    </dependency>"#,
        ),
        &[("vendor/widgets.cljs", b"(ns vendor.widgets)\n(def w 1)\n")],
    );

    // Local Git repository with `:deps/root "compat"` depending on vendor/widgets
    // and requesting vendor/direct 1.0.0 (which the root pin 2.0.0 overrides).
    let git_repo = root.join("repos/compat.git");
    init_repo(&git_repo);
    write_file(
        &git_repo.join("compat/deps.edn"),
        r#"{:paths ["src"]
 :deps {vendor/widgets {:mvn/version "1.2.3"}
        vendor/direct {:mvn/version "1.0.0"}}}
"#,
    );
    write_file(
        &git_repo.join("compat/src/vendor/widgets.lcljs"),
        "(ns vendor.widgets)\n(def patched true)\n",
    );
    let git_sha = commit_all(&git_repo, "initial compat lib");
    let git_url = file_url(&git_repo);

    // Application directory with deliberately uncompilable .cljs to prove no compilation runs.
    let app_dir = root.join("app");
    write_file(&app_dir.join("src/app/broken.cljs"), "(ns app.broken (\n");
    write_file(&app_dir.join("dev-src/app/dev.cljs"), "(ns app.dev (\n");
    write_file(
        &app_dir.join("light-cljs.edn"),
        r#"{:source-paths ["src"]
 :deps {:aliases [:dev]}
 :builds {:app {:target :esm
                :output-dir "out/app"
                :modules {:main {:entries [app.broken]}}}}}
"#,
    );
    let deps_edn_order_a = format!(
        r#"{{:paths ["src"]
 :deps {{acme/compat {{:git/url "{git_url}" :git/sha "{git_sha}" :deps/root "compat" :exclusions [vendor/excluded-dep]}}
        vendor/direct {{:mvn/version "2.0.0"}}}}
 :aliases {{:dev {{:extra-paths ["dev-src"]
                 :extra-deps {{acme/local-ui {{:local/root "../libs/local-ui"}}}}
                 :override-deps {{vendor/shared {{:local/root "../libs/shared-override"}}
                                 vendor/unused {{:local/root "../libs/unused"}}}}}}}}}}
"#
    );
    write_file(&app_dir.join("deps.edn"), &deps_edn_order_a);

    let cache_str = cache_dir.to_string_lossy().into_owned();
    let m2_str = m2_dir.to_string_lossy().into_owned();
    let env = [
        (DEPS_CACHE_ENV, cache_str.as_str()),
        (M2_REPO_ENV, m2_str.as_str()),
    ];

    let output_first = run_ok(&app_dir, &["deps"], &env);
    let output_second = run_ok(&app_dir, &["deps"], &env);
    assert_eq!(
        output_first, output_second,
        "repeated invocations must produce identical deterministic output"
    );

    // Running from a subdirectory discovers light-cljs.edn and yields identical output.
    let subdir = app_dir.join("src/app");
    let output_from_subdir = run_ok(&subdir, &["deps"], &env);
    assert_eq!(output_first, output_from_subdir);

    // Shuffling declaration order in deps.edn yields identical output.
    let deps_edn_order_b = format!(
        r#"{{:paths ["src"]
 :deps {{vendor/direct {{:mvn/version "2.0.0"}}
        acme/compat {{:git/url "{git_url}" :git/sha "{git_sha}" :deps/root "compat" :exclusions [vendor/excluded-dep]}}}}
 :aliases {{:dev {{:extra-paths ["dev-src"]
                 :extra-deps {{acme/local-ui {{:local/root "../libs/local-ui"}}}}
                 :override-deps {{vendor/unused {{:local/root "../libs/unused"}}
                                 vendor/shared {{:local/root "../libs/shared-override"}}}}}}}}}}
"#
    );
    write_file(&app_dir.join("deps.edn"), &deps_edn_order_b);
    let output_reordered = run_ok(&app_dir, &["deps"], &env);
    assert_eq!(
        output_first, output_reordered,
        "output must be deterministic regardless of :deps/:override-deps declaration order"
    );

    // Verify no compiler cache directory was created (proving no compilation ran).
    assert!(
        !app_dir.join(".light-cljs").exists(),
        "light-cljs deps must not compile or create .light-cljs"
    );

    // Verify every required section and provenance detail in the rendered report.
    let expected_override_coord = format!(
        "{{:local/root {:?}}}",
        shared_override_dir.display().to_string()
    );
    let expected_local_ui_coord =
        format!("{{:local/root {:?}}}", local_ui_dir.display().to_string());
    let expected_source_only_coord = format!(
        "{{:local/root {:?}}}",
        source_only_dir.display().to_string()
    );

    for needle in [
        &format!("Config: {}", app_dir.join("light-cljs.edn").display()),
        &format!("Manifest: {}", app_dir.join("deps.edn").display()),
        "Aliases: :dev",
        "Dependency tree:",
        "project",
        // Direct roots (Git, Local, Maven)
        &format!(
            "├── acme/compat {{:git/url \"{git_url}\" :git/sha \"{git_sha}\" :deps/root \"compat\"}} [root]"
        ),
        &format!("├── acme/local-ui {expected_local_ui_coord} [root]"),
        "└── vendor/direct {:mvn/version \"2.0.0\"} [root]",
        // Root pin overriding a transitive Maven coordinate (marked repeated under acme/compat)
        "├── vendor/direct {:mvn/version \"2.0.0\"} [root override; replaced {:mvn/version \"1.0.0\"}; repeated]",
        // Transitive Maven library with skipped platform coordinates, exclusion, override, and diamond leaf
        "└── vendor/widgets {:mvn/version \"1.2.3\"}",
        "├── org.clojure/clojure {:mvn/version \"1.12.0\"} [skipped platform (compile)]",
        "├── org.clojure/clojurescript {:mvn/version \"1.11.132\"} [skipped platform (runtime)]",
        "├── vendor/bom-agg {:mvn/version \"1.0.0\"}",
        "└── vendor/jvm-only {:mvn/version \"1.0.0\"}",
        "├── vendor/excluded-dep {:mvn/version \"0.1.0\"} [excluded by root acme/compat]",
        "├── vendor/leaf {:mvn/version \"0.5.0\"} [repeated]",
        // Override replacing transitive vendor/shared 1.0.0 (primary under acme/local-ui, repeated under vendor/widgets)
        &format!(
            "└── vendor/shared {expected_override_coord} [override; replaced {{:mvn/version \"1.0.0\"}}]"
        ),
        &format!(
            "└── vendor/shared {expected_override_coord} [override; replaced {{:mvn/version \"1.0.0\"}}; repeated]"
        ),
        // Source-only local library
        &format!("├── acme/source-only {expected_source_only_coord}"),
        // Unused override
        "Unused overrides (1):",
        "vendor/unused",
        // Selected coordinates summary with artifact notes
        "Selected coordinates (9):",
        "vendor/bom-agg {:mvn/version \"1.0.0\"} [transitive; packaging: pom]",
        "vendor/jvm-only {:mvn/version \"1.0.0\"} [transitive; no ClojureScript sources]",
        "vendor/direct {:mvn/version \"2.0.0\"} [root; replaced {:mvn/version \"1.0.0\"}]",
        &format!(
            "vendor/shared {expected_override_coord} [override; replaced {{:mvn/version \"1.0.0\"}}]"
        ),
        // Source roots with merged & deduplicated origins
        &format!(
            "1. {} <- light-cljs.edn :source-paths (also: deps.edn :paths \"src\")",
            app_dir.join("src").display()
        ),
        &format!(
            "2. {} <- deps.edn :aliases :dev :extra-paths \"dev-src\"",
            app_dir.join("dev-src").display()
        ),
        "<- acme/compat (git :paths \"src\")",
        &format!(
            "{} <- acme/local-ui (local :paths \"src\")",
            local_ui_dir.join("src").display()
        ),
        &format!(
            "{} <- acme/local-ui (local :paths \"extra\")",
            local_ui_dir.join("extra").display()
        ),
        &format!(
            "{} <- acme/source-only (local source-only \"src\")",
            source_only_dir.join("src").display()
        ),
        &format!(
            "{} <- vendor/shared (local :paths \"src\")",
            shared_override_dir.join("src").display()
        ),
        "<- vendor/direct (maven jar 2.0.0)",
        "<- vendor/widgets (maven jar 1.2.3)",
        "<- vendor/leaf (maven jar 0.5.0)",
    ] {
        assert!(
            output_first.contains(needle),
            "expected output to contain {needle:?}\nfull output:\n{output_first}"
        );
    }
}

// ---------------------------------------------------------------------------
// 2. Per-path exclusions, wildcard exclusions, override exclusions, and
//    repeated nodes in diamond graphs

#[derive(Default)]
struct FakeProvider {
    entries: std::collections::BTreeMap<(LibraryName, ResolvedCoordinate), CoordinateMetadata>,
}

impl FakeProvider {
    fn insert(&mut self, name: &str, coord: ResolvedCoordinate, metadata: CoordinateMetadata) {
        self.entries.insert((lib(name), coord), metadata);
    }
}

impl MetadataProvider for FakeProvider {
    type Error = String;

    fn load(
        &mut self,
        library: &LibraryName,
        coordinate: &ResolvedCoordinate,
    ) -> Result<CoordinateMetadata, Self::Error> {
        self.entries
            .iter()
            .find(|((entry_lib, entry_coord), _)| {
                entry_lib == library && entry_coord.same_pin(coordinate)
            })
            .map(|(_, metadata)| metadata.clone())
            .ok_or_else(|| format!("missing fake metadata for {library} ({coordinate})"))
    }
}

#[test]
fn tree_tracks_per_path_and_wildcard_exclusions_across_repeated_diamonds() {
    // Case A: first branch (acme/a) excludes `vendor/*`, second branch (acme/b)
    // does not — so `vendor/c` is shown as excluded under `acme/a -> acme/shared`
    // and newly expanded under `acme/b -> acme/shared [repeated]`.
    let mut provider = FakeProvider::default();
    provider.insert(
        "acme/a",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/shared"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/b",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/shared"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/shared",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![
            DependencyEdge::new(lib("vendor/c"), ResolvedCoordinate::maven("1.0.0")),
            DependencyEdge::new(lib("other/d"), ResolvedCoordinate::maven("1.0.0")),
        ])
        .with_skipped_platform([SkippedPlatformEdge {
            library: lib("org.clojure/clojure"),
            version: None,
            scope: Some("compile".to_owned()),
        }]),
    );
    provider.insert(
        "vendor/c",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("vendor/leaf"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "vendor/leaf",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![]),
    );
    provider.insert(
        "other/d",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![]),
    );

    let root = RootSpec::new(vec![
        DependencyEdge::new(lib("acme/a"), ResolvedCoordinate::maven("1.0.0"))
            .with_exclusions([lib("vendor/*")]),
        DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0")),
    ])
    .with_override(
        lib("vendor/c"),
        OverridePin::new(ResolvedCoordinate::maven("2.0.0")).with_exclusions([lib("vendor/leaf")]),
    );
    provider.insert(
        "vendor/c",
        ResolvedCoordinate::maven("2.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("vendor/leaf"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );

    let graph = resolve_graph(&root, &mut provider).expect("resolve graph");
    assert_eq!(graph.tree.len(), 2);

    // Check acme/a -> acme/shared has excluded vendor/c (wildcard) + skipped org.clojure/clojure.
    let DependencyTreeNode::Selected {
        children: a_children,
        ..
    } = &graph.tree[0]
    else {
        panic!("expected acme/a selected node");
    };
    let DependencyTreeNode::Selected {
        repeated: shared_a_repeated,
        children: shared_a_children,
        ..
    } = &a_children[0]
    else {
        panic!("expected acme/shared under acme/a");
    };
    assert!(!shared_a_repeated);
    assert!(shared_a_children.iter().any(|node| matches!(
        node,
        DependencyTreeNode::Excluded {
            library,
            pattern,
            excluded_by,
            ..
        } if library == &lib("vendor/c")
            && pattern == &lib("vendor/*")
            && excluded_by == &ExclusionOrigin::RootDependency(lib("acme/a"))
    )));
    assert!(shared_a_children.iter().any(|node| matches!(
        node,
        DependencyTreeNode::SkippedPlatform {
            library,
            version: None,
            ..
        } if library == &lib("org.clojure/clojure")
    )));

    // Check acme/b -> acme/shared is repeated and unlocks vendor/c (overridden to 2.0.0)
    // whose own :override-deps exclusion suppresses vendor/leaf.
    let DependencyTreeNode::Selected {
        children: b_children,
        ..
    } = &graph.tree[1]
    else {
        panic!("expected acme/b selected node");
    };
    let DependencyTreeNode::Selected {
        repeated: shared_b_repeated,
        children: shared_b_children,
        ..
    } = &b_children[0]
    else {
        panic!("expected acme/shared under acme/b");
    };
    assert!(*shared_b_repeated);
    assert_eq!(shared_b_children.len(), 1);
    let DependencyTreeNode::Selected {
        library: c_lib,
        overridden: c_overridden,
        children: c_children,
        ..
    } = &shared_b_children[0]
    else {
        panic!("expected unlocked vendor/c under repeated acme/shared");
    };
    assert_eq!(c_lib, &lib("vendor/c"));
    assert!(*c_overridden);
    assert!(matches!(
        &c_children[0],
        DependencyTreeNode::Excluded {
            library,
            excluded_by,
            ..
        } if library == &lib("vendor/leaf")
            && excluded_by == &ExclusionOrigin::OverridePin(lib("vendor/c"))
    ));

    // Render report and check exact text markers.
    let report = DepsInspectionReport {
        config: None,
        resolved: Some(light_cljs::source_deps::ResolvedDependencies {
            root_manifest: PathBuf::from("/proj/deps.edn"),
            root_dir: PathBuf::from("/proj"),
            active_aliases: Vec::new(),
            graph,
            source_roots: Vec::new(),
            source_root_entries: Vec::new(),
            library_notes: std::collections::BTreeMap::new(),
            absent_default_dirs: Vec::new(),
            declared_path_targets: Vec::new(),
        }),
        source_roots: Vec::new(),
        inactive_hint: None,
    }
    .render();

    for expected in [
        "org.clojure/clojure [skipped platform (compile)]",
        "vendor/c {:mvn/version \"1.0.0\"} [excluded (vendor/*) by root acme/a]",
        "acme/shared {:mvn/version \"1.0.0\"} [repeated]",
        "vendor/c {:mvn/version \"2.0.0\"} [override; replaced {:mvn/version \"1.0.0\"}]",
        "vendor/leaf {:mvn/version \"1.0.0\"} [excluded by :override-deps vendor/c]",
    ] {
        assert!(
            report.contains(expected),
            "expected {expected:?} in report:\n{report}"
        );
    }

    // Case B: reverse exclusion order (first branch allows vendor/c, second branch excludes it).
    let root_rev = RootSpec::new(vec![
        DependencyEdge::new(lib("acme/a"), ResolvedCoordinate::maven("1.0.0")),
        DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0"))
            .with_exclusions([lib("vendor/c")]),
    ]);
    let graph_rev = resolve_graph(&root_rev, &mut provider).expect("resolve reversed graph");
    let DependencyTreeNode::Selected {
        children: b_rev_children,
        ..
    } = &graph_rev.tree[1]
    else {
        panic!("expected acme/b in reversed graph");
    };
    let DependencyTreeNode::Selected {
        repeated,
        children: shared_b_rev_children,
        ..
    } = &b_rev_children[0]
    else {
        panic!("expected repeated acme/shared under acme/b");
    };
    assert!(*repeated);
    assert!(matches!(
        shared_b_rev_children.as_slice(),
        [DependencyTreeNode::Excluded { library, excluded_by, .. }]
            if library == &lib("vendor/c")
                && excluded_by == &ExclusionOrigin::RootDependency(lib("acme/b"))
    ));
}

fn collect_primary_counts(
    nodes: &[DependencyTreeNode],
    counts: &mut std::collections::BTreeMap<LibraryName, usize>,
) {
    for node in nodes {
        if let DependencyTreeNode::Selected {
            library,
            repeated,
            children,
            ..
        } = node
        {
            if !*repeated {
                *counts.entry(library.clone()).or_insert(0) += 1;
            }
            collect_primary_counts(children, counts);
        }
    }
}

fn assert_primary_invariant(graph: &light_cljs::dependency_graph::ResolvedGraph) {
    let mut counts = std::collections::BTreeMap::new();
    collect_primary_counts(&graph.tree, &mut counts);
    let expected: std::collections::BTreeMap<LibraryName, usize> = graph
        .libraries
        .iter()
        .map(|entry| (entry.library.clone(), 1))
        .collect();
    assert_eq!(
        counts, expected,
        "every selected library must appear as a non-repeated primary node exactly once"
    );
}

#[test]
fn tree_preserves_deeper_exclusion_differences_across_repeated_branches() {
    // Regression (Blocker 1): a excludes leaf, b excludes nothing, both reach
    // shared -> mid -> leaf (and unrelated shared -> other). Under b/shared
    // [repeated], mid [repeated] must be traversed so selected leaf appears as
    // a primary node, while unrelated other is not duplicated.
    let mut provider = FakeProvider::default();
    provider.insert(
        "acme/a",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/shared"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/b",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/shared"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/shared",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![
            DependencyEdge::new(lib("acme/mid"), ResolvedCoordinate::maven("1.0.0")),
            DependencyEdge::new(lib("acme/other"), ResolvedCoordinate::maven("1.0.0")),
        ]),
    );
    provider.insert(
        "acme/mid",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/leaf"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/leaf",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![]),
    );
    provider.insert(
        "acme/other",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![]),
    );

    let root = RootSpec::new(vec![
        DependencyEdge::new(lib("acme/a"), ResolvedCoordinate::maven("1.0.0"))
            .with_exclusions([lib("acme/leaf")]),
        DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0")),
    ]);

    let graph = resolve_graph(&root, &mut provider).expect("resolve deeper-exclusion graph");
    assert!(graph.contains(&lib("acme/leaf")));
    assert_primary_invariant(&graph);

    // Under acme/a: shared (primary) -> mid (primary) -> leaf [excluded by root acme/a]
    let DependencyTreeNode::Selected {
        children: a_children,
        ..
    } = &graph.tree[0]
    else {
        panic!("expected acme/a");
    };
    let DependencyTreeNode::Selected {
        repeated: shared_a_repeated,
        children: shared_a_children,
        ..
    } = &a_children[0]
    else {
        panic!("expected acme/shared under acme/a");
    };
    assert!(!shared_a_repeated);
    let DependencyTreeNode::Selected {
        library: mid_a_lib,
        repeated: mid_a_repeated,
        children: mid_a_children,
        ..
    } = &shared_a_children[0]
    else {
        panic!("expected acme/mid under acme/a -> acme/shared");
    };
    assert_eq!(mid_a_lib, &lib("acme/mid"));
    assert!(!mid_a_repeated);
    assert!(matches!(
        mid_a_children.as_slice(),
        [DependencyTreeNode::Excluded { library, excluded_by, .. }]
            if library == &lib("acme/leaf")
                && excluded_by == &ExclusionOrigin::RootDependency(lib("acme/a"))
    ));

    // Under acme/b: shared [repeated] -> mid [repeated] -> leaf (primary), and no acme/other.
    let DependencyTreeNode::Selected {
        children: b_children,
        ..
    } = &graph.tree[1]
    else {
        panic!("expected acme/b");
    };
    let DependencyTreeNode::Selected {
        repeated: shared_b_repeated,
        children: shared_b_children,
        ..
    } = &b_children[0]
    else {
        panic!("expected acme/shared under acme/b");
    };
    assert!(*shared_b_repeated);
    assert_eq!(
        shared_b_children.len(),
        1,
        "only acme/mid should appear under b/shared, not unrelated acme/other: {shared_b_children:#?}"
    );
    let DependencyTreeNode::Selected {
        library: mid_b_lib,
        repeated: mid_b_repeated,
        children: mid_b_children,
        ..
    } = &shared_b_children[0]
    else {
        panic!("expected acme/mid under acme/b -> acme/shared");
    };
    assert_eq!(mid_b_lib, &lib("acme/mid"));
    assert!(*mid_b_repeated);
    assert!(matches!(
        mid_b_children.as_slice(),
        [DependencyTreeNode::Selected { library, repeated: false, children, .. }]
            if library == &lib("acme/leaf") && children.is_empty()
    ));

    // Reverse direction: a excludes nothing, b excludes deeper leaf.
    let root_rev = RootSpec::new(vec![
        DependencyEdge::new(lib("acme/a"), ResolvedCoordinate::maven("1.0.0")),
        DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0"))
            .with_exclusions([lib("acme/leaf")]),
    ]);
    let graph_rev = resolve_graph(&root_rev, &mut provider).expect("resolve reversed deeper graph");
    assert_primary_invariant(&graph_rev);
    let DependencyTreeNode::Selected {
        children: b_rev_children,
        ..
    } = &graph_rev.tree[1]
    else {
        panic!("expected acme/b in reversed graph");
    };
    let DependencyTreeNode::Selected {
        repeated: true,
        children: shared_b_rev_children,
        ..
    } = &b_rev_children[0]
    else {
        panic!("expected repeated acme/shared under acme/b");
    };
    assert_eq!(shared_b_rev_children.len(), 1);
    let DependencyTreeNode::Selected {
        library: mid_rev_lib,
        repeated: true,
        children: mid_rev_children,
        ..
    } = &shared_b_rev_children[0]
    else {
        panic!("expected repeated acme/mid under reversed b/shared");
    };
    assert_eq!(mid_rev_lib, &lib("acme/mid"));
    assert!(matches!(
        mid_rev_children.as_slice(),
        [DependencyTreeNode::Excluded { library, excluded_by, .. }]
            if library == &lib("acme/leaf")
                && excluded_by == &ExclusionOrigin::RootDependency(lib("acme/b"))
    ));

    // Depth-asymmetric 3-branch diamond:
    //   a -> p1 -> p2 -> shared (depth 4, no exclusions)
    //   b (excludes leaf) -> shared (depth 2, primary for shared & mid)
    //   c -> q1 -> shared (depth 3, no exclusions, primary for leaf)
    provider.insert(
        "acme/a2",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/p1"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/p1",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/p2"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/p2",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/shared"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/c",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/q1"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/q1",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/shared"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    let root_asym = RootSpec::new(vec![
        DependencyEdge::new(lib("acme/a2"), ResolvedCoordinate::maven("1.0.0")),
        DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0"))
            .with_exclusions([lib("acme/leaf")]),
        DependencyEdge::new(lib("acme/c"), ResolvedCoordinate::maven("1.0.0")),
    ]);
    let graph_asym = resolve_graph(&root_asym, &mut provider).expect("resolve asymmetric diamond");
    assert_primary_invariant(&graph_asym);

    // Deeper unlock when leaf's primary path is via a separate root c -> leaf:
    // b -> shared [repeated] -> mid [repeated] -> leaf [repeated] still shows
    // the unlocked edge, while a third identical branch d -> shared [repeated]
    // does not duplicate it again.
    provider.insert(
        "acme/c_leaf",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/leaf"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    provider.insert(
        "acme/d",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/shared"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    let root_ext_primary = RootSpec::new(vec![
        DependencyEdge::new(lib("acme/a"), ResolvedCoordinate::maven("1.0.0"))
            .with_exclusions([lib("acme/leaf")]),
        DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0")),
        DependencyEdge::new(lib("acme/c_leaf"), ResolvedCoordinate::maven("1.0.0")),
        DependencyEdge::new(lib("acme/d"), ResolvedCoordinate::maven("1.0.0")),
    ]);
    let graph_ext =
        resolve_graph(&root_ext_primary, &mut provider).expect("resolve external-primary unlock");
    assert_primary_invariant(&graph_ext);
    let DependencyTreeNode::Selected {
        children: b_ext_children,
        ..
    } = &graph_ext.tree[1]
    else {
        panic!("expected acme/b");
    };
    let DependencyTreeNode::Selected {
        repeated: true,
        children: shared_b_ext_children,
        ..
    } = &b_ext_children[0]
    else {
        panic!("expected repeated acme/shared under acme/b");
    };
    assert_eq!(shared_b_ext_children.len(), 1);
    let DependencyTreeNode::Selected {
        library: mid_ext_lib,
        repeated: true,
        children: mid_ext_children,
        ..
    } = &shared_b_ext_children[0]
    else {
        panic!("expected repeated acme/mid under acme/b -> acme/shared");
    };
    assert_eq!(mid_ext_lib, &lib("acme/mid"));
    assert!(matches!(
        mid_ext_children.as_slice(),
        [DependencyTreeNode::Selected { library, repeated: true, children, .. }]
            if library == &lib("acme/leaf") && children.is_empty()
    ));
    let DependencyTreeNode::Selected {
        children: d_ext_children,
        ..
    } = &graph_ext.tree[3]
    else {
        panic!("expected acme/d");
    };
    assert!(matches!(
        d_ext_children.as_slice(),
        [DependencyTreeNode::Selected { library, repeated: true, children, .. }]
            if library == &lib("acme/shared") && children.is_empty()
    ));

    // Deep diamond ladder with deeper exclusion does not blow up exponentially.
    let mut ladder_provider = FakeProvider::default();
    let levels = 20usize;
    for i in 0..levels {
        let next_deps = if i + 1 == levels {
            vec![DependencyEdge::new(
                lib("acme/leaf"),
                ResolvedCoordinate::maven("1.0.0"),
            )]
        } else {
            vec![
                DependencyEdge::new(
                    lib(&format!("acme/l{}", i + 1)),
                    ResolvedCoordinate::maven("1.0.0"),
                ),
                DependencyEdge::new(
                    lib(&format!("acme/r{}", i + 1)),
                    ResolvedCoordinate::maven("1.0.0"),
                ),
            ]
        };
        ladder_provider.insert(
            &format!("acme/l{i}"),
            ResolvedCoordinate::maven("1.0.0"),
            CoordinateMetadata::new(next_deps.clone()),
        );
        ladder_provider.insert(
            &format!("acme/r{i}"),
            ResolvedCoordinate::maven("1.0.0"),
            CoordinateMetadata::new(next_deps),
        );
    }
    ladder_provider.insert(
        "acme/shared",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![
            DependencyEdge::new(lib("acme/l0"), ResolvedCoordinate::maven("1.0.0")),
            DependencyEdge::new(lib("acme/r0"), ResolvedCoordinate::maven("1.0.0")),
        ]),
    );
    ladder_provider.insert(
        "acme/leaf",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![]),
    );
    ladder_provider.insert(
        "acme/a",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/shared"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    ladder_provider.insert(
        "acme/b",
        ResolvedCoordinate::maven("1.0.0"),
        CoordinateMetadata::new(vec![DependencyEdge::new(
            lib("acme/shared"),
            ResolvedCoordinate::maven("1.0.0"),
        )]),
    );
    let ladder_root = RootSpec::new(vec![
        DependencyEdge::new(lib("acme/a"), ResolvedCoordinate::maven("1.0.0"))
            .with_exclusions([lib("acme/leaf")]),
        DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0")),
    ]);
    let ladder_graph =
        resolve_graph(&ladder_root, &mut ladder_provider).expect("resolve 20-level ladder");
    assert_primary_invariant(&ladder_graph);

    let ladder_root_rev = RootSpec::new(vec![
        DependencyEdge::new(lib("acme/a"), ResolvedCoordinate::maven("1.0.0")),
        DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0"))
            .with_exclusions([lib("acme/leaf")]),
    ]);
    let ladder_graph_rev = resolve_graph(&ladder_root_rev, &mut ladder_provider)
        .expect("resolve reversed 20-level ladder");
    assert_primary_invariant(&ladder_graph_rev);
}

#[test]
fn tree_matches_primary_paths_using_semantic_coordinate_identity() {
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let git_coord = |tag: Option<&str>, deps_root: Option<&str>| {
        ResolvedCoordinate::git(GitCoordinate {
            url: "https://example.com/shared.git".to_owned(),
            sha: sha.to_owned(),
            tag: tag.map(str::to_owned),
            deps_root: deps_root.map(str::to_owned),
        })
    };

    // Case 1: differing :git/tag annotations on the same pinned commit.
    // Case 2: equivalent :deps/root spellings ("packages/shared" vs "./packages//shared/").
    // Case 3: equivalent root-level :deps/root spellings (None vs Some("./")).
    let cases = [
        (
            "differing git tags",
            git_coord(Some("v1.0.0"), None),
            git_coord(Some("v1.0.0-alias"), None),
        ),
        (
            "equivalent subdir :deps/root spellings",
            git_coord(None, Some("packages/shared")),
            git_coord(None, Some("./packages//shared/")),
        ),
        (
            "equivalent repo-root :deps/root spellings",
            git_coord(Some("v1"), None),
            git_coord(Some("v2"), Some("./")),
        ),
    ];

    for (label, coord_a, coord_b) in cases {
        let mut provider = FakeProvider::default();
        provider.insert(
            "acme/a",
            ResolvedCoordinate::maven("1.0.0"),
            CoordinateMetadata::new(vec![DependencyEdge::new(
                lib("acme/shared"),
                coord_a.clone(),
            )]),
        );
        provider.insert(
            "acme/b",
            ResolvedCoordinate::maven("1.0.0"),
            CoordinateMetadata::new(vec![DependencyEdge::new(
                lib("acme/shared"),
                coord_b.clone(),
            )]),
        );
        provider.insert(
            "acme/shared",
            coord_a.clone(),
            CoordinateMetadata::new(vec![DependencyEdge::new(
                lib("acme/mid"),
                ResolvedCoordinate::maven("1.0.0"),
            )]),
        );
        provider.insert(
            "acme/mid",
            ResolvedCoordinate::maven("1.0.0"),
            CoordinateMetadata::new(vec![DependencyEdge::new(
                lib("acme/leaf"),
                ResolvedCoordinate::maven("1.0.0"),
            )]),
        );
        provider.insert(
            "acme/leaf",
            ResolvedCoordinate::maven("1.0.0"),
            CoordinateMetadata::new(vec![]),
        );

        // Subcase A: a excludes mid, b allows shared -> mid -> leaf.
        let root_excl_mid = RootSpec::new(vec![
            DependencyEdge::new(lib("acme/a"), ResolvedCoordinate::maven("1.0.0"))
                .with_exclusions([lib("acme/mid")]),
            DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0")),
        ]);
        let graph = resolve_graph(&root_excl_mid, &mut provider)
            .unwrap_or_else(|err| panic!("{label} (exclude mid): {err}"));
        assert_primary_invariant(&graph);

        let DependencyTreeNode::Selected {
            children: b_children,
            ..
        } = &graph.tree[1]
        else {
            panic!("{label}: expected acme/b");
        };
        let DependencyTreeNode::Selected {
            repeated: true,
            overridden: false,
            children: shared_b_children,
            ..
        } = &b_children[0]
        else {
            panic!("{label}: expected repeated non-overridden acme/shared under acme/b");
        };
        assert_eq!(
            shared_b_children.len(),
            1,
            "{label}: {shared_b_children:#?}"
        );
        let DependencyTreeNode::Selected {
            library: mid_lib,
            repeated: mid_repeated,
            children: mid_children,
            ..
        } = &shared_b_children[0]
        else {
            panic!("{label}: expected acme/mid under acme/b -> acme/shared");
        };
        assert_eq!(mid_lib, &lib("acme/mid"), "{label}");
        assert!(
            !mid_repeated,
            "{label}: acme/mid must be primary under b/shared, not repeated"
        );
        assert!(
            matches!(
                mid_children.as_slice(),
                [DependencyTreeNode::Selected { library, repeated: false, children, .. }]
                    if library == &lib("acme/leaf") && children.is_empty()
            ),
            "{label}: expected primary acme/leaf under acme/mid, got {mid_children:#?}"
        );

        // Subcase B (combined with Blocker 1): a excludes leaf, b allows shared -> mid -> leaf.
        let root_excl_leaf = RootSpec::new(vec![
            DependencyEdge::new(lib("acme/a"), ResolvedCoordinate::maven("1.0.0"))
                .with_exclusions([lib("acme/leaf")]),
            DependencyEdge::new(lib("acme/b"), ResolvedCoordinate::maven("1.0.0")),
        ]);
        let graph_leaf = resolve_graph(&root_excl_leaf, &mut provider)
            .unwrap_or_else(|err| panic!("{label} (exclude leaf): {err}"));
        assert_primary_invariant(&graph_leaf);
    }
}

// ---------------------------------------------------------------------------
// 3. CLI activation, build IDs, modes, config-merge, opt-in preservation, and
//    standalone deps.edn inspection

#[test]
fn cli_preserves_opt_in_and_supports_builds_modes_and_standalone_manifests() {
    let tmp = TempDir::new("deps-cli-modes");
    let root = canonical_path::canonicalize(&*tmp).expect("canonical temp root");

    // 3a. Project with light-cljs.edn where top-level :deps is OFF and an
    // unrelated invalid JVM deps.edn sits next to it.
    let jvm_proj = root.join("jvm-proj");
    write_file(&jvm_proj.join("src/app/main.cljs"), "(ns app.main)\n");
    write_file(
        &jvm_proj.join("deps.edn"),
        "{:deps {org.clojure/clojure {:mvn/version \"LATEST\"}}}\n",
    );
    write_file(
        &jvm_proj.join("light-cljs.edn"),
        r#"{:source-paths ["src"]
 :builds {:app {:target :esm
                :output-dir "out/app"
                :modules {:main {:entries [app.main]}}}}}
"#,
    );
    let inactive_out = run_ok(&jvm_proj, &["deps"], &[]);
    assert!(
        inactive_out.contains("Deps: inactive")
            && inactive_out.contains("light-cljs.edn :source-paths"),
        "expected inactive deps without reading JVM deps.edn, got:\n{inactive_out}"
    );
    let inactive_build = run_ok(&jvm_proj, &["deps", "app"], &[]);
    assert!(
        inactive_build.contains("(build :app, dev mode)")
            && inactive_build.contains("Deps: inactive"),
        "expected inactive build output, got:\n{inactive_build}"
    );

    // 3b. Project with per-mode :deps aliases and --config-merge.
    let lib_dev = root.join("libs/dev-helper");
    write_file(&lib_dev.join("src/dh/core.cljs"), "(ns dh.core)\n");
    let lib_prod = root.join("libs/prod-helper");
    write_file(&lib_prod.join("src/ph/core.cljs"), "(ns ph.core)\n");

    let modes_proj = root.join("modes-proj");
    write_file(&modes_proj.join("src/app/main.cljs"), "(ns app.main)\n");
    write_file(
        &modes_proj.join("deps.edn"),
        r#"{:paths ["src"]
 :aliases {:dev-alias {:extra-deps {acme/dev-helper {:local/root "../libs/dev-helper"}}}
           :prod-alias {:extra-deps {acme/prod-helper {:local/root "../libs/prod-helper"}}}}}
"#,
    );
    write_file(
        &modes_proj.join("light-cljs.edn"),
        r#"{:source-paths ["src"]
 :builds {:app {:target :esm
                :output-dir "out/app"
                :modules {:main {:entries [app.main]}}
                :dev {:deps {:aliases [:dev-alias]}}
                :release {:deps {:aliases [:prod-alias]}}}}}
"#,
    );

    // Top-level `light-cljs deps` hints about :app enabling :deps.
    let top_hint = run_ok(&modes_proj, &["deps"], &[]);
    assert!(
        top_hint.contains("Deps: inactive") && top_hint.contains(":app"),
        "expected build hint in:\n{top_hint}"
    );

    // Dev mode (default) selects :dev-alias.
    let dev_out = run_ok(&modes_proj, &["deps", ":app"], &[]);
    assert!(
        dev_out.contains("(build :app, dev mode)")
            && dev_out.contains("Aliases: :dev-alias")
            && dev_out.contains("acme/dev-helper")
            && !dev_out.contains("acme/prod-helper"),
        "unexpected dev mode output:\n{dev_out}"
    );

    // Release mode selects :prod-alias.
    let rel_out = run_ok(&modes_proj, &["deps", "app", "--mode", "release"], &[]);
    assert!(
        rel_out.contains("(build :app, release mode)")
            && rel_out.contains("Aliases: :prod-alias")
            && rel_out.contains("acme/prod-helper")
            && !rel_out.contains("acme/dev-helper"),
        "unexpected release mode output:\n{rel_out}"
    );

    // --config-merge overlays :deps {:aliases [...]} onto the build's existing aliases.
    let merged_out = run_ok(
        &modes_proj,
        &[
            "deps",
            "app",
            "--config-merge",
            "{:deps {:aliases [:prod-alias]}}",
        ],
        &[],
    );
    assert!(
        merged_out.contains("Aliases: :dev-alias, :prod-alias")
            && merged_out.contains("acme/dev-helper")
            && merged_out.contains("acme/prod-helper"),
        "unexpected --config-merge output:\n{merged_out}"
    );

    // CLI --deps-alias replaces configured aliases for the build.
    let cli_alias_out = run_ok(
        &modes_proj,
        &["deps", "app", "--deps-alias", "prod-alias"],
        &[],
    );
    assert!(
        cli_alias_out.contains("Aliases: :prod-alias")
            && cli_alias_out.contains("acme/prod-helper")
            && !cli_alias_out.contains("acme/dev-helper"),
        "unexpected --deps-alias output:\n{cli_alias_out}"
    );

    // Missing build ID lists defined builds.
    let missing_build_err = run_err(&modes_proj, &["deps", "nope"], &[]);
    assert!(
        missing_build_err.contains("no build :nope") && missing_build_err.contains(":app"),
        "expected missing build diagnostic, got:\n{missing_build_err}"
    );

    // --no-deps disables build :deps cleanly.
    let no_deps_out = run_ok(&modes_proj, &["deps", "app", "--no-deps"], &[]);
    assert!(
        no_deps_out.contains("Deps: inactive (disabled by --no-deps)"),
        "unexpected --no-deps output:\n{no_deps_out}"
    );

    // 3c. Standalone deps.edn project (no light-cljs.edn).
    let standalone = root.join("standalone");
    write_file(&standalone.join("src/s/core.cljs"), "(ns s.core)\n");
    write_file(&standalone.join("alt-src/s/alt.cljs"), "(ns s.alt)\n");
    write_file(
        &standalone.join("deps.edn"),
        "{:paths [\"src\"] :deps {acme/dev-helper {:local/root \"../libs/dev-helper\"}}}\n",
    );
    write_file(
        &standalone.join("custom.edn"),
        "{:paths [\"alt-src\"] :deps {}}\n",
    );

    let standalone_out = run_ok(&standalone, &["deps"], &[]);
    assert!(
        !standalone_out.contains("Config:")
            && standalone_out.contains(&format!(
                "Manifest: {}",
                standalone.join("deps.edn").display()
            ))
            && standalone_out.contains("acme/dev-helper")
            && standalone_out.contains("deps.edn :paths \"src\""),
        "unexpected standalone output:\n{standalone_out}"
    );

    let custom_out = run_ok(&standalone, &["deps", "--deps-file", "custom.edn"], &[]);
    assert!(
        custom_out.contains(&format!(
            "Manifest: {}",
            standalone.join("custom.edn").display()
        )) && custom_out.contains("project (no dependencies)")
            && custom_out.contains("Selected coordinates: none")
            && custom_out.contains("deps.edn :paths \"alt-src\""),
        "unexpected custom manifest output:\n{custom_out}"
    );

    let cli_roots_only = run_ok(
        &standalone,
        &["deps", "--source-paths", "alt-src", "--no-deps"],
        &[],
    );
    assert!(
        cli_roots_only.contains("Deps: inactive (disabled by --no-deps)")
            && cli_roots_only.contains("1. alt-src <- --source-paths"),
        "unexpected --source-paths --no-deps output:\n{cli_roots_only}"
    );
}

// ---------------------------------------------------------------------------
// 4. Actionable diagnostics for missing dependencies and invalid invocations

#[test]
fn actionable_diagnostics_for_missing_dependencies() {
    let tmp = TempDir::new("deps-missing-diag");
    let root = canonical_path::canonicalize(&*tmp).expect("canonical temp root");

    // 4a. Missing deps.edn in standalone directory.
    let empty_dir = root.join("empty");
    fs::create_dir_all(&empty_dir).unwrap();
    let missing_manifest_err = run_err(&empty_dir, &["deps"], &[]);
    assert!(
        missing_manifest_err.contains("no deps.edn found at")
            && missing_manifest_err.contains("--deps-file PATH"),
        "expected actionable missing deps.edn error, got:\n{missing_manifest_err}"
    );

    // 4b. Missing transitive :local/root reports library, coordinate, chain,
    // declaration file:line:column, and missing directory path.
    let lib_mid = root.join("libs").join("mid");
    write_file(&lib_mid.join("src/mid/core.cljs"), "(ns mid.core)\n");
    write_file(
        &lib_mid.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {vendor/missing {:local/root \"../does-not-exist\"}}}\n",
    );
    let local_app = root.join("app-missing-local");
    write_file(&local_app.join("src/app/core.cljs"), "(ns app.core)\n");
    write_file(
        &local_app.join("deps.edn"),
        "{:paths [\"src\"] :deps {acme/mid {:local/root \"../libs/mid\"}}}\n",
    );
    let missing_local_err = run_err(&local_app, &["deps"], &[]);
    for expected in [
        "vendor/missing",
        "via project -> acme/mid -> vendor/missing",
        &format!("declared at {}:2:24", lib_mid.join("deps.edn").display()),
        ":local/root directory does not exist",
        "does-not-exist",
    ] {
        assert!(
            missing_local_err.contains(expected),
            "expected {expected:?} in missing local error:\n{missing_local_err}"
        );
    }

    // 4c. Local library directory with neither deps.edn nor src/.
    let empty_lib = root.join("libs/empty-lib");
    fs::create_dir_all(&empty_lib).unwrap();
    let empty_lib_app = root.join("app-empty-lib");
    write_file(
        &empty_lib_app.join("deps.edn"),
        "{:paths []\n :deps {acme/empty {:local/root \"../libs/empty-lib\"}}}\n",
    );
    let missing_src_err = run_err(&empty_lib_app, &["deps"], &[]);
    for expected in [
        "acme/empty",
        "via project -> acme/empty",
        &format!(
            "declared at {}:2:20",
            empty_lib_app.join("deps.edn").display()
        ),
        "has no deps.edn and no default \"src\" directory",
    ] {
        assert!(
            missing_src_err.contains(expected),
            "expected {expected:?} in missing source-only src error:\n{missing_src_err}"
        );
    }

    // 4d. Missing Git commit SHA and missing :deps/root subdirectory report
    // library, chain, declaration site, and specific failure cause.
    let git_repo = root.join("repos/demo.git");
    init_repo(&git_repo);
    write_file(&git_repo.join("src/demo/core.cljs"), "(ns demo.core)\n");
    let valid_sha = commit_all(&git_repo, "init");
    let missing_sha = "0000000000000000000000000000000000000000";
    let git_app = root.join("app-missing-git");
    write_file(
        &git_app.join("deps.edn"),
        &format!(
            "{{:paths []\n :deps {{acme/demo {{:git/url \"{}\" :git/sha \"{missing_sha}\"}}}}}}\n",
            file_url(&git_repo)
        ),
    );
    let cache_dir = root.join("git-cache");
    let cache_str = cache_dir.to_string_lossy().into_owned();
    let missing_git_err = run_err(&git_app, &["deps"], &[(DEPS_CACHE_ENV, cache_str.as_str())]);
    for expected in [
        "acme/demo",
        "via project -> acme/demo",
        &format!("declared at {}:2:19", git_app.join("deps.edn").display()),
        missing_sha,
    ] {
        assert!(
            missing_git_err.contains(expected),
            "expected {expected:?} in missing Git commit error:\n{missing_git_err}"
        );
    }

    let git_subdir_app = root.join("app-missing-deps-root");
    write_file(
        &git_subdir_app.join("deps.edn"),
        &format!(
            "{{:paths []\n :deps {{acme/demo {{:git/url \"{}\" :git/sha \"{valid_sha}\" :deps/root \"no-such-subdir\"}}}}}}\n",
            file_url(&git_repo)
        ),
    );
    let missing_subdir_err = run_err(
        &git_subdir_app,
        &["deps"],
        &[(DEPS_CACHE_ENV, cache_str.as_str())],
    );
    for expected in [
        "acme/demo",
        "via project -> acme/demo",
        &format!(
            "declared at {}:2:19",
            git_subdir_app.join("deps.edn").display()
        ),
        ":deps/root \"no-such-subdir\" does not exist",
    ] {
        assert!(
            missing_subdir_err.contains(expected),
            "expected {expected:?} in missing :deps/root error:\n{missing_subdir_err}"
        );
    }

    // Missing declared :paths directory in deps.edn reports exact location.
    let missing_path_app = root.join("app-missing-path");
    write_file(
        &missing_path_app.join("deps.edn"),
        "{:paths [\"missing-src\"]}\n",
    );
    let missing_path_err = run_err(&missing_path_app, &["deps"], &[]);
    assert!(
        missing_path_err.contains("deps.edn:1:10")
            && missing_path_err.contains("source path \"missing-src\"")
            && missing_path_err.contains("does not exist"),
        "expected located missing :paths error, got:\n{missing_path_err}"
    );

    // 4e. Missing transitive Maven artifact (offline fixture, no network) reports
    // library, coordinate, full chain, declaring cached POM, and Maven not-found cause.
    let m2_dir = root.join("m2-missing");
    install_m2_artifact(
        &m2_dir,
        "vendor/parent-lib",
        "1.0.0",
        &simple_pom(
            "vendor",
            "parent-lib",
            "1.0.0",
            None,
            r#"    <dependency>
      <groupId>vendor</groupId>
      <artifactId>ghost</artifactId>
      <version>9.9.9</version>
    </dependency>"#,
        ),
        &[("vendor/parent_lib.cljs", b"(ns vendor.parent-lib)\n")],
    );
    let maven_app = root.join("app-missing-maven");
    let maven_manifest = maven_app.join("deps.edn");
    write_file(
        &maven_manifest,
        "{:paths [] :deps {vendor/parent-lib {:mvn/version \"1.0.0\"}}}\n",
    );
    let offline_opts = ResolveOptions::new().with_maven_resolver(
        MavenResolver::new(root.join("maven-cache"))
            .with_m2_repo(&m2_dir)
            .with_repositories(vec![]),
    );
    let missing_maven_err = resolve_manifest_with_options(&maven_manifest, &offline_opts)
        .unwrap_err()
        .to_string();
    for expected in [
        "vendor/ghost",
        "{:mvn/version \"9.9.9\"}",
        "via project -> vendor/parent-lib -> vendor/ghost",
        "declared at",
        "parent-lib-1.0.0.pom",
        "Maven pom artifact for vendor/ghost 9.9.9 was not found",
    ] {
        assert!(
            missing_maven_err.contains(expected),
            "expected {expected:?} in missing Maven error:\n{missing_maven_err}"
        );
    }

    // 4f. Missing alias and CLI usage errors.
    let alias_app = root.join("app-alias");
    write_file(
        &alias_app.join("deps.edn"),
        "{:paths [] :aliases {:dev {:extra-deps {}}}}\n",
    );
    let missing_alias_err = run_err(&alias_app, &["deps", "--deps-alias", "nope"], &[]);
    assert!(
        missing_alias_err.contains("selected alias :nope is not defined")
            && missing_alias_err.contains(":dev"),
        "expected missing alias hint, got:\n{missing_alias_err}"
    );

    let bad_mode_err = run_err(&alias_app, &["deps", "--mode", "release"], &[]);
    assert!(
        bad_mode_err.contains("--mode requires a build id"),
        "{bad_mode_err}"
    );

    let bad_merge_err = run_err(&alias_app, &["deps", "--config-merge", "{}"], &[]);
    assert!(
        bad_merge_err.contains("--config-merge requires a build id"),
        "{bad_merge_err}"
    );

    let two_ids_err = run_err(&alias_app, &["deps", "a", "b"], &[]);
    assert!(
        two_ids_err.contains("at most one build id"),
        "{two_ids_err}"
    );

    let unknown_flag_err = run_err(&alias_app, &["deps", "--bogus"], &[]);
    assert!(
        unknown_flag_err.contains("--bogus is not a flag of deps"),
        "{unknown_flag_err}"
    );
}
