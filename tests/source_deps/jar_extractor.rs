//! Integration tests for immutable JAR source/resource extraction, JVM code
//! exclusion, source-free artifacts, security hardening (path traversal,
//! symlinks, special files, oversized entries/zip bombs, duplicate/colliding
//! paths, corrupt archives), concurrent writers, warm cache hits, and compiler
//! + CLI integration via `source_deps`.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Barrier},
    thread,
};

use light_cljs::{
    MacroHost, canonical_path, compile_namespace, compile_namespace_with_macros,
    evaluator::{Evaluator, EvaluatorOptions},
    jar_extractor::{ExtractCacheStatus, ExtractLimits, JarExtractErrorKind, JarExtractor},
    library_manifest::LibraryName,
    maven_resolver::MavenResolver,
    source_deps::{ResolveOptions, resolve_manifest_with_options},
};

use crate::temp_dir::TempDir;

// ---------------------------------------------------------------------------
// Fixture ZIP / JAR builder helpers

#[derive(Clone)]
struct ZipSpec {
    name: String,
    payload: Vec<u8>,
    method: u16,
    flags: u16,
    version_made_by: u16,
    external_attrs: u32,
    override_crc: Option<u32>,
    override_uncomp_size: Option<u32>,
    raw_compressed: Option<Vec<u8>>,
    use_data_descriptor: bool,
}

impl ZipSpec {
    fn stored(name: &str, data: &[u8]) -> Self {
        Self {
            name: name.to_owned(),
            payload: data.to_vec(),
            method: 0,
            flags: 0,
            version_made_by: (3 << 8) | 20,
            external_attrs: 0o100644 << 16,
            override_crc: None,
            override_uncomp_size: None,
            raw_compressed: None,
            use_data_descriptor: false,
        }
    }

    fn deflated(name: &str, data: &[u8]) -> Self {
        Self {
            method: 8,
            ..Self::stored(name, data)
        }
    }

    fn deflated_with_data_descriptor(name: &str, data: &[u8]) -> Self {
        Self {
            method: 8,
            flags: 0x0008,
            use_data_descriptor: true,
            ..Self::stored(name, data)
        }
    }

    fn dir(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            payload: Vec::new(),
            method: 0,
            flags: 0,
            version_made_by: (3 << 8) | 20,
            external_attrs: 0o040755 << 16,
            override_crc: None,
            override_uncomp_size: None,
            raw_compressed: None,
            use_data_descriptor: false,
        }
    }

    fn unix_symlink(name: &str, target: &str) -> Self {
        Self {
            name: name.to_owned(),
            payload: target.as_bytes().to_vec(),
            method: 0,
            flags: 0,
            version_made_by: (3 << 8) | 20,
            external_attrs: 0o120777 << 16,
            override_crc: None,
            override_uncomp_size: None,
            raw_compressed: None,
            use_data_descriptor: false,
        }
    }
}

fn crc32_of(data: &[u8]) -> u32 {
    let mut hasher = crc32fast::Hasher::new();
    hasher.update(data);
    hasher.finalize()
}

fn build_jar(specs: &[ZipSpec]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for spec in specs {
        let local_offset = out.len() as u32;
        let name_bytes = spec.name.as_bytes();
        let crc = spec.override_crc.unwrap_or_else(|| crc32_of(&spec.payload));
        let uncomp_size = spec
            .override_uncomp_size
            .unwrap_or(spec.payload.len() as u32);
        let compressed = if let Some(raw) = &spec.raw_compressed {
            raw.clone()
        } else if spec.method == 8 {
            miniz_oxide::deflate::compress_to_vec(&spec.payload, 6)
        } else {
            spec.payload.clone()
        };
        let comp_size = compressed.len() as u32;
        let flags = if spec.use_data_descriptor {
            spec.flags | 0x0008
        } else {
            spec.flags
        };

        // Local file header
        out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&flags.to_le_bytes());
        out.extend_from_slice(&spec.method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        if spec.use_data_descriptor {
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
        } else {
            out.extend_from_slice(&crc.to_le_bytes());
            out.extend_from_slice(&comp_size.to_le_bytes());
            out.extend_from_slice(&uncomp_size.to_le_bytes());
        }
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&compressed);

        if spec.use_data_descriptor {
            // Optional data descriptor signature + crc + comp + uncomp
            out.extend_from_slice(&[0x50, 0x4b, 0x07, 0x08]);
            out.extend_from_slice(&crc.to_le_bytes());
            out.extend_from_slice(&comp_size.to_le_bytes());
            out.extend_from_slice(&uncomp_size.to_le_bytes());
        }

        // Central directory header
        central.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        central.extend_from_slice(&spec.version_made_by.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&flags.to_le_bytes());
        central.extend_from_slice(&spec.method.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&comp_size.to_le_bytes());
        central.extend_from_slice(&uncomp_size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&spec.external_attrs.to_le_bytes());
        central.extend_from_slice(&local_offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    let count = specs.len() as u16;
    out.extend_from_slice(&central);

    // EOCD
    out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn build_zip64_jar(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for (name, data) in entries {
        let local_offset = out.len() as u64;
        let name_bytes = name.as_bytes();
        let compressed = miniz_oxide::deflate::compress_to_vec(data, 6);
        let crc = crc32_of(data);
        let comp_size = compressed.len() as u64;
        let uncomp_size = data.len() as u64;

        let mut local_extra = Vec::new();
        local_extra.extend_from_slice(&0x0001u16.to_le_bytes());
        local_extra.extend_from_slice(&16u16.to_le_bytes());
        local_extra.extend_from_slice(&uncomp_size.to_le_bytes());
        local_extra.extend_from_slice(&comp_size.to_le_bytes());

        out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        out.extend_from_slice(&45u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&8u16.to_le_bytes()); // DEFLATE
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&u32::MAX.to_le_bytes());
        out.extend_from_slice(&u32::MAX.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&(local_extra.len() as u16).to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&local_extra);
        out.extend_from_slice(&compressed);

        let mut central_extra = Vec::new();
        central_extra.extend_from_slice(&0x0001u16.to_le_bytes());
        central_extra.extend_from_slice(&24u16.to_le_bytes());
        central_extra.extend_from_slice(&uncomp_size.to_le_bytes());
        central_extra.extend_from_slice(&comp_size.to_le_bytes());
        central_extra.extend_from_slice(&local_offset.to_le_bytes());

        central.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        central.extend_from_slice(&((3u16 << 8) | 45).to_le_bytes());
        central.extend_from_slice(&45u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&8u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&u32::MAX.to_le_bytes());
        central.extend_from_slice(&u32::MAX.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&(central_extra.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&(0o100644u32 << 16).to_le_bytes());
        central.extend_from_slice(&u32::MAX.to_le_bytes());
        central.extend_from_slice(name_bytes);
        central.extend_from_slice(&central_extra);
    }

    let cd_offset = out.len() as u64;
    let cd_size = central.len() as u64;
    let count = entries.len() as u64;
    out.extend_from_slice(&central);

    let zip64_eocd_offset = out.len() as u64;
    out.extend_from_slice(&[0x50, 0x4b, 0x06, 0x06]);
    out.extend_from_slice(&44u64.to_le_bytes());
    out.extend_from_slice(&45u16.to_le_bytes());
    out.extend_from_slice(&45u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());

    out.extend_from_slice(&[0x50, 0x4b, 0x06, 0x07]);
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&zip64_eocd_offset.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());

    out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&u16::MAX.to_le_bytes());
    out.extend_from_slice(&u16::MAX.to_le_bytes());
    out.extend_from_slice(&u32::MAX.to_le_bytes());
    out.extend_from_slice(&u32::MAX.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn build_pom(group: &str, artifact: &str, version: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <project xmlns=\"http://maven.apache.org/POM/4.0.0\">\n\
           <modelVersion>4.0.0</modelVersion>\n\
           <groupId>{group}</groupId>\n\
           <artifactId>{artifact}</artifactId>\n\
           <version>{version}</version>\n\
         </project>\n"
    )
    .into_bytes()
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::write(path, bytes).expect("write fixture file");
}

fn install_m2_artifact(m2_dir: &Path, group: &str, artifact: &str, version: &str, jar: &[u8]) {
    let dir = m2_dir
        .join(group.replace('.', "/"))
        .join(artifact)
        .join(version);
    write_bytes(
        &dir.join(format!("{artifact}-{version}.pom")),
        &build_pom(group, artifact, version),
    );
    write_bytes(&dir.join(format!("{artifact}-{version}.jar")), jar);
}

fn list_extracted_entries(cache_dir: &Path) -> Vec<String> {
    let extracted = cache_dir.join("v1").join("extracted");
    let Ok(rd) = fs::read_dir(&extracted) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn list_temp_entries(cache_dir: &Path) -> Vec<String> {
    list_extracted_entries(cache_dir)
        .into_iter()
        .filter(|name| name.starts_with(".tmp-"))
        .collect()
}

fn collect_relative_files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        let mut entries: Vec<_> = fs::read_dir(dir).unwrap().flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            let meta = fs::symlink_metadata(&path).unwrap();
            if meta.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                out.push(rel);
            }
        }
    }
    walk(root, root, &mut out);
    out.sort();
    out
}

