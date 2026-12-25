//! Pinned Git source library resolution, tag verification, subdirectory
//! (`:deps/root`) selection, and atomic immutable checkout caching.
//!
//! Git is invoked strictly with argument arrays (never a shell) and only on
//! cache misses or unverified tags, keeping warm builds completely offline and
//! keeping Git optional for projects with no Git dependencies.
//!
//! On-disk cache layout under `<cache_dir>/v1/`:
//! ```text
//! v1/
//!   locks/
//!     repo-<repo_key>.lock            advisory lock serializing fetches per repo
//!   repos/
//!     <repo_key>/                     bare Git object cache for <url>
//!   checkouts/
//!     <checkout_key>/                 immutable published checkout (atomic rename)
//!       .light-cljs-checkout          completion marker (version, url, full_sha)
//!       tree/                         checked-out repository files (no .git)
//!     .tmp-<checkout_key>-<pid>-<seq>/ staging directory, never read
//!   pins/
//!     <pin_key>                       maps abbreviated (url, sha) -> full_sha
//!   tags/
//!     <tag_key>                       records verified (url, full_sha, tag)
//! ```

use std::{
    collections::HashMap,
    ffi::OsString,
    fmt, fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
    process::Command,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

use crate::{
    canonical_path,
    library_manifest::{
        DEFAULT_SOURCE_PATH, FILE_NAME, GitCoordinate, LibraryManifest, LibraryName, ManifestError,
        is_safe_relative_subpath,
    },
    local_resolver::{LibraryOwner, LocalResolveError, LocalResolveErrorKind},
    sha256::{Fingerprint, hex},
};

/// Environment variable overriding the root directory for cached external
/// source dependencies (`<dir>/git/v1/...`).
pub const DEPS_CACHE_ENV: &str = "LIGHT_CLJS_DEPS_CACHE";

const CACHE_VERSION_DIR: &str = "v1";
const CHECKOUT_MARKER_FILE: &str = ".light-cljs-checkout";
const CHECKOUT_MARKER_HEADER: &str = "light-cljs-git-checkout-v1";
const PIN_HEADER: &str = "light-cljs-git-pin-v1";
const TAG_HEADER: &str = "light-cljs-git-tag-v1";
const TREE_SUBDIR: &str = "tree";
const TEMP_INDEX_FILE: &str = ".tmp-index";

/// Inherited Git environment variables cleared before every Git invocation so
/// an outer repository or hook cannot redirect cache operations.
const CLEARED_GIT_ENV_VARS: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_INDEX_FILE",
    "GIT_NAMESPACE",
    "GIT_SUPER_PREFIX",
    "GIT_PREFIX",
];

static NEXT_TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Whether a Git resolution hit the local cache without invoking Git or
/// performed a Git fetch/verification.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CacheStatus {
    /// Served completely offline from the immutable cache without invoking Git.
    Hit,
    /// Fetched or verified with Git and published atomically into the cache.
    Fetched,
}

/// A resolved pinned Git checkout and selected library directory (`:deps/root`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedGitCheckout {
    /// Canonical path to the immutable checkout's source tree root (`.../tree`).
    pub checkout_dir: PathBuf,
    /// Canonical path to the selected library directory inside `checkout_dir`
    /// (equal to `checkout_dir` when `:deps/root` is omitted or `"."`).
    pub library_dir: PathBuf,
    /// Full resolved lowercase hexadecimal commit SHA (40 or 64 hex chars).
    pub full_sha: String,
    /// Whether this lookup was served offline from the cache.
    pub cache_status: CacheStatus,
}

/// A resolved Git library together with its read manifest (if present) and
/// canonical source roots confined inside the checkout.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedGitLibrary {
    pub checkout: ResolvedGitCheckout,
    /// Parsed `deps.edn` inside `checkout.library_dir`, or `None` for a
    /// source-only library directory with `src/`.
    pub manifest: Option<LibraryManifest>,
    /// Canonical source root directories confined within `checkout.checkout_dir`.
    pub source_roots: Vec<PathBuf>,
}

/// An error fetching, verifying, caching, or reading a pinned Git library.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitResolveError(Box<GitResolveErrorKind>);

impl GitResolveError {
    pub fn kind(&self) -> &GitResolveErrorKind {
        &self.0
    }

    pub fn into_kind(self) -> GitResolveErrorKind {
        *self.0
    }
}

impl From<GitResolveErrorKind> for GitResolveError {
    fn from(kind: GitResolveErrorKind) -> Self {
        Self(Box::new(kind))
    }
}

impl From<ManifestError> for GitResolveError {
    fn from(error: ManifestError) -> Self {
        Self(Box::new(GitResolveErrorKind::Manifest(error)))
    }
}

impl From<LocalResolveError> for GitResolveError {
    fn from(error: LocalResolveError) -> Self {
        Self(Box::new(GitResolveErrorKind::LocalSource(error)))
    }
}

impl fmt::Display for GitResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for GitResolveError {}

/// Detailed variant of [`GitResolveError`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GitResolveErrorKind {
    InvalidUrl {
        url: String,
        reason: String,
    },
    InvalidSha {
        sha: String,
        reason: String,
    },
    InvalidTag {
        tag: String,
        reason: String,
    },
    InvalidDepsRoot {
        deps_root: String,
        reason: String,
    },
    GitNotFound {
        program: String,
        message: String,
    },
    GitCommandFailed {
        args: Vec<String>,
        status: Option<i32>,
        stderr: String,
    },
    CommitNotFound {
        url: String,
        sha: String,
        detail: String,
    },
    TagNotFound {
        url: String,
        tag: String,
        expected_sha: String,
    },
    TagMismatch {
        url: String,
        tag: String,
        expected_sha: String,
        actual_sha: String,
    },
    MissingDepsRoot {
        url: String,
        sha: String,
        deps_root: String,
        checkout_dir: PathBuf,
    },
    DepsRootNotDirectory {
        url: String,
        sha: String,
        deps_root: String,
        resolved_path: PathBuf,
    },
    PathEscapesCheckout {
        kind: String,
        declared_path: String,
        checkout_dir: PathBuf,
        resolved_path: PathBuf,
    },
    MissingSourceOnlySrc {
        url: String,
        sha: String,
        library_dir: PathBuf,
        expected_src: PathBuf,
    },
    Manifest(ManifestError),
    LocalSource(LocalResolveError),
    Io {
        path: PathBuf,
        message: String,
    },
}

impl fmt::Display for GitResolveErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUrl { url, reason } => {
                write!(f, "invalid :git/url {url:?}: {reason}")
            }
            Self::InvalidSha { sha, reason } => {
                write!(f, "invalid :git/sha {sha:?}: {reason}")
            }
            Self::InvalidTag { tag, reason } => {
                write!(f, "invalid :git/tag {tag:?}: {reason}")
            }
            Self::InvalidDepsRoot { deps_root, reason } => {
                write!(f, "invalid :deps/root {deps_root:?}: {reason}")
            }
            Self::GitNotFound { program, message } => write!(
                f,
                "git executable {program:?} was not found ({message}); install Git to resolve \
                 pinned Git dependencies"
            ),
            Self::GitCommandFailed {
                args,
                status,
                stderr,
            } => {
                write!(f, "git {} failed", args.join(" "))?;
                if let Some(code) = status {
                    write!(f, " (exit code {code})")?;
                }
                let trimmed = stderr.trim();
                if !trimmed.is_empty() {
                    write!(f, ": {trimmed}")?;
                }
                Ok(())
            }
            Self::CommitNotFound { url, sha, detail } => {
                write!(f, "commit {sha} was not found in Git repository {url}")?;
                let trimmed = detail.trim();
                if !trimmed.is_empty() {
                    write!(f, ": {trimmed}")?;
                }
                Ok(())
            }
            Self::TagNotFound {
                url,
                tag,
                expected_sha,
            } => write!(
                f,
                "Git tag {tag:?} was not found in {url} (expected commit {expected_sha})"
            ),
            Self::TagMismatch {
                url,
                tag,
                expected_sha,
                actual_sha,
            } => write!(
                f,
                "Git tag {tag:?} in {url} resolves to {actual_sha}, which does not match pinned \
                 :git/sha {expected_sha}"
            ),
            Self::MissingDepsRoot {
                url,
                sha,
                deps_root,
                checkout_dir,
            } => write!(
                f,
                ":deps/root {deps_root:?} does not exist in Git checkout of {url} at {sha} \
                 (checkout {})",
                checkout_dir.display()
            ),
            Self::DepsRootNotDirectory {
                url,
                sha,
                deps_root,
                resolved_path,
            } => write!(
                f,
                ":deps/root {deps_root:?} in Git checkout of {url} at {sha} is not a directory \
                 ({})",
                resolved_path.display()
            ),
            Self::PathEscapesCheckout {
                kind,
                declared_path,
                checkout_dir,
                resolved_path,
            } => write!(
                f,
                "{kind} {declared_path:?} escapes Git checkout {} (resolved to {})",
                checkout_dir.display(),
                resolved_path.display()
            ),
            Self::MissingSourceOnlySrc {
                url,
                sha,
                library_dir,
                expected_src,
            } => write!(
                f,
                "Git library from {url} at {sha} ({}) has no {FILE_NAME} and no default \
                 {DEFAULT_SOURCE_PATH:?} directory at {}",
                library_dir.display(),
                expected_src.display()
            ),
            Self::Manifest(error) => error.fmt(f),
            Self::LocalSource(error) => error.fmt(f),
            Self::Io { path, message } => write!(f, "{}: {message}", path.display()),
        }
    }
}

