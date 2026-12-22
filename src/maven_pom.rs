//! Maven POM (Model 4.0.0) parsing, parent inheritance, property interpolation,
//! `dependencyManagement` (including BOM imports), and transitive dependency
//! extraction for `light-cljs`.
//!
//! Supported scope:
//! - Strict pure-Rust XML parsing (no DTD entity expansion / XXE).
//! - POM-only parent inheritance chains (always fetched via [`PomFetcher`], never
//!   local `<relativePath>` and never fetching parent JARs).
//! - Property inheritance, child overrides, chained property interpolation, and
//!   standard `${project.*}` / `${pom.*}` / `${parent.*}` model properties.
//! - `<dependencyManagement>` version, scope, optionality, and exclusion
//!   inheritance, plus `<scope>import</scope><type>pom</type>` BOM imports.
//! - Active `compile` and `runtime` edges with carried `<exclusions>` (including
//!   exact and `*` wildcard exclusions).
//! - Omission of `<optional>true</optional>`, `test`, and `provided` edges.
//! - Automatic skipping of `org.clojure/clojure` and
//!   `org.clojure/clojurescript` infrastructure coordinates.
//! - Strict refusal to execute `<build>`/`<plugins>` or contact POM-declared
//!   `<repositories>` / `<pluginRepositories>` URLs.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs,
    path::{Path, PathBuf},
};

use crate::{
    dependency_graph::{DeclarationSite, DependencyEdge, ResolvedCoordinate},
    library_manifest::LibraryName,
    maven_resolver::{
        CachedArtifact, MavenResolveError, MavenResolveErrorKind, MavenResolver,
        validate_maven_coordinate,
    },
};

const MAX_XML_DEPTH: usize = 512;
const MAX_XML_ELEMENTS: usize = 100_000;
const MAX_PARENT_DEPTH: usize = 32;
const MAX_BOM_DEPTH: usize = 32;
const MAX_INTERPOLATION_DEPTH: usize = 32;
const MAX_INTERPOLATION_BYTES: usize = 4 * 1024;
const MAX_INTERPOLATION_EXPANSIONS: usize = 256;
const MAX_ERROR_PROPERTY_NAME_BYTES: usize = 128;

// ---------------------------------------------------------------------------
// Public model types

/// Exact Maven POM coordinate (`group/artifact` + `version`).
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PomCoordinate {
    pub library: LibraryName,
    pub version: String,
}

impl PomCoordinate {
    pub fn new(library: LibraryName, version: impl Into<String>) -> Self {
        Self {
            library,
            version: version.into(),
        }
    }
}

impl fmt::Display for PomCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.library, self.version)
    }
}

/// Supported Maven `<packaging>` kinds for resolved coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PomPackaging {
    /// JAR-backed artifact (`jar` default, or OSGi `bundle`).
    Jar,
    /// POM-only artifact (`pom`) carrying metadata and transitive edges without
    /// a JAR archive.
    Pom,
}

/// Active Maven dependency scopes carried into the `light-cljs` graph.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PomDependencyScope {
    Compile,
    Runtime,
}

impl fmt::Display for PomDependencyScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Compile => f.write_str("compile"),
            Self::Runtime => f.write_str("runtime"),
        }
    }
}

/// Supported Maven dependency `<type>` values on active edges.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PomArtifactType {
    Jar,
}

/// One active transitive dependency resolved from a Maven POM.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PomDependency {
    pub library: LibraryName,
    pub version: String,
    pub scope: PomDependencyScope,
    pub artifact_type: PomArtifactType,
    pub exclusions: Vec<LibraryName>,
}

/// An infrastructure dependency (such as `org.clojure/clojure` or
/// `org.clojure/clojurescript`) skipped during POM edge extraction.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SkippedInfrastructureDependency {
    pub library: LibraryName,
    pub version: Option<String>,
    pub scope: PomDependencyScope,
}

/// Return `true` when `library` is JVM Clojure or upstream ClojureScript
/// compiler infrastructure skipped during transitive POM resolution.
pub fn is_skipped_infrastructure(library: &LibraryName) -> bool {
    library.group() == "org.clojure" && matches!(library.artifact(), "clojure" | "clojurescript")
}

/// Parsed raw `<parent>` reference from a single POM XML document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawParent {
    pub group_id: Option<String>,
    pub artifact_id: Option<String>,
    pub version: Option<String>,
}

/// Parsed raw `<exclusion>` element from a single POM XML document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawExclusion {
    pub group_id: Option<String>,
    pub artifact_id: Option<String>,
}

/// Parsed raw `<dependency>` element from `<dependencies>` or
/// `<dependencyManagement>`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawDependency {
    pub group_id: Option<String>,
    pub artifact_id: Option<String>,
    pub version: Option<String>,
    pub artifact_type: Option<String>,
    pub classifier: Option<String>,
    pub scope: Option<String>,
    pub optional: Option<String>,
    pub exclusions: Vec<RawExclusion>,
}

/// Parsed raw single-file Maven POM before parent inheritance and property
/// interpolation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RawPom {
    pub model_version: Option<String>,
    pub parent: Option<RawParent>,
    pub group_id: Option<String>,
    pub artifact_id: Option<String>,
    pub version: Option<String>,
    pub packaging: Option<String>,
    pub properties: BTreeMap<String, String>,
    pub dependency_management: Vec<RawDependency>,
    pub dependencies: Vec<RawDependency>,
    pub has_relocation: bool,
    pub unsupported_active_profiles: Vec<String>,
}

/// Effective POM after parent inheritance, property interpolation,
/// `dependencyManagement` (including BOM imports), scope/optional filtering,
/// and infrastructure skipping.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectivePom {
    pub coordinate: PomCoordinate,
    pub packaging: PomPackaging,
    /// Ancestor parent POM coordinates ordered from immediate parent to root.
    pub parent_chain: Vec<PomCoordinate>,
    /// Merged raw `<properties>` along the parent chain (child overrides parent).
    pub properties: BTreeMap<String, String>,
    /// Active compile/runtime transitive dependencies.
    pub dependencies: Vec<PomDependency>,
    /// Infrastructure coordinates skipped during transitive edge extraction.
    pub skipped_infrastructure: Vec<SkippedInfrastructureDependency>,
    /// Path to the cached POM file on disk, when available.
    pub pom_path: Option<PathBuf>,
    /// Resolved `dependencyManagement` table retained for BOM import consumers.
    managed_entries: BTreeMap<DependencyKey, ResolvedManagedEntry>,
}

impl EffectivePom {
    /// Convert active transitive POM dependencies into graph [`DependencyEdge`]s.
    pub fn dependency_edges(&self) -> Vec<DependencyEdge> {
        let declared_at = self
            .pom_path
            .as_ref()
            .map(|path| DeclarationSite::new(path.clone(), None));
        self.dependencies
            .iter()
            .map(|dep| {
                let mut edge = DependencyEdge::new(
                    dep.library.clone(),
                    ResolvedCoordinate::maven(dep.version.clone()),
                )
                .with_exclusions(dep.exclusions.iter().cloned());
                if let Some(site) = &declared_at {
                    edge = edge.with_declaration(site.clone());
                }
                edge
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Errors

/// Error parsing or resolving a Maven POM and its inheritance chain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PomError(Box<PomErrorKind>);

impl PomError {
    pub fn kind(&self) -> &PomErrorKind {
        &self.0
    }

    pub fn into_kind(self) -> PomErrorKind {
        *self.0
    }

    fn is_property_expansion_limit_exceeded(&self) -> bool {
        matches!(
            self.0.as_ref(),
            PomErrorKind::PropertyExpansionLimitExceeded { .. }
        )
    }
}

impl From<PomErrorKind> for PomError {
    fn from(kind: PomErrorKind) -> Self {
        Self(Box::new(kind))
    }
}

impl fmt::Display for PomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for PomError {}

/// Detailed variant of [`PomError`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PomErrorKind {
    /// Malformed or unsafe XML in a POM file.
    MalformedXml {
        coordinate: Option<PomCoordinate>,
        path: Option<PathBuf>,
        reason: String,
    },
    /// Fetching a POM (target, parent, or imported BOM) failed.
    Fetch {
        coordinate: PomCoordinate,
        source: MavenResolveError,
    },
    /// Reading a cached POM file from disk failed.
    Io {
        coordinate: Option<PomCoordinate>,
        path: PathBuf,
        message: String,
    },
    /// Parent POM inheritance formed a cycle (`A -> B -> A`).
    ParentCycle { cycle: Vec<PomCoordinate> },
    /// BOM import chain formed a cycle.
    BomCycle { cycle: Vec<PomCoordinate> },
    /// Parent or BOM inheritance exceeded the safety depth limit.
    InheritanceDepthExceeded {
        coordinate: PomCoordinate,
        max_depth: usize,
    },
    /// Property interpolation formed a cycle (`${a} -> ${b} -> ${a}`).
    PropertyCycle {
        coordinate: PomCoordinate,
        cycle: Vec<String>,
    },
    /// Property interpolation exceeded the expanded byte or expansion-count budget.
    PropertyExpansionLimitExceeded {
        coordinate: PomCoordinate,
        field: String,
        property: Option<String>,
        max_bytes: usize,
        max_expansions: usize,
        reason: String,
    },
    /// A referenced `${property}` could not be resolved.
    UnresolvedProperty {
        coordinate: PomCoordinate,
        field: String,
        property: String,
    },
    /// An active dependency has neither a direct nor a managed version.
    UnresolvedVersion {
        coordinate: PomCoordinate,
        dependency: LibraryName,
    },
    /// A version in a POM dependency, parent, or BOM is dynamic or invalid.
    UnsupportedVersion {
        coordinate: PomCoordinate,
        target: LibraryName,
        version: String,
        reason: String,
    },
    /// Missing or invalid Maven coordinate in a POM, parent, dependency, or exclusion.
    InvalidCoordinate {
        coordinate: Option<PomCoordinate>,
        field: String,
        reason: String,
    },
    /// Unsupported Maven POM metadata (packaging, scope, type, classifier,
    /// modelVersion, relocation, or active-by-default dependency profile).
    UnsupportedMetadata {
        coordinate: PomCoordinate,
        detail: String,
    },
}

impl fmt::Display for PomErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedXml {
                coordinate,
                path,
                reason,
            } => {
                f.write_str("malformed Maven POM XML")?;
                if let Some(coord) = coordinate {
                    write!(f, " for {coord}")?;
                }
                if let Some(path) = path {
                    write!(f, " ({})", path.display())?;
                }
                write!(f, ": {reason}")
            }
            Self::Fetch { coordinate, source } => {
                write!(f, "failed to fetch Maven POM for {coordinate}: {source}")
            }
            Self::Io {
                coordinate,
                path,
                message,
            } => {
                if let Some(coord) = coordinate {
                    write!(
                        f,
                        "cannot read Maven POM for {coord} ({}): {message}",
                        path.display()
                    )
                } else {
                    write!(f, "{}: {message}", path.display())
                }
            }
            Self::ParentCycle { cycle } => {
                f.write_str("Maven parent POM cycle: ")?;
                format_coord_chain(f, cycle)
            }
            Self::BomCycle { cycle } => {
                f.write_str("Maven BOM import cycle: ")?;
                format_coord_chain(f, cycle)
            }
            Self::InheritanceDepthExceeded {
                coordinate,
                max_depth,
            } => write!(
                f,
                "Maven POM inheritance/import depth exceeded limit ({max_depth}) while resolving {coordinate}"
            ),
            Self::PropertyCycle { coordinate, cycle } => {
                write!(
                    f,
                    "cyclic Maven property interpolation in POM {coordinate}: "
                )?;
                for (idx, name) in cycle.iter().enumerate() {
                    if idx > 0 {
                        f.write_str(" -> ")?;
                    }
                    write!(f, "${{{name}}}")?;
                }
                Ok(())
            }
            Self::PropertyExpansionLimitExceeded {
                coordinate,
                field,
                property,
                reason,
                ..
            } => {
                write!(
                    f,
                    "Maven property interpolation in {field} of POM {coordinate} exceeded limit"
                )?;
                if let Some(prop) = property {
                    write!(f, " while expanding ${{{prop}}}")?;
                }
                write!(f, ": {reason}")
            }
            Self::UnresolvedProperty {
                coordinate,
                field,
                property,
            } => write!(
                f,
                "unresolved Maven property ${{{property}}} in {field} of POM {coordinate}"
            ),
            Self::UnresolvedVersion {
                coordinate,
                dependency,
            } => write!(
                f,
                "unresolved version for Maven dependency {dependency} declared in POM {coordinate} \
                 (no direct <version> and no matching <dependencyManagement> entry)"
            ),
            Self::UnsupportedVersion {
                coordinate,
                target,
                version,
                reason,
            } => write!(
                f,
                "unsupported Maven version {version:?} for {target} in POM {coordinate}: {reason}"
            ),
            Self::InvalidCoordinate {
                coordinate,
                field,
                reason,
            } => {
                if let Some(coord) = coordinate {
                    write!(f, "invalid {field} in POM {coord}: {reason}")
                } else {
                    write!(f, "invalid {field} in POM: {reason}")
                }
            }
            Self::UnsupportedMetadata { coordinate, detail } => {
                write!(
                    f,
                    "unsupported Maven POM metadata in {coordinate}: {detail}"
                )
            }
        }
    }
}