// ---------------------------------------------------------------------------
// 1. Supported sources & resources materialized; JVM code & metadata excluded

#[test]
fn materializes_supported_sources_and_resources_and_excludes_jvm_code() {
    let dir = TempDir::new("jar-extract-supported");
    let cache_dir = dir.join("cache");
    let jar_path = dir.join("widgets-1.0.0.jar");

    let large_resource = "line-of-text-0123456789abcdef\n".repeat(3500);
    assert!(large_resource.len() > 96 * 1024);

    let jar_bytes = build_jar(&[
        ZipSpec::dir("META-INF/"),
        ZipSpec::stored("META-INF/MANIFEST.MF", b"Manifest-Version: 1.0\n"),
        ZipSpec::stored("META-INF/LICENSE.txt", b"EPL-1.0"),
        ZipSpec::stored("META-INF/maven/vendor/widgets/pom.xml", b"<project/>"),
        ZipSpec::stored("WEB-INF/web.edn", b"{:excluded true}"),
        ZipSpec::dir("vendor/"),
        ZipSpec::stored(
            "vendor/widgets.lcljs",
            b"(ns vendor.widgets) (def v :lcljs)",
        ),
        ZipSpec::deflated(
            "vendor/widgets.cljs",
            b"(ns vendor.widgets) (def v :cljs)\n",
        ),
        ZipSpec::deflated_with_data_descriptor(
            "vendor/widgets.cljc",
            b"(ns vendor.widgets) (defmacro m [] 42)\n",
        ),
        ZipSpec::deflated("vendor/schema.edn", b"{:version 1}\n"),
        ZipSpec::stored("vendor/greeting.txt", b"hello from jar"),
        ZipSpec::deflated("vendor/empty.txt", b""),
        ZipSpec::deflated("vendor/large.txt", large_resource.as_bytes()),
        ZipSpec::deflated("vendor/config.json", b"{\"ok\":true}"),
        ZipSpec::stored("vendor/styles.css", b"body { color: black; }"),
        // Excluded JVM code & binaries
        ZipSpec::stored(
            "vendor/widgets.clj",
            b"(ns vendor.widgets) (def jvm-only true)",
        ),
        ZipSpec::stored("vendor/Widgets.class", b"\xCA\xFE\xBA\xBE\x00\x00\x00\x34"),
        ZipSpec::stored("vendor/Widgets$Inner.class", b"\xCA\xFE\xBA\xBE"),
        ZipSpec::stored("vendor/Widgets.java", b"class Widgets {}"),
        ZipSpec::stored("vendor/version.properties", b"version=1.0.0\n"),
        ZipSpec::stored("vendor/beans.xml", b"<beans/>"),
        ZipSpec::stored("vendor/closure.js", b"goog.provide('vendor.closure');"),
        ZipSpec::stored("vendor/libnative.so", b"\x7fELF"),
        ZipSpec::stored("vendor/nested.jar", b"PK\x05\x06"),
        ZipSpec::stored("LICENSE", b"MIT"),
    ]);
    write_bytes(&jar_path, &jar_bytes);

    let extractor = JarExtractor::new(&cache_dir);
    let extracted = extractor.extract_jar(&jar_path).unwrap();
    assert_eq!(extracted.cache_status, ExtractCacheStatus::Extracted);
    assert_eq!(extracted.file_count, 9);
    let root = extracted.root.as_ref().expect("extracted source root");

    let files = collect_relative_files(root);
    assert_eq!(
        files,
        vec![
            "vendor/config.json",
            "vendor/empty.txt",
            "vendor/greeting.txt",
            "vendor/large.txt",
            "vendor/schema.edn",
            "vendor/styles.css",
            "vendor/widgets.cljc",
            "vendor/widgets.cljs",
            "vendor/widgets.lcljs",
        ]
    );
    assert_eq!(
        fs::read_to_string(root.join("vendor/empty.txt")).unwrap(),
        ""
    );
    assert_eq!(
        fs::read_to_string(root.join("vendor/large.txt")).unwrap(),
        large_resource
    );
    assert_eq!(
        fs::read_to_string(root.join("vendor/widgets.cljc")).unwrap(),
        "(ns vendor.widgets) (defmacro m [] 42)\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("vendor/greeting.txt")).unwrap(),
        "hello from jar"
    );
    assert!(!root.join("META-INF").exists());
    assert!(!root.join("WEB-INF").exists());
    assert!(!root.join("vendor/widgets.clj").exists());
    assert!(!root.join("vendor/Widgets.class").exists());
    assert!(list_temp_entries(&cache_dir).is_empty());

    // ZIP64 archive with DEFLATED entries also extracts cleanly.
    let z64_jar = dir.join("zip64-1.0.0.jar");
    write_bytes(
        &z64_jar,
        &build_zip64_jar(&[
            ("z64/core.cljs", b"(ns z64.core) (def answer 64)\n"),
            ("z64/Ignored.class", b"\xCA\xFE\xBA\xBE"),
        ]),
    );
    let z64_extracted = extractor.extract_jar(&z64_jar).unwrap();
    assert_eq!(z64_extracted.file_count, 1);
    let z64_root = z64_extracted.root.expect("zip64 root");
    assert_eq!(collect_relative_files(&z64_root), vec!["z64/core.cljs"]);
    assert_eq!(
        fs::read_to_string(z64_root.join("z64/core.cljs")).unwrap(),
        "(ns z64.core) (def answer 64)\n"
    );
}

