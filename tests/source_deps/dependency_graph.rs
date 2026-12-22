//! Tests for coordinate-agnostic dependency selection, diamond deduplication,
//! explicit application pins (including local replacements), per-path
//! `:exclusions`, transitive conflict explanations, cycle detection, and
//! removal of dependencies unique to displaced versions.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use light_cljs::{
    dependency_graph::{
        CoordinateMetadata, DeclarationSite, DependencyEdge, DependencyStep, GraphResolveErrorKind,
        LibraryOwner, MetadataProvider, OverridePin, ResolvedCoordinate, RootSpec, SelectionReason,
        edges_from_manifest, format_via, resolve_graph,
    },
    library_manifest::{GitCoordinate, LibraryManifest, LibraryName},
};

fn lib(name: &str) -> LibraryName {
    LibraryName::parse(name).unwrap_or_else(|| panic!("invalid library name: {name}"))
}

fn mvn(version: &str) -> ResolvedCoordinate {
    ResolvedCoordinate::maven(version)
}

fn local(path: &str) -> ResolvedCoordinate {
    ResolvedCoordinate::local(path)
}

fn git(url: &str, sha: &str, tag: Option<&str>, deps_root: Option<&str>) -> ResolvedCoordinate {
    ResolvedCoordinate::git(GitCoordinate {
        url: url.to_owned(),
        sha: sha.to_owned(),
        tag: tag.map(str::to_owned),
        deps_root: deps_root.map(str::to_owned),
    })
}

fn edge(name: &str, coord: ResolvedCoordinate) -> DependencyEdge {
    DependencyEdge::new(lib(name), coord)
}

fn via_names(via: &[DependencyStep]) -> String {
    format_via(via)
}

#[derive(Default)]
struct FakeMetadata {
    entries: BTreeMap<(LibraryName, ResolvedCoordinate), CoordinateMetadata>,
    loads: Vec<(LibraryName, ResolvedCoordinate)>,
    fail_on: BTreeMap<(LibraryName, ResolvedCoordinate), String>,
}

impl FakeMetadata {
    fn register(&mut self, name: &str, coord: ResolvedCoordinate, deps: Vec<DependencyEdge>) {
        self.entries
            .insert((lib(name), coord), CoordinateMetadata::new(deps));
    }

    fn register_failure(&mut self, name: &str, coord: ResolvedCoordinate, message: &str) {
        self.fail_on.insert((lib(name), coord), message.to_owned());
    }

    fn load_count(&self, name: &str, coord: &ResolvedCoordinate) -> usize {
        let target = lib(name);
        self.loads
            .iter()
            .filter(|(loaded_lib, loaded_coord)| {
                loaded_lib == &target && loaded_coord.same_pin(coord)
            })
            .count()
    }
}

impl MetadataProvider for FakeMetadata {
    type Error = String;

    fn load(
        &mut self,
        library: &LibraryName,
        coordinate: &ResolvedCoordinate,
    ) -> Result<CoordinateMetadata, Self::Error> {
        self.loads.push((library.clone(), coordinate.clone()));
        if let Some(message) = self.fail_on.get(&(library.clone(), coordinate.clone())) {
            return Err(message.clone());
        }
        // Match by semantic pin identity so Git tag-only differences reuse the same fixture.
        if let Some((_, metadata)) = self.entries.iter().find(|((entry_lib, entry_coord), _)| {
            entry_lib == library && entry_coord.same_pin(coordinate)
        }) {
            return Ok(metadata.clone());
        }
        Err(format!("missing metadata for {library} {coordinate}"))
    }
}

#[test]
fn deduplicates_diamonds_with_deterministic_output_and_single_metadata_load() {
    let git_with_tag = git(
        "https://example.com/shared.git",
        "0123456789abcdef0123456789abcdef01234567",
        Some("v1.0.0"),
        Some("./packages/shared/"),
    );
    let git_without_tag = git(
        "https://example.com/shared.git",
        "0123456789abcdef0123456789abcdef01234567",
        None,
        Some("packages/shared"),
    );

    let build_meta = || {
        let mut meta = FakeMetadata::default();
        meta.register(
            "vendor/a",
            mvn("1.0.0"),
            vec![edge("vendor/shared", git_with_tag.clone())],
        );
        meta.register(
            "vendor/b",
            mvn("1.0.0"),
            vec![edge("vendor/shared", git_without_tag.clone())],
        );
        meta.register(
            "vendor/shared",
            git_with_tag.clone(),
            vec![edge("vendor/leaf", local("/workspace/leaf"))],
        );
        meta.register("vendor/leaf", local("/workspace/leaf"), vec![]);
        meta
    };

    let root_ab = RootSpec::new(vec![
        edge("vendor/a", mvn("1.0.0")),
        edge("vendor/b", mvn("1.0.0")),
    ]);
    let root_ba = RootSpec::new(vec![
        edge("vendor/b", mvn("1.0.0")),
        edge("vendor/a", mvn("1.0.0")),
    ]);

    let mut meta1 = build_meta();
    let graph1 = resolve_graph(&root_ab, &mut meta1).expect("resolve a,b");
    let mut meta2 = build_meta();
    let graph2 = resolve_graph(&root_ba, &mut meta2).expect("resolve b,a");

    // Output order and contents are completely independent of input declaration order.
    assert_eq!(graph1, graph2);

    let selected_names: Vec<String> = graph1
        .libraries()
        .iter()
        .map(|entry| entry.library.to_string())
        .collect();
    assert_eq!(
        selected_names,
        vec!["vendor/a", "vendor/b", "vendor/shared", "vendor/leaf"]
    );

    let shared = graph1.get(&lib("vendor/shared")).unwrap();
    assert_eq!(shared.selection, SelectionReason::Transitive);
    assert_eq!(
        via_names(&shared.via),
        "project -> vendor/a -> vendor/shared"
    );
    assert_eq!(shared.duplicate_via.len(), 1);
    assert_eq!(
        via_names(&shared.duplicate_via[0]),
        "project -> vendor/b -> vendor/shared"
    );
    assert_eq!(shared.dependencies, vec![lib("vendor/leaf")]);

    let leaf = graph1.get(&lib("vendor/leaf")).unwrap();
    assert_eq!(
        via_names(&leaf.via),
        "project -> vendor/a -> vendor/shared -> vendor/leaf"
    );

    // Each selected coordinate's metadata is loaded exactly once.
    assert_eq!(meta1.load_count("vendor/a", &mvn("1.0.0")), 1);
    assert_eq!(meta1.load_count("vendor/b", &mvn("1.0.0")), 1);
    assert_eq!(meta1.load_count("vendor/shared", &git_with_tag), 1);
    assert_eq!(
        meta1.load_count("vendor/leaf", &local("/workspace/leaf")),
        1
    );
}