/// Pinned Git dependency resolver backed by an immutable on-disk checkout cache.
///
/// Constructing a `GitResolver` performs no filesystem I/O and spawns no
/// processes; cache directories and Git are only touched when a Git coordinate
/// is resolved.
#[derive(Clone, Debug)]
pub struct GitResolver {
    cache_dir: PathBuf,
    git_program: OsString,
}

impl GitResolver {
    /// Create a resolver storing immutable Git checkouts under `cache_dir/v1`.
    pub fn new(cache_dir: impl Into<PathBuf>) -> Self {
        Self {
            cache_dir: cache_dir.into(),
            git_program: OsString::from("git"),
        }
    }

    /// Create a resolver using [`Self::default_cache_dir`].
    pub fn from_env() -> Self {
        Self::new(Self::default_cache_dir())
    }

    /// Determine the default Git cache directory from `LIGHT_CLJS_DEPS_CACHE`
    /// or the platform user cache directory.
    pub fn default_cache_dir() -> PathBuf {
        if let Some(root) = std::env::var_os(DEPS_CACHE_ENV).filter(|v| !v.is_empty()) {
            return PathBuf::from(root).join("git");
        }
        #[cfg(windows)]
        {
            if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
                return PathBuf::from(local)
                    .join("light-cljs")
                    .join("deps")
                    .join("git");
            }
            if let Some(profile) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
                return PathBuf::from(profile)
                    .join(".cache")
                    .join("light-cljs")
                    .join("deps")
                    .join("git");
            }
        }
        #[cfg(not(windows))]
        {
            if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
                return PathBuf::from(xdg)
                    .join("light-cljs")
                    .join("deps")
                    .join("git");
            }
            if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
                return PathBuf::from(home)
                    .join(".cache")
                    .join("light-cljs")
                    .join("deps")
                    .join("git");
            }
        }
        std::env::temp_dir()
            .join("light-cljs-deps-cache")
            .join("git")
    }

    /// Override the Git executable invoked on cache misses.
    pub fn with_git_program(mut self, program: impl Into<OsString>) -> Self {
        self.git_program = program.into();
        self
    }

    /// The configured Git cache root (containing `v1/`).
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// The versioned cache directory (`<cache_dir>/v1`).
    pub fn store_dir(&self) -> PathBuf {
        self.cache_dir.join(CACHE_VERSION_DIR)
    }

    /// Compute the deterministic checkout directory path for `(url, full_sha)`.
    pub fn checkout_dir_for(&self, url: &str, full_sha: &str) -> PathBuf {
        let key = checkout_key(url, &full_sha.to_ascii_lowercase());
        self.checkouts_dir().join(key)
    }

    pub(crate) fn checkout_marker_path(&self, url: &str, full_sha: &str) -> PathBuf {
        self.checkout_dir_for(url, full_sha)
            .join(CHECKOUT_MARKER_FILE)
    }

    pub(crate) fn tag_marker_path(&self, url: &str, full_sha: &str, tag: &str) -> PathBuf {
        self.tags_dir()
            .join(tag_key(url, &full_sha.to_ascii_lowercase(), tag))
    }

    /// Resolve a pinned [`GitCoordinate`] into an immutable cached checkout and
    /// validate its optional `:git/tag` and `:deps/root`.
    pub fn resolve_checkout(
        &self,
        coordinate: &GitCoordinate,
    ) -> Result<ResolvedGitCheckout, GitResolveError> {
        validate_git_url(&coordinate.url)?;
        let requested_sha = normalize_git_sha(&coordinate.sha)?;
        if let Some(tag) = coordinate.tag.as_deref() {
            validate_git_tag(tag)?;
        }
        if let Some(deps_root) = coordinate.deps_root.as_deref() {
            validate_deps_root(deps_root)?;
        }

        // 1. Lock-free fast offline hit path.
        if let Some((tree_dir, full_sha)) =
            self.try_read_cached(&coordinate.url, &requested_sha, coordinate.tag.as_deref())
        {
            return self.finalize_checkout(
                &coordinate.url,
                tree_dir,
                full_sha,
                coordinate.deps_root.as_deref(),
                CacheStatus::Hit,
            );
        }

        // 2. Slow path: acquire per-repo lock (in-process + OS file lock) so
        //    concurrent threads and processes do not race or fetch redundantly.
        self.prepare_store_dirs()?;
        let is_sha256 = requested_sha.len() == 64;
        let repo_id = repo_key(&coordinate.url, is_sha256);
        let _lock = self.acquire_repo_lock(&repo_id)?;

        // Double-check after acquiring the lock: a peer may have published it.
        if let Some((tree_dir, full_sha)) =
            self.try_read_cached(&coordinate.url, &requested_sha, coordinate.tag.as_deref())
        {
            return self.finalize_checkout(
                &coordinate.url,
                tree_dir,
                full_sha,
                coordinate.deps_root.as_deref(),
                CacheStatus::Hit,
            );
        }

        // Check whether the checkout itself is already cached and only the tag
        // remains unverified.
        let existing_checkout = self.try_read_cached(&coordinate.url, &requested_sha, None);

        let bare_dir = self.repos_dir().join(&repo_id);
        self.ensure_bare_repo(&bare_dir, is_sha256)?;

        let (tree_dir, full_sha) = match (existing_checkout, coordinate.tag.as_deref()) {
            (Some((tree_dir, full_sha)), Some(tag)) => {
                // Checkout is already cached; verify tag against remote.
                let tag_sha =
                    self.fetch_and_peel_tag(&bare_dir, &coordinate.url, tag, &full_sha)?;
                if tag_sha != full_sha {
                    return Err(GitResolveErrorKind::TagMismatch {
                        url: coordinate.url.clone(),
                        tag: tag.to_owned(),
                        expected_sha: full_sha,
                        actual_sha: tag_sha,
                    }
                    .into());
                }
                self.write_verified_tag(&coordinate.url, &full_sha, tag)?;
                (tree_dir, full_sha)
            }
            (Some((tree_dir, full_sha)), None) => (tree_dir, full_sha),
            (None, Some(tag)) => {
                // Verify tag against the pinned SHA before publishing checkout.
                let tag_sha =
                    self.fetch_and_peel_tag(&bare_dir, &coordinate.url, tag, &requested_sha)?;
                if !tag_sha.starts_with(&requested_sha) {
                    return Err(GitResolveErrorKind::TagMismatch {
                        url: coordinate.url.clone(),
                        tag: tag.to_owned(),
                        expected_sha: requested_sha,
                        actual_sha: tag_sha,
                    }
                    .into());
                }
                let full_sha = tag_sha;
                let tree_dir = self.publish_checkout(&bare_dir, &coordinate.url, &full_sha)?;
                if requested_sha != full_sha {
                    self.write_pin_alias(&coordinate.url, &requested_sha, &full_sha)?;
                }
                self.write_verified_tag(&coordinate.url, &full_sha, tag)?;
                (tree_dir, full_sha)
            }
            (None, None) => {
                let full_sha =
                    self.fetch_and_resolve_commit(&bare_dir, &coordinate.url, &requested_sha)?;
                let tree_dir = self.publish_checkout(&bare_dir, &coordinate.url, &full_sha)?;
                if requested_sha != full_sha {
                    self.write_pin_alias(&coordinate.url, &requested_sha, &full_sha)?;
                }
                (tree_dir, full_sha)
            }
        };

        self.finalize_checkout(
            &coordinate.url,
            tree_dir,
            full_sha,
            coordinate.deps_root.as_deref(),
            CacheStatus::Fetched,
        )
    }

    /// Resolve a pinned [`GitCoordinate`], read its selected `deps.edn`
    /// manifest (or source-only `src/` directory), and validate that all
    /// resolved source roots remain confined within the checkout tree.
    pub fn resolve_library(
        &self,
        library: &LibraryName,
        coordinate: &GitCoordinate,
    ) -> Result<ResolvedGitLibrary, GitResolveError> {
        let checkout = self.resolve_checkout(coordinate)?;
        let manifest_path = checkout.library_dir.join(FILE_NAME);
        match fs::symlink_metadata(&manifest_path) {
            Ok(meta) => {
                let canonical_manifest = match canonical_path::canonicalize(&manifest_path) {
                    Ok(path) => path,
                    Err(error) => {
                        if meta.file_type().is_symlink()
                            && let Some(escaped) =
                                escaping_symlink_target(&manifest_path, &checkout.checkout_dir)
                        {
                            return Err(GitResolveErrorKind::PathEscapesCheckout {
                                kind: format!("{FILE_NAME} manifest"),
                                declared_path: FILE_NAME.to_owned(),
                                checkout_dir: checkout.checkout_dir.clone(),
                                resolved_path: escaped,
                            }
                            .into());
                        }
                        return Err(GitResolveErrorKind::Io {
                            path: manifest_path.clone(),
                            message: format!("cannot inspect manifest file: {error}"),
                        }
                        .into());
                    }
                };
                if !canonical_manifest.starts_with(&checkout.checkout_dir) {
                    return Err(GitResolveErrorKind::PathEscapesCheckout {
                        kind: format!("{FILE_NAME} manifest"),
                        declared_path: FILE_NAME.to_owned(),
                        checkout_dir: checkout.checkout_dir.clone(),
                        resolved_path: canonical_manifest,
                    }
                    .into());
                }
                let manifest = LibraryManifest::read(&canonical_manifest)?;
                let source_roots = resolve_confined_manifest_source_roots(
                    &LibraryOwner::Library(library.clone()),
                    &checkout.checkout_dir,
                    &checkout.library_dir,
                    &manifest,
                )?;
                Ok(ResolvedGitLibrary {
                    checkout,
                    manifest: Some(manifest),
                    source_roots,
                })
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let src_path = checkout.library_dir.join(DEFAULT_SOURCE_PATH);
                match fs::metadata(&src_path) {
                    Ok(meta) if meta.is_dir() => {
                        let canonical_src =
                            canonical_path::canonicalize(&src_path).map_err(|error| {
                                GitResolveError::from(GitResolveErrorKind::Io {
                                    path: src_path.clone(),
                                    message: format!("cannot canonicalize source root: {error}"),
                                })
                            })?;
                        if !canonical_src.starts_with(&checkout.checkout_dir) {
                            return Err(GitResolveErrorKind::PathEscapesCheckout {
                                kind: "source path".to_owned(),
                                declared_path: DEFAULT_SOURCE_PATH.to_owned(),
                                checkout_dir: checkout.checkout_dir.clone(),
                                resolved_path: canonical_src,
                            }
                            .into());
                        }
                        Ok(ResolvedGitLibrary {
                            checkout,
                            manifest: None,
                            source_roots: vec![canonical_src],
                        })
                    }
                    Ok(_) => Err(LocalResolveError::from(
                        LocalResolveErrorKind::SourceRootNotDirectory {
                            owner: LibraryOwner::Library(library.clone()),
                            declared_path: DEFAULT_SOURCE_PATH.to_owned(),
                            resolved_path: src_path,
                            manifest: None,
                            span: None,
                            via: Vec::new(),
                        },
                    )
                    .into()),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        Err(GitResolveErrorKind::MissingSourceOnlySrc {
                            url: coordinate.url.clone(),
                            sha: checkout.full_sha.clone(),
                            library_dir: checkout.library_dir.clone(),
                            expected_src: src_path,
                        }
                        .into())
                    }
                    Err(error) => Err(GitResolveErrorKind::Io {
                        path: src_path,
                        message: format!("cannot inspect source directory: {error}"),
                    }
                    .into()),
                }
            }
            Err(error) => Err(GitResolveErrorKind::Io {
                path: manifest_path,
                message: format!("cannot inspect manifest file: {error}"),
            }
            .into()),
        }
    }

    // -----------------------------------------------------------------------
    // Cache directories and locking

    fn locks_dir(&self) -> PathBuf {
        self.store_dir().join("locks")
    }

    fn repos_dir(&self) -> PathBuf {
        self.store_dir().join("repos")
    }

    fn checkouts_dir(&self) -> PathBuf {
        self.store_dir().join("checkouts")
    }

    fn pins_dir(&self) -> PathBuf {
        self.store_dir().join("pins")
    }

    fn tags_dir(&self) -> PathBuf {
        self.store_dir().join("tags")
    }

    fn prepare_store_dirs(&self) -> Result<(), GitResolveError> {
        for dir in [
            self.locks_dir(),
            self.repos_dir(),
            self.checkouts_dir(),
            self.pins_dir(),
            self.tags_dir(),
        ] {
            fs::create_dir_all(&dir).map_err(|error| GitResolveErrorKind::Io {
                path: dir,
                message: format!("cannot create Git cache directory: {error}"),
            })?;
        }
        Ok(())
    }

    fn acquire_repo_lock(&self, repo_id: &str) -> Result<RepoLockGuard, GitResolveError> {
        let lock_path = self.locks_dir().join(format!("repo-{repo_id}.lock"));
        let canonical_key = self
            .locks_dir()
            .canonicalize()
            .unwrap_or_else(|_| self.locks_dir())
            .join(format!("repo-{repo_id}.lock"));

        // Serialize threads within the same process first, then acquire the
        // OS advisory lock to serialize across processes.
        let mutex = in_process_mutex(&canonical_key);
        let process_guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|error| GitResolveErrorKind::Io {
                path: lock_path.clone(),
                message: format!("cannot open Git cache lock: {error}"),
            })?;
        file.lock().map_err(|error| GitResolveErrorKind::Io {
            path: lock_path,
            message: format!("cannot acquire Git cache lock: {error}"),
        })?;
        Ok(RepoLockGuard {
            _file: file,
            _process_guard: process_guard,
        })
    }

    // -----------------------------------------------------------------------
    // Lock-free cache lookup and marker verification

    fn try_read_cached(
        &self,
        url: &str,
        requested_sha: &str,
        tag: Option<&str>,
    ) -> Option<(PathBuf, String)> {
        let (tree_dir, full_sha) = self.try_read_cached_checkout(url, requested_sha)?;
        if let Some(tag) = tag {
            let tag_path = self.tags_dir().join(tag_key(url, &full_sha, tag));
            if !is_valid_tag_record(&tag_path, url, &full_sha, tag) {
                return None;
            }
        }
        Some((tree_dir, full_sha))
    }

    fn try_read_cached_checkout(
        &self,
        url: &str,
        requested_sha: &str,
    ) -> Option<(PathBuf, String)> {
        // Direct lookup (immediate hit for full 40- or 64-char SHAs).
        let direct_dir = self.checkouts_dir().join(checkout_key(url, requested_sha));
        if is_valid_checkout(&direct_dir, url, requested_sha) {
            return Some((direct_dir.join(TREE_SUBDIR), requested_sha.to_owned()));
        }

        // Alias lookup for abbreviated SHAs.
        let pin_path = self.pins_dir().join(pin_key(url, requested_sha));
        let full_sha = read_valid_pin_record(&pin_path, url, requested_sha)?;
        let checkout_dir = self.checkouts_dir().join(checkout_key(url, &full_sha));
        if is_valid_checkout(&checkout_dir, url, &full_sha) {
            return Some((checkout_dir.join(TREE_SUBDIR), full_sha));
        }
        None
    }

    // -----------------------------------------------------------------------
    // Git subprocess helpers (argument arrays only)

    fn git_command(&self) -> Command {
        let mut cmd = Command::new(&self.git_program);
        for var in CLEARED_GIT_ENV_VARS {
            cmd.env_remove(var);
        }
        cmd.env("GIT_TERMINAL_PROMPT", "0");
        cmd.arg("-c").arg("protocol.ext.allow=never");
        cmd.arg("-c").arg("gc.auto=0");
        cmd
    }

    fn run_git(
        &self,
        args: &[OsString],
        extra_env: &[(&str, &Path)],
    ) -> Result<GitOutput, GitResolveError> {
        let mut cmd = self.git_command();
        cmd.args(args);
        for (key, value) in extra_env {
            cmd.env(key, value);
        }
        let output = cmd.output().map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                GitResolveError::from(GitResolveErrorKind::GitNotFound {
                    program: self.git_program.to_string_lossy().into_owned(),
                    message: error.to_string(),
                })
            } else {
                GitResolveError::from(GitResolveErrorKind::Io {
                    path: PathBuf::from(&self.git_program),
                    message: format!("cannot execute git: {error}"),
                })
            }
        })?;
        Ok(GitOutput {
            success: output.status.success(),
            status: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    fn ensure_bare_repo(&self, bare_dir: &Path, is_sha256: bool) -> Result<(), GitResolveError> {
        if is_valid_bare_repo(bare_dir, is_sha256) {
            cleanup_stale_git_locks(bare_dir)?;
            return Ok(());
        }
        // Clean up any partial or damaged directory left by an interrupted write.
        if bare_dir.exists() || fs::symlink_metadata(bare_dir).is_ok() {
            remove_path_any(bare_dir)?;
        }
        let mut args = vec![OsString::from("init"), OsString::from("--bare")];
        if is_sha256 {
            args.push(OsString::from("--object-format=sha256"));
        }
        args.push(bare_dir.as_os_str().to_os_string());
        let output = self.run_git(&args, &[])?;
        if !output.success {
            return Err(git_failed(&args, &output));
        }
        Ok(())
    }

    fn rev_parse_commit(
        &self,
        bare_dir: &Path,
        rev: &str,
    ) -> Result<Result<String, String>, GitResolveError> {
        let args = vec![
            OsString::from("--git-dir"),
            bare_dir.as_os_str().to_os_string(),
            OsString::from("rev-parse"),
            OsString::from("--verify"),
            OsString::from(format!("{rev}^{{commit}}")),
        ];
        let output = self.run_git(&args, &[])?;
        if output.success {
            let full_sha = output.stdout.trim().to_ascii_lowercase();
            if is_full_hex_sha(&full_sha) {
                return Ok(Ok(full_sha));
            }
        }
        Ok(Err(output.stderr))
    }

    fn fetch_and_peel_tag(
        &self,
        bare_dir: &Path,
        url: &str,
        tag: &str,
        expected_sha: &str,
    ) -> Result<String, GitResolveError> {
        let tag_ref = format!("refs/tags/{tag}");
        let args = vec![
            OsString::from("--git-dir"),
            bare_dir.as_os_str().to_os_string(),
            OsString::from("fetch"),
            OsString::from("--no-tags"),
            OsString::from("--depth=1"),
            OsString::from("--"),
            OsString::from(url),
            OsString::from(&tag_ref),
        ];
        let output = self.run_git(&args, &[])?;
        if !output.success {
            if output
                .stderr
                .to_ascii_lowercase()
                .contains("couldn't find remote ref")
            {
                return Err(GitResolveErrorKind::TagNotFound {
                    url: url.to_owned(),
                    tag: tag.to_owned(),
                    expected_sha: expected_sha.to_owned(),
                }
                .into());
            }
            // Distinguish unreachable repository from a missing tag across Git
            // versions and transports via `ls-remote`.
            let probe_args = vec![
                OsString::from("--git-dir"),
                bare_dir.as_os_str().to_os_string(),
                OsString::from("ls-remote"),
                OsString::from("--tags"),
                OsString::from("--"),
                OsString::from(url),
                OsString::from(&tag_ref),
            ];
            let probe = self.run_git(&probe_args, &[])?;
            if probe.success && probe.stdout.trim().is_empty() {
                return Err(GitResolveErrorKind::TagNotFound {
                    url: url.to_owned(),
                    tag: tag.to_owned(),
                    expected_sha: expected_sha.to_owned(),
                }
                .into());
            }
            return Err(git_failed(&args, &output));
        }

        match self.rev_parse_commit(bare_dir, "FETCH_HEAD")? {
            Ok(commit_sha) => Ok(commit_sha),
            Err(_) => {
                // The tag exists on the remote, but does not peel to a commit
                // (for example, it points directly to a blob or tree).
                let raw_args = vec![
                    OsString::from("--git-dir"),
                    bare_dir.as_os_str().to_os_string(),
                    OsString::from("rev-parse"),
                    OsString::from("--verify"),
                    OsString::from("FETCH_HEAD"),
                ];
                let raw = self.run_git(&raw_args, &[])?;
                let actual = raw.stdout.trim();
                let actual_desc = if actual.is_empty() {
                    "a non-commit Git object".to_owned()
                } else {
                    format!("non-commit object {actual}")
                };
                Err(GitResolveErrorKind::TagMismatch {
                    url: url.to_owned(),
                    tag: tag.to_owned(),
                    expected_sha: expected_sha.to_owned(),
                    actual_sha: actual_desc,
                }
                .into())
            }
        }
    }

    fn fetch_and_resolve_commit(
        &self,
        bare_dir: &Path,
        url: &str,
        requested_sha: &str,
    ) -> Result<String, GitResolveError> {
        // Fast check if the bare repo already contains the pinned commit.
        if let Ok(full_sha) = self.rev_parse_commit(bare_dir, requested_sha)?
            && full_sha.starts_with(requested_sha)
        {
            return Ok(full_sha);
        }

        // For full SHAs (40 or 64 hex chars), try a shallow single-commit fetch first.
        if is_full_hex_sha(requested_sha) {
            let args = vec![
                OsString::from("--git-dir"),
                bare_dir.as_os_str().to_os_string(),
                OsString::from("fetch"),
                OsString::from("--no-tags"),
                OsString::from("--depth=1"),
                OsString::from("--"),
                OsString::from(url),
                OsString::from(requested_sha),
            ];
            let output = self.run_git(&args, &[])?;
            if output.success
                && let Ok(full_sha) = self.rev_parse_commit(bare_dir, requested_sha)?
                && full_sha.starts_with(requested_sha)
            {
                return Ok(full_sha);
            }
            if !output.success {
                cleanup_stale_git_locks(bare_dir)?;
            }
        }

        // Fall back to fetching branches and tags (also required for abbreviated SHAs
        // or remotes that disallow arbitrary SHA-in-want). Unshallow if a previous
        // shallow fetch created a boundary in this bare repository.
        let mut args = vec![
            OsString::from("--git-dir"),
            bare_dir.as_os_str().to_os_string(),
            OsString::from("fetch"),
            OsString::from("--tags"),
        ];
        if bare_dir.join("shallow").exists() {
            args.push(OsString::from("--unshallow"));
        }
        args.push(OsString::from("--"));
        args.push(OsString::from(url));
        args.push(OsString::from("+refs/heads/*:refs/remotes/origin/*"));
        args.push(OsString::from("+refs/tags/*:refs/tags/*"));

        let output = self.run_git(&args, &[])?;
        if !output.success {
            return Err(git_failed(&args, &output));
        }

        if let Ok(full_sha) = self.rev_parse_commit(bare_dir, requested_sha)?
            && full_sha.starts_with(requested_sha)
        {
            return Ok(full_sha);
        }

        // Last resort for repositories with a commit reachable only from a detached HEAD.
        let mut head_args = vec![
            OsString::from("--git-dir"),
            bare_dir.as_os_str().to_os_string(),
            OsString::from("fetch"),
            OsString::from("--no-tags"),
        ];
        if bare_dir.join("shallow").exists() {
            head_args.push(OsString::from("--unshallow"));
        }
        head_args.push(OsString::from("--"));
        head_args.push(OsString::from(url));
        head_args.push(OsString::from("HEAD"));
        let _ = self.run_git(&head_args, &[])?;

        match self.rev_parse_commit(bare_dir, requested_sha)? {
            Ok(full_sha) if full_sha.starts_with(requested_sha) => Ok(full_sha),
            Ok(other) => Err(GitResolveErrorKind::CommitNotFound {
                url: url.to_owned(),
                sha: requested_sha.to_owned(),
                detail: format!("resolved unexpected commit {other}"),
            }
            .into()),
            Err(stderr) => Err(GitResolveErrorKind::CommitNotFound {
                url: url.to_owned(),
                sha: requested_sha.to_owned(),
                detail: stderr,
            }
            .into()),
        }
    }

    // -----------------------------------------------------------------------
    // Atomic staging and publication

    fn publish_checkout(
        &self,
        bare_dir: &Path,
        url: &str,
        full_sha: &str,
    ) -> Result<PathBuf, GitResolveError> {
        let key = checkout_key(url, full_sha);
        let checkouts_dir = self.checkouts_dir();
        let final_dir = checkouts_dir.join(&key);

        // If already validly published (for example, by a full-SHA request before
        // an abbreviated-SHA request), reuse without re-extracting.
        if is_valid_checkout(&final_dir, url, full_sha) {
            cleanup_stale_checkout_temps(&checkouts_dir, &key, None);
            return Ok(final_dir.join(TREE_SUBDIR));
        }

        let staging = StagingDirGuard::create(&checkouts_dir, &key)?;
        let stage_tree = staging.path().join(TREE_SUBDIR);
        fs::create_dir(&stage_tree).map_err(|error| GitResolveErrorKind::Io {
            path: stage_tree.clone(),
            message: format!("cannot create staging tree directory: {error}"),
        })?;

        let temp_index = staging.path().join(TEMP_INDEX_FILE);
        let index_env = [("GIT_INDEX_FILE", temp_index.as_path())];

        let read_tree_args = vec![
            OsString::from("--git-dir"),
            bare_dir.as_os_str().to_os_string(),
            OsString::from("read-tree"),
            OsString::from(full_sha),
        ];
        let rt_out = self.run_git(&read_tree_args, &index_env)?;
        if !rt_out.success {
            return Err(git_failed(&read_tree_args, &rt_out));
        }

        let checkout_args = vec![
            // Keep pinned source bytes independent of Git for Windows' default
            // line-ending conversion. The library's own attributes still apply.
            OsString::from("-c"),
            OsString::from("core.autocrlf=false"),
            OsString::from("--git-dir"),
            bare_dir.as_os_str().to_os_string(),
            OsString::from("--work-tree"),
            stage_tree.as_os_str().to_os_string(),
            OsString::from("checkout-index"),
            OsString::from("-a"),
            OsString::from("-f"),
        ];
        let ci_out = self.run_git(&checkout_args, &index_env)?;
        if !ci_out.success {
            return Err(git_failed(&checkout_args, &ci_out));
        }

        if temp_index.exists() {
            fs::remove_file(&temp_index).map_err(|error| GitResolveErrorKind::Io {
                path: temp_index.clone(),
                message: format!("cannot remove temporary Git index: {error}"),
            })?;
        }

        let marker_path = staging.path().join(CHECKOUT_MARKER_FILE);
        let marker_content = format_checkout_marker(url, full_sha);
        write_all_new(&marker_path, marker_content.as_bytes())?;

        // If a previous interrupted or corrupted directory occupies `final_dir`,
        // move it aside before atomically publishing the fresh staging directory.
        if final_dir.exists() || fs::symlink_metadata(&final_dir).is_ok() {
            if is_valid_checkout(&final_dir, url, full_sha) {
                cleanup_stale_checkout_temps(&checkouts_dir, &key, Some(staging.path()));
                return Ok(final_dir.join(TREE_SUBDIR));
            }
            quarantine_and_remove(&checkouts_dir, &final_dir, &key)?;
        }

        match fs::rename(staging.path(), &final_dir) {
            Ok(()) => {
                staging.disarm();
                cleanup_stale_checkout_temps(&checkouts_dir, &key, None);
                Ok(final_dir.join(TREE_SUBDIR))
            }
            Err(_) if is_valid_checkout(&final_dir, url, full_sha) => {
                // Another writer published the exact same immutable checkout first.
                Ok(final_dir.join(TREE_SUBDIR))
            }
            Err(error) => Err(GitResolveErrorKind::Io {
                path: final_dir,
                message: format!("cannot atomically publish Git checkout: {error}"),
            }
            .into()),
        }
    }

    fn write_pin_alias(
        &self,
        url: &str,
        requested_sha: &str,
        full_sha: &str,
    ) -> Result<(), GitResolveError> {
        let key = pin_key(url, requested_sha);
        let path = self.pins_dir().join(&key);
        let content = format_pin_record(url, requested_sha, full_sha);
        write_atomic_file(&self.pins_dir(), &path, &key, content.as_bytes())
    }

    fn write_verified_tag(
        &self,
        url: &str,
        full_sha: &str,
        tag: &str,
    ) -> Result<(), GitResolveError> {
        let key = tag_key(url, full_sha, tag);
        let path = self.tags_dir().join(&key);
        let content = format_tag_record(url, full_sha, tag);
        write_atomic_file(&self.tags_dir(), &path, &key, content.as_bytes())
    }

    // -----------------------------------------------------------------------
    // `:deps/root` resolution and confinement

    fn finalize_checkout(
        &self,
        url: &str,
        tree_dir: PathBuf,
        full_sha: String,
        deps_root: Option<&str>,
        cache_status: CacheStatus,
    ) -> Result<ResolvedGitCheckout, GitResolveError> {
        let canonical_checkout =
            canonical_path::canonicalize(&tree_dir).map_err(|error| GitResolveErrorKind::Io {
                path: tree_dir,
                message: format!("cannot canonicalize cached Git checkout: {error}"),
            })?;

        let library_dir = match deps_root {
            None => canonical_checkout.clone(),
            Some(raw_root) => {
                let candidate = join_relative_segments(&canonical_checkout, raw_root);
                match fs::metadata(&candidate) {
                    Ok(meta) if meta.is_dir() => {}
                    Ok(_) => {
                        return Err(GitResolveErrorKind::DepsRootNotDirectory {
                            url: url.to_owned(),
                            sha: full_sha,
                            deps_root: raw_root.to_owned(),
                            resolved_path: candidate,
                        }
                        .into());
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        if let Some(escaped) =
                            escaping_symlink_target(&candidate, &canonical_checkout)
                        {
                            return Err(GitResolveErrorKind::PathEscapesCheckout {
                                kind: ":deps/root".to_owned(),
                                declared_path: raw_root.to_owned(),
                                checkout_dir: canonical_checkout,
                                resolved_path: escaped,
                            }
                            .into());
                        }
                        return Err(GitResolveErrorKind::MissingDepsRoot {
                            url: url.to_owned(),
                            sha: full_sha,
                            deps_root: raw_root.to_owned(),
                            checkout_dir: canonical_checkout,
                        }
                        .into());
                    }
                    Err(error) => {
                        return Err(GitResolveErrorKind::Io {
                            path: candidate,
                            message: format!("cannot inspect :deps/root directory: {error}"),
                        }
                        .into());
                    }
                }
                let canonical_sub = canonical_path::canonicalize(&candidate).map_err(|error| {
                    GitResolveErrorKind::Io {
                        path: candidate,
                        message: format!("cannot canonicalize :deps/root directory: {error}"),
                    }
                })?;
                if !canonical_sub.starts_with(&canonical_checkout) {
                    return Err(GitResolveErrorKind::PathEscapesCheckout {
                        kind: ":deps/root".to_owned(),
                        declared_path: raw_root.to_owned(),
                        checkout_dir: canonical_checkout,
                        resolved_path: canonical_sub,
                    }
                    .into());
                }
                canonical_sub
            }
        };

        Ok(ResolvedGitCheckout {
            checkout_dir: canonical_checkout,
            library_dir,
            full_sha,
            cache_status,
        })
    }
}

// ---------------------------------------------------------------------------
// Manifest path confinement inside a Git checkout

/// Resolve a `deps.edn`'s `:paths` inside `library_dir`, rejecting any path
/// that is absolute or escapes `checkout_dir` (lexically or via symlinks).
pub(crate) fn resolve_confined_manifest_source_roots(
    owner: &LibraryOwner,
    checkout_dir: &Path,
    library_dir: &Path,
    manifest: &LibraryManifest,
) -> Result<Vec<PathBuf>, GitResolveError> {
    if manifest.paths_defaulted() {
        let candidate = library_dir.join(DEFAULT_SOURCE_PATH);
        return match fs::metadata(&candidate) {
            Ok(meta) if meta.is_dir() => {
                let canonical = canonical_path::canonicalize(&candidate).map_err(|error| {
                    GitResolveErrorKind::Io {
                        path: candidate,
                        message: format!("cannot canonicalize source root: {error}"),
                    }
                })?;
                if !canonical.starts_with(checkout_dir) {
                    return Err(GitResolveErrorKind::PathEscapesCheckout {
                        kind: "source path".to_owned(),
                        declared_path: DEFAULT_SOURCE_PATH.to_owned(),
                        checkout_dir: checkout_dir.to_path_buf(),
                        resolved_path: canonical,
                    }
                    .into());
                }
                Ok(vec![canonical])
            }
            Ok(_) => Err(
                LocalResolveError::from(LocalResolveErrorKind::SourceRootNotDirectory {
                    owner: owner.clone(),
                    declared_path: DEFAULT_SOURCE_PATH.to_owned(),
                    resolved_path: candidate,
                    manifest: Some(manifest.path().to_owned()),
                    span: None,
                    via: Vec::new(),
                })
                .into(),
            ),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(GitResolveErrorKind::Io {
                path: candidate,
                message: format!("cannot inspect source directory: {error}"),
            }
            .into()),
        };
    }

    let mut roots = Vec::with_capacity(manifest.paths().len());
    for entry in manifest.paths() {
        let span = entry
            .span
            .clone()
            .expect("explicit :paths entry always carries a manifest span");
        let candidate = check_confined_relative_candidate(
            "source path",
            checkout_dir,
            library_dir,
            &entry.path,
        )?;
        match fs::metadata(&candidate) {
            Ok(meta) if meta.is_dir() => {
                let canonical = canonical_path::canonicalize(&candidate).map_err(|error| {
                    GitResolveErrorKind::Io {
                        path: candidate,
                        message: format!("cannot canonicalize source root: {error}"),
                    }
                })?;
                if !canonical.starts_with(checkout_dir) {
                    return Err(GitResolveErrorKind::PathEscapesCheckout {
                        kind: "source path".to_owned(),
                        declared_path: entry.path.clone(),
                        checkout_dir: checkout_dir.to_path_buf(),
                        resolved_path: canonical,
                    }
                    .into());
                }
                roots.push(canonical);
            }
            Ok(_) => {
                return Err(LocalResolveError::from(
                    LocalResolveErrorKind::SourceRootNotDirectory {
                        owner: owner.clone(),
                        declared_path: entry.path.clone(),
                        resolved_path: candidate,
                        manifest: Some(manifest.path().to_owned()),
                        span: Some(span),
                        via: Vec::new(),
                    },
                )
                .into());
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(
                    LocalResolveError::from(LocalResolveErrorKind::MissingSourceRoot {
                        owner: owner.clone(),
                        declared_path: entry.path.clone(),
                        resolved_path: candidate,
                        manifest: manifest.path().to_owned(),
                        span,
                        via: Vec::new(),
                    })
                    .into(),
                );
            }
            Err(error) => {
                return Err(GitResolveErrorKind::Io {
                    path: candidate,
                    message: format!("cannot inspect source directory: {error}"),
                }
                .into());
            }
        }
    }
    Ok(roots)
}

/// Validate that a relative path (`:paths` entry or `:local/root` declared
/// inside a Git checkout) is not absolute and stays inside `checkout_dir`
/// while preserving OS symlink semantics before collapsing `..`.
pub(crate) fn check_confined_relative_candidate(
    kind: &str,
    checkout_dir: &Path,
    base_dir: &Path,
    declared_path: &str,
) -> Result<PathBuf, GitResolveError> {
    if is_absolute_path_text(declared_path) {
        return Err(GitResolveErrorKind::PathEscapesCheckout {
            kind: kind.to_owned(),
            declared_path: declared_path.to_owned(),
            checkout_dir: checkout_dir.to_path_buf(),
            resolved_path: PathBuf::from(declared_path),
        }
        .into());
    }

    // Walk segments relative to canonical `base_dir`, canonicalizing each
    // existing segment before applying `..` so symlinks like
    // `alias -> components/a` followed by `../src` resolve to `components/src`
    // rather than collapsing `alias/..` lexically.
    let mut current = base_dir.to_path_buf();
    let mut all_exist = true;
    let mut segments = declared_path
        .split(['/', '\\'])
        .filter(|segment| !segment.is_empty() && *segment != ".");

    while let Some(segment) = segments.next() {
        if segment == ".." {
            if all_exist {
                if !current.is_dir() {
                    all_exist = false;
                    current.push("..");
                    continue;
                }
                current.pop();
                if !current.starts_with(checkout_dir) {
                    let resolved = escape_diagnostic_path(current, segments, checkout_dir);
                    return Err(GitResolveErrorKind::PathEscapesCheckout {
                        kind: kind.to_owned(),
                        declared_path: declared_path.to_owned(),
                        checkout_dir: checkout_dir.to_path_buf(),
                        resolved_path: resolved,
                    }
                    .into());
                }
            } else {
                current.push("..");
                let lexical = lexical_normalize(&current);
                if !lexical.starts_with(checkout_dir) {
                    let resolved = escape_diagnostic_path(lexical, segments, checkout_dir);
                    return Err(GitResolveErrorKind::PathEscapesCheckout {
                        kind: kind.to_owned(),
                        declared_path: declared_path.to_owned(),
                        checkout_dir: checkout_dir.to_path_buf(),
                        resolved_path: resolved,
                    }
                    .into());
                }
            }
            continue;
        }

        current.push(segment);
        if all_exist {
            match canonical_path::canonicalize(&current) {
                Ok(canonical) => {
                    if !canonical.starts_with(checkout_dir) {
                        let resolved = escape_diagnostic_path(canonical, segments, checkout_dir);
                        return Err(GitResolveErrorKind::PathEscapesCheckout {
                            kind: kind.to_owned(),
                            declared_path: declared_path.to_owned(),
                            checkout_dir: checkout_dir.to_path_buf(),
                            resolved_path: resolved,
                        }
                        .into());
                    }
                    current = canonical;
                }
                Err(_) => {
                    if let Some(escaped) = escaping_symlink_target(&current, checkout_dir) {
                        let resolved = escape_diagnostic_path(escaped, segments, checkout_dir);
                        return Err(GitResolveErrorKind::PathEscapesCheckout {
                            kind: kind.to_owned(),
                            declared_path: declared_path.to_owned(),
                            checkout_dir: checkout_dir.to_path_buf(),
                            resolved_path: resolved,
                        }
                        .into());
                    }
                    all_exist = false;
                }
            }
        }
    }

    Ok(current)
}

fn escape_diagnostic_path<'a>(
    base: PathBuf,
    rest: impl Iterator<Item = &'a str>,
    checkout_dir: &Path,
) -> PathBuf {
    let mut full = base.clone();
    for segment in rest {
        full.push(segment);
    }
    let normalized = lexical_normalize(&full);
    if !normalized.starts_with(checkout_dir) {
        normalized
    } else {
        base
    }
}