fn format_coord_chain(f: &mut fmt::Formatter<'_>, chain: &[PomCoordinate]) -> fmt::Result {
    for (idx, coord) in chain.iter().enumerate() {
        if idx > 0 {
            f.write_str(" -> ")?;
        }
        write!(f, "{coord}")?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// POM fetcher abstraction and caching resolver

/// Raw XML text and optional on-disk path returned by a [`PomFetcher`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FetchedPom {
    pub xml: String,
    pub path: Option<PathBuf>,
}

/// Source of raw POM documents for [`PomResolver`].
///
/// Implementations must fetch only `.pom` documents (never `.jar` archives)
/// and must never follow arbitrary `<repositories>` declared inside POM files.
pub trait PomFetcher {
    fn fetch_pom(&mut self, library: &LibraryName, version: &str) -> Result<FetchedPom, PomError>;
}

/// [`PomFetcher`] adapter backed by a [`MavenResolver`].
pub struct MavenPomFetcher<'a> {
    resolver: &'a MavenResolver,
}

impl<'a> MavenPomFetcher<'a> {
    pub fn new(resolver: &'a MavenResolver) -> Self {
        Self { resolver }
    }
}

impl PomFetcher for MavenPomFetcher<'_> {
    fn fetch_pom(&mut self, library: &LibraryName, version: &str) -> Result<FetchedPom, PomError> {
        let coord = PomCoordinate::new(library.clone(), version);
        let artifact = self
            .resolver
            .fetch_pom(library, version)
            .map_err(|source| PomErrorKind::Fetch {
                coordinate: coord.clone(),
                source,
            })?;
        read_cached_pom_artifact(&artifact, &coord)
    }
}

fn read_cached_pom_artifact(
    artifact: &CachedArtifact,
    coord: &PomCoordinate,
) -> Result<FetchedPom, PomError> {
    let bytes = fs::read(&artifact.path).map_err(|error| PomErrorKind::Io {
        coordinate: Some(coord.clone()),
        path: artifact.path.clone(),
        message: error.to_string(),
    })?;
    let xml = String::from_utf8(bytes).map_err(|_| PomErrorKind::MalformedXml {
        coordinate: Some(coord.clone()),
        path: Some(artifact.path.clone()),
        reason: "POM file is not valid UTF-8".to_owned(),
    })?;
    Ok(FetchedPom {
        xml,
        path: Some(artifact.path.clone()),
    })
}

/// Session-scoped caching Maven POM resolver.
///
/// Caches parsed raw POMs and resolved effective POMs in memory so shared
/// parents (such as `org.clojure/pom.contrib`) and BOMs are fetched and parsed
/// at most once per graph resolution.
#[derive(Clone, Debug, Default)]
pub struct PomResolver {
    raw_cache: BTreeMap<PomCoordinate, (RawPom, Option<PathBuf>)>,
    effective_cache: BTreeMap<PomCoordinate, EffectivePom>,
}

