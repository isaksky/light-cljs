//! Exact Maven artifact resolution, `~/.m2/repository` reuse, isolated
//! atomic caching, provenance tracking, and HTTPS downloads from Clojars and
//! Maven Central.
//!
//! Only exact release versions are supported: dynamic versions (`RELEASE`,
//! `LATEST`, `SNAPSHOT`, `*-SNAPSHOT`, version ranges, and `${...}`
//! placeholders) are rejected before any filesystem or network I/O.
//!
//! On-disk cache layout under `<cache_dir>/v1/`:
//! ```text
//! v1/
//!   locks/
//!     artifact-<key>.lock                         advisory lock per artifact
//!   repository/
//!     <group/with/slashes>/<artifact>/<version>/
//!       <artifact>-<version>.pom                  immutable published POM
//!       <artifact>-<version>.pom.provenance       atomic provenance record
//!       <artifact>-<version>.jar                  immutable published JAR
//!       <artifact>-<version>.jar.provenance       atomic provenance record
//!       .tmp-<filename>-<pid>-<seq>               staging file, never read
//! ```
//!
//! Warm reads check the isolated cache first (verifying size, SHA-256 digest
//! against `.provenance`, and POM/JAR structure), then a configured
//! `~/.m2/repository` (reusing only structurally and checksum-valid entries
//! without mutating `~/.m2`), and only fall back to HTTPS when missing or
//! invalid.

use std::{
    collections::HashMap,
    ffi::OsString,
    fmt, fs,
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::Duration,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    io::Write,
    sync::atomic::{AtomicU64, Ordering},
};

use crate::{
    canonical_path,
    git_resolver::DEPS_CACHE_ENV,
    library_manifest::{LibraryName, MavenCoordinate},
    sha256::{Fingerprint, Sha256, hex as sha256_hex},
};

/// Environment variable overriding the local Maven repository directory
/// (`~/.m2/repository`). Setting it to an empty string disables `~/.m2` reuse.
pub const M2_REPO_ENV: &str = "LIGHT_CLJS_M2_REPO";

/// Default Maven Central repository name.
pub const DEFAULT_CENTRAL_NAME: &str = "central";
/// Default Maven Central HTTPS base URL.
pub const DEFAULT_CENTRAL_URL: &str = "https://repo1.maven.org/maven2";

/// Default Clojars repository name.
pub const DEFAULT_CLOJARS_NAME: &str = "clojars";
/// Default Clojars HTTPS base URL.
pub const DEFAULT_CLOJARS_URL: &str = "https://repo.clojars.org";

const CACHE_VERSION_DIR: &str = "v1";
const PROVENANCE_HEADER: &str = "light-cljs-maven-provenance-v1";
const PROVENANCE_SUFFIX: &str = ".provenance";
const DEFAULT_MAX_ARTIFACT_BYTES: u64 = 128 * 1024 * 1024;
#[cfg(not(target_arch = "wasm32"))]
const MAX_CHECKSUM_BYTES: u64 = 4096;
const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
#[cfg(not(target_arch = "wasm32"))]
const MAX_HTTPS_REDIRECTS: u32 = 5;
const STREAM_BUFFER_SIZE: usize = 32 * 1024;

#[cfg(not(target_arch = "wasm32"))]
static NEXT_TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Artifact file kind within a Maven release coordinate.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum MavenArtifactKind {
    Pom,
    Jar,
}

impl MavenArtifactKind {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Pom => "pom",
            Self::Jar => "jar",
        }
    }

    fn from_label(label: &str) -> Option<Self> {
        match label {
            "pom" => Some(Self::Pom),
            "jar" => Some(Self::Jar),
            _ => None,
        }
    }
}

impl fmt::Display for MavenArtifactKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.extension())
    }
}

/// A remote HTTPS Maven repository endpoint.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct MavenRepository {
    pub name: String,
    pub url: String,
}

impl MavenRepository {
    pub fn new(name: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            url: url.into(),
        }
    }

    pub fn central() -> Self {
        Self::new(DEFAULT_CENTRAL_NAME, DEFAULT_CENTRAL_URL)
    }

    pub fn clojars() -> Self {
        Self::new(DEFAULT_CLOJARS_NAME, DEFAULT_CLOJARS_URL)
    }

    /// Standard Maven repositories in lookup order: Maven Central then Clojars.
    pub fn defaults() -> Vec<Self> {
        vec![Self::central(), Self::clojars()]
    }
}

/// Where a resolved Maven artifact was served from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CacheStatus {
    /// Served offline from the isolated `light-cljs` Maven cache.
    CacheHit,
    /// Reused offline from a validated `~/.m2/repository` entry.
    M2Hit,
    /// Downloaded via HTTPS and published atomically into the isolated cache.
    Fetched,
}

/// Repository checksum algorithm verified alongside an artifact.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum ChecksumAlgorithm {
    Sha256,
    Sha1,
}

impl ChecksumAlgorithm {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Sha256 => "sha256",
            Self::Sha1 => "sha1",
        }
    }

    pub fn hex_len(self) -> usize {
        match self {
            Self::Sha256 => 64,
            Self::Sha1 => 40,
        }
    }

    fn from_label(label: &str) -> Option<Self> {
        match label {
            "sha256" => Some(Self::Sha256),
            "sha1" => Some(Self::Sha1),
            _ => None,
        }
    }
}

impl fmt::Display for ChecksumAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.extension())
    }
}

/// A checksum verified against a repository or `~/.m2` companion checksum file.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct VerifiedChecksum {
    pub algorithm: ChecksumAlgorithm,
    pub digest: String,
}

/// Recorded origin of a cached or reused Maven artifact.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum ArtifactOrigin {
    Remote { repository: String, url: String },
    LocalM2 { path: PathBuf },
}

/// Provenance recorded alongside each cached artifact (and returned on `~/.m2` reuse).
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct ArtifactProvenance {
    pub library: LibraryName,
    pub version: String,
    pub kind: MavenArtifactKind,
    pub origin: ArtifactOrigin,
    pub size: u64,
    pub sha256: String,
    pub verified_checksum: Option<VerifiedChecksum>,
}

/// A validated POM or JAR file on disk together with its provenance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CachedArtifact {
    pub path: PathBuf,
    /// Path to the `.provenance` file in the isolated cache, or `None` when
    /// reused directly from `~/.m2/repository`.
    pub provenance_path: Option<PathBuf>,
    pub provenance: ArtifactProvenance,
    pub cache_status: CacheStatus,
}

/// Both validated POM and JAR artifacts for an exact Maven release.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedMavenRelease {
    pub library: LibraryName,
    pub version: String,
    pub pom: CachedArtifact,
    pub jar: CachedArtifact,
}

/// One repository fetch attempt recorded for diagnostics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryAttempt {
    pub repository: String,
    pub url: String,
    pub status: Option<u16>,
    pub detail: String,
}

impl fmt::Display for RepositoryAttempt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.repository, self.url)?;
        if let Some(status) = self.status {
            write!(f, ": HTTP {status}")?;
        }
        if !self.detail.is_empty() {
            write!(f, ": {}", self.detail)?;
        }
        Ok(())
    }
}

/// An error validating, fetching, verifying, or caching a Maven artifact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MavenResolveError(Box<MavenResolveErrorKind>);

impl MavenResolveError {
    pub fn kind(&self) -> &MavenResolveErrorKind {
        &self.0
    }

    pub fn into_kind(self) -> MavenResolveErrorKind {
        *self.0
    }
}

impl From<MavenResolveErrorKind> for MavenResolveError {
    fn from(kind: MavenResolveErrorKind) -> Self {
        Self(Box::new(kind))
    }
}

impl fmt::Display for MavenResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MavenResolveError {}

/// Detailed variant of [`MavenResolveError`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MavenResolveErrorKind {
    InvalidCoordinate {
        library: LibraryName,
        version: String,
        reason: String,
    },
    UnsupportedDynamicVersion {
        library: LibraryName,
        version: String,
        reason: String,
    },
    InvalidRepository {
        repository: String,
        url: String,
        reason: String,
    },
    NotFound {
        library: LibraryName,
        version: String,
        kind: MavenArtifactKind,
        attempts: Vec<RepositoryAttempt>,
        invalid_m2: Option<String>,
    },
    PartialDownload {
        library: LibraryName,
        version: String,
        kind: MavenArtifactKind,
        repository: String,
        url: String,
        expected_bytes: Option<u64>,
        received_bytes: u64,
        detail: String,
    },
    CorruptArtifact {
        library: LibraryName,
        version: String,
        kind: MavenArtifactKind,
        source: String,
        reason: String,
    },
    ArtifactTooLarge {
        library: LibraryName,
        version: String,
        kind: MavenArtifactKind,
        repository: String,
        url: String,
        max_bytes: u64,
        actual_bytes: Option<u64>,
    },
    DownloadFailed {
        library: LibraryName,
        version: String,
        kind: MavenArtifactKind,
        attempts: Vec<RepositoryAttempt>,
        invalid_m2: Option<String>,
    },
    UnsupportedPlatform {
        reason: String,
    },
    Io {
        path: PathBuf,
        message: String,
    },
}

impl fmt::Display for MavenResolveErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCoordinate {
                library,
                version,
                reason,
            } => write!(
                f,
                "invalid Maven coordinate {library} {version:?}: {reason}"
            ),
            Self::UnsupportedDynamicVersion {
                library,
                version,
                reason,
            } => write!(
                f,
                "unsupported dynamic Maven version {version:?} for {library}: {reason}"
            ),
            Self::InvalidRepository {
                repository,
                url,
                reason,
            } => write!(
                f,
                "invalid Maven repository {repository:?} ({url:?}): {reason}"
            ),
            Self::NotFound {
                library,
                version,
                kind,
                attempts,
                invalid_m2,
            } => {
                write!(
                    f,
                    "Maven {kind} artifact for {library} {version} was not found"
                )?;
                if attempts.is_empty() {
                    f.write_str(" (no remote repositories configured)")?;
                } else {
                    f.write_str("; tried ")?;
                    for (idx, attempt) in attempts.iter().enumerate() {
                        if idx > 0 {
                            f.write_str(", ")?;
                        }
                        attempt.fmt(f)?;
                    }
                }
                if let Some(m2_reason) = invalid_m2 {
                    write!(f, "; ignored invalid ~/.m2 entry: {m2_reason}")?;
                }
                Ok(())
            }
            Self::PartialDownload {
                library,
                version,
                kind,
                repository,
                url,
                expected_bytes,
                received_bytes,
                detail,
            } => {
                write!(
                    f,
                    "partial download of Maven {kind} artifact for {library} {version} from \
                     {repository} ({url}): received {received_bytes} bytes",
                )?;
                if let Some(expected) = expected_bytes {
                    write!(f, " of expected {expected} bytes")?;
                }
                if !detail.is_empty() {
                    write!(f, " ({detail})")?;
                }
                Ok(())
            }
            Self::CorruptArtifact {
                library,
                version,
                kind,
                source,
                reason,
            } => write!(
                f,
                "corrupt Maven {kind} artifact for {library} {version} from {source}: {reason}"
            ),
            Self::ArtifactTooLarge {
                library,
                version,
                kind,
                repository,
                url,
                max_bytes,
                actual_bytes,
            } => {
                write!(
                    f,
                    "Maven {kind} artifact for {library} {version} from {repository} ({url}) \
                     exceeds maximum size of {max_bytes} bytes"
                )?;
                if let Some(actual) = actual_bytes {
                    write!(f, " (reported {actual} bytes)")?;
                }
                Ok(())
            }
            Self::DownloadFailed {
                library,
                version,
                kind,
                attempts,
                invalid_m2,
            } => {
                write!(
                    f,
                    "failed to download Maven {kind} artifact for {library} {version}"
                )?;
                if !attempts.is_empty() {
                    f.write_str("; attempts: ")?;
                    for (idx, attempt) in attempts.iter().enumerate() {
                        if idx > 0 {
                            f.write_str(", ")?;
                        }
                        attempt.fmt(f)?;
                    }
                }
                if let Some(m2_reason) = invalid_m2 {
                    write!(f, "; ignored invalid ~/.m2 entry: {m2_reason}")?;
                }
                Ok(())
            }
            Self::UnsupportedPlatform { reason } => {
                write!(
                    f,
                    "Maven HTTPS downloads are not supported on this platform: {reason}"
                )
            }
            Self::Io { path, message } => write!(f, "{}: {message}", path.display()),
        }
    }
}

// ---------------------------------------------------------------------------
// Coordinate validation and POM/JAR path mapping

/// Validate that `version` is an exact Maven version string (rejecting
/// `RELEASE`, `LATEST`, `SNAPSHOT`, `*-SNAPSHOT`, version ranges, `${...}`
/// placeholders, and path/URL-unsafe characters).
pub fn validate_exact_maven_version(
    library: &LibraryName,
    version: &str,
) -> Result<(), MavenResolveError> {
    if version.is_empty() {
        return Err(MavenResolveErrorKind::InvalidCoordinate {
            library: library.clone(),
            version: version.to_owned(),
            reason: "version must not be empty".to_owned(),
        }
        .into());
    }
    if let Some(reason) = dynamic_version_reason(version) {
        return Err(MavenResolveErrorKind::UnsupportedDynamicVersion {
            library: library.clone(),
            version: version.to_owned(),
            reason: reason.to_owned(),
        }
        .into());
    }
    if !is_safe_maven_segment(version) {
        return Err(MavenResolveErrorKind::InvalidCoordinate {
            library: library.clone(),
            version: version.to_owned(),
            reason: "version contains unsupported path or URL characters".to_owned(),
        }
        .into());
    }
    Ok(())
}

