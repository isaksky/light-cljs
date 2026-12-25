use light_cljs::compiler::analyze_module;
use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel, analyze, parse, prepare_application,
};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

// Temporary directories removed when their test ends, however it ends.
#[path = "support/node.rs"]
#[allow(dead_code)]
mod node;
#[path = "support/temp_dir.rs"]
#[allow(dead_code)]
mod temp_dir;
use temp_dir::TempDir;

#[test]
fn prints_example() {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "lex", "-e", "(+ 1 2)"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "OpenParen\t0..1\t\"(\"\nAtom\t1..2\t\"+\"\nAtom\t3..4\t\"1\"\nAtom\t5..6\t\"2\"\nCloseParen\t6..7\t\")\"\n"
    );
}

#[test]
fn reads_stdin_and_escapes_text() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "lex"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all("café,\"λ\\\"\"".as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!(
            "Atom\t0..5\t\"café\"\nString\t6..12\t",
            "\"\\\"λ\\\\\\\"\\\"\"\n"
        )
    );
}

#[test]
fn rejects_missing_text() {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "lex", "-e"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("requires a source string")
    );
}

#[test]
fn reports_lexical_errors_with_spans_and_nonzero_status() {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "lex", "-e", "[\"λ"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "OpenBracket\t0..1\t\"[\"\nError(UnterminatedString)\t1..4\t\"\\\"λ\"\n"
    );
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("lexical errors")
    );
}

#[test]
fn prints_parser_nodes_and_reports_locations() {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "parse", "-e", "(+ 1 2)"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("roots: [NodeId(3)]\n"));
    assert!(text.contains("1\tNumber(Integer)\t3..4\t\"1\""));
    assert!(
        text.contains(
            "Collection { kind: List, children: [NodeId(0), NodeId(1), NodeId(2)] }\t0..7"
        )
    );
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "parse", "-e", "(λ\n ]"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let text = String::from_utf8(output.stderr).unwrap();
    assert!(text.contains("2:2: expected ), found ] (bytes 5..6)"));
    assert!(text.contains("opened at 1:1 (bytes 0..1)"));
}

#[test]
fn compiles_files_and_stdin_to_executable_javascript() {
    let dir = TempDir::new("cljs-cli");
    let path = dir.join("program.cljs");
    std::fs::write(&path, "(let* [x 10 f (fn* [] x)] (let* [x 20] (f)))").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "compile"])
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let js = String::from_utf8(output.stdout).unwrap();
    let result = node::print(&js).unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, b"10\n");

    let mut child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "compile", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"(if 0 1 2)")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let js = String::from_utf8(output.stdout).unwrap();
    let result = node::print(&js).unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, b"1\n");
}

#[test]
fn analysis_cli_shows_ids_and_compile_errors_never_emit_partial_javascript() {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "analyze", "-e", "(let* [x 1] x)"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("LocalId("));
    assert!(text.contains("LocalBinding"));
    for (source, expected) in [
        (
            "1\n  unknown",
            "2:3: unresolved symbol: unknown (bytes 4..11)",
        ),
        ("(λ\n ]", "2:2: expected ), found ] (bytes 5..6)"),
        (
            "1\n  (:x)",
            "2:3: literal keyword calls require one or two arguments (bytes 4..8)",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(["debug", "compile", "-e", source])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
    }
}

#[test]
fn vector_keyword_acceptance_compiles_and_executes_from_cli() {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["debug", "compile", "-e", "(let [v [:demo/x 1]] (count v))"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut child = Command::new(std::env::var_os("NODE").unwrap_or_else(|| "node".into()))
        .args(["--print", "eval(require('fs').readFileSync(0,'utf8'))"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&output.stdout)
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, b"2\n");
}

/// A `--macro-memory-limit` that gives one worker an engine beyond the
/// main one's 64 MiB, which the default does not (light-cljs-437): 64 MiB
/// for a V8 isolate (light-cljs-441).
const ONE_WORKER_ENGINE: &str = "134217728";

fn light_cljs(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(uncached(args))
        .output()
        .unwrap()
}

/// `args` with `--no-cache` after `compile`/`release` when they compile
/// namespaces and name no cache, so the default cache directory
/// (`.light-cljs/cache` under the current directory) carries nothing from one
/// test to the next.
fn uncached<'a>(args: &[&'a str]) -> Vec<&'a str> {
    let mut args = args.to_vec();
    let named = args
        .iter()
        .any(|arg| *arg == "--cache-dir" || *arg == "--no-cache");
    if args.contains(&"--entry")
        && !named
        && let Some(at) = args
            .iter()
            .position(|arg| *arg == "compile" || *arg == "release")
    {
        args.insert(at + 1, "--no-cache");
    }
    args
}

fn compiled(args: &[&str]) -> String {
    let output = light_cljs(args);
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn optimize_selects_the_application_level_for_text_and_namespace_compiles() {
    let source = r#"(def unused "OPTIMIZE_CLI_SENTINEL") 42"#;
    let program = analyze(source, &parse(source).unwrap()).unwrap();
    let root = "examples/namespaces";
    let namespace = analyze_module(
        &light_cljs::module::Module {
            entries: vec!["demo.main".into()],
            ..Default::default()
        },
        &[Path::new(env!("CARGO_MANIFEST_DIR")).join(root)],
        &mut MacroHost::new(),
        Default::default(),
        &mut Vec::new(),
    )
    .unwrap();
    for level in OptimizationLevel::ALL {
        let name = level.name();
        let expected = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            expected.contains("OPTIMIZE_CLI_SENTINEL"),
            level == OptimizationLevel::None,
            "{level}"
        );
        // The flag may come before or after the input.
        for args in [
            ["debug", "compile", "--optimize", name, "-e", source],
            ["debug", "compile", "-e", source, "--optimize", name],
        ] {
            assert_eq!(compiled(&args), expected, "{args:?}");
        }
        let result = node::print(&expected).unwrap();
        assert_eq!(result.stdout, b"42\n", "{level}");

        let expected = prepare_application(&namespace, ApplicationOptions::new(level)).emit_js();
        for args in [
            [
                "compile",
                "--optimize",
                name,
                "--entry",
                "demo.main",
                "--source-paths",
                root,
            ],
            [
                "compile",
                "--entry",
                "demo.main",
                "--source-paths",
                root,
                "--optimize",
                name,
            ],
        ] {
            assert_eq!(compiled(&args), expected, "{args:?}");
        }
    }
    assert_eq!(
        compiled(&["debug", "compile", "-e", source]),
        prepare_application(&program, ApplicationOptions::default()).emit_js(),
        "prepare is the default"
    );
}

/// `--define NS/NAME=VALUE` replaces a `goog-define` default at every level,
/// for text and namespace compiles, and reads the value as the default's
/// kind; a malformed, unknown or mistyped define is an error.
#[test]
fn define_replaces_goog_define_defaults_at_every_level() {
    let source =
        r#"(goog-define DEBUG false) (goog-define NAME "app") (if DEBUG (str NAME "!") NAME)"#;
    let root = TempDir::new("cljs-cli-define");
    std::fs::create_dir_all(root.join("app")).unwrap();
    std::fs::write(
        root.join("app/main.cljs"),
        format!("(ns app.main) (js/console.log (do {source}))"),
    )
    .unwrap();
    let root_arg = root.to_str().unwrap();
    let node = |js: &str| {
        let output = node::print(js).unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    for level in OptimizationLevel::ALL {
        let name = level.name();
        for (defines, expected) in [
            (&[][..], "app\n"),
            (
                &[
                    "--define",
                    "cljs.user/DEBUG=true",
                    "--define",
                    "cljs.user/NAME=x y",
                ][..],
                "x y!\n",
            ),
        ] {
            let mut args = vec!["debug", "compile", "--optimize", name];
            args.extend_from_slice(defines);
            args.extend(["-e", source]);
            assert_eq!(node(&compiled(&args)), expected, "{args:?}");
        }
        let js = compiled(&[
            "compile",
            "--entry",
            "app.main",
            "--source-paths",
            root_arg,
            "--define",
            "app.main/DEBUG=true",
            "--optimize",
            name,
        ]);
        assert_eq!(node::eval(&js).unwrap().stdout, b"app!\n", "{level}");
    }
    for (args, message) in [
        (
            &["debug", "compile", "--define", "DEBUG=true", "-e", source][..],
            "--define requires NAMESPACE/NAME=VALUE",
        ),
        (
            &[
                "debug",
                "compile",
                "--define",
                "cljs.user/MISSING=1",
                "-e",
                source,
            ][..],
            "no goog-define named cljs.user/MISSING in the program",
        ),
        (
            &[
                "debug",
                "compile",
                "--define",
                "cljs.user/DEBUG=yes",
                "-e",
                source,
            ][..],
            "define cljs.user/DEBUG requires a boolean value, got \"yes\"",
        ),
        (
            &["debug", "compile", "-e", source, "--define"][..],
            "--define requires NS/NAME=VALUE",
        ),
        (
            &[
                "debug",
                "parse",
                "--define",
                "cljs.user/DEBUG=true",
                "-e",
                source,
            ][..],
            "--define requires debug compile",
        ),
    ] {
        let output = light_cljs(args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(message), "{args:?}: {stderr}");
    }
}

/// The warning-mode builds, `compile --warnings` and `compile --out-dir`, let a
/// macro call a helper its namespace declares first and defines after the
/// macro's use, as cuerdas.core's `unsafe-concat` calls its `repeat` in
/// Penpot.
#[test]
fn warning_mode_builds_let_macros_call_later_definitions_of_their_namespace() {
    let root = TempDir::new("cljs-cli-forward-helper");
    std::fs::create_dir_all(root.join("app")).unwrap();
    std::fs::write(
        root.join("app/text.cljc"),
        "(ns app.text (:refer-clojure :exclude [repeat]))\n\
         (declare repeat)\n\
         (defmacro stars [& xs] (repeat \"*\" (count xs)))\n\
         (defn three [] (stars 1 2 3))\n\
         (defn repeat [s n] (apply str (clojure.core/repeat n s)))\n\
         (three)",
    )
    .unwrap();
    let root_arg = root.to_str().unwrap();
    let namespace = ["--entry", "app.text", "--source-paths", root_arg];
    for flags in [&["compile"][..], &["compile", "--warnings"]] {
        let output = light_cljs(&[flags, &namespace[..], &["--esm"]].concat());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success() && stderr.is_empty(),
            "{flags:?}: {stderr}"
        );
        let js = String::from_utf8(output.stdout).unwrap();
        assert!(js.contains("\"***\""), "{flags:?}: {js}");
    }
    let out = root.join("dev");
    let output = light_cljs(
        &[
            &["compile"][..],
            &namespace[..],
            &["--out-dir", out.to_str().unwrap()],
        ]
        .concat(),
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success() && stderr.is_empty(), "{stderr}");
    let unit = std::fs::read_to_string(out.join("app.text.js")).unwrap();
    assert!(unit.contains("\"***\""), "{unit}");
}

/// `--config KEY=EDN` gives `light.build/config` its values in a namespace
/// compile and a `compile --out-dir` build; a malformed flag, value or a key
/// given twice is an error, in `watch` too.
#[test]
fn config_gives_macros_build_configuration_values() {
    let root = TempDir::new("cljs-cli-config");
    std::fs::create_dir_all(root.join("app")).unwrap();
    std::fs::write(
        root.join("app/macros.cljs"),
        "(ns app.macros (:require [light.build :as b]))\n\
         (defmacro setting [key] (pr-str (b/config key)))",
    )
    .unwrap();
    std::fs::write(
        root.join("app/main.cljs"),
        "(ns app.main (:require [app.macros :refer [setting]]))\n\
         (js/console.log (str (setting :app/flavor) \" \" (setting :app/ports) \" \" (setting :app/unset)))",
    )
    .unwrap();
    let root_arg = root.to_str().unwrap();
    let namespace = ["compile", "--entry", "app.main", "--source-paths", root_arg];
    let flags = [
        "--config",
        "app/flavor=:dev",
        "--config",
        "app/ports=[80 443]",
    ];
    let js = compiled(&[&namespace[..], &flags[..]].concat());
    // The flags may come before --entry too.
    assert_eq!(
        compiled(&[&namespace[..1], &flags[..], &namespace[1..]].concat()),
        js
    );
    let output = node::eval(&js).unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        ":dev [80 443] nil\n"
    );
    let out = root.join("dev");
    let out_arg = out.to_str().unwrap();
    compiled(&[&namespace[..], &flags[..], &["--out-dir", out_arg]].concat());
    let unit = std::fs::read_to_string(out.join("app.main.js")).unwrap();
    assert!(
        unit.contains("\":dev\"") && unit.contains("\"[80 443]\""),
        "{unit}"
    );

    let watch = [
        "watch",
        "--entry",
        "app.main",
        "--source-paths",
        root_arg,
        "--out-dir",
        out_arg,
    ];
    for (args, message) in [
        (&["--config"][..], "--config requires KEY=EDN"),
        (
            &["--config", "app/flavor"],
            "--config app/flavor: expected KEY=EDN",
        ),
        (
            &["--config", "app/n=1", "--config", "app/n=2"],
            "--config app/n=2: the key app/n is given twice",
        ),
        (
            &["--config", "app/n=[1"],
            "--config app/n=[1: cannot read the value",
        ),
        (
            &["--config", "app/mode=dev"],
            "\"dev\" is not a configuration value",
        ),
        (
            &["--config", ":app/n=1"],
            "the key :app/n is written without its colon, as app/n",
        ),
    ] {
        for command in [&namespace[..], &watch[..]] {
            let args = [command, args].concat();
            let output = light_cljs(&args);
            assert!(!output.status.success(), "{args:?}");
            assert!(output.stdout.is_empty(), "{args:?}");
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert!(stderr.contains(message), "{args:?}: {stderr}");
        }
    }
}

#[test]
fn optimize_rejects_unknown_levels_and_non_compile_modes() {
    for (args, message) in [
        (
            &["debug", "compile", "--optimize", "fast", "-e", "1"][..],
            "unknown optimization level \"fast\": expected none, prepare or advanced",
        ),
        (
            &["debug", "compile", "-e", "1", "--optimize"][..],
            "--optimize requires a level: none, prepare or advanced",
        ),
        (
            &["compile", "--entry", "demo.main", "--optimize", "ADVANCED"][..],
            "unknown optimization level \"ADVANCED\"",
        ),
        (
            &["debug", "parse", "--optimize", "none", "-e", "1"][..],
            "--optimize requires debug compile",
        ),
        (
            &["debug", "analyze", "-e", "1", "--optimize", "none"][..],
            "--optimize requires debug compile",
        ),
    ] {
        let output = light_cljs(args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(message), "{args:?}: {stderr}");
    }
}

#[test]
fn size_report_prints_the_retention_table_on_stderr_without_changing_output() {
    // `+` is an operator at `Advanced`; `max` still reads the runtime, since
    // a string's length is no constant that folding computes (light-cljs-214).
    let source = "(js/console.log (+ 1 (max 2 (.-length \"abc\"))))";
    let program = analyze(source, &parse(source).unwrap()).unwrap();
    let root = "examples/namespaces";
    let namespace = analyze_module(
        &light_cljs::module::Module {
            entries: vec!["demo.main".into()],
            ..Default::default()
        },
        &[Path::new(env!("CARGO_MANIFEST_DIR")).join(root)],
        &mut MacroHost::new(),
        Default::default(),
        &mut Vec::new(),
    )
    .unwrap();
    for level in OptimizationLevel::ALL {
        let name = level.name();
        let text = prepare_application(&program, ApplicationOptions::new(level));
        let entry = prepare_application(&namespace, ApplicationOptions::new(level));
        // The flag may come before or after the input, with or without --entry.
        for (args, prepared) in [
            (
                &[
                    "debug",
                    "compile",
                    "--optimize",
                    name,
                    "--size-report",
                    "-e",
                    source,
                ][..],
                &text,
            ),
            (
                &[
                    "debug",
                    "compile",
                    "-e",
                    source,
                    "--size-report",
                    "--optimize",
                    name,
                ][..],
                &text,
            ),
            (
                &[
                    "compile",
                    "--size-report",
                    "--entry",
                    "demo.main",
                    "--source-paths",
                    root,
                    "--optimize",
                    name,
                ][..],
                &entry,
            ),
        ] {
            let output = light_cljs(args);
            assert!(output.status.success(), "{args:?}");
            assert_eq!(
                String::from_utf8(output.stdout).unwrap(),
                prepared.emit_js(),
                "{args:?}"
            );
            let report = String::from_utf8(output.stderr).unwrap();
            assert_eq!(report, prepared.retention().to_string(), "{args:?}");
            // The namespace demo reads no runtime binding and reaches no
            // reflection, so its advanced output registers no namespace and
            // embeds no runtime.
            if level == OptimizationLevel::Advanced && args.contains(&"--entry") {
                assert_eq!(report, "advanced: no runtime embedded\n", "{args:?}");
                continue;
            }
            let embedding = if level == OptimizationLevel::Advanced {
                "runtime slice"
            } else {
                "whole runtime"
            };
            assert!(
                report.starts_with(&format!("{name}: {embedding}, ")),
                "{args:?}: {report}"
            );
            assert!(report.contains("\nroot "), "{args:?}");
            assert!(report.contains("\nunit "), "{args:?}");
        }
    }
    // `+` is bytes 17..18 of the source and the first runtime read.
    let report = light_cljs(&["debug", "compile", "--size-report", "-e", source]).stderr;
    let report = String::from_utf8(report).unwrap();
    let root = report.lines().nth(3).unwrap();
    assert!(root.starts_with("rt.core.add "), "{report}");
    assert!(root.ends_with(" source 0, bytes 17..18"), "{report}");
    let output = light_cljs(&["debug", "parse", "--size-report", "-e", "1"]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("--size-report requires debug compile")
    );
}

