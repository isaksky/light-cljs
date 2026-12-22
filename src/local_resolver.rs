//! Local source library resolution (`:local/root`) with canonical path
//! deduplication, cycle detection, and deterministic provenance.
//!
//! Resolves `:local/root` relative to each declaring `deps.edn` manifest and
//! `:paths` relative to its owning library directory. Local directories without
//! a `deps.edn` are supported as source-only libraries when they contain a
//! `src` directory.

use std::{
    collections::BTreeMap,
    fmt, io,
    path::{Path, PathBuf},
};

use crate::{
    canonical_path,
    library_manifest::{
        Coordinate, DEFAULT_SOURCE_PATH, Dependency, FILE_NAME, LibraryManifest, LibraryName,
        ManifestError, ManifestSpan,
    },
};

/// Identifies either the root project being resolved or a resolved local
/// library dependency.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum LibraryOwner {
    /// The root project manifest passed to the resolver.
    Project,
    /// A local library dependency identified by its qualified library name.
    Library(LibraryName),
}

impl fmt::Display for LibraryOwner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Project => f.write_str("project"),
            Self::Library(name) => write!(f, "{name}"),
        }
    }
}

/// How a local library directory was described on disk.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum LibrarySource {
    /// Loaded from a `deps.edn` manifest inside the library directory.
    Manifest(PathBuf),
    /// A source-only directory with no `deps.edn`, using its `src` directory.
    SourceOnly,
}

/// One edge in the dependency chain that introduced a local library.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct DependencyStep {
    /// The qualified library name declared on this edge.
    pub library: LibraryName,
    /// The `:local/root` string as written in the declaring manifest.
    pub declared_root: String,
    /// The declaring manifest file that named this dependency.
    pub declared_in: PathBuf,
    /// Location of the dependency's coordinate in `declared_in`.
    pub span: ManifestSpan,
}

/// How a source root path was declared inside its owning library.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum PathDeclaration {
    /// Explicitly listed in `:paths` in the library's `deps.edn`.
    Explicit {
        declared_path: String,
        manifest: PathBuf,
        span: ManifestSpan,
    },
    /// Defaulted to `"src"` because `:paths` was omitted from `deps.edn`.
    ManifestDefault { manifest: PathBuf },
    /// Defaulted to `"src"` because the local library has no `deps.edn`.
    SourceOnlyDefault,
}

impl fmt::Display for PathDeclaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Explicit {
                declared_path,
                manifest,
                span,
            } => {
                let (line, col) = span.line_column();
                write!(f, "{declared_path:?}, {}:{line}:{col}", manifest.display())
            }
            Self::ManifestDefault { manifest } => {
                write!(f, "default {DEFAULT_SOURCE_PATH:?}, {}", manifest.display())
            }
            Self::SourceOnlyDefault => write!(f, "source-only {DEFAULT_SOURCE_PATH:?}"),
        }
    }
}

/// Provenance explaining why a source root is present in the resolved graph.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct RootProvenance {
    /// The project or library that owns this source root.
    pub owner: LibraryOwner,
    /// Canonical root directory of the owning project or library.
    pub library_dir: PathBuf,
    /// Dependency chain from the root project to the owning library
    /// (empty for the root project itself).
    pub via: Vec<DependencyStep>,
    /// How this source path was declared by its owning library.
    pub declaration: PathDeclaration,
}

impl fmt::Display for RootProvenance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.via.is_empty() {
            write!(f, "{} ({})", self.owner, self.declaration)
        } else {
            write!(f, "{} ({})", format_via(&self.via), self.declaration)
        }
    }
}

/// A canonical, deduplicated source root ready for
/// [`crate::source_provider::FileSourceProvider`], together with its provenance.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedSourceRoot {
    /// Canonical filesystem path to this source directory.
    pub path: PathBuf,
    /// Primary (first-discovered in deterministic order) provenance for this root.
    pub provenance: RootProvenance,
    /// Additional provenance records if the same canonical source root was
    /// reached through another path, symlink, or diamond edge.
    pub duplicate_provenance: Vec<RootProvenance>,
}

