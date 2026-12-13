//! Immutable JAR source and resource extraction into compiler source roots.
//!
//! Materializes supported light-cljs source files (`.lcljs`, `.cljs`, `.cljc`)
//! and supported compile-time text resources from cached Maven JARs into
//! content-addressed, atomically published cache directories so
//! [`crate::source_provider::FileSourceProvider`] and the compiler can read
//! them directly without a JVM or repeated extraction on warm builds.
//!
//! JVM code (`.clj`, `.class`, `.java`, native libraries, nested archives,
//! `META-INF/**`, `WEB-INF/**`) is excluded. Source-free JARs record a
//! completion marker with `has_sources=false` and return `root: None` without
//! creating or adding an empty source root.
//!
//! On-disk cache layout under `<cache_dir>/v1/`:
//! ```text
//! v1/
//!   locks/
//!     extract-<key>.lock                      advisory lock per JAR digest
//!   extracted/
//!     <key>/                                  immutable published entry
//!       .light-cljs-jar-extract               completion marker & limits metadata
//!       root/                                 compiler source root (omitted if source-free)
//!     .tmp-<key>-<pid>-<seq>/                 staging directory, never read
//! ```

use std::{
    collections::HashMap,
    fmt, fs,
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    io::Write,
    sync::atomic::{AtomicU64, Ordering},
};

use crate::{
    canonical_path,
    maven_resolver::{CachedArtifact, MavenArtifactKind, MavenResolver},
    sha256::{Fingerprint, Sha256, hex as sha256_hex},
};

const CACHE_VERSION_DIR: &str = "v1";
const EXTRACTED_SUBDIR: &str = "extracted";
const LOCKS_SUBDIR: &str = "locks";
const ROOT_SUBDIR: &str = "root";
const MARKER_FILE: &str = ".light-cljs-jar-extract";
const MARKER_HEADER: &str = "light-cljs-jar-extract-v1";

const STREAM_BUFFER_SIZE: usize = 32 * 1024;
const ENTRY_BATCH_SIZE: usize = 512;

const LOCAL_HEADER_SIG: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
const CENTRAL_HEADER_SIG: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
const EOCD_SIG: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
const ZIP64_EOCD_SIG: [u8; 4] = [0x50, 0x4b, 0x06, 0x06];
const ZIP64_LOCATOR_SIG: [u8; 4] = [0x50, 0x4b, 0x06, 0x07];

const MIN_EOCD_LEN: u64 = 22;
const MAX_EOCD_SEARCH: u64 = MIN_EOCD_LEN + 65_535;
const ZIP64_LOCATOR_LEN: u64 = 20;
const MIN_ZIP64_EOCD_LEN: u64 = 56;
const CENTRAL_HEADER_FIXED_LEN: u64 = 46;
const LOCAL_HEADER_FIXED_LEN: u64 = 30;

#[cfg(not(target_arch = "wasm32"))]
const FLAG_ENCRYPTED: u16 = 0x0001;
const FLAG_DATA_DESCRIPTOR: u16 = 0x0008;
#[cfg(not(target_arch = "wasm32"))]
const FLAG_STRONG_ENCRYPTED: u16 = 0x0040;

const METHOD_STORE: u16 = 0;
#[cfg(not(target_arch = "wasm32"))]
const METHOD_DEFLATE: u16 = 8;

#[cfg(any(not(target_arch = "wasm32"), test))]
const UNIX_MODE_TYPE_MASK: u16 = 0o170000;
#[cfg(any(not(target_arch = "wasm32"), test))]
const UNIX_MODE_SYMLINK: u16 = 0o120000;
#[cfg(any(not(target_arch = "wasm32"), test))]
const UNIX_MODE_REG: u16 = 0o100000;
#[cfg(any(not(target_arch = "wasm32"), test))]
const UNIX_MODE_DIR: u16 = 0o040000;

/// Default maximum number of entries permitted in a single JAR archive.
pub const DEFAULT_MAX_ENTRY_COUNT: usize = 100_000;
/// Default maximum uncompressed size of a single materialized entry (32 MiB).
pub const DEFAULT_MAX_ENTRY_BYTES: u64 = 32 * 1024 * 1024;
/// Default maximum cumulative uncompressed bytes materialized from one JAR (128 MiB).
pub const DEFAULT_MAX_TOTAL_BYTES: u64 = 128 * 1024 * 1024;

/// Compiler source extensions materialized from JARs.
pub const SUPPORTED_SOURCE_EXTENSIONS: &[&str] = &["lcljs", "cljs", "cljc"];

/// Compile-time UTF-8 text resource extensions materialized from JARs for
/// `light.build/resource` and `light.build/resource?`.
pub const SUPPORTED_RESOURCE_EXTENSIONS: &[&str] = &[
    "edn", "json", "txt", "md", "css", "html", "htm", "svg", "csv", "tsv", "yaml", "yml", "toml",
    "sql", "graphql", "gql",
];

#[cfg(not(target_arch = "wasm32"))]
static NEXT_TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

// ---------------------------------------------------------------------------
// Entry classification

/// Whether a normalized JAR entry path is materialized as a compiler source,
/// materialized as a supported resource, or excluded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryDisposition {
    Source,
    Resource,
    Excluded,
}

impl EntryDisposition {
    pub fn is_materialized(self) -> bool {
        !matches!(self, Self::Excluded)
    }
}

/// Classify a normalized slash-separated relative JAR entry path.
///
/// Always excludes `META-INF/**` and `WEB-INF/**` (case-insensitively),
/// hidden dotfiles with empty stems, `.clj`, `.class`, `.java`, native
/// libraries, nested archives, and other unsupported files.
pub fn classify_jar_entry_path(normalized_path: &str) -> EntryDisposition {
    let first_segment = normalized_path.split('/').next().unwrap_or(normalized_path);
    if first_segment.eq_ignore_ascii_case("META-INF")
        || first_segment.eq_ignore_ascii_case("WEB-INF")
    {
        return EntryDisposition::Excluded;
    }

    let filename = normalized_path
        .rsplit('/')
        .next()
        .unwrap_or(normalized_path);
    let Some((stem, ext)) = filename.rsplit_once('.') else {
        return EntryDisposition::Excluded;
    };
    if stem.is_empty() || ext.is_empty() {
        return EntryDisposition::Excluded;
    }

    if SUPPORTED_SOURCE_EXTENSIONS.contains(&ext) {
        EntryDisposition::Source
    } else if SUPPORTED_RESOURCE_EXTENSIONS.contains(&ext) {
        EntryDisposition::Resource
    } else {
        EntryDisposition::Excluded
    }
}

// ---------------------------------------------------------------------------
// Public configuration, results, and errors

/// Resource bounds enforced when validating and materializing a JAR archive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExtractLimits {
    /// Maximum number of entries allowed in the JAR central directory.
    pub max_entry_count: usize,
    /// Maximum uncompressed bytes allowed for a single materialized entry.
    pub max_entry_bytes: u64,
    /// Maximum cumulative uncompressed bytes materialized from a single JAR.
    pub max_total_bytes: u64,
}

impl Default for ExtractLimits {
    fn default() -> Self {
        Self {
            max_entry_count: DEFAULT_MAX_ENTRY_COUNT,
            max_entry_bytes: DEFAULT_MAX_ENTRY_BYTES,
            max_total_bytes: DEFAULT_MAX_TOTAL_BYTES,
        }
    }
}

/// Whether JAR extraction hit the immutable cache or materialized fresh files.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExtractCacheStatus {
    /// Served directly from the immutable extraction cache without re-extracting.
    Hit,
    /// Extracted from the JAR and published atomically into the cache.
    Extracted,
}

/// Outcome of materializing a JAR into an immutable cached compiler source root.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtractedJar {
    /// Canonical path to the immutable extracted source root directory, or
    /// `None` when the JAR contains no supported sources or resources.
    pub root: Option<PathBuf>,
    /// Content SHA-256 of the source JAR archive (64 lowercase hex chars).
    pub jar_sha256: String,
    /// Byte size of the source JAR archive.
    pub jar_size: u64,
    /// Number of materialized files (`0` when `root` is `None`).
    pub file_count: u64,
    /// Total uncompressed bytes materialized (`0` when `root` is `None`).
    pub extracted_bytes: u64,
    /// Whether this lookup was served from cache without re-extraction.
    pub cache_status: ExtractCacheStatus,
}

/// An error validating or extracting sources from a Maven JAR archive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JarExtractError(Box<JarExtractErrorKind>);

impl JarExtractError {
    pub fn kind(&self) -> &JarExtractErrorKind {
        &self.0
    }

    pub fn into_kind(self) -> JarExtractErrorKind {
        *self.0
    }
}

impl From<JarExtractErrorKind> for JarExtractError {
    fn from(kind: JarExtractErrorKind) -> Self {
        Self(Box::new(kind))
    }
}

impl fmt::Display for JarExtractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for JarExtractError {}

/// Detailed variant of [`JarExtractError`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JarExtractErrorKind {
    InvalidArtifactKind {
        path: PathBuf,
        kind: MavenArtifactKind,
    },
    InvalidDigest {
        path: PathBuf,
        digest: String,
    },
    PathTraversal {
        jar_path: PathBuf,
        entry: String,
        reason: String,
    },
    SymlinkEntry {
        jar_path: PathBuf,
        entry: String,
    },
    SpecialFileEntry {
        jar_path: PathBuf,
        entry: String,
        mode: u16,
    },
    DuplicatePath {
        jar_path: PathBuf,
        entry: String,
        existing: String,
        reason: String,
    },
    EntryTooLarge {
        jar_path: PathBuf,
        entry: String,
        limit_bytes: u64,
        actual_bytes: Option<u64>,
    },
    TotalExtractedTooLarge {
        jar_path: PathBuf,
        entry: String,
        limit_bytes: u64,
        accumulated_bytes: u64,
    },
    TooManyEntries {
        jar_path: PathBuf,
        count: u64,
        limit: usize,
    },
    EncryptedEntry {
        jar_path: PathBuf,
        entry: String,
    },
    UnsupportedCompression {
        jar_path: PathBuf,
        entry: String,
        method: u16,
    },
    CorruptArchive {
        jar_path: PathBuf,
        reason: String,
    },
    UnsupportedPlatform {
        reason: String,
    },
    Io {
        path: PathBuf,
        message: String,
    },
}

