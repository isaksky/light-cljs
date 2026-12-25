//! Owned source requests and provider results, independent of evaluation.
use crate::compiler_data::Name;
use std::{
    collections::HashMap,
    fmt,
    path::{Path, PathBuf},
    sync::{Arc, RwLock},
    time::SystemTime,
};
/// Whether a request reloads: not a loaded namespace, the namespace itself,
/// or it and every namespace it requires, directly or not, each once. They
/// are ordered by what they reload.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, PartialOrd, Ord)]
pub enum Reload {
    #[default]
    None,
    Namespace,
    All,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoadError {
    InvalidLibspec(String),
    MissingNamespace(Name),
    MissingVar(Name),
    Cycle(Vec<Name>),
    AmbiguousSources(Vec<PathBuf>),
    Provider(String),
}
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for LoadError {}
/// Owned request information. The callback never receives implicit capabilities.
#[derive(Clone, Debug)]
pub struct LoadRequest {
    pub namespace: Name,
    pub requesting_namespace: Name,
    pub requesting_file: Option<String>,
    pub reload: Reload,
}
#[derive(Clone, Debug)]
pub struct SourceInput {
    pub file: String,
    pub source: String,
    /// Optional compile-time half (`.cljc`) loaded before a `.lcljs`/`.cljs`
    /// runtime half as one namespace.
    pub compile_half: Option<Box<(String, String)>>,
}
impl SourceInput {
    pub fn new(file: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            source: source.into(),
            compile_half: None,
        }
    }
    pub fn with_compile_half(mut self, file: impl Into<String>, source: impl Into<String>) -> Self {
        self.compile_half = Some(Box::new((file.into(), source.into())));
        self
    }
}
pub trait SourceProvider {
    fn load(&self, request: &LoadRequest) -> Result<Option<SourceInput>, LoadError>;
    /// [`Self::load`], also appending to `tried` each file considered, in
    /// order, present or absent, for a dependency manifest
    /// ([`crate::dependency_manifest`]). A provider without files to report
    /// keeps this default, which reports none.
    fn load_traced(
        &self,
        request: &LoadRequest,
        tried: &mut Vec<crate::dependency_manifest::Candidate>,
    ) -> Result<Option<SourceInput>, LoadError> {
        let _ = tried;
        self.load(request)
    }
    /// [`Self::load_traced`], returning only the resolved file identity
    /// (`SourceInput::file`) without reading the source text. Used when
    /// probing resolution without opening files.
    fn locate_traced(
        &self,
        request: &LoadRequest,
        tried: &mut Vec<crate::dependency_manifest::Candidate>,
    ) -> Result<Option<String>, LoadError> {
        self.load_traced(request, tried)
            .map(|loaded| loaded.map(|input| input.file))
    }
    /// Resolution probe for [`crate::cache_key::revalidate`]: avoids re-reading
    /// unchanged required source files whose metadata matches a prior
    /// successful UTF-8 read, while falling back to [`Self::load_traced`] when
    /// a resolved file has changed or was not previously verified so unreadable
    /// or non-UTF-8 replacements still refuse publication.
    fn revalidate_locate_traced(
        &self,
        request: &LoadRequest,
        tried: &mut Vec<crate::dependency_manifest::Candidate>,
    ) -> Result<Option<String>, LoadError> {
        self.locate_traced(request, tried)
    }
    /// The resources `light.build/resource` reads while this provider's
    /// namespaces compile (docs/compiler.md, "Compile-time services:
    /// light.build"). The default has none, and every resource request is
    /// then an error.
    fn resources(&self) -> Option<std::rc::Rc<dyn ResourceProvider>> {
        None
    }
    /// This provider as one the loader may call from worker threads, several
    /// lookups at once, or `None`, the default, to be called on the
    /// compiling thread alone, in the loader's depth-first order
    /// (docs/compiler-concurrency.md, "Source discovery and readiness"). A
    /// provider that opts in is asked once per namespace a build loads, from
    /// whichever require the parse queue reached it by first, so its answers
    /// must not depend on [`LoadRequest::requesting_namespace`] or on the
    /// order of the requests; the dependency manifest still records the
    /// depth-first requester.
    fn concurrent(&self) -> Option<&(dyn SourceProvider + Send + Sync)> {
        None
    }
    /// An owned thread-safe handle to this provider that background workers
    /// (such as parallel cache publishing) may keep across the call boundary,
    /// or `None` when the provider cannot be moved to worker threads.
    fn owned_concurrent(&self) -> Option<Arc<dyn SourceProvider + Send + Sync>> {
        None
    }
}

