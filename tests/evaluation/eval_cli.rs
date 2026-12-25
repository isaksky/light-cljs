//! Compiler-backed evaluator subprocesses deliberately have no Node/JVM/SCI on PATH.
use crate::temp_dir::TempDir;
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Output, Stdio},
};

fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
    command
        .env("PATH", "")
        .env_remove("NODE")
        .env_remove("JAVA_HOME");
    command
}
fn run(args: &[&str], input: &str) -> Output {
    let mut child = command()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
fn ok(output: Output, expected: &str) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
/// A temporary directory whose name is not ASCII.
struct Directory(TempDir);
impl Directory {
    fn new() -> Self {
        Self(TempDir::new("cli-λ"))
    }
    fn write(&self, path: &str, source: &str) -> PathBuf {
        let path = self.0.join(path);
        fs::write(&path, source).unwrap();
        path
    }
}

#[cfg(light_native)]
#[test]
fn eval_text_stdin_empty_and_unicode_need_only_the_embedded_binary() {
    ok(run(&["-e", "(let [λ 40] (+ λ 2))"], ""), "42\n");
    ok(run(&["-"], "(ns café) ::résultat"), ":café/résultat\n");
    ok(run(&["-"], "(+ 10 20)\n(+ 2 3)"), "5\n");
    ok(run(&["-"], ""), "nil\n");
    ok(run(&["-"], "; just a comment\n#_ :discarded"), "nil\n");
    ok(run(&["-e", "\"\\uD800\""], ""), "\"\\ud800\"\n");
}

#[cfg(light_native)]
#[test]
fn script_output_and_final_result_are_distinct() {
    let output = run(
        &[
            "-e",
            "(println \"hello\") (binding [*print-fn* *print-err-fn*] (print \"warning\")) 41 (+ 1 2)",
        ],
        "",
    );
    assert!(output.status.success());
    assert_eq!(output.stdout, b"hello\n3\n");
    assert_eq!(output.stderr, b"warning");
    // Adapt SCI io_test/with-out-str-test and with-in-str-test without wrappers.
    ok(
        run(
            &[
                "-e",
                "[(with-out-str (print \"hello\")) (with-in-str \"foo\" (read-line))]",
            ],
            "",
        ),
        "[\"hello\" \"foo\"]\n",
    );
}

#[cfg(light_native)]
#[test]
fn file_execution_handles_utf8_paths_file_binding_and_runtime_stdin() {
    let dir = Directory::new();
    let file = dir.write(
        "café.cljs",
        "(println (read-line)) (vector (= *file* (first (list *file*))) 42)",
    );
    ok(
        run(&[file.to_str().unwrap()], "héllo λ\n"),
        "héllo λ\n[true 42]\n",
    );
    let file = dir.write("file.cljs", "*file*");
    let output = command().arg(&file).output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{:?}\n", file.to_str().unwrap())
    );
    ok(
        run(&["-e", "(read-line)"], "compiled input\n"),
        "\"compiled input\"\n",
    );
    ok(run(&["-"], "(read-line)"), "nil\n");
}

