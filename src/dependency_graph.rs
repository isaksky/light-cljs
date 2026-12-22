//! Coordinate-agnostic dependency selection and conflict explanation.
//!
//! Walks coordinate metadata starting from a root application's dependencies
//! with deterministic output:
//! - deduplicates diamonds without re-expanding identical dependency subgraphs
//! - honors explicit application pins (including `:local/root` replacements and
//!   explicit overrides), omitting dependencies unique to displaced versions
//! - applies `:exclusions` per dependency path rather than globally
//! - reports conflicting transitive coordinates with both dependency chains
//! - detects unexcluded cycles, including cycles across direct root dependencies
//!   and cycles created by canonical local directories.

use std::{
    collections::{BTreeMap, BTreeSet, HashSet, VecDeque},
    fmt,
    path::{Path, PathBuf},
};

use crate::library_manifest::{
    Coordinate, Dependency, GitCoordinate, LibraryManifest, LibraryName, ManifestSpan,
    MavenCoordinate,
};
pub use crate::local_resolver::LibraryOwner;

/// A dependency coordinate normalized for graph selection and comparison.
///
/// Local coordinates store a resolved (typically canonical) directory path
/// rather than a manifest-relative string so two manifests pointing to the same
/// directory compare equal regardless of relative spelling, while two manifests
/// using the same relative string from different directories do not collide.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum ResolvedCoordinate {
    Local(PathBuf),
    Git(GitCoordinate),
    Maven(MavenCoordinate),
}

impl ResolvedCoordinate {
    pub fn local(path: impl Into<PathBuf>) -> Self {
        Self::Local(path.into())
    }

    pub fn git(coordinate: GitCoordinate) -> Self {
        Self::Git(coordinate)
    }

    pub fn maven(version: impl Into<String>) -> Self {
        Self::Maven(MavenCoordinate {
            version: version.into(),
        })
    }

    /// Return the local directory path when this is a `:local/root` coordinate.
    pub fn local_dir(&self) -> Option<&Path> {
        match self {
            Self::Local(path) => Some(path.as_path()),
            Self::Git(_) | Self::Maven(_) => None,
        }
    }

    /// Whether two coordinates pin the same dependency identity.
    ///
    /// - Local coordinates match when their resolved directory paths are equal.
    /// - Maven coordinates match when their exact version strings are equal.
    /// - Git coordinates match when `:git/url`, `:git/sha`, and normalized
    ///   `:deps/root` are equal; optional `:git/tag` annotations do not cause a
    ///   conflict on the same pinned commit.
    pub fn same_pin(&self, other: &Self) -> bool {
        self.key() == other.key()
    }

    fn key(&self) -> CoordinateKey {
        match self {
            Self::Local(path) => CoordinateKey::Local(path.clone()),
            Self::Git(git) => CoordinateKey::Git {
                url: git.url.clone(),
                sha: git.sha.clone(),
                deps_root: normalize_deps_root(git.deps_root.as_deref()),
            },
            Self::Maven(maven) => CoordinateKey::Maven(maven.version.clone()),
        }
    }
}

impl fmt::Display for ResolvedCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Local(path) => write!(f, "{{:local/root {:?}}}", path.display().to_string()),
            Self::Git(git) => git.fmt(f),
            Self::Maven(maven) => maven.fmt(f),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
enum CoordinateKey {
    Local(PathBuf),
    Git {
        url: String,
        sha: String,
        deps_root: Option<String>,
    },
    Maven(String),
}

fn normalize_deps_root(raw: Option<&str>) -> Option<String> {
    let raw = raw?;
    let mut parts = Vec::new();
    for segment in raw.split(['/', '\\']) {
        if segment.is_empty() || segment == "." {
            continue;
        }
        parts.push(segment);
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

/// Optional source file (and manifest span) where a dependency edge was declared.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct DeclarationSite {
    pub file: PathBuf,
    pub span: Option<ManifestSpan>,
}

impl DeclarationSite {
    pub fn new(file: impl Into<PathBuf>, span: Option<ManifestSpan>) -> Self {
        Self {
            file: file.into(),
            span,
        }
    }
}

impl fmt::Display for DeclarationSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.span {
            Some(span) => {
                let (line, col) = span.line_column();
                write!(f, "{}:{line}:{col}", self.file.display())
            }
            None => write!(f, "{}", self.file.display()),
        }
    }
}

/// One outgoing dependency edge declared by the root application or a library.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct DependencyEdge {
    pub library: LibraryName,
    pub coordinate: ResolvedCoordinate,
    pub exclusions: Vec<LibraryName>,
    pub declared_at: Option<DeclarationSite>,
}

impl DependencyEdge {
    pub fn new(library: LibraryName, coordinate: ResolvedCoordinate) -> Self {
        Self {
            library,
            coordinate,
            exclusions: Vec::new(),
            declared_at: None,
        }
    }

    pub fn with_exclusions(mut self, exclusions: impl IntoIterator<Item = LibraryName>) -> Self {
        self.exclusions = exclusions.into_iter().collect();
        self
    }

    pub fn with_declaration(mut self, site: DeclarationSite) -> Self {
        self.declared_at = Some(site);
        self
    }
}

/// Convert a parsed [`LibraryManifest`]'s `:deps` into normalized
/// [`DependencyEdge`]s, using `resolve_local` to normalize each `:local/root`
/// path relative to the declaring manifest.
pub fn edges_from_manifest<E>(
    manifest: &LibraryManifest,
    mut resolve_local: impl FnMut(&Dependency, &str) -> Result<PathBuf, E>,
) -> Result<Vec<DependencyEdge>, E> {
    let mut edges = Vec::with_capacity(manifest.deps().len());
    for dep in manifest.deps() {
        let coordinate = match &dep.coordinate {
            Coordinate::Local(local) => ResolvedCoordinate::Local(resolve_local(dep, &local.root)?),
            Coordinate::Git(git) => ResolvedCoordinate::Git(git.clone()),
            Coordinate::Maven(maven) => ResolvedCoordinate::Maven(maven.clone()),
        };
        let exclusions = dep
            .exclusions
            .iter()
            .map(|exclusion| exclusion.library.clone())
            .collect();
        edges.push(DependencyEdge {
            library: dep.library.clone(),
            coordinate,
            exclusions,
            declared_at: Some(DeclarationSite {
                file: manifest.path().to_owned(),
                span: Some(dep.coordinate_span.clone()),
            }),
        });
    }
    Ok(edges)
}

/// Convert a parsed root [`LibraryManifest`]'s merged `:override-deps` into
/// normalized [`OverridePin`]s, using `resolve_local` to normalize each
/// `:local/root` path relative to the declaring root manifest.
pub fn overrides_from_manifest<E>(
    manifest: &LibraryManifest,
    mut resolve_local: impl FnMut(&Dependency, &str) -> Result<PathBuf, E>,
) -> Result<BTreeMap<LibraryName, OverridePin>, E> {
    let mut overrides = BTreeMap::new();
    for dep in manifest.override_deps() {
        let coordinate = match &dep.coordinate {
            Coordinate::Local(local) => ResolvedCoordinate::Local(resolve_local(dep, &local.root)?),
            Coordinate::Git(git) => ResolvedCoordinate::Git(git.clone()),
            Coordinate::Maven(maven) => ResolvedCoordinate::Maven(maven.clone()),
        };
        let exclusions = dep
            .exclusions
            .iter()
            .map(|exclusion| exclusion.library.clone())
            .collect();
        overrides.insert(
            dep.library.clone(),
            OverridePin {
                coordinate,
                exclusions,
                declared_at: Some(DeclarationSite {
                    file: manifest.path().to_owned(),
                    span: Some(dep.coordinate_span.clone()),
                }),
            },
        );
    }
    Ok(overrides)
}

