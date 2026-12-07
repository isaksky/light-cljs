//! Resolve optional upstream checkouts under the gitignored `research/`
//! directory at run time.
//!
//! Lookup order:
//! 1. `LIGHT_CLJS_RESEARCH_DIR`, when set — uses only that directory (no
//!    fallback), so pointing it at an empty or missing path exercises the skip
//!    path without changing the checkout.
//! 2. `<current-checkout>/research` (`CARGO_MANIFEST_DIR/research`).
//! 3. `<main-checkout>/research`, discovered from `.git` and its `commondir`
//!    when running inside a linked git worktree.
//!
//! Never reads `.clj` files (project rule).
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

/// Overrides the `research/` root directory when set (no fallback).
pub const DIR_ENV: &str = "LIGHT_CLJS_RESEARCH_DIR";

/// Overrides the `research/clojurescript` checkout directory when set.
pub const REFERENCE_CHECKOUT_ENV: &str = "LIGHT_CLJS_REFERENCE_CHECKOUT";

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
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
/// optional `override_dir` (`LIGHT_CLJS_RESEARCH_DIR`).
pub(crate) fn candidate_roots(checkout_root: &Path, override_dir: Option<&OsStr>) -> Vec<PathBuf> {
    if let Some(dir) = override_dir {
        return if dir.is_empty() {
            Vec::new()
        } else {
            vec![PathBuf::from(dir)]
        };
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
/// expected file/directory kind.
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
                candidate.is_dir()
            } else {
                candidate.is_file()
            }
        })
}

fn print_skip(relative: &Path) {
    eprintln!(
        "SKIPPED: missing research/{} (set {DIR_ENV} or check out under research/)",
        relative.display()
    );
}

/// Resolves a directory under `research/` (for example `"clojurescript"` or
/// `"sci"`). Prints a `SKIPPED: …` line and returns `None` if absent.
pub fn dir(relative: impl AsRef<Path>) -> Option<PathBuf> {
    let relative = relative.as_ref();
    let override_dir = std::env::var_os(DIR_ENV);
    let found = resolve_in(manifest_dir(), override_dir.as_deref(), relative, true);
    if found.is_none() {
        print_skip(relative);
    }
    found
}

/// Reads a UTF-8 file under `research/` at run time. Refuses `.clj` files.
/// Prints a `SKIPPED: …` line and returns `None` if absent.
pub fn read_to_string(relative: impl AsRef<Path>) -> Option<String> {
    let relative = relative.as_ref();
    let override_dir = std::env::var_os(DIR_ENV);
    let Some(path) = resolve_in(manifest_dir(), override_dir.as_deref(), relative, false) else {
        print_skip(relative);
        return None;
    };
    Some(
        fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display())),
    )
}

/// Resolves the pinned ClojureScript checkout, honoring
/// `LIGHT_CLJS_REFERENCE_CHECKOUT` first and falling back to
/// `dir("clojurescript")`. Prints a `SKIPPED: …` line and returns `None` if
/// absent.
pub fn clojurescript_checkout() -> Option<PathBuf> {
    if let Some(raw) = std::env::var_os(REFERENCE_CHECKOUT_ENV) {
        let path = PathBuf::from(&raw);
        if !raw.is_empty() && path.is_dir() {
            return Some(path);
        }
        eprintln!(
            "SKIPPED: missing {REFERENCE_CHECKOUT_ENV} at {}",
            path.display()
        );
        return None;
    }
    dir("clojurescript")
}