#[cfg(light_native)]
#[test]
fn isolated_copy_loads_only_explicit_cljs_and_cljc_roots() {
    let dir = Directory::new();
    let binary = dir.0.join("light-cljs");
    fs::copy(env!("CARGO_BIN_EXE_light-cljs"), &binary).unwrap();
    dir.write("helper.cljc", "(ns helper) (def n #?(:clj 0 :cljs 40))");
    dir.write(
        "main.cljs",
        "(ns main (:require [helper :as h])) (println \"loaded\") (+ h/n 2)",
    );
    let output = Command::new(&binary)
        .env_clear()
        .env("PATH", "")
        .current_dir(&dir.0)
        .args(["--source-paths", ".", "main.cljs"])
        .output()
        .unwrap();
    ok(output, "loaded\n42\n");
    let output = Command::new(&binary)
        .env_clear()
        .current_dir(&dir.0)
        .args(["main.cljs"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no source provider for helper"));
    dir.write("helper.cljs", "(ns helper) (def m 9)");
    ok(
        run(
            &[
                "--source-paths",
                dir.0.to_str().unwrap(),
                "-e",
                "(require 'helper) [helper/n helper/m]",
            ],
            "",
        ),
        "[40 9]\n",
    );
}

#[cfg(light_native)]
#[test]
fn script_failures_keep_output_and_never_print_a_success_result() {
    for (source, expected) in [
        ("42\n[", "unexpected end of input"),
        ("42\n(do \"λ\" missing)", "unresolved symbol: missing"),
        ("42\n(throw (ex-info \"oops\" {:n 1}))", "oops"),
    ] {
        let output = run(&["-e", source], "");
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
    }
    let output = run(
        &["-e", "(println \"before\") 99 unknown (println \"after\")"],
        "",
    );
    assert!(!output.status.success());
    assert_eq!(output.stdout, b"before\n");
}

#[cfg(light_native)]
#[test]
fn runtime_and_rendering_limits_fail_without_partial_results() {
    for (args, expected) in [
        (vec!["--memory-limit", "1", "-e", "[1 2 3]"], "memory"),
        (vec!["--output-limit", "2", "-e", "[1 2 3]"], "output"),
        (
            vec!["--source-limit", "1", "-e", "[1 2 3]"],
            "source byte limit",
        ),
    ] {
        let output = run(&args, "");
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(expected),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    ok(
        run(&["--print-length", "3", "-e", "(range)"], ""),
        "(0 1 2 ...)\n",
    );
    ok(
        run(&["--print-level", "1", "-e", "[1 [2 3]]"], ""),
        "[1 #]\n",
    );
    let output = run(&["-e", "(lazy-seq (throw (ex-info \"render\" {})))"], "");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("render"));
}

#[cfg(light_native)]
#[test]
fn repl_retains_history_definitions_namespace_and_current_reader_context() {
    ok(
        run(
            &["repl"],
            "1\n2\n3\n[*1 *2 *3]\n(def n 40)\n(ns café)\n::x\n(clojure.core/+ cljs.user/n 2)\n[*1 *2]\n",
        ),
        "1\n2\n3\n[3 2 1]\n40\nnil\n:café/x\n42\n[42 :café/x]\n",
    );
    ok(
        run(&["repl"], "(ns café) ::x (ns cljs.user) ::x\n"),
        "nil\n:café/x\nnil\n:cljs.user/x\n",
    );
}

#[cfg(light_native)]
#[test]
fn repl_multiline_uses_parser_rules_and_preserves_single_execution() {
    ok(
        run(
            &["repl"],
            "(def n (atom 0))\n[(swap! n inc)\n  (str \"a)\n[b\")\n  @n]\n'\n#?(:cljs :kept)\n#_\n(println :discarded)\n(+ 20\n  22)",
        ),
        "#object[cljs.core.Atom {:val 0}]\n[1 \"a)\\n[b\" 1]\n:kept\n42\n",
    );
    ok(run(&["repl"], " ; comment\n#_ :ignored\n"), "");
    ok(run(&["repl"], ""), "");
    ok(run(&["repl"], "42"), "42\n");
}

#[cfg(light_native)]
#[test]
fn repl_continues_after_reader_analysis_execution_and_print_errors() {
    let output = run(
        &["repl"],
        "1\n2\n3\n] :discarded\nmissing\n(:phase (ex-data *e))\n(throw (ex-info \"original\" {:tag :kept}))\n(ex-data *e)\n[*1 *2 *3]\n(+ 20 22)\n(lazy-seq (throw (ex-info \"render\" {})))\n:recovered\n",
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout,
        b"1\n2\n3\n:analysis\n{:tag :kept}\n[{:tag :kept} :analysis 3]\n42\n:recovered\n"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("unexpected closing delimiter"));
    assert!(error.contains("unresolved symbol"));
    assert!(error.contains("original"));
    assert!(error.contains("render"));
}

#[cfg(light_native)]
#[test]
fn repl_shares_the_language_input_cursor_and_recovers_runtime_reads() {
    ok(
        run(&["repl"], "(read) 41\n(+ 1 *1)\n(read-line)tail\n:done\n"),
        "41\n42\n\"tail\"\n:done\n",
    );
    let output = run(&["repl"], "(read) ]\n:after\n");
    assert!(output.status.success());
    assert_eq!(output.stdout, b":after\n");
    assert!(String::from_utf8_lossy(&output.stderr).contains("Unsupported reader syntax"));
    ok(
        run(
            &["repl"],
            "(require '[clojure.edn :as edn]) (try (edn/read) (catch :default e :caught)) ]\n:after\n",
        ),
        "nil\n:caught\n:after\n",
    );
}

#[cfg(light_native)]
#[test]
fn repl_eof_reports_incomplete_input_once_and_errors_do_not_shift_history() {
    let output = run(&["repl"], "41\n[1\n");
    assert!(output.status.success());
    assert_eq!(output.stdout, b"41\n");
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(error.matches("light-cljs:").count(), 1);
    assert!(error.contains("unexpected end of input"));
    assert!(error.contains("opened at <stdin>.cljc:2:1"));
    ok(run(&["-e", "42"], ""), "42\n");
}

#[cfg(light_native)]
#[test]
fn script_arguments_follow_the_input_as_command_line_args() {
    let dir = Directory::new();
    let script = dir.write("args.cljs", "(vec *command-line-args*)");
    let script = script.to_str().unwrap();
    ok(run(&[script, "42", "3"], ""), "[\"42\" \"3\"]\n");
    ok(run(&[script], ""), "[]\n");
    // Once the input has been seen, every remaining argument goes to the script.
    ok(
        run(&[script, "a", "--print-length", "1", "b"], ""),
        "[\"a\" \"--print-length\" \"1\" \"b\"]\n",
    );
    ok(run(&[script, "--verbose"], ""), "[\"--verbose\"]\n");
    ok(run(&[script, "--help"], ""), "[\"--help\"]\n");
    ok(
        run(&["-e", "(vec *command-line-args*)", "--help"], ""),
        "[\"--help\"]\n",
    );
    ok(
        run(
            &[
                "-e",
                "[(vec *command-line-args*) (vec (range 5))]",
                "--print-length",
                "3",
            ],
            "",
        ),
        "[[\"--print-length\" \"3\"] [0 1 2 3 4]]\n",
    );
    // Drop only the first `--` after the input.
    ok(
        run(&[script, "a", "--", "--print-length", "-"], ""),
        "[\"a\" \"--print-length\" \"-\"]\n",
    );
    ok(
        run(
            &[
                "-e",
                "(vec *command-line-args*)",
                "a",
                "--",
                "--b",
                "--",
                "--c",
            ],
            "",
        ),
        "[\"a\" \"--b\" \"--\" \"--c\"]\n",
    );
    ok(
        run(&["-e", "(vec *command-line-args*)", "x", "--", "-y"], ""),
        "[\"x\" \"-y\"]\n",
    );
    ok(
        run(&["-e", "(vec *command-line-args*)", "a", "--", "--b"], ""),
        "[\"a\" \"--b\"]\n",
    );
    // Repeated `-e` before any other input evaluates in order as one program;
    // a non-flag argument or `--` ends the `-e` sequence.
    ok(run(&["-e", "(def x 40)", "-e", "(+ x 2)"], ""), "42\n");
    ok(
        run(&["-e", "(vec *command-line-args*)", "a", "-e", "b"], ""),
        "[\"a\" \"-e\" \"b\"]\n",
    );
    ok(
        run(&["-e", "(vec *command-line-args*)", "--", "-m", "app"], ""),
        "[\"-m\" \"app\"]\n",
    );
    ok(run(&["-", "x"], "(first *command-line-args*)"), "\"x\"\n");
    // `--` before the input: the first argument is the input, and the first `--` after it is dropped.
    ok(run(&["--", script, "-z"], ""), "[\"-z\"]\n");
    ok(run(&["--", script, "--", "y"], ""), "[\"y\"]\n");
}

#[cfg(light_native)]
#[test]
fn main_requires_the_namespace_and_applies_the_function_to_the_arguments() {
    let dir = Directory::new();
    dir.write(
        "app.cljs",
        "(ns app)\n\
         (defn -main [& args] (println :main (vec args) (vec *command-line-args*)) :unprinted)\n\
         (defn run [a b] (js/console.log (+ (js/Number a) (js/Number b))))\n\
         (defn ^:async later [] (await nil) (println :later))\n\
         (defn ^:async fails [] (await nil) (throw (ex-info \"boom\" {})))\n",
    );
    let root = dir.0.to_str().unwrap();
    let main = |args: &[&str]| {
        let mut invocation = vec!["--source-paths", root];
        invocation.extend(args);
        run(&invocation, "")
    };
    ok(
        main(&["-m", "app", "x", "--", "-y"]),
        ":main [x -y] [x -y]\n",
    );
    ok(
        main(&["-m", "app", "--source-paths", "d"]),
        ":main [--source-paths d] [--source-paths d]\n",
    );
    ok(main(&["-m", "app/run", "40", "2"]), "42\n");
    ok(main(&["-m", "app/later"]), ":later\n");
    for (args, expected) in [
        (vec!["-m", "app/fails"], "boom"),
        (vec!["-m", "app/missing"], "missing"),
        (vec!["-m", "absent"], "absent"),
        (vec!["-m", "app b"], "NAMESPACE or NAMESPACE/FUNCTION"),
        (vec!["-m", "app/"], "NAMESPACE or NAMESPACE/FUNCTION"),
        (vec!["-m"], "requires a value"),
        (vec!["-e", "1", "-m", "app"], "-e and -m cannot be combined"),
    ] {
        let output = main(&args);
        assert!(!output.status.success(), "{args:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(expected),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let output = run(&["repl", "-m", "app"], "");
    assert!(!output.status.success());
}

#[cfg(light_native)]
#[test]
fn console_writes_lines_to_the_standard_streams() {
    let script = "(js/console.log \"a\" [1 2] :k) (js/console.info 1) \
                  (js/console.error \"e\" 2) (js/console.warn :w) (println :p) 7";
    for mode in ["-", "repl"] {
        let output = run(&[mode], script);
        assert!(output.status.success(), "{mode}");
        let out = String::from_utf8(output.stdout).unwrap();
        assert!(out.starts_with("a [1 2] :k\n"), "{mode}: {out}");
        assert!(out.contains("\n1\n") && out.contains(":p\n") && out.ends_with("7\n"));
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            "e 2\n:w\n",
            "{mode}"
        );
    }
    // A console line counts toward the output limit, as a printed one does.
    let output = run(
        &["--output-limit", "2", "-e", "(js/console.log \"abc\")"],
        "",
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("output"));
}

#[cfg(light_native)]
#[test]
fn nothing_counts_macro_expansions_and_the_removed_limit_flags_say_so() {
    // More macro calls than the 1024 expansions a session once allowed, in
    // a script and in the repl.
    let source: String = (0..1500)
        .map(|n| format!("(defn f{n} [] {n})\n"))
        .chain(["(f1499)".to_owned()])
        .collect();
    ok(run(&["-"], &source), "1499\n");
    let output = run(&["repl"], &format!("(do {source})\n"));
    assert!(output.status.success());
    assert_eq!(output.stdout, b"1499\n");
    for flag in [
        "--macro-expansions",
        "--macro-nodes",
        "--timeout-ms",
        "--poll-budget",
    ] {
        for command in [&[][..], &["repl"][..]] {
            let output = run(&[command, &[flag, "10", "-"]].concat(), &source);
            assert!(!output.status.success(), "{flag}");
            assert!(output.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("this limit was removed"),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

#[test]
fn evaluation_options_are_validated_and_help_lists_both_families() {
    for args in [
        vec!["-e"],
        vec!["--fuel", "-1", "-e", "1"],
        vec!["--fuel", "18446744073709551616", "-e", "1"],
        vec!["--macro-expansions"],
        vec!["--macro-nodes", "many", "-e", "1"],
        vec!["repl", "file.cljs"],
        vec!["repl", "--", "argument"],
        vec!["repl", "-e", "1"],
        vec!["--source-paths"],
        vec!["--compile"],
        vec!["--warnings"],
        vec!["--"],
    ] {
        let output = run(&args, "");
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
    for help_flag in ["--help", "-h"] {
        let output = run(&[help_flag], "");
        assert!(output.status.success(), "{help_flag}");
        let help = String::from_utf8(output.stdout).unwrap();
        for token in [
            "compile",
            "watch",
            "release",
            "cljs-repl",
            "test",
            "repl",
            "debug",
            "-e",
            "-m",
            "--memory-limit",
            "--stack-limit",
        ] {
            assert!(help.contains(token), "{help_flag} missing {token}");
        }
    }
}

#[cfg(light_native)]
#[test]
fn invalid_utf8_repl_input_is_a_fatal_host_read_error() {
    let mut child = command()
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"\xff\n42\n")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .to_lowercase()
            .contains("utf-8")
    );
}

#[cfg(light_native)]
#[test]
fn repl_compacts_consumed_lines_and_preserves_original_locations() {
    ok(
        run(&["repl", "--source-limit", "16"], &"42\n".repeat(300)),
        &"42\n".repeat(300),
    );
    let output = run(
        &["repl"],
        &format!(
            "{}(throw (js/Error. \"boom\"))\n:after\n",
            "42\n".repeat(20)
        ),
    );
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("<stdin>.cljc:21:1"));
    assert!(String::from_utf8_lossy(&output.stdout).ends_with(":after\n"));
}
#[cfg(light_native)]
#[test]
fn number_js_macros_and_clj_migration_are_explicit() {
    ok(run(&["-e", "(/ 1 2)"], ""), "0.5\n");
    ok(
        run(
            &[
                "-e",
                "(defmacro double-it [x] (* x 2)) [(double-it 21) (js/Math.sqrt 81)]",
            ],
            "",
        ),
        "[42 9]\n",
    );
    for flag in [
        "--fuel",
        "--allocation-limit",
        "--call-depth",
        "--evaluation-depth",
    ] {
        let output = run(&[flag, "1", "-e", "1"], "");
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("is retired"));
    }
    let output = run(&["old.clj"], "");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("rename/adapt"));
}

#[cfg(light_native)]
#[test]
fn default_eval_and_repl_expand_macros() {
    let source = "(defmacro answer [] 42)\n(answer)\n";
    ok(run(&["-"], source), "42\n");
    ok(run(&["repl"], source), "nil\n42\n");
}
#[cfg(light_native)]
#[test]
fn imported_macro_helpers_run_script_initializers_once() {
    let dir = Directory::new();
    dir.write("helper.cljc", "(ns helper) (def factor #?(:cljs 2 :clj missing)) (def hits (atom 0)) (swap! hits inc) (defn twice [x] (* factor x)) (defmacro doubled [x] (twice x))");
    ok(
        run(
            &[
                "--source-paths",
                dir.0.to_str().unwrap(),
                "-e",
                "(ns app (:require [helper :as h :refer [doubled]])) [(doubled 21) (h/twice 21) @h/hits]",
            ],
            "",
        ),
        "[42 42 1]\n",
    );
}

#[cfg(light_native)]
#[test]
fn definition_metadata_uses_text_file_and_incremental_repl_locations() {
    let probe = "(def ^{:file \"fake\" :line 0 :column 0} x 1) [(:file (meta #'x)) (:line (meta #'x)) (:column (meta #'x))]";
    ok(run(&["-e", probe], ""), "[\"<text>.cljc\" 1 1]\n");
    let directory = Directory::new();
    let path = directory.write("source.cljs", &format!("\n  {probe}"));
    ok(
        run(&[path.to_str().unwrap()], ""),
        &format!("[{:?} 2 3]\n", path.to_str().unwrap()),
    );
    for args in [
        vec!["debug", "compile", "-e", probe],
        vec!["debug", "compile", path.to_str().unwrap()],
    ] {
        let output = run(&args, "");
        assert!(output.status.success());
        let js = String::from_utf8(output.stdout).unwrap();
        let evaluator = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
        let expected = if args[2] == "-e" {
            "[\"<text>.cljc\" 1 1]".to_owned()
        } else {
            format!("[{:?} 2 3]", path.to_str().unwrap())
        };
        let result = evaluator
            .evaluate_js(&format!("({js}).toString()"))
            .unwrap();
        assert_eq!(evaluator.string(result).unwrap(), expected);
    }
    let out = run(
        &["repl"],
        "\n(def ^{:file \"fake\"} x 1)\n\n[(:file (meta #'x)) (:line (meta #'x)) (:column (meta #'x))]\n(def ^{:file \"fake\"} y 2)\n[(:file (meta #'y)) (:line (meta #'y)) (:column (meta #'y))]\n",
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("[\"<stdin>.cljc\" 2 1]"), "{text}");
    assert!(text.contains("[\"<stdin>.cljc\" 5 1]"), "{text}");
}

#[cfg(light_native)]
#[test]
fn original_raw_nsstar_source_executes_with_explicit_roots() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let sources = root.join("tests/fixtures/compiler-nsstar");
    let source = sources.join("syntax/nsstar.cljs");
    ok(
        run(
            &[
                "--source-paths",
                sources.to_str().unwrap(),
                source.to_str().unwrap(),
            ],
            "",
        ),
        "\"true\"\n",
    );
    ok(
        run(
            &["--source-paths", sources.to_str().unwrap(), "-"],
            include_str!("../fixtures/compiler-nsstar/syntax/nsstar.cljs"),
        ),
        "\"true\"\n",
    );
}

#[cfg(light_native)]
/// `time` prints its line through the session's `*print-fn*`, stdout, before
/// the result under `-e` and `repl` (light-cljs-260). A program clock
/// for `system-time` makes the line exact; the engine's own clock gives its
/// shape, quoted with six decimals as upstream's `prn` prints it.
#[test]
fn time_prints_elapsed_milliseconds_under_eval_and_repl() {
    let clock = r#"(do (set! (.-performance js/globalThis) (js-obj "now" (let [t (atom 10)] (fn [] (swap! t + 2.25))))) nil)"#;
    ok(
        run(&["-e", &format!("{clock} (time (+ 1 2))")], ""),
        "\"Elapsed time: 2.250000 msecs\"\n3\n",
    );
    ok(
        run(&["repl"], &format!("{clock}\n(time (+ 1 2))\n(time :k)\n")),
        "nil\n\"Elapsed time: 2.250000 msecs\"\n3\n\"Elapsed time: 2.250000 msecs\"\n:k\n",
    );
    for (args, input) in [
        (&["-e", "(time (+ 1 2))"][..], ""),
        (&["repl"][..], "(time (+ 1 2))\n"),
    ] {
        let output = run(args, input);
        assert!(output.status.success(), "{args:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        let elapsed = text
            .strip_prefix("\"Elapsed time: ")
            .and_then(|rest| rest.strip_suffix(" msecs\"\n3\n"))
            .unwrap_or_else(|| panic!("{args:?}: {text:?}"));
        let (whole, fraction) = elapsed.split_once('.').unwrap();
        assert!(
            !whole.is_empty()
                && whole.bytes().all(|b| b.is_ascii_digit())
                && fraction.len() == 6
                && fraction.bytes().all(|b| b.is_ascii_digit()),
            "{args:?}: {text:?}"
        );
    }
}

#[cfg(light_native)]
/// `^:async` functions under `-e` and `repl` (light-cljs-261). A call's
/// value is a Promise. The session runs promise jobs after each top-level
/// form (light-cljs-295), so its reactions and the rest of the body after an
/// `await` have run by the next form, and output they print comes before the
/// form's printed result. `await` outside an `^:async` function, at the top
/// level included (which upstream has no more than light-cljs), is the
/// located analysis error, after which the REPL goes on.
#[test]
fn async_functions_return_promises_under_eval_and_repl() {
    let program = "(defn ^:async f [x] (inc (await x)))
        (def p (f (js/Promise.resolve 1)))
        [(instance? js/Promise p) (identical? p p) (= p (f 1)) p]";
    ok(
        run(&["-e", program], ""),
        "[true true false #object[Promise [object Promise]]]\n",
    );
    let program = "(def r (atom []))
        (defn ^:async f [x] (swap! r conj (inc (await x))) (println :resumed) :done)
        (.then (f (js/Promise.resolve 1)) #(swap! r conj %))
        @r";
    ok(run(&["-e", program], ""), ":resumed\n[2 :done]\n");
    let output = run(
        &["repl"],
        "(defn ^:async f [] (println :resumed (await (js/Promise.resolve 2))) 3)\n\
         (.then (f) prn)\n\
         :next\n",
    );
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "#object[Function]\n:resumed 2\n3\n#object[Promise [object Promise]]\n:next\n"
    );
    assert!(output.stderr.is_empty());
    // An exception that leaves a job is the form's error and its `*e`; a
    // failed form keeps its own `*e` while its jobs evaluate.
    let output = run(
        &["repl"],
        "(js/queueMicrotask #(throw (ex-info \"job\" {:tag :kept})))\n\
         (ex-data *e)\n\
         (do (.then (js/Promise.resolve) (fn [_] (eval 42))) (throw (ex-info \"original\" {:tag :form})))\n\
         (ex-data *e)\n",
    );
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "{:tag :kept}\n{:tag :form}\n"
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("light-cljs: Error: job") && stderr.contains("Error: original"),
        "{stderr}"
    );
    let output = run(&["-e", "(await (js/Promise.resolve 1))"], "");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "light-cljs: <text>.cljc:1:1: macro expansion: Assert failed: await can only be used in async contexts\n(:async &env) (bytes 0..30)\n"
    );
    let output = run(
        &["repl"],
        "(defn ^:async f [] (await (js/Promise.resolve 2)))\n(await (f))\n(instance? js/Promise (f))\n",
    );
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "#object[Function]\ntrue\n"
    );
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "light-cljs: <stdin>.cljc:2:1: macro expansion: Assert failed: await can only be used in async contexts\n(:async &env) (bytes 0..11)\n"
    );
}