/// An explicit application pin that overrides transitive (or direct) coordinates
/// for a library without adding it as a direct dependency unless reached.
///
/// Any `exclusions` attached to an `OverridePin` apply wherever this override
/// replaces a dependency edge's coordinate. By contrast, `:exclusions` on a
/// direct root [`DependencyEdge`] stay strictly on that direct root path.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct OverridePin {
    pub coordinate: ResolvedCoordinate,
    pub exclusions: Vec<LibraryName>,
    pub declared_at: Option<DeclarationSite>,
}

impl OverridePin {
    pub fn new(coordinate: ResolvedCoordinate) -> Self {
        Self {
            coordinate,
            exclusions: Vec::new(),
            declared_at: None,
        }
    }

    pub fn with_exclusions(mut self, exclusions: impl IntoIterator<Item = LibraryName>) -> Self {
        self.exclusions = exclusions.into_iter().collect();
        self
    }

    pub fn with_declaration(mut self, site: DeclarationSite) -> Self {
        self.declared_at = Some(site);
        self
    }
}

/// Root application inputs to dependency selection.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RootSpec {
    /// Optional canonical directory of the root project, used to detect cycles
    /// where a transitive `:local/root` points back to the project itself.
    pub project_dir: Option<PathBuf>,
    /// Direct dependencies declared by the root application. Every direct
    /// dependency acts as an explicit application pin that takes precedence
    /// over transitive coordinates for the same library.
    pub dependencies: Vec<DependencyEdge>,
    /// Optional explicit pins that override transitive (or direct) coordinates
    /// for a library without adding an unreferenced library to the graph.
    pub overrides: BTreeMap<LibraryName, OverridePin>,
}

impl RootSpec {
    pub fn new(dependencies: Vec<DependencyEdge>) -> Self {
        Self {
            project_dir: None,
            dependencies,
            overrides: BTreeMap::new(),
        }
    }

    pub fn with_project_dir(mut self, project_dir: impl Into<PathBuf>) -> Self {
        self.project_dir = Some(project_dir.into());
        self
    }

    pub fn with_override(mut self, library: LibraryName, pin: OverridePin) -> Self {
        self.overrides.insert(library, pin);
        self
    }
}

/// A platform/infrastructure dependency (such as `org.clojure/clojure` or
/// `org.clojure/clojurescript`) skipped automatically during coordinate
/// metadata extraction.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SkippedPlatformEdge {
    pub library: LibraryName,
    pub version: Option<String>,
    pub scope: Option<String>,
}

/// Transitive dependency metadata returned for a selected coordinate.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CoordinateMetadata {
    pub dependencies: Vec<DependencyEdge>,
    pub skipped_platform: Vec<SkippedPlatformEdge>,
}

impl CoordinateMetadata {
    pub fn new(dependencies: Vec<DependencyEdge>) -> Self {
        Self {
            dependencies,
            skipped_platform: Vec::new(),
        }
    }

    pub fn with_skipped_platform(
        mut self,
        skipped_platform: impl IntoIterator<Item = SkippedPlatformEdge>,
    ) -> Self {
        self.skipped_platform = skipped_platform.into_iter().collect();
        self
    }
}

/// Supplies transitive dependency metadata for coordinates during graph walking.
///
/// The walker caches results per `(LibraryName, coordinate identity)` and only
/// queries selected, unexcluded coordinates — never displaced or excluded ones.
pub trait MetadataProvider {
    type Error;

    fn load(
        &mut self,
        library: &LibraryName,
        coordinate: &ResolvedCoordinate,
    ) -> Result<CoordinateMetadata, Self::Error>;

    /// Load transitive dependency metadata for a selected coordinate together
    /// with the active dependency chain (`via`) that selected it.
    ///
    /// Defaults to [`Self::load`].
    fn load_selected(
        &mut self,
        library: &LibraryName,
        coordinate: &ResolvedCoordinate,
        _via: &[DependencyStep],
    ) -> Result<CoordinateMetadata, Self::Error> {
        self.load(library, coordinate)
    }
}

/// One hop in a dependency chain from the root project.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct DependencyStep {
    pub library: LibraryName,
    /// Coordinate declared on this edge before any explicit application pin.
    pub declared_coordinate: ResolvedCoordinate,
    /// Effective coordinate selected for this edge.
    pub selected_coordinate: ResolvedCoordinate,
    /// Optional location where this edge was declared.
    pub declared_at: Option<DeclarationSite>,
}

/// How a library's coordinate was selected during graph resolution.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum SelectionReason {
    /// Selected from the root application's direct `:deps`.
    RootPin,
    /// Selected from an explicit application override pin.
    OverridePin,
    /// Selected from transitive dependency metadata without conflicts.
    Transitive,
}

/// A declared coordinate that was displaced by an explicit application pin.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct DisplacedRequest {
    pub coordinate: ResolvedCoordinate,
    pub via: Vec<DependencyStep>,
    pub declared_at: Option<DeclarationSite>,
}

/// One selected library in the resolved dependency graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectedLibrary {
    pub library: LibraryName,
    pub coordinate: ResolvedCoordinate,
    pub selection: SelectionReason,
    /// Primary (shortest, deterministic first-discovered) unexcluded chain from
    /// the root project.
    pub via: Vec<DependencyStep>,
    /// Additional unexcluded chains that reached this library (for example,
    /// other branches of a diamond), in deterministic order.
    pub duplicate_via: Vec<Vec<DependencyStep>>,
    /// Coordinates for this library displaced by an explicit application pin,
    /// in deterministic order.
    pub displaced: Vec<DisplacedRequest>,
    /// Direct active (unexcluded) outgoing dependency names from this library's
    /// selected coordinate, in deterministic sorted order.
    pub dependencies: Vec<LibraryName>,
}

impl SelectedLibrary {
    /// Iterate over every recorded unexcluded chain reaching this library,
    /// starting with the primary chain.
    pub fn all_via(&self) -> impl Iterator<Item = &[DependencyStep]> {
        std::iter::once(self.via.as_slice()).chain(self.duplicate_via.iter().map(Vec::as_slice))
    }
}

/// An outgoing dependency edge suppressed by per-path `:exclusions`.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct ExcludedEdge {
    pub library: LibraryName,
    pub coordinate: ResolvedCoordinate,
    /// Active chain from `project` to the parent library whose edge was excluded.
    pub parent_via: Vec<DependencyStep>,
    pub declared_at: Option<DeclarationSite>,
}

/// Where an exclusion rule matching a suppressed dependency edge was declared.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum ExclusionOrigin {
    /// Declared in `:exclusions` on a direct root `:deps` entry.
    RootDependency(LibraryName),
    /// Declared in `:exclusions` on a root `:override-deps` entry.
    OverridePin(LibraryName),
    /// Declared on a transitive edge (a library's `deps.edn` or Maven POM).
    TransitiveEdge {
        parent: LibraryName,
        target: LibraryName,
    },
}

impl fmt::Display for ExclusionOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RootDependency(library) => write!(f, "root {library}"),
            Self::OverridePin(library) => write!(f, ":override-deps {library}"),
            Self::TransitiveEdge { parent, target } => write!(f, "{parent} -> {target}"),
        }
    }
}

/// One node in the deterministic resolved dependency tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DependencyTreeNode {
    /// A selected dependency edge (either its primary expansion or a repeated
    /// occurrence of an already-expanded library).
    Selected {
        library: LibraryName,
        /// Coordinate declared on this edge before any explicit application pin.
        declared_coordinate: ResolvedCoordinate,
        /// Effective coordinate selected for this library.
        selected_coordinate: ResolvedCoordinate,
        /// How this library's coordinate was selected.
        selection: SelectionReason,
        /// Whether this occurrence is a repeated visit to a library whose
        /// primary expansion appears elsewhere in the tree.
        repeated: bool,
        /// Whether this edge's declared coordinate was replaced by a different
        /// selected coordinate (via `:override-deps` or a direct root pin).
        overridden: bool,
        /// Child nodes (selected edges, excluded edges, and skipped platform
        /// coordinates) in deterministic order.
        children: Vec<DependencyTreeNode>,
    },
    /// A dependency edge suppressed by a per-path `:exclusions` rule.
    Excluded {
        library: LibraryName,
        coordinate: ResolvedCoordinate,
        /// The exclusion pattern that matched (exact or wildcard).
        pattern: LibraryName,
        /// Where the matching exclusion pattern was introduced along this path.
        excluded_by: ExclusionOrigin,
    },
    /// A platform/infrastructure coordinate skipped automatically during
    /// resolution (such as `org.clojure/clojure` or `org.clojure/clojurescript`).
    SkippedPlatform {
        library: LibraryName,
        version: Option<String>,
        scope: Option<String>,
    },
}