impl fmt::Display for JarExtractErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArtifactKind { path, kind } => write!(
                f,
                "cannot extract sources from Maven {kind} artifact {}: expected a JAR archive",
                path.display()
            ),
            Self::InvalidDigest { path, digest } => write!(
                f,
                "invalid SHA-256 digest {digest:?} supplied for JAR {}",
                path.display()
            ),
            Self::PathTraversal {
                jar_path,
                entry,
                reason,
            } => write!(
                f,
                "unsafe path {entry:?} in JAR {}: {reason}",
                jar_path.display()
            ),
            Self::SymlinkEntry { jar_path, entry } => write!(
                f,
                "symbolic link entry {entry:?} is not allowed in JAR {}",
                jar_path.display()
            ),
            Self::SpecialFileEntry {
                jar_path,
                entry,
                mode,
            } => write!(
                f,
                "special file entry {entry:?} (mode 0o{mode:06o}) is not allowed in JAR {}",
                jar_path.display()
            ),
            Self::DuplicatePath {
                jar_path,
                entry,
                existing,
                reason,
            } => write!(
                f,
                "conflicting entry {entry:?} in JAR {} (conflicts with {existing:?}): {reason}",
                jar_path.display()
            ),
            Self::EntryTooLarge {
                jar_path,
                entry,
                limit_bytes,
                actual_bytes,
            } => {
                write!(
                    f,
                    "entry {entry:?} in JAR {} exceeds maximum uncompressed size of {limit_bytes} bytes",
                    jar_path.display()
                )?;
                if let Some(actual) = actual_bytes {
                    write!(f, " (found {actual} bytes)")?;
                }
                Ok(())
            }
            Self::TotalExtractedTooLarge {
                jar_path,
                entry,
                limit_bytes,
                accumulated_bytes,
            } => write!(
                f,
                "extracting {entry:?} from JAR {} exceeds maximum total extracted size of \
                 {limit_bytes} bytes ({accumulated_bytes} bytes)",
                jar_path.display()
            ),
            Self::TooManyEntries {
                jar_path,
                count,
                limit,
            } => write!(
                f,
                "JAR {} declares {count} entries, exceeding maximum of {limit}",
                jar_path.display()
            ),
            Self::EncryptedEntry { jar_path, entry } => write!(
                f,
                "encrypted entry {entry:?} is not supported in JAR {}",
                jar_path.display()
            ),
            Self::UnsupportedCompression {
                jar_path,
                entry,
                method,
            } => write!(
                f,
                "unsupported ZIP compression method {method} for entry {entry:?} in JAR {}",
                jar_path.display()
            ),
            Self::CorruptArchive { jar_path, reason } => {
                write!(f, "corrupt JAR archive {}: {reason}", jar_path.display())
            }
            Self::UnsupportedPlatform { reason } => {
                write!(
                    f,
                    "JAR extraction is not supported on this platform: {reason}"
                )
            }
            Self::Io { path, message } => write!(f, "{}: {message}", path.display()),
        }
    }
}

// ---------------------------------------------------------------------------
// JarExtractor

/// Content-addressed, immutable JAR source extractor backed by `<cache_dir>/v1/`.
///
/// Constructing a `JarExtractor` performs no filesystem I/O.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JarExtractor {
    cache_dir: PathBuf,
    limits: ExtractLimits,
}

impl JarExtractor {
    /// Create an extractor storing immutable roots under `cache_dir/v1/extracted/`.
    pub fn new(cache_dir: impl Into<PathBuf>) -> Self {
        Self {
            cache_dir: cache_dir.into(),
            limits: ExtractLimits::default(),
        }
    }

    /// Create an extractor using the default Maven cache directory
    /// ([`MavenResolver::default_cache_dir`]).
    pub fn from_env() -> Self {
        Self::new(MavenResolver::default_cache_dir())
    }

    /// Override the extraction safety limits.
    pub fn with_limits(mut self, limits: ExtractLimits) -> Self {
        self.limits = limits;
        self
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    pub fn store_dir(&self) -> PathBuf {
        self.cache_dir.join(CACHE_VERSION_DIR)
    }

    pub fn limits(&self) -> ExtractLimits {
        self.limits
    }

    /// Compute the deterministic extraction cache directory for a JAR's
    /// content digest and byte length.
    pub fn extraction_dir_for(&self, jar_sha256: &str, jar_size: u64) -> PathBuf {
        self.extracted_dir().join(extract_key(jar_sha256, jar_size))
    }

    pub(crate) fn marker_path_for(&self, jar_sha256: &str, jar_size: u64) -> PathBuf {
        self.extraction_dir_for(jar_sha256, jar_size)
            .join(MARKER_FILE)
    }

    /// Extract supported sources and resources from a validated Maven
    /// [`CachedArtifact`], reusing its recorded SHA-256 and size without
    /// re-hashing or opening the JAR on warm cache hits.
    pub fn extract_cached_artifact(
        &self,
        artifact: &CachedArtifact,
    ) -> Result<ExtractedJar, JarExtractError> {
        if artifact.provenance.kind != MavenArtifactKind::Jar {
            return Err(JarExtractErrorKind::InvalidArtifactKind {
                path: artifact.path.clone(),
                kind: artifact.provenance.kind,
            }
            .into());
        }
        self.extract_jar_with_digest(
            &artifact.path,
            artifact.provenance.size,
            &artifact.provenance.sha256,
        )
    }

    /// Extract supported sources and resources from `jar_path`, hashing the
    /// archive to compute its immutable content-addressed cache key.
    pub fn extract_jar(&self, jar_path: &Path) -> Result<ExtractedJar, JarExtractError> {
        let (jar_size, jar_sha256) = hash_jar_file(jar_path)?;
        self.extract_jar_with_digest(jar_path, jar_size, &jar_sha256)
    }

    /// Extract supported sources and resources from `jar_path` using a
    /// precomputed `(jar_size, jar_sha256)` content identity.
    ///
    /// On a warm cache hit, `jar_path` is not opened or decompressed.
    pub fn extract_jar_with_digest(
        &self,
        jar_path: &Path,
        jar_size: u64,
        jar_sha256: &str,
    ) -> Result<ExtractedJar, JarExtractError> {
        let normalized_sha256 = normalize_sha256(jar_path, jar_sha256)?;
        let key = extract_key(&normalized_sha256, jar_size);
        let entry_dir = self.extracted_dir().join(&key);

        // 1. Lock-free fast warm hit path.
        if let Some(hit) =
            self.try_read_cached_extract(jar_path, &entry_dir, &normalized_sha256, jar_size)?
        {
            return Ok(hit);
        }

        // 2. Slow path: acquire per-key lock (in-process + OS file lock) to
        //    serialize concurrent writers and atomic publication.
        self.prepare_store_dirs()?;
        let _lock = self.acquire_extract_lock(&key)?;

        // Double-check after acquiring the lock in case a concurrent writer
        // finished publishing while we waited.
        if let Some(hit) =
            self.try_read_cached_extract(jar_path, &entry_dir, &normalized_sha256, jar_size)?
        {
            cleanup_stale_temps(&self.extracted_dir(), &key, None);
            return Ok(hit);
        }

        self.extract_and_publish(jar_path, &key, &entry_dir, &normalized_sha256, jar_size)
    }

    fn extracted_dir(&self) -> PathBuf {
        self.store_dir().join(EXTRACTED_SUBDIR)
    }

    fn locks_dir(&self) -> PathBuf {
        self.store_dir().join(LOCKS_SUBDIR)
    }

    fn prepare_store_dirs(&self) -> Result<(), JarExtractError> {
        for dir in [self.locks_dir(), self.extracted_dir()] {
            fs::create_dir_all(&dir).map_err(|error| JarExtractErrorKind::Io {
                path: dir,
                message: format!("cannot create JAR extraction cache directory: {error}"),
            })?;
        }
        Ok(())
    }

    fn acquire_extract_lock(&self, key: &str) -> Result<ExtractLockGuard, JarExtractError> {
        let lock_name = format!("extract-{key}.lock");
        let lock_path = self.locks_dir().join(&lock_name);
        let canonical_key = self
            .locks_dir()
            .canonicalize()
            .unwrap_or_else(|_| self.locks_dir())
            .join(&lock_name);

        let mutex = in_process_mutex(&canonical_key);
        let process_guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|error| JarExtractErrorKind::Io {
                path: lock_path.clone(),
                message: format!("cannot open JAR extraction cache lock: {error}"),
            })?;
        file.lock().map_err(|error| JarExtractErrorKind::Io {
            path: lock_path,
            message: format!("cannot acquire JAR extraction cache lock: {error}"),
        })?;
        Ok(ExtractLockGuard {
            _file: file,
            _process_guard: process_guard,
        })
    }

    fn try_read_cached_extract(
        &self,
        jar_path: &Path,
        entry_dir: &Path,
        expected_sha256: &str,
        expected_size: u64,
    ) -> Result<Option<ExtractedJar>, JarExtractError> {
        let Some(marker) = read_valid_marker(entry_dir, expected_sha256, expected_size) else {
            return Ok(None);
        };

        // Re-check caller's configured limits even on cache hits so a cached
        // entry produced under looser limits cannot bypass stricter caller limits.
        if marker.entry_count > self.limits.max_entry_count as u64 {
            return Err(JarExtractErrorKind::TooManyEntries {
                jar_path: jar_path.to_path_buf(),
                count: marker.entry_count,
                limit: self.limits.max_entry_count,
            }
            .into());
        }
        if marker.max_entry_bytes > self.limits.max_entry_bytes {
            return Err(JarExtractErrorKind::EntryTooLarge {
                jar_path: jar_path.to_path_buf(),
                entry: "<cached entry>".to_owned(),
                limit_bytes: self.limits.max_entry_bytes,
                actual_bytes: Some(marker.max_entry_bytes),
            }
            .into());
        }
        if marker.extracted_bytes > self.limits.max_total_bytes {
            return Err(JarExtractErrorKind::TotalExtractedTooLarge {
                jar_path: jar_path.to_path_buf(),
                entry: "<cached archive>".to_owned(),
                limit_bytes: self.limits.max_total_bytes,
                accumulated_bytes: marker.extracted_bytes,
            }
            .into());
        }

        let root = if marker.has_sources {
            let root_dir = entry_dir.join(ROOT_SUBDIR);
            let canonical = canonical_path::canonicalize(&root_dir).map_err(|error| {
                JarExtractErrorKind::Io {
                    path: root_dir,
                    message: format!("cannot canonicalize cached JAR source root: {error}"),
                }
            })?;
            Some(canonical)
        } else {
            None
        };

        Ok(Some(ExtractedJar {
            root,
            jar_sha256: marker.jar_sha256,
            jar_size: marker.jar_size,
            file_count: marker.file_count,
            extracted_bytes: marker.extracted_bytes,
            cache_status: ExtractCacheStatus::Hit,
        }))
    }