#[test]
fn handles_deep_diamond_chain_without_exponential_blowup() {
    // 20-level diamond ladder has 2^20 (> 1,000,000) distinct paths.
    let levels = 20usize;
    let mut meta = FakeMetadata::default();
    for i in 0..levels {
        let left_next = format!("vendor/l{}", i + 1);
        let right_next = format!("vendor/r{}", i + 1);
        let next_deps = if i + 1 == levels {
            vec![edge("vendor/sink", mvn("1.0.0"))]
        } else {
            vec![
                edge(&left_next, mvn("1.0.0")),
                edge(&right_next, mvn("1.0.0")),
            ]
        };
        meta.register(&format!("vendor/l{i}"), mvn("1.0.0"), next_deps.clone());
        meta.register(&format!("vendor/r{i}"), mvn("1.0.0"), next_deps);
    }
    meta.register("vendor/sink", mvn("1.0.0"), vec![]);

    let root = RootSpec::new(vec![
        edge("vendor/l0", mvn("1.0.0")),
        edge("vendor/r0", mvn("1.0.0")),
    ]);

    let graph = resolve_graph(&root, &mut meta).expect("resolve 20-level diamond");
    assert_eq!(graph.libraries().len(), levels * 2 + 1);
    assert_eq!(meta.loads.len(), levels * 2 + 1);
}

#[test]
fn reports_conflicting_transitive_versions_with_both_chains_and_locations() {
    let mut meta = FakeMetadata::default();
    meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![
            edge("vendor/shared", mvn("1.2.0"))
                .with_declaration(DeclarationSite::new("libs/a/deps.edn", None)),
        ],
    );
    meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/mid", mvn("1.0.0"))],
    );
    meta.register(
        "vendor/mid",
        mvn("1.0.0"),
        vec![
            edge("vendor/shared", mvn("2.0.0"))
                .with_declaration(DeclarationSite::new("libs/mid/deps.edn", None)),
        ],
    );
    meta.register("vendor/shared", mvn("1.2.0"), vec![]);
    meta.register("vendor/shared", mvn("2.0.0"), vec![]);

    // Reverse root order to confirm error reporting is deterministic.
    let root = RootSpec::new(vec![
        edge("vendor/b", mvn("1.0.0")),
        edge("vendor/a", mvn("1.0.0")),
    ]);

    let err = resolve_graph(&root, &mut meta).unwrap_err();
    match err.kind() {
        GraphResolveErrorKind::VersionConflict {
            library,
            first,
            second,
        } => {
            assert_eq!(library, &lib("vendor/shared"));
            assert_eq!(first.coordinate, mvn("1.2.0"));
            assert_eq!(
                via_names(&first.via),
                "project -> vendor/a -> vendor/shared"
            );
            assert_eq!(
                first.declared_at,
                Some(DeclarationSite::new("libs/a/deps.edn", None))
            );
            assert_eq!(second.coordinate, mvn("2.0.0"));
            assert_eq!(
                via_names(&second.via),
                "project -> vendor/b -> vendor/mid -> vendor/shared"
            );
            assert_eq!(
                second.declared_at,
                Some(DeclarationSite::new("libs/mid/deps.edn", None))
            );
        }
        other => panic!("expected VersionConflict, got {other:?}"),
    }

    let message = err.to_string();
    assert!(
        message.contains("conflicting transitive coordinates for vendor/shared")
            && message.contains("{:mvn/version \"1.2.0\"} via project -> vendor/a -> vendor/shared (libs/a/deps.edn)")
            && message.contains("{:mvn/version \"2.0.0\"} via project -> vendor/b -> vendor/mid -> vendor/shared (libs/mid/deps.edn)"),
        "unexpected conflict message:\n{message}"
    );

    // Mixed coordinate families (Maven vs Git, and Git different :deps/root) also conflict.
    let mut mixed_meta = FakeMetadata::default();
    let git_sub_a = git(
        "https://example.com/mono.git",
        "abcdef0123456789",
        None,
        Some("sub-a"),
    );
    let git_sub_b = git(
        "https://example.com/mono.git",
        "abcdef0123456789",
        None,
        Some("sub-b"),
    );
    mixed_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/x", git_sub_a.clone())],
    );
    mixed_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/x", git_sub_b.clone())],
    );
    mixed_meta.register("vendor/x", git_sub_a, vec![]);
    mixed_meta.register("vendor/x", git_sub_b, vec![]);

    let mixed_err = resolve_graph(
        &RootSpec::new(vec![
            edge("vendor/a", mvn("1.0.0")),
            edge("vendor/b", mvn("1.0.0")),
        ]),
        &mut mixed_meta,
    )
    .unwrap_err();
    assert!(matches!(
        mixed_err.kind(),
        GraphResolveErrorKind::VersionConflict { library, .. } if library == &lib("vendor/x")
    ));
}

