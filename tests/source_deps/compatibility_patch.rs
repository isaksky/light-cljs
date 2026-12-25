//! End-to-end verification that a pinned Git compatibility library can patch an
//! exact Maven release using `.lcljs` overrides without copying the upstream
//! tree:
//! - Hermetic `app -> pinned Git compatibility library -> fixture Maven release`
//!   with a deliberately incompatible upstream `.cljs` replaced by `.lcljs`, a
//!   second unmodified upstream namespace, and a transitive Maven dependency
//! - Development (`compile` / `Prepare`) and release (`release` / `Advanced`)
//!   outputs executed in Node and V8
//! - Root-order independence (reversed resolved roots and CLI library ordering
//!   where the Maven JAR root precedes the compatibility library root)
//! - Cross-root `.cljc` + `.lcljs` pairing (`label.cljc` from the Maven JAR
//!   loading first before `label.lcljs` from the Git compatibility library)
//! - Duplicate winning-file errors across `.lcljs`, `.cljs`, and `.cljc`
//! - Removing `.lcljs` overrides (or the compatibility library) exposes the
//!   deliberate upstream incompatibility
//! - Opt-in `#[ignore]` smoke test fetching and running a real pinned Clojars
//!   release (`weavejester/dependency 1.0.0`, namespace `weavejester.dependency`)
//!   from `https://repo.clojars.org/` into an isolated cache.

use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel,
    analyzer::AnalysisOptions,
    canonical_path,
    compiler::analyze_namespace_entry_with_sources,
    evaluator::{Evaluator, EvaluatorOptions},
    git_resolver::DEPS_CACHE_ENV,
    library_manifest::LibraryName,
    maven_resolver::{
        M2_REPO_ENV, MavenRepository, MavenResolver, maven_jar_relative_path,
        maven_pom_relative_path,
    },
    prepare_application, sha256,
    source_deps::{ResolveOptions, resolve_manifest_with_options},
};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

use crate::temp_dir::TempDir;

const EXPECTED_REPORT: &str =
    "09:05 | [UPSTREAM] standup @ 09:05 | PAIR(lcljs):14:07 | [:cljc :lcljs]";

// ---------------------------------------------------------------------------
// Fixture source texts

const UTIL_TEXT_CLJS: &str = r#"(ns vendor.util.text)

(defn badge [tag value]
  (str "[" tag "] " value))

(defn join-fields [& parts]
  (apply str (interpose " | " parts)))
"#;

const WIDGETS_CLOCK_UPSTREAM_CLJS: &str = r#"(ns vendor.widgets.clock
  "Deliberately incompatible upstream ClojureScript file using Closure."
  (:require [goog.string :as gstring]
            [goog.string.format]))

(defn format-hhmm [hours minutes]
  (gstring/format "%02d:%02d" hours minutes))
"#;

const WIDGETS_SUMMARY_UPSTREAM_CLJS: &str = r#"(ns vendor.widgets.summary
  "Unmodified upstream namespace calling both patched clock and transitive util."
  (:require [vendor.widgets.clock :as clock]
            [vendor.util.text :as text]))

(defn event-line [tag title hours minutes]
  (text/badge tag (str title " @ " (clock/format-hhmm hours minutes))))
"#;

const WIDGETS_LABEL_UPSTREAM_CLJC: &str = r#"(ns vendor.widgets.label
  "Unmodified upstream compile-time half that must pair and load first.")

(def load-order (atom [:cljc]))

(defn dialect-marker []
  #?(:clj "jvm"
     :lcljs "lcljs"
     :cljs "cljs"))

#?(:clj
   (defmacro tagged-label [tag expr]
     `(vendor.widgets.label/format-tagged ~tag (dialect-marker) ~expr))
   :lcljs
   (defmacro tagged-label [tag expr]
     `(format-tagged ~tag (dialect-marker) ~expr)))
"#;

const WIDGETS_LABEL_UPSTREAM_CLJS: &str = r#"(ns vendor.widgets.label
  "Deliberately incompatible upstream runtime half using retired :require-macros."
  (:require-macros [vendor.widgets.label]))

(defn format-tagged [tag dialect value]
  (str tag "(" dialect "):" value))
"#;

const WIDGETS_CLOCK_COMPAT_LCLJS: &str = r#"(ns vendor.widgets.clock
  "Compatibility override replacing vendor/widgets/clock.cljs.")

(defn- pad2 [n]
  #?(:lcljs (.padStart (str n) 2 "0")
     :cljs (if (< n 10) (str "0" n) (str n))))

(defn format-hhmm [hours minutes]
  (str (pad2 hours) ":" (pad2 minutes)))
"#;

const WIDGETS_LABEL_COMPAT_LCLJS: &str = r#"(ns vendor.widgets.label
  "Compatibility runtime half pairing with upstream vendor/widgets/label.cljc.")

(swap! load-order conj :lcljs)

(defn format-tagged [tag dialect value]
  (str tag "(" dialect "):" value))
"#;

const APP_MAIN_CLJS: &str = r#"(ns app.main
  (:require [vendor.widgets.clock :as clock]
            [vendor.widgets.summary :as summary]
            [vendor.widgets.label :as label :refer [tagged-label]]
            [vendor.util.text :as text]))