#[cfg(light_native)]
/// A promise left rejected with no handler attached once a form's jobs ran
/// out is a warning on stderr after the form's result under `repl`, which
/// goes on, as in Node's REPL, and the script's error under `-e`, as in
/// Node. One that a job handles later in the same drain is not reported.
#[test]
fn unhandled_rejections_warn_in_the_repl_and_fail_a_script() {
    let main = "(defn ^:async main [] (await nil) (throw (ex-info \"boom\" {:at :main})))";
    let handled = "(let [p (js/Promise.reject 1)] \
                   (.then (js/Promise.resolve) (fn [_] (.catch p (fn [_] nil)))) :handled)";
    let warning = "light-cljs: WARNING: unhandled promise rejection: #error {:message \"boom\", :data {:at :main}}\n";
    let input = format!("{main}\n(main)\n{handled}\n:next\n");
    let output = run(&["repl"], &input);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "#object[Function]\n#object[Promise [object Promise]]\n:handled\n:next\n"
    );
    assert_eq!(String::from_utf8(output.stderr).unwrap(), warning);
    // One stream for both shows the warning after the result.
    let directory = Directory::new();
    let path = directory.0.join("repl.log");
    let log = fs::File::create(&path).unwrap();
    let mut child = command()
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(log.try_clone().unwrap())
        .stderr(log)
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    assert!(child.wait().unwrap().success());
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        format!("#object[Function]\n#object[Promise [object Promise]]\n{warning}:handled\n:next\n")
    );
    let output = run(&["-e", &format!("{main} (main) (println :not-run)")], "");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "light-cljs: unhandled promise rejection: #error {:message \"boom\", :data {:at :main}}\n"
    );
    ok(run(&["-e", handled], ""), ":handled\n");
}