/// Deterministic output of dependency selection over coordinate metadata.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedGraph {
    /// Direct root dependency names, in deterministic sorted order.
    pub root_dependencies: Vec<LibraryName>,
    /// Deduplicated selected libraries in deterministic BFS order.
    pub libraries: Vec<SelectedLibrary>,
    /// Transitive dependency edges suppressed by per-path `:exclusions`.
    pub excluded_edges: Vec<ExcludedEdge>,
    /// Deterministic tree view rooted at the project's direct dependencies,
    /// including overrides, per-path exclusions, skipped platform coordinates,
    /// and repeated nodes.
    pub tree: Vec<DependencyTreeNode>,
    /// Explicit root `:override-deps` pins that were not reached by any
    /// unexcluded dependency edge, in sorted library-name order.
    pub unused_overrides: Vec<(LibraryName, ResolvedCoordinate)>,
}

impl ResolvedGraph {
    pub fn root_dependencies(&self) -> &[LibraryName] {
        &self.root_dependencies
    }

    pub fn libraries(&self) -> &[SelectedLibrary] {
        &self.libraries
    }

    pub fn excluded_edges(&self) -> &[ExcludedEdge] {
        &self.excluded_edges
    }

    pub fn tree(&self) -> &[DependencyTreeNode] {
        &self.tree
    }

    pub fn unused_overrides(&self) -> &[(LibraryName, ResolvedCoordinate)] {
        &self.unused_overrides
    }

    pub fn get(&self, library: &LibraryName) -> Option<&SelectedLibrary> {
        self.libraries
            .iter()
            .find(|entry| &entry.library == library)
    }

    pub fn contains(&self, library: &LibraryName) -> bool {
        self.get(library).is_some()
    }
}

/// One side of a conflicting transitive coordinate report.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct ConflictBranch {
    pub coordinate: ResolvedCoordinate,
    pub via: Vec<DependencyStep>,
    pub declared_at: Option<DeclarationSite>,
}

impl fmt::Display for ConflictBranch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} via {}", self.coordinate, format_via(&self.via))?;
        if let Some(site) = &self.declared_at {
            write!(f, " ({site})")?;
        }
        Ok(())
    }
}

/// One node in a reported dependency cycle.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct CycleNode {
    pub owner: LibraryOwner,
    pub coordinate: Option<ResolvedCoordinate>,
}

impl fmt::Display for CycleNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.coordinate {
            Some(coordinate) => write!(f, "{} ({coordinate})", self.owner),
            None => write!(f, "{}", self.owner),
        }
    }
}

/// An error resolving a dependency graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GraphResolveError<E>(Box<GraphResolveErrorKind<E>>);

impl<E> GraphResolveError<E> {
    pub fn kind(&self) -> &GraphResolveErrorKind<E> {
        &self.0
    }

    pub fn into_kind(self) -> GraphResolveErrorKind<E> {
        *self.0
    }
}

impl<E> From<GraphResolveErrorKind<E>> for GraphResolveError<E> {
    fn from(kind: GraphResolveErrorKind<E>) -> Self {
        Self(Box::new(kind))
    }
}

impl<E: fmt::Display> fmt::Display for GraphResolveError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for GraphResolveError<E> {}

/// Detailed variant of a [`GraphResolveError`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GraphResolveErrorKind<E> {
    /// The root application declared the same library more than once.
    DuplicateRootDependency {
        library: LibraryName,
        first: ResolvedCoordinate,
        second: ResolvedCoordinate,
    },
    /// Two transitive paths requested incompatible coordinates for the same
    /// library without an explicit application pin.
    VersionConflict {
        library: LibraryName,
        first: ConflictBranch,
        second: ConflictBranch,
    },
    /// An unexcluded dependency cycle was encountered.
    Cycle {
        /// Nodes from the repeated ancestor through the cycle-closing target, inclusive.
        cycle: Vec<CycleNode>,
        /// Full chain from the root project to the cycle-closing edge.
        via: Vec<DependencyStep>,
        /// Optional location where the cycle-closing edge was declared.
        declared_at: Option<DeclarationSite>,
    },
    /// Loading coordinate metadata for a selected dependency failed.
    Metadata {
        library: LibraryName,
        coordinate: ResolvedCoordinate,
        via: Vec<DependencyStep>,
        source: E,
    },
}

impl<E: fmt::Display> fmt::Display for GraphResolveErrorKind<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateRootDependency {
                library,
                first,
                second,
            } => write!(
                f,
                "duplicate root dependency for {library}: {first} vs {second}"
            ),
            Self::VersionConflict {
                library,
                first,
                second,
            } => write!(
                f,
                "conflicting transitive coordinates for {library}:\n  {first}\n  {second}\n\
                 Pin {library} explicitly in the project's deps.edn :deps or exclude one branch \
                 to resolve this conflict."
            ),
            Self::Cycle {
                cycle,
                via,
                declared_at,
            } => {
                if let Some(site) = declared_at {
                    write!(f, "{site}: ")?;
                }
                f.write_str("dependency cycle: ")?;
                let show_coords = cycle_matched_by_local_dir(cycle);
                for (index, node) in cycle.iter().enumerate() {
                    if index > 0 {
                        f.write_str(" -> ")?;
                    }
                    if show_coords {
                        write!(f, "{node}")?;
                    } else {
                        write!(f, "{}", node.owner)?;
                    }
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
            Self::Metadata {
                library,
                coordinate,
                via,
                source,
            } => {
                write!(
                    f,
                    "failed to load metadata for {library} ({coordinate}) via {}",
                    format_via(via)
                )?;
                if let Some(site) = via.last().and_then(|step| step.declared_at.as_ref()) {
                    write!(f, " (declared at {site})")?;
                }
                write!(f, ": {source}")
            }
        }
    }
}

fn cycle_matched_by_local_dir(cycle: &[CycleNode]) -> bool {
    match (cycle.first(), cycle.last()) {
        (Some(first), Some(last)) => first.owner != last.owner,
        _ => false,
    }
}

/// Format a dependency chain as `project -> lib/a -> lib/b`.
pub fn format_via(via: &[DependencyStep]) -> String {
    let mut out = String::from("project");
    for step in via {
        out.push_str(" -> ");
        out.push_str(&step.library.to_string());
    }
    out
}

// ---------------------------------------------------------------------------
// Graph walk and selection algorithm

struct CoordinatePin {
    coordinate: ResolvedCoordinate,
    selection: SelectionReason,
}

struct RootEdgePlan {
    library: LibraryName,
    step: DependencyStep,
    direct_exclusions: BTreeSet<LibraryName>,
    exclusions: BTreeSet<LibraryName>,
}

struct QueueItem {
    library: LibraryName,
    via: Vec<DependencyStep>,
    exclusions: BTreeSet<LibraryName>,
}