/// Validate a Maven library name (`group/artifact`) and exact version string.
pub fn validate_maven_coordinate(
    library: &LibraryName,
    version: &str,
) -> Result<(), MavenResolveError> {
    validate_exact_maven_version(library, version)?;

    let group = library.group();
    let mut group_segments = 0usize;
    for segment in group.split('.') {
        group_segments += 1;
        if !is_safe_maven_segment(segment) {
            return Err(MavenResolveErrorKind::InvalidCoordinate {
                library: library.clone(),
                version: version.to_owned(),
                reason: format!(
                    "Maven group {group:?} contains an invalid path segment {segment:?}"
                ),
            }
            .into());
        }
    }
    if group_segments == 0 {
        return Err(MavenResolveErrorKind::InvalidCoordinate {
            library: library.clone(),
            version: version.to_owned(),
            reason: "Maven group must not be empty".to_owned(),
        }
        .into());
    }

    let artifact = library.artifact();
    if !is_safe_maven_segment(artifact) {
        return Err(MavenResolveErrorKind::InvalidCoordinate {
            library: library.clone(),
            version: version.to_owned(),
            reason: format!(
                "Maven artifact {artifact:?} contains unsupported path or URL characters"
            ),
        }
        .into());
    }

    Ok(())
}

/// Map `(library, version, kind)` to its canonical Maven repository relative
/// path: `<group/with/slashes>/<artifact>/<version>/<artifact>-<version>.<ext>`.
pub fn maven_relative_path(
    library: &LibraryName,
    version: &str,
    kind: MavenArtifactKind,
) -> Result<String, MavenResolveError> {
    validate_maven_coordinate(library, version)?;
    let group_path = library.group().replace('.', "/");
    let artifact = library.artifact();
    let ext = kind.extension();
    Ok(format!(
        "{group_path}/{artifact}/{version}/{artifact}-{version}.{ext}"
    ))
}

/// Map `(library, version)` to its Maven repository relative POM path.
pub fn maven_pom_relative_path(
    library: &LibraryName,
    version: &str,
) -> Result<String, MavenResolveError> {
    maven_relative_path(library, version, MavenArtifactKind::Pom)
}

/// Map `(library, version)` to its Maven repository relative JAR path.
pub fn maven_jar_relative_path(
    library: &LibraryName,
    version: &str,
) -> Result<String, MavenResolveError> {
    maven_relative_path(library, version, MavenArtifactKind::Jar)
}

/// Build and validate the HTTPS URL for `relative_path` under `repo`.
pub fn maven_artifact_url(
    repo: &MavenRepository,
    relative_path: &str,
) -> Result<String, MavenResolveError> {
    let base = validate_repository_base_url(repo)?;
    let rel = relative_path.trim_start_matches('/');
    Ok(format!("{base}/{rel}"))
}

fn dynamic_version_reason(version: &str) -> Option<&'static str> {
    if version.eq_ignore_ascii_case("RELEASE") {
        return Some("RELEASE is a dynamic Maven metaversion; pin an exact version");
    }
    if version.eq_ignore_ascii_case("LATEST") {
        return Some("LATEST is a dynamic Maven metaversion; pin an exact version");
    }
    if version.eq_ignore_ascii_case("SNAPSHOT")
        || version
            .as_bytes()
            .last_chunk::<9>()
            .is_some_and(|suffix| suffix.eq_ignore_ascii_case(b"-SNAPSHOT"))
    {
        return Some("SNAPSHOT versions are mutable; pin an exact release version");
    }
    if version.contains(['[', ']', '(', ')', ',']) {
        return Some("Maven version ranges are dynamic; pin an exact release version");
    }
    if version.contains("${") {
        return Some("unresolved Maven property expressions are not exact versions");
    }
    None
}

fn is_safe_maven_segment(segment: &str) -> bool {
    if segment.is_empty() || segment == "." || segment == ".." {
        return false;
    }
    for ch in segment.chars() {
        if !ch.is_ascii_graphic()
            || matches!(
                ch,
                '/' | '\\' | '?' | '#' | '%' | ':' | '@' | '<' | '>' | '"' | '\'' | ';'
            )
        {
            return false;
        }
    }
    true
}

fn validate_repository_base_url(repo: &MavenRepository) -> Result<&str, MavenResolveError> {
    let raw = repo.url.as_str();
    if repo.name.trim().is_empty() || repo.name.contains(['\0', '\n', '\r']) {
        return Err(MavenResolveErrorKind::InvalidRepository {
            repository: repo.name.clone(),
            url: repo.url.clone(),
            reason: "repository name must be non-empty single-line text".to_owned(),
        }
        .into());
    }
    if raw.is_empty() || raw.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        return Err(MavenResolveErrorKind::InvalidRepository {
            repository: repo.name.clone(),
            url: repo.url.clone(),
            reason: "repository URL must not be empty or contain whitespace/control characters"
                .to_owned(),
        }
        .into());
    }
    if raw.contains(['?', '#']) {
        return Err(MavenResolveErrorKind::InvalidRepository {
            repository: repo.name.clone(),
            url: repo.url.clone(),
            reason: "repository base URL must not contain query or fragment components".to_owned(),
        }
        .into());
    }
    let Some(rest) = raw.strip_prefix("https://") else {
        return Err(MavenResolveErrorKind::InvalidRepository {
            repository: repo.name.clone(),
            url: repo.url.clone(),
            reason: "only https:// Maven repositories are allowed".to_owned(),
        }
        .into());
    };
    let authority = rest.split('/').next().unwrap_or("");
    let host = if let Some(bracketed) = authority.strip_prefix('[') {
        bracketed.split(']').next().unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    };
    if authority.is_empty() || host.is_empty() || authority.contains('@') {
        return Err(MavenResolveErrorKind::InvalidRepository {
            repository: repo.name.clone(),
            url: repo.url.clone(),
            reason: "repository URL must have a valid https:// host without embedded credentials"
                .to_owned(),
        }
        .into());
    }
    Ok(raw.trim_end_matches('/'))
}

// ---------------------------------------------------------------------------
// MavenResolver

/// Exact Maven artifact fetcher backed by an isolated immutable cache and
/// optional validated `~/.m2/repository` reuse.
///
/// Constructing a `MavenResolver` performs no filesystem I/O and opens no
/// network connections.
#[derive(Clone, Debug)]
pub struct MavenResolver {
    cache_dir: PathBuf,
    m2_repo_dir: Option<PathBuf>,
    repositories: Vec<MavenRepository>,
    custom_root_certs_der: Vec<Vec<u8>>,
    max_artifact_bytes: u64,
    connect_timeout: Duration,
    request_timeout: Duration,
}

impl MavenResolver {
    /// Create an isolated resolver storing downloaded Maven artifacts under
    /// `cache_dir/v1`. `~/.m2/repository` reuse is disabled by default so
    /// explicit isolated caches never read global user state unless opted in
    /// via [`Self::with_m2_repo`].
    pub fn new(cache_dir: impl Into<PathBuf>) -> Self {
        Self {
            cache_dir: cache_dir.into(),
            m2_repo_dir: None,
            repositories: MavenRepository::defaults(),
            custom_root_certs_der: Vec::new(),
            max_artifact_bytes: DEFAULT_MAX_ARTIFACT_BYTES,
            connect_timeout: DEFAULT_CONNECT_TIMEOUT,
            request_timeout: DEFAULT_REQUEST_TIMEOUT,
        }
    }

    /// Create a resolver configured from the environment:
    /// - cache directory: [`Self::default_cache_dir`]
    /// - local Maven repository: [`Self::default_m2_repo_dir`]
    /// - remote repositories: [`MavenRepository::defaults`] (Central + Clojars)
    pub fn from_env() -> Self {
        let mut resolver = Self::new(Self::default_cache_dir());
        resolver.m2_repo_dir = Self::default_m2_repo_dir();
        resolver
    }

    /// Determine the default Maven cache directory from `LIGHT_CLJS_DEPS_CACHE`
    /// or the platform user cache directory (`.../light-cljs/deps/maven`).
    pub fn default_cache_dir() -> PathBuf {
        #[cfg(windows)]
        {
            default_cache_dir_from(
                std::env::var_os(DEPS_CACHE_ENV),
                std::env::var_os("LOCALAPPDATA"),
                std::env::var_os("USERPROFILE"),
                std::env::temp_dir(),
            )
        }
        #[cfg(not(windows))]
        {
            default_cache_dir_from(
                std::env::var_os(DEPS_CACHE_ENV),
                std::env::var_os("XDG_CACHE_HOME"),
                std::env::var_os("HOME"),
                std::env::temp_dir(),
            )
        }
    }

    /// Determine the default `~/.m2/repository` path from `LIGHT_CLJS_M2_REPO`
    /// (empty string disables it) or the platform user home directory.
    pub fn default_m2_repo_dir() -> Option<PathBuf> {
        #[cfg(windows)]
        let home = std::env::var_os("USERPROFILE");
        #[cfg(not(windows))]
        let home = std::env::var_os("HOME");
        default_m2_repo_dir_from(std::env::var_os(M2_REPO_ENV), home)
    }

    /// Enable read-only reuse of valid artifacts from `dir` (typically
    /// `~/.m2/repository`).
    pub fn with_m2_repo(mut self, dir: impl Into<PathBuf>) -> Self {
        self.m2_repo_dir = Some(dir.into());
        self
    }

    /// Disable `~/.m2/repository` reuse so only the isolated cache and
    /// configured remote repositories are consulted.
    pub fn without_m2_repo(mut self) -> Self {
        self.m2_repo_dir = None;
        self
    }

    /// Replace the ordered list of HTTPS Maven repositories to query on cache
    /// misses. Passing an empty list makes the resolver strictly offline.
    pub fn with_repositories(mut self, repositories: Vec<MavenRepository>) -> Self {
        self.repositories = repositories;
        self
    }

    /// Trust an additional X.509 root certificate in DER form for HTTPS
    /// connections (used by local TLS fixture repositories or private CAs).
    /// When one or more custom root certificates are supplied, TLS verification
    /// trusts those certificates instead of the default WebPKI root set.
    pub fn with_root_cert_der(mut self, der: impl Into<Vec<u8>>) -> Self {
        self.custom_root_certs_der.push(der.into());
        self
    }

    /// Configure the maximum accepted byte length for a downloaded artifact.
    pub fn with_max_artifact_bytes(mut self, max_bytes: u64) -> Self {
        self.max_artifact_bytes = max_bytes;
        self
    }