impl ResolvedSourceRoot {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Iterate over every provenance record for this root, starting with the
    /// primary record.
    pub fn all_provenance(&self) -> impl Iterator<Item = &RootProvenance> {
        std::iter::once(&self.provenance).chain(self.duplicate_provenance.iter())
    }
}

/// One resolved project or local library in deterministic traversal order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedLocalLibrary {
    pub owner: LibraryOwner,
    /// Canonical directory of the project or local library.
    pub dir: PathBuf,
    pub source: LibrarySource,
    /// Deduplicated canonical source roots contributed directly by this library,
    /// in declaration order.
    pub source_roots: Vec<PathBuf>,
    /// Primary dependency chain from the root project (empty for the root project).
    pub via: Vec<DependencyStep>,
    /// Additional dependency chains that resolved to this same canonical library.
    pub duplicate_via: Vec<Vec<DependencyStep>>,
}

/// Deterministic result of resolving a root `deps.edn` manifest and all of its
/// transitive local libraries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedLocalLibraries {
    /// Canonical path to the root `deps.edn` manifest.
    pub root_manifest: PathBuf,
    /// Canonical directory of the root project.
    pub root_dir: PathBuf,
    /// Deduplicated canonical source roots in deterministic order, each with provenance.
    pub roots: Vec<ResolvedSourceRoot>,
    /// Resolved project and local libraries in deterministic order.
    pub libraries: Vec<ResolvedLocalLibrary>,
}

impl ResolvedLocalLibraries {
    /// Deduplicated canonical source root paths in deterministic order.
    pub fn root_paths(&self) -> Vec<PathBuf> {
        self.roots.iter().map(|root| root.path.clone()).collect()
    }

    pub fn roots(&self) -> &[ResolvedSourceRoot] {
        &self.roots
    }

    pub fn libraries(&self) -> &[ResolvedLocalLibrary] {
        &self.libraries
    }
}

/// One node in a reported local dependency cycle.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct CycleNode {
    pub owner: LibraryOwner,
    pub dir: PathBuf,
}

impl fmt::Display for CycleNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.owner, self.dir.display())
    }
}

/// An error resolving local libraries or their source roots.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalResolveError(Box<LocalResolveErrorKind>);

impl LocalResolveError {
    pub fn kind(&self) -> &LocalResolveErrorKind {
        &self.0
    }

    pub fn into_kind(self) -> LocalResolveErrorKind {
        *self.0
    }
}

impl From<LocalResolveErrorKind> for LocalResolveError {
    fn from(kind: LocalResolveErrorKind) -> Self {
        Self(Box::new(kind))
    }
}

impl From<ManifestError> for LocalResolveError {
    fn from(error: ManifestError) -> Self {
        Self(Box::new(LocalResolveErrorKind::Manifest(error)))
    }
}

impl fmt::Display for LocalResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for LocalResolveError {}

