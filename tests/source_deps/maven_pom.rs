//! Integration tests for transitive Maven POM resolution:
//! - POM-only parent inheritance chains, property interpolation and overrides,
//!   managed versions, and BOM imports (`<scope>import</scope><type>pom</type>`)
//! - Compile and runtime edges, omission of optional/test/provided edges, and
//!   skipping `org.clojure/clojure` and `org.clojure/clojurescript` infrastructure
//! - Exact, managed, and wildcard (`*`) exclusions carried per path into
//!   dependency graph resolution, conflict reporting, and root-pin overrides
//! - POM-only aggregator artifacts and OSGi `bundle` packaging
//! - Cycles (Maven dependency cycles, parent POM cycles, BOM cycles, property
//!   cycles), unresolved versions/properties, dynamic versions, and unsupported
//!   metadata
//! - Security invariants: never executing plugins, never reading parent
//!   `<relativePath>` from disk, never expanding DTD entities, and never
//!   contacting arbitrary `<repositories>` / `<pluginRepositories>` URLs.

use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use light_cljs::{
    MacroHost, compile_namespace_with_macros,
    dependency_graph::{GraphResolveErrorKind, ResolvedCoordinate},
    evaluator::{Evaluator, EvaluatorOptions},
    library_manifest::LibraryName,
    maven_pom::{
        MavenPomFetcher, PomArtifactType, PomCoordinate, PomDependencyScope, PomErrorKind,
        PomPackaging, PomResolver, parse_pom_str,
    },
    maven_resolver::{
        MavenRepository, MavenResolver, maven_jar_relative_path, maven_pom_relative_path,
    },
    sha256,
    source_deps::{MetadataLoadError, ResolveError, ResolveOptions, resolve_manifest_with_options},
};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

use crate::temp_dir::TempDir;

// ---------------------------------------------------------------------------
// Fixture builders (JAR, isolated ~/.m2, local HTTPS fixture repository)

fn lib(name: &str) -> LibraryName {
    LibraryName::parse(name).expect("valid library name")
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(path, bytes).expect("write fixture file");
}

