//! Opt-in source dependency activation, graph-backed local, pinned Git, and
//! Maven JAR resolution, and deterministic source-root merging shared across
//! CLI commands.
//!
//! Dependency resolution never activates implicitly just because a `deps.edn`
//! file is present. Callers combine project configuration (`:deps true` or
//! `:deps {:aliases [...]}` in `light-cljs.edn`, including `LIGHT_CLJS` and
//! `--config-merge` overlays) with CLI flags (`--deps`, `--deps-file PATH`,
//! `--deps-alias ALIAS`, `--no-deps`) through [`select_activation`] and merge
//! project and resolved roots through [`resolve_and_merge_roots`].

use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fmt, io,
    path::{Component, Path, PathBuf},
};

use crate::{
    canonical_path,
    dependency_graph::{
        self, CoordinateMetadata, DependencyStep, GraphResolveError, GraphResolveErrorKind,
        MetadataProvider, ResolvedCoordinate, ResolvedGraph, RootSpec, SelectionReason,
        SkippedPlatformEdge, edges_from_manifest, overrides_from_manifest,
    },
    git_resolver::{
        GitResolveError, GitResolveErrorKind, GitResolver, check_confined_relative_candidate,
        resolve_confined_manifest_source_roots,
    },
    jar_extractor::JarExtractError,
    library_manifest::{
        DEFAULT_SOURCE_PATH, FILE_NAME, LibraryManifest, LibraryName, ManifestError,
        parse_alias_name,
    },
    local_resolver::{
        LibraryOwner, LocalResolveError, LocalResolveErrorKind, PathDeclaration,
        canonicalize_manifest_path, resolve_manifest_source_roots,
        resolve_manifest_source_roots_with_aliases,
    },
    maven_pom::{PomError, PomPackaging, PomResolver},
    maven_resolver::{MavenResolveError, MavenResolver},
    resolution_cache::{self, CacheSlotKey, FileStampCheck, ValidationInputs},
    sha256,
};

/// Dependency activation and root alias configuration from `light-cljs.edn`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DepsConfig {
    pub enabled: bool,
    pub aliases: Vec<String>,
}

impl DepsConfig {
    pub fn disabled() -> Self {
        Self::default()
    }

    pub fn enabled() -> Self {
        Self {
            enabled: true,
            aliases: Vec::new(),
        }
    }

    pub fn with_aliases<I, S>(aliases: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            enabled: true,
            aliases: aliases.into_iter().map(Into::into).collect(),
        }
    }
}

/// CLI manifest source selection (`--deps`, `--deps-file PATH`, `--no-deps`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum DepsSourceFlag {
    /// No manifest source flag was given; defer to project config (or off when none).
    #[default]
    Unset,
    /// `--deps`: resolve `deps.edn` relative to the active base directory.
    Enabled,
    /// `--deps-file PATH`: resolve `PATH` relative to the active base directory.
    File(PathBuf),
    /// `--no-deps`: explicitly disable dependency resolution, overriding config `:deps`.
    Disabled,
}

/// CLI dependency-resolution flags shared across commands (`--deps`,
/// `--deps-file PATH`, `--deps-alias ALIAS`, `--no-deps`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DepsFlag {
    pub source: DepsSourceFlag,
    pub aliases: Vec<String>,
}

impl DepsFlag {
    pub fn unset() -> Self {
        Self::default()
    }

    pub fn enabled() -> Self {
        Self {
            source: DepsSourceFlag::Enabled,
            aliases: Vec::new(),
        }
    }

    pub fn disabled() -> Self {
        Self {
            source: DepsSourceFlag::Disabled,
            aliases: Vec::new(),
        }
    }

    pub fn file(path: impl Into<PathBuf>) -> Self {
        Self {
            source: DepsSourceFlag::File(path.into()),
            aliases: Vec::new(),
        }
    }

    pub fn with_alias(mut self, alias: impl Into<String>) -> Self {
        let alias = alias.into();
        if !self.aliases.contains(&alias) {
            self.aliases.push(alias);
        }
        self
    }

