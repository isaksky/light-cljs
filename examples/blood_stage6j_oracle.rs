// Differential oracle for Stage 6J: test_runner pure core.
// Zero edits to Rust src/ or crates/.
use light_cljs::test_runner::{
    TestBuild, TestTarget, build_runner_sources, describe_roots, matching, runner_sources,
    source_namespaces, test_namespaces,
};
use std::path::{Path, PathBuf};
use std::time::Instant;

fn cmd_discover(args: &[String]) {
    let roots: Vec<PathBuf> = args[2..].iter().map(PathBuf::from).collect();
    println!("roots={}", describe_roots(&roots));
    match source_namespaces(&roots) {
        Ok(ns) => println!("ok={}", ns.join(",")),
        Err(e) => println!("err={e}"),
    }
}

fn cmd_test_ns(args: &[String]) {
    let roots = vec![PathBuf::from(&args[2])];
    match test_namespaces(&roots, &[], None) {
        Ok(ns) => println!("default={}", ns.join(",")),
        Err(e) => println!("default_err={e}"),
    }
    match test_namespaces(&roots, &[], Some("spec$")) {
        Ok(ns) => println!("spec={}", ns.join(",")),
        Err(e) => println!("spec_err={e}"),
    }
    match test_namespaces(&roots, &["app.missing".to_owned()], None) {
        Ok(ns) => println!("miss={}", ns.join(",")),
        Err(e) => println!("miss_err={e}"),
    }
}

fn sample_names() -> Vec<String> {
    [
        "app.core", "app.core-test", "app.util", "app.util-test",
        "app.foo-spec", "app.bar-spec", "app.baz-check", "lib.num42",
        "lib.alpha-test", "lib.beta", "ui.view-test", "ui.mod-v2-test",
        "light-cljs.test-runner", "light-cljs.test-console",
        "app.unicode-αβ-test", "app.deep.nested-test", "app.helper",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect()
}

fn sample_patterns() -> Vec<&'static str> {
    vec![
        "-test$", "^app\\.", "(foo|bar)-spec$", "[0-9]+", "^ui\\..*-test$",
        "nested", "αβ", "check$", "^lib\\.", "core|util",
        "(-test|-spec)$", "^app\\.[^.]+$", "v[0-9]+-test$", "helper$",
        "nomatchxyz", "[a-z]+\\.[a-z]+$", "test$", "^.*$",
        "[unclosed", "(abc",
    ]
}

fn cmd_matching() {
    let names = sample_names();
    for pat in sample_patterns() {
        match matching(pat, &names) {
            Ok(ms) => println!("ok [{pat}] {}", ms.join(",")),
            Err(e) => {
                let prefix = format!("invalid regular expression {pat}:");
                println!("err [{pat}] prefix_ok={}", e.starts_with(&prefix));
            }
        }
    }
}

fn dump_sources(tag: &str, srcs: [(&str, String); 2]) {
    for (path, text) in srcs {
        print!("=== {tag} {path} ===\n{text}");
    }
}

fn cmd_runner_sources() {
    let empty: Vec<String> = vec![];
    let two = vec!["app.a-test".to_owned(), "app.b-test".to_owned()];
    dump_sources("run-empty", runner_sources(&empty));
    dump_sources("run-two", runner_sources(&two));
    dump_sources("node-empty", build_runner_sources(TestTarget::Node, &empty));
    dump_sources("node-two", build_runner_sources(TestTarget::Node, &two));
    dump_sources("browser-two", build_runner_sources(TestTarget::Browser, &two));
    println!(
        "nf_dev={} nf_rel={}",
        TestBuild::node_file(Path::new("out"), false).display(),
        TestBuild::node_file(Path::new("out"), true).display()
    );
    println!(
        "named={},{},{}",
        TestTarget::named("node-test").is_some(),
        TestTarget::named("browser-test").is_some(),
        TestTarget::named("x").is_some()
    );
}

fn cmd_bench() {
    let names: Vec<String> = (0..50).map(|i| format!("app.mod{i}.sub-test")).collect();
    let pats = [
        "-test$", "^app\\.mod[0-9]\\.", "(mod1|mod2|mod3)", "sub-test$",
        "mod[13579]\\.", "app\\.mod[24]0\\.", "nomatch$", "^app\\..*-test$",
    ];
    let mut warm = 0u64;
    for pat in pats {
        warm = warm.wrapping_add(matching(pat, &names).unwrap_or_default().len() as u64);
    }
    let _ = warm;
    let mut best = u128::MAX;
    let mut chk = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut acc = 0u64;
        for _ in 0..5u64 {
            for pat in pats {
                acc = acc.wrapping_add(matching(pat, &names).unwrap_or_default().len() as u64);
            }
        }
        let dt = t0.elapsed().as_nanos();
        chk = acc;
        best = best.min(dt);
    }
    println!("bench test-runner-match ms={:.3} checksum={chk}", best as f64 / 1_000_000.0);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("discover") => cmd_discover(&args),
        Some("test-ns") => cmd_test_ns(&args),
        Some("matching") => cmd_matching(),
        Some("runner-sources") => cmd_runner_sources(),
        Some("bench") => cmd_bench(),
        _ => {
            eprintln!("usage: blood_stage6j_oracle <discover|test-ns|matching|runner-sources|bench>");
            std::process::exit(2);
        }
    }
}