#[test]
fn accepts_empty_deflated_root_and_subdirectory_entries() {
    let dir = TempDir::new("jar-extract-deflated-root-dir");
    let cache_dir = dir.join("cache");
    let extractor = JarExtractor::new(&cache_dir);

    assert_eq!(
        miniz_oxide::deflate::compress_to_vec(b"", 6).len(),
        2,
        "empty DEFLATE stream should be 2 bytes"
    );

    let jar_path = dir.join("deflated-root-1.0.0.jar");
    let jar_bytes = build_jar(&[
        ZipSpec {
            method: 8,
            ..ZipSpec::dir("./")
        },
        ZipSpec {
            method: 8,
            ..ZipSpec::dir("vendor/")
        },
        ZipSpec::deflated("./vendor/core.cljs", b"(ns vendor.core) (def ok true)\n"),
    ]);
    write_bytes(&jar_path, &jar_bytes);

    let extracted = extractor.extract_jar(&jar_path).unwrap();
    assert_eq!(extracted.cache_status, ExtractCacheStatus::Extracted);
    assert_eq!(extracted.file_count, 1);
    let root = extracted.root.as_ref().expect("extracted source root");
    assert_eq!(collect_relative_files(root), vec!["vendor/core.cljs"]);
    assert_eq!(
        fs::read_to_string(root.join("vendor/core.cljs")).unwrap(),
        "(ns vendor.core) (def ok true)\n"
    );

    // Source-free JAR containing only an empty deflated `./` directory also succeeds.
    let root_only_jar = dir.join("deflated-root-only-1.0.0.jar");
    write_bytes(
        &root_only_jar,
        &build_jar(&[ZipSpec {
            method: 8,
            ..ZipSpec::dir("./")
        }]),
    );
    let root_only = extractor.extract_jar(&root_only_jar).unwrap();
    assert_eq!(root_only.root, None);
    assert_eq!(root_only.file_count, 0);
}

// ---------------------------------------------------------------------------
// 2. Source-free artifacts produce no empty root (direct & via source_deps)

#[test]
fn handles_source_free_artifacts_without_adding_empty_roots() {
    let dir = TempDir::new("jar-extract-source-free");
    let cache_dir = dir.join("cache");
    let extractor = JarExtractor::new(&cache_dir);

    // (a) Empty valid ZIP archive
    let empty_jar = dir.join("empty-1.0.0.jar");
    write_bytes(&empty_jar, &build_jar(&[]));
    let empty_res = extractor.extract_jar(&empty_jar).unwrap();
    assert_eq!(empty_res.root, None);
    assert_eq!(empty_res.file_count, 0);
    assert_eq!(empty_res.extracted_bytes, 0);
    assert_eq!(empty_res.cache_status, ExtractCacheStatus::Extracted);
    let empty_entry_dir = extractor.extraction_dir_for(&empty_res.jar_sha256, empty_res.jar_size);
    assert!(empty_entry_dir.join(".light-cljs-jar-extract").is_file());
    assert!(!empty_entry_dir.join("root").exists());

    // Warm hit on source-free archive does not re-open the JAR.
    fs::remove_file(&empty_jar).unwrap();
    let empty_warm = extractor
        .extract_jar_with_digest(&empty_jar, empty_res.jar_size, &empty_res.jar_sha256)
        .unwrap();
    assert_eq!(empty_warm.root, None);
    assert_eq!(empty_warm.cache_status, ExtractCacheStatus::Hit);

    // (b) Pure JVM JAR (.class, .clj, .java, .properties, META-INF)
    let jvm_jar = dir.join("jvm-only-1.0.0.jar");
    let jvm_jar_bytes = build_jar(&[
        ZipSpec::dir("META-INF/"),
        ZipSpec::stored("META-INF/MANIFEST.MF", b"Manifest-Version: 1.0\n"),
        ZipSpec::stored("META-INF/LICENSE.txt", b"Apache-2.0"),
        ZipSpec::dir("org/example/"),
        ZipSpec::stored("org/example/App.class", b"\xCA\xFE\xBA\xBE"),
        ZipSpec::deflated("org/example/core.clj", b"(ns org.example.core)"),
        ZipSpec::stored("org/example/App.java", b"class App {}"),
        ZipSpec::stored("org/example/version.properties", b"v=1.0.0"),
    ]);
    write_bytes(&jvm_jar, &jvm_jar_bytes);
    let jvm_res = extractor.extract_jar(&jvm_jar).unwrap();
    assert_eq!(jvm_res.root, None);
    assert_eq!(jvm_res.file_count, 0);
    assert_eq!(jvm_res.extracted_bytes, 0);
    assert_eq!(jvm_res.cache_status, ExtractCacheStatus::Extracted);
    let jvm_entry_dir = extractor.extraction_dir_for(&jvm_res.jar_sha256, jvm_res.jar_size);
    assert!(!jvm_entry_dir.join("root").exists());

    // (c) Through source_deps: source-free Maven dependency adds no empty root,
    //     while a resource-only Maven dependency exposes its root.
    let m2_dir = dir.join("m2");
    install_m2_artifact(&m2_dir, "org.example", "jvm-only", "1.0.0", &jvm_jar_bytes);
    let resource_only_jar = build_jar(&[ZipSpec::deflated("res/data.edn", b"{:k 1}")]);
    install_m2_artifact(
        &m2_dir,
        "org.example",
        "res-only",
        "1.0.0",
        &resource_only_jar,
    );

    let app_dir = dir.join("app");
    write_bytes(&app_dir.join("src/app/main.cljs"), b"(ns app.main)\n");
    write_bytes(
        &app_dir.join("deps.edn"),
        b"{:paths [\"src\"]\n :deps {org.example/jvm-only {:mvn/version \"1.0.0\"}}}\n",
    );
    let options = ResolveOptions::new().with_maven_resolver(
        MavenResolver::new(dir.join("maven-cache"))
            .with_m2_repo(&m2_dir)
            .with_repositories(vec![]),
    );
    let resolved = resolve_manifest_with_options(&app_dir.join("deps.edn"), &options).unwrap();
    assert_eq!(
        resolved.source_roots(),
        &[canonical_path::canonicalize(app_dir.join("src")).unwrap()]
    );

    // Adding the resource-only Maven JAR adds exactly one extracted root.
    write_bytes(
        &app_dir.join("deps.edn"),
        b"{:paths [\"src\"]\n :deps {org.example/jvm-only {:mvn/version \"1.0.0\"}\n        org.example/res-only {:mvn/version \"1.0.0\"}}}\n",
    );
    let resolved_with_res =
        resolve_manifest_with_options(&app_dir.join("deps.edn"), &options).unwrap();
    assert_eq!(resolved_with_res.source_roots().len(), 2);
    assert!(
        resolved_with_res.source_roots()[1]
            .join("res/data.edn")
            .is_file()
    );
}

