//! Integration tests for exact Maven artifact fetching, POM/JAR path
//! mapping, `~/.m2/repository` reuse, isolated caches, provenance, atomic
//! publication, repository fallback, unavailable versions, unsupported dynamic
//! versions, corruption detection, partial downloads, concurrency, and offline
//! cache hits against local HTTPS fixture repositories.

use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{
        Arc, Barrier, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use light_cljs::{
    library_manifest::{LibraryName, MavenCoordinate},
    maven_resolver::{
        ArtifactOrigin, CacheStatus, ChecksumAlgorithm, MavenArtifactKind, MavenRepository,
        MavenResolveErrorKind, MavenResolver, VerifiedChecksum, maven_artifact_url,
        maven_jar_relative_path, maven_pom_relative_path,
    },
    sha256,
};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

use crate::temp_dir::TempDir;

// ---------------------------------------------------------------------------
// Fixture artifact builders (minimal valid POM XML, ZIP/JAR, SHA-1/SHA-256)

fn lib(name: &str) -> LibraryName {
    LibraryName::parse(name).expect("valid library name")
}

fn write_file(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(path, bytes).expect("write fixture file");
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

/// Build a minimal valid uncompressed (STORE) ZIP/JAR archive with CRC-32,
/// local file headers, central directory headers, and EOCD record.
fn build_jar(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for (name, data) in entries {
        let local_offset = out.len() as u32;
        let name_bytes = name.as_bytes();
        let crc = crc32(data);
        let size = data.len() as u32;

        // Local file header (30 bytes + name + data)
        out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // method: STORE
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory header (46 bytes + name)
        central.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0u16.to_le_bytes()); // flags
        central.extend_from_slice(&0u16.to_le_bytes()); // method: STORE
        central.extend_from_slice(&0u16.to_le_bytes()); // mod time
        central.extend_from_slice(&0u16.to_le_bytes()); // mod date
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra len
        central.extend_from_slice(&0u16.to_le_bytes()); // comment len
        central.extend_from_slice(&0u16.to_le_bytes()); // disk number start
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&local_offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    let count = entries.len() as u16;
    out.extend_from_slice(&central);

    // End of Central Directory record (22 bytes)
    out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
    out.extend_from_slice(&0u16.to_le_bytes()); // disk number
    out.extend_from_slice(&0u16.to_le_bytes()); // cd start disk
    out.extend_from_slice(&count.to_le_bytes()); // entries on disk
    out.extend_from_slice(&count.to_le_bytes()); // total entries
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xedb8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn sha256_hex_of(bytes: &[u8]) -> String {
    sha256::hex(&sha256::digest(bytes))
}

fn sha1_hex_of(bytes: &[u8]) -> String {
    let mut state = [
        0x6745_2301u32,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    let mut padded = bytes.to_vec();
    let bit_len = (bytes.len() as u64) * 8;
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for (i, chunk) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*chunk);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = state;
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

    let mut out = String::with_capacity(40);
    for word in state {
        for byte in word.to_be_bytes() {
            out.push_str(&format!("{byte:02x}"));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Local HTTPS fixture Maven repository server

#[derive(Clone)]
enum FixtureResponse {
    Ok {
        body: Vec<u8>,
        delay: Option<Duration>,
    },
    Status {
        code: u16,
        reason: &'static str,
        body: Vec<u8>,
    },
    Redirect {
        location: String,
    },
    TruncatedContentLength {
        declared_len: usize,
        sent: Vec<u8>,
    },
    TruncatedChunked {
        chunk: Vec<u8>,
    },
}

struct HttpsFixtureRepo {
    name: String,
    base_url: String,
    addr: std::net::SocketAddr,
    cert_der: Vec<u8>,
    requests: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl HttpsFixtureRepo {
    fn start(name: &str, routes: HashMap<String, FixtureResponse>) -> Self {
        let certified = rcgen::generate_simple_self_signed(vec![
            "127.0.0.1".to_owned(),
            "localhost".to_owned(),
        ])
        .expect("generate self-signed test TLS certificate");
        let cert_der = certified.cert.der().to_vec();
        let key_der = certified.signing_key.serialize_der();

        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let server_config = Arc::new(
            ServerConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("default TLS protocol versions")
                .with_no_client_auth()
                .with_single_cert(
                    vec![CertificateDer::from(cert_der.clone())],
                    PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_der)),
                )
                .expect("configure test TLS server"),
        );

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback HTTPS fixture");
        let addr = listener.local_addr().expect("local addr");
        let routes = Arc::new(routes);
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));

        let thread_routes = Arc::clone(&routes);
        let thread_requests = Arc::clone(&requests);
        let thread_stop = Arc::clone(&stop);

        let handle = thread::spawn(move || {
            for incoming in listener.incoming() {
                if thread_stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = incoming else { continue };
                let cfg = Arc::clone(&server_config);
                let routes = Arc::clone(&thread_routes);
                let reqs = Arc::clone(&thread_requests);
                thread::spawn(move || {
                    let _ = handle_tls_client(stream, cfg, &routes, &reqs);
                });
            }
        });

        Self {
            name: name.to_owned(),
            base_url: format!("https://127.0.0.1:{}", addr.port()),
            addr,
            cert_der,
            requests,
            stop,
            handle: Some(handle),
        }
    }

    fn repository(&self) -> MavenRepository {
        MavenRepository::new(&self.name, &self.base_url)
    }

    fn url(&self) -> &str {
        &self.base_url
    }

    fn cert_der(&self) -> &[u8] {
        &self.cert_der
    }

    fn recorded_requests(&self) -> Vec<String> {
        self.requests
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    fn clear_requests(&self) {
        self.requests
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    fn shutdown(mut self) {
        self.stop_inner();
    }

    fn stop_inner(&mut self) {
        if !self.stop.swap(true, Ordering::SeqCst) {
            let _ = TcpStream::connect(self.addr);
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for HttpsFixtureRepo {
    fn drop(&mut self) {
        self.stop_inner();
    }
}

fn handle_tls_client(
    stream: TcpStream,
    server_config: Arc<ServerConfig>,
    routes: &HashMap<String, FixtureResponse>,
    requests: &Mutex<Vec<String>>,
) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let conn = ServerConnection::new(server_config)
        .map_err(|err| std::io::Error::other(err.to_string()))?;
    let mut tls = StreamOwned::new(conn, stream);

    let mut reader = BufReader::new(&mut tls);
    let mut request_line = String::new();
    let read = match reader.read_line(&mut request_line) {
        Ok(n) => n,
        Err(_) => return Ok(()),
    };
    if read == 0 {
        return Ok(());
    }
    // Drain request headers until blank line.
    loop {
        let mut header = String::new();
        let n = reader.read_line(&mut header)?;
        if n == 0 || header == "\r\n" || header == "\n" {
            break;
        }
    }
    drop(reader);

    let path = request_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .to_owned();
    requests
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(path.clone());

    let response = routes
        .get(&path)
        .cloned()
        .unwrap_or(FixtureResponse::Status {
            code: 404,
            reason: "Not Found",
            body: b"not found".to_vec(),
        });

    match response {
        FixtureResponse::Ok { body, delay } => {
            if let Some(d) = delay {
                thread::sleep(d);
            }
            write!(
                tls,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )?;
            tls.write_all(&body)?;
            tls.flush()?;
            Ok(())
        }
        FixtureResponse::Status { code, reason, body } => {
            write!(
                tls,
                "HTTP/1.1 {code} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )?;
            tls.write_all(&body)?;
            tls.flush()?;
            Ok(())
        }
        FixtureResponse::Redirect { location } => {
            write!(
                tls,
                "HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )?;
            tls.flush()?;
            Ok(())
        }
        FixtureResponse::TruncatedContentLength { declared_len, sent } => {
            write!(
                tls,
                "HTTP/1.1 200 OK\r\nContent-Length: {declared_len}\r\nConnection: close\r\n\r\n"
            )?;
            tls.write_all(&sent)?;
            tls.flush()?;
            // Drop underlying TCP stream immediately without sending the rest.
            let _ = tls.sock.shutdown(std::net::Shutdown::Both);
            Ok(())
        }
        FixtureResponse::TruncatedChunked { chunk } => {
            write!(
                tls,
                "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{:x}\r\n",
                chunk.len()
            )?;
            tls.write_all(&chunk)?;
            tls.write_all(b"\r\n")?;
            tls.flush()?;
            // Drop without terminal `0\r\n\r\n`.
            let _ = tls.sock.shutdown(std::net::Shutdown::Both);
            Ok(())
        }
    }
}

fn insert_artifact_with_checksums(
    routes: &mut HashMap<String, FixtureResponse>,
    rel_path: &str,
    bytes: Vec<u8>,
    sha256_file: bool,
    sha1_file: bool,
) {
    let key = format!("/{rel_path}");
    if sha256_file {
        let digest = sha256_hex_of(&bytes);
        routes.insert(
            format!("{key}.sha256"),
            FixtureResponse::Ok {
                body: format!("{digest}\n").into_bytes(),
                delay: None,
            },
        );
    }
    if sha1_file {
        let digest = sha1_hex_of(&bytes);
        routes.insert(
            format!("{key}.sha1"),
            FixtureResponse::Ok {
                body: format!("{digest}  artifact\n").into_bytes(),
                delay: None,
            },
        );
    }
    routes.insert(
        key,
        FixtureResponse::Ok {
            body: bytes,
            delay: None,
        },
    );
}

fn list_temp_files(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with(".tmp-").then_some(name)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 1. Coordinate mapping, dynamic version rejection, and repository validation

#[test]
fn maps_coordinates_and_rejects_dynamic_versions_and_non_https_repos() {
    let tmp = TempDir::new("maven-coords-dynamic");
    let cache = tmp.join("cache");

    // Dotted and single-segment Maven coordinates map to standard POM/JAR paths.
    assert_eq!(
        maven_pom_relative_path(&lib("org.clojure/clojurescript"), "1.12.134").unwrap(),
        "org/clojure/clojurescript/1.12.134/clojurescript-1.12.134.pom"
    );
    assert_eq!(
        maven_jar_relative_path(&lib("org.clojure/clojurescript"), "1.12.134").unwrap(),
        "org/clojure/clojurescript/1.12.134/clojurescript-1.12.134.jar"
    );
    assert_eq!(
        maven_pom_relative_path(&lib("reagent/reagent"), "1.2.0").unwrap(),
        "reagent/reagent/1.2.0/reagent-1.2.0.pom"
    );
    assert_eq!(
        maven_jar_relative_path(&lib("com.example.deep/my-lib"), "0.1.0-alpha1").unwrap(),
        "com/example/deep/my-lib/0.1.0-alpha1/my-lib-0.1.0-alpha1.jar"
    );

    // Trailing slash on repository base URL is normalized cleanly.
    let clojars_slash = MavenRepository::new("clojars", "https://repo.clojars.org/");
    assert_eq!(
        maven_artifact_url(&clojars_slash, "reagent/reagent/1.2.0/reagent-1.2.0.jar").unwrap(),
        "https://repo.clojars.org/reagent/reagent/1.2.0/reagent-1.2.0.jar"
    );

    // Default repositories include Central and Clojars over HTTPS.
    let defaults = MavenRepository::defaults();
    assert_eq!(defaults.len(), 2);
    assert_eq!(defaults[0], MavenRepository::central());
    assert_eq!(defaults[1], MavenRepository::clojars());
    assert!(defaults[0].url.starts_with("https://"));
    assert!(defaults[1].url.starts_with("https://"));

    // Dynamic versions must fail BEFORE any cache directory or network I/O.
    let resolver = MavenResolver::new(&cache).with_repositories(vec![]);
    for dynamic in [
        "RELEASE",
        "release",
        "LATEST",
        "latest",
        "SNAPSHOT",
        "1.2.3-SNAPSHOT",
        "1.2.3-snapshot",
        "[1.0,2.0)",
        "(1.0,2.0]",
        "[1.0,)",
        "1.0,2.0",
        "${project.version}",
    ] {
        let err = resolver
            .resolve_release(
                &lib("vendor/widgets"),
                &MavenCoordinate {
                    version: dynamic.to_owned(),
                },
            )
            .expect_err(&format!("dynamic version {dynamic:?} must be rejected"));
        assert!(
            matches!(
                err.kind(),
                MavenResolveErrorKind::UnsupportedDynamicVersion { .. }
            ),
            "expected UnsupportedDynamicVersion for {dynamic:?}, got {err:?}"
        );
    }

    // Invalid coordinate segments and path/URL-unsafe characters are rejected.
    for bad_version in [
        "", ".", "..", "1.0/2.0", "1.0\\2.0", "1.0?q=1", "1.0#f", "1.0 2",
    ] {
        let err = resolver
            .fetch_jar(&lib("vendor/widgets"), bad_version)
            .expect_err(&format!("invalid version {bad_version:?} must be rejected"));
        assert!(
            matches!(err.kind(), MavenResolveErrorKind::InvalidCoordinate { .. }),
            "expected InvalidCoordinate for {bad_version:?}, got {err:?}"
        );
    }
    let bad_group_err = resolver
        .fetch_pom(&lib("org..clojure/bad"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(
            bad_group_err.kind(),
            MavenResolveErrorKind::InvalidCoordinate { .. }
        ),
        "expected InvalidCoordinate for double-dot group, got {bad_group_err:?}"
    );

    // Non-HTTPS repository URLs are rejected before any socket is opened.
    for bad_repo in [
        MavenRepository::new("insecure", "http://repo.example.test/maven2"),
        MavenRepository::new("local", "file:///tmp/m2"),
        MavenRepository::new("creds", "https://user:pass@repo.example.test/maven2"),
        MavenRepository::new("empty-host", "https://:443/maven2"),
        MavenRepository::new("query", "https://repo.example.test/maven2?a=1"),
        MavenRepository::new("", "https://repo.example.test/maven2"),
    ] {
        let bad_resolver = MavenResolver::new(&cache).with_repositories(vec![bad_repo]);
        let err = bad_resolver
            .fetch_pom(&lib("vendor/widgets"), "1.0.0")
            .unwrap_err();
        assert!(
            matches!(err.kind(), MavenResolveErrorKind::InvalidRepository { .. }),
            "expected InvalidRepository, got {err:?}"
        );
    }

    // None of the rejected validations should have created cache directories.
    assert!(
        !cache.exists(),
        "rejected coordinates and repos must not touch the cache directory"
    );
}

// ---------------------------------------------------------------------------
// 2. HTTPS fetch, checksum verification, provenance, and offline cache hits

#[test]
fn fetches_over_https_keeps_provenance_and_serves_offline_cache_hits() {
    let tmp = TempDir::new("maven-https-offline");
    let cache = tmp.join("cache");

    let widget_lib = lib("org.example/widgets");
    let version = "1.2.3";
    let pom_rel = maven_pom_relative_path(&widget_lib, version).unwrap();
    let jar_rel = maven_jar_relative_path(&widget_lib, version).unwrap();
    let pom_bytes = build_pom("org.example", "widgets", version);
    let jar_bytes = build_jar(&[(
        "org/example/widgets.cljs",
        b"(ns org.example.widgets)\n(def answer 42)\n",
    )]);

    // Serve POM with .sha256 and JAR with .sha1 (no .sha256) to cover both
    // checksum verification paths.
    let mut routes = HashMap::new();
    insert_artifact_with_checksums(&mut routes, &pom_rel, pom_bytes.clone(), true, false);
    insert_artifact_with_checksums(&mut routes, &jar_rel, jar_bytes.clone(), false, true);
    let server = HttpsFixtureRepo::start("clojars", routes);

    let resolver = MavenResolver::new(&cache)
        .with_repositories(vec![server.repository()])
        .with_root_cert_der(server.cert_der());

    let release = resolver
        .resolve_release(
            &widget_lib,
            &MavenCoordinate {
                version: version.to_owned(),
            },
        )
        .expect("fetch exact release over HTTPS");

    assert_eq!(release.pom.cache_status, CacheStatus::Fetched);
    assert_eq!(release.jar.cache_status, CacheStatus::Fetched);
    assert_eq!(fs::read(&release.pom.path).unwrap(), pom_bytes);
    assert_eq!(fs::read(&release.jar.path).unwrap(), jar_bytes);

    // Provenance files are persisted atomically alongside the artifacts.
    let pom_prov_path = release
        .pom
        .provenance_path
        .as_ref()
        .expect("pom provenance path");
    let jar_prov_path = release
        .jar
        .provenance_path
        .as_ref()
        .expect("jar provenance path");
    assert!(pom_prov_path.is_file());
    assert!(jar_prov_path.is_file());

    assert_eq!(
        release.pom.provenance.origin,
        ArtifactOrigin::Remote {
            repository: "clojars".to_owned(),
            url: format!("{}/{pom_rel}", server.url()),
        }
    );
    assert_eq!(release.pom.provenance.size, pom_bytes.len() as u64);
    assert_eq!(release.pom.provenance.sha256, sha256_hex_of(&pom_bytes));
    assert_eq!(
        release.pom.provenance.verified_checksum,
        Some(VerifiedChecksum {
            algorithm: ChecksumAlgorithm::Sha256,
            digest: sha256_hex_of(&pom_bytes),
        })
    );

    assert_eq!(
        release.jar.provenance.origin,
        ArtifactOrigin::Remote {
            repository: "clojars".to_owned(),
            url: format!("{}/{jar_rel}", server.url()),
        }
    );
    assert_eq!(release.jar.provenance.size, jar_bytes.len() as u64);
    assert_eq!(release.jar.provenance.sha256, sha256_hex_of(&jar_bytes));
    assert_eq!(
        release.jar.provenance.verified_checksum,
        Some(VerifiedChecksum {
            algorithm: ChecksumAlgorithm::Sha1,
            digest: sha1_hex_of(&jar_bytes),
        })
    );

    // No staging temp files remain after atomic publication.
    let artifact_dir = release.jar.path.parent().unwrap();
    assert!(
        list_temp_files(artifact_dir).is_empty(),
        "no .tmp-* files may remain after publish"
    );

    // Shut down the server completely and verify warm reads are 100% offline.
    let saved_pom_prov = release.pom.provenance.clone();
    let saved_jar_prov = release.jar.provenance.clone();
    server.shutdown();

    let offline = MavenResolver::new(&cache).with_repositories(vec![]);
    let cached = offline
        .resolve_release(
            &widget_lib,
            &MavenCoordinate {
                version: version.to_owned(),
            },
        )
        .expect("warm build serves cached artifacts offline");

    assert_eq!(cached.pom.cache_status, CacheStatus::CacheHit);
    assert_eq!(cached.jar.cache_status, CacheStatus::CacheHit);
    assert_eq!(cached.pom.path, release.pom.path);
    assert_eq!(cached.jar.path, release.jar.path);
    assert_eq!(cached.pom.provenance, saved_pom_prov);
    assert_eq!(cached.jar.provenance, saved_jar_prov);
}

// ---------------------------------------------------------------------------
// 3. Repository fallback (Central -> Clojars, 503 fallback, HTTPS redirects)

#[test]
fn falls_back_across_repositories_and_enforces_https_on_redirects() {
    let tmp = TempDir::new("maven-fallback");
    let cache = tmp.join("cache");

    let central_lib = lib("org.clojure/alpha");
    let clojars_lib = lib("reagent/reagent");
    let degraded_lib = lib("vendor/degraded");
    let redirected_lib = lib("vendor/redirected");
    let downgrade_lib = lib("vendor/downgrade");

    let mut central_routes = HashMap::new();
    let mut clojars_routes = HashMap::new();

    // 1. org.clojure/alpha only on central
    insert_artifact_with_checksums(
        &mut central_routes,
        &maven_pom_relative_path(&central_lib, "1.0.0").unwrap(),
        build_pom("org.clojure", "alpha", "1.0.0"),
        false,
        true,
    );
    insert_artifact_with_checksums(
        &mut central_routes,
        &maven_jar_relative_path(&central_lib, "1.0.0").unwrap(),
        build_jar(&[("alpha/core.cljs", b"(ns alpha.core)\n")]),
        false,
        true,
    );

    // 2. reagent/reagent missing (404) on central, present on clojars
    insert_artifact_with_checksums(
        &mut clojars_routes,
        &maven_pom_relative_path(&clojars_lib, "1.2.0").unwrap(),
        build_pom("reagent", "reagent", "1.2.0"),
        false,
        true,
    );
    insert_artifact_with_checksums(
        &mut clojars_routes,
        &maven_jar_relative_path(&clojars_lib, "1.2.0").unwrap(),
        build_jar(&[("reagent/core.cljs", b"(ns reagent.core)\n")]),
        false,
        true,
    );

    // 3. vendor/degraded returns 503 on central, present on clojars
    let degraded_pom_rel = maven_pom_relative_path(&degraded_lib, "0.5.0").unwrap();
    central_routes.insert(
        format!("/{degraded_pom_rel}"),
        FixtureResponse::Status {
            code: 503,
            reason: "Service Unavailable",
            body: b"temporarily unavailable".to_vec(),
        },
    );
    insert_artifact_with_checksums(
        &mut clojars_routes,
        &degraded_pom_rel,
        build_pom("vendor", "degraded", "0.5.0"),
        true,
        false,
    );

    // 4. vendor/redirected redirects over HTTPS to a CDN path on the same server
    let redirected_pom_rel = maven_pom_relative_path(&redirected_lib, "2.0.0").unwrap();
    let redirected_pom_bytes = build_pom("vendor", "redirected", "2.0.0");
    central_routes.insert(
        format!("/{redirected_pom_rel}"),
        FixtureResponse::Redirect {
            location: "/cdn/redirected-2.0.0.pom".to_owned(),
        },
    );
    central_routes.insert(
        "/cdn/redirected-2.0.0.pom".to_owned(),
        FixtureResponse::Ok {
            body: redirected_pom_bytes.clone(),
            delay: None,
        },
    );

    // 5. vendor/downgrade attempts an HTTPS -> HTTP downgrade redirect (must fail!)
    let downgrade_pom_rel = maven_pom_relative_path(&downgrade_lib, "1.0.0").unwrap();
    central_routes.insert(
        format!("/{downgrade_pom_rel}"),
        FixtureResponse::Redirect {
            location: "http://127.0.0.1:9/downgrade.pom".to_owned(),
        },
    );

    let central = HttpsFixtureRepo::start("central", central_routes);
    let clojars = HttpsFixtureRepo::start("clojars", clojars_routes);

    let resolver = MavenResolver::new(&cache)
        .with_repositories(vec![central.repository(), clojars.repository()])
        .with_root_cert_der(central.cert_der())
        .with_root_cert_der(clojars.cert_der());

    // Artifact on central hits central without contacting clojars.
    let alpha = resolver
        .resolve_release(
            &central_lib,
            &MavenCoordinate {
                version: "1.0.0".to_owned(),
            },
        )
        .expect("resolve from central");
    assert!(matches!(
        &alpha.jar.provenance.origin,
        ArtifactOrigin::Remote { repository, .. } if repository == "central"
    ));
    assert!(
        clojars.recorded_requests().is_empty(),
        "clojars should not be queried when central already serves the artifact"
    );

    central.clear_requests();
    clojars.clear_requests();

    // Artifact missing on central falls back to clojars; JAR prefers clojars
    // directly after POM came from clojars.
    let reagent = resolver
        .resolve_release(
            &clojars_lib,
            &MavenCoordinate {
                version: "1.2.0".to_owned(),
            },
        )
        .expect("fallback from central to clojars");
    assert!(matches!(
        &reagent.pom.provenance.origin,
        ArtifactOrigin::Remote { repository, .. } if repository == "clojars"
    ));
    assert!(matches!(
        &reagent.jar.provenance.origin,
        ArtifactOrigin::Remote { repository, .. } if repository == "clojars"
    ));
    assert_eq!(
        central.recorded_requests(),
        vec![format!(
            "/{}",
            maven_pom_relative_path(&clojars_lib, "1.2.0").unwrap()
        )],
        "JAR fetch should try the POM's repository first without an extra central 404"
    );

    // 503 on central falls back to clojars.
    let degraded = resolver
        .fetch_pom(&degraded_lib, "0.5.0")
        .expect("fallback on 503");
    assert!(matches!(
        &degraded.provenance.origin,
        ArtifactOrigin::Remote { repository, .. } if repository == "clojars"
    ));

    // HTTP 500 on a checksum endpoint must not silently bypass verification;
    // it treats the repository attempt as failed (falling back or reporting DownloadFailed).
    let ck_err_lib = lib("vendor/checksum-500");
    let ck_err_rel = maven_pom_relative_path(&ck_err_lib, "1.0.0").unwrap();
    let mut ck_routes = HashMap::new();
    ck_routes.insert(
        format!("/{ck_err_rel}"),
        FixtureResponse::Ok {
            body: build_pom("vendor", "checksum-500", "1.0.0"),
            delay: None,
        },
    );
    ck_routes.insert(
        format!("/{ck_err_rel}.sha256"),
        FixtureResponse::Status {
            code: 500,
            reason: "Internal Server Error",
            body: b"boom".to_vec(),
        },
    );
    let ck_server = HttpsFixtureRepo::start("flaky", ck_routes);
    let ck_resolver = MavenResolver::new(&cache)
        .with_repositories(vec![ck_server.repository()])
        .with_root_cert_der(ck_server.cert_der());
    let ck_err = ck_resolver.fetch_pom(&ck_err_lib, "1.0.0").unwrap_err();
    assert!(
        matches!(ck_err.kind(), MavenResolveErrorKind::DownloadFailed { .. }),
        "500 on checksum endpoint must not silently publish unverified artifact, got {ck_err:?}"
    );
    assert!(
        !ck_resolver
            .cached_artifact_path(&ck_err_lib, "1.0.0", MavenArtifactKind::Pom)
            .unwrap()
            .exists()
    );

    // HTTPS -> HTTPS redirect succeeds.
    let redirected = resolver
        .fetch_pom(&redirected_lib, "2.0.0")
        .expect("follow HTTPS redirect");
    assert_eq!(fs::read(&redirected.path).unwrap(), redirected_pom_bytes);

    // HTTPS -> HTTP downgrade redirect is rejected.
    let downgrade_err = resolver.fetch_pom(&downgrade_lib, "1.0.0").unwrap_err();
    assert!(
        matches!(
            downgrade_err.kind(),
            MavenResolveErrorKind::InvalidRepository { .. }
        ),
        "expected HTTPS-only rejection on HTTP downgrade redirect, got {downgrade_err:?}"
    );
}

// ---------------------------------------------------------------------------
// 4. Unavailable versions & POM-only parent artifacts

#[test]
fn reports_unavailable_versions_and_handles_pom_only_artifacts() {
    let tmp = TempDir::new("maven-unavailable");
    let cache = tmp.join("cache");

    let parent_lib = lib("org.example/parent-bom");
    let parent_pom_rel = maven_pom_relative_path(&parent_lib, "3.0.0").unwrap();
    let mut central_routes = HashMap::new();
    insert_artifact_with_checksums(
        &mut central_routes,
        &parent_pom_rel,
        build_pom("org.example", "parent-bom", "3.0.0"),
        true,
        false,
    );

    let central = HttpsFixtureRepo::start("central", central_routes);
    let clojars = HttpsFixtureRepo::start("clojars", HashMap::new());

    let resolver = MavenResolver::new(&cache)
        .with_repositories(vec![central.repository(), clojars.repository()])
        .with_root_cert_der(central.cert_der())
        .with_root_cert_der(clojars.cert_der());

    // Completely unavailable version returns NotFound naming every tried repo.
    let missing_lib = lib("vendor/missing");
    let err = resolver
        .resolve_release(
            &missing_lib,
            &MavenCoordinate {
                version: "9.9.9".to_owned(),
            },
        )
        .unwrap_err();
    match err.kind() {
        MavenResolveErrorKind::NotFound {
            library,
            version,
            kind,
            attempts,
            ..
        } => {
            assert_eq!(library, &missing_lib);
            assert_eq!(version, "9.9.9");
            assert_eq!(*kind, MavenArtifactKind::Pom);
            assert_eq!(attempts.len(), 2);
            assert_eq!(attempts[0].repository, "central");
            assert_eq!(attempts[0].status, Some(404));
            assert_eq!(attempts[1].repository, "clojars");
            assert_eq!(attempts[1].status, Some(404));
        }
        other => panic!("expected NotFound, got {other:?}"),
    }
    let rendered = err.to_string();
    assert!(
        rendered.contains("central") && rendered.contains("clojars"),
        "{rendered}"
    );
    assert!(
        !resolver
            .cached_artifact_path(&missing_lib, "9.9.9", MavenArtifactKind::Pom)
            .unwrap()
            .exists()
    );

    // POM-only artifact: fetch_pom succeeds, while fetch_jar / resolve_release
    // reports NotFound for the JAR without corrupting the cached POM.
    let pom = resolver
        .fetch_pom(&parent_lib, "3.0.0")
        .expect("POM-only parent artifact fetches cleanly");
    assert_eq!(pom.cache_status, CacheStatus::Fetched);

    let jar_err = resolver
        .resolve_release(
            &parent_lib,
            &MavenCoordinate {
                version: "3.0.0".to_owned(),
            },
        )
        .unwrap_err();
    assert!(
        matches!(
            jar_err.kind(),
            MavenResolveErrorKind::NotFound {
                kind: MavenArtifactKind::Jar,
                ..
            }
        ),
        "expected JAR NotFound for POM-only artifact, got {jar_err:?}"
    );

    // Cached POM remains valid offline.
    let offline = MavenResolver::new(&cache).with_repositories(vec![]);
    let pom_hit = offline
        .fetch_pom(&parent_lib, "3.0.0")
        .expect("cached POM remains valid offline");
    assert_eq!(pom_hit.cache_status, CacheStatus::CacheHit);
}

// ---------------------------------------------------------------------------
// 5. Reusing valid ~/.m2/repository entries & isolated cache configuration

#[test]
fn reuses_valid_m2_entries_offline_and_respects_isolated_cache() {
    let tmp = TempDir::new("maven-m2-reuse");
    let cache = tmp.join("isolated-cache");
    let m2_repo = tmp.join("m2-repository");

    let shared_lib = lib("org.clojure/tools.reader");
    let version = "1.4.2";
    let pom_rel = maven_pom_relative_path(&shared_lib, version).unwrap();
    let jar_rel = maven_jar_relative_path(&shared_lib, version).unwrap();
    let pom_bytes = build_pom("org.clojure", "tools.reader", version);
    let jar_bytes = build_jar(&[(
        "cljs/tools/reader.cljs",
        b"(ns cljs.tools.reader)\n(def ok true)\n",
    )]);

    // Populate fixture ~/.m2/repository with valid POM (.sha1) and JAR (.sha256).
    let m2_pom = m2_repo.join(&pom_rel);
    let m2_jar = m2_repo.join(&jar_rel);
    write_file(&m2_pom, &pom_bytes);
    write_file(
        &m2_repo.join(format!("{pom_rel}.sha1")),
        format!("{}\n", sha1_hex_of(&pom_bytes)).as_bytes(),
    );
    write_file(&m2_jar, &jar_bytes);
    write_file(
        &m2_repo.join(format!("{jar_rel}.sha256")),
        format!("{}\n", sha256_hex_of(&jar_bytes)).as_bytes(),
    );

    // Isolated resolver WITHOUT with_m2_repo does not read ~/.m2.
    let isolated_offline = MavenResolver::new(&cache).with_repositories(vec![]);
    assert!(
        matches!(
            isolated_offline
                .fetch_jar(&shared_lib, version)
                .unwrap_err()
                .kind(),
            MavenResolveErrorKind::NotFound { .. }
        ),
        "isolated MavenResolver::new must not consult ~/.m2 unless configured"
    );

    // Resolver WITH with_m2_repo reuses valid ~/.m2 entries completely offline
    // without touching the network or writing into the isolated cache.
    let m2_offline = MavenResolver::new(&cache)
        .with_m2_repo(&m2_repo)
        .with_repositories(vec![]);
    let release = m2_offline
        .resolve_release(
            &shared_lib,
            &MavenCoordinate {
                version: version.to_owned(),
            },
        )
        .expect("reuse valid ~/.m2/repository offline");

    assert_eq!(release.pom.cache_status, CacheStatus::M2Hit);
    assert_eq!(release.jar.cache_status, CacheStatus::M2Hit);
    assert!(release.pom.provenance_path.is_none());
    assert!(release.jar.provenance_path.is_none());
    assert_eq!(
        release.pom.path,
        m2_pom.canonicalize().expect("canonical m2 pom")
    );
    assert_eq!(
        release.jar.path,
        m2_jar.canonicalize().expect("canonical m2 jar")
    );
    assert_eq!(
        release.pom.provenance.verified_checksum,
        Some(VerifiedChecksum {
            algorithm: ChecksumAlgorithm::Sha1,
            digest: sha1_hex_of(&pom_bytes),
        })
    );
    assert_eq!(
        release.jar.provenance.verified_checksum,
        Some(VerifiedChecksum {
            algorithm: ChecksumAlgorithm::Sha256,
            digest: sha256_hex_of(&jar_bytes),
        })
    );
    assert!(
        !cache.exists(),
        "direct ~/.m2 reuse should not need to populate the isolated cache"
    );

    // Mixed case: POM exists in ~/.m2, JAR is missing from ~/.m2 -> POM is
    // reused from ~/.m2 while JAR is fetched via HTTPS into the isolated cache.
    fs::remove_file(&m2_jar).unwrap();
    fs::remove_file(m2_repo.join(format!("{jar_rel}.sha256"))).unwrap();

    let mut routes = HashMap::new();
    insert_artifact_with_checksums(&mut routes, &jar_rel, jar_bytes.clone(), false, true);
    let server = HttpsFixtureRepo::start("central", routes);

    let mixed = MavenResolver::new(&cache)
        .with_m2_repo(&m2_repo)
        .with_repositories(vec![server.repository()])
        .with_root_cert_der(server.cert_der());
    let mixed_release = mixed
        .resolve_release(
            &shared_lib,
            &MavenCoordinate {
                version: version.to_owned(),
            },
        )
        .expect("reuse POM from ~/.m2 and fetch missing JAR over HTTPS");

    assert_eq!(mixed_release.pom.cache_status, CacheStatus::M2Hit);
    assert_eq!(mixed_release.jar.cache_status, CacheStatus::Fetched);
    assert_eq!(
        server.recorded_requests(),
        vec![
            format!("/{jar_rel}"),
            format!("/{jar_rel}.sha256"),
            format!("/{jar_rel}.sha1"),
        ]
    );
    assert!(
        !m2_jar.exists(),
        "resolver must never mutate ~/.m2/repository"
    );
}

// ---------------------------------------------------------------------------
// 6. Corruption detection (remote checksums, corrupt POM/JAR, oversized)

#[test]
fn rejects_corrupt_remote_artifacts_and_bad_checksums_without_publishing() {
    let tmp = TempDir::new("maven-corrupt-remote");
    let cache = tmp.join("cache");

    let bad_sha256_lib = lib("vendor/bad-sha256");
    let bad_sha1_lib = lib("vendor/bad-sha1");
    let malformed_ck_lib = lib("vendor/malformed-checksum");
    let bad_jar_lib = lib("vendor/bad-jar");
    let bad_pom_lib = lib("vendor/bad-pom");
    let huge_lib = lib("vendor/huge");

    let valid_jar = build_jar(&[("v/core.cljs", b"(ns v.core)\n")]);
    let valid_pom = build_pom("vendor", "ok", "1.0.0");

    let mut routes = HashMap::new();

    // 1. Remote .sha256 mismatch
    let bad_sha256_rel = maven_jar_relative_path(&bad_sha256_lib, "1.0.0").unwrap();
    routes.insert(
        format!("/{bad_sha256_rel}"),
        FixtureResponse::Ok {
            body: valid_jar.clone(),
            delay: None,
        },
    );
    routes.insert(
        format!("/{bad_sha256_rel}.sha256"),
        FixtureResponse::Ok {
            body: format!("{}\n", "0".repeat(64)).into_bytes(),
            delay: None,
        },
    );

    // 2. Remote .sha1 mismatch (with .sha256 absent -> 404)
    let bad_sha1_rel = maven_jar_relative_path(&bad_sha1_lib, "1.0.0").unwrap();
    routes.insert(
        format!("/{bad_sha1_rel}"),
        FixtureResponse::Ok {
            body: valid_jar.clone(),
            delay: None,
        },
    );
    routes.insert(
        format!("/{bad_sha1_rel}.sha1"),
        FixtureResponse::Ok {
            body: format!("{}\n", "f".repeat(40)).into_bytes(),
            delay: None,
        },
    );

    // 3. Malformed remote checksum file (e.g. HTML error page returned as 200)
    let malformed_ck_rel = maven_pom_relative_path(&malformed_ck_lib, "1.0.0").unwrap();
    routes.insert(
        format!("/{malformed_ck_rel}"),
        FixtureResponse::Ok {
            body: valid_pom.clone(),
            delay: None,
        },
    );
    routes.insert(
        format!("/{malformed_ck_rel}.sha1"),
        FixtureResponse::Ok {
            body: b"<html><body>proxy error</body></html>".to_vec(),
            delay: None,
        },
    );

    // 4. Corrupt JAR (HTML page with 200 OK and no checksum files)
    let bad_jar_rel = maven_jar_relative_path(&bad_jar_lib, "1.0.0").unwrap();
    routes.insert(
        format!("/{bad_jar_rel}"),
        FixtureResponse::Ok {
            body: b"<html><body>not a jar archive at all</body></html>".to_vec(),
            delay: None,
        },
    );

    // 5. Corrupt POM (truncated XML with 200 OK and no checksum files)
    let bad_pom_rel = maven_pom_relative_path(&bad_pom_lib, "1.0.0").unwrap();
    routes.insert(
        format!("/{bad_pom_rel}"),
        FixtureResponse::Ok {
            body: b"<?xml version=\"1.0\"?><project><artifactId>truncated".to_vec(),
            delay: None,
        },
    );

    // 6. Oversized JAR
    let huge_rel = maven_jar_relative_path(&huge_lib, "1.0.0").unwrap();
    routes.insert(
        format!("/{huge_rel}"),
        FixtureResponse::Ok {
            body: build_jar(&[("big.cljs", &vec![b'a'; 2048])]),
            delay: None,
        },
    );

    let server = HttpsFixtureRepo::start("central", routes);
    let resolver = MavenResolver::new(&cache)
        .with_repositories(vec![server.repository()])
        .with_root_cert_der(server.cert_der())
        .with_max_artifact_bytes(1024);

    for (library, kind, expected_substr) in [
        (
            &bad_sha256_lib,
            MavenArtifactKind::Jar,
            "sha256 checksum mismatch",
        ),
        (
            &bad_sha1_lib,
            MavenArtifactKind::Jar,
            "sha1 checksum mismatch",
        ),
        (
            &malformed_ck_lib,
            MavenArtifactKind::Pom,
            "malformed sha1 checksum",
        ),
        (&bad_jar_lib, MavenArtifactKind::Jar, "ZIP"),
        (&bad_pom_lib, MavenArtifactKind::Pom, "truncated"),
    ] {
        let err = resolver.fetch_artifact(library, "1.0.0", kind).unwrap_err();
        assert!(
            matches!(err.kind(), MavenResolveErrorKind::CorruptArtifact { .. }),
            "expected CorruptArtifact for {library}, got {err:?}"
        );
        assert!(
            err.to_string().contains(expected_substr),
            "expected {expected_substr:?} in {err}"
        );
        let target = resolver
            .cached_artifact_path(library, "1.0.0", kind)
            .unwrap();
        assert!(
            !target.exists(),
            "corrupt artifact must never be published: {library}"
        );
        assert!(!MavenResolver::provenance_path_for(&target).exists());
        assert!(list_temp_files(target.parent().unwrap()).is_empty());
    }

    let huge_err = resolver.fetch_jar(&huge_lib, "1.0.0").unwrap_err();
    assert!(
        matches!(
            huge_err.kind(),
            MavenResolveErrorKind::ArtifactTooLarge { .. }
        ),
        "expected ArtifactTooLarge, got {huge_err:?}"
    );
    let huge_target = resolver
        .cached_artifact_path(&huge_lib, "1.0.0", MavenArtifactKind::Jar)
        .unwrap();
    assert!(!huge_target.exists());
    assert!(list_temp_files(huge_target.parent().unwrap()).is_empty());
}

// ---------------------------------------------------------------------------
// 7. Corrupt ~/.m2 entries and corrupt/incomplete isolated cache recovery

#[test]
fn rejects_corrupt_m2_and_recovers_from_corrupt_or_incomplete_cache() {
    let tmp = TempDir::new("maven-corrupt-local");
    let cache = tmp.join("cache");
    let m2_repo = tmp.join("m2-repository");

    let target_lib = lib("acme/corrupt-check");
    let version = "2.1.0";
    let jar_rel = maven_jar_relative_path(&target_lib, version).unwrap();
    let good_jar = build_jar(&[("acme/core.cljs", b"(ns acme.core)\n(def v 210)\n")]);

    // 1. Place a corrupt JAR (bad .sha1) in ~/.m2/repository.
    let m2_jar = m2_repo.join(&jar_rel);
    write_file(&m2_jar, &good_jar);
    write_file(
        &m2_repo.join(format!("{jar_rel}.sha1")),
        format!("{}\n", "1".repeat(40)).as_bytes(),
    );

    // Offline lookup must reject the corrupt ~/.m2 entry (never reuse it!).
    let offline_m2 = MavenResolver::new(&cache)
        .with_m2_repo(&m2_repo)
        .with_repositories(vec![]);
    let err = offline_m2.fetch_jar(&target_lib, version).unwrap_err();
    assert!(
        matches!(err.kind(), MavenResolveErrorKind::CorruptArtifact { .. }),
        "offline resolver must reject corrupt ~/.m2 entry, got {err:?}"
    );

    // Online lookup ignores the corrupt ~/.m2 entry, fetches valid JAR via
    // HTTPS, publishes into isolated cache, and leaves ~/.m2 untouched.
    let mut routes = HashMap::new();
    insert_artifact_with_checksums(&mut routes, &jar_rel, good_jar.clone(), true, false);
    let server = HttpsFixtureRepo::start("central", routes);

    let online = MavenResolver::new(&cache)
        .with_m2_repo(&m2_repo)
        .with_repositories(vec![server.repository()])
        .with_root_cert_der(server.cert_der());
    let fetched = online
        .fetch_jar(&target_lib, version)
        .expect("fetch valid JAR when ~/.m2 entry is corrupt");
    assert_eq!(fetched.cache_status, CacheStatus::Fetched);
    assert_eq!(fs::read(&fetched.path).unwrap(), good_jar);

    // Warm offline lookup now hits the isolated cache BEFORE ~/.m2!
    let hit = offline_m2
        .fetch_jar(&target_lib, version)
        .expect("warm offline run hits valid isolated cache even with corrupt ~/.m2");
    assert_eq!(hit.cache_status, CacheStatus::CacheHit);

    // 2. Corrupt the cached JAR bytes on disk + leave a stale `.tmp-*` file.
    let mut tampered = good_jar.clone();
    tampered[0] ^= 0xff;
    write_file(&fetched.path, &tampered);
    let stale_tmp = fetched
        .path
        .parent()
        .unwrap()
        .join(format!(".tmp-corrupt-check-{version}.jar-99999-0"));
    write_file(&stale_tmp, b"partial-crash");

    let offline_tampered = MavenResolver::new(&cache).with_repositories(vec![]);
    let tamper_err = offline_tampered
        .fetch_jar(&target_lib, version)
        .unwrap_err();
    assert!(
        matches!(
            tamper_err.kind(),
            MavenResolveErrorKind::CorruptArtifact { .. }
        ),
        "tampered cached JAR must fail SHA-256 verification offline, got {tamper_err:?}"
    );

    // Online run repairs the tampered cache entry atomically and removes stale temps.
    let repaired = online
        .fetch_jar(&target_lib, version)
        .expect("repair tampered cached JAR from HTTPS");
    assert_eq!(repaired.cache_status, CacheStatus::Fetched);
    assert_eq!(fs::read(&repaired.path).unwrap(), good_jar);
    assert!(!stale_tmp.exists(), "stale temp file should be cleaned up");

    // 3. Delete .provenance to simulate an interrupted publish (orphan file).
    let prov_path = repaired.provenance_path.as_ref().unwrap();
    fs::remove_file(prov_path).unwrap();
    let orphan_err = offline_tampered
        .fetch_jar(&target_lib, version)
        .unwrap_err();
    assert!(
        matches!(
            orphan_err.kind(),
            MavenResolveErrorKind::CorruptArtifact { .. }
        ),
        "cached file missing .provenance must not be treated as a cache hit, got {orphan_err:?}"
    );

    let repaired_again = online
        .fetch_jar(&target_lib, version)
        .expect("repair orphan artifact missing provenance");
    assert_eq!(repaired_again.cache_status, CacheStatus::Fetched);
    assert_eq!(
        offline_tampered
            .fetch_jar(&target_lib, version)
            .expect("repaired artifact serves offline")
            .cache_status,
        CacheStatus::CacheHit
    );
}

// ---------------------------------------------------------------------------
// 8. Partial downloads (truncated Content-Length & truncated chunked stream)

#[test]
fn rejects_partial_downloads_and_cleans_up_temp_files() {
    let tmp = TempDir::new("maven-partial");
    let cache = tmp.join("cache");

    let cl_lib = lib("vendor/truncated-cl");
    let chunked_lib = lib("vendor/truncated-chunked");
    let version = "1.0.0";
    let cl_rel = maven_jar_relative_path(&cl_lib, version).unwrap();
    let chunked_rel = maven_jar_relative_path(&chunked_lib, version).unwrap();
    let full_jar = build_jar(&[("vendor/core.cljs", &vec![b'x'; 2048])]);

    let mut bad_routes = HashMap::new();
    bad_routes.insert(
        format!("/{cl_rel}"),
        FixtureResponse::TruncatedContentLength {
            declared_len: full_jar.len(),
            sent: full_jar[..128].to_vec(),
        },
    );
    bad_routes.insert(
        format!("/{chunked_rel}"),
        FixtureResponse::TruncatedChunked {
            chunk: full_jar[..128].to_vec(),
        },
    );
    let bad_server = HttpsFixtureRepo::start("central", bad_routes);

    let bad_resolver = MavenResolver::new(&cache)
        .with_repositories(vec![bad_server.repository()])
        .with_root_cert_der(bad_server.cert_der());

    // 1. Truncated Content-Length download fails as PartialDownload and publishes nothing.
    let cl_err = bad_resolver.fetch_jar(&cl_lib, version).unwrap_err();
    match cl_err.kind() {
        MavenResolveErrorKind::PartialDownload {
            expected_bytes,
            received_bytes,
            ..
        } => {
            assert_eq!(*expected_bytes, Some(full_jar.len() as u64));
            assert!(*received_bytes < full_jar.len() as u64);
        }
        other => panic!("expected PartialDownload for truncated Content-Length, got {other:?}"),
    }
    let cl_target = bad_resolver
        .cached_artifact_path(&cl_lib, version, MavenArtifactKind::Jar)
        .unwrap();
    assert!(
        !cl_target.exists(),
        "partial download must never be published"
    );
    assert!(!MavenResolver::provenance_path_for(&cl_target).exists());
    assert!(
        list_temp_files(cl_target.parent().unwrap()).is_empty(),
        "staging temp file must be removed on partial download"
    );

    // 2. Truncated chunked download fails as PartialDownload and publishes nothing.
    let chunked_err = bad_resolver.fetch_jar(&chunked_lib, version).unwrap_err();
    assert!(
        matches!(
            chunked_err.kind(),
            MavenResolveErrorKind::PartialDownload { .. }
        ),
        "expected PartialDownload for truncated chunked body, got {chunked_err:?}"
    );
    let chunked_target = bad_resolver
        .cached_artifact_path(&chunked_lib, version, MavenArtifactKind::Jar)
        .unwrap();
    assert!(!chunked_target.exists());
    assert!(!MavenResolver::provenance_path_for(&chunked_target).exists());
    assert!(list_temp_files(chunked_target.parent().unwrap()).is_empty());

    bad_server.shutdown();

    // 3. Subsequent retry against a healthy server succeeds cleanly.
    let mut good_routes = HashMap::new();
    insert_artifact_with_checksums(&mut good_routes, &cl_rel, full_jar.clone(), true, false);
    let good_server = HttpsFixtureRepo::start("central", good_routes);

    let good_resolver = MavenResolver::new(&cache)
        .with_repositories(vec![good_server.repository()])
        .with_root_cert_der(good_server.cert_der());
    let recovered = good_resolver
        .fetch_jar(&cl_lib, version)
        .expect("retry after partial download succeeds");
    assert_eq!(recovered.cache_status, CacheStatus::Fetched);
    assert_eq!(fs::read(&recovered.path).unwrap(), full_jar);
}

// ---------------------------------------------------------------------------
// 9. Concurrent fetches serialize cleanly and publish atomically

#[test]
fn handles_concurrent_fetches_atomically_without_duplicate_downloads() {
    let tmp = TempDir::new("maven-concurrent");
    let cache = tmp.join("cache");

    let shared_lib = lib("acme/concurrent");
    let version = "4.0.0";
    let pom_rel = maven_pom_relative_path(&shared_lib, version).unwrap();
    let jar_rel = maven_jar_relative_path(&shared_lib, version).unwrap();
    let pom_bytes = build_pom("acme", "concurrent", version);
    let jar_bytes = build_jar(&[("acme/concurrent.cljs", b"(ns acme.concurrent)\n(def n 8)\n")]);

    let mut routes = HashMap::new();
    routes.insert(
        format!("/{pom_rel}"),
        FixtureResponse::Ok {
            body: pom_bytes.clone(),
            delay: Some(Duration::from_millis(25)),
        },
    );
    routes.insert(
        format!("/{pom_rel}.sha256"),
        FixtureResponse::Ok {
            body: format!("{}\n", sha256_hex_of(&pom_bytes)).into_bytes(),
            delay: None,
        },
    );
    routes.insert(
        format!("/{jar_rel}"),
        FixtureResponse::Ok {
            body: jar_bytes.clone(),
            delay: Some(Duration::from_millis(25)),
        },
    );
    routes.insert(
        format!("/{jar_rel}.sha1"),
        FixtureResponse::Ok {
            body: format!("{}\n", sha1_hex_of(&jar_bytes)).into_bytes(),
            delay: None,
        },
    );

    let server = HttpsFixtureRepo::start("central", routes);
    let resolver = Arc::new(
        MavenResolver::new(&cache)
            .with_repositories(vec![server.repository()])
            .with_root_cert_der(server.cert_der()),
    );

    let threads = 8;
    let barrier = Arc::new(Barrier::new(threads));
    let mut handles = Vec::with_capacity(threads);

    for _ in 0..threads {
        let resolver = Arc::clone(&resolver);
        let barrier = Arc::clone(&barrier);
        let shared_lib = shared_lib.clone();
        handles.push(thread::spawn(move || {
            barrier.wait();
            resolver
                .resolve_release(
                    &shared_lib,
                    &MavenCoordinate {
                        version: version.to_owned(),
                    },
                )
                .expect("concurrent Maven resolve succeeds")
        }));
    }

    let results: Vec<_> = handles
        .into_iter()
        .map(|h| h.join().expect("worker thread"))
        .collect();

    let expected_pom_sha = sha256_hex_of(&pom_bytes);
    let expected_jar_sha = sha256_hex_of(&jar_bytes);
    let mut jar_fetches = 0usize;
    for res in &results {
        assert_eq!(res.pom.provenance.sha256, expected_pom_sha);
        assert_eq!(res.jar.provenance.sha256, expected_jar_sha);
        assert_eq!(fs::read(&res.jar.path).unwrap(), jar_bytes);
        if res.jar.cache_status == CacheStatus::Fetched {
            jar_fetches += 1;
        }
    }

    assert_eq!(
        jar_fetches, 1,
        "per-artifact lock + double-check should fetch the JAR exactly once across {threads} threads"
    );
    let jar_requests = server
        .recorded_requests()
        .into_iter()
        .filter(|path| path == &format!("/{jar_rel}"))
        .count();
    assert_eq!(jar_requests, 1, "server should receive exactly one JAR GET");

    let artifact_dir = results[0].jar.path.parent().unwrap();
    assert!(list_temp_files(artifact_dir).is_empty());
}