(defn report []
  (text/join-fields
   (clock/format-hhmm 9 5)
   (summary/event-line "UPSTREAM" "standup" 9 5)
   (tagged-label "PAIR" (clock/format-hhmm 14 7))
   (pr-str @label/load-order)))

(defn init []
  (js/console.log (report)))

(report)
"#;

const APP_LIGHT_CLJS_EDN: &str = r#"{:deps true
 :builds {:app {:target :esm
                :output-dir "out/dev"
                :modules {:main {:init-fn app.main/init}}
                :release {:output-dir "out/release"}}}}
"#;

// ---------------------------------------------------------------------------
// Fixture builders (files, Git repos, Maven JARs/POMs, HTTPS repo, CLI/Node)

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

fn fixture_maven_files() -> HashMap<String, Vec<u8>> {
    let util_pom = simple_pom(
        "vendor",
        "util",
        "0.4.0",
        r#"<dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojure</artifactId>
      <version>1.12.0</version>
      <scope>test</scope>
    </dependency>"#,
    );
    let util_jar = build_jar(&[
        ("vendor/util/text.cljs", UTIL_TEXT_CLJS.as_bytes()),
        (
            "vendor/util/JvmOnly.clj",
            b"(ns vendor.util.jvm-only) (defn never-read [] (java.lang.System/currentTimeMillis))\n",
        ),
        (
            "vendor/util/JvmOnly.class",
            b"\xCA\xFE\xBA\xBE\x00\x00\x00\x34",
        ),
    ]);

    let widgets_pom = simple_pom(
        "vendor",
        "widgets",
        "1.2.3",
        r#"<dependency>
      <groupId>vendor</groupId>
      <artifactId>util</artifactId>
      <version>0.4.0</version>
    </dependency>
    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojure</artifactId>
      <version>1.12.0</version>
    </dependency>
    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojurescript</artifactId>
      <version>1.11.132</version>
      <scope>provided</scope>
    </dependency>"#,
    );
    let widgets_jar = build_jar(&[
        (
            "vendor/widgets/clock.cljs",
            WIDGETS_CLOCK_UPSTREAM_CLJS.as_bytes(),
        ),
        (
            "vendor/widgets/summary.cljs",
            WIDGETS_SUMMARY_UPSTREAM_CLJS.as_bytes(),
        ),
        (
            "vendor/widgets/label.cljc",
            WIDGETS_LABEL_UPSTREAM_CLJC.as_bytes(),
        ),
        (
            "vendor/widgets/label.cljs",
            WIDGETS_LABEL_UPSTREAM_CLJS.as_bytes(),
        ),
        (
            "vendor/widgets/JvmHelper.clj",
            b"(ns vendor.widgets.jvm-helper) (def broken-if-read (\n",
        ),
    ]);

    let mut files = HashMap::new();
    files.insert(
        maven_pom_relative_path(&lib("vendor/util"), "0.4.0").expect("util pom path"),
        util_pom.into_bytes(),
    );
    files.insert(
        maven_jar_relative_path(&lib("vendor/util"), "0.4.0").expect("util jar path"),
        util_jar,
    );
    files.insert(
        maven_pom_relative_path(&lib("vendor/widgets"), "1.2.3").expect("widgets pom path"),
        widgets_pom.into_bytes(),
    );
    files.insert(
        maven_jar_relative_path(&lib("vendor/widgets"), "1.2.3").expect("widgets jar path"),
        widgets_jar,
    );
    files
}

fn install_fixture_maven_m2(m2_dir: &Path) {
    for (rel, bytes) in fixture_maven_files() {
        write_bytes(&m2_dir.join(rel), &bytes);
    }
}