fn build_jar(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for (name, data) in entries {
        let local_offset = out.len() as u32;
        let name_bytes = name.as_bytes();
        let mut hasher = crc32fast::Hasher::new();
        hasher.update(data);
        let crc = hasher.finalize();
        let size = data.len() as u32;

        out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        central.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        central.extend_from_slice(&((3u16 << 8) | 20).to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&(0o100644u32 << 16).to_le_bytes());
        central.extend_from_slice(&local_offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    let count = entries.len() as u16;
    out.extend_from_slice(&central);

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

fn install_m2_pom(m2_dir: &Path, library: &str, version: &str, pom_xml: &str) {
    let coord = lib(library);
    let rel = maven_pom_relative_path(&coord, version).expect("valid pom path");
    write_bytes(&m2_dir.join(rel), pom_xml.as_bytes());
}

fn install_m2_artifact(
    m2_dir: &Path,
    library: &str,
    version: &str,
    pom_xml: &str,
    jar_entries: &[(&str, &[u8])],
) {
    install_m2_pom(m2_dir, library, version, pom_xml);
    let coord = lib(library);
    let jar_rel = maven_jar_relative_path(&coord, version).expect("valid jar path");
    write_bytes(&m2_dir.join(jar_rel), &build_jar(jar_entries));
}

fn simple_pom(group: &str, artifact: &str, version: &str, deps_xml: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>{group}</groupId>
  <artifactId>{artifact}</artifactId>
  <version>{version}</version>
  <dependencies>
    {deps_xml}
  </dependencies>
</project>
"#
    )
}

fn offline_options(cache_dir: &Path, m2_dir: &Path) -> ResolveOptions {
    ResolveOptions::new().with_maven_resolver(
        MavenResolver::new(cache_dir)
            .with_m2_repo(m2_dir)
            .with_repositories(vec![]),
    )
}

fn eval_namespace(roots: &[std::path::PathBuf], ns: &str) -> String {
    let mut host = MacroHost::new();
    let js = compile_namespace_with_macros(ns, roots, &mut host).expect("compile namespace");
    let evaluator = Evaluator::new(EvaluatorOptions::default()).expect("create evaluator");
    let val = evaluator
        .evaluate_unit(&format!("() => ({js}\n)"))
        .expect("evaluate js");
    evaluator.string(val).expect("string result")
}

// ---------------------------------------------------------------------------
// Minimal local HTTPS fixture Maven repository server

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
    fn start(name: &str, files: HashMap<String, Vec<u8>>) -> Self {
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

        let mut routes = HashMap::new();
        for (rel, bytes) in files {
            let path = if rel.starts_with('/') {
                rel
            } else {
                format!("/{rel}")
            };
            let digest = sha256::hex(&sha256::digest(&bytes));
            routes.insert(format!("{path}.sha256"), digest.into_bytes());
            routes.insert(path, bytes);
        }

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

    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

impl Drop for HttpsFixtureRepo {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn handle_tls_client(
    stream: TcpStream,
    server_config: Arc<ServerConfig>,
    routes: &HashMap<String, Vec<u8>>,
    requests: &Arc<Mutex<Vec<String>>>,
) -> std::io::Result<()> {
    let conn = ServerConnection::new(server_config).map_err(std::io::Error::other)?;
    let tls = StreamOwned::new(conn, stream);
    let mut reader = BufReader::new(tls);

    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let path = request_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .to_owned();
    requests.lock().unwrap().push(path.clone());

    loop {
        let mut header = String::new();
        let n = reader.read_line(&mut header)?;
        if n == 0 || header == "\r\n" || header == "\n" {
            break;
        }
    }

    let mut tls = reader.into_inner();
    if let Some(body) = routes.get(&path) {
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        tls.write_all(head.as_bytes())?;
        tls.write_all(body)?;
    } else {
        let body = b"not found";
        let head = format!(
            "HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        tls.write_all(head.as_bytes())?;
        tls.write_all(body)?;
    }
    tls.flush()
}

// ---------------------------------------------------------------------------
// 1. Starter fixture: managed property from POM-only parent into compile edge,
//    multi-level inheritance, property overrides, chained interpolation, BOMs

#[test]
fn resolves_pom_only_parent_chain_properties_overrides_and_bom_imports() {
    let dir = TempDir::new("pom-inheritance-bom");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");

    // Create a fake local relativePath POM on disk that must NEVER be read.
    let trap_dir = dir.join("trap-relative-parent");
    write_bytes(&trap_dir.join("pom.xml"), b"<not-valid-xml-trap");

    // Grandparent POM-only artifact (no JAR exists!).
    install_m2_pom(
        &m2_dir,
        "acme/grandparent",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId>
  <artifactId>grandparent</artifactId>
  <version>1.0.0</version>
  <packaging>pom</packaging>
  <properties>
    <util.major>2</util.major>
    <util.minor>1</util.minor>
    <util.version>${util.major}.${util.minor}.0</util.version>
    <unused.env.prop>${env.NONEXISTENT_BUILD_VAR}</unused.env.prop>
    <unused.basedir>${project.basedir}/target</unused.basedir>
  </properties>
  <dependencyManagement>
    <dependencies>
      <dependency>
        <groupId>acme</groupId>
        <artifactId>util</artifactId>
        <version>${util.version}</version>
      </dependency>
      <dependency>
        <groupId>acme</groupId>
        <artifactId>unused-managed</artifactId>
        <version>${missing.unused.version}</version>
        <classifier>${os.detected.classifier}</classifier>
      </dependency>
    </dependencies>
  </dependencyManagement>
  <dependencies>
    <dependency>
      <groupId>acme</groupId>
      <artifactId>inherited-dep</artifactId>
      <version>0.5.0</version>
    </dependency>
    <dependency>
      <groupId>acme</groupId>
      <artifactId>overridden-to-test</artifactId>
      <version>0.1.0</version>
    </dependency>
  </dependencies>
</project>"#,
    );

    // Imported BOM (POM-only, no JAR!). Its ${project.version} must evaluate
    // to 3.4.5 (the BOM's version), NOT the child's version.
    install_m2_pom(
        &m2_dir,
        "acme/suite-bom",
        "3.4.5",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId>
  <artifactId>suite-bom</artifactId>
  <version>3.4.5</version>
  <packaging>pom</packaging>
  <dependencyManagement>
    <dependencies>
      <dependency>
        <groupId>acme</groupId>
        <artifactId>bom-lib</artifactId>
        <version>${project.version}</version>
      </dependency>
      <dependency>
        <groupId>acme</groupId>
        <artifactId>util</artifactId>
        <version>9.9.9</version>
      </dependency>
    </dependencies>
  </dependencyManagement>
</project>"#,
    );

    // Parent POM-only artifact inheriting from grandparent, importing suite-bom,
    // and providing managed scope=runtime and managed exclusions for helper.
    install_m2_pom(
        &m2_dir,
        "acme/parent",
        "2.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <parent>
    <groupId>acme</groupId>
    <artifactId>grandparent</artifactId>
    <version>1.0.0</version>
    <relativePath>../trap-relative-parent/pom.xml</relativePath>
  </parent>
  <artifactId>parent</artifactId>
  <version>2.0.0</version>
  <packaging>pom</packaging>
  <properties>
    <bom.ver>3.4.5</bom.ver>
  </properties>
  <dependencyManagement>
    <dependencies>
      <dependency>
        <groupId>acme</groupId>
        <artifactId>suite-bom</artifactId>
        <version>${bom.ver}</version>
        <type>pom</type>
        <scope>import</scope>
      </dependency>
      <dependency>
        <groupId>acme</groupId>
        <artifactId>util</artifactId>
        <version>${util.version}</version>
      </dependency>
    </dependencies>
  </dependencyManagement>
</project>"#,
    );

    // Child library: omits <groupId> (inherited) and <packaging> (defaults to jar,
    // NOT pom), overrides <util.minor> to 2 so managed util resolves to 2.2.0,
    // overrides grandparent's overridden-to-test to test scope, uses bom-lib
    // without version (gets 3.4.5 from BOM), and uses runtime scope on runtime-lib.
    install_m2_artifact(
        &m2_dir,
        "acme/child",
        "2.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <parent>
    <groupId>acme</groupId>
    <artifactId>parent</artifactId>
    <version>2.0.0</version>
    <relativePath>../trap-relative-parent/pom.xml</relativePath>
  </parent>
  <artifactId>child</artifactId>
  <properties>
    <util.minor>2</util.minor>
  </properties>
  <dependencies>
    <dependency>
      <groupId>${project.groupId}</groupId>
      <artifactId>util</artifactId>
    </dependency>
    <dependency>
      <groupId>acme</groupId>
      <artifactId>bom-lib</artifactId>
    </dependency>
    <dependency>
      <groupId>acme</groupId>
      <artifactId>runtime-lib</artifactId>
      <version>${project.parent.version}</version>
      <scope>runtime</scope>
    </dependency>
    <dependency>
      <groupId>acme</groupId>
      <artifactId>overridden-to-test</artifactId>
      <version>0.1.0</version>
      <scope>test</scope>
    </dependency>
  </dependencies>
</project>"#,
        &[(
            "acme/child.cljs",
            b"(ns acme.child (:require [acme.util :as u] [acme.bom-lib :as b] [acme.runtime-lib :as r] [acme.inherited :as i]))\n\
              (defn summary [] (str (u/tag) \"+\" (b/tag) \"+\" (r/tag) \"+\" (i/tag)))\n",
        )],
    );

    install_m2_artifact(
        &m2_dir,
        "acme/util",
        "2.2.0",
        &simple_pom("acme", "util", "2.2.0", ""),
        &[(
            "acme/util.cljs",
            b"(ns acme.util) (defn tag [] \"u2.2.0\")\n",
        )],
    );
    install_m2_artifact(
        &m2_dir,
        "acme/bom-lib",
        "3.4.5",
        &simple_pom("acme", "bom-lib", "3.4.5", ""),
        &[(
            "acme/bom_lib.cljs",
            b"(ns acme.bom-lib) (defn tag [] \"bom3.4.5\")\n",
        )],
    );
    install_m2_artifact(
        &m2_dir,
        "acme/runtime-lib",
        "2.0.0",
        &simple_pom("acme", "runtime-lib", "2.0.0", ""),
        &[(
            "acme/runtime_lib.cljs",
            b"(ns acme.runtime-lib) (defn tag [] \"rt2.0.0\")\n",
        )],
    );
    install_m2_artifact(
        &m2_dir,
        "acme/inherited-dep",
        "0.5.0",
        &simple_pom("acme", "inherited-dep", "0.5.0", ""),
        &[(
            "acme/inherited.cljs",
            b"(ns acme.inherited) (defn tag [] \"inh0.5.0\")\n",
        )],
    );

    let app_dir = dir.join("app");
    write_bytes(
        &app_dir.join("deps.edn"),
        b"{:paths [\"src\"] :deps {acme/child {:mvn/version \"2.0.0\"}}}\n",
    );
    write_bytes(
        &app_dir.join("src/app/main.cljs"),
        b"(ns app.main (:require [acme.child :as c]))\n(c/summary)\n",
    );

    let resolved = resolve_manifest_with_options(
        &app_dir.join("deps.edn"),
        &offline_options(&cache_dir, &m2_dir),
    )
    .expect("resolve transitive Maven graph");

    let selected: Vec<String> = resolved
        .graph
        .libraries()
        .iter()
        .map(|l| format!("{}={}", l.library, l.coordinate))
        .collect();
    assert_eq!(
        selected,
        vec![
            "acme/child={:mvn/version \"2.0.0\"}",
            "acme/bom-lib={:mvn/version \"3.4.5\"}",
            "acme/inherited-dep={:mvn/version \"0.5.0\"}",
            "acme/runtime-lib={:mvn/version \"2.0.0\"}",
            "acme/util={:mvn/version \"2.2.0\"}",
        ]
    );
    assert_eq!(
        eval_namespace(resolved.source_roots(), "app.main"),
        "u2.2.0+bom3.4.5+rt2.0.0+inh0.5.0"
    );
}

// ---------------------------------------------------------------------------
// 2. Representative Clojars library, scope/optional filtering, infrastructure
//    skipping, POM-only aggregator, bundle packaging, and rogue-repo/plugin
//    isolation over local HTTPS fixture servers

#[test]
fn skips_infrastructure_and_non_runtime_edges_and_never_contacts_pom_repositories_or_plugins() {
    let dir = TempDir::new("pom-https-isolation");
    let cache_dir = dir.join("cache");
    let plugin_marker = dir.join("plugin-must-not-run");

    // Rogue HTTPS server declared inside POM <repositories> and <pluginRepositories>.
    // It must receive ZERO requests.
    let rogue_repo = HttpsFixtureRepo::start("rogue", HashMap::new());

    // Configured HTTPS repository serving a realistic Clojars-style graph:
    // - org.clojure/pom.contrib:1.2.0 (POM-only parent; no JAR)
    // - org.clojure/tools.reader:1.4.2 (inherits from pom.contrib; JAR)
    // - vendor/bundle-util:1.0.0 (OSGi <packaging>bundle</packaging>; JAR)
    // - vendor/suite:1.0.0 (<packaging>pom</packaging> aggregator; NO JAR!)
    // - vendor/reagent-like:1.2.0 (Leiningen-style POM with rogue <repositories>,
    //   <build><plugins>, org.clojure/clojure, org.clojure/clojurescript,
    //   test/provided/optional deps, exact exclusion, compile + runtime edges)
    let mut files = HashMap::new();
    fn publish_pom(
        files: &mut HashMap<String, Vec<u8>>,
        library: &str,
        version: &str,
        pom: String,
    ) {
        let rel = maven_pom_relative_path(&lib(library), version).unwrap();
        files.insert(rel, pom.into_bytes());
    }
    fn publish_jar(
        files: &mut HashMap<String, Vec<u8>>,
        library: &str,
        version: &str,
        entries: &[(&str, &[u8])],
    ) {
        let rel = maven_jar_relative_path(&lib(library), version).unwrap();
        files.insert(rel, build_jar(entries));
    }

    publish_pom(
        &mut files,
        "org.clojure/pom.contrib",
        "1.2.0",
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>org.clojure</groupId>
  <artifactId>pom.contrib</artifactId>
  <version>1.2.0</version>
  <packaging>pom</packaging>
  <properties>
    <clojure.version>1.11.1</clojure.version>
  </properties>
  <repositories>
    <repository>
      <id>rogue-parent</id>
      <url>{}</url>
    </repository>
  </repositories>
  <pluginRepositories>
    <pluginRepository>
      <id>rogue-plugins</id>
      <url>{}</url>
    </pluginRepository>
  </pluginRepositories>
  <dependencies>
    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojure</artifactId>
      <version>${{clojure.version}}</version>
    </dependency>
  </dependencies>
  <build>
    <plugins>
      <plugin>
        <groupId>org.codehaus.mojo</groupId>
        <artifactId>exec-maven-plugin</artifactId>
        <version>3.1.0</version>
        <configuration>
          <executable>touch</executable>
          <arguments><argument>{}</argument></arguments>
        </configuration>
      </plugin>
    </plugins>
  </build>
  <profiles>
    <profile>
      <id>clojure-1.12</id>
      <dependencies>
        <dependency>
          <groupId>never</groupId>
          <artifactId>inactive-profile-dep</artifactId>
          <version>1.0.0</version>
        </dependency>
      </dependencies>
    </profile>
    <profile>
      <id>default-build-only</id>
      <activation><activeByDefault>true</activeByDefault></activation>
      <build><plugins/></build>
    </profile>
  </profiles>
</project>"#,
            rogue_repo.base_url,
            rogue_repo.base_url,
            plugin_marker.display()
        ),
    );

    publish_pom(
        &mut files,
        "org.clojure/tools.reader",
        "1.4.2",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <parent>
    <groupId>org.clojure</groupId>
    <artifactId>pom.contrib</artifactId>
    <version>1.2.0</version>
  </parent>
  <artifactId>tools.reader</artifactId>
  <version>1.4.2</version>
</project>"#
            .to_owned(),
    );
    publish_jar(
        &mut files,
        "org.clojure/tools.reader",
        "1.4.2",
        &[(
            "clojure/tools/reader.cljs",
            b"(ns clojure.tools.reader) (defn parse-tag [] \"reader-1.4.2\")\n",
        )],
    );

    publish_pom(
        &mut files,
        "vendor/bundle-util",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>vendor</groupId>
  <artifactId>bundle-util</artifactId>
  <version>1.0.0</version>
  <packaging>bundle</packaging>
  <dependencies>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>excluded-transitive</artifactId>
      <version>1.0.0</version>
    </dependency>
  </dependencies>
</project>"#
            .to_owned(),
    );
    publish_jar(
        &mut files,
        "vendor/bundle-util",
        "1.0.0",
        &[(
            "vendor/bundle_util.cljs",
            b"(ns vendor.bundle-util) (defn label [] \"bundle-1.0.0\")\n",
        )],
    );

    publish_pom(
        &mut files,
        "vendor/reagent-like",
        "1.2.0",
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>vendor</groupId>
  <artifactId>reagent-like</artifactId>
  <version>1.2.0</version>
  <repositories>
    <repository>
      <id>rogue-clojars</id>
      <url>{}</url>
    </repository>
  </repositories>
  <dependencies>
    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojure</artifactId>
      <version>[1.10.0,)</version>
    </dependency>
    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>clojurescript</artifactId>
      <version>1.11.132</version>
    </dependency>
    <dependency>
      <groupId>org.clojure</groupId>
      <artifactId>tools.reader</artifactId>
      <version>1.4.2</version>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>bundle-util</artifactId>
      <version>1.0.0</version>
      <scope>runtime</scope>
      <exclusions>
        <exclusion>
          <groupId>vendor</groupId>
          <artifactId>excluded-transitive</artifactId>
        </exclusion>
      </exclusions>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>opt-lib</artifactId>
      <version>1.0.0</version>
      <optional>true</optional>
      <classifier>${{os.detected.classifier}}</classifier>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>test-lib</artifactId>
      <version>1.0.0</version>
      <scope>test</scope>
      <type>test-jar</type>
      <classifier>tests</classifier>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>provided-lib</artifactId>
      <version>${{missing.provided.ver}}</version>
      <scope>provided</scope>
    </dependency>
  </dependencies>
</project>"#,
            rogue_repo.base_url
        ),
    );
    publish_jar(
        &mut files,
        "vendor/reagent-like",
        "1.2.0",
        &[(
            "vendor/reagent_like.cljs",
            b"(ns vendor.reagent-like (:require [clojure.tools.reader :as tr] [vendor.bundle-util :as bu]))\n\
              (defn render [] (str (tr/parse-tag) \"/\" (bu/label)))\n",
        )],
    );

    // POM-only aggregator library depending on vendor/reagent-like (NO JAR!).
    publish_pom(
        &mut files,
        "vendor/suite",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>vendor</groupId>
  <artifactId>suite</artifactId>
  <version>1.0.0</version>
  <packaging>pom</packaging>
  <dependencies>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>reagent-like</artifactId>
      <version>1.2.0</version>
    </dependency>
  </dependencies>
</project>"#
            .to_owned(),
    );

    let configured_repo = HttpsFixtureRepo::start("configured", files);

    let app_dir = dir.join("app");
    write_bytes(
        &app_dir.join("deps.edn"),
        b"{:paths [\"src\"] :deps {vendor/suite {:mvn/version \"1.0.0\"}}}\n",
    );
    write_bytes(
        &app_dir.join("src/app/main.cljs"),
        b"(ns app.main (:require [vendor.reagent-like :as r]))\n(r/render)\n",
    );

    let maven_resolver = MavenResolver::new(&cache_dir)
        .without_m2_repo()
        .with_repositories(vec![configured_repo.repository()])
        .with_root_cert_der(configured_repo.cert_der.clone())
        .with_root_cert_der(rogue_repo.cert_der.clone());
    let options = ResolveOptions::new().with_maven_resolver(maven_resolver.clone());

    let resolved = resolve_manifest_with_options(&app_dir.join("deps.edn"), &options)
        .expect("resolve representative Clojars graph");

    // Verify rogue repository was NEVER contacted and plugin never ran.
    assert!(
        rogue_repo.requests().is_empty(),
        "POM-declared repository must never be contacted: {:?}",
        rogue_repo.requests()
    );
    assert!(!plugin_marker.exists(), "POM plugins must never execute");

    // Verify POM-only parent, POM-only aggregator JARs, skipped infrastructure,
    // omitted optional/test/provided edges, and excluded deps were NEVER requested.
    let reqs = configured_repo.requests();
    for forbidden in [
        "pom.contrib-1.2.0.jar",
        "suite-1.0.0.jar",
        "org/clojure/clojure/",
        "org/clojure/clojurescript/",
        "opt-lib",
        "test-lib",
        "provided-lib",
        "excluded-transitive",
        "inactive-profile-dep",
    ] {
        assert!(
            !reqs.iter().any(|r| r.contains(forbidden)),
            "unexpected request matching {forbidden:?} in {reqs:?}"
        );
    }

    // Verify selected libraries and skipped infrastructure recording.
    let names: Vec<String> = resolved
        .graph
        .libraries()
        .iter()
        .map(|l| l.library.to_string())
        .collect();
    assert_eq!(
        names,
        vec![
            "vendor/suite",
            "vendor/reagent-like",
            "org.clojure/tools.reader",
            "vendor/bundle-util",
        ]
    );
    assert_eq!(resolved.graph.excluded_edges().len(), 1);
    assert_eq!(
        resolved.graph.excluded_edges()[0].library,
        lib("vendor/excluded-transitive")
    );

    // Verify EffectivePom records skipped org.clojure/clojure & clojurescript.
    let mut pom_resolver = PomResolver::new();
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);
    let reagent_pom = pom_resolver
        .resolve(&mut fetcher, &lib("vendor/reagent-like"), "1.2.0")
        .unwrap();
    let skipped_libs: Vec<LibraryName> = reagent_pom
        .skipped_infrastructure
        .iter()
        .map(|s| s.library.clone())
        .collect();
    assert_eq!(
        skipped_libs,
        vec![lib("org.clojure/clojure"), lib("org.clojure/clojurescript")]
    );

    // Compile and evaluate namespaces from the transitive Maven JARs.
    assert_eq!(
        eval_namespace(resolved.source_roots(), "app.main"),
        "reader-1.4.2/bundle-1.0.0"
    );

    // Warm offline resolution (no remote repositories) hits cache identically.
    let offline_opts = ResolveOptions::new().with_maven_resolver(
        MavenResolver::new(&cache_dir)
            .without_m2_repo()
            .with_repositories(vec![]),
    );
    let warm = resolve_manifest_with_options(&app_dir.join("deps.edn"), &offline_opts)
        .expect("warm offline resolve");
    assert_eq!(warm.source_roots(), resolved.source_roots());
    assert_eq!(warm.graph, resolved.graph);
}

// ---------------------------------------------------------------------------
// 3. Managed exclusions, wildcard exclusions (*/*, group/*, */artifact),
//    per-path scoping, conflicts, and explicit root-pin resolution

#[test]
fn carries_managed_and_wildcard_exclusions_per_path_and_resolves_conflicts_via_pins() {
    let dir = TempDir::new("pom-exclusions-conflicts");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");

    // Parent manages vendor/mid with an exclusion on drop.group/*.
    install_m2_pom(
        &m2_dir,
        "acme/excl-parent",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId>
  <artifactId>excl-parent</artifactId>
  <version>1.0.0</version>
  <packaging>pom</packaging>
  <dependencyManagement>
    <dependencies>
      <dependency>
        <groupId>vendor</groupId>
        <artifactId>mid</artifactId>
        <version>1.0.0</version>
        <exclusions>
          <exclusion>
            <groupId>drop.group</groupId>
            <artifactId>*</artifactId>
          </exclusion>
        </exclusions>
      </dependency>
    </dependencies>
  </dependencyManagement>
</project>"#,
    );

    // Branch A inherits managed exclusion (drop.group/*) and adds */drop-art.
    install_m2_artifact(
        &m2_dir,
        "acme/branch-a",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <parent>
    <groupId>acme</groupId>
    <artifactId>excl-parent</artifactId>
    <version>1.0.0</version>
  </parent>
  <artifactId>branch-a</artifactId>
  <dependencies>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>mid</artifactId>
      <exclusions>
        <exclusion>
          <groupId>*</groupId>
          <artifactId>drop-art</artifactId>
        </exclusion>
      </exclusions>
    </dependency>
    <dependency>
      <groupId>vendor</groupId>
      <artifactId>all-excluded</artifactId>
      <version>1.0.0</version>
      <exclusions>
        <exclusion>
          <groupId>*</groupId>
          <artifactId>*</artifactId>
        </exclusion>
      </exclusions>
    </dependency>
  </dependencies>
</project>"#,
        &[("acme/branch_a.cljs", b"(ns acme.branch-a)\n")],
    );

    // vendor/mid depends on drop.group/one, any.group/drop-art, and vendor/kept.
    install_m2_artifact(
        &m2_dir,
        "vendor/mid",
        "1.0.0",
        &simple_pom(
            "vendor",
            "mid",
            "1.0.0",
            r#"<dependency><groupId>drop.group</groupId><artifactId>one</artifactId><version>1.0.0</version></dependency>
               <dependency><groupId>any.group</groupId><artifactId>drop-art</artifactId><version>1.0.0</version></dependency>
               <dependency><groupId>vendor</groupId><artifactId>kept</artifactId><version>1.0.0</version></dependency>"#,
        ),
        &[("vendor/mid.cljs", b"(ns vendor.mid)\n")],
    );

    // vendor/all-excluded depends on a missing artifact that must never be fetched
    // because branch-a excluded */*.
    install_m2_artifact(
        &m2_dir,
        "vendor/all-excluded",
        "1.0.0",
        &simple_pom(
            "vendor",
            "all-excluded",
            "1.0.0",
            r#"<dependency><groupId>never</groupId><artifactId>missing</artifactId><version>1.0.0</version></dependency>"#,
        ),
        &[("vendor/all_excluded.cljs", b"(ns vendor.all-excluded)\n")],
    );

    install_m2_artifact(
        &m2_dir,
        "vendor/kept",
        "1.0.0",
        &simple_pom("vendor", "kept", "1.0.0", ""),
        &[("vendor/kept.cljs", b"(ns vendor.kept)\n")],
    );

    // 1. With only branch-a: drop.group/one, any.group/drop-art, and never/missing
    //    are all excluded (and never even installed in m2_dir!).
    let app1 = dir.join("app1");
    write_bytes(
        &app1.join("deps.edn"),
        b"{:paths [\"src\"] :deps {acme/branch-a {:mvn/version \"1.0.0\"}}}\n",
    );
    write_bytes(&app1.join("src/app/main.cljs"), b"(ns app.main)\n");

    let resolved1 = resolve_manifest_with_options(
        &app1.join("deps.edn"),
        &offline_options(&cache_dir, &m2_dir),
    )
    .expect("resolve with managed and wildcard exclusions");
    let selected1: Vec<String> = resolved1
        .graph
        .libraries()
        .iter()
        .map(|l| l.library.to_string())
        .collect();
    assert_eq!(
        selected1,
        vec![
            "acme/branch-a",
            "vendor/all-excluded",
            "vendor/mid",
            "vendor/kept",
        ]
    );
    let excluded_names: Vec<String> = resolved1
        .graph
        .excluded_edges()
        .iter()
        .map(|e| e.library.to_string())
        .collect();
    assert_eq!(
        excluded_names,
        vec!["never/missing", "any.group/drop-art", "drop.group/one",]
    );

    // 2. Per-path scoping + version conflict: branch-b also depends on vendor/mid
    //    WITHOUT exclusions, and depends on vendor/kept 2.0.0 (conflicting with
    //    vendor/mid -> vendor/kept 1.0.0).
    install_m2_artifact(
        &m2_dir,
        "drop.group/one",
        "1.0.0",
        &simple_pom("drop.group", "one", "1.0.0", ""),
        &[("drop/one.cljs", b"(ns drop.one)\n")],
    );
    install_m2_artifact(
        &m2_dir,
        "any.group/drop-art",
        "1.0.0",
        &simple_pom("any.group", "drop-art", "1.0.0", ""),
        &[("any/drop_art.cljs", b"(ns any.drop-art)\n")],
    );
    install_m2_artifact(
        &m2_dir,
        "acme/branch-b",
        "1.0.0",
        &simple_pom(
            "acme",
            "branch-b",
            "1.0.0",
            r#"<dependency><groupId>vendor</groupId><artifactId>mid</artifactId><version>1.0.0</version></dependency>
               <dependency><groupId>vendor</groupId><artifactId>kept</artifactId><version>2.0.0</version></dependency>"#,
        ),
        &[("acme/branch_b.cljs", b"(ns acme.branch-b)\n")],
    );
    install_m2_artifact(
        &m2_dir,
        "vendor/kept",
        "2.0.0",
        &simple_pom("vendor", "kept", "2.0.0", ""),
        &[("vendor/kept.cljs", b"(ns vendor.kept) (def v 2)\n")],
    );

    let app2 = dir.join("app2");
    write_bytes(
        &app2.join("deps.edn"),
        b"{:paths [\"src\"] :deps {acme/branch-a {:mvn/version \"1.0.0\"} acme/branch-b {:mvn/version \"1.0.0\"}}}\n",
    );
    write_bytes(&app2.join("src/app/main.cljs"), b"(ns app.main)\n");

    let conflict_err = resolve_manifest_with_options(
        &app2.join("deps.edn"),
        &offline_options(&cache_dir, &m2_dir),
    )
    .unwrap_err();
    match &conflict_err {
        ResolveError::Graph(err) => match err.kind() {
            GraphResolveErrorKind::VersionConflict {
                library,
                first,
                second,
            } => {
                assert_eq!(*library, lib("vendor/kept"));
                assert_eq!(first.coordinate, ResolvedCoordinate::maven("2.0.0"));
                assert_eq!(second.coordinate, ResolvedCoordinate::maven("1.0.0"));
                assert!(
                    first
                        .declared_at
                        .as_ref()
                        .is_some_and(|s| s.file.to_string_lossy().ends_with("branch-b-1.0.0.pom"))
                );
                assert!(
                    second
                        .declared_at
                        .as_ref()
                        .is_some_and(|s| s.file.to_string_lossy().ends_with("mid-1.0.0.pom"))
                );
            }
            other => panic!("expected VersionConflict, got {other:?}"),
        },
        other => panic!("expected Graph error, got {other:?}"),
    }

    // Pinning vendor/kept to 2.0.0 in deps.edn resolves the conflict, AND
    // branch-b's unexcluded path to vendor/mid still brings in drop.group/one
    // and any.group/drop-art even though branch-a excluded them!
    let app3 = dir.join("app3");
    write_bytes(
        &app3.join("deps.edn"),
        b"{:paths [\"src\"] :deps {acme/branch-a {:mvn/version \"1.0.0\"} acme/branch-b {:mvn/version \"1.0.0\"} vendor/kept {:mvn/version \"2.0.0\"}}}\n",
    );
    write_bytes(&app3.join("src/app/main.cljs"), b"(ns app.main)\n");

    let resolved3 = resolve_manifest_with_options(
        &app3.join("deps.edn"),
        &offline_options(&cache_dir, &m2_dir),
    )
    .expect("resolve with root pin");
    assert_eq!(
        resolved3.graph.get(&lib("vendor/kept")).unwrap().coordinate,
        ResolvedCoordinate::maven("2.0.0")
    );
    assert!(resolved3.graph.contains(&lib("drop.group/one")));
    assert!(resolved3.graph.contains(&lib("any.group/drop-art")));
}

// ---------------------------------------------------------------------------
// 4. Cycles: Maven dependency cycle, exclusion-broken cycle, parent POM cycle,
//    BOM import cycle, and property interpolation cycle

#[test]
fn detects_dependency_parent_bom_and_property_cycles() {
    let dir = TempDir::new("pom-cycles");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");
    let opts = offline_options(&cache_dir, &m2_dir);

    // (a) Dependency cycle: cyc/a -> cyc/b -> cyc/a
    install_m2_artifact(
        &m2_dir,
        "cyc/a",
        "1.0.0",
        &simple_pom(
            "cyc",
            "a",
            "1.0.0",
            r#"<dependency><groupId>cyc</groupId><artifactId>b</artifactId><version>1.0.0</version></dependency>"#,
        ),
        &[("cyc/a.cljs", b"(ns cyc.a)\n")],
    );
    install_m2_artifact(
        &m2_dir,
        "cyc/b",
        "1.0.0",
        &simple_pom(
            "cyc",
            "b",
            "1.0.0",
            r#"<dependency><groupId>cyc</groupId><artifactId>a</artifactId><version>1.0.0</version></dependency>"#,
        ),
        &[("cyc/b.cljs", b"(ns cyc.b)\n")],
    );
    let app_dep_cyc = dir.join("app-dep-cyc");
    write_bytes(
        &app_dep_cyc.join("deps.edn"),
        b"{:paths [\"src\"] :deps {cyc/a {:mvn/version \"1.0.0\"}}}\n",
    );
    write_bytes(&app_dep_cyc.join("src/app/main.cljs"), b"(ns app.main)\n");
    let dep_cyc_err =
        resolve_manifest_with_options(&app_dep_cyc.join("deps.edn"), &opts).unwrap_err();
    assert!(
        matches!(
            &dep_cyc_err,
            ResolveError::Graph(err) if matches!(err.kind(), GraphResolveErrorKind::Cycle { .. })
        ),
        "expected graph Cycle, got {dep_cyc_err:?}"
    );
    assert!(
        dep_cyc_err.to_string().contains("cyc/a -> cyc/b -> cyc/a"),
        "{dep_cyc_err}"
    );

    // (a2) Breaking the same cycle with an exclusion in cyc/a-safe succeeds!
    install_m2_artifact(
        &m2_dir,
        "cyc/a-safe",
        "1.0.0",
        &simple_pom(
            "cyc",
            "a-safe",
            "1.0.0",
            r#"<dependency>
                 <groupId>cyc</groupId><artifactId>b-safe</artifactId><version>1.0.0</version>
                 <exclusions><exclusion><groupId>cyc</groupId><artifactId>a-safe</artifactId></exclusion></exclusions>
               </dependency>"#,
        ),
        &[("cyc/a_safe.cljs", b"(ns cyc.a-safe)\n")],
    );
    install_m2_artifact(
        &m2_dir,
        "cyc/b-safe",
        "1.0.0",
        &simple_pom(
            "cyc",
            "b-safe",
            "1.0.0",
            r#"<dependency><groupId>cyc</groupId><artifactId>a-safe</artifactId><version>1.0.0</version></dependency>"#,
        ),
        &[("cyc/b_safe.cljs", b"(ns cyc.b-safe)\n")],
    );
    let app_safe = dir.join("app-safe");
    write_bytes(
        &app_safe.join("deps.edn"),
        b"{:paths [\"src\"] :deps {cyc/a-safe {:mvn/version \"1.0.0\"}}}\n",
    );
    write_bytes(&app_safe.join("src/app/main.cljs"), b"(ns app.main)\n");
    let safe_res = resolve_manifest_with_options(&app_safe.join("deps.edn"), &opts)
        .expect("exclusion-broken Maven cycle should resolve");
    assert!(safe_res.graph.contains(&lib("cyc/a-safe")));
    assert!(safe_res.graph.contains(&lib("cyc/b-safe")));

    // (b) Parent POM cycle: pcyc/p1 -> pcyc/p2 -> pcyc/p1
    install_m2_pom(
        &m2_dir,
        "pcyc/p1",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <parent><groupId>pcyc</groupId><artifactId>p2</artifactId><version>1.0.0</version></parent>
  <artifactId>p1</artifactId>
</project>"#,
    );
    install_m2_pom(
        &m2_dir,
        "pcyc/p2",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <parent><groupId>pcyc</groupId><artifactId>p1</artifactId><version>1.0.0</version></parent>
  <artifactId>p2</artifactId>
</project>"#,
    );
    let app_pcyc = dir.join("app-pcyc");
    write_bytes(
        &app_pcyc.join("deps.edn"),
        b"{:paths [\"src\"] :deps {pcyc/p1 {:mvn/version \"1.0.0\"}}}\n",
    );
    write_bytes(&app_pcyc.join("src/app/main.cljs"), b"(ns app.main)\n");
    let pcyc_err = resolve_manifest_with_options(&app_pcyc.join("deps.edn"), &opts).unwrap_err();
    match pcyc_err {
        ResolveError::Graph(err) => match err.into_kind() {
            GraphResolveErrorKind::Metadata {
                source: MetadataLoadError::Pom(pom_err),
                ..
            } => match pom_err.kind() {
                PomErrorKind::ParentCycle { cycle } => {
                    assert_eq!(
                        cycle,
                        &vec![
                            PomCoordinate::new(lib("pcyc/p1"), "1.0.0"),
                            PomCoordinate::new(lib("pcyc/p2"), "1.0.0"),
                            PomCoordinate::new(lib("pcyc/p1"), "1.0.0"),
                        ]
                    );
                }
                other => panic!("expected ParentCycle, got {other:?}"),
            },
            other => panic!("expected Metadata(Pom), got {other:?}"),
        },
        other => panic!("expected Graph error, got {other:?}"),
    }

    // (c) BOM import cycle: bcyc/b1 imports bcyc/b2 which imports bcyc/b1
    install_m2_pom(
        &m2_dir,
        "bcyc/b1",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <groupId>bcyc</groupId><artifactId>b1</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency><groupId>bcyc</groupId><artifactId>b2</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );
    install_m2_pom(
        &m2_dir,
        "bcyc/b2",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <groupId>bcyc</groupId><artifactId>b2</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency><groupId>bcyc</groupId><artifactId>b1</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );
    let maven_resolver = MavenResolver::new(&cache_dir)
        .with_m2_repo(&m2_dir)
        .with_repositories(vec![]);
    let mut pom_resolver = PomResolver::new();
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);
    let bom_err = pom_resolver
        .resolve(&mut fetcher, &lib("bcyc/b1"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(bom_err.kind(), PomErrorKind::BomCycle { .. }),
        "expected BomCycle, got {bom_err:?}"
    );

    // (d) Property interpolation cycle: ${a.ver} -> ${b.ver} -> ${a.ver}
    install_m2_pom(
        &m2_dir,
        "propcyc/lib",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <groupId>propcyc</groupId><artifactId>lib</artifactId><version>1.0.0</version>
  <properties>
    <a.ver>${b.ver}</a.ver>
    <b.ver>${a.ver}</b.ver>
  </properties>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>x</artifactId><version>${a.ver}</version></dependency>
  </dependencies>
</project>"#,
    );
    let prop_err = pom_resolver
        .resolve(&mut fetcher, &lib("propcyc/lib"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(prop_err.kind(), PomErrorKind::PropertyCycle { .. }),
        "expected PropertyCycle, got {prop_err:?}"
    );
}

// ---------------------------------------------------------------------------
// 5. Unresolved versions, unresolved properties, dynamic versions, and
//    unsupported metadata

#[test]
fn rejects_unresolved_versions_properties_dynamic_versions_and_unsupported_metadata() {
    let dir = TempDir::new("pom-errors");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");
    let maven_resolver = MavenResolver::new(&cache_dir)
        .with_m2_repo(&m2_dir)
        .with_repositories(vec![]);
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);

    let resolve_case = |fetcher: &mut MavenPomFetcher<'_>, artifact: &str, xml: &str| {
        let lib_name = format!("bad/{artifact}");
        install_m2_pom(&m2_dir, &lib_name, "1.0.0", xml);
        let mut pom_resolver = PomResolver::new();
        pom_resolver
            .resolve(fetcher, &lib(&lib_name), "1.0.0")
            .unwrap_err()
    };

    // Unresolved version (omitted and not in dependencyManagement)
    let err = resolve_case(
        &mut fetcher,
        "missing-ver",
        &simple_pom(
            "bad",
            "missing-ver",
            "1.0.0",
            r#"<dependency><groupId>acme</groupId><artifactId>leaf</artifactId></dependency>"#,
        ),
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnresolvedVersion { dependency, .. } if *dependency == lib("acme/leaf")),
        "got {err:?}"
    );

    // Unresolved property in active dependency version
    let err = resolve_case(
        &mut fetcher,
        "missing-prop",
        &simple_pom(
            "bad",
            "missing-prop",
            "1.0.0",
            r#"<dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>${no.such.ver}</version></dependency>"#,
        ),
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnresolvedProperty { property, .. } if property == "no.such.ver"),
        "got {err:?}"
    );

    // Unresolved property in <parent><version>
    let err = resolve_case(
        &mut fetcher,
        "parent-prop",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <parent><groupId>bad</groupId><artifactId>p</artifactId><version>${parent.ver}</version></parent>
  <artifactId>parent-prop</artifactId><version>1.0.0</version>
</project>"#,
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnresolvedProperty { property, .. } if property == "parent.ver"),
        "got {err:?}"
    );

    // Dynamic version range, SNAPSHOT, LATEST, RELEASE
    for (name, ver) in [
        ("range-ver", "[1.0.0,2.0.0)"),
        ("snapshot-ver", "1.2.3-SNAPSHOT"),
        ("latest-ver", "LATEST"),
        ("release-ver", "RELEASE"),
    ] {
        let err = resolve_case(
            &mut fetcher,
            name,
            &simple_pom(
                "bad",
                name,
                "1.0.0",
                &format!(
                    r#"<dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>{ver}</version></dependency>"#
                ),
            ),
        );
        assert!(
            matches!(err.kind(), PomErrorKind::UnsupportedVersion { version, .. } if version == ver),
            "case {name}: got {err:?}"
        );
    }

    // Unsupported <modelVersion>
    let err = resolve_case(
        &mut fetcher,
        "model-4-1",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project><modelVersion>4.1.0</modelVersion><groupId>bad</groupId><artifactId>model-4-1</artifactId><version>1.0.0</version></project>"#,
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("modelVersion")),
        "got {err:?}"
    );

    // Unsupported <packaging> (war, aar, maven-plugin)
    for (name, pkg) in [
        ("pkg-war", "war"),
        ("pkg-aar", "aar"),
        ("pkg-plugin", "maven-plugin"),
    ] {
        let err = resolve_case(
            &mut fetcher,
            name,
            &format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<project><modelVersion>4.0.0</modelVersion><groupId>bad</groupId><artifactId>{name}</artifactId><version>1.0.0</version><packaging>{pkg}</packaging></project>"#
            ),
        );
        assert!(
            matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("packaging")),
            "case {name}: got {err:?}"
        );
    }

    // Unsupported <scope> (system, import in <dependencies>, custom)
    for (name, scope) in [
        ("scope-system", "system"),
        ("scope-import", "import"),
        ("scope-custom", "custom"),
    ] {
        let err = resolve_case(
            &mut fetcher,
            name,
            &simple_pom(
                "bad",
                name,
                "1.0.0",
                &format!(
                    r#"<dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>1.0.0</version><scope>{scope}</scope></dependency>"#
                ),
            ),
        );
        assert!(
            matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("scope")),
            "case {name}: got {err:?}"
        );
    }

    // Unsupported <type> on active dependency (test-jar, war)
    let err = resolve_case(
        &mut fetcher,
        "type-war",
        &simple_pom(
            "bad",
            "type-war",
            "1.0.0",
            r#"<dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>1.0.0</version><type>war</type></dependency>"#,
        ),
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("<type>")),
        "got {err:?}"
    );

    // Unsupported <classifier> on active dependency
    let err = resolve_case(
        &mut fetcher,
        "classifier",
        &simple_pom(
            "bad",
            "classifier",
            "1.0.0",
            r#"<dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>1.0.0</version><classifier>natives-linux</classifier></dependency>"#,
        ),
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("classifier")),
        "got {err:?}"
    );

    // Unsupported <scope>import</scope> with <type>jar</type> in <dependencyManagement>
    let err = resolve_case(
        &mut fetcher,
        "bad-bom-import",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <groupId>bad</groupId><artifactId>bad-bom-import</artifactId><version>1.0.0</version>
  <dependencyManagement><dependencies>
    <dependency><groupId>acme</groupId><artifactId>bom</artifactId><version>1.0.0</version><type>jar</type><scope>import</scope></dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("import")),
        "got {err:?}"
    );

    // Unsupported <distributionManagement><relocation>
    let err = resolve_case(
        &mut fetcher,
        "relocated",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <groupId>bad</groupId><artifactId>relocated</artifactId><version>1.0.0</version>
  <distributionManagement>
    <relocation><groupId>new.org</groupId><artifactId>relocated</artifactId></relocation>
  </distributionManagement>
</project>"#,
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("relocation")),
        "got {err:?}"
    );

    // Unsupported active-by-default profile declaring dependencies
    let err = resolve_case(
        &mut fetcher,
        "active-profile",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <groupId>bad</groupId><artifactId>active-profile</artifactId><version>1.0.0</version>
  <profiles>
    <profile>
      <id>default-extra</id>
      <activation><activeByDefault>true</activeByDefault></activation>
      <dependencies>
        <dependency><groupId>acme</groupId><artifactId>extra</artifactId><version>1.0.0</version></dependency>
      </dependencies>
    </profile>
  </profiles>
</project>"#,
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("profile")),
        "got {err:?}"
    );

    // Partial wildcard in <exclusion>
    let err = resolve_case(
        &mut fetcher,
        "partial-wildcard-excl",
        &simple_pom(
            "bad",
            "partial-wildcard-excl",
            "1.0.0",
            r#"<dependency>
                 <groupId>acme</groupId><artifactId>leaf</artifactId><version>1.0.0</version>
                 <exclusions><exclusion><groupId>com.foo*</groupId><artifactId>bar</artifactId></exclusion></exclusions>
               </dependency>"#,
        ),
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("wildcard")),
        "got {err:?}"
    );

    // Invalid <optional> value
    let err = resolve_case(
        &mut fetcher,
        "bad-optional",
        &simple_pom(
            "bad",
            "bad-optional",
            "1.0.0",
            r#"<dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>1.0.0</version><optional>maybe</optional></dependency>"#,
        ),
    );
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("optional")),
        "got {err:?}"
    );

    // Coordinate mismatch between requested coordinate and POM coordinates
    let err = resolve_case(
        &mut fetcher,
        "mismatch",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project><groupId>other</groupId><artifactId>mismatch</artifactId><version>1.0.0</version></project>"#,
    );
    assert!(
        matches!(err.kind(), PomErrorKind::InvalidCoordinate { field, .. } if field.contains("project coordinates")),
        "got {err:?}"
    );

    // Custom DTD entity reference (XXE defense): must never expand
    let xxe = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE project [ <!ENTITY xxe SYSTEM "file:///etc/passwd"> ]>
