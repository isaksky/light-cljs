// Differential oracle for Stage 6E-2: jar_extractor, maven_pom, maven_resolver.
use light_cljs::jar_extractor::{
    EntryDisposition, ExtractCacheStatus, ExtractLimits, JarExtractor, classify_jar_entry_path,
};
use light_cljs::library_manifest::LibraryName;
use light_cljs::maven_pom::{
    FetchedPom, PomCoordinate, PomError, PomErrorKind, PomFetcher, PomPackaging, PomResolver,
    parse_pom_str,
};
use light_cljs::maven_resolver::{
    CacheStatus, MavenArtifactKind, MavenRepository, MavenResolveErrorKind, MavenResolver,
    maven_artifact_url, validate_exact_maven_version,
};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

fn norm(s: &str, a: &str, b: &str) -> String {
    s.replace(a, "<JARS>").replace(b, "<CACHE>")
}

fn push_jar_case(out: &mut String, name: &str, ex: &JarExtractor, jar: &Path, jd: &str, cd: &str) {
    out.push_str(&format!("jar {name} "));
    match ex.extract_jar(jar) {
        Ok(res) => {
            let st = match res.cache_status {
                ExtractCacheStatus::Hit => "Hit",
                ExtractCacheStatus::Extracted => "Extracted",
            };
            out.push_str(&format!(
                "ok=1 status={st} has_root={} files={} bytes={} err=\n",
                if res.root.is_some() { 1 } else { 0 },
                res.file_count,
                res.extracted_bytes
            ));
        }
        Err(err) => {
            out.push_str(&format!(
                "ok=0 status=None has_root=0 files=0 bytes=0 err={}\n",
                norm(&err.to_string(), jd, cd)
            ));
        }
    }
}

fn run_jar(jar_dir: &Path, cache_dir: &Path) -> String {
    let mut out = String::new();
    let jd = jar_dir.to_string_lossy().into_owned();
    let cd = cache_dir.to_string_lossy().into_owned();
    let ex = JarExtractor::new(cache_dir);

    for p in [
        "vendor/widgets.lcljs", "vendor/widgets.cljs", "vendor/widgets.cljc",
        "data_readers.cljc", "vendor/schema.edn", "vendor/config.json",
        "vendor/query.sql", "vendor/icon.svg", "vendor/widgets.clj",
        "vendor/Widgets.class", "vendor/Widgets.java", "vendor/closure.js",
        "vendor/native.so", "META-INF/MANIFEST.MF", "meta-inf/sneaky.cljs",
        "WEB-INF/web.edn", "LICENSE", ".cljs", "vendor/.edn", "vendor/WIDGETS.CLJS",
    ] {
        let d = match classify_jar_entry_path(p) {
            EntryDisposition::Source => "Source",
            EntryDisposition::Resource => "Resource",
            EntryDisposition::Excluded => "Excluded",
        };
        out.push_str(&format!("classify {p} {d}\n"));
    }

    for j in [
        "valid-mixed.jar", "source-free.jar", "empty.jar",
        "symlink.jar", "special-fifo.jar", "traversal-dotdot.jar",
        "traversal-abs.jar", "traversal-bslash.jar", "traversal-colon.jar",
        "dup-ci.jar", "file-dir-collision.jar", "ancestor-collision.jar",
        "encrypted.jar", "bad-method.jar", "bad-crc.jar",
        "corrupt-magic.jar", "zip64-valid.jar",
    ] {
        push_jar_case(&mut out, j, &ex, &jar_dir.join(j), &jd, &cd);
    }

    push_jar_case(&mut out, "valid-mixed-hit", &ex, &jar_dir.join("valid-mixed.jar"), &jd, &cd);
    push_jar_case(&mut out, "source-free-hit", &ex, &jar_dir.join("source-free.jar"), &jd, &cd);

    let strict_bytes = ex.clone().with_limits(ExtractLimits { max_entry_count: 100_000, max_entry_bytes: 4, max_total_bytes: 1024 });
    push_jar_case(&mut out, "strict-entry-hit", &strict_bytes, &jar_dir.join("valid-mixed.jar"), &jd, &cd);
    let strict_total = ex.clone().with_limits(ExtractLimits { max_entry_count: 100_000, max_entry_bytes: 1024, max_total_bytes: 4 });
    push_jar_case(&mut out, "strict-total-hit", &strict_total, &jar_dir.join("valid-mixed.jar"), &jd, &cd);
    let strict_count = ex.clone().with_limits(ExtractLimits { max_entry_count: 1, max_entry_bytes: 1024, max_total_bytes: 1024 });
    push_jar_case(&mut out, "strict-count-hit", &strict_count, &jar_dir.join("valid-mixed.jar"), &jd, &cd);

    match ex.extract_jar_with_digest(&jar_dir.join("valid-mixed.jar"), 10, "not-a-sha") {
        Ok(_) => out.push_str("jar bad-digest ok=1\n"),
        Err(err) => out.push_str(&format!("jar bad-digest ok=0 err={}\n", norm(&err.to_string(), &jd, &cd))),
    }
    out
}

