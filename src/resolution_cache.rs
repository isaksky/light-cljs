//! Persistent on-disk cache for resolved `deps.edn` dependency graphs and
//! source roots.
//!
//! Each cache entry is keyed by the canonical root manifest path, the ordered
//! active root aliases, the active Git/Maven cache directories, the optional
//! `~/.m2/repository` path, and the JAR extraction limits. The entry stores
//! both the full [`ResolvedDependencies`] payload and a [`ValidationInputs`]
//! snapshot covering:
//!
//! - exact SHA-256 digests of the root `deps.edn` and every transitive local
//!   library `deps.edn`;
//! - absent `<local-lib>/deps.edn` paths for source-only local libraries;
//! - absent default `src` directories for manifests that omitted `:paths`;
//! - declared-to-canonical directory pairs for local roots and `:paths` so
//!   retargeted symlinks invalidate;
//! - required directories (resolved source roots, local library roots, Git
//!   checkouts, extracted Maven JAR roots);
//! - immutable cache marker/artifact file stamps (Git checkout and tag markers,
//!   Maven POMs/JARs/provenance, JAR extraction markers).
//!
//! Warm lookups verify these inputs with local filesystem checks only — never
//! spawning `git`, never touching the network, and never re-hashing cached
//! JARs or re-parsing XML/EDN. Corrupt, truncated, or stale cache files are
//! treated as misses and replaced atomically.

use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    canonical_path,
    dependency_graph::{
        DeclarationSite, DependencyStep, DependencyTreeNode, DisplacedRequest, ExcludedEdge,
        ExclusionOrigin, ResolvedCoordinate, ResolvedGraph, SelectedLibrary, SelectionReason,
    },
    git_resolver::DEPS_CACHE_ENV,
    jar_extractor::ExtractLimits,
    library_manifest::{GitCoordinate, LibraryName, ManifestSpan, MavenCoordinate},
    sha256,
    source_deps::{
        LibraryRootOrigin, LibrarySourceNote, ResolvedDependencies, SourceRootEntry,
        SourceRootOrigin,
    },
};

const CACHE_VERSION_DIR: &str = "v1";
const MAGIC: &[u8; 16] = b"LCLJS_RES_CACHE\0";
const SCHEMA_VERSION: u32 = 2;
const MAX_CACHE_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_VEC_LEN: usize = 100_000;
const MAX_TREE_DEPTH: usize = 256;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Cache-key identity determining which slot in `<cache_dir>/v1/` holds the
/// cached resolution for a `(manifest, aliases, resolver-caches)` tuple.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CacheSlotKey {
    pub canonical_manifest: PathBuf,
    pub aliases: Vec<String>,
    pub git_cache_dir: PathBuf,
    pub maven_cache_dir: PathBuf,
    pub m2_repo_dir: Option<PathBuf>,
    pub extract_limits: ExtractLimits,
}

impl CacheSlotKey {
    pub(crate) fn hex_digest(&self) -> String {
        let mut buf = Vec::with_capacity(256);
        buf.extend_from_slice(b"light-cljs resolution cache slot v1\0");
        encode_path(&mut buf, &self.canonical_manifest);
        encode_u32(&mut buf, self.aliases.len() as u32);
        for alias in &self.aliases {
            encode_str(&mut buf, alias);
        }
        encode_path(&mut buf, &self.git_cache_dir);
        encode_path(&mut buf, &self.maven_cache_dir);
        encode_opt_path(&mut buf, self.m2_repo_dir.as_deref());
        encode_u64(&mut buf, self.extract_limits.max_entry_count as u64);
        encode_u64(&mut buf, self.extract_limits.max_entry_bytes);
        encode_u64(&mut buf, self.extract_limits.max_total_bytes);
        sha256::hex(&sha256::digest(&buf))
    }
}

/// Fast `stat`-based integrity check for an immutable cache marker or artifact file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct FileStampCheck {
    pub path: PathBuf,
    pub len: u64,
    pub modified_secs: i64,
    pub modified_nanos: u32,
}

impl FileStampCheck {
    pub(crate) fn capture(path: PathBuf) -> Option<Self> {
        let meta = fs::metadata(&path).ok()?;
        if !meta.is_file() {
            return None;
        }
        let (modified_secs, modified_nanos) = system_time_parts(meta.modified().ok()?);
        Some(Self {
            path,
            len: meta.len(),
            modified_secs,
            modified_nanos,
        })
    }

    pub(crate) fn matches(&self) -> bool {
        let Ok(meta) = fs::metadata(&self.path) else {
            return false;
        };
        if !meta.is_file() || meta.len() != self.len {
            return false;
        }
        let Ok(modified) = meta.modified() else {
            return false;
        };
        system_time_parts(modified) == (self.modified_secs, self.modified_nanos)
    }
}