impl PomResolver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Resolve the effective POM for `(library, version)` using `fetcher`.
    pub fn resolve<F: PomFetcher>(
        &mut self,
        fetcher: &mut F,
        library: &LibraryName,
        version: &str,
    ) -> Result<EffectivePom, PomError> {
        let coord = PomCoordinate::new(library.clone(), version);
        let mut active_boms = Vec::new();
        self.resolve_inner(fetcher, &coord, None, &mut active_boms, 0)
    }

    /// Resolve the effective POM starting from an already-fetched
    /// [`CachedArtifact`] POM, fetching any parent POMs or imported BOMs via
    /// `maven_resolver` (never fetching parent/BOM JARs and never following
    /// POM-declared repository URLs).
    pub fn resolve_from_cached(
        &mut self,
        maven_resolver: &MavenResolver,
        pom: &CachedArtifact,
    ) -> Result<EffectivePom, PomError> {
        let coord = PomCoordinate::new(
            pom.provenance.library.clone(),
            pom.provenance.version.clone(),
        );
        if let Some(cached) = self.effective_cache.get(&coord) {
            return Ok(cached.clone());
        }
        let fetched = read_cached_pom_artifact(pom, &coord)?;
        let mut fetcher = MavenPomFetcher::new(maven_resolver);
        let mut active_boms = Vec::new();
        self.resolve_inner(&mut fetcher, &coord, Some(fetched), &mut active_boms, 0)
    }

    pub(crate) fn loaded_pom_paths(&self) -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = self
            .raw_cache
            .values()
            .filter_map(|(_, path)| path.clone())
            .collect();
        paths.sort();
        paths.dedup();
        paths
    }

    fn load_raw<F: PomFetcher>(
        &mut self,
        fetcher: &mut F,
        coord: &PomCoordinate,
        prefetched: Option<FetchedPom>,
    ) -> Result<(RawPom, Option<PathBuf>), PomError> {
        if let Some(cached) = self.raw_cache.get(coord) {
            return Ok(cached.clone());
        }
        let fetched = match prefetched {
            Some(fetched) => fetched,
            None => fetcher.fetch_pom(&coord.library, &coord.version)?,
        };
        let raw = parse_pom_str_with_context(&fetched.xml, Some(coord), fetched.path.as_deref())?;
        let entry = (raw, fetched.path);
        self.raw_cache.insert(coord.clone(), entry.clone());
        Ok(entry)
    }

    fn resolve_inner<F: PomFetcher>(
        &mut self,
        fetcher: &mut F,
        target_coord: &PomCoordinate,
        prefetched: Option<FetchedPom>,
        active_boms: &mut Vec<PomCoordinate>,
        bom_depth: usize,
    ) -> Result<EffectivePom, PomError> {
        if let Some(cached) = self.effective_cache.get(target_coord) {
            return Ok(cached.clone());
        }

        // 1. Walk parent chain (POM-only) from child up to root ancestor.
        let mut chain_coords: Vec<PomCoordinate> = Vec::new();
        let mut chain_poms: Vec<(RawPom, Option<PathBuf>)> = Vec::new();
        let mut current_coord = target_coord.clone();
        let mut current_prefetched = prefetched;

        loop {
            if let Some(pos) = chain_coords.iter().position(|c| c == &current_coord) {
                let mut cycle = chain_coords[pos..].to_vec();
                cycle.push(current_coord);
                return Err(PomErrorKind::ParentCycle { cycle }.into());
            }
            if chain_coords.len() > MAX_PARENT_DEPTH {
                return Err(PomErrorKind::InheritanceDepthExceeded {
                    coordinate: current_coord,
                    max_depth: MAX_PARENT_DEPTH,
                }
                .into());
            }

            let (raw, path) = self.load_raw(fetcher, &current_coord, current_prefetched.take())?;
            validate_raw_pom_basics(&current_coord, &raw)?;

            let next_parent = raw
                .parent
                .as_ref()
                .map(|parent| parse_parent_coordinate(&current_coord, parent))
                .transpose()?;

            chain_coords.push(current_coord);
            chain_poms.push((raw, path));

            match next_parent {
                Some(parent_coord) => {
                    if let Some(pos) = active_boms.iter().position(|c| c == &parent_coord) {
                        let mut cycle = active_boms[pos..].to_vec();
                        cycle.push(parent_coord);
                        return Err(PomErrorKind::BomCycle { cycle }.into());
                    }
                    current_coord = parent_coord;
                }
                None => break,
            }
        }

        // 2. Compute and validate effective coordinates along the parent chain.
        for (idx, ((raw, _), expected_coord)) in chain_poms.iter().zip(&chain_coords).enumerate() {
            let parent = chain_coords.get(idx + 1);
            let group_id = resolve_effective_group_id(expected_coord, raw, parent)?;
            let artifact_id = resolve_effective_artifact_id(expected_coord, raw)?;
            let version = resolve_effective_version(expected_coord, raw, parent)?;
            if group_id != expected_coord.library.group()
                || artifact_id != expected_coord.library.artifact()
                || version != expected_coord.version
            {
                return Err(PomErrorKind::InvalidCoordinate {
                    coordinate: Some(expected_coord.clone()),
                    field: "project coordinates".to_owned(),
                    reason: format!(
                        "POM declares {group_id}/{artifact_id}:{version}, expected {expected_coord}"
                    ),
                }
                .into());
            }
        }

        let (target_raw, target_path) = &chain_poms[0];
        let immediate_parent = chain_coords.get(1);
        let effective_group_id = target_coord.library.group().to_owned();
        let effective_artifact_id = target_coord.library.artifact().to_owned();
        let effective_version = target_coord.version.clone();

        // 3. Merge raw `<properties>` from root ancestor down to target child.
        let mut merged_properties: BTreeMap<String, String> = BTreeMap::new();
        for (raw, _) in chain_poms.iter().rev() {
            for (key, value) in &raw.properties {
                merged_properties.insert(key.clone(), value.clone());
            }
        }

        // Resolve `<packaging>` (NOT inherited from parent; defaults to "jar").
        let raw_packaging = target_raw.packaging.as_deref().unwrap_or("jar");
        let temp_ctx = PropertyContext {
            coordinate: target_coord,
            effective_group_id: &effective_group_id,
            effective_artifact_id: &effective_artifact_id,
            effective_version: &effective_version,
            effective_packaging: raw_packaging,
            parent: immediate_parent,
            properties: &merged_properties,
        };
        let interpolated_packaging = temp_ctx.interpolate("<packaging>", raw_packaging)?;
        let packaging = parse_packaging(target_coord, &interpolated_packaging)?;

        let prop_ctx = PropertyContext {
            coordinate: target_coord,
            effective_group_id: &effective_group_id,
            effective_artifact_id: &effective_artifact_id,
            effective_version: &effective_version,
            effective_packaging: &interpolated_packaging,
            parent: immediate_parent,
            properties: &merged_properties,
        };

        // 4. Build effective `<dependencyManagement>` in Maven's `DefaultModelBuilder`
        //    order:
        //    (a) Assemble inherited `<dependencyManagement>` across the parent chain
        //        from child up to root ancestor. Direct entries and `<scope>import</scope>`
        //        entries share the same management key `(groupId, artifactId, type, classifier)`
        //        and child entries replace parent entries as whole entries (never merging
        //        fields from lower-precedence entries).
        //    (b) Import BOMs in assembled order (child imports before parent imports),
        //        inserting each imported entry only if its key is not already present
        //        (`DefaultDependencyManagementImporter` semantics: imports never overwrite
        //        or fill missing fields of existing entries).
        let mut managed_table: BTreeMap<DependencyKey, ManagedEntry> = BTreeMap::new();
        let mut inherited_keys: BTreeSet<DependencyKey> = BTreeSet::new();
        let mut bom_imports: Vec<(LibraryName, &RawDependency)> = Vec::new();
        for (raw, _) in &chain_poms {
            for entry in &raw.dependency_management {
                let is_import = entry
                    .scope
                    .as_deref()
                    .map(|s| prop_ctx.interpolate("<dependencyManagement><scope>", s))
                    .transpose()?
                    .is_some_and(|s| s.eq_ignore_ascii_case("import"));
                if is_import {
                    let (key, library) = resolve_bom_import_key(target_coord, &prop_ctx, entry)?;
                    if inherited_keys.insert(key) {
                        bom_imports.push((library, entry));
                    }
                    continue;
                }
                // Try to resolve the management key; if an unused entry
                // contains an unresolvable groupId/artifactId, only fail if
                // we cannot interpolate it. In practice groupId/artifactId
                // only reference project.* or known constants.
                let Some(key) = resolve_managed_key(&prop_ctx, entry)? else {
                    continue;
                };
                if inherited_keys.insert(key.clone()) {
                    managed_table.insert(key, ManagedEntry::deferred(entry));
                }
            }
        }

        active_boms.push(target_coord.clone());
        let mgmt_result = (|| -> Result<(), PomError> {
            for (library, import_entry) in bom_imports {
                let bom_coord =
                    resolve_bom_import_coordinate(target_coord, &prop_ctx, library, import_entry)?;
                if let Some(pos) = active_boms.iter().position(|c| c == &bom_coord) {
                    let mut cycle = active_boms[pos..].to_vec();
                    cycle.push(bom_coord);
                    return Err(PomErrorKind::BomCycle { cycle }.into());
                }
                if let Some(pos) = chain_coords.iter().position(|c| c == &bom_coord) {
                    let mut cycle = chain_coords[..=pos].to_vec();
                    cycle.reverse();
                    cycle.push(bom_coord);
                    return Err(PomErrorKind::BomCycle { cycle }.into());
                }
                if bom_depth >= MAX_BOM_DEPTH {
                    return Err(PomErrorKind::InheritanceDepthExceeded {
                        coordinate: bom_coord,
                        max_depth: MAX_BOM_DEPTH,
                    }
                    .into());
                }
                let bom_effective =
                    self.resolve_inner(fetcher, &bom_coord, None, active_boms, bom_depth + 1)?;
                for (key, resolved_entry) in bom_effective.managed_entries {
                    managed_table
                        .entry(key)
                        .or_insert_with(|| ManagedEntry::from_pre_resolved(resolved_entry));
                }
            }
            Ok(())
        })();
        active_boms.pop();
        mgmt_result?;

        // 5. Merge `<dependencies>` from root ancestor down to target child
        //    (child overrides parent for the same (groupId, artifactId, type, classifier)).
        let mut merged_deps_order: Vec<DependencyKey> = Vec::new();
        let mut merged_deps: BTreeMap<DependencyKey, (RawDependency, Option<PomError>)> =
            BTreeMap::new();
        for (raw, _) in chain_poms.iter().rev() {
            for dep in &raw.dependencies {
                let (key, deferred_key_err) = resolve_dependency_key(target_coord, &prop_ctx, dep)?;
                if !merged_deps.contains_key(&key) {
                    merged_deps_order.push(key.clone());
                }
                merged_deps.insert(key, (dep.clone(), deferred_key_err));
            }
        }

        // 6. Evaluate active dependencies against `managed_table`.
        let mut dependencies: Vec<PomDependency> = Vec::new();
        let mut skipped_infrastructure: Vec<SkippedInfrastructureDependency> = Vec::new();

        for key in merged_deps_order {
            let (raw_dep, deferred_key_err) = merged_deps
                .remove(&key)
                .expect("ordered key exists in merged_deps");
            let managed = managed_table.get(&key);

            // Resolve `<optional>` (direct > managed > false).
            let optional_str = match &raw_dep.optional {
                Some(raw_opt) => Some(prop_ctx.interpolate("<dependency><optional>", raw_opt)?),
                None => match managed.and_then(|m| m.optional.as_ref()) {
                    Some(text) => {
                        Some(text.resolve(&prop_ctx, "<dependencyManagement><optional>")?)
                    }
                    None => None,
                },
            };
            let is_optional = parse_optional_flag(target_coord, &key, optional_str.as_deref())?;
            if is_optional {
                continue;
            }

            // Resolve `<scope>` (direct > managed > "compile").
            let scope_str = match &raw_dep.scope {
                Some(raw_scope) => Some(prop_ctx.interpolate("<dependency><scope>", raw_scope)?),
                None => match managed.and_then(|m| m.scope.as_ref()) {
                    Some(text) => Some(text.resolve(&prop_ctx, "<dependencyManagement><scope>")?),
                    None => None,
                },
            };
            let scope = match parse_dependency_scope(target_coord, &key, scope_str.as_deref())? {
                ScopeDecision::Include(scope) => scope,
                ScopeDecision::Omit => continue,
            };

            let dep_lib = build_library_name(
                Some(target_coord),
                "<dependency>",
                &key.group_id,
                &key.artifact_id,
            )?;

            // Skip org.clojure/clojure and org.clojure/clojurescript infrastructure.
            if is_skipped_infrastructure(&dep_lib) {
                let mut best_effort_version = None;
                if let Some(raw_ver) = raw_dep.version.as_deref() {
                    match prop_ctx.interpolate("<dependency><version>", raw_ver) {
                        Ok(v) => best_effort_version = Some(v),
                        Err(err) if err.is_property_expansion_limit_exceeded() => return Err(err),
                        Err(_) => {}
                    }
                }
                if best_effort_version.is_none()
                    && let Some(text) = managed.and_then(|m| m.version.as_ref())
                {
                    match text.resolve(&prop_ctx, "<dependencyManagement><version>") {
                        Ok(v) => best_effort_version = Some(v),
                        Err(err) if err.is_property_expansion_limit_exceeded() => return Err(err),
                        Err(_) => {}
                    }
                }
                skipped_infrastructure.push(SkippedInfrastructureDependency {
                    library: dep_lib,
                    version: best_effort_version,
                    scope,
                });
                continue;
            }

            // Surface any deferred `<type>` or `<classifier>` interpolation error now
            // that we know this edge is active and non-infrastructure.
            if let Some(err) = deferred_key_err {
                return Err(err);
            }

            // Validate `<classifier>` and `<type>` on active edges.
            if !key.classifier.is_empty() {
                return Err(PomErrorKind::UnsupportedMetadata {
                    coordinate: target_coord.clone(),
                    detail: format!(
                        "dependency {dep_lib} uses unsupported Maven <classifier> {:?}",
                        key.classifier
                    ),
                }
                .into());
            }
            let artifact_type =
                parse_active_artifact_type(target_coord, &dep_lib, &key.artifact_type)?;

            // Resolve `<version>` (direct > managed > UnresolvedVersion).
            let version = match &raw_dep.version {
                Some(raw_ver) => {
                    let v = prop_ctx.interpolate("<dependency><version>", raw_ver)?;
                    if v.is_empty() { None } else { Some(v) }
                }
                None => match managed.and_then(|m| m.version.as_ref()) {
                    Some(text) => {
                        let v = text.resolve(&prop_ctx, "<dependencyManagement><version>")?;
                        if v.is_empty() { None } else { Some(v) }
                    }
                    None => None,
                },
            };
            let Some(version) = version else {
                return Err(PomErrorKind::UnresolvedVersion {
                    coordinate: target_coord.clone(),
                    dependency: dep_lib,
                }
                .into());
            };
            validate_pom_dependency_version(target_coord, &dep_lib, &version)?;

            // Resolve and union `<exclusions>` (direct + managed).
            let mut exclusions_set: BTreeSet<LibraryName> = BTreeSet::new();
            for raw_excl in &raw_dep.exclusions {
                let excl = resolve_raw_exclusion(target_coord, &prop_ctx, raw_excl)?;
                exclusions_set.insert(excl);
            }
            if let Some(managed_entry) = managed {
                for managed_excl in &managed_entry.exclusions {
                    let excl = managed_excl.resolve(target_coord, &prop_ctx)?;
                    exclusions_set.insert(excl);
                }
            }

            dependencies.push(PomDependency {
                library: dep_lib,
                version,
                scope,
                artifact_type,
                exclusions: exclusions_set.into_iter().collect(),
            });
        }

        // 7. Snapshot resolved managed entries for potential BOM import consumers.
        let mut resolved_managed: BTreeMap<DependencyKey, ResolvedManagedEntry> = BTreeMap::new();
        for (key, entry) in managed_table {
            resolved_managed.insert(key, entry.finalize(&prop_ctx, target_coord)?);
        }

        let effective = EffectivePom {
            coordinate: target_coord.clone(),
            packaging,
            parent_chain: chain_coords.into_iter().skip(1).collect(),
            properties: merged_properties,
            dependencies,
            skipped_infrastructure,
            pom_path: target_path.clone(),
            managed_entries: resolved_managed,
        };
        self.effective_cache
            .insert(target_coord.clone(), effective.clone());
        Ok(effective)
    }
}

// ---------------------------------------------------------------------------
// Resolution helpers

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
struct DependencyKey {
    group_id: String,
    artifact_id: String,
    artifact_type: String,
    classifier: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ManagedText {
    Deferred(String),
    PreResolved(Result<String, PomError>),
}

impl ManagedText {
    fn resolve(&self, ctx: &PropertyContext<'_>, field: &str) -> Result<String, PomError> {
        match self {
            Self::Deferred(raw) => ctx.interpolate(field, raw),
            Self::PreResolved(res) => res.clone(),
        }
    }

