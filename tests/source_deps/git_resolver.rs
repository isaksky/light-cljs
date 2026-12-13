//! Integration tests for pinned Git library caching, tag verification,
//! `:deps/root` subdirectory selection, path confinement, concurrent fetches,
//! interrupted-write recovery, offline reuse, and end-to-end CLI integration.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Barrier},
    thread,
};

use light_cljs::{
    dependency_graph::GraphResolveErrorKind,
    git_resolver::{CacheStatus, DEPS_CACHE_ENV, GitResolveErrorKind, GitResolver},
    library_manifest::{GitCoordinate, LibraryName},
    local_resolver::LocalResolveErrorKind,
    source_deps::{MetadataLoadError, ResolveError, ResolveOptions, resolve_manifest_with_options},
};

use crate::temp_dir::TempDir;

// ---------------------------------------------------------------------------
// Fixture helpers

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(path, contents).expect("write fixture file");
}

fn run_git(repo: &Path, args: &[&str]) -> String {
    let mut cmd = Command::new("git");
    for var in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_INDEX_FILE",
    ] {
        cmd.env_remove(var);
    }
    let output = cmd
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .expect("spawn git");
    assert!(
        output.status.success(),
        "git -C {} {:?} failed:\nstdout: {}\nstderr: {}",
        repo.display(),
        args,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn init_repo(dir: &Path) {
    fs::create_dir_all(dir).expect("create repo dir");
    run_git(dir, &["init", "-b", "main"]);
    run_git(dir, &["config", "user.email", "test@light-cljs.example"]);
    run_git(dir, &["config", "user.name", "Light CLJS Test"]);
    run_git(dir, &["config", "commit.gpgsign", "false"]);
    run_git(dir, &["config", "tag.gpgsign", "false"]);
}

fn commit_all(repo: &Path, message: &str) -> String {
    run_git(repo, &["add", "-A"]);
    run_git(repo, &["commit", "-m", message]);
    run_git(repo, &["rev-parse", "HEAD"])
}

fn file_url(path: &Path) -> String {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let text = canonical.to_string_lossy().replace('\\', "/");
    if text.starts_with('/') {
        format!("file://{text}")
    } else {
        format!("file:///{text}")
    }
}

fn lib(name: &str) -> LibraryName {
    LibraryName::parse(name).expect("valid library name")
}

fn light_cljs_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_light-cljs"))
}

// ---------------------------------------------------------------------------
// 1. Pinned commits (full & short SHA, non-HEAD, feature branch) + offline reuse

#[test]
fn fetches_pinned_full_and_short_commits_and_reuses_cache_offline() {
    let tmp = TempDir::new("git-pinned-offline");
    let repo = tmp.join("repo");
    let cache = tmp.join("cache");
    init_repo(&repo);

    write_file(&repo.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &repo.join("src/acme/lib.cljs"),
        "(ns acme.lib)\n(def version 1)\n",
    );
    let sha1 = commit_all(&repo, "v1");

    write_file(
        &repo.join("src/acme/lib.cljs"),
        "(ns acme.lib)\n(def version 2)\n",
    );
    let sha2 = commit_all(&repo, "v2");

    // Create a commit on a separate branch not reachable from main.
    run_git(&repo, &["checkout", "-b", "feature-x"]);
    write_file(
        &repo.join("src/acme/lib.cljs"),
        "(ns acme.lib)\n(def version :feature)\n",
    );
    let sha_feature = commit_all(&repo, "feature");
    run_git(&repo, &["checkout", "main"]);

    let url = file_url(&repo);
    let resolver = GitResolver::new(&cache);

    // Fetch non-HEAD commit sha1 by full SHA.
    let coord_full = GitCoordinate {
        url: url.clone(),
        sha: sha1.clone(),
        tag: None,
        deps_root: None,
    };
    let resolved_full = resolver
        .resolve_library(&lib("acme/lib"), &coord_full)
        .expect("resolve sha1 by full SHA");
    assert_eq!(resolved_full.checkout.cache_status, CacheStatus::Fetched);
    assert_eq!(resolved_full.checkout.full_sha, sha1);
    assert!(
        !resolved_full.checkout.checkout_dir.join(".git").exists(),
        "published checkout tree must not contain .git metadata"
    );
    assert_eq!(
        fs::read_to_string(
            resolved_full
                .checkout
                .checkout_dir
                .join("src/acme/lib.cljs")
        )
        .expect("read checked out file"),
        "(ns acme.lib)\n(def version 1)\n"
    );
    assert_eq!(
        resolved_full.source_roots,
        vec![resolved_full.checkout.checkout_dir.join("src")]
    );

    // Resolve sha1 by 7-char abbreviated SHA: reuses the exact same checkout dir.
    let coord_short = GitCoordinate {
        url: url.clone(),
        sha: sha1[..7].to_owned(),
        tag: None,
        deps_root: None,
    };
    let resolved_short = resolver
        .resolve_library(&lib("acme/lib"), &coord_short)
        .expect("resolve sha1 by short SHA");
    assert_eq!(resolved_short.checkout.full_sha, sha1);
    assert_eq!(
        resolved_short.checkout.checkout_dir,
        resolved_full.checkout.checkout_dir
    );

    // Resolve feature-branch commit by short SHA (tests unshallow + branch ref fetch).
    let coord_feature = GitCoordinate {
        url: url.clone(),
        sha: sha_feature[..8].to_owned(),
        tag: None,
        deps_root: None,
    };
    let resolved_feature = resolver
        .resolve_library(&lib("acme/lib"), &coord_feature)
        .expect("resolve feature branch commit by short SHA");
    assert_eq!(resolved_feature.checkout.full_sha, sha_feature);
    assert_eq!(
        fs::read_to_string(
            resolved_feature
                .checkout
                .checkout_dir
                .join("src/acme/lib.cljs")
        )
        .expect("read feature file"),
        "(ns acme.lib)\n(def version :feature)\n"
    );
    assert_ne!(sha1, sha2);

    // Delete the source repository AND point git_program at a nonexistent binary
    // to prove warm lookups are 100% offline with zero Git invocations.
    fs::remove_dir_all(&repo).expect("remove source repo");
    let offline_resolver =
        GitResolver::new(&cache).with_git_program("/nonexistent/git-must-not-run");

    let hit_full = offline_resolver
        .resolve_library(&lib("acme/lib"), &coord_full)
        .expect("offline full SHA hit");
    assert_eq!(hit_full.checkout.cache_status, CacheStatus::Hit);
    assert_eq!(
        hit_full.checkout.checkout_dir,
        resolved_full.checkout.checkout_dir
    );

    let hit_short = offline_resolver
        .resolve_library(&lib("acme/lib"), &coord_short)
        .expect("offline short SHA hit");
    assert_eq!(hit_short.checkout.cache_status, CacheStatus::Hit);
    assert_eq!(
        hit_short.checkout.checkout_dir,
        resolved_full.checkout.checkout_dir
    );

    let hit_feature = offline_resolver
        .resolve_library(&lib("acme/lib"), &coord_feature)
        .expect("offline feature SHA hit");
    assert_eq!(hit_feature.checkout.cache_status, CacheStatus::Hit);
    assert_eq!(hit_feature.checkout.full_sha, sha_feature);
}