/// Detailed variant of a [`LocalResolveError`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LocalResolveErrorKind {
    /// Reading or decoding a `deps.edn` manifest failed.
    Manifest(ManifestError),

    /// Cannot inspect or canonicalize a filesystem path.
    Io { path: PathBuf, message: String },

    /// A declared `:local/root` path does not exist.
    MissingLocalRoot {
        library: LibraryName,
        declared_root: String,
        resolved_path: PathBuf,
        manifest: PathBuf,
        span: ManifestSpan,
        via: Vec<DependencyStep>,
    },

    /// A declared `:local/root` exists, but is not a directory.
    LocalRootNotDirectory {
        library: LibraryName,
        declared_root: String,
        resolved_path: PathBuf,
        manifest: PathBuf,
        span: ManifestSpan,
        via: Vec<DependencyStep>,
    },

    /// A source-only local library (no `deps.edn`) has no `src` directory.
    MissingSourceOnlySrc {
        library: LibraryName,
        library_dir: PathBuf,
        expected_src: PathBuf,
        manifest: PathBuf,
        span: ManifestSpan,
        via: Vec<DependencyStep>,
    },

    /// An explicit `:paths` entry does not exist.
    MissingSourceRoot {
        owner: LibraryOwner,
        declared_path: String,
        resolved_path: PathBuf,
        manifest: PathBuf,
        span: ManifestSpan,
        via: Vec<DependencyStep>,
    },

    /// A source root path exists, but is not a directory.
    SourceRootNotDirectory {
        owner: LibraryOwner,
        declared_path: String,
        resolved_path: PathBuf,
        manifest: Option<PathBuf>,
        span: Option<ManifestSpan>,
        via: Vec<DependencyStep>,
    },

    /// A cycle in local library dependencies.
    Cycle {
        /// Nodes from the start of the cycle back to the repeated node, inclusive.
        cycle: Vec<CycleNode>,
        /// Full chain from the root project to the cycle-closing edge.
        via: Vec<DependencyStep>,
        /// The manifest and span where the cycle-closing edge was declared.
        manifest: PathBuf,
        span: ManifestSpan,
    },

    /// The same library name resolved to two different canonical local directories.
    ConflictingLocalRoot {
        library: LibraryName,
        first_dir: PathBuf,
        first_via: Vec<DependencyStep>,
        second_dir: PathBuf,
        second_via: Vec<DependencyStep>,
    },

    /// A non-local coordinate (`:git/url` or `:mvn/version`) was encountered
    /// during local-only resolution.
    UnsupportedCoordinate {
        library: LibraryName,
        coordinate: Coordinate,
        manifest: PathBuf,
        span: ManifestSpan,
        via: Vec<DependencyStep>,
    },
}

impl fmt::Display for LocalResolveErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manifest(error) => write!(f, "{error}"),
            Self::Io { path, message } => write!(f, "{}: {message}", path.display()),
            Self::MissingLocalRoot {
                library,
                declared_root,
                resolved_path,
                manifest,
                span,
                via,
            } => {
                let (line, col) = span.line_column();
                write!(
                    f,
                    "{}:{line}:{col}: local root {declared_root:?} for {library} does not exist \
                     (resolved to {})",
                    manifest.display(),
                    resolved_path.display()
                )?;
                write_via_suffix(f, via)
            }
            Self::LocalRootNotDirectory {
                library,
                declared_root,
                resolved_path,
                manifest,
                span,
                via,
            } => {
                let (line, col) = span.line_column();
                write!(
                    f,
                    "{}:{line}:{col}: local root {declared_root:?} for {library} is not a directory \
                     (resolved to {})",
                    manifest.display(),
                    resolved_path.display()
                )?;
                write_via_suffix(f, via)
            }
            Self::MissingSourceOnlySrc {
                library,
                library_dir,
                expected_src,
                manifest,
                span,
                via,
            } => {
                let (line, col) = span.line_column();
                write!(
                    f,
                    "{}:{line}:{col}: local library {library} at {} has no {FILE_NAME} and no \
                     {DEFAULT_SOURCE_PATH} directory (expected {})",
                    manifest.display(),
                    library_dir.display(),
                    expected_src.display()
                )?;
                write_via_suffix(f, via)
            }
            Self::MissingSourceRoot {
                owner,
                declared_path,
                resolved_path,
                manifest,
                span,
                via,
            } => {
                let (line, col) = span.line_column();
                write!(
                    f,
                    "{}:{line}:{col}: source path {declared_path:?} for {owner} does not exist \
                     (resolved to {})",
                    manifest.display(),
                    resolved_path.display()
                )?;
                write_via_suffix(f, via)
            }
            Self::SourceRootNotDirectory {
                owner,
                declared_path,
                resolved_path,
                manifest,
                span,
                via,
            } => {
                match (manifest, span) {
                    (Some(path), Some(span)) => {
                        let (line, col) = span.line_column();
                        write!(f, "{}:{line}:{col}: ", path.display())?;
                    }
                    (Some(path), None) => {
                        write!(f, "{}: ", path.display())?;
                    }
                    (None, _) => {
                        if let Some(step) = via.last() {
                            let (line, col) = step.span.line_column();
                            write!(f, "{}:{line}:{col}: ", step.declared_in.display())?;
                        }
                    }
                }
                write!(
                    f,
                    "source path {declared_path:?} for {owner} is not a directory (resolved to {})",
                    resolved_path.display()
                )?;
                write_via_suffix(f, via)
            }
            Self::Cycle {
                cycle,
                via,
                manifest,
                span,
            } => {
                let (line, col) = span.line_column();
                write!(
                    f,
                    "{}:{line}:{col}: local dependency cycle: ",
                    manifest.display()
                )?;
                for (index, node) in cycle.iter().enumerate() {
                    if index > 0 {
                        f.write_str(" -> ")?;
                    }
                    write!(f, "{node}")?;
                }
                if !matches!(
                    cycle.first(),
                    Some(CycleNode {
                        owner: LibraryOwner::Project,
                        ..
                    })
                ) && !via.is_empty()
                {
                    write!(f, " (via {})", format_via(via))?;
                }
                Ok(())
            }
            Self::ConflictingLocalRoot {
                library,
                first_dir,
                first_via,
                second_dir,
                second_via,
            } => write!(
                f,
                "conflicting local roots for {library}: {} (via {}) vs {} (via {})",
                first_dir.display(),
                format_via(first_via),
                second_dir.display(),
                format_via(second_via)
            ),
            Self::UnsupportedCoordinate {
                library,
                coordinate,
                manifest,
                span,
                via,
            } => {
                let (line, col) = span.line_column();
                let kind = match coordinate {
                    Coordinate::Local(_) => "local",
                    Coordinate::Git(_) => "Git",
                    Coordinate::Maven(_) => "Maven",
                };
                write!(
                    f,
                    "{}:{line}:{col}: {kind} dependency {library} is not supported by the local \
                     library resolver",
                    manifest.display()
                )?;
                write_via_suffix(f, via)
            }
        }
    }
}