<project><groupId>bad</groupId><artifactId>xxe</artifactId><version>&xxe;</version></project>"#;
    let err = parse_pom_str(xxe).unwrap_err();
    assert!(
        matches!(err.kind(), PomErrorKind::MalformedXml { reason, .. } if reason.contains("entity")),
        "got {err:?}"
    );
}

// ---------------------------------------------------------------------------
// 6. XML parsing edge cases: prefixed namespaces, comments inside values,
//    CDATA, numeric/predefined character references, UTF-8 BOM

#[test]
fn parses_prefixed_namespaces_cdata_comments_entities_and_utf8_bom() {
    let dir = TempDir::new("pom-xml-details");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");

    install_m2_pom(
        &m2_dir,
        "xml.ns/demo",
        "1.2.3",
        "\u{FEFF}<?xml version='1.0' encoding='UTF-8'?>\n\
         <!-- leading comment -->\n\
         <pom:project xmlns:pom=\"http://maven.apache.org/POM/4.0.0\">\n\
           <pom:modelVersion>4.0.0</pom:modelVersion>\n\
           <pom:groupId>xml.ns</pom:groupId>\n\
           <pom:artifactId>demo</pom:artifactId>\n\
           <pom:version>1.<!-- inline comment -->2&#x2e;<![CDATA[3]]></pom:version>\n\
           <pom:properties>\n\
             <pom:leaf.ver>0.9.1</pom:leaf.ver>\n\
           </pom:properties>\n\
           <pom:dependencies>\n\
             <pom:dependency>\n\
               <pom:groupId>xml.ns</pom:groupId>\n\
               <pom:artifactId>leaf</pom:artifactId>\n\
               <pom:version>${leaf.ver}</pom:version>\n\
               <pom:scope>runtime</pom:scope>\n\
             </pom:dependency>\n\
           </pom:dependencies>\n\
         </pom:project>\n\
         <!-- trailing comment -->",
    );

    let maven_resolver = MavenResolver::new(&cache_dir)
        .with_m2_repo(&m2_dir)
        .with_repositories(vec![]);
    let mut pom_resolver = PomResolver::new();
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);
    let effective = pom_resolver
        .resolve(&mut fetcher, &lib("xml.ns/demo"), "1.2.3")
        .expect("resolve prefixed XML POM");

    assert_eq!(effective.packaging, PomPackaging::Jar);
    assert_eq!(effective.dependencies.len(), 1);
    assert_eq!(effective.dependencies[0].library, lib("xml.ns/leaf"));
    assert_eq!(effective.dependencies[0].version, "0.9.1");
    assert_eq!(effective.dependencies[0].scope, PomDependencyScope::Runtime);
    assert_eq!(
        effective.dependencies[0].artifact_type,
        PomArtifactType::Jar
    );
}