    /// Consume `flag` (and its value when `--deps-file` or `--deps-alias`) if
    /// it belongs to the dependency activation flag family.
    pub fn accept(
        &mut self,
        flag: &str,
        args: &mut impl Iterator<Item = OsString>,
    ) -> Result<bool, String> {
        match flag {
            "--deps" => match self.source {
                DepsSourceFlag::Disabled => {
                    return Err("--deps and --no-deps exclude each other".into());
                }
                DepsSourceFlag::File(_) => {
                    return Err("--deps and --deps-file exclude each other".into());
                }
                DepsSourceFlag::Unset | DepsSourceFlag::Enabled => {
                    self.source = DepsSourceFlag::Enabled;
                }
            },
            "--no-deps" => match self.source {
                DepsSourceFlag::Enabled => {
                    return Err("--deps and --no-deps exclude each other".into());
                }
                DepsSourceFlag::File(_) => {
                    return Err("--deps-file and --no-deps exclude each other".into());
                }
                DepsSourceFlag::Unset | DepsSourceFlag::Disabled => {
                    if !self.aliases.is_empty() {
                        return Err("--deps-alias and --no-deps exclude each other".into());
                    }
                    self.source = DepsSourceFlag::Disabled;
                }
            },
            "--deps-file" => match self.source {
                DepsSourceFlag::Disabled => {
                    return Err("--deps-file and --no-deps exclude each other".into());
                }
                DepsSourceFlag::Enabled => {
                    return Err("--deps and --deps-file exclude each other".into());
                }
                DepsSourceFlag::File(_) => return Err("--deps-file may only be given once".into()),
                DepsSourceFlag::Unset => {
                    let value = args
                        .next()
                        .ok_or_else(|| "--deps-file requires a path".to_owned())?;
                    if value.is_empty() {
                        return Err("--deps-file requires a nonempty path".into());
                    }
                    self.source = DepsSourceFlag::File(PathBuf::from(value));
                }
            },
            "--deps-alias" => {
                if matches!(self.source, DepsSourceFlag::Disabled) {
                    return Err("--deps-alias and --no-deps exclude each other".into());
                }
                let value = args
                    .next()
                    .ok_or_else(|| "--deps-alias requires an alias name".to_owned())?;
                let raw = value
                    .into_string()
                    .map_err(|_| "--deps-alias must be valid UTF-8".to_owned())?;
                let alias = parse_alias_name(&raw).map_err(|err| format!("--deps-alias: {err}"))?;
                if !self.aliases.contains(&alias) {
                    self.aliases.push(alias);
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Whether the user explicitly requested dependency resolution on the CLI
    /// (`--deps`, `--deps-file`, or `--deps-alias`).
    pub fn is_enabled_explicitly(&self) -> bool {
        matches!(
            self.source,
            DepsSourceFlag::Enabled | DepsSourceFlag::File(_)
        ) || !self.aliases.is_empty()
    }

    /// Whether the user explicitly disabled dependency resolution on the CLI.
    pub fn is_disabled(&self) -> bool {
        matches!(self.source, DepsSourceFlag::Disabled)
    }

    /// Whether any CLI dependency flag was supplied.
    pub fn is_set(&self) -> bool {
        !matches!(self.source, DepsSourceFlag::Unset) || !self.aliases.is_empty()
    }

    /// Explicitly selected CLI root aliases in deterministic order (without leading `:`).
    pub fn aliases(&self) -> &[String] {
        &self.aliases
    }
}

/// Effective dependency resolution activation after applying precedence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Activation {
    /// Dependency resolution is inactive; no `deps.edn` will be read.
    Off,
    /// Dependency resolution is active and reads `manifest` with the
    /// explicitly selected root `aliases` in deterministic order.
    Manifest {
        manifest: PathBuf,
        aliases: Vec<String>,
    },
}

impl Activation {
    pub fn manifest(path: impl Into<PathBuf>, aliases: Vec<String>) -> Self {
        Self::Manifest {
            manifest: path.into(),
            aliases,
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(self, Self::Manifest { .. })
    }

    pub fn manifest_path(&self) -> Option<&Path> {
        match self {
            Self::Off => None,
            Self::Manifest { manifest, .. } => Some(manifest.as_path()),
        }
    }

    pub fn aliases(&self) -> &[String] {
        match self {
            Self::Off => &[],
            Self::Manifest { aliases, .. } => aliases.as_slice(),
        }
    }
}

/// Resolve `path` relative to `base_dir` with lexical `.` / `..` normalization.
pub fn resolve_under(base_dir: &Path, path: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        base_dir.join(path)
    };
    lexical_normalize(&joined)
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

/// Determine whether dependency resolution is active, which manifest path it
/// reads, and which root aliases apply.
///
/// Precedence (highest to lowest):
/// 1. CLI `--no-deps` -> [`Activation::Off`]
/// 2. CLI `--deps-file PATH` -> [`Activation::Manifest`] resolved under `base_dir`
/// 3. CLI `--deps` or `--deps-alias ALIAS` -> [`Activation::Manifest`] for `deps.edn` under `base_dir`
/// 4. Project config `:deps true` or `:deps {:aliases [...]}` ->
///    [`Activation::Manifest`] for `deps.edn` under `base_dir`
/// 5. Default -> [`Activation::Off`]
///
/// When active, CLI `--deps-alias` entries replace any configured `:aliases`;
/// otherwise configured `:aliases` are preserved in deterministic order.
pub fn select_activation(config: &DepsConfig, cli: &DepsFlag, base_dir: &Path) -> Activation {
    let aliases = if !cli.aliases.is_empty() {
        cli.aliases.clone()
    } else {
        config.aliases.clone()
    };
    match &cli.source {
        DepsSourceFlag::Disabled => Activation::Off,
        DepsSourceFlag::File(path) => Activation::Manifest {
            manifest: resolve_under(base_dir, path),
            aliases,
        },
        DepsSourceFlag::Enabled => Activation::Manifest {
            manifest: resolve_under(base_dir, Path::new(FILE_NAME)),
            aliases,
        },
        DepsSourceFlag::Unset => {
            if !cli.aliases.is_empty() || config.enabled {
                Activation::Manifest {
                    manifest: resolve_under(base_dir, Path::new(FILE_NAME)),
                    aliases,
                }
            } else {
                Activation::Off
            }
        }
    }
}

/// Merge project source roots with resolved dependency source roots in
/// deterministic order, deduplicating directories that canonicalize to the
/// same filesystem path while preserving first-seen order and project root
/// spellings.
pub fn merge_source_roots(
    project_roots: impl IntoIterator<Item = PathBuf>,
    resolved_roots: impl IntoIterator<Item = PathBuf>,
) -> Vec<PathBuf> {
    let mut merged = Vec::new();
    let mut seen_canonical = BTreeSet::new();
    let mut seen_raw = BTreeSet::new();

    for root in project_roots {
        if let Ok(canonical) = canonical_path::canonicalize(&root) {
            if seen_canonical.insert(canonical) {
                seen_raw.insert(root.clone());
                merged.push(root);
            }
        } else if seen_raw.insert(root.clone()) {
            merged.push(root);
        }
    }

    for root in resolved_roots {
        let canonical = canonical_path::canonicalize(&root).unwrap_or_else(|_| root.clone());
        if seen_canonical.insert(canonical) && seen_raw.insert(root.clone()) {
            merged.push(root);
        }
    }

    merged
}

/// How a selected library dependency contributed one source root directory.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum LibraryRootOrigin {
    /// From a local library's `deps.edn` (`:paths` entry or omitted-`:paths` default).
    LocalManifest {
        declared_path: String,
        defaulted: bool,
    },
    /// From a source-only local library's default `"src"` directory (no `deps.edn`).
    LocalSourceOnly,
    /// From a pinned Git library's `deps.edn` (`:paths` entry or omitted-`:paths` default).
    GitManifest {
        declared_path: String,
        defaulted: bool,
    },
    /// From a source-only pinned Git library's default `"src"` directory (no `deps.edn`).
    GitSourceOnly,
    /// Extracted ClojureScript sources/resources from a cached Maven JAR.
    MavenJar { version: String },
}

/// Where a source root in the effective compiler root list came from.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum SourceRootOrigin {
    /// Supplied directly on the CLI via `--source-paths DIR`.
    CliFlag,
    /// Configured in `light-cljs.edn` `:source-paths`.
    ConfigFile {
        path: PathBuf,
        build: Option<String>,
    },
    /// Declared in the root `deps.edn` (`:paths`, default `"src"`, or alias `:extra-paths`).
    ProjectManifest {
        manifest: PathBuf,
        declared_path: String,
        defaulted: bool,
        alias: Option<String>,
    },
    /// Contributed by a selected library dependency.
    Library {
        library: LibraryName,
        coordinate: ResolvedCoordinate,
        detail: LibraryRootOrigin,
    },
}

impl fmt::Display for SourceRootOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CliFlag => f.write_str("--source-paths"),
            Self::ConfigFile {
                build: Some(id), ..
            } => {
                write!(f, "light-cljs.edn :source-paths (build :{id})")
            }
            Self::ConfigFile { build: None, .. } => f.write_str("light-cljs.edn :source-paths"),
            Self::ProjectManifest {
                declared_path,
                defaulted,
                alias,
                ..
            } => {
                if let Some(alias) = alias {
                    write!(
                        f,
                        "deps.edn :aliases :{alias} :extra-paths {declared_path:?}"
                    )
                } else if *defaulted {
                    write!(f, "deps.edn default {declared_path:?}")
                } else {
                    write!(f, "deps.edn :paths {declared_path:?}")
                }
            }
            Self::Library {
                library, detail, ..
            } => match detail {
                LibraryRootOrigin::LocalManifest {
                    declared_path,
                    defaulted: true,
                } => write!(f, "{library} (local default {declared_path:?})"),
                LibraryRootOrigin::LocalManifest {
                    declared_path,
                    defaulted: false,
                } => write!(f, "{library} (local :paths {declared_path:?})"),
                LibraryRootOrigin::LocalSourceOnly => {
                    write!(f, "{library} (local source-only {DEFAULT_SOURCE_PATH:?})")
                }
                LibraryRootOrigin::GitManifest {
                    declared_path,
                    defaulted: true,
                } => write!(f, "{library} (git default {declared_path:?})"),
                LibraryRootOrigin::GitManifest {
                    declared_path,
                    defaulted: false,
                } => write!(f, "{library} (git :paths {declared_path:?})"),
                LibraryRootOrigin::GitSourceOnly => {
                    write!(f, "{library} (git source-only {DEFAULT_SOURCE_PATH:?})")
                }
                LibraryRootOrigin::MavenJar { version } => {
                    write!(f, "{library} (maven jar {version})")
                }
            },
        }
    }
}

/// One effective source root directory together with its primary origin and any
/// additional deduplicated origins that resolved to the same canonical path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceRootEntry {
    pub path: PathBuf,
    pub origin: SourceRootOrigin,
    pub also_from: Vec<SourceRootOrigin>,
}

impl SourceRootEntry {
    pub fn new(path: PathBuf, origin: SourceRootOrigin) -> Self {
        Self {
            path,
            origin,
            also_from: Vec::new(),
        }
    }

    fn record_additional(&mut self, origin: SourceRootOrigin) {
        if self.origin != origin && !self.also_from.contains(&origin) {
            self.also_from.push(origin);
        }
    }
}

/// Optional artifact/source note for a selected library in the resolved graph.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum LibrarySourceNote {
    /// Maven POM-only artifact (`<packaging>pom</packaging>`, contributes no JAR roots).
    MavenPomOnly,
    /// Maven JAR contained no extractable ClojureScript sources or resources.
    MavenJarNoCljsSources,
}

impl fmt::Display for LibrarySourceNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MavenPomOnly => f.write_str("packaging: pom"),
            Self::MavenJarNoCljsSources => f.write_str("no ClojureScript sources"),
        }
    }
}

/// Merge project source roots with resolved dependency source roots in the same
/// deterministic order as [`merge_source_roots`], preserving primary and
/// deduplicated source origins.
pub fn merge_source_roots_with_origins(
    project_roots: impl IntoIterator<Item = (PathBuf, SourceRootOrigin)>,
    resolved_roots: impl IntoIterator<Item = SourceRootEntry>,
) -> Vec<SourceRootEntry> {
    let mut merged: Vec<SourceRootEntry> = Vec::new();
    let mut by_canonical: BTreeMap<PathBuf, usize> = BTreeMap::new();
    let mut by_raw: BTreeMap<PathBuf, usize> = BTreeMap::new();

    for (root, origin) in project_roots {
        if let Ok(canonical) = canonical_path::canonicalize(&root) {
            if let Some(&idx) = by_canonical.get(&canonical) {
                merged[idx].record_additional(origin);
            } else {
                let idx = merged.len();
                by_canonical.insert(canonical, idx);
                by_raw.entry(root.clone()).or_insert(idx);
                merged.push(SourceRootEntry::new(root, origin));
            }
        } else if let Some(&idx) = by_raw.get(&root) {
            merged[idx].record_additional(origin);
        } else {
            let idx = merged.len();
            by_raw.insert(root.clone(), idx);
            merged.push(SourceRootEntry::new(root, origin));
        }
    }

    for entry in resolved_roots {
        let canonical =
            canonical_path::canonicalize(&entry.path).unwrap_or_else(|_| entry.path.clone());
        let existing_idx = by_canonical
            .get(&canonical)
            .copied()
            .or_else(|| by_raw.get(&entry.path).copied());
        if let Some(idx) = existing_idx {
            merged[idx].record_additional(entry.origin);
            for extra in entry.also_from {
                merged[idx].record_additional(extra);
            }
        } else {
            let idx = merged.len();
            by_canonical.insert(canonical, idx);
            by_raw.insert(entry.path.clone(), idx);
            merged.push(entry);
        }
    }

    merged
}

