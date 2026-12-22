//! Reading and decoding `deps.edn` source library manifests with located
//! diagnostics: `:paths` defaults and empty vectors, local/Git/Maven
//! coordinates, malformed and mixed coordinates, duplicate keys, inactive JVM
//! aliases, and unsupported active dependencies.

use std::{fs, path::Path};

use light_cljs::library_manifest::{
    Coordinate, DEFAULT_SOURCE_PATH, FILE_NAME, GitCoordinate, LibraryManifest, LibraryName,
    LocalCoordinate, ManifestError, MavenCoordinate,
};

use crate::temp_dir::TempDir;

fn read(source: &str) -> Result<LibraryManifest, ManifestError> {
    LibraryManifest::from_source(Path::new(FILE_NAME), source)
}

fn error_message(source: &str) -> String {
    match read(source) {
        Ok(manifest) => panic!("expected error, got valid manifest: {manifest:?}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn missing_paths_defaults_to_src_and_explicit_empty_paths_is_preserved() {
    let empty_map = read("{}").expect("empty map is a valid manifest");
    assert!(empty_map.paths_defaulted());
    assert_eq!(
        empty_map.path_strings().collect::<Vec<_>>(),
        vec![DEFAULT_SOURCE_PATH]
    );
    assert_eq!(empty_map.paths()[0].span, None);
    assert_eq!(empty_map.paths_span(), None);
    assert!(empty_map.deps().is_empty());

    let deps_only = read("{:deps {vendor/widgets {:mvn/version \"1.2.3\"}}}")
        .expect("manifest without :paths defaults to src");
    assert!(deps_only.paths_defaulted());
    assert_eq!(deps_only.path_strings().collect::<Vec<_>>(), vec!["src"]);
    assert_eq!(deps_only.deps().len(), 1);

    let explicit_empty = read("{:paths []\n :deps {vendor/widgets {:mvn/version \"1.2.3\"}}}")
        .expect("explicit empty :paths is valid");
    assert!(!explicit_empty.paths_defaulted());
    assert!(explicit_empty.paths().is_empty());
    assert_eq!(
        explicit_empty.paths_span().map(|span| span.line_column()),
        Some((1, 9))
    );

    let explicit_src = read("{:paths [\"src\" \"resources\" \".\"]}")
        .expect("explicit :paths preserves declaration order");
    assert!(!explicit_src.paths_defaulted());
    assert_eq!(
        explicit_src.path_strings().collect::<Vec<_>>(),
        vec!["src", "resources", "."]
    );
    assert_eq!(
        explicit_src.paths()[0]
            .span
            .as_ref()
            .map(|span| span.line_column()),
        Some((1, 10))
    );
    assert_eq!(
        explicit_src.paths()[1]
            .span
            .as_ref()
            .map(|span| span.line_column()),
        Some((1, 16))
    );
}

#[test]
fn decodes_local_git_and_maven_coordinates_with_locations() {
    let source = r#";; Sample source library manifest
{:paths ["src" "cljs"]
 :deps
 {app/local-lib {:local/root "../local-lib"
                 :exclusions [org.clojure/clojure]}
  vendor/git-full {:git/url "https://example.com/lib.git"
                   :git/sha "0123456789ABCDEF0123456789abcdef01234567"
                   :git/tag "v1.2.3"
                   :deps/root "packages/core"
                   :exclusions [a/b c/d]}
  vendor/git-short {:git/url "file:///tmp/repo.git"
                    :git/sha "3372f3a"}
  vendor/git-sha256 {:git/url "/tmp/repo2"
                     :git/sha "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}
  vendor/widgets {:mvn/version "1.2.3"}
  org.clojure/data.json {:mvn/version "2.5.2-alpha1"
                         :exclusions [org.clojure/clojure]}
  #_vendor/discarded #_{:mvn/version "RELEASE"}}}
"#;

    let manifest = read(source).expect("valid manifest decodes cleanly");
    assert!(!manifest.paths_defaulted());
    assert_eq!(
        manifest.path_strings().collect::<Vec<_>>(),
        vec!["src", "cljs"]
    );
    assert_eq!(manifest.deps().len(), 6);
    assert_eq!(manifest.deps_span().map(|s| s.line_column()), Some((4, 2)));

    let local = &manifest.deps()[0];
    assert_eq!(local.library, LibraryName::parse("app/local-lib").unwrap());
    assert_eq!(local.library_span.line_column(), (4, 3));
    assert_eq!(local.coordinate_span.line_column(), (4, 17));
    assert_eq!(
        local.coordinate,
        Coordinate::Local(LocalCoordinate {
            root: "../local-lib".into(),
        })
    );
    assert_eq!(local.exclusions.len(), 1);
    assert_eq!(
        local.exclusions[0].library,
        LibraryName::parse("org.clojure/clojure").unwrap()
    );
    assert_eq!(local.exclusions[0].span.line_column(), (5, 31));

    let git_full = &manifest.deps()[1];
    assert_eq!(
        git_full.library,
        LibraryName::parse("vendor/git-full").unwrap()
    );
    assert_eq!(git_full.library_span.line_column(), (6, 3));
    assert_eq!(
        git_full.coordinate,
        Coordinate::Git(GitCoordinate {
            url: "https://example.com/lib.git".into(),
            sha: "0123456789abcdef0123456789abcdef01234567".into(),
            tag: Some("v1.2.3".into()),
            deps_root: Some("packages/core".into()),
        })
    );
    assert_eq!(
        git_full
            .exclusions
            .iter()
            .map(|e| e.library.to_string())
            .collect::<Vec<_>>(),
        vec!["a/b", "c/d"]
    );

    let git_short = &manifest.deps()[2];
    assert_eq!(
        git_short.coordinate,
        Coordinate::Git(GitCoordinate {
            url: "file:///tmp/repo.git".into(),
            sha: "3372f3a".into(),
            tag: None,
            deps_root: None,
        })
    );

    let git_sha256 = &manifest.deps()[3];
    assert_eq!(
        git_sha256.coordinate,
        Coordinate::Git(GitCoordinate {
            url: "/tmp/repo2".into(),
            sha: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into(),
            tag: None,
            deps_root: None,
        })
    );

    let maven = &manifest.deps()[4];
    assert_eq!(
        maven.coordinate,
        Coordinate::Maven(MavenCoordinate {
            version: "1.2.3".into(),
        })
    );

    let lookup = manifest
        .dependency(&LibraryName::parse("org.clojure/data.json").unwrap())
        .expect("lookup by LibraryName succeeds");
    assert_eq!(
        lookup.coordinate,
        Coordinate::Maven(MavenCoordinate {
            version: "2.5.2-alpha1".into(),
        })
    );
    assert_eq!(
        manifest.error(&lookup.library_span, "conflict").to_string(),
        "deps.edn:16:3: conflict"
    );
}

#[test]
fn decodes_namespaced_maps_in_deps_edn() {
    let source = r#"{:deps {vendor/widgets #:mvn{:version "1.2.3"}
        vendor/repo #:git{:url "https://example.com/r.git"
                          :sha "abcdef0"
                          :tag "v0.1.0"
                          :deps/root "lib"
                          :_/exclusions [other/lib]}
        vendor/local #:local{:root "../local"}}}"#;

    let manifest = read(source).expect("namespaced maps are valid EDN in deps.edn");
    assert_eq!(manifest.deps().len(), 3);
    assert_eq!(
        manifest.deps()[0].coordinate,
        Coordinate::Maven(MavenCoordinate {
            version: "1.2.3".into(),
        })
    );
    assert_eq!(
        manifest.deps()[1].coordinate,
        Coordinate::Git(GitCoordinate {
            url: "https://example.com/r.git".into(),
            sha: "abcdef0".into(),
            tag: Some("v0.1.0".into()),
            deps_root: Some("lib".into()),
        })
    );
    assert_eq!(
        manifest.deps()[1].exclusions[0].library.to_string(),
        "other/lib"
    );
    assert_eq!(
        manifest.deps()[2].coordinate,
        Coordinate::Local(LocalCoordinate {
            root: "../local".into(),
        })
    );
}

#[test]
fn reads_manifest_from_disk_and_reports_file_path_on_errors() {
    let dir = TempDir::new("manifest-read");
    let manifest_path = dir.path().join(FILE_NAME);
    fs::write(
        &manifest_path,
        "{:paths [\"src\"]\n :deps {vendor/widgets {:mvn/version \"1.2.3\"}}}\n",
    )
    .unwrap();

    let manifest = LibraryManifest::read(&manifest_path).expect("reads deps.edn from disk");
    assert_eq!(manifest.path(), manifest_path.as_path());
    assert_eq!(manifest.path_strings().collect::<Vec<_>>(), vec!["src"]);
    assert_eq!(manifest.deps().len(), 1);

    // Invalid manifest on disk includes the full path, line, and column.
    let bad_path = dir.path().join("bad-deps.edn");
    fs::write(
        &bad_path,
        "{:paths [\"src\"]\n :deps {vendor/widgets {:mvn/version \"RELEASE\"}}}\n",
    )
    .unwrap();
    let err = LibraryManifest::read(&bad_path).unwrap_err();
    assert_eq!(err.path, bad_path);
    assert_eq!(err.location, Some((2, 38)));
    assert_eq!(
        err.to_string(),
        format!(
            "{}:2:38: :mvn/version for vendor/widgets must be an exact version; dynamic version \"RELEASE\" is not supported",
            bad_path.display()
        )
    );

    // Missing file produces an unlocated I/O diagnostic naming the path.
    let missing_path = dir.path().join("missing/deps.edn");
    let missing_err = LibraryManifest::read(&missing_path).unwrap_err();
    assert_eq!(missing_err.path, missing_path);
    assert_eq!(missing_err.location, None);
    assert!(
        missing_err.to_string().starts_with(&format!(
            "{}: cannot read manifest file:",
            missing_path.display()
        )),
        "unexpected error: {missing_err}"
    );
}

#[test]
fn ignores_unrelated_inactive_jvm_aliases_and_tool_keys() {
    let source = r#"{:paths ["src"]
 :deps {vendor/widgets {:mvn/version "1.2.3"}}
 :cljd/opts {:kind :dart :main app.main}
 :mvn/repos {"clojars" {:url "https://repo.clojars.org/"}}
 :aliases
 {:dev {:extra-paths ["dev" "test"]
        :jvm-opts ^:replace ["-Xmx2g" "--enable-native-access=ALL-UNNAMED"]
        :extra-deps {com.github.liquidz/antq {:mvn/version "RELEASE"}
                     io.github.cognitect-labs/test-runner {:git/tag "v0.5.1"
                                                           :git/sha "dfb30dd"}
                     com.cognitect/test-runner {:git/url "https://github.com/cognitect-labs/test-runner"
                                                :sha "a522ab2851a2aa5bf9c22a942b45287a3a019310"}
                     com.example/native {:mvn/version "1.0.0"
                                         :classifier "linux-x86_64"}}}
  :build {:ns-default build
          :replace-deps ^:replace {io.github.clojure/tools.build {:mvn/version "LATEST"}}
          :exec-fn build/jar
          :exec-args {:built-at #inst "2026-01-01T00:00:00Z"
                      :pattern #"^app\..*-test$"}}
  :clein/build {:lib vendor/app
                :src-dirs ["src"]}}}
"#;

    let manifest = read(source).expect("inactive JVM aliases must be ignored");
    assert_eq!(manifest.path_strings().collect::<Vec<_>>(), vec!["src"]);
    assert_eq!(manifest.deps().len(), 1);
    assert_eq!(
        manifest.deps()[0].library,
        LibraryName::parse("vendor/widgets").unwrap()
    );
    assert_eq!(
        manifest.deps()[0].coordinate,
        Coordinate::Maven(MavenCoordinate {
            version: "1.2.3".into(),
        })
    );
}

#[test]
fn inactive_aliases_do_not_mask_unsupported_active_dependencies() {
    let source = r#"{:paths ["src"]
 :deps {vendor/ok {:mvn/version "1.0.0"}
        io.github.user/repo {:git/sha "0123456789abcdef0123456789abcdef01234567"}}
 :aliases {:dev {:jvm-opts ["-Xmx2g"]
                 :extra-deps {com.github.liquidz/antq {:mvn/version "RELEASE"}}}}}
"#;

    assert_eq!(
        error_message(source),
        "deps.edn:3:29: Git dependency io.github.user/repo is missing required :git/url (implicit Git host URLs are not supported)"
    );
}

#[test]
fn reports_mixed_malformed_and_unsupported_coordinates_with_exact_locations() {
    let cases: &[(&str, &str)] = &[
        // Mixed coordinates.
        (
            "{:deps\n {vendor/a {:local/root \"../a\"\n            :mvn/version \"1.0.0\"}}}",
            "deps.edn:3:13: dependency vendor/a mixes local (:local/root) and Maven (:mvn/version) coordinates; specify only one coordinate type",
        ),
        (
            "{:deps\n {vendor/a {:local/root \"../a\"\n            :git/url \"https://example.com/a.git\"\n            :git/sha \"0123456\"}}}",
            "deps.edn:3:13: dependency vendor/a mixes local (:local/root) and Git (:git/url) coordinates; specify only one coordinate type",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"\n            :git/url \"https://example.com/a.git\"\n            :git/sha \"0123456\"}}}",
            "deps.edn:3:13: dependency vendor/a mixes Maven (:mvn/version) and Git (:git/url) coordinates; specify only one coordinate type",
        ),
        (
            "{:deps\n {vendor/a {:local/root \"../a\"\n            :deps/root \"sub\"}}}",
            "deps.edn:3:13: dependency vendor/a mixes local (:local/root) and Git (:deps/root) coordinates; specify only one coordinate type",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"\n            :deps/root \"sub\"}}}",
            "deps.edn:3:13: dependency vendor/a mixes Maven (:mvn/version) and Git (:deps/root) coordinates; specify only one coordinate type",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"\n            :git/tag \"v1.0.0\"}}}",
            "deps.edn:3:13: dependency vendor/a mixes Maven (:mvn/version) and Git (:git/tag) coordinates; specify only one coordinate type",
        ),
        // Incomplete Git coordinates.
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"}}}",
            "deps.edn:2:12: Git dependency vendor/a is missing required :git/sha",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/tag \"v1.0.0\"}}}",
            "deps.edn:2:12: Git dependency vendor/a is missing required :git/sha",
        ),
        (
            "{:deps\n {vendor/a {:git/sha \"0123456\"}}}",
            "deps.edn:2:12: Git dependency vendor/a is missing required :git/url (implicit Git host URLs are not supported)",
        ),
        (
            "{:deps\n {vendor/a {:git/tag \"v1.0.0\"}}}",
            "deps.edn:2:12: Git dependency vendor/a requires both :git/url and :git/sha",
        ),
        (
            "{:deps\n {vendor/a {:deps/root \"packages/a\"}}}",
            "deps.edn:2:12: Git dependency vendor/a requires both :git/url and :git/sha",
        ),
        // Empty / missing / non-map coordinates.
        (
            "{:deps\n {vendor/a {}}}",
            "deps.edn:2:12: coordinate for vendor/a is empty; expected :local/root, :git/url with :git/sha, or :mvn/version",
        ),
        (
            "{:deps\n {vendor/a {:exclusions [other/lib]}}}",
            "deps.edn:2:12: coordinate for vendor/a must specify :local/root, :git/url with :git/sha, or :mvn/version",
        ),
        (
            "{:deps\n {vendor/a \"1.0.0\"}}",
            "deps.edn:2:12: coordinate for vendor/a must be a map, got \"1.0.0\"",
        ),
        (
            "{:deps\n {vendor/a nil}}",
            "deps.edn:2:12: coordinate for vendor/a must be a map, got nil",
        ),
        // Unsupported active coordinate keys (never silently dropped).
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :sha \"0123456\"}}}",
            "deps.edn:3:13: unsupported key :sha in coordinate for vendor/a; use :git/sha",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/sha \"0123456\"\n            :tag \"v1.0\"}}}",
            "deps.edn:4:13: unsupported key :tag in coordinate for vendor/a; use :git/tag",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"\n            :classifier \"linux\"}}}",
            "deps.edn:3:13: unsupported key :classifier in coordinate for vendor/a",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"\n            :extension \"pom\"}}}",
            "deps.edn:3:13: unsupported key :extension in coordinate for vendor/a",
        ),
        (
            "{:deps\n {vendor/a {:local/root \"../a\"\n            :deps/manifest :pom}}}",
            "deps.edn:3:13: unsupported key :deps/manifest in coordinate for vendor/a",
        ),
        (
            "{:deps\n {vendor/a {:s3/bucket \"my-bucket\"}}}",
            "deps.edn:2:13: unsupported key :s3/bucket in coordinate for vendor/a",
        ),
        // Malformed library names and coordinate keys.
        (
            "{:deps\n {widgets {:mvn/version \"1.0.0\"}}}",
            "deps.edn:2:3: dependency name widgets in :deps must be a qualified symbol such as group/name",
        ),
        (
            "{:deps\n {:vendor/widgets {:mvn/version \"1.0.0\"}}}",
            "deps.edn:2:3: dependency name in :deps must be a qualified symbol such as group/name, got :vendor/widgets",
        ),
        (
            "{:deps\n {\"vendor/widgets\" {:mvn/version \"1.0.0\"}}}",
            "deps.edn:2:3: dependency name in :deps must be a qualified symbol such as group/name, got \"vendor/widgets\"",
        ),
        (
            "{:deps\n {/ {:mvn/version \"1.0.0\"}}}",
            "deps.edn:2:3: dependency name / in :deps must be a qualified symbol such as group/name",
        ),
        (
            "{:deps\n {../bad {:mvn/version \"1.0.0\"}}}",
            "deps.edn:2:3: dependency name ../bad in :deps must be a qualified symbol such as group/name",
        ),
        (
            "{:deps\n {vendor/a {\"mvn/version\" \"1.0.0\"}}}",
            "deps.edn:2:13: coordinate keys for vendor/a must be keywords, got \"mvn/version\"",
        ),
        // Malformed field values.
        (
            "{:deps\n {vendor/a {:local/root \"\"}}}",
            "deps.edn:2:25: :local/root for vendor/a must be a non-empty path string, got \"\"",
        ),
        (
            "{:deps\n {vendor/a {:local/root :src}}}",
            "deps.edn:2:25: :local/root for vendor/a must be a non-empty path string, got :src",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"   \"\n            :git/sha \"0123456\"}}}",
            "deps.edn:2:22: :git/url for vendor/a must be a non-empty URL string, got \"   \"",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/sha \"main\"}}}",
            "deps.edn:3:22: :git/sha for vendor/a must be a pinned hexadecimal commit SHA (7-40 or 64 hex characters), got \"main\"",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/sha \"abc123\"}}}",
            "deps.edn:3:22: :git/sha for vendor/a must be a pinned hexadecimal commit SHA (7-40 or 64 hex characters), got \"abc123\"",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/sha \"0123456789abcdef0123456789abcdef012345678\"}}}",
            "deps.edn:3:22: :git/sha for vendor/a must be a pinned hexadecimal commit SHA (7-40 or 64 hex characters), got \"0123456789abcdef0123456789abcdef012345678\"",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/sha \"0123456\"\n            :git/tag \"\"}}}",
            "deps.edn:4:22: :git/tag for vendor/a must be a non-empty tag string, got \"\"",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/sha \"0123456\"\n            :deps/root \"\"}}}",
            "deps.edn:4:24: :deps/root for vendor/a must be a non-empty relative path string, got \"\"",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/sha \"0123456\"\n            :deps/root \"../outside\"}}}",
            "deps.edn:4:24: :deps/root for vendor/a must stay within the repository (relative path without ..), got \"../outside\"",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/sha \"0123456\"\n            :deps/root \"/etc/passwd\"}}}",
            "deps.edn:4:24: :deps/root for vendor/a must stay within the repository (relative path without ..), got \"/etc/passwd\"",
        ),
        (
            "{:deps\n {vendor/a {:git/url \"https://example.com/a.git\"\n            :git/sha \"0123456\"\n            :deps/root \"C:\\\\outside\"}}}",
            "deps.edn:4:24: :deps/root for vendor/a must stay within the repository (relative path without ..), got \"C:\\\\outside\"",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"\"}}}",
            "deps.edn:2:26: :mvn/version for vendor/a must be an exact version string, got \"\"",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version 1.0}}}",
            "deps.edn:2:26: :mvn/version for vendor/a must be an exact version string, got 1.0",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"RELEASE\"}}}",
            "deps.edn:2:26: :mvn/version for vendor/a must be an exact version; dynamic version \"RELEASE\" is not supported",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"LATEST\"}}}",
            "deps.edn:2:26: :mvn/version for vendor/a must be an exact version; dynamic version \"LATEST\" is not supported",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.2.3-SNAPSHOT\"}}}",
            "deps.edn:2:26: :mvn/version for vendor/a must be an exact version; dynamic version \"1.2.3-SNAPSHOT\" is not supported",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"[1.0,2.0)\"}}}",
            "deps.edn:2:26: :mvn/version for vendor/a must be an exact version; dynamic version \"[1.0,2.0)\" is not supported",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0/2.0\"}}}",
            "deps.edn:2:26: :mvn/version for vendor/a is not a valid Maven version: \"1.0/2.0\"",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"\n            :exclusions org.clojure/clojure}}}",
            "deps.edn:3:25: :exclusions for vendor/a must be a vector of qualified library symbols, got org.clojure/clojure",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"\n            :exclusions [clojure]}}}",
            "deps.edn:3:26: each entry in :exclusions for vendor/a must be a qualified symbol such as group/name, got clojure",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"\n            :exclusions [:org.clojure/clojure]}}}",
            "deps.edn:3:26: each entry in :exclusions for vendor/a must be a qualified symbol such as group/name, got :org.clojure/clojure",
        ),
    ];

    for (source, expected) in cases {
        assert_eq!(
            error_message(source),
            *expected,
            "unexpected diagnostic for:\n{source}"
        );
    }
}