/// A resource a [`ResourceProvider`] answered.
#[derive(Clone, Debug)]
pub struct ResourceInput {
    /// Where it was found, for diagnostics.
    pub file: String,
    /// The stable identity of this resource, which a cache may key on: the
    /// canonical file for source roots. `None` makes the work that read it
    /// non-cacheable.
    pub identity: Option<String>,
    pub text: String,
}

/// Compile-time resources by logical path: `app/data.txt` with `/`
/// separators, already normalized, never absolute. Answers are recorded in
/// the dependency manifest, so a provider must not consult anything a later
/// build could not observe again.
pub trait ResourceProvider {
    /// The resource at `path`, or `None` when it is absent, appending to
    /// `tried` each location considered, in order, present or absent. A path
    /// present in two places is an error.
    fn load_resource(
        &self,
        path: &str,
        tried: &mut Vec<crate::dependency_manifest::Candidate>,
    ) -> Result<Option<ResourceInput>, LoadError>;
    /// Whether absence and the identities answered are stable across
    /// builds. The default is false: the consuming work is non-cacheable.
    fn stable(&self) -> bool {
        false
    }
    /// The logical directory, `/`-separated and relative to the roots, of
    /// the source file this provider named `file` (`SourceInput::file`),
    /// against which `./` and `../` resolve. `None`, the default, is a file
    /// it cannot place, and a relative path then resolves against the
    /// directory the namespace's name maps to.
    fn directory(&self, file: &str) -> Option<String> {
        let _ = file;
        None
    }
}
impl<F> SourceProvider for F
where
    F: Fn(&LoadRequest) -> Result<Option<SourceInput>, LoadError>,
{
    fn load(&self, request: &LoadRequest) -> Result<Option<SourceInput>, LoadError> {
        self(request)
    }
}

/// Metadata token recorded after a successful UTF-8 read so
/// [`FileSourceProvider::revalidate_locate_traced`] can skip re-reading
/// unchanged required files while still detecting unreadable or non-UTF-8
/// replacements.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct FileStamp {
    len: u64,
    modified: Option<SystemTime>,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    #[cfg(unix)]
    ctime: i64,
    #[cfg(unix)]
    ctime_nsec: i64,
}

impl FileStamp {
    fn from_metadata(meta: &std::fs::Metadata) -> Self {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            Self {
                len: meta.len(),
                modified: meta.modified().ok(),
                dev: meta.dev(),
                ino: meta.ino(),
                ctime: meta.ctime(),
                ctime_nsec: meta.ctime_nsec(),
            }
        }
        #[cfg(not(unix))]
        {
            Self {
                len: meta.len(),
                modified: meta.modified().ok(),
            }
        }
    }
}