// ---------------------------------------------------------------------------
// Input validation helpers

fn validate_git_url(url: &str) -> Result<(), GitResolveError> {
    if url.trim().is_empty() || url.contains(['\0', '\n', '\r']) {
        return Err(GitResolveErrorKind::InvalidUrl {
            url: url.to_owned(),
            reason: "must be a non-empty single-line URL string".to_owned(),
        }
        .into());
    }
    if url.starts_with('-') {
        return Err(GitResolveErrorKind::InvalidUrl {
            url: url.to_owned(),
            reason: "URL must not start with '-'".to_owned(),
        }
        .into());
    }
    if url
        .as_bytes()
        .get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"ext::"))
    {
        return Err(GitResolveErrorKind::InvalidUrl {
            url: url.to_owned(),
            reason: "the Git ext:: protocol is not allowed".to_owned(),
        }
        .into());
    }
    Ok(())
}

fn normalize_git_sha(sha: &str) -> Result<String, GitResolveError> {
    let valid_len = (7..=40).contains(&sha.len()) || sha.len() == 64;
    if !valid_len || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(GitResolveErrorKind::InvalidSha {
            sha: sha.to_owned(),
            reason: "must be 7-40 or 64 hexadecimal characters".to_owned(),
        }
        .into());
    }
    Ok(sha.to_ascii_lowercase())
}