fn system_time_parts(time: SystemTime) -> (i64, u32) {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => (
            duration.as_secs().min(i64::MAX as u64) as i64,
            duration.subsec_nanos(),
        ),
        Err(error) => {
            let duration = error.duration();
            let secs = duration.as_secs().min(i64::MAX as u64) as i64;
            (-secs, duration.subsec_nanos())
        }
    }
}

/// Snapshot of every filesystem input that must remain valid for a cached
/// [`ResolvedDependencies`] entry to be reused.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ValidationInputs {
    pub root_manifest_sha256: [u8; 32],
    pub local_manifests: Vec<(PathBuf, [u8; 32])>,
    pub absent_local_manifests: Vec<PathBuf>,
    pub absent_default_dirs: Vec<PathBuf>,
    pub declared_path_targets: Vec<(PathBuf, PathBuf)>,
    pub required_dirs: Vec<PathBuf>,
    pub required_files: Vec<FileStampCheck>,
}

impl ValidationInputs {
    pub(crate) fn validate(&self, current_root_sha256: &[u8; 32]) -> bool {
        if self.root_manifest_sha256 != *current_root_sha256 {
            return false;
        }
        for (manifest_path, expected_sha256) in &self.local_manifests {
            let Ok(bytes) = fs::read(manifest_path) else {
                return false;
            };
            if sha256::digest(&bytes) != *expected_sha256 {
                return false;
            }
        }
        for absent_manifest in &self.absent_local_manifests {
            match fs::symlink_metadata(absent_manifest) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                _ => return false,
            }
        }
        for absent_dir in &self.absent_default_dirs {
            match fs::metadata(absent_dir) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                _ => return false,
            }
        }
        for (raw_path, expected_canonical) in &self.declared_path_targets {
            match canonical_path::canonicalize(raw_path) {
                Ok(actual) if actual == *expected_canonical => {}
                _ => return false,
            }
        }
        for dir in &self.required_dirs {
            if !fs::metadata(dir).is_ok_and(|meta| meta.is_dir()) {
                return false;
            }
        }
        for file in &self.required_files {
            if !file.matches() {
                return false;
            }
        }
        true
    }
}

/// Determine the default resolution cache directory from `LIGHT_CLJS_DEPS_CACHE`
/// or the platform user cache directory (`.../light-cljs/deps/resolution`).
pub(crate) fn default_cache_dir() -> PathBuf {
    if let Some(root) = std::env::var_os(DEPS_CACHE_ENV).filter(|v| !v.is_empty()) {
        return PathBuf::from(root).join("resolution");
    }
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(local)
                .join("light-cljs")
                .join("deps")
                .join("resolution");
        }
        if let Some(profile) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
            return PathBuf::from(profile)
                .join(".cache")
                .join("light-cljs")
                .join("deps")
                .join("resolution");
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(xdg)
                .join("light-cljs")
                .join("deps")
                .join("resolution");
        }
        if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(home)
                .join(".cache")
                .join("light-cljs")
                .join("deps")
                .join("resolution");
        }
    }
    std::env::temp_dir()
        .join("light-cljs-deps-cache")
        .join("resolution")
}

fn entry_path(cache_dir: &Path, slot_key: &CacheSlotKey) -> PathBuf {
    cache_dir
        .join(CACHE_VERSION_DIR)
        .join(format!("{}.res", slot_key.hex_digest()))
}

/// Try to load and validate a cached [`ResolvedDependencies`] entry.
///
/// Any I/O error, corruption, schema mismatch, or stale validation check
/// returns `None` (cache miss) so callers fall back cleanly to full resolution.
pub(crate) fn load_valid(
    cache_dir: &Path,
    slot_key: &CacheSlotKey,
    current_root_sha256: &[u8; 32],
) -> Option<ResolvedDependencies> {
    let path = entry_path(cache_dir, slot_key);
    let meta = fs::metadata(&path).ok()?;
    if !meta.is_file() || meta.len() > MAX_CACHE_FILE_BYTES {
        return None;
    }
    let bytes = fs::read(&path).ok()?;
    let (validation, resolved) = decode_entry(&bytes)?;
    if !validation.validate(current_root_sha256) {
        return None;
    }
    Some(resolved)
}