/// Result of resolving an active `deps.edn` manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDependencies {
    /// Canonical path to the resolved root `deps.edn` manifest.
    pub root_manifest: PathBuf,
    /// Canonical directory containing the root `deps.edn` manifest.
    pub root_dir: PathBuf,
    /// Explicitly selected root aliases applied to the root manifest, in order.
    pub active_aliases: Vec<String>,
    /// Selected dependency graph (pins, exclusions, cycle and conflict checks).
    pub graph: ResolvedGraph,
    /// Deduplicated canonical source roots from the root manifest's `:paths`
    /// (plus selected alias `:extra-paths`) followed by each selected
    /// library's source roots, in deterministic order.
    pub source_roots: Vec<PathBuf>,
    /// Deduplicated canonical source roots paired with their primary and
    /// deduplicated origins, in the exact order of `source_roots`.
    pub source_root_entries: Vec<SourceRootEntry>,
    /// Optional artifact/source notes for selected libraries (such as POM-only
    /// artifacts or Maven JARs with no ClojureScript sources).
    pub library_notes: BTreeMap<LibraryName, LibrarySourceNote>,
    /// Absent default `"src"` directories for manifests that omitted `:paths`.
    pub absent_default_dirs: Vec<PathBuf>,
    /// Declared (lexically normalized) dependency and source paths paired with
    /// their canonical targets at resolution time.
    pub declared_path_targets: Vec<(PathBuf, PathBuf)>,
}

impl ResolvedDependencies {
    pub fn source_roots(&self) -> &[PathBuf] {
        &self.source_roots
    }

    pub fn source_root_entries(&self) -> &[SourceRootEntry] {
        &self.source_root_entries
    }

    pub fn library_notes(&self) -> &BTreeMap<LibraryName, LibrarySourceNote> {
        &self.library_notes
    }

    pub fn active_aliases(&self) -> &[String] {
        &self.active_aliases
    }

    /// Filesystem manifests, dependency root directories, absent default
    /// directories, and declared symlink targets whose edits, creation,
    /// disappearance, or retargeting invalidate a running watch built from
    /// this resolution.
    pub fn watch_inputs(&self) -> DependencyWatchInputs {
        let mut manifests = Vec::new();
        let mut seen_manifests = BTreeSet::new();
        if seen_manifests.insert(self.root_manifest.clone()) {
            manifests.push(self.root_manifest.clone());
        }

        let mut dependency_roots = Vec::new();
        let mut seen_roots = BTreeSet::new();
        for root in &self.source_roots {
            if seen_roots.insert(root.clone()) {
                dependency_roots.push(root.clone());
            }
        }

        for selected in self.graph.libraries() {
            if let ResolvedCoordinate::Local(dir) = &selected.coordinate {
                let manifest = dir.join(FILE_NAME);
                if seen_manifests.insert(manifest.clone()) {
                    manifests.push(manifest);
                }
                if seen_roots.insert(dir.clone()) {
                    dependency_roots.push(dir.clone());
                }
            }
        }

        DependencyWatchInputs {
            manifests,
            dependency_roots,
            absent_default_dirs: self.absent_default_dirs.clone(),
            declared_path_targets: self.declared_path_targets.clone(),
        }
    }
}

/// Manifest files, resolved root directories, absent default directories, and
/// declared path targets that a watch polls to detect dependency changes,
/// symlink retargeting, or missing cached roots.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DependencyWatchInputs {
    /// Root `deps.edn` and each selected local library's `deps.edn` path
    /// (including absent paths for source-only local libraries).
    pub manifests: Vec<PathBuf>,
    /// Resolved source roots and local library directories whose disappearance
    /// triggers re-resolution or a watch diagnostic.
    pub dependency_roots: Vec<PathBuf>,
    /// Absent default `"src"` directories from manifests that omitted `:paths`,
    /// whose appearance triggers re-resolution.
    pub absent_default_dirs: Vec<PathBuf>,
    /// Declared (lexically normalized) dependency and source paths paired with
    /// their resolved canonical target at resolution time.
    pub declared_path_targets: Vec<(PathBuf, PathBuf)>,
}

/// Observed filesystem state of a watched path checked during resolution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WatchedPathState {
    /// Path does not exist (`NotFound` when following symlinks).
    Missing,
    /// Path resolves to a directory.
    Dir,
    /// Path exists as a non-directory (or could not be inspected).
    Other,
}

impl WatchedPathState {
    pub fn inspect(path: &Path) -> Self {
        match std::fs::metadata(path) {
            Ok(meta) if meta.is_dir() => Self::Dir,
            Ok(_) => Self::Other,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::Missing,
            Err(_) => Self::Other,
        }
    }
}

/// Filesystem inputs observed before dependency resolution failed, so a
/// running watch can detect when any of them are created, edited, or
/// retargeted and retry resolution automatically.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FailedWatchInputs {
    /// Manifest paths read or inspected, paired with the exact SHA-256 bytes
    /// observed (`None` when absent or unreadable).
    pub manifests: BTreeMap<PathBuf, Option<[u8; 32]>>,
    /// Source roots, local library directories, or absent default directories
    /// inspected before resolution failed, with their observed state.
    pub paths: BTreeMap<PathBuf, WatchedPathState>,
    /// Declared (lexically normalized) paths inspected before resolution
    /// failed, paired with their observed canonical target (`None` when
    /// missing or dangling).
    pub declared_path_targets: BTreeMap<PathBuf, Option<PathBuf>>,
}

impl FailedWatchInputs {
    pub fn merge(&mut self, other: Self) {
        self.manifests.extend(other.manifests);
        self.paths.extend(other.paths);
        self.declared_path_targets
            .extend(other.declared_path_targets);
    }

    pub fn merge_resolved(&mut self, resolved: &ResolvedDependencies) {
        let inputs = resolved.watch_inputs();
        for manifest in inputs.manifests {
            let digest = std::fs::read(&manifest)
                .ok()
                .map(|bytes| sha256::digest(&bytes));
            self.manifests.insert(manifest, digest);
        }
        for root in inputs.dependency_roots {
            self.paths.insert(root, WatchedPathState::Dir);
        }
        for absent in inputs.absent_default_dirs {
            self.paths.insert(absent, WatchedPathState::Missing);
        }
        for (raw, canonical) in inputs.declared_path_targets {
            self.declared_path_targets.insert(raw, Some(canonical));
        }
    }
}

/// Whether dependency resolution hit the persistent resolution cache or ran
/// full graph resolution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolutionCacheStatus {
    /// Served directly from the validated on-disk resolution cache without
    /// invoking Git, network I/O, or re-parsing manifests/POMs.
    Hit,
    /// Resolved fresh from manifests and coordinate caches (and persisted to
    /// the resolution cache when enabled).
    Resolved,
}

/// Outcome of resolving a `deps.edn` manifest together with its resolution
/// cache status.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedManifestOutcome {
    pub resolved: ResolvedDependencies,
    pub cache_status: ResolutionCacheStatus,
}

/// Where persistent dependency resolution cache entries are stored.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ResolutionCacheMode {
    /// Use `LIGHT_CLJS_DEPS_CACHE/resolution` (or the platform user cache
    /// directory) when both `git_cache_dir` and `maven_resolver` use default
    /// discovery; stay disabled when a caller supplies custom isolated Git or
    /// Maven resolvers without specifying a resolution cache directory.
    #[default]
    Auto,
    /// Store resolution cache entries under the given directory (`<dir>/v1/`).
    Dir(PathBuf),
    /// Disable reading and writing the persistent resolution cache.
    Disabled,
}

/// Options controlling external source dependency resolution (such as an
/// isolated cache directory, custom Git executable, Maven resolver, or
/// explicitly selected root aliases).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ResolveOptions {
    /// Override the Git dependency cache directory (`<dir>/v1/...`). When
    /// `None`, uses [`GitResolver::from_env`].
    pub git_cache_dir: Option<PathBuf>,
    /// Override the `git` executable invoked on Git cache misses.
    pub git_program: Option<OsString>,
    /// Override the Maven artifact resolver (isolated cache directory, `~/.m2`
    /// repository, remote repositories, TLS roots, and JAR extraction limits).
    /// When `None`, uses [`MavenResolver::from_env`].
    pub maven_resolver: Option<MavenResolver>,
    /// Explicitly selected root aliases from the root `deps.edn` manifest,
    /// applied in deterministic order. Never applied to library manifests.
    pub aliases: Vec<String>,
    /// Persistent resolution cache location or disable toggle.
    pub resolution_cache: ResolutionCacheMode,
}