// ---------------------------------------------------------------------------
// 2. Lightweight & annotated tag verification + tag mismatch & missing tags

#[test]
fn verifies_lightweight_and_annotated_tags_and_reuses_offline() {
    let tmp = TempDir::new("git-tags-ok");
    let repo = tmp.join("repo");
    let cache = tmp.join("cache");
    init_repo(&repo);

    write_file(&repo.join("src/t/core.cljs"), "(ns t.core)\n(def v 1)\n");
    let sha1 = commit_all(&repo, "release 1");
    run_git(&repo, &["tag", "v1.0.0"]);

    write_file(&repo.join("src/t/core.cljs"), "(ns t.core)\n(def v 2)\n");
    let sha2 = commit_all(&repo, "release 2");
    run_git(&repo, &["tag", "-a", "v2.0.0", "-m", "Annotated release 2"]);

    let url = file_url(&repo);
    let resolver = GitResolver::new(&cache);

    let light = GitCoordinate {
        url: url.clone(),
        sha: sha1.clone(),
        tag: Some("v1.0.0".into()),
        deps_root: None,
    };
    let r1 = resolver
        .resolve_checkout(&light)
        .expect("verify lightweight tag");
    assert_eq!(r1.cache_status, CacheStatus::Fetched);
    assert_eq!(r1.full_sha, sha1);

    let annotated_short = GitCoordinate {
        url: url.clone(),
        sha: sha2[..9].to_owned(),
        tag: Some("v2.0.0".into()),
        deps_root: None,
    };
    let r2 = resolver
        .resolve_checkout(&annotated_short)
        .expect("verify annotated tag with short SHA");
    assert_eq!(r2.cache_status, CacheStatus::Fetched);
    assert_eq!(r2.full_sha, sha2);

    // Offline reuse after deleting source repository and disabling git.
    fs::remove_dir_all(&repo).expect("remove repo");
    let offline = GitResolver::new(&cache).with_git_program("/nonexistent/git-offline");
    assert_eq!(
        offline
            .resolve_checkout(&light)
            .expect("offline lightweight tag hit")
            .cache_status,
        CacheStatus::Hit
    );
    assert_eq!(
        offline
            .resolve_checkout(&annotated_short)
            .expect("offline annotated tag hit")
            .cache_status,
        CacheStatus::Hit
    );
}

#[test]
fn rejects_tag_mismatch_missing_tag_and_non_commit_tag() {
    let tmp = TempDir::new("git-tags-mismatch");
    let repo = tmp.join("repo");
    let cache = tmp.join("cache");
    init_repo(&repo);

    write_file(&repo.join("src/a.cljs"), "(ns a)\n");
    let sha1 = commit_all(&repo, "c1");
    run_git(&repo, &["tag", "v1"]);

    write_file(&repo.join("src/b.cljs"), "(ns b)\n");
    let sha2 = commit_all(&repo, "c2");
    run_git(&repo, &["tag", "-a", "v2", "-m", "v2"]);

    // Tag pointing to a blob object rather than a commit.
    let blob_sha = run_git(&repo, &["rev-parse", "HEAD:src/a.cljs"]);
    run_git(&repo, &["tag", "blob-only", &blob_sha]);

    let url = file_url(&repo);
    let resolver = GitResolver::new(&cache);

    // 1. Tag points to a different commit -> TagMismatch, and checkout is NOT published.
    let mismatch = resolver
        .resolve_checkout(&GitCoordinate {
            url: url.clone(),
            sha: sha1.clone(),
            tag: Some("v2".into()),
            deps_root: None,
        })
        .unwrap_err();
    match mismatch.kind() {
        GitResolveErrorKind::TagMismatch {
            tag,
            expected_sha,
            actual_sha,
            ..
        } => {
            assert_eq!(tag, "v2");
            assert_eq!(expected_sha, &sha1);
            assert_eq!(actual_sha, &sha2);
        }
        other => panic!("expected TagMismatch, got {other:?}"),
    }
    assert!(
        !resolver.checkout_dir_for(&url, &sha1).exists(),
        "failed tag verification must not publish a checkout"
    );

    // 2. Missing tag -> TagNotFound.
    let missing = resolver
        .resolve_checkout(&GitCoordinate {
            url: url.clone(),
            sha: sha1.clone(),
            tag: Some("v999".into()),
            deps_root: None,
        })
        .unwrap_err();
    assert!(
        matches!(
            missing.kind(),
            GitResolveErrorKind::TagNotFound { tag, .. } if tag == "v999"
        ),
        "expected TagNotFound, got {missing:?}"
    );

    // 3. Tag pointing to a non-commit blob -> TagMismatch.
    let blob_err = resolver
        .resolve_checkout(&GitCoordinate {
            url: url.clone(),
            sha: sha1.clone(),
            tag: Some("blob-only".into()),
            deps_root: None,
        })
        .unwrap_err();
    assert!(
        matches!(blob_err.kind(), GitResolveErrorKind::TagMismatch { .. }),
        "expected TagMismatch for blob tag, got {blob_err:?}"
    );

    // 4. Warm checkout (fetched without tag) MUST still verify a newly supplied tag.
    let warm = resolver
        .resolve_checkout(&GitCoordinate {
            url: url.clone(),
            sha: sha1.clone(),
            tag: None,
            deps_root: None,
        })
        .expect("fetch sha1 without tag");
    assert_eq!(warm.full_sha, sha1);

    let warm_mismatch = resolver
        .resolve_checkout(&GitCoordinate {
            url: url.clone(),
            sha: sha1.clone(),
            tag: Some("v2".into()),
            deps_root: None,
        })
        .unwrap_err();
    assert!(
        matches!(
            warm_mismatch.kind(),
            GitResolveErrorKind::TagMismatch { tag, actual_sha, .. }
                if tag == "v2" && actual_sha == &sha2
        ),
        "warm checkout must not skip unverified tag check: {warm_mismatch:?}"
    );

    // Supplying the matching tag verifies and caches the tag for subsequent offline reuse.
    let warm_match = resolver
        .resolve_checkout(&GitCoordinate {
            url: url.clone(),
            sha: sha1.clone(),
            tag: Some("v1".into()),
            deps_root: None,
        })
        .expect("verify matching tag on already-cached checkout");
    assert_eq!(warm_match.checkout_dir, warm.checkout_dir);

    fs::remove_dir_all(&repo).expect("delete repo");
    let offline = GitResolver::new(&cache).with_git_program("/nonexistent/git");
    let hit = offline
        .resolve_checkout(&GitCoordinate {
            url,
            sha: sha1,
            tag: Some("v1".into()),
            deps_root: None,
        })
        .expect("verified tag works offline");
    assert_eq!(hit.cache_status, CacheStatus::Hit);
}

