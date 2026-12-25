use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use light_cljs::dependency_graph::{
    CoordinateMetadata, DependencyEdge, MetadataProvider, OverridePin, ResolvedCoordinate,
    RootSpec, SkippedPlatformEdge, resolve_graph,
};
use light_cljs::deps_tree::DepsInspectionReport;
use light_cljs::library_manifest::{
    GitCoordinate, LibraryManifest, LibraryName, MavenCoordinate,
};
use light_cljs::local_resolver::{ResolvedLocalLibraries, resolve_manifest};
use light_cljs::sha256;
use light_cljs::source_deps::{
    Activation, DepsConfig, DepsFlag, ResolvedDependencies, SourceRootEntry, SourceRootOrigin,
    merge_source_roots_with_origins, select_activation,
};

fn sha_hex(s: &str) -> String {
    sha256::hex(&sha256::digest(s.as_bytes()))
}

fn encode_hex(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        let hi = b >> 4;
        let lo = b & 0x0f;
        out.push(if hi < 10 {
            (b'0' + hi) as char
        } else {
            (b'a' + (hi - 10)) as char
        });
        out.push(if lo < 10 {
            (b'0' + lo) as char
        } else {
            (b'a' + (lo - 10)) as char
        });
    }
    out
}

fn decode_hex(hex: &str) -> String {
    let bytes = hex.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i + 1 < bytes.len() {
        let hi = (bytes[i] as char).to_digit(16).unwrap_or(0) as u8;
        let lo = (bytes[i + 1] as char).to_digit(16).unwrap_or(0) as u8;
        out.push((hi << 4) | lo);
        i += 2;
    }
    String::from_utf8(out).unwrap_or_default()
}

fn sanitize(s: &str) -> String {
    s.replace('\t', " ").replace('\n', "\\n").replace('\r', "")
}

fn format_manifest_summary(m: &LibraryManifest) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "defaulted={}\n",
        if m.paths_defaulted() { 1 } else { 0 }
    ));
    out.push_str(&format!("aliases={}\n", m.active_aliases().join(",")));
    out.push_str(&format!("paths={}\n", m.paths().len()));
    for p in m.paths() {
        let loc = match &p.span {
            Some(sp) => format!("{}:{}", sp.line, sp.column),
            None => "-".to_owned(),
        };
        let al = p.alias.as_deref().unwrap_or("-");
        out.push_str(&format!("P\t{}\t{loc}\t{al}\n", p.path));
    }
    out.push_str(&format!("deps={}\n", m.deps().len()));
    for d in m.deps() {
        let ex: Vec<String> = d.exclusions.iter().map(|e| e.library.to_string()).collect();
        out.push_str(&format!(
            "D\t{}\t{}:{}\t{}\t{}:{}\t{}\n",
            d.library,
            d.library_span.line,
            d.library_span.column,
            d.coordinate,
            d.coordinate_span.line,
            d.coordinate_span.column,
            ex.join(",")
        ));
    }
    out.push_str(&format!("overrides={}\n", m.override_deps().len()));
    for d in m.override_deps() {
        let ex: Vec<String> = d.exclusions.iter().map(|e| e.library.to_string()).collect();
        out.push_str(&format!(
            "O\t{}\t{}\t{}\n",
            d.library,
            d.coordinate,
            ex.join(",")
        ));
    }
    out
}

struct ManifestCase {
    name: String,
    path: String,
    source: String,
    aliases: Vec<String>,
}

fn parse_manifest_cases(stdin: &str) -> Vec<ManifestCase> {
    let mut cases = Vec::new();
    let mut cur: Option<ManifestCase> = None;
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        match parts[0] {
            "CASE" if parts.len() >= 4 => {
                cur = Some(ManifestCase {
                    name: parts[1].to_owned(),
                    path: parts[2].to_owned(),
                    source: decode_hex(parts[3]),
                    aliases: Vec::new(),
                });
            }
            "ALIAS" if parts.len() >= 2 => {
                if let Some(c) = cur.as_mut() {
                    c.aliases.push(parts[1].to_owned());
                }
            }
            "END" => {
                if let Some(c) = cur.take() {
                    cases.push(c);
                }
            }
            _ => {}
        }
    }
    cases
}

