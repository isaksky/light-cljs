//! Unit tests for the shared `research/` resolver (`tests/support/research.rs`).
use crate::research::{
    DIR_ENV, REFERENCE_CHECKOUT_ENV, REQUIRE_ENV, candidate_roots, main_checkout_of,
    read_to_string, require_clojurescript_checkout, require_dir, require_read_to_string,
    resolve_in,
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
fn empty_worktree_subdir_falls_through_to_main_checkout() {
    let sandbox = TempDir::new("research-stale-empty");
    let main = sandbox.join("main");
    let worktree = sandbox.join("wt");
    let admin = main.join(".git/worktrees/wt");
    fs::create_dir_all(&admin).unwrap();
    write_file(&admin.join("commondir"), "../..\n");
    write_file(
        &worktree.join(".git"),
        &format!("gitdir: {}\n", admin.display()),
    );

    // Stale empty checkout directory in the worktree; populated checkout in main.
    fs::create_dir_all(worktree.join("research/clojurescript")).unwrap();
    write_file(
        &main.join("research/clojurescript/src/test/cljs/sample.cljs"),
        "from-main",
    );

    let resolved_dir = resolve_in(&worktree, None, Path::new("clojurescript"), true)
        .expect("populated main directory should win over empty worktree directory");
    assert_eq!(
        fs::canonicalize(resolved_dir).unwrap(),
        fs::canonicalize(main.join("research/clojurescript")).unwrap()
    );

    let resolved_file = resolve_in(
        &worktree,
        None,
        Path::new("clojurescript/src/test/cljs/sample.cljs"),
        false,
    )
    .expect("main file should win over empty worktree directory");
    assert_eq!(fs::read_to_string(resolved_file).unwrap(), "from-main");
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
fn existing_env_override_disables_fallback_even_when_empty() {
    let sandbox = TempDir::new("research-override");
    let checkout = sandbox.join("repo");
    write_file(
        &checkout.join("research/clojurescript/sample.cljs"),
        "local",
    );
    let custom = sandbox.join("custom");
    write_file(&custom.join("clojurescript/sample.cljs"), "custom");

    // Override pointing to a populated dir wins over local checkout.
    let resolved = resolve_in(
        &checkout,
        Some(custom.as_os_str()),
        Path::new("clojurescript/sample.cljs"),
        false,
    )
    .expect("override should resolve");
    assert_eq!(fs::read_to_string(resolved).unwrap(), "custom");

    // Existing empty override dir returns None (no fallback to checkout/research).
    let empty = sandbox.join("empty");
    fs::create_dir_all(&empty).unwrap();
    assert_eq!(
        candidate_roots(&checkout, Some(empty.as_os_str())),
        vec![empty.clone()]
    );
    assert_eq!(
        resolve_in(
            &checkout,
            Some(empty.as_os_str()),
            Path::new("clojurescript/sample.cljs"),
            false,
        ),
        None
    );
}

#[test]
#[should_panic(expected = "LIGHT_CLJS_RESEARCH_DIR points to a missing directory")]
fn missing_env_override_dir_panics() {
    let sandbox = TempDir::new("research-override-missing");
    let missing = sandbox.join("does-not-exist");
    let _ = candidate_roots(&sandbox, Some(missing.as_os_str()));
}

#[test]
#[should_panic(expected = "LIGHT_CLJS_RESEARCH_DIR points to a missing directory")]
fn empty_env_override_string_panics() {
    let sandbox = TempDir::new("research-override-empty-string");
    let _ = candidate_roots(&sandbox, Some(OsStr::new("")));
}

#[test]
#[should_panic(expected = "refusing to read .clj file")]
fn refuses_clj_files() {
    let _ = read_to_string("clojurescript/src/main/clojure/cljs/core.clj");
}

#[test]
#[ignore = "invoked in a child process by research_paths child-process tests; passes elsewhere"]
fn research_child() {
    match std::env::var("LIGHT_CLJS_RESEARCH_CHILD_MODE").as_deref() {
        Ok("optional-file") => {
            if read_to_string("clojurescript/src/test/cljs/cljs/async_await_test.cljs").is_none() {
                return;
            }
            panic!("expected research file to be missing under empty override dir");
        }
        Ok("require-file") => {
            let _ =
                require_read_to_string("clojurescript/src/test/cljs/data_readers_test/core.cljc");
        }
        Ok("require-dir") => {
            let _ = require_dir("shadow-credibility/projects/workload-200k-seed42");
        }
        Ok("require-reference") => {
            let _ = require_clojurescript_checkout();
        }
        _ => {}
    }
}

fn run_child(
    mode: &str,
    research_dir: Option<&Path>,
    reference_checkout: Option<&Path>,
    require_research: Option<&str>,
) -> std::process::Output {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "research_paths::research_child",
            "--exact",
            "--ignored",
            "--nocapture",
        ])
        .env("LIGHT_CLJS_RESEARCH_CHILD_MODE", mode);
    match research_dir {
        Some(path) => command.env(DIR_ENV, path),
        None => command.env_remove(DIR_ENV),
    };
    match reference_checkout {
        Some(path) => command.env(REFERENCE_CHECKOUT_ENV, path),
        None => command.env_remove(REFERENCE_CHECKOUT_ENV),
    };
    match require_research {
        Some(val) => command.env(REQUIRE_ENV, val),
        None => command.env_remove(REQUIRE_ENV),
    };
    command.output().unwrap()
}

