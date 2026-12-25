//! Integration tests for dependency resolution caching, compiler cache
//! invalidation across local libraries and `.lcljs` overrides, watch refresh
//! and restart diagnostics, and offline warm hits (light-cljs-1256).

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{BufRead, BufReader},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

use light_cljs::{
    canonical_path,
    library_manifest::LibraryName,
    maven_resolver::{MavenRepository, MavenResolver},
    source_deps::{ResolutionCacheStatus, ResolveOptions, resolve_manifest_cached},
};

use crate::temp_dir::TempDir;

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, contents).unwrap();
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

fn run_cli(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
    cmd.current_dir(dir).args(args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().expect("run light-cljs binary")
}

fn run_ok(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> (String, String) {
    let output = run_cli(dir, args, env);
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "expected success for {args:?}\nstatus: {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status
    );
    (stdout, stderr)
}

fn run_node_module(file: &Path) -> String {
    let output = Command::new("node")
        .arg(file)
        .output()
        .expect("run node on emitted module");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "node failed on {}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        file.display()
    );
    stdout.trim().to_owned()
}

fn run_node_script(script: &str) -> String {
    let output = crate::node::eval(script).expect("run node on script");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "node script failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    stdout.trim().to_owned()
}

/// Build a minimal valid stored (uncompressed) ZIP/JAR archive.
fn build_jar(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        let offset = out.len() as u32;
        let crc = crc32fast::hash(data);
        let size = data.len() as u32;

        // Local file header
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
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

        // Central directory header
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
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
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }

    let central_offset = out.len() as u32;
    let central_size = central.len() as u32;
    out.extend_from_slice(&central);

    // End of central directory
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&central_size.to_le_bytes());
    out.extend_from_slice(&central_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn simple_pom(group: &str, artifact: &str, version: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <project xmlns=\"http://maven.apache.org/POM/4.0.0\">\n\
           <modelVersion>4.0.0</modelVersion>\n\
           <groupId>{group}</groupId>\n\
           <artifactId>{artifact}</artifactId>\n\
           <version>{version}</version>\n\
         </project>\n"
    )
}

fn install_m2_artifact(
    m2_dir: &Path,
    library: &str,
    version: &str,
    pom_xml: &str,
    jar_bytes: Option<&[u8]>,
) {
    let lib = LibraryName::parse(library).unwrap();
    let dir = m2_dir
        .join(lib.group().replace('.', "/"))
        .join(lib.artifact())
        .join(version);
    write_file(
        &dir.join(format!("{}-{version}.pom", lib.artifact())),
        pom_xml,
    );
    if let Some(jar) = jar_bytes {
        write_bytes(&dir.join(format!("{}-{version}.jar", lib.artifact())), jar);
    }
}

fn run_git(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(repo)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .args(args)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {args:?} failed in {}:\n{}",
        repo.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn init_git_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    run_git(dir, &["init", "-b", "main"]);
    run_git(dir, &["config", "user.email", "test@example.com"]);
    run_git(dir, &["config", "user.name", "Test"]);
}

fn commit_all(dir: &Path, message: &str) -> String {
    run_git(dir, &["add", "."]);
    run_git(dir, &["commit", "-m", message]);
    run_git(dir, &["rev-parse", "HEAD"])
}

fn file_url(path: &Path) -> String {
    let canonical = canonical_path::canonicalize(path).unwrap();
    let text = canonical.to_string_lossy().replace('\\', "/");
    if text.starts_with('/') {
        format!("file://{text}")
    } else {
        format!("file:///{text}")
    }
}

/// Create a trap `git` executable that records any invocation in `sentinel`
/// and fails loudly if ever spawned.
#[cfg(unix)]
fn create_git_trap(bin_dir: &Path, sentinel: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let trap = bin_dir.join("git");
    write_file(
        &trap,
        &format!(
            "#!/bin/sh\necho invoked >> \"{}\"\necho \"unexpected git invocation: $*\" >&2\nexit 99\n",
            sentinel.display()
        ),
    );
    fs::set_permissions(&trap, fs::Permissions::from_mode(0o755)).unwrap();
    trap
}

#[derive(Debug)]
struct ParsedCacheStats {
    hits: usize,
    misses: usize,
    missed_namespaces: BTreeMap<String, String>,
    output_reused: bool,
}

fn parse_cache_stats(stderr: &str) -> ParsedCacheStats {
    let mut hits = None;
    let mut misses = None;
    let mut output_reused = false;
    let mut missed_namespaces = BTreeMap::new();
    let mut in_misses = false;

    for line in stderr.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_misses = trimmed == "[cache-misses-and-bypasses]";
            continue;
        }
        if in_misses {
            let mut parts = trimmed.splitn(4, ' ');
            if let (Some(ns), Some("miss"), Some(kind)) = (parts.next(), parts.next(), parts.next())
            {
                let kind = kind.trim_end_matches(':');
                missed_namespaces.insert(ns.to_owned(), kind.to_owned());
            }
            continue;
        }
        if let Some((key, value)) = trimmed.split_once(' ') {
            match key {
                "cache.hits" => hits = value.trim().parse().ok(),
                "cache.misses" => misses = value.trim().parse().ok(),
                "cache.output.reused" => output_reused = value.trim() == "1",
                _ => {}
            }
        }
    }

    ParsedCacheStats {
        hits: hits.unwrap_or_else(|| panic!("missing cache.hits in stats:\n{stderr}")),
        misses: misses.unwrap_or_else(|| panic!("missing cache.misses in stats:\n{stderr}")),
        missed_namespaces,
        output_reused,
    }
}

fn ns_set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|s| (*s).to_owned()).collect()
}

struct WatchProcess {
    child: Child,
    lines: mpsc::Receiver<String>,
    seen: String,
}

