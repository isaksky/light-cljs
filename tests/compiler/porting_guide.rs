//! Extracts every fenced `clojure` snippet and its documented expected output,
//! warning, or error directly from `docs/porting.md` and compiles/runs them
//! with `light-cljs` and Node. Asserts exact stdout, exact warning lines, and
//! exact normalized error lines, and fails if any `clojure` block in
//! `docs/porting.md` is not covered by a `porting-case` marker.
//!
//! An ignored-by-default test (`upstream_clojurescript_1_12_134_matches_guide`)
//! runs every portable case (`cljs-expect=...`) under upstream ClojureScript
//! 1.12.134 via `clojure` and Node so the default suite has no JVM dependency.

use crate::optimization::execute;
use crate::temp_dir::TempDir;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const GUIDE: &str = include_str!("../../docs/porting.md");
const CLJS_VERSION: &str = "1.12.134";

#[derive(Debug)]
struct PortingCase {
    id: String,
    entry: String,
    roots: Vec<String>,
    warnings: bool,
    expect_error: bool,
    cljs_expect: Option<String>,
    files: Vec<(String, String)>,
    sh_command: String,
    expected_stdout: Option<String>,
    expected_stderr: Option<String>,
}

/// Parse `key=value` and `key="quoted value"` attributes from a
/// `<!-- porting-case: ... -->` marker.
fn parse_attrs(raw: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let key_start = i;
        while i < bytes.len() && bytes[i] != b'=' {
            i += 1;
        }
        assert!(
            i < bytes.len(),
            "malformed porting-case attribute in: {raw}"
        );
        let key = raw[key_start..i].trim().to_owned();
        i += 1; // skip '='
        let val = if i < bytes.len() && bytes[i] == b'"' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            assert!(i < bytes.len(), "unclosed quote in porting-case: {raw}");
            let v = raw[start..i].to_owned();
            i += 1;
            v
        } else {
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            raw[start..i].to_owned()
        };
        attrs.push((key, val));
    }
    attrs
}

/// Split one fenced `clojure` block into `(relative_path, source)` files using
/// `;; <path>` header lines (ignoring any trailing ` (...)` note).
fn split_clojure_files(block: &str, case_id: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();
    let mut current_path: Option<String> = None;
    let mut current_lines: Vec<&str> = Vec::new();

    for line in block.lines() {
        if let Some(rest) = line.strip_prefix(";; ") {
            let candidate = rest.split_whitespace().next().unwrap_or("");
            if candidate.ends_with(".cljc")
                || candidate.ends_with(".cljs")
                || candidate.ends_with(".lcljs")
                || candidate.ends_with(".clj")
            {
                if let Some(prev_path) = current_path.take() {
                    let body = current_lines.join("\n").trim().to_owned() + "\n";
                    files.push((prev_path, body));
                    current_lines.clear();
                }
                current_path = Some(candidate.to_owned());
                continue;
            }
        }
        current_lines.push(line);
    }
    let path = current_path
        .unwrap_or_else(|| panic!("clojure block in {case_id} missing `;; <file>` header"));
    let body = current_lines.join("\n").trim().to_owned() + "\n";
    files.push((path, body));
    files
}

/// Extract the documented shell command (joining `\` line continuations) and
/// expected `# ...` output lines from a `sh` block inside a porting case.
fn parse_sh_block(
    block: &str,
    expect_error: bool,
    warnings: bool,
) -> (String, Option<String>, Option<String>) {
    let mut cmd_parts = Vec::new();
    for line in block.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        cmd_parts.push(trimmed.trim_end_matches('\\').trim());
    }
    let command = cmd_parts.join(" ");

    if warnings {
        let mut mode = "";
        let mut stderr_lines = Vec::new();
        let mut stdout_lines = Vec::new();
        for line in block.lines() {
            if let Some(comment) = line.strip_prefix("# ") {
                if comment == "stderr:" {
                    mode = "stderr";
                } else if comment == "stdout:" {
                    mode = "stdout";
                } else if mode == "stderr" {
                    stderr_lines.push(comment);
                } else if mode == "stdout" {
                    stdout_lines.push(comment);
                }
            }
        }
        return (
            command,
            Some(stdout_lines.join("\n")),
            Some(stderr_lines.join("\n")),
        );
    }
    let lines: Vec<&str> = block
        .lines()
        .filter_map(|line| line.strip_prefix("# "))
        .collect();
    let joined = lines.join("\n");
    if expect_error {
        (command, None, Some(joined))
    } else {
        (command, Some(joined), None)
    }
}