impl ResolveOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_git_cache_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.git_cache_dir = Some(dir.into());
        self
    }

    pub fn with_git_program(mut self, program: impl Into<OsString>) -> Self {
        self.git_program = Some(program.into());
        self
    }

    pub fn with_maven_resolver(mut self, resolver: MavenResolver) -> Self {
        self.maven_resolver = Some(resolver);
        self
    }

    pub fn with_aliases<I, S>(mut self, aliases: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.aliases = aliases.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_resolution_cache_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.resolution_cache = ResolutionCacheMode::Dir(dir.into());
        self
    }

    pub fn without_resolution_cache(mut self) -> Self {
        self.resolution_cache = ResolutionCacheMode::Disabled;
        self
    }

    fn effective_resolution_cache_dir(&self) -> Option<PathBuf> {
        match &self.resolution_cache {
            ResolutionCacheMode::Dir(dir) => Some(dir.clone()),
            ResolutionCacheMode::Disabled => None,
            ResolutionCacheMode::Auto => {
                if self.git_cache_dir.is_none() && self.maven_resolver.is_none() {
                    Some(resolution_cache::default_cache_dir())
                } else {
                    None
                }
            }
        }
    }

    fn git_resolver(&self) -> GitResolver {
        let resolver = match &self.git_cache_dir {
            Some(dir) => GitResolver::new(dir),
            None => GitResolver::from_env(),
        };
        match &self.git_program {
            Some(program) => resolver.with_git_program(program),
            None => resolver,
        }
    }

    fn maven_resolver(&self) -> MavenResolver {
        match &self.maven_resolver {
            Some(resolver) => resolver.clone(),
            None => MavenResolver::from_env(),
        }
    }
}

/// Error returned while loading metadata for a selected coordinate during
/// dependency graph resolution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MetadataLoadError {
    Local(LocalResolveError),
    Git(GitResolveError),
    Maven(MavenResolveError),
    Pom(PomError),
    JarExtract(JarExtractError),
    MissingLocalRoot(PathBuf),
    LocalRootNotDirectory(PathBuf),
    MissingSourceOnlySrc {
        library_dir: PathBuf,
        expected_src: PathBuf,
    },
    UnsupportedCoordinate {
        coordinate: ResolvedCoordinate,
    },
}

impl fmt::Display for MetadataLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Local(error) => error.fmt(f),
            Self::Git(error) => error.fmt(f),
            Self::Maven(error) => error.fmt(f),
            Self::Pom(error) => error.fmt(f),
            Self::JarExtract(error) => error.fmt(f),
            Self::MissingLocalRoot(path) => {
                write!(
                    f,
                    ":local/root directory does not exist: {}",
                    path.display()
                )
            }
            Self::LocalRootNotDirectory(path) => {
                write!(f, ":local/root path is not a directory: {}", path.display())
            }
            Self::MissingSourceOnlySrc {
                library_dir,
                expected_src,
            } => write!(
                f,
                "local library {} has no {FILE_NAME} and no default {DEFAULT_SOURCE_PATH:?} \
                 directory at {}",
                library_dir.display(),
                expected_src.display()
            ),
            Self::UnsupportedCoordinate { coordinate } => match coordinate {
                ResolvedCoordinate::Maven(_) => write!(
                    f,
                    "Maven coordinate {coordinate} is not supported by the source resolver yet"
                ),
                ResolvedCoordinate::Local(_) | ResolvedCoordinate::Git(_) => {
                    write!(f, "unsupported coordinate {coordinate}")
                }
            },
        }
    }
}

impl std::error::Error for MetadataLoadError {}

impl From<LocalResolveError> for MetadataLoadError {
    fn from(error: LocalResolveError) -> Self {
        Self::Local(error)
    }
}

impl From<GitResolveError> for MetadataLoadError {
    fn from(error: GitResolveError) -> Self {
        Self::Git(error)
    }
}

impl From<MavenResolveError> for MetadataLoadError {
    fn from(error: MavenResolveError) -> Self {
        Self::Maven(error)
    }
}

impl From<PomError> for MetadataLoadError {
    fn from(error: PomError) -> Self {
        Self::Pom(error)
    }
}

impl From<JarExtractError> for MetadataLoadError {
    fn from(error: JarExtractError) -> Self {
        Self::JarExtract(error)
    }
}