impl WatchProcess {
    fn spawn(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Self {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
        cmd.current_dir(dir)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        for (k, v) in env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().expect("spawn light-cljs watch");
        let stderr = child.stderr.take().expect("piped stderr");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines() {
                match line {
                    Ok(line) => {
                        if tx.send(line).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            child,
            lines: rx,
            seen: String::new(),
        }
    }

    fn wait_for(&mut self, needle: &str) -> String {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            assert!(
                !remaining.is_zero(),
                "timed out waiting for {needle:?} in watch stderr:\n{}",
                self.seen
            );
            match self.lines.recv_timeout(remaining) {
                Ok(line) => {
                    self.seen.push_str(&line);
                    self.seen.push('\n');
                    if line.contains(needle) {
                        return line;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    panic!(
                        "timed out waiting for {needle:?} in watch stderr:\n{}",
                        self.seen
                    );
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    panic!(
                        "watch exited before printing {needle:?}\nstderr:\n{}",
                        self.seen
                    );
                }
            }
        }
    }
}

impl Drop for WatchProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

// ---------------------------------------------------------------------------
// 1. Warm local build gaining/losing `.lcljs` overrides and local library edits

#[test]
fn warm_local_build_override_gain_loss_and_local_edits_invalidate_exact_namespaces() {
    let dir = TempDir::new("local-override-cache");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let deps_cache = root.join("deps-cache");
    let compile_cache = root.join("compile-cache");
    let app = root.join("app");
    let lib = root.join("lib");

    write_file(&lib.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &lib.join("src/acme/api.cljs"),
        "(ns acme.api)\n(defn label [] \"upstream-v1\")\n",
    );
    write_file(
        &lib.join("src/acme/other.cljs"),
        "(ns acme.other)\n(defn tag [] \"other-v1\")\n",
    );
    write_file(
        &lib.join("src/acme/paired.cljc"),
        "(ns acme.paired)\n(defmacro wrap [x] `[:cljc-v1 ~x])\n",
    );
    write_file(
        &lib.join("src/acme/paired.cljs"),
        "(ns acme.paired)\n(defn show [] (wrap :cljs-v1))\n",
    );

    write_file(
        &app.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {acme/lib {:local/root \"../lib\"}}}\n",
    );
    write_file(
        &app.join("src/app/independent.cljs"),
        "(ns app.independent (:require [acme.other :as other]))\n\
         (defn info [] (str \"ind:\" (other/tag)))\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main\n\
           (:require [acme.paired :as paired]\n\
                     [acme.api :as api]\n\
                     [app.independent :as ind]))\n\
         (js/console.log (pr-str [(api/label) (paired/show) (ind/info)]))\n",
    );

    let deps_cache_str = deps_cache.to_string_lossy().into_owned();
    let compile_cache_str = compile_cache.to_string_lossy().into_owned();
    let env = [("LIGHT_CLJS_DEPS_CACHE", deps_cache_str.as_str())];
    let out_dir = app.join("out");
    let out_str = out_dir.to_string_lossy().into_owned();

    let compile = || {
        let (_, stderr) = run_ok(
            &app,
            &[
                "compile",
                "--deps",
                "--entry",
                "app.main",
                "--out-dir",
                &out_str,
                "--cache-dir",
                &compile_cache_str,
                "--cache-retention",
                "1",
                "--stats",
            ],
            &env,
        );
        let stats = parse_cache_stats(&stderr);
        let result = run_node_module(&out_dir.join("index.js"));
        (stats, result)
    };

    // 1. Cold build: all 5 namespaces miss and publish.
    let (cold, output) = compile();
    assert_eq!(
        output,
        "[\"upstream-v1\" [:cljc-v1 :cljs-v1] \"ind:other-v1\"]"
    );
    assert_eq!(cold.hits, 0, "{cold:?}");
    assert_eq!(cold.misses, 5, "{cold:?}");

    // 2. Warm build with no changes: every namespace hits.
    let (warm, output) = compile();
    assert_eq!(
        output,
        "[\"upstream-v1\" [:cljc-v1 :cljs-v1] \"ind:other-v1\"]"
    );
    assert_eq!(warm.hits, 5, "{warm:?}");
    assert_eq!(warm.misses, 0, "{warm:?}");

    // 3. Edit local library `acme.api`: only `acme.api` and its dependent `app.main` miss;
    //    `acme.other`, `acme.paired`, and `app.independent` stay cache hits.
    write_file(
        &lib.join("src/acme/api.cljs"),
        "(ns acme.api)\n(defn label [] \"upstream-v2\")\n",
    );
    let (edit_lib, output) = compile();
    assert_eq!(
        output,
        "[\"upstream-v2\" [:cljc-v1 :cljs-v1] \"ind:other-v1\"]"
    );
    assert_eq!(edit_lib.hits, 3, "{edit_lib:?}");
    assert_eq!(edit_lib.misses, 2, "{edit_lib:?}");
    assert_eq!(
        edit_lib
            .missed_namespaces
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>(),
        ns_set(&["acme.api", "app.main"]),
        "{edit_lib:?}"
    );

    // 4. Gain a `.lcljs` override for `acme.api` in the app root:
    //    only `acme.api` and `app.main` miss; unrelated namespaces stay hits.
    let api_override = app.join("src/acme/api.lcljs");
    write_file(
        &api_override,
        "(ns acme.api)\n(defn label [] #?(:cljs \"override-lcljs\"))\n",
    );
    let (gain_override, output) = compile();
    assert_eq!(
        output,
        "[\"override-lcljs\" [:cljc-v1 :cljs-v1] \"ind:other-v1\"]"
    );
    assert_eq!(gain_override.hits, 3, "{gain_override:?}");
    assert_eq!(gain_override.misses, 2, "{gain_override:?}");
    assert_eq!(
        gain_override
            .missed_namespaces
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>(),
        ns_set(&["acme.api", "app.main"]),
        "{gain_override:?}"
    );

    // 5. Lose the `.lcljs` override: reverts cleanly to `lib/src/acme/api.cljs`,
    //    invalidating only `acme.api` and `app.main` (with retention=1).
    fs::remove_file(&api_override).unwrap();
    let (lose_override, output) = compile();
    assert_eq!(
        output,
        "[\"upstream-v2\" [:cljc-v1 :cljs-v1] \"ind:other-v1\"]"
    );
    assert_eq!(lose_override.hits, 3, "{lose_override:?}");
    assert_eq!(lose_override.misses, 2, "{lose_override:?}");
    assert_eq!(
        lose_override
            .missed_namespaces
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>(),
        ns_set(&["acme.api", "app.main"]),
        "{lose_override:?}"
    );

    // 6. Gain `.lcljs` override on a two-file `.cljc`+`.cljs` namespace (`acme.paired`),
    //    edit the library's `.cljc` macro half, then remove the `.lcljs` override.
    let paired_override = app.join("src/acme/paired.lcljs");
    write_file(
        &paired_override,
        "(ns acme.paired)\n(defn show [] (wrap :override-lcljs))\n",
    );
    let (gain_paired, output) = compile();
    assert_eq!(
        output,
        "[\"upstream-v2\" [:cljc-v1 :override-lcljs] \"ind:other-v1\"]"
    );
    assert_eq!(gain_paired.hits, 3, "{gain_paired:?}");
    assert_eq!(gain_paired.misses, 2, "{gain_paired:?}");
    assert_eq!(
        gain_paired
            .missed_namespaces
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>(),
        ns_set(&["acme.paired", "app.main"]),
        "{gain_paired:?}"
    );

    write_file(
        &lib.join("src/acme/paired.cljc"),
        "(ns acme.paired)\n(defmacro wrap [x] `[:cljc-v2 ~x])\n",
    );
    let (edit_cljc, output) = compile();
    assert_eq!(
        output,
        "[\"upstream-v2\" [:cljc-v2 :override-lcljs] \"ind:other-v1\"]"
    );
    assert_eq!(edit_cljc.hits, 3, "{edit_cljc:?}");
    assert_eq!(edit_cljc.misses, 2, "{edit_cljc:?}");
    assert_eq!(
        edit_cljc
            .missed_namespaces
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>(),
        ns_set(&["acme.paired", "app.main"]),
        "{edit_cljc:?}"
    );

    fs::remove_file(&paired_override).unwrap();
    let (lose_paired, output) = compile();
    assert_eq!(
        output,
        "[\"upstream-v2\" [:cljc-v2 :cljs-v1] \"ind:other-v1\"]"
    );
    assert_eq!(lose_paired.hits, 3, "{lose_paired:?}");
    assert_eq!(lose_paired.misses, 2, "{lose_paired:?}");
    assert_eq!(
        lose_paired
            .missed_namespaces
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>(),
        ns_set(&["acme.paired", "app.main"]),
        "{lose_paired:?}"
    );

    // 7. Single-file compile reuses whole-program output cache on a warm hit,
    //    and invalidates when an override is added or removed.
    let single_compile = || {
        let (stdout, stderr) = run_ok(
            &app,
            &[
                "compile",
                "--deps",
                "--entry",
                "app.main",
                "--cache-dir",
                &compile_cache_str,
                "--stats",
            ],
            &env,
        );
        (parse_cache_stats(&stderr), run_node_script(&stdout))
    };
    let (_, out1) = single_compile();
    assert_eq!(
        out1,
        "[\"upstream-v2\" [:cljc-v2 :cljs-v1] \"ind:other-v1\"]"
    );
    let (warm_single, out2) = single_compile();
    assert_eq!(out2, out1);
    assert!(warm_single.output_reused, "{warm_single:?}");
    write_file(
        &api_override,
        "(ns acme.api)\n(defn label [] \"single-override\")\n",
    );
    let (override_single, out3) = single_compile();
    assert!(!override_single.output_reused, "{override_single:?}");
    assert_eq!(
        out3,
        "[\"single-override\" [:cljc-v2 :cljs-v1] \"ind:other-v1\"]"
    );
}

// ---------------------------------------------------------------------------
// 2. Persistent resolution cache: hits, zero Git/network work, invalidations

#[test]
fn resolution_cache_tracks_manifest_alias_coordinate_root_and_missing_cache_changes() {
    let dir = TempDir::new("res-cache-matrix");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let res_cache = root.join("res-cache");
    let git_cache = root.join("git-cache");
    let maven_cache = root.join("maven-cache");
    let m2_repo = root.join("m2");
    let app = root.join("app");
    let local_lib = root.join("local-lib");
    let source_only_lib = root.join("source-only-lib");
    let dev_lib = root.join("dev-lib");

    // Local library with deps.edn
    write_file(&local_lib.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &local_lib.join("src/loc/core.cljs"),
        "(ns loc.core) (def v 1)\n",
    );

    // Source-only local library (no deps.edn yet)
    write_file(
        &source_only_lib.join("src/so/core.cljs"),
        "(ns so.core) (def v 1)\n",
    );

    // Dev alias override library
    write_file(&dev_lib.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &dev_lib.join("src/dev/core.cljs"),
        "(ns dev.core) (def v :dev)\n",
    );

    // Pinned local Git library with two commits and a tag
    let git_remote = root.join("git-remote");
    init_git_repo(&git_remote);
    write_file(&git_remote.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &git_remote.join("src/gitlib/core.cljs"),
        "(ns gitlib.core) (def v 1)\n",
    );
    let sha1 = commit_all(&git_remote, "v1");
    run_git(&git_remote, &["tag", "v1.0.0"]);

    write_file(
        &git_remote.join("src/gitlib/core.cljs"),
        "(ns gitlib.core) (def v 2)\n",
    );
    let sha2 = commit_all(&git_remote, "v2");
    let git_url = file_url(&git_remote);

    // Fixture Maven release in isolated m2 repo
    let jar1 = build_jar(&[(
        "mvnlib/core.cljs",
        b"(ns mvnlib.core) (defn v [] \"1.0.0\")\n",
    )]);
    install_m2_artifact(
        &m2_repo,
        "org.example/mvnlib",
        "1.0.0",
        &simple_pom("org.example", "mvnlib", "1.0.0"),
        Some(&jar1),
    );
    let jar2 = build_jar(&[(
        "mvnlib/core.cljs",
        b"(ns mvnlib.core) (defn v [] \"2.0.0\")\n",
    )]);
    install_m2_artifact(
        &m2_repo,
        "org.example/mvnlib",
        "2.0.0",
        &simple_pom("org.example", "mvnlib", "2.0.0"),
        Some(&jar2),
    );

    // Root project
    fs::create_dir_all(app.join("src")).unwrap();
    fs::create_dir_all(app.join("dev-src")).unwrap();
    let manifest_path = app.join("deps.edn");
    let write_manifest = |git_sha: &str, git_tag: Option<&str>, mvn_ver: &str| {
        let tag_part = git_tag
            .map(|t| format!(" :git/tag \"{t}\""))
            .unwrap_or_default();
        write_file(
            &manifest_path,
            &format!(
                "{{:paths [\"src\"]\n \
                   :deps {{acme/loc {{:local/root \"../local-lib\"}}\n \
                          acme/so {{:local/root \"../source-only-lib\"}}\n \
                          acme/git {{:git/url \"{git_url}\" :git/sha \"{git_sha}\"{tag_part}}}\n \
                          org.example/mvnlib {{:mvn/version \"{mvn_ver}\"}}}}\n \
                   :aliases {{:dev {{:extra-paths [\"dev-src\"]\n \
                                    :extra-deps {{acme/dev {{:local/root \"../dev-lib\"}}}}}}}}}}\n"
            ),
        );
    };
    write_manifest(&sha1, Some("v1.0.0"), "1.0.0");

    let make_opts = |aliases: &[&str], offline_git: Option<&Path>| {
        let maven = MavenResolver::new(&maven_cache)
            .with_m2_repo(&m2_repo)
            .with_repositories(vec![]);
        let mut opts = ResolveOptions::new()
            .with_git_cache_dir(&git_cache)
            .with_maven_resolver(maven)
            .with_resolution_cache_dir(&res_cache)
            .with_aliases(aliases.iter().copied());
        if let Some(program) = offline_git {
            opts = opts.with_git_program(program.as_os_str());
        }
        opts
    };

    // 1. Cold resolve populates resolution cache, Git cache, and JAR extraction cache.
    let cold = resolve_manifest_cached(&manifest_path, &make_opts(&[], None)).unwrap();
    assert_eq!(cold.cache_status, ResolutionCacheStatus::Resolved);
    assert_eq!(cold.resolved.source_roots().len(), 5);

    // 2. Warm offline resolve with trap `git` binary hits resolution cache with
    //    exact round-tripped equality and ZERO Git invocations.
    let trap_dir = root.join("trap-bin");
    let sentinel = root.join("git-invoked.txt");
    #[cfg(unix)]
    let trap_git = create_git_trap(&trap_dir, &sentinel);
    #[cfg(not(unix))]
    let trap_git = trap_dir.join("nonexistent-git.exe");

    let warm = resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git))).unwrap();
    assert_eq!(warm.cache_status, ResolutionCacheStatus::Hit);
    assert_eq!(warm.resolved, cold.resolved);
    assert!(
        !sentinel.exists(),
        "warm resolution hit must never invoke git"
    );

    // 3. Alias change misses into its own slot, then both `[]` and `["dev"]` hit offline.
    let dev_cold =
        resolve_manifest_cached(&manifest_path, &make_opts(&["dev"], Some(&trap_git))).unwrap();
    assert_eq!(dev_cold.cache_status, ResolutionCacheStatus::Resolved);
    assert_eq!(dev_cold.resolved.source_roots().len(), 7);

    let dev_warm =
        resolve_manifest_cached(&manifest_path, &make_opts(&["dev"], Some(&trap_git))).unwrap();
    assert_eq!(dev_warm.cache_status, ResolutionCacheStatus::Hit);
    assert_eq!(dev_warm.resolved, dev_cold.resolved);

    let base_still_warm =
        resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git))).unwrap();
    assert_eq!(base_still_warm.cache_status, ResolutionCacheStatus::Hit);
    assert!(!sentinel.exists());

    // 4. Transitive local library `deps.edn` edit invalidates resolution cache.
    fs::create_dir_all(local_lib.join("extra")).unwrap();
    write_file(
        &local_lib.join("deps.edn"),
        "{:paths [\"src\" \"extra\"]}\n",
    );
    let after_local_edit =
        resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git))).unwrap();
    assert_eq!(
        after_local_edit.cache_status,
        ResolutionCacheStatus::Resolved
    );
    assert_eq!(after_local_edit.resolved.source_roots().len(), 6);
    assert!(
        after_local_edit
            .resolved
            .source_roots()
            .contains(&canonical_path::canonicalize(local_lib.join("extra")).unwrap())
    );
    let after_local_warm =
        resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git))).unwrap();
    assert_eq!(after_local_warm.cache_status, ResolutionCacheStatus::Hit);

    // 5. Adding `deps.edn` to a previously source-only local library invalidates resolution cache.
    fs::create_dir_all(source_only_lib.join("alt")).unwrap();
    write_file(&source_only_lib.join("deps.edn"), "{:paths [\"alt\"]}\n");
    let after_so_manifest =
        resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git))).unwrap();
    assert_eq!(
        after_so_manifest.cache_status,
        ResolutionCacheStatus::Resolved
    );
    assert!(
        after_so_manifest
            .resolved
            .source_roots()
            .contains(&canonical_path::canonicalize(source_only_lib.join("alt")).unwrap())
    );

    // 6. Corrupt resolution cache file is silently treated as a miss and rewritten.
    let v1_dir = res_cache.join("v1");
    for entry in fs::read_dir(&v1_dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) == Some("res") {
            write_bytes(&path, b"corrupt-bytes");
        }
    }
    let after_corrupt =
        resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git))).unwrap();
    assert_eq!(after_corrupt.cache_status, ResolutionCacheStatus::Resolved);
    let after_rewrite =
        resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git))).unwrap();
    assert_eq!(after_rewrite.cache_status, ResolutionCacheStatus::Hit);

    // 7. Coordinate change (Maven version 1.0.0 -> 2.0.0, then Git sha1 -> sha2) invalidates.
    write_manifest(&sha1, Some("v1.0.0"), "2.0.0");
    let after_mvn =
        resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git))).unwrap();
    assert_eq!(after_mvn.cache_status, ResolutionCacheStatus::Resolved);
    assert_ne!(
        after_mvn.resolved.source_roots(),
        after_rewrite.resolved.source_roots()
    );

    write_manifest(&sha2, None, "2.0.0");
    let after_git = resolve_manifest_cached(&manifest_path, &make_opts(&[], None)).unwrap();
    assert_eq!(after_git.cache_status, ResolutionCacheStatus::Resolved);
    assert_ne!(
        after_git.resolved.source_roots(),
        after_mvn.resolved.source_roots()
    );

    // 8. Missing extracted Maven JAR root invalidates resolution cache and re-extracts offline.
    let extracted_dir = maven_cache.join("v1/extracted");
    assert!(extracted_dir.is_dir());
    fs::remove_dir_all(&extracted_dir).unwrap();
    let after_missing_extract =
        resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git))).unwrap();
    assert_eq!(
        after_missing_extract.cache_status,
        ResolutionCacheStatus::Resolved
    );
    assert!(extracted_dir.is_dir());

    // 9. Missing Git checkout while offline (deleted remote + trap git) invalidates and fails.
    fs::remove_dir_all(&git_remote).unwrap();
    fs::remove_dir_all(git_cache.join("v1/checkouts")).unwrap();
    let err = resolve_manifest_cached(&manifest_path, &make_opts(&[], Some(&trap_git)))
        .expect_err("deleted cached Git checkout must invalidate and fail offline");
    assert!(!err.to_string().is_empty());
}