fn run_manifest(stdin: &str) {
    let cases = parse_manifest_cases(stdin);
    let mut out = String::new();
    for c in &cases {
        match LibraryManifest::from_source_with_aliases(Path::new(&c.path), &c.source, &c.aliases) {
            Ok(m) => {
                let s = format_manifest_summary(&m);
                out.push_str(&format!(
                    "OK\t{}\t{}\t{}\n",
                    c.name,
                    sha_hex(&s),
                    encode_hex(&s)
                ));
            }
            Err(err) => {
                out.push_str(&format!("ERR\t{}\t{}\n", c.name, sanitize(&err.to_string())));
            }
        }
    }
    let _ = io::stdout().write_all(out.as_bytes());
}

fn format_local_summary(r: &ResolvedLocalLibraries) -> String {
    let mut out = String::new();
    out.push_str(&format!("manifest={}\n", r.root_manifest.display()));
    out.push_str(&format!("dir={}\n", r.root_dir.display()));
    out.push_str(&format!("roots={}\n", r.roots.len()));
    for rt in &r.roots {
        out.push_str(&format!("R\t{}\t{}\n", rt.path.display(), rt.provenance));
        for dup in &rt.duplicate_provenance {
            out.push_str(&format!("RD\t{dup}\n"));
        }
    }
    out.push_str(&format!("libs={}\n", r.libraries.len()));
    for lib in &r.libraries {
        let src = match &lib.source {
            light_cljs::local_resolver::LibrarySource::Manifest(p) => {
                format!("manifest:{}", p.display())
            }
            light_cljs::local_resolver::LibrarySource::SourceOnly => "source-only".to_owned(),
        };
        let sroots: Vec<String> = lib
            .source_roots
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        let via = format_local_via(&lib.via);
        out.push_str(&format!(
            "L\t{}\t{}\t{src}\t{}\t{via}\n",
            lib.owner,
            lib.dir.display(),
            sroots.join(",")
        ));
        for dup in &lib.duplicate_via {
            out.push_str(&format!("LD\t{}\n", format_local_via(dup)));
        }
    }
    out
}

fn format_local_via(via: &[light_cljs::local_resolver::DependencyStep]) -> String {
    let mut out = String::from("project");
    for s in via {
        out.push_str(" -> ");
        out.push_str(&s.library.to_string());
    }
    out
}

fn run_local(stdin: &str) {
    let mut out = String::new();
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        if parts[0] == "CASE" && parts.len() >= 3 {
            let name = parts[1];
            match resolve_manifest(Path::new(parts[2])) {
                Ok(res) => {
                    let s = format_local_summary(&res);
                    out.push_str(&format!("OK\t{name}\t{}\t{}\n", sha_hex(&s), encode_hex(&s)));
                }
                Err(err) => {
                    out.push_str(&format!("ERR\t{name}\t{}\n", sanitize(&err.to_string())));
                }
            }
        }
    }
    let _ = io::stdout().write_all(out.as_bytes());
}

fn normalize_deps_root(raw: Option<&str>) -> String {
    let Some(r) = raw else {
        return String::new();
    };
    let mut parts = Vec::new();
    for seg in r.split(['/', '\\']) {
        if !seg.is_empty() && seg != "." {
            parts.push(seg);
        }
    }
    parts.join("/")
}

fn coord_key_str(c: &ResolvedCoordinate) -> String {
    match c {
        ResolvedCoordinate::Local(p) => {
            let s = p.display().to_string();
            format!("L:{}:{s}", s.len())
        }
        ResolvedCoordinate::Git(g) => {
            let dr = normalize_deps_root(g.deps_root.as_deref());
            format!(
                "G:{}:{}:{}:{}:{}:{}",
                g.url.len(),
                g.url,
                g.sha.len(),
                g.sha,
                dr.len(),
                dr
            )
        }
        ResolvedCoordinate::Maven(m) => format!("M:{}:{}", m.version.len(), m.version),
    }
}