#[test]
fn reports_duplicate_keys_with_first_and_second_locations() {
    let cases: &[(&str, &str)] = &[
        (
            "{:paths [\"src\"]\n :paths [\"other\"]}",
            "deps.edn:2:2: duplicate key :paths, first given at 1:2",
        ),
        (
            "{:deps {}\n :deps {}}",
            "deps.edn:2:2: duplicate key :deps, first given at 1:2",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"}\n  vendor/a {:mvn/version \"2.0.0\"}}}",
            "deps.edn:3:3: duplicate key vendor/a, first given at 2:3",
        ),
        (
            "{:deps\n {vendor/a {:mvn/version \"1.0.0\"\n            :mvn/version \"2.0.0\"}}}",
            "deps.edn:3:13: duplicate key :mvn/version, first given at 2:13",
        ),
        (
            "{:deps\n {vendor/a #:mvn{:version \"1.0.0\"\n                  :mvn/version \"2.0.0\"}}}",
            "deps.edn:3:19: duplicate key :mvn/version, first given at 2:18",
        ),
        (
            "{:aliases\n {:dev {}\n  :dev {}}}",
            "deps.edn:3:3: duplicate key :dev, first given at 2:3",
        ),
        (
            "{:aliases\n {:dev {:jvm-opts []\n        :jvm-opts []}}}",
            "deps.edn:3:9: duplicate key :jvm-opts, first given at 2:9",
        ),
        (
            "{:aliases\n {:dev {:nums {1 :a\n               1.0 :b}}}}",
            "deps.edn:3:16: duplicate key 1.0, first given at 2:16",
        ),
        (
            "{:aliases\n {:dev {:tags #{:a :a}}}}",
            "deps.edn:2:20: duplicate element :a, first given at 2:17",
        ),
    ];

    for (source, expected) in cases {
        assert_eq!(
            error_message(source),
            *expected,
            "unexpected duplicate-key diagnostic for:\n{source}"
        );
    }
}