// ---------------------------------------------------------------------------
// 3. `:deps/root` subdirectories, manifest selection, and source-only checkouts

#[test]
fn resolves_deps_root_subdirectories_and_manifests() {
    let tmp = TempDir::new("git-deps-root");
    let repo = tmp.join("monorepo");
    let cache = tmp.join("cache");
    init_repo(&repo);

    // Root manifest (should NOT be read when :deps/root selects a subdir).
    write_file(&repo.join("deps.edn"), "{:paths [\"wrong-root\"]}\n");
    write_file(
        &repo.join("libs/alpha/deps.edn"),
        "{:paths [\"src\" \"extra\"]}\n",
    );
    write_file(
        &repo.join("libs/alpha/src/alpha/core.cljs"),
        "(ns alpha.core)\n",
    );
    write_file(
        &repo.join("libs/alpha/extra/alpha/extra.cljs"),
        "(ns alpha.extra)\n",
    );

    // Defaulted :paths (omitted -> src).
    write_file(&repo.join("libs/beta/deps.edn"), "{}\n");
    write_file(
        &repo.join("libs/beta/src/beta/core.cljs"),
        "(ns beta.core)\n",
    );

    // Explicit empty :paths [].
    write_file(&repo.join("libs/empty/deps.edn"), "{:paths []}\n");

    // Source-only subdirectory (no deps.edn, has src/).
    write_file(
        &repo.join("libs/source-only/src/so/core.cljs"),
        "(ns so.core)\n",
    );

    // Subdirectory with neither deps.edn nor src/.
    write_file(&repo.join("libs/no-src/README.md"), "empty\n");

    // Malformed manifest inside subdirectory.
    write_file(&repo.join("libs/broken/deps.edn"), "{:paths 123}\n");

    // Regular file at :deps/root path.
    write_file(&repo.join("libs/not-a-dir.txt"), "hello\n");

    let sha = commit_all(&repo, "monorepo layout");
    let url = file_url(&repo);
    let resolver = GitResolver::new(&cache);

    let alpha = resolver
        .resolve_library(
            &lib("mono/alpha"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/alpha".into()),
            },
        )
        .expect("resolve libs/alpha");
    assert_eq!(alpha.checkout.cache_status, CacheStatus::Fetched);
    assert_eq!(
        alpha.checkout.library_dir,
        alpha.checkout.checkout_dir.join("libs/alpha")
    );
    assert_eq!(
        alpha.source_roots,
        vec![
            alpha.checkout.library_dir.join("src"),
            alpha.checkout.library_dir.join("extra"),
        ]
    );

    // Second subdirectory in the same commit hits the cache immediately.
    let beta = resolver
        .resolve_library(
            &lib("mono/beta"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("./libs/beta/".into()),
            },
        )
        .expect("resolve libs/beta");
    assert_eq!(beta.checkout.cache_status, CacheStatus::Hit);
    assert_eq!(beta.checkout.checkout_dir, alpha.checkout.checkout_dir);
    assert_eq!(
        beta.source_roots,
        vec![beta.checkout.library_dir.join("src")]
    );

    let empty = resolver
        .resolve_library(
            &lib("mono/empty"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/empty".into()),
            },
        )
        .expect("resolve libs/empty");
    assert!(empty.source_roots.is_empty());

    let source_only = resolver
        .resolve_library(
            &lib("mono/source-only"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/source-only".into()),
            },
        )
        .expect("resolve source-only subdir");
    assert!(source_only.manifest.is_none());
    assert_eq!(
        source_only.source_roots,
        vec![source_only.checkout.library_dir.join("src")]
    );

    // Error cases for subdirectories.
    let no_src_err = resolver
        .resolve_library(
            &lib("mono/no-src"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/no-src".into()),
            },
        )
        .unwrap_err();
    assert!(
        matches!(
            no_src_err.kind(),
            GitResolveErrorKind::MissingSourceOnlySrc { .. }
        ),
        "got {no_src_err:?}"
    );

    let broken_err = resolver
        .resolve_library(
            &lib("mono/broken"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/broken".into()),
            },
        )
        .unwrap_err();
    assert!(
        matches!(broken_err.kind(), GitResolveErrorKind::Manifest(_)),
        "got {broken_err:?}"
    );
    assert!(broken_err.to_string().contains(":paths must be a vector"));

    let missing_root = resolver
        .resolve_library(
            &lib("mono/missing"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/does-not-exist".into()),
            },
        )
        .unwrap_err();
    assert!(
        matches!(
            missing_root.kind(),
            GitResolveErrorKind::MissingDepsRoot { deps_root, .. }
                if deps_root == "libs/does-not-exist"
        ),
        "got {missing_root:?}"
    );

    let file_root = resolver
        .resolve_library(
            &lib("mono/file"),
            &GitCoordinate {
                url,
                sha,
                tag: None,
                deps_root: Some("libs/not-a-dir.txt".into()),
            },
        )
        .unwrap_err();
    assert!(
        matches!(
            file_root.kind(),
            GitResolveErrorKind::DepsRootNotDirectory { deps_root, .. }
                if deps_root == "libs/not-a-dir.txt"
        ),
        "got {file_root:?}"
    );
}

// ---------------------------------------------------------------------------
// 4. Invalid paths, checkout confinement, symlink escapes, argument arrays

