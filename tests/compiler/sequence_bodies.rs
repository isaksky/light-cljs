//! Complete sequence_completion upstream bodies, pinned references and source provenance.
use crate::temp_dir::TempDir;
use light_cljs::evaluator::RUNTIME_SOURCE;
#[cfg(light_v8)]
use light_cljs::evaluator::{Evaluator, EvaluatorOptions};
use light_cljs::{MacroHost, analyze_with_macros, emitter::emit_js_unit, parse};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn both(source: &str, expected: &str) {
    let mut host = MacroHost::new();
    let p = analyze_with_macros(source, &parse(source).unwrap(), &mut host).unwrap();
    #[cfg(light_v8)]
    {
        let e = Evaluator::new(EvaluatorOptions::default()).unwrap();
        assert_eq!(
            e.print(
                e.evaluate(&p)
                    .unwrap_or_else(|error| panic!("embedded engine {source}: {error}"))
            )
            .unwrap(),
            expected,
            "embedded engine: {source}"
        );
    }
    let script = format!(
        "const rt = {RUNTIME_SOURCE}; console.log(rt.core.prStr(({})(rt)));",
        emit_js_unit(&p)
    );
    let out = Command::new("node").args(["-e", &script]).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        expected,
        "Node: {source}"
    );
}

const FIXTURES: &str = include_str!("../fixtures/compiler-sequence-completion.tsv");

#[test]
fn complete_upstream_sequence_completion_bodies_execute_in_both_engines() {
    let cases: Vec<_> = FIXTURES
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(cases.len(), 35, "empty or partial upstream selection");
    let mut failures = Vec::new();
    for line in cases {
        let columns: Vec<_> = line.split('\t').collect();
        assert_eq!(columns.len(), 4);
        if std::panic::catch_unwind(|| {
            both(columns[1], columns[2]);
            both(
                &format!(
                    "(defmacro sequence_completion-evidence [] {}) (sequence_completion-evidence)",
                    columns[1]
                ),
                columns[2],
            );
        })
        .is_err()
        {
            failures.push(columns[0]);
        }
    }
    assert!(
        failures.is_empty(),
        "failed upstream workflows: {failures:?}"
    );
}

fn reference_node(script: &str) -> String {
    let mut child = Command::new(std::env::var_os("NODE").unwrap_or_else(|| "node".into()))
        .args(["--max-old-space-size=96", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
#[ignore = "requires Clojure CLI, Java, Node, and both pinned CLJS references"]
fn sequence_completion_fixtures_match_pinned_release_and_checkout() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let checkout = std::env::var_os("LIGHT_CLJS_REFERENCE_CHECKOUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("research/clojurescript"));
    let fixture_source = format!(
        "{FIXTURES}{}",
        include_str!("../fixtures/compiler-sequence-contracts.tsv")
    );
    let cases: Vec<_> = fixture_source
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .collect();
    for (kind, identity, dependency, checkout_arg) in [
        (
            "release",
            "1.12.134",
            "{:mvn/version \"1.12.134\"}".to_string(),
            "-".to_string(),
        ),
        (
            "checkout",
            "a5e94c988fd0b50ffcff1ce6add12ffbb7839a3e",
            format!("{{:local/root {:?}}}", checkout),
            checkout.to_string_lossy().into_owned(),
        ),
    ] {
        let output_dir = TempDir::new(&format!("cljs-sequence_completion-{kind}"));
        let oracle_fixture = output_dir.join("cases.tsv");
        fs::write(&oracle_fixture, &fixture_source).unwrap();
        let mut child =
            Command::new(std::env::var_os("CLOJURE").unwrap_or_else(|| "clojure".into()))
                .current_dir(&root)
                .args([
                    "-Srepro",
                    "-Sdeps",
                    &format!("{{:deps {{org.clojure/clojurescript {dependency}}}}}"),
                    "-M",
                    "tests/reference/execution.clj",
                    kind,
                    identity,
                    &checkout_arg,
                ])
                .arg(output_dir.path())
                .arg("cases")
                .arg(oracle_fixture)
                .stdin(Stdio::null())
                .stdout(fs::File::create(output_dir.join("build.stdout")).unwrap())
                .stderr(fs::File::create(output_dir.join("build.stderr")).unwrap())
                .spawn()
                .unwrap();
        let start = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if start.elapsed() > Duration::from_secs(240) {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!(
                    "{kind} reference timed out; artifacts at {}",
                    output_dir.display()
                );
            }
            std::thread::sleep(Duration::from_millis(25));
        };
        let settings = fs::read_to_string(output_dir.join("build.stdout")).unwrap();
        assert!(
            status.success(),
            "{kind}: {}\nartifacts: {}",
            fs::read_to_string(output_dir.join("build.stderr")).unwrap(),
            output_dir.display()
        );
        assert!(
            settings.contains(&format!("REFERENCE IDENTITY {kind} {identity}")),
            "{settings}"
        );
        assert!(
            settings.contains(
                "REFERENCE SETTINGS {:optimizations :none, :static-fns false, :def-emits-var false}"
            ),
            "{settings}"
        );
        let output = reference_node(&format!(
            "process.chdir({:?}); require({:?}); for (const f of globalThis.lightCases) console.log(cljs.core.pr_str(f(() => {{ throw new Error('unexpected outer observer'); }})));",
            output_dir,
            output_dir.join("reference.js")
        ));
        let lines: Vec<_> = output.lines().collect();
        assert_eq!(lines.len(), cases.len(), "{kind}");
        for (case, actual) in cases.iter().zip(lines) {
            let expected = if case[0] == "cljs-sequence-contract-8" {
                // Deliberate departure (light-cljs-1213, docs/compiler.md):
                // light-cljs respects ArrayChunk.end ([9 19]); upstream
                // ClojureScript ArrayChunk.-reduce ignores end ([12 22]).
                "[12 22]"
            } else {
                case[2]
            };
            assert_eq!(actual, expected, "{kind}: {}", case[0]);
        }
        eprintln!(
            "Matched {} sequence_completion workflows against {kind} {identity}",
            cases.len()
        );
    }
}