fn is_full_hex_sha(sha: &str) -> bool {
    (sha.len() == 40 || sha.len() == 64) && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn validate_git_tag(tag: &str) -> Result<(), GitResolveError> {
    if tag.trim().is_empty() {
        return Err(GitResolveErrorKind::InvalidTag {
            tag: tag.to_owned(),
            reason: "must be a non-empty tag name".to_owned(),
        }
        .into());
    }
    if tag.starts_with(['-', '/', '.']) || tag.ends_with(['/', '.']) || tag.ends_with(".lock") {
        return Err(GitResolveErrorKind::InvalidTag {
            tag: tag.to_owned(),
            reason: "is not a valid Git tag name".to_owned(),
        }
        .into());
    }
    if tag.contains("..")
        || tag.contains("//")
        || tag.contains("@{")
        || tag.bytes().any(|b| {
            b < 0x20
                || b == 0x7f
                || b.is_ascii_whitespace()
                || matches!(b, b':' | b'*' | b'?' | b'[' | b'~' | b'^' | b'\\')
        })
    {
        return Err(GitResolveErrorKind::InvalidTag {
            tag: tag.to_owned(),
            reason: "contains characters disallowed in Git tag names".to_owned(),
        }
        .into());
    }
    for segment in tag.split('/') {
        if segment.is_empty() || segment.starts_with('.') || segment.ends_with(".lock") {
            return Err(GitResolveErrorKind::InvalidTag {
                tag: tag.to_owned(),
                reason: "contains an invalid path segment for a Git tag name".to_owned(),
            }
            .into());
        }
    }
    Ok(())
}

fn validate_deps_root(deps_root: &str) -> Result<(), GitResolveError> {
    if deps_root.is_empty() || deps_root.contains('\0') {
        return Err(GitResolveErrorKind::InvalidDepsRoot {
            deps_root: deps_root.to_owned(),
            reason: "must be a non-empty relative path".to_owned(),
        }
        .into());
    }
    if !is_safe_relative_subpath(deps_root) {
        return Err(GitResolveErrorKind::InvalidDepsRoot {
            deps_root: deps_root.to_owned(),
            reason: "must stay within the repository (relative path without '..')".to_owned(),
        }
        .into());
    }
    Ok(())
}

fn is_absolute_path_text(text: &str) -> bool {
    if text.starts_with('/') || text.starts_with('\\') {
        return true;
    }
    if text.as_bytes().get(1) == Some(&b':') && text.as_bytes()[0].is_ascii_alphabetic() {
        return true;
    }
    Path::new(text).is_absolute()
}

fn join_relative_segments(base: &Path, raw: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for segment in raw.split(['/', '\\']) {
        if segment.is_empty() || segment == "." {
            continue;
        }
        out.push(segment);
    }
    out
}

fn escaping_symlink_target(candidate: &Path, checkout_dir: &Path) -> Option<PathBuf> {
    let mut current = candidate.to_path_buf();
    for _ in 0..40 {
        let meta = fs::symlink_metadata(&current).ok()?;
        if !meta.file_type().is_symlink() {
            return None;
        }
        let target = fs::read_link(&current).ok()?;
        let resolved = if target.is_absolute() {
            target
        } else {
            current.parent().unwrap_or(checkout_dir).join(&target)
        };
        let normalized = lexical_normalize(&resolved);
        if !normalized.starts_with(checkout_dir) {
            return Some(normalized);
        }
        current = normalized;
    }
    None
}

fn lexical_normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(out.components().next_back(), Some(Component::Normal(_))) {
                    out.pop();
                } else if !out.has_root() {
                    out.push("..");
                }
            }
            other => out.push(other),
        }
    }
    if out.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        out
    }
}