/// Resolve a root application's dependencies over coordinate metadata into a
/// deterministic, deduplicated dependency graph.
pub fn resolve_graph<P: MetadataProvider>(
    root: &RootSpec,
    provider: &mut P,
) -> Result<ResolvedGraph, GraphResolveError<P::Error>> {
    // 1. Validate root dependencies and sort them deterministically by library name.
    let mut seen_root: BTreeMap<LibraryName, ResolvedCoordinate> = BTreeMap::new();
    for dep in &root.dependencies {
        if let Some(first) = seen_root.get(&dep.library) {
            return Err(GraphResolveErrorKind::DuplicateRootDependency {
                library: dep.library.clone(),
                first: first.clone(),
                second: dep.coordinate.clone(),
            }
            .into());
        }
        seen_root.insert(dep.library.clone(), dep.coordinate.clone());
    }

    let mut sorted_root_deps: Vec<&DependencyEdge> = root.dependencies.iter().collect();
    sorted_root_deps.sort_by(|left, right| left.library.cmp(&right.library));

    // 2. Register explicit application coordinate pins: overrides take precedence
    //    over direct root dependencies, and direct root dependencies take
    //    precedence over transitive coordinates. Direct root edge `:exclusions`
    //    stay strictly on their declaring root edge; only explicit `OverridePin`
    //    exclusions follow overridden edges.
    let mut pins: BTreeMap<LibraryName, CoordinatePin> = BTreeMap::new();
    for dep in &sorted_root_deps {
        if let Some(override_pin) = root.overrides.get(&dep.library) {
            pins.insert(
                dep.library.clone(),
                CoordinatePin {
                    coordinate: override_pin.coordinate.clone(),
                    selection: SelectionReason::OverridePin,
                },
            );
        } else {
            pins.insert(
                dep.library.clone(),
                CoordinatePin {
                    coordinate: dep.coordinate.clone(),
                    selection: SelectionReason::RootPin,
                },
            );
        }
    }
    for (library, override_pin) in &root.overrides {
        pins.entry(library.clone())
            .or_insert_with(|| CoordinatePin {
                coordinate: override_pin.coordinate.clone(),
                selection: SelectionReason::OverridePin,
            });
    }
    let override_exclusions: BTreeMap<LibraryName, BTreeSet<LibraryName>> = root
        .overrides
        .iter()
        .filter(|(_, override_pin)| !override_pin.exclusions.is_empty())
        .map(|(library, override_pin)| {
            (
                library.clone(),
                override_pin.exclusions.iter().cloned().collect(),
            )
        })
        .collect();

    let mut libraries: Vec<SelectedLibrary> = Vec::new();
    let mut library_indices: BTreeMap<LibraryName, usize> = BTreeMap::new();
    let mut active_deps: Vec<BTreeSet<LibraryName>> = Vec::new();
    let mut explored_exclusions: BTreeMap<LibraryName, Vec<BTreeSet<LibraryName>>> =
        BTreeMap::new();
    let mut primary_exclusions: BTreeMap<LibraryName, BTreeSet<LibraryName>> = BTreeMap::new();
    let mut metadata_cache: BTreeMap<(LibraryName, CoordinateKey), Vec<DependencyEdge>> =
        BTreeMap::new();
    let mut skipped_platform_cache: BTreeMap<
        (LibraryName, CoordinateKey),
        Vec<SkippedPlatformEdge>,
    > = BTreeMap::new();
    let mut excluded_edges: Vec<ExcludedEdge> = Vec::new();
    let mut root_dependencies: Vec<LibraryName> = Vec::with_capacity(sorted_root_deps.len());
    let mut root_edge_plans: Vec<RootEdgePlan> = Vec::with_capacity(sorted_root_deps.len());
    let mut queue: VecDeque<QueueItem> = VecDeque::new();

    // 3. Seed BFS with direct root dependencies in deterministic sorted order.
    for dep in sorted_root_deps {
        let pin = pins
            .get(&dep.library)
            .expect("every direct root dependency is registered as an explicit pin");
        let effective_coord = pin.coordinate.clone();
        let step = DependencyStep {
            library: dep.library.clone(),
            declared_coordinate: dep.coordinate.clone(),
            selected_coordinate: effective_coord.clone(),
            declared_at: dep.declared_at.clone(),
        };
        let via = vec![step.clone()];

        if let Some(project_dir) = &root.project_dir
            && effective_coord.local_dir() == Some(project_dir.as_path())
        {
            return Err(GraphResolveErrorKind::Cycle {
                cycle: vec![
                    CycleNode {
                        owner: LibraryOwner::Project,
                        coordinate: Some(ResolvedCoordinate::Local(project_dir.clone())),
                    },
                    CycleNode {
                        owner: LibraryOwner::Library(dep.library.clone()),
                        coordinate: Some(effective_coord),
                    },
                ],
                via,
                declared_at: dep.declared_at.clone(),
            }
            .into());
        }

        let direct_exclusions: BTreeSet<LibraryName> = dep.exclusions.iter().cloned().collect();
        let mut exclusions = direct_exclusions.clone();
        if let Some(extra) = override_exclusions.get(&dep.library) {
            exclusions.extend(extra.iter().cloned());
        }

        let mut displaced = Vec::new();
        if !dep.coordinate.same_pin(&effective_coord) {
            displaced.push(DisplacedRequest {
                coordinate: dep.coordinate.clone(),
                via: via.clone(),
                declared_at: dep.declared_at.clone(),
            });
        }

        let index = libraries.len();
        library_indices.insert(dep.library.clone(), index);
        primary_exclusions.insert(dep.library.clone(), exclusions.clone());
        libraries.push(SelectedLibrary {
            library: dep.library.clone(),
            coordinate: effective_coord,
            selection: pin.selection,
            via: via.clone(),
            duplicate_via: Vec::new(),
            displaced,
            dependencies: Vec::new(),
        });
        active_deps.push(BTreeSet::new());
        root_dependencies.push(dep.library.clone());
        root_edge_plans.push(RootEdgePlan {
            library: dep.library.clone(),
            step,
            direct_exclusions,
            exclusions: exclusions.clone(),
        });

        explored_exclusions.insert(dep.library.clone(), vec![exclusions.clone()]);
        queue.push_back(QueueItem {
            library: dep.library.clone(),
            via,
            exclusions,
        });
    }

    // 4. Level-order (BFS) traversal over coordinate metadata.
    while let Some(item) = queue.pop_front() {
        let parent_index = *library_indices
            .get(&item.library)
            .expect("queued library must already be selected");
        let parent_coord = libraries[parent_index].coordinate.clone();
        let cache_key = (item.library.clone(), parent_coord.key());

        let outgoing = if let Some(cached) = metadata_cache.get(&cache_key) {
            cached.clone()
        } else {
            let loaded = provider
                .load_selected(&item.library, &parent_coord, &item.via)
                .map_err(|source| {
                    GraphResolveError::from(GraphResolveErrorKind::Metadata {
                        library: item.library.clone(),
                        coordinate: parent_coord.clone(),
                        via: item.via.clone(),
                        source,
                    })
                })?;
            let mut edges = loaded.dependencies;
            edges.sort_by(|left, right| {
                left.library
                    .cmp(&right.library)
                    .then_with(|| left.coordinate.cmp(&right.coordinate))
            });
            let mut skipped = loaded.skipped_platform;
            skipped.sort();
            skipped.dedup();
            skipped_platform_cache.insert(cache_key.clone(), skipped);
            metadata_cache.insert(cache_key, edges.clone());
            edges
        };

        for edge in outgoing {
            // Apply per-path exclusions before pin lookup, loading, or conflict checks.
            if exclusions_match(&item.exclusions, &edge.library) {
                let excluded = ExcludedEdge {
                    library: edge.library,
                    coordinate: edge.coordinate,
                    parent_via: item.via.clone(),
                    declared_at: edge.declared_at,
                };
                if !excluded_edges.contains(&excluded) {
                    excluded_edges.push(excluded);
                }
                continue;
            }

            let pin = pins.get(&edge.library);
            let effective_coord = match pin {
                Some(pin) => pin.coordinate.clone(),
                None => edge.coordinate.clone(),
            };

            let step = DependencyStep {
                library: edge.library.clone(),
                declared_coordinate: edge.coordinate.clone(),
                selected_coordinate: effective_coord.clone(),
                declared_at: edge.declared_at.clone(),
            };
            let mut next_via = Vec::with_capacity(item.via.len() + 1);
            next_via.extend_from_slice(&item.via);
            next_via.push(step);

            // Detect cycles against the current path (project local dir,
            // ancestor library name, or ancestor canonical local dir).
            if let Some(cycle) = detect_path_cycle(
                root.project_dir.as_deref(),
                &item.via,
                &edge.library,
                &effective_coord,
            ) {
                return Err(GraphResolveErrorKind::Cycle {
                    cycle,
                    via: next_via,
                    declared_at: edge.declared_at,
                }
                .into());
            }

            // Record active outgoing edge from the parent library.
            active_deps[parent_index].insert(edge.library.clone());

            // Select or check for transitive conflicts.
            if let Some(&existing_index) = library_indices.get(&edge.library) {
                let existing = &mut libraries[existing_index];
                if pin.is_none() && !existing.coordinate.same_pin(&effective_coord) {
                    let first = ConflictBranch {
                        coordinate: existing.coordinate.clone(),
                        via: existing.via.clone(),
                        declared_at: existing
                            .via
                            .last()
                            .and_then(|step| step.declared_at.clone()),
                    };
                    let second = ConflictBranch {
                        coordinate: effective_coord,
                        via: next_via,
                        declared_at: edge.declared_at,
                    };
                    return Err(GraphResolveErrorKind::VersionConflict {
                        library: edge.library,
                        first,
                        second,
                    }
                    .into());
                }

                if let Some(last) = next_via.last_mut() {
                    last.selected_coordinate = existing.coordinate.clone();
                }

                if existing.via != next_via && !existing.duplicate_via.contains(&next_via) {
                    existing.duplicate_via.push(next_via.clone());
                }
                if pin.is_some() && !edge.coordinate.same_pin(&existing.coordinate) {
                    let request = DisplacedRequest {
                        coordinate: edge.coordinate.clone(),
                        via: next_via.clone(),
                        declared_at: edge.declared_at.clone(),
                    };
                    if !existing.displaced.contains(&request) {
                        existing.displaced.push(request);
                    }
                }
            } else {
                let selection = pin.map_or(SelectionReason::Transitive, |p| p.selection);
                let mut displaced = Vec::new();
                if pin.is_some() && !edge.coordinate.same_pin(&effective_coord) {
                    displaced.push(DisplacedRequest {
                        coordinate: edge.coordinate.clone(),
                        via: next_via.clone(),
                        declared_at: edge.declared_at.clone(),
                    });
                }
                let index = libraries.len();
                library_indices.insert(edge.library.clone(), index);
                libraries.push(SelectedLibrary {
                    library: edge.library.clone(),
                    coordinate: effective_coord,
                    selection,
                    via: next_via.clone(),
                    duplicate_via: Vec::new(),
                    displaced,
                    dependencies: Vec::new(),
                });
                active_deps.push(BTreeSet::new());
            }

            // Propagate per-path exclusions (plus any exclusions attached to an
            // explicit `OverridePin`, never direct-root edge exclusions).
            let mut next_exclusions = item.exclusions.clone();
            next_exclusions.extend(edge.exclusions);
            if let Some(extra) = override_exclusions.get(&edge.library) {
                next_exclusions.extend(extra.iter().cloned());
            }

            primary_exclusions
                .entry(edge.library.clone())
                .or_insert_with(|| next_exclusions.clone());

            // Enqueue only if no previously explored exclusion set for this
            // library is at least as permissive (`matches(prev) <= matches(next)`).
            let entry = explored_exclusions.entry(edge.library.clone()).or_default();
            if !entry
                .iter()
                .any(|prev| exclusions_at_least_as_permissive(prev, &next_exclusions))
            {
                entry.retain(|prev| !exclusions_at_least_as_permissive(&next_exclusions, prev));
                entry.push(next_exclusions.clone());
                queue.push_back(QueueItem {
                    library: edge.library,
                    via: next_via,
                    exclusions: next_exclusions,
                });
            }
        }
    }

    // 5. Verify the resolved unexcluded graph contains no cycles (catches
    //    cycles across already-visited diamond/direct-root nodes, e.g.
    //    `project -> a`, `project -> b`, `a -> b`, `b -> a`).
    check_graph_cycles(
        root.project_dir.as_deref(),
        &root_edge_plans,
        &libraries,
        &library_indices,
        &override_exclusions,
        &metadata_cache,
    )?;

    for (library, deps) in libraries.iter_mut().zip(active_deps) {
        library.dependencies = deps.into_iter().collect();
    }

    let tree = build_dependency_tree(
        &root_edge_plans,
        &libraries,
        &library_indices,
        &override_exclusions,
        &primary_exclusions,
        &metadata_cache,
        &skipped_platform_cache,
    );

    let unused_overrides = root
        .overrides
        .iter()
        .filter(|(library, _)| !library_indices.contains_key(*library))
        .map(|(library, pin)| (library.clone(), pin.coordinate.clone()))
        .collect();

    Ok(ResolvedGraph {
        root_dependencies,
        libraries,
        excluded_edges,
        tree,
        unused_overrides,
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct StepKey {
    library: LibraryName,
    declared: CoordinateKey,
    selected: CoordinateKey,
    declared_at: Option<DeclarationSite>,
}

fn step_key(step: &DependencyStep) -> StepKey {
    StepKey {
        library: step.library.clone(),
        declared: step.declared_coordinate.key(),
        selected: step.selected_coordinate.key(),
        declared_at: step.declared_at.clone(),
    }
}

struct TreeBuilder<'a> {
    libraries: &'a [SelectedLibrary],
    library_indices: &'a BTreeMap<LibraryName, usize>,
    override_exclusions: &'a BTreeMap<LibraryName, BTreeSet<LibraryName>>,
    primary_exclusions: &'a BTreeMap<LibraryName, BTreeSet<LibraryName>>,
    metadata_cache: &'a BTreeMap<(LibraryName, CoordinateKey), Vec<DependencyEdge>>,
    skipped_platform_cache: &'a BTreeMap<(LibraryName, CoordinateKey), Vec<SkippedPlatformEdge>>,
    primary_via_keys: Vec<Vec<StepKey>>,
    primary_prefixes: HashSet<Vec<StepKey>>,
    reachable_edges: BTreeMap<LibraryName, BTreeSet<LibraryName>>,
    covered_exclusions: BTreeMap<LibraryName, Vec<BTreeSet<LibraryName>>>,
    via_keys: Vec<StepKey>,
    primary_emitted: BTreeSet<LibraryName>,
    branch_exclusion_visited: BTreeSet<(LibraryName, BTreeSet<LibraryName>)>,
}

fn record_covered_exclusions(
    covered_exclusions: &mut BTreeMap<LibraryName, Vec<BTreeSet<LibraryName>>>,
    library: &LibraryName,
    exclusions: &BTreeSet<LibraryName>,
) {
    let entry = covered_exclusions.entry(library.clone()).or_default();
    if entry
        .iter()
        .any(|prev| exclusions_at_least_as_permissive(prev, exclusions))
    {
        return;
    }
    entry.retain(|prev| !exclusions_at_least_as_permissive(exclusions, prev));
    entry.push(exclusions.clone());
}

fn is_subgraph_covered(
    covered_exclusions: &BTreeMap<LibraryName, Vec<BTreeSet<LibraryName>>>,
    reachable_edges: &BTreeMap<LibraryName, BTreeSet<LibraryName>>,
    library: &LibraryName,
    exclusions: &BTreeSet<LibraryName>,
) -> bool {
    let Some(sets) = covered_exclusions.get(library) else {
        return false;
    };
    let empty = BTreeSet::new();
    let reachable = reachable_edges.get(library).unwrap_or(&empty);
    sets.iter().any(|prev| {
        exclusions_at_least_as_permissive(prev, exclusions)
            || reachable.iter().all(|target| {
                !exclusions_match(prev, target) || exclusions_match(exclusions, target)
            })
    })
}

fn compute_reachable_edges(
    libraries: &[SelectedLibrary],
    library_indices: &BTreeMap<LibraryName, usize>,
    metadata_cache: &BTreeMap<(LibraryName, CoordinateKey), Vec<DependencyEdge>>,
) -> BTreeMap<LibraryName, BTreeSet<LibraryName>> {
    let mut result = BTreeMap::new();
    for selected in libraries {
        let mut reachable = BTreeSet::new();
        let mut seen_nodes = BTreeSet::new();
        let mut queue = VecDeque::new();
        seen_nodes.insert(selected.library.clone());
        queue.push_back(selected.library.clone());
        while let Some(current) = queue.pop_front() {
            let Some(&index) = library_indices.get(&current) else {
                continue;
            };
            let cache_key = (current, libraries[index].coordinate.key());
            let Some(edges) = metadata_cache.get(&cache_key) else {
                continue;
            };
            for edge in edges {
                reachable.insert(edge.library.clone());
                if seen_nodes.insert(edge.library.clone()) {
                    queue.push_back(edge.library.clone());
                }
            }
        }
        result.insert(selected.library.clone(), reachable);
    }
    result
}

fn build_dependency_tree(
    root_edges: &[RootEdgePlan],
    libraries: &[SelectedLibrary],
    library_indices: &BTreeMap<LibraryName, usize>,
    override_exclusions: &BTreeMap<LibraryName, BTreeSet<LibraryName>>,
    primary_exclusions: &BTreeMap<LibraryName, BTreeSet<LibraryName>>,
    metadata_cache: &BTreeMap<(LibraryName, CoordinateKey), Vec<DependencyEdge>>,
    skipped_platform_cache: &BTreeMap<(LibraryName, CoordinateKey), Vec<SkippedPlatformEdge>>,
) -> Vec<DependencyTreeNode> {
    let mut covered_exclusions = BTreeMap::new();
    for (library, exclusions) in primary_exclusions {
        record_covered_exclusions(&mut covered_exclusions, library, exclusions);
    }

    let mut primary_via_keys = Vec::with_capacity(libraries.len());
    let mut primary_prefixes = HashSet::new();
    for selected in libraries {
        let keys: Vec<StepKey> = selected.via.iter().map(step_key).collect();
        for len in 1..=keys.len() {
            primary_prefixes.insert(keys[..len].to_vec());
        }
        primary_via_keys.push(keys);

        // Seed `covered_exclusions` with the exclusion set reached at every
        // step of every selected library's primary path so DFS visits that
        // happen to encounter a deeper repeated branch earlier in lexical order
        // do not duplicate work already covered by a library's primary path.
        if let Some(first) = selected.via.first()
            && let Some(root_edge) = root_edges.iter().find(|edge| edge.library == first.library)
        {
            let mut path_exclusions = root_edge.exclusions.clone();
            record_covered_exclusions(&mut covered_exclusions, &first.library, &path_exclusions);
            for window in selected.via.windows(2) {
                let parent = &window[0];
                let child = &window[1];
                let Some(&parent_index) = library_indices.get(&parent.library) else {
                    break;
                };
                let cache_key = (
                    parent.library.clone(),
                    libraries[parent_index].coordinate.key(),
                );
                let matched_edge = metadata_cache.get(&cache_key).and_then(|edges| {
                    edges
                        .iter()
                        .find(|edge| {
                            edge.library == child.library
                                && edge.coordinate == child.declared_coordinate
                                && edge.declared_at == child.declared_at
                        })
                        .or_else(|| {
                            edges.iter().find(|edge| {
                                edge.library == child.library
                                    && edge.coordinate.same_pin(&child.declared_coordinate)
                                    && edge.declared_at == child.declared_at
                            })
                        })
                });
                if let Some(edge) = matched_edge {
                    path_exclusions.extend(edge.exclusions.iter().cloned());
                }
                if let Some(extra) = override_exclusions.get(&child.library) {
                    path_exclusions.extend(extra.iter().cloned());
                }
                record_covered_exclusions(
                    &mut covered_exclusions,
                    &child.library,
                    &path_exclusions,
                );
            }
        }
    }

    let reachable_edges = compute_reachable_edges(libraries, library_indices, metadata_cache);

    let mut builder = TreeBuilder {
        libraries,
        library_indices,
        override_exclusions,
        primary_exclusions,
        metadata_cache,
        skipped_platform_cache,
        primary_via_keys,
        primary_prefixes,
        reachable_edges,
        covered_exclusions,
        via_keys: Vec::new(),
        primary_emitted: BTreeSet::new(),
        branch_exclusion_visited: BTreeSet::new(),
    };

    let mut nodes = Vec::with_capacity(root_edges.len());
    for root_edge in root_edges {
        builder.branch_exclusion_visited.clear();
        let mut rules: Vec<(LibraryName, ExclusionOrigin)> = Vec::new();
        append_exclusion_rules(
            &mut rules,
            root_edge.direct_exclusions.iter(),
            ExclusionOrigin::RootDependency(root_edge.library.clone()),
        );
        if let Some(extra) = override_exclusions.get(&root_edge.library) {
            append_exclusion_rules(
                &mut rules,
                extra.iter(),
                ExclusionOrigin::OverridePin(root_edge.library.clone()),
            );
        }
        builder.via_keys.clear();
        builder.via_keys.push(step_key(&root_edge.step));
        let node = builder.build_selected(&root_edge.step, &root_edge.exclusions, &rules);
        builder.via_keys.pop();
        nodes.push(node);
    }
    nodes
}

fn append_exclusion_rules<'a>(
    rules: &mut Vec<(LibraryName, ExclusionOrigin)>,
    patterns: impl IntoIterator<Item = &'a LibraryName>,
    origin: ExclusionOrigin,
) {
    let mut sorted: Vec<&LibraryName> = patterns.into_iter().collect();
    sorted.sort();
    for pattern in sorted {
        if !rules.iter().any(|(existing, _)| existing == pattern) {
            rules.push((pattern.clone(), origin.clone()));
        }
    }
}

fn find_matching_exclusion(
    rules: &[(LibraryName, ExclusionOrigin)],
    target: &LibraryName,
) -> Option<(LibraryName, ExclusionOrigin)> {
    rules
        .iter()
        .find(|(pattern, _)| exclusion_pattern_matches(pattern, target))
        .cloned()
}

fn tree_node_sort_key(node: &DependencyTreeNode) -> (&LibraryName, u8) {
    match node {
        DependencyTreeNode::Selected { library, .. } => (library, 0),
        DependencyTreeNode::Excluded { library, .. } => (library, 1),
        DependencyTreeNode::SkippedPlatform { library, .. } => (library, 2),
    }
}

impl TreeBuilder<'_> {
    fn child_exclusions(
        &self,
        exclusions: &BTreeSet<LibraryName>,
        edge: &DependencyEdge,
    ) -> BTreeSet<LibraryName> {
        let mut next_exclusions = exclusions.clone();
        next_exclusions.extend(edge.exclusions.iter().cloned());
        if let Some(extra) = self.override_exclusions.get(&edge.library) {
            next_exclusions.extend(extra.iter().cloned());
        }
        next_exclusions
    }

    fn may_newly_exclude_descendant(
        &self,
        parent: &LibraryName,
        child: &LibraryName,
        next_exclusions: &BTreeSet<LibraryName>,
    ) -> bool {
        if next_exclusions.is_empty() {
            return false;
        }
        let Some(reachable) = self.reachable_edges.get(child) else {
            return false;
        };
        let parent_primary = self.primary_exclusions.get(parent);
        let child_primary = self.primary_exclusions.get(child);
        reachable.iter().any(|target| {
            exclusions_match(next_exclusions, target)
                && !parent_primary.is_some_and(|primary| exclusions_match(primary, target))
                && !child_primary.is_some_and(|primary| exclusions_match(primary, target))
        })
    }

    fn build_selected(
        &mut self,
        step: &DependencyStep,
        exclusions: &BTreeSet<LibraryName>,
        rules: &[(LibraryName, ExclusionOrigin)],
    ) -> DependencyTreeNode {
        let index = *self
            .library_indices
            .get(&step.library)
            .expect("selected library must have an index");
        let selected = &self.libraries[index];
        let is_primary = self.primary_via_keys[index].as_slice() == self.via_keys.as_slice()
            && !self.primary_emitted.contains(&step.library);
        let overridden = !step.declared_coordinate.same_pin(&step.selected_coordinate);

        let cache_key = (step.library.clone(), selected.coordinate.key());
        let outgoing = self
            .metadata_cache
            .get(&cache_key)
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        let mut children = Vec::new();
        if is_primary {
            self.primary_emitted.insert(step.library.clone());
            for edge in outgoing {
                if let Some((pattern, excluded_by)) = find_matching_exclusion(rules, &edge.library)
                {
                    children.push(DependencyTreeNode::Excluded {
                        library: edge.library.clone(),
                        coordinate: edge.coordinate.clone(),
                        pattern,
                        excluded_by,
                    });
                    continue;
                }
                children.push(self.descend_edge(&step.library, edge, exclusions, rules));
            }
            if let Some(skipped) = self.skipped_platform_cache.get(&cache_key) {
                for item in skipped {
                    children.push(DependencyTreeNode::SkippedPlatform {
                        library: item.library.clone(),
                        version: item.version.clone(),
                        scope: item.scope.clone(),
                    });
                }
            }
        } else {
            // Repeated occurrence: show any edges newly excluded on this branch
            // compared to the primary visit, and traverse outgoing edges when
            // this branch lies on a descendant's primary path or when inherited
            // exclusions change descendant reachability (either unlocking or
            // newly excluding deeper descendants).
            let primary_exclusions = self.primary_exclusions.get(&step.library);
            let mut explored_new_permissiveness = false;
            for edge in outgoing {
                if let Some((pattern, excluded_by)) = find_matching_exclusion(rules, &edge.library)
                {
                    let excluded_at_primary = primary_exclusions
                        .is_some_and(|primary| exclusions_match(primary, &edge.library));
                    if !excluded_at_primary {
                        children.push(DependencyTreeNode::Excluded {
                            library: edge.library.clone(),
                            coordinate: edge.coordinate.clone(),
                            pattern,
                            excluded_by,
                        });
                    }
                    continue;
                }

                let child_index = *self
                    .library_indices
                    .get(&edge.library)
                    .expect("unexcluded edge must point to a selected library");
                let child_coord = self.libraries[child_index].coordinate.clone();
                let child_step = DependencyStep {
                    library: edge.library.clone(),
                    declared_coordinate: edge.coordinate.clone(),
                    selected_coordinate: child_coord,
                    declared_at: edge.declared_at.clone(),
                };
                let child_key = step_key(&child_step);
                self.via_keys.push(child_key.clone());
                let on_primary_prefix = self.primary_prefixes.contains(&self.via_keys);
                self.via_keys.pop();

                let directly_unlocked =
                    !self
                        .covered_exclusions
                        .get(&step.library)
                        .is_some_and(|sets| {
                            sets.iter().any(|set| !exclusions_match(set, &edge.library))
                        });

                let next_exclusions = self.child_exclusions(exclusions, edge);
                let may_unlock_deeper = !is_subgraph_covered(
                    &self.covered_exclusions,
                    &self.reachable_edges,
                    &edge.library,
                    &next_exclusions,
                );
                let may_newly_exclude_deeper = self.may_newly_exclude_descendant(
                    &step.library,
                    &edge.library,
                    &next_exclusions,
                ) && !self
                    .branch_exclusion_visited
                    .contains(&(edge.library.clone(), next_exclusions.clone()));

                if !on_primary_prefix
                    && !directly_unlocked
                    && !may_unlock_deeper
                    && !may_newly_exclude_deeper
                {
                    continue;
                }

                if directly_unlocked || may_unlock_deeper {
                    explored_new_permissiveness = true;
                }
                if may_newly_exclude_deeper {
                    self.branch_exclusion_visited
                        .insert((edge.library.clone(), next_exclusions.clone()));
                }

                let child_node = self.descend_edge_prepared(
                    &step.library,
                    edge,
                    child_step,
                    child_key,
                    next_exclusions,
                    rules,
                );
                let keep = match &child_node {
                    DependencyTreeNode::Selected {
                        repeated,
                        children: child_children,
                        ..
                    } => !*repeated || !child_children.is_empty() || directly_unlocked,
                    DependencyTreeNode::Excluded { .. }
                    | DependencyTreeNode::SkippedPlatform { .. } => true,
                };
                if keep {
                    children.push(child_node);
                }
            }
            if explored_new_permissiveness
                || !is_subgraph_covered(
                    &self.covered_exclusions,
                    &self.reachable_edges,
                    &step.library,
                    exclusions,
                )
            {
                record_covered_exclusions(&mut self.covered_exclusions, &step.library, exclusions);
            }
        }

        children.sort_by(|left, right| tree_node_sort_key(left).cmp(&tree_node_sort_key(right)));

        DependencyTreeNode::Selected {
            library: step.library.clone(),
            declared_coordinate: step.declared_coordinate.clone(),
            selected_coordinate: step.selected_coordinate.clone(),
            selection: selected.selection,
            repeated: !is_primary,
            overridden,
            children,
        }
    }

    fn descend_edge(
        &mut self,
        parent: &LibraryName,
        edge: &DependencyEdge,
        exclusions: &BTreeSet<LibraryName>,
        rules: &[(LibraryName, ExclusionOrigin)],
    ) -> DependencyTreeNode {
        let child_index = *self
            .library_indices
            .get(&edge.library)
            .expect("unexcluded edge must point to a selected library");
        let child_coord = self.libraries[child_index].coordinate.clone();
        let child_step = DependencyStep {
            library: edge.library.clone(),
            declared_coordinate: edge.coordinate.clone(),
            selected_coordinate: child_coord,
            declared_at: edge.declared_at.clone(),
        };
        let child_key = step_key(&child_step);
        let next_exclusions = self.child_exclusions(exclusions, edge);
        self.descend_edge_prepared(parent, edge, child_step, child_key, next_exclusions, rules)
    }

    fn descend_edge_prepared(
        &mut self,
        parent: &LibraryName,
        edge: &DependencyEdge,
        child_step: DependencyStep,
        child_key: StepKey,
        next_exclusions: BTreeSet<LibraryName>,
        rules: &[(LibraryName, ExclusionOrigin)],
    ) -> DependencyTreeNode {
        let mut next_rules = rules.to_vec();
        append_exclusion_rules(
            &mut next_rules,
            edge.exclusions.iter(),
            ExclusionOrigin::TransitiveEdge {
                parent: parent.clone(),
                target: edge.library.clone(),
            },
        );
        if let Some(extra) = self.override_exclusions.get(&edge.library) {
            append_exclusion_rules(
                &mut next_rules,
                extra.iter(),
                ExclusionOrigin::OverridePin(edge.library.clone()),
            );
        }

        self.via_keys.push(child_key);
        let child_node = self.build_selected(&child_step, &next_exclusions, &next_rules);
        self.via_keys.pop();
        child_node
    }
}