/// Explicit compiler source roots, with `.lcljs` taking precedence over `.cljs`,
/// then `.cljc`.
#[derive(Clone, Debug)]
pub struct FileSourceProvider {
    roots: Arc<[PathBuf]>,
    verified: Arc<RwLock<HashMap<PathBuf, FileStamp>>>,
}
impl FileSourceProvider {
    pub fn new(roots: Vec<PathBuf>) -> Self {
        Self {
            roots: roots.into(),
            verified: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    /// Resolve a namespace's active file(s) without reading their contents:
    /// the primary file (`.lcljs`, `.cljs`, or sole `.cljc`) and, for a
    /// two-file namespace, its compile-time `.cljc` half.
    pub fn locate_halves(
        &self,
        request: &LoadRequest,
    ) -> Result<Option<(PathBuf, Option<PathBuf>)>, LoadError> {
        self.resolve_halves(request, None)
    }
}
impl SourceProvider for FileSourceProvider {
    fn load(&self, request: &LoadRequest) -> Result<Option<SourceInput>, LoadError> {
        self.locate(request, None)
    }
    fn load_traced(
        &self,
        request: &LoadRequest,
        tried: &mut Vec<crate::dependency_manifest::Candidate>,
    ) -> Result<Option<SourceInput>, LoadError> {
        self.locate(request, Some(tried))
    }
    fn locate_traced(
        &self,
        request: &LoadRequest,
        tried: &mut Vec<crate::dependency_manifest::Candidate>,
    ) -> Result<Option<String>, LoadError> {
        Ok(self
            .resolve_halves(request, Some(tried))?
            .map(|(path, _)| path.to_string_lossy().into_owned()))
    }
    fn revalidate_locate_traced(
        &self,
        request: &LoadRequest,
        tried: &mut Vec<crate::dependency_manifest::Candidate>,
    ) -> Result<Option<String>, LoadError> {
        let Some((path, compile_half)) = self.resolve_halves(request, Some(tried))? else {
            return Ok(None);
        };
        self.verify_readable(&path)?;
        if let Some(cljc_path) = compile_half {
            self.verify_readable(&cljc_path)?;
        }
        Ok(Some(path.to_string_lossy().into_owned()))
    }
    fn resources(&self) -> Option<std::rc::Rc<dyn ResourceProvider>> {
        Some(std::rc::Rc::new(self.clone()))
    }
    /// Source roots answer by name alone, from any thread.
    fn concurrent(&self) -> Option<&(dyn SourceProvider + Send + Sync)> {
        Some(self)
    }
    fn owned_concurrent(&self) -> Option<Arc<dyn SourceProvider + Send + Sync>> {
        Some(Arc::new(self.clone()))
    }
}
/// Resources across every root, like namespaces: a path in two roots is an
/// error.
impl ResourceProvider for FileSourceProvider {
    fn load_resource(
        &self,
        path: &str,
        tried: &mut Vec<crate::dependency_manifest::Candidate>,
    ) -> Result<Option<ResourceInput>, LoadError> {
        let mut found: Vec<PathBuf> = Vec::new();
        for root in self.roots.iter() {
            let candidate = path.split('/').fold(root.clone(), |acc, seg| acc.join(seg));
            let metadata = std::fs::metadata(&candidate);
            let present = metadata.as_ref().is_ok_and(|m| m.is_file());
            tried.push(crate::dependency_manifest::Candidate {
                path: candidate.clone(),
                present,
            });
            match metadata {
                Ok(_) if present => {
                    let canonical =
                        crate::canonical_path::canonicalize(&candidate).map_err(|e| {
                            LoadError::Provider(format!(
                                "cannot resolve {}: {e}",
                                candidate.display()
                            ))
                        })?;
                    if !found.contains(&canonical) {
                        found.push(canonical);
                    }
                }
                Ok(_) => {
                    return Err(LoadError::Provider(format!(
                        "resource is not a file: {}",
                        candidate.display()
                    )));
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(LoadError::Provider(format!(
                        "cannot inspect {}: {e}",
                        candidate.display()
                    )));
                }
            }
        }
        if found.len() > 1 {
            return Err(LoadError::AmbiguousSources(found));
        }
        let Some(file) = found.pop() else {
            return Ok(None);
        };
        let text = std::fs::read_to_string(&file)
            .map_err(|e| LoadError::Provider(format!("{}: {e}", file.display())))?;
        let file = file.to_string_lossy().into_owned();
        Ok(Some(ResourceInput {
            identity: Some(file.clone()),
            file,
            text,
        }))
    }
    fn stable(&self) -> bool {
        true
    }
    /// The directory of `file` under the first root that holds it, as the
    /// provider named it (a symbolic link stays where it is), or else once
    /// its directory and the roots are canonical; `None` for a file outside
    /// every root.
    fn directory(&self, file: &str) -> Option<String> {
        let logical = |parent: &Path, root: &Path| {
            parent
                .strip_prefix(root)
                .ok()?
                .components()
                .map(|component| match component {
                    std::path::Component::Normal(name) => name.to_str(),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()
                .map(|segments| segments.join("/"))
        };
        let parent = Path::new(file).parent()?;
        if let Some(found) = self.roots.iter().find_map(|root| logical(parent, root)) {
            return Some(found);
        }
        let parent = crate::canonical_path::canonicalize(parent).ok()?;
        self.roots.iter().find_map(|root| {
            let root = crate::canonical_path::canonicalize(root).ok()?;
            logical(&parent, &root)
        })
    }
}
/// Resolve a namespace's active file(s) using the shared light-cljs rules:
/// validate `name`, map dots to `/` and hyphens to `_`, try
/// `crate::compiler::SOURCE_EXTENSIONS` (`.lcljs`, `.cljs`, `.cljc`) in order,
/// reject multiple matches for the same extension as an ambiguous namespace,
/// and pair a runtime half (`.lcljs` or `.cljs`) with a same-named `.cljc`
/// compile-time half when present.
fn resolve_namespace_halves<T>(
    name: &str,
    mut locate_for_extension: impl FnMut(&str, &str) -> Result<Vec<T>, LoadError>,
    display: impl Fn(&T) -> String,
    is_cljc: impl Fn(&T) -> bool,
) -> Result<Option<(T, Option<T>)>, LoadError> {
    if !crate::compiler::valid_namespace(name) {
        return Err(LoadError::Provider(format!("invalid namespace {name}")));
    }
    let relative = name.replace('.', "/").replace('-', "_");
    let mut locate = |extensions: &[&str]| -> Result<Option<T>, LoadError> {
        for extension in extensions {
            let mut candidates = locate_for_extension(&relative, extension)?;
            if candidates.len() > 1 {
                return Err(LoadError::Provider(format!(
                    "ambiguous namespace {name}: {}",
                    candidates
                        .iter()
                        .map(&display)
                        .collect::<Vec<_>>()
                        .join(", ")
                )));
            }
            if let Some(found) = candidates.pop() {
                return Ok(Some(found));
            }
        }
        Ok(None)
    };
    let Some(primary) = locate(crate::compiler::SOURCE_EXTENSIONS)? else {
        return Ok(None);
    };
    // A runtime half (`.lcljs` or `.cljs`) pairs with a same-named `.cljc`
    // compile-time half if one resolves. A sole `.cljc` is already the whole
    // namespace and probes nothing extra.
    let compile_half = if is_cljc(&primary) {
        None
    } else {
        locate(&["cljc"])?
    };
    Ok(Some((primary, compile_half)))
}

/// Explicit in-memory virtual source files, resolved with the same `.lcljs` >
/// `.cljs` > `.cljc` precedence, duplicate-path ambiguity check, and two-file
/// `.cljc` compile-time half pairing as [`FileSourceProvider`].
#[derive(Clone, Debug, Default)]
pub struct MemorySourceProvider {
    files: Vec<(String, String)>,
    index: HashMap<String, Vec<usize>>,
}

impl MemorySourceProvider {
    pub fn new(files: impl IntoIterator<Item = (String, String)>) -> Self {
        let mut entries = Vec::new();
        let mut index: HashMap<String, Vec<usize>> = HashMap::new();
        for (path, source) in files {
            let idx = entries.len();
            index.entry(path.clone()).or_default().push(idx);
            entries.push((path, source));
        }
        Self {
            files: entries,
            index,
        }
    }

    fn resolve_halves(
        &self,
        request: &LoadRequest,
    ) -> Result<Option<(usize, Option<usize>)>, LoadError> {
        let name = String::from_utf16_lossy(request.namespace.name());
        resolve_namespace_halves(
            &name,
            |relative, extension| {
                let path = format!("{relative}.{extension}");
                Ok(self.index.get(&path).cloned().unwrap_or_default())
            },
            |&idx| self.files[idx].0.clone(),
            |&idx| {
                Path::new(&self.files[idx].0)
                    .extension()
                    .is_some_and(|ext| ext == "cljc")
            },
        )
    }
}

impl SourceProvider for MemorySourceProvider {
    fn load(&self, request: &LoadRequest) -> Result<Option<SourceInput>, LoadError> {
        let Some((primary, compile_half)) = self.resolve_halves(request)? else {
            return Ok(None);
        };
        let (file, source) = &self.files[primary];
        let mut input = SourceInput::new(file.clone(), source.clone());
        if let Some(cljc_idx) = compile_half {
            let (cljc_file, cljc_source) = &self.files[cljc_idx];
            input = input.with_compile_half(cljc_file.clone(), cljc_source.clone());
        }
        Ok(Some(input))
    }
}

impl FileSourceProvider {
    fn locate_extension(
        &self,
        relative: &str,
        extension: &str,
        mut tried: Option<&mut Vec<crate::dependency_manifest::Candidate>>,
    ) -> Result<Vec<PathBuf>, LoadError> {
        let mut candidates = Vec::new();
        for root in self.roots.iter() {
            let path = root.join(format!("{relative}.{extension}"));
            let metadata = std::fs::metadata(&path);
            if let Some(tried) = tried.as_deref_mut() {
                tried.push(crate::dependency_manifest::Candidate {
                    path: path.clone(),
                    present: metadata.as_ref().is_ok_and(|m| m.is_file()),
                });
            }
            match metadata {
                Ok(metadata) if metadata.is_file() => {
                    let canonical = crate::canonical_path::canonicalize(&path).map_err(|e| {
                        LoadError::Provider(format!("cannot resolve {}: {e}", path.display()))
                    })?;
                    if !candidates.contains(&canonical) {
                        candidates.push(canonical);
                    }
                }
                Ok(_) => {
                    return Err(LoadError::Provider(format!(
                        "namespace source is not a file: {}",
                        path.display()
                    )));
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => {
                    return Err(LoadError::Provider(format!(
                        "cannot inspect {}: {e}",
                        path.display()
                    )));
                }
            }
        }
        Ok(candidates)
    }

    fn resolve_halves(
        &self,
        request: &LoadRequest,
        mut tried: Option<&mut Vec<crate::dependency_manifest::Candidate>>,
    ) -> Result<Option<(PathBuf, Option<PathBuf>)>, LoadError> {
        let name = String::from_utf16_lossy(request.namespace.name());
        resolve_namespace_halves(
            &name,
            |relative, extension| self.locate_extension(relative, extension, tried.as_deref_mut()),
            |path| path.display().to_string(),
            |path| path.extension().is_some_and(|ext| ext == "cljc"),
        )
    }

    fn read_verified(&self, path: &Path) -> Result<String, LoadError> {
        let source = std::fs::read_to_string(path)
            .map_err(|e| LoadError::Provider(format!("{}: {e}", path.display())))?;
        if let Ok(meta) = std::fs::metadata(path) {
            let stamp = FileStamp::from_metadata(&meta);
            self.verified
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .insert(path.to_path_buf(), stamp);
        }
        Ok(source)
    }

    fn verify_readable(&self, path: &Path) -> Result<(), LoadError> {
        if let Ok(meta) = std::fs::metadata(path) {
            let stamp = FileStamp::from_metadata(&meta);
            let matched = self
                .verified
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .get(path)
                .is_some_and(|recorded| *recorded == stamp);
            if matched {
                return Ok(());
            }
        }
        // Unverified or metadata changed since the build read this path: verify
        // that the file is still readable valid UTF-8 just as `load_traced` did.
        let _ = self.read_verified(path)?;
        Ok(())
    }

    fn locate(
        &self,
        request: &LoadRequest,
        tried: Option<&mut Vec<crate::dependency_manifest::Candidate>>,
    ) -> Result<Option<SourceInput>, LoadError> {
        let Some((path, compile_half)) = self.resolve_halves(request, tried)? else {
            return Ok(None);
        };
        let source = self.read_verified(&path)?;
        let mut input = SourceInput::new(path.to_string_lossy(), source);
        if let Some(cljc_path) = compile_half {
            let cljc_source = self.read_verified(&cljc_path)?;
            input = input.with_compile_half(cljc_path.to_string_lossy(), cljc_source);
        }
        Ok(Some(input))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "light-cljs-source-provider-{tag}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn req(ns: &str) -> LoadRequest {
        LoadRequest {
            namespace: Name::new(None, ns),
            requesting_namespace: Name::new(None, "app.main"),
            requesting_file: None,
            reload: Reload::None,
        }
    }

    #[test]
    fn file_source_provider_locate_traced_matches_load_traced() {
        let base = temp_dir("locate-traced");
        let root_a = base.join("root-a");
        let root_b = base.join("root-b");
        fs::create_dir_all(root_a.join("app")).unwrap();
        fs::create_dir_all(root_b.join("app")).unwrap();

        // Present .lcljs only in root_a.
        fs::write(root_a.join("app/only_lcljs.lcljs"), "(ns app.only-lcljs)").unwrap();
        // Present .cljs only in root_a.
        fs::write(root_a.join("app/only_cljs.cljs"), "(ns app.only-cljs)").unwrap();
        // Present .cljc only in root_b.
        fs::write(root_b.join("app/only_cljc.cljc"), "(ns app.only-cljc)").unwrap();
        // Shadowed: .lcljs in root_b shadows .cljs in root_a (extension precedence).
        fs::write(
            root_a.join("app/shadowed_lcljs.cljs"),
            "(ns app.shadowed-lcljs)",
        )
        .unwrap();
        fs::write(
            root_b.join("app/shadowed_lcljs.lcljs"),
            "(ns app.shadowed-lcljs)",
        )
        .unwrap();
        // Shadowed: .cljs in root_b shadows .cljc in root_a (extension precedence).
        fs::write(root_a.join("app/shadowed.cljc"), "(ns app.shadowed)").unwrap();
        fs::write(root_b.join("app/shadowed.cljs"), "(ns app.shadowed)").unwrap();
        // Ambiguous: .lcljs present in both roots.
        fs::write(root_a.join("app/ambig_lcljs.lcljs"), "(ns app.ambig-lcljs)").unwrap();
        fs::write(root_b.join("app/ambig_lcljs.lcljs"), "(ns app.ambig-lcljs)").unwrap();
        // Ambiguous: .cljs present in both roots.
        fs::write(root_a.join("app/ambig.cljs"), "(ns app.ambig)").unwrap();
        fs::write(root_b.join("app/ambig.cljs"), "(ns app.ambig)").unwrap();
        // Directory collision at candidate path.
        fs::create_dir_all(root_a.join("app/dir_hit.cljs")).unwrap();
        // Non-UTF-8 file: proves locate_traced inspects metadata without reading contents.
        fs::write(root_a.join("app/raw_bytes.cljs"), [0xff, 0xfe, 0xfd]).unwrap();

        let provider = FileSourceProvider::new(vec![root_a.clone(), root_b.clone()]);

        for ns in [
            "app.only-lcljs",
            "app.only-cljs",
            "app.only-cljc",
            "app.shadowed-lcljs",
            "app.shadowed",
            "app.missing",
            "app.ambig-lcljs",
            "app.ambig",
            "app.dir-hit",
            "invalid..ns",
        ] {
            let request = req(ns);
            let mut load_tried = Vec::new();
            let loaded = provider.load_traced(&request, &mut load_tried);
            let mut locate_tried = Vec::new();
            let located = provider.locate_traced(&request, &mut locate_tried);
            assert_eq!(locate_tried, load_tried, "candidates for {ns}");
            assert_eq!(
                located,
                loaded.map(|opt| opt.map(|input| input.file)),
                "result for {ns}"
            );
        }

        // Non-UTF-8 file: load_traced fails reading UTF-8, while locate_traced
        // succeeds because it never opens/reads the file.
        let raw_req = req("app.raw-bytes");
        let mut load_tried = Vec::new();
        assert!(provider.load_traced(&raw_req, &mut load_tried).is_err());
        let mut locate_tried = Vec::new();
        let located = provider.locate_traced(&raw_req, &mut locate_tried).unwrap();
        assert!(located.is_some());
        assert_eq!(locate_tried, load_tried);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn memory_source_provider_matches_file_source_provider_rules() {
        let provider = MemorySourceProvider::new([
            ("app/only_lcljs.lcljs".into(), "(ns app.only-lcljs)".into()),
            ("app/only_cljs.cljs".into(), "(ns app.only-cljs)".into()),
            ("app/only_cljc.cljc".into(), "(ns app.only-cljc)".into()),
            ("app/only_clj.clj".into(), "(ns app.only-clj)".into()),
            ("app/shadow.cljs".into(), "(((broken".into()),
            ("app/shadow.lcljs".into(), "(ns app.shadow)".into()),
            ("app/two_cljs.cljs".into(), "(ns app.two-cljs)".into()),
            (
                "app/two_cljs.cljc".into(),
                "(ns app.two-cljs) ; cljc".into(),
            ),
            ("app/two_lcljs.cljs".into(), "(((broken".into()),
            ("app/two_lcljs.lcljs".into(), "(ns app.two-lcljs)".into()),
            (
                "app/two_lcljs.cljc".into(),
                "(ns app.two-lcljs) ; cljc".into(),
            ),
            ("app/with_clj.cljs".into(), "(ns app.with-clj)".into()),
            ("app/with_clj.clj".into(), "(((broken".into()),
            ("app/dup.lcljs".into(), "(ns app.dup) ; first".into()),
            ("app/dup.lcljs".into(), "(ns app.dup) ; second".into()),
            ("app/dup_cljc.cljs".into(), "(ns app.dup-cljc)".into()),
            ("app/dup_cljc.cljc".into(), "(ns app.dup-cljc) ; a".into()),
            ("app/dup_cljc.cljc".into(), "(ns app.dup-cljc) ; b".into()),
        ]);

        let only_lcljs = provider.load(&req("app.only-lcljs")).unwrap().unwrap();
        assert_eq!(only_lcljs.file, "app/only_lcljs.lcljs");
        assert!(only_lcljs.compile_half.is_none());

        let only_cljs = provider.load(&req("app.only-cljs")).unwrap().unwrap();
        assert_eq!(only_cljs.file, "app/only_cljs.cljs");
        assert!(only_cljs.compile_half.is_none());

        let only_cljc = provider.load(&req("app.only-cljc")).unwrap().unwrap();
        assert_eq!(only_cljc.file, "app/only_cljc.cljc");
        assert!(only_cljc.compile_half.is_none());

        assert!(provider.load(&req("app.only-clj")).unwrap().is_none());
        assert!(provider.load(&req("app.missing")).unwrap().is_none());

        let shadow = provider.load(&req("app.shadow")).unwrap().unwrap();
        assert_eq!(shadow.file, "app/shadow.lcljs");
        assert_eq!(shadow.source, "(ns app.shadow)");
        assert!(shadow.compile_half.is_none());

        let two_cljs = provider.load(&req("app.two-cljs")).unwrap().unwrap();
        assert_eq!(two_cljs.file, "app/two_cljs.cljs");
        assert_eq!(
            two_cljs.compile_half.as_deref(),
            Some(&(
                "app/two_cljs.cljc".to_owned(),
                "(ns app.two-cljs) ; cljc".to_owned()
            ))
        );

        let two_lcljs = provider.load(&req("app.two-lcljs")).unwrap().unwrap();
        assert_eq!(two_lcljs.file, "app/two_lcljs.lcljs");
        assert_eq!(
            two_lcljs.compile_half.as_deref(),
            Some(&(
                "app/two_lcljs.cljc".to_owned(),
                "(ns app.two-lcljs) ; cljc".to_owned()
            ))
        );

        let with_clj = provider.load(&req("app.with-clj")).unwrap().unwrap();
        assert_eq!(with_clj.file, "app/with_clj.cljs");
        assert!(with_clj.compile_half.is_none());

        assert_eq!(
            provider.load(&req("app.dup")).unwrap_err(),
            LoadError::Provider("ambiguous namespace app.dup: app/dup.lcljs, app/dup.lcljs".into())
        );
        assert_eq!(
            provider.load(&req("app.dup-cljc")).unwrap_err(),
            LoadError::Provider(
                "ambiguous namespace app.dup-cljc: app/dup_cljc.cljc, app/dup_cljc.cljc".into()
            )
        );
        assert_eq!(
            provider.load(&req("invalid..ns")).unwrap_err(),
            LoadError::Provider("invalid namespace invalid..ns".into())
        );
    }
}
