//! Opt-in source dependency activation, graph-backed local and pinned Git
//! resolution, and deterministic source-root merging shared across CLI commands.
//!
//! Dependency resolution never activates implicitly just because a `deps.edn`
//! file is present. Callers combine project configuration (`:deps true` in
//! `light-cljs.edn`, including `LIGHT_CLJS` overlays) with CLI flags
//! (`--deps`, `--deps-file PATH`, `--no-deps`) through [`select_activation`]
//! and merge project and resolved roots through [`resolve_and_merge_roots`].

use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fmt, io,
    path::{Component, Path, PathBuf},
};

use crate::{
    canonical_path,
    dependency_graph::{
        self, CoordinateMetadata, GraphResolveError, MetadataProvider, ResolvedCoordinate,
        ResolvedGraph, RootSpec, edges_from_manifest,
    },
    git_resolver::{
        GitResolveError, GitResolveErrorKind, GitResolver, check_confined_relative_candidate,
        resolve_confined_manifest_source_roots,
    },
    library_manifest::{DEFAULT_SOURCE_PATH, FILE_NAME, LibraryManifest, LibraryName},
    local_resolver::{
        LibraryOwner, LocalResolveError, LocalResolveErrorKind, canonicalize_manifest_path,
        resolve_manifest_source_roots,
    },
};

/// CLI dependency-resolution flags shared across commands (`--deps`,
/// `--deps-file PATH`, `--no-deps`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum DepsFlag {
    /// No CLI flag was given; defer to project config (or off when none).
    #[default]
    Unset,
    /// `--deps`: resolve `deps.edn` relative to the active base directory.
    Enabled,
    /// `--deps-file PATH`: resolve `PATH` relative to the active base directory.
    File(PathBuf),
    /// `--no-deps`: explicitly disable dependency resolution, overriding `:deps true`.
    Disabled,
}

impl DepsFlag {
    /// Consume `flag` (and its value when `--deps-file`) if it belongs to the
    /// dependency activation flag family.
    pub fn accept(
        &mut self,
        flag: &str,
        args: &mut impl Iterator<Item = OsString>,
    ) -> Result<bool, String> {
        match flag {
            "--deps" => match self {
                Self::Disabled => return Err("--deps and --no-deps exclude each other".into()),
                Self::File(_) => return Err("--deps and --deps-file exclude each other".into()),
                Self::Unset | Self::Enabled => *self = Self::Enabled,
            },
            "--no-deps" => match self {
                Self::Enabled => return Err("--deps and --no-deps exclude each other".into()),
                Self::File(_) => return Err("--deps-file and --no-deps exclude each other".into()),
                Self::Unset | Self::Disabled => *self = Self::Disabled,
            },
            "--deps-file" => match self {
                Self::Disabled => {
                    return Err("--deps-file and --no-deps exclude each other".into());
                }
                Self::Enabled => return Err("--deps and --deps-file exclude each other".into()),
                Self::File(_) => return Err("--deps-file may only be given once".into()),
                Self::Unset => {
                    let value = args
                        .next()
                        .ok_or_else(|| "--deps-file requires a path".to_owned())?;
                    if value.is_empty() {
                        return Err("--deps-file requires a nonempty path".into());
                    }
                    *self = Self::File(PathBuf::from(value));
                }
            },
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Whether the user explicitly requested dependency resolution on the CLI.
    pub fn is_enabled_explicitly(&self) -> bool {
        matches!(self, Self::Enabled | Self::File(_))
    }

    /// Whether the user explicitly disabled dependency resolution on the CLI.
    pub fn is_disabled(&self) -> bool {
        matches!(self, Self::Disabled)
    }

    /// Whether any CLI dependency flag was supplied.
    pub fn is_set(&self) -> bool {
        !matches!(self, Self::Unset)
    }
}

/// Effective dependency resolution activation after applying precedence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Activation {
    /// Dependency resolution is inactive; no `deps.edn` will be read.
    Off,
    /// Dependency resolution is active and reads the manifest at this path.
    Manifest(PathBuf),
}

impl Activation {
    pub fn is_active(&self) -> bool {
        matches!(self, Self::Manifest(_))
    }