// ---------------------------------------------------------------------------
// 3. Compiler cache tracks alias, coordinate, and root-order changes via CLI

#[test]
fn compiler_cache_tracks_alias_coordinate_and_root_order_changes() {
    let dir = TempDir::new("compiler-cache-coords");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let deps_cache = root.join("deps-cache");
    let compile_cache = root.join("compile-cache");
    let app = root.join("app");
    let lib_v1 = root.join("lib-v1");
    let lib_v2 = root.join("lib-v2");

    write_file(&lib_v1.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &lib_v1.join("src/acme/val.cljs"),
        "(ns acme.val) (defn current [] :v1)\n",
    );
    write_file(&lib_v2.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &lib_v2.join("src/acme/val.cljs"),
        "(ns acme.val) (defn current [] :v2)\n",
    );

    write_file(
        &app.join("deps.edn"),
        "{:paths [\"src\" \"extra\"]\n \
          :deps {acme/val {:local/root \"../lib-v1\"}}\n \
          :aliases {:v2 {:override-deps {acme/val {:local/root \"../lib-v2\"}}}}}\n",
    );
    write_file(
        &app.join("extra/app/helper.cljs"),
        "(ns app.helper) (defn tag [] :helper)\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [acme.val :as v] [app.helper :as h]))\n\
         (js/console.log (pr-str [(v/current) (h/tag)]))\n",
    );

    let deps_cache_str = deps_cache.to_string_lossy().into_owned();
    let compile_cache_str = compile_cache.to_string_lossy().into_owned();
    let env = [("LIGHT_CLJS_DEPS_CACHE", deps_cache_str.as_str())];

    let compile_with = |extra_args: &[&str]| {
        let mut args = vec![
            "compile",
            "--deps",
            "--entry",
            "app.main",
            "--cache-dir",
            &compile_cache_str,
            "--stats",
        ];
        args.extend_from_slice(extra_args);
        let (stdout, stderr) = run_ok(&app, &args, &env);
        (parse_cache_stats(&stderr), run_node_script(&stdout))
    };

    // Cold -> warm hit on :v1
    let (_, out) = compile_with(&[]);
    assert_eq!(out, "[:v1 :helper]");
    let (warm, out) = compile_with(&[]);
    assert_eq!(out, "[:v1 :helper]");
    assert_eq!(warm.misses, 0, "{warm:?}");
    assert!(warm.output_reused, "{warm:?}");

    // Switching alias to :v2 invalidates and emits :v2
    let (alias_v2, out) = compile_with(&["--deps-alias", ":v2"]);
    assert_eq!(out, "[:v2 :helper]");
    assert!(!alias_v2.output_reused, "{alias_v2:?}");
    assert!(alias_v2.misses >= 2, "{alias_v2:?}");

    // Warm hit on :v2
    let (alias_v2_warm, out) = compile_with(&["--deps-alias", ":v2"]);
    assert_eq!(out, "[:v2 :helper]");
    assert_eq!(alias_v2_warm.misses, 0, "{alias_v2_warm:?}");
    assert!(alias_v2_warm.output_reused, "{alias_v2_warm:?}");

    // Reordering roots in deps.edn invalidates resolution keys in compiler cache
    write_file(
        &app.join("deps.edn"),
        "{:paths [\"extra\" \"src\"]\n \
          :deps {acme/val {:local/root \"../lib-v1\"}}}\n",
    );
    let (reordered, out) = compile_with(&[]);
    assert_eq!(out, "[:v1 :helper]");
    assert!(reordered.misses > 0, "{reordered:?}");
    assert!(
        reordered
            .missed_namespaces
            .values()
            .any(|kind| kind == "resolution"),
        "reordering roots should cause resolution-key misses: {reordered:?}"
    );
}