// ---------------------------------------------------------------------------
// 7. Managed scope/optional inheritance, multi-BOM precedence, mixed local +
//    Maven displacement, and end-to-end CLI execution

#[test]
fn handles_managed_scopes_bom_precedence_local_displacement_and_cli_execution() {
    let dir = TempDir::new("pom-mixed-cli");
    let m2_dir = dir.join("m2");
    let deps_cache = dir.join("deps-cache");
    let maven_cache = deps_cache.join("maven");

    // Two BOMs both managing acme/shared: bom-first (1.0.0) must win over bom-second (2.0.0),
    // while child's direct dependencyManagement must win over both for acme/direct-win (3.0.0).
    install_m2_pom(
        &m2_dir,
        "acme/bom-first",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <groupId>acme</groupId><artifactId>bom-first</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency><groupId>acme</groupId><artifactId>shared</artifactId><version>1.0.0</version></dependency>
    <dependency><groupId>acme</groupId><artifactId>direct-win</artifactId><version>1.0.0</version></dependency>
    <dependency><groupId>acme</groupId><artifactId>managed-test</artifactId><version>1.0.0</version><scope>test</scope></dependency>
    <dependency><groupId>acme</groupId><artifactId>managed-opt</artifactId><version>1.0.0</version><optional>true</optional></dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );
    install_m2_pom(
        &m2_dir,
        "acme/bom-second",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <groupId>acme</groupId><artifactId>bom-second</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency><groupId>acme</groupId><artifactId>shared</artifactId><version>2.0.0</version></dependency>
    <dependency><groupId>acme</groupId><artifactId>only-second</artifactId><version>2.5.0</version></dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );

    install_m2_artifact(
        &m2_dir,
        "acme/upstream",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <groupId>acme</groupId><artifactId>upstream</artifactId><version>1.0.0</version>
  <dependencyManagement><dependencies>
    <dependency><groupId>acme</groupId><artifactId>bom-first</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency>
    <dependency><groupId>acme</groupId><artifactId>bom-second</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency>
    <dependency><groupId>acme</groupId><artifactId>direct-win</artifactId><version>3.0.0</version></dependency>
  </dependencies></dependencyManagement>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>shared</artifactId></dependency>
    <dependency><groupId>acme</groupId><artifactId>direct-win</artifactId></dependency>
    <dependency><groupId>acme</groupId><artifactId>only-second</artifactId></dependency>
    <dependency><groupId>acme</groupId><artifactId>managed-test</artifactId></dependency>
    <dependency><groupId>acme</groupId><artifactId>managed-opt</artifactId></dependency>
  </dependencies>
</project>"#,
        &[(
            "acme/upstream.cljs",
            b"(ns acme.upstream (:require [acme.shared :as s] [acme.direct-win :as d] [acme.only-second :as o]))\n\
              (defn report [] (str (s/val) \":\" (d/val) \":\" (o/val)))\n",
        )],
    );

    // Note: acme/shared:1.0.0 is NOT installed in m2_dir because the app pins
    // acme/shared to a :local/root replacement! Resolving must never fetch it.
    install_m2_artifact(
        &m2_dir,
        "acme/direct-win",
        "3.0.0",
        &simple_pom("acme", "direct-win", "3.0.0", ""),
        &[(
            "acme/direct_win.cljs",
            b"(ns acme.direct-win) (defn val [] \"d3\")\n",
        )],
    );
    install_m2_artifact(
        &m2_dir,
        "acme/only-second",
        "2.5.0",
        &simple_pom("acme", "only-second", "2.5.0", ""),
        &[(
            "acme/only_second.cljs",
            b"(ns acme.only-second) (defn val [] \"o2.5\")\n",
        )],
    );

    // Local replacement for acme/shared and local compat wrapper for acme/upstream.
    let local_shared = dir.join("local-shared");
    write_bytes(
        &local_shared.join("src/acme/shared.cljs"),
        b"(ns acme.shared) (defn val [] \"local-shared\")\n",
    );
    let local_compat = dir.join("local-compat");
    write_bytes(
        &local_compat.join("deps.edn"),
        b"{:paths [\"src\"] :deps {acme/upstream {:mvn/version \"1.0.0\"}}}\n",
    );
    write_bytes(
        &local_compat.join("src/acme/compat.cljs"),
        b"(ns acme.compat (:require [acme.upstream :as u])) (defn run [] (u/report))\n",
    );

    let app_dir = dir.join("app");
    write_bytes(
        &app_dir.join("deps.edn"),
        b"{:paths [\"src\"]\n \
           :deps {acme/compat {:local/root \"../local-compat\"}\n \
                  acme/shared {:local/root \"../local-shared\"}}}\n",
    );
    write_bytes(
        &app_dir.join("src/app/main.cljs"),
        b"(ns app.main (:require [acme.compat :as c]))\n(c/run)\n",
    );

    let resolved = resolve_manifest_with_options(
        &app_dir.join("deps.edn"),
        &offline_options(&maven_cache, &m2_dir),
    )
    .expect("resolve mixed local and transitive Maven graph");

    assert!(!resolved.graph.contains(&lib("acme/managed-test")));
    assert!(!resolved.graph.contains(&lib("acme/managed-opt")));
    assert_eq!(
        resolved
            .graph
            .get(&lib("acme/direct-win"))
            .unwrap()
            .coordinate,
        ResolvedCoordinate::maven("3.0.0")
    );
    assert_eq!(
        resolved
            .graph
            .get(&lib("acme/only-second"))
            .unwrap()
            .coordinate,
        ResolvedCoordinate::maven("2.5.0")
    );
    assert_eq!(
        eval_namespace(resolved.source_roots(), "app.main"),
        "local-shared:d3:o2.5"
    );

    // End-to-end CLI invocation with isolated cache + m2.
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(&app_dir)
        .env_remove("LIGHT_CLJS")
        .env("LIGHT_CLJS_DEPS_CACHE", &deps_cache)
        .env("LIGHT_CLJS_M2_REPO", &m2_dir)
        .args(["--deps", "-e", "(require '[acme.compat :as c]) (c/run)"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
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
        "\"local-shared:d3:o2.5\""
    );
}

// ---------------------------------------------------------------------------
// 8. Regression tests for Maven dependencyManagement, non-import type=pom,
//    and activeByDefault profile properties

#[test]
fn preserves_whole_managed_entries_against_imported_bom_and_parent_fields() {
    let dir = TempDir::new("pom-whole-managed-entry");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");

    // Imported BOMs set test scope, optional=true, and exclusions on x and y.
    install_m2_pom(
        &m2_dir,
        "acme/bom-one",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>bom-one</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency>
      <groupId>acme</groupId><artifactId>x</artifactId><version>1.0.0</version>
      <scope>test</scope>
      <optional>true</optional>
      <exclusions><exclusion><groupId>drop</groupId><artifactId>from-bom</artifactId></exclusion></exclusions>
    </dependency>
    <dependency>
      <groupId>acme</groupId><artifactId>y</artifactId><version>1.0.0</version>
    </dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );
    install_m2_pom(
        &m2_dir,
        "acme/bom-two",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>bom-two</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency>
      <groupId>acme</groupId><artifactId>y</artifactId><version>2.0.0</version>
      <scope>test</scope>
      <optional>true</optional>
    </dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );

    // Parent directly manages z=1.0.0 with test scope.
    install_m2_pom(
        &m2_dir,
        "acme/parent",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>parent</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency>
      <groupId>acme</groupId><artifactId>z</artifactId><version>1.0.0</version>
      <scope>test</scope>
    </dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );

    // Child directly manages x=2.0.0 and z=2.0.0 (no scope/optional/exclusions)
    // and imports bom-one then bom-two.
    install_m2_pom(
        &m2_dir,
        "acme/child",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <parent><groupId>acme</groupId><artifactId>parent</artifactId><version>1.0.0</version></parent>
  <artifactId>child</artifactId>
  <dependencyManagement><dependencies>
    <dependency><groupId>acme</groupId><artifactId>x</artifactId><version>2.0.0</version></dependency>
    <dependency><groupId>acme</groupId><artifactId>z</artifactId><version>2.0.0</version></dependency>
    <dependency><groupId>acme</groupId><artifactId>bom-one</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency>
    <dependency><groupId>acme</groupId><artifactId>bom-two</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency>
  </dependencies></dependencyManagement>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>x</artifactId></dependency>
    <dependency><groupId>acme</groupId><artifactId>y</artifactId></dependency>
    <dependency><groupId>acme</groupId><artifactId>z</artifactId></dependency>
  </dependencies>
</project>"#,
    );

    let maven_resolver = MavenResolver::new(&cache_dir)
        .with_m2_repo(&m2_dir)
        .with_repositories(vec![]);
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);
    let mut pom_resolver = PomResolver::new();
    let effective = pom_resolver
        .resolve(&mut fetcher, &lib("acme/child"), "1.0.0")
        .expect("resolve child POM");

    let by_lib: BTreeMap<_, _> = effective
        .dependencies
        .iter()
        .map(|dep| (dep.library.clone(), dep))
        .collect();

    // Direct x=2.0.0 must NOT inherit test scope, optional, or exclusions from bom-one.
    let dep_x = by_lib
        .get(&lib("acme/x"))
        .expect("acme/x must remain an active compile dependency");
    assert_eq!(dep_x.version, "2.0.0");
    assert_eq!(dep_x.scope, PomDependencyScope::Compile);
    assert!(dep_x.exclusions.is_empty());

    // bom-one's y=1.0.0 must NOT inherit test scope or optional from bom-two.
    let dep_y = by_lib
        .get(&lib("acme/y"))
        .expect("acme/y must remain an active compile dependency");
    assert_eq!(dep_y.version, "1.0.0");
    assert_eq!(dep_y.scope, PomDependencyScope::Compile);

    // Child's direct z=2.0.0 must NOT inherit test scope from parent's z=1.0.0.
    let dep_z = by_lib
        .get(&lib("acme/z"))
        .expect("acme/z must remain an active compile dependency");
    assert_eq!(dep_z.version, "2.0.0");
    assert_eq!(dep_z.scope, PomDependencyScope::Compile);
}