    /// Configure connect and per-request HTTPS timeouts.
    pub fn with_timeouts(mut self, connect: Duration, request: Duration) -> Self {
        self.connect_timeout = connect;
        self.request_timeout = request;
        self
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    pub fn store_dir(&self) -> PathBuf {
        self.cache_dir.join(CACHE_VERSION_DIR)
    }

    pub fn m2_repo_dir(&self) -> Option<&Path> {
        self.m2_repo_dir.as_deref()
    }

    pub fn repositories(&self) -> &[MavenRepository] {
        &self.repositories
    }

    /// Compute the deterministic path in the isolated cache for `(library, version, kind)`.
    pub fn cached_artifact_path(
        &self,
        library: &LibraryName,
        version: &str,
        kind: MavenArtifactKind,
    ) -> Result<PathBuf, MavenResolveError> {
        let relative = maven_relative_path(library, version, kind)?;
        Ok(join_slash_relative(&self.repository_dir(), &relative))
    }

    /// Compute the sibling provenance path for a cached artifact path.
    pub fn provenance_path_for(artifact_path: &Path) -> PathBuf {
        let mut os = artifact_path.as_os_str().to_os_string();
        os.push(PROVENANCE_SUFFIX);
        PathBuf::from(os)
    }

    /// Fetch or reuse the POM file for `(library, version)`.
    pub fn fetch_pom(
        &self,
        library: &LibraryName,
        version: &str,
    ) -> Result<CachedArtifact, MavenResolveError> {
        self.fetch_artifact(library, version, MavenArtifactKind::Pom)
    }

    /// Fetch or reuse the JAR file for `(library, version)`.
    pub fn fetch_jar(
        &self,
        library: &LibraryName,
        version: &str,
    ) -> Result<CachedArtifact, MavenResolveError> {
        self.fetch_artifact(library, version, MavenArtifactKind::Jar)
    }

    /// Fetch or reuse a specific Maven artifact (`Pom` or `Jar`) for an exact
    /// `(library, version)` coordinate.
    pub fn fetch_artifact(
        &self,
        library: &LibraryName,
        version: &str,
        kind: MavenArtifactKind,
    ) -> Result<CachedArtifact, MavenResolveError> {
        self.fetch_artifact_with_preferred_repo(library, version, kind, None)
    }

    /// Resolve both the POM and JAR for an exact [`MavenCoordinate`].
    pub fn resolve_release(
        &self,
        library: &LibraryName,
        coordinate: &MavenCoordinate,
    ) -> Result<ResolvedMavenRelease, MavenResolveError> {
        let pom = self.fetch_pom(library, &coordinate.version)?;
        let preferred_repo = match &pom.provenance.origin {
            ArtifactOrigin::Remote { repository, .. } => Some(repository.as_str()),
            ArtifactOrigin::LocalM2 { .. } => None,
        };
        let jar = self.fetch_artifact_with_preferred_repo(
            library,
            &coordinate.version,
            MavenArtifactKind::Jar,
            preferred_repo,
        )?;
        Ok(ResolvedMavenRelease {
            library: library.clone(),
            version: coordinate.version.clone(),
            pom,
            jar,
        })
    }

    fn fetch_artifact_with_preferred_repo(
        &self,
        library: &LibraryName,
        version: &str,
        kind: MavenArtifactKind,
        preferred_repo: Option<&str>,
    ) -> Result<CachedArtifact, MavenResolveError> {
        let relative = maven_relative_path(library, version, kind)?;
        let target_path = join_slash_relative(&self.repository_dir(), &relative);
        let provenance_path = Self::provenance_path_for(&target_path);

        // 1. Lock-free fast offline hit path in our isolated cache.
        let initial_cache_state =
            try_read_cached_artifact(&target_path, &provenance_path, library, version, kind);
        if let CacheLookup::Hit(cached) = initial_cache_state {
            return Ok(*cached);
        }

        // 2. Check configured ~/.m2/repository (read-only, validated).
        let mut invalid_m2_reason = None;
        if let Some(m2_dir) = &self.m2_repo_dir {
            let m2_path = join_slash_relative(m2_dir, &relative);
            match try_reuse_m2_artifact(&m2_path, library, version, kind) {
                M2Lookup::Hit(reused) => return Ok(*reused),
                M2Lookup::Missing => {}
                M2Lookup::Invalid(reason) => invalid_m2_reason = Some(reason),
            }
        }

        // If strictly offline (no remote repositories), surface corruption
        // directly when a corrupt cache or ~/.m2 entry was found.
        if self.repositories.is_empty() {
            if let CacheLookup::Corrupt(reason) = initial_cache_state {
                return Err(MavenResolveErrorKind::CorruptArtifact {
                    library: library.clone(),
                    version: version.to_owned(),
                    kind,
                    source: target_path.display().to_string(),
                    reason,
                }
                .into());
            }
            if let Some(reason) = invalid_m2_reason {
                return Err(MavenResolveErrorKind::CorruptArtifact {
                    library: library.clone(),
                    version: version.to_owned(),
                    kind,
                    source: self
                        .m2_repo_dir
                        .as_ref()
                        .map(|dir| join_slash_relative(dir, &relative).display().to_string())
                        .unwrap_or_else(|| "~/.m2/repository".to_owned()),
                    reason,
                }
                .into());
            }
            return Err(MavenResolveErrorKind::NotFound {
                library: library.clone(),
                version: version.to_owned(),
                kind,
                attempts: Vec::new(),
                invalid_m2: None,
            }
            .into());
        }

        // Validate all configured repositories before creating cache dirs or
        // making network requests.
        let ordered_repos = self.ordered_repositories(preferred_repo);
        for repo in &ordered_repos {
            validate_repository_base_url(repo)?;
        }

        // 3. Slow path: acquire per-artifact lock (in-process + OS file lock)
        //    to serialize concurrent fetches and atomic publication.
        self.prepare_store_dirs()?;
        let lock_key = artifact_lock_key(&relative);
        let _lock = self.acquire_artifact_lock(&lock_key)?;

        // Double-check cache after acquiring the lock: a peer may have
        // published the artifact while we waited.
        if let CacheLookup::Hit(cached) =
            try_read_cached_artifact(&target_path, &provenance_path, library, version, kind)
        {
            return Ok(*cached);
        }

        self.download_and_publish(
            library,
            version,
            kind,
            &relative,
            &target_path,
            &provenance_path,
            &ordered_repos,
            invalid_m2_reason,
        )
    }

    fn ordered_repositories(&self, preferred_repo: Option<&str>) -> Vec<MavenRepository> {
        let Some(preferred) = preferred_repo else {
            return self.repositories.clone();
        };
        let mut out = Vec::with_capacity(self.repositories.len());
        for repo in &self.repositories {
            if repo.name == preferred {
                out.push(repo.clone());
            }
        }
        for repo in &self.repositories {
            if repo.name != preferred {
                out.push(repo.clone());
            }
        }
        out
    }

    fn locks_dir(&self) -> PathBuf {
        self.store_dir().join("locks")
    }

    fn repository_dir(&self) -> PathBuf {
        self.store_dir().join("repository")
    }

    fn prepare_store_dirs(&self) -> Result<(), MavenResolveError> {
        for dir in [self.locks_dir(), self.repository_dir()] {
            fs::create_dir_all(&dir).map_err(|error| MavenResolveErrorKind::Io {
                path: dir,
                message: format!("cannot create Maven cache directory: {error}"),
            })?;
        }
        Ok(())
    }

    fn acquire_artifact_lock(&self, key: &str) -> Result<ArtifactLockGuard, MavenResolveError> {
        let lock_path = self.locks_dir().join(format!("artifact-{key}.lock"));
        let canonical_key = self
            .locks_dir()
            .canonicalize()
            .unwrap_or_else(|_| self.locks_dir())
            .join(format!("artifact-{key}.lock"));

        let mutex = in_process_mutex(&canonical_key);
        let process_guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|error| MavenResolveErrorKind::Io {
                path: lock_path.clone(),
                message: format!("cannot open Maven cache lock: {error}"),
            })?;
        file.lock().map_err(|error| MavenResolveErrorKind::Io {
            path: lock_path,
            message: format!("cannot acquire Maven cache lock: {error}"),
        })?;
        Ok(ArtifactLockGuard {
            _file: file,
            _process_guard: process_guard,
        })
    }