// ---------------------------------------------------------------------------
// 4. Watch refreshes on manifest edits, local library manifest edits, and overrides

#[test]
fn watch_refreshes_on_manifest_edits_local_lib_manifest_edits_and_live_overrides() {
    let dir = TempDir::new("watch-manifest-refresh");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let deps_cache = root.join("deps-cache");
    let app = root.join("app");
    let lib_a = root.join("lib-a");
    let lib_b = root.join("lib-b");

    write_file(&lib_a.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &lib_a.join("src/acme/api.cljs"),
        "(ns acme.api)\n(defn label [] \"lib-a-v1\")\n",
    );
    write_file(&lib_b.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &lib_b.join("src/acme/api.cljs"),
        "(ns acme.api)\n(defn label [] \"lib-b-v1\")\n",
    );
    write_file(
        &lib_b.join("extra/acme/extra.cljs"),
        "(ns acme.extra)\n(defn tag [] \"+extra\")\n",
    );

    write_file(
        &app.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {acme/api {:local/root \"../lib-a\"}}}\n",
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps true\n \
          :http {:port 0}\n \
          :fs-watch {:loop-wait 40}\n \
          :builds {:app {:target :esm :output-dir \"out/watch\" :modules {:main {:entries [app.main]}}}}}\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [acme.api :as api]))\n\
         (js/console.log (api/label))\n",
    );

    let deps_cache_str = deps_cache.to_string_lossy().into_owned();
    let env = [("LIGHT_CLJS_DEPS_CACHE", deps_cache_str.as_str())];

    // Part A: config-file watch (`light-cljs watch app`)
    {
        let mut watch = WatchProcess::spawn(&app, &["watch", "app", "--no-nrepl"], &env);
        watch.wait_for("[:app] built app.main");
        assert_eq!(run_node_module(&app.join("out/watch/index.js")), "lib-a-v1");

        // 1. Live add `.lcljs` override in app root.
        let override_path = app.join("src/acme/api.lcljs");
        write_file(
            &override_path,
            "(ns acme.api)\n(defn label [] \"live-lcljs-override\")\n",
        );
        watch.wait_for("recompiled acme.api");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "live-lcljs-override"
        );

        // 2. Live remove `.lcljs` override: falls back to `lib-a`.
        fs::remove_file(&override_path).unwrap();
        watch.wait_for("recompiled acme.api");
        assert_eq!(run_node_module(&app.join("out/watch/index.js")), "lib-a-v1");

        // 3. Edit root `deps.edn` to switch coordinate from `lib-a` to `lib-b`.
        write_file(
            &app.join("deps.edn"),
            "{:paths [\"src\"]\n :deps {acme/api {:local/root \"../lib-b\"}}}\n",
        );
        watch.wait_for("restarting the build");
        watch.wait_for("[:app] built app.main");
        assert_eq!(run_node_module(&app.join("out/watch/index.js")), "lib-b-v1");

        // 4. Edit transitive local library `lib-b/deps.edn` to add `"extra"` path,
        //    and require `acme.extra` from `lib-b/src/acme/api.cljs`.
        write_file(
            &lib_b.join("src/acme/api.cljs"),
            "(ns acme.api (:require [acme.extra :as ex]))\n\
             (defn label [] (str \"lib-b\" (ex/tag)))\n",
        );
        write_file(&lib_b.join("deps.edn"), "{:paths [\"src\" \"extra\"]}\n");
        watch.wait_for("restarting the build");
        watch.wait_for("[:app] built app.main");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "lib-b+extra"
        );

        // 5. Invalid edit to `deps.edn` prints diagnostic without exiting; fixing recovers.
        write_file(&app.join("deps.edn"), "{:paths [\"src\"\n");
        watch.wait_for("light-cljs:");
        write_file(
            &app.join("deps.edn"),
            "{:paths [\"src\"]\n :deps {acme/api {:local/root \"../lib-a\"}}}\n",
        );
        watch.wait_for("restarting the build");
        watch.wait_for("[:app] built app.main");
        assert_eq!(run_node_module(&app.join("out/watch/index.js")), "lib-a-v1");
    }

    // Part B: flag-mode watch (`light-cljs watch --entry app.main --deps ...`)
    {
        let mut watch = WatchProcess::spawn(
            &app,
            &[
                "watch",
                "--entry",
                "app.main",
                "--deps",
                "--out-dir",
                "out/flag",
                "--poll-ms",
                "40",
            ],
            &env,
        );
        watch.wait_for("built app.main");
        assert_eq!(run_node_module(&app.join("out/flag/index.js")), "lib-a-v1");

        write_file(
            &app.join("deps.edn"),
            "{:paths [\"src\"]\n :deps {acme/api {:local/root \"../lib-b\"}}}\n",
        );
        watch.wait_for("restarting the build");
        watch.wait_for("built app.main");
        assert_eq!(
            run_node_module(&app.join("out/flag/index.js")),
            "lib-b+extra"
        );
    }
}

// ---------------------------------------------------------------------------
// 5. Offline warm watch start, zero Git/network work, and missing cached roots

#[test]
fn watch_offline_warm_start_and_missing_cached_root_recovery_and_diagnostic() {
    let dir = TempDir::new("watch-offline-missing-root");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let deps_cache = root.join("deps-cache");
    let m2_repo = root.join("m2");
    let app = root.join("app");

    // Local Git repo (will be deleted before offline warm start)
    let git_remote = root.join("git-remote");
    init_git_repo(&git_remote);
    write_file(&git_remote.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &git_remote.join("src/gitdep/core.cljs"),
        "(ns gitdep.core)\n(defn msg [] \"from-git\")\n",
    );
    let sha = commit_all(&git_remote, "initial");
    let git_url = file_url(&git_remote);

    // Local Maven fixture in isolated m2 repo
    let jar = build_jar(&[(
        "mvndep/core.cljs",
        b"(ns mvndep.core)\n(defn msg [] \"from-mvn\")\n",
    )]);
    install_m2_artifact(
        &m2_repo,
        "org.example/mvndep",
        "1.0.0",
        &simple_pom("org.example", "mvndep", "1.0.0"),
        Some(&jar),
    );

    write_file(
        &app.join("deps.edn"),
        &format!(
            "{{:paths [\"src\"]\n \
               :deps {{acme/gitdep {{:git/url \"{git_url}\" :git/sha \"{sha}\"}}\n \
                      org.example/mvndep {{:mvn/version \"1.0.0\"}}}}}}\n"
        ),
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps true\n \
          :http {:port 0}\n \
          :fs-watch {:loop-wait 40}\n \
          :builds {:app {:target :esm :output-dir \"out/watch\" :modules {:main {:entries [app.main]}}}}}\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [gitdep.core :as g] [mvndep.core :as m]))\n\
         (js/console.log (str (g/msg) \"+\" (m/msg)))\n",
    );

    let deps_cache_str = deps_cache.to_string_lossy().into_owned();
    let m2_str = m2_repo.to_string_lossy().into_owned();
    let cold_env = [
        ("LIGHT_CLJS_DEPS_CACHE", deps_cache_str.as_str()),
        ("LIGHT_CLJS_M2_REPO", m2_str.as_str()),
    ];

    // 1. Cold compile populates Git checkout, Maven extraction, resolution cache, and compiler cache.
    run_ok(&app, &["compile", "app"], &cold_env);
    assert_eq!(
        run_node_module(&app.join("out/watch/index.js")),
        "from-git+from-mvn"
    );

    // Delete the original Git remote so any Git fetch would fail immediately.
    fs::remove_dir_all(&git_remote).unwrap();

    // Prepare offline environment with a trap `git` binary prepended to PATH on Unix.
    let trap_dir = root.join("trap-bin");
    let sentinel = root.join("git-invoked.txt");
    let mut offline_env_owned: Vec<(String, String)> = vec![
        ("LIGHT_CLJS_DEPS_CACHE".to_owned(), deps_cache_str.clone()),
        ("LIGHT_CLJS_M2_REPO".to_owned(), m2_str.clone()),
    ];
    #[cfg(unix)]
    {
        create_git_trap(&trap_dir, &sentinel);
        let orig_path = std::env::var("PATH").unwrap_or_default();
        offline_env_owned.push((
            "PATH".to_owned(),
            format!("{}:{orig_path}", trap_dir.display()),
        ));
    }
    let offline_env: Vec<(&str, &str)> = offline_env_owned
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();

    // 2. Warm offline `light-cljs deps` and `light-cljs watch app` must succeed with zero Git work.
    let (tree_out, _) = run_ok(&app, &["deps", "app"], &offline_env);
    assert!(tree_out.contains("acme/gitdep"), "{tree_out}");
    assert!(tree_out.contains("org.example/mvndep"), "{tree_out}");
    assert!(
        !sentinel.exists(),
        "warm offline `deps` must not invoke git"
    );

    {
        let mut watch = WatchProcess::spawn(&app, &["watch", "app", "--no-nrepl"], &offline_env);
        watch.wait_for("[:app] built app.main");
        assert!(
            !sentinel.exists(),
            "warm offline watch startup must not invoke git"
        );
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "from-git+from-mvn"
        );

        // 3. Delete extracted Maven JAR root while JAR stays in isolated m2 repo:
        //    watch detects missing cached root, re-extracts offline, and restarts cleanly.
        let extracted_dir = deps_cache.join("maven/v1/extracted");
        assert!(extracted_dir.is_dir());
        fs::remove_dir_all(&extracted_dir).unwrap();
        watch.wait_for("restarting the build");
        watch.wait_for("[:app] built app.main");
        assert!(extracted_dir.is_dir());
        assert!(
            !sentinel.exists(),
            "Maven re-extraction must not invoke git"
        );
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "from-git+from-mvn"
        );

        // 4. Delete cached Git checkout while offline (remote deleted):
        //    watch detects missing cached root and emits an explicit restart/cache diagnostic.
        // Without the Unix git trap, remove the local mirror too so Git
        // cannot reconstruct the checkout without contacting the remote.
        #[cfg(not(unix))]
        fs::remove_dir_all(deps_cache.join("git/v1/repos")).unwrap();
        fs::remove_dir_all(deps_cache.join("git/v1/checkouts")).unwrap();
        // Git's stderr can span several lines before the restart advice.
        let start = watch.seen.len();
        watch.wait_for("restart the watch");
        let diag = &watch.seen[start..];
        assert!(
            diag.contains("cached dependency root") && diag.contains("is missing"),
            "expected explicit missing cached root diagnostic, got: {diag}"
        );
    }
}

// ---------------------------------------------------------------------------
// 6. Zero Git and zero network connections on warm hits + symlink invalidation

#[test]
fn warm_hit_performs_zero_git_and_zero_network_work_and_tracks_symlinks() {
    let dir = TempDir::new("zero-net-git-warm");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let res_cache = root.join("res-cache");
    let git_cache = root.join("git-cache");
    let maven_cache = root.join("maven-cache");
    let m2_repo = root.join("m2");
    let app = root.join("app");

    // Local Git repo
    let git_remote = root.join("git-remote");
    init_git_repo(&git_remote);
    write_file(&git_remote.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &git_remote.join("src/gitdep/core.cljs"),
        "(ns gitdep.core) (def v 1)\n",
    );
    let sha = commit_all(&git_remote, "v1");
    let git_url = file_url(&git_remote);

    // Local Maven fixture
    let jar = build_jar(&[("mvndep/core.cljs", b"(ns mvndep.core) (def v 1)\n")]);
    install_m2_artifact(
        &m2_repo,
        "org.example/mvndep",
        "1.0.0",
        &simple_pom("org.example", "mvndep", "1.0.0"),
        Some(&jar),
    );

    // Two local target directories (for symlink retarget check on Unix)
    let target_a = root.join("target-a");
    let target_b = root.join("target-b");
    write_file(&target_a.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &target_a.join("src/sym/core.cljs"),
        "(ns sym.core) (def v :a)\n",
    );
    write_file(&target_b.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &target_b.join("src/sym/core.cljs"),
        "(ns sym.core) (def v :b)\n",
    );

    let local_link = root.join("local-link");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target_a, &local_link).unwrap();
    #[cfg(not(unix))]
    {
        write_file(&local_link.join("deps.edn"), "{:paths [\"src\"]}\n");
        write_file(
            &local_link.join("src/sym/core.cljs"),
            "(ns sym.core) (def v :a)\n",
        );
    }

    fs::create_dir_all(app.join("src")).unwrap();
    let manifest_path = app.join("deps.edn");
    write_file(
        &manifest_path,
        &format!(
            "{{:paths [\"src\"]\n \
               :deps {{acme/sym {{:local/root \"../local-link\"}}\n \
                      acme/git {{:git/url \"{git_url}\" :git/sha \"{sha}\"}}\n \
                      org.example/mvndep {{:mvn/version \"1.0.0\"}}}}}}\n"
        ),
    );

    // Cold resolve populates git cache, maven extraction cache, and resolution cache.
    let cold_opts = ResolveOptions::new()
        .with_git_cache_dir(&git_cache)
        .with_maven_resolver(
            MavenResolver::new(&maven_cache)
                .with_m2_repo(&m2_repo)
                .with_repositories(vec![]),
        )
        .with_resolution_cache_dir(&res_cache);
    let cold = resolve_manifest_cached(&manifest_path, &cold_opts).unwrap();
    assert_eq!(cold.cache_status, ResolutionCacheStatus::Resolved);

    // Start a loopback TCP listener acting as a network trap repository.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let connections = Arc::new(AtomicUsize::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let conn_counter = Arc::clone(&connections);
    let stop_flag = Arc::clone(&stop);
    let handle = std::thread::spawn(move || {
        while !stop_flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((_stream, _)) => {
                    conn_counter.fetch_add(1, Ordering::SeqCst);
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });

    let trap_dir = root.join("trap-bin");
    let sentinel = root.join("git-invoked.txt");
    #[cfg(unix)]
    let trap_git = create_git_trap(&trap_dir, &sentinel);
    #[cfg(not(unix))]
    let trap_git = trap_dir.join("nonexistent-git.exe");

    let trap_opts = ResolveOptions::new()
        .with_git_cache_dir(&git_cache)
        .with_git_program(trap_git.as_os_str())
        .with_maven_resolver(
            MavenResolver::new(&maven_cache)
                .with_m2_repo(&m2_repo)
                .with_repositories(vec![MavenRepository::new(
                    "trap",
                    format!("https://127.0.0.1:{port}"),
                )]),
        )
        .with_resolution_cache_dir(&res_cache);

    // 1. Warm hit via resolution cache: zero Git spawns, zero TCP connections.
    let warm = resolve_manifest_cached(&manifest_path, &trap_opts).unwrap();
    assert_eq!(warm.cache_status, ResolutionCacheStatus::Hit);
    assert_eq!(warm.resolved, cold.resolved);
    assert!(!sentinel.exists(), "warm hit must not invoke git");
    assert_eq!(
        connections.load(Ordering::SeqCst),
        0,
        "warm hit must not touch network"
    );

    // 2. Even after deleting the resolution cache itself, warm Git + Maven caches
    //    re-resolve with zero Git spawns and zero TCP connections.
    fs::remove_dir_all(&res_cache).unwrap();
    let warm_rebuilt = resolve_manifest_cached(&manifest_path, &trap_opts).unwrap();
    assert_eq!(warm_rebuilt.cache_status, ResolutionCacheStatus::Resolved);
    assert_eq!(warm_rebuilt.resolved, cold.resolved);
    assert!(
        !sentinel.exists(),
        "warm Git cache rebuild must not invoke git"
    );
    assert_eq!(
        connections.load(Ordering::SeqCst),
        0,
        "warm Maven cache rebuild must not touch network"
    );

    // 3. Retargeting a symlinked `:local/root` directory invalidates resolution cache.
    #[cfg(unix)]
    {
        fs::remove_file(&local_link).unwrap();
        std::os::unix::fs::symlink(&target_b, &local_link).unwrap();
        let after_retarget = resolve_manifest_cached(&manifest_path, &trap_opts).unwrap();
        assert_eq!(after_retarget.cache_status, ResolutionCacheStatus::Resolved);
        assert!(
            after_retarget
                .resolved
                .source_roots()
                .contains(&canonical_path::canonicalize(target_b.join("src")).unwrap())
        );
        assert!(
            !after_retarget
                .resolved
                .source_roots()
                .contains(&canonical_path::canonicalize(target_a.join("src")).unwrap())
        );
    }

    stop.store(true, Ordering::Relaxed);
    let _ = handle.join();
}

// ---------------------------------------------------------------------------
// 7. Absent default `src` directories invalidate cache and refresh watch

#[test]
fn absent_default_source_dirs_invalidate_cache_and_refresh_watch() {
    let dir = TempDir::new("absent-default-src");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let res_cache = root.join("res-cache");
    let deps_cache = root.join("deps-cache");
    let app = root.join("app");
    let lib = root.join("lib");

    // Part A: persistent resolution cache with omitted `:paths` while both
    // root `app/src` and local library `lib/src` are initially absent.
    write_file(&lib.join("deps.edn"), "{}\n");
    write_file(
        &app.join("deps.edn"),
        "{:deps {acme/lib {:local/root \"../lib\"}}}\n",
    );
    let manifest_path = app.join("deps.edn");
    let opts = ResolveOptions::new().with_resolution_cache_dir(&res_cache);

    let cold = resolve_manifest_cached(&manifest_path, &opts).unwrap();
    assert_eq!(cold.cache_status, ResolutionCacheStatus::Resolved);
    assert!(cold.resolved.source_roots().is_empty());

    let warm = resolve_manifest_cached(&manifest_path, &opts).unwrap();
    assert_eq!(warm.cache_status, ResolutionCacheStatus::Hit);
    assert_eq!(warm.resolved, cold.resolved);

    // Creating the local library's default `src` must invalidate the cache.
    fs::create_dir_all(lib.join("src")).unwrap();
    let lib_src = canonical_path::canonicalize(lib.join("src")).unwrap();
    let after_lib_src = resolve_manifest_cached(&manifest_path, &opts).unwrap();
    assert_eq!(after_lib_src.cache_status, ResolutionCacheStatus::Resolved);
    assert_eq!(
        after_lib_src.resolved.source_roots(),
        std::slice::from_ref(&lib_src)
    );

    let after_lib_warm = resolve_manifest_cached(&manifest_path, &opts).unwrap();
    assert_eq!(after_lib_warm.cache_status, ResolutionCacheStatus::Hit);
    assert_eq!(after_lib_warm.resolved, after_lib_src.resolved);

    // Creating the root project's default `src` must also invalidate the cache.
    fs::create_dir_all(app.join("src")).unwrap();
    let app_src = canonical_path::canonicalize(app.join("src")).unwrap();
    let after_app_src = resolve_manifest_cached(&manifest_path, &opts).unwrap();
    assert_eq!(after_app_src.cache_status, ResolutionCacheStatus::Resolved);
    assert_eq!(
        after_app_src.resolved.source_roots(),
        &[app_src.clone(), lib_src.clone()]
    );

    let after_app_warm = resolve_manifest_cached(&manifest_path, &opts).unwrap();
    assert_eq!(after_app_warm.cache_status, ResolutionCacheStatus::Hit);
    assert_eq!(after_app_warm.resolved, after_app_src.resolved);

    // Removing `app/src` invalidates back to `[lib_src]`, and recreating it picks it up again.
    fs::remove_dir_all(app.join("src")).unwrap();
    let after_remove = resolve_manifest_cached(&manifest_path, &opts).unwrap();
    assert_eq!(after_remove.cache_status, ResolutionCacheStatus::Resolved);
    assert_eq!(
        after_remove.resolved.source_roots(),
        std::slice::from_ref(&lib_src)
    );

    fs::create_dir_all(app.join("src")).unwrap();
    let after_recreate = resolve_manifest_cached(&manifest_path, &opts).unwrap();
    assert_eq!(after_recreate.cache_status, ResolutionCacheStatus::Resolved);
    assert_eq!(after_recreate.resolved.source_roots(), &[app_src, lib_src]);

    // Part B: watch refresh when absent default `src` directories appear in a
    // local library and in the root project (starting from a warm cache hit).
    let w_app = root.join("watch-app");
    let w_base = root.join("watch-base");
    let w_lib = root.join("watch-lib");
    write_file(&w_base.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &w_base.join("src/acme/api.cljs"),
        "(ns acme.api)\n(defn label [] \"from-base\")\n",
    );
    write_file(
        &w_base.join("src/app/main.cljs"),
        "(ns app.main (:require [acme.api :as api]))\n(js/console.log (api/label))\n",
    );
    write_file(&w_lib.join("deps.edn"), "{}\n");
    write_file(
        &w_app.join("deps.edn"),
        "{:deps {acme/base {:local/root \"../watch-base\"}\n \
                 acme/lib {:local/root \"../watch-lib\"}}}\n",
    );
    write_file(
        &w_app.join("light-cljs.edn"),
        "{:deps true\n \
          :http {:port 0}\n \
          :fs-watch {:loop-wait 40}\n \
          :builds {:app {:target :esm :output-dir \"out/watch\" :modules {:main {:entries [app.main]}}}}}\n",
    );

    let deps_cache_str = deps_cache.to_string_lossy().into_owned();
    let env = [("LIGHT_CLJS_DEPS_CACHE", deps_cache_str.as_str())];

    // Warm the persistent resolution cache before starting watch so watch
    // loads absent default dirs from the cached resolution entry.
    run_ok(&w_app, &["compile", "app"], &env);
    assert_eq!(
        run_node_module(&w_app.join("out/watch/index.js")),
        "from-base"
    );

    let mut watch = WatchProcess::spawn(&w_app, &["watch", "app", "--no-nrepl"], &env);
    watch.wait_for("[:app] built app.main");
    assert_eq!(
        run_node_module(&w_app.join("out/watch/index.js")),
        "from-base"
    );

    // 1. Create the local library's previously absent default `src` directory.
    write_file(
        &w_lib.join("src/acme/api.lcljs"),
        "(ns acme.api)\n(defn label [] \"from-lib-default-src\")\n",
    );
    watch.wait_for("restarting the build");
    watch.wait_for("[:app] built app.main");
    assert_eq!(
        run_node_module(&w_app.join("out/watch/index.js")),
        "from-lib-default-src"
    );

    // 2. Remove the local library's default `src` directory; build falls back to base.
    fs::remove_dir_all(w_lib.join("src")).unwrap();
    watch.wait_for("restarting the build");
    watch.wait_for("[:app] built app.main");
    assert_eq!(
        run_node_module(&w_app.join("out/watch/index.js")),
        "from-base"
    );

    // 3. Create the root project's previously absent default `src` directory.
    write_file(
        &w_app.join("src/acme/api.lcljs"),
        "(ns acme.api)\n(defn label [] \"from-app-default-src\")\n",
    );
    watch.wait_for("restarting the build");
    watch.wait_for("[:app] built app.main");
    assert_eq!(
        run_node_module(&w_app.join("out/watch/index.js")),
        "from-app-default-src"
    );
}

// ---------------------------------------------------------------------------
// 8. Watch detects `:local/root` symlink retargeting in both watch modes

#[cfg(unix)]
#[test]
fn watch_detects_dependency_symlink_retargeting_in_both_modes() {
    let dir = TempDir::new("watch-symlink-retarget");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let deps_cache = root.join("deps-cache");
    let app = root.join("app");
    let target_a = root.join("target-a");
    let target_b = root.join("target-b");
    let local_link = root.join("local-link");

    write_file(&target_a.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &target_a.join("src/acme/sym.cljs"),
        "(ns acme.sym)\n(defn label [] \"from-target-a\")\n",
    );
    write_file(&target_b.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &target_b.join("src/acme/sym.cljs"),
        "(ns acme.sym)\n(defn label [] \"from-target-b\")\n",
    );
    std::os::unix::fs::symlink(&target_a, &local_link).unwrap();

    write_file(
        &app.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {acme/sym {:local/root \"../local-link\"}}}\n",
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps true\n \
          :http {:port 0}\n \
          :fs-watch {:loop-wait 40}\n \
          :builds {:app {:target :esm :output-dir \"out/watch\" :modules {:main {:entries [app.main]}}}}}\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [acme.sym :as sym]))\n(js/console.log (sym/label))\n",
    );

    let deps_cache_str = deps_cache.to_string_lossy().into_owned();
    let env = [("LIGHT_CLJS_DEPS_CACHE", deps_cache_str.as_str())];

    // Warm resolution cache so both watch startups exercise cached declared targets.
    run_ok(&app, &["compile", "app"], &env);
    assert_eq!(
        run_node_module(&app.join("out/watch/index.js")),
        "from-target-a"
    );

    // Part A: config-file watch (`light-cljs watch app`)
    {
        let mut watch = WatchProcess::spawn(&app, &["watch", "app", "--no-nrepl"], &env);
        watch.wait_for("[:app] built app.main");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "from-target-a"
        );

        // Retarget `local-link` from A to B while A remains on disk.
        fs::remove_file(&local_link).unwrap();
        std::os::unix::fs::symlink(&target_b, &local_link).unwrap();
        assert!(target_a.is_dir());
        watch.wait_for("changed target");
        watch.wait_for("[:app] built app.main");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "from-target-b"
        );

        // Retarget back from B to A while B remains on disk.
        fs::remove_file(&local_link).unwrap();
        std::os::unix::fs::symlink(&target_a, &local_link).unwrap();
        assert!(target_b.is_dir());
        watch.wait_for("changed target");
        watch.wait_for("[:app] built app.main");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "from-target-a"
        );
    }

    // Part B: flag-mode watch (`light-cljs watch --entry app.main --deps ...`)
    {
        let mut watch = WatchProcess::spawn(
            &app,
            &[
                "watch",
                "--entry",
                "app.main",
                "--deps",
                "--out-dir",
                "out/flag",
                "--poll-ms",
                "40",
            ],
            &env,
        );
        watch.wait_for("built app.main");
        assert_eq!(
            run_node_module(&app.join("out/flag/index.js")),
            "from-target-a"
        );

        // Retarget `local-link` from A to B while A remains on disk.
        fs::remove_file(&local_link).unwrap();
        std::os::unix::fs::symlink(&target_b, &local_link).unwrap();
        assert!(target_a.is_dir());
        watch.wait_for("changed target");
        watch.wait_for("built app.main");
        assert_eq!(
            run_node_module(&app.join("out/flag/index.js")),
            "from-target-b"
        );
    }
}

// ---------------------------------------------------------------------------
// 9. Watch recovers when inputs encountered during failed resolution are fixed

#[test]
fn watch_recovers_from_failed_resolution_inputs_in_both_modes() {
    let dir = TempDir::new("watch-failed-resolution-recovery");
    let root = canonical_path::canonicalize(&*dir).unwrap();
    let deps_cache = root.join("deps-cache");
    let app = root.join("app");
    let lib_a = root.join("lib-a");
    let lib_bad = root.join("lib-bad");
    let lib_new = root.join("lib-new");

    write_file(&lib_a.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &lib_a.join("src/acme/api.cljs"),
        "(ns acme.api)\n(defn label [] \"from-lib-a\")\n",
    );
    write_file(&lib_bad.join("deps.edn"), "{:paths [\"src\"\n");
    write_file(
        &lib_bad.join("src/acme/api.lcljs"),
        "(ns acme.api)\n(defn label [] \"from-fixed-lib-bad\")\n",
    );

    write_file(
        &app.join("deps.edn"),
        "{:paths [\"src\"]\n :deps {acme/api {:local/root \"../lib-a\"}}}\n",
    );
    write_file(
        &app.join("light-cljs.edn"),
        "{:deps true\n \
          :http {:port 0}\n \
          :fs-watch {:loop-wait 40}\n \
          :builds {:app {:target :esm :output-dir \"out/watch\" :modules {:main {:entries [app.main]}}}}}\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [acme.api :as api]))\n(js/console.log (api/label))\n",
    );

    let deps_cache_str = deps_cache.to_string_lossy().into_owned();
    let env = [("LIGHT_CLJS_DEPS_CACHE", deps_cache_str.as_str())];

    // Part A: config-file watch (`light-cljs watch app`)
    {
        let mut watch = WatchProcess::spawn(&app, &["watch", "app", "--no-nrepl"], &env);
        watch.wait_for("[:app] built app.main");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "from-lib-a"
        );

        // 1. Add a local dependency whose `deps.edn` is invalid.
        write_file(
            &app.join("deps.edn"),
            "{:paths [\"src\"]\n \
              :deps {acme/api {:local/root \"../lib-a\"}\n \
                     acme/bad {:local/root \"../lib-bad\"}}}\n",
        );
        let err_line = watch.wait_for("lib-bad");
        assert!(err_line.contains("deps.edn"), "{err_line}");

        // 2. Fix ONLY `lib-bad/deps.edn` (do NOT touch `app/deps.edn` or `light-cljs.edn`).
        write_file(&lib_bad.join("deps.edn"), "{:paths [\"src\"]}\n");
        watch.wait_for("restarting the build");
        watch.wait_for("[:app] built app.main");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "from-fixed-lib-bad"
        );

        // 3. Add a missing `:local/root` directory, then create it without touching `app/deps.edn`.
        write_file(
            &app.join("deps.edn"),
            "{:paths [\"src\"]\n \
              :deps {acme/api {:local/root \"../lib-a\"}\n \
                     acme/new {:local/root \"../lib-new\"}}}\n",
        );
        watch.wait_for("lib-new");

        write_file(
            &lib_new.join("src/acme/api.lcljs"),
            "(ns acme.api)\n(defn label [] \"from-created-lib-new\")\n",
        );
        watch.wait_for("restarting the build");
        watch.wait_for("[:app] built app.main");
        assert_eq!(
            run_node_module(&app.join("out/watch/index.js")),
            "from-created-lib-new"
        );
    }

    // Part B: flag-mode watch (`light-cljs watch --entry app.main --deps ...`)
    {
        write_file(
            &app.join("deps.edn"),
            "{:paths [\"src\"]\n :deps {acme/api {:local/root \"../lib-a\"}}}\n",
        );
        write_file(&lib_bad.join("deps.edn"), "{:paths [\"src\"\n");

        let mut watch = WatchProcess::spawn(
            &app,
            &[
                "watch",
                "--entry",
                "app.main",
                "--deps",
                "--out-dir",
                "out/flag",
                "--poll-ms",
                "40",
            ],
            &env,
        );
        watch.wait_for("built app.main");
        assert_eq!(
            run_node_module(&app.join("out/flag/index.js")),
            "from-lib-a"
        );

        // Add `lib-bad` with broken `deps.edn`.
        write_file(
            &app.join("deps.edn"),
            "{:paths [\"src\"]\n \
              :deps {acme/api {:local/root \"../lib-a\"}\n \
                     acme/bad {:local/root \"../lib-bad\"}}}\n",
        );
        let err_line = watch.wait_for("lib-bad");
        assert!(err_line.contains("deps.edn"), "{err_line}");

        // Fix ONLY `lib-bad/deps.edn` (do NOT touch `app/deps.edn`).
        write_file(&lib_bad.join("deps.edn"), "{:paths [\"src\"]}\n");
        watch.wait_for("restarting the build");
        watch.wait_for("built app.main");
        assert_eq!(
            run_node_module(&app.join("out/flag/index.js")),
            "from-fixed-lib-bad"
        );
    }
}