    #[cfg(target_arch = "wasm32")]
    fn extract_and_publish(
        &self,
        _jar_path: &Path,
        _key: &str,
        _entry_dir: &Path,
        _jar_sha256: &str,
        _jar_size: u64,
    ) -> Result<ExtractedJar, JarExtractError> {
        Err(JarExtractErrorKind::UnsupportedPlatform {
            reason: "wasm32 targets cannot extract JAR archives to disk".to_owned(),
        }
        .into())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn extract_and_publish(
        &self,
        jar_path: &Path,
        key: &str,
        entry_dir: &Path,
        jar_sha256: &str,
        jar_size: u64,
    ) -> Result<ExtractedJar, JarExtractError> {
        let mut jar_file = fs::File::open(jar_path).map_err(|error| JarExtractErrorKind::Io {
            path: jar_path.to_path_buf(),
            message: format!("cannot open JAR archive: {error}"),
        })?;

        let plan = plan_jar_extraction(jar_path, &mut jar_file, self.limits)?;

        let extracted_parent = self.extracted_dir();
        let staging = StagingDirGuard::create(&extracted_parent, key)?;

        let mut total_written: u64 = 0;
        let mut max_entry_written: u64 = 0;

        if !plan.entries.is_empty() {
            let stage_root = staging.path().join(ROOT_SUBDIR);
            fs::create_dir(&stage_root).map_err(|error| JarExtractErrorKind::Io {
                path: stage_root.clone(),
                message: format!("cannot create JAR extraction root directory: {error}"),
            })?;

            for entry in &plan.entries {
                let written = extract_entry_to_file(
                    jar_path,
                    &mut jar_file,
                    entry,
                    &stage_root,
                    self.limits,
                    total_written,
                )?;
                total_written = total_written.saturating_add(written);
                max_entry_written = max_entry_written.max(written);
            }
        }

        let has_sources = !plan.entries.is_empty();
        let file_count = plan.entries.len() as u64;
        let marker = ExtractMarker {
            jar_sha256: jar_sha256.to_owned(),
            jar_size,
            has_sources,
            entry_count: plan.total_entries,
            file_count,
            max_entry_bytes: max_entry_written,
            extracted_bytes: total_written,
        };
        let marker_path = staging.path().join(MARKER_FILE);
        write_all_new(&marker_path, format_marker(&marker).as_bytes())?;

        // If a previous interrupted or corrupted directory occupies `entry_dir`,
        // move it aside before atomically publishing the fresh staging directory.
        if entry_dir.exists() || fs::symlink_metadata(entry_dir).is_ok() {
            if let Some(hit) =
                self.try_read_cached_extract(jar_path, entry_dir, jar_sha256, jar_size)?
            {
                cleanup_stale_temps(&extracted_parent, key, Some(staging.path()));
                return Ok(hit);
            }
            quarantine_and_remove(&extracted_parent, entry_dir, key)?;
        }

        match fs::rename(staging.path(), entry_dir) {
            Ok(()) => {
                staging.disarm();
                cleanup_stale_temps(&extracted_parent, key, None);
                let root = if has_sources {
                    let root_dir = entry_dir.join(ROOT_SUBDIR);
                    let canonical = canonical_path::canonicalize(&root_dir).map_err(|error| {
                        JarExtractErrorKind::Io {
                            path: root_dir,
                            message: format!(
                                "cannot canonicalize published JAR source root: {error}"
                            ),
                        }
                    })?;
                    Some(canonical)
                } else {
                    None
                };
                Ok(ExtractedJar {
                    root,
                    jar_sha256: jar_sha256.to_owned(),
                    jar_size,
                    file_count,
                    extracted_bytes: total_written,
                    cache_status: ExtractCacheStatus::Extracted,
                })
            }
            Err(_) => {
                if let Some(hit) =
                    self.try_read_cached_extract(jar_path, entry_dir, jar_sha256, jar_size)?
                {
                    return Ok(hit);
                }
                Err(JarExtractErrorKind::Io {
                    path: entry_dir.to_path_buf(),
                    message: "cannot atomically publish extracted JAR cache directory".to_owned(),
                }
                .into())
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Extraction planning (Pass 1: ZIP validation + security + deduplication)

#[cfg(not(target_arch = "wasm32"))]
struct MaterializedEntry {
    normalized_path: String,
    data_offset: u64,
    comp_size: u64,
    uncomp_size: u64,
    crc32: u32,
    method: u16,
}

#[cfg(not(target_arch = "wasm32"))]
struct ExtractionPlan {
    total_entries: u64,
    entries: Vec<MaterializedEntry>,
}

#[cfg(not(target_arch = "wasm32"))]
fn plan_jar_extraction(
    jar_path: &Path,
    file: &mut fs::File,
    limits: ExtractLimits,
) -> Result<ExtractionPlan, JarExtractError> {
    let mut entries = Vec::new();
    let mut seen_files_ci: HashMap<String, String> = HashMap::new();
    let mut seen_dirs_ci: HashMap<String, String> = HashMap::new();
    let mut seen_explicit_dirs_ci: HashMap<String, String> = HashMap::new();
    let mut declared_total_bytes: u64 = 0;

    let total_entries = scan_zip_entries(
        file,
        Some(limits.max_entry_count),
        |record| -> Result<(), JarExtractError> {
            let raw_name = std::str::from_utf8(&record.name).map_err(|_| {
                JarExtractError::from(JarExtractErrorKind::CorruptArchive {
                    jar_path: jar_path.to_path_buf(),
                    reason: "JAR entry filename is not valid UTF-8".to_owned(),
                })
            })?;

            // Check symlink and special Unix file modes on EVERY entry first.
            let is_unix_dir = check_entry_file_type(
                jar_path,
                raw_name,
                record.version_made_by,
                record.external_attrs,
            )?;

            // Normalize and reject any path traversal on EVERY entry.
            let normalized = normalize_entry_path(jar_path, raw_name, is_unix_dir)?;

            match normalized {
                NormalizedEntryPath::RootDir => {
                    if record.uncomp_size != 0 {
                        return Err(JarExtractErrorKind::CorruptArchive {
                            jar_path: jar_path.to_path_buf(),
                            reason: format!("directory entry {raw_name:?} has non-zero payload"),
                        }
                        .into());
                    }
                    Ok(())
                }
                NormalizedEntryPath::Dir(dir_path) => {
                    if record.uncomp_size != 0 {
                        return Err(JarExtractErrorKind::CorruptArchive {
                            jar_path: jar_path.to_path_buf(),
                            reason: format!("directory entry {raw_name:?} has non-zero payload"),
                        }
                        .into());
                    }
                    let dir_ci = dir_path.to_lowercase();
                    if let Some(existing) = seen_files_ci.get(&dir_ci) {
                        return Err(JarExtractErrorKind::DuplicatePath {
                            jar_path: jar_path.to_path_buf(),
                            entry: dir_path,
                            existing: existing.clone(),
                            reason: "directory entry collides with materialized file path"
                                .to_owned(),
                        }
                        .into());
                    }
                    seen_explicit_dirs_ci.entry(dir_ci).or_insert(dir_path);
                    Ok(())
                }
                NormalizedEntryPath::File(file_path) => {
                    if !classify_jar_entry_path(&file_path).is_materialized() {
                        return Ok(());
                    }

                    // Materialized entry checks: encryption, compression, sizes, duplicates.
                    if record.flags & (FLAG_ENCRYPTED | FLAG_STRONG_ENCRYPTED) != 0 {
                        return Err(JarExtractErrorKind::EncryptedEntry {
                            jar_path: jar_path.to_path_buf(),
                            entry: file_path,
                        }
                        .into());
                    }
                    if record.method != METHOD_STORE && record.method != METHOD_DEFLATE {
                        return Err(JarExtractErrorKind::UnsupportedCompression {
                            jar_path: jar_path.to_path_buf(),
                            entry: file_path,
                            method: record.method,
                        }
                        .into());
                    }

                    if record.uncomp_size > limits.max_entry_bytes {
                        return Err(JarExtractErrorKind::EntryTooLarge {
                            jar_path: jar_path.to_path_buf(),
                            entry: file_path,
                            limit_bytes: limits.max_entry_bytes,
                            actual_bytes: Some(record.uncomp_size),
                        }
                        .into());
                    }

                    declared_total_bytes = declared_total_bytes.saturating_add(record.uncomp_size);
                    if declared_total_bytes > limits.max_total_bytes {
                        return Err(JarExtractErrorKind::TotalExtractedTooLarge {
                            jar_path: jar_path.to_path_buf(),
                            entry: file_path,
                            limit_bytes: limits.max_total_bytes,
                            accumulated_bytes: declared_total_bytes,
                        }
                        .into());
                    }

                    // Check duplicate file path (exact and case-insensitive) and
                    // file-vs-directory conflicts.
                    let path_ci = file_path.to_lowercase();
                    if let Some(existing) = seen_files_ci.get(&path_ci) {
                        let reason = if existing == &file_path {
                            "duplicate archive entry path".to_owned()
                        } else {
                            "case-insensitive archive entry path collision".to_owned()
                        };
                        return Err(JarExtractErrorKind::DuplicatePath {
                            jar_path: jar_path.to_path_buf(),
                            entry: file_path,
                            existing: existing.clone(),
                            reason,
                        }
                        .into());
                    }
                    if let Some(existing) = seen_dirs_ci
                        .get(&path_ci)
                        .or_else(|| seen_explicit_dirs_ci.get(&path_ci))
                    {
                        return Err(JarExtractErrorKind::DuplicatePath {
                            jar_path: jar_path.to_path_buf(),
                            entry: file_path,
                            existing: existing.clone(),
                            reason: "file path collides with directory path".to_owned(),
                        }
                        .into());
                    }

                    // Check every proper ancestor directory against previously seen files.
                    for (slash_idx, _) in file_path.match_indices('/') {
                        let ancestor = &file_path[..slash_idx];
                        let ancestor_ci = ancestor.to_lowercase();
                        if let Some(existing) = seen_files_ci.get(&ancestor_ci) {
                            let reason = format!(
                                "ancestor directory {ancestor:?} collides with materialized file"
                            );
                            return Err(JarExtractErrorKind::DuplicatePath {
                                jar_path: jar_path.to_path_buf(),
                                entry: file_path,
                                existing: existing.clone(),
                                reason,
                            }
                            .into());
                        }
                        seen_dirs_ci
                            .entry(ancestor_ci)
                            .or_insert_with(|| file_path.clone());
                    }

                    seen_files_ci.insert(path_ci, file_path.clone());

                    entries.push(MaterializedEntry {
                        normalized_path: file_path,
                        data_offset: record.data_offset,
                        comp_size: record.comp_size,
                        uncomp_size: record.uncomp_size,
                        crc32: record.crc32,
                        method: record.method,
                    });
                    Ok(())
                }
            }
        },
    )
    .map_err(|err| match err {
        ZipScanError::Corrupt(reason) => JarExtractErrorKind::CorruptArchive {
            jar_path: jar_path.to_path_buf(),
            reason,
        }
        .into(),
        ZipScanError::TooManyEntries { count, limit } => JarExtractErrorKind::TooManyEntries {
            jar_path: jar_path.to_path_buf(),
            count,
            limit,
        }
        .into(),
        ZipScanError::Io(context, error) => JarExtractErrorKind::Io {
            path: jar_path.to_path_buf(),
            message: format!("{context}: {error}"),
        }
        .into(),
        ZipScanError::Callback(error) => error,
    })?;

    Ok(ExtractionPlan {
        total_entries,
        entries,
    })
}

// ---------------------------------------------------------------------------
// Extraction execution (Pass 2: bounded streaming STORE / DEFLATE + CRC-32)

#[cfg(not(target_arch = "wasm32"))]
fn extract_entry_to_file(
    jar_path: &Path,
    jar_file: &mut fs::File,
    entry: &MaterializedEntry,
    stage_root: &Path,
    limits: ExtractLimits,
    accumulated_before: u64,
) -> Result<u64, JarExtractError> {
    let dest_path = join_slash_relative(stage_root, &entry.normalized_path);
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent).map_err(|error| JarExtractErrorKind::Io {
            path: parent.to_path_buf(),
            message: format!("cannot create extracted parent directory: {error}"),
        })?;
    }

    // `create_new(true)` guarantees we never overwrite an existing file or
    // follow a pre-existing symlink inside the staging directory.
    let mut out_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&dest_path)
        .map_err(|error| JarExtractErrorKind::Io {
            path: dest_path.clone(),
            message: format!("cannot create extracted file: {error}"),
        })?;

    jar_file
        .seek(SeekFrom::Start(entry.data_offset))
        .map_err(|error| JarExtractErrorKind::Io {
            path: jar_path.to_path_buf(),
            message: format!("cannot seek JAR entry payload: {error}"),
        })?;

    let (written, actual_crc) = match entry.method {
        METHOD_STORE => stream_stored_entry(
            jar_path,
            jar_file,
            entry,
            &dest_path,
            &mut out_file,
            limits,
            accumulated_before,
        )?,
        METHOD_DEFLATE => stream_deflated_entry(
            jar_path,
            jar_file,
            entry,
            &dest_path,
            &mut out_file,
            limits,
            accumulated_before,
        )?,
        other => {
            return Err(JarExtractErrorKind::UnsupportedCompression {
                jar_path: jar_path.to_path_buf(),
                entry: entry.normalized_path.clone(),
                method: other,
            }
            .into());
        }
    };

    out_file.flush().map_err(|error| JarExtractErrorKind::Io {
        path: dest_path,
        message: format!("cannot flush extracted file: {error}"),
    })?;

    if written != entry.uncomp_size {
        return Err(JarExtractErrorKind::CorruptArchive {
            jar_path: jar_path.to_path_buf(),
            reason: format!(
                "entry {:?} decompressed to {written} bytes, expected {} bytes",
                entry.normalized_path, entry.uncomp_size
            ),
        }
        .into());
    }
    if actual_crc != entry.crc32 {
        return Err(JarExtractErrorKind::CorruptArchive {
            jar_path: jar_path.to_path_buf(),
            reason: format!(
                "CRC-32 mismatch for entry {:?}: expected 0x{:08x}, got 0x{actual_crc:08x}",
                entry.normalized_path, entry.crc32
            ),
        }
        .into());
    }

    Ok(written)
}

#[cfg(not(target_arch = "wasm32"))]
fn stream_stored_entry(
    jar_path: &Path,
    jar_file: &mut fs::File,
    entry: &MaterializedEntry,
    dest_path: &Path,
    out_file: &mut fs::File,
    limits: ExtractLimits,
    accumulated_before: u64,
) -> Result<(u64, u32), JarExtractError> {
    let mut remaining = entry.comp_size;
    let mut written: u64 = 0;
    let mut hasher = crc32fast::Hasher::new();
    let mut buf = [0u8; STREAM_BUFFER_SIZE];

    while remaining > 0 {
        let to_read = remaining.min(buf.len() as u64) as usize;
        let n = jar_file
            .read(&mut buf[..to_read])
            .map_err(|error| JarExtractErrorKind::Io {
                path: jar_path.to_path_buf(),
                message: format!("cannot read JAR stored entry: {error}"),
            })?;
        if n == 0 {
            return Err(JarExtractErrorKind::CorruptArchive {
                jar_path: jar_path.to_path_buf(),
                reason: format!(
                    "unexpected EOF reading stored entry {:?}",
                    entry.normalized_path
                ),
            }
            .into());
        }
        remaining -= n as u64;
        written = written.saturating_add(n as u64);
        check_write_bounds(jar_path, entry, limits, accumulated_before, written)?;

        let chunk = &buf[..n];
        hasher.update(chunk);
        out_file
            .write_all(chunk)
            .map_err(|error| JarExtractErrorKind::Io {
                path: dest_path.to_path_buf(),
                message: format!("cannot write extracted file: {error}"),
            })?;
    }

    Ok((written, hasher.finalize()))
}

#[cfg(not(target_arch = "wasm32"))]
fn stream_deflated_entry(
    jar_path: &Path,
    jar_file: &mut fs::File,
    entry: &MaterializedEntry,
    dest_path: &Path,
    out_file: &mut fs::File,
    limits: ExtractLimits,
    accumulated_before: u64,
) -> Result<(u64, u32), JarExtractError> {
    use miniz_oxide::{
        DataFormat, MZError, MZFlush, MZStatus,
        inflate::stream::{InflateState, inflate},
    };

    let mut state = InflateState::new_boxed(DataFormat::Raw);
    let mut hasher = crc32fast::Hasher::new();
    let mut remaining_comp = entry.comp_size;
    let mut written: u64 = 0;

    let mut in_buf = [0u8; STREAM_BUFFER_SIZE];
    let mut in_pos = 0usize;
    let mut in_len = 0usize;
    let mut out_buf = [0u8; STREAM_BUFFER_SIZE];

    loop {
        if in_pos == in_len && remaining_comp > 0 {
            let to_read = remaining_comp.min(in_buf.len() as u64) as usize;
            let n =
                jar_file
                    .read(&mut in_buf[..to_read])
                    .map_err(|error| JarExtractErrorKind::Io {
                        path: jar_path.to_path_buf(),
                        message: format!("cannot read JAR compressed entry: {error}"),
                    })?;
            if n == 0 {
                return Err(JarExtractErrorKind::CorruptArchive {
                    jar_path: jar_path.to_path_buf(),
                    reason: format!(
                        "unexpected EOF reading compressed entry {:?}",
                        entry.normalized_path
                    ),
                }
                .into());
            }
            remaining_comp -= n as u64;
            in_pos = 0;
            in_len = n;
        }

        // Always pass MZFlush::None for streaming inflate so outputs larger
        // than `out_buf` stream through `InflateState`'s sliding dictionary;
        // `MZStatus::StreamEnd` is still reported when the DEFLATE stream ends.
        let result = inflate(
            &mut state,
            &in_buf[in_pos..in_len],
            &mut out_buf,
            MZFlush::None,
        );
        in_pos += result.bytes_consumed;

        if result.bytes_written > 0 {
            written = written.saturating_add(result.bytes_written as u64);
            check_write_bounds(jar_path, entry, limits, accumulated_before, written)?;

            let chunk = &out_buf[..result.bytes_written];
            hasher.update(chunk);
            out_file
                .write_all(chunk)
                .map_err(|error| JarExtractErrorKind::Io {
                    path: dest_path.to_path_buf(),
                    message: format!("cannot write extracted file: {error}"),
                })?;
        }

        match result.status {
            Ok(MZStatus::StreamEnd) => {
                return Ok((written, hasher.finalize()));
            }
            Ok(MZStatus::Ok) => {
                if result.bytes_consumed == 0 && result.bytes_written == 0 && remaining_comp == 0 {
                    return Err(JarExtractErrorKind::CorruptArchive {
                        jar_path: jar_path.to_path_buf(),
                        reason: format!(
                            "truncated DEFLATE stream for entry {:?}",
                            entry.normalized_path
                        ),
                    }
                    .into());
                }
            }
            Ok(MZStatus::NeedDict) => {
                return Err(JarExtractErrorKind::CorruptArchive {
                    jar_path: jar_path.to_path_buf(),
                    reason: format!(
                        "DEFLATE stream for entry {:?} requires unsupported preset dictionary",
                        entry.normalized_path
                    ),
                }
                .into());
            }
            Err(MZError::Buf) => {
                if in_pos == in_len && remaining_comp == 0 && result.bytes_written == 0 {
                    return Err(JarExtractErrorKind::CorruptArchive {
                        jar_path: jar_path.to_path_buf(),
                        reason: format!(
                            "truncated DEFLATE stream for entry {:?}",
                            entry.normalized_path
                        ),
                    }
                    .into());
                }
            }
            Err(err) => {
                return Err(JarExtractErrorKind::CorruptArchive {
                    jar_path: jar_path.to_path_buf(),
                    reason: format!(
                        "invalid DEFLATE stream for entry {:?}: {err:?}",
                        entry.normalized_path
                    ),
                }
                .into());
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn check_write_bounds(
    jar_path: &Path,
    entry: &MaterializedEntry,
    limits: ExtractLimits,
    accumulated_before: u64,
    written: u64,
) -> Result<(), JarExtractError> {
    if written > limits.max_entry_bytes {
        return Err(JarExtractErrorKind::EntryTooLarge {
            jar_path: jar_path.to_path_buf(),
            entry: entry.normalized_path.clone(),
            limit_bytes: limits.max_entry_bytes,
            actual_bytes: Some(written),
        }
        .into());
    }
    let total_so_far = accumulated_before.saturating_add(written);
    if total_so_far > limits.max_total_bytes {
        return Err(JarExtractErrorKind::TotalExtractedTooLarge {
            jar_path: jar_path.to_path_buf(),
            entry: entry.normalized_path.clone(),
            limit_bytes: limits.max_total_bytes,
            accumulated_bytes: total_so_far,
        }
        .into());
    }
    if written > entry.uncomp_size {
        return Err(JarExtractErrorKind::CorruptArchive {
            jar_path: jar_path.to_path_buf(),
            reason: format!(
                "entry {:?} decompressed past its declared uncompressed size of {} bytes",
                entry.normalized_path, entry.uncomp_size
            ),
        }
        .into());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Entry path & file-type validation

#[cfg(any(not(target_arch = "wasm32"), test))]
#[derive(Clone, Debug, Eq, PartialEq)]
enum NormalizedEntryPath {
    RootDir,
    Dir(String),
    File(String),
}

#[cfg(any(not(target_arch = "wasm32"), test))]
fn check_entry_file_type(
    jar_path: &Path,
    entry_name: &str,
    version_made_by: u16,
    external_attrs: u32,
) -> Result<bool, JarExtractError> {
    let host_os = (version_made_by >> 8) as u8;
    let unix_mode = (external_attrs >> 16) as u16;
    let file_type = unix_mode & UNIX_MODE_TYPE_MASK;

    // Reject symlinks even if the creator OS byte was left as 0.
    if file_type == UNIX_MODE_SYMLINK {
        return Err(JarExtractErrorKind::SymlinkEntry {
            jar_path: jar_path.to_path_buf(),
            entry: entry_name.to_owned(),
        }
        .into());
    }

    if matches!(host_os, 3 | 19) {
        match file_type {
            0 | UNIX_MODE_REG => Ok(false),
            UNIX_MODE_DIR => Ok(true),
            _ => Err(JarExtractErrorKind::SpecialFileEntry {
                jar_path: jar_path.to_path_buf(),
                entry: entry_name.to_owned(),
                mode: unix_mode,
            }
            .into()),
        }
    } else {
        Ok(false)
    }
}

#[cfg(any(not(target_arch = "wasm32"), test))]
fn normalize_entry_path(
    jar_path: &Path,
    raw_name: &str,
    is_unix_dir: bool,
) -> Result<NormalizedEntryPath, JarExtractError> {
    if raw_name.is_empty() {
        return Err(JarExtractErrorKind::CorruptArchive {
            jar_path: jar_path.to_path_buf(),
            reason: "JAR contains an entry with an empty filename".to_owned(),
        }
        .into());
    }
    if raw_name.contains('\0') {
        return Err(JarExtractErrorKind::PathTraversal {
            jar_path: jar_path.to_path_buf(),
            entry: raw_name.to_owned(),
            reason: "entry path contains a NUL byte".to_owned(),
        }
        .into());
    }
    if raw_name.contains('\\') {
        return Err(JarExtractErrorKind::PathTraversal {
            jar_path: jar_path.to_path_buf(),
            entry: raw_name.to_owned(),
            reason: "entry path contains a backslash separator".to_owned(),
        }
        .into());
    }
    if raw_name.starts_with('/') {
        return Err(JarExtractErrorKind::PathTraversal {
            jar_path: jar_path.to_path_buf(),
            entry: raw_name.to_owned(),
            reason: "entry path must be relative, not absolute".to_owned(),
        }
        .into());
    }

    let trailing_slash = raw_name.ends_with('/');
    let is_dir = trailing_slash || is_unix_dir;
    let trimmed = if trailing_slash {
        &raw_name[..raw_name.len() - 1]
    } else {
        raw_name
    };

    let mut segments = Vec::new();
    for seg in trimmed.split('/') {
        if seg == ".." {
            return Err(JarExtractErrorKind::PathTraversal {
                jar_path: jar_path.to_path_buf(),
                entry: raw_name.to_owned(),
                reason: "entry path contains '..' parent traversal".to_owned(),
            }
            .into());
        }
        if seg.is_empty() {
            return Err(JarExtractErrorKind::PathTraversal {
                jar_path: jar_path.to_path_buf(),
                entry: raw_name.to_owned(),
                reason: "entry path contains an empty path segment".to_owned(),
            }
            .into());
        }
        if seg.contains(':') {
            return Err(JarExtractErrorKind::PathTraversal {
                jar_path: jar_path.to_path_buf(),
                entry: raw_name.to_owned(),
                reason: "entry path contains a drive prefix or colon".to_owned(),
            }
            .into());
        }
        if seg == "." {
            continue;
        }
        segments.push(seg);
    }

    if segments.is_empty() {
        return if is_dir {
            Ok(NormalizedEntryPath::RootDir)
        } else {
            Err(JarExtractErrorKind::PathTraversal {
                jar_path: jar_path.to_path_buf(),
                entry: raw_name.to_owned(),
                reason: "file entry path resolves to the archive root".to_owned(),
            }
            .into())
        };
    }

    let normalized = segments.join("/");
    if is_dir {
        Ok(NormalizedEntryPath::Dir(normalized))
    } else {
        Ok(NormalizedEntryPath::File(normalized))
    }
}

// ---------------------------------------------------------------------------
// Shared ZIP / ZIP64 structural scanner (also used by maven_resolver)

/// One validated ZIP entry record observed by [`scan_zip_entries`].
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) struct ZipEntryRecord {
    pub version_made_by: u16,
    pub flags: u16,
    pub method: u16,
    pub crc32: u32,
    pub comp_size: u64,
    pub uncomp_size: u64,
    pub external_attrs: u32,
    pub data_offset: u64,
    pub name: Vec<u8>,
}

/// Error returned by [`scan_zip_entries`].
pub(crate) enum ZipScanError<E> {
    Corrupt(String),
    TooManyEntries { count: u64, limit: usize },
    Io(&'static str, io::Error),
    Callback(E),
}

/// Validate the ZIP/ZIP64 container structure of `path` (shared with
/// [`crate::maven_resolver`]).
pub(crate) fn validate_jar_file_structure(path: &Path) -> Result<(), String> {
    let mut file =
        fs::File::open(path).map_err(|error| format!("cannot open JAR file: {error}"))?;
    scan_zip_entries(&mut file, None, |_| Ok::<(), ()>(()))
        .map(|_| ())
        .map_err(|err| match err {
            ZipScanError::Corrupt(reason) => reason,
            ZipScanError::TooManyEntries { count, limit } => {
                format!("JAR declares {count} entries, exceeding limit of {limit}")
            }
            ZipScanError::Io(context, error) => format!("{context}: {error}"),
            ZipScanError::Callback(()) => unreachable!(),
        })
}

/// Validate EOCD, ZIP64 records, every central directory header, and every
/// referenced local file header / compressed data range in `file`, invoking
/// `on_entry` for each validated entry in central directory order.
pub(crate) fn scan_zip_entries<E>(
    file: &mut fs::File,
    max_entries: Option<usize>,
    mut on_entry: impl FnMut(&ZipEntryRecord) -> Result<(), E>,
) -> Result<u64, ZipScanError<E>> {
    let file_len = file
        .metadata()
        .map_err(|error| ZipScanError::Io("cannot stat JAR file", error))?
        .len();
    if file_len < MIN_EOCD_LEN {
        return Err(ZipScanError::Corrupt(format!(
            "JAR archive is too small ({file_len} bytes; minimum ZIP size is {MIN_EOCD_LEN} bytes)"
        )));
    }

    file.seek(SeekFrom::Start(0))
        .map_err(|error| ZipScanError::Io("cannot seek JAR header", error))?;
    let mut lead = [0u8; 4];
    file.read_exact(&mut lead)
        .map_err(|error| ZipScanError::Io("cannot read JAR header", error))?;
    if lead != LOCAL_HEADER_SIG && lead != EOCD_SIG && lead != ZIP64_EOCD_SIG {
        return Err(ZipScanError::Corrupt(
            "JAR file does not start with a valid ZIP signature".to_owned(),
        ));
    }

    let tail_len = file_len.min(MAX_EOCD_SEARCH) as usize;
    let tail_start = file_len - tail_len as u64;
    file.seek(SeekFrom::Start(tail_start))
        .map_err(|error| ZipScanError::Io("cannot seek JAR trailer", error))?;
    let mut tail = vec![0u8; tail_len];
    file.read_exact(&mut tail)
        .map_err(|error| ZipScanError::Io("cannot read JAR trailer", error))?;

    // Locate the End of Central Directory (EOCD) record from the back whose
    // comment length reaches the exact end of the file.
    let mut found_eocd = None;
    let mut pos = tail_len - MIN_EOCD_LEN as usize;
    loop {
        if tail[pos..pos + 4] == EOCD_SIG {
            let comment_len = u16::from_le_bytes([tail[pos + 20], tail[pos + 21]]) as usize;
            if pos + MIN_EOCD_LEN as usize + comment_len == tail_len {
                found_eocd = Some(pos);
                break;
            }
        }
        if pos == 0 {
            break;
        }
        pos -= 1;
    }

    let Some(eocd_rel) = found_eocd else {
        return Err(ZipScanError::Corrupt(
            "JAR archive is missing a valid ZIP End of Central Directory record".to_owned(),
        ));
    };

    let eocd = &tail[eocd_rel..eocd_rel + MIN_EOCD_LEN as usize];
    let eocd_offset = tail_start + eocd_rel as u64;
    let disk_num = u16::from_le_bytes([eocd[4], eocd[5]]);
    let cd_disk = u16::from_le_bytes([eocd[6], eocd[7]]);
    let entries_on_disk = u16::from_le_bytes([eocd[8], eocd[9]]);
    let total_entries_16 = u16::from_le_bytes([eocd[10], eocd[11]]);
    let cd_size_32 = u32::from_le_bytes([eocd[12], eocd[13], eocd[14], eocd[15]]);
    let cd_offset_32 = u32::from_le_bytes([eocd[16], eocd[17], eocd[18], eocd[19]]);

    let needs_zip64 = disk_num == u16::MAX
        || cd_disk == u16::MAX
        || entries_on_disk == u16::MAX
        || total_entries_16 == u16::MAX
        || cd_size_32 == u32::MAX
        || cd_offset_32 == u32::MAX;

    let mut has_zip64_locator = false;
    let mut locator_buf = [0u8; ZIP64_LOCATOR_LEN as usize];
    if needs_zip64 {
        if eocd_offset < ZIP64_LOCATOR_LEN {
            return Err(ZipScanError::Corrupt(
                "ZIP64 JAR archive is missing its ZIP64 EOCD locator".to_owned(),
            ));
        }
        file.seek(SeekFrom::Start(eocd_offset - ZIP64_LOCATOR_LEN))
            .map_err(|error| ZipScanError::Io("cannot seek ZIP64 locator", error))?;
        file.read_exact(&mut locator_buf)
            .map_err(|error| ZipScanError::Io("cannot read ZIP64 locator", error))?;
        if locator_buf[0..4] != ZIP64_LOCATOR_SIG {
            return Err(ZipScanError::Corrupt(
                "ZIP64 JAR archive has an invalid ZIP64 EOCD locator".to_owned(),
            ));
        }
        has_zip64_locator = true;
    } else if eocd_offset >= ZIP64_LOCATOR_LEN {
        let std_cd_end = (cd_offset_32 as u64).checked_add(cd_size_32 as u64);
        if std_cd_end.is_some_and(|end| end < eocd_offset) {
            file.seek(SeekFrom::Start(eocd_offset - ZIP64_LOCATOR_LEN))
                .map_err(|error| ZipScanError::Io("cannot seek ZIP64 locator", error))?;
            file.read_exact(&mut locator_buf)
                .map_err(|error| ZipScanError::Io("cannot read ZIP64 locator", error))?;
            if locator_buf[0..4] == ZIP64_LOCATOR_SIG {
                has_zip64_locator = true;
            }
        }
    }

    let (total_entries, cd_size, cd_offset, cd_limit) = if has_zip64_locator {
        let locator_offset = eocd_offset - ZIP64_LOCATOR_LEN;
        let locator_disk = u32::from_le_bytes(locator_buf[4..8].try_into().unwrap());
        let zip64_eocd_offset = u64::from_le_bytes(locator_buf[8..16].try_into().unwrap());
        let total_disks = u32::from_le_bytes(locator_buf[16..20].try_into().unwrap());
        if locator_disk != 0 || total_disks != 1 {
            return Err(ZipScanError::Corrupt(
                "multi-disk ZIP64 archives are not valid Maven JARs".to_owned(),
            ));
        }
        let Some(min_z64_end) = zip64_eocd_offset.checked_add(MIN_ZIP64_EOCD_LEN) else {
            return Err(ZipScanError::Corrupt(
                "ZIP64 EOCD offset overflows".to_owned(),
            ));
        };
        if min_z64_end > locator_offset {
            return Err(ZipScanError::Corrupt(
                "ZIP64 EOCD record extends past its ZIP64 EOCD locator".to_owned(),
            ));
        }
        file.seek(SeekFrom::Start(zip64_eocd_offset))
            .map_err(|error| ZipScanError::Io("cannot seek ZIP64 EOCD record", error))?;
        let mut z64 = [0u8; MIN_ZIP64_EOCD_LEN as usize];
        file.read_exact(&mut z64)
            .map_err(|error| ZipScanError::Io("cannot read ZIP64 EOCD record", error))?;
        if z64[0..4] != ZIP64_EOCD_SIG {
            return Err(ZipScanError::Corrupt(
                "ZIP64 JAR archive has an invalid ZIP64 EOCD signature".to_owned(),
            ));
        }
        let record_size = u64::from_le_bytes(z64[4..12].try_into().unwrap());
        if record_size < MIN_ZIP64_EOCD_LEN - 12 {
            return Err(ZipScanError::Corrupt(
                "ZIP64 EOCD record size is smaller than the fixed header".to_owned(),
            ));
        }
        let Some(z64_end) = zip64_eocd_offset
            .checked_add(12)
            .and_then(|v| v.checked_add(record_size))
        else {
            return Err(ZipScanError::Corrupt(
                "ZIP64 EOCD record size overflows".to_owned(),
            ));
        };
        if z64_end > locator_offset {
            return Err(ZipScanError::Corrupt(
                "ZIP64 EOCD record extends past its ZIP64 EOCD locator".to_owned(),
            ));
        }
        let z64_disk = u32::from_le_bytes(z64[16..20].try_into().unwrap());
        let z64_cd_disk = u32::from_le_bytes(z64[20..24].try_into().unwrap());
        let z64_entries_on_disk = u64::from_le_bytes(z64[24..32].try_into().unwrap());
        let z64_total_entries = u64::from_le_bytes(z64[32..40].try_into().unwrap());
        let z64_cd_size = u64::from_le_bytes(z64[40..48].try_into().unwrap());
        let z64_cd_offset = u64::from_le_bytes(z64[48..56].try_into().unwrap());

        if z64_disk != 0 || z64_cd_disk != 0 {
            return Err(ZipScanError::Corrupt(
                "multi-disk ZIP64 archives are not valid Maven JARs".to_owned(),
            ));
        }
        if z64_entries_on_disk != z64_total_entries {
            return Err(ZipScanError::Corrupt(
                "ZIP64 EOCD entry counts do not match".to_owned(),
            ));
        }
        if (disk_num != u16::MAX && disk_num != 0) || (cd_disk != u16::MAX && cd_disk != 0) {
            return Err(ZipScanError::Corrupt(
                "multi-disk ZIP64 archives are not valid Maven JARs".to_owned(),
            ));
        }
        if (entries_on_disk != u16::MAX && z64_entries_on_disk != entries_on_disk as u64)
            || (total_entries_16 != u16::MAX && z64_total_entries != total_entries_16 as u64)
            || (cd_size_32 != u32::MAX && z64_cd_size != cd_size_32 as u64)
            || (cd_offset_32 != u32::MAX && z64_cd_offset != cd_offset_32 as u64)
        {
            return Err(ZipScanError::Corrupt(
                "ZIP64 EOCD disagrees with standard ZIP EOCD fields".to_owned(),
            ));
        }

        (
            z64_total_entries,
            z64_cd_size,
            z64_cd_offset,
            zip64_eocd_offset,
        )
    } else {
        if disk_num != 0 || cd_disk != 0 {
            return Err(ZipScanError::Corrupt(
                "multi-disk ZIP archives are not valid Maven JARs".to_owned(),
            ));
        }
        if entries_on_disk != total_entries_16 {
            return Err(ZipScanError::Corrupt(
                "ZIP EOCD entry counts do not match".to_owned(),
            ));
        }
        (
            total_entries_16 as u64,
            cd_size_32 as u64,
            cd_offset_32 as u64,
            eocd_offset,
        )
    };

    let cd_end = cd_offset
        .checked_add(cd_size)
        .ok_or_else(|| ZipScanError::Corrupt("JAR central directory range overflows".to_owned()))?;
    if cd_end > cd_limit {
        return Err(ZipScanError::Corrupt(
            "JAR central directory extends past End of Central Directory".to_owned(),
        ));
    }
    if total_entries == 0 {
        if cd_size != 0 || cd_offset != 0 || cd_limit != 0 {
            return Err(ZipScanError::Corrupt(
                "JAR declares zero entries with unexpected directory or prefix data".to_owned(),
            ));
        }
        return Ok(0);
    }
    if let Some(limit) = max_entries
        && total_entries > limit as u64
    {
        return Err(ZipScanError::TooManyEntries {
            count: total_entries,
            limit,
        });
    }
    let Some(min_cd_bytes) = total_entries.checked_mul(CENTRAL_HEADER_FIXED_LEN) else {
        return Err(ZipScanError::Corrupt(
            "JAR central directory entry count overflows".to_owned(),
        ));
    };
    if cd_size < min_cd_bytes {
        return Err(ZipScanError::Corrupt(
            "JAR central directory is smaller than its declared entry count".to_owned(),
        ));
    }

    struct CentralDirEntry {
        version_made_by: u16,
        central_flags: u16,
        local_header_offset: u64,
        comp_size: u64,
        uncomp_size: u64,
        crc32: u32,
        method: u16,
        external_attrs: u32,
        name: Vec<u8>,
    }

    let mut cd_cursor = cd_offset;
    let mut entries_read = 0u64;
    let mut batch: Vec<CentralDirEntry> =
        Vec::with_capacity(total_entries.min(ENTRY_BATCH_SIZE as u64) as usize);
    let mut extra_buf: Vec<u8> = Vec::new();
    let mut comment_buf: Vec<u8> = Vec::new();
    let mut local_name_buf: Vec<u8> = Vec::new();
    let mut local_extra_buf: Vec<u8> = Vec::new();

    while entries_read < total_entries {
        batch.clear();
        let to_read = (total_entries - entries_read).min(ENTRY_BATCH_SIZE as u64) as usize;

        file.seek(SeekFrom::Start(cd_cursor))
            .map_err(|error| ZipScanError::Io("cannot seek JAR central directory", error))?;
        {
            let mut reader = BufReader::new(&mut *file);
            for _ in 0..to_read {
                let Some(header_end) = cd_cursor.checked_add(CENTRAL_HEADER_FIXED_LEN) else {
                    return Err(ZipScanError::Corrupt(
                        "JAR central directory offset overflows".to_owned(),
                    ));
                };
                if header_end > cd_end {
                    return Err(ZipScanError::Corrupt(
                        "JAR central directory is truncated before all declared entries".to_owned(),
                    ));
                }

                let mut hdr = [0u8; CENTRAL_HEADER_FIXED_LEN as usize];
                reader.read_exact(&mut hdr).map_err(|error| {
                    ZipScanError::Io("cannot read JAR central directory header", error)
                })?;
                if hdr[0..4] != CENTRAL_HEADER_SIG {
                    return Err(ZipScanError::Corrupt(
                        "JAR central directory entry does not start with a valid ZIP header"
                            .to_owned(),
                    ));
                }

                let version_made_by = u16::from_le_bytes([hdr[4], hdr[5]]);
                let central_flags = u16::from_le_bytes([hdr[8], hdr[9]]);
                let method = u16::from_le_bytes([hdr[10], hdr[11]]);
                let crc32 = u32::from_le_bytes([hdr[16], hdr[17], hdr[18], hdr[19]]);
                let comp_size_32 = u32::from_le_bytes([hdr[20], hdr[21], hdr[22], hdr[23]]);
                let uncomp_size_32 = u32::from_le_bytes([hdr[24], hdr[25], hdr[26], hdr[27]]);
                let name_len = u16::from_le_bytes([hdr[28], hdr[29]]);
                let extra_len = u16::from_le_bytes([hdr[30], hdr[31]]);
                let comment_len = u16::from_le_bytes([hdr[32], hdr[33]]);
                let disk_start_16 = u16::from_le_bytes([hdr[34], hdr[35]]);
                let external_attrs = u32::from_le_bytes([hdr[38], hdr[39], hdr[40], hdr[41]]);
                let local_offset_32 = u32::from_le_bytes([hdr[42], hdr[43], hdr[44], hdr[45]]);

                let record_len = CENTRAL_HEADER_FIXED_LEN
                    + name_len as u64
                    + extra_len as u64
                    + comment_len as u64;
                let Some(record_end) = cd_cursor.checked_add(record_len) else {
                    return Err(ZipScanError::Corrupt(
                        "JAR central directory entry size overflows".to_owned(),
                    ));
                };
                if record_end > cd_end {
                    return Err(ZipScanError::Corrupt(
                        "JAR central directory entry extends past central directory bounds"
                            .to_owned(),
                    ));
                }

                let mut name = vec![0u8; name_len as usize];
                reader
                    .read_exact(&mut name)
                    .map_err(|error| ZipScanError::Io("cannot read JAR entry filename", error))?;

                extra_buf.resize(extra_len as usize, 0);
                reader.read_exact(&mut extra_buf).map_err(|error| {
                    ZipScanError::Io("cannot read JAR entry extra field", error)
                })?;

                if comment_len > 0 {
                    comment_buf.resize(comment_len as usize, 0);
                    reader.read_exact(&mut comment_buf).map_err(|error| {
                        ZipScanError::Io("cannot read JAR entry comment", error)
                    })?;
                }

                let (uncomp_size, comp_size, local_header_offset, disk_start) =
                    resolve_central_zip64_fields(
                        &extra_buf,
                        uncomp_size_32,
                        comp_size_32,
                        local_offset_32,
                        disk_start_16,
                    )
                    .map_err(ZipScanError::Corrupt)?;
                if disk_start != 0 {
                    return Err(ZipScanError::Corrupt(
                        "multi-disk ZIP entry is not valid in a Maven JAR".to_owned(),
                    ));
                }
                if method == METHOD_STORE && comp_size != uncomp_size {
                    return Err(ZipScanError::Corrupt(
                        "JAR stored entry has mismatched compressed and uncompressed sizes"
                            .to_owned(),
                    ));
                }

                cd_cursor = record_end;
                entries_read += 1;
                batch.push(CentralDirEntry {
                    version_made_by,
                    central_flags,
                    local_header_offset,
                    comp_size,
                    uncomp_size,
                    crc32,
                    method,
                    external_attrs,
                    name,
                });
            }
        }

        // Validate every referenced local file header and compressed data range.
        for entry in batch.drain(..) {
            let Some(local_fixed_end) = entry
                .local_header_offset
                .checked_add(LOCAL_HEADER_FIXED_LEN)
            else {
                return Err(ZipScanError::Corrupt(
                    "JAR entry local header offset overflows".to_owned(),
                ));
            };
            if local_fixed_end > cd_offset {
                return Err(ZipScanError::Corrupt(
                    "JAR central directory entry points past local file data range".to_owned(),
                ));
            }

            file.seek(SeekFrom::Start(entry.local_header_offset))
                .map_err(|error| ZipScanError::Io("cannot seek JAR local file header", error))?;
            let mut lhdr = [0u8; LOCAL_HEADER_FIXED_LEN as usize];
            file.read_exact(&mut lhdr)
                .map_err(|error| ZipScanError::Io("cannot read JAR local file header", error))?;
            if lhdr[0..4] != LOCAL_HEADER_SIG {
                return Err(ZipScanError::Corrupt(
                    "JAR entry does not point to a valid ZIP local file header".to_owned(),
                ));
            }

            let local_flags = u16::from_le_bytes([lhdr[6], lhdr[7]]);
            let local_method = u16::from_le_bytes([lhdr[8], lhdr[9]]);
            let local_crc32 = u32::from_le_bytes([lhdr[14], lhdr[15], lhdr[16], lhdr[17]]);
            let local_comp_32 = u32::from_le_bytes([lhdr[18], lhdr[19], lhdr[20], lhdr[21]]);
            let local_uncomp_32 = u32::from_le_bytes([lhdr[22], lhdr[23], lhdr[24], lhdr[25]]);
            let local_name_len = u16::from_le_bytes([lhdr[26], lhdr[27]]);
            let local_extra_len = u16::from_le_bytes([lhdr[28], lhdr[29]]);

            if local_method != entry.method {
                return Err(ZipScanError::Corrupt(
                    "JAR local file header compression method disagrees with central directory"
                        .to_owned(),
                ));
            }
            if local_name_len as usize != entry.name.len() {
                return Err(ZipScanError::Corrupt(
                    "JAR local file header filename length disagrees with central directory"
                        .to_owned(),
                ));
            }

            let Some(local_header_end) = local_fixed_end
                .checked_add(local_name_len as u64)
                .and_then(|v| v.checked_add(local_extra_len as u64))
            else {
                return Err(ZipScanError::Corrupt(
                    "JAR local file header range overflows".to_owned(),
                ));
            };
            if local_header_end > cd_offset {
                return Err(ZipScanError::Corrupt(
                    "JAR local file header extends past local file data range".to_owned(),
                ));
            }

            let Some(data_end) = local_header_end.checked_add(entry.comp_size) else {
                return Err(ZipScanError::Corrupt(
                    "JAR entry compressed data range overflows".to_owned(),
                ));
            };
            if data_end > cd_offset {
                return Err(ZipScanError::Corrupt(
                    "JAR entry compressed data extends past local file data range".to_owned(),
                ));
            }

            local_name_buf.resize(local_name_len as usize, 0);
            file.read_exact(&mut local_name_buf).map_err(|error| {
                ZipScanError::Io("cannot read JAR local header filename", error)
            })?;
            if local_name_buf != entry.name {
                return Err(ZipScanError::Corrupt(
                    "JAR local file header filename disagrees with central directory".to_owned(),
                ));
            }

            local_extra_buf.resize(local_extra_len as usize, 0);
            if local_extra_len > 0 {
                file.read_exact(&mut local_extra_buf).map_err(|error| {
                    ZipScanError::Io("cannot read JAR local header extra field", error)
                })?;
            }

            if local_flags & FLAG_DATA_DESCRIPTOR != 0 {
                validate_zip_extra_framing(&local_extra_buf).map_err(ZipScanError::Corrupt)?;
                let min_dd_len =
                    if entry.comp_size >= u32::MAX as u64 || entry.uncomp_size >= u32::MAX as u64 {
                        20u64
                    } else {
                        12u64
                    };
                let Some(dd_end) = data_end.checked_add(min_dd_len) else {
                    return Err(ZipScanError::Corrupt(
                        "JAR entry data descriptor range overflows".to_owned(),
                    ));
                };
                if dd_end > cd_offset {
                    return Err(ZipScanError::Corrupt(
                        "JAR entry data descriptor extends past local file data range".to_owned(),
                    ));
                }
            } else {
                if local_crc32 != entry.crc32 {
                    return Err(ZipScanError::Corrupt(
                        "JAR local file header CRC-32 disagrees with central directory".to_owned(),
                    ));
                }
                let (local_uncomp, local_comp) =
                    resolve_local_zip64_sizes(&local_extra_buf, local_uncomp_32, local_comp_32)
                        .map_err(ZipScanError::Corrupt)?;
                if local_comp != entry.comp_size || local_uncomp != entry.uncomp_size {
                    return Err(ZipScanError::Corrupt(
                        "JAR local file header size disagrees with central directory".to_owned(),
                    ));
                }
            }

            let record = ZipEntryRecord {
                version_made_by: entry.version_made_by,
                flags: entry.central_flags | local_flags,
                method: entry.method,
                crc32: entry.crc32,
                comp_size: entry.comp_size,
                uncomp_size: entry.uncomp_size,
                external_attrs: entry.external_attrs,
                data_offset: local_header_end,
                name: entry.name,
            };
            on_entry(&record).map_err(ZipScanError::Callback)?;
        }
    }

    if cd_cursor != cd_end {
        return Err(ZipScanError::Corrupt(
            "JAR central directory has trailing unparsed bytes after declared entries".to_owned(),
        ));
    }

    Ok(total_entries)
}

fn find_zip64_extra(extra: &[u8]) -> Result<Option<&[u8]>, String> {
    const ZIP64_EXTRA_ID: u16 = 0x0001;

    let mut pos = 0usize;
    let mut zip64_data = None;
    while pos < extra.len() {
        if pos + 4 > extra.len() {
            return Err("JAR ZIP extra field header is truncated".to_owned());
        }
        let header_id = u16::from_le_bytes([extra[pos], extra[pos + 1]]);
        let field_len = u16::from_le_bytes([extra[pos + 2], extra[pos + 3]]) as usize;
        let data_start = pos + 4;
        let Some(data_end) = data_start.checked_add(field_len) else {
            return Err("JAR ZIP extra field length overflows".to_owned());
        };
        if data_end > extra.len() {
            return Err("JAR ZIP extra field data is truncated".to_owned());
        }
        if header_id == ZIP64_EXTRA_ID && zip64_data.is_none() {
            zip64_data = Some(&extra[data_start..data_end]);
        }
        pos = data_end;
    }
    Ok(zip64_data)
}

fn validate_zip_extra_framing(extra: &[u8]) -> Result<(), String> {
    let _ = find_zip64_extra(extra)?;
    Ok(())
}

pub(crate) fn resolve_central_zip64_fields(
    extra: &[u8],
    uncomp_size_32: u32,
    comp_size_32: u32,
    local_offset_32: u32,
    disk_start_16: u16,
) -> Result<(u64, u64, u64, u32), String> {
    let zip64_data = find_zip64_extra(extra)?;

    let need_uncomp = uncomp_size_32 == u32::MAX;
    let need_comp = comp_size_32 == u32::MAX;
    let need_offset = local_offset_32 == u32::MAX;
    let need_disk = disk_start_16 == u16::MAX;

    if !(need_uncomp || need_comp || need_offset || need_disk) {
        return Ok((
            uncomp_size_32 as u64,
            comp_size_32 as u64,
            local_offset_32 as u64,
            disk_start_16 as u32,
        ));
    }

    let Some(z64) = zip64_data else {
        return Err(
            "JAR central directory entry uses ZIP64 sentinel without a ZIP64 extra field"
                .to_owned(),
        );
    };

    let mut cursor = 0usize;
    let uncomp_size = if need_uncomp {
        if cursor + 8 > z64.len() {
            return Err("JAR ZIP64 extra field is missing uncompressed size".to_owned());
        }
        let val = u64::from_le_bytes(z64[cursor..cursor + 8].try_into().unwrap());
        cursor += 8;
        val
    } else {
        uncomp_size_32 as u64
    };
    let comp_size = if need_comp {
        if cursor + 8 > z64.len() {
            return Err("JAR ZIP64 extra field is missing compressed size".to_owned());
        }
        let val = u64::from_le_bytes(z64[cursor..cursor + 8].try_into().unwrap());
        cursor += 8;
        val
    } else {
        comp_size_32 as u64
    };
    let local_offset = if need_offset {
        if cursor + 8 > z64.len() {
            return Err("JAR ZIP64 extra field is missing local header offset".to_owned());
        }
        let val = u64::from_le_bytes(z64[cursor..cursor + 8].try_into().unwrap());
        cursor += 8;
        val
    } else {
        local_offset_32 as u64
    };
    let disk_start = if need_disk {
        if cursor + 4 > z64.len() {
            return Err("JAR ZIP64 extra field is missing disk start number".to_owned());
        }
        u32::from_le_bytes(z64[cursor..cursor + 4].try_into().unwrap())
    } else {
        disk_start_16 as u32
    };

    Ok((uncomp_size, comp_size, local_offset, disk_start))
}

pub(crate) fn resolve_local_zip64_sizes(
    extra: &[u8],
    uncomp_size_32: u32,
    comp_size_32: u32,
) -> Result<(u64, u64), String> {
    let zip64_data = find_zip64_extra(extra)?;

    let need_uncomp = uncomp_size_32 == u32::MAX;
    let need_comp = comp_size_32 == u32::MAX;
    if !(need_uncomp || need_comp) {
        return Ok((uncomp_size_32 as u64, comp_size_32 as u64));
    }

    let Some(z64) = zip64_data else {
        return Err(
            "JAR local file header uses ZIP64 sentinel without a ZIP64 extra field".to_owned(),
        );
    };

    // Per APPNOTE 4.5.3, local header ZIP64 extra fields include both
    // uncompressed and compressed sizes (16 bytes) whenever either uses the
    // 0xFFFFFFFF sentinel. Accept a single 8-byte value if only one sentinel
    // was set by a non-strict encoder.
    if need_uncomp && need_comp {
        if z64.len() < 16 {
            return Err("JAR local ZIP64 extra field is truncated".to_owned());
        }
        let uncomp = u64::from_le_bytes(z64[0..8].try_into().unwrap());
        let comp = u64::from_le_bytes(z64[8..16].try_into().unwrap());
        Ok((uncomp, comp))
    } else if z64.len() >= 16 {
        let uncomp = u64::from_le_bytes(z64[0..8].try_into().unwrap());
        let comp = u64::from_le_bytes(z64[8..16].try_into().unwrap());
        Ok((
            if need_uncomp {
                uncomp
            } else {
                uncomp_size_32 as u64
            },
            if need_comp { comp } else { comp_size_32 as u64 },
        ))
    } else if z64.len() >= 8 {
        let val = u64::from_le_bytes(z64[0..8].try_into().unwrap());
        Ok((
            if need_uncomp {
                val
            } else {
                uncomp_size_32 as u64
            },
            if need_comp { val } else { comp_size_32 as u64 },
        ))
    } else {
        Err("JAR local ZIP64 extra field is truncated".to_owned())
    }
}

// ---------------------------------------------------------------------------
// Completion marker, cache keys, hashing, locks, and atomic staging

#[derive(Clone, Debug, Eq, PartialEq)]
struct ExtractMarker {
    jar_sha256: String,
    jar_size: u64,
    has_sources: bool,
    entry_count: u64,
    file_count: u64,
    max_entry_bytes: u64,
    extracted_bytes: u64,
}

#[cfg(any(not(target_arch = "wasm32"), test))]
fn format_marker(marker: &ExtractMarker) -> String {
    format!(
        "{MARKER_HEADER}\n\
         jar_sha256={}\n\
         jar_size={}\n\
         has_sources={}\n\
         entry_count={}\n\
         file_count={}\n\
         max_entry_bytes={}\n\
         extracted_bytes={}\n",
        marker.jar_sha256,
        marker.jar_size,
        marker.has_sources,
        marker.entry_count,
        marker.file_count,
        marker.max_entry_bytes,
        marker.extracted_bytes,
    )
}

fn parse_marker(text: &str) -> Option<ExtractMarker> {
    let mut lines = text.lines();
    if lines.next()? != MARKER_HEADER {
        return None;
    }
    let jar_sha256 = lines.next()?.strip_prefix("jar_sha256=")?.to_owned();
    if jar_sha256.len() != 64 || !jar_sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let jar_size: u64 = lines.next()?.strip_prefix("jar_size=")?.parse().ok()?;
    let has_sources = match lines.next()?.strip_prefix("has_sources=")? {
        "true" => true,
        "false" => false,
        _ => return None,
    };
    let entry_count: u64 = lines.next()?.strip_prefix("entry_count=")?.parse().ok()?;
    let file_count: u64 = lines.next()?.strip_prefix("file_count=")?.parse().ok()?;
    let max_entry_bytes: u64 = lines
        .next()?
        .strip_prefix("max_entry_bytes=")?
        .parse()
        .ok()?;
    let extracted_bytes: u64 = lines
        .next()?
        .strip_prefix("extracted_bytes=")?
        .parse()
        .ok()?;
    if lines.next().is_some() {
        return None;
    }
    Some(ExtractMarker {
        jar_sha256: jar_sha256.to_ascii_lowercase(),
        jar_size,
        has_sources,
        entry_count,
        file_count,
        max_entry_bytes,
        extracted_bytes,
    })
}

fn read_valid_marker(
    entry_dir: &Path,
    expected_sha256: &str,
    expected_size: u64,
) -> Option<ExtractMarker> {
    let dir_meta = fs::symlink_metadata(entry_dir).ok()?;
    if !dir_meta.is_dir() {
        return None;
    }
    let marker_path = entry_dir.join(MARKER_FILE);
    let marker_meta = fs::symlink_metadata(&marker_path).ok()?;
    if !marker_meta.is_file() {
        return None;
    }
    let text = fs::read_to_string(&marker_path).ok()?;
    let marker = parse_marker(&text)?;
    if marker.jar_sha256 != expected_sha256 || marker.jar_size != expected_size {
        return None;
    }
    let root_dir = entry_dir.join(ROOT_SUBDIR);
    if marker.has_sources {
        if marker.file_count == 0 {
            return None;
        }
        let root_meta = fs::symlink_metadata(&root_dir).ok()?;
        if !root_meta.is_dir() {
            return None;
        }
    } else {
        if marker.file_count != 0 || marker.extracted_bytes != 0 || marker.max_entry_bytes != 0 {
            return None;
        }
        match fs::symlink_metadata(&root_dir) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            _ => return None,
        }
    }
    Some(marker)
}

fn normalize_sha256(jar_path: &Path, digest: &str) -> Result<String, JarExtractError> {
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(JarExtractErrorKind::InvalidDigest {
            path: jar_path.to_path_buf(),
            digest: digest.to_owned(),
        }
        .into());
    }
    Ok(digest.to_ascii_lowercase())
}

fn extract_key(jar_sha256: &str, jar_size: u64) -> String {
    let mut fp = Fingerprint::new("light-cljs.jar-extract.v1");
    fp.text(&jar_sha256.to_ascii_lowercase());
    fp.number(jar_size);
    sha256_hex(&fp.finish())
}

fn hash_jar_file(path: &Path) -> Result<(u64, String), JarExtractError> {
    let mut file = fs::File::open(path).map_err(|error| JarExtractErrorKind::Io {
        path: path.to_path_buf(),
        message: format!("cannot open JAR archive: {error}"),
    })?;
    let mut sha256 = Sha256::new();
    let mut total: u64 = 0;
    let mut buf = [0u8; STREAM_BUFFER_SIZE];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|error| JarExtractErrorKind::Io {
                path: path.to_path_buf(),
                message: format!("cannot read JAR archive: {error}"),
            })?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        sha256.update(&buf[..n]);
    }
    Ok((total, sha256_hex(&sha256.finish())))
}

#[cfg(not(target_arch = "wasm32"))]
fn join_slash_relative(base: &Path, relative: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for segment in relative.split('/') {
        if !segment.is_empty() {
            out.push(segment);
        }
    }
    out
}

struct ExtractLockGuard {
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

#[cfg(not(target_arch = "wasm32"))]
struct StagingDirGuard {
    path: Option<PathBuf>,
}

#[cfg(not(target_arch = "wasm32"))]
impl StagingDirGuard {
    fn create(parent: &Path, key: &str) -> Result<Self, JarExtractError> {
        let pid = std::process::id();
        loop {
            let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".tmp-{key}-{pid}-{seq}"));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path: Some(path) }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(JarExtractErrorKind::Io {
                        path,
                        message: format!("cannot create JAR extraction staging directory: {error}"),
                    }
                    .into());
                }
            }
        }
    }