fn format_via(via: &[DependencyStep]) -> String {
    let mut out = String::from("project");
    for step in via {
        out.push_str(" -> ");
        out.push_str(&step.library.to_string());
    }
    out
}

fn write_via_suffix(f: &mut fmt::Formatter<'_>, via: &[DependencyStep]) -> fmt::Result {
    if via.is_empty() {
        Ok(())
    } else {
        write!(f, " (via {})", format_via(via))
    }
}

/// Resolve a root `deps.edn` manifest and all of its transitive `:local/root`
/// libraries into deterministic canonical source roots with provenance.
pub fn resolve_manifest(manifest_path: &Path) -> Result<ResolvedLocalLibraries, LocalResolveError> {
    let (canonical_manifest, root_dir) = canonicalize_manifest_path(manifest_path)?;
    let manifest = LibraryManifest::read(&canonical_manifest)?;

    let mut resolver = Resolver::new();
    resolver.visit_manifest(
        LibraryOwner::Project,
        root_dir.clone(),
        manifest,
        Vec::new(),
    )?;

    Ok(ResolvedLocalLibraries {
        root_manifest: canonical_manifest,
        root_dir,
        roots: resolver.roots,
        libraries: resolver.libraries,
    })
}

/// Resolve the `deps.edn` manifest inside `project_dir` and all of its
/// transitive `:local/root` libraries.
pub fn resolve_project_dir(
    project_dir: &Path,
) -> Result<ResolvedLocalLibraries, LocalResolveError> {
    resolve_manifest(&project_dir.join(FILE_NAME))
}