// ---------------------------------------------------------------------------
// Cache key computation & marker record serialization

fn repo_key(url: &str, is_sha256: bool) -> String {
    let mut fp = Fingerprint::new("light-cljs.git.repo.v1");
    fp.text(url).flag(is_sha256);
    hex(&fp.finish())
}

fn checkout_key(url: &str, full_sha: &str) -> String {
    let mut fp = Fingerprint::new("light-cljs.git.checkout.v1");
    fp.text(url).text(full_sha);
    hex(&fp.finish())
}

fn pin_key(url: &str, requested_sha: &str) -> String {
    let mut fp = Fingerprint::new("light-cljs.git.pin.v1");
    fp.text(url).text(requested_sha);
    hex(&fp.finish())
}

fn tag_key(url: &str, full_sha: &str, tag: &str) -> String {
    let mut fp = Fingerprint::new("light-cljs.git.tag.v1");
    fp.text(url).text(full_sha).text(tag);
    hex(&fp.finish())
}

fn format_checkout_marker(url: &str, full_sha: &str) -> String {
    format!("{CHECKOUT_MARKER_HEADER}\nurl={url}\nsha={full_sha}\n")
}

fn is_valid_checkout(dir: &Path, expected_url: &str, expected_full_sha: &str) -> bool {
    let Ok(dir_meta) = fs::symlink_metadata(dir) else {
        return false;
    };
    if !dir_meta.is_dir() {
        return false;
    }
    let tree_dir = dir.join(TREE_SUBDIR);
    let Ok(tree_meta) = fs::symlink_metadata(&tree_dir) else {
        return false;
    };
    if !tree_meta.is_dir() {
        return false;
    }
    let marker_path = dir.join(CHECKOUT_MARKER_FILE);
    let Ok(marker_meta) = fs::symlink_metadata(&marker_path) else {
        return false;
    };
    if !marker_meta.is_file() {
        return false;
    }
    let Ok(text) = fs::read_to_string(&marker_path) else {
        return false;
    };
    text == format_checkout_marker(expected_url, expected_full_sha)
}

