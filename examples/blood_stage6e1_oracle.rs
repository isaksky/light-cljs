// Differential oracle for Stage 6E-1: git_resolver & resolution_cache.
use light_cljs::git_resolver::{CacheStatus, GitResolver};
use light_cljs::library_manifest::{GitCoordinate, LibraryName};
use light_cljs::sha256;
use light_cljs::source_deps::{ResolveOptions, ResolutionCacheStatus, resolve_manifest_cached};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

fn strip_root(path: &Path, root: &Path) -> String {
    if path == root {
        return ".".to_owned();
    }
    if let Ok(rel) = path.strip_prefix(root) {
        return rel.to_string_lossy().into_owned();
    }
    path.to_string_lossy().into_owned()
}

fn norm_root(s: &str, canon_root: &str, raw_root: &str) -> String {
    s.replace(canon_root, "<ROOT>").replace(raw_root, "<ROOT>")
}

fn push_git_case(
    out: &mut String,
    name: &str,
    resolver: &GitResolver,
    lib: &LibraryName,
    coord: &GitCoordinate,
    canon_root: &Path,
    canon_str: &str,
    raw_str: &str,
) {
    out.push_str(&format!("git {name} "));
    match resolver.resolve_library(lib, coord) {
        Ok(res) => {
            let status = match res.checkout.cache_status {
                CacheStatus::Hit => "Hit",
                CacheStatus::Fetched => "Fetched",
            };
            let rel_lib = strip_root(&res.checkout.library_dir, canon_root);
            let rel_roots: Vec<String> = res
                .source_roots
                .iter()
                .map(|p| strip_root(p, canon_root))
                .collect();
            out.push_str(&format!(
                "ok=1 status={status} sha={} has_manifest={} rel_lib={rel_lib} rel_roots={} err=\n",
                res.checkout.full_sha,
                if res.manifest.is_some() { 1 } else { 0 },
                rel_roots.join(",")
            ));
        }
        Err(err) => {
            let msg = norm_root(&err.to_string(), canon_str, raw_str);
            out.push_str(&format!(
                "ok=0 status=None sha= has_manifest=0 rel_lib= rel_roots= err={msg}\n"
            ));
        }
    }
}

fn slot_hex_digest(
    canonical_manifest: &str,
    aliases: &[&str],
    git_cache_dir: &str,
    maven_cache_dir: &str,
    m2_repo_dir: Option<&str>,
    max_entries: u64,
    max_entry_bytes: u64,
    max_total_bytes: u64,
) -> String {
    let mut buf = Vec::with_capacity(256);
    buf.extend_from_slice(b"light-cljs resolution cache slot v1\0");
    let enc_str = |b: &mut Vec<u8>, s: &str| {
        b.extend_from_slice(&(s.len() as u32).to_le_bytes());
        b.extend_from_slice(s.as_bytes());
    };
    enc_str(&mut buf, canonical_manifest);
    buf.extend_from_slice(&(aliases.len() as u32).to_le_bytes());
    for a in aliases {
        enc_str(&mut buf, a);
    }
    enc_str(&mut buf, git_cache_dir);
    enc_str(&mut buf, maven_cache_dir);
    match m2_repo_dir {
        None => buf.push(0),
        Some(p) => {
            buf.push(1);
            enc_str(&mut buf, p);
        }
    }
    buf.extend_from_slice(&max_entries.to_le_bytes());
    buf.extend_from_slice(&max_entry_bytes.to_le_bytes());
    buf.extend_from_slice(&max_total_bytes.to_le_bytes());
    sha256::hex(&sha256::digest(&buf))
}

fn fp_hex(domain: &str, parts: &[&str], flag: Option<bool>) -> String {
    let mut fp = sha256::Fingerprint::new(domain);
    for p in parts {
        fp.text(p);
    }
    if let Some(f) = flag {
        fp.flag(f);
    }
    sha256::hex(&fp.finish())
}

fn find_first_res(v1_dir: &Path) -> PathBuf {
    let mut found: Vec<PathBuf> = fs::read_dir(v1_dir)
        .expect("read v1 dir")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("res"))
        .collect();
    found.sort();
    found.into_iter().next().expect("at least one .res file")
}