/// Assert that the documented `sh` command in `docs/porting.md` matches the
/// case's declared entry, source roots, warnings flag, and `| node` piping.
fn verify_documented_command(case: &PortingCase) {
    let (compile_part, piped_to_node) = match case.sh_command.split_once('|') {
        Some((left, right)) => {
            assert_eq!(
                right.trim(),
                "node",
                "{}: unexpected pipe target in sh command: {}",
                case.id,
                case.sh_command
            );
            (left.trim(), true)
        }
        None => (case.sh_command.trim(), false),
    };
    assert_eq!(
        piped_to_node, !case.expect_error,
        "{}: sh command `| node` does not match expect-error={}: {}",
        case.id, case.expect_error, case.sh_command
    );

    let tokens: Vec<&str> = compile_part.split_whitespace().collect();
    assert!(
        tokens.len() >= 2 && tokens[0] == "light-cljs" && tokens[1] == "compile",
        "{}: sh command must invoke `light-cljs compile`: {}",
        case.id,
        case.sh_command
    );

    let mut entry: Option<&str> = None;
    let mut roots: Vec<&str> = Vec::new();
    let mut has_warnings = false;
    let mut i = 2;
    while i < tokens.len() {
        match tokens[i] {
            "--entry" => {
                entry = Some(*tokens.get(i + 1).expect("missing --entry value"));
                i += 2;
            }
            "--source-paths" => {
                roots.push(*tokens.get(i + 1).expect("missing --source-paths value"));
                i += 2;
            }
            "--warnings" => {
                has_warnings = true;
                i += 1;
            }
            other => panic!(
                "{}: unexpected flag `{other}` in documented sh command: {}",
                case.id, case.sh_command
            ),
        }
    }
    assert_eq!(
        entry,
        Some(case.entry.as_str()),
        "{}: documented --entry mismatches porting-case marker",
        case.id
    );
    let expected_roots: Vec<&str> = case.roots.iter().map(String::as_str).collect();
    assert_eq!(
        roots, expected_roots,
        "{}: documented --source-paths mismatches porting-case marker",
        case.id
    );
    assert_eq!(
        has_warnings, case.warnings,
        "{}: documented --warnings mismatches porting-case marker",
        case.id
    );
}

fn is_clojure_fence(lang: &str) -> bool {
    lang == "clojure" || lang.starts_with("clj") || lang == "lcljs"
}