fn parse_coord_spec(spec: &str) -> ResolvedCoordinate {
    let parts: Vec<&str> = spec.split(':').collect();
    match parts[0] {
        "L" if parts.len() >= 2 => ResolvedCoordinate::Local(PathBuf::from(decode_hex(parts[1]))),
        "M" if parts.len() >= 2 => ResolvedCoordinate::Maven(MavenCoordinate {
            version: decode_hex(parts[1]),
        }),
        "G" if parts.len() >= 5 => ResolvedCoordinate::Git(GitCoordinate {
            url: decode_hex(parts[1]),
            sha: parts[2].to_owned(),
            tag: (parts[3] != "-").then(|| decode_hex(parts[3])),
            deps_root: (parts[4] != "-").then(|| decode_hex(parts[4])),
        }),
        _ => ResolvedCoordinate::Maven(MavenCoordinate {
            version: "0".to_owned(),
        }),
    }
}

fn parse_excl_csv(csv: &str) -> Vec<LibraryName> {
    if csv.is_empty() || csv == "-" {
        return Vec::new();
    }
    csv.split(',').filter_map(LibraryName::parse).collect()
}

struct MapProvider {
    nodes: BTreeMap<String, CoordinateMetadata>,
}

impl MetadataProvider for MapProvider {
    type Error = String;
    fn load(
        &mut self,
        library: &LibraryName,
        coordinate: &ResolvedCoordinate,
    ) -> Result<CoordinateMetadata, Self::Error> {
        let key = format!("{library}|{}", coord_key_str(coordinate));
        Ok(self.nodes.get(&key).cloned().unwrap_or_default())
    }
}

struct GraphCase {
    name: String,
    project_dir: Option<PathBuf>,
    roots: Vec<DependencyEdge>,
    overrides: BTreeMap<LibraryName, OverridePin>,
    nodes: BTreeMap<String, CoordinateMetadata>,
}

fn parse_graph_cases(stdin: &str) -> Vec<GraphCase> {
    let mut cases = Vec::new();
    let mut cur: Option<GraphCase> = None;
    let mut cur_node: Option<String> = None;
    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        match parts[0] {
            "CASE" if parts.len() >= 3 => {
                cur = Some(GraphCase {
                    name: parts[1].to_owned(),
                    project_dir: (parts[2] != "-").then(|| PathBuf::from(decode_hex(parts[2]))),
                    roots: Vec::new(),
                    overrides: BTreeMap::new(),
                    nodes: BTreeMap::new(),
                });
                cur_node = None;
            }
            "ROOT" if parts.len() >= 4 => {
                if let (Some(c), Some(lib)) = (cur.as_mut(), LibraryName::parse(parts[1])) {
                    c.roots.push(DependencyEdge {
                        library: lib,
                        coordinate: parse_coord_spec(parts[2]),
                        exclusions: parse_excl_csv(parts[3]),
                        declared_at: None,
                    });
                }
            }
            "OVERRIDE" if parts.len() >= 4 => {
                if let (Some(c), Some(lib)) = (cur.as_mut(), LibraryName::parse(parts[1])) {
                    c.overrides.insert(
                        lib,
                        OverridePin {
                            coordinate: parse_coord_spec(parts[2]),
                            exclusions: parse_excl_csv(parts[3]),
                            declared_at: None,
                        },
                    );
                }
            }
            "NODE" if parts.len() >= 3 => {
                if let Some(c) = cur.as_mut() {
                    let coord = parse_coord_spec(parts[2]);
                    let key = format!("{}|{}", parts[1], coord_key_str(&coord));
                    c.nodes
                        .entry(key.clone())
                        .or_insert_with(CoordinateMetadata::default);
                    cur_node = Some(key);
                }
            }
            "EDGE" if parts.len() >= 4 => {
                if let (Some(c), Some(key), Some(lib)) =
                    (cur.as_mut(), cur_node.as_ref(), LibraryName::parse(parts[1]))
                {
                    c.nodes
                        .entry(key.clone())
                        .or_default()
                        .dependencies
                        .push(DependencyEdge {
                            library: lib,
                            coordinate: parse_coord_spec(parts[2]),
                            exclusions: parse_excl_csv(parts[3]),
                            declared_at: None,
                        });
                }
            }
            "SKIP" if parts.len() >= 4 => {
                if let (Some(c), Some(key), Some(lib)) =
                    (cur.as_mut(), cur_node.as_ref(), LibraryName::parse(parts[1]))
                {
                    c.nodes
                        .entry(key.clone())
                        .or_default()
                        .skipped_platform
                        .push(SkippedPlatformEdge {
                            library: lib,
                            version: (parts[2] != "-").then(|| decode_hex(parts[2])),
                            scope: (parts[3] != "-").then(|| parts[3].to_owned()),
                        });
                }
            }
            "END" => {
                if let Some(c) = cur.take() {
                    cases.push(c);
                }
                cur_node = None;
            }
            _ => {}
        }
    }
    cases
}