/// `--elide-asserts` omits assertions while compiling, as upstream's
/// `:elide-asserts` does: at every level, for text and namespace compiles and
/// for `-e`, an `assert` compiles to the same bytes as `nil` in its place
/// (at `advanced`, as the program without it), and a failing `:pre` condition
/// no longer throws.
#[test]
fn elide_asserts_omits_assertions_at_every_level() {
    let asserting = r#"(assert (= 1 1) "x") (js/console.log 1)"#;
    let plain = "(js/console.log 1)";
    let nil = "nil (js/console.log 1)";
    let pre = "(defn twice [x] {:pre [(pos? x)]} (* 2 x)) (twice -1)";
    let root = TempDir::new("cljs-cli-elide");
    std::fs::create_dir_all(root.join("app")).unwrap();
    std::fs::write(
        root.join("app/main.cljs"),
        format!("(ns app.main) (js/console.log (do {pre}))"),
    )
    .unwrap();
    let root_arg = root.to_str().unwrap();
    let node = |js: &str| node::print(js).unwrap();
    for level in OptimizationLevel::ALL {
        let name = level.name();
        // `none` and `prepare` emit the `nil` statement an elided assertion
        // leaves; `advanced` drops it.
        let expected = compiled(&["debug", "compile", "--optimize", name, "-e", nil]);
        if level == OptimizationLevel::Advanced {
            assert_eq!(
                expected,
                compiled(&["debug", "compile", "--optimize", name, "-e", plain])
            );
        }
        assert!(
            compiled(&["debug", "compile", "--optimize", name, "-e", asserting]).len()
                > expected.len(),
            "{level}: assertions are kept by default"
        );
        // The flag may come before or after the input.
        for args in [
            [
                "debug",
                "compile",
                "--elide-asserts",
                "--optimize",
                name,
                "-e",
                asserting,
            ],
            [
                "debug",
                "compile",
                "--optimize",
                name,
                "-e",
                asserting,
                "--elide-asserts",
            ],
        ] {
            assert_eq!(compiled(&args), expected, "{args:?}");
        }

        let failing = node(&compiled(&[
            "debug",
            "compile",
            "--optimize",
            name,
            "-e",
            pre,
        ]));
        assert!(!failing.status.success(), "{level}");
        assert!(
            String::from_utf8_lossy(&failing.stderr).contains("Assert failed"),
            "{level}: {}",
            String::from_utf8_lossy(&failing.stderr)
        );
        let elided = compiled(&[
            "debug",
            "compile",
            "--optimize",
            name,
            "--elide-asserts",
            "-e",
            pre,
        ]);
        assert_eq!(node(&elided).stdout, b"-2\n", "{level}");
        let entry = |elide: bool| {
            let mut args = vec!["compile", "--optimize", name];
            if elide {
                args.push("--elide-asserts");
            }
            args.extend(["--entry", "app.main", "--source-paths", root_arg]);
            node::eval(&compiled(&args)).unwrap()
        };
        assert!(!entry(false).status.success(), "{level}");
        assert_eq!(entry(true).stdout, b"-2\n", "{level}");
    }

    #[cfg(light_native)]
    {
        let output = light_cljs(&["-e", pre]);
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("Assert failed"),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let output = light_cljs(&["--elide-asserts", "-e", pre]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, b"-2\n");
    }

    // The flag is the only switch: `*assert*` is no `goog-define`.
    for (args, message) in [
        (
            &["debug", "parse", "--elide-asserts", "-e", pre][..],
            "--elide-asserts requires debug compile",
        ),
        (
            &[
                "debug",
                "compile",
                "--define",
                "cljs.core/*assert*=false",
                "-e",
                pre,
            ][..],
            "no goog-define named cljs.core/*assert* in the program",
        ),
    ] {
        let output = light_cljs(args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(message), "{args:?}: {stderr}");
    }
}

/// `--elide-asserts` is also the `*assert*` that source macros read while
/// expanding, under each of its names, as upstream's `:elide-asserts` binds
/// `clojure.core/*assert*` while compiling: for text and namespace compiles
/// (a macro required from another namespace) and for `-e`.
#[test]
fn elide_asserts_reaches_the_assert_source_macros_read() {
    let flags = "[*assert* clojure.core/*assert* cljs.core/*assert*]";
    let root = TempDir::new("cljs-cli-elide-macros");
    std::fs::create_dir_all(root.join("app")).unwrap();
    std::fs::write(
        root.join("app/macros.cljs"),
        format!("(ns app.macros) (defmacro m [] {flags})"),
    )
    .unwrap();
    std::fs::write(
        root.join("app/main.cljs"),
        "(ns app.main (:require [app.macros :refer [m]])) (js/console.log (pr-str (m)))",
    )
    .unwrap();
    let root_arg = root.to_str().unwrap();
    let text = format!("(defmacro m [] {flags}) (pr-str (m))");
    #[cfg(light_native)]
    let eval = format!("(defmacro m [] {flags}) (m)");
    let node = |js: &str| {
        let output = node::print(js).unwrap();
        assert!(output.status.success(), "{js}");
        String::from_utf8(output.stdout).unwrap()
    };
    for (elide, expected) in [
        (false, "[true true true]\n"),
        (true, "[false false false]\n"),
    ] {
        let flag = if elide { &["--elide-asserts"][..] } else { &[] };
        for (prefix, input) in [
            (&["debug", "compile"][..], &["-e", &text][..]),
            (
                &["compile"][..],
                &["--entry", "app.main", "--source-paths", root_arg],
            ),
        ] {
            let args = [prefix, flag, input].concat();
            let js = compiled(&args);
            let printed = if input.contains(&"--entry") {
                String::from_utf8(node::eval(&js).unwrap().stdout).unwrap()
            } else {
                node(&js)
            };
            assert_eq!(printed, expected, "{args:?}");
        }
        #[cfg(light_native)]
        {
            let args = [flag, &["-e", &eval]].concat();
            assert_eq!(compiled(&args), expected, "{args:?}");
        }
    }
}