#[cfg(light_native)]
/// `--warnings` turns warning mode on for `-e` and `repl`: a use of a
/// Var defined later compiles and runs as upstream's would, and its warning
/// goes to stderr as `compile --warnings` prints it, located, before the
/// form runs. Without it the analysis is strict, as before.
#[test]
fn warnings_flag_turns_warning_mode_on_and_prints_warnings() {
    let script = "(println :a) (defn f [] (g 1)) (println :b) (defn g [x] (inc x)) (f)";
    let output = run(&["--warnings", "-e", script], "");
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), ":a\n:b\n2\n");
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "WARNING: <text>.cljc:1:26: Use of undeclared Var cljs.user/g [undeclared-var] \
         (bytes 25..26)\n"
    );
    let output = run(&["-e", script], "");
    assert!(!output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), ":a\n");
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("unresolved symbol: g"),
    );
    let output = run(
        &["repl", "--warnings"],
        "(defn f [] (g 1))\n(defn g [x] (inc x))\n(f)\n(ns app (:require [\"react\"]))\n",
    );
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "#object[Function]\n#object[Function]\n2\nnil\n"
    );
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "WARNING: <stdin>.cljc:1:13: Use of undeclared Var cljs.user/g [undeclared-var] \
         (bytes 12..13)\n\
         WARNING: <stdin>.cljc:4:20: requiring JavaScript package \"react\" without :as, \
         :refer or :default has no effect; the host loads packages \
         [package-require-no-effect] (bytes 19..26)\n\
         WARNING: <stdin>.cljc:4:5: app is a single segment namespace \
         [single-segment-namespace] (bytes 4..7)\n"
    );
}