fn format_pin_record(url: &str, requested_sha: &str, full_sha: &str) -> String {
    format!("{PIN_HEADER}\nurl={url}\nrequested={requested_sha}\nsha={full_sha}\n")
}

fn read_valid_pin_record(
    path: &Path,
    expected_url: &str,
    expected_requested: &str,
) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let mut lines = text.lines();
    if lines.next()? != PIN_HEADER {
        return None;
    }
    if lines.next()?.strip_prefix("url=")? != expected_url {
        return None;
    }
    if lines.next()?.strip_prefix("requested=")? != expected_requested {
        return None;
    }
    let full_sha = lines.next()?.strip_prefix("sha=")?;
    if lines.next().is_some() {
        return None;
    }
    if !is_full_hex_sha(full_sha) || !full_sha.starts_with(expected_requested) {
        return None;
    }
    Some(full_sha.to_owned())
}

fn format_tag_record(url: &str, full_sha: &str, tag: &str) -> String {
    format!("{TAG_HEADER}\nurl={url}\nsha={full_sha}\ntag={tag}\n")
}

fn is_valid_tag_record(
    path: &Path,
    expected_url: &str,
    expected_sha: &str,
    expected_tag: &str,
) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    text == format_tag_record(expected_url, expected_sha, expected_tag)
}

