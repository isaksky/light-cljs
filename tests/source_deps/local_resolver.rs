//! Tests for local source library resolution (`:local/root`): relative path
//! resolution from another working directory, source-only `src` directories,
//! canonical duplicate deduplication (paths, diamonds, symlinks), missing
//! roots, cycles, conflicts, and deterministic provenance.

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use light_cljs::{
    canonical_path, compile_namespace,
    library_manifest::{Coordinate, FILE_NAME, LibraryName},
    local_resolver::{
        LibraryOwner, LibrarySource, LocalResolveErrorKind, PathDeclaration, resolve_manifest,
        resolve_project_dir,
    },
};

use crate::temp_dir::TempDir;

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, contents).unwrap();
}

fn canonical(path: &Path) -> PathBuf {
    canonical_path::canonicalize(path).unwrap()
}

/// Compute a relative path from `base` to `target` when both are absolute paths
/// sharing a root (always true on Unix and same-drive Windows).
fn relative_path_from(base: &Path, target: &Path) -> Option<PathBuf> {
    let base_components: Vec<Component<'_>> = base.components().collect();
    let target_components: Vec<Component<'_>> = target.components().collect();
    let mut common = 0;
    while common < base_components.len()
        && common < target_components.len()
        && base_components[common] == target_components[common]
    {
        common += 1;
    }
    if common == 0 {
        return None;
    }
    let mut rel = PathBuf::new();
    for comp in &base_components[common..] {
        if matches!(comp, Component::Normal(_)) {
            rel.push("..");
        }
    }
    for comp in &target_components[common..] {
        rel.push(comp.as_os_str());
    }
    Some(rel)
}