fn run_graph(stdin: &str) {
    let cases = parse_graph_cases(stdin);
    let mut out = String::new();
    for c in cases {
        let mut provider = MapProvider { nodes: c.nodes };
        let spec = RootSpec {
            project_dir: c.project_dir,
            dependencies: c.roots,
            overrides: c.overrides,
        };
        match resolve_graph(&spec, &mut provider) {
            Ok(graph) => {
                let rep = DepsInspectionReport {
                    config: None,
                    resolved: Some(ResolvedDependencies {
                        root_manifest: PathBuf::from("deps.edn"),
                        root_dir: PathBuf::from("."),
                        active_aliases: Vec::new(),
                        graph,
                        source_roots: Vec::new(),
                        source_root_entries: Vec::new(),
                        library_notes: BTreeMap::new(),
                        absent_default_dirs: Vec::new(),
                        declared_path_targets: Vec::new(),
                    }),
                    source_roots: Vec::new(),
                    inactive_hint: None,
                };
                let rendered = rep.render();
                out.push_str(&format!(
                    "OK\t{}\t{}\t{}\n",
                    c.name,
                    sha_hex(&rendered),
                    encode_hex(&rendered)
                ));
            }
            Err(err) => {
                out.push_str(&format!("ERR\t{}\t{}\n", c.name, sanitize(&err.to_string())));
            }
        }
    }
    let _ = io::stdout().write_all(out.as_bytes());
}