struct MemFetcher {
    poms: BTreeMap<PomCoordinate, String>,
}

impl PomFetcher for MemFetcher {
    fn fetch_pom(&mut self, library: &LibraryName, version: &str) -> Result<FetchedPom, PomError> {
        let coord = PomCoordinate::new(library.clone(), version);
        match self.poms.get(&coord) {
            Some(xml) => Ok(FetchedPom { xml: xml.clone(), path: None }),
            None => Err(PomErrorKind::Fetch {
                coordinate: coord,
                source: MavenResolveErrorKind::NotFound {
                    library: library.clone(),
                    version: version.to_owned(),
                    kind: MavenArtifactKind::Pom,
                    attempts: Vec::new(),
                    invalid_m2: None,
                }.into(),
            }.into()),
        }
    }
}

fn pom_corpus() -> MemFetcher {
    let mut poms = BTreeMap::new();
    let mut add = |l: &str, v: &str, xml: &str| {
        poms.insert(PomCoordinate::new(LibraryName::parse(l).unwrap(), v), xml.to_owned());
    };
    add("com.acme/grand", "1.0.0",
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><project xmlns=\"http://maven.apache.org/POM/4.0.0\"><modelVersion>4.0.0</modelVersion><groupId>com.acme</groupId><artifactId>grand</artifactId><version>1.0.0</version><packaging>pom</packaging><properties><shared.ver>1.2.3</shared.ver><chain.a>${chain.b}</chain.a><chain.b>4.5.6</chain.b></properties><dependencyManagement><dependencies><dependency><groupId>com.acme</groupId><artifactId>managed-lib</artifactId><version>${shared.ver}</version><scope>runtime</scope><exclusions><exclusion><groupId>com.noise</groupId><artifactId>*</artifactId></exclusion></exclusions></dependency></dependencies></dependencyManagement></project>");
    add("com.acme/parent", "2.0.0",
        "<project><modelVersion>4.0.0</modelVersion><parent><groupId>com.acme</groupId><artifactId>grand</artifactId><version>1.0.0</version></parent><artifactId>parent</artifactId><version>2.0.0</version><packaging>pom</packaging><properties><shared.ver>2.0.0</shared.ver></properties><dependencyManagement><dependencies><dependency><groupId>com.acme</groupId><artifactId>bom</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency></dependencies></dependencyManagement><dependencies><dependency><groupId>com.acme</groupId><artifactId>inherited</artifactId><version>${chain.a}</version></dependency></dependencies></project>");
    add("com.acme/bom", "1.0.0",
        "<project><modelVersion>4.0.0</modelVersion><groupId>com.acme</groupId><artifactId>bom</artifactId><version>1.0.0</version><packaging>pom</packaging><dependencyManagement><dependencies><dependency><groupId>com.acme</groupId><artifactId>bom-lib</artifactId><version>9.9.9</version></dependency><dependency><groupId>com.acme</groupId><artifactId>managed-lib</artifactId><version>0.0.1</version></dependency></dependencies></dependencyManagement></project>");
    add("com.acme/app", "3.0.0",
        "<project><modelVersion>4.0.0</modelVersion><parent><groupId>com.acme</groupId><artifactId>parent</artifactId><version>2.0.0</version></parent><artifactId>app</artifactId><version>${project.parent.version}</version><dependencies><dependency><groupId>com.acme</groupId><artifactId>managed-lib</artifactId><exclusions><exclusion><groupId>com.extra</groupId><artifactId>x</artifactId></exclusion></exclusions></dependency><dependency><groupId>com.acme</groupId><artifactId>bom-lib</artifactId></dependency><dependency><groupId>org.clojure</groupId><artifactId>clojure</artifactId><version>1.12.0</version></dependency><dependency><groupId>org.clojure</groupId><artifactId>clojurescript</artifactId><version>1.12.134</version></dependency><dependency><groupId>com.acme</groupId><artifactId>opt</artifactId><version>1.0.0</version><optional>true</optional></dependency><dependency><groupId>com.acme</groupId><artifactId>tst</artifactId><version>1.0.0</version><scope>test</scope></dependency><dependency><groupId>com.acme</groupId><artifactId>prov</artifactId><version>1.0.0</version><scope>provided</scope></dependency></dependencies></project>");
    add("com.acme/cyc-a", "1.0.0",
        "<project><parent><groupId>com.acme</groupId><artifactId>cyc-b</artifactId><version>1.0.0</version></parent><artifactId>cyc-a</artifactId></project>");
    add("com.acme/cyc-b", "1.0.0",
        "<project><parent><groupId>com.acme</groupId><artifactId>cyc-a</artifactId><version>1.0.0</version></parent><artifactId>cyc-b</artifactId></project>");
    add("com.acme/bom-cyc", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>bom-cyc</artifactId><version>1.0.0</version><packaging>pom</packaging><dependencyManagement><dependencies><dependency><groupId>com.acme</groupId><artifactId>bom-cyc</artifactId><version>1.0.0</version><type>pom</type><scope>import</scope></dependency></dependencies></dependencyManagement></project>");
    add("com.acme/prop-cyc", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>prop-cyc</artifactId><version>1.0.0</version><properties><a>${b}</a><b>${a}</b></properties><dependencies><dependency><groupId>com.acme</groupId><artifactId>x</artifactId><version>${a}</version></dependency></dependencies></project>");
    add("com.acme/unres-prop", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>unres-prop</artifactId><version>1.0.0</version><dependencies><dependency><groupId>com.acme</groupId><artifactId>x</artifactId><version>${missing.ver}</version></dependency></dependencies></project>");
    add("com.acme/unres-ver", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>unres-ver</artifactId><version>1.0.0</version><dependencies><dependency><groupId>com.acme</groupId><artifactId>x</artifactId></dependency></dependencies></project>");
    add("com.acme/dyn-ver", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>dyn-ver</artifactId><version>1.0.0</version><dependencies><dependency><groupId>com.acme</groupId><artifactId>x</artifactId><version>1.0.0-SNAPSHOT</version></dependency></dependencies></project>");
    add("com.acme/range-ver", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>range-ver</artifactId><version>1.0.0</version><dependencies><dependency><groupId>com.acme</groupId><artifactId>x</artifactId><version>[1.0,2.0)</version></dependency></dependencies></project>");
    add("com.acme/classifier", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>classifier</artifactId><version>1.0.0</version><dependencies><dependency><groupId>com.acme</groupId><artifactId>x</artifactId><version>1.0.0</version><classifier>sources</classifier></dependency></dependencies></project>");
    add("com.acme/pom-dep", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>pom-dep</artifactId><version>1.0.0</version><dependencies><dependency><groupId>com.acme</groupId><artifactId>x</artifactId><version>1.0.0</version><type>pom</type></dependency></dependencies></project>");
    add("com.acme/reloc", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>reloc</artifactId><version>1.0.0</version><distributionManagement><relocation><artifactId>new</artifactId></relocation></distributionManagement></project>");
    add("com.acme/prof", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>prof</artifactId><version>1.0.0</version><profiles><profile><id>dev</id><activation><activeByDefault>true</activeByDefault></activation><properties><k>v</k></properties></profile></profiles></project>");
    add("com.acme/ns-pref", "1.0.0",
        "<m:project xmlns:m=\"http://maven.apache.org/POM/4.0.0\"><m:modelVersion>4.0.0</m:modelVersion><m:groupId>com.acme</m:groupId><m:artifactId>ns-pref</m:artifactId><m:version>1.0.0</m:version><m:dependencies><m:dependency><m:groupId>com.acme</m:groupId><m:artifactId>d</m:artifactId><m:version>1.0</m:version></m:dependency></m:dependencies></m:project>");
    add("com.acme/app-mismatch", "1.0.0",
        "<project><groupId>com.acme</groupId><artifactId>other</artifactId><version>1.0.0</version></project>");
    MemFetcher { poms }
}

fn run_pom() -> String {
    let mut out = String::new();
    let raw_cases = [
        "<project/>",
        "\u{FEFF}<project><name>A &amp; B &#x2603;</name><desc><![CDATA[<a>&]]></desc></project><!-- end -->",
        "",
        "<html><body>404</body></html>",
        "<project><artifactId>truncated",
        "<project>\0</project>",
        "<project><dependencies></project>",
        "<project></project><extra/>",
        "<project a=\"1\" a=\"2\"/>",
        "<project><!-- bad -- comment --></project>",
        "<project>bad ]]></project>",
        "<project>&bogus;</project>",
        "<project>&#0;</project>",
    ];
    for (i, xml) in raw_cases.iter().enumerate() {
        out.push_str(&format!("raw {i} "));
        match parse_pom_str(xml) {
            Ok(rp) => out.push_str(&format!("ok=1 deps={} err=\n", rp.dependencies.len())),
            Err(err) => out.push_str(&format!("ok=0 err={err}\n")),
        }
    }
    let mut fetcher = pom_corpus();
    for (ls, ver) in [
        ("com.acme/grand", "1.0.0"), ("com.acme/parent", "2.0.0"), ("com.acme/bom", "1.0.0"),
        ("com.acme/app", "3.0.0"), ("com.acme/cyc-a", "1.0.0"), ("com.acme/bom-cyc", "1.0.0"),
        ("com.acme/prop-cyc", "1.0.0"), ("com.acme/unres-prop", "1.0.0"), ("com.acme/unres-ver", "1.0.0"),
        ("com.acme/dyn-ver", "1.0.0"), ("com.acme/range-ver", "1.0.0"), ("com.acme/classifier", "1.0.0"),
        ("com.acme/pom-dep", "1.0.0"), ("com.acme/reloc", "1.0.0"), ("com.acme/prof", "1.0.0"),
        ("com.acme/ns-pref", "1.0.0"), ("com.acme/app-mismatch", "1.0.0"), ("com.acme/missing", "1.0.0"),
    ] {
        let lib = LibraryName::parse(ls).unwrap();
        let mut resolver = PomResolver::new();
        out.push_str(&format!("pom {ls}:{ver} "));
        match resolver.resolve(&mut fetcher, &lib, ver) {
            Ok(ep) => {
                let pkg = match ep.packaging { PomPackaging::Jar => "Jar", PomPackaging::Pom => "Pom" };
                let deps: Vec<String> = ep.dependencies.iter().map(|d| {
                    let xs: Vec<String> = d.exclusions.iter().map(|x| x.to_string()).collect();
                    format!("{}:{}:{}:[{}]", d.library, d.version, d.scope, xs.join(","))
                }).collect();
                let skipped: Vec<String> = ep.skipped_infrastructure.iter().map(|s| {
                    format!("{}:{}", s.library, s.version.as_deref().unwrap_or(""))
                }).collect();
                out.push_str(&format!(
                    "ok=1 pkg={pkg} parents={} deps={} skipped={} err=\n",
                    ep.parent_chain.len(), deps.join(";"), skipped.join(";")
                ));
            }
            Err(err) => out.push_str(&format!("ok=0 err={err}\n")),
        }
    }
    out
}

fn run_maven(m2_dir: &Path, cache_dir: &Path) -> String {
    let mut out = String::new();
    let md = m2_dir.to_string_lossy().into_owned();
    let cd = cache_dir.to_string_lossy().into_owned();
    let lib = LibraryName::parse("com.acme/demo").unwrap();
    for (i, ver) in ["1.2.3", "", "RELEASE", "LATEST", "SNAPSHOT", "1.0.0-SNAPSHOT", "[1.0,2.0)", "${ver}", "a/b", ".."].iter().enumerate() {
        out.push_str(&format!("ver {i} "));
        match validate_exact_maven_version(&lib, ver) {
            Ok(()) => out.push_str("ok=1 err=\n"),
            Err(err) => out.push_str(&format!("ok=0 err={err}\n")),
        }
    }
    for (i, (rn, ru)) in [
        ("central", "https://repo1.maven.org/maven2"),
        ("bad-http", "http://repo.example.com"),
        ("bad-auth", "https://user:pass@repo.example.com"),
        ("bad-query", "https://repo.example.com?a=1"),
        ("", "https://repo.example.com"),
    ].iter().enumerate() {
        out.push_str(&format!("repo {i} "));
        match maven_artifact_url(&MavenRepository::new(*rn, *ru), "a/b.pom") {
            Ok(u) => out.push_str(&format!("ok=1 url={u} err=\n")),
            Err(err) => out.push_str(&format!("ok=0 err={err}\n")),
        }
    }
    out.push_str("sha1 empty=da39a3ee5e6b4b0d3255bfef95601890afd80709\n");
    out.push_str("sha1 abc=a9993e364706816aba3e25717850c26c9cd0d89d\n");
    let pom_rel = light_cljs::maven_resolver::maven_pom_relative_path(&lib, "1.2.3").unwrap();
    let jar_rel = light_cljs::maven_resolver::maven_jar_relative_path(&lib, "1.2.3").unwrap();
    out.push_str(&format!("paths pom={pom_rel} jar={jar_rel}\n"));

    let offline = MavenResolver::new(cache_dir).with_m2_repo(m2_dir).with_repositories(Vec::new());
    for (ls, ver, kind) in [
        ("com.acme/good", "1.0.0", MavenArtifactKind::Pom),
        ("com.acme/good", "1.0.0", MavenArtifactKind::Jar),
        ("com.acme/bad-sha", "1.0.0", MavenArtifactKind::Pom),
        ("com.acme/bad-xml", "1.0.0", MavenArtifactKind::Pom),
        ("com.acme/bad-jar", "1.0.0", MavenArtifactKind::Jar),
        ("com.acme/absent", "1.0.0", MavenArtifactKind::Jar),
    ] {
        let mlib = LibraryName::parse(ls).unwrap();
        out.push_str(&format!("m2 {ls}:{ver}:{kind} "));
        match offline.fetch_artifact(&mlib, ver, kind) {
            Ok(art) => {
                let st = match art.cache_status {
                    CacheStatus::CacheHit => "CacheHit",
                    CacheStatus::M2Hit => "M2Hit",
                    CacheStatus::Fetched => "Fetched",
                };
                let cs = match art.provenance.verified_checksum {
                    Some(v) => format!("{}:{}", v.algorithm, v.digest),
                    None => "none".to_owned(),
                };
                out.push_str(&format!(
                    "ok=1 status={st} size={} sha256={} cs={cs} err=\n",
                    art.provenance.size, art.provenance.sha256
                ));
            }
            Err(err) => out.push_str(&format!("ok=0 err={}\n", norm(&err.to_string(), &md, &cd))),
        }
    }
    out
}

fn run_cross_verify(jar_dir: &Path, blood_jar_cache: &Path) -> String {
    let ex = JarExtractor::new(blood_jar_cache);
    let r1 = ex.extract_jar(&jar_dir.join("valid-mixed.jar")).expect("rust hit valid-mixed");
    let r2 = ex.extract_jar(&jar_dir.join("source-free.jar")).expect("rust hit source-free");
    if r1.cache_status == ExtractCacheStatus::Hit && r2.cache_status == ExtractCacheStatus::Hit {
        format!("rust-hit-blood-jar ok=1 mixed_files={} sf_root={}\n", r1.file_count, r2.root.is_some() as u8)
    } else {
        format!("rust-hit-blood-jar ok=0 st1={:?} st2={:?}\n", r1.cache_status, r2.cache_status)
    }
}

fn run_bench(jar_dir: &Path, m2_dir: &Path, cache_dir: &Path) -> String {
    let mut out = String::new();
    let big_jar = jar_dir.join("bench-mixed.jar");
    let ex = JarExtractor::new(cache_dir);
    let _ = ex.extract_jar(&big_jar).expect("warmup jar");
    let mut jt = Vec::new();
    let mut js = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for _ in 0..200 {
            let r = ex.extract_jar(&big_jar).expect("warm jar");
            s += r.file_count + r.extracted_bytes;
        }
        js = s;
        jt.push(t0.elapsed().as_nanos() as u64);
    }
    jt.sort();
    out.push_str(&format!("bench jar-warm-hit ms={:.3} checksum={js}\n", jt[2] as f64 / 1e6));

    let mut fetcher = pom_corpus();
    let app_lib = LibraryName::parse("com.acme/parent").unwrap();
    let mut pt = Vec::new();
    let mut ps = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for _ in 0..200 {
            let mut pr = PomResolver::new();
            let ep = pr.resolve(&mut fetcher, &app_lib, "2.0.0").expect("pom");
            s += (ep.dependencies.len() + ep.parent_chain.len() + ep.skipped_infrastructure.len()) as u64;
        }
        ps = s;
        pt.push(t0.elapsed().as_nanos() as u64);
    }
    pt.sort();
    out.push_str(&format!("bench pom-resolve ms={:.3} checksum={ps}\n", pt[2] as f64 / 1e6));

    let offline = MavenResolver::new(cache_dir).with_m2_repo(m2_dir).with_repositories(Vec::new());
    let glib = LibraryName::parse("com.acme/good").unwrap();
    let mut mt = Vec::new();
    let mut ms = 0u64;
    for _ in 0..5 {
        let t0 = Instant::now();
        let mut s = 0u64;
        for _ in 0..100 {
            s += offline.fetch_pom(&glib, "1.0.0").expect("m2 pom").provenance.size;
            s += offline.fetch_jar(&glib, "1.0.0").expect("m2 jar").provenance.size;
        }
        ms = s;
        mt.push(t0.elapsed().as_nanos() as u64);
    }
    mt.sort();
    out.push_str(&format!("bench maven-m2-reuse ms={:.3} checksum={ms}\n", mt[2] as f64 / 1e6));
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = match args.get(1).map(String::as_str) {
        Some("jar") => run_jar(Path::new(&args[2]), Path::new(&args[3])),
        Some("pom") => run_pom(),
        Some("maven") => run_maven(Path::new(&args[2]), Path::new(&args[3])),
        Some("cross-verify") => run_cross_verify(Path::new(&args[2]), Path::new(&args[3])),
        Some("bench") => run_bench(Path::new(&args[2]), Path::new(&args[3]), Path::new(&args[4])),
        _ => { eprintln!("usage: blood_stage6e2_oracle <jar|pom|maven|cross-verify|bench> ..."); std::process::exit(2); }
    };
    print!("{out}");
}