#[test]
fn merges_inherited_direct_management_before_child_bom_imports() {
    let dir = TempDir::new("pom-inherited-mgmt-before-bom");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");

    install_m2_pom(
        &m2_dir,
        "acme/grandparent",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>grandparent</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency><groupId>acme</groupId><artifactId>gp-x</artifactId><version>1.5.0</version></dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );

    // Parent directly manages x=1.0.0 and imports shared-bom:1.0.0 (which child will override to 2.0.0).
    install_m2_pom(
        &m2_dir,
        "acme/parent",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <parent><groupId>acme</groupId><artifactId>grandparent</artifactId><version>1.0.0</version></parent>
  <artifactId>parent</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency><groupId>acme</groupId><artifactId>x</artifactId><version>1.0.0</version></dependency>
    <dependency><groupId>acme</groupId><artifactId>shared-bom</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );

    // Child's imported BOM manages x=2.0.0, gp-x=9.9.9, and bom-only=2.0.0.
    // Note: acme/shared-bom:1.0.0 is intentionally NOT installed because child overrides
    // the shared-bom import to 2.0.0 during inheritance assembly.
    install_m2_pom(
        &m2_dir,
        "acme/shared-bom",
        "2.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>shared-bom</artifactId><version>2.0.0</version><packaging>pom</packaging>
  <dependencyManagement><dependencies>
    <dependency><groupId>acme</groupId><artifactId>x</artifactId><version>2.0.0</version><scope>test</scope></dependency>
    <dependency><groupId>acme</groupId><artifactId>gp-x</artifactId><version>9.9.9</version></dependency>
    <dependency><groupId>acme</groupId><artifactId>bom-only</artifactId><version>2.0.0</version></dependency>
  </dependencies></dependencyManagement>
</project>"#,
    );

    install_m2_pom(
        &m2_dir,
        "acme/child",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <parent><groupId>acme</groupId><artifactId>parent</artifactId><version>1.0.0</version></parent>
  <artifactId>child</artifactId>
  <dependencyManagement><dependencies>
    <dependency><groupId>acme</groupId><artifactId>shared-bom</artifactId><version>2.0.0</version><type>pom</type><scope>import</scope></dependency>
  </dependencies></dependencyManagement>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>x</artifactId></dependency>
    <dependency><groupId>acme</groupId><artifactId>gp-x</artifactId></dependency>
    <dependency><groupId>acme</groupId><artifactId>bom-only</artifactId></dependency>
  </dependencies>
</project>"#,
    );

    let maven_resolver = MavenResolver::new(&cache_dir)
        .with_m2_repo(&m2_dir)
        .with_repositories(vec![]);
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);
    let mut pom_resolver = PomResolver::new();
    let effective = pom_resolver
        .resolve(&mut fetcher, &lib("acme/child"), "1.0.0")
        .expect("resolve child POM with inherited direct management before BOM import");

    let versions: BTreeMap<_, _> = effective
        .dependencies
        .iter()
        .map(|dep| (dep.library.clone(), dep.version.as_str()))
        .collect();
    assert_eq!(versions.get(&lib("acme/x")), Some(&"1.0.0"));
    assert_eq!(versions.get(&lib("acme/gp-x")), Some(&"1.5.0"));
    assert_eq!(versions.get(&lib("acme/bom-only")), Some(&"2.0.0"));
}

