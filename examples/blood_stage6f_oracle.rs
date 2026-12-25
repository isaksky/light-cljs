// Differential oracle for Stage 6F: full multi-source source_deps + persistent resolution cache.
use light_cljs::deps_tree::DepsInspectionReport;
use light_cljs::maven_resolver::MavenResolver;
use light_cljs::source_deps::{
    ResolveOptions, ResolutionCacheStatus, ResolvedManifestOutcome, resolve_manifest_cached,
};
use std::io::{self, Write};
use std::path::Path;
use std::time::Instant;

fn norm_paths(s: &str, work: &str, git_cache: &str, mvn_cache: &str) -> String {
    s.replace(work, "<WORK>")
        .replace(git_cache, "<CACHE>")
        .replace(mvn_cache, "<MVN_CACHE>")
}

fn make_opts(
    git_cache: &Path,
    mvn_cache: &Path,
    m2_dir: &Path,
    res_cache: &Path,
    aliases: &[&str],
) -> ResolveOptions {
    let mvn = MavenResolver::new(mvn_cache)
        .with_m2_repo(m2_dir)
        .with_repositories(Vec::new());
    ResolveOptions::new()
        .with_git_cache_dir(git_cache)
        .with_maven_resolver(mvn)
        .with_resolution_cache_dir(res_cache)
        .with_aliases(aliases.iter().copied())
}

fn format_outcome(
    label: &str,
    outcome: &ResolvedManifestOutcome,
    work: &str,
    git_cache: &str,
    mvn_cache: &str,
) -> String {
    let status = match outcome.cache_status {
        ResolutionCacheStatus::Hit => "Hit",
        ResolutionCacheStatus::Resolved => "Resolved",
    };
    let report = DepsInspectionReport {
        config: None,
        resolved: Some(outcome.resolved.clone()),
        source_roots: outcome.resolved.source_root_entries.clone(),
        inactive_hint: None,
    };
    let body = norm_paths(&report.render(), work, git_cache, mvn_cache);
    format!("=== CASE {label} status={status} ===\n{body}")
}

fn run_resolve(
    work: &Path,
    git_cache: &Path,
    mvn_cache: &Path,
    m2_dir: &Path,
    res_cache: &Path,
) -> String {
    let work_s = work.to_string_lossy();
    let gc_s = git_cache.to_string_lossy();
    let mc_s = mvn_cache.to_string_lossy();
    let mut out = String::new();

    let main_manifest = work.join("app").join("deps.edn");
    let opts = make_opts(git_cache, mvn_cache, m2_dir, res_cache, &["dev"]);

    match resolve_manifest_cached(&main_manifest, &opts) {
        Ok(outcome) => out.push_str(&format_outcome("main-cold", &outcome, &work_s, &gc_s, &mc_s)),
        Err(err) => out.push_str(&format!(
            "=== CASE main-cold ERR ===\n{}\n",
            norm_paths(&err.to_string(), &work_s, &gc_s, &mc_s)
        )),
    }
    match resolve_manifest_cached(&main_manifest, &opts) {
        Ok(outcome) => out.push_str(&format_outcome("main-warm", &outcome, &work_s, &gc_s, &mc_s)),
        Err(err) => out.push_str(&format!(
            "=== CASE main-warm ERR ===\n{}\n",
            norm_paths(&err.to_string(), &work_s, &gc_s, &mc_s)
        )),
    }

    let esc_manifest = work.join("escape-proj").join("deps.edn");
    let esc_opts = make_opts(git_cache, mvn_cache, m2_dir, &res_cache.join("esc"), &[]);
    match resolve_manifest_cached(&esc_manifest, &esc_opts) {
        Ok(outcome) => out.push_str(&format_outcome("escape-err", &outcome, &work_s, &gc_s, &mc_s)),
        Err(err) => out.push_str(&format!(
            "=== CASE escape-err ERR ===\n{}\n",
            norm_paths(&err.to_string(), &work_s, &gc_s, &mc_s)
        )),
    }

    let exc_manifest = work.join("escape-excluded-proj").join("deps.edn");
    let exc_opts = make_opts(git_cache, mvn_cache, m2_dir, &res_cache.join("exc"), &[]);
    match resolve_manifest_cached(&exc_manifest, &exc_opts) {
        Ok(outcome) => out.push_str(&format_outcome(
            "escape-excluded",
            &outcome,
            &work_s,
            &gc_s,
            &mc_s,
        )),
        Err(err) => out.push_str(&format!(
            "=== CASE escape-excluded ERR ===\n{}\n",
            norm_paths(&err.to_string(), &work_s, &gc_s, &mc_s)
        )),
    }

    let miss_opts = make_opts(git_cache, mvn_cache, m2_dir, &res_cache.join("miss-git"), &["dev"])
        .with_git_cache_dir(git_cache.join("missing-git"))
        .with_git_program("light-cljs-nonexistent-git-bin")
        .without_resolution_cache();
    match resolve_manifest_cached(&main_manifest, &miss_opts) {
        Ok(outcome) => out.push_str(&format_outcome("missing-git", &outcome, &work_s, &gc_s, &mc_s)),
        Err(err) => out.push_str(&format!(
            "=== CASE missing-git ERR ===\n{}\n",
            norm_paths(&err.to_string(), &work_s, &gc_s, &mc_s)
        )),
    }

    out
}