#[cfg(unix)]
fn symlink_dir(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[cfg(unix)]
fn symlink_file(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[test]
fn resolves_app_library_utility_from_another_working_directory() {
    let ws = TempDir::new("local-chain");
    let app_dir = ws.join("apps/web");
    let lib_dir = ws.join("packages/ui");
    let util_dir = ws.join("shared/util");

    write_file(
        &app_dir.join(FILE_NAME),
        "{:paths [\"src\"]\n :deps {vendor/ui {:local/root \"../../packages/ui\"}}}\n",
    );
    write_file(
        &app_dir.join("src/web/main.cljs"),
        "(ns web.main (:require [ui.core :as ui]))\n(defn answer [] (ui/greet))\n",
    );

    write_file(
        &lib_dir.join(FILE_NAME),
        "{:paths [\"cljs\" \"extra\"]\n :deps {vendor/util {:local/root \"../../shared/util\"}}}\n",
    );
    write_file(
        &lib_dir.join("cljs/ui/core.cljs"),
        "(ns ui.core (:require [util.math :as math] [ui.extra :as extra]))\n\
         (defn greet [] (+ (math/inc2 40) (extra/offset)))\n",
    );
    write_file(
        &lib_dir.join("extra/ui/extra.cljs"),
        "(ns ui.extra)\n(defn offset [] 1)\n",
    );

    // `vendor/util` omits `:paths` so it defaults to `src` relative to `util_dir`.
    write_file(&util_dir.join(FILE_NAME), "{}\n");
    write_file(
        &util_dir.join("src/util/math.cljs"),
        "(ns util.math)\n(defn inc2 [x] (+ x 2))\n",
    );

    // Current working directory is the repository checkout, completely outside `ws`.
    let cwd = canonical(&std::env::current_dir().unwrap());
    let app_manifest_abs = app_dir.join(FILE_NAME);
    assert!(
        !canonical(&ws).starts_with(&cwd),
        "test fixture should live outside current working directory"
    );

    let from_abs = resolve_manifest(&app_manifest_abs).expect("resolve via absolute manifest path");
    let from_dir = resolve_project_dir(&app_dir).expect("resolve via project dir");
    assert_eq!(from_abs, from_dir);

    // Also resolve using a relative path from `cwd` to `apps/web/deps.edn`.
    if let Some(rel_manifest) = relative_path_from(&cwd, &canonical(&app_manifest_abs)) {
        assert!(rel_manifest.is_relative());
        let from_rel = resolve_manifest(&rel_manifest)
            .expect("resolve via relative manifest path from another working directory");
        assert_eq!(from_rel, from_abs);
    }

    let app_src = canonical(&app_dir.join("src"));
    let lib_cljs = canonical(&lib_dir.join("cljs"));
    let lib_extra = canonical(&lib_dir.join("extra"));
    let util_src = canonical(&util_dir.join("src"));

    assert_eq!(
        from_abs.root_paths(),
        vec![
            app_src.clone(),
            lib_cljs.clone(),
            lib_extra.clone(),
            util_src.clone(),
        ]
    );
    assert_eq!(from_abs.root_manifest, canonical(&app_manifest_abs));
    assert_eq!(from_abs.root_dir, canonical(&app_dir));

    // Check provenance of every resolved root.
    assert_eq!(from_abs.roots[0].provenance.owner, LibraryOwner::Project);
    assert!(from_abs.roots[0].provenance.via.is_empty());
    assert_eq!(
        from_abs.roots[0].provenance.declaration,
        PathDeclaration::Explicit {
            declared_path: "src".into(),
            manifest: canonical(&app_manifest_abs),
            span: from_abs.roots[0]
                .provenance
                .declaration
                .declaration_span()
                .unwrap(),
        }
    );
    assert_eq!(
        from_abs.roots[0]
            .provenance
            .declaration
            .declaration_span()
            .unwrap()
            .line_column(),
        (1, 10)
    );

    let ui_name = LibraryName::parse("vendor/ui").unwrap();
    let util_name = LibraryName::parse("vendor/util").unwrap();

    assert_eq!(
        from_abs.roots[1].provenance.owner,
        LibraryOwner::Library(ui_name.clone())
    );
    assert_eq!(from_abs.roots[1].provenance.via.len(), 1);
    assert_eq!(from_abs.roots[1].provenance.via[0].library, ui_name);
    assert_eq!(
        from_abs.roots[1].provenance.via[0].declared_root,
        "../../packages/ui"
    );
    assert_eq!(
        from_abs.roots[1].provenance.via[0].declared_in,
        canonical(&app_manifest_abs)
    );
    assert_eq!(
        from_abs.roots[1].provenance.via[0].span.line_column(),
        (2, 19)
    );

    assert_eq!(
        from_abs.roots[3].provenance.owner,
        LibraryOwner::Library(util_name.clone())
    );
    assert_eq!(from_abs.roots[3].provenance.via.len(), 2);
    assert_eq!(from_abs.roots[3].provenance.via[0].library, ui_name);
    assert_eq!(from_abs.roots[3].provenance.via[1].library, util_name);
    assert_eq!(
        from_abs.roots[3].provenance.via[1].declared_root,
        "../../shared/util"
    );
    assert_eq!(
        from_abs.roots[3].provenance.via[1].declared_in,
        canonical(&lib_dir.join(FILE_NAME))
    );
    assert_eq!(
        from_abs.roots[3].provenance.declaration,
        PathDeclaration::ManifestDefault {
            manifest: canonical(&util_dir.join(FILE_NAME)),
        }
    );

    // Verify the resolved roots work directly with the compiler's source root loader.
    let compiled = compile_namespace("web.main", &from_abs.root_paths())
        .expect("resolved local roots compile app -> library -> utility");
    assert!(compiled.contains("inc2"));
    assert!(compiled.contains("greet"));
}

#[test]
fn resolves_local_root_relative_to_declaring_manifest_even_with_decoy_siblings_and_dot_path() {
    let ws = TempDir::new("local-relative-decoy");
    let app_dir = ws.join("app");
    let nested_lib = app_dir.join("nested/lib");
    let real_util = app_dir.join("nested/util");
    let decoy_app_util = app_dir.join("util");
    let decoy_ws_util = ws.join("util");
    let abs_lib = ws.join("abs-lib");

    // Decoys in parent/app directories that would be picked if `:local/root`
    // resolved relative to the app manifest instead of `nested/lib/deps.edn`.
    fs::create_dir_all(decoy_app_util.join("src")).unwrap();
    fs::create_dir_all(decoy_ws_util.join("src")).unwrap();
    fs::create_dir_all(app_dir.join("src")).unwrap();
    fs::create_dir_all(nested_lib.join("cljs")).unwrap();
    fs::create_dir_all(real_util.join("src")).unwrap();
    fs::create_dir_all(&abs_lib).unwrap();

    let abs_lib_edn = canonical(&abs_lib)
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    write_file(
        &app_dir.join(FILE_NAME),
        &format!(
            "{{:paths [\"src\"]\n \
              :deps {{vendor/abs {{:local/root \"{abs_lib_edn}\"}}\n \
                     vendor/lib {{:local/root \"nested/lib\"}}}}}}\n"
        ),
    );
    write_file(
        &nested_lib.join(FILE_NAME),
        "{:paths [\"cljs\"]\n :deps {vendor/util {:local/root \"../util\"}}}\n",
    );
    // `abs-lib` uses `:paths ["."]` so its own root directory is a source root.
    write_file(&abs_lib.join(FILE_NAME), "{:paths [\".\"]}\n");

    let resolved = resolve_project_dir(&app_dir).expect("nested and absolute local roots resolve");
    assert_eq!(
        resolved.root_paths(),
        vec![
            canonical(&app_dir.join("src")),
            canonical(&abs_lib),
            canonical(&nested_lib.join("cljs")),
            canonical(&real_util.join("src")),
        ]
    );
    assert!(
        !resolved
            .root_paths()
            .contains(&canonical(&decoy_app_util.join("src")))
            && !resolved
                .root_paths()
                .contains(&canonical(&decoy_ws_util.join("src")))
    );
}

#[test]
fn supports_source_only_directories_with_src_and_no_manifest() {
    let ws = TempDir::new("local-source-only");
    let app_dir = ws.join("app");
    let lib_dir = ws.join("lib");
    let util_dir = ws.join("source-only-util");
    let direct_dir = ws.join("direct-source-only");

    write_file(
        &app_dir.join(FILE_NAME),
        "{:paths [\"src\"]\n \
          :deps {vendor/direct {:local/root \"../direct-source-only\"}\n \
                 vendor/lib {:local/root \"../lib\"}}}\n",
    );
    write_file(
        &app_dir.join("src/app/main.cljs"),
        "(ns app.main (:require [vendor.lib :as l] [vendor.direct :as d]))\n\
         (defn run [] (str (l/lib-val) \":\" (d/direct-val)))\n",
    );

    write_file(
        &lib_dir.join(FILE_NAME),
        "{:deps {vendor/util {:local/root \"../source-only-util\"}}}\n",
    );
    write_file(
        &lib_dir.join("src/vendor/lib.cljs"),
        "(ns vendor.lib (:require [vendor.util :as u]))\n(defn lib-val [] (u/util-tag))\n",
    );

    // No deps.edn in either `source-only-util` or `direct-source-only`, only `src/`.
    write_file(
        &util_dir.join("src/vendor/util.cljs"),
        "(ns vendor.util)\n(defn util-tag [] \"from-source-only-util\")\n",
    );
    write_file(
        &direct_dir.join("src/vendor/direct.cljs"),
        "(ns vendor.direct)\n(defn direct-val [] \"from-direct-source-only\")\n",
    );

    let resolved = resolve_project_dir(&app_dir).expect("source-only libraries resolve cleanly");
    assert_eq!(
        resolved.root_paths(),
        vec![
            canonical(&app_dir.join("src")),
            canonical(&direct_dir.join("src")),
            canonical(&lib_dir.join("src")),
            canonical(&util_dir.join("src")),
        ]
    );

    // Check LibrarySource and PathDeclaration for both source-only libraries.
    assert_eq!(resolved.libraries.len(), 4);
    assert_eq!(resolved.libraries[1].source, LibrarySource::SourceOnly);
    assert_eq!(
        resolved.roots[1].provenance.declaration,
        PathDeclaration::SourceOnlyDefault
    );
    assert_eq!(resolved.libraries[3].source, LibrarySource::SourceOnly);
    assert_eq!(
        resolved.roots[3].provenance.declaration,
        PathDeclaration::SourceOnlyDefault
    );
    assert_eq!(
        resolved.roots[3].provenance.to_string(),
        "project -> vendor/lib -> vendor/util (source-only \"src\")"
    );

    // Compile end-to-end across manifest and source-only libraries.
    let compiled = compile_namespace("app.main", &resolved.root_paths())
        .expect("source-only libraries compile via resolved roots");
    assert!(compiled.contains("from-source-only-util"));
    assert!(compiled.contains("from-direct-source-only"));
}

#[test]
fn respects_omitted_paths_default_and_explicit_empty_paths() {
    let ws = TempDir::new("local-paths-defaults");
    let app_dir = ws.join("app");
    let umbrella_dir = ws.join("umbrella");
    let empty_paths_dir = ws.join("empty-paths");
    let leaf_dir = ws.join("leaf");

    // Root app omits `:paths` and has NO `src/` directory.
    write_file(
        &app_dir.join(FILE_NAME),
        "{:deps {vendor/empty {:local/root \"../empty-paths\"}\n \
                 vendor/umbrella {:local/root \"../umbrella\"}}}\n",
    );

    // `umbrella` omits `:paths`, has NO `src/`, and depends on `leaf`.
    write_file(
        &umbrella_dir.join(FILE_NAME),
        "{:deps {vendor/leaf {:local/root \"../leaf\"}}}\n",
    );

    // `empty-paths` explicitly sets `:paths []`, EVEN THOUGH `empty-paths/src` exists.
    write_file(&empty_paths_dir.join(FILE_NAME), "{:paths []}\n");
    fs::create_dir_all(empty_paths_dir.join("src")).unwrap();

    // `leaf` omits `:paths` and DOES have `src/`.
    write_file(&leaf_dir.join(FILE_NAME), "{}\n");
    fs::create_dir_all(leaf_dir.join("src")).unwrap();

    let resolved = resolve_project_dir(&app_dir).expect("omitted and empty paths resolve cleanly");
    assert_eq!(
        resolved.root_paths(),
        vec![canonical(&leaf_dir.join("src"))]
    );
    assert_eq!(resolved.libraries.len(), 4);
    assert!(resolved.libraries[0].source_roots.is_empty());
    assert!(resolved.libraries[1].source_roots.is_empty());
    assert!(resolved.libraries[2].source_roots.is_empty());
    assert_eq!(
        resolved.libraries[3].source_roots,
        vec![canonical(&leaf_dir.join("src"))]
    );
}

#[test]
fn deduplicates_canonical_duplicates_across_paths_diamonds_and_symlinks() {
    let ws = TempDir::new("local-canonical-dups");
    let app_dir = ws.join("app");
    let a_dir = ws.join("lib-a");
    let b_dir = ws.join("lib-b");
    let util_dir = ws.join("util");
    let shared_dir = ws.join("shared");

    fs::create_dir_all(app_dir.join("src")).unwrap();
    fs::create_dir_all(a_dir.join("src")).unwrap();
    fs::create_dir_all(b_dir.join("src")).unwrap();
    fs::create_dir_all(util_dir.join("src")).unwrap();
    fs::create_dir_all(shared_dir.join("src")).unwrap();

    #[cfg(unix)]
    {
        symlink_dir(&app_dir.join("src"), &app_dir.join("src-link"));
        symlink_dir(&util_dir, &ws.join("util-link"));
        symlink_dir(&shared_dir, &ws.join("shared-link"));
    }

    let app_paths = if cfg!(unix) {
        r#"["src" "./src" "../app/src" "src-link" "../shared/src"]"#
    } else {
        r#"["src" "./src" "../app/src" "../shared/src"]"#
    };
    let b_util_root = if cfg!(unix) {
        "../util-link"
    } else {
        "./../util"
    };
    let beta_root = if cfg!(unix) {
        "../shared-link"
    } else {
        "./../shared"
    };

    write_file(
        &app_dir.join(FILE_NAME),
        &format!(
            "{{:paths {app_paths}\n \
              :deps {{vendor/a {{:local/root \"../lib-a\"}}\n \
                     vendor/alpha {{:local/root \"../shared\"}}\n \
                     vendor/b {{:local/root \"../lib-b\"}}\n \
                     vendor/beta {{:local/root \"{beta_root}\"}}}}}}\n"
        ),
    );
    write_file(
        &a_dir.join(FILE_NAME),
        "{:paths [\"src\"]\n :deps {vendor/util {:local/root \"../util\"}}}\n",
    );
    write_file(
        &b_dir.join(FILE_NAME),
        &format!(
            "{{:paths [\"src\"]\n :deps {{vendor/util {{:local/root \"{b_util_root}\"}}}}}}\n"
        ),
    );
    // `util` also duplicates its own `src` path in `:paths`.
    write_file(&util_dir.join(FILE_NAME), "{:paths [\"src\" \"./src\"]}\n");
    write_file(&shared_dir.join(FILE_NAME), "{:paths [\"src\"]}\n");

    let resolved = resolve_project_dir(&app_dir).expect("canonical duplicates deduplicate cleanly");

    let expected_roots = vec![
        canonical(&app_dir.join("src")),
        canonical(&shared_dir.join("src")),
        canonical(&a_dir.join("src")),
        canonical(&util_dir.join("src")),
        canonical(&b_dir.join("src")),
    ];
    assert_eq!(resolved.root_paths(), expected_roots);

    // Root 0 (`app/src`): primary + 2 (or 3 with symlink) duplicate declarations.
    let expected_app_dups = if cfg!(unix) { 3 } else { 2 };
    assert_eq!(
        resolved.roots[0].duplicate_provenance.len(),
        expected_app_dups
    );
    assert_eq!(
        resolved.roots[0].all_provenance().count(),
        1 + expected_app_dups
    );

    // Root 1 (`shared/src`): primary from Project (`../shared/src`), plus
    // `vendor/alpha` and `vendor/beta` (two library names -> same canonical dir).
    assert_eq!(resolved.roots[1].provenance.owner, LibraryOwner::Project);
    assert_eq!(resolved.roots[1].duplicate_provenance.len(), 2);
    assert_eq!(
        resolved.roots[1].duplicate_provenance[0].owner,
        LibraryOwner::Library(LibraryName::parse("vendor/alpha").unwrap())
    );
    assert_eq!(
        resolved.roots[1].duplicate_provenance[1].owner,
        LibraryOwner::Library(LibraryName::parse("vendor/beta").unwrap())
    );

    // Root 3 (`util/src`): primary from `a -> util` ("src"), duplicate from
    // `a -> util` ("./src"), and diamond duplicate from `b -> util`.
    let util_root = &resolved.roots[3];
    assert_eq!(util_root.provenance.via.len(), 2);
    assert_eq!(
        util_root.provenance.via[0].library,
        LibraryName::parse("vendor/a").unwrap()
    );
    assert_eq!(util_root.duplicate_provenance.len(), 2);
    assert_eq!(
        util_root.duplicate_provenance[0].via[0].library,
        LibraryName::parse("vendor/a").unwrap()
    );
    assert_eq!(
        util_root.duplicate_provenance[1].via[0].library,
        LibraryName::parse("vendor/b").unwrap()
    );

    // Check library-level diamond provenance (`duplicate_via`).
    let util_lib = resolved
        .libraries
        .iter()
        .find(|lib| lib.dir == canonical(&util_dir))
        .expect("util library recorded");
    assert_eq!(
        util_lib.source_roots,
        vec![canonical(&util_dir.join("src"))]
    );
    assert_eq!(util_lib.via.len(), 2);
    assert_eq!(util_lib.duplicate_via.len(), 1);
    assert_eq!(
        util_lib.duplicate_via[0][0].library,
        LibraryName::parse("vendor/b").unwrap()
    );
}

#[test]
fn propagates_descendant_provenance_across_nested_diamonds() {
    let ws = TempDir::new("local-nested-diamond");
    let app_dir = ws.join("app");
    let a_dir = ws.join("lib-a");
    let b_dir = ws.join("lib-b");
    let shared_dir = ws.join("shared");
    let x_dir = ws.join("lib-x");
    let y_dir = ws.join("lib-y");
    let leaf_dir = ws.join("leaf");

    fs::create_dir_all(app_dir.join("src")).unwrap();
    fs::create_dir_all(a_dir.join("src")).unwrap();
    fs::create_dir_all(b_dir.join("src")).unwrap();
    fs::create_dir_all(shared_dir.join("src")).unwrap();
    fs::create_dir_all(x_dir.join("src")).unwrap();
    fs::create_dir_all(y_dir.join("src")).unwrap();
    // Make `leaf` source-only (no deps.edn, only `src/`) to also cover
    // source-only descendant provenance propagation.
    fs::create_dir_all(leaf_dir.join("src")).unwrap();

    write_file(
        &app_dir.join(FILE_NAME),
        "{:paths [\"src\"]\n \
          :deps {vendor/a {:local/root \"../lib-a\"}\n \
                 vendor/b {:local/root \"../lib-b\"}}}\n",
    );
    write_file(
        &a_dir.join(FILE_NAME),
        "{:paths [\"src\"]\n :deps {vendor/shared {:local/root \"../shared\"}}}\n",
    );
    write_file(
        &b_dir.join(FILE_NAME),
        "{:paths [\"src\"]\n :deps {vendor/shared {:local/root \"../shared\"}}}\n",
    );
    write_file(
        &shared_dir.join(FILE_NAME),
        "{:paths [\"src\"]\n \
          :deps {vendor/x {:local/root \"../lib-x\"}\n \
                 vendor/y {:local/root \"../lib-y\"}}}\n",
    );
    write_file(
        &x_dir.join(FILE_NAME),
        "{:paths [\"src\"]\n :deps {vendor/leaf {:local/root \"../leaf\"}}}\n",
    );
    write_file(
        &y_dir.join(FILE_NAME),
        "{:paths [\"src\"]\n :deps {vendor/leaf {:local/root \"../leaf\"}}}\n",
    );

    let resolved = resolve_project_dir(&app_dir).expect("nested diamond resolves cleanly");

    // Roots remain deduplicated and in deterministic first-seen DFS order.
    assert_eq!(
        resolved.root_paths(),
        vec![
            canonical(&app_dir.join("src")),
            canonical(&a_dir.join("src")),
            canonical(&shared_dir.join("src")),
            canonical(&x_dir.join("src")),
            canonical(&leaf_dir.join("src")),
            canonical(&y_dir.join("src")),
            canonical(&b_dir.join("src")),
        ]
    );

    let chain_names = |steps: &[light_cljs::local_resolver::DependencyStep]| -> Vec<String> {
        steps.iter().map(|step| step.library.to_string()).collect()
    };
    let root_chains = |dir: &Path| -> Vec<Vec<String>> {
        let target = canonical(&dir.join("src"));
        let root = resolved
            .roots
            .iter()
            .find(|root| root.path == target)
            .expect("source root recorded");
        root.all_provenance()
            .map(|prov| chain_names(&prov.via))
            .collect()
    };
    let lib_chains = |dir: &Path| -> Vec<Vec<String>> {
        let target = canonical(dir);
        let lib = resolved
            .libraries
            .iter()
            .find(|lib| lib.dir == target)
            .expect("library recorded");
        std::iter::once(&lib.via)
            .chain(lib.duplicate_via.iter())
            .map(|via| chain_names(via))
            .collect()
    };

    let expected_shared = vec![
        vec!["vendor/a", "vendor/shared"],
        vec!["vendor/b", "vendor/shared"],
    ];
    let expected_x = vec![
        vec!["vendor/a", "vendor/shared", "vendor/x"],
        vec!["vendor/b", "vendor/shared", "vendor/x"],
    ];
    let expected_y = vec![
        vec!["vendor/a", "vendor/shared", "vendor/y"],
        vec!["vendor/b", "vendor/shared", "vendor/y"],
    ];
    let expected_leaf = vec![
        vec!["vendor/a", "vendor/shared", "vendor/x", "vendor/leaf"],
        vec!["vendor/a", "vendor/shared", "vendor/y", "vendor/leaf"],
        vec!["vendor/b", "vendor/shared", "vendor/x", "vendor/leaf"],
        vec!["vendor/b", "vendor/shared", "vendor/y", "vendor/leaf"],
    ];

    assert_eq!(root_chains(&shared_dir), expected_shared);
    assert_eq!(lib_chains(&shared_dir), expected_shared);

    assert_eq!(root_chains(&x_dir), expected_x);
    assert_eq!(lib_chains(&x_dir), expected_x);

    assert_eq!(root_chains(&y_dir), expected_y);
    assert_eq!(lib_chains(&y_dir), expected_y);

    assert_eq!(root_chains(&leaf_dir), expected_leaf);
    assert_eq!(lib_chains(&leaf_dir), expected_leaf);

    // Verify propagated provenance metadata on `leaf/src` (including owner,
    // declaration, and declaring manifests along `b -> shared -> y -> leaf`).
    let leaf_root = resolved
        .roots
        .iter()
        .find(|root| root.path == canonical(&leaf_dir.join("src")))
        .expect("leaf root recorded");
    assert_eq!(leaf_root.duplicate_provenance.len(), 3);
    let last_prov = leaf_root.duplicate_provenance.last().unwrap();
    assert_eq!(
        last_prov.owner,
        LibraryOwner::Library(LibraryName::parse("vendor/leaf").unwrap())
    );
    assert_eq!(last_prov.library_dir, canonical(&leaf_dir));
    assert_eq!(last_prov.declaration, PathDeclaration::SourceOnlyDefault);
    assert_eq!(
        last_prov.via[0].declared_in,
        canonical(&app_dir.join(FILE_NAME))
    );
    assert_eq!(
        last_prov.via[1].declared_in,
        canonical(&b_dir.join(FILE_NAME))
    );
    assert_eq!(
        last_prov.via[2].declared_in,
        canonical(&shared_dir.join(FILE_NAME))
    );
    assert_eq!(
        last_prov.via[3].declared_in,
        canonical(&y_dir.join(FILE_NAME))
    );
}

#[test]
fn produces_deterministic_order_independent_of_deps_map_key_order() {
    let ws = TempDir::new("local-determinism");
    let lib_a = ws.join("lib-a");
    let lib_z = ws.join("lib-z");
    let util = ws.join("util");
    let app1 = ws.join("app-1");
    let app2 = ws.join("app-2");

    fs::create_dir_all(lib_a.join("src")).unwrap();
    fs::create_dir_all(lib_z.join("src")).unwrap();
    fs::create_dir_all(util.join("src")).unwrap();
    fs::create_dir_all(app1.join("extra")).unwrap();
    fs::create_dir_all(app1.join("src")).unwrap();
    fs::create_dir_all(app2.join("extra")).unwrap();
    fs::create_dir_all(app2.join("src")).unwrap();

    write_file(
        &lib_a.join(FILE_NAME),
        "{:paths [\"src\"] :deps {vendor/util {:local/root \"../util\"}}}\n",
    );
    write_file(
        &lib_z.join(FILE_NAME),
        "{:paths [\"src\"] :deps {vendor/util {:local/root \"../util\"}}}\n",
    );
    write_file(&util.join(FILE_NAME), "{:paths [\"src\"]}\n");

    // `app-1` lists `vendor/a` before `vendor/z`; `app-2` reverses the map keys.
    write_file(
        &app1.join(FILE_NAME),
        "{:paths [\"extra\" \"src\"]\n \
          :deps {vendor/a {:local/root \"../lib-a\"}\n \
                 vendor/z {:local/root \"../lib-z\"}}}\n",
    );
    write_file(
        &app2.join(FILE_NAME),
        "{:paths [\"extra\" \"src\"]\n \
          :deps {vendor/z {:local/root \"../lib-z\"}\n \
                 vendor/a {:local/root \"../lib-a\"}}}\n",
    );

    let r1 = resolve_project_dir(&app1).unwrap();
    let r2 = resolve_project_dir(&app2).unwrap();

    // `:paths` preserves vector order (`extra` before `src`), while `:deps`
    // always traverses in sorted `LibraryName` order (`vendor/a`, `vendor/util`, `vendor/z`).
    assert_eq!(
        r1.root_paths()[2..],
        [
            canonical(&lib_a.join("src")),
            canonical(&util.join("src")),
            canonical(&lib_z.join("src")),
        ]
    );
    assert_eq!(r1.root_paths()[2..], r2.root_paths()[2..]);
    assert_eq!(
        r1.roots[0].path,
        canonical(&app1.join("extra")),
        ":paths declaration order must be preserved"
    );
    assert_eq!(r1.roots[1].path, canonical(&app1.join("src")));

    // Primary and duplicate provenance for `vendor/util` are identical regardless
    // of `:deps` map key order.
    let via_names = |root: &light_cljs::local_resolver::ResolvedSourceRoot| {
        root.all_provenance()
            .map(|p| {
                p.via
                    .iter()
                    .map(|s| s.library.to_string())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        via_names(&r1.roots[3]),
        vec![
            vec!["vendor/a".to_string(), "vendor/util".to_string()],
            vec!["vendor/z".to_string(), "vendor/util".to_string()],
        ]
    );
    assert_eq!(via_names(&r1.roots[3]), via_names(&r2.roots[3]));
}

#[test]
fn reports_missing_roots_and_non_directory_roots_with_locations_and_chains() {
    let ws = TempDir::new("local-missing-roots");

    // 1. Missing direct `:local/root`.
    let missing_direct = ws.join("missing-direct");
    write_file(
        &missing_direct.join(FILE_NAME),
        "{:paths []\n :deps {vendor/nope {:local/root \"../does-not-exist\"}}}\n",
    );
    let err = resolve_project_dir(&missing_direct).unwrap_err();
    match err.kind() {
        LocalResolveErrorKind::MissingLocalRoot {
            library,
            declared_root,
            manifest,
            span,
            via,
            ..
        } => {
            assert_eq!(library.to_string(), "vendor/nope");
            assert_eq!(declared_root, "../does-not-exist");
            assert_eq!(manifest, &canonical(&missing_direct.join(FILE_NAME)));
            assert_eq!(span.line_column(), (2, 21));
            assert_eq!(via.len(), 1);
        }
        other => panic!("expected MissingLocalRoot, got {other:?}"),
    }
    assert!(
        err.to_string()
            .contains(":2:21: local root \"../does-not-exist\" for vendor/nope does not exist"),
        "unexpected message: {err}"
    );

    // 2. Missing transitive `:local/root` reports full dependency chain.
    let trans_app = ws.join("trans-app");
    let trans_lib = ws.join("trans-lib");
    write_file(
        &trans_app.join(FILE_NAME),
        "{:paths [] :deps {vendor/lib {:local/root \"../trans-lib\"}}}\n",
    );
    write_file(
        &trans_lib.join(FILE_NAME),
        "{:paths []\n :deps {vendor/util {:local/root \"../missing-util\"}}}\n",
    );
    let err = resolve_project_dir(&trans_app).unwrap_err();
    assert!(matches!(
        err.kind(),
        LocalResolveErrorKind::MissingLocalRoot { .. }
    ));
    assert!(
        err.to_string()
            .contains("(via project -> vendor/lib -> vendor/util)"),
        "expected full chain in error: {err}"
    );

    // 3. `:local/root` pointing to a regular file, not a directory.
    let file_root_app = ws.join("file-root-app");
    let not_a_dir = ws.join("plain-file.txt");
    write_file(&not_a_dir, "hello");
    write_file(
        &file_root_app.join(FILE_NAME),
        "{:paths []\n :deps {vendor/file {:local/root \"../plain-file.txt\"}}}\n",
    );
    let err = resolve_project_dir(&file_root_app).unwrap_err();
    assert!(
        matches!(
            err.kind(),
            LocalResolveErrorKind::LocalRootNotDirectory { .. }
        ),
        "expected LocalRootNotDirectory, got {err:?}"
    );
    assert!(
        err.to_string().contains("is not a directory"),
        "unexpected message: {err}"
    );

    // 4. Source-only directory with no `deps.edn` and no `src/`.
    let empty_dir_app = ws.join("empty-dir-app");
    let empty_lib = ws.join("empty-lib");
    fs::create_dir_all(&empty_lib).unwrap();
    write_file(
        &empty_dir_app.join(FILE_NAME),
        "{:paths []\n :deps {vendor/empty {:local/root \"../empty-lib\"}}}\n",
    );
    let err = resolve_project_dir(&empty_dir_app).unwrap_err();
    assert!(
        matches!(
            err.kind(),
            LocalResolveErrorKind::MissingSourceOnlySrc { .. }
        ),
        "expected MissingSourceOnlySrc, got {err:?}"
    );
    assert!(
        err.to_string()
            .contains("has no deps.edn and no src directory"),
        "unexpected message: {err}"
    );

    // 5. Source-only directory where `src` is a file, not a directory.
    let src_file_app = ws.join("src-file-app");
    let src_file_lib = ws.join("src-file-lib");
    write_file(&src_file_lib.join("src"), "not a directory");
    write_file(
        &src_file_app.join(FILE_NAME),
        "{:paths []\n :deps {vendor/bad {:local/root \"../src-file-lib\"}}}\n",
    );
    let err = resolve_project_dir(&src_file_app).unwrap_err();
    assert!(
        matches!(
            err.kind(),
            LocalResolveErrorKind::SourceRootNotDirectory { .. }
        ),
        "expected SourceRootNotDirectory, got {err:?}"
    );
    assert!(
        err.to_string()
            .contains(":2:20: source path \"src\" for vendor/bad is not a directory"),
        "unexpected message: {err}"
    );

    // 6. Explicit `:paths` entry missing in root and in transitive library.
    let missing_path_app = ws.join("missing-path-app");
    write_file(&missing_path_app.join(FILE_NAME), "{:paths [\"cljs\"]}\n");
    let err = resolve_project_dir(&missing_path_app).unwrap_err();
    match err.kind() {
        LocalResolveErrorKind::MissingSourceRoot {
            owner,
            declared_path,
            span,
            ..
        } => {
            assert_eq!(owner, &LibraryOwner::Project);
            assert_eq!(declared_path, "cljs");
            assert_eq!(span.line_column(), (1, 10));
        }
        other => panic!("expected MissingSourceRoot, got {other:?}"),
    }

    // 7. Explicit `:paths` entry pointing to a file.
    let file_path_app = ws.join("file-path-app");
    write_file(&file_path_app.join("not-a-dir"), "file");
    write_file(&file_path_app.join(FILE_NAME), "{:paths [\"not-a-dir\"]}\n");
    let err = resolve_project_dir(&file_path_app).unwrap_err();
    assert!(matches!(
        err.kind(),
        LocalResolveErrorKind::SourceRootNotDirectory { .. }
    ));

    // 8. Omitted `:paths` where default `src` exists as a regular file.
    let default_src_file_app = ws.join("default-src-file-app");
    write_file(&default_src_file_app.join(FILE_NAME), "{}\n");
    write_file(&default_src_file_app.join("src"), "not a directory");
    let err = resolve_project_dir(&default_src_file_app).unwrap_err();
    assert!(matches!(
        err.kind(),
        LocalResolveErrorKind::SourceRootNotDirectory { .. }
    ));

    // 9. Missing root manifest and directory passed as manifest path.
    let missing_manifest = ws.join("no-such-project/deps.edn");
    assert!(matches!(
        resolve_manifest(&missing_manifest).unwrap_err().kind(),
        LocalResolveErrorKind::Manifest(_)
    ));
    assert!(matches!(
        resolve_manifest(&ws).unwrap_err().kind(),
        LocalResolveErrorKind::Manifest(_)
    ));

    // 10. Broken `deps.edn` symlink in a local library must fail, not fall back to source-only.
    #[cfg(unix)]
    {
        let broken_app = ws.join("broken-manifest-app");
        let broken_lib = ws.join("broken-manifest-lib");
        fs::create_dir_all(broken_lib.join("src")).unwrap();
        symlink_file(
            &ws.join("nonexistent-target.edn"),
            &broken_lib.join(FILE_NAME),
        );
        write_file(
            &broken_app.join(FILE_NAME),
            "{:paths [] :deps {vendor/broken {:local/root \"../broken-manifest-lib\"}}}\n",
        );
        let err = resolve_project_dir(&broken_app).unwrap_err();
        assert!(
            matches!(err.kind(), LocalResolveErrorKind::Manifest(_)),
            "broken deps.edn symlink must report Manifest error, got {err:?}"
        );
    }
}

#[test]
fn detects_direct_indirect_root_and_symlink_cycles() {
    let ws = TempDir::new("local-cycles");

    // 1. Self-cycle (`project -> vendor/self` pointing to `.`).
    let self_app = ws.join("self-app");
    write_file(
        &self_app.join(FILE_NAME),
        "{:paths []\n :deps {vendor/self {:local/root \".\"}}}\n",
    );
    let err = resolve_project_dir(&self_app).unwrap_err();
    match err.kind() {
        LocalResolveErrorKind::Cycle { cycle, span, .. } => {
            assert_eq!(cycle.len(), 2);
            assert_eq!(cycle[0].owner, LibraryOwner::Project);
            assert_eq!(cycle[0].dir, canonical(&self_app));
            assert_eq!(
                cycle[1].owner,
                LibraryOwner::Library(LibraryName::parse("vendor/self").unwrap())
            );
            assert_eq!(cycle[1].dir, canonical(&self_app));
            assert_eq!(span.line_column(), (2, 21));
        }
        other => panic!("expected Cycle, got {other:?}"),
    }
    assert!(
        err.to_string()
            .contains("local dependency cycle: project ("),
        "unexpected cycle message: {err}"
    );

    // 2. Root 2-cycle (`project -> vendor/a -> vendor/root-app`).
    let root_app = ws.join("root-cycle-app");
    let root_a = ws.join("root-cycle-a");
    write_file(
        &root_app.join(FILE_NAME),
        "{:paths [] :deps {vendor/a {:local/root \"../root-cycle-a\"}}}\n",
    );
    write_file(
        &root_a.join(FILE_NAME),
        "{:paths [] :deps {vendor/root-app {:local/root \"../root-cycle-app\"}}}\n",
    );
    let err = resolve_project_dir(&root_app).unwrap_err();
    match err.kind() {
        LocalResolveErrorKind::Cycle { cycle, .. } => {
            assert_eq!(cycle.len(), 3);
            assert_eq!(cycle[0].owner, LibraryOwner::Project);
            assert_eq!(
                cycle[1].owner,
                LibraryOwner::Library(LibraryName::parse("vendor/a").unwrap())
            );
            assert_eq!(
                cycle[2].owner,
                LibraryOwner::Library(LibraryName::parse("vendor/root-app").unwrap())
            );
            assert_eq!(cycle[0].dir, cycle[2].dir);
        }
        other => panic!("expected Cycle, got {other:?}"),
    }

    // 3. Transitive 3-cycle (`project -> a -> b -> c -> a`).
    let tri_app = ws.join("tri-app");
    let tri_a = ws.join("tri-a");
    let tri_b = ws.join("tri-b");
    let tri_c = ws.join("tri-c");
    write_file(
        &tri_app.join(FILE_NAME),
        "{:paths [] :deps {vendor/a {:local/root \"../tri-a\"}}}\n",
    );
    write_file(
        &tri_a.join(FILE_NAME),
        "{:paths [] :deps {vendor/b {:local/root \"../tri-b\"}}}\n",
    );
    write_file(
        &tri_b.join(FILE_NAME),
        "{:paths [] :deps {vendor/c {:local/root \"../tri-c\"}}}\n",
    );
    write_file(
        &tri_c.join(FILE_NAME),
        "{:paths [] :deps {vendor/a {:local/root \"../tri-a\"}}}\n",
    );
    let err = resolve_project_dir(&tri_app).unwrap_err();
    match err.kind() {
        LocalResolveErrorKind::Cycle { cycle, via, .. } => {
            assert_eq!(cycle.len(), 4);
            assert_eq!(
                cycle
                    .iter()
                    .map(|n| n.owner.to_string())
                    .collect::<Vec<_>>(),
                vec!["vendor/a", "vendor/b", "vendor/c", "vendor/a"]
            );
            assert_eq!(via.len(), 4);
        }
        other => panic!("expected Cycle, got {other:?}"),
    }
    let msg = err.to_string();
    assert!(
        msg.contains("local dependency cycle: vendor/a (")
            && msg.contains("(via project -> vendor/a -> vendor/b -> vendor/c -> vendor/a)"),
        "unexpected cycle message: {msg}"
    );

    // 4. Canonical cycle via symlink and different library name.
    #[cfg(unix)]
    {
        let sym_app = ws.join("sym-app");
        let sym_a = ws.join("sym-a");
        let sym_b = ws.join("sym-b");
        fs::create_dir_all(&sym_a).unwrap();
        symlink_dir(&sym_a, &ws.join("sym-a-link"));

        write_file(
            &sym_app.join(FILE_NAME),
            "{:paths [] :deps {vendor/a {:local/root \"../sym-a\"}}}\n",
        );
        write_file(
            &sym_a.join(FILE_NAME),
            "{:paths [] :deps {vendor/b {:local/root \"../sym-b\"}}}\n",
        );
        write_file(
            &sym_b.join(FILE_NAME),
            "{:paths [] :deps {vendor/a-alias {:local/root \"../sym-a-link\"}}}\n",
        );
        let err = resolve_project_dir(&sym_app).unwrap_err();
        match err.kind() {
            LocalResolveErrorKind::Cycle { cycle, .. } => {
                assert_eq!(cycle.len(), 3);
                assert_eq!(cycle[0].dir, canonical(&sym_a));
                assert_eq!(cycle[2].dir, canonical(&sym_a));
                assert_eq!(cycle[2].owner.to_string(), "vendor/a-alias");
            }
            other => panic!("expected symlink Cycle, got {other:?}"),
        }
    }
}

#[test]
fn reports_conflicting_local_roots_unsupported_coordinates_and_transitive_manifest_errors() {
    let ws = TempDir::new("local-conflicts-and-errors");

    // 1. Same library name resolving to two different canonical directories.
    let conflict_app = ws.join("conflict-app");
    let lib_a = ws.join("lib-a");
    let lib_b = ws.join("lib-b");
    let util_v1 = ws.join("util-v1");
    let util_v2 = ws.join("util-v2");
    fs::create_dir_all(util_v1.join("src")).unwrap();
    fs::create_dir_all(util_v2.join("src")).unwrap();

    write_file(
        &conflict_app.join(FILE_NAME),
        "{:paths []\n \
          :deps {vendor/a {:local/root \"../lib-a\"}\n \
                 vendor/b {:local/root \"../lib-b\"}}}\n",
    );
    write_file(
        &lib_a.join(FILE_NAME),
        "{:paths [] :deps {vendor/util {:local/root \"../util-v1\"}}}\n",
    );
    write_file(
        &lib_b.join(FILE_NAME),
        "{:paths [] :deps {vendor/util {:local/root \"../util-v2\"}}}\n",
    );

    let err = resolve_project_dir(&conflict_app).unwrap_err();
    match err.kind() {
        LocalResolveErrorKind::ConflictingLocalRoot {
            library,
            first_dir,
            second_dir,
            ..
        } => {
            assert_eq!(library.to_string(), "vendor/util");
            assert_eq!(first_dir, &canonical(&util_v1));
            assert_eq!(second_dir, &canonical(&util_v2));
        }
        other => panic!("expected ConflictingLocalRoot, got {other:?}"),
    }
    let msg = err.to_string();
    assert!(
        msg.contains("conflicting local roots for vendor/util")
            && msg.contains("project -> vendor/a -> vendor/util")
            && msg.contains("project -> vendor/b -> vendor/util"),
        "unexpected conflict message: {msg}"
    );

    // 2. Non-local coordinates (`:mvn/version`, `:git/url`) are rejected, never silently dropped.
    let mvn_app = ws.join("mvn-app");
    write_file(
        &mvn_app.join(FILE_NAME),
        "{:paths []\n :deps {vendor/widgets {:mvn/version \"1.2.3\"}}}\n",
    );
    let err = resolve_project_dir(&mvn_app).unwrap_err();
    match err.kind() {
        LocalResolveErrorKind::UnsupportedCoordinate {
            library,
            coordinate,
            span,
            ..
        } => {
            assert_eq!(library.to_string(), "vendor/widgets");
            assert!(matches!(coordinate, Coordinate::Maven(_)));
            assert_eq!(span.line_column(), (2, 24));
        }
        other => panic!("expected UnsupportedCoordinate, got {other:?}"),
    }

    let git_app = ws.join("git-app");
    let git_lib = ws.join("git-lib");
    write_file(
        &git_app.join(FILE_NAME),
        "{:paths [] :deps {vendor/lib {:local/root \"../git-lib\"}}}\n",
    );
    write_file(
        &git_lib.join(FILE_NAME),
        "{:paths []\n :deps {vendor/repo {:git/url \"https://example.com/r.git\" :git/sha \"abcdef0\"}}}\n",
    );
    let err = resolve_project_dir(&git_app).unwrap_err();
    assert!(matches!(
        err.kind(),
        LocalResolveErrorKind::UnsupportedCoordinate {
            coordinate: Coordinate::Git(_),
            ..
        }
    ));
    assert!(
        err.to_string().contains("(via project -> vendor/lib)"),
        "expected dependency chain on unsupported coordinate: {err}"
    );

    // 3. Invalid manifest inside a transitive local library reports that manifest's location.
    let bad_trans_app = ws.join("bad-trans-app");
    let bad_trans_lib = ws.join("bad-trans-lib");
    write_file(
        &bad_trans_app.join(FILE_NAME),
        "{:paths [] :deps {vendor/bad {:local/root \"../bad-trans-lib\"}}}\n",
    );
    write_file(
        &bad_trans_lib.join(FILE_NAME),
        "{:paths [\"src\"]\n :deps {vendor/x {:mvn/version \"RELEASE\"}}}\n",
    );
    let err = resolve_project_dir(&bad_trans_app).unwrap_err();
    match err.kind() {
        LocalResolveErrorKind::Manifest(manifest_err) => {
            assert_eq!(manifest_err.path, canonical(&bad_trans_lib.join(FILE_NAME)));
            assert_eq!(manifest_err.location, Some((2, 32)));
        }
        other => panic!("expected Manifest error, got {other:?}"),
    }
}

trait PathDeclarationExt {
    fn declaration_span(&self) -> Option<light_cljs::library_manifest::ManifestSpan>;
}

impl PathDeclarationExt for PathDeclaration {
    fn declaration_span(&self) -> Option<light_cljs::library_manifest::ManifestSpan> {
        match self {
            PathDeclaration::Explicit { span, .. } => Some(span.clone()),
            PathDeclaration::ManifestDefault { .. } | PathDeclaration::SourceOnlyDefault => None,
        }
    }
}