// ---------------------------------------------------------------------------
// Filesystem staging, atomic writes, and lock guards

struct GitOutput {
    success: bool,
    status: Option<i32>,
    stdout: String,
    stderr: String,
}

fn git_failed(args: &[OsString], output: &GitOutput) -> GitResolveError {
    GitResolveErrorKind::GitCommandFailed {
        args: args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect(),
        status: output.status,
        stderr: output.stderr.clone(),
    }
    .into()
}

struct RepoLockGuard {
    _file: fs::File,
    _process_guard: std::sync::MutexGuard<'static, ()>,
}

fn in_process_mutex(key: &Path) -> &'static Mutex<()> {
    static LOCKS: OnceLock<Mutex<HashMap<PathBuf, &'static Mutex<()>>>> = OnceLock::new();
    let table = LOCKS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = table.lock().unwrap_or_else(|e| e.into_inner());
    guard
        .entry(key.to_path_buf())
        .or_insert_with(|| Box::leak(Box::new(Mutex::new(()))))
}

struct StagingDirGuard {
    path: Option<PathBuf>,
}

impl StagingDirGuard {
    fn create(parent: &Path, key: &str) -> Result<Self, GitResolveError> {
        let pid = std::process::id();
        loop {
            let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".tmp-{key}-{pid}-{seq}"));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path: Some(path) }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(GitResolveErrorKind::Io {
                        path,
                        message: format!("cannot create staging directory: {error}"),
                    }
                    .into());
                }
            }
        }
    }

    fn path(&self) -> &Path {
        self.path.as_deref().expect("staging directory still armed")
    }

    fn disarm(mut self) {
        self.path = None;
    }
}