/// Create the pinned Git compatibility library repo containing ONLY `deps.edn`
/// (no `light-cljs.edn`) and the two `.lcljs` override files.
fn create_compat_git_repo(repo_dir: &Path) -> (String, String) {
    init_repo(repo_dir);
    write_file(
        &repo_dir.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {vendor/widgets {:mvn/version \"1.2.3\"}}}\n",
    );
    write_file(
        &repo_dir.join("src/vendor/widgets/clock.lcljs"),
        WIDGETS_CLOCK_COMPAT_LCLJS,
    );
    write_file(
        &repo_dir.join("src/vendor/widgets/label.lcljs"),
        WIDGETS_LABEL_COMPAT_LCLJS,
    );
    let sha = commit_all(
        repo_dir,
        "Patch vendor.widgets clock and label for light-cljs",
    );
    run_git(
        repo_dir,
        &["tag", "-a", "v0.1.0", "-m", "Compatibility release 0.1.0"],
    );

    // Confirm the compatibility library does not copy the upstream tree.
    assert!(!repo_dir.join("light-cljs.edn").exists());
    assert!(!repo_dir.join("src/vendor/widgets/summary.cljs").exists());
    assert!(!repo_dir.join("src/vendor/widgets/label.cljc").exists());
    assert!(!repo_dir.join("src/vendor/util/text.cljs").exists());

    (file_url(repo_dir), sha)
}

fn write_app_project(app_dir: &Path, deps_edn: &str) {
    write_file(&app_dir.join("deps.edn"), deps_edn);
    write_file(&app_dir.join("light-cljs.edn"), APP_LIGHT_CLJS_EDN);
    write_file(&app_dir.join("src/app/main.cljs"), APP_MAIN_CLJS);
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

fn run_node_module_err(file: &Path) -> String {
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
        !out.status.success(),
        "expected node failure for {}:\nstdout:\n{stdout}\nstderr:\n{stderr}",
        file.display()
    );
    stderr
}

fn eval_program_at_level(roots: &[PathBuf], level: OptimizationLevel) -> (String, Vec<PathBuf>) {
    let mut host = MacroHost::new();
    let mut warnings = Vec::new();
    let (program, sources) = analyze_namespace_entry_with_sources(
        "app.main",
        roots,
        &mut host,
        AnalysisOptions::default(),
        &mut warnings,
    )
    .expect("analyze app.main");
    let prepared = prepare_application(&program, ApplicationOptions::new(level));
    let js = prepared.emit_js();
    let evaluator = Evaluator::new(EvaluatorOptions::default()).expect("create evaluator");
    let val = evaluator
        .evaluate_unit(&format!("() => ({js}\n)"))
        .expect("evaluate compiled app.main");
    let rendered = evaluator.string(val).expect("string result");
    let source_paths = sources.into_iter().map(|(path, _)| path).collect();
    (rendered, source_paths)
}

fn assert_expected_loaded_sources(sources: &[PathBuf]) {
    let normalized: Vec<String> = sources
        .iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();

    assert!(
        normalized
            .iter()
            .any(|p| p.ends_with("/vendor/widgets/clock.lcljs")),
        "expected patched vendor/widgets/clock.lcljs in {normalized:#?}"
    );
    assert!(
        !normalized
            .iter()
            .any(|p| p.ends_with("/vendor/widgets/clock.cljs")),
        "upstream vendor/widgets/clock.cljs must never be read when .lcljs exists: {normalized:#?}"
    );
    assert!(
        normalized
            .iter()
            .any(|p| p.ends_with("/vendor/widgets/summary.cljs")),
        "expected unmodified upstream vendor/widgets/summary.cljs in {normalized:#?}"
    );
    assert!(
        normalized
            .iter()
            .any(|p| p.ends_with("/vendor/util/text.cljs")),
        "expected transitive vendor/util/text.cljs in {normalized:#?}"
    );

    assert!(
        normalized
            .iter()
            .any(|p| p.ends_with("/vendor/widgets/label.cljc") && p.contains("/maven/")),
        "expected upstream Maven JAR vendor/widgets/label.cljc in {normalized:#?}"
    );
    assert!(
        normalized
            .iter()
            .any(|p| p.ends_with("/vendor/widgets/label.lcljs") && p.contains("/git/")),
        "expected compat Git checkout vendor/widgets/label.lcljs in {normalized:#?}"
    );
    assert!(
        !normalized
            .iter()
            .any(|p| p.ends_with("/vendor/widgets/label.cljs")),
        "upstream vendor/widgets/label.cljs must never be read when .lcljs exists: {normalized:#?}"
    );
    assert!(
        !normalized
            .iter()
            .any(|p| p.ends_with(".clj") || p.ends_with(".class")),
        "JVM files must never be loaded: {normalized:#?}"
    );
}

// ---------------------------------------------------------------------------
// Minimal local HTTPS fixture Maven repository server

struct HttpsFixtureRepo {
    name: String,
    base_url: String,
    addr: std::net::SocketAddr,
    cert_der: Vec<u8>,
    requests: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl HttpsFixtureRepo {
    fn start(name: &str, files: HashMap<String, Vec<u8>>) -> Self {
        let certified = rcgen::generate_simple_self_signed(vec![
            "127.0.0.1".to_owned(),
            "localhost".to_owned(),
        ])
        .expect("generate self-signed test TLS certificate");
        let cert_der = certified.cert.der().to_vec();
        let key_der = certified.signing_key.serialize_der();

        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let server_config = Arc::new(
            ServerConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("default TLS protocol versions")
                .with_no_client_auth()
                .with_single_cert(
                    vec![CertificateDer::from(cert_der.clone())],
                    PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_der)),
                )
                .expect("configure test TLS server"),
        );

        let mut routes = HashMap::new();
        for (rel, bytes) in files {
            let path = if rel.starts_with('/') {
                rel
            } else {
                format!("/{rel}")
            };
            let digest = sha256::hex(&sha256::digest(&bytes));
            routes.insert(format!("{path}.sha256"), digest.into_bytes());
            routes.insert(path, bytes);
        }

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback HTTPS fixture");
        let addr = listener.local_addr().expect("local addr");
        let routes = Arc::new(routes);
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));

        let thread_routes = Arc::clone(&routes);
        let thread_requests = Arc::clone(&requests);
        let thread_stop = Arc::clone(&stop);

        let handle = thread::spawn(move || {
            for incoming in listener.incoming() {
                if thread_stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = incoming else { continue };
                let cfg = Arc::clone(&server_config);
                let routes = Arc::clone(&thread_routes);
                let reqs = Arc::clone(&thread_requests);
                thread::spawn(move || {
                    let _ = handle_tls_client(stream, cfg, &routes, &reqs);
                });
            }
        });

        Self {
            name: name.to_owned(),
            base_url: format!("https://127.0.0.1:{}", addr.port()),
            addr,
            cert_der,
            requests,
            stop,
            handle: Some(handle),
        }
    }

    fn repository(&self) -> MavenRepository {
        MavenRepository::new(&self.name, &self.base_url)
    }

    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