/// Error resolving an activated `deps.edn` manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolveError {
    Local(LocalResolveError),
    Graph(GraphResolveError<MetadataLoadError>),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Local(error) => error.fmt(f),
            Self::Graph(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ResolveError {}

impl From<LocalResolveError> for ResolveError {
    fn from(error: LocalResolveError) -> Self {
        Self::Local(error)
    }
}

impl From<GraphResolveError<MetadataLoadError>> for ResolveError {
    fn from(error: GraphResolveError<MetadataLoadError>) -> Self {
        Self::Graph(error)
    }
}

fn resolve_local_candidate(declaring_dir: &Path, declared_root: &str) -> PathBuf {
    let candidate = declaring_dir.join(declared_root);
    canonical_path::canonicalize(&candidate).unwrap_or_else(|_| lexical_normalize(&candidate))
}

fn normalize_cache_path(path: &Path) -> PathBuf {
    canonical_path::canonicalize(path).unwrap_or_else(|_| lexical_normalize(path))
}

fn record_file_stamp(target: &mut BTreeMap<PathBuf, FileStampCheck>, path: PathBuf) {
    if !target.contains_key(&path)
        && let Some(check) = FileStampCheck::capture(path.clone())
    {
        target.insert(path, check);
    }
}

fn decode_manifest_bytes(
    path: &Path,
    bytes: Vec<u8>,
    aliases: &[String],
) -> Result<LibraryManifest, ManifestError> {
    let source = String::from_utf8(bytes).map_err(|_| ManifestError {
        path: path.to_owned(),
        location: None,
        message: "cannot read manifest file: stream did not contain valid UTF-8".to_owned(),
    })?;
    LibraryManifest::from_source_with_aliases(path, &source, aliases)
}

fn normalize_declared_manifest(manifest_path: &Path) -> PathBuf {
    if manifest_path.is_absolute() {
        lexical_normalize(manifest_path)
    } else if let Ok(cwd) = std::env::current_dir() {
        resolve_under(&cwd, manifest_path)
    } else {
        lexical_normalize(manifest_path)
    }
}

type DeferredConfinementKey = (LibraryName, ResolvedCoordinate, LibraryName, PathBuf);
type LoadedLibraryRoots = Vec<(PathBuf, LibraryRootOrigin)>;

struct CachedLocalMetadata {
    roots: LoadedLibraryRoots,
    edges: Vec<dependency_graph::DependencyEdge>,
    deferred_errors: Vec<(LibraryName, PathBuf, GitResolveError)>,
}

struct SourceMetadataProvider {
    git_resolver: GitResolver,
    maven_resolver: MavenResolver,
    pom_resolver: PomResolver,
    /// Libraries pinned directly by the root application manifest.
    root_pinned_libraries: BTreeSet<LibraryName>,
    /// Cached canonical source roots and origins for each loaded `(library, coordinate)`.
    selected_roots: BTreeMap<(LibraryName, ResolvedCoordinate), Vec<(PathBuf, LibraryRootOrigin)>>,
    /// Optional artifact/source notes recorded per loaded `(library, coordinate)`.
    library_notes: BTreeMap<(LibraryName, ResolvedCoordinate), LibrarySourceNote>,
    /// Cached roots, outgoing edges, and deferred confinement errors for each
    /// loaded canonical local directory (keyed together with optional confining
    /// checkout directory).
    local_cache: BTreeMap<(PathBuf, Option<PathBuf>), CachedLocalMetadata>,
    /// Maps a `:local/root` directory reached from inside a Git checkout to the
    /// canonical checkout tree root that confines its paths.
    confined_local_dirs: BTreeMap<PathBuf, PathBuf>,
    /// Confinement errors on `:local/root` edges declared inside a Git checkout,
    /// deferred until graph selection confirms the edge is neither excluded nor
    /// replaced by an explicit application pin.
    deferred_confinement_errors: BTreeMap<DeferredConfinementKey, GitResolveError>,
    /// Validation snapshots collected during resolution for the resolution cache.
    local_manifests: BTreeMap<PathBuf, [u8; 32]>,
    absent_local_manifests: BTreeSet<PathBuf>,
    absent_default_dirs: BTreeSet<PathBuf>,
    declared_path_targets: BTreeSet<(PathBuf, PathBuf)>,
    local_edge_raw_paths: BTreeMap<PathBuf, BTreeSet<PathBuf>>,
    required_dirs: BTreeSet<PathBuf>,
    required_files: BTreeMap<PathBuf, FileStampCheck>,
    /// All filesystem inputs observed during resolution (including any visited
    /// before an error), used so running watches recover when broken inputs are fixed.
    observed_inputs: FailedWatchInputs,
}

impl SourceMetadataProvider {
    fn new(
        git_resolver: GitResolver,
        maven_resolver: MavenResolver,
        root_pinned_libraries: BTreeSet<LibraryName>,
    ) -> Self {
        Self {
            git_resolver,
            maven_resolver,
            pom_resolver: PomResolver::new(),
            root_pinned_libraries,
            selected_roots: BTreeMap::new(),
            library_notes: BTreeMap::new(),
            local_cache: BTreeMap::new(),
            confined_local_dirs: BTreeMap::new(),
            deferred_confinement_errors: BTreeMap::new(),
            local_manifests: BTreeMap::new(),
            absent_local_manifests: BTreeSet::new(),
            absent_default_dirs: BTreeSet::new(),
            declared_path_targets: BTreeSet::new(),
            local_edge_raw_paths: BTreeMap::new(),
            required_dirs: BTreeSet::new(),
            required_files: BTreeMap::new(),
            observed_inputs: FailedWatchInputs::default(),
        }
    }

    fn record_local_edge_raw(&mut self, declaring_dir: &Path, declared_root: &str, target: &Path) {
        let raw = lexical_normalize(&declaring_dir.join(declared_root));
        self.observed_inputs
            .paths
            .insert(raw.clone(), WatchedPathState::inspect(&raw));
        self.observed_inputs
            .declared_path_targets
            .insert(raw.clone(), canonical_path::canonicalize(&raw).ok());
        self.local_edge_raw_paths
            .entry(target.to_path_buf())
            .or_default()
            .insert(raw);
    }

    fn deferred_error_for_chain(&self, via: &[DependencyStep]) -> Option<GitResolveError> {
        if via.len() < 2 {
            return None;
        }
        let parent = &via[via.len() - 2];
        let child = via.last()?;
        let ResolvedCoordinate::Local(dir) = &child.selected_coordinate else {
            return None;
        };
        if !child
            .declared_coordinate
            .same_pin(&child.selected_coordinate)
            || self.root_pinned_libraries.contains(&child.library)
        {
            return None;
        }
        self.deferred_confinement_errors
            .get(&(
                parent.library.clone(),
                parent.selected_coordinate.clone(),
                child.library.clone(),
                dir.clone(),
            ))
            .cloned()
    }

    fn resolve_confined_local_edge(
        &mut self,
        parent_library: &LibraryName,
        parent_coordinate: &ResolvedCoordinate,
        checkout_dir: &Path,
        base_dir: &Path,
        dep_library: &LibraryName,
        local_root: &str,
    ) -> (PathBuf, Option<GitResolveError>) {
        match check_confined_relative_candidate(":local/root", checkout_dir, base_dir, local_root) {
            Ok(target) => {
                self.confined_local_dirs
                    .insert(target.clone(), checkout_dir.to_path_buf());
                (target, None)
            }
            Err(error) => {
                let candidate_path = match error.kind() {
                    GitResolveErrorKind::PathEscapesCheckout { resolved_path, .. } => {
                        resolved_path.clone()
                    }
                    GitResolveErrorKind::Io { path, .. } => path.clone(),
                    _ => resolve_local_candidate(base_dir, local_root),
                };
                self.deferred_confinement_errors.insert(
                    (
                        parent_library.clone(),
                        parent_coordinate.clone(),
                        dep_library.clone(),
                        candidate_path.clone(),
                    ),
                    error.clone(),
                );
                (candidate_path, Some(error))
            }
        }
    }

    fn load_local(
        &mut self,
        library: &LibraryName,
        coordinate: &ResolvedCoordinate,
        dir: &Path,
    ) -> Result<(LoadedLibraryRoots, Vec<dependency_graph::DependencyEdge>), MetadataLoadError>
    {
        let confinement = self.confined_local_dirs.get(dir).cloned();

        self.observed_inputs
            .paths
            .insert(dir.to_path_buf(), WatchedPathState::inspect(dir));
        self.observed_inputs
            .declared_path_targets
            .insert(dir.to_path_buf(), canonical_path::canonicalize(dir).ok());

        match std::fs::metadata(dir) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => return Err(MetadataLoadError::LocalRootNotDirectory(dir.to_path_buf())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(MetadataLoadError::MissingLocalRoot(dir.to_path_buf()));
            }
            Err(error) => {
                return Err(LocalResolveError::from(LocalResolveErrorKind::Io {
                    path: dir.to_path_buf(),
                    message: format!("cannot inspect local root: {error}"),
                })
                .into());
            }
        }

        let canonical_dir = canonical_path::canonicalize(dir).map_err(|error| {
            LocalResolveError::from(LocalResolveErrorKind::Io {
                path: dir.to_path_buf(),
                message: format!("cannot canonicalize local root: {error}"),
            })
        })?;
        let confinement =
            confinement.or_else(|| self.confined_local_dirs.get(&canonical_dir).cloned());

        if let Some(checkout_dir) = &confinement
            && !canonical_dir.starts_with(checkout_dir)
        {
            return Err(
                GitResolveError::from(GitResolveErrorKind::PathEscapesCheckout {
                    kind: ":local/root".to_owned(),
                    declared_path: dir.display().to_string(),
                    checkout_dir: checkout_dir.clone(),
                    resolved_path: canonical_dir,
                })
                .into(),
            );
        }

        let cache_key = (canonical_dir.clone(), confinement.clone());
        if let Some(cached) = self.local_cache.get(&cache_key) {
            let roots = cached.roots.clone();
            let edges = cached.edges.clone();
            let deferred = cached.deferred_errors.clone();
            for (dep_library, candidate_path, error) in deferred {
                self.deferred_confinement_errors.insert(
                    (
                        library.clone(),
                        coordinate.clone(),
                        dep_library,
                        candidate_path,
                    ),
                    error,
                );
            }
            return Ok((roots, edges));
        }

        let manifest_path = canonical_dir.join(FILE_NAME);
        self.observed_inputs
            .paths
            .insert(canonical_dir.clone(), WatchedPathState::Dir);
        let (roots, edges, deferred_errors) = match std::fs::symlink_metadata(&manifest_path) {
            Ok(_) => {
                let canonical_manifest_opt = canonical_path::canonicalize(&manifest_path).ok();
                self.observed_inputs
                    .declared_path_targets
                    .insert(manifest_path.clone(), canonical_manifest_opt.clone());
                let manifest_to_read = if let Some(checkout_dir) = &confinement {
                    let canonical_manifest =
                        canonical_path::canonicalize(&manifest_path).map_err(|error| {
                            GitResolveError::from(GitResolveErrorKind::Io {
                                path: manifest_path.clone(),
                                message: format!("cannot inspect manifest file: {error}"),
                            })
                        })?;
                    if !canonical_manifest.starts_with(checkout_dir) {
                        return Err(GitResolveError::from(
                            GitResolveErrorKind::PathEscapesCheckout {
                                kind: format!("{FILE_NAME} manifest"),
                                declared_path: FILE_NAME.to_owned(),
                                checkout_dir: checkout_dir.clone(),
                                resolved_path: canonical_manifest,
                            },
                        )
                        .into());
                    }
                    canonical_manifest
                } else {
                    manifest_path.clone()
                };
                let raw_bytes = match std::fs::read(&manifest_to_read) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        self.observed_inputs
                            .manifests
                            .insert(manifest_to_read.clone(), None);
                        return Err(LocalResolveError::from(ManifestError {
                            path: manifest_to_read,
                            location: None,
                            message: format!("cannot read manifest file: {error}"),
                        })
                        .into());
                    }
                };
                let digest = sha256::digest(&raw_bytes);
                self.observed_inputs
                    .manifests
                    .insert(manifest_to_read.clone(), Some(digest));
                let manifest = decode_manifest_bytes(&manifest_to_read, raw_bytes, &[])
                    .map_err(LocalResolveError::from)?;
                self.local_manifests
                    .insert(manifest_to_read.clone(), digest);
                if confinement.is_none()
                    && let Some(canonical_manifest) = canonical_manifest_opt
                {
                    self.declared_path_targets
                        .insert((manifest_path, canonical_manifest));
                }
                for entry in manifest.paths() {
                    let raw = lexical_normalize(&canonical_dir.join(&entry.path));
                    self.observed_inputs
                        .paths
                        .insert(raw.clone(), WatchedPathState::inspect(&raw));
                    self.observed_inputs
                        .declared_path_targets
                        .insert(raw.clone(), canonical_path::canonicalize(&raw).ok());
                }
                let roots: Vec<(PathBuf, LibraryRootOrigin)> =
                    if let Some(checkout_dir) = &confinement {
                        let confined_roots = resolve_confined_manifest_source_roots(
                            &LibraryOwner::Library(library.clone()),
                            checkout_dir,
                            &canonical_dir,
                            &manifest,
                        )?;
                        manifest_roots_with_origins(confined_roots, &manifest, false)
                    } else {
                        let declared = resolve_manifest_source_roots(
                            &LibraryOwner::Library(library.clone()),
                            &canonical_dir,
                            &manifest,
                            &[],
                        )?;
                        declared
                            .into_iter()
                            .map(|(path, declaration)| {
                                let origin = match declaration {
                                    PathDeclaration::Explicit { declared_path, .. } => {
                                        LibraryRootOrigin::LocalManifest {
                                            declared_path,
                                            defaulted: false,
                                        }
                                    }
                                    PathDeclaration::ManifestDefault { .. } => {
                                        LibraryRootOrigin::LocalManifest {
                                            declared_path: DEFAULT_SOURCE_PATH.to_owned(),
                                            defaulted: true,
                                        }
                                    }
                                    PathDeclaration::SourceOnlyDefault => {
                                        LibraryRootOrigin::LocalSourceOnly
                                    }
                                };
                                (path, origin)
                            })
                            .collect()
                    };
                let has_default_root = roots.iter().any(|(_, origin)| {
                    matches!(
                        origin,
                        LibraryRootOrigin::LocalManifest {
                            defaulted: true,
                            ..
                        }
                    )
                });
                if manifest.paths_defaulted() && !has_default_root {
                    let absent_src = lexical_normalize(&canonical_dir.join(DEFAULT_SOURCE_PATH));
                    self.absent_default_dirs.insert(absent_src.clone());
                    self.observed_inputs
                        .paths
                        .insert(absent_src, WatchedPathState::Missing);
                }
                self.required_dirs.insert(canonical_dir.clone());
                for (root, origin) in &roots {
                    self.required_dirs.insert(root.clone());
                    let declared_path = match origin {
                        LibraryRootOrigin::LocalManifest { declared_path, .. } => {
                            declared_path.as_str()
                        }
                        _ => DEFAULT_SOURCE_PATH,
                    };
                    self.declared_path_targets.insert((
                        lexical_normalize(&canonical_dir.join(declared_path)),
                        root.clone(),
                    ));
                }
                let mut deferred_errors = Vec::new();
                let edges = edges_from_manifest(&manifest, |dep, local_root| {
                    if let Some(checkout_dir) = &confinement {
                        let (target, deferred) = self.resolve_confined_local_edge(
                            library,
                            coordinate,
                            checkout_dir,
                            &canonical_dir,
                            &dep.library,
                            local_root,
                        );
                        if let Some(error) = deferred {
                            deferred_errors.push((dep.library.clone(), target.clone(), error));
                        }
                        Ok::<PathBuf, MetadataLoadError>(target)
                    } else {
                        let target = resolve_local_candidate(&canonical_dir, local_root);
                        self.record_local_edge_raw(&canonical_dir, local_root, &target);
                        Ok(target)
                    }
                })?;
                (roots, edges, deferred_errors)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.observed_inputs
                    .manifests
                    .insert(manifest_path.clone(), None);
                let src_path = canonical_dir.join(DEFAULT_SOURCE_PATH);
                self.observed_inputs
                    .paths
                    .insert(src_path.clone(), WatchedPathState::inspect(&src_path));
                self.observed_inputs.declared_path_targets.insert(
                    src_path.clone(),
                    canonical_path::canonicalize(&src_path).ok(),
                );
                match std::fs::metadata(&src_path) {
                    Ok(meta) if meta.is_dir() => {
                        let canonical_src =
                            canonical_path::canonicalize(&src_path).map_err(|error| {
                                LocalResolveError::from(LocalResolveErrorKind::Io {
                                    path: src_path.clone(),
                                    message: format!("cannot canonicalize source root: {error}"),
                                })
                            })?;
                        if let Some(checkout_dir) = &confinement
                            && !canonical_src.starts_with(checkout_dir)
                        {
                            return Err(GitResolveError::from(
                                GitResolveErrorKind::PathEscapesCheckout {
                                    kind: "source path".to_owned(),
                                    declared_path: DEFAULT_SOURCE_PATH.to_owned(),
                                    checkout_dir: checkout_dir.clone(),
                                    resolved_path: canonical_src,
                                },
                            )
                            .into());
                        }
                        self.absent_local_manifests.insert(manifest_path);
                        self.required_dirs.insert(canonical_dir.clone());
                        self.required_dirs.insert(canonical_src.clone());
                        self.declared_path_targets
                            .insert((lexical_normalize(&src_path), canonical_src.clone()));
                        (
                            vec![(canonical_src, LibraryRootOrigin::LocalSourceOnly)],
                            Vec::new(),
                            Vec::new(),
                        )
                    }
                    Ok(_) => {
                        return Err(LocalResolveError::from(
                            LocalResolveErrorKind::SourceRootNotDirectory {
                                owner: LibraryOwner::Library(library.clone()),
                                declared_path: DEFAULT_SOURCE_PATH.to_owned(),
                                resolved_path: src_path,
                                manifest: None,
                                span: None,
                                via: Vec::new(),
                            },
                        )
                        .into());
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        return Err(MetadataLoadError::MissingSourceOnlySrc {
                            library_dir: canonical_dir,
                            expected_src: src_path,
                        });
                    }
                    Err(error) => {
                        return Err(LocalResolveError::from(LocalResolveErrorKind::Io {
                            path: src_path,
                            message: format!("cannot inspect source directory: {error}"),
                        })
                        .into());
                    }
                }
            }
            Err(error) => {
                return Err(LocalResolveError::from(LocalResolveErrorKind::Io {
                    path: manifest_path,
                    message: format!("cannot inspect manifest: {error}"),
                })
                .into());
            }
        };

        self.local_cache.insert(
            cache_key,
            CachedLocalMetadata {
                roots: roots.clone(),
                edges: edges.clone(),
                deferred_errors,
            },
        );
        Ok((roots, edges))
    }
}