impl Drop for StagingDirGuard {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = fs::remove_dir_all(&path);
        }
    }
}

struct TempFileGuard {
    path: Option<PathBuf>,
}

impl TempFileGuard {
    fn create(parent: &Path, key: &str, bytes: &[u8]) -> Result<Self, GitResolveError> {
        let pid = std::process::id();
        loop {
            let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".tmp-{key}-{pid}-{seq}"));
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => {
                    let guard = Self {
                        path: Some(path.clone()),
                    };
                    file.write_all(bytes)
                        .and_then(|()| file.flush())
                        .map_err(|error| GitResolveErrorKind::Io {
                            path,
                            message: format!("cannot write temporary cache file: {error}"),
                        })?;
                    return Ok(guard);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(GitResolveErrorKind::Io {
                        path,
                        message: format!("cannot create temporary cache file: {error}"),
                    }
                    .into());
                }
            }
        }
    }

    fn path(&self) -> &Path {
        self.path.as_deref().expect("temp file still armed")
    }

    fn disarm(mut self) {
        self.path = None;
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = fs::remove_file(&path);
        }
    }
}

fn write_all_new(path: &Path, bytes: &[u8]) -> Result<(), GitResolveError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| GitResolveErrorKind::Io {
            path: path.to_path_buf(),
            message: format!("cannot create checkout marker file: {error}"),
        })?;
    file.write_all(bytes)
        .and_then(|()| file.flush())
        .map_err(|error| GitResolveErrorKind::Io {
            path: path.to_path_buf(),
            message: format!("cannot write checkout marker file: {error}"),
        })?;
    Ok(())
}

fn write_atomic_file(
    parent: &Path,
    target: &Path,
    key: &str,
    bytes: &[u8],
) -> Result<(), GitResolveError> {
    let temp = TempFileGuard::create(parent, key, bytes)?;
    match fs::rename(temp.path(), target) {
        Ok(()) => {
            temp.disarm();
            Ok(())
        }
        Err(_) if fs::read(target).is_ok_and(|existing| existing == bytes) => Ok(()),
        Err(error) => {
            // On Windows, renaming over an existing corrupted file may fail
            // until the corrupted target is removed.
            if target.exists() {
                let _ = fs::remove_file(target);
                if fs::rename(temp.path(), target).is_ok() {
                    temp.disarm();
                    return Ok(());
                }
            }
            Err(GitResolveErrorKind::Io {
                path: target.to_path_buf(),
                message: format!("cannot atomically publish cache file: {error}"),
            }
            .into())
        }
    }
}

fn quarantine_and_remove(parent: &Path, target: &Path, key: &str) -> Result<(), GitResolveError> {
    let pid = std::process::id();
    let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let quarantine = parent.join(format!(".corrupt-{key}-{pid}-{seq}"));
    if fs::rename(target, &quarantine).is_ok() {
        let _ = remove_path_any(&quarantine);
        return Ok(());
    }
    remove_path_any(target)
}

fn remove_path_any(path: &Path) -> Result<(), GitResolveError> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(GitResolveErrorKind::Io {
                path: path.to_path_buf(),
                message: format!("cannot inspect path for cleanup: {error}"),
            }
            .into());
        }
    };
    let result = if meta.is_dir() && !meta.file_type().is_symlink() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    result.map_err(|error| {
        GitResolveErrorKind::Io {
            path: path.to_path_buf(),
            message: format!("cannot remove stale cache entry: {error}"),
        }
        .into()
    })
}

fn is_valid_bare_repo(bare_dir: &Path, is_sha256: bool) -> bool {
    let head = bare_dir.join("HEAD");
    let config = bare_dir.join("config");
    if !head.is_file()
        || !config.is_file()
        || !bare_dir.join("objects").is_dir()
        || !bare_dir.join("refs").is_dir()
    {
        return false;
    }
    let Ok(head_text) = fs::read_to_string(&head) else {
        return false;
    };
    let Ok(config_text) = fs::read_to_string(&config) else {
        return false;
    };
    if head_text.trim().is_empty() || config_text.trim().is_empty() {
        return false;
    }
    let shallow = bare_dir.join("shallow");
    match fs::symlink_metadata(&shallow) {
        Ok(meta) => {
            if !meta.is_file() {
                return false;
            }
            let Ok(text) = fs::read_to_string(&shallow) else {
                return false;
            };
            let expected_len = if is_sha256 { 64 } else { 40 };
            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed.len() != expected_len
                    || !trimmed.bytes().all(|byte| byte.is_ascii_hexdigit())
                {
                    return false;
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return false,
    }
    true
}

/// Remove stale `.lock` files left inside a cached bare Git repository by an
/// interrupted or killed Git process.
///
/// Safe because callers hold the exclusive per-repository `RepoLockGuard`,
/// ensuring no active Git process is using `bare_dir`.
fn cleanup_stale_git_locks(bare_dir: &Path) -> Result<(), GitResolveError> {
    let mut stack = vec![bare_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(GitResolveErrorKind::Io {
                    path: dir,
                    message: format!("cannot scan cached bare Git repository: {error}"),
                }
                .into());
            }
        };
        for entry in entries {
            let entry = entry.map_err(|error| GitResolveErrorKind::Io {
                path: dir.clone(),
                message: format!("cannot read cached bare Git repository entry: {error}"),
            })?;
            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(ft) => ft,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(GitResolveErrorKind::Io {
                        path,
                        message: format!(
                            "cannot inspect cached bare Git repository entry: {error}"
                        ),
                    }
                    .into());
                }
            };
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                // Skip `objects/??` loose object fanout directories where Git
                // never creates lock files.
                let is_loose_object_fanout = dir.file_name().is_some_and(|n| n == "objects")
                    && entry.file_name().to_str().is_some_and(|name| {
                        name.len() == 2 && name.bytes().all(|byte| byte.is_ascii_hexdigit())
                    });
                if !is_loose_object_fanout {
                    stack.push(path);
                }
            } else if file_type.is_file() && entry.file_name().to_string_lossy().ends_with(".lock")
            {
                match fs::remove_file(&path) {
                    Ok(()) => {}
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => {
                        return Err(GitResolveErrorKind::Io {
                            path,
                            message: format!("cannot remove stale Git lock file: {error}"),
                        }
                        .into());
                    }
                }
            }
        }
    }
    Ok(())
}

fn cleanup_stale_checkout_temps(checkouts_dir: &Path, key: &str, keep: Option<&Path>) {
    let prefix = format!(".tmp-{key}-");
    let Ok(entries) = fs::read_dir(checkouts_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if keep.is_some_and(|kept| kept == path) {
            continue;
        }
        let name = entry.file_name();
        if name.to_string_lossy().starts_with(&prefix) {
            let _ = remove_path_any(&path);
        }
    }
}