impl Drop for HttpsFixtureRepo {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn handle_tls_client(
    stream: TcpStream,
    server_config: Arc<ServerConfig>,
    routes: &HashMap<String, Vec<u8>>,
    requests: &Arc<Mutex<Vec<String>>>,
) -> std::io::Result<()> {
    let conn = ServerConnection::new(server_config).map_err(std::io::Error::other)?;
    let tls = StreamOwned::new(conn, stream);
    let mut reader = BufReader::new(tls);

    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let path = request_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .to_owned();
    requests.lock().unwrap().push(path.clone());

    loop {
        let mut header = String::new();
        let n = reader.read_line(&mut header)?;
        if n == 0 || header == "\r\n" || header == "\n" {
            break;
        }
    }

    let mut tls = reader.into_inner();
    if let Some(body) = routes.get(&path) {
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        tls.write_all(head.as_bytes())?;
        tls.write_all(body)?;
    } else {
        let body = b"not found";
        let head = format!(
            "HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        tls.write_all(head.as_bytes())?;
        tls.write_all(body)?;
    }
    tls.flush()
}

// ---------------------------------------------------------------------------
// 1. End-to-end CLI: app -> pinned Git compat -> fixture Maven release
//    (development & release outputs, deps tree inspection, test runner)

#[test]
fn hermetic_app_git_compat_maven_release_runs_dev_and_release_cli() {
    let dir = TempDir::new("compat-patch-cli");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache_dir = root.join("cache");
    let m2_dir = root.join("m2");
    install_fixture_maven_m2(&m2_dir);

    let compat_repo = root.join("repos/widgets-compat.git");
    let (compat_url, compat_sha) = create_compat_git_repo(&compat_repo);

    let app_dir = root.join("app");
    write_app_project(
        &app_dir,
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{compat_sha}\" :git/tag \"v0.1.0\"}}}}\n :aliases {{:test {{:extra-paths [\"test\"]}}}}}}\n"
        ),
    );
    write_file(
        &app_dir.join("test/app/main_test.cljs"),
        "(ns app.main-test\n\
           (:require [cljs.test :refer [deftest is]]\n\
                     [app.main :as main]))\n\
         (deftest patched-maven-release-works\n\
           (is (= \"09:05 | [UPSTREAM] standup @ 09:05 | PAIR(lcljs):14:07 | [:cljc :lcljs]\"\n\
                  (main/report))))\n",
    );

    let cache_str = cache_dir.to_string_lossy().into_owned();
    let m2_str = m2_dir.to_string_lossy().into_owned();
    let env = [
        (DEPS_CACHE_ENV, cache_str.as_str()),
        (M2_REPO_ENV, m2_str.as_str()),
    ];

    // Inspect dependency tree and root ordering.
    let (deps_out, _) = run_ok(&app_dir, &["deps"], &env);
    for needle in [
        "acme/widgets-compat",
        "vendor/widgets {:mvn/version \"1.2.3\"}",
        "vendor/util {:mvn/version \"0.4.0\"}",
        "acme/widgets-compat (git",
        "vendor/widgets (maven jar 1.2.3)",
        "vendor/util (maven jar 0.4.0)",
    ] {
        assert!(
            deps_out.contains(needle),
            "expected `{needle}` in light-cljs deps output:\n{deps_out}"
        );
    }
    let compat_root_pos = deps_out
        .find("<- acme/widgets-compat")
        .expect("compat root in deps output");
    let widgets_root_pos = deps_out
        .find("<- vendor/widgets (maven jar 1.2.3)")
        .expect("widgets jar root in deps output");
    assert!(
        compat_root_pos < widgets_root_pos,
        "expected acme/widgets-compat root before vendor/widgets root:\n{deps_out}"
    );

    // Development build + Node execution.
    run_ok(&app_dir, &["compile", "app"], &env);
    assert_eq!(
        run_node_module(&app_dir.join("out/dev/index.js")),
        EXPECTED_REPORT
    );

    // Release build (`--optimize advanced`) + Node execution.
    run_ok(&app_dir, &["release", "app"], &env);
    assert_eq!(
        run_node_module(&app_dir.join("out/release/app.main.js")),
        EXPECTED_REPORT
    );

    // Test command via `:test` alias.
    let (test_out, _) = run_ok(&app_dir, &["test", "--deps-alias", "test"], &env);
    assert!(
        test_out.contains("0 failures, 0 errors."),
        "expected passing test output:\n{test_out}"
    );
}

// ---------------------------------------------------------------------------
// 2. HTTPS fixture Maven fetch + forward & reversed root order + offline reuse

#[test]
fn https_fixture_maven_fetch_reversed_root_order_and_offline_reuse() {
    let dir = TempDir::new("compat-patch-https");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache_dir = root.join("cache");
    let empty_m2 = root.join("empty-m2");
    fs::create_dir_all(&empty_m2).unwrap();

    let server = HttpsFixtureRepo::start("fixture-clojars", fixture_maven_files());
    let compat_repo = root.join("repos/widgets-compat.git");
    let (compat_url, compat_sha) = create_compat_git_repo(&compat_repo);

    let app_dir = root.join("app");
    write_app_project(
        &app_dir,
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{compat_sha}\" :git/tag \"v0.1.0\"}}}}}}\n"
        ),
    );