#[cfg(light_native)]
#[test]
fn warning_mode_session_runs_named_type_methods_with_forward_vars() {
    let input = "(deftype T [x] ICounted (-count [_] (later x)))\n\
                 (defprotocol P (f [this]))\n\
                 (defrecord R [x] P (f [_] ((fn [] (later x)))))\n\
                 (defn later [x] (inc x))\n\
                 [(count (->T 1)) (f (->R 2))]\n";
    let output = run(&["repl", "--warnings"], input);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .ends_with("[2 3]\n")
    );
    assert_eq!(
        stderr,
        "WARNING: <stdin>.cljc:1:38: Use of undeclared Var cljs.user/later [undeclared-var] \
         (bytes 37..42)\n\
         WARNING: <stdin>.cljc:3:36: Use of undeclared Var cljs.user/later [undeclared-var] \
         (bytes 35..40)\n"
    );
}

#[cfg(light_native)]
/// The files of examples/dev load through `require` in `repl`, with every
/// clause of their `ns` forms, and reload: a `require :reload` of
/// `app.view` and a `[app.state :reload true]` keep the `defonce` state.
#[test]
fn examples_dev_loads_and_reloads_through_require_in_the_repl() {
    let example = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/dev");
    let output = run(
        &["repl", "--warnings", "--source-paths", example],
        "(set! js/console (js-obj \"log\" println))\n\
         (require 'app.main)\n\
         (app.main/start)\n\
         (require 'app.view :reload)\n\
         (app.main/stop)\n\
         (app.main/reload)\n\
         (require '[app.state :reload true])\n\
         (:clicks @app.state/state)\n",
    );
    ok(
        output,
        "#js {:log #object[println]}\nnil\nstart\nclicks: [1]\nnil\nnil\nreloading\nnil\n\
         clicks: [2]\nnil\nnil\n2\n",
    );
}