pub(crate) fn canonicalize_manifest_path(
    manifest_path: &Path,
) -> Result<(PathBuf, PathBuf), LocalResolveError> {
    match std::fs::metadata(manifest_path) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => {
            return Err(LocalResolveErrorKind::Manifest(ManifestError {
                path: manifest_path.to_owned(),
                location: None,
                message: "manifest path is not a file".to_owned(),
            })
            .into());
        }
        Err(error) => {
            return Err(LocalResolveErrorKind::Manifest(ManifestError {
                path: manifest_path.to_owned(),
                location: None,
                message: format!("cannot read manifest file: {error}"),
            })
            .into());
        }
    }
    let parent = match manifest_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let canonical_dir = canonical_path::canonicalize(parent).map_err(|error| {
        LocalResolveError::from(LocalResolveErrorKind::Io {
            path: parent.to_owned(),
            message: format!("cannot canonicalize manifest directory: {error}"),
        })
    })?;
    let file_name = manifest_path.file_name().ok_or_else(|| {
        LocalResolveError::from(LocalResolveErrorKind::Manifest(ManifestError {
            path: manifest_path.to_owned(),
            location: None,
            message: "manifest path has no file name".to_owned(),
        }))
    })?;
    Ok((canonical_dir.join(file_name), canonical_dir))
}

struct CachedDependencyEdge {
    step: DependencyStep,
    target_dir: PathBuf,
}

struct ResolvedDirEntry {
    library_index: usize,
    /// Distinct `(root_index, first_declaration)` pairs directly contributed by
    /// this library, in declaration order.
    direct_roots: Vec<(usize, PathDeclaration)>,
    /// Resolved outgoing `:local/root` dependency edges from this library, in
    /// deterministic sorted `LibraryName` order.
    edges: Vec<CachedDependencyEdge>,
}

struct Resolver {
    roots: Vec<ResolvedSourceRoot>,
    root_indices: BTreeMap<PathBuf, usize>,
    libraries: Vec<ResolvedLocalLibrary>,
    resolved_dirs: BTreeMap<PathBuf, ResolvedDirEntry>,
    library_dirs: BTreeMap<LibraryName, (PathBuf, Vec<DependencyStep>)>,
    active_stack: Vec<CycleNode>,
}

impl Resolver {
    fn new() -> Self {
        Self {
            roots: Vec::new(),
            root_indices: BTreeMap::new(),
            libraries: Vec::new(),
            resolved_dirs: BTreeMap::new(),
            library_dirs: BTreeMap::new(),
            active_stack: Vec::new(),
        }
    }

    fn visit_manifest(
        &mut self,
        owner: LibraryOwner,
        library_dir: PathBuf,
        manifest: LibraryManifest,
        via: Vec<DependencyStep>,
    ) -> Result<(), LocalResolveError> {
        self.active_stack.push(CycleNode {
            owner: owner.clone(),
            dir: library_dir.clone(),
        });

        let result = (|| {
            let declared_roots =
                resolve_manifest_source_roots(&owner, &library_dir, &manifest, &via)?;
            self.record_library(
                owner.clone(),
                library_dir.clone(),
                LibrarySource::Manifest(manifest.path().to_owned()),
                declared_roots,
                via.clone(),
            );

            let mut deps: Vec<&Dependency> = manifest.deps().iter().collect();
            deps.sort_by(|left, right| left.library.cmp(&right.library));

            let mut edges = Vec::with_capacity(deps.len());
            for dep in deps {
                edges.push(self.visit_dependency(&library_dir, manifest.path(), dep, &via)?);
            }
            if let Some(entry) = self.resolved_dirs.get_mut(&library_dir) {
                entry.edges = edges;
            }
            Ok(())
        })();

        self.active_stack.pop();
        result
    }