#[test]
fn rejects_invalid_inputs_path_escapes_and_shell_injection() {
    let tmp = TempDir::new("git-invalid-paths");
    let cache = tmp.join("cache");
    // Use a nonexistent git binary for upfront validation tests to prove
    // invalid coordinates fail before invoking Git.
    let no_git = GitResolver::new(&cache).with_git_program("/nonexistent/git");

    for bad_url in [
        "",
        "   ",
        "--upload-pack=evil",
        "-u",
        "ext::sh -c id",
        "a\nb",
    ] {
        let err = no_git
            .resolve_checkout(&GitCoordinate {
                url: bad_url.into(),
                sha: "0123456".into(),
                tag: None,
                deps_root: None,
            })
            .unwrap_err();
        assert!(
            matches!(err.kind(), GitResolveErrorKind::InvalidUrl { .. }),
            "url {bad_url:?} -> {err:?}"
        );
    }

    for bad_sha in [
        "",
        "abc123",
        "main",
        "0123456789abcdef0123456789abcdef012345678",
    ] {
        let err = no_git
            .resolve_checkout(&GitCoordinate {
                url: "file:///repo".into(),
                sha: bad_sha.into(),
                tag: None,
                deps_root: None,
            })
            .unwrap_err();
        assert!(
            matches!(err.kind(), GitResolveErrorKind::InvalidSha { .. }),
            "sha {bad_sha:?} -> {err:?}"
        );
    }

    for bad_tag in [
        "",
        "-v1",
        "v1:refs/heads/main",
        "v1..v2",
        "v1*",
        "v1@{0}",
        "a/.hidden",
        "v1.lock",
        "a b",
    ] {
        let err = no_git
            .resolve_checkout(&GitCoordinate {
                url: "file:///repo".into(),
                sha: "0123456".into(),
                tag: Some(bad_tag.into()),
                deps_root: None,
            })
            .unwrap_err();
        assert!(
            matches!(err.kind(), GitResolveErrorKind::InvalidTag { .. }),
            "tag {bad_tag:?} -> {err:?}"
        );
    }

    for bad_root in ["", "../outside", "/etc/passwd", "C:\\outside", "a/../../b"] {
        let err = no_git
            .resolve_checkout(&GitCoordinate {
                url: "file:///repo".into(),
                sha: "0123456".into(),
                tag: None,
                deps_root: Some(bad_root.into()),
            })
            .unwrap_err();
        assert!(
            matches!(err.kind(), GitResolveErrorKind::InvalidDepsRoot { .. }),
            "deps_root {bad_root:?} -> {err:?}"
        );
    }

    // Create a repository whose path contains spaces and shell metacharacters
    // to prove Git is invoked via argument arrays rather than a shell.
    let tricky_repo = tmp.join("repo with spaces & $(echo nope)");
    init_repo(&tricky_repo);

    write_file(
        &tricky_repo.join("libs/ok/deps.edn"),
        "{:paths [\"src\"]}\n",
    );
    write_file(
        &tricky_repo.join("libs/ok/src/ok/core.cljs"),
        "(ns ok.core)\n",
    );

    write_file(
        &tricky_repo.join("libs/abs-path/deps.edn"),
        "{:paths [\"/etc\"]}\n",
    );
    write_file(
        &tricky_repo.join("libs/parent-escape/deps.edn"),
        "{:paths [\"../../../outside\"]}\n",
    );
    write_file(
        &tricky_repo.join("libs/missing-path/deps.edn"),
        "{:paths [\"no-such-dir\"]}\n",
    );
    write_file(
        &tricky_repo.join("libs/file-path/deps.edn"),
        "{:paths [\"README.md\"]}\n",
    );
    write_file(&tricky_repo.join("libs/file-path/README.md"), "not a dir\n");

    // Monorepo sibling :local/root (valid) and escaping :local/root (invalid).
    write_file(
        &tricky_repo.join("libs/sibling/deps.edn"),
        "{:paths [\"src\"]}\n",
    );
    write_file(
        &tricky_repo.join("libs/sibling/src/sib/core.cljs"),
        "(ns sib.core)\n",
    );
    write_file(
        &tricky_repo.join("libs/uses-sibling/deps.edn"),
        "{:paths [\"src\"] :deps {mono/sibling {:local/root \"../sibling\"}}}\n",
    );
    write_file(
        &tricky_repo.join("libs/uses-sibling/src/us/core.cljs"),
        "(ns us.core)\n",
    );
    write_file(
        &tricky_repo.join("libs/local-escape/deps.edn"),
        "{:paths [] :deps {evil/x {:local/root \"../../../outside\"}}}\n",
    );
    write_file(
        &tricky_repo.join("libs/local-abs/deps.edn"),
        "{:paths [] :deps {evil/x {:local/root \"/tmp\"}}}\n",
    );
    write_file(
        &tricky_repo.join("libs/mid/deps.edn"),
        "{:paths [] :deps {evil/x {:local/root \"../../../outside\"}}}\n",
    );
    write_file(
        &tricky_repo.join("libs/chain-escape/deps.edn"),
        "{:paths [] :deps {mono/mid {:local/root \"../mid\"}}}\n",
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let outside = tmp.join("outside-target");
        fs::create_dir_all(&outside).expect("create outside dir");
        write_file(&outside.join("deps.edn"), "{:paths [\"src\"]}\n");
        write_file(&outside.join("src/secret.cljs"), "(ns secret)\n");

        symlink(&outside, tricky_repo.join("escape-root")).expect("symlink escape-root");
        fs::create_dir_all(tricky_repo.join("libs/sym-manifest")).unwrap();
        symlink(
            outside.join("deps.edn"),
            tricky_repo.join("libs/sym-manifest/deps.edn"),
        )
        .expect("symlink deps.edn");
        write_file(
            &tricky_repo.join("libs/sym-src/deps.edn"),
            "{:paths [\"src\"]}\n",
        );
        symlink(outside.join("src"), tricky_repo.join("libs/sym-src/src")).expect("symlink src");
    }

    let sha = commit_all(&tricky_repo, "path tests");
    let url = tricky_repo.to_string_lossy().into_owned();
    let resolver = GitResolver::new(&cache);

    // Tricky path with spaces and shell characters resolves cleanly.
    let ok = resolver
        .resolve_library(
            &lib("mono/ok"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/ok".into()),
            },
        )
        .expect("repo path with spaces and shell chars succeeds via arg arrays");
    assert_eq!(ok.source_roots, vec![ok.checkout.library_dir.join("src")]);

    // Absolute :paths entry inside Git checkout -> PathEscapesCheckout.
    let abs_err = resolver
        .resolve_library(
            &lib("mono/abs"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/abs-path".into()),
            },
        )
        .unwrap_err();
    assert!(
        matches!(
            abs_err.kind(),
            GitResolveErrorKind::PathEscapesCheckout { .. }
        ),
        "got {abs_err:?}"
    );

    // Parent-dir escape in :paths -> PathEscapesCheckout.
    let parent_err = resolver
        .resolve_library(
            &lib("mono/parent"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/parent-escape".into()),
            },
        )
        .unwrap_err();
    assert!(
        matches!(
            parent_err.kind(),
            GitResolveErrorKind::PathEscapesCheckout { .. }
        ),
        "got {parent_err:?}"
    );

    // Missing :paths directory -> LocalSource(MissingSourceRoot).
    let missing_path_err = resolver
        .resolve_library(
            &lib("mono/missing-path"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/missing-path".into()),
            },
        )
        .unwrap_err();
    assert!(
        matches!(
            missing_path_err.kind(),
            GitResolveErrorKind::LocalSource(local)
                if matches!(local.kind(), LocalResolveErrorKind::MissingSourceRoot { .. })
        ),
        "got {missing_path_err:?}"
    );

    // Non-directory :paths entry -> LocalSource(SourceRootNotDirectory).
    let file_path_err = resolver
        .resolve_library(
            &lib("mono/file-path"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: Some("libs/file-path".into()),
            },
        )
        .unwrap_err();
    assert!(
        matches!(
            file_path_err.kind(),
            GitResolveErrorKind::LocalSource(local)
                if matches!(local.kind(), LocalResolveErrorKind::SourceRootNotDirectory { .. })
        ),
        "got {file_path_err:?}"
    );

    #[cfg(unix)]
    {
        for (name, sub) in [
            ("mono/sym-root", "escape-root"),
            ("mono/sym-manifest", "libs/sym-manifest"),
            ("mono/sym-src", "libs/sym-src"),
        ] {
            let err = resolver
                .resolve_library(
                    &lib(name),
                    &GitCoordinate {
                        url: url.clone(),
                        sha: sha.clone(),
                        tag: None,
                        deps_root: Some(sub.into()),
                    },
                )
                .unwrap_err();
            assert!(
                matches!(err.kind(), GitResolveErrorKind::PathEscapesCheckout { .. }),
                "symlink escape {name} ({sub}) expected PathEscapesCheckout, got {err:?}"
            );
        }
    }

    // Through source_deps: sibling :local/root inside the checkout works, while
    // direct and transitive :local/root escapes are rejected.
    let opts = ResolveOptions::new().with_git_cache_dir(&cache);
    let url_escaped = url.replace('\\', "\\\\").replace('"', "\\\"");

    let ok_app = tmp.join("app-sibling/deps.edn");
    write_file(
        &ok_app,
        &format!(
            "{{:paths [] :deps {{mono/uses-sibling {{:git/url \"{url_escaped}\" :git/sha \"{sha}\" :deps/root \"libs/uses-sibling\"}}}}}}\n"
        ),
    );
    let resolved_ok = resolve_manifest_with_options(&ok_app, &opts)
        .expect("in-checkout sibling local/root works");
    assert_eq!(resolved_ok.source_roots.len(), 2);
    assert!(resolved_ok.source_roots[0].ends_with("libs/uses-sibling/src"));
    assert!(resolved_ok.source_roots[1].ends_with("libs/sibling/src"));

    for (label, subdir) in [
        ("escape-direct", "libs/local-escape"),
        ("escape-abs", "libs/local-abs"),
        ("escape-transitive", "libs/chain-escape"),
    ] {
        let app = tmp.join(format!("app-{label}/deps.edn"));
        write_file(
            &app,
            &format!(
                "{{:paths [] :deps {{mono/bad {{:git/url \"{url_escaped}\" :git/sha \"{sha}\" :deps/root \"{subdir}\"}}}}}}\n"
            ),
        );
        let err = resolve_manifest_with_options(&app, &opts).unwrap_err();
        match err {
            ResolveError::Graph(graph_err) => match graph_err.kind() {
                GraphResolveErrorKind::Metadata {
                    source: MetadataLoadError::Git(git_err),
                    ..
                } => {
                    assert!(
                        matches!(
                            git_err.kind(),
                            GitResolveErrorKind::PathEscapesCheckout { .. }
                        ),
                        "{label}: expected PathEscapesCheckout, got {git_err:?}"
                    );
                }
                other => panic!("{label}: expected Git metadata error, got {other:?}"),
            },
            other => panic!("{label}: expected Graph error, got {other:?}"),
        }
    }
}