/// Atomically persist a resolved dependency graph and its validation snapshot.
///
/// Write failures (for example on a read-only cache directory) are ignored
/// because the resolution cache is strictly an optimization.
pub(crate) fn store_best_effort(
    cache_dir: &Path,
    slot_key: &CacheSlotKey,
    validation: &ValidationInputs,
    resolved: &ResolvedDependencies,
) {
    let version_dir = cache_dir.join(CACHE_VERSION_DIR);
    if fs::create_dir_all(&version_dir).is_err() {
        return;
    }
    let bytes = encode_entry(validation, resolved);
    let final_path = entry_path(cache_dir, slot_key);
    let temp_name = format!(
        ".tmp-{}-{}-{}.res",
        slot_key.hex_digest(),
        std::process::id(),
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    let temp_path = version_dir.join(temp_name);
    if fs::write(&temp_path, &bytes).is_err() {
        let _ = fs::remove_file(&temp_path);
        return;
    }
    if fs::rename(&temp_path, &final_path).is_err() {
        // On Windows, renaming over an existing file can fail; fall back to remove + rename.
        let _ = fs::remove_file(&final_path);
        if fs::rename(&temp_path, &final_path).is_err() {
            let _ = fs::remove_file(&temp_path);
        }
    }
}

// ---------------------------------------------------------------------------
// Checked binary codec with trailing SHA-256 integrity verification
// ---------------------------------------------------------------------------

fn encode_entry(validation: &ValidationInputs, resolved: &ResolvedDependencies) -> Vec<u8> {
    let mut out = Vec::with_capacity(4096);
    out.extend_from_slice(MAGIC);
    encode_u32(&mut out, SCHEMA_VERSION);
    encode_validation(&mut out, validation);
    encode_resolved_dependencies(&mut out, resolved);
    let checksum = sha256::digest(&out);
    out.extend_from_slice(&checksum);
    out
}

fn decode_entry(bytes: &[u8]) -> Option<(ValidationInputs, ResolvedDependencies)> {
    if bytes.len() < MAGIC.len() + 4 + 32 {
        return None;
    }
    let (payload, checksum) = bytes.split_at(bytes.len() - 32);
    if sha256::digest(payload) != checksum {
        return None;
    }
    let mut dec = Decoder::new(payload);
    let magic = dec.bytes(MAGIC.len())?;
    if magic != MAGIC {
        return None;
    }
    let version = dec.u32()?;
    if version != SCHEMA_VERSION {
        return None;
    }
    let validation = decode_validation(&mut dec)?;
    let mut resolved = decode_resolved_dependencies(&mut dec)?;
    if !dec.is_empty() {
        return None;
    }
    resolved.absent_default_dirs = validation.absent_default_dirs.clone();
    resolved.declared_path_targets = validation.declared_path_targets.clone();
    Some((validation, resolved))
}

fn encode_u8(out: &mut Vec<u8>, value: u8) {
    out.push(value);
}

fn encode_bool(out: &mut Vec<u8>, value: bool) {
    out.push(u8::from(value));
}

fn encode_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn encode_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn encode_i64(out: &mut Vec<u8>, value: i64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn encode_str(out: &mut Vec<u8>, value: &str) {
    encode_u32(out, value.len() as u32);
    out.extend_from_slice(value.as_bytes());
}

fn encode_opt_str(out: &mut Vec<u8>, value: Option<&str>) {
    match value {
        None => encode_u8(out, 0),
        Some(text) => {
            encode_u8(out, 1);
            encode_str(out, text);
        }
    }
}

fn encode_path(out: &mut Vec<u8>, path: &Path) {
    let raw = path.as_os_str().as_encoded_bytes();
    encode_u32(out, raw.len() as u32);
    out.extend_from_slice(raw);
}

fn encode_opt_path(out: &mut Vec<u8>, path: Option<&Path>) {
    match path {
        None => encode_u8(out, 0),
        Some(p) => {
            encode_u8(out, 1);
            encode_path(out, p);
        }
    }
}

fn encode_library_name(out: &mut Vec<u8>, library: &LibraryName) {
    encode_str(out, &library.to_string());
}

fn encode_git_coordinate(out: &mut Vec<u8>, git: &GitCoordinate) {
    encode_str(out, &git.url);
    encode_str(out, &git.sha);
    encode_opt_str(out, git.tag.as_deref());
    encode_opt_str(out, git.deps_root.as_deref());
}

fn encode_resolved_coordinate(out: &mut Vec<u8>, coord: &ResolvedCoordinate) {
    match coord {
        ResolvedCoordinate::Local(path) => {
            encode_u8(out, 0);
            encode_path(out, path);
        }
        ResolvedCoordinate::Git(git) => {
            encode_u8(out, 1);
            encode_git_coordinate(out, git);
        }
        ResolvedCoordinate::Maven(maven) => {
            encode_u8(out, 2);
            encode_str(out, &maven.version);
        }
    }
}

fn encode_declaration_site(out: &mut Vec<u8>, site: Option<&DeclarationSite>) {
    match site {
        None => encode_u8(out, 0),
        Some(site) => {
            encode_u8(out, 1);
            encode_path(out, &site.file);
            match &site.span {
                None => encode_u8(out, 0),
                Some(span) => {
                    encode_u8(out, 1);
                    encode_u64(out, span.span.start as u64);
                    encode_u64(out, span.span.end as u64);
                    encode_u64(out, span.line as u64);
                    encode_u64(out, span.column as u64);
                }
            }
        }
    }
}

fn encode_dependency_step(out: &mut Vec<u8>, step: &DependencyStep) {
    encode_library_name(out, &step.library);
    encode_resolved_coordinate(out, &step.declared_coordinate);
    encode_resolved_coordinate(out, &step.selected_coordinate);
    encode_declaration_site(out, step.declared_at.as_ref());
}

fn encode_selection_reason(out: &mut Vec<u8>, reason: SelectionReason) {
    encode_u8(
        out,
        match reason {
            SelectionReason::RootPin => 0,
            SelectionReason::OverridePin => 1,
            SelectionReason::Transitive => 2,
        },
    );
}

fn encode_exclusion_origin(out: &mut Vec<u8>, origin: &ExclusionOrigin) {
    match origin {
        ExclusionOrigin::RootDependency(lib) => {
            encode_u8(out, 0);
            encode_library_name(out, lib);
        }
        ExclusionOrigin::OverridePin(lib) => {
            encode_u8(out, 1);
            encode_library_name(out, lib);
        }
        ExclusionOrigin::TransitiveEdge { parent, target } => {
            encode_u8(out, 2);
            encode_library_name(out, parent);
            encode_library_name(out, target);
        }
    }
}

fn encode_tree_node(out: &mut Vec<u8>, node: &DependencyTreeNode) {
    match node {
        DependencyTreeNode::Selected {
            library,
            declared_coordinate,
            selected_coordinate,
            selection,
            repeated,
            overridden,
            children,
        } => {
            encode_u8(out, 0);
            encode_library_name(out, library);
            encode_resolved_coordinate(out, declared_coordinate);
            encode_resolved_coordinate(out, selected_coordinate);
            encode_selection_reason(out, *selection);
            encode_bool(out, *repeated);
            encode_bool(out, *overridden);
            encode_u32(out, children.len() as u32);
            for child in children {
                encode_tree_node(out, child);
            }
        }
        DependencyTreeNode::Excluded {
            library,
            coordinate,
            pattern,
            excluded_by,
        } => {
            encode_u8(out, 1);
            encode_library_name(out, library);
            encode_resolved_coordinate(out, coordinate);
            encode_library_name(out, pattern);
            encode_exclusion_origin(out, excluded_by);
        }
        DependencyTreeNode::SkippedPlatform {
            library,
            version,
            scope,
        } => {
            encode_u8(out, 2);
            encode_library_name(out, library);
            encode_opt_str(out, version.as_deref());
            encode_opt_str(out, scope.as_deref());
        }
    }
}

fn encode_library_root_origin(out: &mut Vec<u8>, detail: &LibraryRootOrigin) {
    match detail {
        LibraryRootOrigin::LocalManifest {
            declared_path,
            defaulted,
        } => {
            encode_u8(out, 0);
            encode_str(out, declared_path);
            encode_bool(out, *defaulted);
        }
        LibraryRootOrigin::LocalSourceOnly => encode_u8(out, 1),
        LibraryRootOrigin::GitManifest {
            declared_path,
            defaulted,
        } => {
            encode_u8(out, 2);
            encode_str(out, declared_path);
            encode_bool(out, *defaulted);
        }
        LibraryRootOrigin::GitSourceOnly => encode_u8(out, 3),
        LibraryRootOrigin::MavenJar { version } => {
            encode_u8(out, 4);
            encode_str(out, version);
        }
    }
}

fn encode_source_root_origin(out: &mut Vec<u8>, origin: &SourceRootOrigin) {
    match origin {
        SourceRootOrigin::CliFlag => encode_u8(out, 0),
        SourceRootOrigin::ConfigFile { path, build } => {
            encode_u8(out, 1);
            encode_path(out, path);
            encode_opt_str(out, build.as_deref());
        }
        SourceRootOrigin::ProjectManifest {
            manifest,
            declared_path,
            defaulted,
            alias,
        } => {
            encode_u8(out, 2);
            encode_path(out, manifest);
            encode_str(out, declared_path);
            encode_bool(out, *defaulted);
            encode_opt_str(out, alias.as_deref());
        }
        SourceRootOrigin::Library {
            library,
            coordinate,
            detail,
        } => {
            encode_u8(out, 3);
            encode_library_name(out, library);
            encode_resolved_coordinate(out, coordinate);
            encode_library_root_origin(out, detail);
        }
    }
}

fn encode_validation(out: &mut Vec<u8>, validation: &ValidationInputs) {
    out.extend_from_slice(&validation.root_manifest_sha256);

    encode_u32(out, validation.local_manifests.len() as u32);
    for (path, digest) in &validation.local_manifests {
        encode_path(out, path);
        out.extend_from_slice(digest);
    }

    encode_u32(out, validation.absent_local_manifests.len() as u32);
    for path in &validation.absent_local_manifests {
        encode_path(out, path);
    }

    encode_u32(out, validation.absent_default_dirs.len() as u32);
    for path in &validation.absent_default_dirs {
        encode_path(out, path);
    }

    encode_u32(out, validation.declared_path_targets.len() as u32);
    for (raw, canonical) in &validation.declared_path_targets {
        encode_path(out, raw);
        encode_path(out, canonical);
    }

    encode_u32(out, validation.required_dirs.len() as u32);
    for dir in &validation.required_dirs {
        encode_path(out, dir);
    }

    encode_u32(out, validation.required_files.len() as u32);
    for file in &validation.required_files {
        encode_path(out, &file.path);
        encode_u64(out, file.len);
        encode_i64(out, file.modified_secs);
        encode_u32(out, file.modified_nanos);
    }
}

fn encode_resolved_dependencies(out: &mut Vec<u8>, resolved: &ResolvedDependencies) {
    encode_path(out, &resolved.root_manifest);
    encode_path(out, &resolved.root_dir);

    encode_u32(out, resolved.active_aliases.len() as u32);
    for alias in &resolved.active_aliases {
        encode_str(out, alias);
    }

    // ResolvedGraph
    let graph = &resolved.graph;
    encode_u32(out, graph.root_dependencies.len() as u32);
    for lib in &graph.root_dependencies {
        encode_library_name(out, lib);
    }

    encode_u32(out, graph.libraries.len() as u32);
    for selected in &graph.libraries {
        encode_library_name(out, &selected.library);
        encode_resolved_coordinate(out, &selected.coordinate);
        encode_selection_reason(out, selected.selection);

        encode_u32(out, selected.via.len() as u32);
        for step in &selected.via {
            encode_dependency_step(out, step);
        }

        encode_u32(out, selected.duplicate_via.len() as u32);
        for chain in &selected.duplicate_via {
            encode_u32(out, chain.len() as u32);
            for step in chain {
                encode_dependency_step(out, step);
            }
        }

        encode_u32(out, selected.displaced.len() as u32);
        for displaced in &selected.displaced {
            encode_resolved_coordinate(out, &displaced.coordinate);
            encode_u32(out, displaced.via.len() as u32);
            for step in &displaced.via {
                encode_dependency_step(out, step);
            }
            encode_declaration_site(out, displaced.declared_at.as_ref());
        }

        encode_u32(out, selected.dependencies.len() as u32);
        for dep in &selected.dependencies {
            encode_library_name(out, dep);
        }
    }

    encode_u32(out, graph.excluded_edges.len() as u32);
    for excluded in &graph.excluded_edges {
        encode_library_name(out, &excluded.library);
        encode_resolved_coordinate(out, &excluded.coordinate);
        encode_u32(out, excluded.parent_via.len() as u32);
        for step in &excluded.parent_via {
            encode_dependency_step(out, step);
        }
        encode_declaration_site(out, excluded.declared_at.as_ref());
    }

    encode_u32(out, graph.tree.len() as u32);
    for node in &graph.tree {
        encode_tree_node(out, node);
    }

    encode_u32(out, graph.unused_overrides.len() as u32);
    for (lib, coord) in &graph.unused_overrides {
        encode_library_name(out, lib);
        encode_resolved_coordinate(out, coord);
    }

    encode_u32(out, resolved.source_roots.len() as u32);
    for root in &resolved.source_roots {
        encode_path(out, root);
    }

    encode_u32(out, resolved.source_root_entries.len() as u32);
    for entry in &resolved.source_root_entries {
        encode_path(out, &entry.path);
        encode_source_root_origin(out, &entry.origin);
        encode_u32(out, entry.also_from.len() as u32);
        for extra in &entry.also_from {
            encode_source_root_origin(out, extra);
        }
    }

    encode_u32(out, resolved.library_notes.len() as u32);
    for (lib, note) in &resolved.library_notes {
        encode_library_name(out, lib);
        encode_u8(
            out,
            match note {
                LibrarySourceNote::MavenPomOnly => 0,
                LibrarySourceNote::MavenJarNoCljsSources => 1,
            },
        );
    }
}

struct Decoder<'a> {
    rest: &'a [u8],
}

impl<'a> Decoder<'a> {
    fn new(rest: &'a [u8]) -> Self {
        Self { rest }
    }

    fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }

    fn bytes(&mut self, len: usize) -> Option<&'a [u8]> {
        if self.rest.len() < len {
            return None;
        }
        let (head, tail) = self.rest.split_at(len);
        self.rest = tail;
        Some(head)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.bytes(1)?[0])
    }

    fn bool(&mut self) -> Option<bool> {
        match self.u8()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    fn u32(&mut self) -> Option<u32> {
        let raw: [u8; 4] = self.bytes(4)?.try_into().ok()?;
        Some(u32::from_le_bytes(raw))
    }

    fn u64(&mut self) -> Option<u64> {
        let raw: [u8; 8] = self.bytes(8)?.try_into().ok()?;
        Some(u64::from_le_bytes(raw))
    }

    fn i64(&mut self) -> Option<i64> {
        let raw: [u8; 8] = self.bytes(8)?.try_into().ok()?;
        Some(i64::from_le_bytes(raw))
    }

    fn digest(&mut self) -> Option<[u8; 32]> {
        self.bytes(32)?.try_into().ok()
    }

    fn count(&mut self) -> Option<usize> {
        let count = usize::try_from(self.u32()?).ok()?;
        if count > MAX_VEC_LEN {
            return None;
        }
        Some(count)
    }

    fn string(&mut self) -> Option<String> {
        let len = usize::try_from(self.u32()?).ok()?;
        let raw = self.bytes(len)?;
        std::str::from_utf8(raw).ok().map(str::to_owned)
    }

    fn opt_string(&mut self) -> Option<Option<String>> {
        match self.u8()? {
            0 => Some(None),
            1 => Some(Some(self.string()?)),
            _ => None,
        }
    }

    fn path(&mut self) -> Option<PathBuf> {
        let len = usize::try_from(self.u32()?).ok()?;
        let raw = self.bytes(len)?;
        // Safety: bytes were produced by `OsStr::as_encoded_bytes` on the same
        // platform and validated by the trailing SHA-256 checksum; on Unix any
        // byte slice is valid `OsString`, and on non-Unix we check UTF-8 if
        // needed or construct via `OsString::from_encoded_bytes_unchecked`.
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            Some(PathBuf::from(OsString::from_vec(raw.to_vec())))
        }
        #[cfg(not(unix))]
        {
            let text = std::str::from_utf8(raw).ok()?;
            Some(PathBuf::from(OsString::from(text)))
        }
    }

    fn library_name(&mut self) -> Option<LibraryName> {
        LibraryName::parse(&self.string()?)
    }

    fn resolved_coordinate(&mut self) -> Option<ResolvedCoordinate> {
        match self.u8()? {
            0 => Some(ResolvedCoordinate::Local(self.path()?)),
            1 => Some(ResolvedCoordinate::Git(GitCoordinate {
                url: self.string()?,
                sha: self.string()?,
                tag: self.opt_string()?,
                deps_root: self.opt_string()?,
            })),
            2 => Some(ResolvedCoordinate::Maven(MavenCoordinate {
                version: self.string()?,
            })),
            _ => None,
        }
    }

    fn declaration_site(&mut self) -> Option<Option<DeclarationSite>> {
        match self.u8()? {
            0 => Some(None),
            1 => {
                let file = self.path()?;
                let span = match self.u8()? {
                    0 => None,
                    1 => {
                        let start = usize::try_from(self.u64()?).ok()?;
                        let end = usize::try_from(self.u64()?).ok()?;
                        let line = usize::try_from(self.u64()?).ok()?;
                        let column = usize::try_from(self.u64()?).ok()?;
                        Some(ManifestSpan {
                            span: start..end,
                            line,
                            column,
                        })
                    }
                    _ => return None,
                };
                Some(Some(DeclarationSite { file, span }))
            }
            _ => None,
        }
    }

    fn dependency_step(&mut self) -> Option<DependencyStep> {
        Some(DependencyStep {
            library: self.library_name()?,
            declared_coordinate: self.resolved_coordinate()?,
            selected_coordinate: self.resolved_coordinate()?,
            declared_at: self.declaration_site()?,
        })
    }

    fn selection_reason(&mut self) -> Option<SelectionReason> {
        match self.u8()? {
            0 => Some(SelectionReason::RootPin),
            1 => Some(SelectionReason::OverridePin),
            2 => Some(SelectionReason::Transitive),
            _ => None,
        }
    }

    fn exclusion_origin(&mut self) -> Option<ExclusionOrigin> {
        match self.u8()? {
            0 => Some(ExclusionOrigin::RootDependency(self.library_name()?)),
            1 => Some(ExclusionOrigin::OverridePin(self.library_name()?)),
            2 => Some(ExclusionOrigin::TransitiveEdge {
                parent: self.library_name()?,
                target: self.library_name()?,
            }),
            _ => None,
        }
    }

    fn tree_node(&mut self, depth: usize) -> Option<DependencyTreeNode> {
        if depth > MAX_TREE_DEPTH {
            return None;
        }
        match self.u8()? {
            0 => {
                let library = self.library_name()?;
                let declared_coordinate = self.resolved_coordinate()?;
                let selected_coordinate = self.resolved_coordinate()?;
                let selection = self.selection_reason()?;
                let repeated = self.bool()?;
                let overridden = self.bool()?;
                let child_count = self.count()?;
                let mut children = Vec::with_capacity(child_count);
                for _ in 0..child_count {
                    children.push(self.tree_node(depth + 1)?);
                }
                Some(DependencyTreeNode::Selected {
                    library,
                    declared_coordinate,
                    selected_coordinate,
                    selection,
                    repeated,
                    overridden,
                    children,
                })
            }
            1 => Some(DependencyTreeNode::Excluded {
                library: self.library_name()?,
                coordinate: self.resolved_coordinate()?,
                pattern: self.library_name()?,
                excluded_by: self.exclusion_origin()?,
            }),
            2 => Some(DependencyTreeNode::SkippedPlatform {
                library: self.library_name()?,
                version: self.opt_string()?,
                scope: self.opt_string()?,
            }),
            _ => None,
        }
    }

    fn library_root_origin(&mut self) -> Option<LibraryRootOrigin> {
        match self.u8()? {
            0 => Some(LibraryRootOrigin::LocalManifest {
                declared_path: self.string()?,
                defaulted: self.bool()?,
            }),
            1 => Some(LibraryRootOrigin::LocalSourceOnly),
            2 => Some(LibraryRootOrigin::GitManifest {
                declared_path: self.string()?,
                defaulted: self.bool()?,
            }),
            3 => Some(LibraryRootOrigin::GitSourceOnly),
            4 => Some(LibraryRootOrigin::MavenJar {
                version: self.string()?,
            }),
            _ => None,
        }
    }

    fn source_root_origin(&mut self) -> Option<SourceRootOrigin> {
        match self.u8()? {
            0 => Some(SourceRootOrigin::CliFlag),
            1 => Some(SourceRootOrigin::ConfigFile {
                path: self.path()?,
                build: self.opt_string()?,
            }),
            2 => Some(SourceRootOrigin::ProjectManifest {
                manifest: self.path()?,
                declared_path: self.string()?,
                defaulted: self.bool()?,
                alias: self.opt_string()?,
            }),
            3 => Some(SourceRootOrigin::Library {
                library: self.library_name()?,
                coordinate: self.resolved_coordinate()?,
                detail: self.library_root_origin()?,
            }),
            _ => None,
        }
    }
}