fn detect_path_cycle(
    project_dir: Option<&Path>,
    parent_via: &[DependencyStep],
    child_library: &LibraryName,
    child_coord: &ResolvedCoordinate,
) -> Option<Vec<CycleNode>> {
    if let (Some(project_dir), Some(child_dir)) = (project_dir, child_coord.local_dir())
        && project_dir == child_dir
    {
        let mut cycle = Vec::with_capacity(parent_via.len() + 2);
        cycle.push(CycleNode {
            owner: LibraryOwner::Project,
            coordinate: Some(ResolvedCoordinate::Local(project_dir.to_path_buf())),
        });
        for step in parent_via {
            cycle.push(CycleNode {
                owner: LibraryOwner::Library(step.library.clone()),
                coordinate: Some(step.selected_coordinate.clone()),
            });
        }
        cycle.push(CycleNode {
            owner: LibraryOwner::Library(child_library.clone()),
            coordinate: Some(child_coord.clone()),
        });
        return Some(cycle);
    }

    let cycle_start = parent_via.iter().position(|step| {
        &step.library == child_library
            || matches!(
                (step.selected_coordinate.local_dir(), child_coord.local_dir()),
                (Some(ancestor_dir), Some(target_dir)) if ancestor_dir == target_dir
            )
    })?;

    let mut cycle = Vec::with_capacity(parent_via.len() - cycle_start + 1);
    for step in &parent_via[cycle_start..] {
        cycle.push(CycleNode {
            owner: LibraryOwner::Library(step.library.clone()),
            coordinate: Some(step.selected_coordinate.clone()),
        });
    }
    cycle.push(CycleNode {
        owner: LibraryOwner::Library(child_library.clone()),
        coordinate: Some(child_coord.clone()),
    });
    Some(cycle)
}