impl MetadataProvider for SourceMetadataProvider {
    type Error = MetadataLoadError;

    fn load(
        &mut self,
        library: &LibraryName,
        coordinate: &ResolvedCoordinate,
    ) -> Result<CoordinateMetadata, Self::Error> {
        self.load_selected(library, coordinate, &[])
    }

    fn load_selected(
        &mut self,
        library: &LibraryName,
        coordinate: &ResolvedCoordinate,
        via: &[DependencyStep],
    ) -> Result<CoordinateMetadata, Self::Error> {
        if let Some(error) = self.deferred_error_for_chain(via) {
            return Err(MetadataLoadError::Git(error));
        }

        let (roots, edges, skipped_platform) = match coordinate {
            ResolvedCoordinate::Local(dir) => {
                let (roots, edges) = self.load_local(library, coordinate, dir)?;
                (roots, edges, Vec::new())
            }
            ResolvedCoordinate::Git(git) => {
                let resolved = self.git_resolver.resolve_library(library, git)?;
                self.required_dirs
                    .insert(resolved.checkout.checkout_dir.clone());
                self.required_dirs
                    .insert(resolved.checkout.library_dir.clone());
                for root in &resolved.source_roots {
                    self.required_dirs.insert(root.clone());
                }
                let checkout_marker = self
                    .git_resolver
                    .checkout_marker_path(&git.url, &resolved.checkout.full_sha);
                record_file_stamp(&mut self.required_files, checkout_marker);
                if let Some(tag) = git.tag.as_deref() {
                    let tag_marker = self.git_resolver.tag_marker_path(
                        &git.url,
                        &resolved.checkout.full_sha,
                        tag,
                    );
                    record_file_stamp(&mut self.required_files, tag_marker);
                }
                let (roots, edges) = match &resolved.manifest {
                    Some(manifest) => {
                        if manifest.paths_defaulted() && resolved.source_roots.is_empty() {
                            self.absent_default_dirs.insert(lexical_normalize(
                                &resolved.checkout.library_dir.join(DEFAULT_SOURCE_PATH),
                            ));
                        }
                        let roots =
                            manifest_roots_with_origins(resolved.source_roots, manifest, true);
                        let edges = edges_from_manifest(manifest, |dep, local_root| {
                            let (target, _) = self.resolve_confined_local_edge(
                                library,
                                coordinate,
                                &resolved.checkout.checkout_dir,
                                &resolved.checkout.library_dir,
                                &dep.library,
                                local_root,
                            );
                            Ok::<PathBuf, MetadataLoadError>(target)
                        })?;
                        (roots, edges)
                    }
                    None => (
                        resolved
                            .source_roots
                            .into_iter()
                            .map(|path| (path, LibraryRootOrigin::GitSourceOnly))
                            .collect(),
                        Vec::new(),
                    ),
                };
                (roots, edges, Vec::new())
            }
            ResolvedCoordinate::Maven(maven) => {
                let pom = self.maven_resolver.fetch_pom(library, &maven.version)?;
                record_file_stamp(&mut self.required_files, pom.path.clone());
                if let Some(prov) = &pom.provenance_path {
                    record_file_stamp(&mut self.required_files, prov.clone());
                }
                let effective = self
                    .pom_resolver
                    .resolve_from_cached(&self.maven_resolver, &pom)?;
                let roots = match effective.packaging {
                    PomPackaging::Jar => {
                        let jar = self.maven_resolver.fetch_jar_for_pom(&pom)?;
                        record_file_stamp(&mut self.required_files, jar.path.clone());
                        if let Some(prov) = &jar.provenance_path {
                            record_file_stamp(&mut self.required_files, prov.clone());
                        }
                        let extracted = self.maven_resolver.extract_jar_sources(&jar)?;
                        let extract_marker = self
                            .maven_resolver
                            .jar_extractor()
                            .marker_path_for(&extracted.jar_sha256, extracted.jar_size);
                        record_file_stamp(&mut self.required_files, extract_marker);
                        match extracted.root {
                            Some(root) => {
                                self.required_dirs.insert(root.clone());
                                vec![(
                                    root,
                                    LibraryRootOrigin::MavenJar {
                                        version: maven.version.clone(),
                                    },
                                )]
                            }
                            None => {
                                self.library_notes.insert(
                                    (library.clone(), coordinate.clone()),
                                    LibrarySourceNote::MavenJarNoCljsSources,
                                );
                                Vec::new()
                            }
                        }
                    }
                    PomPackaging::Pom => {
                        self.library_notes.insert(
                            (library.clone(), coordinate.clone()),
                            LibrarySourceNote::MavenPomOnly,
                        );
                        Vec::new()
                    }
                };
                let skipped_platform = effective
                    .skipped_infrastructure
                    .iter()
                    .map(|item| SkippedPlatformEdge {
                        library: item.library.clone(),
                        version: item.version.clone(),
                        scope: Some(item.scope.to_string()),
                    })
                    .collect();
                (roots, effective.dependency_edges(), skipped_platform)
            }
        };

        self.selected_roots
            .insert((library.clone(), coordinate.clone()), roots);
        Ok(CoordinateMetadata::new(edges).with_skipped_platform(skipped_platform))
    }
}