#[test]
fn rejects_non_import_pom_type_dependency_without_fetching_target_jar() {
    let dir = TempDir::new("pom-type-pom-edge");
    let cache_dir = dir.join("cache");

    // Target is a jar-packaged release; consumer depends on it with <type>pom</type>.
    let mut files = HashMap::new();
    files.insert(
        maven_pom_relative_path(&lib("acme/target"), "1.0.0").unwrap(),
        simple_pom("acme", "target", "1.0.0", "").into_bytes(),
    );
    files.insert(
        maven_jar_relative_path(&lib("acme/target"), "1.0.0").unwrap(),
        build_jar(&[("acme/target.cljs", b"(ns acme.target) (def v 1)\n")]),
    );
    files.insert(
        maven_pom_relative_path(&lib("acme/consumer"), "1.0.0").unwrap(),
        simple_pom(
            "acme",
            "consumer",
            "1.0.0",
            r#"<dependency>
                 <groupId>acme</groupId><artifactId>target</artifactId><version>1.0.0</version>
                 <type>pom</type>
               </dependency>"#,
        )
        .into_bytes(),
    );
    files.insert(
        maven_jar_relative_path(&lib("acme/consumer"), "1.0.0").unwrap(),
        build_jar(&[("acme/consumer.cljs", b"(ns acme.consumer)\n")]),
    );

    // An omitted test-scoped <type>pom</type> dependency must still be ignored.
    files.insert(
        maven_pom_relative_path(&lib("acme/test-only-pom-dep"), "1.0.0").unwrap(),
        simple_pom(
            "acme",
            "test-only-pom-dep",
            "1.0.0",
            r#"<dependency>
                 <groupId>acme</groupId><artifactId>target</artifactId><version>1.0.0</version>
                 <type>pom</type><scope>test</scope>
               </dependency>"#,
        )
        .into_bytes(),
    );

    let repo = HttpsFixtureRepo::start("type-pom", files);
    let maven_resolver = MavenResolver::new(&cache_dir)
        .without_m2_repo()
        .with_repositories(vec![repo.repository()])
        .with_root_cert_der(repo.cert_der.clone());

    let app_dir = dir.join("app");
    write_bytes(
        &app_dir.join("deps.edn"),
        b"{:paths [\"src\"] :deps {acme/consumer {:mvn/version \"1.0.0\"}}}\n",
    );
    write_bytes(&app_dir.join("src/app/main.cljs"), b"(ns app.main)\n");

    let options = ResolveOptions::new().with_maven_resolver(maven_resolver.clone());
    let err = resolve_manifest_with_options(&app_dir.join("deps.edn"), &options).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("<type>") && msg.contains("pom"),
        "expected UnsupportedMetadata for non-import <type>pom</type>, got: {msg}"
    );
    let target_jar_path = maven_jar_relative_path(&lib("acme/target"), "1.0.0").unwrap();
    assert!(
        !repo.requests().iter().any(|r| r.contains(&target_jar_path)),
        "target JAR must never be fetched for rejected <type>pom</type> edge: {:?}",
        repo.requests()
    );

    // Verify test-scoped <type>pom</type> is still omitted cleanly.
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);
    let mut pom_resolver = PomResolver::new();
    let effective = pom_resolver
        .resolve(&mut fetcher, &lib("acme/test-only-pom-dep"), "1.0.0")
        .expect("test-scoped type=pom dependency should be omitted");
    assert!(effective.dependencies.is_empty());
}