/// Extract all `porting-case` blocks from `docs/porting.md`, asserting that
/// every fenced Clojure block (`clojure`, `clj*`, `lcljs`) in the document
/// belongs to one.
fn extract_cases() -> Vec<PortingCase> {
    let mut cases = Vec::new();
    let mut active_header: Option<String> = None;
    let mut active_files: Vec<(String, String)> = Vec::new();
    let mut active_sh: Option<String> = None;

    let mut in_fence: Option<String> = None;
    let mut fence_lines: Vec<&str> = Vec::new();

    for (line_no, line) in GUIDE.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(lang) = &in_fence {
            if trimmed == "```" {
                let body = fence_lines.join("\n");
                if is_clojure_fence(lang) {
                    let header = active_header.as_deref().unwrap_or_else(|| {
                        panic!(
                            "docs/porting.md:{}: fenced {lang} block outside porting-case",
                            line_no + 1
                        )
                    });
                    active_files.extend(split_clojure_files(&body, header));
                } else if lang == "sh" && active_header.is_some() {
                    assert!(
                        active_sh.is_none(),
                        "multiple sh blocks inside porting-case: {:?}",
                        active_header
                    );
                    active_sh = Some(body);
                }
                fence_lines.clear();
                in_fence = None;
            } else {
                fence_lines.push(line);
            }
            continue;
        }

        if let Some(lang) = trimmed.strip_prefix("```") {
            in_fence = Some(lang.trim().to_owned());
            fence_lines.clear();
            continue;
        }

        if let Some(rest) = trimmed
            .strip_prefix("<!-- porting-case:")
            .and_then(|s| s.strip_suffix("-->"))
        {
            assert!(
                active_header.is_none(),
                "nested porting-case at line {}",
                line_no + 1
            );
            active_header = Some(rest.trim().to_owned());
            active_files.clear();
            active_sh = None;
            continue;
        }

        if trimmed == "<!-- /porting-case -->" {
            let header = active_header
                .take()
                .unwrap_or_else(|| panic!("stray /porting-case at line {}", line_no + 1));
            let attrs = parse_attrs(&header);
            let get = |k: &str| attrs.iter().find(|(ak, _)| ak == k).map(|(_, v)| v.clone());
            let id = get("id").unwrap_or_else(|| panic!("missing id in: {header}"));
            let entry = get("entry").unwrap_or_else(|| panic!("missing entry in: {header}"));
            let roots: Vec<String> = get("roots")
                .unwrap_or_else(|| panic!("missing roots in: {header}"))
                .split(',')
                .map(str::to_owned)
                .collect();
            let warnings = get("warnings").as_deref() == Some("true");
            let expect_error = get("expect-error").as_deref() == Some("true");
            let cljs_expect = get("cljs-expect");
            let sh = active_sh
                .take()
                .unwrap_or_else(|| panic!("porting-case {id} missing sh block"));
            let (sh_command, expected_stdout, expected_stderr) =
                parse_sh_block(&sh, expect_error, warnings);
            assert!(
                !active_files.is_empty(),
                "porting-case {id} had no clojure files"
            );
            let case = PortingCase {
                id,
                entry,
                roots,
                warnings,
                expect_error,
                cljs_expect,
                files: std::mem::take(&mut active_files),
                sh_command,
                expected_stdout,
                expected_stderr,
            };
            verify_documented_command(&case);
            cases.push(case);
        }
    }
    assert!(active_header.is_none(), "unclosed porting-case marker");
    assert!(in_fence.is_none(), "unclosed code fence in docs/porting.md");
    cases
}

/// Materialize one case into a fresh temp directory and return the temp dir
/// plus its resolved source root paths.
fn materialize_case(case: &PortingCase) -> (TempDir, Vec<PathBuf>) {
    let dir = TempDir::new(&format!("porting-{}", case.id));
    let single_root = case.roots.len() == 1;
    let roots: Vec<PathBuf> = case.roots.iter().map(|r| dir.join(r)).collect();
    for root in &roots {
        fs::create_dir_all(root).unwrap();
    }
    for (rel, content) in &case.files {
        let dest = if single_root {
            roots[0].join(rel)
        } else {
            dir.join(rel)
        };
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&dest, content).unwrap();
    }
    (dir, roots)
}

/// Replace the canonical temp directory (or single source root) with `/...` so
/// documented diagnostic lines match verbatim.
fn normalize_paths(text: &str, dir: &Path, roots: &[PathBuf]) -> String {
    let base = if roots.len() == 1 {
        light_cljs::canonical_path::canonicalize(&roots[0]).unwrap()
    } else {
        light_cljs::canonical_path::canonicalize(dir).unwrap()
    };
    let mut out = text.replace(&base.display().to_string(), "/...");
    let raw_base = if roots.len() == 1 { &roots[0] } else { dir };
    out = out.replace(&raw_base.display().to_string(), "/...");
    #[cfg(windows)]
    {
        let mut normalized = String::with_capacity(out.len());
        let mut rest = out.as_str();
        while let Some(pos) = rest.find("/...\\") {
            normalized.push_str(&rest[..pos]);
            rest = &rest[pos..];
            let end = rest
                .find(|c: char| matches!(c, ':' | ')' | '"' | '\n' | ' '))
                .unwrap_or(rest.len());
            normalized.push_str(&rest[..end].replace('\\', "/"));
            rest = &rest[end..];
        }
        normalized.push_str(rest);
        out = normalized;
    }
    out
}