/// Resolve a root `deps.edn` manifest using [`dependency_graph::resolve_graph`]
/// and collect deterministic, deduplicated canonical source roots for the root
/// project and every selected library.
pub fn resolve_manifest(manifest_path: &Path) -> Result<ResolvedDependencies, ResolveError> {
    resolve_manifest_with_options(manifest_path, &ResolveOptions::default())
}

/// Like [`resolve_manifest`], with explicit [`ResolveOptions`] (such as an
/// isolated Git cache directory or explicitly selected root aliases).
pub fn resolve_manifest_with_options(
    manifest_path: &Path,
    options: &ResolveOptions,
) -> Result<ResolvedDependencies, ResolveError> {
    resolve_manifest_cached(manifest_path, options).map(|outcome| outcome.resolved)
}

/// Like [`resolve_manifest_with_options`], returning both the resolved
/// dependencies and whether the persistent resolution cache hit or missed.
pub fn resolve_manifest_cached(
    manifest_path: &Path,
    options: &ResolveOptions,
) -> Result<ResolvedManifestOutcome, ResolveError> {
    resolve_manifest_cached_with_watch_inputs(manifest_path, options).map_err(|(error, _)| error)
}

/// Like [`resolve_manifest_cached`], also returning any filesystem inputs
/// observed before an error so a running watch can detect when broken inputs
/// are created, edited, or retargeted and retry resolution.
pub fn resolve_manifest_cached_with_watch_inputs(
    manifest_path: &Path,
    options: &ResolveOptions,
) -> Result<ResolvedManifestOutcome, (ResolveError, FailedWatchInputs)> {
    let mut failed = FailedWatchInputs::default();
    match resolve_manifest_inner(manifest_path, options, &mut failed) {
        Ok(outcome) => Ok(outcome),
        Err(error) => Err((error, failed)),
    }
}

