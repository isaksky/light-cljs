//! Unit tests for the shared `research/` resolver (`tests/support/research.rs`).
use crate::research::{
    DIR_ENV, REFERENCE_CHECKOUT_ENV, candidate_roots, clojurescript_checkout, main_checkout_of,
    read_to_string, resolve_in,
};
use crate::temp_dir::TempDir;
use std::{ffi::OsStr, fs, path::Path, process::Command};

fn write_file(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

#[test]
fn current_checkout_takes_precedence_over_main_checkout() {
    let sandbox = TempDir::new("research-precedence");
    let main = sandbox.join("main");
    let worktree = sandbox.join("wt");
    let admin = main.join(".git/worktrees/wt");
    fs::create_dir_all(&admin).unwrap();
    write_file(&admin.join("commondir"), "../..\n");
    write_file(
        &worktree.join(".git"),
        &format!("gitdir: {}\n", admin.display()),
    );

    write_file(&main.join("research/clojurescript/sample.cljs"), "main");
    write_file(
        &worktree.join("research/clojurescript/sample.cljs"),
        "local",
    );

    // Main checkout (.git is a directory): resolves directly from <main>/research.
    assert_eq!(main_checkout_of(&main), None);
    let main_resolved = resolve_in(&main, None, Path::new("clojurescript/sample.cljs"), false)
        .expect("main checkout research file should resolve");
    assert_eq!(fs::read_to_string(main_resolved).unwrap(), "main");

    let resolved = resolve_in(
        &worktree,
        None,
        Path::new("clojurescript/sample.cljs"),
        false,
    )
    .expect("local research file should resolve");
    assert_eq!(fs::read_to_string(resolved).unwrap(), "local");
}

#[test]
fn linked_worktree_falls_back_to_main_checkout_absolute_and_relative() {
    for use_relative in [false, true] {
        let sandbox = TempDir::new("research-worktree");
        let main = sandbox.join("main");
        let worktree = sandbox.join("wt");
        let admin = main.join(".git/worktrees/wt");
        fs::create_dir_all(&admin).unwrap();
        write_file(&admin.join("commondir"), "../..\n");
        let gitdir = if use_relative {
            "../main/.git/worktrees/wt".to_owned()
        } else {
            admin.display().to_string()
        };
        write_file(&worktree.join(".git"), &format!("gitdir: {gitdir}\n"));
        write_file(
            &main.join("research/clojurescript/src/test/cljs/sample.cljs"),
            "from-main",
        );

        let discovered = main_checkout_of(&worktree).expect("main checkout discovered");
        assert_eq!(discovered, fs::canonicalize(&main).unwrap());

        let resolved = resolve_in(
            &worktree,
            None,
            Path::new("clojurescript/src/test/cljs/sample.cljs"),
            false,
        )
        .expect("main research file should resolve");
        assert_eq!(fs::read_to_string(resolved).unwrap(), "from-main");
    }
}

#[test]
fn non_git_copy_and_bare_repo_do_not_invent_a_main_checkout() {
    let sandbox = TempDir::new("research-nongit");
    let copy = sandbox.join("exported-tree");
    fs::create_dir_all(&copy).unwrap();
    assert_eq!(main_checkout_of(&copy), None);
    assert_eq!(
        resolve_in(&copy, None, Path::new("clojurescript/sample.cljs"), false),
        None
    );

    // Bare repo: commondir resolves to `repo.git`, not `.git`.
    let bare = sandbox.join("repo.git");
    let wt = sandbox.join("wt");
    let admin = bare.join("worktrees/wt");
    fs::create_dir_all(&admin).unwrap();
    write_file(&admin.join("commondir"), "../..\n");
    write_file(&wt.join(".git"), &format!("gitdir: {}\n", admin.display()));
    write_file(&sandbox.join("research/clojurescript/sample.cljs"), "wrong");
    assert_eq!(main_checkout_of(&wt), None);
    assert_eq!(
        resolve_in(&wt, None, Path::new("clojurescript/sample.cljs"), false),
        None
    );
}

#[test]
fn env_override_disables_fallback_when_missing_or_empty() {
    let sandbox = TempDir::new("research-override");
    let checkout = sandbox.join("repo");
    write_file(
        &checkout.join("research/clojurescript/sample.cljs"),
        "local",
    );
    let custom = sandbox.join("custom");
    write_file(&custom.join("clojurescript/sample.cljs"), "custom");

    // Override pointing to a real dir wins over local checkout.
    let resolved = resolve_in(
        &checkout,
        Some(custom.as_os_str()),
        Path::new("clojurescript/sample.cljs"),
        false,
    )
    .expect("override should resolve");
    assert_eq!(fs::read_to_string(resolved).unwrap(), "custom");

    // Override pointing nowhere returns None (no fallback to checkout/research).
    let missing = sandbox.join("does-not-exist");
    assert_eq!(
        resolve_in(
            &checkout,
            Some(missing.as_os_str()),
            Path::new("clojurescript/sample.cljs"),
            false,
        ),
        None
    );

    // Empty override produces no candidate roots.
    assert!(candidate_roots(&checkout, Some(OsStr::new(""))).is_empty());
    assert_eq!(
        resolve_in(
            &checkout,
            Some(OsStr::new("")),
            Path::new("clojurescript/sample.cljs"),
            false,
        ),
        None
    );
}

#[test]
#[should_panic(expected = "refusing to read .clj file")]
fn refuses_clj_files() {
    let _ = read_to_string("clojurescript/src/main/clojure/cljs/core.clj");
}

#[test]
#[ignore = "invoked in a child process by missing_research_prints_skip_line_and_passes; passes elsewhere"]
fn missing_research_child() {
    match std::env::var("LIGHT_CLJS_RESEARCH_CHILD_MODE").as_deref() {
        Ok("reference") => {
            if clojurescript_checkout().is_none() {
                return;
            }
            panic!("expected reference checkout to be missing");
        }
        Ok("file") => {
            if read_to_string("clojurescript/src/test/cljs/cljs/async_await_test.cljs").is_none() {
                return;
            }
            panic!("expected research file to be missing under empty override");
        }
        _ => {}
    }
}

#[test]
fn missing_research_prints_skip_line_and_passes() {
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "research_paths::missing_research_child",
            "--exact",
            "--ignored",
            "--nocapture",
        ])
        .env("LIGHT_CLJS_RESEARCH_CHILD_MODE", "file")
        .env(DIR_ENV, "")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stdout}\n{stderr}");
    assert!(
        stderr.contains(
            "SKIPPED: missing research/clojurescript/src/test/cljs/cljs/async_await_test.cljs"
        ),
        "{stdout}\n{stderr}"
    );

    let ref_output = Command::new(std::env::current_exe().unwrap())
        .args([
            "research_paths::missing_research_child",
            "--exact",
            "--ignored",
            "--nocapture",
        ])
        .env("LIGHT_CLJS_RESEARCH_CHILD_MODE", "reference")
        .env(REFERENCE_CHECKOUT_ENV, "/nonexistent-light-cljs-reference")
        .output()
        .unwrap();
    let ref_stdout = String::from_utf8_lossy(&ref_output.stdout);
    let ref_stderr = String::from_utf8_lossy(&ref_output.stderr);
    assert!(ref_output.status.success(), "{ref_stdout}\n{ref_stderr}");
    assert!(
        ref_stderr.contains(
            "SKIPPED: missing LIGHT_CLJS_REFERENCE_CHECKOUT at /nonexistent-light-cljs-reference"
        ),
        "{ref_stdout}\n{ref_stderr}"
    );
}

#[test]
fn distinguishes_files_and_directories() {
    let sandbox = TempDir::new("research-kinds");
    let checkout = sandbox.join("repo");
    write_file(&checkout.join("research/clojurescript/sample.cljs"), "ok");

    assert!(resolve_in(&checkout, None, Path::new("clojurescript"), true).is_some());
    assert!(resolve_in(&checkout, None, Path::new("clojurescript"), false).is_none());
    assert!(
        resolve_in(
            &checkout,
            None,
            Path::new("clojurescript/sample.cljs"),
            false
        )
        .is_some()
    );
    assert!(
        resolve_in(
            &checkout,
            None,
            Path::new("clojurescript/sample.cljs"),
            true
        )
        .is_none()
    );
}