    fn finalize(&self, ctx: &PropertyContext<'_>, field: &str) -> Result<String, PomError> {
        self.resolve(ctx, field)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ManagedExclusion {
    Deferred(RawExclusion),
    PreResolved(Result<LibraryName, PomError>),
}

impl ManagedExclusion {
    fn resolve(
        &self,
        coord: &PomCoordinate,
        ctx: &PropertyContext<'_>,
    ) -> Result<LibraryName, PomError> {
        match self {
            Self::Deferred(raw) => resolve_raw_exclusion(coord, ctx, raw),
            Self::PreResolved(res) => res.clone(),
        }
    }
}

#[derive(Clone, Debug)]
struct ManagedEntry {
    version: Option<ManagedText>,
    scope: Option<ManagedText>,
    optional: Option<ManagedText>,
    exclusions: Vec<ManagedExclusion>,
}

impl ManagedEntry {
    fn deferred(raw: &RawDependency) -> Self {
        Self {
            version: raw.version.clone().map(ManagedText::Deferred),
            scope: raw.scope.clone().map(ManagedText::Deferred),
            optional: raw.optional.clone().map(ManagedText::Deferred),
            exclusions: raw
                .exclusions
                .iter()
                .cloned()
                .map(ManagedExclusion::Deferred)
                .collect(),
        }
    }

    fn from_pre_resolved(resolved: ResolvedManagedEntry) -> Self {
        Self {
            version: resolved.version.map(ManagedText::PreResolved),
            scope: resolved.scope.map(ManagedText::PreResolved),
            optional: resolved.optional.map(ManagedText::PreResolved),
            exclusions: resolved
                .exclusions
                .into_iter()
                .map(ManagedExclusion::PreResolved)
                .collect(),
        }
    }

    fn finalize(
        self,
        ctx: &PropertyContext<'_>,
        coord: &PomCoordinate,
    ) -> Result<ResolvedManagedEntry, PomError> {
        let finalize_text = |opt: Option<ManagedText>,
                             field: &str|
         -> Result<Option<Result<String, PomError>>, PomError> {
            match opt {
                None => Ok(None),
                Some(text) => match text.finalize(ctx, field) {
                    Err(err) if err.is_property_expansion_limit_exceeded() => Err(err),
                    other => Ok(Some(other)),
                },
            }
        };

        let version = finalize_text(self.version, "<dependencyManagement><version>")?;
        let scope = finalize_text(self.scope, "<dependencyManagement><scope>")?;
        let optional = finalize_text(self.optional, "<dependencyManagement><optional>")?;
        let mut exclusions = Vec::with_capacity(self.exclusions.len());
        for excl in self.exclusions {
            match excl.resolve(coord, ctx) {
                Err(err) if err.is_property_expansion_limit_exceeded() => return Err(err),
                other => exclusions.push(other),
            }
        }
        Ok(ResolvedManagedEntry {
            version,
            scope,
            optional,
            exclusions,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ResolvedManagedEntry {
    version: Option<Result<String, PomError>>,
    scope: Option<Result<String, PomError>>,
    optional: Option<Result<String, PomError>>,
    exclusions: Vec<Result<LibraryName, PomError>>,
}

struct PropertyContext<'a> {
    coordinate: &'a PomCoordinate,
    effective_group_id: &'a str,
    effective_artifact_id: &'a str,
    effective_version: &'a str,
    effective_packaging: &'a str,
    parent: Option<&'a PomCoordinate>,
    properties: &'a BTreeMap<String, String>,
}

impl PropertyContext<'_> {
    fn lookup(&self, key: &str) -> Option<&str> {
        // 1. Standard model properties (`project.*`, `pom.*`, `parent.*`).
        match key {
            "project.groupId" | "pom.groupId" => return Some(self.effective_group_id),
            "project.artifactId" | "pom.artifactId" => return Some(self.effective_artifact_id),
            "project.version" | "pom.version" => return Some(self.effective_version),
            "project.packaging" | "pom.packaging" => return Some(self.effective_packaging),
            "project.parent.groupId" | "pom.parent.groupId" | "parent.groupId" => {
                return self.parent.map(|p| p.library.group());
            }
            "project.parent.artifactId" | "pom.parent.artifactId" | "parent.artifactId" => {
                return self.parent.map(|p| p.library.artifact());
            }
            "project.parent.version" | "pom.parent.version" | "parent.version" => {
                return self.parent.map(|p| p.version.as_str());
            }
            _ => {}
        }

        // 2. Explicit `<properties>` (child overrides parent).
        if let Some(value) = self.properties.get(key) {
            return Some(value.as_str());
        }

        // 3. Legacy unprefixed model aliases.
        match key {
            "groupId" => Some(self.effective_group_id),
            "artifactId" => Some(self.effective_artifact_id),
            "version" => Some(self.effective_version),
            _ => None,
        }
    }

    fn interpolate(&self, field: &str, input: &str) -> Result<String, PomError> {
        let mut budget = InterpolationBudget::default();
        if !input.contains("${") {
            if input.len() > budget.max_bytes {
                return Err(budget.byte_limit_error(self.coordinate, field, None));
            }
            return Ok(input.to_owned());
        }
        let mut out = String::with_capacity(input.len().min(budget.max_bytes));
        let mut stack = Vec::new();
        self.interpolate_into(field, input, &mut stack, &mut budget, &mut out)?;
        Ok(out)
    }

    fn interpolate_into<'s>(
        &'s self,
        field: &str,
        input: &'s str,
        stack: &mut Vec<&'s str>,
        budget: &mut InterpolationBudget,
        out: &mut String,
    ) -> Result<(), PomError> {
        if !input.contains("${") {
            return budget.push_bounded(self.coordinate, field, input, stack.last().copied(), out);
        }
        let mut rest = input;
        while let Some(start) = rest.find("${") {
            if start > 0 {
                budget.push_bounded(
                    self.coordinate,
                    field,
                    &rest[..start],
                    stack.last().copied(),
                    out,
                )?;
            }
            let after_open = &rest[start + 2..];
            let Some(end) = after_open.find('}') else {
                return Err(PomErrorKind::UnresolvedProperty {
                    coordinate: self.coordinate.clone(),
                    field: field.to_owned(),
                    property: truncate_for_error(after_open, MAX_ERROR_PROPERTY_NAME_BYTES),
                }
                .into());
            };
            let prop_name = &after_open[..end];
            if prop_name.is_empty() {
                return Err(PomErrorKind::UnresolvedProperty {
                    coordinate: self.coordinate.clone(),
                    field: field.to_owned(),
                    property: String::new(),
                }
                .into());
            }
            if let Some(pos) = stack.iter().position(|&existing| existing == prop_name) {
                let mut cycle: Vec<String> = stack[pos..]
                    .iter()
                    .map(|&name| truncate_for_error(name, MAX_ERROR_PROPERTY_NAME_BYTES))
                    .collect();
                cycle.push(truncate_for_error(prop_name, MAX_ERROR_PROPERTY_NAME_BYTES));
                return Err(PomErrorKind::PropertyCycle {
                    coordinate: self.coordinate.clone(),
                    cycle,
                }
                .into());
            }
            if stack.len() >= MAX_INTERPOLATION_DEPTH {
                let mut cycle: Vec<String> = stack
                    .iter()
                    .map(|&name| truncate_for_error(name, MAX_ERROR_PROPERTY_NAME_BYTES))
                    .collect();
                cycle.push(truncate_for_error(prop_name, MAX_ERROR_PROPERTY_NAME_BYTES));
                return Err(PomErrorKind::PropertyCycle {
                    coordinate: self.coordinate.clone(),
                    cycle,
                }
                .into());
            }

            let Some(raw_value) = self.lookup(prop_name) else {
                return Err(PomErrorKind::UnresolvedProperty {
                    coordinate: self.coordinate.clone(),
                    field: field.to_owned(),
                    property: truncate_for_error(prop_name, MAX_ERROR_PROPERTY_NAME_BYTES),
                }
                .into());
            };
            budget.record_expansion(self.coordinate, field, prop_name)?;
            stack.push(prop_name);
            self.interpolate_into(field, raw_value, stack, budget, out)?;
            stack.pop();
            rest = &after_open[end + 1..];
        }
        if !rest.is_empty() {
            budget.push_bounded(self.coordinate, field, rest, stack.last().copied(), out)?;
        }
        Ok(())
    }
}

struct InterpolationBudget {
    max_bytes: usize,
    max_expansions: usize,
    expansions: usize,
}

impl Default for InterpolationBudget {
    fn default() -> Self {
        Self {
            max_bytes: MAX_INTERPOLATION_BYTES,
            max_expansions: MAX_INTERPOLATION_EXPANSIONS,
            expansions: 0,
        }
    }
}

impl InterpolationBudget {
    fn record_expansion(
        &mut self,
        coordinate: &PomCoordinate,
        field: &str,
        property: &str,
    ) -> Result<(), PomError> {
        self.expansions += 1;
        if self.expansions > self.max_expansions {
            return Err(PomErrorKind::PropertyExpansionLimitExceeded {
                coordinate: coordinate.clone(),
                field: field.to_owned(),
                property: Some(truncate_for_error(property, MAX_ERROR_PROPERTY_NAME_BYTES)),
                max_bytes: self.max_bytes,
                max_expansions: self.max_expansions,
                reason: format!("property expansion count exceeds {}", self.max_expansions),
            }
            .into());
        }
        Ok(())
    }

    fn push_bounded(
        &self,
        coordinate: &PomCoordinate,
        field: &str,
        chunk: &str,
        property: Option<&str>,
        out: &mut String,
    ) -> Result<(), PomError> {
        if out
            .len()
            .checked_add(chunk.len())
            .is_none_or(|new_len| new_len > self.max_bytes)
        {
            return Err(self.byte_limit_error(coordinate, field, property));
        }
        out.push_str(chunk);
        Ok(())
    }

    fn byte_limit_error(
        &self,
        coordinate: &PomCoordinate,
        field: &str,
        property: Option<&str>,
    ) -> PomError {
        PomErrorKind::PropertyExpansionLimitExceeded {
            coordinate: coordinate.clone(),
            field: field.to_owned(),
            property: property.map(|name| truncate_for_error(name, MAX_ERROR_PROPERTY_NAME_BYTES)),
            max_bytes: self.max_bytes,
            max_expansions: self.max_expansions,
            reason: format!("expanded value exceeds {} bytes", self.max_bytes),
        }
        .into()
    }
}

fn truncate_for_error(value: &str, max_bytes: usize) -> String {
    if value.len() <= max_bytes {
        return value.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &value[..end])
}

fn validate_raw_pom_basics(coord: &PomCoordinate, raw: &RawPom) -> Result<(), PomError> {
    if let Some(model_version) = &raw.model_version
        && model_version != "4.0.0"
    {
        return Err(PomErrorKind::UnsupportedMetadata {
            coordinate: coord.clone(),
            detail: format!(
                "unsupported <modelVersion> {model_version:?} (only Maven POM 4.0.0 is supported)"
            ),
        }
        .into());
    }
    if raw.has_relocation {
        return Err(PomErrorKind::UnsupportedMetadata {
            coordinate: coord.clone(),
            detail: "<distributionManagement><relocation> is not supported".to_owned(),
        }
        .into());
    }
    if let Some(profile_id) = raw.unsupported_active_profiles.first() {
        return Err(PomErrorKind::UnsupportedMetadata {
            coordinate: coord.clone(),
            detail: format!(
                "active-by-default Maven profile {profile_id:?} declaring dependencies, \
                 dependencyManagement, or properties is not supported"
            ),
        }
        .into());
    }
    Ok(())
}

fn parse_parent_coordinate(
    child_coord: &PomCoordinate,
    parent: &RawParent,
) -> Result<PomCoordinate, PomError> {
    let group_id = parent
        .group_id
        .as_deref()
        .ok_or_else(|| PomErrorKind::InvalidCoordinate {
            coordinate: Some(child_coord.clone()),
            field: "<parent><groupId>".to_owned(),
            reason: "missing <groupId> in <parent>".to_owned(),
        })?;
    let artifact_id =
        parent
            .artifact_id
            .as_deref()
            .ok_or_else(|| PomErrorKind::InvalidCoordinate {
                coordinate: Some(child_coord.clone()),
                field: "<parent><artifactId>".to_owned(),
                reason: "missing <artifactId> in <parent>".to_owned(),
            })?;
    let version = parent
        .version
        .as_deref()
        .ok_or_else(|| PomErrorKind::InvalidCoordinate {
            coordinate: Some(child_coord.clone()),
            field: "<parent><version>".to_owned(),
            reason: "missing <version> in <parent>".to_owned(),
        })?;

    for (field, value) in [
        ("<parent><groupId>", group_id),
        ("<parent><artifactId>", artifact_id),
        ("<parent><version>", version),
    ] {
        if let Some(prop) = extract_property_name(value) {
            return Err(PomErrorKind::UnresolvedProperty {
                coordinate: child_coord.clone(),
                field: field.to_owned(),
                property: prop.to_owned(),
            }
            .into());
        }
    }

    let library = build_library_name(Some(child_coord), "<parent>", group_id, artifact_id)?;
    validate_pom_dependency_version(child_coord, &library, version)?;
    Ok(PomCoordinate::new(library, version))
}

fn extract_property_name(value: &str) -> Option<&str> {
    let start = value.find("${")?;
    let after = &value[start + 2..];
    match after.find('}') {
        Some(end) => Some(&after[..end]),
        None => Some(after),
    }
}

fn resolve_effective_group_id(
    coord: &PomCoordinate,
    raw: &RawPom,
    immediate_parent: Option<&PomCoordinate>,
) -> Result<String, PomError> {
    if let Some(raw_group) = &raw.group_id {
        let resolved = substitute_parent_refs(coord, "<groupId>", raw_group, immediate_parent)?;
        if !resolved.is_empty() {
            return Ok(resolved);
        }
    }
    if let Some(parent) = immediate_parent {
        return Ok(parent.library.group().to_owned());
    }
    Err(PomErrorKind::InvalidCoordinate {
        coordinate: Some(coord.clone()),
        field: "<groupId>".to_owned(),
        reason: "POM has neither <groupId> nor <parent>".to_owned(),
    }
    .into())
}

fn resolve_effective_artifact_id(
    target_coord: &PomCoordinate,
    target_raw: &RawPom,
) -> Result<String, PomError> {
    let Some(artifact_id) = &target_raw.artifact_id else {
        return Err(PomErrorKind::InvalidCoordinate {
            coordinate: Some(target_coord.clone()),
            field: "<artifactId>".to_owned(),
            reason: "POM is missing <artifactId>".to_owned(),
        }
        .into());
    };
    if let Some(prop) = extract_property_name(artifact_id) {
        return Err(PomErrorKind::UnresolvedProperty {
            coordinate: target_coord.clone(),
            field: "<artifactId>".to_owned(),
            property: prop.to_owned(),
        }
        .into());
    }
    Ok(artifact_id.clone())
}

fn resolve_effective_version(
    coord: &PomCoordinate,
    raw: &RawPom,
    immediate_parent: Option<&PomCoordinate>,
) -> Result<String, PomError> {
    if let Some(raw_version) = &raw.version {
        let resolved = substitute_parent_refs(coord, "<version>", raw_version, immediate_parent)?;
        if !resolved.is_empty() {
            return Ok(resolved);
        }
    }
    if let Some(parent) = immediate_parent {
        return Ok(parent.version.clone());
    }
    Err(PomErrorKind::InvalidCoordinate {
        coordinate: Some(coord.clone()),
        field: "<version>".to_owned(),
        reason: "POM has neither <version> nor <parent>".to_owned(),
    }
    .into())
}

fn substitute_parent_refs(
    coord: &PomCoordinate,
    field: &str,
    input: &str,
    parent: Option<&PomCoordinate>,
) -> Result<String, PomError> {
    let mut budget = InterpolationBudget::default();
    if !input.contains("${") {
        if input.len() > budget.max_bytes {
            return Err(budget.byte_limit_error(coord, field, None));
        }
        return Ok(input.to_owned());
    }
    let mut out = String::with_capacity(input.len().min(budget.max_bytes));
    let mut rest = input;
    while let Some(start) = rest.find("${") {
        if start > 0 {
            budget.push_bounded(coord, field, &rest[..start], None, &mut out)?;
        }
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err(PomErrorKind::UnresolvedProperty {
                coordinate: coord.clone(),
                field: field.to_owned(),
                property: truncate_for_error(after, MAX_ERROR_PROPERTY_NAME_BYTES),
            }
            .into());
        };
        let key = &after[..end];
        let value = match key {
            "project.parent.groupId" | "pom.parent.groupId" | "parent.groupId" => {
                parent.map(|p| p.library.group())
            }
            "project.parent.artifactId" | "pom.parent.artifactId" | "parent.artifactId" => {
                parent.map(|p| p.library.artifact())
            }
            "project.parent.version" | "pom.parent.version" | "parent.version" => {
                parent.map(|p| p.version.as_str())
            }
            _ => None,
        };
        let Some(val) = value else {
            return Err(PomErrorKind::UnresolvedProperty {
                coordinate: coord.clone(),
                field: field.to_owned(),
                property: truncate_for_error(key, MAX_ERROR_PROPERTY_NAME_BYTES),
            }
            .into());
        };
        budget.record_expansion(coord, field, key)?;
        budget.push_bounded(coord, field, val, Some(key), &mut out)?;
        rest = &after[end + 1..];
    }
    if !rest.is_empty() {
        budget.push_bounded(coord, field, rest, None, &mut out)?;
    }
    Ok(out)
}

fn parse_packaging(coord: &PomCoordinate, raw: &str) -> Result<PomPackaging, PomError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("jar")
        || trimmed.eq_ignore_ascii_case("bundle")
    {
        Ok(PomPackaging::Jar)
    } else if trimmed.eq_ignore_ascii_case("pom") {
        Ok(PomPackaging::Pom)
    } else {
        Err(PomErrorKind::UnsupportedMetadata {
            coordinate: coord.clone(),
            detail: format!("unsupported Maven <packaging> {trimmed:?}"),
        }
        .into())
    }
}

fn resolve_managed_key(
    ctx: &PropertyContext<'_>,
    entry: &RawDependency,
) -> Result<Option<DependencyKey>, PomError> {
    let (Some(raw_g), Some(raw_a)) = (&entry.group_id, &entry.artifact_id) else {
        return Ok(None);
    };
    let group_id = ctx.interpolate("<dependencyManagement><groupId>", raw_g)?;
    let artifact_id = ctx.interpolate("<dependencyManagement><artifactId>", raw_a)?;
    if group_id.is_empty() || artifact_id.is_empty() {
        return Ok(None);
    }
    let artifact_type = match &entry.artifact_type {
        Some(t) => match ctx.interpolate("<dependencyManagement><type>", t) {
            Ok(resolved) if !resolved.is_empty() => resolved.to_ascii_lowercase(),
            Ok(_) => "jar".to_owned(),
            Err(err) if err.is_property_expansion_limit_exceeded() => return Err(err),
            Err(_) => return Ok(None),
        },
        None => "jar".to_owned(),
    };
    let classifier = match &entry.classifier {
        Some(c) => match ctx.interpolate("<dependencyManagement><classifier>", c) {
            Ok(resolved) => resolved,
            Err(err) if err.is_property_expansion_limit_exceeded() => return Err(err),
            Err(_) => return Ok(None),
        },
        None => String::new(),
    };
    Ok(Some(DependencyKey {
        group_id,
        artifact_id,
        artifact_type,
        classifier,
    }))
}

fn resolve_dependency_key(
    coord: &PomCoordinate,
    ctx: &PropertyContext<'_>,
    dep: &RawDependency,
) -> Result<(DependencyKey, Option<PomError>), PomError> {
    let raw_g = dep
        .group_id
        .as_deref()
        .ok_or_else(|| PomErrorKind::InvalidCoordinate {
            coordinate: Some(coord.clone()),
            field: "<dependency><groupId>".to_owned(),
            reason: "dependency is missing <groupId>".to_owned(),
        })?;
    let raw_a = dep
        .artifact_id
        .as_deref()
        .ok_or_else(|| PomErrorKind::InvalidCoordinate {
            coordinate: Some(coord.clone()),
            field: "<dependency><artifactId>".to_owned(),
            reason: "dependency is missing <artifactId>".to_owned(),
        })?;
    let group_id = ctx.interpolate("<dependency><groupId>", raw_g)?;
    let artifact_id = ctx.interpolate("<dependency><artifactId>", raw_a)?;
    let mut deferred_err = None;
    let artifact_type = match &dep.artifact_type {
        Some(t) => match ctx.interpolate("<dependency><type>", t) {
            Ok(resolved) if !resolved.is_empty() => resolved.to_ascii_lowercase(),
            Ok(_) => "jar".to_owned(),
            Err(err) if err.is_property_expansion_limit_exceeded() => return Err(err),
            Err(err) => {
                deferred_err = Some(err);
                t.to_ascii_lowercase()
            }
        },
        None => "jar".to_owned(),
    };
    let classifier = match &dep.classifier {
        Some(c) => match ctx.interpolate("<dependency><classifier>", c) {
            Ok(resolved) => resolved,
            Err(err) if err.is_property_expansion_limit_exceeded() => return Err(err),
            Err(err) => {
                if deferred_err.is_none() {
                    deferred_err = Some(err);
                }
                c.clone()
            }
        },
        None => String::new(),
    };
    Ok((
        DependencyKey {
            group_id,
            artifact_id,
            artifact_type,
            classifier,
        },
        deferred_err,
    ))
}

fn resolve_bom_import_key(
    coord: &PomCoordinate,
    ctx: &PropertyContext<'_>,
    entry: &RawDependency,
) -> Result<(DependencyKey, LibraryName), PomError> {
    let artifact_type = match &entry.artifact_type {
        Some(t) => ctx.interpolate("<dependencyManagement><type>", t)?,
        None => "jar".to_owned(),
    };
    if !artifact_type.eq_ignore_ascii_case("pom") {
        return Err(PomErrorKind::UnsupportedMetadata {
            coordinate: coord.clone(),
            detail: format!(
                "<scope>import</scope> in <dependencyManagement> requires <type>pom</type>, \
                 got {artifact_type:?}"
            ),
        }
        .into());
    }
    if let Some(raw_classifier) = &entry.classifier {
        let classifier = ctx.interpolate("<dependencyManagement><classifier>", raw_classifier)?;
        if !classifier.is_empty() {
            return Err(PomErrorKind::UnsupportedMetadata {
                coordinate: coord.clone(),
                detail: format!(
                    "BOM import in <dependencyManagement> does not support <classifier> {classifier:?}"
                ),
            }
            .into());
        }
    }

    let raw_g = entry
        .group_id
        .as_deref()
        .ok_or_else(|| PomErrorKind::InvalidCoordinate {
            coordinate: Some(coord.clone()),
            field: "<dependencyManagement><groupId>".to_owned(),
            reason: "BOM import is missing <groupId>".to_owned(),
        })?;
    let raw_a = entry
        .artifact_id
        .as_deref()
        .ok_or_else(|| PomErrorKind::InvalidCoordinate {
            coordinate: Some(coord.clone()),
            field: "<dependencyManagement><artifactId>".to_owned(),
            reason: "BOM import is missing <artifactId>".to_owned(),
        })?;
    let group_id = ctx.interpolate("<dependencyManagement><groupId>", raw_g)?;
    let artifact_id = ctx.interpolate("<dependencyManagement><artifactId>", raw_a)?;
    let library = build_library_name(
        Some(coord),
        "<dependencyManagement> BOM import",
        &group_id,
        &artifact_id,
    )?;

    Ok((
        DependencyKey {
            group_id,
            artifact_id,
            artifact_type: "pom".to_owned(),
            classifier: String::new(),
        },
        library,
    ))
}

fn resolve_bom_import_coordinate(
    coord: &PomCoordinate,
    ctx: &PropertyContext<'_>,
    library: LibraryName,
    entry: &RawDependency,
) -> Result<PomCoordinate, PomError> {
    let raw_v = entry
        .version
        .as_deref()
        .ok_or_else(|| PomErrorKind::UnresolvedVersion {
            coordinate: coord.clone(),
            dependency: library.clone(),
        })?;
    let version = ctx.interpolate("<dependencyManagement><version>", raw_v)?;
    if version.is_empty() {
        return Err(PomErrorKind::UnresolvedVersion {
            coordinate: coord.clone(),
            dependency: library,
        }
        .into());
    }
    validate_pom_dependency_version(coord, &library, &version)?;
    Ok(PomCoordinate::new(library, version))
}

fn parse_optional_flag(
    coord: &PomCoordinate,
    key: &DependencyKey,
    raw: Option<&str>,
) -> Result<bool, PomError> {
    match raw.map(str::trim) {
        None | Some("") => Ok(false),
        Some(s) if s.eq_ignore_ascii_case("false") => Ok(false),
        Some(s) if s.eq_ignore_ascii_case("true") => Ok(true),
        Some(other) => Err(PomErrorKind::UnsupportedMetadata {
            coordinate: coord.clone(),
            detail: format!(
                "invalid <optional> value {other:?} on dependency {}/{}",
                key.group_id, key.artifact_id
            ),
        }
        .into()),
    }
}

enum ScopeDecision {
    Include(PomDependencyScope),
    Omit,
}

fn parse_dependency_scope(
    coord: &PomCoordinate,
    key: &DependencyKey,
    raw: Option<&str>,
) -> Result<ScopeDecision, PomError> {
    let trimmed = raw.map(str::trim).unwrap_or("");
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("compile") {
        Ok(ScopeDecision::Include(PomDependencyScope::Compile))
    } else if trimmed.eq_ignore_ascii_case("runtime") {
        Ok(ScopeDecision::Include(PomDependencyScope::Runtime))
    } else if trimmed.eq_ignore_ascii_case("test") || trimmed.eq_ignore_ascii_case("provided") {
        Ok(ScopeDecision::Omit)
    } else {
        Err(PomErrorKind::UnsupportedMetadata {
            coordinate: coord.clone(),
            detail: format!(
                "unsupported Maven <scope> {trimmed:?} on dependency {}/{}",
                key.group_id, key.artifact_id
            ),
        }
        .into())
    }
}

fn parse_active_artifact_type(
    coord: &PomCoordinate,
    library: &LibraryName,
    artifact_type: &str,
) -> Result<PomArtifactType, PomError> {
    if artifact_type.is_empty() || artifact_type.eq_ignore_ascii_case("jar") {
        Ok(PomArtifactType::Jar)
    } else if artifact_type.eq_ignore_ascii_case("pom") {
        Err(PomErrorKind::UnsupportedMetadata {
            coordinate: coord.clone(),
            detail: format!(
                "dependency {library} uses unsupported non-import Maven <type> \"pom\" \
                 (only JAR dependencies and <dependencyManagement> <scope>import</scope> BOMs are supported)"
            ),
        }
        .into())
    } else {
        Err(PomErrorKind::UnsupportedMetadata {
            coordinate: coord.clone(),
            detail: format!("dependency {library} uses unsupported Maven <type> {artifact_type:?}"),
        }
        .into())
    }
}

fn build_library_name(
    coord: Option<&PomCoordinate>,
    field: &str,
    group_id: &str,
    artifact_id: &str,
) -> Result<LibraryName, PomError> {
    if group_id.is_empty() || artifact_id.is_empty() {
        return Err(PomErrorKind::InvalidCoordinate {
            coordinate: coord.cloned(),
            field: field.to_owned(),
            reason: "groupId and artifactId must not be empty".to_owned(),
        }
        .into());
    }
    if group_id.contains('*') || artifact_id.contains('*') {
        return Err(PomErrorKind::InvalidCoordinate {
            coordinate: coord.cloned(),
            field: field.to_owned(),
            reason: format!("wildcards are not allowed in coordinate {group_id}/{artifact_id}"),
        }
        .into());
    }
    let combined = format!("{group_id}/{artifact_id}");
    LibraryName::parse(&combined).ok_or_else(|| {
        PomErrorKind::InvalidCoordinate {
            coordinate: coord.cloned(),
            field: field.to_owned(),
            reason: format!("invalid Maven library coordinate {combined:?}"),
        }
        .into()
    })
}

fn validate_pom_dependency_version(
    coord: &PomCoordinate,
    target: &LibraryName,
    version: &str,
) -> Result<(), PomError> {
    if let Some(prop) = extract_property_name(version) {
        return Err(PomErrorKind::UnresolvedProperty {
            coordinate: coord.clone(),
            field: format!("version of {target}"),
            property: prop.to_owned(),
        }
        .into());
    }
    if version.contains('*') {
        return Err(PomErrorKind::UnsupportedVersion {
            coordinate: coord.clone(),
            target: target.clone(),
            version: version.to_owned(),
            reason: "wildcards are not exact Maven release versions".to_owned(),
        }
        .into());
    }
    validate_maven_coordinate(target, version).map_err(|err| match err.into_kind() {
        MavenResolveErrorKind::UnsupportedDynamicVersion { reason, .. }
        | MavenResolveErrorKind::InvalidCoordinate { reason, .. } => {
            PomErrorKind::UnsupportedVersion {
                coordinate: coord.clone(),
                target: target.clone(),
                version: version.to_owned(),
                reason,
            }
            .into()
        }
        other => PomErrorKind::UnsupportedVersion {
            coordinate: coord.clone(),
            target: target.clone(),
            version: version.to_owned(),
            reason: other.to_string(),
        }
        .into(),
    })
}

fn resolve_raw_exclusion(
    coord: &PomCoordinate,
    ctx: &PropertyContext<'_>,
    raw: &RawExclusion,
) -> Result<LibraryName, PomError> {
    let raw_g = raw
        .group_id
        .as_deref()
        .ok_or_else(|| PomErrorKind::InvalidCoordinate {
            coordinate: Some(coord.clone()),
            field: "<exclusion><groupId>".to_owned(),
            reason: "exclusion is missing <groupId>".to_owned(),
        })?;
    let raw_a = raw
        .artifact_id
        .as_deref()
        .ok_or_else(|| PomErrorKind::InvalidCoordinate {
            coordinate: Some(coord.clone()),
            field: "<exclusion><artifactId>".to_owned(),
            reason: "exclusion is missing <artifactId>".to_owned(),
        })?;
    let group_id = ctx.interpolate("<exclusion><groupId>", raw_g)?;
    let artifact_id = ctx.interpolate("<exclusion><artifactId>", raw_a)?;

    for (label, seg) in [
        ("groupId", group_id.as_str()),
        ("artifactId", artifact_id.as_str()),
    ] {
        if seg.is_empty() {
            return Err(PomErrorKind::InvalidCoordinate {
                coordinate: Some(coord.clone()),
                field: format!("<exclusion><{label}>"),
                reason: format!("exclusion <{label}> must not be empty"),
            }
            .into());
        }
        if seg != "*" && seg.contains('*') {
            return Err(PomErrorKind::UnsupportedMetadata {
                coordinate: coord.clone(),
                detail: format!(
                    "partial wildcard {seg:?} in <exclusion><{label}> is not supported \
                     (only exact names or '*' are supported)"
                ),
            }
            .into());
        }
    }

    let combined = format!("{group_id}/{artifact_id}");
    LibraryName::parse(&combined).ok_or_else(|| {
        PomErrorKind::InvalidCoordinate {
            coordinate: Some(coord.clone()),
            field: "<exclusion>".to_owned(),
            reason: format!("invalid Maven exclusion coordinate {combined:?}"),
        }
        .into()
    })
}

// ---------------------------------------------------------------------------
// Pure-Rust strict POM XML parser

/// Parse a Maven POM XML string into a [`RawPom`].
pub fn parse_pom_str(xml: &str) -> Result<RawPom, PomError> {
    parse_pom_str_with_context(xml, None, None)
}

/// Parse UTF-8 POM XML bytes into a [`RawPom`].
pub fn parse_pom_bytes(bytes: &[u8]) -> Result<RawPom, PomError> {
    if bytes.is_empty() {
        return Err(PomErrorKind::MalformedXml {
            coordinate: None,
            path: None,
            reason: "POM file is empty".to_owned(),
        }
        .into());
    }
    if bytes.contains(&0) {
        return Err(PomErrorKind::MalformedXml {
            coordinate: None,
            path: None,
            reason: "POM file contains NUL bytes".to_owned(),
        }
        .into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| PomErrorKind::MalformedXml {
        coordinate: None,
        path: None,
        reason: "POM file is not valid UTF-8".to_owned(),
    })?;
    parse_pom_str(text)
}

/// Read and parse a Maven POM XML file from disk into a [`RawPom`].
pub fn parse_pom_file(path: &Path) -> Result<RawPom, PomError> {
    let bytes = fs::read(path).map_err(|error| PomErrorKind::Io {
        coordinate: None,
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;
    if bytes.contains(&0) {
        return Err(PomErrorKind::MalformedXml {
            coordinate: None,
            path: Some(path.to_path_buf()),
            reason: "POM file contains NUL bytes".to_owned(),
        }
        .into());
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| PomErrorKind::MalformedXml {
        coordinate: None,
        path: Some(path.to_path_buf()),
        reason: "POM file is not valid UTF-8".to_owned(),
    })?;
    parse_pom_str_with_context(text, None, Some(path))
}

fn parse_pom_str_with_context(
    xml: &str,
    coordinate: Option<&PomCoordinate>,
    path: Option<&Path>,
) -> Result<RawPom, PomError> {
    let map_err = |reason: String| -> PomError {
        PomErrorKind::MalformedXml {
            coordinate: coordinate.cloned(),
            path: path.map(Path::to_path_buf),
            reason,
        }
        .into()
    };

    let text = xml.strip_prefix('\u{FEFF}').unwrap_or(xml);
    if text.is_empty() {
        return Err(map_err("POM file is empty".to_owned()));
    }
    if text.contains('\0') {
        return Err(map_err("POM file contains NUL bytes".to_owned()));
    }
    if let Some(ch) = text.chars().find(|&ch| !is_xml_char(ch)) {
        return Err(map_err(format!(
            "POM XML contains invalid character U+{:04X}",
            ch as u32
        )));
    }

    let root = parse_xml_document(text).map_err(map_err)?;
    let root_prefix = match root.name.split_once(':') {
        Some((prefix, "project")) if !prefix.is_empty() => Some(prefix),
        None if root.name == "project" => None,
        _ => {
            return Err(map_err(format!(
                "POM XML root element must be <project>, found <{}>",
                root.name
            )));
        }
    };

    decode_raw_pom(&root, root_prefix).map_err(map_err)
}

#[derive(Debug)]
struct XmlElement {
    name: String,
    text: String,
    children: Vec<XmlElement>,
}

impl XmlElement {
    fn tag_matches(&self, expected: &str, prefix: Option<&str>) -> bool {
        match prefix {
            Some(p) => {
                self.name
                    .strip_prefix(p)
                    .and_then(|rest| rest.strip_prefix(':'))
                    .is_some_and(|local| local == expected)
                    || self.name == expected
            }
            None => self.name == expected,
        }
    }

    fn scalar_text(&self) -> Result<Option<String>, String> {
        if !self.children.is_empty() {
            return Err(format!(
                "unexpected child element <{}> inside scalar POM element <{}>",
                self.children[0].name, self.name
            ));
        }
        let trimmed = self.text.trim_matches(is_xml_space_char);
        if trimmed.is_empty() {
            Ok(None)
        } else {
            Ok(Some(trimmed.to_owned()))
        }
    }

    fn property_value(&self) -> Result<String, String> {
        if !self.children.is_empty() {
            return Err(format!(
                "unexpected child element <{}> inside POM property <{}>",
                self.children[0].name, self.name
            ));
        }
        Ok(self.text.trim_matches(is_xml_space_char).to_owned())
    }
}

fn decode_raw_pom(root: &XmlElement, prefix: Option<&str>) -> Result<RawPom, String> {
    let mut raw = RawPom {
        model_version: None,
        parent: None,
        group_id: None,
        artifact_id: None,
        version: None,
        packaging: None,
        properties: BTreeMap::new(),
        dependency_management: Vec::new(),
        dependencies: Vec::new(),
        has_relocation: false,
        unsupported_active_profiles: Vec::new(),
    };

    for child in &root.children {
        if child.tag_matches("modelVersion", prefix) {
            raw.model_version = child.scalar_text()?;
        } else if child.tag_matches("parent", prefix) {
            if raw.parent.is_some() {
                return Err("duplicate <parent> element in POM".to_owned());
            }
            raw.parent = Some(decode_parent(child, prefix)?);
        } else if child.tag_matches("groupId", prefix) {
            raw.group_id = child.scalar_text()?;
        } else if child.tag_matches("artifactId", prefix) {
            raw.artifact_id = child.scalar_text()?;
        } else if child.tag_matches("version", prefix) {
            raw.version = child.scalar_text()?;
        } else if child.tag_matches("packaging", prefix) {
            raw.packaging = child.scalar_text()?;
        } else if child.tag_matches("properties", prefix) {
            for prop in &child.children {
                let key = match prefix {
                    Some(p) => prop
                        .name
                        .strip_prefix(p)
                        .and_then(|rest| rest.strip_prefix(':'))
                        .unwrap_or(&prop.name),
                    None => &prop.name,
                };
                raw.properties
                    .insert(key.to_owned(), prop.property_value()?);
            }
        } else if child.tag_matches("dependencyManagement", prefix) {
            for section in &child.children {
                if section.tag_matches("dependencies", prefix) {
                    for dep_el in &section.children {
                        if dep_el.tag_matches("dependency", prefix) {
                            raw.dependency_management
                                .push(decode_dependency(dep_el, prefix)?);
                        }
                    }
                }
            }
        } else if child.tag_matches("dependencies", prefix) {
            for dep_el in &child.children {
                if dep_el.tag_matches("dependency", prefix) {
                    raw.dependencies.push(decode_dependency(dep_el, prefix)?);
                }
            }
        } else if child.tag_matches("distributionManagement", prefix) {
            for dm_child in &child.children {
                if dm_child.tag_matches("relocation", prefix) {
                    raw.has_relocation = true;
                }
            }
        } else if child.tag_matches("profiles", prefix) {
            for profile in &child.children {
                if profile.tag_matches("profile", prefix)
                    && let Some(id) = check_unsupported_active_profile(profile, prefix)?
                {
                    raw.unsupported_active_profiles.push(id);
                }
            }
        }
        // Intentionally ignore <repositories>, <pluginRepositories>, <build>,
        // <reporting>, <modules>, <name>, <description>, <url>, <licenses>,
        // <developers>, <scm>, etc.
    }

    Ok(raw)
}

fn decode_parent(elem: &XmlElement, prefix: Option<&str>) -> Result<RawParent, String> {
    let mut parent = RawParent {
        group_id: None,
        artifact_id: None,
        version: None,
    };
    for child in &elem.children {
        if child.tag_matches("groupId", prefix) {
            parent.group_id = child.scalar_text()?;
        } else if child.tag_matches("artifactId", prefix) {
            parent.artifact_id = child.scalar_text()?;
        } else if child.tag_matches("version", prefix) {
            parent.version = child.scalar_text()?;
        }
        // Intentionally ignore <relativePath>: published parents are always
        // resolved through MavenResolver, never local filesystem paths.
    }
    Ok(parent)
}

fn decode_dependency(elem: &XmlElement, prefix: Option<&str>) -> Result<RawDependency, String> {
    let mut dep = RawDependency {
        group_id: None,
        artifact_id: None,
        version: None,
        artifact_type: None,
        classifier: None,
        scope: None,
        optional: None,
        exclusions: Vec::new(),
    };
    for child in &elem.children {
        if child.tag_matches("groupId", prefix) {
            dep.group_id = child.scalar_text()?;
        } else if child.tag_matches("artifactId", prefix) {
            dep.artifact_id = child.scalar_text()?;
        } else if child.tag_matches("version", prefix) {
            dep.version = child.scalar_text()?;
        } else if child.tag_matches("type", prefix) {
            dep.artifact_type = child.scalar_text()?;
        } else if child.tag_matches("classifier", prefix) {
            dep.classifier = child.scalar_text()?;
        } else if child.tag_matches("scope", prefix) {
            dep.scope = child.scalar_text()?;
        } else if child.tag_matches("optional", prefix) {
            dep.optional = child.scalar_text()?;
        } else if child.tag_matches("exclusions", prefix) {
            for excl_el in &child.children {
                if excl_el.tag_matches("exclusion", prefix) {
                    dep.exclusions.push(decode_exclusion(excl_el, prefix)?);
                }
            }
        }
    }
    Ok(dep)
}

fn decode_exclusion(elem: &XmlElement, prefix: Option<&str>) -> Result<RawExclusion, String> {
    let mut excl = RawExclusion {
        group_id: None,
        artifact_id: None,
    };
    for child in &elem.children {
        if child.tag_matches("groupId", prefix) {
            excl.group_id = child.scalar_text()?;
        } else if child.tag_matches("artifactId", prefix) {
            excl.artifact_id = child.scalar_text()?;
        }
    }
    Ok(excl)
}

fn check_unsupported_active_profile(
    profile: &XmlElement,
    prefix: Option<&str>,
) -> Result<Option<String>, String> {
    let mut id: Option<String> = None;
    let mut active_by_default = false;
    let mut affects_deps = false;

    for child in &profile.children {
        if child.tag_matches("id", prefix) {
            id = child.scalar_text()?;
        } else if child.tag_matches("activation", prefix) {
            for act_child in &child.children {
                if act_child.tag_matches("activeByDefault", prefix)
                    && act_child
                        .scalar_text()?
                        .is_some_and(|v| v.eq_ignore_ascii_case("true"))
                {
                    active_by_default = true;
                }
            }
        } else if child.tag_matches("dependencies", prefix) {
            if child
                .children
                .iter()
                .any(|c| c.tag_matches("dependency", prefix))
            {
                affects_deps = true;
            }
        } else if child.tag_matches("dependencyManagement", prefix) {
            let has_managed = child.children.iter().any(|section| {
                section.tag_matches("dependencies", prefix)
                    && section
                        .children
                        .iter()
                        .any(|d| d.tag_matches("dependency", prefix))
            });
            if has_managed {
                affects_deps = true;
            }
        } else if child.tag_matches("properties", prefix) && !child.children.is_empty() {
            affects_deps = true;
        }
    }

    if active_by_default && affects_deps {
        Ok(Some(id.unwrap_or_else(|| "<unnamed>".to_owned())))
    } else {
        Ok(None)
    }
}

fn parse_xml_document(text: &str) -> Result<XmlElement, String> {
    let mut parser = XmlParser::new(text);
    parser.parse_prolog()?;

    if parser.is_eof() {
        return Err("POM XML has no root <project> element".to_owned());
    }
    if !parser.starts_with("<")
        || parser.starts_with("</")
        || parser.starts_with("<!")
        || parser.starts_with("<?")
    {
        return Err("unexpected content before POM XML root element".to_owned());
    }

    let (root_name, root_self_closing) = parser.parse_start_tag()?;
    let mut element_count = 1usize;
    let initial_root = XmlElement {
        name: root_name.to_owned(),
        text: String::new(),
        children: Vec::new(),
    };

    let root = if root_self_closing {
        initial_root
    } else {
        let mut stack: Vec<XmlElement> = vec![initial_root];
        let mut finished_root: Option<XmlElement> = None;
        while !stack.is_empty() {
            if parser.is_eof() {
                let unclosed = stack.last().map(|e| e.name.as_str()).unwrap_or("project");
                return Err(format!(
                    "POM XML is truncated: unclosed <{unclosed}> element"
                ));
            }
            if parser.starts_with("</") {
                let close_name = parser.parse_end_tag()?;
                let finished = stack.pop().expect("stack is non-empty");
                if close_name != finished.name {
                    return Err(format!(
                        "malformed POM XML: mismatched closing tag </{close_name}> for open <{}>",
                        finished.name
                    ));
                }
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(finished);
                } else {
                    finished_root = Some(finished);
                    break;
                }
            } else if parser.starts_with("<!--") {
                parser.parse_comment()?;
            } else if parser.starts_with("<![CDATA[") {
                let cdata = parser.parse_cdata()?;
                if let Some(current) = stack.last_mut() {
                    current.text.push_str(cdata);
                }
            } else if parser.starts_with("<?") {
                parser.parse_processing_instruction(false)?;
            } else if parser.starts_with("<!") {
                return Err("unexpected XML declaration inside POM element".to_owned());
            } else if parser.starts_with("<") {
                let (tag_name, self_closing) = parser.parse_start_tag()?;
                element_count += 1;
                if element_count > MAX_XML_ELEMENTS {
                    return Err("POM XML element count exceeds limit".to_owned());
                }
                let child = XmlElement {
                    name: tag_name.to_owned(),
                    text: String::new(),
                    children: Vec::new(),
                };
                if self_closing {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(child);
                    }
                } else {
                    if stack.len() >= MAX_XML_DEPTH {
                        return Err("POM XML nesting depth exceeds limit".to_owned());
                    }
                    stack.push(child);
                }
            } else {
                let current = stack.last_mut().expect("stack is non-empty");
                parser.parse_char_data(&mut current.text)?;
            }
        }
        finished_root.expect("non-empty stack exits only when root closes")
    };

    parser.parse_epilog()?;
    Ok(root)
}

struct XmlParser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> XmlParser<'a> {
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

    fn parse_prolog(&mut self) -> Result<(), String> {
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
                return Ok(());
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
        self.pos += 5;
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
        self.pos += 4;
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
        self.pos += 2;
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
                _ => self.pos += 1,
            }
        }
        Err("unterminated <!DOCTYPE> declaration in POM XML".to_owned())
    }