    pub fn manifest_path(&self) -> Option<&Path> {
        match self {
            Self::Off => None,
            Self::Manifest(path) => Some(path.as_path()),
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

/// Determine whether dependency resolution is active and which manifest path
/// it reads.
///
/// Precedence (highest to lowest):
/// 1. CLI `--no-deps` -> [`Activation::Off`]
/// 2. CLI `--deps-file PATH` -> [`Activation::Manifest`] resolved under `base_dir`
/// 3. CLI `--deps` -> [`Activation::Manifest`] for `deps.edn` under `base_dir`
/// 4. Project config `:deps true` (including `LIGHT_CLJS` overlay) ->
///    [`Activation::Manifest`] for `deps.edn` under `base_dir`
/// 5. Default -> [`Activation::Off`]
pub fn select_activation(config_deps_enabled: bool, cli: &DepsFlag, base_dir: &Path) -> Activation {
    match cli {
        DepsFlag::Disabled => Activation::Off,
        DepsFlag::File(path) => Activation::Manifest(resolve_under(base_dir, path)),
        DepsFlag::Enabled => Activation::Manifest(resolve_under(base_dir, Path::new(FILE_NAME))),
        DepsFlag::Unset => {
            if config_deps_enabled {
                Activation::Manifest(resolve_under(base_dir, Path::new(FILE_NAME)))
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

/// Result of resolving an active `deps.edn` manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDependencies {
    /// Canonical path to the resolved root `deps.edn` manifest.
    pub root_manifest: PathBuf,
    /// Canonical directory containing the root `deps.edn` manifest.
    pub root_dir: PathBuf,
    /// Selected dependency graph (pins, exclusions, cycle and conflict checks).
    pub graph: ResolvedGraph,
    /// Deduplicated canonical source roots from the root manifest's `:paths`
    /// followed by each selected library's source roots, in deterministic order.
    pub source_roots: Vec<PathBuf>,
}

impl ResolvedDependencies {
    pub fn source_roots(&self) -> &[PathBuf] {
        &self.source_roots
    }
}

/// Options controlling external source dependency resolution (such as an
/// isolated cache directory or custom Git executable).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ResolveOptions {
    /// Override the Git dependency cache directory (`<dir>/v1/...`). When
    /// `None`, uses [`GitResolver::from_env`].
    pub git_cache_dir: Option<PathBuf>,
    /// Override the `git` executable invoked on Git cache misses.
    pub git_program: Option<OsString>,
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
}

/// Error returned while loading metadata for a selected coordinate during
/// dependency graph resolution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MetadataLoadError {
    Local(LocalResolveError),
    Git(GitResolveError),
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

struct SourceMetadataProvider {
    git_resolver: GitResolver,
    /// Cached canonical source roots for each loaded `(library, coordinate)`.
    selected_roots: BTreeMap<(LibraryName, ResolvedCoordinate), Vec<PathBuf>>,
    /// Cached canonical source roots for each loaded canonical local directory
    /// (keyed together with optional confining checkout directory).
    local_roots: BTreeMap<(PathBuf, Option<PathBuf>), Vec<PathBuf>>,
    /// Cached outgoing dependency edges for each loaded canonical local directory.
    local_edges: BTreeMap<(PathBuf, Option<PathBuf>), Vec<dependency_graph::DependencyEdge>>,
    /// Maps a `:local/root` directory reached from inside a Git checkout to the
    /// canonical checkout tree root that confines its paths.
    confined_local_dirs: BTreeMap<PathBuf, PathBuf>,
}

impl SourceMetadataProvider {
    fn new(options: &ResolveOptions) -> Self {
        Self {
            git_resolver: options.git_resolver(),
            selected_roots: BTreeMap::new(),
            local_roots: BTreeMap::new(),
            local_edges: BTreeMap::new(),
            confined_local_dirs: BTreeMap::new(),
        }
    }

    fn load_local(
        &mut self,
        library: &LibraryName,
        dir: &Path,
    ) -> Result<(Vec<PathBuf>, Vec<dependency_graph::DependencyEdge>), MetadataLoadError> {
        let confinement = self.confined_local_dirs.get(dir).cloned();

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
        if let (Some(roots), Some(edges)) = (
            self.local_roots.get(&cache_key),
            self.local_edges.get(&cache_key),
        ) {
            return Ok((roots.clone(), edges.clone()));
        }

        let manifest_path = canonical_dir.join(FILE_NAME);
        let (roots, edges) = match std::fs::symlink_metadata(&manifest_path) {
            Ok(_) => {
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
                    manifest_path
                };
                let manifest =
                    LibraryManifest::read(&manifest_to_read).map_err(LocalResolveError::from)?;
                let roots = if let Some(checkout_dir) = &confinement {
                    resolve_confined_manifest_source_roots(
                        &LibraryOwner::Library(library.clone()),
                        checkout_dir,
                        &canonical_dir,
                        &manifest,
                    )?
                } else {
                    let declared = resolve_manifest_source_roots(
                        &LibraryOwner::Library(library.clone()),
                        &canonical_dir,
                        &manifest,
                        &[],
                    )?;
                    declared.into_iter().map(|(path, _)| path).collect()
                };
                let mut child_confinements = Vec::new();
                let edges = edges_from_manifest(&manifest, |_, local_root| {
                    if let Some(checkout_dir) = &confinement {
                        let target = check_confined_relative_candidate(
                            ":local/root",
                            checkout_dir,
                            &canonical_dir,
                            local_root,
                        )?;
                        child_confinements.push((target.clone(), checkout_dir.clone()));
                        Ok::<PathBuf, MetadataLoadError>(target)
                    } else {
                        Ok(resolve_local_candidate(&canonical_dir, local_root))
                    }
                })?;
                for (target, checkout_dir) in child_confinements {
                    self.confined_local_dirs.insert(target, checkout_dir);
                }
                (roots, edges)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let src_path = canonical_dir.join(DEFAULT_SOURCE_PATH);
                match std::fs::metadata(&src_path) {
                    Ok(meta) if meta.is_dir() => {
                        let canonical_src =
                            canonical_path::canonicalize(&src_path).map_err(|error| {
                                LocalResolveError::from(LocalResolveErrorKind::Io {
                                    path: src_path,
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
                        (vec![canonical_src], Vec::new())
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

        self.local_roots.insert(cache_key.clone(), roots.clone());
        self.local_edges.insert(cache_key, edges.clone());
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
        let (roots, edges) = match coordinate {
            ResolvedCoordinate::Local(dir) => self.load_local(library, dir)?,
            ResolvedCoordinate::Git(git) => {
                let resolved = self.git_resolver.resolve_library(library, git)?;
                let mut child_confinements = Vec::new();
                let edges = match &resolved.manifest {
                    Some(manifest) => edges_from_manifest(manifest, |_, local_root| {
                        let target = check_confined_relative_candidate(
                            ":local/root",
                            &resolved.checkout.checkout_dir,
                            &resolved.checkout.library_dir,
                            local_root,
                        )?;
                        child_confinements
                            .push((target.clone(), resolved.checkout.checkout_dir.clone()));
                        Ok::<PathBuf, MetadataLoadError>(target)
                    })?,
                    None => Vec::new(),
                };
                for (target, checkout_dir) in child_confinements {
                    self.confined_local_dirs.insert(target, checkout_dir);
                }
                (resolved.source_roots, edges)
            }
            other @ ResolvedCoordinate::Maven(_) => {
                return Err(MetadataLoadError::UnsupportedCoordinate {
                    coordinate: other.clone(),
                });
            }
        };

        self.selected_roots
            .insert((library.clone(), coordinate.clone()), roots);
        Ok(CoordinateMetadata::new(edges))
    }
}

/// Resolve a root `deps.edn` manifest using [`dependency_graph::resolve_graph`]
/// and collect deterministic, deduplicated canonical source roots for the root
/// project and every selected library.
pub fn resolve_manifest(manifest_path: &Path) -> Result<ResolvedDependencies, ResolveError> {
    resolve_manifest_with_options(manifest_path, &ResolveOptions::default())
}

/// Like [`resolve_manifest`], with explicit [`ResolveOptions`] (such as an
/// isolated Git cache directory).
pub fn resolve_manifest_with_options(
    manifest_path: &Path,
    options: &ResolveOptions,
) -> Result<ResolvedDependencies, ResolveError> {
    let (canonical_manifest, root_dir) = canonicalize_manifest_path(manifest_path)?;
    let root_manifest =
        LibraryManifest::read(&canonical_manifest).map_err(LocalResolveError::from)?;
    let root_declared =
        resolve_manifest_source_roots(&LibraryOwner::Project, &root_dir, &root_manifest, &[])?;

    let root_edges = edges_from_manifest(&root_manifest, |_, local_root| {
        Ok::<PathBuf, ResolveError>(resolve_local_candidate(&root_dir, local_root))
    })?;
    let root_spec = RootSpec::new(root_edges).with_project_dir(root_dir.clone());
    let mut provider = SourceMetadataProvider::new(options);
    let graph = dependency_graph::resolve_graph(&root_spec, &mut provider)?;

    let mut source_roots = Vec::new();
    let mut seen = BTreeSet::new();
    for (root, _) in root_declared {
        if seen.insert(root.clone()) {
            source_roots.push(root);
        }
    }
    for selected in graph.libraries() {
        if let Some(lib_roots) = provider
            .selected_roots
            .get(&(selected.library.clone(), selected.coordinate.clone()))
        {
            for root in lib_roots {
                if seen.insert(root.clone()) {
                    source_roots.push(root.clone());
                }
            }
        }
    }

    Ok(ResolvedDependencies {
        root_manifest: canonical_manifest,
        root_dir,
        graph,
        source_roots,
    })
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
    let Activation::Manifest(manifest_path) = activation else {
        return Ok((project_roots, None));
    };
    let resolved = resolve_manifest_with_options(manifest_path, options)?;
    let merged = merge_source_roots(project_roots, resolved.source_roots.iter().cloned());
    Ok((merged, Some(resolved)))
}