#[test]
fn rejects_active_by_default_profile_declaring_properties() {
    let dir = TempDir::new("pom-active-profile-props");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");
    let maven_resolver = MavenResolver::new(&cache_dir)
        .with_m2_repo(&m2_dir)
        .with_repositories(vec![]);
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);

    // Active-by-default profile overriding lib.version from 1.0.0 to 2.0.0 must be rejected,
    // never silently selecting 1.0.0.
    install_m2_pom(
        &m2_dir,
        "acme/direct-profile-props",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>direct-profile-props</artifactId><version>1.0.0</version>
  <properties><lib.version>1.0.0</lib.version></properties>
  <profiles>
    <profile>
      <id>override-ver</id>
      <activation><activeByDefault>true</activeByDefault></activation>
      <properties><lib.version>2.0.0</lib.version></properties>
    </profile>
  </profiles>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>lib</artifactId><version>${lib.version}</version></dependency>
  </dependencies>
</project>"#,
    );
    let mut pom_resolver = PomResolver::new();
    let err = pom_resolver
        .resolve(&mut fetcher, &lib("acme/direct-profile-props"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("profile") && detail.contains("override-ver")),
        "expected UnsupportedMetadata for activeByDefault profile properties, got {err:?}"
    );

    // Same when declared in a parent POM.
    install_m2_pom(
        &m2_dir,
        "acme/parent-profile-props",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>parent-profile-props</artifactId><version>1.0.0</version><packaging>pom</packaging>
  <properties><lib.version>1.0.0</lib.version></properties>
  <profiles>
    <profile>
      <id>parent-override</id>
      <activation><activeByDefault>true</activeByDefault></activation>
      <properties><lib.version>2.0.0</lib.version></properties>
    </profile>
  </profiles>
</project>"#,
    );
    install_m2_pom(
        &m2_dir,
        "acme/child-of-profile-parent",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <parent><groupId>acme</groupId><artifactId>parent-profile-props</artifactId><version>1.0.0</version></parent>
  <artifactId>child-of-profile-parent</artifactId>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>lib</artifactId><version>${lib.version}</version></dependency>
  </dependencies>
</project>"#,
    );
    let err = pom_resolver
        .resolve(&mut fetcher, &lib("acme/child-of-profile-parent"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(err.kind(), PomErrorKind::UnsupportedMetadata { detail, .. } if detail.contains("profile") && detail.contains("parent-override")),
        "expected UnsupportedMetadata for parent activeByDefault profile properties, got {err:?}"
    );

    // Inactive profile declaring properties must still be ignored cleanly.
    install_m2_pom(
        &m2_dir,
        "acme/inactive-profile-props",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>inactive-profile-props</artifactId><version>1.0.0</version>
  <properties><lib.version>1.0.0</lib.version></properties>
  <profiles>
    <profile>
      <id>opt-in-only</id>
      <properties><lib.version>2.0.0</lib.version></properties>
    </profile>
  </profiles>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>lib</artifactId><version>${lib.version}</version></dependency>
  </dependencies>
</project>"#,
    );
    let effective = pom_resolver
        .resolve(&mut fetcher, &lib("acme/inactive-profile-props"), "1.0.0")
        .expect("inactive profile properties should be ignored");
    assert_eq!(effective.dependencies.len(), 1);
    assert_eq!(effective.dependencies[0].version, "1.0.0");
}

#[test]
fn rejects_exponential_acyclic_property_expansion_with_bounded_error() {
    let dir = TempDir::new("pom-bounded-interpolation");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");
    let maven_resolver = MavenResolver::new(&cache_dir)
        .with_m2_repo(&m2_dir)
        .with_repositories(vec![]);
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);

    let build_doubling_properties = |base: &str, levels: usize| -> String {
        let mut out = format!("    <p0>{base}</p0>\n");
        for n in 1..=levels {
            out.push_str(&format!(
                "    <p{n}>${{p{prev}}}${{p{prev}}}</p{n}>\n",
                prev = n - 1
            ));
        }
        out
    };

    // 1. Exponential acyclic properties (p0=x, pN=${pN-1}${pN-1} through p31) in an
    //    active dependency version must fail promptly with a bounded deterministic error.
    let exp_props = build_doubling_properties("x", 31);
    install_m2_pom(
        &m2_dir,
        "acme/exp-active",
        "1.0.0",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>exp-active</artifactId><version>1.0.0</version>
  <properties>
{exp_props}  </properties>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>${{p31}}</version></dependency>
  </dependencies>
</project>"#
        ),
    );
    let mut pom_resolver = PomResolver::new();
    let err = pom_resolver
        .resolve(&mut fetcher, &lib("acme/exp-active"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(
            err.kind(),
            PomErrorKind::PropertyExpansionLimitExceeded { field, .. }
                if field == "<dependency><version>"
        ),
        "expected PropertyExpansionLimitExceeded for active dependency version, got {err:?}"
    );
    let msg = err.to_string();
    assert!(
        msg.contains("acme/exp-active:1.0.0") && msg.contains("<dependency><version>"),
        "expected actionable coordinate and field in error: {msg}"
    );
    assert!(
        msg.len() < 512,
        "error message must remain bounded, got {} bytes: {msg}",
        msg.len()
    );

    // 2. Exponential empty-string properties (0 expanded bytes, 2^31 expansions) must
    //    also fail promptly via the shared work budget.
    let empty_props = build_doubling_properties("", 31);
    install_m2_pom(
        &m2_dir,
        "acme/exp-empty",
        "1.0.0",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>exp-empty</artifactId><version>1.0.0</version>
  <properties>
{empty_props}  </properties>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>${{p31}}1.0.0</version></dependency>
  </dependencies>
</project>"#
        ),
    );
    let err = pom_resolver
        .resolve(&mut fetcher, &lib("acme/exp-empty"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(
            err.kind(),
            PomErrorKind::PropertyExpansionLimitExceeded { field, reason, .. }
                if field == "<dependency><version>" && reason.contains("expansion count")
        ),
        "expected work-budget PropertyExpansionLimitExceeded for empty doubling, got {err:?}"
    );

    // 3. Byte-limit blowup well below the expansion-count and depth limits must fail
    //    before materializing an over-limit child.
    let chunk_256 = "a".repeat(256);
    let byte_props = build_doubling_properties(&chunk_256, 5);
    install_m2_pom(
        &m2_dir,
        "acme/exp-bytes",
        "1.0.0",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>exp-bytes</artifactId><version>1.0.0</version>
  <properties>
{byte_props}  </properties>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>${{p5}}</version></dependency>
  </dependencies>
</project>"#
        ),
    );
    let err = pom_resolver
        .resolve(&mut fetcher, &lib("acme/exp-bytes"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(
            err.kind(),
            PomErrorKind::PropertyExpansionLimitExceeded { field, reason, .. }
                if field == "<dependency><version>" && reason.contains("bytes")
        ),
        "expected byte-budget PropertyExpansionLimitExceeded, got {err:?}"
    );

    // 4. The same exponential expansion reached while finalizing an unused
    //    <dependencyManagement> entry must also fail promptly instead of hanging or OOMing.
    install_m2_pom(
        &m2_dir,
        "acme/exp-unused-managed",
        "1.0.0",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>exp-unused-managed</artifactId><version>1.0.0</version>
  <properties>
{exp_props}  </properties>
  <dependencyManagement>
    <dependencies>
      <dependency>
        <groupId>acme</groupId><artifactId>unused</artifactId><version>${{p31}}</version>
      </dependency>
    </dependencies>
  </dependencyManagement>
</project>"#
        ),
    );
    let err = pom_resolver
        .resolve(&mut fetcher, &lib("acme/exp-unused-managed"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(
            err.kind(),
            PomErrorKind::PropertyExpansionLimitExceeded { field, .. }
                if field == "<dependencyManagement><version>"
        ),
        "expected PropertyExpansionLimitExceeded for unused managed version, got {err:?}"
    );

    // 5. Exponential expansion in an unused managed entry's <classifier> must not be
    //    silently swallowed.
    install_m2_pom(
        &m2_dir,
        "acme/exp-unused-managed-classifier",
        "1.0.0",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>exp-unused-managed-classifier</artifactId><version>1.0.0</version>
  <properties>
{exp_props}  </properties>
  <dependencyManagement>
    <dependencies>
      <dependency>
        <groupId>acme</groupId><artifactId>unused</artifactId><version>1.0.0</version>
        <classifier>${{p31}}</classifier>
      </dependency>
    </dependencies>
  </dependencyManagement>
</project>"#
        ),
    );
    let err = pom_resolver
        .resolve(
            &mut fetcher,
            &lib("acme/exp-unused-managed-classifier"),
            "1.0.0",
        )
        .unwrap_err();
    assert!(
        matches!(
            err.kind(),
            PomErrorKind::PropertyExpansionLimitExceeded { field, .. }
                if field == "<dependencyManagement><classifier>"
        ),
        "expected PropertyExpansionLimitExceeded for unused managed classifier, got {err:?}"
    );

    // 6. Normal chained and reused acyclic interpolation within budget continues to work.
    install_m2_pom(
        &m2_dir,
        "acme/normal-chain",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>normal-chain</artifactId><version>1.0.0</version>
  <properties>
    <major>2</major>
    <minor>4</minor>
    <patch>6</patch>
    <xy>${major}.${minor}</xy>
    <full>${xy}.${patch}</full>
    <alias1>${full}</alias1>
    <alias2>${alias1}</alias2>
    <alias3>${alias2}</alias3>
    <alias4>${alias3}</alias4>
  </properties>
  <dependencies>
    <dependency><groupId>acme</groupId><artifactId>leaf</artifactId><version>${alias4}</version></dependency>
  </dependencies>
</project>"#,
    );
    let effective = pom_resolver
        .resolve(&mut fetcher, &lib("acme/normal-chain"), "1.0.0")
        .expect("normal chained interpolation should succeed");
    assert_eq!(effective.dependencies.len(), 1);
    assert_eq!(effective.dependencies[0].version, "2.4.6");
}