// ---------------------------------------------------------------------------
// 5. Concurrent fetches across threads

#[test]
fn handles_concurrent_fetches_without_corruption() {
    let tmp = TempDir::new("git-concurrent");
    let repo = tmp.join("repo");
    let cache = tmp.join("cache");
    init_repo(&repo);

    write_file(&repo.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(&repo.join("src/c/core.cljs"), "(ns c.core)\n(def n 1)\n");
    let sha1 = commit_all(&repo, "c1");
    run_git(&repo, &["tag", "-a", "v1", "-m", "v1"]);

    write_file(&repo.join("src/c/core.cljs"), "(ns c.core)\n(def n 2)\n");
    let sha2 = commit_all(&repo, "c2");

    let url = file_url(&repo);
    let workers = 8usize;
    let barrier = Arc::new(Barrier::new(workers));

    // All 8 threads race on the exact same commit + tag on a cold cache.
    let mut handles = Vec::with_capacity(workers);
    for _ in 0..workers {
        let barrier = Arc::clone(&barrier);
        let cache = cache.clone();
        let url = url.clone();
        let sha1 = sha1.clone();
        handles.push(thread::spawn(move || {
            let resolver = GitResolver::new(&cache);
            let coord = GitCoordinate {
                url,
                sha: sha1,
                tag: Some("v1".into()),
                deps_root: None,
            };
            barrier.wait();
            resolver
                .resolve_library(&lib("acme/c"), &coord)
                .expect("concurrent fetch must succeed")
        }));
    }

    let results: Vec<_> = handles
        .into_iter()
        .map(|h| h.join().expect("worker did not panic"))
        .collect();
    let expected_dir = &results[0].checkout.checkout_dir;
    let fetched_count = results
        .iter()
        .filter(|r| r.checkout.cache_status == CacheStatus::Fetched)
        .count();
    assert_eq!(
        fetched_count, 1,
        "only one concurrent waiter should perform the cold Git fetch"
    );
    for res in &results {
        assert_eq!(&res.checkout.checkout_dir, expected_dir);
        assert_eq!(res.checkout.full_sha, sha1);
        assert_eq!(
            fs::read_to_string(res.checkout.checkout_dir.join("src/c/core.cljs")).unwrap(),
            "(ns c.core)\n(def n 1)\n"
        );
    }

    // Also race threads requesting two different commits from the same repo.
    let barrier2 = Arc::new(Barrier::new(6));
    let mut handles2 = Vec::with_capacity(6);
    for idx in 0..6 {
        let barrier2 = Arc::clone(&barrier2);
        let cache = cache.clone();
        let url = url.clone();
        let sha = if idx % 2 == 0 {
            sha1.clone()
        } else {
            sha2.clone()
        };
        handles2.push(thread::spawn(move || {
            let resolver = GitResolver::new(&cache);
            let coord = GitCoordinate {
                url,
                sha: sha.clone(),
                tag: None,
                deps_root: None,
            };
            barrier2.wait();
            let res = resolver
                .resolve_checkout(&coord)
                .expect("mixed concurrent fetch succeeds");
            assert_eq!(res.full_sha, sha);
            res
        }));
    }
    for h in handles2 {
        h.join().expect("worker did not panic");
    }

    // Verify no temporary staging directories remain in checkouts/.
    let checkouts_dir = cache.join("v1/checkouts");
    for entry in fs::read_dir(&checkouts_dir).expect("read checkouts dir") {
        let name = entry.expect("entry").file_name();
        let name = name.to_string_lossy();
        assert!(
            !name.starts_with(".tmp-") && !name.starts_with(".corrupt-"),
            "leftover temporary entry in checkouts/: {name}"
        );
    }
}

// ---------------------------------------------------------------------------
// 6. Interrupted writes, corrupt cache entries, and stale staging dirs

#[test]
fn recovers_from_interrupted_writes_and_corrupted_cache_entries() {
    let tmp = TempDir::new("git-interrupted");
    let repo = tmp.join("repo");
    let cache = tmp.join("cache");
    init_repo(&repo);

    write_file(&repo.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &repo.join("src/r/core.cljs"),
        "(ns r.core)\n(def ok true)\n",
    );
    let sha = commit_all(&repo, "initial");
    run_git(&repo, &["tag", "v1"]);

    let url = file_url(&repo);
    let resolver = GitResolver::new(&cache);
    let final_dir = resolver.checkout_dir_for(&url, &sha);
    let key = final_dir
        .file_name()
        .expect("checkout key")
        .to_string_lossy()
        .into_owned();
    let checkouts_dir = cache.join("v1/checkouts");

    // 1. Simulate a crashed writer leaving both a stale `.tmp-*` directory AND
    //    an incomplete checkout directory without `.light-cljs-checkout`.
    let stale_tmp = checkouts_dir.join(format!(".tmp-{key}-99999-0"));
    write_file(&stale_tmp.join("tree/partial.cljs"), "(partial");
    write_file(&final_dir.join("tree/partial.cljs"), "(incomplete");

    // An offline lookup MUST NOT mistake the incomplete directory for a valid hit.
    let offline = GitResolver::new(&cache).with_git_program("/nonexistent/git");
    assert!(
        offline
            .resolve_checkout(&GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: None,
                deps_root: None,
            })
            .is_err(),
        "incomplete checkout without marker must be treated as a cache miss"
    );

    // Resolving with real git repairs the incomplete checkout and cleans stale temps.
    let repaired = resolver
        .resolve_library(
            &lib("acme/r"),
            &GitCoordinate {
                url: url.clone(),
                sha: sha.clone(),
                tag: Some("v1".into()),
                deps_root: None,
            },
        )
        .expect("repair incomplete checkout");
    assert_eq!(repaired.checkout.cache_status, CacheStatus::Fetched);
    assert!(
        !stale_tmp.exists(),
        "stale staging dir should be cleaned up"
    );
    assert!(!final_dir.join("tree/partial.cljs").exists());
    assert_eq!(
        fs::read_to_string(final_dir.join("tree/src/r/core.cljs")).unwrap(),
        "(ns r.core)\n(def ok true)\n"
    );

    // 2. Corrupt the checkout marker file AND corrupt any pin/tag files; resolver
    //    must detect the corruption and republish cleanly.
    write_file(
        &final_dir.join(".light-cljs-checkout"),
        "truncated-marker\n",
    );
    for dir_name in ["pins", "tags"] {
        let dir = cache.join("v1").join(dir_name);
        if dir.is_dir() {
            for entry in fs::read_dir(&dir).unwrap().flatten() {
                if entry.path().is_file() {
                    write_file(&entry.path(), "corrupt");
                }
            }
        }
    }

    let repaired_again = resolver
        .resolve_checkout(&GitCoordinate {
            url: url.clone(),
            sha: sha[..7].to_owned(),
            tag: Some("v1".into()),
            deps_root: None,
        })
        .expect("repair corrupted marker and metadata files");
    assert_eq!(repaired_again.cache_status, CacheStatus::Fetched);
    assert_eq!(repaired_again.full_sha, sha);

    // Verify repaired cache now serves offline.
    let hit = offline
        .resolve_checkout(&GitCoordinate {
            url,
            sha: sha[..7].to_owned(),
            tag: Some("v1".into()),
            deps_root: None,
        })
        .expect("repaired cache serves offline");
    assert_eq!(hit.cache_status, CacheStatus::Hit);
}