    fn visit_dependency(
        &mut self,
        declaring_dir: &Path,
        declaring_manifest: &Path,
        dep: &Dependency,
        parent_via: &[DependencyStep],
    ) -> Result<CachedDependencyEdge, LocalResolveError> {
        let local = match &dep.coordinate {
            Coordinate::Local(local) => local,
            other => {
                return Err(LocalResolveErrorKind::UnsupportedCoordinate {
                    library: dep.library.clone(),
                    coordinate: other.clone(),
                    manifest: declaring_manifest.to_owned(),
                    span: dep.coordinate_span.clone(),
                    via: parent_via.to_vec(),
                }
                .into());
            }
        };

        let step = DependencyStep {
            library: dep.library.clone(),
            declared_root: local.root.clone(),
            declared_in: declaring_manifest.to_owned(),
            span: dep.coordinate_span.clone(),
        };
        let mut next_via = Vec::with_capacity(parent_via.len() + 1);
        next_via.extend_from_slice(parent_via);
        next_via.push(step.clone());

        let candidate = declaring_dir.join(&local.root);
        match std::fs::metadata(&candidate) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => {
                return Err(LocalResolveErrorKind::LocalRootNotDirectory {
                    library: dep.library.clone(),
                    declared_root: local.root.clone(),
                    resolved_path: candidate,
                    manifest: declaring_manifest.to_owned(),
                    span: dep.coordinate_span.clone(),
                    via: next_via,
                }
                .into());
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(LocalResolveErrorKind::MissingLocalRoot {
                    library: dep.library.clone(),
                    declared_root: local.root.clone(),
                    resolved_path: candidate,
                    manifest: declaring_manifest.to_owned(),
                    span: dep.coordinate_span.clone(),
                    via: next_via,
                }
                .into());
            }
            Err(error) => {
                return Err(LocalResolveErrorKind::Io {
                    path: candidate,
                    message: format!("cannot inspect local root: {error}"),
                }
                .into());
            }
        }

        let canonical_dir = canonical_path::canonicalize(&candidate).map_err(|error| {
            LocalResolveError::from(LocalResolveErrorKind::Io {
                path: candidate,
                message: format!("cannot canonicalize local root: {error}"),
            })
        })?;

        // Check for cycles against active ancestors (by canonical directory or
        // library name).
        if let Some(cycle_start) = self.active_stack.iter().position(|node| {
            node.dir == canonical_dir
                || matches!(&node.owner, LibraryOwner::Library(name) if name == &dep.library)
        }) {
            let mut cycle = self.active_stack[cycle_start..].to_vec();
            cycle.push(CycleNode {
                owner: LibraryOwner::Library(dep.library.clone()),
                dir: canonical_dir,
            });
            return Err(LocalResolveErrorKind::Cycle {
                cycle,
                via: next_via,
                manifest: declaring_manifest.to_owned(),
                span: dep.coordinate_span.clone(),
            }
            .into());
        }

        // Reject conflicting local directories for the same library name.
        if let Some((first_dir, first_via)) = self.library_dirs.get(&dep.library) {
            if *first_dir != canonical_dir {
                return Err(LocalResolveErrorKind::ConflictingLocalRoot {
                    library: dep.library.clone(),
                    first_dir: first_dir.clone(),
                    first_via: first_via.clone(),
                    second_dir: canonical_dir,
                    second_via: next_via,
                }
                .into());
            }
        } else {
            self.library_dirs.insert(
                dep.library.clone(),
                (canonical_dir.clone(), next_via.clone()),
            );
        }

        // Canonical duplicate / diamond edge: record provenance for this
        // library and propagate the additional chain through its cached
        // dependency edges without re-reading manifests or duplicating roots.
        if self.resolved_dirs.contains_key(&canonical_dir) {
            propagate_duplicate_visit(
                &self.resolved_dirs,
                &mut self.libraries,
                &mut self.roots,
                &canonical_dir,
                &dep.library,
                next_via,
            );
            return Ok(CachedDependencyEdge {
                step,
                target_dir: canonical_dir,
            });
        }