#[test]
fn honors_explicit_application_pins_including_local_replacement_and_removes_displaced_only_deps() {
    let mut meta = FakeMetadata::default();
    let local_widgets = local("/workspace/my-widgets");

    // `vendor/ui` and `vendor/forms` request conflicting Maven versions of `vendor/widgets`.
    // Each displaced Maven version has unique transitive deps (including a conflict and cycle!)
    // plus a shared dep (`vendor/common`) that `vendor/other` still needs.
    meta.register(
        "vendor/ui",
        mvn("1.0.0"),
        vec![edge("vendor/widgets", mvn("1.0.0"))],
    );
    meta.register(
        "vendor/forms",
        mvn("1.0.0"),
        vec![edge("vendor/widgets", mvn("1.5.0"))],
    );
    meta.register(
        "vendor/other",
        mvn("1.0.0"),
        vec![edge("vendor/common", mvn("1.0.0"))],
    );

    // Displaced versions are registered with unique deps (and would fail if ever loaded!).
    meta.register_failure(
        "vendor/widgets",
        mvn("1.0.0"),
        "displaced Maven 1.0.0 must not be loaded",
    );
    meta.register_failure(
        "vendor/widgets",
        mvn("1.5.0"),
        "displaced Maven 1.5.0 must not be loaded",
    );
    meta.register(
        "vendor/only-in-old",
        mvn("1.0.0"),
        vec![edge("vendor/deep-old", mvn("1.0.0"))],
    );

    // Local replacement introduces its own dependency `vendor/local-helper`.
    meta.register(
        "vendor/widgets",
        local_widgets.clone(),
        vec![edge("vendor/local-helper", mvn("3.0.0"))],
    );
    meta.register("vendor/local-helper", mvn("3.0.0"), vec![]);
    meta.register("vendor/common", mvn("1.0.0"), vec![]);

    let root = RootSpec::new(vec![
        edge("vendor/ui", mvn("1.0.0")),
        edge("vendor/forms", mvn("1.0.0")),
        edge("vendor/other", mvn("1.0.0")),
        edge("vendor/widgets", local_widgets.clone()),
    ]);

    let graph = resolve_graph(&root, &mut meta).expect("local replacement resolves conflict");

    let widgets = graph.get(&lib("vendor/widgets")).unwrap();
    assert_eq!(widgets.coordinate, local_widgets);
    assert_eq!(widgets.selection, SelectionReason::RootPin);
    assert_eq!(via_names(&widgets.via), "project -> vendor/widgets");
    assert_eq!(widgets.displaced.len(), 2);
    assert_eq!(widgets.displaced[0].coordinate, mvn("1.5.0"));
    assert_eq!(
        via_names(&widgets.displaced[0].via),
        "project -> vendor/forms -> vendor/widgets"
    );
    assert_eq!(widgets.displaced[1].coordinate, mvn("1.0.0"));
    assert_eq!(
        via_names(&widgets.displaced[1].via),
        "project -> vendor/ui -> vendor/widgets"
    );

    assert!(graph.contains(&lib("vendor/local-helper")));
    assert!(graph.contains(&lib("vendor/common")));
    assert!(!graph.contains(&lib("vendor/only-in-old")));
    assert!(!graph.contains(&lib("vendor/deep-old")));

    // `vendor/common` provenance comes solely from `vendor/other`.
    let common = graph.get(&lib("vendor/common")).unwrap();
    assert_eq!(
        via_names(&common.via),
        "project -> vendor/other -> vendor/common"
    );
    assert!(common.duplicate_via.is_empty());

    // Neither displaced coordinate was ever queried from the provider.
    assert_eq!(meta.load_count("vendor/widgets", &mvn("1.0.0")), 0);
    assert_eq!(meta.load_count("vendor/widgets", &mvn("1.5.0")), 0);
}