#[cfg(unix)]
#[test]
fn failed_mid_checkout_leaves_no_partial_published_directory() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = TempDir::new("git-mid-crash");
    let repo = tmp.join("repo");
    let cache = tmp.join("cache");
    init_repo(&repo);

    write_file(&repo.join("src/a.cljs"), "(ns a)\n");
    let sha = commit_all(&repo, "init");
    let url = file_url(&repo);

    // Create a wrapper `git` script that aborts during `checkout-index` to
    // simulate a crash after fetch/read-tree started staging files.
    let failing_git = tmp.join("failing-git.sh");
    write_file(
        &failing_git,
        "#!/bin/sh\n\
         for arg in \"$@\"; do\n\
           if [ \"$arg\" = \"checkout-index\" ]; then\n\
             echo \"simulated interruption during checkout-index\" >&2\n\
             exit 42\n\
           fi\n\
         done\n\
         exec git \"$@\"\n",
    );
    fs::set_permissions(&failing_git, fs::Permissions::from_mode(0o755))
        .expect("chmod failing-git.sh");

    let failing_resolver = GitResolver::new(&cache).with_git_program(&failing_git);
    let coord = GitCoordinate {
        url: url.clone(),
        sha: sha.clone(),
        tag: None,
        deps_root: None,
    };
    let err = failing_resolver.resolve_checkout(&coord).unwrap_err();
    assert!(
        matches!(
            err.kind(),
            GitResolveErrorKind::GitCommandFailed {
                status: Some(42),
                ..
            }
        ),
        "expected simulated exit 42, got {err:?}"
    );

    // Neither the final checkout directory nor any `.tmp-*` staging dir exists.
    assert!(
        !failing_resolver.checkout_dir_for(&url, &sha).exists(),
        "aborted staging must never publish the target checkout directory"
    );
    let checkouts_dir = cache.join("v1/checkouts");
    if checkouts_dir.exists() {
        let entries: Vec<_> = fs::read_dir(&checkouts_dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert!(
            entries.is_empty(),
            "aborted staging must clean up its temp dir, found: {entries:?}"
        );
    }

    // Subsequent run with real git succeeds cleanly.
    let real_resolver = GitResolver::new(&cache);
    let ok = real_resolver
        .resolve_checkout(&coord)
        .expect("clean resolve succeeds after interrupted write");
    assert_eq!(ok.full_sha, sha);
    assert!(ok.checkout_dir.join("src/a.cljs").is_file());
}