#[test]
fn missing_research_skips_by_default_and_panics_when_required_or_misconfigured() {
    let empty = TempDir::new("research-empty");
    let missing = empty.join("does-not-exist");

    // 1. Existing empty override dir without LIGHT_CLJS_REQUIRE_RESEARCH skips cleanly.
    let skipped = run_child("optional-file", Some(empty.path()), None, None);
    let skipped_stderr = String::from_utf8_lossy(&skipped.stderr);
    assert!(
        skipped.status.success(),
        "{}\n{skipped_stderr}",
        String::from_utf8_lossy(&skipped.stdout)
    );
    assert!(
        skipped_stderr.contains(
            "SKIPPED: missing research/clojurescript/src/test/cljs/cljs/async_await_test.cljs"
        ),
        "{skipped_stderr}"
    );

    // 2. Same empty override dir WITH LIGHT_CLJS_REQUIRE_RESEARCH=1 panics with the same message.
    let guarded = run_child("optional-file", Some(empty.path()), None, Some("1"));
    let guarded_stderr = String::from_utf8_lossy(&guarded.stderr);
    assert!(
        !guarded.status.success(),
        "expected panic under {REQUIRE_ENV}=1"
    );
    assert!(
        guarded_stderr
            .contains("missing research/clojurescript/src/test/cljs/cljs/async_await_test.cljs")
            && guarded_stderr.contains(REQUIRE_ENV),
        "{guarded_stderr}"
    );

    // 3. Non-existent LIGHT_CLJS_RESEARCH_DIR panics even without LIGHT_CLJS_REQUIRE_RESEARCH.
    let bad_dir = run_child("optional-file", Some(&missing), None, None);
    let bad_dir_stderr = String::from_utf8_lossy(&bad_dir.stderr);
    assert!(
        !bad_dir.status.success(),
        "expected panic for bad {DIR_ENV}"
    );
    assert!(
        bad_dir_stderr.contains("LIGHT_CLJS_RESEARCH_DIR points to a missing directory"),
        "{bad_dir_stderr}"
    );

    // 4. Non-existent LIGHT_CLJS_REFERENCE_CHECKOUT panics clearly.
    let bad_ref = run_child("require-reference", None, Some(&missing), None);
    let bad_ref_stderr = String::from_utf8_lossy(&bad_ref.stderr);
    assert!(
        !bad_ref.status.success(),
        "expected panic for bad {REFERENCE_CHECKOUT_ENV}"
    );
    assert!(
        bad_ref_stderr.contains("LIGHT_CLJS_REFERENCE_CHECKOUT points to a missing directory"),
        "{bad_ref_stderr}"
    );

    // 5. Opt-in #[ignore] helpers fail rather than skip when research is absent.
    for (mode, expected) in [
        (
            "require-file",
            "missing research/clojurescript/src/test/cljs/data_readers_test/core.cljc",
        ),
        (
            "require-dir",
            "missing research/shadow-credibility/projects/workload-200k-seed42",
        ),
        ("require-reference", "missing research/clojurescript"),
    ] {
        let out = run_child(mode, Some(empty.path()), None, None);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{mode} should fail when missing");
        assert!(stderr.contains(expected), "{mode}: {stderr}");
    }
}

#[test]
fn distinguishes_files_and_non_empty_directories() {
    let sandbox = TempDir::new("research-kinds");
    let checkout = sandbox.join("repo");
    write_file(&checkout.join("research/clojurescript/sample.cljs"), "ok");
    fs::create_dir_all(checkout.join("research/empty-dir")).unwrap();

    assert!(resolve_in(&checkout, None, Path::new("clojurescript"), true).is_some());
    assert!(resolve_in(&checkout, None, Path::new("clojurescript"), false).is_none());
    assert!(resolve_in(&checkout, None, Path::new("empty-dir"), true).is_none());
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
