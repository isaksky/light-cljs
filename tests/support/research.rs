//! Resolve optional upstream checkouts under the gitignored `research/`
//! directory at run time.
//!
//! Lookup order:
//! 1. `LIGHT_CLJS_RESEARCH_DIR`, when set — must name an existing directory and
//!    disables fallback to the checkout or main checkout. If the directory
//!    exists but lacks a requested path, optional default tests skip unless
//!    `LIGHT_CLJS_REQUIRE_RESEARCH=1` is set.
//! 2. `<current-checkout>/research` (`CARGO_MANIFEST_DIR/research`), when the
//!    requested file or a non-empty requested directory exists there.
//! 3. `<main-checkout>/research`, discovered from `.git` and its `commondir`
//!    when running inside a linked git worktree.
//!
//! Never reads `.clj` files (project rule).
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

/// Overrides the `research/` root directory when set (must exist; no fallback).
pub const DIR_ENV: &str = "LIGHT_CLJS_RESEARCH_DIR";

/// Overrides the `research/clojurescript` checkout directory when set (must exist).
pub const REFERENCE_CHECKOUT_ENV: &str = "LIGHT_CLJS_REFERENCE_CHECKOUT";

/// Turns missing-research skips in default tests into panics when set to
/// anything other than `""` or `"0"`.
pub const REQUIRE_ENV: &str = "LIGHT_CLJS_REQUIRE_RESEARCH";

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn require_requested() -> bool {
    std::env::var_os(REQUIRE_ENV).is_some_and(|value| !value.is_empty() && value != "0")
}

fn is_non_empty_dir(path: &Path) -> bool {
    path.is_dir()
        && fs::read_dir(path)
            .ok()
            .and_then(|mut entries| entries.next())
            .is_some()
}

fn reject_clj(relative: &Path) {
    assert!(
        !relative
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("clj")),
        "refusing to read .clj file through research helper: {}",
        relative.display()
    );
}

/// If `checkout_root` is a linked git worktree (`.git` is a file pointing to a
/// worktree admin dir with a `commondir` pointing to `<main>/.git`), returns
/// `<main>`. Returns `None` for the main checkout, bare repositories,
/// submodules without `commondir`, and directories outside git.
pub(crate) fn main_checkout_of(checkout_root: &Path) -> Option<PathBuf> {
    let dot_git = checkout_root.join(".git");
    if !dot_git.is_file() {
        return None;
    }
    let contents = fs::read_to_string(&dot_git).ok()?;
    let gitdir_raw = contents
        .lines()
        .find_map(|line| line.strip_prefix("gitdir:"))?
        .trim();
    if gitdir_raw.is_empty() {
        return None;
    }
    let gitdir_path = Path::new(gitdir_raw);
    let gitdir = if gitdir_path.is_absolute() {
        gitdir_path.to_path_buf()
    } else {
        checkout_root.join(gitdir_path)
    };
    let commondir_raw = fs::read_to_string(gitdir.join("commondir")).ok()?;
    let commondir_raw = commondir_raw.trim();
    if commondir_raw.is_empty() {
        return None;
    }
    let commondir_path = Path::new(commondir_raw);
    let common = if commondir_path.is_absolute() {
        commondir_path.to_path_buf()
    } else {
        gitdir.join(commondir_path)
    };
    let common = fs::canonicalize(&common).ok()?;
    if common.file_name() == Some(OsStr::new(".git")) {
        common.parent().map(Path::to_path_buf)
    } else {
        None
    }
}

/// Candidate `research/` roots in priority order for `checkout_root` and
/// optional `override_dir` (`LIGHT_CLJS_RESEARCH_DIR`). Panics if an explicit
/// `override_dir` does not name an existing directory.
pub(crate) fn candidate_roots(checkout_root: &Path, override_dir: Option<&OsStr>) -> Vec<PathBuf> {
    if let Some(dir) = override_dir {
        let path = PathBuf::from(dir);
        assert!(
            !dir.is_empty() && path.is_dir(),
            "{DIR_ENV} points to a missing directory: {}",
            path.display()
        );
        return vec![path];
    }
    let mut roots = vec![checkout_root.join("research")];
    if let Some(main) = main_checkout_of(checkout_root) {
        let same = fs::canonicalize(checkout_root)
            .ok()
            .is_some_and(|current| current == main);
        if !same {
            roots.push(main.join("research"));
        }
    }
    roots
}