#[test]
fn rejects_interpolation_limits_on_skipped_dependency_paths() {
    let dir = TempDir::new("pom-bounded-interpolation-skipped");
    let m2_dir = dir.join("m2");
    let cache_dir = dir.join("cache");
    let maven_resolver = MavenResolver::new(&cache_dir)
        .with_m2_repo(&m2_dir)
        .with_repositories(vec![]);
    let mut fetcher = MavenPomFetcher::new(&maven_resolver);
    let mut pom_resolver = PomResolver::new();

    // 257 references to an empty property exceed MAX_INTERPOLATION_EXPANSIONS (256)
    // while keeping the input small and bounded (2056 bytes).
    let over_limit = "${empty}".repeat(257);

    // 1. Skipped infrastructure dependency (`org.clojure/clojure`) direct `<version>`
    //    must still surface PropertyExpansionLimitExceeded instead of swallowing it.
    install_m2_pom(
        &m2_dir,
        "acme/skip-infra-direct-version",
        "1.0.0",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>skip-infra-direct-version</artifactId><version>1.0.0</version>
  <properties><empty></empty></properties>
  <dependencies>
    <dependency>
      <groupId>org.clojure</groupId><artifactId>clojure</artifactId>
      <version>{over_limit}1.12.0</version>
    </dependency>
  </dependencies>
</project>"#
        ),
    );
    let err = pom_resolver
        .resolve(
            &mut fetcher,
            &lib("acme/skip-infra-direct-version"),
            "1.0.0",
        )
        .unwrap_err();
    assert!(
        matches!(
            err.kind(),
            PomErrorKind::PropertyExpansionLimitExceeded { field, reason, .. }
                if field == "<dependency><version>" && reason.contains("expansion count")
        ),
        "expected PropertyExpansionLimitExceeded for skipped infrastructure direct version, got {err:?}"
    );

    // 2. Skipped infrastructure dependency (`org.clojure/clojure`) managed `<version>`
    //    must surface PropertyExpansionLimitExceeded immediately during dependency
    //    evaluation rather than being swallowed until a later dependency fails.
    install_m2_pom(
        &m2_dir,
        "acme/skip-infra-managed-version",
        "1.0.0",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>skip-infra-managed-version</artifactId><version>1.0.0</version>
  <properties><empty></empty></properties>
  <dependencyManagement>
    <dependencies>
      <dependency>
        <groupId>org.clojure</groupId><artifactId>clojure</artifactId>
        <version>{over_limit}1.12.0</version>
      </dependency>
    </dependencies>
  </dependencyManagement>
  <dependencies>
    <dependency>
      <groupId>org.clojure</groupId><artifactId>clojure</artifactId>
    </dependency>
    <dependency>
      <groupId>acme</groupId><artifactId>later-unresolved</artifactId>
    </dependency>
  </dependencies>
</project>"#
        ),
    );
    let err = pom_resolver
        .resolve(
            &mut fetcher,
            &lib("acme/skip-infra-managed-version"),
            "1.0.0",
        )
        .unwrap_err();
    assert!(
        matches!(
            err.kind(),
            PomErrorKind::PropertyExpansionLimitExceeded { field, reason, .. }
                if field == "<dependencyManagement><version>" && reason.contains("expansion count")
        ),
        "expected PropertyExpansionLimitExceeded for skipped infrastructure managed version, got {err:?}"
    );

    // 3. Omitted optional dependency `<type>` must surface PropertyExpansionLimitExceeded
    //    instead of deferring it until active-edge evaluation (which never runs).
    install_m2_pom(
        &m2_dir,
        "acme/omitted-optional-type",
        "1.0.0",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>omitted-optional-type</artifactId><version>1.0.0</version>
  <properties><empty></empty></properties>
  <dependencies>
    <dependency>
      <groupId>acme</groupId><artifactId>opt-dep</artifactId><version>1.0.0</version>
      <type>{over_limit}jar</type>
      <optional>true</optional>
    </dependency>
  </dependencies>
</project>"#
        ),
    );
    let err = pom_resolver
        .resolve(&mut fetcher, &lib("acme/omitted-optional-type"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(
            err.kind(),
            PomErrorKind::PropertyExpansionLimitExceeded { field, reason, .. }
                if field == "<dependency><type>" && reason.contains("expansion count")
        ),
        "expected PropertyExpansionLimitExceeded for omitted optional dependency <type>, got {err:?}"
    );

    // 4. Omitted test-scope dependency `<classifier>` must surface
    //    PropertyExpansionLimitExceeded instead of deferring it.
    install_m2_pom(
        &m2_dir,
        "acme/omitted-test-classifier",
        "1.0.0",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>omitted-test-classifier</artifactId><version>1.0.0</version>
  <properties><empty></empty></properties>
  <dependencies>
    <dependency>
      <groupId>acme</groupId><artifactId>test-dep</artifactId><version>1.0.0</version>
      <classifier>{over_limit}sources</classifier>
      <scope>test</scope>
    </dependency>
  </dependencies>
</project>"#
        ),
    );
    let err = pom_resolver
        .resolve(&mut fetcher, &lib("acme/omitted-test-classifier"), "1.0.0")
        .unwrap_err();
    assert!(
        matches!(
            err.kind(),
            PomErrorKind::PropertyExpansionLimitExceeded { field, reason, .. }
                if field == "<dependency><classifier>" && reason.contains("expansion count")
        ),
        "expected PropertyExpansionLimitExceeded for omitted test-scope dependency <classifier>, got {err:?}"
    );

    // 5. Ordinary unresolved properties on those same skipped/omitted paths must still
    //    be swallowed or deferred so normal POM resolution succeeds.
    install_m2_pom(
        &m2_dir,
        "acme/skipped-unresolved-control",
        "1.0.0",
        r#"<?xml version="1.0" encoding="UTF-8"?>
<project>
  <modelVersion>4.0.0</modelVersion>
  <groupId>acme</groupId><artifactId>skipped-unresolved-control</artifactId><version>1.0.0</version>
  <dependencyManagement>
    <dependencies>
      <dependency>
        <groupId>org.clojure</groupId><artifactId>clojurescript</artifactId>
        <version>${missing.cljs.managed.version}</version>
      </dependency>
    </dependencies>
  </dependencyManagement>
  <dependencies>
    <dependency>
      <groupId>org.clojure</groupId><artifactId>clojure</artifactId>
      <version>${missing.clojure.version}</version>
    </dependency>
    <dependency>
      <groupId>org.clojure</groupId><artifactId>clojurescript</artifactId>
    </dependency>
    <dependency>
      <groupId>acme</groupId><artifactId>opt-dep</artifactId><version>1.0.0</version>
      <type>${missing.opt.type}</type>
      <optional>true</optional>
    </dependency>
    <dependency>
      <groupId>acme</groupId><artifactId>test-dep</artifactId><version>1.0.0</version>
      <classifier>${missing.test.classifier}</classifier>
      <scope>test</scope>
    </dependency>
    <dependency>
      <groupId>acme</groupId><artifactId>active-leaf</artifactId><version>1.0.0</version>
    </dependency>
  </dependencies>
</project>"#,
    );
    let effective = pom_resolver
        .resolve(
            &mut fetcher,
            &lib("acme/skipped-unresolved-control"),
            "1.0.0",
        )
        .expect("ordinary unresolved metadata on skipped/omitted dependencies should be accepted");
    assert_eq!(effective.dependencies.len(), 1);
    assert_eq!(effective.dependencies[0].library, lib("acme/active-leaf"));
    assert_eq!(effective.dependencies[0].version, "1.0.0");
    assert_eq!(effective.skipped_infrastructure.len(), 2);
    assert_eq!(
        effective.skipped_infrastructure[0].library,
        lib("org.clojure/clojure")
    );
    assert_eq!(effective.skipped_infrastructure[0].version, None);
    assert_eq!(
        effective.skipped_infrastructure[1].library,
        lib("org.clojure/clojurescript")
    );
    assert_eq!(effective.skipped_infrastructure[1].version, None);
}