    fn path(&self) -> &Path {
        self.path.as_deref().expect("staging dir still armed")
    }

    fn disarm(mut self) {
        self.path = None;
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for StagingDirGuard {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = remove_path_any(&path);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_all_new(path: &Path, bytes: &[u8]) -> Result<(), JarExtractError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| JarExtractErrorKind::Io {
            path: path.to_path_buf(),
            message: format!("cannot create extraction marker file: {error}"),
        })?;
    file.write_all(bytes)
        .and_then(|()| file.flush())
        .map_err(|error| {
            JarExtractError::from(JarExtractErrorKind::Io {
                path: path.to_path_buf(),
                message: format!("cannot write extraction marker file: {error}"),
            })
        })
}

#[cfg(not(target_arch = "wasm32"))]
fn quarantine_and_remove(parent: &Path, target: &Path, key: &str) -> Result<(), JarExtractError> {
    let pid = std::process::id();
    let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let trash = parent.join(format!(".tmp-{key}-corrupt-{pid}-{seq}"));
    if fs::rename(target, &trash).is_ok() {
        let _ = remove_path_any(&trash);
        return Ok(());
    }
    remove_path_any(target)
}

fn remove_path_any(path: &Path) -> Result<(), JarExtractError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            let result = if meta.is_dir() && !meta.file_type().is_symlink() {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            };
            result.map_err(|error| {
                JarExtractErrorKind::Io {
                    path: path.to_path_buf(),
                    message: format!("cannot remove stale JAR extraction cache path: {error}"),
                }
                .into()
            })
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(JarExtractErrorKind::Io {
            path: path.to_path_buf(),
            message: format!("cannot inspect stale JAR extraction cache path: {error}"),
        }
        .into()),
    }
}