        let manifest_path = canonical_dir.join(FILE_NAME);
        match std::fs::symlink_metadata(&manifest_path) {
            Ok(_) => {
                let manifest = LibraryManifest::read(&manifest_path)?;
                self.visit_manifest(
                    LibraryOwner::Library(dep.library.clone()),
                    canonical_dir.clone(),
                    manifest,
                    next_via,
                )?;
                Ok(CachedDependencyEdge {
                    step,
                    target_dir: canonical_dir,
                })
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                // Source-only local library directory (no deps.edn): requires `src`.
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
                        self.record_library(
                            LibraryOwner::Library(dep.library.clone()),
                            canonical_dir.clone(),
                            LibrarySource::SourceOnly,
                            vec![(canonical_src, PathDeclaration::SourceOnlyDefault)],
                            next_via,
                        );
                        Ok(CachedDependencyEdge {
                            step,
                            target_dir: canonical_dir,
                        })
                    }
                    Ok(_) => Err(LocalResolveErrorKind::SourceRootNotDirectory {
                        owner: LibraryOwner::Library(dep.library.clone()),
                        declared_path: DEFAULT_SOURCE_PATH.to_owned(),
                        resolved_path: src_path,
                        manifest: None,
                        span: None,
                        via: next_via,
                    }
                    .into()),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        Err(LocalResolveErrorKind::MissingSourceOnlySrc {
                            library: dep.library.clone(),
                            library_dir: canonical_dir,
                            expected_src: src_path,
                            manifest: declaring_manifest.to_owned(),
                            span: dep.coordinate_span.clone(),
                            via: next_via,
                        }
                        .into())
                    }
                    Err(error) => Err(LocalResolveErrorKind::Io {
                        path: src_path,
                        message: format!("cannot inspect source directory: {error}"),
                    }
                    .into()),
                }
            }
            Err(error) => Err(LocalResolveErrorKind::Io {
                path: manifest_path,
                message: format!("cannot inspect manifest file: {error}"),
            }
            .into()),
        }
    }

    fn record_library(
        &mut self,
        owner: LibraryOwner,
        library_dir: PathBuf,
        source: LibrarySource,
        declared_roots: Vec<(PathBuf, PathDeclaration)>,
        via: Vec<DependencyStep>,
    ) {
        let mut library_source_roots = Vec::new();
        let mut direct_roots: Vec<(usize, PathDeclaration)> = Vec::new();

        for (canonical_root, declaration) in declared_roots {
            let provenance = RootProvenance {
                owner: owner.clone(),
                library_dir: library_dir.clone(),
                via: via.clone(),
                declaration: declaration.clone(),
            };
            let root_index = if let Some(&existing_index) = self.root_indices.get(&canonical_root) {
                self.roots[existing_index]
                    .duplicate_provenance
                    .push(provenance);
                existing_index
            } else {
                let index = self.roots.len();
                self.root_indices.insert(canonical_root.clone(), index);
                self.roots.push(ResolvedSourceRoot {
                    path: canonical_root.clone(),
                    provenance,
                    duplicate_provenance: Vec::new(),
                });
                index
            };

            if !direct_roots.iter().any(|(idx, _)| *idx == root_index) {
                direct_roots.push((root_index, declaration));
                library_source_roots.push(canonical_root);
            }
        }

        let library_index = self.libraries.len();
        self.libraries.push(ResolvedLocalLibrary {
            owner,
            dir: library_dir.clone(),
            source,
            source_roots: library_source_roots,
            via,
            duplicate_via: Vec::new(),
        });
        self.resolved_dirs.insert(
            library_dir,
            ResolvedDirEntry {
                library_index,
                direct_roots,
                edges: Vec::new(),
            },
        );
    }
}

fn propagate_duplicate_visit(
    resolved_dirs: &BTreeMap<PathBuf, ResolvedDirEntry>,
    libraries: &mut [ResolvedLocalLibrary],
    roots: &mut [ResolvedSourceRoot],
    library_dir: &Path,
    owner_library: &LibraryName,
    via: Vec<DependencyStep>,
) {
    let existing = resolved_dirs
        .get(library_dir)
        .expect("duplicate visit target must already be resolved");
    libraries[existing.library_index]
        .duplicate_via
        .push(via.clone());
    for (root_index, declaration) in &existing.direct_roots {
        roots[*root_index]
            .duplicate_provenance
            .push(RootProvenance {
                owner: LibraryOwner::Library(owner_library.clone()),
                library_dir: library_dir.to_path_buf(),
                via: via.clone(),
                declaration: declaration.clone(),
            });
    }
    for edge in &existing.edges {
        let mut child_via = Vec::with_capacity(via.len() + 1);
        child_via.extend_from_slice(&via);
        child_via.push(edge.step.clone());
        propagate_duplicate_visit(
            resolved_dirs,
            libraries,
            roots,
            &edge.target_dir,
            &edge.step.library,
            child_via,
        );
    }
}