// ---------------------------------------------------------------------------
// 3. Warm reads avoid repeated extraction and recover from corrupt cache

#[test]
fn warm_reads_skip_repeated_extraction_and_recover_from_corrupt_cache() {
    let dir = TempDir::new("jar-extract-warm");
    let cache_dir = dir.join("cache");
    let jar_path = dir.join("warm-1.0.0.jar");
    let jar_bytes = build_jar(&[
        ZipSpec::deflated("warm/a.cljs", b"(ns warm.a) (def x 1)\n"),
        ZipSpec::stored("warm/b.txt", b"payload-b"),
    ]);
    write_bytes(&jar_path, &jar_bytes);

    let extractor = JarExtractor::new(&cache_dir);
    let first = extractor.extract_jar(&jar_path).unwrap();
    assert_eq!(first.cache_status, ExtractCacheStatus::Extracted);
    let root = first.root.clone().unwrap();
    let file_a = root.join("warm/a.cljs");
    let meta_before = fs::metadata(&file_a).unwrap();

    // Warm read via extract_jar returns Hit without rewriting files.
    let second = extractor.extract_jar(&jar_path).unwrap();
    assert_eq!(second.cache_status, ExtractCacheStatus::Hit);
    assert_eq!(second.root, first.root);
    let meta_after = fs::metadata(&file_a).unwrap();
    assert_eq!(meta_before.modified().ok(), meta_after.modified().ok());
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(meta_before.ino(), meta_after.ino());
    }

    // Warm read via extract_jar_with_digest succeeds even if the source JAR is
    // gone, proving zero JAR I/O or extraction occurred.
    let missing_jar = dir.join("deleted.jar");
    let third = extractor
        .extract_jar_with_digest(&missing_jar, first.jar_size, &first.jar_sha256)
        .unwrap();
    assert_eq!(third.cache_status, ExtractCacheStatus::Hit);
    assert_eq!(third.root, first.root);

    // Stricter caller limits are still enforced on warm cache hits.
    let strict_entry = JarExtractor::new(&cache_dir).with_limits(ExtractLimits {
        max_entry_count: 100,
        max_entry_bytes: 5,
        max_total_bytes: 1000,
    });
    assert!(matches!(
        strict_entry
            .extract_jar_with_digest(&missing_jar, first.jar_size, &first.jar_sha256)
            .unwrap_err()
            .kind(),
        JarExtractErrorKind::EntryTooLarge { .. }
    ));

    let strict_total = JarExtractor::new(&cache_dir).with_limits(ExtractLimits {
        max_entry_count: 100,
        max_entry_bytes: 1000,
        max_total_bytes: 10,
    });
    assert!(matches!(
        strict_total
            .extract_jar_with_digest(&missing_jar, first.jar_size, &first.jar_sha256)
            .unwrap_err()
            .kind(),
        JarExtractErrorKind::TotalExtractedTooLarge { .. }
    ));

    let strict_count = JarExtractor::new(&cache_dir).with_limits(ExtractLimits {
        max_entry_count: 1,
        max_entry_bytes: 1000,
        max_total_bytes: 1000,
    });
    assert!(matches!(
        strict_count
            .extract_jar_with_digest(&missing_jar, first.jar_size, &first.jar_sha256)
            .unwrap_err()
            .kind(),
        JarExtractErrorKind::TooManyEntries { .. }
    ));

    // Corrupting the marker or removing `root/` triggers clean recovery.
    let entry_dir = extractor.extraction_dir_for(&first.jar_sha256, first.jar_size);
    fs::write(entry_dir.join(".light-cljs-jar-extract"), "corrupt\n").unwrap();
    let recovered = extractor.extract_jar(&jar_path).unwrap();
    assert_eq!(recovered.cache_status, ExtractCacheStatus::Extracted);
    assert_eq!(recovered.root, first.root);
    assert!(list_temp_entries(&cache_dir).is_empty());

    fs::remove_dir_all(entry_dir.join("root")).unwrap();
    let recovered_root = extractor.extract_jar(&jar_path).unwrap();
    assert_eq!(recovered_root.cache_status, ExtractCacheStatus::Extracted);
    assert!(recovered_root.root.unwrap().join("warm/a.cljs").is_file());
    assert!(list_temp_entries(&cache_dir).is_empty());
}

// ---------------------------------------------------------------------------
// 4. Path traversal rejection

#[test]
fn rejects_path_traversal_entries_without_writing_outside_or_publishing() {
    let dir = TempDir::new("jar-extract-traversal");
    let cache_dir = dir.join("cache");
    let extractor = JarExtractor::new(&cache_dir);

    let cases = [
        ("../escape.cljs", false),
        ("a/../../escape.cljs", false),
        ("a/b/../c.cljs", false),
        ("/etc/passwd", false),
        ("/abs/evil.cljs", false),
        ("C:/evil.cljs", false),
        ("c:evil.cljs", false),
        ("./C:escape.cljs", false),
        ("././C:escape.cljs", false),
        ("./C:/escape.cljs", false),
        ("a/C:escape.cljs", false),
        ("a/foo:bar.cljs", false),
        ("./C:/", true),
        ("./C:excluded.class", false),
        ("..\\evil.cljs", false),
        ("a\\b.cljs", false),
        ("a/\0b.cljs", false),
        ("a//b.cljs", false),
        (".", false),
        ("../excluded.class", false),
        ("../evil_dir/", true),
    ];

    for (idx, (bad_name, is_dir)) in cases.iter().enumerate() {
        let jar_path = dir.join(format!("traversal-{idx}.jar"));
        let entry = if *is_dir {
            ZipSpec::dir(bad_name)
        } else {
            ZipSpec::stored(bad_name, b"(ns evil)")
        };
        let bytes = build_jar(&[ZipSpec::stored("good/ok.cljs", b"(ns good.ok)"), entry]);
        write_bytes(&jar_path, &bytes);

        let err = extractor.extract_jar(&jar_path).unwrap_err();
        assert!(
            matches!(err.kind(), JarExtractErrorKind::PathTraversal { .. }),
            "case {bad_name:?}: expected PathTraversal, got {err:?}"
        );
    }

    assert!(!dir.join("escape.cljs").exists());
    assert!(list_extracted_entries(&cache_dir).is_empty());
}