fn cleanup_stale_temps(parent: &Path, key: &str, keep: Option<&Path>) {
    let prefix = format!(".tmp-{key}-");
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if keep.is_some_and(|k| k == path) {
            continue;
        }
        let name = entry.file_name();
        if name.to_string_lossy().starts_with(&prefix) {
            let _ = remove_path_any(&path);
        }
    }
}

// ---------------------------------------------------------------------------
// Unit tests for pure helpers

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_supported_sources_resources_and_excluded_jvm_files() {
        // Supported light-cljs source files
        for path in [
            "vendor/widgets.lcljs",
            "vendor/widgets.cljs",
            "vendor/widgets.cljc",
            "data_readers.cljc",
            "deps.cljs",
        ] {
            assert_eq!(
                classify_jar_entry_path(path),
                EntryDisposition::Source,
                "{path}"
            );
        }

        // Supported compile-time text resources
        for path in [
            "vendor/schema.edn",
            "vendor/config.json",
            "vendor/template.txt",
            "vendor/README.md",
            "vendor/styles.css",
            "vendor/index.html",
            "vendor/icon.svg",
            "vendor/table.csv",
            "vendor/data.yaml",
            "vendor/query.sql",
        ] {
            assert_eq!(
                classify_jar_entry_path(path),
                EntryDisposition::Resource,
                "{path}"
            );
        }

        // Excluded JVM code, JAR metadata, binaries, and hidden dotfiles
        for path in [
            "vendor/widgets.clj",
            "vendor/Widgets.class",
            "vendor/Widgets$Inner.class",
            "vendor/Widgets.java",
            "vendor/Widgets.kt",
            "vendor/Widgets.scala",
            "vendor/version.properties",
            "vendor/beans.xml",
            "vendor/closure.js",
            "vendor/native.so",
            "vendor/native.dylib",
            "vendor/native.dll",
            "vendor/nested.jar",
            "META-INF/MANIFEST.MF",
            "META-INF/LICENSE.txt",
            "META-INF/maven/vendor/widgets/pom.xml",
            "meta-inf/sneaky.cljs",
            "WEB-INF/web.edn",
            "LICENSE",
            ".cljs",
            "vendor/.edn",
            "vendor/WIDGETS.CLJS",
        ] {
            assert_eq!(
                classify_jar_entry_path(path),
                EntryDisposition::Excluded,
                "{path}"
            );
        }
    }

    #[test]
    fn normalizes_valid_paths_and_rejects_traversal() {
        let jar = Path::new("fixture.jar");
        assert_eq!(
            normalize_entry_path(jar, "vendor/core.cljs", false).unwrap(),
            NormalizedEntryPath::File("vendor/core.cljs".to_owned())
        );
        assert_eq!(
            normalize_entry_path(jar, "./vendor/core.cljs", false).unwrap(),
            NormalizedEntryPath::File("vendor/core.cljs".to_owned())
        );
        assert_eq!(
            normalize_entry_path(jar, "vendor/", false).unwrap(),
            NormalizedEntryPath::Dir("vendor".to_owned())
        );
        assert_eq!(
            normalize_entry_path(jar, "./", false).unwrap(),
            NormalizedEntryPath::RootDir
        );

        for bad in [
            "../evil.cljs",
            "a/../../evil.cljs",
            "a/b/../c.cljs",
            "..",
            "/etc/passwd",
            "/evil.cljs",
            "C:/evil.cljs",
            "c:evil.cljs",
            "./C:escape.cljs",
            "././C:escape.cljs",
            "./C:/escape.cljs",
            "a/C:escape.cljs",
            "a/foo:bar.cljs",
            "./C:/",
            "a\\b.cljs",
            "..\\evil.cljs",
            "a//b.cljs",
            "a/\0b.cljs",
            ".",
        ] {
            assert!(
                matches!(
                    normalize_entry_path(jar, bad, false).unwrap_err().kind(),
                    JarExtractErrorKind::PathTraversal { .. }
                ),
                "expected PathTraversal for {bad:?}"
            );
        }
    }

    #[test]
    fn marker_round_trips_and_rejects_malformed() {
        let marker = ExtractMarker {
            jar_sha256: "a".repeat(64),
            jar_size: 1024,
            has_sources: true,
            entry_count: 12,
            file_count: 3,
            max_entry_bytes: 512,
            extracted_bytes: 900,
        };
        let text = format_marker(&marker);
        assert_eq!(parse_marker(&text), Some(marker));
        assert!(parse_marker("wrong-header\n").is_none());
        assert!(parse_marker(&format!("{text}extra=1\n")).is_none());
    }
}