pub(crate) fn resolve_manifest_source_roots(
    owner: &LibraryOwner,
    library_dir: &Path,
    manifest: &LibraryManifest,
    via: &[DependencyStep],
) -> Result<Vec<(PathBuf, PathDeclaration)>, LocalResolveError> {
    let entries = resolve_manifest_source_roots_with_aliases(owner, library_dir, manifest, via)?;
    Ok(entries
        .into_iter()
        .map(|(path, declaration, _)| (path, declaration))
        .collect())
}

pub(crate) fn resolve_manifest_source_roots_with_aliases(
    owner: &LibraryOwner,
    library_dir: &Path,
    manifest: &LibraryManifest,
    via: &[DependencyStep],
) -> Result<Vec<(PathBuf, PathDeclaration, Option<String>)>, LocalResolveError> {
    let mut roots = Vec::with_capacity(manifest.paths().len());
    for entry in manifest.paths() {
        let candidate = library_dir.join(&entry.path);
        match &entry.span {
            None => match std::fs::metadata(&candidate) {
                Ok(meta) if meta.is_dir() => {
                    let canonical = canonical_path::canonicalize(&candidate).map_err(|error| {
                        LocalResolveError::from(LocalResolveErrorKind::Io {
                            path: candidate,
                            message: format!("cannot canonicalize source root: {error}"),
                        })
                    })?;
                    roots.push((
                        canonical,
                        PathDeclaration::ManifestDefault {
                            manifest: manifest.path().to_owned(),
                        },
                        entry.alias.clone(),
                    ));
                }
                Ok(_) => {
                    return Err(LocalResolveErrorKind::SourceRootNotDirectory {
                        owner: owner.clone(),
                        declared_path: entry.path.clone(),
                        resolved_path: candidate,
                        manifest: Some(manifest.path().to_owned()),
                        span: None,
                        via: via.to_vec(),
                    }
                    .into());
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(LocalResolveErrorKind::Io {
                        path: candidate,
                        message: format!("cannot inspect source directory: {error}"),
                    }
                    .into());
                }
            },
            Some(span) => match std::fs::metadata(&candidate) {
                Ok(meta) if meta.is_dir() => {
                    let canonical = canonical_path::canonicalize(&candidate).map_err(|error| {
                        LocalResolveError::from(LocalResolveErrorKind::Io {
                            path: candidate,
                            message: format!("cannot canonicalize source root: {error}"),
                        })
                    })?;
                    roots.push((
                        canonical,
                        PathDeclaration::Explicit {
                            declared_path: entry.path.clone(),
                            manifest: manifest.path().to_owned(),
                            span: span.clone(),
                        },
                        entry.alias.clone(),
                    ));
                }
                Ok(_) => {
                    return Err(LocalResolveErrorKind::SourceRootNotDirectory {
                        owner: owner.clone(),
                        declared_path: entry.path.clone(),
                        resolved_path: candidate,
                        manifest: Some(manifest.path().to_owned()),
                        span: Some(span.clone()),
                        via: via.to_vec(),
                    }
                    .into());
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    return Err(LocalResolveErrorKind::MissingSourceRoot {
                        owner: owner.clone(),
                        declared_path: entry.path.clone(),
                        resolved_path: candidate,
                        manifest: manifest.path().to_owned(),
                        span: span.clone(),
                        via: via.to_vec(),
                    }
                    .into());
                }
                Err(error) => {
                    return Err(LocalResolveErrorKind::Io {
                        path: candidate,
                        message: format!("cannot inspect source directory: {error}"),
                    }
                    .into());
                }
            },
        }
    }
    Ok(roots)
}