#[test]
fn every_porting_guide_snippet_matches_light_cljs_exactly() {
    let cases = extract_cases();
    assert_eq!(
        cases.len(),
        14,
        "expected 14 porting-case blocks in docs/porting.md, found {:?}",
        cases.iter().map(|c| &c.id).collect::<Vec<_>>()
    );

    for case in &cases {
        let (dir, roots) = materialize_case(case);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
        cmd.args(["compile", "--no-cache", "--entry", &case.entry]);
        for root in &roots {
            cmd.arg("--source-paths").arg(root);
        }
        if !case.expect_error {
            cmd.arg("--warnings");
        }
        let output = cmd.output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let norm_stderr = normalize_paths(stderr.trim(), dir.path(), &roots);

        if case.expect_error {
            assert!(
                !output.status.success(),
                "{}: expected compile error, but succeeded",
                case.id
            );
            let expected = case.expected_stderr.as_deref().unwrap();
            assert_eq!(
                norm_stderr, expected,
                "{}: error diagnostic mismatch",
                case.id
            );
            continue;
        }

        assert!(
            output.status.success(),
            "{}: compile failed:\n{stderr}",
            case.id
        );
        if case.warnings {
            let expected_warn = case.expected_stderr.as_deref().unwrap();
            assert_eq!(
                norm_stderr, expected_warn,
                "{}: warning line mismatch",
                case.id
            );
        } else {
            assert!(
                stderr.is_empty(),
                "{}: unexpected warnings:\n{stderr}",
                case.id
            );
        }

        let actual_out = execute(&stdout).trim().to_owned();
        let expected_out = case.expected_stdout.as_deref().unwrap();
        assert_eq!(actual_out, expected_out, "{}: stdout mismatch", case.id);
    }
}

/// Opt-in check against upstream ClojureScript 1.12.134 (requires `clojure`
/// and Node). Run with:
/// `cargo test --test compiler porting_guide::upstream_clojurescript_1_12_134_matches_guide -- --ignored`
#[test]
#[ignore]
fn upstream_clojurescript_1_12_134_matches_guide() {
    let cases = extract_cases();
    let portable: Vec<&PortingCase> = cases.iter().filter(|c| c.cljs_expect.is_some()).collect();
    assert_eq!(
        portable.len(),
        7,
        "expected 7 upstream-portable cases in docs/porting.md"
    );

    for case in portable {
        let (dir, roots) = materialize_case(case);
        let out_dir = dir.join("cljs-out");
        let paths_edn: Vec<String> = roots
            .iter()
            .map(|r| format!("{:?}", r.display().to_string()))
            .collect();
        let deps = format!(
            "{{:paths [{}] :deps {{org.clojure/clojurescript {{:mvn/version \"{CLJS_VERSION}\"}}}}}}",
            paths_edn.join(" ")
        );
        let output = Command::new("clojure")
            .args([
                "-Sdeps",
                &deps,
                "-M",
                "-m",
                "cljs.main",
                "-d",
                &out_dir.display().to_string(),
                "-re",
                "node",
                "-e",
                &format!("(require (quote {}))", case.entry),
            ])
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            output.status.success(),
            "{}: ClojureScript {CLJS_VERSION} failed:\nstdout:\n{stdout}\nstderr:\n{stderr}",
            case.id
        );
        // Ensure upstream produced no compiler warnings (ignoring Clojure CLI's
        // external `:paths` notice).
        let cljs_warnings: Vec<&str> = stderr
            .lines()
            .filter(|line| {
                line.contains("WARNING:") && !line.contains("Use of :paths external to the project")
            })
            .collect();
        assert!(
            cljs_warnings.is_empty(),
            "{}: unexpected ClojureScript {CLJS_VERSION} warnings: {cljs_warnings:?}",
            case.id
        );
        let expected = case.cljs_expect.as_deref().unwrap();
        assert_eq!(
            stdout.trim(),
            expected,
            "{}: ClojureScript {CLJS_VERSION} stdout mismatch",
            case.id
        );
    }
}