    fn parse_cdata(&mut self) -> Result<&'a str, String> {
        self.pos += "<![CDATA[".len();
        let Some(end) = self.rest().find("]]>") else {
            return Err("unterminated CDATA section in POM XML".to_owned());
        };
        let body = &self.rest()[..end];
        self.pos += end + 3;
        Ok(body)
    }

    fn parse_start_tag(&mut self) -> Result<(&'a str, bool), String> {
        self.pos += 1;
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
            self.parse_attr_value(quote)?;
        }
    }

    fn parse_attr_value(&mut self, quote: u8) -> Result<(), String> {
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
                let _ = self.parse_reference()?;
            } else {
                self.pos += 1;
            }
        }
        Err("POM XML is truncated: unterminated attribute value".to_owned())
    }

    fn parse_end_tag(&mut self) -> Result<&'a str, String> {
        self.pos += 2;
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

    fn parse_char_data(&mut self, out: &mut String) -> Result<(), String> {
        let mut chunk_start = self.pos;
        while let Some(b) = self.peek_byte() {
            if b == b'<' {
                break;
            }
            if b == b'&' {
                out.push_str(&self.text[chunk_start..self.pos]);
                let ch = self.parse_reference()?;
                out.push(ch);
                chunk_start = self.pos;
            } else if b == b']' && self.starts_with("]]>") {
                return Err("malformed POM XML: ']]>' is not allowed in character data".to_owned());
            } else {
                self.pos += 1;
            }
        }
        out.push_str(&self.text[chunk_start..self.pos]);
        Ok(())
    }

    fn parse_reference(&mut self) -> Result<char, String> {
        self.pos += 1;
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
                let valid = if radix == 16 {
                    b.is_ascii_hexdigit()
                } else {
                    b.is_ascii_digit()
                };
                if !valid {
                    return Err("malformed numeric character reference in POM XML".to_owned());
                }
                self.pos += 1;
            }
            if self.pos == start || self.peek_byte() != Some(b';') {
                return Err("malformed numeric character reference in POM XML".to_owned());
            }
            let digits = &self.text[start..self.pos];
            self.pos += 1;
            let code = u32::from_str_radix(digits, radix)
                .map_err(|_| "out-of-range character reference in POM XML".to_owned())?;
            let Some(ch) = char::from_u32(code) else {
                return Err("invalid Unicode character reference in POM XML".to_owned());
            };
            if !is_xml_char(ch) {
                return Err("forbidden XML character reference in POM XML".to_owned());
            }
            Ok(ch)
        } else {
            let name = self
                .parse_name()
                .map_err(|_| "malformed entity reference in POM XML".to_owned())?;
            if self.peek_byte() != Some(b';') {
                return Err(format!("unterminated entity reference &{name} in POM XML"));
            }
            self.pos += 1;
            // Never expand custom DTD entities (prevents XXE / entity-expansion attacks).
            match name {
                "amp" => Ok('&'),
                "lt" => Ok('<'),
                "gt" => Ok('>'),
                "quot" => Ok('"'),
                "apos" => Ok('\''),
                _ => Err(format!(
                    "unsupported or undeclared XML entity reference &{name}; in POM XML"
                )),
            }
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

fn is_xml_space_char(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\r' | '\n')
}

fn is_xml_char(ch: char) -> bool {
    matches!(
        ch,
        '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}'
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    struct MemoryFetcher {
        poms: BTreeMap<PomCoordinate, String>,
    }

    impl MemoryFetcher {
        fn new() -> Self {
            Self {
                poms: BTreeMap::new(),
            }
        }

        fn insert(&mut self, lib: &str, version: &str, xml: &str) {
            self.poms.insert(
                PomCoordinate::new(LibraryName::parse(lib).unwrap(), version),
                xml.to_owned(),
            );
        }
    }

    impl PomFetcher for MemoryFetcher {
        fn fetch_pom(
            &mut self,
            library: &LibraryName,
            version: &str,
        ) -> Result<FetchedPom, PomError> {
            let coord = PomCoordinate::new(library.clone(), version);
            match self.poms.get(&coord) {
                Some(xml) => Ok(FetchedPom {
                    xml: xml.clone(),
                    path: None,
                }),
                None => Err(PomErrorKind::Fetch {
                    coordinate: coord.clone(),
                    source: MavenResolveErrorKind::NotFound {
                        library: library.clone(),
                        version: version.to_owned(),
                        kind: crate::maven_resolver::MavenArtifactKind::Pom,
                        attempts: Vec::new(),
                        invalid_m2: None,
                    }
                    .into(),
                }
                .into()),
            }
        }
    }

    fn lib(name: &str) -> LibraryName {
        LibraryName::parse(name).expect("valid library name")
    }

    #[test]
    fn resolves_managed_property_from_pom_only_parent_into_compile_edge() {
        let mut fetcher = MemoryFetcher::new();
        fetcher.insert(
            "acme/parent",
            "1.0.0",
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId>
  <artifactId>parent</artifactId>
  <version>1.0.0</version>
  <packaging>pom</packaging>
  <properties>
    <util.version>2.3.4</util.version>
  </properties>
  <dependencyManagement>
    <dependencies>
      <dependency>
        <groupId>acme</groupId>
        <artifactId>util</artifactId>
        <version>${util.version}</version>
      </dependency>
    </dependencies>
  </dependencyManagement>
</project>"#,
        );
        fetcher.insert(
            "acme/app-lib",
            "1.0.0",
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <parent>
    <groupId>acme</groupId>
    <artifactId>parent</artifactId>
    <version>1.0.0</version>
  </parent>
  <artifactId>app-lib</artifactId>
  <dependencies>
    <dependency>
      <groupId>acme</groupId>
      <artifactId>util</artifactId>
    </dependency>
  </dependencies>
</project>"#,
        );

        let mut resolver = PomResolver::new();
        let effective = resolver
            .resolve(&mut fetcher, &lib("acme/app-lib"), "1.0.0")
            .unwrap();
        assert_eq!(effective.packaging, PomPackaging::Jar);
        assert_eq!(
            effective.parent_chain,
            vec![PomCoordinate::new(lib("acme/parent"), "1.0.0")]
        );
        assert_eq!(
            effective.dependencies,
            vec![PomDependency {
                library: lib("acme/util"),
                version: "2.3.4".to_owned(),
                scope: PomDependencyScope::Compile,
                artifact_type: PomArtifactType::Jar,
                exclusions: Vec::new(),
            }]
        );
    }

    fn test_property_context<'a>(
        coord: &'a PomCoordinate,
        properties: &'a BTreeMap<String, String>,
    ) -> PropertyContext<'a> {
        PropertyContext {
            coordinate: coord,
            effective_group_id: coord.library.group(),
            effective_artifact_id: coord.library.artifact(),
            effective_version: &coord.version,
            effective_packaging: "jar",
            parent: None,
            properties,
        }
    }

    #[test]
    fn interpolation_enforces_exact_byte_and_expansion_boundaries() {
        let coord = PomCoordinate::new(lib("acme/bounds"), "1.0.0");

        // Exact byte budget succeeds; one extra byte fails without materializing over-limit output.
        let mut props = BTreeMap::new();
        props.insert("half".to_owned(), "a".repeat(MAX_INTERPOLATION_BYTES / 2));
        props.insert("exact".to_owned(), "${half}${half}".to_owned());
        props.insert("over".to_owned(), "${exact}x".to_owned());
        let ctx = test_property_context(&coord, &props);

        let exact = ctx
            .interpolate("<dependency><version>", "${exact}")
            .expect("exact byte limit should succeed");
        assert_eq!(exact.len(), MAX_INTERPOLATION_BYTES);

        let over_err = ctx
            .interpolate("<dependency><version>", "${over}")
            .unwrap_err();
        assert!(
            matches!(
                over_err.kind(),
                PomErrorKind::PropertyExpansionLimitExceeded {
                    field,
                    max_bytes,
                    max_expansions,
                    reason,
                    ..
                } if field == "<dependency><version>"
                    && *max_bytes == MAX_INTERPOLATION_BYTES
                    && *max_expansions == MAX_INTERPOLATION_EXPANSIONS
                    && reason.contains("bytes")
            ),
            "expected byte limit error, got {over_err:?}"
        );

        // Exact expansion count budget succeeds; one extra expansion fails even with zero output bytes.
        let mut work_props = BTreeMap::new();
        work_props.insert("empty".to_owned(), String::new());
        let work_ctx = test_property_context(&coord, &work_props);

        let exact_refs = "${empty}".repeat(MAX_INTERPOLATION_EXPANSIONS);
        assert_eq!(
            work_ctx
                .interpolate("<dependency><version>", &exact_refs)
                .expect("exact expansion limit should succeed"),
            ""
        );

        let over_refs = "${empty}".repeat(MAX_INTERPOLATION_EXPANSIONS + 1);
        let work_err = work_ctx
            .interpolate("<dependency><version>", &over_refs)
            .unwrap_err();
        assert!(
            matches!(
                work_err.kind(),
                PomErrorKind::PropertyExpansionLimitExceeded {
                    field,
                    property: Some(prop),
                    reason,
                    ..
                } if field == "<dependency><version>"
                    && prop == "empty"
                    && reason.contains("expansion count")
            ),
            "expected work limit error, got {work_err:?}"
        );
    }

    #[test]
    fn interpolation_truncates_oversized_property_names_in_errors() {
        let coord = PomCoordinate::new(lib("acme/long-prop"), "1.0.0");
        let long_name = "p".repeat(MAX_ERROR_PROPERTY_NAME_BYTES * 4);
        let mut props = BTreeMap::new();
        props.insert(long_name.clone(), "x".repeat(MAX_INTERPOLATION_BYTES + 1));
        let ctx = test_property_context(&coord, &props);

        let err = ctx
            .interpolate("<dependency><version>", &format!("${{{long_name}}}"))
            .unwrap_err();
        match err.kind() {
            PomErrorKind::PropertyExpansionLimitExceeded {
                property: Some(prop),
                ..
            } => {
                assert!(
                    prop.len() <= MAX_ERROR_PROPERTY_NAME_BYTES + 3,
                    "error property name must stay bounded: len={}",
                    prop.len()
                );
                assert!(prop.ends_with("..."));
            }
            other => panic!("expected PropertyExpansionLimitExceeded, got {other:?}"),
        }
        assert!(err.to_string().len() < 512);
    }
}