    #[cfg(target_arch = "wasm32")]
    #[allow(clippy::too_many_arguments)]
    fn download_and_publish(
        &self,
        _library: &LibraryName,
        _version: &str,
        _kind: MavenArtifactKind,
        _relative: &str,
        _target_path: &Path,
        _provenance_path: &Path,
        _ordered_repos: &[MavenRepository],
        _invalid_m2: Option<String>,
    ) -> Result<CachedArtifact, MavenResolveError> {
        Err(MavenResolveErrorKind::UnsupportedPlatform {
            reason: "wasm32 targets cannot open network sockets".to_owned(),
        }
        .into())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[allow(clippy::too_many_arguments)]
    fn download_and_publish(
        &self,
        library: &LibraryName,
        version: &str,
        kind: MavenArtifactKind,
        relative: &str,
        target_path: &Path,
        provenance_path: &Path,
        ordered_repos: &[MavenRepository],
        invalid_m2: Option<String>,
    ) -> Result<CachedArtifact, MavenResolveError> {
        let parent_dir = target_path.parent().expect("artifact path has parent dir");
        fs::create_dir_all(parent_dir).map_err(|error| MavenResolveErrorKind::Io {
            path: parent_dir.to_path_buf(),
            message: format!("cannot create Maven artifact cache directory: {error}"),
        })?;

        let agent = self.build_https_agent();
        let filename = target_path
            .file_name()
            .expect("artifact path has filename")
            .to_string_lossy()
            .into_owned();

        let mut attempts = Vec::with_capacity(ordered_repos.len());
        let mut all_not_found = true;

        for repo in ordered_repos {
            let url = maven_artifact_url(repo, relative)?;
            match self.try_fetch_from_repo(
                &agent, repo, &url, library, version, kind, parent_dir, &filename,
            ) {
                Ok(RepoFetchOutcome::Downloaded(staged)) => {
                    // Remove any stale/corrupt provenance before publishing the
                    // replacement artifact so readers never observe a mismatch.
                    if provenance_path.exists() {
                        let _ = fs::remove_file(provenance_path);
                    }

                    let provenance = ArtifactProvenance {
                        library: library.clone(),
                        version: version.to_owned(),
                        kind,
                        origin: ArtifactOrigin::Remote {
                            repository: repo.name.clone(),
                            url,
                        },
                        size: staged.size,
                        sha256: staged.sha256_hex,
                        verified_checksum: staged.verified_checksum,
                    };
                    let provenance_bytes = format_provenance(&provenance).into_bytes();

                    publish_atomic_temp(staged.temp_file, target_path)?;
                    write_atomic_file(
                        parent_dir,
                        provenance_path,
                        &format!("{filename}{PROVENANCE_SUFFIX}"),
                        &provenance_bytes,
                    )?;
                    cleanup_stale_temps(parent_dir, &filename);

                    let canonical_artifact = canonical_path::canonicalize(target_path)
                        .unwrap_or_else(|_| target_path.to_path_buf());
                    let canonical_prov = canonical_path::canonicalize(provenance_path)
                        .unwrap_or_else(|_| provenance_path.to_path_buf());

                    return Ok(CachedArtifact {
                        path: canonical_artifact,
                        provenance_path: Some(canonical_prov),
                        provenance,
                        cache_status: CacheStatus::Fetched,
                    });
                }
                Ok(RepoFetchOutcome::NotFound { status, detail }) => {
                    attempts.push(RepositoryAttempt {
                        repository: repo.name.clone(),
                        url,
                        status: Some(status),
                        detail,
                    });
                }
                Ok(RepoFetchOutcome::TransientFailure { status, detail }) => {
                    all_not_found = false;
                    attempts.push(RepositoryAttempt {
                        repository: repo.name.clone(),
                        url,
                        status,
                        detail,
                    });
                }
                Err(fatal) => return Err(fatal),
            }
        }

        if all_not_found {
            Err(MavenResolveErrorKind::NotFound {
                library: library.clone(),
                version: version.to_owned(),
                kind,
                attempts,
                invalid_m2,
            }
            .into())
        } else {
            Err(MavenResolveErrorKind::DownloadFailed {
                library: library.clone(),
                version: version.to_owned(),
                kind,
                attempts,
                invalid_m2,
            }
            .into())
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn build_https_agent(&self) -> ureq::Agent {
        use ureq::tls::{Certificate, RootCerts, TlsConfig, TlsProvider};

        let root_certs = if self.custom_root_certs_der.is_empty() {
            RootCerts::WebPki
        } else {
            let certs: Vec<Certificate<'static>> = self
                .custom_root_certs_der
                .iter()
                .map(|der| Certificate::from_der(der).to_owned())
                .collect();
            RootCerts::new_with_certs(&certs)
        };

        let tls_config = TlsConfig::builder()
            .provider(TlsProvider::Rustls)
            .root_certs(root_certs)
            .build();

        ureq::Agent::config_builder()
            .https_only(true)
            .http_status_as_error(false)
            .max_redirects(MAX_HTTPS_REDIRECTS)
            .timeout_connect(Some(self.connect_timeout))
            .timeout_global(Some(self.request_timeout))
            .user_agent(format!("light-cljs/{}", env!("CARGO_PKG_VERSION")))
            .tls_config(tls_config)
            .build()
            .new_agent()
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[allow(clippy::too_many_arguments)]
    fn try_fetch_from_repo(
        &self,
        agent: &ureq::Agent,
        repo: &MavenRepository,
        url: &str,
        library: &LibraryName,
        version: &str,
        kind: MavenArtifactKind,
        parent_dir: &Path,
        filename: &str,
    ) -> Result<RepoFetchOutcome, MavenResolveError> {
        let response = match agent.get(url).call() {
            Ok(response) => response,
            Err(error) => {
                if matches!(error, ureq::Error::RequireHttpsOnly(_)) {
                    return Err(MavenResolveErrorKind::InvalidRepository {
                        repository: repo.name.clone(),
                        url: url.to_owned(),
                        reason: format!("HTTPS-only policy rejected redirect or URL: {error}"),
                    }
                    .into());
                }
                return Ok(RepoFetchOutcome::TransientFailure {
                    status: None,
                    detail: error.to_string(),
                });
            }
        };

        let status = response.status().as_u16();
        if status == 404 {
            return Ok(RepoFetchOutcome::NotFound {
                status,
                detail: "not found".to_owned(),
            });
        }
        if status != 200 {
            return Ok(RepoFetchOutcome::TransientFailure {
                status: Some(status),
                detail: response
                    .status()
                    .canonical_reason()
                    .unwrap_or("unexpected HTTP status")
                    .to_owned(),
            });
        }

        let expected_len = response.body().content_length();
        if let Some(len) = expected_len
            && len > self.max_artifact_bytes
        {
            return Err(MavenResolveErrorKind::ArtifactTooLarge {
                library: library.clone(),
                version: version.to_owned(),
                kind,
                repository: repo.name.clone(),
                url: url.to_owned(),
                max_bytes: self.max_artifact_bytes,
                actual_bytes: Some(len),
            }
            .into());
        }

        let (temp_file, mut writer) = TempFileGuard::create_empty(parent_dir, filename)?;
        let mut reader = response
            .into_body()
            .into_with_config()
            .limit(self.max_artifact_bytes.saturating_add(1))
            .reader();

        let mut sha256 = Sha256::new();
        let mut sha1 = Sha1::new();
        let mut received_bytes: u64 = 0;
        let mut buf = [0u8; STREAM_BUFFER_SIZE];

        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    received_bytes = received_bytes.saturating_add(n as u64);
                    if received_bytes > self.max_artifact_bytes {
                        return Err(MavenResolveErrorKind::ArtifactTooLarge {
                            library: library.clone(),
                            version: version.to_owned(),
                            kind,
                            repository: repo.name.clone(),
                            url: url.to_owned(),
                            max_bytes: self.max_artifact_bytes,
                            actual_bytes: expected_len,
                        }
                        .into());
                    }
                    let chunk = &buf[..n];
                    sha256.update(chunk);
                    sha1.update(chunk);
                    writer
                        .write_all(chunk)
                        .map_err(|error| MavenResolveErrorKind::Io {
                            path: temp_file.path().to_path_buf(),
                            message: format!("cannot write temporary Maven artifact: {error}"),
                        })?;
                }
                Err(error) => {
                    return Err(MavenResolveErrorKind::PartialDownload {
                        library: library.clone(),
                        version: version.to_owned(),
                        kind,
                        repository: repo.name.clone(),
                        url: url.to_owned(),
                        expected_bytes: expected_len,
                        received_bytes,
                        detail: error.to_string(),
                    }
                    .into());
                }
            }
        }

        writer.flush().map_err(|error| MavenResolveErrorKind::Io {
            path: temp_file.path().to_path_buf(),
            message: format!("cannot flush temporary Maven artifact: {error}"),
        })?;
        drop(writer);

        if let Some(expected) = expected_len
            && received_bytes != expected
        {
            return Err(MavenResolveErrorKind::PartialDownload {
                library: library.clone(),
                version: version.to_owned(),
                kind,
                repository: repo.name.clone(),
                url: url.to_owned(),
                expected_bytes: Some(expected),
                received_bytes,
                detail: "stream ended before Content-Length bytes were received".to_owned(),
            }
            .into());
        }

        let actual_sha256 = sha256_hex(&sha256.finish());
        let actual_sha1 = sha1_hex(&sha1.finish());

        // Verify companion remote checksum (.sha256 first, then .sha1) if served.
        let verified_checksum = match self.verify_remote_checksum(
            agent,
            repo,
            url,
            library,
            version,
            kind,
            &actual_sha256,
            &actual_sha1,
        )? {
            ChecksumFetchOutcome::Checked(verified) => verified,
            ChecksumFetchOutcome::TransientFailure { status, detail } => {
                return Ok(RepoFetchOutcome::TransientFailure { status, detail });
            }
        };

        // Validate artifact structure (POM XML or ZIP/JAR container) while
        // still in the staging file so corrupt payloads are never published.
        if let Err(reason) = validate_artifact_file_structure(temp_file.path(), kind) {
            return Err(MavenResolveErrorKind::CorruptArtifact {
                library: library.clone(),
                version: version.to_owned(),
                kind,
                source: url.to_owned(),
                reason,
            }
            .into());
        }

        // Ensure temp_file stays armed until caller publishes it.
        temp_file.assert_armed();
        Ok(RepoFetchOutcome::Downloaded(StagedDownload {
            temp_file,
            size: received_bytes,
            sha256_hex: actual_sha256,
            verified_checksum,
        }))
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[allow(clippy::too_many_arguments)]
    fn verify_remote_checksum(
        &self,
        agent: &ureq::Agent,
        repo: &MavenRepository,
        artifact_url: &str,
        library: &LibraryName,
        version: &str,
        kind: MavenArtifactKind,
        actual_sha256: &str,
        actual_sha1: &str,
    ) -> Result<ChecksumFetchOutcome, MavenResolveError> {
        for (algorithm, actual) in [
            (ChecksumAlgorithm::Sha256, actual_sha256),
            (ChecksumAlgorithm::Sha1, actual_sha1),
        ] {
            let checksum_url = format!("{artifact_url}.{}", algorithm.extension());
            let response = match agent.get(&checksum_url).call() {
                Ok(resp) => resp,
                Err(error) => {
                    if matches!(error, ureq::Error::RequireHttpsOnly(_)) {
                        return Err(MavenResolveErrorKind::InvalidRepository {
                            repository: repo.name.clone(),
                            url: checksum_url,
                            reason: format!(
                                "HTTPS-only policy rejected checksum redirect or URL: {error}"
                            ),
                        }
                        .into());
                    }
                    return Ok(ChecksumFetchOutcome::TransientFailure {
                        status: None,
                        detail: format!("failed to fetch {algorithm} checksum: {error}"),
                    });
                }
            };
            let status = response.status().as_u16();
            if status == 404 || status == 403 {
                continue;
            }
            if status != 200 {
                return Ok(ChecksumFetchOutcome::TransientFailure {
                    status: Some(status),
                    detail: format!("unexpected HTTP {status} fetching {algorithm} checksum"),
                });
            }
            let text = response
                .into_body()
                .into_with_config()
                .limit(MAX_CHECKSUM_BYTES)
                .read_to_string()
                .map_err(|error| MavenResolveErrorKind::CorruptArtifact {
                    library: library.clone(),
                    version: version.to_owned(),
                    kind,
                    source: checksum_url.clone(),
                    reason: format!("cannot read {algorithm} checksum response: {error}"),
                })?;
            let expected = parse_checksum_text(&text, algorithm).ok_or_else(|| {
                MavenResolveErrorKind::CorruptArtifact {
                    library: library.clone(),
                    version: version.to_owned(),
                    kind,
                    source: checksum_url.clone(),
                    reason: format!("malformed {algorithm} checksum file"),
                }
            })?;
            if expected != actual {
                return Err(MavenResolveErrorKind::CorruptArtifact {
                    library: library.clone(),
                    version: version.to_owned(),
                    kind,
                    source: artifact_url.to_owned(),
                    reason: format!(
                        "{algorithm} checksum mismatch: expected {expected}, got {actual}"
                    ),
                }
                .into());
            }
            return Ok(ChecksumFetchOutcome::Checked(Some(VerifiedChecksum {
                algorithm,
                digest: expected,
            })));
        }
        Ok(ChecksumFetchOutcome::Checked(None))
    }
}

#[cfg(not(target_arch = "wasm32"))]
enum ChecksumFetchOutcome {
    Checked(Option<VerifiedChecksum>),
    TransientFailure { status: Option<u16>, detail: String },
}

#[cfg(not(target_arch = "wasm32"))]
struct StagedDownload {
    temp_file: TempFileGuard,
    size: u64,
    sha256_hex: String,
    verified_checksum: Option<VerifiedChecksum>,
}

#[cfg(not(target_arch = "wasm32"))]
enum RepoFetchOutcome {
    Downloaded(StagedDownload),
    NotFound { status: u16, detail: String },
    TransientFailure { status: Option<u16>, detail: String },
}

// ---------------------------------------------------------------------------
// Cache & ~/.m2/repository validation

enum CacheLookup {
    Hit(Box<CachedArtifact>),
    Miss,
    Corrupt(String),
}

enum M2Lookup {
    Hit(Box<CachedArtifact>),
    Missing,
    Invalid(String),
}

fn try_read_cached_artifact(
    artifact_path: &Path,
    provenance_path: &Path,
    library: &LibraryName,
    version: &str,
    kind: MavenArtifactKind,
) -> CacheLookup {
    let artifact_meta = match fs::symlink_metadata(artifact_path) {
        Ok(meta) => Some(meta),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return CacheLookup::Corrupt(format!("cannot inspect cached file: {error}")),
    };
    let prov_meta = match fs::symlink_metadata(provenance_path) {
        Ok(meta) => Some(meta),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => {
            return CacheLookup::Corrupt(format!("cannot inspect provenance file: {error}"));
        }
    };

    match (artifact_meta, prov_meta) {
        (None, None) => return CacheLookup::Miss,
        (Some(_), None) => {
            return CacheLookup::Corrupt(
                "cached artifact is missing its .provenance integrity record".to_owned(),
            );
        }
        (None, Some(_)) => {
            return CacheLookup::Corrupt(
                "provenance record exists without its cached artifact file".to_owned(),
            );
        }
        (Some(a), Some(p)) => {
            if !a.is_file() {
                return CacheLookup::Corrupt(
                    "cached artifact path is not a regular file".to_owned(),
                );
            }
            if !p.is_file() {
                return CacheLookup::Corrupt(
                    "cached provenance path is not a regular file".to_owned(),
                );
            }
        }
    }

    let prov_text = match fs::read_to_string(provenance_path) {
        Ok(text) => text,
        Err(error) => {
            return CacheLookup::Corrupt(format!("cannot read provenance file: {error}"));
        }
    };
    let Some(provenance) = parse_provenance(&prov_text) else {
        return CacheLookup::Corrupt("malformed provenance record".to_owned());
    };
    if provenance.library != *library || provenance.version != version || provenance.kind != kind {
        return CacheLookup::Corrupt(format!(
            "provenance coordinate mismatch (expected {library}:{version}:{kind}, got {}:{}:{})",
            provenance.library, provenance.version, provenance.kind
        ));
    }

    let (actual_size, actual_sha256, _) = match hash_file(artifact_path) {
        Ok(hashes) => hashes,
        Err(error) => {
            return CacheLookup::Corrupt(format!("cannot read cached artifact: {error}"));
        }
    };
    if actual_size != provenance.size {
        return CacheLookup::Corrupt(format!(
            "cached artifact size mismatch: expected {} bytes, got {actual_size} bytes",
            provenance.size
        ));
    }
    if actual_sha256 != provenance.sha256 {
        return CacheLookup::Corrupt(format!(
            "cached artifact sha256 mismatch: expected {}, got {actual_sha256}",
            provenance.sha256
        ));
    }
    if let Err(reason) = validate_artifact_file_structure(artifact_path, kind) {
        return CacheLookup::Corrupt(reason);
    }

    let canonical_artifact =
        canonical_path::canonicalize(artifact_path).unwrap_or_else(|_| artifact_path.to_path_buf());
    let canonical_prov = canonical_path::canonicalize(provenance_path)
        .unwrap_or_else(|_| provenance_path.to_path_buf());

    CacheLookup::Hit(Box::new(CachedArtifact {
        path: canonical_artifact,
        provenance_path: Some(canonical_prov),
        provenance,
        cache_status: CacheStatus::CacheHit,
    }))
}

fn try_reuse_m2_artifact(
    m2_path: &Path,
    library: &LibraryName,
    version: &str,
    kind: MavenArtifactKind,
) -> M2Lookup {
    let meta = match fs::metadata(m2_path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return M2Lookup::Missing,
        Err(error) => return M2Lookup::Invalid(format!("cannot inspect file: {error}")),
    };
    if !meta.is_file() {
        return M2Lookup::Invalid("path is not a regular file".to_owned());
    }

    let (size, actual_sha256, actual_sha1) = match hash_file(m2_path) {
        Ok(hashes) => hashes,
        Err(error) => return M2Lookup::Invalid(format!("cannot read file: {error}")),
    };

    // Verify companion ~/.m2 checksum files if present (.sha256 then .sha1).
    let mut verified_checksum = None;
    for (algorithm, actual) in [
        (ChecksumAlgorithm::Sha256, actual_sha256.as_str()),
        (ChecksumAlgorithm::Sha1, actual_sha1.as_str()),
    ] {
        let mut checksum_os = m2_path.as_os_str().to_os_string();
        checksum_os.push(".");
        checksum_os.push(algorithm.extension());
        let checksum_path = PathBuf::from(checksum_os);
        match fs::read_to_string(&checksum_path) {
            Ok(text) => {
                let Some(expected) = parse_checksum_text(&text, algorithm) else {
                    return M2Lookup::Invalid(format!(
                        "malformed companion {algorithm} checksum file at {}",
                        checksum_path.display()
                    ));
                };
                if expected != actual {
                    return M2Lookup::Invalid(format!(
                        "{algorithm} checksum mismatch in ~/.m2: expected {expected}, got {actual}"
                    ));
                }
                verified_checksum = Some(VerifiedChecksum {
                    algorithm,
                    digest: expected,
                });
                break;
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => {
                return M2Lookup::Invalid(format!(
                    "cannot read companion {algorithm} checksum file: {error}"
                ));
            }
        }
    }

    if let Err(reason) = validate_artifact_file_structure(m2_path, kind) {
        return M2Lookup::Invalid(reason);
    }

    let canonical_m2 =
        canonical_path::canonicalize(m2_path).unwrap_or_else(|_| m2_path.to_path_buf());
    let provenance = ArtifactProvenance {
        library: library.clone(),
        version: version.to_owned(),
        kind,
        origin: ArtifactOrigin::LocalM2 {
            path: canonical_m2.clone(),
        },
        size,
        sha256: actual_sha256,
        verified_checksum,
    };

    M2Lookup::Hit(Box::new(CachedArtifact {
        path: canonical_m2,
        provenance_path: None,
        provenance,
        cache_status: CacheStatus::M2Hit,
    }))
}

fn hash_file(path: &Path) -> io::Result<(u64, String, String)> {
    let mut file = fs::File::open(path)?;
    let mut sha256 = Sha256::new();
    let mut sha1 = Sha1::new();
    let mut total = 0u64;
    let mut buf = [0u8; STREAM_BUFFER_SIZE];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        sha256.update(&buf[..n]);
        sha1.update(&buf[..n]);
    }
    Ok((
        total,
        sha256_hex(&sha256.finish()),
        sha1_hex(&sha1.finish()),
    ))
}

// ---------------------------------------------------------------------------
// Structural validation for POM XML and JAR (ZIP) archives

fn validate_artifact_file_structure(path: &Path, kind: MavenArtifactKind) -> Result<(), String> {
    match kind {
        MavenArtifactKind::Pom => validate_pom_file(path),
        MavenArtifactKind::Jar => validate_jar_file(path),
    }
}

fn validate_pom_file(path: &Path) -> Result<(), String> {
    let bytes = fs::read(path).map_err(|error| format!("cannot read POM file: {error}"))?;
    validate_pom_bytes(&bytes)
}

fn validate_pom_bytes(bytes: &[u8]) -> Result<(), String> {
    if bytes.is_empty() {
        return Err("POM file is empty".to_owned());
    }
    if bytes.contains(&0) {
        return Err("POM file contains NUL bytes".to_owned());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "POM file is not valid UTF-8".to_owned())?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    validate_pom_xml(text)
}

fn validate_pom_xml(text: &str) -> Result<(), String> {
    const MAX_XML_DEPTH: usize = 512;

    if let Some(ch) = text.chars().find(|&ch| !is_xml_char(ch)) {
        return Err(format!(
            "POM XML contains invalid character U+{:04X}",
            ch as u32
        ));
    }

    let mut scanner = XmlScanner::new(text);
    let has_doctype = scanner.parse_prolog()?;

    if scanner.is_eof() {
        return Err("POM XML has no root <project> element".to_owned());
    }
    if !scanner.starts_with("<")
        || scanner.starts_with("</")
        || scanner.starts_with("<!")
        || scanner.starts_with("<?")
    {
        return Err("unexpected content before POM XML root element".to_owned());
    }

    let (root_name, root_self_closing) = scanner.parse_start_tag(has_doctype)?;
    if root_name != "project" {
        return Err(format!(
            "POM XML root element must be <project>, found <{root_name}>"
        ));
    }

    let mut stack: Vec<&str> = Vec::new();
    if !root_self_closing {
        stack.push(root_name);
    }

    while !stack.is_empty() {
        if scanner.is_eof() {
            let unclosed = stack.last().copied().unwrap_or("project");
            return Err(format!(
                "POM XML is truncated: unclosed <{unclosed}> element"
            ));
        }
        if scanner.starts_with("</") {
            let close_name = scanner.parse_end_tag()?;
            let expected = stack.pop().expect("stack is non-empty");
            if close_name != expected {
                return Err(format!(
                    "malformed POM XML: mismatched closing tag </{close_name}> for open <{expected}>"
                ));
            }
        } else if scanner.starts_with("<!--") {
            scanner.parse_comment()?;
        } else if scanner.starts_with("<![CDATA[") {
            scanner.parse_cdata()?;
        } else if scanner.starts_with("<?") {
            scanner.parse_processing_instruction(false)?;
        } else if scanner.starts_with("<!") {
            return Err("unexpected XML declaration inside POM element".to_owned());
        } else if scanner.starts_with("<") {
            let (tag_name, self_closing) = scanner.parse_start_tag(has_doctype)?;
            if !self_closing {
                if stack.len() >= MAX_XML_DEPTH {
                    return Err("POM XML nesting depth exceeds limit".to_owned());
                }
                stack.push(tag_name);
            }
        } else {
            scanner.parse_char_data(has_doctype)?;
        }
    }

    scanner.parse_epilog()
}

struct XmlScanner<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> XmlScanner<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }

    fn starts_with(&self, prefix: &str) -> bool {
        self.bytes[self.pos..].starts_with(prefix.as_bytes())
    }

    fn peek_byte(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) -> bool {
        let start = self.pos;
        while let Some(b) = self.peek_byte() {
            if is_xml_space(b) {
                self.pos += 1;
            } else {
                break;
            }
        }
        self.pos > start
    }

    fn parse_prolog(&mut self) -> Result<bool, String> {
        if self.starts_with("<?xml")
            && self
                .bytes
                .get(self.pos + 5)
                .is_some_and(|&b| is_xml_space(b) || b == b'?')
        {
            self.parse_xml_decl()?;
        }

        let mut seen_doctype = false;
        loop {
            self.skip_ws();
            if self.starts_with("<!--") {
                self.parse_comment()?;
            } else if self.starts_with("<?") {
                self.parse_processing_instruction(false)?;
            } else if self.starts_with("<!DOCTYPE") {
                if seen_doctype {
                    return Err("duplicate <!DOCTYPE> declaration in POM XML".to_owned());
                }
                self.parse_doctype()?;
                seen_doctype = true;
            } else {
                return Ok(seen_doctype);
            }
        }
    }

    fn parse_epilog(&mut self) -> Result<(), String> {
        loop {
            self.skip_ws();
            if self.is_eof() {
                return Ok(());
            }
            if self.starts_with("<!--") {
                self.parse_comment()?;
            } else if self.starts_with("<?") {
                self.parse_processing_instruction(false)?;
            } else {
                return Err(
                    "unexpected trailing content after closing </project> element".to_owned(),
                );
            }
        }
    }

    fn parse_xml_decl(&mut self) -> Result<(), String> {
        self.pos += 5; // skip `<?xml`
        let mut saw_version = false;
        let mut seen_attrs: Vec<&str> = Vec::new();
        loop {
            let had_ws = self.skip_ws();
            if self.starts_with("?>") {
                self.pos += 2;
                if !saw_version {
                    return Err("XML declaration in POM is missing version attribute".to_owned());
                }
                return Ok(());
            }
            if self.is_eof() {
                return Err("unterminated XML declaration in POM".to_owned());
            }
            if !had_ws {
                return Err("malformed XML declaration in POM".to_owned());
            }
            let attr = self.parse_name()?;
            if seen_attrs.contains(&attr) {
                return Err(format!(
                    "duplicate attribute {attr:?} in POM XML declaration"
                ));
            }
            seen_attrs.push(attr);
            if attr == "version" {
                saw_version = true;
            }
            self.skip_ws();
            if self.peek_byte() != Some(b'=') {
                return Err(format!(
                    "malformed XML declaration in POM: expected '=' after {attr:?}"
                ));
            }
            self.pos += 1;
            self.skip_ws();
            let quote = match self.peek_byte() {
                Some(q @ (b'"' | b'\'')) => {
                    self.pos += 1;
                    q
                }
                _ => {
                    return Err(format!(
                        "malformed XML declaration in POM: expected quoted value for {attr:?}"
                    ));
                }
            };
            let val_start = self.pos;
            while let Some(b) = self.peek_byte() {
                if b == quote {
                    break;
                }
                if b == b'<' || b == b'>' {
                    return Err("malformed XML declaration value in POM".to_owned());
                }
                self.pos += 1;
            }
            if self.peek_byte() != Some(quote) {
                return Err("unterminated quoted value in POM XML declaration".to_owned());
            }
            if self.pos == val_start {
                return Err(format!("empty value for {attr:?} in POM XML declaration"));
            }
            self.pos += 1;
        }
    }

    fn parse_comment(&mut self) -> Result<(), String> {
        self.pos += 4; // skip `<!--`
        let Some(end) = self.rest().find("-->") else {
            return Err("unterminated XML comment in POM".to_owned());
        };
        let body = &self.rest()[..end];
        if body.contains("--") || body.ends_with('-') {
            return Err("malformed XML comment containing '--' in POM".to_owned());
        }
        self.pos += end + 3;
        Ok(())
    }

    fn parse_processing_instruction(&mut self, allow_xml_target: bool) -> Result<(), String> {
        self.pos += 2; // skip `<?`
        let target = self
            .parse_name()
            .map_err(|_| "malformed XML processing instruction target in POM".to_owned())?;
        if !allow_xml_target && target.eq_ignore_ascii_case("xml") {
            return Err("misplaced XML declaration in POM".to_owned());
        }
        if self.starts_with("?>") {
            self.pos += 2;
            return Ok(());
        }
        if !self.skip_ws() {
            return Err("malformed XML processing instruction in POM".to_owned());
        }
        let Some(end) = self.rest().find("?>") else {
            return Err("unterminated XML processing instruction in POM".to_owned());
        };
        self.pos += end + 2;
        Ok(())
    }