#[derive(Clone)]
struct CycleStackEntry {
    owner: LibraryOwner,
    coordinate: Option<ResolvedCoordinate>,
    local_dir: Option<PathBuf>,
}

#[derive(Clone, Default)]
struct ReachableNodes {
    libraries: BTreeSet<LibraryName>,
    local_dirs: BTreeSet<PathBuf>,
}

impl ReachableNodes {
    fn extend_from(&mut self, other: &Self) {
        self.libraries.extend(other.libraries.iter().cloned());
        self.local_dirs.extend(other.local_dirs.iter().cloned());
    }

    fn intersects_stack(&self, stack: &[CycleStackEntry]) -> bool {
        stack.iter().any(|entry| {
            matches!(&entry.owner, LibraryOwner::Library(name) if self.libraries.contains(name))
                || entry
                    .local_dir
                    .as_ref()
                    .is_some_and(|dir| self.local_dirs.contains(dir))
        })
    }
}

struct SafeState {
    exclusions: BTreeSet<LibraryName>,
    reachable: ReachableNodes,
}

struct CycleChecker<'a> {
    libraries: &'a [SelectedLibrary],
    library_indices: &'a BTreeMap<LibraryName, usize>,
    override_exclusions: &'a BTreeMap<LibraryName, BTreeSet<LibraryName>>,
    metadata_cache: &'a BTreeMap<(LibraryName, CoordinateKey), Vec<DependencyEdge>>,
    stack: Vec<CycleStackEntry>,
    safe_states: BTreeMap<LibraryName, Vec<SafeState>>,
}