fn decode_validation(dec: &mut Decoder<'_>) -> Option<ValidationInputs> {
    let root_manifest_sha256 = dec.digest()?;

    let count = dec.count()?;
    let mut local_manifests = Vec::with_capacity(count);
    for _ in 0..count {
        local_manifests.push((dec.path()?, dec.digest()?));
    }

    let count = dec.count()?;
    let mut absent_local_manifests = Vec::with_capacity(count);
    for _ in 0..count {
        absent_local_manifests.push(dec.path()?);
    }

    let count = dec.count()?;
    let mut absent_default_dirs = Vec::with_capacity(count);
    for _ in 0..count {
        absent_default_dirs.push(dec.path()?);
    }

    let count = dec.count()?;
    let mut declared_path_targets = Vec::with_capacity(count);
    for _ in 0..count {
        declared_path_targets.push((dec.path()?, dec.path()?));
    }

    let count = dec.count()?;
    let mut required_dirs = Vec::with_capacity(count);
    for _ in 0..count {
        required_dirs.push(dec.path()?);
    }

    let count = dec.count()?;
    let mut required_files = Vec::with_capacity(count);
    for _ in 0..count {
        required_files.push(FileStampCheck {
            path: dec.path()?,
            len: dec.u64()?,
            modified_secs: dec.i64()?,
            modified_nanos: dec.u32()?,
        });
    }

    Some(ValidationInputs {
        root_manifest_sha256,
        local_manifests,
        absent_local_manifests,
        absent_default_dirs,
        declared_path_targets,
        required_dirs,
        required_files,
    })
}