#[test]
fn removes_dependencies_unique_to_displaced_version_on_root_pin_downgrade_and_override() {
    // Part 1: Direct root pin downgrades transitive `vendor/core` from 2.0.0 to 1.0.0.
    // `vendor/only-in-v2 -> vendor/nested-v2` disappears; `vendor/shared` stays via `vendor/keep`.
    let mut meta = FakeMetadata::default();
    meta.register(
        "vendor/app-lib",
        mvn("1.0.0"),
        vec![edge("vendor/core", mvn("2.0.0"))],
    );
    meta.register(
        "vendor/keep",
        mvn("1.0.0"),
        vec![edge("vendor/shared", mvn("1.0.0"))],
    );
    meta.register(
        "vendor/core",
        mvn("2.0.0"),
        vec![
            edge("vendor/only-in-v2", mvn("1.0.0")),
            edge("vendor/shared", mvn("1.0.0")),
        ],
    );
    meta.register(
        "vendor/only-in-v2",
        mvn("1.0.0"),
        vec![edge("vendor/nested-v2", mvn("1.0.0"))],
    );
    meta.register("vendor/nested-v2", mvn("1.0.0"), vec![]);
    meta.register(
        "vendor/core",
        mvn("1.0.0"),
        vec![edge("vendor/only-in-v1", mvn("1.0.0"))],
    );
    meta.register("vendor/only-in-v1", mvn("1.0.0"), vec![]);
    meta.register("vendor/shared", mvn("1.0.0"), vec![]);

    let root = RootSpec::new(vec![
        edge("vendor/app-lib", mvn("1.0.0")),
        edge("vendor/keep", mvn("1.0.0")),
        edge("vendor/core", mvn("1.0.0")),
    ]);

    let graph = resolve_graph(&root, &mut meta).expect("downgrade pin succeeds");
    assert_eq!(
        graph.get(&lib("vendor/core")).unwrap().coordinate,
        mvn("1.0.0")
    );
    assert!(graph.contains(&lib("vendor/only-in-v1")));
    assert!(graph.contains(&lib("vendor/shared")));
    assert!(!graph.contains(&lib("vendor/only-in-v2")));
    assert!(!graph.contains(&lib("vendor/nested-v2")));
    assert_eq!(meta.load_count("vendor/core", &mvn("2.0.0")), 0);
    assert_eq!(meta.load_count("vendor/only-in-v2", &mvn("1.0.0")), 0);

    // Part 2: OverridePin overrides transitive version when reached, and does NOT pull in
    // unreferenced libraries.
    let mut override_meta = FakeMetadata::default();
    override_meta.register(
        "vendor/app-lib",
        mvn("1.0.0"),
        vec![edge("vendor/core", mvn("2.0.0"))],
    );
    override_meta.register(
        "vendor/core",
        mvn("2.0.0"),
        vec![edge("vendor/only-in-v2", mvn("1.0.0"))],
    );
    override_meta.register(
        "vendor/core",
        local("/workspace/core-override"),
        vec![edge("vendor/from-override", mvn("1.0.0"))],
    );
    override_meta.register("vendor/from-override", mvn("1.0.0"), vec![]);
    override_meta.register_failure(
        "vendor/unused",
        mvn("9.9.9"),
        "unused override must never be loaded",
    );

    let override_root = RootSpec::new(vec![edge("vendor/app-lib", mvn("1.0.0"))])
        .with_override(
            lib("vendor/core"),
            OverridePin::new(local("/workspace/core-override")),
        )
        .with_override(lib("vendor/unused"), OverridePin::new(mvn("9.9.9")));

    let override_graph =
        resolve_graph(&override_root, &mut override_meta).expect("override pin succeeds");
    let core = override_graph.get(&lib("vendor/core")).unwrap();
    assert_eq!(core.selection, SelectionReason::OverridePin);
    assert_eq!(core.coordinate, local("/workspace/core-override"));
    assert_eq!(core.displaced.len(), 1);
    assert_eq!(core.displaced[0].coordinate, mvn("2.0.0"));
    assert!(override_graph.contains(&lib("vendor/from-override")));
    assert!(!override_graph.contains(&lib("vendor/only-in-v2")));
    assert!(!override_graph.contains(&lib("vendor/unused")));
}

#[test]
fn applies_exclusions_per_path_across_diamonds_and_deep_diamonds() {
    // 1. Direct diamond where `vendor/a` excludes `vendor/shared` (at conflicting 1.0.0)
    //    while `vendor/b` keeps `vendor/shared` (at 2.0.0).
    //    Check both alphabetical orders (excluded branch first and active branch first).
    for (excluded_branch, active_branch) in [("vendor/a", "vendor/b"), ("vendor/b", "vendor/a")] {
        let mut meta = FakeMetadata::default();
        meta.register(
            excluded_branch,
            mvn("1.0.0"),
            vec![edge("vendor/shared", mvn("1.0.0"))],
        );
        meta.register(
            active_branch,
            mvn("1.0.0"),
            vec![edge("vendor/shared", mvn("2.0.0"))],
        );
        meta.register_failure(
            "vendor/shared",
            mvn("1.0.0"),
            "excluded version must never be loaded",
        );
        meta.register("vendor/shared", mvn("2.0.0"), vec![]);

        let root = RootSpec::new(vec![
            edge(excluded_branch, mvn("1.0.0")).with_exclusions([lib("vendor/shared")]),
            edge(active_branch, mvn("1.0.0")),
        ]);

        let graph = resolve_graph(&root, &mut meta).expect("one excluded edge avoids conflict");
        let shared = graph.get(&lib("vendor/shared")).unwrap();
        assert_eq!(shared.coordinate, mvn("2.0.0"));
        assert_eq!(
            via_names(&shared.via),
            format!("project -> {active_branch} -> vendor/shared")
        );
        assert!(shared.duplicate_via.is_empty());
        assert_eq!(graph.excluded_edges().len(), 1);
        assert_eq!(graph.excluded_edges()[0].library, lib("vendor/shared"));
        assert_eq!(
            via_names(&graph.excluded_edges()[0].parent_via),
            format!("project -> {excluded_branch}")
        );
        assert!(
            graph
                .get(&lib(excluded_branch))
                .unwrap()
                .dependencies
                .is_empty()
        );
        assert_eq!(
            graph.get(&lib(active_branch)).unwrap().dependencies,
            vec![lib("vendor/shared")]
        );
    }

    // 2. Deep diamond: `vendor/a` visits `vendor/mid` first with `:exclusions [vendor/leaf]`,
    //    then `vendor/b` visits `vendor/mid` WITHOUT exclusions. `vendor/leaf` must still be
    //    selected, and its provenance must reflect `vendor/b`, not `vendor/a`.
    let mut deep_meta = FakeMetadata::default();
    deep_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/mid", mvn("1.0.0"))],
    );
    deep_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/mid", mvn("1.0.0"))],
    );
    deep_meta.register(
        "vendor/mid",
        mvn("1.0.0"),
        vec![
            edge("vendor/leaf", mvn("1.0.0")),
            edge("vendor/always", mvn("1.0.0")),
        ],
    );
    deep_meta.register("vendor/leaf", mvn("1.0.0"), vec![]);
    deep_meta.register("vendor/always", mvn("1.0.0"), vec![]);

    let deep_root = RootSpec::new(vec![
        edge("vendor/a", mvn("1.0.0")).with_exclusions([lib("vendor/leaf")]),
        edge("vendor/b", mvn("1.0.0")),
    ]);

    let deep_graph = resolve_graph(&deep_root, &mut deep_meta).expect("deep diamond resolves");
    let leaf = deep_graph.get(&lib("vendor/leaf")).unwrap();
    assert_eq!(
        via_names(&leaf.via),
        "project -> vendor/b -> vendor/mid -> vendor/leaf"
    );
    assert!(leaf.duplicate_via.is_empty());
    assert_eq!(
        deep_graph.get(&lib("vendor/mid")).unwrap().dependencies,
        vec![lib("vendor/always"), lib("vendor/leaf")]
    );
    assert_eq!(deep_meta.load_count("vendor/mid", &mvn("1.0.0")), 1);

    // 3. Complementary exclusions across a diamond: `a` excludes `leaf1`, `b` excludes `leaf2`.
    let mut comp_meta = FakeMetadata::default();
    comp_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/mid", mvn("1.0.0"))],
    );
    comp_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/mid", mvn("1.0.0"))],
    );
    comp_meta.register(
        "vendor/mid",
        mvn("1.0.0"),
        vec![
            edge("vendor/leaf1", mvn("1.0.0")),
            edge("vendor/leaf2", mvn("1.0.0")),
        ],
    );
    comp_meta.register("vendor/leaf1", mvn("1.0.0"), vec![]);
    comp_meta.register("vendor/leaf2", mvn("1.0.0"), vec![]);

    let comp_root = RootSpec::new(vec![
        edge("vendor/a", mvn("1.0.0")).with_exclusions([lib("vendor/leaf1")]),
        edge("vendor/b", mvn("1.0.0")).with_exclusions([lib("vendor/leaf2")]),
    ]);
    let comp_graph = resolve_graph(&comp_root, &mut comp_meta).expect("complementary diamond");
    assert_eq!(
        via_names(&comp_graph.get(&lib("vendor/leaf1")).unwrap().via),
        "project -> vendor/b -> vendor/mid -> vendor/leaf1"
    );
    assert_eq!(
        via_names(&comp_graph.get(&lib("vendor/leaf2")).unwrap().via),
        "project -> vendor/a -> vendor/mid -> vendor/leaf2"
    );

    // 4. Excluding a library on every path removes it and its unique descendants completely.
    let mut all_excl_meta = FakeMetadata::default();
    all_excl_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/unwanted", mvn("1.0.0"))],
    );
    all_excl_meta.register_failure(
        "vendor/unwanted",
        mvn("1.0.0"),
        "fully excluded library must never be loaded",
    );
    let all_excl_root = RootSpec::new(vec![
        edge("vendor/a", mvn("1.0.0")).with_exclusions([lib("vendor/unwanted")]),
    ]);
    let all_excl_graph = resolve_graph(&all_excl_root, &mut all_excl_meta).unwrap();
    assert!(!all_excl_graph.contains(&lib("vendor/unwanted")));
}