    let opts = ResolveOptions::new()
        .with_git_cache_dir(cache_dir.join("git"))
        .with_resolution_cache_dir(cache_dir.join("resolution"))
        .with_maven_resolver(
            MavenResolver::new(cache_dir.join("maven"))
                .with_m2_repo(&empty_m2)
                .with_repositories(vec![server.repository()])
                .with_root_cert_der(server.cert_der.clone()),
        );
    let resolved = resolve_manifest_with_options(&app_dir.join("deps.edn"), &opts)
        .expect("resolve app -> Git compat -> HTTPS fixture Maven");

    let reqs = server.requests();
    assert!(
        reqs.iter().any(|r| r.ends_with("/widgets-1.2.3.pom"))
            && reqs.iter().any(|r| r.ends_with("/widgets-1.2.3.jar"))
            && reqs.iter().any(|r| r.ends_with("/util-0.4.0.pom"))
            && reqs.iter().any(|r| r.ends_with("/util-0.4.0.jar")),
        "expected HTTPS fixture Maven requests for both direct and transitive POMs/JARs: {reqs:#?}"
    );

    let forward_roots = resolved.source_roots().to_vec();
    let compat_idx = forward_roots
        .iter()
        .position(|p| p.join("vendor/widgets/clock.lcljs").is_file())
        .expect("compat root present");
    let widgets_idx = forward_roots
        .iter()
        .position(|p| p.join("vendor/widgets/clock.cljs").is_file())
        .expect("widgets JAR root present");
    assert!(
        compat_idx < widgets_idx,
        "forward order should place compat root ({compat_idx}) before widgets JAR ({widgets_idx})"
    );

    // Forward root order: both Prepare (dev) and Advanced (release).
    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        let (out, sources) = eval_program_at_level(&forward_roots, level);
        assert_eq!(out, EXPECTED_REPORT, "forward order {level:?}");
        assert_expected_loaded_sources(&sources);
    }

    // Reversed root order: Maven JAR roots come BEFORE Git compat root and app root.
    let mut reversed_roots = forward_roots.clone();
    reversed_roots.reverse();
    let rev_compat_idx = reversed_roots
        .iter()
        .position(|p| p.join("vendor/widgets/clock.lcljs").is_file())
        .expect("compat root present in reversed list");
    let rev_widgets_idx = reversed_roots
        .iter()
        .position(|p| p.join("vendor/widgets/clock.cljs").is_file())
        .expect("widgets JAR root present in reversed list");
    assert!(
        rev_widgets_idx < rev_compat_idx,
        "reversed order must place widgets JAR ({rev_widgets_idx}) before compat root ({rev_compat_idx})"
    );

    for level in [OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        let (out, sources) = eval_program_at_level(&reversed_roots, level);
        assert_eq!(out, EXPECTED_REPORT, "reversed order {level:?}");
        assert_expected_loaded_sources(&sources);
    }

    // Warm offline reuse: stop HTTPS server, delete Git origin repo, disable git & remotes.
    drop(server);
    fs::remove_dir_all(&compat_repo).expect("remove source Git repo");
    let offline_opts = ResolveOptions::new()
        .with_git_cache_dir(cache_dir.join("git"))
        .with_git_program("/nonexistent/git-must-not-run")
        .with_resolution_cache_dir(cache_dir.join("resolution"))
        .with_maven_resolver(
            MavenResolver::new(cache_dir.join("maven"))
                .with_m2_repo(&empty_m2)
                .with_repositories(vec![]),
        );
    let offline_resolved = resolve_manifest_with_options(&app_dir.join("deps.edn"), &offline_opts)
        .expect("warm offline resolution must succeed from cache");
    assert_eq!(offline_resolved.source_roots(), forward_roots.as_slice());
    let (offline_out, offline_sources) =
        eval_program_at_level(offline_resolved.source_roots(), OptimizationLevel::Advanced);
    assert_eq!(offline_out, EXPECTED_REPORT);
    assert_expected_loaded_sources(&offline_sources);
}

// ---------------------------------------------------------------------------
// 3. CLI reversed root order (Maven root sorts BEFORE compat library root)

#[test]
fn cli_reversed_root_order_when_maven_root_precedes_compat_library() {
    let dir = TempDir::new("compat-patch-cli-reversed");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache_dir = root.join("cache");
    let m2_dir = root.join("m2");
    install_fixture_maven_m2(&m2_dir);

    let compat_repo = root.join("repos/widgets-compat.git");
    let (compat_url, compat_sha) = create_compat_git_repo(&compat_repo);

    // Declaring `vendor/widgets` directly alongside `zzz/widgets-compat` puts both
    // at root depth where `vendor/widgets` sorts BEFORE `zzz/widgets-compat`, so
    // the Maven JAR root precedes the Git compatibility library root in CLI output.
    let app_dir = root.join("app");
    write_app_project(
        &app_dir,
        &format!(
            "{{:paths [\"src\"]\n :deps {{vendor/widgets {{:mvn/version \"1.2.3\"}}\n        zzz/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{compat_sha}\" :git/tag \"v0.1.0\"}}}}}}\n"
        ),
    );

    let cache_str = cache_dir.to_string_lossy().into_owned();
    let m2_str = m2_dir.to_string_lossy().into_owned();
    let env = [
        (DEPS_CACHE_ENV, cache_str.as_str()),
        (M2_REPO_ENV, m2_str.as_str()),
    ];

    let (deps_out, _) = run_ok(&app_dir, &["deps"], &env);
    let widgets_root_pos = deps_out
        .find("<- vendor/widgets (maven jar 1.2.3)")
        .expect("widgets jar root in deps output");
    let compat_root_pos = deps_out
        .find("<- zzz/widgets-compat")
        .expect("zzz/widgets-compat root in deps output");
    assert!(
        widgets_root_pos < compat_root_pos,
        "expected vendor/widgets Maven JAR root before zzz/widgets-compat root:\n{deps_out}"
    );

    run_ok(&app_dir, &["compile", "app"], &env);
    assert_eq!(
        run_node_module(&app_dir.join("out/dev/index.js")),
        EXPECTED_REPORT
    );

    run_ok(&app_dir, &["release", "app"], &env);
    assert_eq!(
        run_node_module(&app_dir.join("out/release/app.main.js")),
        EXPECTED_REPORT
    );
}