/// `--source-map PATH` writes a Source Map v3 of the output at every level
/// and ends the output with a `sourceMappingURL` comment naming it; the
/// JavaScript before that comment is the output without the flag. With
/// Node's `--enable-source-maps`, a throw from inside a function (renamed at
/// `advanced`) reports the `.cljs` file, line and column of the `js/Error.`
/// and the function's source name, and a throw from the runtime reports its
/// line of `src/js_runtime.js` under its own source name. `--esm` namespace
/// output maps each namespace to its file; `--source-map-inline` embeds the
/// map, and `--source-map-include-sources` adds the sources' text.
#[test]
fn source_maps_point_node_stack_traces_at_the_cljs_source_at_every_level() {
    let root = TempDir::new("cljs-cli-map");
    std::fs::create_dir_all(root.join("src/app")).unwrap();
    std::fs::create_dir_all(root.join("out")).unwrap();
    let program = "(defn explode [x]\n  (throw (js/Error. (str \"boom \" x))))\n\n(defn outer [n]\n  (let [doubled (* 2 n)]\n    (explode doubled)))\n\n(outer 21)\n";
    std::fs::write(root.join("app.cljs"), program).unwrap();
    std::fs::write(
        root.join("pick.cljs"),
        "(defn pick [v i]\n  (nth v i))\n\n(pick [1 2] 5)\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("pick-src/app")).unwrap();
    std::fs::write(
        root.join("pick-src/app/pick.cljs"),
        "(ns app.pick)\n\n(defn pick [v i]\n  (nth v i))\n\n(pick [1 2] 5)\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/app/util.cljs"),
        "(ns app.util)\n\n(defn check [x]\n  (when (neg? x)\n    (throw (js/Error. (str \"negative \" x))))\n  x)\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/app/main.cljs"),
        "(ns app.main\n  (:require [app.util :as u]))\n\n(u/check 1)\n(u/check -2)\n",
    )
    .unwrap();
    // A macro's throw in a local function, and raw JavaScript of several
    // lines.
    std::fs::write(
        root.join("local.cljs"),
        "(defmacro fail! [message]\n  `(throw (js/Error. ~message)))\n\n(defn run [xs]\n  (let [check (fn [n]\n                (when (neg? n)\n                  (fail! (str \"negative \" n)))\n                n)]\n    (mapv check xs)))\n\n(run [1 -2])\n",
    )
    .unwrap();
    std::fs::write(
        root.join("raw.cljs"),
        "(defn raw [x]\n  (js* \"(() => {\\n  const y = ~{};\\n  throw new Error(y);\\n})()\" x))\n\n(raw 1)\n",
    )
    .unwrap();
    // At `advanced`, a function whose devirtualized protocol call holds its
    // operands declares their locals ahead of its body (light-cljs-262).
    std::fs::write(
        root.join("protocol.cljs"),
        "(defprotocol Area\n  (area [s a b]))\n\n(defrecord Rect [w h]\n  Area\n  (area [_ a b] (* w h a b)))\n\n(defn measure [n]\n  (when (pos? n)\n    (throw (js/Error. (str \"area \" (area (->Rect n 2) (inc n) (dec n))))))\n  n)\n\n(measure 0)\n(measure 3)\n",
    )
    .unwrap();
    let path = |name: &str| root.join(name).to_str().unwrap().to_owned();
    // Node reports the real path of each source.
    let real = light_cljs::canonical_path::canonicalize(&root).unwrap();
    // Stack traces print `\` between a relative name's components on Windows.
    let real = |name: &str| {
        let name = name.replace('/', std::path::MAIN_SEPARATOR_STR);
        real.join(name).to_str().unwrap().to_owned()
    };
    // The runtime line that throws for an index out of bounds.
    let runtime =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/js_runtime.js"))
            .unwrap();
    let bounds_line = 1 + runtime
        .lines()
        .position(|line| line.trim_start().starts_with("const outOfBounds = "))
        .expect("the runtime declares outOfBounds");
    // The first frame of the uncaught error that running `file` prints.
    let first_frame = |file: &str| {
        let output = Command::new(std::env::var_os("NODE").unwrap_or_else(|| "node".into()))
            .args(["--enable-source-maps", file])
            .output()
            .unwrap();
        assert!(!output.status.success(), "{file}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        stderr
            .lines()
            .find(|line| line.starts_with("    at "))
            .unwrap_or_else(|| panic!("{file}: no stack trace in\n{stderr}"))
            .to_owned()
    };
    let assert_frame = |frame: &str, name: &str, location: &str, context: &str| {
        assert!(
            frame.starts_with(&format!("    at {name} ("))
                && frame.ends_with(&format!("{location})")),
            "{context}: {frame}"
        );
    };
    for level in OptimizationLevel::ALL {
        let name = level.name();
        let map = path(&format!("out/app-{name}.js.map"));
        let plain = compiled(&["debug", "compile", "--optimize", name, &path("app.cljs")]);
        let mapped = compiled(&[
            "debug",
            "compile",
            "--optimize",
            name,
            &path("app.cljs"),
            "--source-map",
            &map,
        ]);
        assert_eq!(
            mapped,
            format!("{plain}//# sourceMappingURL=app-{name}.js.map\n"),
            "{level}: the JavaScript does not change"
        );
        let json = std::fs::read_to_string(&map).unwrap();
        // At `advanced` the program reads no runtime: `(str "boom " x)` of
        // a number is a template (light-cljs-1023).
        let sources = if level == OptimizationLevel::Advanced {
            "\"../app.cljs\""
        } else {
            "\"../app.cljs\",\"light-cljs/js_runtime.js\""
        };
        assert!(
            json.starts_with(&format!(
                "{{\"version\":3,\"file\":\"app-{name}.js\",\"sources\":[{sources}],\"names\":["
            )),
            "{level}: {json:.200}"
        );
        assert!(!json.contains("sourcesContent"), "{level}");
        let script = path(&format!("out/app-{name}.js"));
        std::fs::write(&script, &mapped).unwrap();
        assert_frame(
            &first_frame(&script),
            "explode",
            &format!("{}:2:10", real("app.cljs")),
            name,
        );

        // The macro's code maps to its call, and the local function has
        // the local's name; the map names the local and the parameter.
        let map = path(&format!("out/local-{name}.js.map"));
        let script = path(&format!("out/local-{name}.js"));
        let mapped = compiled(&[
            "debug",
            "compile",
            "--optimize",
            name,
            "--source-map",
            &map,
            &path("local.cljs"),
        ]);
        std::fs::write(&script, &mapped).unwrap();
        assert_frame(
            &first_frame(&script),
            "check",
            &format!("{}:7:19", real("local.cljs")),
            name,
        );
        let json = std::fs::read_to_string(&map).unwrap();
        assert!(
            json.contains("\"check\"") && json.contains("\"n\""),
            "{level}: {json:.300}"
        );

        // Each line of the raw text maps to the `js*` form.
        let map = path(&format!("out/raw-{name}.js.map"));
        let script = path(&format!("out/raw-{name}.js"));
        let mapped = compiled(&[
            "debug",
            "compile",
            "--optimize",
            name,
            "--source-map",
            &map,
            &path("raw.cljs"),
        ]);
        std::fs::write(&script, &mapped).unwrap();
        assert_frame(
            &first_frame(&script),
            "<anonymous>",
            &format!("{}:2:3", real("raw.cljs")),
            name,
        );

        // Readable, the declaration is a line of its own before the throw,
        // longer than the text from the `new` to the next expression.
        let source = path("protocol.cljs");
        for pseudo in [&[][..], &["--pseudo-names"]] {
            let map = path(&format!("out/protocol-{name}-{}.js.map", pseudo.len()));
            let script = path(&format!("out/protocol-{name}-{}.js", pseudo.len()));
            let args = [
                &["debug", "compile", "--optimize", name][..],
                pseudo,
                &["--source-map", &map, &source],
            ]
            .concat();
            let mapped = compiled(&args);
            // Terse `Advanced` output calls the slot by its short name
            // (light-cljs-1048), the code the record's method entry names
            // in place of its key (light-cljs-1058).
            let unkeyed = light_cljs::runtime_key::unkeyed(&mapped);
            let short_call = unkeyed
                .split("[\"$LKEY")
                .skip(1)
                .filter_map(|rest| rest.split_once("\",3,").map(|(code, _)| code))
                .any(|code| unkeyed.contains(&format!(".$LKEY{code}(")));
            assert_eq!(
                mapped.contains("let operand0, operand1, operand2;")
                    || unkeyed.contains(".cljs$user$Area$area$arity$3$LKEY(")
                    || short_call,
                level == OptimizationLevel::Advanced,
                "{args:?}: {mapped}"
            );
            std::fs::write(&script, &mapped).unwrap();
            assert_frame(
                &first_frame(&script),
                "measure",
                &format!("{}:10:12", real("protocol.cljs")),
                &format!("{args:?}"),
            );
        }

        let map = path(&format!("out/pick-{name}.js.map"));
        let script = path(&format!("out/pick-{name}.js"));
        let mapped = compiled(&[
            "debug",
            "compile",
            "--optimize",
            name,
            "--source-map",
            &map,
            &path("pick.cljs"),
        ]);
        std::fs::write(&script, &mapped).unwrap();
        assert_frame(
            &first_frame(&script),
            "outOfBounds",
            &format!("{}:{bounds_line}:3", real("out/light-cljs/js_runtime.js")),
            name,
        );
        // As an ES module, whose `Advanced` units are written around the
        // program's function rather than as a factory (light-cljs-1062).
        let map = path(&format!("out/pick-{name}.mjs.map"));
        let script = path(&format!("out/pick-{name}.mjs"));
        let pick_root = path("pick-src");
        let mapped = compiled(&[
            "compile",
            "--optimize",
            name,
            "--entry",
            "app.pick",
            "--source-paths",
            &pick_root,
            "--esm",
            "--source-map",
            &map,
        ]);
        assert_eq!(
            mapped.contains("return(()=>{"),
            level == OptimizationLevel::Advanced,
            "{level}: {mapped:.300}"
        );
        std::fs::write(&script, &mapped).unwrap();
        assert_frame(
            &first_frame(&script),
            "outOfBounds",
            &format!("{}:{bounds_line}:3", real("out/light-cljs/js_runtime.js")),
            &format!("{name} module"),
        );

        let map = path(&format!("out/main-{name}.mjs.map"));
        let script = path(&format!("out/main-{name}.mjs"));
        let source_root = path("src");
        let mut args = vec![
            "compile",
            "--optimize",
            name,
            "--entry",
            "app.main",
            "--source-paths",
            &source_root,
            "--esm",
        ];
        let plain = compiled(&args);
        args.extend(["--source-map", &map]);
        let mapped = compiled(&args);
        assert_eq!(
            mapped,
            format!("{plain}//# sourceMappingURL=main-{name}.mjs.map\n"),
            "{level}"
        );
        assert!(
            std::fs::read_to_string(&map)
                .unwrap()
                .contains("\"sources\":[\"../src/app/util.cljs\",\"../src/app/main.cljs\""),
            "{level}"
        );
        std::fs::write(&script, &mapped).unwrap();
        assert_frame(
            &first_frame(&script),
            "check",
            &format!("{}:5:12", real("src/app/util.cljs")),
            name,
        );
    }

    // A `:` in a file name is no URL scheme.
    let mapped = compiled(&[
        "debug",
        "compile",
        &path("app.cljs"),
        "--source-map",
        &path("out/app:dev.js.map"),
    ]);
    assert!(mapped.ends_with("\n//# sourceMappingURL=app%3Adev.js.map\n"));
    std::fs::write(path("out/app:dev.js"), &mapped).unwrap();
    assert_frame(
        &first_frame(&path("out/app:dev.js")),
        "explode",
        &format!("{}:2:10", real("app.cljs")),
        "colon",
    );

    // Sources of an inline map are relative to the current directory,
    // where the JavaScript is expected.
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(&root)
        .args([
            "debug",
            "compile",
            "--optimize",
            "advanced",
            "--source-map-inline",
            "--source-map-include-sources",
            "app.cljs",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let inline = String::from_utf8(output.stdout).unwrap();
    let (code, url) = inline.split_once("//# sourceMappingURL=").unwrap();
    assert_eq!(
        code,
        compiled(&[
            "debug",
            "compile",
            "--optimize",
            "advanced",
            &path("app.cljs")
        ])
    );
    assert!(url.starts_with("data:application/json;charset=utf-8;base64,"));
    let script = path("inline.js");
    std::fs::write(&script, &inline).unwrap();
    assert_frame(
        &first_frame(&script),
        "explode",
        &format!("{}:2:10", real("app.cljs")),
        "inline",
    );
    // The text of every source, the runtime's too: `pick.cljs` reads it
    // at `advanced`, where `app.cljs` no longer does (light-cljs-1023).
    let map = path("out/sources.js.map");
    compiled(&[
        "debug",
        "compile",
        "--optimize",
        "advanced",
        &path("pick.cljs"),
        "--source-map",
        &map,
        "--source-map-include-sources",
    ]);
    let json = std::fs::read_to_string(&map).unwrap();
    let pick = std::fs::read_to_string(path("pick.cljs")).unwrap();
    assert!(
        json.contains(&format!("\"sourcesContent\":[{pick:?},\"")),
        "{json:.300}"
    );
    assert!(json.len() > runtime.len());

    for (args, message) in [
        (
            &[
                "debug",
                "compile",
                "-e",
                "1",
                "--source-map-include-sources",
            ][..],
            "--source-map-include-sources requires --source-map PATH or --source-map-inline",
        ),
        (
            &[
                "debug",
                "compile",
                "--source-map",
                "x.map",
                "--source-map-inline",
                "-e",
                "1",
            ][..],
            "--source-map and --source-map-inline exclude each other",
        ),
        (
            &["debug", "compile", "-e", "1", "--source-map"][..],
            "--source-map requires a path",
        ),
        (
            &["debug", "parse", "--source-map-inline", "-e", "1"][..],
            "--source-map-inline requires debug compile",
        ),
    ] {
        let output = light_cljs(args);
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(message), "{args:?}: {stderr}");
    }
}

/// `release --source-map` on a two-file namespace (`foo.cljc` + `foo.cljs`)
/// emits both files in `"sources"`, maps compile-time-half expressions against
/// `foo.cljc` and runtime-half expressions against `foo.cljs`, embeds both in
/// `"sourcesContent"`, and produces accurate Node `--enable-source-maps` stack
/// traces at every optimization level and at `--jobs 1` and `--jobs 4`.
#[test]
fn two_file_release_source_maps_map_both_halves_at_every_level_and_jobs() {
    fn decode_vlq_field(bytes: &[u8], at: &mut usize) -> i64 {
        let mut shift = 0u32;
        let mut result = 0u64;
        loop {
            let b = bytes[*at];
            *at += 1;
            let digit = match b {
                b'A'..=b'Z' => (b - b'A') as u64,
                b'a'..=b'z' => (b - b'a' + 26) as u64,
                b'0'..=b'9' => (b - b'0' + 52) as u64,
                b'+' => 62,
                b'/' => 63,
                other => panic!("invalid base64 VLQ digit {other:?}"),
            };
            result |= (digit & 31) << shift;
            shift += 5;
            if digit & 32 == 0 {
                break;
            }
        }
        let value = (result >> 1) as i64;
        if result & 1 != 0 { -value } else { value }
    }

    fn decode_mappings(mappings: &str) -> Vec<(u32, u32, usize, u32, u32)> {
        let mut out = Vec::new();
        let mut prev_source = 0i64;
        let mut prev_orig_line = 0i64;
        let mut prev_orig_col = 0i64;
        let mut prev_name = 0i64;
        for (gen_line, line) in mappings.split(';').enumerate() {
            let mut prev_gen_col = 0i64;
            if line.is_empty() {
                continue;
            }
            for seg in line.split(',') {
                if seg.is_empty() {
                    continue;
                }
                let bytes = seg.as_bytes();
                let mut at = 0;
                prev_gen_col += decode_vlq_field(bytes, &mut at);
                if at < bytes.len() {
                    prev_source += decode_vlq_field(bytes, &mut at);
                    prev_orig_line += decode_vlq_field(bytes, &mut at);
                    prev_orig_col += decode_vlq_field(bytes, &mut at);
                    if at < bytes.len() {
                        prev_name += decode_vlq_field(bytes, &mut at);
                    }
                    out.push((
                        gen_line as u32,
                        prev_gen_col as u32,
                        prev_source as usize,
                        prev_orig_line as u32,
                        prev_orig_col as u32,
                    ));
                }
            }
        }
        let _ = prev_name;
        out
    }

    fn line_col_of(haystack: &str, needle: &str) -> (u32, u32) {
        let offset = haystack
            .find(needle)
            .unwrap_or_else(|| panic!("missing {needle:?} in generated output"));
        let prefix = &haystack[..offset];
        let line = prefix.bytes().filter(|&b| b == b'\n').count() as u32;
        let col = prefix
            .rsplit_once('\n')
            .map_or(prefix, |(_, tail)| tail)
            .encode_utf16()
            .count() as u32;
        (line, col)
    }

    fn lookup_origin(
        segments: &[(u32, u32, usize, u32, u32)],
        gen_line: u32,
        gen_col: u32,
    ) -> (usize, u32, u32) {
        let (_, _, src, orig_line, orig_col) = segments
            .iter()
            .rev()
            .find(|&&(l, c, ..)| l == gen_line && c <= gen_col)
            .copied()
            .unwrap_or_else(|| panic!("no segment at generated {gen_line}:{gen_col}"));
        (src, orig_line + 1, orig_col + 1)
    }

    fn json_string_array_field(json: &str, field: &str) -> Vec<String> {
        let needle = format!("\"{field}\":[");
        let start = json
            .find(&needle)
            .unwrap_or_else(|| panic!("missing {field} in {json}"))
            + needle.len();
        let bytes = json.as_bytes();
        let mut at = start;
        let mut items = Vec::new();
        while at < bytes.len() && bytes[at] != b']' {
            assert_eq!(bytes[at], b'"', "expected string in {field}");
            at += 1;
            let mut item = String::new();
            while bytes[at] != b'"' {
                if bytes[at] == b'\\' {
                    at += 1;
                    match bytes[at] {
                        b'"' => item.push('"'),
                        b'\\' => item.push('\\'),
                        b'n' => item.push('\n'),
                        b'r' => item.push('\r'),
                        b't' => item.push('\t'),
                        other => panic!("unexpected escape \\{}", other as char),
                    }
                    at += 1;
                } else {
                    let ch = json[at..].chars().next().unwrap();
                    item.push(ch);
                    at += ch.len_utf8();
                }
            }
            at += 1;
            items.push(item);
            if bytes[at] == b',' {
                at += 1;
            }
        }
        items
    }

    fn json_string_field(json: &str, field: &str) -> String {
        let needle = format!("\"{field}\":\"");
        let start = json
            .find(&needle)
            .unwrap_or_else(|| panic!("missing {field} in {json}"))
            + needle.len();
        let end = json[start..].find('"').unwrap() + start;
        json[start..end].to_owned()
    }

    let root = TempDir::new("cljs-two-file-map");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("out")).unwrap();
    let foo_cljc = "\
(ns foo)
;; padding line 2
;; padding line 3
;; padding line 4
;; padding line 5
;; padding line 6
(defn helper [x] (js/console.log \"cljc-side\" x))
;; padding line 8
;; padding line 9
(defn boom-cljc []
  (throw (js/Error. \"from-cljc\")))
";
    let foo_cljs = "\
(ns foo)
;; runtime padding 2
;; runtime padding 3
(defn run []
  (js/console.log \"rt-side\")
  (helper 1))
;; runtime padding 7
(defn boom-rt []
  (throw (js/Error. \"from-rt\")))
";
    let app_cljs = "\
(ns app (:require [foo]))
(foo/run)
(let [which (aget js/process.env \"BOOM\")]
  (cond
    (= which \"cljc\") (foo/boom-cljc)
    (= which \"rt\") (foo/boom-rt)))
";
    std::fs::write(root.join("src/foo.cljc"), foo_cljc).unwrap();
    std::fs::write(root.join("src/foo.cljs"), foo_cljs).unwrap();
    std::fs::write(root.join("src/app.cljs"), app_cljs).unwrap();

    let src_dir = root.join("src").to_str().unwrap().to_owned();
    let real_root = light_cljs::canonical_path::canonicalize(&root).unwrap();
    let real = |rel: &str| {
        real_root
            .join(rel.replace('/', std::path::MAIN_SEPARATOR_STR))
            .to_str()
            .unwrap()
            .to_owned()
    };

    for level in OptimizationLevel::ALL {
        let level_name = level.name();
        let mut outputs = Vec::new();
        for jobs in ["1", "4"] {
            let map_path = root.join(format!("out/app-{level_name}-j{jobs}.js.map"));
            let js_path = root.join(format!("out/app-{level_name}-j{jobs}.js"));
            let out = light_cljs(&[
                "release",
                "--no-cache",
                "--optimize",
                level_name,
                "--jobs",
                jobs,
                "--entry",
                "app",
                "--source-paths",
                &src_dir,
                "--source-map",
                map_path.to_str().unwrap(),
                "--source-map-include-sources",
            ]);
            assert!(
                out.status.success(),
                "{level_name} --jobs {jobs}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let js = String::from_utf8(out.stdout).unwrap();
            let map_json = std::fs::read_to_string(&map_path).unwrap();
            std::fs::write(&js_path, &js).unwrap();

            let sources = json_string_array_field(&map_json, "sources");
            let contents = json_string_array_field(&map_json, "sourcesContent");
            let cljc_idx = sources
                .iter()
                .position(|s| s == "../src/foo.cljc")
                .unwrap_or_else(|| panic!("{level_name} j{jobs}: missing foo.cljc in {sources:?}"));
            let cljs_idx = sources
                .iter()
                .position(|s| s == "../src/foo.cljs")
                .unwrap_or_else(|| panic!("{level_name} j{jobs}: missing foo.cljs in {sources:?}"));
            assert_eq!(contents[cljc_idx], foo_cljc, "{level_name} j{jobs}");
            assert_eq!(contents[cljs_idx], foo_cljs, "{level_name} j{jobs}");

            let mappings = json_string_field(&map_json, "mappings");
            let segments = decode_mappings(&mappings);

            let (cljc_gen_line, cljc_gen_col) = line_col_of(&js, "\"cljc-side\"");
            let (src, orig_line, _) = lookup_origin(&segments, cljc_gen_line, cljc_gen_col);
            assert_eq!(
                (sources[src].as_str(), orig_line),
                ("../src/foo.cljc", 7),
                "{level_name} j{jobs}: cljc-side mapped to {}:{}",
                sources[src],
                orig_line
            );

            let (rt_gen_line, rt_gen_col) = line_col_of(&js, "\"rt-side\"");
            let (src, orig_line, _) = lookup_origin(&segments, rt_gen_line, rt_gen_col);
            assert_eq!(
                (sources[src].as_str(), orig_line),
                ("../src/foo.cljs", 5),
                "{level_name} j{jobs}: rt-side mapped to {}:{}",
                sources[src],
                orig_line
            );

            // Node --enable-source-maps stack traces point at each half's own file & line.
            for (which, expected_file, expected_line) in [
                ("cljc", real("src/foo.cljc"), 11),
                ("rt", real("src/foo.cljs"), 9),
            ] {
                let run = Command::new(std::env::var_os("NODE").unwrap_or_else(|| "node".into()))
                    .env("BOOM", which)
                    .args(["--enable-source-maps", js_path.to_str().unwrap()])
                    .output()
                    .unwrap();
                assert!(!run.status.success(), "{level_name} j{jobs} {which}");
                let stderr = String::from_utf8(run.stderr).unwrap();
                let frame = stderr
                    .lines()
                    .find(|line| line.starts_with("    at "))
                    .unwrap_or_else(|| panic!("{level_name} j{jobs} {which}: no frame\n{stderr}"));
                assert!(
                    frame.contains(&format!("{expected_file}:{expected_line}:")),
                    "{level_name} j{jobs} {which}: expected {expected_file}:{expected_line}, got {frame}\n{stderr}"
                );
            }

            // Strip the filename-dependent `file` / `sourceMappingURL` when comparing j1 vs j4.
            let stripped_js = js
                .rsplit_once("//# sourceMappingURL=")
                .map_or(js.as_str(), |(body, _)| body)
                .to_owned();
            outputs.push((stripped_js, sources, mappings));
        }
        assert_eq!(outputs[0], outputs[1], "{level_name}: --jobs 1 vs --jobs 4");
    }
}

/// A `key value` line of a `--stats` report.
type StatsCounter = (String, f64);

/// The counters and the per-namespace table of a `--stats` report, checking
/// its shape: a version line, `key value` counters, then
/// `[macro-calls-by-namespace]` and `NAMESPACE COUNT` rows.
fn parse_stats(report: &str) -> (Vec<StatsCounter>, Vec<(String, usize)>) {
    let mut lines = report.lines();
    assert_eq!(lines.next(), Some("light-cljs-stats 1"), "{report}");
    let mut counters = Vec::new();
    let mut table = Vec::new();
    let mut in_table = false;
    for line in lines {
        if line == "[macro-calls-by-namespace]" {
            in_table = true;
            continue;
        }
        let (key, value) = line.split_once(' ').expect(line);
        assert!(!value.contains(' '), "{line}");
        if in_table {
            table.push((key.to_owned(), value.parse().expect(line)));
        } else {
            counters.push((key.to_owned(), value.parse().expect(line)));
        }
    }
    assert!(in_table, "{report}");
    (counters, table)
}

#[test]
fn stats_file_preserves_early_compile_error() {
    let sources = TempDir::new("cli-stats-early-failure");
    let file = sources.join("trace.tsv");
    for (root, diagnostic) in [
        (sources.path().clone(), "namespace app.missing not found"),
        (sources.join("missing-root"), "cannot open source root"),
    ] {
        let output = light_cljs(&[
            "compile",
            "--entry",
            "app.missing",
            "--source-paths",
            root.to_str().unwrap(),
            "--stats-file",
            file.to_str().unwrap(),
        ]);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "{stderr}");
        assert!(output.stdout.is_empty());
        assert!(stderr.contains(diagnostic), "{stderr}");
        let failure = stderr.find("\nlight-cljs: ").expect(&stderr);
        parse_stats(&stderr[..failure]);
        assert!(!file.exists());
    }
}

#[test]
fn stats_file_preserves_compile_error_when_unwritable() {
    let sources = TempDir::new("cli-stats-unwritable");
    std::fs::write(sources.join("main.cljs"), "(ns main) (def x missing)").unwrap();
    // A directory cannot be overwritten as a trace, even with elevated permissions.
    let output = light_cljs(&[
        "compile",
        "--entry",
        "main",
        "--source-paths",
        sources.path().to_str().unwrap(),
        "--stats-file",
        sources.path().to_str().unwrap(),
    ]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "{stderr}");
    assert!(output.stdout.is_empty());
    assert!(stderr.contains("unresolved symbol: missing"), "{stderr}");
    assert!(
        stderr.contains(&format!("--stats-file {}:", sources.display())),
        "{stderr}"
    );
    let failure = stderr.find("\nlight-cljs: ").expect(&stderr);
    parse_stats(&stderr[..failure]);
}

/// A build that fails still reports its counters up to the failure, then
/// the failure, so a build that stops can be profiled (light-cljs-635).
#[test]
fn stats_report_a_failed_build_up_to_its_failure() {
    let sources = TempDir::new("cli-stats-failure");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    write(
        "macros.cljs",
        "(ns app.macros) (defmacro value [] 41) (defmacro broken [] (throw (js/Error. \"stop here\")))",
    );
    write(
        "dep.cljs",
        "(ns app.dep (:require [app.macros :refer [value]])) (def answer (value))",
    );
    write(
        "main.cljs",
        "(ns app.main (:require [app.dep :as d] [app.macros :refer [broken]])) (def x (broken))",
    );
    let root = sources.path().to_str().unwrap();
    let file = sources.join("trace.tsv");
    let output = light_cljs(&[
        "compile",
        "--entry",
        "app.main",
        "--source-paths",
        root,
        "--stats",
        "--stats-file",
        file.to_str().unwrap(),
    ]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "{stderr}");
    assert!(output.stdout.is_empty());
    let failure = stderr.find("\nlight-cljs compile: ").expect(&stderr);
    assert!(stderr[failure..].contains("stop here"), "{stderr}");
    let (counters, _) = parse_stats(&stderr[..failure]);
    let value = |key: &str| {
        counters
            .iter()
            .find(|(name, _)| name == key)
            .unwrap_or_else(|| panic!("{key} in {stderr}"))
            .1
    };
    assert!(value("macro-calls") >= 1.0, "{stderr}");
    assert!(value("time.analysis-ms") > 0.0, "{stderr}");
    for key in [
        "macro-nodes.peak",
        "memory.parsed-trees.peak-files",
        "memory.parsed-trees.peak-bytes",
        "memory.queued-ir.peak-units",
        "memory.queued-ir.peak-bytes",
    ] {
        assert!(value(key) > 0.0, "{key}: {stderr}");
    }
    let trace = std::fs::read_to_string(&file).unwrap();
    assert!(trace.starts_with("light-cljs-trace\t"), "{trace}");
    assert!(trace.contains("\tapp.dep\t"), "{trace}");
}

#[test]
fn stats_failed_warning_build_counts_drained_units() {
    let sources = TempDir::new("cli-stats-warning-failure");
    std::fs::create_dir(sources.join("app")).unwrap();
    std::fs::write(sources.join("app/dep.cljs"), "(ns app.dep) (defn f [] 1)").unwrap();
    std::fs::write(
        sources.join("app/main.cljs"),
        "(ns app.main (:require [app.dep])) (if)",
    )
    .unwrap();
    for threads in ["1", "2", "4", "8"] {
        let output = light_cljs(&[
            "compile",
            "--warnings",
            "--source-paths",
            sources.path().to_str().unwrap(),
            "--entry",
            "app.main",
            "--no-cache",
            "--stats",
            "--jobs",
            threads,
        ]);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success(), "{threads} threads: {stderr}");
        assert!(output.stdout.is_empty());
        assert!(
            stderr.contains("if requires a test"),
            "{threads} threads: {stderr}"
        );
        let report = stderr
            .split_once("\nlight-cljs compile: ")
            .expect(&stderr)
            .0;
        let (counters, _) = parse_stats(report);
        for key in ["deferred-units.analyzed", "deferred-units.prepared"] {
            let value = counters.iter().find(|(name, _)| name == key).unwrap().1;
            assert_eq!(value, 1.0, "{threads} threads: {key} in {stderr}");
        }
    }
}

#[test]
fn stats_failed_build_reports_cache_work() {
    let sources = TempDir::new("cli-stats-cache-failure");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    write("cached.cljs", "(ns app.cached) (def answer 41)");
    write("fresh.cljs", "(ns app.fresh) (def answer 42)");
    write(
        "main.cljs",
        "(ns app.main (:require [app.cached :as c])) (def answer c/answer)",
    );
    let cache = sources.join("cache");
    let args = [
        "compile",
        "--source-paths",
        sources.path().to_str().unwrap(),
        "--cache-dir",
        cache.to_str().unwrap(),
        "--macro-memory-limit",
        ONE_WORKER_ENGINE,
    ];
    let warm = light_cljs(&[&args[..], &["--entry", "app.main"]].concat());
    assert!(
        warm.status.success(),
        "{}",
        String::from_utf8_lossy(&warm.stderr)
    );
    write(
        "main.cljs",
        "(ns app.main (:require [app.cached :as c] [app.fresh :as f])) (def bad missing)",
    );
    let output = light_cljs(
        &[
            &args[..],
            &["--entry", "app.main", "--stats", "--jobs", "2"],
        ]
        .concat(),
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "{stderr}");
    assert!(output.stdout.is_empty());
    let failure = stderr.find("\nlight-cljs compile: ").expect(&stderr);
    assert!(
        stderr[failure..].contains("unresolved symbol: missing"),
        "{stderr}"
    );
    let report = stderr[..failure]
        .split_once("[cache-misses-and-bypasses]\n")
        .expect(&stderr)
        .0;
    let (counters, _) = parse_stats(report);
    let value = |key: &str| {
        counters
            .iter()
            .find(|(name, _)| name == key)
            .unwrap_or_else(|| panic!("{key} in {stderr}"))
            .1
    };
    assert_eq!(value("cache.install.namespaces"), 1.0, "{stderr}");
    assert!(value("cache.capture.namespaces") >= 1.0, "{stderr}");
    for key in [
        "cache.capture.bytes",
        "parse-pool.jobs",
        "parse-pool.peak-admitted",
    ] {
        assert!(value(key) > 0.0, "{key}: {stderr}");
    }
    for key in ["cache.capture-ms", "cache.install-ms"] {
        assert!(
            (0.0..=value("time.wall-ms")).contains(&value(key)),
            "{key}: {stderr}"
        );
    }
}

/// A build whose final analysis fails, at a lazy target its namespace does
/// not define, reports its counters and trace before the failure, as one
/// that fails earlier does (light-cljs-670).
#[test]
fn stats_file_reports_finish_error() {
    let sources = TempDir::new("cli-stats-finish-failure");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    write("lib.cljs", "(ns app.lib) (defn f [x] (when x (inc x)))");
    write(
        "main.cljs",
        "(ns app.main)\n(def later (light.lazy/loadable app.lib/missing))",
    );
    let file = sources.join("trace.tsv");
    let output = light_cljs(&[
        "compile",
        "--entry",
        "app.main",
        "--source-paths",
        sources.path().to_str().unwrap(),
        "--no-cache",
        "--stats",
        "--stats-file",
        file.to_str().unwrap(),
    ]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "{stderr}");
    assert!(output.stdout.is_empty());
    let failure = stderr.find("\nlight-cljs compile: ").expect(&stderr);
    assert!(
        stderr[failure..].contains("main.cljs:2:")
            && stderr[failure..].contains("lazy target app.lib/missing is not defined"),
        "{stderr}"
    );
    let (counters, _) = parse_stats(&stderr[..failure]);
    let value = |key: &str| {
        counters
            .iter()
            .find(|(name, _)| name == key)
            .unwrap_or_else(|| panic!("{key} in {stderr}"))
            .1
    };
    for key in [
        "macro-nodes.peak",
        "memory.parsed-trees.peak-files",
        "memory.parsed-trees.peak-bytes",
        "memory.queued-ir.peak-units",
        "memory.queued-ir.peak-bytes",
        "deferred-units.analyzed",
    ] {
        assert!(value(key) > 0.0, "{key}: {stderr}");
    }
    let trace = std::fs::read_to_string(&file).unwrap();
    assert!(trace.starts_with("light-cljs-trace\t"), "{trace}");
    assert!(trace.contains("\nstage\tfinish\t"), "{trace}");
    assert!(trace.contains("\tapp.lib\t"), "{trace}");
}

#[test]
fn stats_reports_phase_times_and_macro_calls_on_stderr_without_changing_output() {
    let sources = TempDir::new("cli-stats");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    write(
        "macros.cljs",
        "(ns app.macros) (def counter (atom 0)) (defmacro next-value [] (swap! counter inc))",
    );
    write(
        "dep.cljs",
        "(ns app.dep (:require [app.macros :refer [next-value]])) (def value (next-value))",
    );
    write("plain.cljs", "(ns app.plain) (def answer 42)");
    write(
        "main.cljs",
        "(ns app.main (:require [app.dep :as d] [app.plain :as p] [app.macros :refer [next-value]])) (js/console.log d/value (next-value) p/answer)",
    );
    let root = sources.path().to_str().unwrap();
    let entry = "app.main";
    let plain = light_cljs(&["compile", "--entry", entry, "--source-paths", root]);
    assert!(plain.status.success());
    assert!(plain.stderr.is_empty());
    // Before or after the namespace options.
    for args in [
        &[
            "compile",
            "--stats",
            "--entry",
            entry,
            "--source-paths",
            root,
        ][..],
        &[
            "compile",
            "--entry",
            entry,
            "--source-paths",
            root,
            "--stats",
        ][..],
    ] {
        let output = light_cljs(args);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{stderr}");
        assert_eq!(output.stdout, plain.stdout);
        let (counters, table) = parse_stats(&stderr);
        let value = |key: &str| {
            counters
                .iter()
                .find(|(name, _)| name == key)
                .unwrap_or_else(|| panic!("{key} in {stderr}"))
                .1
        };
        for phase in [
            "resolve-parse",
            "analysis",
            "deferred-units",
            "prepare-application",
            "emission",
            "write",
        ] {
            let time = value(&format!("time.{phase}-ms"));
            assert!(time >= 0.0 && time <= value("time.wall-ms"), "{phase}");
        }
        assert_eq!(value("namespaces"), 4.0);
        assert_eq!(value("macro-calls"), 3.0);
        assert!(value("macro-nodes.peak") > 0.0);
        assert!(value("deferred-units.registered") >= value("deferred-units.analyzed"));
        assert_eq!(
            value("deferred-units.analyzed"),
            value("deferred-units.prepared")
        );
        // Most calls first, ties in the order of analysis.
        assert_eq!(
            table,
            [
                ("app.macros", 1),
                ("app.dep", 1),
                ("app.main", 1),
                ("app.plain", 0)
            ]
            .map(|(name, count)| (name.to_owned(), count))
        );
    }
    // The startup build of a dev build, with the same counts.
    let out_dir = sources.join("out");
    let output = light_cljs(&[
        "compile",
        "--entry",
        entry,
        "--source-paths",
        root,
        "--out-dir",
        out_dir.to_str().unwrap(),
        "--stats",
    ]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    let (counters, _) = parse_stats(&stderr);
    assert!(
        counters.contains(&("macro-calls".to_owned(), 3.0)),
        "{stderr}"
    );
    assert!(out_dir.join("manifest.json").exists());
    // A single source is no namespace compilation.
    let output = light_cljs(&["debug", "compile", "--stats", "-e", "1"]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("--stats reports a namespace compilation"),
        "{stderr}"
    );
}

/// `--stats` reports what the build held in memory: the process's peak
/// resident set, the most parsed trees the loader held at once and the
/// most analyzed unit IR waiting to merge, at one slot and with the pool
/// analyzing units on workers (light-cljs-376).
#[test]
fn stats_reports_peak_rss_parsed_trees_and_queued_unit_ir_at_any_job_count() {
    let sources = TempDir::new("cli-stats-memory");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    for (index, name) in ["a", "b", "c"].iter().enumerate() {
        write(
            &format!("{name}.cljs"),
            &format!(
                "(ns app.{name})
                 (defmacro push-item [v x] (list '.push v x))
                 (defn scale [x] (* x {index}))
                 (defn label [x] (str \"{name}-\" (scale x)))
                 (defn total [xs] (reduce + (map scale xs)))
                 (def answer (total [1 2 3]))
                 (defn pushed [] (let [v (array)] (dotimes [i 2] (push-item v i)) (vec v)))"
            ),
        );
    }
    write(
        "main.cljs",
        "(ns app.main (:require [app.a :as a] [app.b :as b] [app.c :as c]))
         (defn show [] (js/console.log (a/label 1) (b/label 2) (c/total [1 2]) a/answer))
         (show)",
    );
    let root = sources.path().to_str().unwrap();
    let args = ["compile", "--entry", "app.main", "--source-paths", root];
    let plain = light_cljs(&args);
    assert!(plain.status.success());
    // Give a worker its own isolate so it can expand pushed's macro.
    for (jobs, limit) in [
        ("1", "67108864"),
        ("4", "67108864"),
        ("4", ONE_WORKER_ENGINE),
    ] {
        let flags = ["--stats", "--jobs", jobs, "--macro-memory-limit", limit];
        let output = light_cljs(&[&args[..], &flags[..]].concat());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{stderr}");
        assert_eq!(output.stdout, plain.stdout, "--jobs {jobs}");
        let (counters, _) = parse_stats(&stderr);
        let value = |key: &str| {
            counters
                .iter()
                .find(|(name, _)| name == key)
                .unwrap_or_else(|| panic!("{key} in {stderr}"))
                .1
        };
        // The memory lines follow the other counters, in this order.
        let keys = counters
            .iter()
            .map(|(key, _)| key.as_str())
            .skip_while(|key| !key.starts_with("memory."))
            .collect::<Vec<_>>();
        let mut expected = vec![
            "memory.parsed-trees.peak-bytes",
            "memory.parsed-trees.peak-files",
            "memory.queued-ir.peak-bytes",
            "memory.queued-ir.peak-units",
            "memory.live.artifacts",
            "memory.live.engines",
            "memory.live.engine-handles",
            "memory.live.bridge-payloads",
        ];
        // The build, its workers' isolates included, has released them all.
        for key in &expected[4..] {
            assert_eq!(value(key), 0.0, "{key} --jobs {jobs}: {stderr}");
        }
        if cfg!(any(target_os = "macos", target_os = "linux")) {
            expected.insert(0, "memory.peak-rss-bytes");
            if cfg!(light_bbp) {
                expected.extend(["memory.child-peak-rss-bytes", "memory.peak-children"]);
            }
            // In bytes, not kilobytes: the compiler alone holds over 1 MB.
            assert!(value("memory.peak-rss-bytes") > 1e6, "{stderr}");
        }
        assert_eq!(keys, expected, "{stderr}");
        // Every source is parsed before the first is analyzed, and each
        // tree holds at least its text.
        assert_eq!(value("memory.parsed-trees.peak-files"), 4.0, "{stderr}");
        let text: usize = ["a", "b", "c", "main"]
            .iter()
            .map(|name| {
                std::fs::metadata(sources.join("app").join(format!("{name}.cljs")))
                    .unwrap()
                    .len() as usize
            })
            .sum();
        assert!(
            value("memory.parsed-trees.peak-bytes") > text as f64,
            "{stderr}"
        );
        // A namespace's drained units wait for the next one's top-level
        // pass, so at least one namespace's are queued at once.
        assert!(value("memory.queued-ir.peak-units") >= 3.0, "{stderr}");
        assert!(
            value("memory.queued-ir.peak-bytes") > 100.0 * value("memory.queued-ir.peak-units"),
            "{stderr}"
        );
        if jobs == "4" {
            assert!(value("deferred-units.pooled") > 0.0, "{stderr}");
            let isolates = value("pool.worker-isolates");
            if limit == "67108864" || !cfg!(light_native) {
                assert_eq!(isolates, 0.0, "{stderr}");
            } else {
                assert!(isolates > 0.0, "{stderr}");
            }
        }
    }
}

/// A definition's `:test` unit leaves the queued IR when the definition's
/// analysis appends it, so the peak does not grow with the namespaces that
/// have such tests (light-cljs-376).
#[test]
fn stats_queued_ir_peaks_drop_test_units_their_definitions_appended() {
    let sources = TempDir::new("cli-stats-test-units");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    let names = (1..=8).map(|i| format!("app.n{i}")).collect::<Vec<_>>();
    for (i, name) in names.iter().enumerate() {
        write(
            &format!("n{}.cljs", i + 1),
            &format!("(ns {name}) (defn f {{:test (fn [] (assert (= 42 (f))))}} [] 42)"),
        );
    }
    write(
        "main.cljs",
        &format!(
            "(ns app.main (:require {})) (js/console.log (app.n1/f))",
            names.iter().map(|n| format!("[{n}]")).collect::<String>()
        ),
    );
    let root = sources.path().to_str().unwrap();
    let args = ["compile", "--entry", "app.main", "--source-paths", root];
    for jobs in ["1", "4"] {
        let output = light_cljs(&[&args[..], &["--stats", "--jobs", jobs]].concat());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{stderr}");
        let (counters, _) = parse_stats(&stderr);
        let value = |key: &str| {
            counters
                .iter()
                .find(|(name, _)| name == key)
                .unwrap_or_else(|| panic!("{key} in {stderr}"))
                .1
        };
        assert_eq!(value("deferred-units.registered"), 16.0, "{stderr}");
        // The definitions of the namespaces waiting for their drain points
        // (`DRAIN_LAG` and one) and a test unit at most, not their test
        // units too (light-cljs-391).
        let units = value("memory.queued-ir.peak-units");
        let most = (light_cljs::analyzer::DRAIN_LAG + 2) as f64;
        assert!((1.0..=most).contains(&units), "{stderr}");
    }
}

/// A lazily loaded source is parsed after the trees before it are
/// released, so the parsed-tree peak counts what is held at once, not every
/// source the build parsed (light-cljs-376).
#[test]
fn stats_parsed_tree_peaks_exclude_trees_released_before_a_lazy_load() {
    let sources = TempDir::new("cli-stats-lazy-trees");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    // app.main and light.lazy load first; app.b after app.main's analysis,
    // app.c after app.b's.
    write(
        "main.cljs",
        "(ns app.main (:require [light.lazy :as lazy]))
         (def b (lazy/loadable app.b/start))
         (defn start [] (lazy/load b))
         (start)",
    );
    write(
        "b.cljs",
        "(ns app.b (:require [light.lazy :as lazy]))
         (def c (lazy/loadable app.c/start))
         (defn start [] (lazy/load c))",
    );
    write("c.cljs", "(ns app.c) (defn start [] (js/console.log 1))");
    let root = sources.path().to_str().unwrap();
    let args = ["compile", "--entry", "app.main", "--source-paths", root];
    let plain = light_cljs(&args);
    assert!(plain.status.success());
    for jobs in ["1", "4"] {
        let output = light_cljs(&[&args[..], &["--stats", "--jobs", jobs]].concat());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{stderr}");
        assert_eq!(output.stdout, plain.stdout, "--jobs {jobs}");
        let (counters, _) = parse_stats(&stderr);
        let value = |key: &str| {
            counters
                .iter()
                .find(|(name, _)| name == key)
                .unwrap_or_else(|| panic!("{key} in {stderr}"))
                .1
        };
        assert_eq!(value("namespaces"), 4.0, "{stderr}");
        assert_eq!(value("memory.parsed-trees.peak-files"), 2.0, "{stderr}");
        let text = |name: &str| {
            std::fs::metadata(sources.join("app").join(name))
                .unwrap()
                .len() as f64
        };
        // Held with light.lazy's tree, app.main's is the peak's; app.b's
        // and app.c's come later, alone.
        let peak = value("memory.parsed-trees.peak-bytes");
        assert!(peak > text("main.cljs"), "{stderr}");
    }
}

/// `--stats-file PATH` writes the exclusive-stage trace: stage totals that
/// add up to the traced wall time, each namespace with its requires, and each
/// unit with its demander. A macro the top level calls demands its helper
/// from the top-level pass; a macro a unit's body expands demands its helper
/// from that unit; the rest are drained. Output is unchanged. With `--jobs`,
/// the units pool workers analyze keep their rows, demanders, depths and
/// macro calls, recorded where the coordinator takes their analyses, in the
/// same order (light-cljs-369).
#[test]
fn stats_file_traces_exclusive_stages_and_demand_edges() {
    let sources = TempDir::new("cli-stats-file");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    write(
        "macros.cljs",
        "(ns app.macros)
         (defn inner [x] (list 'inc x))
         (defmacro twice [x] (inner (inner x)))
         (defn outer [x] (twice x))
         (defmacro bump [x] (outer x))
         (js/console.log (bump 41))
         (def bumped (bump 41))
         (def native (let [a 1] a))
         (def plain (+ 1 2))",
    );
    write(
        "main.cljs",
        "(ns app.main (:require [app.macros :as m :refer [bump]])) (js/console.log (bump 1) m/bumped m/plain)",
    );
    let root = sources.path().to_str().unwrap();
    let args = ["compile", "--entry", "app.main", "--source-paths", root];
    let plain = light_cljs(&args);
    assert!(plain.status.success());
    let file = sources.join("trace.tsv");
    let mut serial_executions = Vec::new();
    for jobs in ["1", "2", "8"] {
        let mut traced = args.to_vec();
        traced.extend(["--jobs", jobs, "--stats-file", file.to_str().unwrap()]);
        // A worker isolate, which the default memory limit does not give
        // (light-cljs-437).
        traced.extend(["--macro-memory-limit", ONE_WORKER_ENGINE]);
        let output = light_cljs(&traced);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{stderr}");
        assert_eq!(output.stdout, plain.stdout);
        // The report keeps its shape, with the trace's counters.
        let (counters, _) = parse_stats(&stderr);
        let value = |key: &str| {
            counters
                .iter()
                .find(|(name, _)| name == key)
                .unwrap_or_else(|| panic!("{key} in {stderr}"))
                .1
        };
        let trace = std::fs::read_to_string(&file).unwrap();
        let mut lines = trace.lines();
        assert_eq!(lines.next(), Some("light-cljs-trace\t2"));
        let rows = |kind: &str| {
            trace
                .lines()
                .filter_map(|line| {
                    let (row, rest) = line.split_once('\t')?;
                    (row == kind).then(|| rest.split('\t').collect::<Vec<_>>())
                })
                .collect::<Vec<_>>()
        };
        // Exclusive stage times add up to the traced wall time.
        let stages = rows("stage");
        let stage = |name: &str| -> u128 {
            stages
                .iter()
                .find(|row| row[0] == name)
                .unwrap_or_else(|| panic!("stage {name} in {trace}"))[1]
                .parse()
                .unwrap()
        };
        let exclusive: u128 = [
            "other",
            "load",
            "prepare-source",
            "top-level",
            "drain",
            "append",
            "index",
            "release",
            "warnings",
            "unit",
            "finish",
            "wait",
        ]
        .into_iter()
        .map(stage)
        .sum();
        let wall = stage("trace-wall");
        assert!(exclusive <= wall && wall - exclusive <= 11, "{trace}");
        assert!(stage("wall") >= wall);
        assert_eq!(value("trace.units"), 5.0, "--jobs {jobs}: {trace}");
        // Namespaces by source index, with their requires.
        let namespaces = rows("namespace");
        let summary: Vec<_> = namespaces
            .iter()
            .map(|row| (row[0], row[1], row[11], row[13]))
            .collect();
        assert_eq!(
            summary,
            [
                ("0", "app.macros", "5", ""),
                ("1", "app.main", "1", "app.macros")
            ],
            "--jobs {jobs}: {trace}"
        );
        // Each unit's name, demander and depth, whichever thread analyzed
        // it, and the macro calls and nodes it made itself.
        let units = rows("unit");
        let edges: Vec<_> = units
            .iter()
            .map(|row| (row[2], row[12], row[13], row[14], row[9], row[10]))
            .collect();
        assert_eq!(
            edges,
            [
                ("app.macros/inner", "unit", "1", "1", "1", "11"),
                ("app.macros/outer", "top-level", "0", "0", "2", "13"),
                ("app.macros/bumped", "drain", "0", "0", "1", "1"),
                ("app.macros/native", "drain", "0", "0", "1", "6"),
                ("app.macros/plain", "drain", "0", "0", "0", "0"),
            ],
            "--jobs {jobs}: {trace}"
        );
        let slots: u32 = jobs.parse().unwrap();
        for row in &units {
            let thread: u32 = row[15].parse().unwrap();
            assert!(thread < slots, "--jobs {jobs}: {trace}");
        }
        let unit = |name: &str| units.iter().find(|row| row[2] == name).unwrap();
        // A native macro is a macro call, though not a host entry.
        assert_eq!(unit("app.macros/native")[9], "1");
        assert_eq!(unit("app.macros/plain")[9], "0");
        // The first evaluation of each root, with its demander: `bump` at
        // the top level evaluates `outer`, whose analysis expands `twice`,
        // which evaluates `inner`.
        let ids = |name: &str| unit(name)[0].to_owned();
        let executions: Vec<_> = rows("execute")
            .iter()
            .map(|row| row.iter().map(|cell| cell.to_string()).collect::<Vec<_>>())
            .collect();
        if jobs == "1" {
            assert_eq!(
                executions,
                [
                    [
                        ids("app.macros/outer"),
                        "top-level".into(),
                        "0".into(),
                        "0".into()
                    ],
                    [
                        ids("app.macros/inner"),
                        "unit".into(),
                        ids("app.macros/outer"),
                        "0".into()
                    ],
                ]
            );
            assert_eq!(value("trace.executions"), 2.0);
            serial_executions = executions;
        } else {
            // A worker's isolate evaluates a prepared root the first time
            // a unit it analyzes reads it, as the coordinator's does.
            let (serial, isolates): (Vec<_>, Vec<_>) = executions
                .into_iter()
                .partition(|row| serial_executions.contains(row));
            assert_eq!(serial, serial_executions, "--jobs {jobs}: {trace}");
            assert!(isolates.iter().all(|row| row[3] == "1"), "{trace}");
        }
        // Every root a force touches, with the frame it was read in, once
        // per pair: the first evaluations again, and the reads of `outer`
        // once it is ready, by `bumped`'s expansion of `bump` and by
        // `app.main`'s top level. `inner`'s read is recorded first: its
        // frame's entry ended first. A unit kept on the coordinator records
        // its rows at its namespace's dispatch, before `app.main`'s top level,
        // and a worker's unit where it is charged, at the drain point after it
        // (light-cljs-391).
        let reads: Vec<_> = rows("read")
            .iter()
            .map(|row| row.iter().map(|cell| cell.to_string()).collect::<Vec<_>>())
            .collect();
        let read =
            |unit: &str, kind: &str, demander: String| vec![ids(unit), kind.to_owned(), demander];
        let bumped = read("app.macros/outer", "unit", ids("app.macros/bumped"));
        let main = read("app.macros/outer", "top-level", "1".into());
        let (third, fourth) = if jobs == "1" {
            (bumped, main)
        } else {
            (main, bumped)
        };
        assert_eq!(
            reads,
            [
                read("app.macros/inner", "unit", ids("app.macros/outer")),
                read("app.macros/outer", "top-level", "0".into()),
                third,
                fourth,
            ],
            "--jobs {jobs}: {trace}"
        );
        assert_eq!(value("trace.reads"), 4.0);
        assert_eq!(value("trace.reads.cross-namespace"), 1.0);
        // `outer` waited for `inner`, which it demanded.
        assert_eq!(unit("app.macros/outer")[8], unit("app.macros/inner")[5]);
        // Positions are the forms' lines.
        assert_eq!(unit("app.macros/plain")[3], "9");
        // V8 enters the host only for units that run a JavaScript macro.
        let host: Vec<_> = units.iter().map(|row| (row[2], row[11])).collect();
        assert_eq!(
            host,
            [
                ("app.macros/inner", "0"),
                ("app.macros/outer", "1"),
                ("app.macros/bumped", "1"),
                ("app.macros/native", "0"),
                ("app.macros/plain", "0"),
            ],
            "--jobs {jobs}: {trace}"
        );
        assert_eq!(value("trace.units.host"), 2.0);
        assert_eq!(value("trace.units.without-macro-calls"), 1.0);
        assert!(value("trace.engine-ms") > 0.0, "{stderr}");
        assert!(value("trace.engine.entries") > 0.0, "{stderr}");
        // The units that run a macro and the top levels that expand
        // `bump` spend engine time, each part of the whole.
        let parts = value("trace.top-level.engine-ms") + value("trace.unit.engine-ms");
        assert!(value("trace.unit.engine-ms") > 0.0, "{stderr}");
        assert!(value("trace.top-level.engine-ms") > 0.0, "{stderr}");
        // Each is printed rounded to 0.1 ms, so the parts' sum can exceed
        // the printed whole by up to 0.15.
        assert!(parts <= value("trace.engine-ms") + 0.16, "{stderr}");
    }
    // `--stats-file` needs a path, and a namespace compilation.
    let output = light_cljs(&["debug", "compile", "-e", "1", "--stats-file"]);
    assert!(!output.status.success());
    let output = light_cljs(&["debug", "compile", "--stats-file", "x.tsv", "-e", "1"]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("--stats reports a namespace compilation")
    );
}

/// The read edges of `--stats-file` cover roots whose JavaScript was
/// prepared before their first evaluation and record bundles, such as a
/// record's, when a macro forces them; each (demander, unit) pair once.
#[test]
fn stats_file_traces_prepared_and_bundle_root_reads() {
    let sources = TempDir::new("cli-stats-file-reads");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    write(
        "shapes.cljs",
        "(ns app.shapes)
         (defprotocol Area (area [s]))
         (defrecord Square [n] Area (area [_] (* n n)))
         (defn square [n] (->Square n))
         (defmacro square-area [n] (area (square n)))",
    );
    // `DRAIN_LAG` namespaces between them put app.main's top level after
    // app.shapes's drain point, which prepares its units (light-cljs-391).
    let mut fillers = String::new();
    for k in 0..light_cljs::analyzer::DRAIN_LAG {
        write(&format!("f{k}.cljs"), &format!("(ns app.f{k}) (def v {k})"));
        fillers.push_str(&format!(" [app.f{k}]"));
    }
    let main = (light_cljs::analyzer::DRAIN_LAG + 1).to_string();
    let main = main.as_str();
    write(
        "main.cljs",
        &format!(
            "(ns app.main (:require [app.shapes :refer [square-area]]{fillers}))
         (js/console.log (square-area 3) (square-area 4))
         (def later (square-area 5))
         (js/console.log later)"
        ),
    );
    let root = sources.path().to_str().unwrap();
    let file = sources.join("trace.tsv");
    let output = light_cljs(&[
        "compile",
        "--entry",
        "app.main",
        "--source-paths",
        root,
        "--stats-file",
        file.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let trace = std::fs::read_to_string(&file).unwrap();
    let rows = |kind: &str| {
        trace
            .lines()
            .filter_map(|line| {
                let (row, rest) = line.split_once('\t')?;
                (row == kind).then(|| rest.split('\t').map(str::to_owned).collect::<Vec<_>>())
            })
            .collect::<Vec<_>>()
    };
    // The protocol's and the record's declarations are bundles; `square` is
    // a plain root. All three were drained and prepared in app.shapes.
    let units = rows("unit");
    let id = |name: &str| {
        units
            .iter()
            .find(|row| row[2] == name)
            .unwrap_or_else(|| panic!("{name} in {trace}"))[0]
            .clone()
    };
    let (protocol, record, square, later) = (
        id("declaration#0"),
        id("declaration#1"),
        id("app.shapes/square"),
        id("app.main/later"),
    );
    // app.main's top level evaluates each for the first time, from
    // prepared JavaScript.
    let mut executions = rows("execute");
    executions.sort();
    let mut expected: Vec<_> = [&protocol, &record, &square]
        .into_iter()
        .map(|unit| vec![unit.clone(), "top-level".into(), main.into(), "1".into()])
        .collect();
    expected.sort();
    assert_eq!(executions, expected, "{trace}");
    // Its two expansions read each once, and `later`'s expansion reads the
    // three ready ones again: `square`, the record's constructor it calls
    // and the protocol `area` dispatches on.
    let row = |unit: &String, kind: &str, demander: &str| {
        vec![unit.clone(), kind.to_owned(), demander.to_owned()]
    };
    let mut expected = vec![
        row(&protocol, "top-level", main),
        row(&square, "top-level", main),
        row(&record, "top-level", main),
    ];
    // The later unit observes the already prepared roots too.
    expected.extend([
        row(&protocol, "unit", &later),
        row(&square, "unit", &later),
        row(&record, "unit", &later),
    ]);
    assert_eq!(rows("read"), expected, "{trace}");
}

/// The schedule models that read these traces pass their own Babashka tests
/// (benchmarks/concurrency/dag_test.bb): Option U's root edges on a
/// synthetic trace, and unchanged output on the retained probe run. Skipped
/// when `bb` is not on PATH.
#[test]
fn dag_model_tests_pass() {
    let Ok(probe) = Command::new("bb").arg("--version").output() else {
        eprintln!("bb unavailable; skipping benchmarks/concurrency/dag_test.bb");
        return;
    };
    if !probe.status.success() {
        eprintln!("bb unavailable; skipping benchmarks/concurrency/dag_test.bb");
        return;
    }
    let output = Command::new("bb")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("benchmarks/concurrency/dag_test.bb"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The browser playground (playground/crate) compiles the library for
/// wasm32 without V8, a cfg path no V8 build takes:
/// `bb playground/build.bb lint` checks it with warnings denied, so a change
/// that breaks only that build (light-cljs-396) fails here and not first in
/// the Pages deploy. Skipped when `bb` is not on PATH or the toolchain has no
/// wasm32-unknown-unknown target (playground/README.md says how to add one).
#[test]
fn playground_crate_checks_for_wasm32() {
    let skip = |why: &str| eprintln!("{why}; skipping bb playground/build.bb lint");
    match Command::new("bb").arg("--version").output() {
        Ok(probe) if probe.status.success() => {}
        _ => return skip("bb unavailable"),
    }
    let output = Command::new("bb")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("playground/build.bb"))
        .arg("lint")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() && stderr.contains("target may not be installed") {
        return skip("no wasm32-unknown-unknown target");
    }
    assert!(
        output.status.success(),
        "{}{stderr}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// The zero-build browser script runner (`scripter/crate`) also compiles the library
/// for wasm32 without a native engine (`bb scripter/build.bb lint`).
#[test]
fn scripter_crate_checks_for_wasm32() {
    let skip = |why: &str| eprintln!("{why}; skipping bb scripter/build.bb lint");
    match Command::new("bb").arg("--version").output() {
        Ok(probe) if probe.status.success() => {}
        _ => return skip("bb unavailable"),
    }
    let output = Command::new("bb")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripter/build.bb"))
        .arg("lint")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() && stderr.contains("target may not be installed") {
        return skip("no wasm32-unknown-unknown target");
    }
    assert!(
        output.status.success(),
        "{}{stderr}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// `LIGHT_CLJS_CAPTURE_ARTIFACTS=encode` encodes and decodes every captured
/// artifact and reports the sizes with `--stats`; the output is unchanged.
#[test]
fn codec_measurement_reports_sizes_without_changing_output() {
    let sources = TempDir::new("cli-codec");
    std::fs::create_dir(sources.join("app")).unwrap();
    let write =
        |name: &str, text: &str| std::fs::write(sources.join("app").join(name), text).unwrap();
    write(
        "macros.cljs",
        "(ns app.macros) (defn helper [x] (list 'inc x)) (defmacro bump [x] (helper x))",
    );
    write(
        "main.cljs",
        "(ns app.main (:require [app.macros :refer [bump]])) (js/console.log (bump 41))",
    );
    let root = sources.path().to_str().unwrap();
    let args = ["compile", "--entry", "app.main", "--source-paths", root];
    let plain = light_cljs(&args);
    assert!(plain.status.success());
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("LIGHT_CLJS_CAPTURE_ARTIFACTS", "encode")
        .args(uncached(&args))
        .arg("--stats")
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    assert_eq!(output.stdout, plain.stdout);
    let (counters, _) = parse_stats(&stderr);
    let value = |key: &str| {
        counters
            .iter()
            .find(|(name, _)| name == key)
            .unwrap_or_else(|| panic!("{key} in {stderr}"))
            .1
    };
    assert_eq!(value("cache.capture.namespaces"), 2.0);
    assert_eq!(value("cache.codec.artifacts"), 2.0);
    assert_eq!(value("cache.codec.failed"), 0.0);
    let sections: f64 = [
        "strings",
        "declarations",
        "ir",
        "units",
        "diagnostics",
        "names",
    ]
    .iter()
    .map(|section| {
        let bytes = value(&format!("cache.codec.section.{section}"));
        assert!(bytes > 0.0, "{section}");
        bytes
    })
    .sum();
    let total = value("cache.codec.bytes");
    // The rest is the two headers and manifests.
    assert!(sections < total && total - sections < 2000.0, "{stderr}");
    assert!(value("cache.codec.largest") <= total);
    assert!(value("cache.codec.largest") * 2.0 >= total);
    let source = std::fs::metadata(sources.join("app/macros.cljs"))
        .unwrap()
        .len()
        + std::fs::metadata(sources.join("app/main.cljs"))
            .unwrap()
            .len();
    assert_eq!(value("cache.codec.source-bytes"), source as f64);
    assert!(value("cache.codec.ir-depth") > 1.0);
    assert!(value("cache.encode-ms") >= 0.0 && value("cache.decode-ms") >= 0.0);
    // Every namespace is keyed, and nothing changed after it was read.
    assert_eq!(value("cache.keys.namespaces"), 2.0);
    assert_eq!(value("cache.keys.changed"), 0.0);
    assert_eq!(value("cache.keys.source-bytes"), source as f64);
    assert!(value("cache.keys-ms") >= 0.0 && value("cache.revalidate-ms") >= 0.0);
}

#[cfg(light_native)]
#[test]
fn jobs_reuses_fully_cached_artifacts_from_a_build_with_a_large_macro() {
    let sources = TempDir::new("cli-cached-large-macro");
    std::fs::write(
        sources.join("main.cljs"),
        "(ns main)
         (defmacro allocate [] (.-byteLength (js/ArrayBuffer. (* 100 1024 1024))))
         (js/console.log (allocate))",
    )
    .unwrap();
    let cache = sources.join("cache");
    let args = [
        "compile",
        "--entry",
        "main",
        "--source-paths",
        sources.path().to_str().unwrap(),
        "--cache-dir",
        cache.to_str().unwrap(),
        "--macro-memory-limit",
        "201326592", // 192 MiB, three 64 MiB shares if the pool starts.
        "--stats",
        "--jobs",
    ];
    let compile = |jobs| {
        let output = light_cljs(&[args.as_slice(), &[jobs]].concat());
        let stats = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{stats}");
        (output.stdout, stats)
    };
    let (serial, cold_stats) = compile("1");
    assert!(
        cold_stats.lines().any(|line| line == "macro-calls 2"),
        "{cold_stats}"
    );
    let (warm, warm_stats) = compile("3");
    assert_eq!(warm, serial);
    for counter in ["cache.install.namespaces 1", "macro-calls 0"] {
        assert!(
            warm_stats.lines().any(|line| line == counter),
            "{warm_stats}"
        );
    }
    assert!(
        !warm_stats
            .lines()
            .any(|line| line.starts_with("pool.workers ")),
        "{warm_stats}"
    );
}

#[test]
fn jobs_counts_work_slots_without_changing_output() {
    let root = "examples/namespaces";
    let entry = ["compile", "--entry", "demo.main", "--source-paths", root];
    let serial = compiled(&entry);
    for jobs in ["1", "4"] {
        // Before or after the namespace options, and with a cache.
        assert_eq!(
            compiled(&[&["compile", "--jobs", jobs], &entry[1..]].concat()),
            serial
        );
        assert_eq!(compiled(&[&entry[..], &["--jobs", jobs]].concat()), serial);
        let cache = TempDir::new("cli-jobs-cache");
        let dir = cache.path().to_str().unwrap();
        let cached = [&entry[..], &["--jobs", jobs, "--cache-dir", dir]].concat();
        assert_eq!(compiled(&cached), serial);
    }
    // A memory limit whose isolate shares are not page aligned.
    let limited = [
        &entry[..],
        &["--jobs", "8", "--macro-memory-limit", "4000000000"],
    ]
    .concat();
    assert_eq!(compiled(&limited), serial);
    // A single source has one namespace; the flag is accepted there too.
    assert_eq!(
        compiled(&["debug", "compile", "--jobs", "8", "-e", "(+ 1 2)"]),
        compiled(&["debug", "compile", "-e", "(+ 1 2)"])
    );
    for (args, message) in [
        (
            &["debug", "compile", "--jobs", "0", "-e", "1"][..],
            "--jobs requires a positive integer, got 0",
        ),
        (
            &["debug", "compile", "-e", "1", "--jobs", "many"][..],
            "--jobs requires a positive integer, got many",
        ),
        (
            &["debug", "compile", "-e", "1", "--jobs"][..],
            "--jobs requires a number",
        ),
        (
            &["debug", "parse", "--jobs", "2", "-e", "1"][..],
            "--jobs requires debug compile",
        ),
    ] {
        let output = light_cljs(args);
        assert!(!output.status.success(), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(message), "{args:?}: {stderr}");
    }
}

// Counts per-worker engine isolates.
#[cfg(light_native)]
/// With `--jobs N`, units are analyzed in persistent worker isolates, and
/// the program is the one a fresh isolate per unit gives, the correctness
/// reference (docs/compiler-concurrency.md, "As built (light-cljs-339)").
/// The counter fixture prints `1 1` with several jobs, the documented
/// undeclared behavior ("Semantics and determinism"), and `1 2`, the one-job
/// program, with `--cache-blocker macros`, whose consumers keep their units
/// on the main isolate (light-cljs-340).
#[test]
fn worker_isolates_match_a_fresh_isolate_per_unit() {
    let root = TempDir::new("cljs-cli-worker-isolates");
    std::fs::write(
        root.join("macros.cljs"),
        "(ns macros) (def counter (atom 0)) (defn helper [x] (list 'inc x)) \
         (defmacro next-value [] (swap! counter inc)) (defmacro twice [x] (helper (helper x)))",
    )
    .unwrap();
    std::fs::write(
        root.join("dep.cljs"),
        "(ns dep (:require [macros :refer [next-value twice]])) (def value (next-value)) \
         (defn f [n] (when (pos? n) (twice n))) (def g (vec (for [i (range 3)] (twice i))))",
    )
    .unwrap();
    std::fs::write(
        root.join("main.cljs"),
        "(ns main (:require [dep :as d] [macros :refer [next-value]])) \
         (js/console.log d/value (next-value) (d/f 1) (pr-str d/g))",
    )
    .unwrap();
    let root_arg = root.to_str().unwrap();
    // A worker isolate, which the default memory limit does not give
    // (light-cljs-437).
    let entry = [
        "compile",
        "--entry",
        "main",
        "--source-paths",
        root_arg,
        "--macro-memory-limit",
        ONE_WORKER_ENGINE,
    ];
    let run = |jobs: &[&str], env: &[(&str, &str)]| {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(uncached(&[&entry[..], &["--jobs"], jobs].concat()))
            .envs(env.iter().copied())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{jobs:?} {env:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    let node = |js: &str| {
        let output = node::eval(js).unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    let serial = run(&["1"], &[]);
    assert_eq!(node(&serial), "1 2 3 [2 3 4]\n");
    let several = "1 1 3 [2 3 4]\n";
    for jobs in ["2", "4", "8"] {
        let persistent = run(&[jobs], &[]);
        assert_eq!(node(&persistent), several, "{jobs} jobs");
        let fresh = run(&[jobs], &[("LIGHT_CLJS_FRESH_UNIT_ISOLATES", "1")]);
        assert_eq!(fresh, persistent, "{jobs} jobs");
        let blocked = run(&[jobs, "--cache-blocker", "macros"], &[]);
        assert_eq!(blocked, serial, "{jobs} jobs");
    }
}

/// With `--jobs N --stats`, the report says what the unit pool's scheduler
/// did (light-cljs-343): its workers, how long it ran and their
/// utilization, the jobs it started and how (claims, steals, local runs),
/// its parks, its peak queue depth and how often its lock and the unit
/// catalog's were found held.
#[test]
fn jobs_stats_report_the_unit_pool_scheduler() {
    let root = TempDir::new("cljs-cli-pool-stats");
    std::fs::write(
        root.join("macros.cljs"),
        "(ns macros) (defn helper [x] (list 'inc x)) (defmacro twice [x] (helper (helper x)))",
    )
    .unwrap();
    let mut body = String::from("(ns main (:require [macros :refer [twice]]))\n");
    for k in 0..24 {
        body.push_str(&format!("(defn f{k} [n] (when (pos? n) (twice n)))\n"));
    }
    body.push_str("(js/console.log (twice (f3 1)))\n");
    std::fs::write(root.join("main.cljs"), body).unwrap();
    let root_arg = root.to_str().unwrap();
    let entry = ["compile", "--entry", "main", "--source-paths", root_arg];
    let limit = ["--macro-memory-limit", "268435456", "--stats"];
    let output = light_cljs(&[&entry[..], &["--jobs", "4"], &limit[..]].concat());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    let stat = |key: &str| -> f64 {
        let prefix = format!("{key} ");
        let line = stderr.lines().find(|line| line.starts_with(&prefix));
        let line = line.unwrap_or_else(|| panic!("no {key} in {stderr}"));
        line[prefix.len()..].parse().unwrap()
    };
    assert_eq!(stat("pool.workers"), 3.0, "{stderr}");
    assert!(stat("time.pool-ms") > 0.0, "{stderr}");
    assert!((0.0..=1.0).contains(&stat("pool.utilization")), "{stderr}");
    let jobs = stat("pool.jobs");
    let units = stat("deferred-units.pooled");
    assert_eq!(jobs, units, "{stderr}");
    assert!(units >= 24.0, "{stderr}");
    assert!(stat("pool.claims") >= 1.0, "{stderr}");
    let taken = stat("pool.claimed") + stat("pool.stolen") + stat("pool.jobs.local");
    // Account for units taken from the workers' queues.
    assert!(taken >= units, "{stderr}");
    assert!(stat("pool.peak-admitted") >= 1.0, "{stderr}");
    let (wait, longest) = (
        stat("time.pool.queue-wait-ms"),
        stat("time.pool.queue-wait.max-ms"),
    );
    assert!(wait >= longest && longest > 0.0, "{stderr}");
    // The parse queue's pool parsed both sources. The contention counters'
    // increments are tested where the locks are (scheduler and session).
    assert_eq!(stat("parse-pool.jobs"), 2.0, "{stderr}");
    assert!(stat("parse-pool.peak-admitted") >= 1.0, "{stderr}");
    for key in [
        "pool.steals",
        "pool.parks",
        "pool.peak-backlog",
        "pool.lock-contended",
        "catalog.lock-contended",
        "parse-pool.steals",
        "parse-pool.parks",
        "parse-pool.peak-backlog",
        "time.parse-pool.queue-wait-ms",
        "time.parse-pool.queue-wait.max-ms",
        "parse-pool.lock-contended",
    ] {
        assert!(stat(key) >= 0.0, "{key}: {stderr}");
    }
    // One job: no pool, so no pool lines.
    let serial = light_cljs(&[&entry[..], &limit[..]].concat());
    let stderr = String::from_utf8(serial.stderr).unwrap();
    assert!(serial.status.success(), "{stderr}");
    assert!(!stderr.contains("pool."), "{stderr}");
}

/// Flag-defined builds (`compile --entry`, `watch --entry`), `-e` with
/// explicit `--source-paths`, `cljs-repl --connect`,
/// and `debug` commands never read `light-cljs.edn`
/// (docs/build-configuration.md, principle 23): from a directory holding one
/// that would fail to validate, they print, exit and write byte for byte what
/// they do from a directory without it, including `debug lex` and
/// `debug compile` on files named after build subcommands (`./compile`,
/// `./watch`, `./release`, `./cljs-repl`).
#[test]
fn flag_and_debug_commands_never_read_the_configuration_file() {
    use std::io::{BufRead, BufReader};

    let base = TempDir::new("cli-config-ground-rule");
    let features = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/features/app");
    let dirs = [base.join("with"), base.join("without")];
    for dir in &dirs {
        std::fs::create_dir_all(dir.join("app")).unwrap();
        for entry in std::fs::read_dir(&features).unwrap() {
            let entry = entry.unwrap();
            std::fs::copy(entry.path(), dir.join("app").join(entry.file_name())).unwrap();
        }
        std::fs::write(dir.join("compile"), "(+ 1 2)").unwrap();
        std::fs::write(dir.join("release"), "[:a]").unwrap();
        std::fs::write(dir.join("watch"), "#{:w}").unwrap();
        std::fs::write(dir.join("cljs-repl"), "(:r)").unwrap();
    }
    std::fs::write(
        dirs[0].join("light-cljs.edn"),
        "{:source-paths [\"app\"] :builds {:app {:target :browser}}} :extra",
    )
    .unwrap();

    // Every file under `dir` but light-cljs.edn, with a hash of its bytes;
    // of the cache store, only the index's names, which are the cache keys:
    // its records hold times, and its objects are named by artifacts that
    // quote each directory's own source paths. Its outputs are keyed by
    // those artifacts, so they count but their names and bytes do not.
    let files = |dir: &Path| {
        use std::hash::{Hash, Hasher};
        let store = Path::new(".light-cljs/cache/v1");
        let mut files = Vec::new();
        let mut pending = vec![dir.to_path_buf()];
        while let Some(next) = pending.pop() {
            for entry in std::fs::read_dir(&next).unwrap() {
                let path = entry.unwrap().path();
                let name = path.strip_prefix(dir).unwrap().to_path_buf();
                if path.is_dir() {
                    if name != store.join("objects") {
                        pending.push(path);
                    }
                } else if name.starts_with(store.join("index")) {
                    files.push((name, 0));
                } else if name.starts_with(store.join("outputs")) {
                    files.push((store.join("outputs/*"), 0));
                } else if name != Path::new("light-cljs.edn") {
                    let mut hash = std::hash::DefaultHasher::new();
                    std::fs::read(&path).unwrap().hash(&mut hash);
                    files.push((name, hash.finish()));
                }
            }
        }
        files.sort();
        files
    };
    let run = |dir: &Path, args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .current_dir(dir)
            .env_remove("LIGHT_CLJS")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        (output.status.code(), output.stdout, output.stderr)
    };
    let commands: [&[&str]; 13] = [
        &["compile", "--entry", "app.main", "--source-paths", "."],
        &[
            "compile",
            "--cache-retention",
            "1",
            "--entry",
            "app.main",
            "--source-paths",
            ".",
        ],
        &[
            "release",
            "--optimize",
            "advanced",
            "--no-elide-asserts",
            "--load-tests",
            "--entry",
            "app.main",
            "--source-paths",
            ".",
            "--out-dir",
            "out/release",
        ],
        &[
            "compile",
            "--entry",
            "app.main",
            "--source-paths",
            ".",
            "--out-dir",
            "out/dev",
            "--no-cache",
        ],
        &["compile", "--entry", "app.missing", "--source-paths", "."],
        &["--source-paths", ".", "-e", "(+ 1 2)"],
        // Port 1 refuses the connection.
        &["cljs-repl", "--connect", "127.0.0.1:1"],
        &[
            "watch",
            "--entry",
            "app.missing",
            "--source-paths",
            ".",
            "--out-dir",
            "out/watch",
        ],
        &["debug", "lex", "./compile"],
        &["debug", "lex", "./release"],
        &["debug", "lex", "./watch"],
        &["debug", "lex", "./cljs-repl"],
        &["debug", "compile", "./compile"],
    ];
    for args in commands {
        let [with, without] = [&dirs[0], &dirs[1]].map(|dir| run(dir, args));
        assert_eq!(with, without, "{args:?}");
        assert_eq!(files(&dirs[0]), files(&dirs[1]), "{args:?}");
    }
    let (status, stdout, _) = run(&dirs[0], &["debug", "lex", "./compile"]);
    assert_eq!(status, Some(0));
    assert_eq!(
        String::from_utf8(stdout).unwrap(),
        "OpenParen\t0..1\t\"(\"\nAtom\t1..2\t\"+\"\nAtom\t3..4\t\"1\"\nAtom\t5..6\t\"2\"\nCloseParen\t6..7\t\")\"\n"
    );
    assert!(dirs[0].join("out/release/chunks.json").is_file());
    assert!(dirs[0].join(".light-cljs/cache").is_dir());

    // The watch's startup: its status lines, but for the milliseconds, and
    // the dev build it writes.
    let startup = |dir: &Path| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(["watch", "--entry", "app.main", "--source-paths", "."])
            .args(["--out-dir", "out/watched", "--poll-ms", "20", "--no-cache"])
            .current_dir(dir)
            .env_remove("LIGHT_CLJS")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = Vec::new();
        for line in BufReader::new(child.stderr.take().unwrap()).lines() {
            let line = line.unwrap();
            let done = line.starts_with("light-cljs: built ");
            // `... in 281 ms; watching every 20 ms`
            lines.push(match line.rsplit_once(" in ") {
                Some((head, tail)) if done => {
                    format!("{head} in _{}", &tail[tail.find(" ms;").unwrap()..])
                }
                _ => line,
            });
            if done {
                break;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        lines
    };
    let [with, without] = [&dirs[0], &dirs[1]].map(|dir| startup(dir));
    assert_eq!(with, without);
    assert!(
        with.last()
            .unwrap()
            .starts_with("light-cljs: built app.main"),
        "{with:?}"
    );
    assert_eq!(files(&dirs[0]), files(&dirs[1]));

    // A first argument `compile` is now the command, which reads the file.
    let (status, _, stderr) = run(&dirs[0], &["compile"]);
    assert_eq!(status, Some(1));
    let stderr = String::from_utf8(stderr).unwrap();
    assert!(
        stderr.starts_with("light-cljs compile: ") && stderr.contains("light-cljs.edn:1:"),
        "{stderr}"
    );
}

/// `--cache-retention N` (light-cljs-409) bounds the artifacts the store
/// keeps per namespace after a build: three without it, as before, and N
/// with it. Five configurations of one program, each a new front-end key for
/// every namespace, leave three candidates per namespace without the flag,
/// so the first misses again, and five with `--cache-retention 5`, so it
/// hits. Output does not depend on the flag.
#[test]
fn cache_retention_keeps_n_artifacts_per_namespace() {
    let root = "examples/namespaces";
    let entry = ["compile", "--entry", "demo.main", "--source-paths", root];
    let namespaces = ["demo.main", "demo.math"];
    let configs = ["app/n=1", "app/n=2", "app/n=3", "app/n=4", "app/n=5"];
    let build = |dir: &str, config: &str, extra: &[&str]| {
        let args = [
            &entry[..],
            &["--cache-dir", dir, "--stats", "--config", config],
            extra,
        ]
        .concat();
        let output = light_cljs(&args);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{args:?}: {stderr}");
        let stat = |key: &str| {
            stderr
                .lines()
                .find_map(|line| {
                    line.strip_prefix(key)?
                        .strip_prefix(' ')?
                        .parse::<u64>()
                        .ok()
                })
                .unwrap_or_else(|| panic!("no {key} in {stderr}"))
        };
        (
            String::from_utf8(output.stdout).unwrap(),
            stat("cache.hits"),
            stat("cache.misses"),
        )
    };
    let candidates = |dir: &Path| {
        let store = light_cljs::artifact_store::Store::open(dir);
        namespaces.map(|namespace| store.candidates(namespace).len())
    };

    let plain = TempDir::new("cli-retention-default");
    let plain_dir = plain.to_str().unwrap();
    let mut outputs = Vec::new();
    for config in configs {
        let (js, hits, misses) = build(plain_dir, config, &[]);
        assert_eq!((hits, misses), (0, 2), "{config}");
        outputs.push(js);
    }
    assert_eq!(candidates(&plain), [3, 3]);
    let (js, hits, misses) = build(plain_dir, configs[0], &[]);
    assert_eq!(
        (hits, misses),
        (0, 2),
        "the first configuration was evicted"
    );
    assert_eq!(js, outputs[0]);

    let kept = TempDir::new("cli-retention-five");
    let kept_dir = kept.to_str().unwrap();
    for (config, expected) in configs.iter().zip(&outputs) {
        let (js, _, misses) = build(kept_dir, config, &["--cache-retention", "5"]);
        assert_eq!(misses, 2, "{config}");
        assert_eq!(&js, expected, "{config}");
    }
    assert_eq!(candidates(&kept), [5, 5]);
    let (js, hits, misses) = build(kept_dir, configs[0], &["--cache-retention", "5"]);
    assert_eq!((hits, misses), (2, 0));
    assert_eq!(js, outputs[0]);
    // A later build without the flag trims back to three.
    build(kept_dir, configs[1], &[]);
    assert_eq!(candidates(&kept), [3, 3]);
}

/// `--cache-retention`'s errors, exact, after `compile --entry` and `watch`.
#[test]
fn cache_retention_requires_a_positive_integer() {
    let out = TempDir::new("cli-retention-errors");
    let out = out.to_str().unwrap();
    let watch = [
        "watch",
        "--entry",
        "demo.main",
        "--source-paths",
        "examples/namespaces",
        "--out-dir",
        out,
    ];
    let watching = |extra: &[&'static str]| [&watch[..], extra].concat();
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (
            vec!["debug", "compile", "-e", "1", "--cache-retention"],
            "light-cljs: --cache-retention requires a number\n",
        ),
        (
            vec!["debug", "compile", "--cache-retention", "0", "-e", "1"],
            "light-cljs: --cache-retention requires a positive integer, got 0\n",
        ),
        (
            vec!["debug", "compile", "-e", "1", "--cache-retention", "many"],
            "light-cljs: --cache-retention requires a positive integer, got many\n",
        ),
        (
            vec!["debug", "compile", "-e", "1", "--cache-retention", "-1"],
            "light-cljs: --cache-retention requires a positive integer, got -1\n",
        ),
        (
            vec!["debug", "compile", "-e", "1", "--cache-retention", "2"],
            "light-cljs: --cache-retention bounds the cache of namespaces; it requires \
             --entry NAMESPACE\n",
        ),
        (
            vec!["debug", "parse", "--cache-retention", "2", "-e", "1"],
            "light-cljs: --cache-retention requires debug compile\n",
        ),
        (
            vec![
                "compile",
                "--entry",
                "demo.main",
                "--source-paths",
                "examples/namespaces",
                "--cache-retention",
                "0",
            ],
            "light-cljs compile: --cache-retention requires a positive integer, got 0\n",
        ),
        (
            watching(&["--cache-retention"]),
            "light-cljs watch: --cache-retention requires a number\n",
        ),
        (
            watching(&["--cache-retention", "0"]),
            "light-cljs watch: --cache-retention requires a positive integer, got 0\n",
        ),
        (
            watching(&["--cache-retention", "three"]),
            "light-cljs watch: --cache-retention requires a positive integer, got three\n",
        ),
    ];
    for (args, message) in cases {
        let output = light_cljs(&args);
        assert!(!output.status.success(), "{args:?}");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            message,
            "{args:?}"
        );
        assert!(output.stdout.is_empty(), "{args:?}");
    }
}

/// `light-cljs test ARGS` run in `dir`: its success, stdout and stderr.
fn test_command(dir: &Path, args: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(dir)
        .arg("test")
        .args(args)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

fn write_source(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn project_cli(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn init_creates_a_runnable_project_and_preserves_edits() {
    let dir = TempDir::new("init");
    let init = project_cli(&dir, &["init"]);
    assert!(init.status.success(), "{init:?}");
    assert!(String::from_utf8_lossy(&init.stdout).contains("light-cljs watch app"));
    let run = project_cli(&dir, &["-m", "hello.core/init"]);
    assert!(run.status.success(), "{run:?}");
    assert_eq!(run.stdout, b"Hello, world!\n");
    let compile = project_cli(&dir, &["compile", "app"]);
    assert!(compile.status.success(), "{compile:?}");
    assert!(dir.join("out/dev/hello.core.js").is_file());

    write_source(&dir, "light-cljs.edn", "; custom config");
    std::fs::remove_file(dir.join("src/hello/core.cljs")).unwrap();
    assert!(project_cli(&dir, &["init"]).status.success());
    assert_eq!(
        std::fs::read_to_string(dir.join("light-cljs.edn")).unwrap(),
        "; custom config"
    );
    assert!(!dir.join("src/hello/core.cljs").exists());
}

#[test]
fn init_keeps_an_existing_source_and_adds_only_the_config() {
    let dir = TempDir::new("init-source");
    let source = "src/hello/core.cljs";
    let program = "(ns hello.core) (defn init [] (js/console.log \"existing\"))";
    write_source(&dir, source, program);
    assert!(project_cli(&dir, &["init"]).status.success());
    assert_eq!(std::fs::read_to_string(dir.join(source)).unwrap(), program);
    let run = project_cli(&dir, &["-m", "hello.core/init"]);
    assert!(run.status.success(), "{run:?}");
    assert_eq!(run.stdout, b"existing\n");
}

#[test]
fn init_help_invalid_arguments_and_blocked_source_do_not_create_a_project() {
    let dir = TempDir::new("init-args");
    for flag in ["-h", "--help"] {
        let help = project_cli(&dir, &["init", flag]);
        assert!(help.status.success());
        assert!(String::from_utf8_lossy(&help.stdout).contains("light-cljs.edn"));
    }
    assert!(!project_cli(&dir, &["init", "--force"]).status.success());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);

    write_source(&dir, "src", "unrelated file");
    let blocked = project_cli(&dir, &["init"]);
    assert!(!blocked.status.success());
    assert!(String::from_utf8_lossy(&blocked.stderr).contains("src/hello/core.cljs"));
    assert!(!dir.join("light-cljs.edn").exists());
    assert_eq!(
        std::fs::read_to_string(dir.join("src")).unwrap(),
        "unrelated file"
    );
}

/// A passing suite: synchronous, `async` and `^:async` tests in two test
/// namespaces, one `.cljc`, a helper namespace the tests require, and an
/// application namespace that is no test namespace and must not load.
fn passing_suite(root: &Path) {
    write_source(
        root,
        "app/math.cljs",
        "(ns app.math) (defn add [a b] (+ a b))",
    );
    write_source(
        root,
        "app/main.cljs",
        "(ns app.main) (throw (js/Error. \"the application must not load\"))",
    );
    // A hyphenated file name no require resolves is not discovered.
    write_source(
        root,
        "app/stray-test.cljs",
        "(ns app.stray-test) (throw (js/Error. \"never loaded\"))",
    );
    write_source(
        root,
        "app/math_test.cljs",
        r#"(ns app.math-test
  (:require [cljs.test :refer [deftest is testing async]]
            [app.math :as math]))

(println "loading app.math-test")

(deftest adds
  (testing "two numbers"
    (is (= 4 (math/add 2 2)))))

(deftest continued
  (async done
    (.then (js/Promise.resolve 5)
           (fn [v] (is (= 5 v)) (done)))))

(deftest ^:async awaited
  (let [v (await (js/Promise.resolve 3))]
    (is (= 3 (math/add v 0)))))
"#,
    );
    write_source(
        root,
        "app/util_test.cljc",
        "(ns app.util-test (:require [clojure.test :refer [deftest is]])) (deftest strs (is (= \"ab\" (str \"a\" \"b\"))))",
    );
}

const PASSING_OUTPUT: &str = "loading app.math-test

Testing app.math-test

Testing app.util-test

Ran 4 tests containing 4 assertions.
0 failures, 0 errors.
";

#[test]
fn test_command_runs_passing_suites_with_async_tests_in_embedded_engine() {
    let dir = TempDir::new("test-command-pass");
    passing_suite(&dir.join("src"));
    let (ok, stdout, stderr) = test_command(&dir, &["--source-paths", "src"]);
    assert!(ok, "{stderr}");
    assert_eq!(stdout, PASSING_OUTPUT);
    assert_eq!(stderr, "");
    // The runner is generated under the cache root, beside the cache.
    let runner =
        std::fs::read_to_string(dir.join(".light-cljs/test-runner/light_cljs/test_runner.cljs"))
            .unwrap();
    assert!(
        runner.contains("(t/run-tests 'app.math-test 'app.util-test)"),
        "{runner}"
    );
    assert!(dir.join(".light-cljs/cache").is_dir());
}

#[test]
fn test_command_discovers_and_prefers_lcljs_test_namespaces() {
    let dir = TempDir::new("test-command-lcljs");
    let root = dir.join("src");
    write_source(
        &root,
        "app/only_lcljs_test.lcljs",
        "(ns app.only-lcljs-test (:require [cljs.test :refer [deftest is]])) \
         (deftest lcljs-branch (is (= :lcljs #?(:lcljs :lcljs :cljs :cljs))))",
    );
    // `.lcljs` wins over `.cljs` and is listed once in the generated runner.
    write_source(
        &root,
        "app/override_test.cljs",
        "(ns app.override-test (:require [cljs.test :refer [deftest is]])) \
         (deftest overridden (is (= 1 2)))",
    );
    write_source(
        &root,
        "app/override_test.lcljs",
        "(ns app.override-test (:require [cljs.test :refer [deftest is]])) \
         (deftest overridden (is (= 2 2)))",
    );
    let (ok, stdout, stderr) = test_command(&dir, &["--source-paths", "src", "--no-cache"]);
    assert!(ok, "{stderr}");
    assert_eq!(
        stdout,
        "\nTesting app.only-lcljs-test\n\nTesting app.override-test\n\n\
         Ran 2 tests containing 2 assertions.\n0 failures, 0 errors.\n"
    );
    assert_eq!(stderr, "");
    let runner =
        std::fs::read_to_string(dir.join(".light-cljs/test-runner/light_cljs/test_runner.cljs"))
            .unwrap();
    assert!(
        runner.contains("(t/run-tests 'app.only-lcljs-test 'app.override-test)"),
        "{runner}"
    );
}

#[test]
fn test_command_exits_nonzero_on_failures_errors_and_compile_errors() {
    let dir = TempDir::new("test-command-fail");
    let root = dir.join("src");
    passing_suite(&root);
    let run = || test_command(&dir, &["--source-paths", "src", "--no-cache"]);
    write_source(
        &root,
        "app/bad_test.cljs",
        "(ns app.bad-test (:require [cljs.test :refer [deftest is]])) (deftest wrong (is (= 1 2)))",
    );
    let (ok, stdout, stderr) = run();
    assert!(!ok);
    assert!(
        stdout.contains("FAIL in (wrong)") && stdout.contains("1 failures, 0 errors."),
        "{stdout}"
    );
    assert_eq!(stderr, "light-cljs: tests failed\n");

    // An exception in a test is an error of the run, synchronous or async.
    write_source(
        &root,
        "app/bad_test.cljs",
        r#"(ns app.bad-test (:require [cljs.test :refer [deftest is]]))
(deftest throws (throw (js/Error. "boom")))
(deftest ^:async rejects (await (js/Promise.reject (js/Error. "later"))))
"#,
    );
    let (ok, stdout, stderr) = run();
    assert!(!ok);
    assert!(
        stdout.contains("ERROR in (throws)")
            && stdout.contains("ERROR in (rejects)")
            && stdout.contains("0 failures, 2 errors."),
        "{stdout}"
    );
    assert_eq!(stderr, "light-cljs: tests failed\n");

    // An exception while a namespace loads ends the run.
    write_source(
        &root,
        "app/bad_test.cljs",
        "(ns app.bad-test) (throw (js/Error. \"at load\"))",
    );
    let (ok, _, stderr) = run();
    assert!(!ok);
    assert!(stderr.contains("at load"), "{stderr}");

    // So does a compile error, before anything runs.
    write_source(
        &root,
        "app/bad_test.cljs",
        "(ns app.bad-test) (undefined-thing)",
    );
    let (ok, stdout, stderr) = run();
    assert!(!ok);
    assert_eq!(stdout, "");
    assert!(stderr.contains("undefined-thing"), "{stderr}");
}

#[test]
fn test_command_selects_namespaces_by_name_and_ns_regexp() {
    let dir = TempDir::new("test-command-filter");
    passing_suite(&dir.join("src"));
    let named = |args: &[&str]| {
        let mut all = vec!["--source-paths", "src", "--no-cache"];
        all.extend_from_slice(args);
        test_command(&dir, &all)
    };
    let (ok, stdout, stderr) = named(&["app.util-test"]);
    assert!(ok, "{stderr}");
    assert_eq!(
        stdout,
        "\nTesting app.util-test\n\nRan 1 tests containing 1 assertions.\n0 failures, 0 errors.\n"
    );
    let (ok, stdout, stderr) = named(&["--ns-regexp", "math"]);
    assert!(ok, "{stderr}");
    assert!(
        stdout.contains("Testing app.math-test") && !stdout.contains("app.util-test"),
        "{stdout}"
    );
    // A namespace named that is not under a root, an invalid pattern, a
    // pattern that matches nothing and an output flag are errors that run
    // nothing.
    let (ok, stdout, stderr) = named(&["app.missing-test"]);
    assert!(!ok && stdout.is_empty());
    assert_eq!(
        stderr,
        "light-cljs: no namespace app.missing-test under the source roots src\n"
    );
    let (ok, _, stderr) = named(&["--ns-regexp", "("]);
    assert!(!ok);
    assert!(
        stderr.starts_with("light-cljs: --ns-regexp: invalid regular expression (: "),
        "{stderr}"
    );
    let (ok, _, stderr) = named(&["--ns-regexp", "-spec$"]);
    assert!(!ok);
    assert_eq!(
        stderr,
        "light-cljs: no test namespaces match -spec$ under the source roots src\n"
    );
    let (ok, _, stderr) = named(&["--optimize", "advanced"]);
    assert!(!ok);
    assert!(
        stderr.starts_with("light-cljs: --optimize is not a flag of test"),
        "{stderr}"
    );
}

#[test]
fn test_command_reads_source_paths_and_cache_root_from_light_cljs_edn() {
    let dir = TempDir::new("test-command-config");
    write_source(
        &dir,
        "light-cljs.edn",
        r#"{:source-paths ["src" "test"]
 :cache-root "build/cache-root"
 :builds {:app {:target :esm :output-dir "out" :modules {:main {:entries [app.math]}}}}}"#,
    );
    write_source(
        &dir.join("src"),
        "app/math.cljs",
        "(ns app.math) (defn add [a b] (+ a b))",
    );
    write_source(
        &dir.join("test"),
        "app/math_test.cljs",
        "(ns app.math-test (:require [cljs.test :refer [deftest is]] [app.math :as m])) (deftest adds (is (= 3 (m/add 1 2))))",
    );
    // From a subdirectory: the file is the nearest one above it.
    let (ok, stdout, stderr) = test_command(&dir.join("test/app"), &[]);
    assert!(ok, "{stderr}");
    assert_eq!(
        stdout,
        "\nTesting app.math-test\n\nRan 1 tests containing 1 assertions.\n0 failures, 0 errors.\n"
    );
    assert!(stderr.starts_with("light-cljs - config: "), "{stderr}");
    assert!(dir.join("build/cache-root/cache").is_dir());
    assert!(
        dir.join("build/cache-root/test-runner/light_cljs/test_runner.cljs")
            .is_file()
    );

    // Without a file or --source-paths, there are no roots to search.
    let bare = TempDir::new("test-command-bare");
    let (ok, _, stderr) = test_command(&bare, &[]);
    assert!(!ok);
    assert!(
        stderr.starts_with("light-cljs: test requires --source-paths DIR or a light-cljs.edn"),
        "{stderr}"
    );
}

#[test]
fn test_command_reruns_from_the_warm_compiler_cache() {
    let dir = TempDir::new("test-command-cache");
    let root = dir.join("src");
    passing_suite(&root);
    let run = || {
        let (ok, stdout, stderr) = test_command(&dir, &["--source-paths", "src", "--stats"]);
        assert!(ok, "{stderr}");
        let installed = stderr
            .lines()
            .find_map(|line| line.strip_prefix("cache.install.namespaces "))
            .unwrap_or_else(|| panic!("{stderr}"))
            .to_owned();
        (stdout, installed)
    };
    assert_eq!(run(), (PASSING_OUTPUT.to_owned(), "0".to_owned()));
    let (stdout, installed) = run();
    assert_eq!(stdout, PASSING_OUTPUT);
    assert_ne!(installed, "0");
    // A new test namespace is discovered, compiled and run on the warm cache.
    write_source(
        &root,
        "app/extra_test.cljs",
        "(ns app.extra-test (:require [cljs.test :refer [deftest is]])) (deftest extra (is true))",
    );
    let (stdout, installed) = run();
    assert_ne!(installed, "0");
    assert!(
        stdout.contains("Testing app.extra-test") && stdout.contains("Ran 5 tests"),
        "{stdout}"
    );
}

#[test]
fn test_command_reports_a_run_that_waits_on_a_timer() {
    let dir = TempDir::new("test-command-timer");
    let root = dir.join("src");
    let run = || test_command(&dir, &["--source-paths", "src", "--no-cache"]);
    write_source(
        &root,
        "app/timer_test.cljs",
        "(ns app.timer-test (:require [cljs.test :refer [deftest is async]])) (deftest waits (async done (js/setTimeout (fn [] (is true) (done)) 1)))",
    );
    // The embedded V8 heap has no timers: the ReferenceError thrown before `done`
    // is reported as an error in the test, and the run fails.
    let (ok, stdout, stderr) = run();
    assert!(!ok);
    assert!(stdout.contains("ERROR in (waits)"), "{stdout}");
    assert!(stdout.contains("setTimeout is not defined"), "{stdout}");
    assert!(stdout.contains("0 failures, 1 errors."), "{stdout}");
    assert!(stderr.contains("tests failed"), "{stderr}");
    // A test that awaits a promise that never settles does not finish.
    write_source(
        &root,
        "app/timer_test.cljs",
        "(ns app.timer-test (:require [cljs.test :refer [deftest is]])) (deftest ^:async waits (await (js/Promise. (fn [_ _]))) (is true))",
    );
    let (ok, _, stderr) = run();
    assert!(!ok);
    assert!(stderr.contains("the test run did not finish"), "{stderr}");
}

#[test]
fn old_source_root_flag_is_rejected() {
    let old_flag = concat!("--source", "-root");
    let test_out = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["test", old_flag, "src"])
        .output()
        .expect("run light-cljs test");
    assert!(!test_out.status.success());
    let stderr = String::from_utf8_lossy(&test_out.stderr);
    assert!(stderr.contains("is not a flag of test"), "{stderr}");

    let compile_out = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["compile", "--entry", "x", old_flag, "src"])
        .output()
        .expect("run light-cljs compile");
    assert!(!compile_out.status.success());
}

#[test]
fn debug_subcommand_and_removed_legacy_modes() {
    // Acceptance criterion 1: `debug compile -e '(+ 1 2)'` emits the compiled expression.
    let js = compiled(&["debug", "compile", "-e", "(+ 1 2)"]);
    let program = analyze("(+ 1 2)", &parse("(+ 1 2)").unwrap()).unwrap();
    assert_eq!(
        js,
        prepare_application(&program, ApplicationOptions::default()).emit_js()
    );
    let result = node::print(&js).unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, b"3\n");

    // `debug analyze --warnings` accepts --warnings as an ordinary flag.
    let warn_analyze = light_cljs(&["debug", "analyze", "--warnings", "-e", "unknown-var"]);
    assert!(
        warn_analyze.status.success(),
        "{}",
        String::from_utf8_lossy(&warn_analyze.stderr)
    );
    assert!(
        String::from_utf8_lossy(&warn_analyze.stderr).contains("undeclared-var"),
        "{}",
        String::from_utf8_lossy(&warn_analyze.stderr)
    );
    // `debug lex --warnings` rejects analysis-only flags.
    let bad_lex = light_cljs(&["debug", "lex", "--warnings", "-e", "1"]);
    assert!(!bad_lex.status.success());
    assert!(
        String::from_utf8_lossy(&bad_lex.stderr)
            .contains("--warnings requires debug analyze or debug compile")
    );

    // `debug --help` prints usage and exits 0.
    let help = light_cljs(&["debug", "--help"]);
    assert!(help.status.success());
    let help_text = String::from_utf8(help.stdout).unwrap();
    for sub in ["lex", "parse", "analyze", "compile"] {
        assert!(help_text.contains(sub), "{help_text}");
    }

    // Missing or unknown debug subcommand fails clearly.
    for args in [&["debug"][..], &["debug", "bogus"][..]] {
        let out = light_cljs(args);
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(
            err.contains("lex, parse, analyze, compile"),
            "{args:?}: {err}"
        );
    }

    // Bare FILE runs as a script (not lexed); no arguments fails listing subcommands.
    let dir = TempDir::new("debug-no-bare-lex");
    let file = dir.join("script.cljs");
    std::fs::write(&file, "(+ 1 2)\n").unwrap();
    #[cfg(light_native)]
    {
        let out = light_cljs(&[file.to_str().unwrap()]);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8(out.stdout).unwrap(), "3\n");
        // Files named after subcommands run as scripts via `./NAME`.
        for name in ["compile", "repl"] {
            std::fs::write(dir.join(name), "(+ 1 2)\n").unwrap();
            let out = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
                .current_dir(dir.path())
                .arg(format!("./{name}"))
                .stdin(Stdio::null())
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "./{name}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(String::from_utf8(out.stdout).unwrap(), "3\n", "./{name}");
        }
    }
    let no_args = light_cljs(&[]);
    assert!(!no_args.status.success());
    assert!(no_args.stdout.is_empty());
    let no_args_err = String::from_utf8(no_args.stderr).unwrap();
    for sub in [
        "compile",
        "watch",
        "release",
        "cljs-repl",
        "test",
        "repl",
        "debug",
    ] {
        assert!(no_args_err.contains(sub), "{no_args_err}");
    }

    // Removed mode flags report unknown flag errors.
    for args in [
        vec!["--parse", "-e", "(+ 1 2)"],
        vec!["--analyze", "-e", "(+ 1 2)"],
        vec!["--text", "(+ 1 2)"],
        vec!["--eval", "-e", "(+ 1 2)"],
        vec!["--repl"],
        vec!["--main", "app.main"],
        vec!["--compile", "--entry", "app.main", "--source-paths", "src"],
        vec!["--compile", "-e", "(+ 1 2)"],
        vec!["--compile", file.to_str().unwrap()],
        vec!["--compile", "-"],
        vec![
            "--watch",
            "--entry",
            "app.main",
            "--source-paths",
            "src",
            "--out-dir",
            "out",
        ],
    ] {
        let out = light_cljs(&args);
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains("unknown flag"), "{args:?}: {err}");
    }

    // Prefix warning/checked-array flags before a subcommand tell the user to put them after.
    for (args, expected) in [
        (
            &["--warnings", "debug", "compile", "-e", "1"][..],
            "--warnings belongs after `debug`, not before it",
        ),
        (
            &["--checked-arrays-warn", "release", "app"][..],
            "--checked-arrays-warn belongs after `release`, not before it",
        ),
    ] {
        let out = light_cljs(args);
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains(expected), "{args:?}: {err}");
    }

    // Two inputs to a `debug` subcommand are rejected.
    for args in [
        vec!["debug", "lex", "-e", "1", file.to_str().unwrap()],
        vec!["debug", "lex", file.to_str().unwrap(), "-"],
    ] {
        let out = light_cljs(&args);
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains("accepts at most one input"), "{args:?}: {err}");
    }

    // `debug compile -e -1` treats `-1` as the inline source, not a flag.
    let neg_js = compiled(&["debug", "compile", "-e", "-1"]);
    let neg_result = node::print(&neg_js).unwrap();
    assert!(neg_result.status.success());
    assert_eq!(neg_result.stdout, b"-1\n");
}

#[test]
fn help_presents_one_design_and_removed_flags_point_to_replacements() {
    let out = light_cljs(&["--help"]);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let help = String::from_utf8(out.stdout).unwrap();

    // Project setup precedes builds, flag-defined builds, running code and internal debug.
    let headings = [
        "Create a project in the current directory:",
        "Builds (light-cljs.edn):",
        "Builds defined by flags (reads no light-cljs.edn):",
        "Running code (embedded JavaScript engine):",
        "Internal pipeline tools (tests, compiler debugging):",
    ];
    let mut prev = 0;
    for heading in headings {
        let pos = help
            .find(heading)
            .unwrap_or_else(|| panic!("--help missing heading {heading:?}"));
        assert!(pos >= prev, "--help heading out of order: {heading:?}");
        prev = pos;
    }

    // No duplicate synopsis sections from sub-usages.
    for duplicate in [
        "Usage: light-cljs debug",
        "Running code in the embedded JavaScript engine:",
        "Watch:\n  light-cljs watch --entry",
    ] {
        assert!(
            !help.contains(duplicate),
            "--help unexpectedly repeats {duplicate:?}"
        );
    }

    // Each subcommand appears once in the top usage block.
    let synopsis = help.split("\n\nWith debug lex").next().unwrap();
    for line in [
        "    light-cljs init",
        "    light-cljs compile ID [ID ...] [FLAGS] [--print-config]",
        "    light-cljs watch ID [ID ...] [FLAGS] [--print-config]",
        "    light-cljs release ID [ID ...] [FLAGS] [--print-config]",
        "    light-cljs cljs-repl ID [--print-length N] [--print-level N]",
        "    light-cljs test [NAMESPACE ...] [--ns-regexp REGEX] [--source-paths DIR ...] [FLAGS]",
        "    light-cljs deps [ID] [--mode dev|release] [--source-paths DIR ...] [DEPS_FLAGS]",
        "    light-cljs compile --entry NAMESPACE --source-paths DIR [...] [--out-dir DIR] [FLAGS]",
        "    light-cljs release --entry NAMESPACE --source-paths DIR [...] [--out-dir DIR] [FLAGS]",
        "    light-cljs watch --entry NAMESPACE --source-paths DIR [...] --out-dir DIR [WATCH_FLAGS]",
        "    light-cljs cljs-repl [ID] --connect HOST:PORT [--print-length N] [--print-level N]",
        "    light-cljs [OPTIONS] -e EXPR [-e EXPR ...] [ARG ...]",
        "    light-cljs [OPTIONS] -m NAMESPACE[/FUNCTION] [ARG ...]",
        "    light-cljs [OPTIONS] FILE [ARG ...]",
        "    light-cljs [OPTIONS] - [ARG ...]",
        "    light-cljs repl [OPTIONS]",
        "    light-cljs debug lex|parse [FILE|-|-e EXPR]",
        "    light-cljs debug analyze|compile [FILE|-|-e EXPR] [FLAGS]",
    ] {
        assert_eq!(
            synopsis.matches(line).count(),
            1,
            "expected {line:?} once in synopsis"
        );
    }

    // Build and test subcommands accept --help/-h with or without an id, even with no light-cljs.edn.
    let empty_dir = TempDir::new("cli-subcommand-help");
    for sub in ["compile", "release", "watch", "cljs-repl", "test", "deps"] {
        for args in [
            vec![sub, "--help"],
            vec![sub, "-h"],
            vec![sub, "app", "--help"],
            vec![sub, "app", "-h"],
        ] {
            let sub_out = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
                .current_dir(empty_dir.path())
                .args(&args)
                .output()
                .expect("run light-cljs subcommand --help");
            assert!(
                sub_out.status.success(),
                "{args:?}: {}",
                String::from_utf8_lossy(&sub_out.stderr)
            );
            assert!(sub_out.stderr.is_empty(), "{args:?}");
            let sub_help = String::from_utf8(sub_out.stdout).unwrap();
            assert!(
                sub_help.contains(sub),
                "expected {sub:?} in help output for {args:?}, got:\n{sub_help}"
            );
        }
    }

    // Removed flags fail with a short single-line error naming their replacement.
    let old_source_root = concat!("--source", "-root");
    for (args, expected) in [
        (vec!["--eval", "-e", "1"], "use -e, -m or a FILE"),
        (vec!["--repl"], "use repl or cljs-repl --connect HOST:PORT"),
        (vec!["--text", "(+ 1 2)"], "use -e EXPR"),
        (vec!["--main", "app.main"], "use -m NAMESPACE[/FUNCTION]"),
        (
            vec!["--compile", "-e", "1"],
            "use compile, release or debug compile",
        ),
        (vec!["--watch", "--entry", "app.main"], "use watch"),
        (vec!["--parse", "-e", "1"], "use debug parse"),
        (vec!["--analyze", "-e", "1"], "use debug analyze"),
        (
            vec!["--reloadable", "--out-dir", "out"],
            "use compile --entry NAMESPACE --source-paths DIR --out-dir DIR",
        ),
        (
            vec![old_source_root, "src", "-e", "1"],
            "use --source-paths",
        ),
        (vec!["debug", "compile", "--text", "1"], "use -e EXPR"),
        (vec!["test", old_source_root, "src"], "use --source-paths"),
        (vec!["test", "--timeout-ms", "5"], "this limit was removed"),
        (
            vec!["compile", "--entry", "app.main", "--macro-timeout-ms", "5"],
            "this limit was removed",
        ),
        (
            vec!["release", "--entry", "app.main", "--macro-poll-budget", "5"],
            "this limit was removed",
        ),
        (
            vec!["watch", "--entry", "app.main", "--macro-nodes", "5"],
            "this limit was removed",
        ),
        (
            vec!["debug", "compile", "-e", "1", "--macro-expansions", "5"],
            "this limit was removed",
        ),
        (
            vec!["compile", "--entry", "app.main", old_source_root, "src"],
            "use --source-paths",
        ),
        (
            vec![
                "watch",
                "--entry",
                "app.main",
                old_source_root,
                "src",
                "--out-dir",
                "out",
            ],
            "use --source-paths",
        ),
    ] {
        let out = light_cljs(&args);
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert_eq!(
            err.lines().count(),
            1,
            "expected short single-line error for {args:?}, got:\n{err}"
        );
        assert!(
            err.contains(expected),
            "expected {expected:?} in stderr for {args:?}, got: {err:?}"
        );
    }

    // Removed-flag hint also applies on id-named builds from light-cljs.edn.
    let project_dir = TempDir::new("cli-id-build-removed-flag");
    std::fs::write(
        project_dir.join("light-cljs.edn"),
        "{:source-paths [\"src\"]\n :builds {:app {:target :esm\n                :output-dir \"out\"\n                :modules {:main {:entries [app.main]}}}}}\n",
    )
    .unwrap();
    let id_out = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(project_dir.path())
        .args(["compile", "app", old_source_root, "src"])
        .output()
        .expect("run light-cljs compile app with removed flag");
    assert!(!id_out.status.success());
    assert!(id_out.stdout.is_empty());
    let id_err = String::from_utf8(id_out.stderr).unwrap();
    assert_eq!(
        id_err.lines().count(),
        1,
        "expected short single-line error, got:\n{id_err}"
    );
    assert!(
        id_err.contains("use --source-paths"),
        "expected replacement hint in stderr, got: {id_err:?}"
    );
}