    fn parse_doctype(&mut self) -> Result<(), String> {
        self.pos += "<!DOCTYPE".len();
        if !self.skip_ws() {
            return Err("malformed <!DOCTYPE> declaration in POM XML".to_owned());
        }
        let _root = self
            .parse_name()
            .map_err(|_| "malformed <!DOCTYPE> root name in POM XML".to_owned())?;
        let mut in_subset = false;
        let mut quote: Option<u8> = None;
        while !self.is_eof() {
            if let Some(q) = quote {
                let b = self.bytes[self.pos];
                self.pos += 1;
                if b == q {
                    quote = None;
                }
                continue;
            }
            if self.starts_with("<!--") {
                self.parse_comment()?;
                continue;
            }
            match self.bytes[self.pos] {
                b'"' | b'\'' => {
                    quote = Some(self.bytes[self.pos]);
                    self.pos += 1;
                }
                b'[' if !in_subset => {
                    in_subset = true;
                    self.pos += 1;
                }
                b']' if in_subset => {
                    in_subset = false;
                    self.pos += 1;
                }
                b'>' if !in_subset => {
                    self.pos += 1;
                    return Ok(());
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        Err("unterminated <!DOCTYPE> declaration in POM XML".to_owned())
    }

    fn parse_cdata(&mut self) -> Result<(), String> {
        self.pos += "<![CDATA[".len();
        let Some(end) = self.rest().find("]]>") else {
            return Err("unterminated CDATA section in POM XML".to_owned());
        };
        self.pos += end + 3;
        Ok(())
    }

    fn parse_start_tag(&mut self, has_doctype: bool) -> Result<(&'a str, bool), String> {
        self.pos += 1; // skip `<`
        let tag_name = self.parse_name()?;
        let mut seen_attrs: Vec<&str> = Vec::new();
        loop {
            let had_ws = self.skip_ws();
            if self.starts_with("/>") {
                self.pos += 2;
                return Ok((tag_name, true));
            }
            if self.peek_byte() == Some(b'>') {
                self.pos += 1;
                return Ok((tag_name, false));
            }
            if self.is_eof() {
                return Err(format!(
                    "POM XML is truncated inside <{tag_name}> start tag"
                ));
            }
            if !had_ws {
                return Err(format!(
                    "malformed POM XML: expected whitespace before attribute in <{tag_name}>"
                ));
            }
            let attr_name = self.parse_name()?;
            if seen_attrs.contains(&attr_name) {
                return Err(format!(
                    "malformed POM XML: duplicate attribute {attr_name:?} on <{tag_name}>"
                ));
            }
            seen_attrs.push(attr_name);
            self.skip_ws();
            if self.peek_byte() != Some(b'=') {
                return Err(format!(
                    "malformed POM XML: expected '=' after attribute {attr_name:?} on <{tag_name}>"
                ));
            }
            self.pos += 1;
            self.skip_ws();
            let quote = match self.peek_byte() {
                Some(q @ (b'"' | b'\'')) => {
                    self.pos += 1;
                    q
                }
                _ => {
                    return Err(format!(
                        "malformed POM XML: expected quoted value for attribute {attr_name:?} on <{tag_name}>"
                    ));
                }
            };
            self.parse_attr_value(quote, has_doctype)?;
        }
    }

    fn parse_attr_value(&mut self, quote: u8, has_doctype: bool) -> Result<(), String> {
        while let Some(b) = self.peek_byte() {
            if b == quote {
                self.pos += 1;
                return Ok(());
            }
            if b == b'<' {
                return Err(
                    "malformed POM XML: '<' is not allowed inside attribute value".to_owned(),
                );
            }
            if b == b'&' {
                self.parse_reference(has_doctype)?;
            } else {
                self.pos += 1;
            }
        }
        Err("POM XML is truncated: unterminated attribute value".to_owned())
    }

    fn parse_end_tag(&mut self) -> Result<&'a str, String> {
        self.pos += 2; // skip `</`
        let tag_name = self.parse_name()?;
        self.skip_ws();
        if self.peek_byte() != Some(b'>') {
            return Err(format!(
                "malformed POM XML: expected '>' to close </{tag_name}>"
            ));
        }
        self.pos += 1;
        Ok(tag_name)
    }

    fn parse_char_data(&mut self, has_doctype: bool) -> Result<(), String> {
        while let Some(b) = self.peek_byte() {
            if b == b'<' {
                return Ok(());
            }
            if b == b'&' {
                self.parse_reference(has_doctype)?;
            } else if b == b']' && self.starts_with("]]>") {
                return Err("malformed POM XML: ']]>' is not allowed in character data".to_owned());
            } else {
                self.pos += 1;
            }
        }
        Ok(())
    }

    fn parse_reference(&mut self, has_doctype: bool) -> Result<(), String> {
        self.pos += 1; // skip `&`
        if self.peek_byte() == Some(b'#') {
            self.pos += 1;
            let (radix, start) = if self.peek_byte() == Some(b'x') {
                self.pos += 1;
                (16u32, self.pos)
            } else {
                (10u32, self.pos)
            };
            while let Some(b) = self.peek_byte() {
                if b == b';' {
                    break;
                }
                let valid_digit = if radix == 16 {
                    b.is_ascii_hexdigit()
                } else {
                    b.is_ascii_digit()
                };
                if !valid_digit {
                    return Err("malformed numeric character reference in POM XML".to_owned());
                }
                self.pos += 1;
            }
            if self.pos == start || self.peek_byte() != Some(b';') {
                return Err("malformed numeric character reference in POM XML".to_owned());
            }
            let digits = &self.text[start..self.pos];
            self.pos += 1; // skip `;`
            let code = u32::from_str_radix(digits, radix)
                .map_err(|_| "out-of-range character reference in POM XML".to_owned())?;
            let Some(ch) = char::from_u32(code) else {
                return Err("invalid Unicode character reference in POM XML".to_owned());
            };
            if !is_xml_char(ch) {
                return Err("forbidden XML character reference in POM XML".to_owned());
            }
            Ok(())
        } else {
            let name = self
                .parse_name()
                .map_err(|_| "malformed entity reference in POM XML".to_owned())?;
            if self.peek_byte() != Some(b';') {
                return Err(format!("unterminated entity reference &{name} in POM XML"));
            }
            self.pos += 1;
            if !has_doctype && !matches!(name, "amp" | "lt" | "gt" | "quot" | "apos") {
                return Err(format!(
                    "undeclared XML entity reference &{name}; in POM XML"
                ));
            }
            Ok(())
        }
    }

    fn parse_name(&mut self) -> Result<&'a str, String> {
        let start = self.pos;
        let mut chars = self.rest().chars();
        let Some(first) = chars.next() else {
            return Err("POM XML is truncated where an XML name was expected".to_owned());
        };
        if !is_xml_name_start_char(first) {
            return Err(format!("invalid XML name starting with {first:?} in POM"));
        }
        self.pos += first.len_utf8();
        for ch in chars {
            if is_xml_name_char(ch) {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
        Ok(&self.text[start..self.pos])
    }
}

fn is_xml_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

fn is_xml_char(ch: char) -> bool {
    matches!(ch, '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}')
}

fn is_xml_name_start_char(ch: char) -> bool {
    ch.is_ascii_alphabetic()
        || matches!(
            ch,
            '_' | ':'
                | '\u{C0}'..='\u{D6}'
                | '\u{D8}'..='\u{F6}'
                | '\u{F8}'..='\u{2FF}'
                | '\u{370}'..='\u{37D}'
                | '\u{37F}'..='\u{1FFF}'
                | '\u{200C}'..='\u{200D}'
                | '\u{2070}'..='\u{218F}'
                | '\u{2C00}'..='\u{2FEF}'
                | '\u{3001}'..='\u{D7FF}'
                | '\u{F900}'..='\u{FDCF}'
                | '\u{FDF0}'..='\u{FFFD}'
                | '\u{10000}'..='\u{EFFFF}'
        )
}

fn is_xml_name_char(ch: char) -> bool {
    is_xml_name_start_char(ch)
        || ch.is_ascii_digit()
        || matches!(
            ch,
            '-' | '.' | '\u{B7}' | '\u{0300}'..='\u{036F}' | '\u{203F}'..='\u{2040}'
        )
}

fn validate_jar_file(path: &Path) -> Result<(), String> {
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
    const FLAG_DATA_DESCRIPTOR: u16 = 0x0008;
    const METHOD_STORE: u16 = 0;
    const ENTRY_BATCH_SIZE: usize = 512;

    let mut file =
        fs::File::open(path).map_err(|error| format!("cannot open JAR file: {error}"))?;
    let file_len = file
        .metadata()
        .map_err(|error| format!("cannot stat JAR file: {error}"))?
        .len();
    if file_len < MIN_EOCD_LEN {
        return Err(format!(
            "JAR archive is too small ({file_len} bytes; minimum ZIP size is {MIN_EOCD_LEN} bytes)"
        ));
    }

    let mut lead = [0u8; 4];
    file.read_exact(&mut lead)
        .map_err(|error| format!("cannot read JAR header: {error}"))?;
    if lead != LOCAL_HEADER_SIG && lead != EOCD_SIG && lead != ZIP64_EOCD_SIG {
        return Err("JAR file does not start with a valid ZIP signature".to_owned());
    }

    let tail_len = file_len.min(MAX_EOCD_SEARCH) as usize;
    let tail_start = file_len - tail_len as u64;
    file.seek(SeekFrom::Start(tail_start))
        .map_err(|error| format!("cannot seek JAR trailer: {error}"))?;
    let mut tail = vec![0u8; tail_len];
    file.read_exact(&mut tail)
        .map_err(|error| format!("cannot read JAR trailer: {error}"))?;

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
        return Err(
            "JAR archive is missing a valid ZIP End of Central Directory record".to_owned(),
        );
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
            return Err("ZIP64 JAR archive is missing its ZIP64 EOCD locator".to_owned());
        }
        file.seek(SeekFrom::Start(eocd_offset - ZIP64_LOCATOR_LEN))
            .map_err(|error| format!("cannot seek ZIP64 locator: {error}"))?;
        file.read_exact(&mut locator_buf)
            .map_err(|error| format!("cannot read ZIP64 locator: {error}"))?;
        if locator_buf[0..4] != ZIP64_LOCATOR_SIG {
            return Err("ZIP64 JAR archive has an invalid ZIP64 EOCD locator".to_owned());
        }
        has_zip64_locator = true;
    } else if eocd_offset >= ZIP64_LOCATOR_LEN {
        let std_cd_end = (cd_offset_32 as u64).checked_add(cd_size_32 as u64);
        if std_cd_end.is_some_and(|end| end < eocd_offset) {
            file.seek(SeekFrom::Start(eocd_offset - ZIP64_LOCATOR_LEN))
                .map_err(|error| format!("cannot seek ZIP64 locator: {error}"))?;
            file.read_exact(&mut locator_buf)
                .map_err(|error| format!("cannot read ZIP64 locator: {error}"))?;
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
            return Err("multi-disk ZIP64 archives are not valid Maven JARs".to_owned());
        }
        let Some(min_z64_end) = zip64_eocd_offset.checked_add(MIN_ZIP64_EOCD_LEN) else {
            return Err("ZIP64 EOCD offset overflows".to_owned());
        };
        if min_z64_end > locator_offset {
            return Err("ZIP64 EOCD record extends past its ZIP64 EOCD locator".to_owned());
        }
        file.seek(SeekFrom::Start(zip64_eocd_offset))
            .map_err(|error| format!("cannot seek ZIP64 EOCD record: {error}"))?;
        let mut z64 = [0u8; MIN_ZIP64_EOCD_LEN as usize];
        file.read_exact(&mut z64)
            .map_err(|error| format!("cannot read ZIP64 EOCD record: {error}"))?;
        if z64[0..4] != ZIP64_EOCD_SIG {
            return Err("ZIP64 JAR archive has an invalid ZIP64 EOCD signature".to_owned());
        }
        let record_size = u64::from_le_bytes(z64[4..12].try_into().unwrap());
        if record_size < MIN_ZIP64_EOCD_LEN - 12 {
            return Err("ZIP64 EOCD record size is smaller than the fixed header".to_owned());
        }
        let Some(z64_end) = zip64_eocd_offset
            .checked_add(12)
            .and_then(|v| v.checked_add(record_size))
        else {
            return Err("ZIP64 EOCD record size overflows".to_owned());
        };
        if z64_end > locator_offset {
            return Err("ZIP64 EOCD record extends past its ZIP64 EOCD locator".to_owned());
        }
        let z64_disk = u32::from_le_bytes(z64[16..20].try_into().unwrap());
        let z64_cd_disk = u32::from_le_bytes(z64[20..24].try_into().unwrap());
        let z64_entries_on_disk = u64::from_le_bytes(z64[24..32].try_into().unwrap());
        let z64_total_entries = u64::from_le_bytes(z64[32..40].try_into().unwrap());
        let z64_cd_size = u64::from_le_bytes(z64[40..48].try_into().unwrap());
        let z64_cd_offset = u64::from_le_bytes(z64[48..56].try_into().unwrap());

        if z64_disk != 0 || z64_cd_disk != 0 {
            return Err("multi-disk ZIP64 archives are not valid Maven JARs".to_owned());
        }
        if z64_entries_on_disk != z64_total_entries {
            return Err("ZIP64 EOCD entry counts do not match".to_owned());
        }
        if (disk_num != u16::MAX && disk_num != 0) || (cd_disk != u16::MAX && cd_disk != 0) {
            return Err("multi-disk ZIP64 archives are not valid Maven JARs".to_owned());
        }
        if (entries_on_disk != u16::MAX && z64_entries_on_disk != entries_on_disk as u64)
            || (total_entries_16 != u16::MAX && z64_total_entries != total_entries_16 as u64)
            || (cd_size_32 != u32::MAX && z64_cd_size != cd_size_32 as u64)
            || (cd_offset_32 != u32::MAX && z64_cd_offset != cd_offset_32 as u64)
        {
            return Err("ZIP64 EOCD disagrees with standard ZIP EOCD fields".to_owned());
        }

        (
            z64_total_entries,
            z64_cd_size,
            z64_cd_offset,
            zip64_eocd_offset,
        )
    } else {
        if disk_num != 0 || cd_disk != 0 {
            return Err("multi-disk ZIP archives are not valid Maven JARs".to_owned());
        }
        if entries_on_disk != total_entries_16 {
            return Err("ZIP EOCD entry counts do not match".to_owned());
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
        .ok_or_else(|| "JAR central directory range overflows".to_owned())?;
    if cd_end > cd_limit {
        return Err("JAR central directory extends past End of Central Directory".to_owned());
    }
    if total_entries == 0 {
        if cd_size != 0 || cd_offset != 0 || cd_limit != 0 {
            return Err(
                "JAR declares zero entries with unexpected directory or prefix data".to_owned(),
            );
        }
        return Ok(());
    }
    let Some(min_cd_bytes) = total_entries.checked_mul(CENTRAL_HEADER_FIXED_LEN) else {
        return Err("JAR central directory entry count overflows".to_owned());
    };
    if cd_size < min_cd_bytes {
        return Err("JAR central directory is smaller than its declared entry count".to_owned());
    }

    struct CentralDirEntry {
        local_header_offset: u64,
        comp_size: u64,
        uncomp_size: u64,
        crc32: u32,
        method: u16,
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
            .map_err(|error| format!("cannot seek JAR central directory: {error}"))?;
        {
            let mut reader = BufReader::new(&mut file);
            for _ in 0..to_read {
                let Some(header_end) = cd_cursor.checked_add(CENTRAL_HEADER_FIXED_LEN) else {
                    return Err("JAR central directory offset overflows".to_owned());
                };
                if header_end > cd_end {
                    return Err(
                        "JAR central directory is truncated before all declared entries".to_owned(),
                    );
                }

                let mut hdr = [0u8; CENTRAL_HEADER_FIXED_LEN as usize];
                reader.read_exact(&mut hdr).map_err(|error| {
                    format!("cannot read JAR central directory header: {error}")
                })?;
                if hdr[0..4] != CENTRAL_HEADER_SIG {
                    return Err(
                        "JAR central directory entry does not start with a valid ZIP header"
                            .to_owned(),
                    );
                }

                let method = u16::from_le_bytes([hdr[10], hdr[11]]);
                let crc32 = u32::from_le_bytes([hdr[16], hdr[17], hdr[18], hdr[19]]);
                let comp_size_32 = u32::from_le_bytes([hdr[20], hdr[21], hdr[22], hdr[23]]);
                let uncomp_size_32 = u32::from_le_bytes([hdr[24], hdr[25], hdr[26], hdr[27]]);
                let name_len = u16::from_le_bytes([hdr[28], hdr[29]]);
                let extra_len = u16::from_le_bytes([hdr[30], hdr[31]]);
                let comment_len = u16::from_le_bytes([hdr[32], hdr[33]]);
                let disk_start_16 = u16::from_le_bytes([hdr[34], hdr[35]]);
                let local_offset_32 = u32::from_le_bytes([hdr[42], hdr[43], hdr[44], hdr[45]]);

                let record_len = CENTRAL_HEADER_FIXED_LEN
                    + name_len as u64
                    + extra_len as u64
                    + comment_len as u64;
                let Some(record_end) = cd_cursor.checked_add(record_len) else {
                    return Err("JAR central directory entry size overflows".to_owned());
                };
                if record_end > cd_end {
                    return Err(
                        "JAR central directory entry extends past central directory bounds"
                            .to_owned(),
                    );
                }

                let mut name = vec![0u8; name_len as usize];
                reader
                    .read_exact(&mut name)
                    .map_err(|error| format!("cannot read JAR entry filename: {error}"))?;

                extra_buf.resize(extra_len as usize, 0);
                reader
                    .read_exact(&mut extra_buf)
                    .map_err(|error| format!("cannot read JAR entry extra field: {error}"))?;

                if comment_len > 0 {
                    comment_buf.resize(comment_len as usize, 0);
                    reader
                        .read_exact(&mut comment_buf)
                        .map_err(|error| format!("cannot read JAR entry comment: {error}"))?;
                }

                let (uncomp_size, comp_size, local_header_offset, disk_start) =
                    resolve_central_zip64_fields(
                        &extra_buf,
                        uncomp_size_32,
                        comp_size_32,
                        local_offset_32,
                        disk_start_16,
                    )?;
                if disk_start != 0 {
                    return Err("multi-disk ZIP entry is not valid in a Maven JAR".to_owned());
                }
                if method == METHOD_STORE && comp_size != uncomp_size {
                    return Err(
                        "JAR stored entry has mismatched compressed and uncompressed sizes"
                            .to_owned(),
                    );
                }

                cd_cursor = record_end;
                entries_read += 1;
                batch.push(CentralDirEntry {
                    local_header_offset,
                    comp_size,
                    uncomp_size,
                    crc32,
                    method,
                    name,
                });
            }
        }

        // Validate every referenced local file header and compressed data range.
        for entry in &batch {
            let Some(local_fixed_end) = entry
                .local_header_offset
                .checked_add(LOCAL_HEADER_FIXED_LEN)
            else {
                return Err("JAR entry local header offset overflows".to_owned());
            };
            if local_fixed_end > cd_offset {
                return Err(
                    "JAR central directory entry points past local file data range".to_owned(),
                );
            }

            file.seek(SeekFrom::Start(entry.local_header_offset))
                .map_err(|error| format!("cannot seek JAR local file header: {error}"))?;
            let mut lhdr = [0u8; LOCAL_HEADER_FIXED_LEN as usize];
            file.read_exact(&mut lhdr)
                .map_err(|error| format!("cannot read JAR local file header: {error}"))?;
            if lhdr[0..4] != LOCAL_HEADER_SIG {
                return Err("JAR entry does not point to a valid ZIP local file header".to_owned());
            }

            let local_flags = u16::from_le_bytes([lhdr[6], lhdr[7]]);
            let local_method = u16::from_le_bytes([lhdr[8], lhdr[9]]);
            let local_crc32 = u32::from_le_bytes([lhdr[14], lhdr[15], lhdr[16], lhdr[17]]);
            let local_comp_32 = u32::from_le_bytes([lhdr[18], lhdr[19], lhdr[20], lhdr[21]]);
            let local_uncomp_32 = u32::from_le_bytes([lhdr[22], lhdr[23], lhdr[24], lhdr[25]]);
            let local_name_len = u16::from_le_bytes([lhdr[26], lhdr[27]]);
            let local_extra_len = u16::from_le_bytes([lhdr[28], lhdr[29]]);

            if local_method != entry.method {
                return Err(
                    "JAR local file header compression method disagrees with central directory"
                        .to_owned(),
                );
            }
            if local_name_len as usize != entry.name.len() {
                return Err(
                    "JAR local file header filename length disagrees with central directory"
                        .to_owned(),
                );
            }

            let Some(local_header_end) = local_fixed_end
                .checked_add(local_name_len as u64)
                .and_then(|v| v.checked_add(local_extra_len as u64))
            else {
                return Err("JAR local file header range overflows".to_owned());
            };
            if local_header_end > cd_offset {
                return Err("JAR local file header extends past local file data range".to_owned());
            }

            let Some(data_end) = local_header_end.checked_add(entry.comp_size) else {
                return Err("JAR entry compressed data range overflows".to_owned());
            };
            if data_end > cd_offset {
                return Err(
                    "JAR entry compressed data extends past local file data range".to_owned(),
                );
            }

            local_name_buf.resize(local_name_len as usize, 0);
            file.read_exact(&mut local_name_buf)
                .map_err(|error| format!("cannot read JAR local header filename: {error}"))?;
            if local_name_buf != entry.name {
                return Err(
                    "JAR local file header filename disagrees with central directory".to_owned(),
                );
            }

            local_extra_buf.resize(local_extra_len as usize, 0);
            if local_extra_len > 0 {
                file.read_exact(&mut local_extra_buf).map_err(|error| {
                    format!("cannot read JAR local header extra field: {error}")
                })?;
            }

            if local_flags & FLAG_DATA_DESCRIPTOR != 0 {
                validate_zip_extra_framing(&local_extra_buf)?;
                let min_dd_len =
                    if entry.comp_size >= u32::MAX as u64 || entry.uncomp_size >= u32::MAX as u64 {
                        20u64
                    } else {
                        12u64
                    };
                let Some(dd_end) = data_end.checked_add(min_dd_len) else {
                    return Err("JAR entry data descriptor range overflows".to_owned());
                };
                if dd_end > cd_offset {
                    return Err(
                        "JAR entry data descriptor extends past local file data range".to_owned(),
                    );
                }
            } else {
                if local_crc32 != entry.crc32 {
                    return Err(
                        "JAR local file header CRC-32 disagrees with central directory".to_owned(),
                    );
                }
                let (local_uncomp, local_comp) =
                    resolve_local_zip64_sizes(&local_extra_buf, local_uncomp_32, local_comp_32)?;
                if local_comp != entry.comp_size || local_uncomp != entry.uncomp_size {
                    return Err(
                        "JAR local file header size disagrees with central directory".to_owned(),
                    );
                }
            }
        }
    }

    if cd_cursor != cd_end {
        return Err(
            "JAR central directory has trailing unparsed bytes after declared entries".to_owned(),
        );
    }

    Ok(())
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

fn resolve_central_zip64_fields(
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

fn resolve_local_zip64_sizes(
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
// Checksum parsing and pure-Rust SHA-1 (FIPS 180-4)

fn parse_checksum_text(text: &str, algorithm: ChecksumAlgorithm) -> Option<String> {
    if text.contains('\0') {
        return None;
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    // Support OpenSSL format: `SHA1(file)= <hex>` / `SHA256(file)= <hex>`.
    let candidate = if let Some((_, rhs)) = trimmed.split_once(")=") {
        rhs.split_whitespace().next()?
    } else {
        trimmed.split_whitespace().next()?
    };
    if candidate.len() != algorithm.hex_len()
        || !candidate.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return None;
    }
    Some(candidate.to_ascii_lowercase())
}

/// Streaming SHA-1 (FIPS 180-4) used exclusively to verify companion `.sha1`
/// checksum files served by Maven Central and Clojars.
struct Sha1 {
    state: [u32; 5],
    block: [u8; 64],
    filled: usize,
    length: u64,
}

impl Sha1 {
    fn new() -> Self {
        Self {
            state: [
                0x6745_2301,
                0xefcd_ab89,
                0x98ba_dcfe,
                0x1032_5476,
                0xc3d2_e1f0,
            ],
            block: [0; 64],
            filled: 0,
            length: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.length = self.length.wrapping_add(data.len() as u64);
        if self.filled > 0 {
            let take = (64 - self.filled).min(data.len());
            self.block[self.filled..self.filled + take].copy_from_slice(&data[..take]);
            self.filled += take;
            data = &data[take..];
            if self.filled < 64 {
                return;
            }
            let block = self.block;
            sha1_compress(&mut self.state, &block);
            self.filled = 0;
        }
        let (blocks, rest) = data.as_chunks::<64>();
        for block in blocks {
            sha1_compress(&mut self.state, block);
        }
        self.block[..rest.len()].copy_from_slice(rest);
        self.filled = rest.len();
    }

    fn finish(mut self) -> [u8; 20] {
        let bits = self.length.wrapping_mul(8);
        self.block[self.filled] = 0x80;
        self.filled += 1;
        if self.filled > 56 {
            self.block[self.filled..64].fill(0);
            let block = self.block;
            sha1_compress(&mut self.state, &block);
            self.filled = 0;
        }
        self.block[self.filled..56].fill(0);
        self.block[56..64].copy_from_slice(&bits.to_be_bytes());
        let block = self.block;
        sha1_compress(&mut self.state, &block);
        let mut digest = [0u8; 20];
        for (out, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(self.state) {
            *out = word.to_be_bytes();
        }
        digest
    }
}

fn sha1_compress(state: &mut [u32; 5], block: &[u8; 64]) {
    let mut w = [0u32; 80];
    for (i, chunk) in block.as_chunks::<4>().0.iter().enumerate() {
        w[i] = u32::from_be_bytes(*chunk);
    }
    for i in 16..80 {
        w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
    }

    let [mut a, mut b, mut c, mut d, mut e] = *state;
    for (i, &wi) in w.iter().enumerate() {
        let (f, k) = match i {
            0..=19 => ((b & c) | ((!b) & d), 0x5a82_7999u32),
            20..=39 => (b ^ c ^ d, 0x6ed9_eba1u32),
            40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc_u32),
            _ => (b ^ c ^ d, 0xca62_c1d6u32),
        };
        let temp = a
            .rotate_left(5)
            .wrapping_add(f)
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(wi);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = temp;
    }

    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
}

fn sha1_hex(digest: &[u8; 20]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = [0u8; 40];
    for (at, &byte) in digest.iter().enumerate() {
        out[at * 2] = DIGITS[(byte >> 4) as usize];
        out[at * 2 + 1] = DIGITS[(byte & 0x0f) as usize];
    }
    String::from_utf8(out.to_vec()).expect("hex digits are ASCII")
}

// ---------------------------------------------------------------------------
// Provenance serialization

#[cfg(any(not(target_arch = "wasm32"), test))]
fn format_provenance(prov: &ArtifactProvenance) -> String {
    let mut out = String::new();
    out.push_str(PROVENANCE_HEADER);
    out.push('\n');
    out.push_str("library=");
    out.push_str(&prov.library.to_string());
    out.push('\n');
    out.push_str("version=");
    out.push_str(&prov.version);
    out.push('\n');
    out.push_str("kind=");
    out.push_str(prov.kind.extension());
    out.push('\n');
    match &prov.origin {
        ArtifactOrigin::Remote { repository, url } => {
            out.push_str("origin=remote\n");
            out.push_str("repository=");
            out.push_str(repository);
            out.push('\n');
            out.push_str("url=");
            out.push_str(url);
            out.push('\n');
        }
        ArtifactOrigin::LocalM2 { path } => {
            out.push_str("origin=m2\n");
            out.push_str("m2_path=");
            out.push_str(&path.to_string_lossy());
            out.push('\n');
        }
    }
    out.push_str(&format!("size={}\n", prov.size));
    out.push_str("sha256=");
    out.push_str(&prov.sha256);
    out.push('\n');
    match &prov.verified_checksum {
        Some(checksum) => {
            out.push_str(&format!(
                "checksum={}:{}\n",
                checksum.algorithm, checksum.digest
            ));
        }
        None => out.push_str("checksum=none\n"),
    }
    out
}

fn parse_provenance(text: &str) -> Option<ArtifactProvenance> {
    let mut lines = text.lines();
    if lines.next()? != PROVENANCE_HEADER {
        return None;
    }
    let library = LibraryName::parse(lines.next()?.strip_prefix("library=")?)?;
    let version = lines.next()?.strip_prefix("version=")?.to_owned();
    let kind = MavenArtifactKind::from_label(lines.next()?.strip_prefix("kind=")?)?;
    let origin_kind = lines.next()?.strip_prefix("origin=")?;
    let origin = match origin_kind {
        "remote" => {
            let repository = lines.next()?.strip_prefix("repository=")?.to_owned();
            let url = lines.next()?.strip_prefix("url=")?.to_owned();
            if repository.is_empty() || !url.starts_with("https://") {
                return None;
            }
            ArtifactOrigin::Remote { repository, url }
        }
        "m2" => {
            let path = lines.next()?.strip_prefix("m2_path=")?;
            if path.is_empty() {
                return None;
            }
            ArtifactOrigin::LocalM2 {
                path: PathBuf::from(path),
            }
        }
        _ => return None,
    };
    let size: u64 = lines.next()?.strip_prefix("size=")?.parse().ok()?;
    let sha256 = lines.next()?.strip_prefix("sha256=")?.to_owned();
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let checksum_raw = lines.next()?.strip_prefix("checksum=")?;
    let verified_checksum = if checksum_raw == "none" {
        None
    } else {
        let (alg_str, digest) = checksum_raw.split_once(':')?;
        let algorithm = ChecksumAlgorithm::from_label(alg_str)?;
        if digest.len() != algorithm.hex_len() || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        Some(VerifiedChecksum {
            algorithm,
            digest: digest.to_ascii_lowercase(),
        })
    };
    if lines.next().is_some() {
        return None;
    }
    Some(ArtifactProvenance {
        library,
        version,
        kind,
        origin,
        size,
        sha256: sha256.to_ascii_lowercase(),
        verified_checksum,
    })
}

fn default_cache_dir_from(
    deps_cache: Option<OsString>,
    platform_cache: Option<OsString>,
    home: Option<OsString>,
    temp_dir: PathBuf,
) -> PathBuf {
    if let Some(root) = deps_cache.filter(|v| !v.is_empty()) {
        return PathBuf::from(root).join("maven");
    }
    if let Some(cache) = platform_cache.filter(|v| !v.is_empty()) {
        return PathBuf::from(cache)
            .join("light-cljs")
            .join("deps")
            .join("maven");
    }
    if let Some(home) = home.filter(|v| !v.is_empty()) {
        return PathBuf::from(home)
            .join(".cache")
            .join("light-cljs")
            .join("deps")
            .join("maven");
    }
    temp_dir.join("light-cljs-deps-cache").join("maven")
}

fn default_m2_repo_dir_from(
    override_env: Option<OsString>,
    home: Option<OsString>,
) -> Option<PathBuf> {
    if let Some(override_dir) = override_env {
        return if override_dir.is_empty() {
            None
        } else {
            Some(PathBuf::from(override_dir))
        };
    }
    home.filter(|v| !v.is_empty())
        .map(|home| PathBuf::from(home).join(".m2").join("repository"))
}

// ---------------------------------------------------------------------------
// Path helpers, locking, and atomic publishing

fn join_slash_relative(base: &Path, relative: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for segment in relative.split('/') {
        if !segment.is_empty() {
            out.push(segment);
        }
    }
    out
}

fn artifact_lock_key(relative_path: &str) -> String {
    let mut fp = Fingerprint::new("light-cljs.maven.artifact.v1");
    fp.text(relative_path);
    sha256_hex(&fp.finish())
}

struct ArtifactLockGuard {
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
struct TempFileGuard {
    path: Option<PathBuf>,
}

#[cfg(not(target_arch = "wasm32"))]
impl TempFileGuard {
    fn create_empty(parent: &Path, key: &str) -> Result<(Self, fs::File), MavenResolveError> {
        let pid = std::process::id();
        loop {
            let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".tmp-{key}-{pid}-{seq}"));
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => {
                    return Ok((Self { path: Some(path) }, file));
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(MavenResolveErrorKind::Io {
                        path,
                        message: format!("cannot create temporary Maven cache file: {error}"),
                    }
                    .into());
                }
            }
        }
    }

    fn create_with_bytes(
        parent: &Path,
        key: &str,
        bytes: &[u8],
    ) -> Result<Self, MavenResolveError> {
        let (guard, mut file) = Self::create_empty(parent, key)?;
        file.write_all(bytes)
            .and_then(|()| file.flush())
            .map_err(|error| MavenResolveErrorKind::Io {
                path: guard.path().to_path_buf(),
                message: format!("cannot write temporary Maven cache file: {error}"),
            })?;
        Ok(guard)
    }

    fn path(&self) -> &Path {
        self.path.as_deref().expect("temp file still armed")
    }

    fn assert_armed(&self) {
        debug_assert!(self.path.is_some());
    }

    fn disarm(mut self) {
        self.path = None;
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = fs::remove_file(&path);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn publish_atomic_temp(temp: TempFileGuard, target: &Path) -> Result<(), MavenResolveError> {
    match fs::rename(temp.path(), target) {
        Ok(()) => {
            temp.disarm();
            Ok(())
        }
        Err(error) => {
            // On Windows, renaming over an existing target may fail until the
            // old corrupted file is removed.
            if target.exists() {
                let _ = fs::remove_file(target);
                if fs::rename(temp.path(), target).is_ok() {
                    temp.disarm();
                    return Ok(());
                }
            }
            Err(MavenResolveErrorKind::Io {
                path: target.to_path_buf(),
                message: format!("cannot atomically publish Maven cache file: {error}"),
            }
            .into())
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_atomic_file(
    parent: &Path,
    target: &Path,
    key: &str,
    bytes: &[u8],
) -> Result<(), MavenResolveError> {
    let temp = TempFileGuard::create_with_bytes(parent, key, bytes)?;
    publish_atomic_temp(temp, target)
}

#[cfg(not(target_arch = "wasm32"))]
fn cleanup_stale_temps(dir: &Path, filename: &str) {
    let artifact_prefix = format!(".tmp-{filename}-");
    let prov_prefix = format!(".tmp-{filename}{PROVENANCE_SUFFIX}-");
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with(&artifact_prefix) || name_str.starts_with(&prov_prefix) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

// ---------------------------------------------------------------------------
// Unit tests for pure helpers

#[cfg(test)]
mod tests {
    use super::*;

    fn lib(name: &str) -> LibraryName {
        LibraryName::parse(name).expect("valid library name")
    }

    #[test]
    fn sha1_matches_nist_vectors() {
        let cases = [
            ("", "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
            ("abc", "a9993e364706816aba3e25717850c26c9cd0d89d"),
            (
                "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
                "84983e441c3bd26ebaae4aa1f95129e5e54670f1",
            ),
        ];
        for (input, expected) in cases {
            let mut h = Sha1::new();
            h.update(input.as_bytes());
            assert_eq!(sha1_hex(&h.finish()), expected);
        }
    }

    #[test]
    fn maps_maven_coordinates_to_pom_and_jar_paths() {
        assert_eq!(
            maven_pom_relative_path(&lib("org.clojure/clojurescript"), "1.12.134").unwrap(),
            "org/clojure/clojurescript/1.12.134/clojurescript-1.12.134.pom"
        );
        assert_eq!(
            maven_jar_relative_path(&lib("org.clojure/clojurescript"), "1.12.134").unwrap(),
            "org/clojure/clojurescript/1.12.134/clojurescript-1.12.134.jar"
        );
        assert_eq!(
            maven_jar_relative_path(&lib("reagent/reagent"), "1.2.0").unwrap(),
            "reagent/reagent/1.2.0/reagent-1.2.0.jar"
        );
        assert_eq!(
            maven_pom_relative_path(&lib("org.clojure/tools.reader"), "1.4.2").unwrap(),
            "org/clojure/tools.reader/1.4.2/tools.reader-1.4.2.pom"
        );
    }

    #[test]
    fn parses_checksum_formats_and_rejects_garbage() {
        let sha1 = "a9993e364706816aba3e25717850c26c9cd0d89d";
        assert_eq!(
            parse_checksum_text(&format!("{sha1}\n"), ChecksumAlgorithm::Sha1).as_deref(),
            Some(sha1)
        );
        assert_eq!(
            parse_checksum_text(
                &format!("{}  demo-1.0.0.jar\n", sha1.to_ascii_uppercase()),
                ChecksumAlgorithm::Sha1
            )
            .as_deref(),
            Some(sha1)
        );
        assert_eq!(
            parse_checksum_text(
                &format!("SHA1(demo-1.0.0.jar)= {sha1}\n"),
                ChecksumAlgorithm::Sha1
            )
            .as_deref(),
            Some(sha1)
        );
        assert!(
            parse_checksum_text("<html>not a checksum</html>", ChecksumAlgorithm::Sha1).is_none()
        );
        assert!(parse_checksum_text("deadbeef", ChecksumAlgorithm::Sha1).is_none());
    }

    #[test]
    fn pom_structural_validation_accepts_valid_and_rejects_corrupt() {
        assert!(
            validate_pom_bytes(
                b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- header -->\n<project xmlns=\"http://maven.apache.org/POM/4.0.0\"></project>\n"
            )
            .is_ok()
        );
        assert!(validate_pom_bytes(b"\xEF\xBB\xBF<project/>").is_ok());
        assert!(
            validate_pom_bytes(
                b"<?xml version='1.0'?><!DOCTYPE project><project><name>A &amp; B &#x2603;</name><desc><![CDATA[<a>&]]></desc></project><!-- end -->"
            )
            .is_ok()
        );
        assert!(validate_pom_bytes(b"").is_err());
        assert!(validate_pom_bytes(b"<html><body>404</body></html>").is_err());
        assert!(validate_pom_bytes(b"<project><artifactId>truncated").is_err());
        assert!(validate_pom_bytes(b"<project>\0</project>").is_err());
        assert!(validate_pom_bytes(b"<project><dependencies></project>").is_err());
        assert!(validate_pom_bytes(b"<project></project><extra/>").is_err());
        assert!(validate_pom_bytes(b"<project a=\"1\" a=\"2\"/>").is_err());
        assert!(validate_pom_bytes(b"<project a=\"1\"b=\"2\"/>").is_err());
        assert!(validate_pom_bytes(b"<project><!-- bad -- comment --></project>").is_err());
        assert!(validate_pom_bytes(b"<project>bad ]]></project>").is_err());
        assert!(validate_pom_bytes(b"<project>&bogus;</project>").is_err());
        assert!(validate_pom_bytes(b"<project>&#0;</project>").is_err());
    }

    #[test]
    fn zip64_extra_field_helpers_validate_sentinels_and_truncation() {
        let mut z64_extra = Vec::new();
        z64_extra.extend_from_slice(&0x0001u16.to_le_bytes());
        z64_extra.extend_from_slice(&24u16.to_le_bytes());
        z64_extra.extend_from_slice(&123u64.to_le_bytes());
        z64_extra.extend_from_slice(&45u64.to_le_bytes());
        z64_extra.extend_from_slice(&6789u64.to_le_bytes());

        assert_eq!(
            resolve_central_zip64_fields(&z64_extra, u32::MAX, u32::MAX, u32::MAX, 0).unwrap(),
            (123, 45, 6789, 0)
        );
        // Missing ZIP64 extra field when sentinel is present must fail.
        assert!(resolve_central_zip64_fields(&[], u32::MAX, 10, 0, 0).is_err());
        // Truncated ZIP64 extra field must fail.
        assert!(
            resolve_central_zip64_fields(&z64_extra[..20], u32::MAX, u32::MAX, u32::MAX, 0)
                .is_err()
        );
        // Local ZIP64 size resolution accepts 16-byte pair and rejects missing/truncated extra.
        let mut local_extra = Vec::new();
        local_extra.extend_from_slice(&0x0001u16.to_le_bytes());
        local_extra.extend_from_slice(&16u16.to_le_bytes());
        local_extra.extend_from_slice(&123u64.to_le_bytes());
        local_extra.extend_from_slice(&45u64.to_le_bytes());
        assert_eq!(
            resolve_local_zip64_sizes(&local_extra, u32::MAX, u32::MAX).unwrap(),
            (123, 45)
        );
        assert!(resolve_local_zip64_sizes(&[], u32::MAX, u32::MAX).is_err());
        assert!(resolve_local_zip64_sizes(&local_extra[..12], u32::MAX, u32::MAX).is_err());
    }

    #[test]
    fn provenance_round_trips_remote_and_m2() {
        let prov = ArtifactProvenance {
            library: lib("reagent/reagent"),
            version: "1.2.0".to_owned(),
            kind: MavenArtifactKind::Jar,
            origin: ArtifactOrigin::Remote {
                repository: "clojars".to_owned(),
                url: "https://repo.clojars.org/reagent/reagent/1.2.0/reagent-1.2.0.jar".to_owned(),
            },
            size: 4096,
            sha256: "0".repeat(64),
            verified_checksum: Some(VerifiedChecksum {
                algorithm: ChecksumAlgorithm::Sha1,
                digest: "a".repeat(40),
            }),
        };
        let encoded = format_provenance(&prov);
        assert_eq!(parse_provenance(&encoded), Some(prov));
    }

    #[test]
    fn resolves_default_cache_and_m2_paths_from_env_overrides() {
        assert_eq!(
            default_cache_dir_from(
                Some(OsString::from("/isolated/deps")),
                Some(OsString::from("/xdg")),
                Some(OsString::from("/home/user")),
                PathBuf::from("/tmp"),
            ),
            PathBuf::from("/isolated/deps/maven")
        );
        assert_eq!(
            default_cache_dir_from(
                None,
                Some(OsString::from("/xdg")),
                Some(OsString::from("/home/user")),
                PathBuf::from("/tmp"),
            ),
            PathBuf::from("/xdg/light-cljs/deps/maven")
        );
        assert_eq!(
            default_cache_dir_from(
                Some(OsString::new()),
                None,
                Some(OsString::from("/home/user")),
                PathBuf::from("/tmp"),
            ),
            PathBuf::from("/home/user/.cache/light-cljs/deps/maven")
        );
        assert_eq!(
            default_m2_repo_dir_from(None, Some(OsString::from("/home/user"))),
            Some(PathBuf::from("/home/user/.m2/repository"))
        );
        assert_eq!(
            default_m2_repo_dir_from(
                Some(OsString::from("/custom/m2")),
                Some(OsString::from("/home/user")),
            ),
            Some(PathBuf::from("/custom/m2"))
        );
        assert_eq!(
            default_m2_repo_dir_from(Some(OsString::new()), Some(OsString::from("/home/user"))),
            None
        );
    }
}