#[test]
fn direct_root_exclusions_stay_on_declaring_path_and_overrides_apply_per_edge() {
    // 1. Root declares `vendor/a` (and in reverse order `vendor/z`) plus `vendor/c`
    //    pinned to 2.0.0 with `:exclusions [vendor/unwanted]`.
    //    `vendor/a` (or `vendor/z`) depends on `vendor/c` without exclusions, and
    //    `vendor/c` 2.0.0 depends on `vendor/unwanted`.
    //    `vendor/unwanted` is excluded along `project -> vendor/c`, NOT along the
    //    unexcluded `project -> vendor/a -> vendor/c -> vendor/unwanted` path.
    for other in ["vendor/a", "vendor/z"] {
        let mut meta = FakeMetadata::default();
        meta.register(other, mvn("1.0.0"), vec![edge("vendor/c", mvn("1.0.0"))]);
        meta.register(
            "vendor/c",
            mvn("2.0.0"),
            vec![edge("vendor/unwanted", mvn("1.0.0"))],
        );
        meta.register_failure(
            "vendor/c",
            mvn("1.0.0"),
            "displaced transitive coordinate for vendor/c must not be loaded",
        );
        meta.register("vendor/unwanted", mvn("1.0.0"), vec![]);

        let root = RootSpec::new(vec![
            edge(other, mvn("1.0.0")),
            edge("vendor/c", mvn("2.0.0")).with_exclusions([lib("vendor/unwanted")]),
        ]);
        let graph = resolve_graph(&root, &mut meta).unwrap();

        let c = graph.get(&lib("vendor/c")).unwrap();
        assert_eq!(c.coordinate, mvn("2.0.0"));
        assert_eq!(c.selection, SelectionReason::RootPin);
        assert_eq!(c.dependencies, vec![lib("vendor/unwanted")]);

        let unwanted = graph.get(&lib("vendor/unwanted")).unwrap();
        assert_eq!(
            via_names(&unwanted.via),
            format!("project -> {other} -> vendor/c -> vendor/unwanted")
        );
        assert!(unwanted.duplicate_via.is_empty());

        assert_eq!(graph.excluded_edges().len(), 1);
        assert_eq!(graph.excluded_edges()[0].library, lib("vendor/unwanted"));
        assert_eq!(
            via_names(&graph.excluded_edges()[0].parent_via),
            "project -> vendor/c"
        );
    }

    // 2. When `vendor/b` also directly depends on `vendor/unwanted`, both unexcluded
    //    paths are preserved: `project -> vendor/b -> vendor/unwanted` is primary
    //    (shorter) and `project -> vendor/a -> vendor/c -> vendor/unwanted` is recorded
    //    as duplicate provenance.
    let mut meta = FakeMetadata::default();
    meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/c", mvn("1.0.0"))],
    );
    meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/unwanted", mvn("1.0.0"))],
    );
    meta.register(
        "vendor/c",
        mvn("2.0.0"),
        vec![edge("vendor/unwanted", mvn("1.0.0"))],
    );
    meta.register("vendor/unwanted", mvn("1.0.0"), vec![]);

    let root_with_b = RootSpec::new(vec![
        edge("vendor/a", mvn("1.0.0")),
        edge("vendor/b", mvn("1.0.0")),
        edge("vendor/c", mvn("2.0.0")).with_exclusions([lib("vendor/unwanted")]),
    ]);
    let graph_with_b = resolve_graph(&root_with_b, &mut meta).unwrap();
    let unwanted = graph_with_b.get(&lib("vendor/unwanted")).unwrap();
    assert_eq!(
        via_names(&unwanted.via),
        "project -> vendor/b -> vendor/unwanted"
    );
    assert_eq!(unwanted.duplicate_via.len(), 1);
    assert_eq!(
        via_names(&unwanted.duplicate_via[0]),
        "project -> vendor/a -> vendor/c -> vendor/unwanted"
    );

    // 3. Direct root edge exclusions still stay on the direct root path even when
    //    an OverridePin replaces that direct root dependency's coordinate.
    let mut overridden_root_meta = FakeMetadata::default();
    overridden_root_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/c", mvn("1.0.0"))],
    );
    overridden_root_meta.register(
        "vendor/c",
        local("/workspace/c-override"),
        vec![edge("vendor/unwanted", mvn("1.0.0"))],
    );
    overridden_root_meta.register("vendor/unwanted", mvn("1.0.0"), vec![]);

    let overridden_root = RootSpec::new(vec![
        edge("vendor/a", mvn("1.0.0")),
        edge("vendor/c", mvn("2.0.0")).with_exclusions([lib("vendor/unwanted")]),
    ])
    .with_override(
        lib("vendor/c"),
        OverridePin::new(local("/workspace/c-override")),
    );
    let overridden_root_graph = resolve_graph(&overridden_root, &mut overridden_root_meta).unwrap();
    let unwanted = overridden_root_graph.get(&lib("vendor/unwanted")).unwrap();
    assert_eq!(
        via_names(&unwanted.via),
        "project -> vendor/a -> vendor/c -> vendor/unwanted"
    );

    // 4. An explicit OverridePin with its own `:exclusions` applies those exclusions
    //    to overridden edges targeting `vendor/c`, while unrelated paths keep `vendor/unwanted`.
    let mut override_excl_meta = FakeMetadata::default();
    override_excl_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/c", mvn("1.0.0"))],
    );
    override_excl_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/unwanted", mvn("1.0.0"))],
    );
    override_excl_meta.register(
        "vendor/c",
        mvn("2.0.0"),
        vec![edge("vendor/unwanted", mvn("1.0.0"))],
    );
    override_excl_meta.register("vendor/unwanted", mvn("1.0.0"), vec![]);

    let override_excl_only = RootSpec::new(vec![edge("vendor/a", mvn("1.0.0"))]).with_override(
        lib("vendor/c"),
        OverridePin::new(mvn("2.0.0")).with_exclusions([lib("vendor/unwanted")]),
    );
    let override_excl_graph = resolve_graph(&override_excl_only, &mut override_excl_meta).unwrap();
    assert!(!override_excl_graph.contains(&lib("vendor/unwanted")));

    let override_excl_with_b = RootSpec::new(vec![
        edge("vendor/a", mvn("1.0.0")),
        edge("vendor/b", mvn("1.0.0")),
    ])
    .with_override(
        lib("vendor/c"),
        OverridePin::new(mvn("2.0.0")).with_exclusions([lib("vendor/unwanted")]),
    );
    let override_excl_with_b_graph =
        resolve_graph(&override_excl_with_b, &mut override_excl_meta).unwrap();
    let unwanted = override_excl_with_b_graph
        .get(&lib("vendor/unwanted"))
        .unwrap();
    assert_eq!(
        via_names(&unwanted.via),
        "project -> vendor/b -> vendor/unwanted"
    );
    assert!(unwanted.duplicate_via.is_empty());
}