// ---------------------------------------------------------------------------
// 5. Symlink and special file rejection

#[test]
fn rejects_symlink_and_special_file_entries() {
    let dir = TempDir::new("jar-extract-symlinks");
    let cache_dir = dir.join("cache");
    let extractor = JarExtractor::new(&cache_dir);

    let symlink_specs = [
        ZipSpec::unix_symlink("vendor/link.cljs", "/etc/passwd"),
        ZipSpec {
            version_made_by: (19 << 8) | 20, // macOS creator
            ..ZipSpec::unix_symlink("vendor/link.edn", "../outside.edn")
        },
        ZipSpec::unix_symlink("vendor/dir_link/", "/tmp"),
        ZipSpec {
            version_made_by: 20, // host OS = 0 (DOS), synthetic Unix symlink mode
            ..ZipSpec::unix_symlink("vendor/synthetic.cljs", "/etc/hosts")
        },
        ZipSpec::unix_symlink("vendor/excluded_link.class", "/etc/passwd"),
    ];

    for (idx, spec) in symlink_specs.into_iter().enumerate() {
        let jar_path = dir.join(format!("symlink-{idx}.jar"));
        write_bytes(&jar_path, &build_jar(&[spec]));
        let err = extractor.extract_jar(&jar_path).unwrap_err();
        assert!(
            matches!(err.kind(), JarExtractErrorKind::SymlinkEntry { .. }),
            "symlink case {idx}: got {err:?}"
        );
    }

    // Special Unix files (FIFO, char device)
    for (idx, mode) in [0o010644u32, 0o020600u32].into_iter().enumerate() {
        let jar_path = dir.join(format!("special-{idx}.jar"));
        let spec = ZipSpec {
            external_attrs: mode << 16,
            ..ZipSpec::stored("vendor/dev.txt", b"")
        };
        write_bytes(&jar_path, &build_jar(&[spec]));
        let err = extractor.extract_jar(&jar_path).unwrap_err();
        assert!(
            matches!(err.kind(), JarExtractErrorKind::SpecialFileEntry { .. }),
            "special file case {idx}: got {err:?}"
        );
    }

    assert!(list_extracted_entries(&cache_dir).is_empty());
}

// ---------------------------------------------------------------------------
// 6. Oversized entries, cumulative caps, entry count caps, and zip bombs

#[test]
fn rejects_oversized_entries_cumulative_limits_entry_counts_and_zip_bombs() {
    let dir = TempDir::new("jar-extract-limits");
    let cache_dir = dir.join("cache");
    let extractor = JarExtractor::new(&cache_dir).with_limits(ExtractLimits {
        max_entry_count: 5,
        max_entry_bytes: 1024,
        max_total_bytes: 1500,
    });

    // (a) Single declared entry exceeds max_entry_bytes
    let big_entry_jar = dir.join("big-entry.jar");
    write_bytes(
        &big_entry_jar,
        &build_jar(&[ZipSpec::deflated("big/a.cljs", &vec![b'a'; 2048])]),
    );
    assert!(matches!(
        extractor.extract_jar(&big_entry_jar).unwrap_err().kind(),
        JarExtractErrorKind::EntryTooLarge {
            limit_bytes: 1024,
            ..
        }
    ));

    // (b) Cumulative materialized bytes exceed max_total_bytes
    let big_total_jar = dir.join("big-total.jar");
    write_bytes(
        &big_total_jar,
        &build_jar(&[
            ZipSpec::deflated("big/a.cljs", &vec![b'a'; 900]),
            ZipSpec::deflated("big/b.cljs", &vec![b'b'; 900]),
        ]),
    );
    assert!(matches!(
        extractor.extract_jar(&big_total_jar).unwrap_err().kind(),
        JarExtractErrorKind::TotalExtractedTooLarge {
            limit_bytes: 1500,
            ..
        }
    ));

    // (c) Entry count exceeds max_entry_count
    let many_entries_jar = dir.join("many.jar");
    let specs: Vec<ZipSpec> = (0..6)
        .map(|i| ZipSpec::stored(&format!("m/f{i}.cljs"), b"(ns m)"))
        .collect();
    write_bytes(&many_entries_jar, &build_jar(&specs));
    assert!(matches!(
        extractor.extract_jar(&many_entries_jar).unwrap_err().kind(),
        JarExtractErrorKind::TooManyEntries {
            count: 6,
            limit: 5,
            ..
        }
    ));

    // (d) Deceptive DEFLATE zip bomb: claims uncomp_size=16, expands to 64 KiB
    let bomb_payload = vec![b'0'; 64 * 1024];
    let bomb_compressed = miniz_oxide::deflate::compress_to_vec(&bomb_payload, 9);
    assert!(bomb_compressed.len() < 512, "highly compressible payload");
    let bomb_jar = dir.join("zip-bomb.jar");
    write_bytes(
        &bomb_jar,
        &build_jar(&[ZipSpec {
            method: 8,
            override_uncomp_size: Some(16),
            override_crc: Some(crc32_of(&bomb_payload)),
            raw_compressed: Some(bomb_compressed.clone()),
            ..ZipSpec::stored("bomb/a.cljs", b"")
        }]),
    );
    assert!(matches!(
        extractor.extract_jar(&bomb_jar).unwrap_err().kind(),
        JarExtractErrorKind::EntryTooLarge {
            limit_bytes: 1024,
            ..
        }
    ));

    // (e) Lying DEFLATE header under max_entry_bytes still caught as CorruptArchive
    let generous_extractor =
        JarExtractor::new(dir.join("cache-generous")).with_limits(ExtractLimits {
            max_entry_count: 100,
            max_entry_bytes: 128 * 1024,
            max_total_bytes: 256 * 1024,
        });
    assert!(matches!(
        generous_extractor
            .extract_jar(&bomb_jar)
            .unwrap_err()
            .kind(),
        JarExtractErrorKind::CorruptArchive { .. }
    ));

    assert!(list_extracted_entries(&cache_dir).is_empty());

    // (f) Large excluded entry (.class > max_entry_bytes) does NOT fail extraction
    let big_excluded_jar = dir.join("big-excluded.jar");
    write_bytes(
        &big_excluded_jar,
        &build_jar(&[
            ZipSpec::deflated("vendor/Huge.class", &vec![0xAB; 4096]),
            ZipSpec::deflated("vendor/small.cljs", b"(ns vendor.small)\n"),
        ]),
    );
    let ok = extractor.extract_jar(&big_excluded_jar).unwrap();
    assert_eq!(ok.file_count, 1);
    assert!(ok.root.unwrap().join("vendor/small.cljs").is_file());
}

// ---------------------------------------------------------------------------
// 7. Duplicate paths, case collisions, and file/directory conflicts

