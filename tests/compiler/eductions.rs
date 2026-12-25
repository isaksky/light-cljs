//! Repeatable eduction observations measured against both pinned CLJS references.
use crate::temp_dir::TempDir;
use light_cljs::compile;
#[cfg(light_native)]
use light_cljs::evaluator::{Evaluator, EvaluatorOptions};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const FIXTURES: &str = include_str!("../fixtures/compiler-eductions.tsv");
const REVISION: &str = "a5e94c988fd0b50ffcff1ce6add12ffbb7839a3e";

#[derive(Debug)]
struct Case<'a> {
    id: &'a str,
    source: &'a str,
    expected: &'a str,
    origin: &'a str,
    release: &'a str,
    local: &'a str,
}

fn cases() -> Vec<Case<'static>> {
    FIXTURES
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 6, "invalid transducer fixture: {line}");
            Case {
                id: fields[0],
                source: fields[1],
                expected: fields[2],
                origin: fields[3],
                release: fields[4],
                local: fields[5],
            }
        })
        .collect()
}

fn node(script: &str) -> String {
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
fn eduction_values_effects_and_errors_match_in_embedded_and_node() {
    let cases = cases();
    let mut failures = Vec::new();
    for group in cases.chunks(8) {
        let mut script = String::new();
        let mut compiled = Vec::new();
        for case in group {
            #[cfg(light_native)]
            let expected = if case.local == "-" {
                case.expected
            } else {
                case.local
            };
            let javascript =
                compile(case.source).unwrap_or_else(|error| panic!("{}: {error}", case.id));
            // Each case receives its own runtime and reducer instances in both engines.
            #[cfg(light_native)]
            {
                let evaluator = Evaluator::new(EvaluatorOptions::default()).unwrap();
                let actual = evaluator
                    .evaluate_js(&format!("JSON.stringify({javascript})"))
                    .and_then(|value| evaluator.string(value));
                if actual.as_deref() != Ok(expected) {
                    failures.push(format!(
                        "embedded engine {}: expected {}, got {:?}",
                        case.id, expected, actual
                    ));
                }
            }
            compiled.push(javascript);
        }
        for javascript in &compiled {
            script.push_str(&format!("console.log(JSON.stringify({javascript}));\n"));
        }
        let output = node(&script);
        let lines: Vec<_> = output.lines().collect();
        assert_eq!(
            lines.len(),
            group.len(),
            "missing or extra Node observations"
        );
        for (case, actual) in group.iter().zip(lines) {
            let expected = if case.local == "-" {
                case.expected
            } else {
                case.local
            };
            if actual != expected {
                failures.push(format!(
                    "Node {}: expected {}, got {actual}",
                    case.id, expected
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore = "requires Clojure CLI, Java, Node, and both pinned CLJS references"]
fn eduction_fixtures_match_pinned_release_and_checkout() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let checkout = crate::research::require_clojurescript_checkout();
    let cases = cases();
    for (kind, identity, dependency, checkout_arg) in [
        (
            "release",
            "1.12.134",
            "{:mvn/version \"1.12.134\"}".to_string(),
            "-".to_string(),
        ),
        (
            "checkout",
            REVISION,
            format!("{{:local/root {:?}}}", checkout),
            checkout.to_string_lossy().into_owned(),
        ),
    ] {
        let output_dir = TempDir::new(&format!("cljs-eductions-{kind}"));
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
                .arg(root.join("tests/fixtures/compiler-eductions.tsv"))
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
        let output = node(&format!(
            "process.chdir({:?}); require({:?}); for (const f of globalThis.lightCases) console.log(JSON.stringify(f(() => {{ throw new Error('unexpected outer observer'); }})));",
            output_dir,
            output_dir.join("reference.js")
        ));
        let lines: Vec<_> = output.lines().collect();
        assert_eq!(lines.len(), cases.len(), "{kind}");
        for (case, actual) in cases.iter().zip(lines) {
            let expected = if kind == "release" && case.release != "-" {
                case.release
            } else {
                case.expected
            };
            assert_eq!(actual, expected, "{kind}: {}", case.id);
        }
        eprintln!(
            "Matched {} eduction observations against {kind} {identity}",
            cases.len()
        );
    }
}

#[test]
fn eduction_fixture_provenance_retains_complete_body_and_effects() {
    let cases = cases();
    let mut ids = std::collections::HashSet::new();
    for case in &cases {
        assert!(ids.insert(case.id));
        assert_ne!(case.expected, "-");
        assert_eq!(case.release, "-");
        assert_eq!(case.local, "-");
        assert!(!case.origin.is_empty());
    }
    let original = cases
        .iter()
        .find(|c| c.id == "upstream-test-cljs-1209")
        .unwrap();
    assert!(
        original
            .origin
            .ends_with("sha256=cae64576dda0c8375f25b64d7ad19241f752a0f8c037ae73194f0f7be8658c7d")
    );
    assert!(
        original
            .source
            .contains("(defn my-conj [acc x] (conj acc x))")
    );
    assert!(
        original
            .source
            .contains("(reduce my-conj [] (eduction (map identity) [1 2 3]))")
    );
    assert_eq!(original.source.matches("(assert ").count(), 1);
    assert_eq!(cases.len(), 22);
}

#[test]
fn eduction_sequential_and_satisfies_match_across_optimization_levels() {
    use light_cljs::{ApplicationOptions, OptimizationLevel, analyze, parse, prepare_application};
    let source = r#"
      (deftype S [x] ISequential)
      (defrecord R [x] ISequential)
      (def ed (eduction (map inc) [1 2 3]))
      (def f (fn [x] (sequential? x)))
      (js/console.log (pr-str
        [(sequential? ed)
         (f ed)
         (satisfies? ISequential ed)
         (seq? ed)
         (counted? ed)
         (coll? ed)
         (vec ed)
         (sequential? (map inc [1 2]))
         (sequential? '(1))
         (sequential? [1])
         (sequential? nil)
         (sequential? (S. 1))
         (sequential? (R. 1))
         (satisfies? ISequential (S. 1))
         (sequential? (seq (range 3)))
         (sequential? (seq #js [1 2]))]))"#;
    let program = analyze(source, &parse(source).unwrap()).unwrap();
    let expected = "[true true true false false false [2 3 4] true true true false true true true true true]\n";
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        let output = node(&js);
        assert_eq!(output, expected, "level={level:?}");
    }
}