#[test]
fn reports_top_level_paths_deps_syntax_and_non_edn_errors_with_locations() {
    let cases: &[(&str, &str)] = &[
        (
            "   \n;; only comments\n",
            "deps.edn:1:1: the manifest file is empty; it must hold one EDN map, such as {:paths [\"src\"] :deps {...}}",
        ),
        (
            "{:paths [\"src\"]}\n{:deps {}}",
            "deps.edn:2:1: deps.edn holds one map; this is a second form",
        ),
        (
            "[\"src\"]",
            "deps.edn:1:1: deps.edn must be an EDN map, got [\"src\"]",
        ),
        (
            "{\"paths\" [\"src\"]}",
            "deps.edn:1:2: top-level keys in deps.edn must be keywords, got \"paths\"",
        ),
        (
            "{:paths \"src\"}",
            "deps.edn:1:9: :paths must be a vector of path strings, got \"src\"",
        ),
        (
            "{:paths [\"src\" \"\"]}",
            "deps.edn:1:16: each entry in :paths must be a non-empty path string, got \"\"",
        ),
        (
            "{:paths [\"src\"\n         :resources]}",
            "deps.edn:2:10: each entry in :paths must be a non-empty path string, got :resources",
        ),
        (
            "{:paths [\"\\ud800\"]}",
            "deps.edn:1:10: each entry in :paths must be a non-empty path string, got \"\\ud800\"",
        ),
        (
            "{:deps []}",
            "deps.edn:1:8: :deps must be a map of library symbols to coordinates, got []",
        ),
        (
            "{:aliases []}",
            "deps.edn:1:11: :aliases must be a map of alias keywords to alias maps, got []",
        ),
        // Unsupported active top-level keys and common typos.
        (
            "{:paths [\"src\"]\n :deps/prep-lib {:ensure \"classes\" :fn compile}}",
            "deps.edn:2:2: :deps/prep-lib is not supported: light-cljs runs no dependency build hooks",
        ),
        (
            "{:extra-deps {vendor/a {:mvn/version \"1.0.0\"}}}",
            "deps.edn:1:2: :extra-deps belongs inside an alias under :aliases, not at the top level of deps.edn",
        ),
        (
            "{:override-deps {vendor/a {:local/root \"../a\"}}}",
            "deps.edn:1:2: :override-deps belongs inside an alias under :aliases, not at the top level of deps.edn",
        ),
        (
            "{:dependencies [[vendor/a \"1.0.0\"]]}",
            "deps.edn:1:2: :dependencies is not a deps.edn key; use :deps",
        ),
        (
            "{:source-paths [\"src\"]}",
            "deps.edn:1:2: :source-paths belongs in light-cljs.edn; use :paths in deps.edn",
        ),
        (
            "{:dep {vendor/a {:mvn/version \"1.0.0\"}}}",
            "deps.edn:1:2: unknown top-level key :dep in deps.edn; did you mean :deps?",
        ),
        (
            "{:path [\"src\"]}",
            "deps.edn:1:2: unknown top-level key :path in deps.edn; did you mean :paths?",
        ),
        (
            "{:alias {:dev {}}}",
            "deps.edn:1:2: unknown top-level key :alias in deps.edn; did you mean :aliases?",
        ),
        // Parser and non-EDN reader errors.
        (
            "{:paths [\"src\"]\n :deps}",
            "deps.edn:1:1: map requires an even number of forms",
        ),
        (
            "{:paths [\"src\"]\n :deps {vendor/a {:mvn/version \"1.0.0\"}}",
            "deps.edn:2:41: unexpected end of input; expected a closing delimiter",
        ),
        (
            "{:paths [\"src\"\r\n         :bad]}",
            "deps.edn:2:10: each entry in :paths must be a non-empty path string, got :bad",
        ),
        (
            "{:paths [\"a\\u0000b\"]}",
            "deps.edn:1:10: each entry in :paths must be a non-empty path string, got \"a\\u0000b\"",
        ),
        (
            "{:deps {vendor/a {:local/root \"a\\u0000b\"}}}",
            "deps.edn:1:31: :local/root for vendor/a must be a non-empty path string, got \"a\\u0000b\"",
        ),
        (
            "{:deps {vendor/a {:local/root \"\\ud800\"}}}",
            "deps.edn:1:31: :local/root for vendor/a must be a non-empty path string, got \"\\ud800\"",
        ),
        (
            "{:paths [::src]}",
            "deps.edn:1:10: ::src: EDN has no auto-resolved keywords; write the namespace in full",
        ),
        (
            "{:deps {vendor/a #::{:version \"1.0.0\"}}}",
            "deps.edn:1:18: EDN has no auto-resolved namespaced maps; write the namespace in full",
        ),
        (
            "{:paths #(\"src\")}",
            "deps.edn:1:9: #(...) is code; deps.edn holds EDN data",
        ),
        (
            "{:paths #?(:cljs [\"src\"])}",
            "deps.edn:1:9: #?: deps.edn is EDN, which has no reader conditionals",
        ),
        (
            "{:paths #=(+ 1 2)}",
            "deps.edn:1:9: #=: deps.edn is EDN, which has no reader evaluation",
        ),
        (
            "{:paths '[\"src\"]}",
            "deps.edn:1:9: deps.edn is EDN, which has no quote form",
        ),
        (
            "{:paths ^:replace [\"src\"]}",
            "deps.edn:1:9: ^: metadata is not supported in active deps.edn sections",
        ),
        (
            "{:paths #light-cljs/env \"PATHS\"}",
            "deps.edn:1:9: #light-cljs/env: tagged literals are not supported in active deps.edn sections",
        ),
    ];

    for (source, expected) in cases {
        assert_eq!(
            error_message(source),
            *expected,
            "unexpected diagnostic for:\n{source}"
        );
    }
}