fn resolve_manifest_inner(
    manifest_path: &Path,
    options: &ResolveOptions,
    failed: &mut FailedWatchInputs,
) -> Result<ResolvedManifestOutcome, ResolveError> {
    let declared_manifest = normalize_declared_manifest(manifest_path);
    let (canonical_manifest, root_dir) = match canonicalize_manifest_path(manifest_path) {
        Ok(pair) => pair,
        Err(error) => {
            failed.manifests.insert(
                declared_manifest.clone(),
                std::fs::read(&declared_manifest)
                    .ok()
                    .map(|bytes| sha256::digest(&bytes)),
            );
            failed.paths.insert(
                declared_manifest.clone(),
                WatchedPathState::inspect(&declared_manifest),
            );
            failed.declared_path_targets.insert(
                declared_manifest.clone(),
                canonical_path::canonicalize(&declared_manifest).ok(),
            );
            return Err(error.into());
        }
    };
    let canonical_manifest_target = canonical_path::canonicalize(&canonical_manifest).ok();
    failed
        .declared_path_targets
        .insert(declared_manifest.clone(), canonical_manifest_target.clone());
    failed.declared_path_targets.insert(
        canonical_manifest.clone(),
        canonical_manifest_target.clone(),
    );

    let git_resolver = options.git_resolver();
    let maven_resolver = options.maven_resolver();
    let resolution_cache_dir = options.effective_resolution_cache_dir();

    let raw_bytes = match std::fs::read(&canonical_manifest) {
        Ok(bytes) => bytes,
        Err(error) => {
            failed.manifests.insert(canonical_manifest.clone(), None);
            return Err(LocalResolveError::from(LocalResolveErrorKind::Io {
                path: canonical_manifest,
                message: format!("cannot read manifest: {error}"),
            })
            .into());
        }
    };
    let root_sha = sha256::digest(&raw_bytes);
    failed
        .manifests
        .insert(canonical_manifest.clone(), Some(root_sha));

    let slot_key = if let Some(cache_dir) = &resolution_cache_dir {
        let slot = CacheSlotKey {
            canonical_manifest: canonical_manifest.clone(),
            aliases: options.aliases.clone(),
            git_cache_dir: normalize_cache_path(git_resolver.cache_dir()),
            maven_cache_dir: normalize_cache_path(maven_resolver.cache_dir()),
            m2_repo_dir: maven_resolver.m2_repo_dir().map(normalize_cache_path),
            extract_limits: maven_resolver.extract_limits(),
        };
        if let Some(cached) = resolution_cache::load_valid(cache_dir, &slot, &root_sha) {
            return Ok(ResolvedManifestOutcome {
                resolved: cached,
                cache_status: ResolutionCacheStatus::Hit,
            });
        }
        Some(slot)
    } else {
        None
    };

    let root_manifest = decode_manifest_bytes(&canonical_manifest, raw_bytes, &options.aliases)
        .map_err(LocalResolveError::from)?;
    for entry in root_manifest.paths() {
        let raw = lexical_normalize(&root_dir.join(&entry.path));
        failed
            .paths
            .insert(raw.clone(), WatchedPathState::inspect(&raw));
        failed
            .declared_path_targets
            .insert(raw.clone(), canonical_path::canonicalize(&raw).ok());
    }
    let root_declared = resolve_manifest_source_roots_with_aliases(
        &LibraryOwner::Project,
        &root_dir,
        &root_manifest,
        &[],
    )?;
    let root_has_default = root_declared
        .iter()
        .any(|(_, decl, _)| matches!(decl, PathDeclaration::ManifestDefault { .. }));
    let root_absent_default = if root_manifest.paths_defaulted() && !root_has_default {
        let absent_src = lexical_normalize(&root_dir.join(DEFAULT_SOURCE_PATH));
        failed
            .paths
            .insert(absent_src.clone(), WatchedPathState::Missing);
        Some(absent_src)
    } else {
        None
    };

    let mut root_local_raw_paths: Vec<(PathBuf, PathBuf)> = Vec::new();
    let root_edges = edges_from_manifest(&root_manifest, |_, local_root| {
        let raw = lexical_normalize(&root_dir.join(local_root));
        let canonical_opt = canonical_path::canonicalize(&raw).ok();
        let target = canonical_opt.clone().unwrap_or_else(|| raw.clone());
        failed
            .paths
            .insert(raw.clone(), WatchedPathState::inspect(&raw));
        failed
            .declared_path_targets
            .insert(raw.clone(), canonical_opt);
        root_local_raw_paths.push((raw, target.clone()));
        Ok::<PathBuf, ResolveError>(target)
    })?;
    let root_overrides = overrides_from_manifest(&root_manifest, |_, local_root| {
        let raw = lexical_normalize(&root_dir.join(local_root));
        let canonical_opt = canonical_path::canonicalize(&raw).ok();
        let target = canonical_opt.clone().unwrap_or_else(|| raw.clone());
        failed
            .paths
            .insert(raw.clone(), WatchedPathState::inspect(&raw));
        failed
            .declared_path_targets
            .insert(raw.clone(), canonical_opt);
        root_local_raw_paths.push((raw, target.clone()));
        Ok::<PathBuf, ResolveError>(target)
    })?;
    let mut root_pinned_libraries: BTreeSet<LibraryName> =
        root_edges.iter().map(|edge| edge.library.clone()).collect();
    root_pinned_libraries.extend(root_overrides.keys().cloned());
    let mut root_spec = RootSpec::new(root_edges).with_project_dir(root_dir.clone());
    for (library, pin) in root_overrides {
        root_spec = root_spec.with_override(library, pin);
    }
    let mut provider =
        SourceMetadataProvider::new(git_resolver, maven_resolver, root_pinned_libraries);
    if let Some(absent_src) = root_absent_default {
        provider.absent_default_dirs.insert(absent_src);
    }
    if let Some(target) = canonical_manifest_target {
        provider
            .declared_path_targets
            .insert((declared_manifest, target.clone()));
        provider
            .declared_path_targets
            .insert((canonical_manifest.clone(), target));
    }
    for (raw, target) in root_local_raw_paths {
        provider
            .local_edge_raw_paths
            .entry(target)
            .or_default()
            .insert(raw);
    }
    let graph = match dependency_graph::resolve_graph(&root_spec, &mut provider) {
        Ok(graph) => graph,
        Err(graph_err) => {
            failed.merge(std::mem::take(&mut provider.observed_inputs));
            if let GraphResolveErrorKind::Cycle { via, .. } = graph_err.kind()
                && let Some(confinement_err) = provider.deferred_error_for_chain(via)
                && let Some(child) = via.last()
            {
                return Err(GraphResolveError::from(GraphResolveErrorKind::Metadata {
                    library: child.library.clone(),
                    coordinate: child.selected_coordinate.clone(),
                    via: via.clone(),
                    source: MetadataLoadError::Git(confinement_err),
                })
                .into());
            }
            return Err(graph_err.into());
        }
    };

    // Catch escaping :local/root edges on duplicate transitive paths whose
    // target directory was already loaded earlier via another unpinned branch.
    for selected in graph.libraries() {
        if selected.selection != SelectionReason::Transitive {
            continue;
        }
        for chain in selected.all_via() {
            if let Some(confinement_err) = provider.deferred_error_for_chain(chain) {
                failed.merge(std::mem::take(&mut provider.observed_inputs));
                return Err(GraphResolveError::from(GraphResolveErrorKind::Metadata {
                    library: selected.library.clone(),
                    coordinate: selected.coordinate.clone(),
                    via: chain.to_vec(),
                    source: MetadataLoadError::Git(confinement_err),
                })
                .into());
            }
        }
    }

    let mut source_roots = Vec::new();
    let mut source_root_entries: Vec<SourceRootEntry> = Vec::new();
    let mut entry_indices: BTreeMap<PathBuf, usize> = BTreeMap::new();
    for (root, declaration, alias) in root_declared {
        let (declared_path, defaulted) = match declaration {
            PathDeclaration::Explicit { declared_path, .. } => (declared_path, false),
            PathDeclaration::ManifestDefault { .. } | PathDeclaration::SourceOnlyDefault => {
                (DEFAULT_SOURCE_PATH.to_owned(), true)
            }
        };
        provider.required_dirs.insert(root.clone());
        provider.declared_path_targets.insert((
            lexical_normalize(&root_dir.join(&declared_path)),
            root.clone(),
        ));
        let origin = SourceRootOrigin::ProjectManifest {
            manifest: canonical_manifest.clone(),
            declared_path,
            defaulted,
            alias,
        };
        if let Some(&idx) = entry_indices.get(&root) {
            source_root_entries[idx].record_additional(origin);
        } else {
            let idx = source_root_entries.len();
            entry_indices.insert(root.clone(), idx);
            source_roots.push(root.clone());
            source_root_entries.push(SourceRootEntry::new(root, origin));
        }
    }
    let mut library_notes: BTreeMap<LibraryName, LibrarySourceNote> = BTreeMap::new();
    for selected in graph.libraries() {
        if let ResolvedCoordinate::Local(dir) = &selected.coordinate
            && let Some(raw_paths) = provider.local_edge_raw_paths.get(dir)
        {
            for raw in raw_paths {
                provider
                    .declared_path_targets
                    .insert((raw.clone(), dir.clone()));
            }
        }
        let key = (selected.library.clone(), selected.coordinate.clone());
        if let Some(&note) = provider.library_notes.get(&key) {
            library_notes.insert(selected.library.clone(), note);
        }
        if let Some(lib_roots) = provider.selected_roots.get(&key) {
            for (root, detail) in lib_roots {
                let origin = SourceRootOrigin::Library {
                    library: selected.library.clone(),
                    coordinate: selected.coordinate.clone(),
                    detail: detail.clone(),
                };
                if let Some(&idx) = entry_indices.get(root) {
                    source_root_entries[idx].record_additional(origin);
                } else {
                    let idx = source_root_entries.len();
                    entry_indices.insert(root.clone(), idx);
                    source_roots.push(root.clone());
                    source_root_entries.push(SourceRootEntry::new(root.clone(), origin));
                }
            }
        }
    }

    let absent_default_dirs: Vec<PathBuf> = provider.absent_default_dirs.into_iter().collect();
    let declared_path_targets: Vec<(PathBuf, PathBuf)> =
        provider.declared_path_targets.into_iter().collect();

    let resolved = ResolvedDependencies {
        root_manifest: canonical_manifest,
        root_dir,
        active_aliases: root_manifest.active_aliases().to_vec(),
        graph,
        source_roots,
        source_root_entries,
        library_notes,
        absent_default_dirs: absent_default_dirs.clone(),
        declared_path_targets: declared_path_targets.clone(),
    };

    if let (Some(cache_dir), Some(slot)) = (resolution_cache_dir, slot_key) {
        for pom_path in provider.pom_resolver.loaded_pom_paths() {
            record_file_stamp(&mut provider.required_files, pom_path.clone());
            let prov = MavenResolver::provenance_path_for(&pom_path);
            if prov.is_file() {
                record_file_stamp(&mut provider.required_files, prov);
            }
        }
        let validation = ValidationInputs {
            root_manifest_sha256: root_sha,
            local_manifests: provider.local_manifests.into_iter().collect(),
            absent_local_manifests: provider.absent_local_manifests.into_iter().collect(),
            absent_default_dirs,
            declared_path_targets,
            required_dirs: provider.required_dirs.into_iter().collect(),
            required_files: provider.required_files.into_values().collect(),
        };
        resolution_cache::store_best_effort(&cache_dir, &slot, &validation, &resolved);
    }

    Ok(ResolvedManifestOutcome {
        resolved,
        cache_status: ResolutionCacheStatus::Resolved,
    })
}

fn manifest_roots_with_origins(
    roots: Vec<PathBuf>,
    manifest: &LibraryManifest,
    is_git: bool,
) -> Vec<(PathBuf, LibraryRootOrigin)> {
    let make_origin = |declared_path: String, defaulted: bool| {
        if is_git {
            LibraryRootOrigin::GitManifest {
                declared_path,
                defaulted,
            }
        } else {
            LibraryRootOrigin::LocalManifest {
                declared_path,
                defaulted,
            }
        }
    };
    if manifest.paths_defaulted() {
        roots
            .into_iter()
            .map(|path| (path, make_origin(DEFAULT_SOURCE_PATH.to_owned(), true)))
            .collect()
    } else {
        roots
            .into_iter()
            .zip(manifest.paths())
            .map(|(path, entry)| (path, make_origin(entry.path.clone(), false)))
            .collect()
    }
}

/// Resolve an activated manifest (if any) and merge its source roots with
/// `project_roots`.
///
/// When `activation` is [`Activation::Off`], returns `project_roots` untouched
/// without touching the filesystem or reading any `deps.edn`.
pub fn resolve_and_merge_roots(
    project_roots: Vec<PathBuf>,
    activation: &Activation,
) -> Result<(Vec<PathBuf>, Option<ResolvedDependencies>), ResolveError> {
    resolve_and_merge_roots_with_options(project_roots, activation, &ResolveOptions::default())
}

/// Like [`resolve_and_merge_roots`], with explicit [`ResolveOptions`].
pub fn resolve_and_merge_roots_with_options(
    project_roots: Vec<PathBuf>,
    activation: &Activation,
    options: &ResolveOptions,
) -> Result<(Vec<PathBuf>, Option<ResolvedDependencies>), ResolveError> {
    let Activation::Manifest { manifest, aliases } = activation else {
        return Ok((project_roots, None));
    };
    let mut effective_options = options.clone();
    if !aliases.is_empty() {
        effective_options.aliases = aliases.clone();
    }
    let resolved = resolve_manifest_with_options(manifest, &effective_options)?;
    let merged = merge_source_roots(project_roots, resolved.source_roots.iter().cloned());
    Ok((merged, Some(resolved)))
}

/// Like [`resolve_and_merge_roots`], also returning any filesystem inputs
/// observed before an error so a running watch can detect fixes and retry.
pub fn resolve_and_merge_roots_with_watch_inputs(
    project_roots: Vec<PathBuf>,
    activation: &Activation,
) -> Result<(Vec<PathBuf>, Option<ResolvedDependencies>), (ResolveError, FailedWatchInputs)> {
    let Activation::Manifest { manifest, aliases } = activation else {
        return Ok((project_roots, None));
    };
    let mut options = ResolveOptions::default();
    if !aliases.is_empty() {
        options.aliases = aliases.clone();
    }
    let outcome = resolve_manifest_cached_with_watch_inputs(manifest, &options)?;
    let merged = merge_source_roots(project_roots, outcome.resolved.source_roots.iter().cloned());
    Ok((merged, Some(outcome.resolved)))
}