/// Resolves `relative` under the first candidate root where it exists with the
/// expected kind (a regular file, or a non-empty directory so a stale empty
/// directory in a worktree does not shadow the main checkout).
pub(crate) fn resolve_in(
    checkout_root: &Path,
    override_dir: Option<&OsStr>,
    relative: &Path,
    expect_dir: bool,
) -> Option<PathBuf> {
    reject_clj(relative);
    assert!(
        !relative.is_absolute(),
        "research path must be relative: {}",
        relative.display()
    );
    candidate_roots(checkout_root, override_dir)
        .into_iter()
        .map(|root| root.join(relative))
        .find(|candidate| {
            if expect_dir {
                is_non_empty_dir(candidate)
            } else {
                candidate.is_file()
            }
        })
}

fn missing_message(relative: &Path) -> String {
    format!(
        "missing research/{} (set {DIR_ENV} or check out under research/)",
        relative.display()
    )
}

fn skip_or_panic(relative: &Path) {
    let message = missing_message(relative);
    if require_requested() {
        panic!("{message} ({REQUIRE_ENV} is set)");
    }
    eprintln!("SKIPPED: {message}");
}

/// Reads an optional UTF-8 file under `research/` for tests that run by
/// default. Refuses `.clj` files. If absent, prints a `SKIPPED: …` line and
/// returns `None`, unless `LIGHT_CLJS_REQUIRE_RESEARCH=1` is set (which panics
/// with the same message).
pub fn read_to_string(relative: impl AsRef<Path>) -> Option<String> {
    let relative = relative.as_ref();
    let override_dir = std::env::var_os(DIR_ENV);
    let Some(path) = resolve_in(manifest_dir(), override_dir.as_deref(), relative, false) else {
        skip_or_panic(relative);
        return None;
    };
    Some(
        fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display())),
    )
}

/// Reads a required UTF-8 file under `research/` for opt-in `#[ignore]` tests.
/// Refuses `.clj` files and panics if the file is absent.
pub fn require_read_to_string(relative: impl AsRef<Path>) -> String {
    let relative = relative.as_ref();
    let override_dir = std::env::var_os(DIR_ENV);
    let path = resolve_in(manifest_dir(), override_dir.as_deref(), relative, false)
        .unwrap_or_else(|| panic!("{}", missing_message(relative)));
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()))
}

/// Resolves a required non-empty directory under `research/` for opt-in
/// `#[ignore]` tests. Panics if the directory is absent or empty.
pub fn require_dir(relative: impl AsRef<Path>) -> PathBuf {
    let relative = relative.as_ref();
    let override_dir = std::env::var_os(DIR_ENV);
    resolve_in(manifest_dir(), override_dir.as_deref(), relative, true)
        .unwrap_or_else(|| panic!("{}", missing_message(relative)))
}

/// Resolves the pinned ClojureScript checkout for opt-in `#[ignore]` tests,
/// honoring `LIGHT_CLJS_REFERENCE_CHECKOUT` first and falling back to
/// `require_dir("clojurescript")`. Panics if absent or empty.
pub fn require_clojurescript_checkout() -> PathBuf {
    if let Some(raw) = std::env::var_os(REFERENCE_CHECKOUT_ENV) {
        let path = PathBuf::from(&raw);
        assert!(
            !raw.is_empty() && path.is_dir(),
            "{REFERENCE_CHECKOUT_ENV} points to a missing directory: {}",
            path.display()
        );
        assert!(
            is_non_empty_dir(&path),
            "{REFERENCE_CHECKOUT_ENV} points to an empty directory: {}",
            path.display()
        );
        return path;
    }
    require_dir("clojurescript")
}