#[cfg(light_native)]
/// Native sessions retain definitions, recover from language errors, read input,
/// drain promise jobs after each form and stop after a terminal deadline.
#[test]
fn native_engine_keeps_the_repl_and_eval_contract() {
    let engine = light_cljs::evaluator::EvalEngine::default().name();
    let transcript = "(def x 41)\n(inc x)\n(+ *1 1)\n\
                      (throw (ex-info \"boom\" {:k 1}))\n(:k (ex-data *e))\n\
                      (read-line)typed\n\
                      (def p (atom nil))\n(.then (js/Promise.resolve 5) #(reset! p %))\n@p\n\
                      (js/Promise.reject (ex-info \"lost\" {}))\n:after\n\
                      (defn ^:async f [] (inc (await (js/Promise.resolve 1))))\n\
                      (do (.then (f) #(reset! p %)) nil)\n@p\n\
                      (let [h (js-obj)] (aset h \"k\" [1 {:a #{2}}]) h)\n\
                      (js* \"(() => { const a = []; while (true) a.push(new Array(4096).fill(1)); })()\")\n";
    let stdout = "41\n42\n43\n1\n\"typed\"\n#object[cljs.core.Atom {:val nil}]\n\
                  #object[Promise [object Promise]]\n5\n#object[Promise [object Promise]]\n\
                  :after\n#object[Function]\nnil\n2\n#js {:k [1 {:a #{2}}]}\n";
    let output = run(
        &["repl", "--engine", engine, "--memory-limit", "33554432"],
        transcript,
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success(), "{stderr}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        stdout,
        "{stderr}"
    );
    let lines: Vec<_> = stderr
        .lines()
        .filter(|l| l.starts_with("light-cljs: "))
        .collect();
    assert_eq!(lines.len(), 3, "{stderr}");
    assert!(lines[0].contains("boom"), "{stderr}");
    assert_eq!(
        lines[1],
        "light-cljs: WARNING: unhandled promise rejection: #error {:message \"lost\", :data {}}"
    );
    assert!(
        lines[2].contains("memory limit exhausted; start a fresh repl command"),
        "{stderr}"
    );
    ok(
        run(
            &["--engine", engine, "-e", "(def a 1) (println :out) (+ a 1)"],
            "",
        ),
        ":out\n2\n",
    );
    let output = run(&["--engine", "spidermonkey", "-e", "1"], "");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown engine spidermonkey"));
    let output = run(
        &["repl", "--connect", "127.0.0.1:1", "--engine", engine],
        "",
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cljs-repl --connect"));
    let output = run(
        &["cljs-repl", "--connect", "127.0.0.1:1", "--engine", engine],
        "",
    );
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("--engine is not a flag of cljs-repl")
    );
}