#[test]
fn rejects_duplicate_paths_case_collisions_and_file_dir_conflicts() {
    let dir = TempDir::new("jar-extract-dups");
    let cache_dir = dir.join("cache");
    let extractor = JarExtractor::new(&cache_dir);

    let conflict_cases: Vec<(&str, Vec<ZipSpec>)> = vec![
        (
            "exact duplicate",
            vec![
                ZipSpec::stored("vendor/core.cljs", b"(ns vendor.core) 1"),
                ZipSpec::stored("vendor/core.cljs", b"(ns vendor.core) 2"),
            ],
        ),
        (
            "normalized ./ duplicate",
            vec![
                ZipSpec::stored("vendor/core.cljs", b"(ns vendor.core) 1"),
                ZipSpec::stored("./vendor/core.cljs", b"(ns vendor.core) 2"),
            ],
        ),
        (
            "case-insensitive collision",
            vec![
                ZipSpec::stored("vendor/Core.cljs", b"(ns vendor.core) 1"),
                ZipSpec::stored("vendor/core.cljs", b"(ns vendor.core) 2"),
            ],
        ),
        (
            "file then nested path",
            vec![
                ZipSpec::stored("vendor/core.cljs", b"(ns vendor.core)"),
                ZipSpec::stored("vendor/core.cljs/sub.cljs", b"(ns vendor.sub)"),
            ],
        ),
        (
            "nested path then file",
            vec![
                ZipSpec::stored("vendor/core.cljs/sub.cljs", b"(ns vendor.sub)"),
                ZipSpec::stored("vendor/core.cljs", b"(ns vendor.core)"),
            ],
        ),
        (
            "explicit dir then file",
            vec![
                ZipSpec::dir("vendor/core.cljs/"),
                ZipSpec::stored("vendor/core.cljs", b"(ns vendor.core)"),
            ],
        ),
        (
            "file then explicit dir",
            vec![
                ZipSpec::stored("vendor/core.cljs", b"(ns vendor.core)"),
                ZipSpec::dir("vendor/core.cljs/"),
            ],
        ),
    ];

    for (idx, (label, specs)) in conflict_cases.into_iter().enumerate() {
        let jar_path = dir.join(format!("dup-{idx}.jar"));
        write_bytes(&jar_path, &build_jar(&specs));
        let err = extractor.extract_jar(&jar_path).unwrap_err();
        assert!(
            matches!(err.kind(), JarExtractErrorKind::DuplicatePath { .. }),
            "{label}: expected DuplicatePath, got {err:?}"
        );
    }

    assert!(list_extracted_entries(&cache_dir).is_empty());

    // Duplicate directory entries and duplicate excluded META-INF entries are allowed.
    let benign_jar = dir.join("benign-dups.jar");
    write_bytes(
        &benign_jar,
        &build_jar(&[
            ZipSpec::dir("META-INF/"),
            ZipSpec::dir("META-INF/"),
            ZipSpec::stored("META-INF/MANIFEST.MF", b"Manifest-Version: 1.0\n"),
            ZipSpec::stored("META-INF/MANIFEST.MF", b"Manifest-Version: 1.0\n"),
            ZipSpec::dir("vendor/"),
            ZipSpec::dir("vendor/"),
            ZipSpec::stored("vendor/ok.cljs", b"(ns vendor.ok)\n"),
        ]),
    );
    let ok = extractor.extract_jar(&benign_jar).unwrap();
    assert_eq!(ok.file_count, 1);
    assert!(ok.root.unwrap().join("vendor/ok.cljs").is_file());
}

// ---------------------------------------------------------------------------
// 8. Corrupt archives, bad CRC, bad DEFLATE, encrypted, unsupported compression

#[test]
fn rejects_corrupt_truncated_bad_crc_encrypted_and_unsupported_method_archives() {
    let dir = TempDir::new("jar-extract-corrupt");
    let cache_dir = dir.join("cache");
    let extractor = JarExtractor::new(&cache_dir);

    // (a) Non-ZIP bytes
    let html_jar = dir.join("html.jar");
    write_bytes(&html_jar, b"<html><body>502 Bad Gateway</body></html>");
    assert!(matches!(
        extractor.extract_jar(&html_jar).unwrap_err().kind(),
        JarExtractErrorKind::CorruptArchive { .. }
    ));

    // (b) Truncated ZIP
    let valid_bytes = build_jar(&[ZipSpec::deflated("a/b.cljs", b"(ns a.b) (def x 1)")]);
    let truncated_jar = dir.join("truncated.jar");
    write_bytes(&truncated_jar, &valid_bytes[..valid_bytes.len() - 10]);
    assert!(matches!(
        extractor.extract_jar(&truncated_jar).unwrap_err().kind(),
        JarExtractErrorKind::CorruptArchive { .. }
    ));

    // (c) Bad CRC-32 on STORED entry
    let bad_crc_stored = dir.join("bad-crc-stored.jar");
    write_bytes(
        &bad_crc_stored,
        &build_jar(&[ZipSpec {
            override_crc: Some(0xdead_beef),
            ..ZipSpec::stored("a/b.cljs", b"(ns a.b)")
        }]),
    );
    assert!(matches!(
        extractor.extract_jar(&bad_crc_stored).unwrap_err().kind(),
        JarExtractErrorKind::CorruptArchive { .. }
    ));

    // (d) Bad CRC-32 on DEFLATED entry
    let bad_crc_deflated = dir.join("bad-crc-deflated.jar");
    write_bytes(
        &bad_crc_deflated,
        &build_jar(&[ZipSpec {
            override_crc: Some(0x1234_5678),
            ..ZipSpec::deflated("a/b.cljs", b"(ns a.b) (def y 2)")
        }]),
    );
    assert!(matches!(
        extractor.extract_jar(&bad_crc_deflated).unwrap_err().kind(),
        JarExtractErrorKind::CorruptArchive { .. }
    ));

    // (e) Corrupt DEFLATE bitstream
    let bad_deflate = dir.join("bad-deflate.jar");
    write_bytes(
        &bad_deflate,
        &build_jar(&[ZipSpec {
            method: 8,
            override_uncomp_size: Some(16),
            raw_compressed: Some(vec![0xff, 0xff, 0xff, 0xff, 0x00]),
            ..ZipSpec::stored("a/b.cljs", b"")
        }]),
    );
    assert!(matches!(
        extractor.extract_jar(&bad_deflate).unwrap_err().kind(),
        JarExtractErrorKind::CorruptArchive { .. }
    ));

    // (f) Truncated DEFLATE stream (cut valid stream short)
    let payload = b"(ns a.b) (def long-data \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\")";
    let full_comp = miniz_oxide::deflate::compress_to_vec(payload, 6);
    let trunc_deflate = dir.join("trunc-deflate.jar");
    write_bytes(
        &trunc_deflate,
        &build_jar(&[ZipSpec {
            method: 8,
            override_uncomp_size: Some(payload.len() as u32),
            override_crc: Some(crc32_of(payload)),
            raw_compressed: Some(full_comp[..full_comp.len() / 2].to_vec()),
            ..ZipSpec::stored("a/b.cljs", b"")
        }]),
    );
    assert!(matches!(
        extractor.extract_jar(&trunc_deflate).unwrap_err().kind(),
        JarExtractErrorKind::CorruptArchive { .. }
    ));

    // (g) Declared uncompressed size larger than actual decompressed output
    let short_uncomp = dir.join("short-uncomp.jar");
    write_bytes(
        &short_uncomp,
        &build_jar(&[ZipSpec {
            override_uncomp_size: Some(500),
            ..ZipSpec::deflated("a/b.cljs", b"(ns a.b)")
        }]),
    );
    assert!(matches!(
        extractor.extract_jar(&short_uncomp).unwrap_err().kind(),
        JarExtractErrorKind::CorruptArchive { .. }
    ));

    // (h) Directory entries (subdirectory and root `./`) with non-zero payload
    for (idx, dir_name) in ["vendor/", "./"].into_iter().enumerate() {
        let dir_payload = dir.join(format!("dir-payload-{idx}.jar"));
        write_bytes(
            &dir_payload,
            &build_jar(&[ZipSpec {
                payload: b"unexpected".to_vec(),
                ..ZipSpec::dir(dir_name)
            }]),
        );
        assert!(matches!(
            extractor.extract_jar(&dir_payload).unwrap_err().kind(),
            JarExtractErrorKind::CorruptArchive { .. }
        ));
    }

    // (i) Encrypted entry
    let encrypted = dir.join("encrypted.jar");
    write_bytes(
        &encrypted,
        &build_jar(&[ZipSpec {
            flags: 0x0001,
            ..ZipSpec::stored("a/b.cljs", b"ciphertext")
        }]),
    );
    assert!(matches!(
        extractor.extract_jar(&encrypted).unwrap_err().kind(),
        JarExtractErrorKind::EncryptedEntry { .. }
    ));

    // (j) Unsupported compression method (BZIP2 = 12)
    let bzip2 = dir.join("bzip2.jar");
    write_bytes(
        &bzip2,
        &build_jar(&[ZipSpec {
            method: 12,
            raw_compressed: Some(b"BZh9...".to_vec()),
            override_uncomp_size: Some(10),
            ..ZipSpec::stored("a/b.cljs", b"")
        }]),
    );
    assert!(matches!(
        extractor.extract_jar(&bzip2).unwrap_err().kind(),
        JarExtractErrorKind::UnsupportedCompression { method: 12, .. }
    ));

    assert!(list_extracted_entries(&cache_dir).is_empty());
}