fn check_graph_cycles<E>(
    project_dir: Option<&Path>,
    root_edges: &[RootEdgePlan],
    libraries: &[SelectedLibrary],
    library_indices: &BTreeMap<LibraryName, usize>,
    override_exclusions: &BTreeMap<LibraryName, BTreeSet<LibraryName>>,
    metadata_cache: &BTreeMap<(LibraryName, CoordinateKey), Vec<DependencyEdge>>,
) -> Result<(), GraphResolveError<E>> {
    let mut checker = CycleChecker {
        libraries,
        library_indices,
        override_exclusions,
        metadata_cache,
        stack: vec![CycleStackEntry {
            owner: LibraryOwner::Project,
            coordinate: project_dir.map(|dir| ResolvedCoordinate::Local(dir.to_path_buf())),
            local_dir: project_dir.map(Path::to_path_buf),
        }],
        safe_states: BTreeMap::new(),
    };

    for root_edge in root_edges {
        let mut via = vec![root_edge.step.clone()];
        let _ = checker.visit(&root_edge.library, &mut via, &root_edge.exclusions)?;
    }

    Ok(())
}

impl CycleChecker<'_> {
    fn visit<E>(
        &mut self,
        library: &LibraryName,
        via: &mut Vec<DependencyStep>,
        exclusions: &BTreeSet<LibraryName>,
    ) -> Result<ReachableNodes, GraphResolveError<E>> {
        if let Some(states) = self.safe_states.get(library)
            && let Some(cached) = states.iter().find(|state| {
                exclusions_at_least_as_permissive(&state.exclusions, exclusions)
                    && !state.reachable.intersects_stack(&self.stack)
            })
        {
            return Ok(cached.reachable.clone());
        }

        let index = *self
            .library_indices
            .get(library)
            .expect("selected library must have an index");
        let coord = &self.libraries[index].coordinate;
        let local_dir = coord.local_dir().map(Path::to_path_buf);

        self.stack.push(CycleStackEntry {
            owner: LibraryOwner::Library(library.clone()),
            coordinate: Some(coord.clone()),
            local_dir: local_dir.clone(),
        });

        let mut reachable = ReachableNodes::default();
        reachable.libraries.insert(library.clone());
        if let Some(dir) = local_dir {
            reachable.local_dirs.insert(dir);
        }

        let cache_key = (library.clone(), coord.key());
        let outgoing = self
            .metadata_cache
            .get(&cache_key)
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        for edge in outgoing {
            if exclusions_match(exclusions, &edge.library) {
                continue;
            }
            let child_index = *self
                .library_indices
                .get(&edge.library)
                .expect("unexcluded reachable edge must point to a selected library");
            let child_coord = &self.libraries[child_index].coordinate;
            let child_local_dir = child_coord.local_dir();

            let step = DependencyStep {
                library: edge.library.clone(),
                declared_coordinate: edge.coordinate.clone(),
                selected_coordinate: child_coord.clone(),
                declared_at: edge.declared_at.clone(),
            };
            via.push(step);

            if let Some(cycle_start) = self.stack.iter().position(|entry| {
                matches!(&entry.owner, LibraryOwner::Library(name) if name == &edge.library)
                    || matches!(
                        (entry.local_dir.as_deref(), child_local_dir),
                        (Some(ancestor_dir), Some(target_dir)) if ancestor_dir == target_dir
                    )
            }) {
                let mut cycle: Vec<CycleNode> = self.stack[cycle_start..]
                    .iter()
                    .map(|entry| CycleNode {
                        owner: entry.owner.clone(),
                        coordinate: entry.coordinate.clone(),
                    })
                    .collect();
                cycle.push(CycleNode {
                    owner: LibraryOwner::Library(edge.library.clone()),
                    coordinate: Some(child_coord.clone()),
                });
                let err = GraphResolveErrorKind::Cycle {
                    cycle,
                    via: via.clone(),
                    declared_at: edge.declared_at.clone(),
                }
                .into();
                via.pop();
                self.stack.pop();
                return Err(err);
            }

            let mut next_exclusions = exclusions.clone();
            next_exclusions.extend(edge.exclusions.iter().cloned());
            if let Some(extra) = self.override_exclusions.get(&edge.library) {
                next_exclusions.extend(extra.iter().cloned());
            }

            let child_reachable = self.visit(&edge.library, via, &next_exclusions)?;
            reachable.extend_from(&child_reachable);
            via.pop();
        }

        self.stack.pop();

        let states = self.safe_states.entry(library.clone()).or_default();
        if !states.iter().any(|state| &state.exclusions == exclusions) {
            states.push(SafeState {
                exclusions: exclusions.clone(),
                reachable: reachable.clone(),
            });
        }

        Ok(reachable)
    }
}

/// Match an exclusion entry (exact `group/artifact`, `group/*`, `*/artifact`, or `*/*`)
/// against a concrete library coordinate.
fn exclusion_pattern_matches(pattern: &LibraryName, target: &LibraryName) -> bool {
    (pattern.group() == "*" || pattern.group() == target.group())
        && (pattern.artifact() == "*" || pattern.artifact() == target.artifact())
}

fn exclusions_match(exclusions: &BTreeSet<LibraryName>, target: &LibraryName) -> bool {
    exclusions
        .iter()
        .any(|pattern| exclusion_pattern_matches(pattern, target))
}

/// Return `true` when every library matched by `prev` is also matched by `next`
/// (so exploring a node under `prev` already covers every edge allowed under `next`).
fn exclusions_at_least_as_permissive(
    prev: &BTreeSet<LibraryName>,
    next: &BTreeSet<LibraryName>,
) -> bool {
    prev.iter().all(|prev_pat| {
        next.iter()
            .any(|next_pat| exclusion_pattern_matches(next_pat, prev_pat))
    })
}