// ---------------------------------------------------------------------------
// 7. Git remains optional for local-only projects & missing-git diagnostic

#[test]
fn keeps_git_optional_for_local_projects_and_reports_missing_git() {
    let tmp = TempDir::new("git-optional");
    let cache = tmp.join("unused-git-cache");

    // Local-only project never touches Git or creates the Git cache directory.
    write_file(&tmp.join("lib/src/l/core.cljs"), "(ns l.core)\n");
    write_file(
        &tmp.join("app/deps.edn"),
        "{:paths [\"src\"] :deps {acme/lib {:local/root \"../lib\"}}}\n",
    );
    write_file(&tmp.join("app/src/app/core.cljs"), "(ns app.core)\n");

    let opts = ResolveOptions::new()
        .with_git_cache_dir(&cache)
        .with_git_program("/nonexistent/git-binary");
    let resolved = resolve_manifest_with_options(&tmp.join("app/deps.edn"), &opts)
        .expect("local-only project succeeds without git");
    assert_eq!(resolved.source_roots.len(), 2);
    assert!(
        !cache.exists(),
        "local-only resolution must not create Git cache directory"
    );

    // A manifest that actually selects a Git dependency gets a clear GitNotFound error.
    write_file(
        &tmp.join("git-app/deps.edn"),
        "{:paths [] :deps {acme/remote {:git/url \"https://example.com/repo.git\" :git/sha \"0123456\"}}}\n",
    );
    let err = resolve_manifest_with_options(&tmp.join("git-app/deps.edn"), &opts).unwrap_err();
    match err {
        ResolveError::Graph(graph_err) => match graph_err.kind() {
            GraphResolveErrorKind::Metadata {
                source: MetadataLoadError::Git(git_err),
                ..
            } => {
                assert!(
                    matches!(git_err.kind(), GitResolveErrorKind::GitNotFound { .. }),
                    "expected GitNotFound, got {git_err:?}"
                );
                assert!(git_err.to_string().contains("install Git"));
            }
            other => panic!("expected Git metadata error, got {other:?}"),
        },
        other => panic!("expected Graph error, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// 8. End-to-end CLI evaluation with transitive Git deps, :deps/root, .lcljs
//    override, and offline warm reuse via LIGHT_CLJS_DEPS_CACHE

#[test]
fn cli_evaluates_transitive_git_dependencies_and_reuses_cache_offline() {
    let tmp = TempDir::new("git-cli-e2e");
    let cache = tmp.join("deps-cache");

    // Leaf Git repository (`acme/util`).
    let util_repo = tmp.join("util-repo");
    init_repo(&util_repo);
    write_file(
        &util_repo.join("src/acme/util.cljs"),
        "(ns acme.util)\n(defn shout [s] (str \"git:\" s))\n",
    );
    let util_sha = commit_all(&util_repo, "util v1");
    let util_url = file_url(&util_repo);

    // Monorepo Git repository with `:deps/root "packages/greet"` depending on `acme/util`.
    let greet_repo = tmp.join("greet-repo");
    init_repo(&greet_repo);
    write_file(
        &greet_repo.join("packages/greet/deps.edn"),
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/util {{:git/url \"{util_url}\" :git/sha \"{util_sha}\"}}}}}}\n"
        ),
    );
    write_file(
        &greet_repo.join("packages/greet/src/acme/greet.cljs"),
        "(ns acme.greet (:require [acme.util :as u]))\n\
         (defn hello [who] (u/shout (str \"hello \" who)))\n",
    );
    write_file(
        &greet_repo.join("packages/greet/src/acme/patchable.cljs"),
        "(ns acme.patchable)\n(def label \"upstream-cljs\")\n",
    );
    let greet_sha = commit_all(&greet_repo, "greet v1");
    run_git(&greet_repo, &["tag", "-a", "v1.0.0", "-m", "greet v1.0.0"]);
    let greet_url = file_url(&greet_repo);

    // Application project with a `.lcljs` override of `acme.patchable`.
    let app = tmp.join("app");
    write_file(
        &app.join("deps.edn"),
        &format!(
            "{{:paths [\"src\"]\n :deps {{acme/greet {{:git/url \"{greet_url}\"\n\
             :git/sha \"{greet_sha}\"\n\
             :git/tag \"v1.0.0\"\n\
             :deps/root \"packages/greet\"}}}}}}\n"
        ),
    );
    write_file(
        &app.join("src/acme/patchable.lcljs"),
        "(ns acme.patchable)\n(def label \"patched-lcljs\")\n",
    );
    write_file(
        &app.join("src/app/main.cljs"),
        "(ns app.main (:require [acme.greet :as g] [acme.patchable :as p]))\n\
         (defn result [] (str (g/hello \"world\") \"|\" p/label))\n",
    );

    // Cold run via CLI with isolated LIGHT_CLJS_DEPS_CACHE.
    let cold = Command::new(light_cljs_bin())
        .current_dir(&app)
        .env(DEPS_CACHE_ENV, &cache)
        .args(["--deps", "-e", "(require '[app.main :as m]) (m/result)"])
        .output()
        .expect("run light-cljs cold");
    assert!(
        cold.status.success(),
        "cold CLI run failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&cold.stdout),
        String::from_utf8_lossy(&cold.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&cold.stdout).trim(),
        "\"git:hello world|patched-lcljs\""
    );

    // Delete BOTH Git repositories and verify the warm CLI run works completely offline!
    fs::remove_dir_all(&util_repo).expect("remove util repo");
    fs::remove_dir_all(&greet_repo).expect("remove greet repo");

    let warm = Command::new(light_cljs_bin())
        .current_dir(&app)
        .env(DEPS_CACHE_ENV, &cache)
        .args(["--deps", "-e", "(require '[app.main :as m]) (m/result)"])
        .output()
        .expect("run light-cljs warm offline");
    assert!(
        warm.status.success(),
        "warm offline CLI run failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&warm.stdout),
        String::from_utf8_lossy(&warm.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&warm.stdout).trim(),
        "\"git:hello world|patched-lcljs\""
    );
}

// ---------------------------------------------------------------------------
// 9. Missing commits, non-commit SHAs, unreachable repos, multi-process races,
//    and SHA-256 repositories

#[test]
fn rejects_missing_commit_blob_sha_and_unreachable_repo() {
    let tmp = TempDir::new("git-missing-commit");
    let repo = tmp.join("repo");
    let cache = tmp.join("cache");
    init_repo(&repo);

    write_file(&repo.join("src/a.cljs"), "(ns a)\n");
    let _sha = commit_all(&repo, "init");
    let blob_sha = run_git(&repo, &["rev-parse", "HEAD:src/a.cljs"]);
    let url = file_url(&repo);
    let resolver = GitResolver::new(&cache);

    // Nonexistent full SHA -> CommitNotFound.
    let missing_full = resolver
        .resolve_checkout(&GitCoordinate {
            url: url.clone(),
            sha: "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef".into(),
            tag: None,
            deps_root: None,
        })
        .unwrap_err();
    assert!(
        matches!(
            missing_full.kind(),
            GitResolveErrorKind::CommitNotFound { .. }
        ),
        "expected CommitNotFound, got {missing_full:?}"
    );

    // Blob object SHA instead of a commit SHA -> CommitNotFound.
    let blob_err = resolver
        .resolve_checkout(&GitCoordinate {
            url,
            sha: blob_sha,
            tag: None,
            deps_root: None,
        })
        .unwrap_err();
    assert!(
        matches!(blob_err.kind(), GitResolveErrorKind::CommitNotFound { .. }),
        "expected CommitNotFound for blob SHA, got {blob_err:?}"
    );

    // Unreachable repo URL (both with and without :git/tag) -> GitCommandFailed.
    let bad_url = file_url(&tmp.join("does-not-exist-repo"));
    let unreachable_no_tag = resolver
        .resolve_checkout(&GitCoordinate {
            url: bad_url.clone(),
            sha: "0123456789abcdef0123456789abcdef01234567".into(),
            tag: None,
            deps_root: None,
        })
        .unwrap_err();
    assert!(
        matches!(
            unreachable_no_tag.kind(),
            GitResolveErrorKind::GitCommandFailed { .. }
        ),
        "expected GitCommandFailed, got {unreachable_no_tag:?}"
    );

    let unreachable_with_tag = resolver
        .resolve_checkout(&GitCoordinate {
            url: bad_url,
            sha: "0123456789abcdef0123456789abcdef01234567".into(),
            tag: Some("v1".into()),
            deps_root: None,
        })
        .unwrap_err();
    assert!(
        matches!(
            unreachable_with_tag.kind(),
            GitResolveErrorKind::GitCommandFailed { .. }
        ),
        "expected GitCommandFailed for unreachable repo with tag, got {unreachable_with_tag:?}"
    );
}

#[test]
fn handles_concurrent_fetches_across_processes() {
    let tmp = TempDir::new("git-concurrent-procs");
    let repo = tmp.join("repo");
    let cache = tmp.join("deps-cache");
    init_repo(&repo);

    write_file(&repo.join("deps.edn"), "{:paths [\"src\"]}\n");
    write_file(
        &repo.join("src/shared/core.cljs"),
        "(ns shared.core)\n(def answer 42)\n",
    );
    let sha = commit_all(&repo, "init");
    run_git(&repo, &["tag", "v1"]);
    let url = file_url(&repo);

    let app = tmp.join("app");
    write_file(
        &app.join("deps.edn"),
        &format!(
            "{{:paths [] :deps {{acme/shared {{:git/url \"{url}\" :git/sha \"{sha}\" :git/tag \"v1\"}}}}}}\n"
        ),
    );

    let children: Vec<_> = (0..4)
        .map(|_| {
            Command::new(light_cljs_bin())
                .current_dir(&app)
                .env(DEPS_CACHE_ENV, &cache)
                .args(["--deps", "-e", "(require '[shared.core :as s]) s/answer"])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .expect("spawn concurrent light-cljs")
        })
        .collect();

    for child in children {
        let out = child.wait_with_output().expect("wait for light-cljs");
        assert!(
            out.status.success(),
            "concurrent process failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "42");
    }

    let checkouts_dir = cache.join("git/v1/checkouts");
    for entry in fs::read_dir(&checkouts_dir).expect("read checkouts dir") {
        let name = entry.expect("entry").file_name();
        let name = name.to_string_lossy();
        assert!(
            !name.starts_with(".tmp-") && !name.starts_with(".corrupt-"),
            "leftover temp entry after concurrent processes: {name}"
        );
    }
}

#[test]
fn supports_sha256_git_repositories() {
    let tmp = TempDir::new("git-sha256");
    let repo = tmp.join("repo256");
    let cache = tmp.join("cache");
    fs::create_dir_all(&repo).expect("create repo256");
    run_git(&repo, &["init", "--object-format=sha256", "-b", "main"]);
    run_git(&repo, &["config", "user.email", "test@light-cljs.example"]);
    run_git(&repo, &["config", "user.name", "Light CLJS Test"]);
    run_git(&repo, &["config", "commit.gpgsign", "false"]);
    run_git(&repo, &["config", "tag.gpgsign", "false"]);

    write_file(
        &repo.join("src/s256/core.cljs"),
        "(ns s256.core)\n(def ok 256)\n",
    );
    let sha = commit_all(&repo, "sha256 commit");
    assert_eq!(sha.len(), 64, "expected 64-char SHA-256 commit hash");
    run_git(&repo, &["tag", "-a", "v256", "-m", "sha256 tag"]);

    let url = file_url(&repo);
    let resolver = GitResolver::new(&cache);
    let coord = GitCoordinate {
        url,
        sha: sha.clone(),
        tag: Some("v256".into()),
        deps_root: None,
    };
    let resolved = resolver
        .resolve_library(&lib("acme/s256"), &coord)
        .expect("resolve SHA-256 git repo");
    assert_eq!(resolved.checkout.full_sha, sha);
    assert_eq!(resolved.checkout.cache_status, CacheStatus::Fetched);

    fs::remove_dir_all(&repo).expect("remove repo256");
    let offline = GitResolver::new(&cache).with_git_program("/nonexistent/git");
    let hit = offline
        .resolve_library(&lib("acme/s256"), &coord)
        .expect("offline SHA-256 hit");
    assert_eq!(hit.checkout.cache_status, CacheStatus::Hit);
}