// ---------------------------------------------------------------------------
// 9. Concurrent writers publish atomically without corruption or leftover temps

#[test]
fn handles_concurrent_writers_atomically_without_corruption_or_leftover_temps() {
    let dir = TempDir::new("jar-extract-concurrent");
    let cache_dir = dir.join("cache");
    let jar_path = dir.join("concurrent-1.0.0.jar");

    let mut specs = Vec::new();
    for i in 0..24 {
        specs.push(ZipSpec::deflated(
            &format!("conc/ns_{i}.cljs"),
            format!("(ns conc.ns-{i}) (def value {i})\n").as_bytes(),
        ));
    }
    specs.push(ZipSpec::stored("conc/data.edn", b"{:workers 12}"));
    write_bytes(&jar_path, &build_jar(&specs));

    let threads = 12usize;
    let barrier = Arc::new(Barrier::new(threads));
    let mut handles = Vec::with_capacity(threads);
    for _ in 0..threads {
        let barrier = Arc::clone(&barrier);
        let cache_dir = cache_dir.clone();
        let jar_path = jar_path.clone();
        handles.push(thread::spawn(move || {
            let extractor = JarExtractor::new(&cache_dir);
            barrier.wait();
            extractor
                .extract_jar(&jar_path)
                .expect("concurrent extract")
        }));
    }

    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    let extracted_count = results
        .iter()
        .filter(|r| r.cache_status == ExtractCacheStatus::Extracted)
        .count();
    let hit_count = results
        .iter()
        .filter(|r| r.cache_status == ExtractCacheStatus::Hit)
        .count();
    assert_eq!(extracted_count, 1, "exactly one writer should extract");
    assert_eq!(hit_count, threads - 1, "all peers should observe cache hit");

    let first_root = results[0].root.clone().expect("canonical root");
    for res in &results {
        assert_eq!(res.root.as_ref(), Some(&first_root));
        assert_eq!(res.file_count, 25);
    }
    for i in 0..24 {
        assert_eq!(
            fs::read_to_string(first_root.join(format!("conc/ns_{i}.cljs"))).unwrap(),
            format!("(ns conc.ns-{i}) (def value {i})\n")
        );
    }
    assert!(list_temp_entries(&cache_dir).is_empty());

    // Concurrent writers on a source-free JAR also synchronize cleanly.
    let empty_jar = dir.join("concurrent-empty.jar");
    write_bytes(
        &empty_jar,
        &build_jar(&[ZipSpec::stored("only/Jvm.class", b"\xCA\xFE\xBA\xBE")]),
    );
    let barrier2 = Arc::new(Barrier::new(threads));
    let mut handles2 = Vec::with_capacity(threads);
    for _ in 0..threads {
        let barrier = Arc::clone(&barrier2);
        let cache_dir = cache_dir.clone();
        let empty_jar = empty_jar.clone();
        handles2.push(thread::spawn(move || {
            let extractor = JarExtractor::new(&cache_dir);
            barrier.wait();
            extractor
                .extract_jar(&empty_jar)
                .expect("concurrent empty extract")
        }));
    }
    let results2: Vec<_> = handles2.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(
        results2
            .iter()
            .filter(|r| r.cache_status == ExtractCacheStatus::Extracted)
            .count(),
        1
    );
    assert!(results2.iter().all(|r| r.root.is_none()));
    assert!(list_temp_entries(&cache_dir).is_empty());
}

// ---------------------------------------------------------------------------
// 10. Compiler, FileSourceProvider, override invariants, and CLI integration