#[cfg(light_native)]
#[test]
fn light_cljs_edn_source_paths_are_discovered_and_overridden_by_flag() {
    let dir = Directory::new();
    fs::create_dir_all(dir.0.join("src/app")).unwrap();
    fs::create_dir_all(dir.0.join("alt/app")).unwrap();
    fs::create_dir_all(dir.0.join("sub/nested")).unwrap();
    dir.write(
        "light-cljs.edn",
        "{:source-paths [\"src\"]\n :builds {:app {:target :esm :output-dir \"out\" :modules {:main {:entries [app.main]}}}}}\n",
    );
    dir.write(
        "src/app/main.cljs",
        "(ns app.main)\n(defn -main [a b] (println (+ (js/Number a) (js/Number b))))\n",
    );
    dir.write(
        "src/app/tool.cljs",
        "(ns app.tool)\n(def origin :edn)\n(defn run [x] (println :tool x))\n",
    );
    dir.write(
        "alt/app/tool.cljs",
        "(ns app.tool)\n(def origin :flag)\n(defn run [x] (println :alt x))\n",
    );
    let script = dir.write(
        "sub/nested/check.cljs",
        "(ns check (:require [app.tool :as t])) t/origin\n",
    );
    let nested = dir.0.join("sub/nested");
    let run_in = |cwd: &std::path::Path, args: &[&str], input: &str| {
        let mut child = command()
            .current_dir(cwd)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    };
    ok(run_in(&nested, &["-m", "app.main", "42", "3"], ""), "45\n");
    ok(
        run_in(&nested, &["-m", "app.tool/run", "x"], ""),
        ":tool x\n",
    );
    ok(
        run_in(&nested, &["-e", "(require 'app.tool) app.tool/origin"], ""),
        ":edn\n",
    );
    ok(run_in(&nested, &[script.to_str().unwrap()], ""), ":edn\n");
    ok(
        run_in(&nested, &["-"], "(require 'app.tool) app.tool/origin\n"),
        ":edn\n",
    );
    ok(
        run_in(&nested, &["repl"], "(require 'app.tool)\napp.tool/origin\n"),
        "nil\n:edn\n",
    );
    // `--source-paths` replaces light-cljs.edn's `:source-paths`.
    let alt = dir.0.join("alt");
    ok(
        run_in(
            &nested,
            &[
                "--source-paths",
                alt.to_str().unwrap(),
                "-m",
                "app.tool/run",
                "x",
            ],
            "",
        ),
        ":alt x\n",
    );
    let missing = run_in(
        &nested,
        &[
            "--source-paths",
            alt.to_str().unwrap(),
            "-m",
            "app.main",
            "1",
            "2",
        ],
        "",
    );
    assert!(!missing.status.success());
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("app.main"),
        "{}",
        String::from_utf8_lossy(&missing.stderr)
    );
}