fn run_activation(stdin: &str) {
    let mut out = String::new();
    let mut has_cur = false;
    let mut name = String::new();
    let mut cfg_enabled = false;
    let mut cfg_aliases: Vec<String> = Vec::new();
    let mut base_dir = PathBuf::from(".");
    let mut flag_args: Vec<String> = Vec::new();
    let mut proots: Vec<(PathBuf, SourceRootOrigin)> = Vec::new();
    let mut rroots: Vec<SourceRootEntry> = Vec::new();

    for raw in stdin.lines() {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        match parts[0] {
            "CASE" if parts.len() >= 5 => {
                has_cur = true;
                name = parts[1].to_owned();
                cfg_enabled = parts[2] == "1";
                cfg_aliases = if parts[3].is_empty() || parts[3] == "-" {
                    Vec::new()
                } else {
                    parts[3].split(',').map(str::to_owned).collect()
                };
                base_dir = PathBuf::from(parts[4]);
                flag_args.clear();
                proots.clear();
                rroots.clear();
            }
            "FLAG" if parts.len() >= 2 && has_cur => {
                flag_args.push(parts[1].to_owned());
            }
            "PROOT" if parts.len() >= 3 && has_cur => {
                proots.push((
                    PathBuf::from(parts[1]),
                    SourceRootOrigin::ConfigFile {
                        path: PathBuf::from("light-cljs.edn"),
                        build: Some(parts[2].to_owned()),
                    },
                ));
            }
            "RROOT" if parts.len() >= 3 && has_cur => {
                rroots.push(SourceRootEntry::new(
                    PathBuf::from(parts[1]),
                    SourceRootOrigin::ProjectManifest {
                        manifest: PathBuf::from("deps.edn"),
                        declared_path: parts[2].to_owned(),
                        defaulted: false,
                        alias: None,
                    },
                ));
            }
            "END" if has_cur => {
                let mut df = DepsFlag::unset();
                let mut iter = flag_args.iter().map(OsString::from);
                let mut err_opt: Option<String> = None;
                while let Some(arg) = iter.next() {
                    let s = arg.to_string_lossy().into_owned();
                    if let Err(e) = df.accept(&s, &mut iter) {
                        err_opt = Some(e);
                        break;
                    }
                }
                if let Some(err) = err_opt {
                    out.push_str(&format!("ERR\t{name}\t{}\n", sanitize(&err)));
                } else {
                    let cfg = DepsConfig {
                        enabled: cfg_enabled,
                        aliases: cfg_aliases.clone(),
                    };
                    let act = select_activation(&cfg, &df, &base_dir);
                    let act_s = match &act {
                        Activation::Off => "OFF".to_owned(),
                        Activation::Manifest { manifest, aliases } => {
                            format!("ON:{}:{}", manifest.display(), aliases.join(","))
                        }
                    };
                    let merged = merge_source_roots_with_origins(proots.clone(), rroots.clone());
                    let mparts: Vec<String> = merged
                        .iter()
                        .map(|e| {
                            let extras: Vec<String> =
                                e.also_from.iter().map(ToString::to_string).collect();
                            format!(
                                "{}<-{}({})",
                                e.path.display(),
                                e.origin,
                                extras.join(";")
                            )
                        })
                        .collect();
                    out.push_str(&format!("OK\t{name}\t{act_s}|{}\n", mparts.join("||")));
                }
                has_cur = false;
            }
            _ => {}
        }
    }
    let _ = io::stdout().write_all(out.as_bytes());
}

fn run_bench(stdin: &str) {
    let cases = parse_manifest_cases(stdin);
    let iters = 50usize;
    let mut checksum = 0usize;
    for round in 0..(iters + 1) {
        let mut cs = 0usize;
        for c in &cases {
            match LibraryManifest::from_source_with_aliases(Path::new(&c.path), &c.source, &c.aliases)
            {
                Ok(m) => cs += m.deps().len() + m.paths().len() + m.override_deps().len(),
                Err(err) => cs += err.message.len(),
            }
        }
        if round >= 1 {
            checksum = cs;
        }
    }
    let t0 = Instant::now();
    for _ in 0..iters {
        let mut cs = 0usize;
        for c in &cases {
            match LibraryManifest::from_source_with_aliases(Path::new(&c.path), &c.source, &c.aliases)
            {
                Ok(m) => cs += m.deps().len() + m.paths().len() + m.override_deps().len(),
                Err(err) => cs += err.message.len(),
            }
        }
        checksum = cs;
    }
    let elapsed_ns = t0.elapsed().as_nanos();
    let whole_ms = elapsed_ns / 1_000_000;
    let frac_ms = (elapsed_ns % 1_000_000) / 1_000;
    println!(
        "BENCH\tcases={}\titers={iters}\ttotal_ms={whole_ms}.{frac_ms:03}\tchecksum={checksum}",
        cases.len()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("");
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin).unwrap();
    match mode {
        "manifest" => run_manifest(&stdin),
        "local" => run_local(&stdin),
        "graph" => run_graph(&stdin),
        "activation" => run_activation(&stdin),
        "bench" => run_bench(&stdin),
        _ => {
            eprintln!("usage: blood_stage6d_oracle <manifest|local|graph|activation|bench>");
            std::process::exit(2);
        }
    }
}