#[test]
fn detects_direct_indirect_cross_root_local_dir_and_exclusion_sensitive_cycles() {
    // 1. Direct self-cycle: project -> a -> a
    let mut self_meta = FakeMetadata::default();
    self_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/a", mvn("1.0.0"))],
    );
    let err = resolve_graph(
        &RootSpec::new(vec![edge("vendor/a", mvn("1.0.0"))]),
        &mut self_meta,
    )
    .unwrap_err();
    match err.kind() {
        GraphResolveErrorKind::Cycle { cycle, via, .. } => {
            let owners: Vec<String> = cycle.iter().map(|n| n.owner.to_string()).collect();
            assert_eq!(owners, vec!["vendor/a", "vendor/a"]);
            assert_eq!(via_names(via), "project -> vendor/a -> vendor/a");
        }
        other => panic!("expected Cycle, got {other:?}"),
    }
    assert!(
        err.to_string()
            .contains("dependency cycle: vendor/a -> vendor/a")
    );

    // 2. Deeper indirect cycle: project -> top -> a -> b -> c -> a
    let mut deep_meta = FakeMetadata::default();
    deep_meta.register(
        "vendor/top",
        mvn("1.0.0"),
        vec![edge("vendor/a", mvn("1.0.0"))],
    );
    deep_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/b", mvn("1.0.0"))],
    );
    deep_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/c", mvn("1.0.0"))],
    );
    deep_meta.register(
        "vendor/c",
        mvn("1.0.0"),
        vec![edge("vendor/a", mvn("1.0.0"))],
    );
    let err = resolve_graph(
        &RootSpec::new(vec![edge("vendor/top", mvn("1.0.0"))]),
        &mut deep_meta,
    )
    .unwrap_err();
    match err.kind() {
        GraphResolveErrorKind::Cycle { cycle, via, .. } => {
            let owners: Vec<String> = cycle.iter().map(|n| n.owner.to_string()).collect();
            assert_eq!(owners, vec!["vendor/a", "vendor/b", "vendor/c", "vendor/a"]);
            assert_eq!(
                via_names(via),
                "project -> vendor/top -> vendor/a -> vendor/b -> vendor/c -> vendor/a"
            );
        }
        other => panic!("expected Cycle, got {other:?}"),
    }

    // 3. Cycle between two direct root dependencies: project -> a, project -> b, a -> b, b -> a.
    //    Both `a` and `b` are visited at BFS depth 1; the cycle checker must still catch `a -> b -> a`.
    let mut cross_root_meta = FakeMetadata::default();
    cross_root_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/b", mvn("1.0.0"))],
    );
    cross_root_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/a", mvn("1.0.0"))],
    );
    let err = resolve_graph(
        &RootSpec::new(vec![
            edge("vendor/a", mvn("1.0.0")),
            edge("vendor/b", mvn("1.0.0")),
        ]),
        &mut cross_root_meta,
    )
    .unwrap_err();
    match err.kind() {
        GraphResolveErrorKind::Cycle { cycle, via, .. } => {
            let owners: Vec<String> = cycle.iter().map(|n| n.owner.to_string()).collect();
            assert_eq!(owners, vec!["vendor/a", "vendor/b", "vendor/a"]);
            assert_eq!(
                via_names(via),
                "project -> vendor/a -> vendor/b -> vendor/a"
            );
        }
        other => panic!("expected Cycle, got {other:?}"),
    }

    // 4. Exclusion-sensitive cycle: `l -> x {:exclusions [l]}` blocks `l -> x -> l`,
    //    but `project -> x -> l -> x` IS still a genuine unexcluded cycle!
    let mut excl_cycle_meta = FakeMetadata::default();
    excl_cycle_meta.register(
        "vendor/l",
        mvn("1.0.0"),
        vec![edge("vendor/x", mvn("1.0.0")).with_exclusions([lib("vendor/l")])],
    );
    excl_cycle_meta.register(
        "vendor/x",
        mvn("1.0.0"),
        vec![edge("vendor/l", mvn("1.0.0"))],
    );
    let err = resolve_graph(
        &RootSpec::new(vec![
            edge("vendor/l", mvn("1.0.0")),
            edge("vendor/x", mvn("1.0.0")),
        ]),
        &mut excl_cycle_meta,
    )
    .unwrap_err();
    match err.kind() {
        GraphResolveErrorKind::Cycle { cycle, .. } => {
            let owners: Vec<String> = cycle.iter().map(|n| n.owner.to_string()).collect();
            assert_eq!(owners, vec!["vendor/x", "vendor/l", "vendor/x"]);
        }
        other => panic!("expected Cycle, got {other:?}"),
    }

    // 5. Cycle broken by per-path exclusions is NOT a cycle.
    let mut broken_meta = FakeMetadata::default();
    broken_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/b", mvn("1.0.0"))],
    );
    broken_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/a", mvn("1.0.0"))],
    );
    let broken_root = RootSpec::new(vec![
        edge("vendor/a", mvn("1.0.0")).with_exclusions([lib("vendor/a")]),
    ]);
    let broken_graph =
        resolve_graph(&broken_root, &mut broken_meta).expect("excluded cycle passes");
    assert_eq!(broken_graph.libraries().len(), 2);

    // 6. Both directions mutually excluded across two direct roots is NOT a cycle.
    let mut mutual_excl_meta = FakeMetadata::default();
    mutual_excl_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/b", mvn("1.0.0")).with_exclusions([lib("vendor/a")])],
    );
    mutual_excl_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/a", mvn("1.0.0")).with_exclusions([lib("vendor/b")])],
    );
    let mutual_graph = resolve_graph(
        &RootSpec::new(vec![
            edge("vendor/a", mvn("1.0.0")),
            edge("vendor/b", mvn("1.0.0")),
        ]),
        &mut mutual_excl_meta,
    )
    .expect("mutually excluded edges do not form a cycle");
    assert_eq!(mutual_graph.libraries().len(), 2);

    // 7. Cycle back to root project directory via `:local/root`.
    let mut project_cycle_meta = FakeMetadata::default();
    project_cycle_meta.register(
        "vendor/a",
        local("/workspace/lib-a"),
        vec![edge("vendor/app", local("/workspace/app"))],
    );
    let err = resolve_graph(
        &RootSpec::new(vec![edge("vendor/a", local("/workspace/lib-a"))])
            .with_project_dir("/workspace/app"),
        &mut project_cycle_meta,
    )
    .unwrap_err();
    match err.kind() {
        GraphResolveErrorKind::Cycle { cycle, .. } => {
            assert_eq!(cycle.first().unwrap().owner, LibraryOwner::Project);
            assert_eq!(
                cycle.last().unwrap().owner,
                LibraryOwner::Library(lib("vendor/app"))
            );
        }
        other => panic!("expected project Cycle, got {other:?}"),
    }
    assert!(
        err.to_string()
            .contains("project ({:local/root \"/workspace/app\"})"),
        "expected project dir in cycle message: {err}"
    );

    // 8. Direct-root exclusion on `project -> vendor/c` must NOT suppress an
    //    unexcluded cycle reached through another root path (`vendor/a0 -> vendor/c -> vendor/b -> vendor/c`).
    //    Because `vendor/a0` visits `vendor/c` first with empty exclusions, BFS skips
    //    re-enqueuing `vendor/c` from `vendor/b`, so the cycle checker walk itself must
    //    also keep direct-root exclusions scoped to `project -> vendor/c`.
    let mut root_excl_cycle_meta = FakeMetadata::default();
    root_excl_cycle_meta.register(
        "vendor/a0",
        mvn("1.0.0"),
        vec![edge("vendor/c", mvn("1.0.0"))],
    );
    root_excl_cycle_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        vec![edge("vendor/c", mvn("1.0.0"))],
    );
    root_excl_cycle_meta.register(
        "vendor/c",
        mvn("1.0.0"),
        vec![edge("vendor/b", mvn("1.0.0"))],
    );
    let err = resolve_graph(
        &RootSpec::new(vec![
            edge("vendor/a0", mvn("1.0.0")),
            edge("vendor/b", mvn("1.0.0")),
            edge("vendor/c", mvn("1.0.0")).with_exclusions([lib("vendor/b")]),
        ]),
        &mut root_excl_cycle_meta,
    )
    .unwrap_err();
    match err.kind() {
        GraphResolveErrorKind::Cycle { cycle, .. } => {
            let owners: Vec<String> = cycle.iter().map(|n| n.owner.to_string()).collect();
            assert_eq!(owners, vec!["vendor/c", "vendor/b", "vendor/c"]);
        }
        other => panic!("expected Cycle, got {other:?}"),
    }
}