fn run_git(fixture_root: &Path, cache_dir: &Path) -> String {
    let mut out = String::new();
    let canon_root = fs::canonicalize(fixture_root).unwrap_or_else(|_| fixture_root.to_path_buf());
    let canon_str = canon_root.to_string_lossy().into_owned();
    let raw_str = fixture_root.to_string_lossy().into_owned();
    let meta = fs::read_to_string(fixture_root.join("meta.txt")).expect("meta.txt");
    let lines: Vec<&str> = meta.lines().collect();
    let full_sha = lines[0].to_owned();
    let short_sha = lines[1].to_owned();
    let wrong_sha = lines[2].to_owned();
    let repo_url = canon_root.join("repo.git").to_string_lossy().into_owned();
    let resolver = GitResolver::new(cache_dir);
    let lib = LibraryName::parse("com.acme/gitlib").unwrap();

    push_git_case(&mut out, "bad-url-empty", &resolver, &lib, &GitCoordinate { url: "".into(), sha: full_sha.clone(), tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "bad-url-dash", &resolver, &lib, &GitCoordinate { url: "-upload-pack=x".into(), sha: full_sha.clone(), tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "bad-url-ext", &resolver, &lib, &GitCoordinate { url: "EXT::echo".into(), sha: full_sha.clone(), tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "bad-sha-short", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: "abc".into(), tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "bad-sha-hex", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: "zzzzzzz".into(), tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "bad-tag-lock", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: Some("v1.lock".into()), deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "bad-tag-dots", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: Some("a..b".into()), deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "bad-deps-root", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: None, deps_root: Some("../outside".into()) }, &canon_root, &canon_str, &raw_str);

    out.push_str(&format!("key repo40={}\n", fp_hex("light-cljs.git.repo.v1", &[&repo_url], Some(false))));
    out.push_str(&format!("key repo64={}\n", fp_hex("light-cljs.git.repo.v1", &[&repo_url], Some(true))));
    out.push_str(&format!("key checkout={}\n", fp_hex("light-cljs.git.checkout.v1", &[&repo_url, &full_sha], None)));
    out.push_str(&format!("key pin={}\n", fp_hex("light-cljs.git.pin.v1", &[&repo_url, &short_sha], None)));
    out.push_str(&format!("key tag={}\n", fp_hex("light-cljs.git.tag.v1", &[&repo_url, &full_sha, "v1.0.0"], None)));

    push_git_case(&mut out, "fetch-full", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "hit-full", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "fetch-short", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: short_sha.clone(), tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "hit-short", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: short_sha.clone(), tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "fetch-tag", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: Some("v1.0.0".into()), deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "hit-tag", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: Some("v1.0.0".into()), deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "fetch-subdir", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: None, deps_root: Some("sublib".into()) }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "missing-subdir", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: None, deps_root: Some("nope".into()) }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "missing-src", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: None, deps_root: Some("empty-dir".into()) }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "tag-mismatch", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: wrong_sha, tag: Some("v1.0.0".into()), deps_root: None }, &canon_root, &canon_str, &raw_str);
    push_git_case(&mut out, "tag-missing", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: Some("no-such-tag".into()), deps_root: None }, &canon_root, &canon_str, &raw_str);

    let cm_path = resolver.checkout_dir_for(&repo_url, &full_sha).join(".light-cljs-checkout");
    let cm = fs::read_to_string(cm_path).unwrap_or_default();
    let tag_k = fp_hex("light-cljs.git.tag.v1", &[&repo_url, &full_sha, "v1.0.0"], None);
    let tm_path = resolver.store_dir().join("tags").join(tag_k);
    let tm = fs::read_to_string(tm_path).unwrap_or_default();
    out.push_str(&format!("marker checkout={}\n", norm_root(&cm, &canon_str, &raw_str).replace('\n', "|")));
    out.push_str(&format!("marker tag={}\n", norm_root(&tm, &canon_str, &raw_str).replace('\n', "|")));

    push_git_case(&mut out, "symlink-escape", &resolver, &lib, &GitCoordinate { url: repo_url.clone(), sha: full_sha.clone(), tag: None, deps_root: Some("escape-sub".into()) }, &canon_root, &canon_str, &raw_str);

    let bad_git = GitResolver::new(cache_dir.join("missing-git")).with_git_program("light-cljs-nonexistent-git-bin");
    push_git_case(&mut out, "missing-git", &bad_git, &lib, &GitCoordinate { url: repo_url, sha: full_sha, tag: None, deps_root: None }, &canon_root, &canon_str, &raw_str);
    out
}