#[test]
fn removed_eval_repl_text_main_flags_and_prefix_flags_are_rejected() {
    for args in [
        vec!["--eval", "-e", "1"],
        vec!["--eval", "--text", "1"],
        vec!["--repl"],
        vec!["--text", "(+ 1 2)"],
        vec!["--main", "app.main"],
        vec!["--checked-arrays-warn", "-e", "1"],
        vec!["--checked-arrays-error", "-e", "1"],
    ] {
        let output = run(&args, "");
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let err = String::from_utf8_lossy(&output.stderr);
        assert!(err.contains("unknown flag"), "{args:?}: {err}");
    }
    let output = run(&["--warnings", "repl"], "");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("--warnings belongs after `repl`, not before it"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(light_native)]
#[test]
fn invalid_light_cljs_edn_fails_unless_source_paths_is_given() {
    let dir = Directory::new();
    let invalid = dir.write(
        "light-cljs.edn",
        "{:source-paths [\"src\"] :builds {:app {:target :browser}}} :extra\n",
    );
    let run_in = |args: &[&str], input: &str| {
        // Invalid configuration can make the child exit before it reads
        // stdin. Queue the single REPL form before starting the process.
        let (reader, mut writer) = std::io::pipe().unwrap();
        writer.write_all(input.as_bytes()).unwrap();
        drop(writer);
        command()
            .current_dir(&dir.0)
            .args(args)
            .stdin(reader)
            .output()
            .unwrap()
    };
    for (args, input) in [(&["-e", "(+ 1 2)"][..], ""), (&["repl"][..], "(+ 1 2)\n")] {
        let out = run_in(args, input);
        assert!(!out.status.success(), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains(invalid.file_name().unwrap().to_str().unwrap()),
            "{args:?}: {err}"
        );
    }
    ok(run_in(&["--source-paths", ".", "-e", "(+ 1 2)"], ""), "3\n");
    ok(run_in(&["repl", "--source-paths", "."], "(+ 1 2)\n"), "3\n");
}

#[cfg(light_native)]
#[test]
fn lcljs_script_file_source_precedence_and_help_text() {
    let dir = Directory::new();
    dir.write("helper.cljs", "(ns helper) (def n 1)");
    dir.write("helper.lcljs", "(ns helper) (def n #?(:lcljs 40 :cljs 2))");
    let script = dir.write(
        "script.lcljs",
        "(ns script (:require [helper :as h]))\n(+ h/n #?(:clj 0 :lcljs 2 :cljs 99))\n",
    );
    ok(
        run(
            &[
                "--source-paths",
                dir.0.to_str().unwrap(),
                script.to_str().unwrap(),
            ],
            "",
        ),
        "42\n",
    );
    let clj = run(&["old.clj"], "");
    assert!(!clj.status.success());
    assert_eq!(
        String::from_utf8_lossy(&clj.stderr),
        "light-cljs: .clj scripts are retired; rename/adapt to .lcljs, .cljs or .cljc using :lcljs/:cljs reader conditionals\n"
    );
    let help = run(&["--help"], "");
    assert!(help.status.success());
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_text.contains("Explicit .lcljs/.cljs/.cljc namespace roots (.lcljs,"),
        "{help_text}"
    );
    assert!(
        help_text.contains("poll the .lcljs, .cljs\nand .cljc files under the source roots"),
        "{help_text}"
    );
}

#[cfg(light_native)]
#[test]
fn scripts_load_two_file_namespaces_and_reject_cross_half_duplicates() {
    let dir = Directory::new();
    fs::create_dir_all(dir.0.join("app")).unwrap();
    dir.write(
        "app/foo.cljc",
        "(ns app.foo)\n\
         (defn scale [n] (* n 2))\n\
         (defmacro twice [x] `(+ (scale ~x) ~x))\n",
    );
    dir.write(
        "app/foo.cljs",
        "(ns app.foo (:require [app.foo]))\n\
         (defn compute [n] (twice n))\n\
         (defn -main [s] (println (compute (js/Number s))))\n",
    );
    ok(
        run(
            &[
                "--source-paths",
                dir.0.to_str().unwrap(),
                "-e",
                "(require '[app.foo :refer [twice compute]]) [(twice 3) (compute 4)]",
            ],
            "",
        ),
        "[9 12]\n",
    );
    ok(
        run(
            &[
                "--source-paths",
                dir.0.to_str().unwrap(),
                "-m",
                "app.foo",
                "5",
            ],
            "",
        ),
        "15\n",
    );

    // Cross-half duplicate definition (both direct and macro-generated) fails
    // naming both files and positions.
    let dup_dir = Directory::new();
    fs::create_dir_all(dup_dir.0.join("app")).unwrap();
    dup_dir.write(
        "app/dup.cljc",
        "(ns app.dup)\n(def x 1)\n(defmacro mk [] '(def x 2))\n",
    );
    dup_dir.write("app/dup.cljs", "(ns app.dup)\n(mk)\n");
    let out = run(
        &[
            "--source-paths",
            dup_dir.0.to_str().unwrap(),
            "-e",
            "(require '[app.dup])",
        ],
        "",
    );
    assert!(!out.status.success());
    let stderr = String::from_utf8(out.stderr).unwrap();
    let stderr_norm = stderr.replace('\\', "/");
    assert!(
        stderr_norm.contains("app.dup/x is defined in both halves:")
            && stderr_norm.contains("app/dup.cljc:2:")
            && stderr_norm.contains("app/dup.cljs:2:"),
        "{stderr}"
    );
}