#[test]
fn bridges_library_manifests_with_located_conflicts_and_provider_error_chains() {
    let app_manifest = LibraryManifest::from_source(
        Path::new("/ws/app/deps.edn"),
        "{:deps {vendor/a {:mvn/version \"1.0.0\"}\n \
                 vendor/b {:mvn/version \"1.0.0\"}}}\n",
    )
    .unwrap();
    let a_manifest = LibraryManifest::from_source(
        Path::new("/ws/lib-a/deps.edn"),
        "{:deps {vendor/util {:mvn/version \"1.0.0\"}}}\n",
    )
    .unwrap();
    let b_manifest = LibraryManifest::from_source(
        Path::new("/ws/lib-b/deps.edn"),
        "{:deps {vendor/util {:mvn/version \"2.0.0\"}}}\n",
    )
    .unwrap();

    let identity_local =
        |_: &_, raw: &str| Ok::<PathBuf, std::convert::Infallible>(PathBuf::from(raw));
    let root = RootSpec::new(edges_from_manifest(&app_manifest, identity_local).unwrap());

    let mut meta = FakeMetadata::default();
    meta.register(
        "vendor/a",
        mvn("1.0.0"),
        edges_from_manifest(&a_manifest, identity_local).unwrap(),
    );
    meta.register(
        "vendor/b",
        mvn("1.0.0"),
        edges_from_manifest(&b_manifest, identity_local).unwrap(),
    );
    meta.register("vendor/util", mvn("1.0.0"), vec![]);
    meta.register("vendor/util", mvn("2.0.0"), vec![]);

    let err = resolve_graph(&root, &mut meta).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("/ws/lib-a/deps.edn:1:21")
            && msg.contains("/ws/lib-b/deps.edn:1:21")
            && msg.contains("project -> vendor/a -> vendor/util")
            && msg.contains("project -> vendor/b -> vendor/util"),
        "expected located conflict chains from manifests, got:\n{msg}"
    );

    // Resolving the same manifests when the app pins a `:local/root` replacement and
    // excludes a transitive dependency through `deps.edn`.
    let pinned_app_manifest = LibraryManifest::from_source(
        Path::new("/ws/app/deps.edn"),
        "{:deps {vendor/a {:mvn/version \"1.0.0\" :exclusions [vendor/util]}\n \
                 vendor/b {:mvn/version \"1.0.0\"}\n \
                 vendor/util {:local/root \"../local-util\"}}}\n",
    )
    .unwrap();
    let resolve_app_local =
        |_: &_, raw: &str| Ok::<PathBuf, std::convert::Infallible>(Path::new("/ws/app").join(raw));
    let pinned_root =
        RootSpec::new(edges_from_manifest(&pinned_app_manifest, resolve_app_local).unwrap());
    let mut pinned_meta = FakeMetadata::default();
    pinned_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        edges_from_manifest(&a_manifest, identity_local).unwrap(),
    );
    pinned_meta.register(
        "vendor/b",
        mvn("1.0.0"),
        edges_from_manifest(&b_manifest, identity_local).unwrap(),
    );
    pinned_meta.register("vendor/util", local("/ws/app/../local-util"), vec![]);
    let pinned_graph = resolve_graph(&pinned_root, &mut pinned_meta).unwrap();
    let util = pinned_graph.get(&lib("vendor/util")).unwrap();
    assert_eq!(util.coordinate, local("/ws/app/../local-util"));
    assert_eq!(util.selection, SelectionReason::RootPin);
    assert_eq!(util.displaced.len(), 1);
    assert_eq!(util.displaced[0].coordinate, mvn("2.0.0"));
    assert_eq!(pinned_graph.excluded_edges().len(), 1);
    assert_eq!(pinned_graph.excluded_edges()[0].library, lib("vendor/util"));

    // Duplicate root dependencies are rejected deterministically.
    let dup_err = resolve_graph(
        &RootSpec::new(vec![
            edge("vendor/a", mvn("1.0.0")),
            edge("vendor/a", mvn("2.0.0")),
        ]),
        &mut meta,
    )
    .unwrap_err();
    assert!(matches!(
        dup_err.kind(),
        GraphResolveErrorKind::DuplicateRootDependency { library, .. } if library == &lib("vendor/a")
    ));

    // Provider error includes the full dependency chain explaining why the library was needed.
    let mut missing_meta = FakeMetadata::default();
    missing_meta.register(
        "vendor/a",
        mvn("1.0.0"),
        vec![edge("vendor/missing", mvn("9.9.9"))],
    );
    let missing_err = resolve_graph(
        &RootSpec::new(vec![edge("vendor/a", mvn("1.0.0"))]),
        &mut missing_meta,
    )
    .unwrap_err();
    match missing_err.kind() {
        GraphResolveErrorKind::Metadata {
            library,
            coordinate,
            via,
            ..
        } => {
            assert_eq!(library, &lib("vendor/missing"));
            assert_eq!(coordinate, &mvn("9.9.9"));
            assert_eq!(via_names(via), "project -> vendor/a -> vendor/missing");
        }
        other => panic!("expected Metadata error, got {other:?}"),
    }
    assert!(
        missing_err
            .to_string()
            .contains("via project -> vendor/a -> vendor/missing"),
        "unexpected metadata error message: {missing_err}"
    );
}