fn run_cross_read(
    work: &Path,
    git_cache: &Path,
    mvn_cache: &Path,
    m2_dir: &Path,
    res_cache: &Path,
) -> String {
    let main_manifest = work.join("app").join("deps.edn");
    let opts = make_opts(git_cache, mvn_cache, m2_dir, res_cache, &["dev"]);
    match resolve_manifest_cached(&main_manifest, &opts) {
        Ok(outcome) => {
            let status = match outcome.cache_status {
                ResolutionCacheStatus::Hit => "Hit",
                ResolutionCacheStatus::Resolved => "Resolved",
            };
            format!(
                "rust-hit-blood-cache ok=1 status={status} libs={} roots={}\n",
                outcome.resolved.graph.libraries().len(),
                outcome.resolved.source_roots.len()
            )
        }
        Err(err) => format!("rust-hit-blood-cache ok=0 err={err}\n"),
    }
}

fn run_bench(
    work: &Path,
    git_cache: &Path,
    mvn_cache: &Path,
    m2_dir: &Path,
    res_cache: &Path,
) -> String {
    let main_manifest = work.join("app").join("deps.edn");
    let cached_opts = make_opts(git_cache, mvn_cache, m2_dir, res_cache, &["dev"]);
    let cold_opts = make_opts(git_cache, mvn_cache, m2_dir, res_cache, &["dev"])
        .without_resolution_cache();

    let _ = resolve_manifest_cached(&main_manifest, &cached_opts).expect("warmup");

    let mut warm_times = Vec::new();
    let mut warm_sum = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for _ in 0..100 {
            let o = resolve_manifest_cached(&main_manifest, &cached_opts).expect("warm");
            s += (o.resolved.graph.libraries().len() + o.resolved.source_roots.len()) as u64;
        }
        warm_sum = s;
        warm_times.push(t0.elapsed().as_nanos() as u64);
    }
    warm_times.sort();

    let mut cold_times = Vec::new();
    let mut cold_sum = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for _ in 0..20 {
            let o = resolve_manifest_cached(&main_manifest, &cold_opts).expect("cold");
            s += (o.resolved.graph.libraries().len() + o.resolved.source_roots.len()) as u64;
        }
        cold_sum = s;
        cold_times.push(t0.elapsed().as_nanos() as u64);
    }
    cold_times.sort();

    format!(
        "bench resolve-warm-hit ms={:.3} checksum={warm_sum}\nbench resolve-cold-graph ms={:.3} checksum={cold_sum}\n",
        warm_times[2] as f64 / 1_000_000.0,
        cold_times[2] as f64 / 1_000_000.0
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let text = match cmd {
        "resolve" if args.len() >= 7 => run_resolve(
            Path::new(&args[2]),
            Path::new(&args[3]),
            Path::new(&args[4]),
            Path::new(&args[5]),
            Path::new(&args[6]),
        ),
        "cross-read" if args.len() >= 7 => run_cross_read(
            Path::new(&args[2]),
            Path::new(&args[3]),
            Path::new(&args[4]),
            Path::new(&args[5]),
            Path::new(&args[6]),
        ),
        "bench" if args.len() >= 7 => run_bench(
            Path::new(&args[2]),
            Path::new(&args[3]),
            Path::new(&args[4]),
            Path::new(&args[5]),
            Path::new(&args[6]),
        ),
        other => {
            eprintln!("unknown cmd: {other}");
            std::process::exit(2);
        }
    };
    io::stdout().write_all(text.as_bytes()).unwrap();
}