// ---------------------------------------------------------------------------
// 4. Removing overrides exposes the upstream incompatibility

#[test]
fn removing_overrides_exposes_upstream_incompatibility() {
    let dir = TempDir::new("compat-patch-remove");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache_dir = root.join("cache");
    let m2_dir = root.join("m2");
    install_fixture_maven_m2(&m2_dir);

    let compat_repo = root.join("repos/widgets-compat.git");
    let (compat_url, sha_full) = create_compat_git_repo(&compat_repo);

    // Commit 2: remove `vendor/widgets/clock.lcljs` (keep `label.lcljs`).
    fs::remove_file(compat_repo.join("src/vendor/widgets/clock.lcljs")).unwrap();
    let sha_without_clock = commit_all(&compat_repo, "Remove clock.lcljs override");

    // Commit 3: restore `clock.lcljs`, remove `vendor/widgets/label.lcljs`.
    write_file(
        &compat_repo.join("src/vendor/widgets/clock.lcljs"),
        WIDGETS_CLOCK_COMPAT_LCLJS,
    );
    fs::remove_file(compat_repo.join("src/vendor/widgets/label.lcljs")).unwrap();
    let sha_without_label = commit_all(&compat_repo, "Remove label.lcljs override");

    let app_dir = root.join("app");
    let cache_str = cache_dir.to_string_lossy().into_owned();
    let m2_str = m2_dir.to_string_lossy().into_owned();
    let env = [
        (DEPS_CACHE_ENV, cache_str.as_str()),
        (M2_REPO_ENV, m2_str.as_str()),
    ];

    // Baseline with both overrides compiles and runs.
    write_app_project(
        &app_dir,
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{sha_full}\"}}}}}}\n"
        ),
    );
    run_ok(&app_dir, &["compile", "app"], &env);
    assert_eq!(
        run_node_module(&app_dir.join("out/dev/index.js")),
        EXPECTED_REPORT
    );

    // Case A: removing `clock.lcljs` exposes upstream `vendor/widgets/clock.cljs`
    // Google Closure runtime failure when executing dev and release outputs.
    write_file(
        &app_dir.join("deps.edn"),
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{sha_without_clock}\"}}}}}}\n"
        ),
    );
    run_ok(&app_dir, &["compile", "app"], &env);
    let dev_node_err = run_node_module_err(&app_dir.join("out/dev/index.js"));
    assert!(
        dev_node_err.contains("ReferenceError: goog is not defined"),
        "expected upstream goog.string runtime failure in dev build, got:\n{dev_node_err}"
    );
    run_ok(&app_dir, &["release", "app"], &env);
    let rel_node_err = run_node_module_err(&app_dir.join("out/release/app.main.js"));
    assert!(
        rel_node_err.contains("ReferenceError: goog is not defined"),
        "expected upstream goog.string runtime failure in release build, got:\n{rel_node_err}"
    );

    // Case B: removing `label.lcljs` exposes upstream `vendor/widgets/label.cljs`
    // retired `:require-macros` compile-time failure in both dev and release builds.
    write_file(
        &app_dir.join("deps.edn"),
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{sha_without_label}\"}}}}}}\n"
        ),
    );
    for cmd in [&["compile", "app"][..], &["release", "app"][..]] {
        let stderr = run_err(&app_dir, cmd, &env);
        assert!(
            stderr.contains(":require-macros is retired")
                && stderr
                    .replace('\\', "/")
                    .contains("vendor/widgets/label.cljs"),
            "expected upstream label.cljs :require-macros failure for {cmd:?}, got:\n{stderr}"
        );
    }

    // Case C: depending directly on the Maven release without the compatibility library fails.
    write_file(
        &app_dir.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {vendor/widgets {:mvn/version \"1.2.3\"}}}\n",
    );
    let stderr = run_err(&app_dir, &["compile", "app"], &env);
    assert!(
        stderr.contains(":require-macros is retired")
            && stderr
                .replace('\\', "/")
                .contains("vendor/widgets/label.cljs"),
        "expected upstream failure without compat library, got:\n{stderr}"
    );
}

// ---------------------------------------------------------------------------
// 5. Duplicate winning files fail across .lcljs, .cljs, and .cljc

#[test]
fn duplicate_winning_files_fail_for_lcljs_cljs_and_cljc() {
    let dir = TempDir::new("compat-patch-duplicates");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache_dir = root.join("cache");
    let m2_dir = root.join("m2");
    install_fixture_maven_m2(&m2_dir);

    let compat_repo = root.join("repos/widgets-compat.git");
    let (compat_url, compat_sha) = create_compat_git_repo(&compat_repo);

    // Second Git commit adding a duplicate `vendor/widgets/label.cljc` alongside
    // the Maven JAR's `vendor/widgets/label.cljc`.
    write_file(
        &compat_repo.join("src/vendor/widgets/label.cljc"),
        WIDGETS_LABEL_UPSTREAM_CLJC,
    );
    let sha_dup_cljc = commit_all(&compat_repo, "Add duplicate label.cljc");

    let cache_str = cache_dir.to_string_lossy().into_owned();
    let m2_str = m2_dir.to_string_lossy().into_owned();
    let env = [
        (DEPS_CACHE_ENV, cache_str.as_str()),
        (M2_REPO_ENV, m2_str.as_str()),
    ];

    let assert_reversed_roots_ambiguous =
        |manifest: &Path, expected_ns: &str, expected_file: &str| {
            let dup_opts = ResolveOptions::new()
                .with_git_cache_dir(cache_dir.join("git"))
                .with_resolution_cache_dir(cache_dir.join("resolution"))
                .with_maven_resolver(
                    MavenResolver::new(cache_dir.join("maven"))
                        .with_m2_repo(&m2_dir)
                        .with_repositories(vec![]),
                );
            let dup_resolved = resolve_manifest_with_options(manifest, &dup_opts)
                .expect("resolve duplicate-source manifest");
            let mut rev_dup_roots = dup_resolved.source_roots().to_vec();
            rev_dup_roots.reverse();
            let mut host = MacroHost::new();
            let mut warnings = Vec::new();
            let rev_dup_err = analyze_namespace_entry_with_sources(
                "app.main",
                &rev_dup_roots,
                &mut host,
                AnalysisOptions::default(),
                &mut warnings,
            )
            .unwrap_err()
            .to_string();
            let expected_header = format!("ambiguous namespace {expected_ns}:");
            let rev_dup_norm = rev_dup_err.replace('\\', "/");
            assert!(
                rev_dup_norm.contains(&expected_header)
                    && rev_dup_norm.matches(expected_file).count() >= 2,
                "expected reversed-order ambiguity error `{expected_header}` naming two `{expected_file}` paths, got:\n{rev_dup_err}"
            );
        };

    // 1) Duplicate winning `.lcljs` (app `src` AND pinned Git compat lib both provide `clock.lcljs`).
    let app_dup_lcljs = root.join("app-dup-lcljs");
    write_app_project(
        &app_dup_lcljs,
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{compat_sha}\"}}}}}}\n"
        ),
    );
    write_file(
        &app_dup_lcljs.join("src/vendor/widgets/clock.lcljs"),
        WIDGETS_CLOCK_COMPAT_LCLJS,
    );
    for cmd in [&["compile", "app"][..], &["release", "app"][..]] {
        let stderr = run_err(&app_dup_lcljs, cmd, &env);
        let stderr_norm = stderr.replace('\\', "/");
        assert!(
            stderr_norm.contains("ambiguous namespace vendor.widgets.clock:")
                && stderr_norm.matches("vendor/widgets/clock.lcljs").count() >= 2,
            "expected duplicate .lcljs ambiguity error naming both files for {cmd:?}, got:\n{stderr}"
        );
    }
    assert_reversed_roots_ambiguous(
        &app_dup_lcljs.join("deps.edn"),
        "vendor.widgets.clock",
        "vendor/widgets/clock.lcljs",
    );

    // 2) Duplicate winning `.cljs` (app `src` collides with unmodified Maven JAR `summary.cljs`).
    let app_dup_cljs = root.join("app-dup-cljs");
    write_app_project(
        &app_dup_cljs,
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{compat_sha}\"}}}}}}\n"
        ),
    );
    write_file(
        &app_dup_cljs.join("src/vendor/widgets/summary.cljs"),
        WIDGETS_SUMMARY_UPSTREAM_CLJS,
    );
    let stderr = run_err(&app_dup_cljs, &["compile", "app"], &env);
    let stderr_norm = stderr.replace('\\', "/");
    assert!(
        stderr_norm.contains("ambiguous namespace vendor.widgets.summary:")
            && stderr_norm.matches("vendor/widgets/summary.cljs").count() >= 2,
        "expected duplicate .cljs ambiguity error naming both files, got:\n{stderr}"
    );
    assert_reversed_roots_ambiguous(
        &app_dup_cljs.join("deps.edn"),
        "vendor.widgets.summary",
        "vendor/widgets/summary.cljs",
    );

    // 3) Duplicate winning `.cljc` compile-time half (Git compat lib AND Maven JAR both have `label.cljc`).
    let app_dup_cljc = root.join("app-dup-cljc");
    write_app_project(
        &app_dup_cljc,
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/widgets-compat {{:git/url \"{compat_url}\" :git/sha \"{sha_dup_cljc}\"}}}}}}\n"
        ),
    );
    for cmd in [&["compile", "app"][..], &["release", "app"][..]] {
        let stderr = run_err(&app_dup_cljc, cmd, &env);
        let stderr_norm = stderr.replace('\\', "/");
        assert!(
            stderr_norm.contains("ambiguous namespace vendor.widgets.label:")
                && stderr_norm.matches("vendor/widgets/label.cljc").count() >= 2,
            "expected duplicate .cljc ambiguity error naming both files for {cmd:?}, got:\n{stderr}"
        );
    }
    assert_reversed_roots_ambiguous(
        &app_dup_cljc.join("deps.edn"),
        "vendor.widgets.label",
        "vendor/widgets/label.cljc",
    );
}