#[test]
fn exposes_cached_jar_sources_and_resources_to_compiler_and_cli_with_override_invariants() {
    let dir = TempDir::new("jar-extract-compiler");
    let m2_dir = dir.join("m2");
    let deps_cache = dir.join("deps-cache");

    // Fixture Maven JAR with two-file namespace (.cljc + .cljs), resources read
    // via light.build/resource, plus JVM-only .clj and .class files that must
    // never be loaded.
    let widgets_jar = build_jar(&[
        ZipSpec::dir("META-INF/"),
        ZipSpec::stored("META-INF/MANIFEST.MF", b"Manifest-Version: 1.0\n"),
        ZipSpec::stored("META-INF/LICENSE.txt", b"excluded"),
        ZipSpec::deflated_with_data_descriptor(
            "vendor/widgets.cljc",
            b"(ns vendor.widgets (:require [light.build :as b]))\n\
              (defmacro banner [] (str (b/resource \"vendor/greeting.txt\") \":\" (b/resource \"./tag.edn\")))\n",
        ),
        ZipSpec::deflated(
            "vendor/widgets.cljs",
            b"(ns vendor.widgets)\n\
              (defn message [] (str \"upstream-\" (banner)))\n",
        ),
        ZipSpec::stored(
            "vendor/widgets.clj",
            b"(ns vendor.widgets) (this is broken jvm clojure (((\n",
        ),
        ZipSpec::stored("vendor/Widgets.class", b"\xCA\xFE\xBA\xBE"),
        ZipSpec::stored("vendor/jvm_only.clj", b"(ns vendor.jvm-only) (def x 1)\n"),
        ZipSpec::deflated("vendor/greeting.txt", b"hello"),
        ZipSpec::stored("vendor/tag.edn", b":v1"),
    ]);
    install_m2_artifact(&m2_dir, "vendor", "widgets", "1.2.3", &widgets_jar);

    let jvm_only_jar = build_jar(&[
        ZipSpec::stored("META-INF/MANIFEST.MF", b"Manifest-Version: 1.0\n"),
        ZipSpec::stored("org/jvm/Only.class", b"\xCA\xFE\xBA\xBE"),
        ZipSpec::stored("org/jvm/only.clj", b"(ns org.jvm.only)\n"),
    ]);
    install_m2_artifact(&m2_dir, "org.jvm", "only", "1.0.0", &jvm_only_jar);

    // Application depending on both JARs
    let app_dir = dir.join("app");
    write_bytes(
        &app_dir.join("deps.edn"),
        b"{:paths [\"src\"]\n \
           :deps {vendor/widgets {:mvn/version \"1.2.3\"}\n \
                  org.jvm/only {:mvn/version \"1.0.0\"}}}\n",
    );
    write_bytes(
        &app_dir.join("src/app/main.cljs"),
        b"(ns app.main (:require [vendor.widgets :as w]))\n\
          (defn run [] (w/message))\n\
          (run)\n",
    );

    let maven_cache = deps_cache.join("maven");
    let options = ResolveOptions::new().with_maven_resolver(
        MavenResolver::new(&maven_cache)
            .with_m2_repo(&m2_dir)
            .with_repositories(vec![]),
    );
    let resolved = resolve_manifest_with_options(&app_dir.join("deps.edn"), &options).unwrap();
    // Only app/src and vendor/widgets extracted root; org.jvm/only adds no empty root.
    assert_eq!(resolved.source_roots().len(), 2);

    // Compile and execute through MacroHost + FileSourceProvider (via compile_namespace_with_macros).
    let mut host = MacroHost::new();
    let js = compile_namespace_with_macros("app.main", resolved.source_roots(), &mut host).unwrap();
    let evaluator = Evaluator::new(EvaluatorOptions::default()).unwrap();
    let val = evaluator.evaluate_unit(&format!("() => ({js}\n)")).unwrap();
    assert_eq!(evaluator.string(val).unwrap(), "upstream-hello::v1");

    // Requiring a .clj-only namespace from the JAR must fail as not found.
    let jvm_req_dir = dir.join("app-jvm-req");
    write_bytes(
        &jvm_req_dir.join("src/app/bad.cljs"),
        b"(ns app.bad (:require [vendor.jvm-only]))\n",
    );
    let mut jvm_roots = vec![jvm_req_dir.join("src")];
    jvm_roots.push(resolved.source_roots()[1].clone());
    let jvm_err = compile_namespace("app.bad", &jvm_roots)
        .unwrap_err()
        .to_string();
    assert!(
        jvm_err.contains("namespace vendor.jvm-only not found"),
        "{jvm_err}"
    );

    // .lcljs override beats JAR .cljs regardless of root order while .cljc still pairs.
    let override_root = dir.join("override-src");
    write_bytes(
        &override_root.join("vendor/widgets.lcljs"),
        b"(ns vendor.widgets)\n\
          (defn message [] (str \"patched-\" (banner)))\n",
    );
    for roots in [
        vec![
            app_dir.join("src"),
            override_root.clone(),
            resolved.source_roots()[1].clone(),
        ],
        vec![
            resolved.source_roots()[1].clone(),
            override_root.clone(),
            app_dir.join("src"),
        ],
    ] {
        let mut host = MacroHost::new();
        let js = compile_namespace_with_macros("app.main", &roots, &mut host).unwrap();
        let val = evaluator.evaluate_unit(&format!("() => ({js}\n)")).unwrap();
        assert_eq!(evaluator.string(val).unwrap(), "patched-hello::v1");
    }

    // Duplicate winning .cljs across app root and extracted JAR root fails with ambiguity.
    let dup_root = dir.join("dup-src");
    write_bytes(
        &dup_root.join("vendor/widgets.cljs"),
        b"(ns vendor.widgets) (defn message [] \"dup\")\n",
    );
    let dup_roots = vec![
        app_dir.join("src"),
        dup_root,
        resolved.source_roots()[1].clone(),
    ];
    let mut dup_host = MacroHost::new();
    let dup_err = compile_namespace_with_macros("app.main", &dup_roots, &mut dup_host)
        .unwrap_err()
        .to_string();
    assert!(
        dup_err.contains("ambiguous namespace vendor.widgets"),
        "{dup_err}"
    );

    // End-to-end CLI invocation with LIGHT_CLJS_DEPS_CACHE and LIGHT_CLJS_M2_REPO.
    let jar_root_path: PathBuf = resolved.source_roots()[1].clone();
    let widgets_cljs_meta_before = fs::metadata(jar_root_path.join("vendor/widgets.cljs")).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(&app_dir)
        .env_remove("LIGHT_CLJS")
        .env("LIGHT_CLJS_DEPS_CACHE", &deps_cache)
        .env("LIGHT_CLJS_M2_REPO", &m2_dir)
        .args([
            "--deps",
            "-e",
            "(require '[vendor.widgets :as w]) (w/message)",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run light-cljs CLI");
    assert!(
        output.status.success(),
        "CLI failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "\"upstream-hello::v1\""
    );

    // Extracted file in the shared cache was reused without re-extraction.
    let widgets_cljs_meta_after = fs::metadata(jar_root_path.join("vendor/widgets.cljs")).unwrap();
    assert_eq!(
        widgets_cljs_meta_before.modified().ok(),
        widgets_cljs_meta_after.modified().ok()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(
            widgets_cljs_meta_before.ino(),
            widgets_cljs_meta_after.ino()
        );
    }

    // Verify MavenResolver::extract_jar_sources reports Hit on the cached JAR.
    let resolver = MavenResolver::new(&maven_cache)
        .with_m2_repo(&m2_dir)
        .with_repositories(vec![]);
    let cached_jar = resolver
        .fetch_jar(&LibraryName::parse("vendor/widgets").unwrap(), "1.2.3")
        .unwrap();
    let warm = resolver.extract_jar_sources(&cached_jar).unwrap();
    assert_eq!(warm.cache_status, ExtractCacheStatus::Hit);
    assert_eq!(warm.root, Some(jar_root_path));
}