fn decode_resolved_dependencies(dec: &mut Decoder<'_>) -> Option<ResolvedDependencies> {
    let root_manifest = dec.path()?;
    let root_dir = dec.path()?;

    let alias_count = dec.count()?;
    let mut active_aliases = Vec::with_capacity(alias_count);
    for _ in 0..alias_count {
        active_aliases.push(dec.string()?);
    }

    let root_dep_count = dec.count()?;
    let mut root_dependencies = Vec::with_capacity(root_dep_count);
    for _ in 0..root_dep_count {
        root_dependencies.push(dec.library_name()?);
    }

    let lib_count = dec.count()?;
    let mut libraries = Vec::with_capacity(lib_count);
    for _ in 0..lib_count {
        let library = dec.library_name()?;
        let coordinate = dec.resolved_coordinate()?;
        let selection = dec.selection_reason()?;

        let via_len = dec.count()?;
        let mut via = Vec::with_capacity(via_len);
        for _ in 0..via_len {
            via.push(dec.dependency_step()?);
        }

        let dup_len = dec.count()?;
        let mut duplicate_via = Vec::with_capacity(dup_len);
        for _ in 0..dup_len {
            let chain_len = dec.count()?;
            let mut chain = Vec::with_capacity(chain_len);
            for _ in 0..chain_len {
                chain.push(dec.dependency_step()?);
            }
            duplicate_via.push(chain);
        }

        let disp_len = dec.count()?;
        let mut displaced = Vec::with_capacity(disp_len);
        for _ in 0..disp_len {
            let coordinate = dec.resolved_coordinate()?;
            let via_len = dec.count()?;
            let mut via = Vec::with_capacity(via_len);
            for _ in 0..via_len {
                via.push(dec.dependency_step()?);
            }
            let declared_at = dec.declaration_site()?;
            displaced.push(DisplacedRequest {
                coordinate,
                via,
                declared_at,
            });
        }

        let dep_len = dec.count()?;
        let mut dependencies = Vec::with_capacity(dep_len);
        for _ in 0..dep_len {
            dependencies.push(dec.library_name()?);
        }

        libraries.push(SelectedLibrary {
            library,
            coordinate,
            selection,
            via,
            duplicate_via,
            displaced,
            dependencies,
        });
    }

    let excluded_count = dec.count()?;
    let mut excluded_edges = Vec::with_capacity(excluded_count);
    for _ in 0..excluded_count {
        let library = dec.library_name()?;
        let coordinate = dec.resolved_coordinate()?;
        let parent_len = dec.count()?;
        let mut parent_via = Vec::with_capacity(parent_len);
        for _ in 0..parent_len {
            parent_via.push(dec.dependency_step()?);
        }
        let declared_at = dec.declaration_site()?;
        excluded_edges.push(ExcludedEdge {
            library,
            coordinate,
            parent_via,
            declared_at,
        });
    }

    let tree_count = dec.count()?;
    let mut tree = Vec::with_capacity(tree_count);
    for _ in 0..tree_count {
        tree.push(dec.tree_node(0)?);
    }

    let unused_count = dec.count()?;
    let mut unused_overrides = Vec::with_capacity(unused_count);
    for _ in 0..unused_count {
        unused_overrides.push((dec.library_name()?, dec.resolved_coordinate()?));
    }

    let roots_count = dec.count()?;
    let mut source_roots = Vec::with_capacity(roots_count);
    for _ in 0..roots_count {
        source_roots.push(dec.path()?);
    }

    let entries_count = dec.count()?;
    let mut source_root_entries = Vec::with_capacity(entries_count);
    for _ in 0..entries_count {
        let path = dec.path()?;
        let origin = dec.source_root_origin()?;
        let extra_count = dec.count()?;
        let mut also_from = Vec::with_capacity(extra_count);
        for _ in 0..extra_count {
            also_from.push(dec.source_root_origin()?);
        }
        source_root_entries.push(SourceRootEntry {
            path,
            origin,
            also_from,
        });
    }

    let notes_count = dec.count()?;
    let mut library_notes = BTreeMap::new();
    for _ in 0..notes_count {
        let lib = dec.library_name()?;
        let note = match dec.u8()? {
            0 => LibrarySourceNote::MavenPomOnly,
            1 => LibrarySourceNote::MavenJarNoCljsSources,
            _ => return None,
        };
        library_notes.insert(lib, note);
    }

    Some(ResolvedDependencies {
        root_manifest,
        root_dir,
        active_aliases,
        graph: ResolvedGraph {
            root_dependencies,
            libraries,
            excluded_edges,
            tree,
            unused_overrides,
        },
        source_roots,
        source_root_entries,
        library_notes,
        absent_default_dirs: Vec::new(),
        declared_path_targets: Vec::new(),
    })
}