#[test]
fn coordinate_equality_ignores_source_locations_and_empty_deps_decodes() {
    let first = read("{:deps {vendor/widgets {:mvn/version \"1.2.3\"}}}").unwrap();
    let second =
        read("\n\n{:paths []\n :deps {vendor/widgets {:mvn/version \"1.2.3\"}}}\n").unwrap();
    assert_eq!(first.deps()[0].coordinate, second.deps()[0].coordinate);
    assert_ne!(
        first.deps()[0].coordinate_span.line_column(),
        second.deps()[0].coordinate_span.line_column()
    );

    let empty_deps = read("{:deps {} :aliases {:legacy [\"-Xmx1g\"] :empty nil}}").unwrap();
    assert!(empty_deps.deps().is_empty());
    assert!(empty_deps.paths_defaulted());
    assert_eq!(empty_deps.path_strings().collect::<Vec<_>>(), vec!["src"]);
}

#[test]
fn rejects_reader_conditionals_and_unpaired_children_in_maps() {
    let cases: &[(&str, &str)] = &[
        (
            "{:deps {vendor/a {:local/root \"a\"} #?@(:cljs [vendor/b {:mvn/version \"LATEST\"}])}}",
            "deps.edn:1:36: #?@: deps.edn is EDN, which has no reader conditionals",
        ),
        (
            "{:deps {#?@(:cljs [vendor/b {:mvn/version \"LATEST\"}])}}",
            "deps.edn:1:9: #?@: deps.edn is EDN, which has no reader conditionals",
        ),
        (
            "{:paths [\"src\"] #?(:cljs :deps)}",
            "deps.edn:1:17: #?: deps.edn is EDN, which has no reader conditionals",
        ),
        (
            "{:deps {vendor/a {:local/root \"a\" #?@(:cljs [:mvn/version \"1.0.0\"])}}}",
            "deps.edn:1:35: #?@: deps.edn is EDN, which has no reader conditionals",
        ),
        (
            "{:deps {vendor/a #:local{:root \"a\" #?@(:cljs [:exclusions []])}}}",
            "deps.edn:1:36: #?@: deps.edn is EDN, which has no reader conditionals",
        ),
        (
            "#:foo{:bar 1 #?@(:cljs [:baz 2])}",
            "deps.edn:1:14: #?@: deps.edn is EDN, which has no reader conditionals",
        ),
        (
            "{:aliases {:dev {:jvm-opts [] #?@(:clj [:extra-deps {}])}}}",
            "deps.edn:1:31: #?@: deps.edn is EDN, which has no reader conditionals",
        ),
        (
            "{:deps {#?@(:cljs [vendor/b {:mvn/version \"LATEST\"}]) vendor/a {:local/root \"a\"}}}",
            "deps.edn:1:9: #?@: deps.edn is EDN, which has no reader conditionals",
        ),
        (
            "{:deps {#?@(:cljs [vendor/a {:local/root \"a\"}]) #?@(:clj [vendor/b {:mvn/version \"LATEST\"}])}}",
            "deps.edn:1:9: #?@: deps.edn is EDN, which has no reader conditionals",
        ),
    ];

    for (source, expected) in cases {
        assert_eq!(
            error_message(source),
            *expected,
            "unexpected diagnostic for:\n{source}"
        );
    }
}