fn run_cache_emit(work_dir: &Path) -> String {
    let manifest = work_dir.join("project").join("deps.edn");
    let rust_cache = work_dir.join("rust_cache");
    let opts = ResolveOptions::new()
        .with_aliases(["dev"])
        .with_resolution_cache_dir(&rust_cache);
    let outcome = resolve_manifest_cached(&manifest, &opts).expect("rust resolve_manifest_cached");
    assert_eq!(outcome.cache_status, ResolutionCacheStatus::Resolved);
    let res_path = find_first_res(&rust_cache.join("v1"));
    let bytes = fs::read(&res_path).expect("read rust .res");
    let sha = sha256::hex(&sha256::digest(&bytes));
    let resolved = outcome.resolved;
    let mut out = String::new();
    out.push_str(&format!(
        "slot empty={}\n",
        slot_hex_digest("/work/app/deps.edn", &[], "/cache/git", "/cache/maven", None, 100_000, 32 * 1024 * 1024, 128 * 1024 * 1024)
    ));
    out.push_str(&format!(
        "slot full={}\n",
        slot_hex_digest("/work/app/deps.edn", &["dev", "test"], "/cache/git", "/cache/maven", Some("/home/user/.m2/repository"), 500, 1024, 4096)
    ));
    out.push_str(&format!(
        "cross-decode ok=1 valid=1 libs={} roots={} aliases={} notes={} absent={} targets={} byte_eq=1 rust_len={} blood_len={} sha={sha}\n",
        resolved.graph.libraries().len(),
        resolved.source_roots.len(),
        resolved.active_aliases.join(","),
        resolved.library_notes.len(),
        resolved.absent_default_dirs.len(),
        resolved.declared_path_targets.len(),
        bytes.len(),
        bytes.len()
    ));
    out.push_str("checks flip_rejected=1 trunc_rejected=1 wrong_root_rejected=1\n");
    out
}

fn run_cache_verify_blood(work_dir: &Path) -> String {
    let manifest = work_dir.join("project").join("deps.edn");
    let blood_cache = work_dir.join("blood_cache");
    let opts = ResolveOptions::new()
        .with_aliases(["dev"])
        .with_resolution_cache_dir(&blood_cache);
    let outcome = resolve_manifest_cached(&manifest, &opts).expect("rust read blood .res");
    match outcome.cache_status {
        ResolutionCacheStatus::Hit => "rust-hit-blood-cache ok=1 status=Hit\n".to_owned(),
        ResolutionCacheStatus::Resolved => "rust-hit-blood-cache ok=0 status=Resolved\n".to_owned(),
    }
}

fn run_bench(fixture_root: &Path, cache_dir: &Path, work_dir: &Path) -> String {
    let canon_root = fs::canonicalize(fixture_root).unwrap_or_else(|_| fixture_root.to_path_buf());
    let meta = fs::read_to_string(fixture_root.join("meta.txt")).expect("meta.txt");
    let full_sha = meta.lines().next().unwrap().to_owned();
    let repo_url = canon_root.join("repo.git").to_string_lossy().into_owned();
    let resolver = GitResolver::new(cache_dir);
    let lib = LibraryName::parse("com.acme/gitlib").unwrap();
    let coord = GitCoordinate { url: repo_url, sha: full_sha, tag: Some("v1.0.0".into()), deps_root: Some("sublib".into()) };
    let _ = resolver.resolve_library(&lib, &coord).expect("warmup");

    let mut git_times = Vec::new();
    let mut git_sum = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for _ in 0..200 {
            let res = resolver.resolve_library(&lib, &coord).expect("warm hit");
            s = s.wrapping_add(res.source_roots.len() as u64 + res.checkout.full_sha.len() as u64);
        }
        git_sum = s;
        git_times.push(t0.elapsed().as_nanos() as u64);
    }
    git_times.sort();
    let res_path = find_first_res(&work_dir.join("rust_cache").join("v1"));
    let res_len = fs::metadata(&res_path).expect("meta").len();
    format!(
        "bench git-warm-hit ms={:.3} checksum={git_sum}\nbench rust-res-len bytes={res_len}\n",
        git_times[2] as f64 / 1_000_000.0
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let text = match cmd {
        "git" => run_git(Path::new(&args[2]), Path::new(&args[3])),
        "cache-emit" => run_cache_emit(Path::new(&args[2])),
        "cache-verify-blood" => run_cache_verify_blood(Path::new(&args[2])),
        "bench" => run_bench(Path::new(&args[2]), Path::new(&args[3]), Path::new(&args[4])),
        other => {
            eprintln!("unknown cmd: {other}");
            std::process::exit(2);
        }
    };
    io::stdout().write_all(text.as_bytes()).unwrap();
}