// ---------------------------------------------------------------------------
// 6. Opt-in live Clojars smoke test (never runs in normal hermetic test runs)

/// Live smoke test against a real pinned Clojars release:
/// - Coordinate: `weavejester/dependency {:mvn/version "1.0.0"}`
/// - Namespace: `weavejester.dependency` (`weavejester/dependency.cljc`)
/// - Verified scope: live HTTPS fetch from `https://repo.clojars.org/` into an
///   isolated empty cache and empty `LIGHT_CLJS_M2_REPO`, `light-cljs deps`
///   tree inspection, `light-cljs compile` (dev) and `light-cljs release`
///   (advanced) Node execution covering `graph`, `depend`, `remove-edge`,
///   `remove-node`, `remove-all`, `immediate-dependencies`,
///   `immediate-dependents`, `transitive-dependencies`, `transitive-dependents`,
///   `nodes`, `depends?`, `dependent?`, `topo-sort`, `topo-comparator`, and
///   circular-dependency `ex-info`.
///
/// Run explicitly with:
/// `cargo test --test source_deps compatibility_patch::live_clojars_pinned_namespace_smoke_test -- --ignored --nocapture`
#[test]
#[ignore = "requires live Clojars HTTPS access (run with --ignored --nocapture)"]
fn live_clojars_pinned_namespace_smoke_test() {
    let dir = TempDir::new("clojars-live-smoke");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let cache_dir = root.join("cache");
    let empty_m2 = root.join("empty-m2");
    fs::create_dir_all(&empty_m2).unwrap();

    let app_dir = root.join("app");
    write_file(
        &app_dir.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {weavejester/dependency {:mvn/version \"1.0.0\"}}}\n",
    );
    write_file(&app_dir.join("light-cljs.edn"), APP_LIGHT_CLJS_EDN);
    write_file(
        &app_dir.join("src/app/main.cljs"),
        r#"(ns app.main
  (:require [weavejester.dependency :as dep]))

(defn run-smoke []
  (let [g (-> (dep/graph)
              (dep/depend :b :a)
              (dep/depend :c :b)
              (dep/depend :c :d))
        cycle-reason (try
                       (dep/depend g :a :c)
                       :no-error
                       (catch :default e
                         (:reason (ex-data e))))
        g-trimmed (-> g
                      (dep/remove-edge :c :d)
                      (dep/remove-node :b)
                      (dep/remove-all :d))]
    (into (sorted-map)
          {:imm-deps-c (vec (sort (dep/immediate-dependencies g :c)))
           :imm-depts-a (vec (sort (dep/immediate-dependents g :a)))
           :trans-deps-c (vec (sort (dep/transitive-dependencies g :c)))
           :trans-depts-a (vec (sort (dep/transitive-dependents g :a)))
           :nodes (vec (sort (dep/nodes g)))
           :depends-c-a (dep/depends? g :c :a)
           :dependent-a-c (dep/dependent? g :a :c)
           :topo (vec (dep/topo-sort compare g))
           :sorted-with-cmp (vec (sort (dep/topo-comparator compare g) [:z :c :a :b :d]))
           :cycle cycle-reason
           :trimmed-nodes (vec (sort (dep/nodes g-trimmed)))})))

(defn init []
  (js/console.log (pr-str (run-smoke))))
"#,
    );

    let cache_str = cache_dir.to_string_lossy().into_owned();
    let m2_str = empty_m2.to_string_lossy().into_owned();
    let env = [
        (DEPS_CACHE_ENV, cache_str.as_str()),
        (M2_REPO_ENV, m2_str.as_str()),
    ];

    let (deps_out, _) = run_ok(&app_dir, &["deps"], &env);
    assert!(
        deps_out.contains("weavejester/dependency {:mvn/version \"1.0.0\"}")
            && deps_out.contains("weavejester/dependency (maven jar 1.0.0)")
            && deps_out.contains(cache_str.as_str()),
        "unexpected deps output:\n{deps_out}"
    );
    assert!(
        cache_dir.join("maven").is_dir(),
        "expected live Clojars artifact to populate isolated Maven cache"
    );

    let expected = "{:cycle :weavejester.dependency/circular-dependency, :dependent-a-c true, :depends-c-a true, :imm-deps-c [:b :d], :imm-depts-a [:b], :nodes [:a :b :c :d], :sorted-with-cmp [:a :b :d :c :z], :topo [:a :b :d :c], :trans-deps-c [:a :b :d], :trans-depts-a [:b :c], :trimmed-nodes [:a :b :c]}";

    run_ok(&app_dir, &["compile", "app"], &env);
    assert_eq!(run_node_module(&app_dir.join("out/dev/index.js")), expected);

    run_ok(&app_dir, &["release", "app"], &env);
    assert_eq!(
        run_node_module(&app_dir.join("out/release/app.main.js")),
        expected
    );
}