fn read_with_aliases(source: &str, aliases: &[&str]) -> Result<LibraryManifest, ManifestError> {
    let owned: Vec<String> = aliases.iter().map(|s| (*s).to_owned()).collect();
    LibraryManifest::from_source_with_aliases(Path::new(FILE_NAME), source, &owned)
}

#[test]
fn decodes_selected_root_aliases_in_deterministic_order_and_ignores_inactive_aliases() {
    let source = r#"{:paths ["src"]
 :deps {vendor/app {:mvn/version "1.0.0"}
        vendor/shared {:mvn/version "1.0.0"}}
 :aliases
 {:test {:extra-paths ["test"]
         :extra-deps {vendor/test-helper {:local/root "../test-helper"}}}
  :dev {:extra-paths ["dev"]
        :extra-deps {vendor/shared {:local/root "../shared-dev"}}
        :override-deps {vendor/transitive {:local/root "../transitive-dev"
                                           :exclusions [vendor/unwanted]}}}
  :local/hotfix {:extra-paths ["hotfix"]
                 :extra-deps {vendor/shared {:local/root "../shared-hotfix"}}
                 :override-deps {vendor/transitive {:local/root "../transitive-hotfix"}}}
  :empty {}
  :jvm-only {:jvm-opts ^:replace ["-Xmx2g"]
             :replace-deps ^:replace {com.github.liquidz/antq {:mvn/version "RELEASE"}}
             :exec-args {:built-at #inst "2026-01-01T00:00:00Z"}}}}
"#;

    // 1. Selecting [:test :dev] ignores :jvm-only and applies aliases in exact order.
    let manifest = read_with_aliases(source, &[":test", "dev", ":test", "empty"]).unwrap();
    assert_eq!(manifest.active_aliases(), &["test", "dev", "empty"]);
    assert!(!manifest.paths_defaulted());
    assert_eq!(
        manifest.path_strings().collect::<Vec<_>>(),
        vec!["src", "test", "dev"]
    );
    assert_eq!(manifest.deps().len(), 3);
    assert_eq!(
        manifest
            .dependency(&LibraryName::parse("vendor/shared").unwrap())
            .unwrap()
            .coordinate,
        Coordinate::Local(LocalCoordinate {
            root: "../shared-dev".into(),
        })
    );
    assert_eq!(
        manifest
            .dependency(&LibraryName::parse("vendor/test-helper").unwrap())
            .unwrap()
            .coordinate,
        Coordinate::Local(LocalCoordinate {
            root: "../test-helper".into(),
        })
    );
    assert_eq!(manifest.override_deps().len(), 1);
    let overridden = manifest
        .override_dependency(&LibraryName::parse("vendor/transitive").unwrap())
        .unwrap();
    assert_eq!(
        overridden.coordinate,
        Coordinate::Local(LocalCoordinate {
            root: "../transitive-dev".into(),
        })
    );
    assert_eq!(overridden.exclusions.len(), 1);
    assert_eq!(
        overridden.exclusions[0].library.to_string(),
        "vendor/unwanted"
    );

    // 2. Order matters deterministically: [:dev :local/hotfix] vs [:local/hotfix :dev].
    let dev_then_hotfix = read_with_aliases(source, &["dev", ":local/hotfix"]).unwrap();
    assert_eq!(
        dev_then_hotfix.path_strings().collect::<Vec<_>>(),
        vec!["src", "dev", "hotfix"]
    );
    assert_eq!(
        dev_then_hotfix
            .dependency(&LibraryName::parse("vendor/shared").unwrap())
            .unwrap()
            .coordinate,
        Coordinate::Local(LocalCoordinate {
            root: "../shared-hotfix".into(),
        })
    );
    assert_eq!(
        dev_then_hotfix
            .override_dependency(&LibraryName::parse("vendor/transitive").unwrap())
            .unwrap()
            .coordinate,
        Coordinate::Local(LocalCoordinate {
            root: "../transitive-hotfix".into(),
        })
    );

    let hotfix_then_dev = read_with_aliases(source, &[":local/hotfix", "dev"]).unwrap();
    assert_eq!(
        hotfix_then_dev.path_strings().collect::<Vec<_>>(),
        vec!["src", "hotfix", "dev"]
    );
    assert_eq!(
        hotfix_then_dev
            .dependency(&LibraryName::parse("vendor/shared").unwrap())
            .unwrap()
            .coordinate,
        Coordinate::Local(LocalCoordinate {
            root: "../shared-dev".into(),
        })
    );
    assert_eq!(
        hotfix_then_dev
            .override_dependency(&LibraryName::parse("vendor/transitive").unwrap())
            .unwrap()
            .coordinate,
        Coordinate::Local(LocalCoordinate {
            root: "../transitive-dev".into(),
        })
    );

    // 3. Omitted :paths keeps synthesized default "src" (span None) before explicit :extra-paths.
    let omitted_paths =
        read_with_aliases("{:aliases {:test {:extra-paths [\"test\"]}}}", &["test"]).unwrap();
    assert!(omitted_paths.paths_defaulted());
    assert_eq!(
        omitted_paths.path_strings().collect::<Vec<_>>(),
        vec!["src", "test"]
    );
    assert_eq!(omitted_paths.paths()[0].span, None);
    assert!(omitted_paths.paths()[1].span.is_some());

    // 4. Explicit :paths [] with :extra-paths yields only the extra paths.
    let empty_paths = read_with_aliases(
        "{:paths [] :aliases {:test {:extra-paths [\"test\"]}}}",
        &["test"],
    )
    .unwrap();
    assert!(!empty_paths.paths_defaulted());
    assert_eq!(empty_paths.path_strings().collect::<Vec<_>>(), vec!["test"]);

    // 5. Namespaced :aliases map works for qualified alias selection.
    let namespaced = read_with_aliases(
        "{:paths [] :aliases #:dev{:local {:extra-paths [\"local-src\"]}}}",
        &[":dev/local"],
    )
    .unwrap();
    assert_eq!(
        namespaced.path_strings().collect::<Vec<_>>(),
        vec!["local-src"]
    );
}

#[test]
fn reports_located_errors_for_invalid_or_missing_selected_aliases() {
    let cases: &[(&str, &[&str], &str)] = &[
        (
            "{:paths [\"src\"]}",
            &["dev"],
            "deps.edn:1:1: selected alias :dev is not defined in deps.edn (no :aliases map)",
        ),
        (
            "{:paths [\"src\"]\n :aliases {:test {:extra-paths [\"test\"]} :dev {}}}",
            &["typo"],
            "deps.edn:2:11: selected alias :typo is not defined in :aliases (defined aliases: :dev, :test)",
        ),
        (
            "{:aliases {}}",
            &["dev"],
            "deps.edn:1:11: selected alias :dev is not defined in :aliases (defined aliases: none)",
        ),
        (
            "{:aliases {:dev [\"not-a-map\"]}}",
            &["dev"],
            "deps.edn:1:17: selected alias :dev must be a map, got [\"not-a-map\"]",
        ),
        (
            "{:aliases\n {:dev {:extra-paths [\"dev\"]\n        :replace-deps {vendor/a {:mvn/version \"1.0.0\"}}}}}",
            &["dev"],
            "deps.edn:3:9: unsupported key :replace-deps in selected alias :dev; supported alias keys are :extra-paths, :extra-deps, and :override-deps",
        ),
        (
            "{:aliases\n {:dev {:jvm-opts [\"-Xmx2g\"]}}}",
            &["dev"],
            "deps.edn:2:9: unsupported key :jvm-opts in selected alias :dev; supported alias keys are :extra-paths, :extra-deps, and :override-deps",
        ),
        (
            "{:aliases\n {:dev {:paths [\"dev\"]}}}",
            &["dev"],
            "deps.edn:2:9: unsupported key :paths in selected alias :dev; supported alias keys are :extra-paths, :extra-deps, and :override-deps",
        ),
        (
            "{:aliases\n {:dev {:extra-paths ^:replace [\"test\"]}}}",
            &["dev"],
            "deps.edn:2:22: ^: metadata is not supported in active deps.edn sections",
        ),
        (
            "{:aliases\n {:dev {:extra-deps {vendor/a {:mvn/version \"RELEASE\"}}}}}",
            &["dev"],
            "deps.edn:2:45: :mvn/version for vendor/a must be an exact version; dynamic version \"RELEASE\" is not supported",
        ),
        (
            "{:aliases\n {:dev {:override-deps {vendor/a {:git/sha \"0123456\"}}}}}",
            &["dev"],
            "deps.edn:2:34: Git dependency vendor/a is missing required :git/url (implicit Git host URLs are not supported)",
        ),
        (
            "{:aliases\n {:dev {:extra-paths \"test\"}}}",
            &["dev"],
            "deps.edn:2:22: :extra-paths in alias :dev must be a vector of path strings, got \"test\"",
        ),
        (
            "{:aliases\n {:dev {:override-deps [vendor/a]}}}",
            &["dev"],
            "deps.edn:2:24: :override-deps in alias :dev must be a map of library symbols to coordinates, got [vendor/a]",
        ),
        (
            "{:aliases {}}",
            &["::dev"],
            "deps.edn: ::dev: auto-resolved keywords are not valid alias names; write the namespace in full",
        ),
    ];

    for (source, aliases, expected) in cases {
        let err = read_with_aliases(source, aliases)
            .expect_err("expected manifest error")
            .to_string();
        assert_eq!(
            err, *expected,
            "unexpected diagnostic for aliases {aliases:?} on:\n{source}"
        );
    }
}
