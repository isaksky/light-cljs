//! The namespace-level chunk planner, `light_cljs::chunks::plan`
//! (docs/code-splitting.md, "The model" and "Phase 2"), at every level, each
//! plan checked against the invariants the chunked emitter relies on
//! (`check`); the chunk files `PreparedApplication::emit_chunks` writes,
//! run in Node against the single `--esm` file (`runs_as_chunks`); their
//! manifest, `chunks.json`; and the CLI's `--out-dir`, which writes both.
use crate::chunked_execution::{run_directory, run_modules};
use crate::json::Json;
use crate::size_ratchet::thousands;
use crate::temp_dir::TempDir;
use light_cljs::analyzer::AnalysisOptions;
use light_cljs::chunks::{ChunkId, ChunkPlan, ChunkedOutput, STARTUP, plan};
use light_cljs::compiler::{
    EntryRecorders, analyze_module, analyze_namespace_entry_recorded_with_provider,
};
use light_cljs::source_provider::{LoadError, LoadRequest, SourceInput};
use light_cljs::{
    ApplicationOptions, ExprId, ExprKind, MacroHost, OptimizationLevel, PreparedApplication,
    Program, prepare_application,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn start_module() -> light_cljs::module::Module {
    light_cljs::module::Module {
        exports: vec![("default".into(), "app.main/start".into())],
        ..Default::default()
    }
}

/// The program of entry `app.main` whose sources are `files`, by path.
fn analyze(files: &[(&str, &str)]) -> Program {
    analyze_entry("app.main", files, Some(&start_module()))
}

fn analyze_entry(
    entry: &str,
    files: &[(&str, &str)],
    module: Option<&light_cljs::module::Module>,
) -> Program {
    let provider = |request: &LoadRequest| -> Result<Option<SourceInput>, LoadError> {
        let namespace = String::from_utf16_lossy(request.namespace.name());
        let path = format!("{}.cljs", namespace.replace('.', "/").replace('-', "_"));
        Ok(files
            .iter()
            .find(|(file, _)| *file == path)
            .map(|(file, source)| SourceInput::new(*file, *source)))
    };
    let (program, _) = analyze_namespace_entry_recorded_with_provider(
        entry,
        &provider,
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
        EntryRecorders {
            module,
            ..Default::default()
        },
    )
    .unwrap_or_else(|error| panic!("{error}"));
    // Mixing namespaces installed from artifacts with fresh ones emits the
    // same files.
    crate::cache_contract::check_mixed_input(
        crate::cache_contract::Input::Provider(&provider),
        entry,
    );
    program
}

/// The plan of `program` at each level, checked.
fn plans(program: &Program) -> Vec<(OptimizationLevel, ChunkPlan)> {
    OptimizationLevel::ALL
        .into_iter()
        .map(|level| {
            let prepared = prepare_application(program, ApplicationOptions::new(level));
            let plan = plan(program, &prepared);
            check(program, &prepared, &plan, level);
            (level, plan)
        })
        .collect()
}

/// The entries of the flattened root, as the emitter writes them.
fn flatten(program: &Program, id: ExprId, out: &mut Vec<ExprId>) {
    if let ExprKind::Do(items) = &program.exprs[id.0].kind {
        for &item in items {
            flatten(program, item, out);
        }
    } else {
        out.push(id);
    }
}

/// What the chunked emitter relies on: the chunks partition the items of the
/// prepared program in program order, each pinned item is in its
/// namespace's chunk and each movable one in a chunk of a signature its
/// namespace's contains, startup imports nothing, and every import precedes
/// its importer and has a signature strictly containing the importer's.
pub(super) fn check(
    program: &Program,
    prepared: &PreparedApplication,
    plan: &ChunkPlan,
    level: OptimizationLevel,
) {
    let emitted = prepared.program();
    let mut top = Vec::new();
    flatten(emitted, emitted.root, &mut top);
    assert_eq!(
        plan.items.iter().map(|item| item.expr).collect::<Vec<_>>(),
        top,
        "{level}"
    );
    assert_eq!(plan.namespace_chunks.len(), program.namespaces.len());
    assert_eq!(plan.roots.len(), 1 + program.lazy_namespaces.len());
    assert_eq!(plan.global_chunks.len(), emitted.globals.len());
    assert!(plan.chunks[STARTUP.0].imports.is_empty(), "{level}");
    let mut seen = vec![false; plan.items.len()];
    for (id, chunk) in plan.chunks.iter().enumerate() {
        assert!(chunk.items.is_sorted(), "{level}: {}", chunk.name);
        for &item in &chunk.items {
            assert!(!std::mem::replace(&mut seen[item], true));
            assert_eq!(plan.items[item].chunk, ChunkId(id));
        }
        for &namespace in &chunk.namespaces {
            assert_eq!(plan.namespace_chunks[namespace], ChunkId(id));
        }
        for &root in &chunk.roots {
            assert_eq!(plan.roots[root].chunk, ChunkId(id));
        }
        for &import in &chunk.imports {
            let target = &plan.chunks[import.0].signature;
            assert!(import.0 < id, "{level}: {}", chunk.name);
            assert!(
                target.is_superset(&chunk.signature) && *target != chunk.signature,
                "{level}: {} imports {}",
                chunk.name,
                plan.chunks[import.0].name
            );
        }
        if id != STARTUP.0 {
            assert!(!chunk.signature.contains(0), "{level}: {}", chunk.name);
        }
    }
    assert!(seen.into_iter().all(|seen| seen), "{level}");
    // A pinned item is in its namespace's chunk. A movable one, only at
    // `Advanced`, moves only toward its readers: into a chunk that fewer
    // roots, or the same ones, load.
    for item in &plan.items {
        let home = plan.namespace_chunks[item.namespace];
        if item.movable {
            assert!(level.advanced(), "{level}");
            assert!(
                plan.chunks[home.0]
                    .signature
                    .is_superset(&plan.chunks[item.chunk.0].signature),
                "{level}: {}",
                plan.chunks[item.chunk.0].name
            );
        } else {
            assert_eq!(item.chunk, home, "{level}");
        }
    }
    assert!(level.advanced() || !plan.moves_definitions(), "{level}");
    // A namespace is in the chunk of its signature, startup's when that
    // holds startup's root. At `Advanced` startup also holds the namespaces
    // of a chunk that would write no code, which the plan dropped
    // (light-cljs-299): each item of theirs startup holds is a `nil` or a
    // definition without a value.
    for (namespace, signature) in plan.namespace_signatures.iter().enumerate() {
        let chunk = plan.namespace_chunks[namespace];
        if signature.is_empty() || signature.contains(0) {
            assert_eq!(chunk, STARTUP, "{level}");
        } else if chunk == STARTUP {
            assert!(level.advanced() && plan.drops_chunks(), "{level}");
            for item in &plan.items {
                if item.namespace == namespace && item.chunk == STARTUP {
                    assert!(
                        matches!(
                            emitted.exprs[item.expr.0].kind,
                            ExprKind::Nil
                                | ExprKind::Def {
                                    init: None,
                                    test: None,
                                    once: false,
                                    ..
                                }
                        ),
                        "{level}: {}",
                        program.namespaces[namespace]
                    );
                }
            }
        } else {
            assert_eq!(&plan.chunks[chunk.0].signature, signature, "{level}");
        }
    }
    let mut names = plan.chunks.iter().map(|c| &c.name).collect::<Vec<_>>();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), plan.chunks.len(), "{level}");
}

/// Each chunk's name with its namespaces, roots (by namespace) and imports
/// (by name).
fn membership(program: &Program, plan: &ChunkPlan) -> Vec<String> {
    let namespace = |source: usize| program.namespaces[source].as_str();
    plan.chunks
        .iter()
        .map(|chunk| {
            let namespaces = chunk.namespaces.iter().map(|&s| namespace(s));
            let roots = chunk
                .roots
                .iter()
                .map(|&root| namespace(plan.roots[root].namespace));
            let imports = chunk
                .imports
                .iter()
                .map(|import| plan.chunks[import.0].name.as_str());
            format!(
                "{}: {} | roots {} | imports {}",
                chunk.name,
                namespaces.collect::<Vec<_>>().join(" "),
                roots.collect::<Vec<_>>().join(" "),
                imports.collect::<Vec<_>>().join(" ")
            )
        })
        .collect()
}

/// The namespaces of the roots in the signature of chunk `chunk`.
fn signature_roots(program: &Program, plan: &ChunkPlan, chunk: usize) -> Vec<String> {
    plan.chunks[chunk]
        .signature
        .roots()
        .map(|root| program.namespaces[plan.roots[root].namespace].clone())
        .collect()
}

/// The membership of `program`'s plans, the same at every level, and its
/// `Advanced` plan.
fn same_membership(program: &Program) -> (Vec<String>, ChunkPlan) {
    let plans = plans(program);
    let expected = membership(program, &plans[0].1);
    for (level, plan) in &plans {
        assert_eq!(membership(program, plan), expected, "{level}");
    }
    let (_, advanced) = plans
        .into_iter()
        .find(|(level, _)| level.advanced())
        .unwrap();
    (expected, advanced)
}

#[test]
fn the_features_example_plans_startup_and_one_chunk_per_feature() {
    let program = analyze_module(
        &start_module(),
        &[PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/features"
        ))],
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    // Both features read app.shared, which startup requires for its menu,
    // so at namespace granularity they share nothing startup lacks.
    let namespaces = [
        "app.main.js: app.shared light.lazy app.main | roots app.main | imports ",
        "app.editor.js: app.editor | roots app.editor | imports app.main.js",
        "app.reports.js: clojure.string app.reports | roots app.reports | imports app.main.js",
    ];
    for (level, plan) in plans(&program) {
        if !level.advanced() {
            assert_eq!(membership(&program, &plan), namespaces, "{level}");
        }
    }
    // At `Advanced` the definitions of app.shared that only the features
    // read move toward them (Phase 3): `documents`, which both read, to the
    // `app.editor+app.reports` chunk of the Goal, and `index-by` to the
    // editor's chunk (`pluck` is inlined into its one reader); `label`,
    // which the menu reads, stays in startup.
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let namespace_plan = light_cljs::chunks::namespace_plan(&program, &prepared);
    check(
        &program,
        &prepared,
        &namespace_plan,
        OptimizationLevel::Advanced,
    );
    assert_eq!(membership(&program, &namespace_plan), namespaces);
    let plan = plan(&program, &prepared);
    assert_eq!(
        membership(&program, &plan),
        [
            "app.main.js: app.shared light.lazy app.main | roots app.main | imports ",
            "app.editor+app.reports.js:  | roots  | imports ",
            "app.editor.js: app.editor | roots app.editor | imports app.main.js app.editor+app.reports.js",
            "app.reports.js: clojure.string app.reports | roots app.reports | imports app.main.js app.editor+app.reports.js",
        ]
    );
    assert_eq!(
        moved(&prepared, &plan),
        [
            "app.main.js: ",
            "app.editor+app.reports.js: app.shared/documents",
            "app.editor.js: app.shared/index-by",
            "app.reports.js: ",
        ]
    );
    for (chunk, roots) in [
        (0, &["app.main", "app.editor", "app.reports"][..]),
        (1, &["app.editor", "app.reports"]),
        (2, &["app.editor"]),
        (3, &["app.reports"]),
    ] {
        assert_eq!(signature_roots(&program, &plan, chunk), roots);
    }
    // Each loadable site of app.main loads its feature's chunk.
    let targets = (0..program.lazy_targets.len())
        .map(|target| plan.target_chunk(&program, light_cljs::analyzer::LazyTargetId(target)))
        .collect::<Vec<_>>();
    assert_eq!(targets, [ChunkId(2), ChunkId(3)]);
    // No feature assigns a global of another chunk.
    assert!(plan.chunks.iter().all(|chunk| chunk.setters.is_empty()));
}

/// Each chunk of `plan` with the definitions it holds of namespaces another
/// chunk holds, by the global each defines.
fn moved(prepared: &PreparedApplication, plan: &ChunkPlan) -> Vec<String> {
    let program = prepared.program();
    plan.chunks
        .iter()
        .enumerate()
        .map(|(id, chunk)| {
            let definitions = plan
                .moved_items(ChunkId(id))
                .map(|item| {
                    let global = match &program.exprs[item.expr.0].kind {
                        ExprKind::Def { global, .. }
                        | ExprKind::DefProtocol { global, .. }
                        | ExprKind::DefType { global, .. } => *global,
                        other => panic!("{} holds {other:?}", chunk.name),
                    };
                    let global = &program.globals[global.0];
                    format!("{}/{}", global.namespace, global.name)
                })
                .collect::<Vec<_>>();
            format!("{}: {}", chunk.name, definitions.join(" "))
        })
        .collect()
}

#[test]
fn a_helper_two_features_require_is_one_shared_chunk() {
    static DIAMOND: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (def reports (lazy/loadable app.reports/start))\n\
             (fn [] [editor reports])\n",
        ),
        (
            "app/helper.cljs",
            "(ns app.helper)\n(defn shout [s] (str s \"!\"))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.helper :as helper]))\n\
             (defn start [] (helper/shout \"editor\"))\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports (:require [app.helper :as helper]))\n\
             (defn start [] (helper/shout \"reports\"))\n",
        ),
    ];
    let program = analyze_entry("app.main", DIAMOND, None);
    for (level, plan) in plans(&program) {
        if level.advanced() {
            // `shout` is inlined into both features, so the shared chunk
            // would write no code: the plan drops it, and startup lists
            // app.helper (light-cljs-299).
            assert_eq!(
                membership(&program, &plan),
                [
                    "app.main.js: light.lazy app.main app.helper | roots app.main | imports ",
                    "app.editor.js: app.editor | roots app.editor | imports ",
                    "app.reports.js: app.reports | roots app.reports | imports ",
                ]
            );
            continue;
        }
        assert_eq!(
            membership(&program, &plan),
            [
                "app.main.js: light.lazy app.main | roots app.main | imports ",
                "app.editor+app.reports.js: app.helper | roots  | imports ",
                "app.editor.js: app.editor | roots app.editor | imports app.editor+app.reports.js",
                "app.reports.js: app.reports | roots app.reports | imports app.editor+app.reports.js",
            ],
            "{level}"
        );
        assert_eq!(
            signature_roots(&program, &plan, 1),
            ["app.editor", "app.reports"]
        );
    }
}

#[test]
fn a_feature_that_loads_a_sub_feature_is_a_chain_whose_edges_point_up() {
    static CHAIN: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (fn [] editor)\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.text :as text]))\n\
             (def spelling (light.lazy/loadable app.spell/check))\n\
             (defn start [] (text/greet))\n",
        ),
        ("app/text.cljs", "(ns app.text)\n(defn greet [] \"hi\")\n"),
        (
            "app/spell.cljs",
            "(ns app.spell (:require [app.editor :as editor] [app.text :as text]))\n\
             (defn check [] (str (text/greet) (editor/start)))\n",
        ),
    ];
    let program = analyze_entry("app.main", CHAIN, None);
    let (membership, plan) = same_membership(&program);
    // The sub-feature requires the feature, so the feature's chunk is one
    // both roots reach: the sub-feature imports it, and it imports startup
    // for light.lazy.
    assert_eq!(
        membership,
        [
            "app.main.js: light.lazy app.main | roots app.main | imports ",
            "app.editor+app.spell.js: app.text app.editor | roots app.editor | imports app.main.js",
            "app.spell.js: app.spell | roots app.spell | imports app.editor+app.spell.js",
        ]
    );
    assert_eq!(
        signature_roots(&program, &plan, 1),
        ["app.editor", "app.spell"]
    );
    assert_eq!(signature_roots(&program, &plan, 2), ["app.spell"]);
}

#[test]
fn a_lazy_target_that_requires_the_loading_namespace_leaves_it_in_startup() {
    static BACK: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main\n  (:require [app.shared :as shared] [app.util :as util]))\n\
             (def editor (light.lazy/loadable app.editor/start))\n\
             (def twice (light.lazy/loadable app.util/twice))\n\
             (defn ready [] (shared/label :main))\n\
             (fn [] [editor twice])\n",
        ),
        (
            "app/shared.cljs",
            "(ns app.shared)\n(defn label [k] (str \"label \" (name k)))\n",
        ),
        (
            "app/util.cljs",
            "(ns app.util)\n(defn twice [s] (str s s))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor\n  (:require [app.main :as main] [app.text :as text]))\n\
             (defn start [] (str (main/ready) text/greeting))\n",
        ),
        ("app/text.cljs", "(ns app.text)\n(def greeting \"hi\")\n"),
    ];
    let program = analyze_entry("app.main", BACK, None);
    let (membership, plan) = same_membership(&program);
    // app.util, which the entry requires, is a resident target: its root's
    // chunk is startup.
    assert_eq!(
        membership,
        [
            "app.main.js: app.shared app.util light.lazy app.main | roots app.main app.util | imports ",
            "app.editor.js: app.text app.editor | roots app.editor | imports app.main.js",
        ]
    );
    let main = program
        .namespaces
        .iter()
        .position(|n| n == "app.main")
        .unwrap();
    assert_eq!(plan.namespace_chunks[main], STARTUP);
    assert_eq!(
        plan.namespace_signatures[main].roots().collect::<Vec<_>>(),
        [0, 1]
    );
}

#[test]
fn a_feature_assigning_a_startup_var_goes_through_the_owner_setter() {
    static SETTERS: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [app.state :as state]))\n\
             (def editor (light.lazy/loadable app.editor/start))\n\
             (fn [] [editor state/mode state/*depth* state/fixed])\n",
        ),
        (
            "app/state.cljs",
            "(ns app.state)\n\
             (def mode :plain)\n\
             (def ^:dynamic *depth* 0)\n\
             (def fixed 1)\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.state :as state]))\n\
             (def edits 0)\n\
             (defn start []\n\
               (set! state/mode :edit)\n\
               (set! edits (inc edits))\n\
               (binding [state/*depth* 1] [state/mode state/*depth* state/fixed edits]))\n",
        ),
    ];
    let program = analyze_entry("app.main", SETTERS, None);
    for (level, plan) in plans(&program) {
        let setters = plan
            .chunks
            .iter()
            .map(|chunk| {
                chunk
                    .setters
                    .iter()
                    .map(|global| {
                        let binding = &program.globals[global.0];
                        format!("{}/{}", binding.namespace, binding.name)
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        // The editor's assignment of its own `edits` stays direct.
        assert_eq!(
            setters,
            [vec!["app.state/mode", "app.state/*depth*"], vec![]],
            "{level}"
        );
    }
}

#[test]
fn a_program_without_namespace_sources_is_one_chunk() {
    let source = "(def a 1)\n(defn f [] (set! a (inc a)) a)\n(do (f) (f))\n";
    let program = light_cljs::analyze(source, &light_cljs::parse(source).unwrap()).unwrap();
    for (level, plan) in plans(&program) {
        assert_eq!(
            membership(&program, &plan),
            ["cljs.user.js: cljs.user | roots cljs.user | imports "],
            "{level}"
        );
        assert!(plan.chunks[0].setters.is_empty(), "{level}");
    }
}

/// A read of a global is an import of the chunk owning it even without a
/// require behind it: here a feature probes a Var of a namespace with no
/// source, which startup owns.
#[test]
fn a_global_read_imports_its_owner_without_a_require() {
    static PROBE: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main)\n\
             (def editor (light.lazy/loadable app.editor/start))\n\
             (fn [] editor)\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n(defn start [] (exists? missing.ns/value))\n",
        ),
    ];
    let program = analyze_entry("app.main", PROBE, None);
    let editor = program
        .namespaces
        .iter()
        .position(|n| n == "app.editor")
        .unwrap();
    assert!(program.namespace_requires[editor].is_empty());
    let probe = program
        .globals
        .iter()
        .position(|global| global.namespace == "missing.ns")
        .unwrap();
    for (level, plan) in plans(&program) {
        assert_eq!(plan.global_chunks[probe], STARTUP, "{level}");
        assert_eq!(
            membership(&program, &plan),
            [
                "app.main.js: light.lazy app.main | roots app.main | imports ",
                "app.editor.js: app.editor | roots app.editor | imports app.main.js",
            ],
            "{level}"
        );
    }
}

/// A namespace may be spelled like a hashed shared chunk; the shared chunk
/// then takes another name.
#[test]
fn a_hashed_shared_name_does_not_collide_with_a_namespace() {
    let editor = "app.an-editor-feature-with-a-long-namespace-name";
    let reports = "app.a-reports-feature-with-a-long-namespace-name";
    let files = |entry: &str| {
        let path =
            |namespace: &str| format!("{}.cljs", namespace.replace('.', "/").replace('-', "_"));
        vec![
            (
                path(entry),
                format!(
                    "(ns {entry})\n\
                     (def editor (light.lazy/loadable {editor}/start))\n\
                     (def reports (light.lazy/loadable {reports}/start))\n\
                     (fn [] [editor reports])\n"
                ),
            ),
            // The effect keeps code in the shared chunk at `Advanced`, which
            // inlines `shout` and would drop a chunk of nothing else.
            (
                "app/helper.cljs".to_owned(),
                "(ns app.helper)\n(js/console.log \"helper\")\n(defn shout [s] (str s \"!\"))\n"
                    .to_owned(),
            ),
            (
                path(editor),
                format!(
                    "(ns {editor} (:require [app.helper :as helper]))\n\
                     (defn start [] (helper/shout \"editor\"))\n"
                ),
            ),
            (
                path(reports),
                format!(
                    "(ns {reports} (:require [app.helper :as helper]))\n\
                     (defn start [] (helper/shout \"reports\"))\n"
                ),
            ),
        ]
    };
    let names = |entry: &str| {
        let files = files(entry);
        let files = files
            .iter()
            .map(|(path, source)| (path.as_str(), source.as_str()))
            .collect::<Vec<_>>();
        let program = analyze_entry(entry, &files, None);
        plans(&program)
            .into_iter()
            .map(|(_, plan)| {
                plan.chunks
                    .into_iter()
                    .map(|chunk| chunk.name)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    let shared = names("app.main")[0][1].clone();
    assert!(shared.starts_with("shared-"), "{shared}");
    let stem = shared.strip_suffix(".js").unwrap();
    let editor_file = format!("{editor}.js");
    let reports_file = format!("{reports}.js");
    for names in names(stem) {
        assert_eq!(
            names,
            [
                shared.clone(),
                format!("{stem}-2.js"),
                editor_file.clone(),
                reports_file.clone()
            ]
        );
    }
}

// ---------------------------------------------------------------------------
// Chunked output: `PreparedApplication::emit_chunks` (light-cljs-274).

/// Run `program` at every level as chunks and as one `--esm` file, its
/// oracle, through the Node driver, and require the same record; link every
/// chunk in Node, where a missing export is a link error; and check that
/// each name a chunk imports is one the chunk it names exports. Returns the
/// record, the same at every level, and the files at each level.
fn runs_as_chunks(program: &Program) -> (String, Vec<(OptimizationLevel, ChunkedOutput)>) {
    let mut records = Vec::new();
    let mut outputs = Vec::new();
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(program, ApplicationOptions::new(level));
        let output = prepared.emit_chunks();
        let startup = output.files[0].name.as_str();
        let single = prepared.emit_esm();
        let oracle = run_modules(&[(startup, single.as_str())], startup)
            .unwrap_or_else(|error| panic!("{level}: {error}"));
        let mut files = output
            .files
            .iter()
            .map(|file| (file.name.as_str(), file.source.as_str()))
            .collect::<Vec<_>>();
        let listing = shown(&files);
        let record = run_modules(&files, startup)
            .unwrap_or_else(|error| panic!("{level}: {error}\n{listing}"));
        assert_eq!(record, oracle, "{level}:\n{listing}");
        check_imports(&output, level);
        // Import every chunk statically: Node links the whole graph before
        // it evaluates any of it.
        let link = output
            .files
            .iter()
            .map(|file| format!("import \"./{}\";\n", file.name))
            .collect::<String>();
        files.push(("link-every-chunk.js", &link));
        let linked = run_modules(&files, "link-every-chunk.js")
            .unwrap_or_else(|error| panic!("{level}: {error}"));
        assert!(
            linked.contains(r#""outcome":{"status":"returned""#),
            "{level}: {linked}\n{listing}"
        );
        records.push(record);
        outputs.push((level, output));
    }
    for (record, level) in records.iter().zip(OptimizationLevel::ALL) {
        assert_eq!(record, &records[0], "{level}");
    }
    (records.swap_remove(0), outputs)
}

/// Chunk files for a failure message, without the runtime's text, which is
/// the longest line of a terse startup chunk and its own lines in a readable
/// one.
fn shown<T: AsRef<str>>(files: &[(T, T)]) -> String {
    files
        .iter()
        .map(|(name, source)| {
            let shown = source
                .as_ref()
                .lines()
                .filter(|line| line.len() < 2_000 && !line.starts_with("    "))
                .collect::<Vec<_>>()
                .join("\n");
            format!("// {}\n{shown}\n", name.as_ref())
        })
        .collect()
}

/// The file and names of each `import { a, b } from "./x.js";` line of a
/// chunk, readable or terse.
fn imported_names(source: &str) -> Vec<(String, Vec<String>)> {
    source
        .lines()
        .filter_map(|line| {
            let (names, file) = line.strip_prefix("import")?.split_once("from")?;
            let names = names.trim().strip_prefix('{')?.strip_suffix('}')?;
            let file = file.trim().trim_end_matches(';').trim_matches('"');
            Some((
                file.strip_prefix("./")?.to_owned(),
                names
                    .split(',')
                    .map(|name| name.trim().to_owned())
                    .collect(),
            ))
        })
        .collect()
}

/// The names of the `export let` and `export { }` lines of a chunk.
fn exported_names(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in source.lines() {
        let list = if let Some(list) = line.strip_prefix("export let ") {
            list
        } else if let Some(list) = line
            .strip_prefix("export")
            .and_then(|rest| rest.trim_start().strip_prefix('{'))
        {
            list.trim_end_matches(';').trim_end().trim_end_matches('}')
        } else {
            continue;
        };
        names.extend(
            list.trim_end_matches(';')
                .split(',')
                .map(|name| name.trim().to_owned()),
        );
    }
    names
}

/// Each name a chunk imports, the chunk it names exports under that name,
/// and that chunk is in the importer's `imports`.
fn check_imports(output: &ChunkedOutput, level: OptimizationLevel) {
    for file in &output.files {
        for (from, names) in imported_names(&file.source) {
            let exporter = output
                .files
                .iter()
                .find(|other| other.name == from)
                .unwrap_or_else(|| panic!("{level}: {} imports {from}", file.name));
            assert!(file.imports.contains(&from), "{level}: {}", file.name);
            let exported = exported_names(&exporter.source);
            for name in names {
                assert!(
                    exported.contains(&name),
                    "{level}: {} imports {name} from {from}, which exports {exported:?}",
                    file.name
                );
            }
        }
    }
}

/// Each file's name with its namespaces, roots and imports.
fn files(output: &ChunkedOutput) -> Vec<String> {
    output
        .files
        .iter()
        .map(|file| {
            format!(
                "{}: {} | roots {} | imports {}",
                file.name,
                file.namespaces.join(" "),
                file.roots.join(" "),
                file.imports.join(" ")
            )
        })
        .collect()
}

/// `output.manifest()` without the `"bytes"` of each chunk, which must be
/// the length of its file.
fn unsized_manifest(output: &ChunkedOutput) -> String {
    let mut files = output.files.iter();
    output
        .manifest()
        .lines()
        .map(|line| {
            let (chunk, comma) = match line.strip_suffix(',') {
                Some(chunk) => (chunk, ","),
                None => (line, ""),
            };
            let Some((head, bytes)) = chunk.rsplit_once(", \"bytes\": ") else {
                return format!("{line}\n");
            };
            let file = files.next().expect("a line per file");
            assert!(
                head.contains(&format!("\"file\": \"{}\"", file.name)),
                "{line}"
            );
            assert_eq!(bytes, format!("{}}}", file.source.len()), "{}", file.name);
            format!("{head}}}{comma}\n")
        })
        .collect()
}

/// The record of a run whose default export returned nil after printing
/// `stdout`.
fn printed(startup: &str, stdout: &str) -> String {
    format!(
        r#"{{"id":"{startup}","outcome":{{"status":"returned","value":null}},"trace":[],"stdout":"{stdout}"}}"#
    )
}

/// The record of `program` as chunks, which [`runs_as_chunks`] checks
/// against the single file at every level, and its files at `none`. The
/// files hold the same namespaces at every level; what they import differs
/// where `Advanced` code reads nothing of a chunk, and `Advanced` adds the
/// chunks that hold no namespace: only definitions moved toward their
/// readers, or only constants.
fn chunk_files(program: &Program) -> (String, Vec<String>) {
    let (record, outputs) = runs_as_chunks(program);
    let members = |output: &ChunkedOutput| {
        output
            .files
            .iter()
            .zip(files(output))
            .filter(|(chunk, _)| !chunk.namespaces.is_empty())
            .map(|(_, file)| file.split(" | imports").next().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    for (level, output) in &outputs {
        assert_eq!(members(output), members(&outputs[0].1), "{level}");
    }
    (record, files(&outputs[0].1))
}

/// A feature loads a sub-feature, which requires it back (the
/// `sub-feature` fixture, which [`matrix`] runs): the loadable in the
/// feature's chunk imports the sub-feature's chunk, and the manifest gives
/// the site to the editor. At `Advanced` the sub-feature reads only runtime
/// bindings that the editor's chunk declares (light-cljs-279), so it does
/// not import startup.
#[test]
fn a_feature_loads_its_sub_feature_chunk() {
    let program = fixture_program("sub-feature");
    for level in OptimizationLevel::ALL {
        let output = prepare_application(&program, ApplicationOptions::new(level)).emit_chunks();
        let spell_imports = if level.advanced() {
            r#""imports": ["app.editor+app.spell.js"]"#
        } else {
            r#""imports": ["app.main.js", "app.editor+app.spell.js"]"#
        };
        assert_eq!(
            unsized_manifest(&output).replace(spell_imports, "SPELL_IMPORTS"),
            r#"{
  "startup": "app.main.js",
  "chunks": [
    {"name": "app.main", "file": "app.main.js", "imports": [], "namespaces": ["light.lazy", "app.main"], "definitions": [], "roots": ["app.main"], "loadables": []},
    {"name": "app.editor+app.spell", "file": "app.editor+app.spell.js", "imports": ["app.main.js"], "namespaces": ["app.text", "app.editor"], "definitions": [], "roots": ["app.editor"], "loadables": [{"namespace": "app.main", "target": "app.editor/start"}]},
    {"name": "app.spell", "file": "app.spell.js", SPELL_IMPORTS, "namespaces": ["app.spell"], "definitions": [], "roots": ["app.spell"], "loadables": [{"namespace": "app.editor", "target": "app.spell/check"}]}
  ]
}
"#,
            "{level}"
        );
    }
}

/// A lazy target that requires the loading namespace reads startup's
/// definitions through imports, and a loadable of a namespace startup
/// requires is resident: no import (the `requires-loader` fixture, which
/// [`matrix`] runs).
#[test]
fn a_feature_reads_the_namespace_that_loads_it() {
    let program = fixture_program("requires-loader");
    for level in OptimizationLevel::ALL {
        let output = prepare_application(&program, ApplicationOptions::new(level)).emit_chunks();
        assert_eq!(
            output.files[0].source.matches("import(").count(),
            1,
            "{level}: only the editor's loadable imports"
        );
        // The resident loadable resolves to startup, which holds its target.
        assert_eq!(
            unsized_manifest(&output),
            r#"{
  "startup": "app.main.js",
  "chunks": [
    {"name": "app.main", "file": "app.main.js", "imports": [], "namespaces": ["app.shared", "app.util", "light.lazy", "app.main"], "definitions": [], "roots": ["app.main", "app.util"], "loadables": [{"namespace": "app.main", "target": "app.util/twice"}]},
    {"name": "app.editor", "file": "app.editor.js", "imports": ["app.main.js"], "namespaces": ["app.text", "app.editor"], "definitions": [], "roots": ["app.editor"], "loadables": [{"namespace": "app.main", "target": "app.editor/start"}]}
  ]
}
"#,
            "{level}"
        );
    }
}

/// A feature that rebinds a core function the program reads assigns
/// startup's output-level cell of it through the cell's setter at
/// `Advanced`, and the runtime's core table below it.
#[test]
fn a_feature_rebinds_a_core_function_through_startup() {
    static CORE: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn bump [x] (inc x))\n\
             (defn start []\n\
               (-> (lazy/load editor)\n\
                   (.then (fn [f] (js/console.log (f) (bump 1)) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.main :as main]))\n\
             (defn start [] (with-redefs [inc dec] (main/bump 1)))\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(CORE));
    assert_eq!(record, printed("app.main.js", r"0 2\n"));
}

/// light-cljs-1052: startup extends a runtime class only a feature builds,
/// so startup keeps the class for its prototype alone. The class's slots,
/// which the feature's values need, still load with startup, before the
/// extension writes onto the prototype: loaded with the feature, the
/// native `-hash` slot would replace the extension's.
#[test]
fn a_class_startup_extends_and_a_feature_builds_keeps_the_extension() {
    static EXTENDED: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (extend-type cljs.core/PersistentTreeSet IHash (-hash [_] 42))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn start []\n\
               (-> (lazy/load editor)\n\
                   (.then (fn [f] (js/console.log (f) (hash [1])) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n\
             (defn start [] (hash (sorted-set 1 2)))\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(EXTENDED));
    assert_eq!(record, printed("app.main.js", r"42 -1939225835\n"));
}

/// light-cljs-1206: startup extends `Var` alone (`RootUse::Extend`), while a
/// lazy feature constructs Vars via `#'` and `->Var`. `Var.ctor` and
/// `Var.prototype` still load with startup before `extend-type Var` runs, so
/// the feature's Vars see the extension, invoke, and satisfy `instance? Var`.
#[test]
fn var_extended_in_startup_and_constructed_in_feature_keeps_extension() {
    static EXTENDED_VAR: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (defprotocol P (m [x]))\n\
             (extend-protocol P\n\
               Var (m [v] [:var (v 3) (@v 4) (instance? Var v)])\n\
               default (m [_] :other))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn start []\n\
               (-> (lazy/load editor)\n\
                   (.then (fn [f] (js/console.log (pr-str [(m :k) (f m)])) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n\
             (defn bump [n] (+ n 10))\n\
             (defn start [call-m]\n\
               [(call-m #'bump) (call-m (->Var (fn [] (fn [n] (* n 2))) 'app.editor/dbl {:k 1}))])\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(EXTENDED_VAR));
    assert_eq!(
        record,
        printed(
            "app.main.js",
            r"[:other [[:var 13 14 true] [:var 6 8 true]]]\n"
        )
    );
}

/// light-cljs-1205: startup calls 2-arity `filter`/`remove` over lists while a
/// lazy feature builds a range and a 33-element vector and passes them back
/// into startup's helpers. The shared slice selects `filterSeq.chunked` so
/// chunked inputs keep chunked realization across chunks.
#[test]
fn filter_remove_in_startup_keeps_chunked_step_when_feature_builds_ranges() {
    static CHUNKED_FILTER: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (defn keep-odd [xs] (filter odd? xs))\n\
             (defn drop-odd [xs] (remove odd? xs))\n\
             (def feature (lazy/loadable app.feature/run))\n\
             (defn start []\n\
               (-> (lazy/load feature)\n\
                   (.then (fn [f] (js/console.log (pr-str [(first (keep-odd (quote (2 3 4)))) (first (drop-odd (quote (1 2 3)))) (f keep-odd drop-odd)])) nil))))\n",
        ),
        (
            "app/feature.cljs",
            "(ns app.feature)\n\
             (defn run [ko do-fn]\n\
               (let [r (range 40)\n\
                     v (vec r)\n\
                     fo (ko v)\n\
                     re (do-fn r)]\n\
                 [(chunked-seq? (seq fo)) (chunked-seq? (seq re)) (count fo) (count re)]))\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(CHUNKED_FILTER));
    assert_eq!(record, printed("app.main.js", r"[3 2 [true true 20 20]]\n"));
}

#[test]
fn disj_and_with_meta_in_startup_work_on_types_constructed_in_lazy_feature() {
    static LAZY_TYPES: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (defn drop-one [s k] (disj s k))\n\
             (defn drop-many [s k1 k2 k3] (disj s k1 k2 k3))\n\
             (defn tag [x m] (with-meta x m))\n\
             (defn dup [x] (clone x))\n\
             (def feature (lazy/loadable app.feature/run))\n\
             (defn start []\n\
               (-> (lazy/load feature)\n\
                   (.then (fn [f]\n\
                            (js/console.log\n\
                              (pr-str [(drop-one nil :a)\n\
                                       (drop-many nil :a :b :c)\n\
                                       (f drop-one drop-many tag dup)]))\n\
                            nil))))\n",
        ),
        (
            "app/feature.cljs",
            "(ns app.feature)\n\
             (defn target-fn [n] (+ n 1))\n\
             (defn run [drop-one drop-many tag dup]\n\
               (let [hs (with-meta #{:a :b :c :d} {:h 1})\n\
                     hs1 (drop-one hs :b)\n\
                     hs3 (drop-many hs :a :c :z)\n\
                     big (with-meta (set (range 12)) {:big true})\n\
                     big3 (drop-many big 0 5 11)\n\
                     ss (with-meta (sorted-set :a :b :c :d) {:s 2})\n\
                     ss1 (drop-one ss :b)\n\
                     ss3 (drop-many ss :a :c :z)\n\
                     v (tag [1 2 3] {:v 1})\n\
                     sv (tag (subvec [10 20 30 40] 1 3) {:sv 2})\n\
                     am (tag {:x 1} {:am 3})\n\
                     hm (tag (hash-map :k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8) {:hm 4})\n\
                     sm (tag (sorted-map :b 2 :a 1) {:sm 5})\n\
                     q (tag #queue [7 8] {:q 6})\n\
                     vr (tag #'target-fn {:vr 7})\n\
                     rf (tag (reify Object (toString [_] \"r\")) {:rf 8})\n\
                     mf (tag (with-meta target-fn {:m0 0}) {:m1 9})]\n\
                 [(count hs1) (contains? hs1 :b) (meta hs1)\n\
                  (count hs3) (contains? hs3 :d) (meta hs3)\n\
                  (count big3) (contains? big3 5) (meta big3)\n\
                  (vec ss1) (meta ss1)\n\
                  (vec ss3) (meta ss3)\n\
                  (meta v) (meta (dup v)) (dup v)\n\
                  (meta sv) (dup sv)\n\
                  (meta am) (dup am)\n\
                  (meta hm) (count (dup hm))\n\
                  (meta sm) (vec (keys (dup sm)))\n\
                  (meta q) (vec (dup q))\n\
                  (meta vr) (@vr 4)\n\
                  (meta rf) (str rf)\n\
                  (meta mf) (mf 4)]))\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(LAZY_TYPES));
    assert_eq!(
        record,
        printed(
            "app.main.js",
            r#"[nil nil [3 false {:h 1} 2 true {:h 1} 9 false {:big true} [:a :c :d] {:s 2} [:b :d] {:s 2} {:v 1} {:v 1} [1 2 3] {:sv 2} [20 30] {:am 3} {:x 1} {:hm 4} 9 {:sm 5} [:a :b] {:q 6} [7 8] {:vr 7} 5 {:rf 8} \"r\" {:m1 9} 5]]\n"#
        )
    );
}

/// A feature probing a Var of a namespace without a source imports the
/// binding from startup, which declares it.
#[test]
fn a_feature_probes_a_var_startup_declares() {
    static PROBE: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn start []\n\
               (-> (lazy/load editor) (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n(defn start [] (exists? missing.ns/value))\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(PROBE));
    assert_eq!(record, printed("app.main.js", r"false\n"));
}

/// Startup builds a map and keeps one of the map entries its iteration
/// yields; only a feature builds vectors. Map entries are then vectors with
/// the vectors' members in every chunk (`mapEntry.vector`): a lean entry
/// (`unless: makeVector`, light-cljs-247) is kept by no chunk, since another
/// chunk keeps `makeVector`.
#[test]
fn a_map_entry_from_startup_is_a_vector_where_a_feature_builds_vectors() {
    static ENTRIES: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (def entry (aget (js/Array.from (if (js/Math.random) {:a 1} nil)) 0))\n\
             (defn start []\n\
               (-> (lazy/load editor) (.then (fn [f] (js/console.log (f entry)) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n\
             (defn start [e] (pr-str [(= e [:a 1]) (conj e 2) (vector? e) (.indexOf e 1) (.lastIndexOf e :a) (e 1) (rseq e)]))\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(ENTRIES));
    assert_eq!(
        record,
        printed("app.main.js", r#"[true [:a 1 2] true 1 0 1 (1 :a)]\n"#)
    );
}

/// A loadable of a namespace that only adds methods to a multimethod of
/// startup loads its chunk and resolves to nil (the `methods` fixture, which
/// [`matrix`] runs); the manifest writes a namespace target as its
/// namespace.
#[test]
fn a_namespace_loadable_runs_its_methods_when_loaded() {
    let program = fixture_program("methods");
    for level in OptimizationLevel::ALL {
        let output = prepare_application(&program, ApplicationOptions::new(level)).emit_chunks();
        assert!(
            unsized_manifest(&output).contains(
                r#""file": "app.shapes.js", "imports": ["app.main.js"], "namespaces": ["app.shapes"], "definitions": [], "roots": ["app.shapes"], "loadables": [{"namespace": "app.main", "target": "app.shapes"}]}"#
            ),
            "{level}: {}",
            output.manifest()
        );
    }
}

/// Raw `js*` text in a feature: at `Advanced` the short names avoid its
/// identifiers in every chunk; a hole inside a raw string makes every chunk
/// keep the hygiene prefix, one prefix for all of them.
#[test]
fn raw_javascript_in_a_feature_keeps_names_consistent_across_chunks() {
    let main = "(ns app.main (:require [light.lazy :as lazy]))\n\
                (def editor (lazy/loadable app.editor/start))\n\
                (def base 20)\n\
                (defn start []\n\
                  (-> (lazy/load editor) (.then (fn [f] (js/console.log (f 2)) nil))))\n";
    for (raw, prefixed) in [("", false), ("(js* \"void '~{}'\" a)", true)] {
        let editor = format!(
            "(ns app.editor (:require [app.main :as main]))\n\
             (defn start [x]\n\
               (let [a (js* \"(~{{}} * 21)\" x)] {raw} (str a \" \" (+ a main/base))))\n"
        );
        let program = analyze(&[("app/main.cljs", main), ("app/editor.cljs", &editor)]);
        let (record, _) = chunk_files(&program);
        assert_eq!(record, printed("app.main.js", r"42 62\n"), "{raw}");
        let terse = prepare_application(
            &program,
            ApplicationOptions::new(OptimizationLevel::Advanced),
        )
        .emit_chunks();
        for file in &terse.files {
            assert_eq!(
                file.source.contains("__light"),
                prefixed,
                "{raw}: {}",
                file.name
            );
        }
    }
}

/// A program without namespace sources is one chunk, which runs as the
/// single file does.
#[test]
fn a_program_without_namespace_sources_runs_as_one_chunk() {
    let source = "(def a 1)\n(defn f [] (set! a (inc a)) a)\n(do (f) (f))\n";
    let program = light_cljs::analyze(source, &light_cljs::parse(source).unwrap()).unwrap();
    let (record, files) = chunk_files(&program);
    assert_eq!(
        record,
        r#"{"id":"cljs.user.js","outcome":{"status":"returned","value":{"$value":"undefined"}},"trace":[],"stdout":""}"#
    );
    assert_eq!(
        files,
        ["cljs.user.js: cljs.user | roots cljs.user | imports "]
    );
}

/// An entry without forms is nil, in startup, while a dependency of the
/// entry holds a loadable of a namespace that only it reaches.
#[test]
fn an_entry_without_forms_exports_nothing() {
    static EMPTY: &[(&str, &str)] = &[
        ("app/main.cljs", "(ns app.main (:require [app.dep]))\n"),
        (
            "app/dep.cljs",
            "(ns app.dep)\n(def l (light.lazy/loadable app.lib))\n",
        ),
        ("app/lib.cljs", "(ns app.lib)\n(def x 1)\n"),
    ];
    let (record, files) = chunk_files(&analyze_entry("app.main", EMPTY, None));
    assert_eq!(
        record,
        r#"{"id":"app.main.js","outcome":{"status":"returned","value":{"$value":"undefined"}},"trace":[],"stdout":""}"#
    );
    assert_eq!(
        files,
        [
            "app.main.js: light.lazy app.dep app.main | roots app.main | imports ",
            // Below `Advanced` it switches `*ns*` through startup's runtime.
            "app.lib.js: app.lib | roots app.lib | imports app.main.js",
        ]
    );
}

/// A feature that reaches reflection finds every namespace, the lazy ones
/// too: startup registers them all before any form runs, as the single file
/// does, and at `Advanced` every chunk's forms decide whether it does.
#[test]
fn a_feature_reaching_reflection_finds_every_namespace() {
    static REFLECTION: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (def base 1)\n\
             (defn start []\n\
               (-> (lazy/load editor) (.then (fn [f] (js/console.log (pr-str (f))) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n\
             (def words 2)\n\
             (defn start []\n\
               [(ns-name (find-ns 'app.main)) (ns-name (find-ns 'app.editor))\n\
                (some? (find-ns 'app.missing))])\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(REFLECTION));
    assert_eq!(
        record,
        printed("app.main.js", r"[app.main app.editor false]\n")
    );
}

/// `loaded?` is whether the target's chunk has been loaded: loading one
/// loadable of a chunk makes every loadable of that chunk loaded, those
/// startup made before and those a feature makes after, as in the single
/// file, where every loadable is.
#[test]
fn loading_one_target_marks_other_targets_in_the_same_chunk_loaded() {
    static SAME_CHUNK: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def reports (lazy/loadable app.reports/start))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (def stop (lazy/loadable app.editor/stop))\n\
             (def editor-ns (lazy/loadable app.editor))\n\
             (defn start []\n\
               (-> (lazy/load reports)\n\
                   (.then (fn [f] (js/console.log (f)) (lazy/load editor)))\n\
                   (.then (fn [f]\n\
                            (js/console.log (f) (lazy/loaded? stop) (lazy/loaded? editor-ns)\n\
                                            (@stop))\n\
                            (lazy/load stop)))\n\
                   (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [light.lazy :as lazy]))\n\
             (def reports (lazy/loadable app.reports/start))\n\
             (defn start [] (str \"started, reports loaded \" (lazy/loaded? reports)))\n\
             (defn stop [] \"stopped\")\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports)\n(defn start [] \"reported\")\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(SAME_CHUNK));
    assert_eq!(
        record,
        printed(
            "app.main.js",
            r"reported\nstarted, reports loaded true true true stopped\nstopped\n"
        )
    );
}

/// Startup's `lazy$` turns a loadable's fields into properties that follow
/// its chunk's load and gives it its own `load` (light-cljs-353): the
/// loadable keeps the own enumerable keys of a single file's, before and
/// after loading, `load` is not among them, and loading again resolves
/// with the target's current value.
#[test]
fn a_chunked_loadable_keeps_the_single_file_s_keys() {
    static KEYS: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn keys-of [l] (.join (js/Object.keys l) \",\"))\n\
             (js/console.log (keys-of editor))\n\
             (defn start []\n\
               (-> (lazy/load editor)\n\
                   (.then (fn [f]\n\
                            (js/console.log (f) (keys-of editor) (lazy/loaded? editor)\n\
                                            (= f @editor))\n\
                            (lazy/load editor)))\n\
                   (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n(defn start [] \"started\")\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(KEYS));
    assert_eq!(
        record,
        printed(
            "app.main.js",
            r"importer,getter\nstarted importer,getter true true\nstarted\n"
        )
    );
}

/// A loadable made after its chunk has loaded loads as a single file's
/// does, on the next microtask, not after another import (the Sol review of
/// light-cljs-353): a mutation queued right after `load` comes after the read.
#[test]
fn a_loadable_made_after_its_chunk_loaded_reads_on_the_next_microtask() {
    static LATER: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def change (lazy/loadable app.editor/change!))\n\
             (defn start []\n\
               (-> (lazy/load change)\n\
                   (.then (fn [change!]\n\
                            (let [p (lazy/load (lazy/loadable app.editor/value))]\n\
                              (js/queueMicrotask (fn [] (change! 2)))\n\
                              p)))\n\
                   (.then (fn [v] (js/console.log v) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n(def value 1)\n(defn change! [v] (set! value v))\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(LATER));
    assert_eq!(record, printed("app.main.js", r"1\n"));
}

/// A chunk whose evaluation throws leaves its loadables unloaded (the Sol
/// review of light-cljs-353): `load` rejects with the feature's error
/// itself, `loaded?` stays false for the loadable that loaded, another of
/// the same chunk and one made after the failure, `deref` of each still
/// throws, and loading again rejects with the same error, as a module that
/// failed to evaluate does. A single file evaluates the feature before
/// startup, so there is no oracle: the chunks run alone, at every level.
#[test]
fn a_failed_chunk_import_keeps_its_error_and_its_loadables_unloaded() {
    static FAILING: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [app.state :as state] [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (def stop (lazy/loadable app.editor/stop))\n\
             (defn deref-fails [l] (try @l false (catch :default _ true)))\n\
             (defn start []\n\
               (-> (lazy/load editor)\n\
                   (.then (fn [_] (js/console.log \"loaded\"))\n\
                          (fn [e]\n\
                            (let [later (lazy/loadable app.editor/stop)]\n\
                              (js/console.log (identical? e state/boom) (lazy/loaded? editor)\n\
                                              (lazy/loaded? stop) (lazy/loaded? later)\n\
                                              (deref-fails editor) (deref-fails stop)\n\
                                              (deref-fails later))\n\
                              (lazy/load later))))\n\
                   (.then (fn [_] (js/console.log \"loaded again\"))\n\
                          (fn [e]\n\
                            (js/console.log \"again\" (identical? e state/boom)\n\
                                            (lazy/loaded? editor))\n\
                            nil))))\n",
        ),
        (
            "app/state.cljs",
            "(ns app.state)\n(def boom (js/Error. \"boom\"))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.state :as state]))\n\
             (throw state/boom)\n\
             (defn start [] \"started\")\n\
             (defn stop [] \"stopped\")\n",
        ),
    ];
    let program = analyze(FAILING);
    for level in OptimizationLevel::ALL {
        let output = prepare_application(&program, ApplicationOptions::new(level)).emit_chunks();
        assert!(output.files.len() > 1, "{level}");
        let startup = output.files[0].name.as_str();
        let files = output
            .files
            .iter()
            .map(|file| (file.name.as_str(), file.source.as_str()))
            .collect::<Vec<_>>();
        let record = run_modules(&files, startup)
            .unwrap_or_else(|error| panic!("{level}: {error}\n{}", shown(&files)));
        assert_eq!(
            record,
            printed(
                startup,
                r"true false false false true true true\nagain true false\n"
            ),
            "{level}"
        );
    }
}

/// A package only a feature requires is imported by the feature's chunk
/// alone, under its terse name at `Advanced` too (the `package` fixture,
/// which [`matrix`] runs with the package installed).
#[test]
fn a_package_only_a_feature_requires_is_imported_by_its_chunk() {
    let program = fixture_program("package");
    for level in OptimizationLevel::ALL {
        let output = prepare_application(&program, ApplicationOptions::new(level)).emit_chunks();
        let importers = output
            .files
            .iter()
            .filter(|file| file.source.contains("from \"stub-package\""))
            .map(|file| file.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(importers, ["app.editor.js"], "{level}");
    }
}

/// At `Advanced` definitions move toward their readers (the `definitions`
/// fixture, which [`matrix`] runs at every level): `fmt`, which both
/// features read, to their shared chunk, and the helper and the protocol
/// only the editor reads to the editor's chunk, where the protocol's
/// dispatcher is defined before the types that name it. Their `defmulti`,
/// whose keyword dispatch and global hierarchy `Inert` accepts
/// (light-cljs-300), moves with the `defmethod`s that read it to the
/// features' shared chunk, which builds the `MultiFn`; each `defmethod`
/// stays in its namespace's chunk.
#[test]
fn definitions_move_toward_their_readers_and_methods_stay() {
    let program = fixture_program("definitions");
    let options = ApplicationOptions {
        pseudo_names: true,
        ..ApplicationOptions::new(OptimizationLevel::Advanced)
    };
    let prepared = prepare_application(&program, options);
    let plan = plan(&program, &prepared);
    check(&program, &prepared, &plan, OptimizationLevel::Advanced);
    assert_eq!(
        moved(&prepared, &plan),
        [
            "app.main.js: ",
            "app.editor+app.reports.js: app.shared/fmt app.shared/render",
            "app.editor.js: app.shared/outline app.shared/Shape",
            "app.reports.js: ",
        ]
    );
    let emitted = prepared.program();
    let render = plan
        .items
        .iter()
        .find(|item| {
            matches!(&emitted.exprs[item.expr.0].kind,
                ExprKind::Def { global, .. } if emitted.globals[global.0].name == "render")
        })
        .unwrap();
    assert!(render.movable && render.chunk != STARTUP);
    let output = prepared.emit_chunks();
    let source = |name: &str| {
        output
            .files
            .iter()
            .find(|file| file.name == name)
            .unwrap_or_else(|| panic!("no {name}"))
            .source
            .as_str()
    };
    let (startup, editor, reports) = (
        source("app.main.js"),
        source("app.editor.js"),
        source("app.reports.js"),
    );
    // The runtime's `MultiFn` unit moves with it.
    for text in ["new rt$MultiFn(", "class MultiFn {"] {
        assert_eq!(
            files_containing(&output, text),
            ["app.editor+app.reports.js"],
            "{text}"
        );
    }
    for (chunk, method) in [(editor, "\"<p>\""), (reports, "\" rows\"")] {
        assert!(
            chunk.contains("rt$addMethodDirect(") && chunk.contains(method),
            "{chunk}"
        );
        assert!(!startup.contains(method));
    }
    let dispatcher = editor
        .find("rt$protocolMethod(\"app.shared/Shape/area\"")
        .unwrap_or_else(|| panic!("{editor}"));
    assert!(
        dispatcher < editor.find("rt$defineType(").unwrap(),
        "{editor}"
    );
    assert!(!startup.contains("app.shared/Shape"));
}

/// The files of `output` whose text contains `text`, by name.
fn files_containing(output: &ChunkedOutput, text: &str) -> Vec<String> {
    output
        .files
        .iter()
        .filter(|file| file.source.contains(text))
        .map(|file| file.name.clone())
        .collect()
}

/// The constant table at `Advanced` is split by the signatures of its
/// entries' readers (the `constants` fixture, which [`matrix`] runs): a
/// keyword only the editor reads is declared in the editor's chunk alone,
/// one both features read in their shared chunk alone, once; a map literal
/// of that keyword lands with it when both features read it, and in the
/// editor's chunk, which imports the keyword, when only the editor does.
/// A keyword only the editor and the settings read, which share no
/// namespace or definition, gets a chunk of constants alone, and so does one
/// all three features read; importers list such chunks after the chunks
/// holding namespaces, larger signatures first, and the manifest lists
/// imports in that order too.
#[test]
fn constants_go_to_the_chunks_of_their_readers() {
    let program = fixture_program("constants");
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let output = prepared.emit_chunks();
    let file = |name: &str| {
        output
            .files
            .iter()
            .find(|file| file.name == name)
            .unwrap_or_else(|| panic!("no {name}"))
    };
    for (text, name) in [
        ("\"menu-item\"", "app.main.js"),
        ("\"editor-only\"", "app.editor.js"),
        ("\"editor-map\"", "app.editor.js"),
        ("\"both-features\"", "app.editor+app.reports.js"),
        ("\"shared-map\"", "app.editor+app.reports.js"),
        ("\"reports-only\"", "app.reports.js"),
        ("\"settings-only\"", "app.settings.js"),
        ("\"editor-and-settings\"", "app.editor+app.settings.js"),
        ("\"all-features\"", "app.editor+app.reports+app.settings.js"),
    ] {
        assert_eq!(files_containing(&output, text), [name], "{text}");
        assert_eq!(file(name).source.matches(text).count(), 1, "{text}");
    }
    assert!(
        file("app.editor.js")
            .imports
            .contains(&"app.editor+app.reports.js".to_owned())
    );
    for name in [
        "app.editor+app.settings.js",
        "app.editor+app.reports+app.settings.js",
    ] {
        let constants = file(name);
        assert!(constants.namespaces.is_empty() && constants.definitions.is_empty());
        assert!(!constants.source.contains("=>"), "{}", constants.source);
        assert_eq!(constants.imports, ["app.main.js"]);
    }
    assert_eq!(
        file("app.editor.js").imports,
        [
            "app.main.js",
            "app.editor+app.reports.js",
            "app.editor+app.reports+app.settings.js",
            "app.editor+app.settings.js"
        ]
    );
    // Below `Advanced` each site builds its keyword: no table, no chunk of
    // constants.
    for level in [OptimizationLevel::None, OptimizationLevel::Prepare] {
        let output = prepare_application(&program, ApplicationOptions::new(level)).emit_chunks();
        assert_eq!(output.files.len(), 5, "{level}");
        assert_eq!(
            files_containing(&output, "\"editor-and-settings\""),
            ["app.editor.js", "app.settings.js"],
            "{level}"
        );
    }
}

#[test]
fn startup_and_lazy_chunk_share_a_nested_constant() {
    let main = format!(
        "(ns app.main (:require [light.lazy :as lazy]))
         (defn big [] [[7 8 9] {}])
         (def feature (lazy/loadable app.feature/run))
         (defn start []
           (-> (lazy/load feature)
               (.then (fn [f]
                        (js/console.log (identical? (first (identity (big))) (f)))
                        nil))))",
        "1 ".repeat(1100)
    );
    let program = analyze(&[
        ("app/main.cljs", &main),
        ("app/feature.cljs", "(ns app.feature) (defn run [] [7 8 9])"),
    ]);
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let output = prepared.emit_chunks_with_slots(light_cljs::scheduler::Slots::new(4).unwrap());
    assert!(output.files.len() > 1);
    assert_eq!(output, prepared.emit_chunks());
    let files = output
        .files
        .iter()
        .map(|file| (file.name.as_str(), file.source.as_str()))
        .collect::<Vec<_>>();
    let startup = files[0].0;
    assert_eq!(
        run_modules(&files, startup).unwrap(),
        printed(startup, r"true\n")
    );
}

/// Hoisted methods, map shapes and lazy cells are table entries placed as
/// any other: the keyword both features' hoisted methods return and the key
/// both features' map literals hold go to a chunk of constants alone, which
/// only `Advanced` has; the methods, the reports' hash map shape and its
/// lazy vector stay with their one reader. A map literal of at most 8 keys
/// has no shape since light-cljs-1080: each feature's site builds it of
/// its keys and values (`rt$arrayMapOfLiteral`). The chunks print what the
/// single file prints at every level.
#[test]
fn methods_shapes_and_lazy_cells_are_placed_by_their_readers() {
    let reports = format!(
        "(ns app.reports)\n\
         (def big [{} :big-key])\n\
         (defn start [n]\n\
           (let [g (fn ([] :in-method) ([x] (+ x (count big))))]\n\
             (pr-str [(g) (g n) (nth big n) (peek big) {{:shape-key n}}\n\
                     (count (identity {{:shape-key n :r1 1 :r2 2 :r3 3 :r4 4 :r5 5 :r6 6 :r7 7 :r8 8}}))])))\n",
        (0..1100)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    let program = analyze(&[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (def reports (lazy/loadable app.reports/start))\n\
             (defn start []\n\
               (-> (lazy/load editor)\n\
                   (.then (fn [f] (js/console.log (f 1)) (lazy/load reports)))\n\
                   (.then (fn [f] (js/console.log (f 2)) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n\
             (defn start [n]\n\
               (let [f (fn ([] :in-method) ([x] [x :in-method :editor-method]))]\n\
                 (pr-str [(f) (f n) {:shape-key n :other-key (inc n)}])))\n",
        ),
        ("app/reports.cljs", &reports),
    ]);
    let (record, files) = chunk_files(&program);
    assert_eq!(
        record,
        printed(
            "app.main.js",
            r"[:in-method [1 :in-method :editor-method] {:shape-key 1, :other-key 2}]\n[:in-method 1103 2 :big-key {:shape-key 2} 9]\n"
        )
    );
    assert_eq!(files.len(), 3, "{files:?}");
    let options = ApplicationOptions {
        pseudo_names: true,
        ..ApplicationOptions::new(OptimizationLevel::Advanced)
    };
    let output = prepare_application(&program, options).emit_chunks();
    let names = output
        .files
        .iter()
        .map(|file| file.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        [
            "app.main.js",
            "app.editor+app.reports.js",
            "app.editor.js",
            "app.reports.js"
        ]
    );
    let shared = &output.files[1];
    assert!(shared.namespaces.is_empty() && shared.definitions.is_empty());
    for (text, chunks) in [
        ("\"in-method\"", &["app.editor+app.reports.js"][..]),
        ("\"shape-key\"", &["app.editor+app.reports.js"]),
        ("\"editor-method\"", &["app.editor.js"]),
        ("\"other-key\"", &["app.editor.js"]),
        ("\"big-key\"", &["app.reports.js"]),
        (
            "rt$arrayMapOfLiteral([",
            &["app.editor.js", "app.reports.js"],
        ),
        ("rt$hashMapShape(", &["app.reports.js"]),
        ("rt$mapShape(", &[]),
        (" ??= ", &["app.reports.js"]),
    ] {
        assert_eq!(files_containing(&output, text), chunks, "{text}");
    }
    // Each feature declares its hoisted methods, which read the shared
    // keyword from the chunk of constants.
    for file in &output.files[2..] {
        let methods = file
            .source
            .lines()
            .filter(|line| line.starts_with("  const k") && line.ends_with("(function() {"))
            .count();
        assert_eq!(methods, 1, "{}", file.source);
        assert!(file.imports.contains(&shared.name), "{}", file.name);
    }
}

/// At `Advanced` the features example's startup declares only the
/// constants its menu reads: the keywords, strings and collections of
/// `app.shared/documents`, which only the features read, are declared once,
/// in their shared chunk.
#[test]
fn the_features_startup_declares_only_the_constants_it_reads() {
    let program = fixture_program("features");
    let options = ApplicationOptions {
        pseudo_names: true,
        ..ApplicationOptions::new(OptimizationLevel::Advanced)
    };
    let output = prepare_application(&program, options).emit_chunks();
    let startup = &output.startup().source;
    // A keyword constant carries no hash (light-cljs-1050).
    for keyword in ["editor", "reports"] {
        let declaration = format!("keyword(null, \"{keyword}\")");
        assert_eq!(files_containing(&output, &declaration), ["app.main.js"]);
    }
    for constant in [
        "keyword(null, \"id\")",
        "keyword(null, \"title\")",
        "keyword(null, \"words\")",
        "keyword(null, \"tags\")",
        "keyword(null, \"draft\")",
        "keyword(null, \"guide\")",
        "\"Introduction\"",
        "\"Questions\"",
        "vectorFromArray([",
        "arrayMapFromArray([",
        "arraySetFromArray([",
    ] {
        assert!(!startup.contains(constant), "{constant}");
        assert_eq!(
            files_containing(&output, constant),
            ["app.editor+app.reports.js"],
            "{constant}"
        );
    }
}

/// What moves at `Advanced`, and what stays: a record and the definition
/// that constructs it move together to the one feature reading them, a
/// forward-declared helper too; a definition a feature assigns moves with
/// its readers and is assigned through its setter; and a protocol a startup
/// `extend-type` names, a Var defined twice and a function holding a
/// loadable stay in their namespace. The chunks print what the single file
/// prints at every level.
#[test]
fn definitions_move_with_their_constructors_and_setters() {
    static EDGES: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [app.shared :as shared] [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (def reports (lazy/loadable app.reports/start))\n\
             (extend-type number shared/Sized (size [n] (* 2 n)))\n\
             (defn start []\n\
               (-> (lazy/load editor)\n\
                   (.then (fn [f] (js/console.log (f)) (js/console.log (f)) (lazy/load reports)))\n\
                   (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/shared.cljs",
            "(ns app.shared (:require [light.lazy :as lazy]))\n\
             (defprotocol Sized (size [x]))\n\
             (defrecord Point [x y])\n\
             (def origin (->Point 1 2))\n\
             (def counter 0)\n\
             (def twice 1)\n\
             (def twice 2)\n\
             (declare helper)\n\
             (defn describe [p]\n\
               (str (apply str (map helper [(:x p) (:y p)])) \" at \" (:x p) \",\" (:y p)))\n\
             (defn helper [n] (str \"<\" (size n) \">\"))\n\
             (defn spelling [] (lazy/loadable app.editor/start))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.shared :as shared]))\n\
             (defn start []\n\
               (set! shared/counter (inc shared/counter))\n\
               (str (shared/describe (update shared/origin :x + 2)) \"; \"\n\
                    (shared/describe shared/origin) \"; \" shared/counter \" \" shared/twice))\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports (:require [app.shared :as shared] [light.lazy :as lazy]))\n\
             (defn start [] (str \"reports \" shared/counter \" \" (lazy/loaded? (shared/spelling))))\n",
        ),
    ];
    let program = analyze(EDGES);
    let (record, _) = chunk_files(&program);
    assert_eq!(
        record,
        printed(
            "app.main.js",
            r"<6><4> at 3,2; <2><4> at 1,2; 1 2\n<6><4> at 3,2; <2><4> at 1,2; 2 2\nreports 2 true\n"
        )
    );
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let plan = plan(&program, &prepared);
    check(&program, &prepared, &plan, OptimizationLevel::Advanced);
    assert_eq!(
        moved(&prepared, &plan),
        [
            "app.main.js: ",
            "app.editor+app.reports.js: app.shared/counter",
            "app.editor.js: app.shared/Point app.shared/origin app.shared/describe app.shared/helper",
            "app.reports.js: ",
        ]
    );
    // The shared chunk owns `counter` and exports its setter, which the
    // editor's `set!` calls.
    assert_eq!(plan.chunks[1].setters.len(), 1);
}

/// At `Advanced` a multimethod only a feature reads moves to the feature's
/// chunk with its dispatch Var where its `defmulti` is inert
/// (light-cljs-300): a keyword, `fn` literal or function Var dispatch and the
/// global hierarchy, which startup gives ancestors before the feature builds
/// the multimethod; `isa?` dispatch finds them as in the single file. One
/// with a `:hierarchy` or a computed dispatch stays pinned in its namespace,
/// startup, and an unread one without methods is removed. The chunks print
/// what the single file prints at every level.
#[test]
fn multimethods_move_unless_their_hierarchy_or_dispatch_is_computed() {
    static MULTI: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [app.shared] [light.lazy :as lazy]))\n\
             (derive :app/square :app/shape)\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn start [] (-> (lazy/load editor) (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/shared.cljs",
            "(ns app.shared)\n\
             (defn kind-of [x] (:kind x))\n\
             (defmulti by-var kind-of)\n\
             (defmulti by-fn (fn [x] (:kind x)) :default :none)\n\
             (defmulti by-isa :kind)\n\
             (def h (derive (make-hierarchy) :app/circle :app/shape))\n\
             (defmulti with-hierarchy :kind :hierarchy #'h)\n\
             (defmulti computed (comp :kind identity))\n\
             (defmulti unread :kind)\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.shared :as shared]))\n\
             (defmethod shared/by-var :a [_] \"VAR\")\n\
             (defmethod shared/by-fn :none [_] \"FN\")\n\
             (defmethod shared/by-isa :app/shape [_] \"ISA\")\n\
             (defmethod shared/with-hierarchy :app/shape [_] \"HIERARCHY\")\n\
             (defmethod shared/computed :a [_] \"COMPUTED\")\n\
             (defn start []\n\
               (str (shared/by-var {:kind :a}) \" \" (shared/by-fn {:kind :b}) \" \"\n\
                    (shared/by-isa {:kind :app/square}) \" \" (shared/with-hierarchy {:kind :app/circle}) \" \"\n\
                    (shared/computed {:kind :a})))\n",
        ),
    ];
    let program = analyze(MULTI);
    let (record, _) = chunk_files(&program);
    assert_eq!(
        record,
        printed("app.main.js", r"VAR FN ISA HIERARCHY COMPUTED\n")
    );
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let plan = plan(&program, &prepared);
    check(&program, &prepared, &plan, OptimizationLevel::Advanced);
    assert_eq!(
        moved(&prepared, &plan),
        [
            "app.main.js: ",
            "app.editor.js: app.shared/kind-of app.shared/by-var app.shared/by-fn app.shared/by-isa",
        ]
    );
    let output = prepared.emit_chunks();
    let startup = output.files[0].source.as_str();
    for name in ["with-hierarchy", "computed"] {
        assert_eq!(files_containing(&output, name), ["app.main.js"], "{name}");
    }
    assert!(!startup.contains("by-"), "{startup}");
    assert!(files_containing(&output, "unread").is_empty());
}

/// A multimethod dispatching on a dynamic core Var stays in its namespace
/// (light-cljs-300): `set-print-fn!` changes `*print-fn*` without replacing
/// it, so a multimethod built later in a feature would dispatch on startup's
/// later value. The chunks print what the single file prints.
#[test]
fn a_multimethod_on_a_dynamic_core_var_stays_pinned() {
    static PRINT_FN: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [app.shared] [light.lazy :as lazy]))\n\
             (set-print-fn! (fn [_] :after))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn start [] (-> (lazy/load editor) (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/shared.cljs",
            "(ns app.shared)\n\
             (set-print-fn! (fn [_] :before))\n\
             (defmulti m *print-fn*)\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.shared :as shared]))\n\
             (defmethod shared/m :before [_] \"BEFORE\")\n\
             (defmethod shared/m :after [_] \"AFTER\")\n\
             (defn start [] (shared/m 1))\n",
        ),
    ];
    let program = analyze(PRINT_FN);
    let (record, _) = chunk_files(&program);
    assert_eq!(record, printed("app.main.js", r"BEFORE\n"));
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let plan = plan(&program, &prepared);
    check(&program, &prepared, &plan, OptimizationLevel::Advanced);
    assert_eq!(
        moved(&prepared, &plan),
        ["app.main.js: ", "app.editor.js: "]
    );
}

/// A multimethod dispatching on a core function the program replaces stays
/// in its namespace (light-cljs-363): built later in a feature, it would
/// dispatch through startup's replacement. The chunks print what the single
/// file prints.
#[test]
fn a_multimethod_on_a_replaced_core_function_stays_pinned() {
    static REPLACED: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [app.shared] [light.lazy :as lazy]))\n\
             (set! cljs.core/identity (fn [_] :after))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn start [] (-> (lazy/load editor) (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/shared.cljs",
            "(ns app.shared)\n(defmulti m identity)\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.shared :as shared]))\n\
             (defmethod shared/m 1 [_] \"ONE\")\n\
             (defmethod shared/m :after [_] \"AFTER\")\n\
             (defn start [] (shared/m 1))\n",
        ),
    ];
    let program = analyze(REPLACED);
    let (record, _) = chunk_files(&program);
    assert_eq!(record, printed("app.main.js", r"ONE\n"));
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let plan = plan(&program, &prepared);
    check(&program, &prepared, &plan, OptimizationLevel::Advanced);
    assert_eq!(
        moved(&prepared, &plan),
        ["app.main.js: ", "app.editor.js: "]
    );
}

/// A definition that reads a core value the program may change stays in its
/// namespace (light-cljs-363): `set-print-fn!` changes `*print-fn*` without
/// replacing it, and `set!` replaces `inc`, so a definition evaluated later in
/// a feature would capture startup's later values, directly or through a
/// `let`. Reading a core function nothing replaces still lets one move, and
/// unread definitions of changeable values are still removed. The chunks
/// print what the single file prints.
#[test]
fn definitions_reading_a_changeable_core_value_stay_pinned() {
    static CHANGEABLE: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [app.shared] [light.lazy :as lazy]))\n\
             (set-print-fn! (fn [_] :after))\n\
             (set! cljs.core/inc (fn [_] :after))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn start [] (-> (lazy/load editor) (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/shared.cljs",
            "(ns app.shared)\n\
             (set-print-fn! (fn [_] :before))\n\
             (def p *print-fn*)\n\
             (def q (let [f *print-fn*] (fn [x] (f x))))\n\
             (def i inc)\n\
             (def d dec)\n\
             (def unread-p *print-fn*)\n\
             (def unread-i inc)\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.shared :as shared]))\n\
             (defn start [] (str (shared/p 1) (shared/q 1) (shared/i 1) (shared/d 1)))\n",
        ),
    ];
    let program = analyze(CHANGEABLE);
    let (record, _) = chunk_files(&program);
    assert_eq!(record, printed("app.main.js", r":before:before20\n"));
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let plan = plan(&program, &prepared);
    check(&program, &prepared, &plan, OptimizationLevel::Advanced);
    assert_eq!(
        moved(&prepared, &plan),
        ["app.main.js: ", "app.editor.js: app.shared/d"]
    );
    let emitted = prepared.program();
    let unread = emitted
        .exprs
        .iter()
        .filter_map(|expr| match &expr.kind {
            ExprKind::Def { global, .. } => Some(emitted.globals[global.0].name.as_str()),
            _ => None,
        })
        .filter(|name| name.starts_with("unread"))
        .collect::<Vec<_>>();
    assert!(unread.is_empty(), "{unread:?}");
}

/// A raw `deftype*` runs its body when it defines the type, so it stays in
/// its namespace's chunk although only a feature constructs the type: the
/// body's line prints before startup's, as in the single file.
#[test]
fn raw_type_bodies_stay_in_their_namespace() {
    static RAW: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [app.shared :as shared] [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (js/console.log \"menu\")\n\
             (defn start [] (-> (lazy/load editor) (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/shared.cljs",
            "(ns app.shared)\n(deftype* T [x] {} (js/console.log \"type\"))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.shared :as shared]))\n\
             (defn start [] (.-x (shared/T. 5)))\n",
        ),
    ];
    let program = analyze(RAW);
    let (record, _) = chunk_files(&program);
    assert_eq!(record, printed("app.main.js", r"type\nmenu\n5\n"));
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let plan = plan(&program, &prepared);
    assert!(!plan.moves_definitions(), "{:?}", moved(&prepared, &plan));
}

/// A definition that only an explicit export keeps is reached by no root:
/// it stays in its namespace, startup's here, and the walks run again from
/// it, so the helper it shares with a feature stays in startup too instead
/// of moving to the feature's chunk, which startup cannot import.
#[test]
fn explicit_exports_root_their_movable_dependencies() {
    static EXPORTS: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [app.shared :as shared] [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn start [] (-> (lazy/load editor) (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/shared.cljs",
            "(ns app.shared)\n\
             (defn helper [x] (str \"<\" x \">\"))\n\
             (defn exported [x] (helper (str x \"!\")))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.shared :as shared]))\n\
             (defn start [] (shared/helper \"editor\"))\n",
        ),
    ];
    let program = analyze(EXPORTS);
    let global = |name: &str| {
        light_cljs::GlobalId(
            program
                .globals
                .iter()
                .position(|global| global.namespace == "app.shared" && global.name == name)
                .unwrap(),
        )
    };
    let mut options = ApplicationOptions::new(OptimizationLevel::Advanced);
    options.exports = vec![global("exported")];
    options.no_inlining = true;
    let prepared = prepare_application(&program, options);
    let plan = plan(&program, &prepared);
    check(&program, &prepared, &plan, OptimizationLevel::Advanced);
    assert_eq!(
        moved(&prepared, &plan),
        ["app.main.js: ", "app.editor.js: "]
    );
    for name in ["helper", "exported"] {
        assert_eq!(plan.global_chunks[global(name).0], STARTUP, "{name}");
    }
    // Without the export, the helper moves to the editor, its one reader.
    let mut options = ApplicationOptions::new(OptimizationLevel::Advanced);
    options.no_inlining = true;
    let alone = prepare_application(&program, options);
    assert_eq!(
        moved(&alone, &plan_of(&program, &alone)),
        ["app.main.js: ", "app.editor.js: app.shared/helper"]
    );
    let output = prepared.emit_chunks();
    let files = output
        .files
        .iter()
        .map(|file| (file.name.as_str(), file.source.as_str()))
        .collect::<Vec<_>>();
    let record = run_modules(&files, "app.main.js").unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(record, printed("app.main.js", r"<editor>\n"));
    check_imports(&output, OptimizationLevel::Advanced);
}

/// The plan of `prepared`, checked.
fn plan_of(program: &Program, prepared: &PreparedApplication) -> ChunkPlan {
    let plan = plan(program, prepared);
    check(program, prepared, &plan, prepared.level());
    plan
}

/// A program that reaches reflection stays namespace granular at
/// `Advanced` (the `reflection` fixture, which [`matrix`] runs at every
/// level): the plan would move app.shared's helper to the editor, which
/// alone reads it, but the editor looks namespaces up, so `emit_chunks`
/// keeps every form in its namespace's chunk.
#[test]
fn a_program_reaching_reflection_keeps_definitions_in_their_namespaces() {
    let program = fixture_program("reflection");
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let plan = plan(&program, &prepared);
    assert_eq!(
        moved(&prepared, &plan),
        ["app.main.js: ", "app.editor.js: app.shared/outline"]
    );
    let namespaces = light_cljs::chunks::namespace_plan(&program, &prepared);
    check(
        &program,
        &prepared,
        &namespaces,
        OptimizationLevel::Advanced,
    );
    assert!(!namespaces.moves_definitions());
    let output = prepared.emit_chunks();
    assert_eq!(
        files(&output),
        [
            "app.main.js: app.shared light.lazy app.main | roots app.main | imports ",
            "app.editor.js: app.editor | roots app.editor | imports app.main.js",
        ]
    );
    assert!(output.files.iter().all(|file| file.definitions.is_empty()));
    assert!(output.files[0].source.contains(" words, first "));
    assert!(!output.files[1].source.contains(" words, first "));
}

/// The entry of a program whose two features, app.editor and app.reports,
/// each require app.text, load them in turn and print what their `start`
/// returns.
const LOADS_BOTH: &str = "(ns app.main (:require [light.lazy :as lazy]))\n\
     (def editor (lazy/loadable app.editor/start))\n\
     (def reports (lazy/loadable app.reports/start))\n\
     (defn start []\n\
       (-> (lazy/load editor)\n\
           (.then (fn [f] (js/console.log (pr-str (f))) (lazy/load reports)))\n\
           (.then (fn [f] (js/console.log (pr-str (f))) nil))))\n";

/// Each file's name with the definitions it holds of namespaces other
/// chunks hold.
fn definitions(output: &ChunkedOutput) -> Vec<String> {
    output
        .files
        .iter()
        .map(|file| format!("{}: {}", file.name, file.definitions.join(" ")))
        .collect()
}

/// A namespace two features share whose definitions each move to the one
/// feature that reads them leaves its chunk nothing to write at `Advanced`:
/// the plan drops the chunk, startup lists the namespace, and each feature
/// holds its definition (light-cljs-299). Since light-cljs-279 the runtime
/// units both features need and startup does not (`str`, `apply`, `map`)
/// are a chunk of that name again, holding no namespace, which each feature
/// imports instead of startup. Below `Advanced` the shared chunk holds the
/// namespace, as before.
#[test]
fn a_shared_namespace_whose_definitions_all_move_is_no_file() {
    let program = analyze(&[
        ("app/main.cljs", LOADS_BOTH),
        (
            "app/text.cljs",
            "(ns app.text)\n\
             (defn words [s] (str \"<\" s \">\"))\n\
             (defn shout [s] (str s \"!\"))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.text :as text]))\n\
             (defn start [] (apply str (map text/words [\"a\" \"b\"])))\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports (:require [app.text :as text]))\n\
             (defn start [] (apply str (map text/shout [\"x\" \"y\"])))\n",
        ),
    ]);
    let (record, outputs) = runs_as_chunks(&program);
    assert_eq!(record, printed("app.main.js", r#"\"<a><b>\"\n\"x!y!\"\n"#));
    for (level, output) in &outputs {
        if level.advanced() {
            assert_eq!(
                files(output),
                [
                    "app.main.js: light.lazy app.main app.text | roots app.main | imports ",
                    "app.editor+app.reports.js:  | roots  | imports app.main.js",
                    "app.editor.js: app.editor | roots app.editor | imports app.editor+app.reports.js",
                    "app.reports.js: app.reports | roots app.reports | imports app.editor+app.reports.js",
                ]
            );
            assert_eq!(
                definitions(output),
                [
                    "app.main.js: ",
                    "app.editor+app.reports.js: ",
                    "app.editor.js: app.text/words",
                    "app.reports.js: app.text/shout",
                ]
            );
        } else {
            assert_eq!(
                files(output),
                [
                    "app.main.js: light.lazy app.main | roots app.main | imports ",
                    "app.editor+app.reports.js: app.text | roots  | imports app.main.js",
                    "app.editor.js: app.editor | roots app.editor | imports app.main.js app.editor+app.reports.js",
                    "app.reports.js: app.reports | roots app.reports | imports app.main.js app.editor+app.reports.js",
                ],
                "{level}"
            );
        }
    }
}

/// An alias of a function, `(def saved wrap)`, is inert at `Advanced`
/// (light-cljs-421), so it may move toward its readers like the function:
/// one feature reaches every arity through the alias with `apply`, the other
/// calls the function directly, and the chunks print what the single file
/// prints at every level.
#[test]
fn a_function_alias_moves_with_the_function_it_reads() {
    let program = analyze(&[
        ("app/main.cljs", LOADS_BOTH),
        (
            "app/text.cljs",
            "(ns app.text)\n\
             (defn wrap ([s] (wrap s \"!\")) ([s t] (str \"<\" s t \">\")) ([s t u] (str s t u)))\n\
             (def saved wrap)\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.text :as text]))\n\
             (defn start [] [(apply text/saved [\"a\" \"b\"]) (apply text/saved [\"a\" \"b\" \"c\"])])\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports (:require [app.text :as text]))\n\
             (defn start [] (text/wrap \"x\"))\n",
        ),
    ]);
    let (record, outputs) = runs_as_chunks(&program);
    assert_eq!(
        record,
        printed("app.main.js", r#"[\"<ab>\" \"abc\"]\n\"<x!>\"\n"#)
    );
    // The alias moves to its one reader; the function, which both read,
    // stays in the shared chunk, which the editor's chunk imports.
    for (level, output) in &outputs {
        if level.advanced() {
            assert_eq!(
                definitions(output),
                [
                    "app.main.js: ",
                    "app.editor+app.reports.js: ",
                    "app.editor.js: app.text/saved",
                    "app.reports.js: ",
                ]
            );
            assert_eq!(
                files(output),
                [
                    "app.main.js: light.lazy app.main | roots app.main | imports ",
                    "app.editor+app.reports.js: app.text | roots  | imports app.main.js",
                    "app.editor.js: app.editor | roots app.editor | imports app.main.js app.editor+app.reports.js",
                    "app.reports.js: app.reports | roots app.reports | imports app.editor+app.reports.js",
                ]
            );
        }
    }
}

/// The plan drops a chunk of no code before the constants are placed, so a
/// keyword both features read, whose roots are the dropped chunk's, gets a
/// chunk of constants alone of that name (light-cljs-278), which holds no
/// namespace: startup lists app.text.
#[test]
fn a_dropped_chunk_s_roots_still_get_their_constants() {
    let program = analyze(&[
        ("app/main.cljs", LOADS_BOTH),
        (
            "app/text.cljs",
            "(ns app.text)\n(defn shout [s] (str s \"!\"))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.text :as text]))\n\
             (defn start [] [(text/shout \"editor\") :both])\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports (:require [app.text :as text]))\n\
             (defn start [] [(text/shout \"reports\") :both])\n",
        ),
    ]);
    let (record, outputs) = runs_as_chunks(&program);
    assert_eq!(
        record,
        printed(
            "app.main.js",
            r#"[\"editor!\" :both]\n[\"reports!\" :both]\n"#
        )
    );
    let (_, output) = outputs.iter().find(|(level, _)| level.advanced()).unwrap();
    assert_eq!(
        files(output),
        [
            "app.main.js: light.lazy app.main app.text | roots app.main | imports ",
            "app.editor+app.reports.js:  | roots  | imports app.main.js",
            "app.editor.js: app.editor | roots app.editor | imports app.editor+app.reports.js",
            "app.reports.js: app.reports | roots app.reports | imports app.editor+app.reports.js",
        ]
    );
    assert_eq!(
        files_containing(output, "\"both\""),
        ["app.editor+app.reports.js"]
    );
}

/// The importers of a dropped chunk import its imports instead: app.text,
/// which the editor and the reports require, requires app.base, which the
/// settings require too and which prints when it loads. At `Advanced`
/// app.text's `shout` is inlined, so its chunk is dropped, and the editor
/// imports app.base's chunk itself, which therefore prints before the
/// editor's code runs, as in the single file.
#[test]
fn a_dropped_chunk_s_importers_import_its_imports() {
    let program = analyze(&[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (def reports (lazy/loadable app.reports/start))\n\
             (def settings (lazy/loadable app.settings/start))\n\
             (defn start []\n\
               (-> (lazy/load editor)\n\
                   (.then (fn [f] (js/console.log (f)) (lazy/load reports)))\n\
                   (.then (fn [f] (js/console.log (f)) (lazy/load settings)))\n\
                   (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/base.cljs",
            "(ns app.base)\n(js/console.log \"base\")\n(defn tag [s] (str \"#\" s))\n",
        ),
        (
            "app/text.cljs",
            "(ns app.text (:require [app.base]))\n(defn shout [s] (str s \"!\"))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.text :as text]))\n\
             (defn start [] (text/shout \"editor\"))\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports (:require [app.text :as text]))\n\
             (defn start [] (text/shout \"reports\"))\n",
        ),
        (
            "app/settings.cljs",
            "(ns app.settings (:require [app.base :as base]))\n\
             (defn start [] (base/tag \"settings\"))\n",
        ),
    ]);
    let (record, outputs) = runs_as_chunks(&program);
    assert_eq!(
        record,
        printed("app.main.js", r"base\neditor!\nreports!\n#settings\n")
    );
    for (level, output) in &outputs {
        let names = output
            .files
            .iter()
            .map(|file| file.name.as_str())
            .collect::<Vec<_>>();
        let shared = "app.editor+app.reports+app.settings.js";
        if level.advanced() {
            assert_eq!(
                names,
                [
                    "app.main.js",
                    shared,
                    "app.editor.js",
                    "app.reports.js",
                    "app.settings.js"
                ]
            );
            assert_eq!(
                output.files[0].namespaces,
                ["light.lazy", "app.main", "app.text"]
            );
            for feature in &output.files[2..] {
                assert!(feature.imports.iter().any(|import| import == shared));
            }
        } else {
            assert!(names.contains(&"app.editor+app.reports.js"), "{level}");
        }
    }
}

/// A chunk whose items write no code is kept when it owns a global other
/// chunks read or assign: app.state only declares `x`, which the editor
/// assigns through the chunk's setter and the reports read, so the shared
/// chunk declares and exports the binding at every level.
#[test]
fn a_silent_chunk_owning_a_global_other_chunks_read_is_kept() {
    let program = analyze(&[
        ("app/main.cljs", LOADS_BOTH),
        ("app/state.cljs", "(ns app.state)\n(declare x)\n"),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.state :as state]))\n\
             (defn start [] (set! state/x \"edited\") (str \"editor \" state/x))\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports (:require [app.state :as state]))\n\
             (defn start [] (str \"reports \" state/x))\n",
        ),
    ]);
    let (record, outputs) = runs_as_chunks(&program);
    assert_eq!(
        record,
        printed("app.main.js", r#"\"editor edited\"\n\"reports edited\"\n"#)
    );
    for (level, output) in &outputs {
        // At `Advanced` the shared chunk also holds the runtime both
        // features call and startup does not (`str`, light-cljs-279), which
        // reads startup's, and the features read nothing else of startup.
        let features = if level.advanced() {
            "imports app.editor+app.reports.js"
        } else {
            "imports app.main.js app.editor+app.reports.js"
        };
        assert_eq!(
            files(output),
            [
                "app.main.js: light.lazy app.main | roots app.main | imports ".to_owned(),
                "app.editor+app.reports.js: app.state | roots  | imports app.main.js".to_owned(),
                format!("app.editor.js: app.editor | roots app.editor | {features}"),
                format!("app.reports.js: app.reports | roots app.reports | {features}"),
            ],
            "{level}"
        );
        let shared = exported_names(&output.files[1].source);
        let editor = imported_names(&output.files[2].source);
        let reports = imported_names(&output.files[3].source);
        let from_shared = |imports: &[(String, Vec<String>)]| {
            imports
                .iter()
                .find(|(from, _)| from == "app.editor+app.reports.js")
                .map(|(_, names)| names.clone())
                .unwrap_or_default()
        };
        // The shared chunk exports the binding and its setter; the editor
        // imports both, the reports the binding; at `Advanced` both also
        // import the runtime they call.
        let runtime = if level.advanced() {
            from_shared(&reports).len() - 1
        } else {
            0
        };
        assert_eq!(
            shared.len(),
            2 + runtime,
            "{level}: {}",
            output.files[1].source
        );
        assert_eq!(from_shared(&editor).len(), 2 + runtime, "{level}");
        assert_eq!(from_shared(&reports).len(), 1 + runtime, "{level}");
        let prepared = prepare_application(&program, ApplicationOptions::new(*level));
        let plan = plan_of(&program, &prepared);
        assert!(!plan.drops_chunks(), "{level}");
        assert_eq!(plan.chunks[1].setters.len(), 1, "{level}");
    }
}

/// A chunk the plan drops at `Advanced` stays when the program reaches
/// reflection: its namespaces' forms write the switches of `*ns*` there,
/// so `emit_chunks` writes the namespace plan, in which the shared chunk
/// holds app.text although `shout` is inlined into both features.
#[test]
fn a_program_reaching_reflection_keeps_a_chunk_of_no_code() {
    let program = analyze(&[
        ("app/main.cljs", LOADS_BOTH),
        (
            "app/text.cljs",
            "(ns app.text)\n(defn shout [s] (str s \"!\"))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.text :as text]))\n\
             (defn start [] [(text/shout \"editor\") (ns-name (find-ns 'app.text))])\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports (:require [app.text :as text]))\n\
             (defn start [] (text/shout \"reports\"))\n",
        ),
    ]);
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    assert!(plan_of(&program, &prepared).drops_chunks());
    let (record, outputs) = runs_as_chunks(&program);
    assert_eq!(
        record,
        printed("app.main.js", r#"[\"editor!\" app.text]\n\"reports!\"\n"#)
    );
    for (level, output) in &outputs {
        assert_eq!(
            files(output)[1],
            "app.editor+app.reports.js: app.text | roots  | imports app.main.js",
            "{level}"
        );
    }
}

/// `args` with `--no-cache` after `compile`/`release` when they compile
/// namespaces and name no cache, so the default cache directory
/// (`.light-cljs/cache` under the current directory) carries nothing from one
/// test to the next.
fn uncached<'a>(args: &[&'a str]) -> Vec<&'a str> {
    let mut args = args.to_vec();
    let named = args
        .iter()
        .any(|arg| *arg == "--cache-dir" || *arg == "--no-cache");
    if args.contains(&"--entry")
        && !named
        && let Some(at) = args
            .iter()
            .position(|arg| *arg == "compile" || *arg == "release")
    {
        args.insert(at + 1, "--no-cache");
    }
    args
}

/// The CLI's output for `args`: whether it succeeded, its stdout and stderr.
fn cli(args: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(uncached(args))
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// The names of the files in `dir`, sorted.
fn listing(dir: &Path) -> Vec<String> {
    let mut names = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    names.sort();
    names
}

/// `--out-dir` writes the chunk files of examples/features and chunks.json
/// into a directory it creates, at every level: the files the manifest
/// names, which hold what the library returns, and which print in Node what
/// the single `--esm` file prints. Files the manifest does not name stay.
#[test]
fn out_dir_writes_the_features_example_chunks_and_manifest_at_every_level() {
    let dir = TempDir::new("chunks-out-dir");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/features");
    let program = analyze_module(
        &start_module(),
        &[PathBuf::from(root)],
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    for level in OptimizationLevel::ALL {
        // A directory below one that does not exist either.
        let out = dir.join(level.name()).join("out");
        if level == OptimizationLevel::Advanced {
            // A file of an earlier build is overwritten; another stays.
            fs::create_dir_all(&out).unwrap();
            fs::write(out.join("app.editor.js"), "stale").unwrap();
            fs::write(out.join("notes.txt"), "kept").unwrap();
        }
        let args = [
            "release",
            "--optimize",
            level.name(),
            "--no-elide-asserts",
            "--load-tests",
            "--export",
            "default=app.main/start",
            "--source-paths",
            root,
            "--out-dir",
            out.to_str().unwrap(),
        ];
        assert_eq!(cli(&args), (true, String::new(), String::new()), "{level}");
        let mut expected = vec![
            "app.editor.js",
            "app.main.js",
            "app.reports.js",
            "chunks.json",
        ];
        if level == OptimizationLevel::Advanced {
            expected.insert(0, "app.editor+app.reports.js");
            expected.push("notes.txt");
            assert_eq!(fs::read_to_string(out.join("notes.txt")).unwrap(), "kept");
        }
        assert_eq!(listing(&out), expected, "{level}");
        let output = prepare_application(&program, ApplicationOptions::new(level)).emit_chunks();
        for file in &output.files {
            assert_eq!(
                fs::read_to_string(out.join(&file.name)).unwrap(),
                file.source,
                "{level}: {}",
                file.name
            );
        }
        let manifest = fs::read_to_string(out.join("chunks.json")).unwrap();
        assert_eq!(manifest, output.manifest(), "{level}");
        // At `Advanced` the definitions of app.shared that only the
        // features read move toward them (docs/code-splitting.md, Phase 3).
        let expected = if level == OptimizationLevel::Advanced {
            r#"{
  "startup": "app.main.js",
  "chunks": [
    {"name": "app.main", "file": "app.main.js", "imports": [], "namespaces": ["app.shared", "light.lazy", "app.main"], "definitions": [], "roots": ["app.main"], "loadables": []},
    {"name": "app.editor+app.reports", "file": "app.editor+app.reports.js", "imports": ["app.main.js"], "namespaces": [], "definitions": ["app.shared/documents"], "roots": [], "loadables": []},
    {"name": "app.editor", "file": "app.editor.js", "imports": ["app.main.js", "app.editor+app.reports.js"], "namespaces": ["app.editor"], "definitions": ["app.shared/index-by"], "roots": ["app.editor"], "loadables": [{"namespace": "app.main", "target": "app.editor/start"}]},
    {"name": "app.reports", "file": "app.reports.js", "imports": ["app.main.js", "app.editor+app.reports.js"], "namespaces": ["clojure.string", "app.reports"], "definitions": [], "roots": ["app.reports"], "loadables": [{"namespace": "app.main", "target": "app.reports/start"}]}
  ]
}
"#
        } else {
            r#"{
  "startup": "app.main.js",
  "chunks": [
    {"name": "app.main", "file": "app.main.js", "imports": [], "namespaces": ["app.shared", "light.lazy", "app.main"], "definitions": [], "roots": ["app.main"], "loadables": []},
    {"name": "app.editor", "file": "app.editor.js", "imports": ["app.main.js"], "namespaces": ["app.editor"], "definitions": [], "roots": ["app.editor"], "loadables": [{"namespace": "app.main", "target": "app.editor/start"}]},
    {"name": "app.reports", "file": "app.reports.js", "imports": ["app.main.js"], "namespaces": ["clojure.string", "app.reports"], "definitions": [], "roots": ["app.reports"], "loadables": [{"namespace": "app.main", "target": "app.reports/start"}]}
  ]
}
"#
        };
        assert_eq!(unsized_manifest(&output), expected, "{level}");
        // `node tests/support/chunked_execution.mjs OUT app.main.js` prints
        // the single file's lines.
        let single = crate::features_example::compile_features(level, true);
        let oracle = run_modules(&[("app.main.js", &single)], "app.main.js")
            .unwrap_or_else(|error| panic!("{level}: {error}"));
        let record =
            run_directory(&out, "app.main.js").unwrap_or_else(|error| panic!("{level}: {error}"));
        assert_eq!(record, oracle, "{level}");
        assert_eq!(record, crate::features_example::FEATURES_RECORD, "{level}");
    }
}

/// `--out-dir` on a program without loadables writes one file, the `--esm`
/// output, and its manifest, at every level; `--esm` may be given too, and
/// `--size-report` prints the single file's report.
#[test]
fn out_dir_of_a_program_without_loadables_is_its_esm_file() {
    let dir = TempDir::new("chunks-out-dir-one");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/namespaces");
    for level in OptimizationLevel::ALL {
        let out = dir.join(level.name());
        let out = out.to_str().unwrap();
        let base = [
            "release",
            "--optimize",
            level.name(),
            "--no-elide-asserts",
            "--load-tests",
            "--size-report",
            "--entry",
            "demo.main",
            "--source-paths",
            root,
        ];
        let (success, esm, report) = cli(&[&base[..], &["--esm"]].concat());
        assert!(
            success && !esm.is_empty() && !report.is_empty(),
            "{level}: {report}"
        );
        for extra in [&["--out-dir", out][..], &["--esm", "--out-dir", out]] {
            assert_eq!(
                cli(&[&base[..], extra].concat()),
                (true, String::new(), report.clone()),
                "{level}: {extra:?}"
            );
            assert_eq!(listing(Path::new(out)), ["chunks.json", "demo.main.js"]);
            assert_eq!(
                fs::read_to_string(Path::new(out).join("demo.main.js")).unwrap(),
                esm,
                "{level}"
            );
            assert_eq!(
                fs::read_to_string(Path::new(out).join("chunks.json")).unwrap(),
                format!(
                    r#"{{
  "startup": "demo.main.js",
  "chunks": [
    {{"name": "demo.main", "file": "demo.main.js", "imports": [], "namespaces": ["demo.math", "demo.main"], "definitions": [], "roots": ["demo.main"], "loadables": [], "bytes": {}}}
  ]
}}
"#,
                    esm.len()
                ),
                "{level}"
            );
        }
    }
}

/// `--out-dir` writes several files without source maps, and comes after
/// `--entry`; the refused flags leave no directory behind.
#[test]
fn out_dir_refuses_the_source_map_flags() {
    let dir = TempDir::new("chunks-out-dir-flags");
    let out = dir.join("out");
    let out = out.to_str().unwrap();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/features");
    let map = dir.join("app.js.map");
    for flags in [
        &["--source-map", map.to_str().unwrap()][..],
        &["--source-map-inline"],
        &["--source-map-include-sources"],
    ] {
        let args = [
            &["release"][..],
            flags,
            &[
                "--entry",
                "app.main",
                "--source-paths",
                root,
                "--out-dir",
                out,
            ],
        ]
        .concat();
        let (success, stdout, stderr) = cli(&args);
        assert!(
            !success
                && stdout.is_empty()
                && stderr.contains(
                    "--out-dir writes one ES module per chunk without source maps; it excludes --source-map, --source-map-inline and --source-map-include-sources"
                ),
            "{flags:?}: {stderr}"
        );
    }
    let (success, _, stderr) = cli(&["debug", "compile", "-e", "1", "--out-dir", out]);
    assert!(
        !success && stderr.contains("--out-dir is a namespace build flag; use compile --entry"),
        "{stderr}"
    );
    assert_eq!(listing(&dir), Vec::<String>::new());
}

// ---------------------------------------------------------------------------
// Runtime slices per chunk (light-cljs-279): at `Advanced` each chunk embeds
// the runtime units of its signature, a function of the bindings it takes
// from the chunks before it.

/// The `Advanced` build of `program`, with each chunk's file and the names
/// of the runtime units it embeds.
fn chunk_units(program: &Program) -> (PreparedApplication, Vec<(String, Vec<&'static str>)>) {
    let prepared = prepare_application(
        program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let (output, report) = prepared.emit_chunks_reported();
    let report = report.expect("an `Advanced` build of several chunks reports its runtime");
    let chunks = report
        .chunks
        .iter()
        .map(|chunk| {
            let units = chunk.units.iter().map(|unit| unit.name).collect();
            (chunk.file.clone(), units)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        chunks.iter().map(|(file, _)| file).collect::<Vec<_>>(),
        output
            .files
            .iter()
            .map(|file| &file.name)
            .collect::<Vec<_>>()
    );
    (prepared, chunks)
}

/// The chunks embedding unit `name`.
fn holding<'a>(chunks: &'a [(String, Vec<&'static str>)], name: &str) -> Vec<&'a str> {
    chunks
        .iter()
        .filter(|(_, units)| units.contains(&name))
        .map(|(file, _)| file.as_str())
        .collect()
}

/// Startup keeps `lookup` and the sets' branch for its own small map and
/// set, and only a feature builds hash tries: the tries' hooks
/// (`get.trie`, `get.members`, `copyEntries.trie`, light-cljs-302) go to
/// the feature's chunk, which installs them when it loads, and the
/// feature's lookups, updates and missing keys through `lookup` then print
/// what the single file prints at every level.
#[test]
fn trie_hooks_work_after_loading_the_builder() {
    let program = analyze(&[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def menu {:title \"menu\"})\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (defn start []\n\
               (js/console.log (menu :title) (menu :none \"dflt\") (.has #{:a} :a))\n\
               (-> (lazy/load editor)\n\
                   (.then (fn [f] (js/console.log (pr-str (f))) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n\
             (defn start []\n\
               (let [m (zipmap (range 20) (range 100 120))\n\
                     s (set (range 20))\n\
                     m2 (assoc m 5 :five 30 :thirty)\n\
                     s2 (conj s 99)\n\
                     s3 (disj s 7)]\n\
                 [(m 3) (m 99 :none) (m2 5) (m2 30) (m 5) (m 30 :gone)\n\
                  (s 7) (s 99) (s2 99) (s3 7) (.has s 19) (.has s 20)\n\
                  (count m) (count m2) (count s) (count s2) (count s3)]))\n",
        ),
    ]);
    let (record, _) = runs_as_chunks(&program);
    assert_eq!(
        record,
        printed(
            "app.main.js",
            r#"menu dflt true\n[103 :none :five :thirty 105 :gone 7 nil 99 nil true false 20 21 20 21 19]\n"#
        )
    );
    let (_, chunks) = chunk_units(&program);
    for name in ["lookup", "lookup.sets"] {
        assert_eq!(holding(&chunks, name), ["app.main.js"], "{name}");
    }
    for name in ["get.trie", "get.members", "copyEntries.trie", "trieEntry"] {
        assert_eq!(holding(&chunks, name), ["app.editor.js"], "{name}");
    }
}

/// examples/features at `Advanced`: every unit of the single file's slice is
/// in exactly one chunk; the sorted collections are the editor's, the set
/// operations the reports' (the sets `app.shared/documents` holds are built
/// in the shared chunk with it), and startup holds what the application
/// without its features keeps, the loadables' `Loadable`, and the wrappers
/// of `lookup`, `get` and structural equality with what they need: they
/// assign the binding, which the menu's keywords reach, so they share its
/// chunk (`RuntimeManifest::sharers`). The hash tries' branches of `lookup`
/// are hooks the features' hash maps and sets install (`get.trie`,
/// `get.members`, light-cljs-302), which go with them.
#[test]
fn the_features_runtime_splits_by_signature() {
    let program = fixture_program("features");
    let (prepared, chunks) = chunk_units(&program);
    let mut placed = chunks
        .iter()
        .flat_map(|(_, units)| units.iter().copied())
        .collect::<Vec<_>>();
    placed.sort_unstable();
    let single = prepared
        .retention()
        .units
        .iter()
        .map(|unit| unit.name)
        .collect::<Vec<_>>();
    // Each unit once. Unreachable clojure.string bodies no longer make str
    // escape through their raw-text holes, so the single-file slice also
    // omits its unused variadic entry.
    let missing = single
        .iter()
        .filter(|unit| !placed.contains(unit))
        .copied()
        .collect::<Vec<_>>();
    let mut once = placed.clone();
    once.dedup();
    assert_eq!(once, placed, "a unit in several chunks");
    assert_eq!(placed.len(), single.len() - missing.len());
    assert!(placed.iter().all(|unit| single.contains(unit)));
    assert!(missing.is_empty(), "{missing:?}");
    for name in [
        "treeMapConstructor",
        "treeSetConstructor",
        "buildSortedMap",
        "sortedMap",
        "buildSortedSet",
        "sortedSet",
        "juxt",
        "enableConsolePrint",
        "println",
        "zipmap",
    ] {
        assert_eq!(holding(&chunks, name), ["app.editor.js"], "{name}");
    }
    for name in [
        "set",
        "isSet",
        "sort",
        "filterSeq",
        "filterSeq.chunked",
        "mapv",
        "comp",
        "add",
        "add.variadic",
    ] {
        assert_eq!(holding(&chunks, name), ["app.reports.js"], "{name}");
    }
    assert!(holding(&chunks, "filter").is_empty(), "filter");
    for name in [
        "arraySetFromArray",
        "PersistentHashSetValue",
        "arrayMapFromArray",
        "vectorFromArray",
        "seq",
        "into",
        "reduce",
    ] {
        assert_eq!(
            holding(&chunks, name),
            ["app.editor+app.reports.js"],
            "{name}"
        );
    }

    // The application without its features: its loadables are `nil`.
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/features/app");
    let main = fs::read_to_string(example.join("main.cljs"))
        .unwrap()
        .replace("(lazy/loadable app.editor/start)", "nil")
        .replace("(lazy/loadable app.reports/start)", "nil");
    let shared = fs::read_to_string(example.join("shared.cljs")).unwrap();
    let lower = analyze(&[("app/main.cljs", &main), ("app/shared.cljs", &shared)]);
    let lower = prepare_application(&lower, ApplicationOptions::new(OptimizationLevel::Advanced))
        .retention();
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    // The wrappers of structural equality (light-cljs-247; of `lookup` too,
    // which `get` no longer reaches since light-cljs-1066),
    // which assign the binding startup declares, `get`'s slot-first wrapper
    // (light-cljs-1009, none since light-cljs-1066, where `get` is one),
    // and `=`'s slot-first wrapper (light-cljs-1014, none since
    // light-cljs-1074, where `=` is one).
    let wrappers =
        [("structuralEqualPair", "structuralEqualPair.symbols")].map(|(binding, name)| {
            let wrapper = manifest.unit_named(name).unwrap();
            assert!(
                manifest
                    .sharers(manifest.unit_of(binding).unwrap())
                    .contains(&wrapper)
            );
            wrapper
        });
    assert!(
        manifest
            .sharers(manifest.unit_of("derefProtocol").unwrap())
            .is_empty()
    );
    for name in ["get.trie", "get.members", "trieEntry"] {
        assert_eq!(
            holding(&chunks, name),
            ["app.editor+app.reports.js"],
            "{name}"
        );
    }
    let mut expected = lower.units.iter().map(|unit| unit.name).collect::<Vec<_>>();
    expected.push("Loadable");
    for (unit, reached) in manifest.reachable(wrappers).into_iter().enumerate() {
        let name = manifest.units[unit].name;
        if reached && single.contains(&name) && !expected.contains(&name) {
            expected.push(name);
        }
    }
    expected.sort_unstable();
    let mut startup = chunks[0].1.clone();
    startup.sort_unstable();
    assert_eq!(startup, expected);
}

/// The entry of [`LOADS_BOTH`] that also logs a `str` call when it loads.
/// Its operands are two calls, so that `Advanced` keeps the call of `str`
/// rather than joining their texts (light-cljs-1023).
fn loads_both_calling_str() -> String {
    format!("{LOADS_BOTH}\n(js/console.log (str (js/String \"n\") (js/parseInt \"1\")))\n")
}

/// A core operation one feature uses as a value (`apply str`) and startup only
/// calls: `str` is startup's, and its variadic arity (`str.variadic`, an
/// `install:` unit) is the feature's, installed when the feature loads. The
/// other feature applies `vector`, which startup does not use at all.
#[test]
fn an_install_one_feature_needs_runs_when_it_loads() {
    let main = loads_both_calling_str();
    let program = analyze(&[
        ("app/main.cljs", &main),
        (
            "app/editor.cljs",
            "(ns app.editor)\n(defn start [] (apply str [\"a\" (js/parseInt \"2\")]))\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports)\n(defn start [] (apply vector [1 (js/parseInt \"2\")]))\n",
        ),
    ]);
    let (record, _) = runs_as_chunks(&program);
    assert_eq!(record, printed("app.main.js", r#"n1\n\"a2\"\n[1 2]\n"#));
    let (_, chunks) = chunk_units(&program);
    assert_eq!(holding(&chunks, "str"), ["app.main.js"]);
    assert_eq!(holding(&chunks, "str.variadic"), ["app.editor.js"]);
    assert_eq!(holding(&chunks, "vector.variadic"), ["app.reports.js"]);
}

/// The program of [`an_install_one_feature_needs_runs_when_it_loads`] with
/// `--pseudo-names`: the readable factories
/// (`RuntimeManifest::chunk_factory_text`) take startup's runtime bindings
/// as parameters, install `str`'s variadic arity when the editor loads, and
/// print what the single file prints.
#[test]
fn readable_runtime_factories_match_the_single_file() {
    let main = loads_both_calling_str();
    let program = analyze(&[
        ("app/main.cljs", &main),
        (
            "app/editor.cljs",
            "(ns app.editor)\n(defn start [] (apply str [\"a\" (js/parseInt \"2\")]))\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports)\n(defn start [] (apply vector [1 (js/parseInt \"2\")]))\n",
        ),
    ]);
    let options = ApplicationOptions {
        pseudo_names: true,
        ..ApplicationOptions::new(OptimizationLevel::Advanced)
    };
    let prepared = prepare_application(&program, options);
    let output = prepared.emit_chunks();
    let startup = output.files[0].name.as_str();
    let single = prepared.emit_esm();
    let oracle = run_modules(&[(startup, single.as_str())], startup).unwrap();
    let files = output
        .files
        .iter()
        .map(|file| (file.name.as_str(), file.source.as_str()))
        .collect::<Vec<_>>();
    let listing = shown(&files);
    let record = run_modules(&files, startup).unwrap_or_else(|error| panic!("{error}\n{listing}"));
    assert_eq!(record, oracle, "{listing}");
    assert_eq!(record, printed("app.main.js", r#"n1\n\"a2\"\n[1 2]\n"#));
    check_imports(&output, OptimizationLevel::Advanced);
    let editor = output
        .files
        .iter()
        .find(|file| file.name == "app.editor.js")
        .expect("the editor's chunk");
    let from_startup = imported_names(&editor.source)
        .into_iter()
        .find(|(from, _)| from == "app.main.js")
        .map(|(_, names)| names)
        .unwrap_or_default();
    assert!(
        from_startup.iter().any(|name| name.starts_with("rt$")),
        "{from_startup:?}\n{listing}"
    );
    // `str.variadic`, installed on the parameter bound to startup's `str`.
    assert!(editor.source.contains("variadicCore(str, "), "{listing}");
}

/// Terse output writes each chunk's runtime units at module level
/// (light-cljs-303): no chunk has a factory, startup's `(()=>{"use
/// strict";...})()` or another's `((a,b)=>{...})(c,d)` with its
/// destructuring, a feature imports the runtime bindings its units and code
/// read under the names their chunk declares them by, and examples/features
/// is at least 1,000 raw bytes smaller than the 73,207 its factories wrote,
/// plus the 2,944 that the seq operations' kind tables add (light-cljs-237).
#[test]
fn terse_chunks_write_their_runtime_units_at_module_level() {
    let program = fixture_program("features");
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let output = prepared.emit_chunks();
    let files = output
        .files
        .iter()
        .map(|file| (file.name.as_str(), file.source.as_str()))
        .collect::<Vec<_>>();
    let listing = shown(&files);
    for (name, source) in &files {
        assert!(!source.contains("\"use strict\""), "{name}\n{listing}");
        assert!(!source.contains("]=(("), "{name}\n{listing}");
    }
    check_imports(&output, OptimizationLevel::Advanced);
    let editor = files
        .iter()
        .find(|(name, _)| *name == "app.editor.js")
        .expect("the editor's chunk")
        .1;
    // The sorted collections' units name the shared chunk's bindings.
    let from_shared = imported_names(editor)
        .into_iter()
        .find(|(from, _)| from == "app.editor+app.reports.js")
        .map(|(_, names)| names)
        .unwrap_or_default();
    assert!(
        from_shared
            .iter()
            .any(|name| name == "PersistentArrayMapValue"),
        "{from_shared:?}\n{listing}"
    );
    let total = files.iter().map(|(_, source)| source.len()).sum::<usize>();
    // light-cljs-291 adds `kindedStore` (about 500 bytes) to the startup chunk,
    // and light-cljs-358 the collections' kind branches (about 2.5 KB),
    // light-cljs-373 sets' `get` and the map entries' branches (78,320), and
    // light-cljs-375 the collections' `first`, `rest` and `next` (79,331),
    // and light-cljs-1009 the vectors' keyed slots and the slot-first
    // wrappers (82,959), and light-cljs-1010 the seqs' classes, their keyed
    // slots and the slot-first wrappers of `first`, `rest`, `next` and `seq`
    // (87,823; 88,981 with light-cljs-1025's key, four bytes more on each
    // keyed name, and its registration), and light-cljs-1011 the keyword and
    // symbol classes and each keyword constant's hash (90,263), and
    // light-cljs-1029 the lazy seqs', chunked conses' and chunks' classes and
    // keyed slots and the chunk operations' slot-first reads (94,448), and
    // light-cljs-1026 the vectors', subvectors', map entries' and transient
    // vectors' data as their own keyed fields, each read by its long keyed
    // name (97,648), and light-cljs-1030 the lists', conses', ranges' and
    // the other cells' classes, their keyed slots and getters (104,293), and light-cljs-1028 the protocol masks and markers
    // of the vectors', subvectors', map entries' and transient vectors'
    // prototypes and their keyed slots, and light-cljs-1012 the maps' and map
    // transients' classes and the maps' keyed slots (112,031), and
    // light-cljs-1034 the array maps' flat search and the hash maps' field
    // paths (115,050), and light-cljs-1036 the map transients' own fields and
    // their operations, and the older layers' and the printer's paths of the
    // array and hash maps' fields (117,759), and light-cljs-1013 the sets',
    // set transients', queues', reduced values', atoms', delays', UUIDs' and
    // the other classes' tests and constructors (119,636), and light-cljs-1035
    // the sorted map's red-black tree, its node class and seqs of its stack
    // (about 124,000), and light-cljs-1038 the sorted sets on that tree, the
    // vars', functions with metadata's and string writers' classes (124,627),
    // and light-cljs-1014 the classes' own `-equiv` and `-hash` slots and the
    // slot-first wrappers of `=` and `hash` (128,715),
    // and light-cljs-1016 the call-site entries of the slot-first operations,
    // which advanced output calls (129,749), and light-cljs-1018 the
    // protocol marker value and the identity-hash table one per runtime key
    // on the page (130,400), and light-cljs-1086 the compareKeys,
    // treeMapConjSlot and editableTarget fast paths (131,813), and
    // light-cljs-1108 + light-cljs-1084 transient vector edit tokens and
    // fixed-arity function-value calls across reduce, transducers, core
    // variadics, apply and sort-by (137,421), and light-cljs-1109 flat
    // array-map builders (`makeMap.intoMap`, `mapConj` flat walk, rest-free
    // `merge`, out-of-line `arrayMapPromote`, direct transient-map slots;
    // 140,333), and light-cljs-1110 direct transient-set slots and iterative
    // `hashNodeAssocTransient` (143,916), and light-cljs-1087 direct `List`
    // pop, `ChunkedSeq` next, split `mapReduceSlot`, single-pass
    // `hashNodeRemove`, and non-allocating `updateIn`/`assocIn` (144,888),
    // and light-cljs-1116 direct metadata field propagation in
    // `preserveMeta`/map updates and `equalPairOf` host/primitive fast path
    // (145,479), and light-cljs-1115 fixed-shape `callable2`/`callable`
    // wrappers, 2-fn `comp`, 1-arg `partial`, and fast protocol-miss dispatch
    // (`protocolExternal`, `protocolState$LKEY`, `slotMask`, direct
    // user-protocol single/multi-arity host `extendType`; 146,663), and
    // light-cljs-1117 direct `cljs$lang$applyTo` via 2-arg `fnApplyTo` and
    // `apply`/`applyDirect`/`applyFixed` fast paths for variadics, MultiFn,
    // and seq tails (148,611), and light-cljs-1120 fast `arrayIndex`, unfrozen
    // `vectorChunk` with copy-on-read public seq/chunk array getters, and
    // direct `seq`/`LazySeq` fast paths (150,385), and light-cljs-1122
    // own-field `first`/`rest`/`next` paths for `Cons`, `ChunkedCons`,
    // `LazySeq`, `IndexedSeq`, and `ChunkedSeq` (154,682), and light-cljs-1268
    // guarded vector appends in the shared chunk (157,293 total), and
    // light-cljs-1266 array-map batch assoc and insertions (159,082 total).
    assert!(
        total + 1_000
            <= 73_207
                + 2_944
                + 600
                + 2_500
                + 1_000
                + 1_000
                + 4_000
                + 5_000
                + 2_000
                + 4_000
                + 3_000
                + 6_100
                + 4_000
                + 4_000
                + 3_000
                + 3_000
                + 2_000
                + 4_000
                + 1_000
                + 4_000
                + 1_000
                + 1_000
                + 1_000
                + 2_000
                + 5_000
                + 2_000
                + 4_000
                + 1_000
                + 1_000
                + 2_000
                + 2_000
                + 5_000
                + 1_000
                + 1_789,
        "{total} bytes\n{listing}"
    );
    // Startup's `lazy$` is 242 bytes since light-cljs-353 (687 before).
    let startup = files[0].1;
    let helper = startup
        .find("=(m=>")
        .map(|start| &startup[start..])
        .and_then(|rest| rest.find("([])").map(|end| &rest[..end]))
        .expect("startup's lazy$");
    assert!(helper.len() <= 250, "{helper}");
}

/// A runtime binding that keeps its spelling, `Atom`, would capture at module
/// level the raw text that names a global of that name, as written or with
/// identifier escapes, so a build whose text has such a word, or raw text a
/// `\u` escape, keeps the factories and prints what the single file prints.
#[test]
fn raw_text_naming_a_kept_runtime_spelling_keeps_the_factories() {
    for spelled in ["Atom", r"\\u0041tom", r"\\u{41}tom"] {
        let editor = format!(
            "(ns app.editor)\n\
             (defn start [] (let [a (atom (js/parseInt \"1\"))] (swap! a inc) [@a (js* \"typeof {spelled}\")]))\n"
        );
        let reports = format!("(ns app.reports)\n(defn start [] (js* \"typeof {spelled}\"))\n");
        let program = analyze(&[
            ("app/main.cljs", LOADS_BOTH),
            ("app/editor.cljs", &editor),
            ("app/reports.cljs", &reports),
        ]);
        let (record, outputs) = runs_as_chunks(&program);
        assert_eq!(
            record,
            printed("app.main.js", r#"[2 \"undefined\"]\n\"undefined\"\n"#),
            "{spelled}"
        );
        let (_, advanced) = outputs
            .iter()
            .find(|(level, _)| *level == OptimizationLevel::Advanced)
            .unwrap();
        let editor = advanced
            .files
            .iter()
            .find(|file| file.name == "app.editor.js")
            .expect("the editor's chunk");
        assert!(
            // Escapes keep the hygienic layout, `] = ((`.
            editor.source.replace(' ', "").contains("]=(("),
            "{spelled}: {}",
            editor.source
        );
    }
}

/// Both features apply `str`, which startup only calls: its install is in
/// their shared chunk, which each feature imports, so it has run before the
/// feature's code, whichever feature loads first.
#[test]
fn an_install_both_features_need_is_in_the_chunk_they_share() {
    let main = loads_both_calling_str();
    let program = analyze(&[
        ("app/main.cljs", &main),
        (
            "app/editor.cljs",
            "(ns app.editor)\n(defn start [] (apply str [\"a\" (js/parseInt \"2\")]))\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports)\n(defn start [] (apply str [\"b\" (js/parseInt \"3\")]))\n",
        ),
    ]);
    let (record, _) = runs_as_chunks(&program);
    assert_eq!(record, printed("app.main.js", r#"n1\n\"a2\"\n\"b3\"\n"#));
    let (_, chunks) = chunk_units(&program);
    let shared = "app.editor+app.reports.js";
    assert_eq!(holding(&chunks, "str"), ["app.main.js"]);
    assert_eq!(holding(&chunks, "str.variadic"), [shared]);
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    for feature in &prepared.emit_chunks().files[2..] {
        assert!(
            feature.imports.contains(&shared.to_owned()),
            "{}",
            feature.name
        );
    }
}

/// `str` of a collection prints it through a hook (`str.collections`, an
/// `effect:` unit of every collection constructor, `when: str`). Startup
/// calls `str` on strings only (two calls, which `Advanced` keeps a call of
/// `str`, light-cljs-1023) and logs the features' strings as they are;
/// one feature prints a vector and the other a map. The hook and the printer
/// it needs are both features', in their shared chunk, and run before either
/// feature's code: startup holds neither.
#[test]
fn the_printer_of_collections_goes_with_the_collections() {
    let main = "(ns app.main (:require [light.lazy :as lazy]))\n\
                (def editor (lazy/loadable app.editor/start))\n\
                (def reports (lazy/loadable app.reports/start))\n\
                (defn start []\n\
                  (-> (lazy/load editor)\n\
                      (.then (fn [f] (js/console.log (f)) (lazy/load reports)))\n\
                      (.then (fn [f] (js/console.log (f)) nil))))\n\
                (js/console.log (str (js/String \"n\") (js/parseInt \"1\")))\n";
    let program = analyze(&[
        ("app/main.cljs", main),
        (
            "app/editor.cljs",
            "(ns app.editor)\n(defn start [] (str [1 (js/parseInt \"2\")]))\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports)\n(defn start [] (str {:a (js/parseInt \"3\")}))\n",
        ),
    ]);
    let (record, _) = runs_as_chunks(&program);
    assert_eq!(record, printed("app.main.js", r"n1\n[1 2]\n{:a 3}\n"));
    let (_, chunks) = chunk_units(&program);
    let shared = "app.editor+app.reports.js";
    assert_eq!(holding(&chunks, "str"), ["app.main.js"]);
    for unit in ["str.collections", "printWriterImpl", "printSequential"] {
        assert_eq!(holding(&chunks, unit), [shared], "{unit}");
    }
}

/// One feature builds vectors and keeps them where the other reads them; the
/// other never builds one but walks them. The hook that walks a vector
/// (`makeVector.seq`, an `effect: makeVector when: seq` unit) is then the
/// first feature's, since a value it builds can reach code the other loads,
/// and the walk prints what the single file prints in either order.
#[test]
fn a_hook_for_a_value_another_feature_builds_goes_with_the_builder() {
    let program = analyze(&[
        ("app/main.cljs", LOADS_BOTH),
        ("app/state.cljs", "(ns app.state)\n(def held (atom nil))\n"),
        (
            "app/editor.cljs",
            "(ns app.editor (:require [app.state :as state]))\n\
             (defn start [] (reset! state/held [1 2 (js/Date.now)]) :built)\n",
        ),
        (
            "app/reports.cljs",
            "(ns app.reports (:require [app.state :as state]))\n\
             (defn start [] (first @state/held))\n",
        ),
    ]);
    let (record, _) = runs_as_chunks(&program);
    assert_eq!(record, printed("app.main.js", r":built\n1\n"));
    let (_, chunks) = chunk_units(&program);
    assert_eq!(holding(&chunks, "makeVector"), ["app.editor.js"]);
    assert_eq!(holding(&chunks, "makeVector.seq"), ["app.editor.js"]);
}

/// `--size-report` with `--out-dir` at `Advanced` prints each chunk's units,
/// every unit of the build once, with the root that first demanded it, which
/// may be another chunk's.
#[test]
fn the_size_report_lists_each_chunk_s_units() {
    let dir = TempDir::new("chunks-size-report");
    let out = dir.join("out");
    let root = fixture_root("features");
    let (success, stdout, report) = cli(&[
        "release",
        "--optimize",
        "advanced",
        "--no-elide-asserts",
        "--load-tests",
        "--size-report",
        "--entry",
        "app.main",
        "--source-paths",
        root.to_str().unwrap(),
        "--out-dir",
        out.to_str().unwrap(),
    ]);
    assert!(success && stdout.is_empty(), "{report}");
    let program = fixture_program("features");
    let (_, chunks) = chunk_units(&program);
    let total = chunks.iter().map(|(_, units)| units.len()).sum::<usize>();
    let written = chunks
        .iter()
        .map(|(file, _)| fs::read(out.join(file)).unwrap().len())
        .collect::<Vec<_>>();
    assert!(
        report.starts_with(&format!(
            "advanced: 4 chunks, {} bytes, {total} of ",
            thousands(written.iter().sum())
        )),
        "{report}"
    );
    // Each chunk's summary line starts with the bytes of its file.
    for ((file, units), bytes) in chunks.iter().zip(&written) {
        let summary = format!(
            "{file}: {} bytes, {} units, ",
            thousands(*bytes),
            units.len()
        );
        assert!(
            report.lines().any(|line| line.starts_with(&summary)),
            "{summary}\n{report}"
        );
    }
    // Each chunk's section lists its units; a unit is listed once.
    let mut section = None;
    let mut listed = Vec::new();
    let mut in_units = false;
    for line in report.lines() {
        if let Some((file, _)) = line
            .split_once(": ")
            .filter(|(file, _)| file.ends_with(".js"))
        {
            section = Some(file.to_owned());
            in_units = false;
        } else if line.starts_with("unit ") {
            in_units = true;
        } else if line.is_empty() {
            in_units = false;
        } else if in_units {
            let name = line.split_whitespace().next().unwrap();
            listed.push((section.clone().unwrap(), name.to_owned()));
        }
    }
    let expected = chunks
        .iter()
        .flat_map(|(file, units)| {
            units
                .iter()
                .map(move |unit| (file.clone(), unit.to_string()))
        })
        .collect::<Vec<_>>();
    assert_eq!(listed, expected);
    let mut names = listed.iter().map(|(_, name)| name).collect::<Vec<_>>();
    names.sort_unstable();
    let count = names.len();
    names.dedup();
    assert_eq!(names.len(), count, "a unit listed twice");
    // Each chunk's summary counts the rows of its constant and definition
    // tables (a table of none is left out), and the build's line their sums
    // (from the Sol review).
    let mut tables = vec![(0, 0); chunks.len()];
    let mut table = None;
    let mut chunk = None;
    for line in report.lines() {
        if let Some((file, _)) = line
            .split_once(": ")
            .filter(|(file, _)| file.ends_with(".js"))
        {
            chunk = chunks.iter().position(|(name, _)| name == file);
            table = None;
        } else if line.starts_with("constant ") {
            table = Some(0);
        } else if line.starts_with("definition ") {
            table = Some(1);
        } else if line.is_empty() || !line.starts_with(|c: char| !c.is_whitespace()) {
            table = None;
        } else if let (Some(chunk), Some(table)) = (chunk, table) {
            let counts = &mut tables[chunk];
            if table == 0 {
                counts.0 += 1;
            } else {
                counts.1 += 1;
            }
        }
    }
    for ((file, _), (constants, definitions)) in chunks.iter().zip(&tables) {
        let counts = format!(" runtime bytes, {constants} constants, {definitions} definitions");
        assert!(
            report
                .lines()
                .any(|line| line.starts_with(&format!("{file}: ")) && line.ends_with(&counts)),
            "{file}{counts}\n{report}"
        );
    }
    let constants = tables.iter().map(|counts| counts.0).sum::<usize>();
    let definitions = tables.iter().map(|counts| counts.1).sum::<usize>();
    assert!(constants > 0 && definitions > 0, "{tables:?}\n{report}");
    assert!(
        report
            .lines()
            .next()
            .is_some_and(|line| line.ends_with(&format!(
                " runtime bytes, {constants} constants, {definitions} definitions"
            ))),
        "{report}"
    );
    // `zipmap`, startup's only through the hash tries' hooks, names the
    // editor's root.
    assert!(
        report
            .lines()
            .any(|line| line.starts_with("hash ") && line.contains("app.editor.js, source")),
        "{report}"
    );
}

/// The size report of examples/features at `Advanced` lists each chunk's
/// definitions and constant table entries, each with the root and the
/// expression that first demanded it: for a moved definition the first
/// reference among the reading forms, for one its namespace holds the
/// definition itself, and for an entry the expression whose code first read
/// it (light-cljs-280).
#[test]
fn the_size_report_attributes_each_chunk_s_definitions_and_constants() {
    let program = fixture_program("features");
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let (output, report) = prepared.emit_chunks_reported();
    let report = report.unwrap();
    let file_index = |name: &str| {
        output
            .files
            .iter()
            .position(|file| file.name == name)
            .unwrap()
    };
    let mut listed = Vec::new();
    for (file, chunk) in output.files.iter().zip(&report.chunks) {
        assert_eq!(chunk.bytes, file.source.len());
        // A definition moved out of its namespace's chunk is the manifest's.
        for moved in &file.definitions {
            let definition = chunk
                .definitions
                .iter()
                .find(|definition| &definition.name == moved)
                .unwrap_or_else(|| panic!("{} lists no {moved}", file.name));
            assert!(definition.moved, "{moved}");
        }
        listed.extend(chunk.definitions.iter().map(|definition| &definition.name));
    }
    let count = listed.len();
    listed.sort_unstable();
    listed.dedup();
    assert_eq!(listed.len(), count, "a definition listed twice");
    // The source text a demand names, and the namespace of its source.
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/features/app");
    let demanded = |demand: &light_cljs::runtime_slice::Demand| {
        let light_cljs::runtime_slice::Demand::Expression {
            source_index, span, ..
        } = demand
        else {
            panic!("{demand:?}")
        };
        let namespace = &program.namespaces[*source_index];
        let file = namespace.strip_prefix("app.").unwrap();
        let text = fs::read_to_string(example.join(format!("{file}.cljs"))).unwrap();
        (
            namespace.clone(),
            span.start,
            text[span.clone()].to_owned(),
            text,
        )
    };
    let chunk = |name: &str| &report.chunks[file_index(name)];
    let definition = |chunk: &light_cljs::ChunkRetention, name: &str| {
        chunk
            .definitions
            .iter()
            .find(|definition| definition.name == name)
            .unwrap_or_else(|| panic!("{} lists no {name}", chunk.file))
            .clone()
    };
    // The documents both features read go to their shared chunk, reached
    // first by the editor's root, at its first reference there.
    let documents = definition(chunk("app.editor+app.reports.js"), "app.shared/documents");
    assert!(documents.moved);
    assert_eq!(documents.root, "app.editor");
    assert_eq!(documents.demand.0, file_index("app.editor.js"));
    let (namespace, start, text, source) = demanded(&documents.demand.1);
    assert_eq!(namespace, "app.editor");
    assert_eq!(text, "shared/documents");
    assert_eq!(Some(start), source.find("shared/documents"));
    // The menu's `label` is read first by the menu line.
    let label = definition(chunk("app.main.js"), "app.shared/label");
    assert_eq!((label.root.as_str(), label.demand.0), ("app.main", 0));
    let (namespace, start, text, source) = demanded(&label.demand.1);
    assert_eq!(namespace, "app.main");
    assert_eq!(text, "shared/label");
    assert_eq!(Some(start), source.find("shared/label"));
    // A loadable's Var stays in its namespace, which holds its site: the
    // definition is its own demand.
    let editor = definition(chunk("app.main.js"), "app.main/editor");
    assert!(!editor.moved);
    assert_eq!((editor.root.as_str(), editor.demand.0), ("app.main", 0));
    let (_, start, text, source) = demanded(&editor.demand.1);
    assert_eq!(text, "(def editor (lazy/loadable app.editor/start))");
    assert_eq!(Some(start), source.find(&text));
    // Startup declares only the menu's keywords, read first by the menu
    // line; the documents' keywords and collections are the shared chunk's.
    fn labels(chunk: &light_cljs::ChunkRetention) -> Vec<&str> {
        chunk
            .constants
            .iter()
            .map(|constant| constant.label.as_str())
            .collect()
    }
    let startup = chunk("app.main.js");
    assert_eq!(labels(startup), [":editor", ":reports"]);
    for constant in &startup.constants {
        let Some((root, 0, Some(demand))) = &constant.first else {
            panic!("{constant:?}")
        };
        assert_eq!(root, "app.main");
        let (namespace, start, text, source) = demanded(demand);
        assert_eq!(namespace, "app.main");
        assert_eq!(text, constant.label);
        assert_eq!(Some(start), source.find(&text));
    }
    let shared = chunk("app.editor+app.reports.js");
    for label in [":intro", ":title", "vector of 4", "map of 4"] {
        assert!(labels(shared).contains(&label), "{:?}", labels(shared));
    }
    // `:title`, a key of the documents' maps, which the editor's code also
    // reads, is demanded first by the documents' literal, in their chunk,
    // whose first root is the editor's.
    let title = shared
        .constants
        .iter()
        .find(|constant| constant.label == ":title")
        .unwrap();
    let Some((root, reader, Some(demand))) = &title.first else {
        panic!("{title:?}")
    };
    assert_eq!(
        (root.as_str(), *reader),
        ("app.editor", file_index("app.editor+app.reports.js"))
    );
    let (namespace, start, text, source) = demanded(demand);
    assert_eq!(namespace, "app.shared");
    assert!(text.starts_with("[{:id :intro"), "{text}");
    assert_eq!(Some(start), source.find(&text));
    // The text lists them with their roots.
    let text = report.to_string();
    for (row, root, demand) in [
        (
            "app.shared/documents",
            "app.editor",
            "app.editor.js, source",
        ),
        (":title", "app.editor", "source"),
        ("app.main/editor", "app.main", "its namespace, source"),
    ] {
        assert!(
            text.lines().any(|line| {
                let columns = line.split_whitespace().collect::<Vec<_>>();
                columns.first() == Some(&row)
                    && columns.get(1) == Some(&root)
                    && line.contains(demand)
            }),
            "{row}\n{text}"
        );
    }
}

/// An entry only composites read takes the earliest read of one of them:
/// startup's vector of `:token`, not the feature's, which the emitter
/// declares first in the table (light-cljs-280).
#[test]
fn the_size_report_gives_a_part_the_earliest_read_of_its_composites() {
    let program = analyze(&[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def feature (lazy/loadable app.feature/start))\n\
             (js/console.log [:token])\n\
             (defn start [] (.then (lazy/load feature) (fn [f] (f))))\n",
        ),
        (
            "app/feature.cljs",
            "(ns app.feature)\n(defn start [] (js/console.log [:token 1]))\n",
        ),
    ]);
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.emit_chunks_reported().1.unwrap();
    let token = report
        .chunks
        .iter()
        .flat_map(|chunk| &chunk.constants)
        .find(|constant| constant.label == ":token")
        .unwrap();
    let Some((root, 0, Some(light_cljs::runtime_slice::Demand::Expression { source_index, .. }))) =
        &token.first
    else {
        panic!("{token:?}")
    };
    assert_eq!(root, "app.main");
    assert_eq!(program.namespaces[*source_index], "app.main", "{token:?}");
}

/// One reading form that reaches many moved definitions names each at its
/// own first reference (light-cljs-280).
#[test]
fn the_size_report_names_each_definition_one_form_reads_at_its_reference() {
    // The helpers are passed as values, so none is inlined.
    let helpers = (0..8)
        .map(|n| format!("(defn h{n} [x] (+ x {n}))"))
        .collect::<Vec<_>>()
        .join("\n");
    let reads = (0..8)
        .map(|n| format!("h{n} h{n}"))
        .collect::<Vec<_>>()
        .join(" ");
    let feature =
        format!("(ns app.feature)\n{helpers}\n(defn start [] (js/console.log {reads}))\n");
    let program = analyze(&[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def feature (lazy/loadable app.feature/start))\n\
             (defn start [] (.then (lazy/load feature) (fn [f] (f))))\n",
        ),
        ("app/feature.cljs", &feature),
    ]);
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.emit_chunks_reported().1.unwrap();
    let definitions = report
        .chunks
        .iter()
        .flat_map(|chunk| &chunk.definitions)
        .filter(|definition| definition.name.starts_with("app.feature/h"))
        .collect::<Vec<_>>();
    assert_eq!(definitions.len(), 8, "{definitions:?}");
    for definition in definitions {
        let light_cljs::runtime_slice::Demand::Expression { span, .. } = &definition.demand.1
        else {
            panic!("{definition:?}")
        };
        let name = definition.name.strip_prefix("app.feature/").unwrap();
        assert_eq!(&feature[span.clone()], name, "{definition:?}");
        assert_eq!(
            Some(span.start),
            feature.find(&format!(" {name} {name}")).map(|at| at + 1),
            "{definition:?}"
        );
    }
}

/// A definition of several globals, a protocol and its dispatchers, is named
/// at the earliest reference to any of them in its first reading form, not
/// at that of the global with the lowest id (light-cljs-280, from the Sol
/// review).
#[test]
fn the_size_report_uses_the_earliest_reference_to_a_multi_global_definition() {
    let feature = "(ns app.feature (:require [app.shared :as shared]))\n\
                   (defn start [] (js/console.log shared/b shared/a))\n";
    let program = analyze(&[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (def feature (lazy/loadable app.feature/start))\n\
             (defn start [] (.then (lazy/load feature) (fn [f] (f))))\n",
        ),
        (
            "app/shared.cljs",
            "(ns app.shared)\n(defprotocol P (a [x]) (b [x]))\n",
        ),
        ("app/feature.cljs", feature),
    ]);
    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.emit_chunks_reported().1.unwrap();
    let definition = report
        .chunks
        .iter()
        .flat_map(|chunk| &chunk.definitions)
        .find(|definition| definition.name.starts_with("app.shared/"))
        .unwrap_or_else(|| panic!("{report}"));
    assert!(definition.moved, "{definition:?}");
    let light_cljs::runtime_slice::Demand::Expression {
        source_index, span, ..
    } = &definition.demand.1
    else {
        panic!("{definition:?}")
    };
    assert_eq!(
        program.namespaces[*source_index], "app.feature",
        "{definition:?}"
    );
    assert_eq!(&feature[span.clone()], "shared/b", "{definition:?}");
}

// ---------------------------------------------------------------------------
// The fixture matrix (light-cljs-276): each program of tests/fixtures/chunks
// written by `--out-dir` at every level and checked through its chunks.json.

/// One `#[test]` per fixture, and [`FIXTURES`], their directories.
macro_rules! fixture_matrix {
    ($($test:ident: $fixture:literal),* $(,)?) => {
        const FIXTURES: &[&str] = &[$($fixture),*];
        $(
            #[test]
            fn $test() {
                matrix($fixture);
            }
        )*
    };
}

fixture_matrix! {
    matrix_features_example: "features",
    matrix_definitions_move_toward_their_readers: "definitions",
    matrix_constants_go_to_their_readers: "constants",
    matrix_reflection_keeps_namespaces_whole: "reflection",
    matrix_diamond: "diamond",
    matrix_sub_feature: "sub-feature",
    matrix_target_requiring_its_loader: "requires-loader",
    matrix_shared_top_level_effect: "shared-effect",
    matrix_feature_assigning_startup_vars: "startup-vars",
    matrix_package_only_a_feature_requires: "package",
    matrix_namespace_of_methods: "methods",
}

/// Each directory of tests/fixtures/chunks is a fixture of the matrix.
#[test]
fn the_matrix_runs_every_fixture_directory() {
    let mut fixtures = FIXTURES.to_vec();
    fixtures.sort();
    assert_eq!(listing(&fixture_dir("")), fixtures);
}

/// Fixture `name`'s directory: a program of entry `app.main` (`features`
/// takes examples/features instead); `stdout.txt`, what it prints; and
/// `membership.tsv`, its chunks in manifest order, a row each: the file, its
/// namespaces, its roots, its imports below `Advanced` (`n/a` for a chunk
/// only `Advanced` has) and at `Advanced` (`n/a` for a chunk `Advanced`
/// drops, whose namespaces startup lists there), and the definitions it holds at
/// `Advanced` of namespaces other chunks hold, `-` for none. `packages`, if
/// present, holds the JavaScript packages it imports, which a run finds in
/// `node_modules`.
fn fixture_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/chunks")
        .join(name)
}

fn fixture_root(name: &str) -> PathBuf {
    match name {
        "features" => Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/features"),
        _ => fixture_dir(name),
    }
}

fn fixture_program(name: &str) -> Program {
    analyze_module(
        &start_module(),
        &[fixture_root(name)],
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// Copies fixture `name`'s packages, if it has any, into `dir/node_modules`.
fn install_packages(name: &str, dir: &Path) {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    let packages = fixture_dir(name).join("packages");
    if packages.is_dir() {
        copy(&packages, &dir.join("node_modules"));
    }
}

/// A chunk of `chunks.json`.
pub(super) struct ManifestChunk {
    name: String,
    file: String,
    imports: Vec<String>,
    namespaces: Vec<String>,
    /// The definitions it holds of namespaces another chunk holds.
    definitions: Vec<String>,
    roots: Vec<String>,
    /// Each loadable site's namespace and target.
    loadables: Vec<(String, String)>,
    bytes: usize,
}

/// The startup file and the chunks of `dir/chunks.json`.
pub(super) fn read_manifest(dir: &Path) -> (String, Vec<ManifestChunk>) {
    let manifest = Json::parse(&fs::read_to_string(dir.join("chunks.json")).unwrap());
    let strings = |list: &Json| {
        list.items()
            .iter()
            .map(|item| item.str().to_owned())
            .collect::<Vec<_>>()
    };
    let chunks = manifest
        .get("chunks")
        .items()
        .iter()
        .map(|chunk| ManifestChunk {
            name: chunk.get("name").str().to_owned(),
            file: chunk.get("file").str().to_owned(),
            imports: strings(chunk.get("imports")),
            namespaces: strings(chunk.get("namespaces")),
            definitions: strings(chunk.get("definitions")),
            roots: strings(chunk.get("roots")),
            loadables: chunk
                .get("loadables")
                .items()
                .iter()
                .map(|site| {
                    (
                        site.get("namespace").str().to_owned(),
                        site.get("target").str().to_owned(),
                    )
                })
                .collect(),
            bytes: match chunk.get("bytes") {
                Json::Number(bytes) => *bytes as usize,
                other => panic!("bytes: {other:?}"),
            },
        })
        .collect();
    (manifest.get("startup").str().to_owned(), chunks)
}

/// The chunk files the leading `import` lines of `source` name, in order:
/// `import { a } from "./x.js";` and `import "./x.js";`, readable or terse,
/// but not a package's `import ... from "name";`.
fn static_imports(source: &str) -> Vec<String> {
    source
        .lines()
        .take_while(|line| line.starts_with("import"))
        .filter_map(|line| {
            let specifier = line.trim_end_matches(';').rsplit('"').nth(1)?;
            Some(specifier.strip_prefix("./")?.to_owned())
        })
        .collect()
}

/// Whether chunk `source` is its import lines and a function of no forms,
/// `(()=>{})();`, readable or terse.
fn writes_no_code(source: &str) -> bool {
    let code = source
        .lines()
        .skip_while(|line| line.starts_with("import"))
        .flat_map(|line| line.chars())
        .filter(|c| !c.is_whitespace())
        .collect::<String>();
    code == "(()=>{})();"
}

/// The chunk files `source` imports dynamically, `import("./x.js")`,
/// sorted.
fn dynamic_imports(source: &str) -> Vec<String> {
    let mut files = source
        .split("import(\"./")
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap().to_owned())
        .collect::<Vec<_>>();
    files.sort();
    files.dedup();
    files
}

/// For each pair of chunks, whether the second is the first or one the first
/// imports transitively, after checking that every import names an earlier
/// chunk.
fn reach(chunks: &[ManifestChunk], level: OptimizationLevel) -> Vec<Vec<bool>> {
    let mut reach = vec![vec![false; chunks.len()]; chunks.len()];
    for (i, chunk) in chunks.iter().enumerate() {
        reach[i][i] = true;
        for import in &chunk.imports {
            let j = chunks
                .iter()
                .position(|other| &other.file == import)
                .unwrap_or_else(|| panic!("{level}: {} imports {import}", chunk.file));
            assert!(j < i, "{level}: {} imports {import}", chunk.file);
            let (earlier, rest) = reach.split_at_mut(i);
            for (own, imported) in rest[0].iter_mut().zip(&earlier[j]) {
                *own |= *imported;
            }
        }
    }
    reach
}

/// What `chunks.json` in `out` says against the files: they are the files
/// in `out`, of the sizes it gives; each file's import lines name the chunks
/// it lists, which export every name imported from them, and its dynamic
/// imports are the chunks of the loadables its namespaces hold that it does
/// not reach statically; the namespaces partition the program's, with each
/// root and loadable target in its chunk; and every import edge targets a
/// strictly larger signature, the roots whose chunks reach a chunk. The
/// first chunk is startup, whose first root is `entry`, every chunk holds
/// a namespace, a definition or, at `Advanced`, constants another chunk
/// imports, and every chunk but a root's writes more than import lines and
/// a function of no forms.
pub(super) fn check_manifest(
    out: &Path,
    startup: &str,
    chunks: &[ManifestChunk],
    level: OptimizationLevel,
    entry: &str,
) {
    assert_eq!(startup, chunks[0].file, "{level}");
    assert_eq!(chunks[0].roots[0], entry, "{level}");
    let mut files = chunks
        .iter()
        .map(|chunk| chunk.file.clone())
        .chain(["chunks.json".to_owned()])
        .collect::<Vec<_>>();
    files.sort();
    assert_eq!(listing(out), files, "{level}");
    let reach = reach(chunks, level);
    let index = |file: &str| chunks.iter().position(|chunk| chunk.file == file).unwrap();
    let chunk_of = |namespace: &str| {
        chunks
            .iter()
            .position(|chunk| chunk.namespaces.iter().any(|n| n == namespace))
            .unwrap_or_else(|| panic!("{level}: no chunk holds {namespace}"))
    };
    let sources = chunks
        .iter()
        .map(|chunk| fs::read_to_string(out.join(&chunk.file)).unwrap())
        .collect::<Vec<_>>();
    for (i, chunk) in chunks.iter().enumerate() {
        let source = &sources[i];
        assert_eq!(chunk.file, format!("{}.js", chunk.name), "{level}");
        // No chunk is empty, in the manifest or in its code: one that is no
        // root's is more than `(()=>{})();` and import lines
        // (light-cljs-299 drops such chunks at `Advanced`). A chunk of
        // neither namespace nor definition holds constants
        // (light-cljs-278): only `Advanced` writes a table, and the chunk
        // has no root or loadable and exports a name another chunk imports.
        assert!(
            !chunk.roots.is_empty() || !writes_no_code(source),
            "{level}: {} writes no code:\n{source}",
            chunk.file
        );
        if chunk.namespaces.is_empty() && chunk.definitions.is_empty() {
            // Constants or runtime units (light-cljs-279) another chunk
            // imports; a chunk of `effect:` units alone exports nothing and
            // is imported for its effect.
            let exported = exported_names(source);
            assert!(
                level.advanced()
                    && chunk.roots.is_empty()
                    && chunk.loadables.is_empty()
                    && (sources.iter().any(|other| {
                        imported_names(other).iter().any(|(from, names)| {
                            *from == chunk.file && names.iter().any(|name| exported.contains(name))
                        })
                    }) || exported.is_empty()
                        && chunks
                            .iter()
                            .any(|other| other.imports.contains(&chunk.file))),
                "{level}: {} holds neither a namespace, a definition nor a constant or runtime unit another chunk imports",
                chunk.file
            );
        }
        assert_eq!(source.len(), chunk.bytes, "{level}: {}", chunk.file);
        assert_eq!(
            static_imports(source),
            chunk.imports,
            "{level}: {}",
            chunk.file
        );
        for (from, names) in imported_names(source) {
            let exported = exported_names(&sources[index(&from)]);
            for name in names {
                assert!(
                    exported.contains(&name),
                    "{level}: {} imports {name} from {from}, which exports {exported:?}",
                    chunk.file
                );
            }
        }
        for namespace in &chunk.namespaces {
            assert_eq!(chunk_of(namespace), i, "{level}: {namespace} twice");
        }
        // A definition moves, at `Advanced` only, out of its namespace's
        // chunk into one its namespace's chunk does not import.
        assert!(
            level.advanced() || chunk.definitions.is_empty(),
            "{level}: {}",
            chunk.file
        );
        for definition in &chunk.definitions {
            let (namespace, _) = definition.rsplit_once('/').unwrap();
            let home = chunk_of(namespace);
            assert!(home != i && !reach[home][i], "{level}: {definition}");
        }
        for root in &chunk.roots {
            assert_eq!(chunk_of(root), i, "{level}: root {root}");
        }
        for (_, target) in &chunk.loadables {
            let namespace = target.split('/').next().unwrap();
            assert_eq!(chunk_of(namespace), i, "{level}: target {target}");
        }
        // A loadable is resident, without an import, where its site's chunk
        // reaches its target's chunk, which includes startup's.
        let mut lazy = chunks
            .iter()
            .enumerate()
            .filter(|&(target, other)| {
                target != 0
                    && !reach[i][target]
                    && other
                        .loadables
                        .iter()
                        .any(|(namespace, _)| chunk_of(namespace) == i)
            })
            .map(|(_, other)| other.file.clone())
            .collect::<Vec<_>>();
        lazy.sort();
        assert_eq!(dynamic_imports(source), lazy, "{level}: {}", chunk.file);
    }
    let signature = |chunk: usize| {
        chunks
            .iter()
            .enumerate()
            .filter(|&(other, _)| reach[other][chunk])
            .flat_map(|(_, other)| other.roots.iter().map(String::as_str))
            .collect::<std::collections::BTreeSet<_>>()
    };
    for (i, chunk) in chunks.iter().enumerate() {
        let inner = signature(i);
        assert!(!inner.is_empty(), "{level}: no root reaches {}", chunk.file);
        for import in &chunk.imports {
            let outer = signature(index(import));
            assert!(
                outer.is_superset(&inner) && outer != inner,
                "{level}: {} {inner:?} imports {import} {outer:?}",
                chunk.file
            );
        }
    }
}

/// Each chunk's file, namespaces, roots, imports and moved definitions.
fn membership_rows(chunks: &[ManifestChunk]) -> Vec<String> {
    chunks
        .iter()
        .map(|chunk| {
            format!(
                "{} | {} | roots {} | imports {} | definitions {}",
                chunk.file,
                chunk.namespaces.join(" "),
                chunk.roots.join(" "),
                chunk.imports.join(" "),
                chunk.definitions.join(" ")
            )
        })
        .collect()
}

/// The rows of fixture `name`'s `membership.tsv` at `level`, as
/// [`membership_rows`] writes them. A chunk whose imports below `Advanced`
/// are `n/a` holds only definitions that move at `Advanced`, or only
/// constants, and exists only there; below it no definition moves and no
/// constant table is written. A chunk whose imports at `Advanced` are `n/a`
/// writes no code there and is dropped (light-cljs-299): startup lists its
/// namespaces after its own, so the table lists such chunks in source order.
/// A file can have two rows, one for each side: the `diamond` fixture's
/// shared chunk holds its namespaces below `Advanced`, and at `Advanced`,
/// dropped, is again the chunk of the runtime units both features need
/// (light-cljs-279), holding no namespace.
fn expected_membership(name: &str, level: OptimizationLevel) -> Vec<String> {
    let table = fs::read_to_string(fixture_dir(name).join("membership.tsv")).unwrap();
    let rows = table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let cells = line
                .split('\t')
                .map(|cell| if cell == "-" { "" } else { cell })
                .collect::<Vec<_>>();
            assert_eq!(cells.len(), 6, "{name}: {line}");
            assert!(cells[3] != "n/a" || cells[4] != "n/a", "{name}: {line}");
            cells
        })
        .collect::<Vec<_>>();
    let dropped = rows
        .iter()
        .filter(|cells| level.advanced() && cells[4] == "n/a")
        .flat_map(|cells| cells[1].split_whitespace())
        .collect::<Vec<_>>();
    rows.iter()
        .enumerate()
        .filter_map(|(row, cells)| {
            let column = if level.advanced() { 4 } else { 3 };
            if cells[column] == "n/a" {
                return None;
            }
            let (imports, definitions) = if level.advanced() {
                (cells[4], cells[5])
            } else {
                (cells[3], "")
            };
            let mut namespaces = cells[1].split_whitespace().collect::<Vec<_>>();
            if row == 0 {
                namespaces.extend(&dropped);
            }
            Some(format!(
                "{} | {} | roots {} | imports {imports} | definitions {definitions}",
                cells[0],
                namespaces.join(" "),
                cells[2]
            ))
        })
        .collect()
}

/// Fixture `name` at every level: `--out-dir` writes its chunks and
/// `chunks.json`, which [`check_manifest`] checks against the files and
/// `membership.tsv` describes; run by the Node driver, the chunks print
/// `stdout.txt` and return nil, as the single `--esm` file does; and Node
/// links every chunk, which fails on an import of a missing export. The
/// planner's own invariants (`check`) hold of the program at every level.
fn matrix(name: &str) {
    let expected = fs::read_to_string(fixture_dir(name).join("stdout.txt")).unwrap();
    let root = fixture_root(name);
    let root = root.to_str().unwrap();
    plans(&fixture_program(name));
    crate::cache_contract::check_mixed(&fixture_root(name), "app.main");
    let dir = TempDir::new("chunks-matrix");
    for level in OptimizationLevel::ALL {
        let base = [
            "release",
            "--optimize",
            level.name(),
            "--no-elide-asserts",
            "--load-tests",
            "--export",
            "default=app.main/start",
            "--source-paths",
            root,
        ];
        let (success, single, stderr) = cli(&[&base[..], &["--esm"]].concat());
        assert!(success && stderr.is_empty(), "{name} {level}: {stderr}");
        let oracle_dir = dir.join(level.name()).join("single");
        fs::create_dir_all(&oracle_dir).unwrap();
        fs::write(oracle_dir.join("app.main.js"), single).unwrap();
        install_packages(name, &oracle_dir);
        let oracle = run_directory(&oracle_dir, "app.main.js")
            .unwrap_or_else(|error| panic!("{name} {level}: {error}"));

        let out = dir.join(level.name()).join("chunks");
        let args = [&base[..], &["--out-dir", out.to_str().unwrap()]].concat();
        assert_eq!(
            cli(&args),
            (true, String::new(), String::new()),
            "{name} {level}"
        );
        let (startup, chunks) = read_manifest(&out);
        check_manifest(&out, &startup, &chunks, level, "app.main");
        assert_eq!(
            membership_rows(&chunks),
            expected_membership(name, level),
            "{name} {level}"
        );

        let files = || {
            let files = chunks
                .iter()
                .map(|chunk| {
                    let source = fs::read_to_string(out.join(&chunk.file)).unwrap();
                    (chunk.file.clone(), source)
                })
                .collect::<Vec<_>>();
            shown(&files)
        };
        install_packages(name, &out);
        let record = run_directory(&out, &startup)
            .unwrap_or_else(|error| panic!("{name} {level}: {error}\n{}", files()));
        assert_eq!(record, oracle, "{name} {level}:\n{}", files());
        let record = Json::parse(&record);
        assert_eq!(
            record.get("outcome"),
            &Json::parse(r#"{"status": "returned", "value": null}"#),
            "{name} {level}"
        );
        assert_eq!(record.get("stdout").str(), expected, "{name} {level}");

        let link = chunks
            .iter()
            .map(|chunk| format!("import \"./{}\";\n", chunk.file))
            .collect::<String>();
        fs::write(out.join("link-every-chunk.js"), link).unwrap();
        let linked = run_directory(&out, "link-every-chunk.js")
            .unwrap_or_else(|error| panic!("{name} {level}: {error}"));
        assert!(
            linked.contains(r#""outcome":{"status":"returned""#),
            "{name} {level}: {linked}"
        );
    }
}

/// A feature that clones a record startup made before the feature loaded:
/// the record's methods are built from `recordMethodTable` when its type is
/// defined, so every builder the program reaches runs before startup's
/// record definitions, wherever the operation that needs it is placed
/// (light-cljs-279).
#[test]
fn a_lazy_operation_works_on_a_startup_record() {
    static RECORD: &[(&str, &str)] = &[
        (
            "app/main.cljs",
            "(ns app.main (:require [light.lazy :as lazy]))\n\
             (defrecord Box [item])\n\
             (def editor (lazy/loadable app.editor/start))\n\
             (set! (.-saved js/globalThis) (->Box 7))\n\
             (defn start []\n\
               (-> (lazy/load editor) (.then (fn [f] (js/console.log (f)) nil))))\n",
        ),
        (
            "app/editor.cljs",
            "(ns app.editor)\n\
             (defn start [] (.-item (clone (.-saved js/globalThis))))\n",
        ),
    ];
    let (record, _) = chunk_files(&analyze(RECORD));
    assert_eq!(record, printed("app.main.js", r"7\n"));
}

/// Multi-chunk parallel release emission (`--jobs 4`) preserves chunk
/// placement, canonical constant merging (including lazy cells, hoisted
/// methods, shapes, and cross-chunk readers), reflection fallback, raw `js*`
/// hygiene, and runtime results across every optimization level
/// (light-cljs-1097).
#[test]
fn parallel_chunked_emission_matches_serial_runtime_and_placement() {
    let slots4 = light_cljs::scheduler::Slots::new(4).unwrap();
    let reports = format!(
        "(ns app.reports)\n\
         (def big [{} :big-key])\n\
         (defn start [n]\n\
           (let [g (fn ([] :in-method) ([x] (+ x (count big))))]\n\
             (pr-str [(g) (g n) (nth big n) (peek big) {{:shape-key n}}\n\
                     (count (identity {{:shape-key n :r1 1 :r2 2 :r3 3 :r4 4 :r5 5 :r6 6 :r7 7 :r8 8}}))])))\n",
        (0..1100)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    let large_startup = format!(
        "(ns app.main (:require [light.lazy :as lazy]))\n\
         {}\n\
         (def editor (lazy/loadable app.editor/start))\n\
         (def reports (lazy/loadable app.reports/start))\n\
         (defn start []\n\
           (-> (lazy/load editor)\n\
               (.then (fn [f] (js/console.log (f (+ 1 (count s19)))) (lazy/load reports)))\n\
               (.then (fn [f] (js/console.log (f 2)) nil))))\n",
        (0..20)
            .map(|i| format!("(def s{i} [:startup-k{i} :shared-startup {i}])"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let heavy_chunk_defns = |prefix: &str| -> String {
        (0..36)
            .map(|i| {
                format!(
                    "(defn {prefix}{i} [x]\n\
                       (let [a (js* \"(~{{}} + 1)\" x)\n\
                             b (+ a {i})\n\
                             c (js/JSON.stringify\n\
                                 (array\n\
                                   (let [p (+ a 1) q (+ p 2) r (+ q 3) s (+ r 4)] (+ p q r s))\n\
                                   (let [t (+ b 5) u (+ t 6) w (+ u 7) z (+ w 8)] (+ t u w z))\n\
                                   (+ a b) (+ a 1) (+ b 2) (+ a 3) (+ b 4) (+ a 5) (+ b 6) (+ a 7)\n\
                                   (+ b 8) (+ a 9) (+ b 10) (+ a 11) (+ b 12) (+ a 13) (+ b 14) (+ a 15)))\n\
                             v [:{prefix}k{i} :shared-subdiv (count c) (+ a b)]]\n\
                         (+ (count v) (nth v 2) (nth v 3))))"
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let heavy_chunk_calls = |prefix: &str| -> String {
        (0..36)
            .map(|i| format!("({prefix}{i} {}) ({prefix}{i} {})", i + 1, i + 2))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let subdiv_main = format!(
        "(ns app.main (:require [light.lazy :as lazy]))\n\
         {}\n\
         (def heavy-lazy (lazy/loadable app.heavy/run))\n\
         (defn start []\n\
           (let [startup-sum (+ {})]\n\
             (-> (lazy/load heavy-lazy)\n\
                 (.then (fn [f] (js/console.log (str startup-sum \":\" (f 3))) nil)))))\n",
        heavy_chunk_defns("s"),
        heavy_chunk_calls("s")
    );
    let subdiv_heavy = format!(
        "(ns app.heavy)\n\
         {}\n\
         (defn run [base] (+ base {}))\n",
        heavy_chunk_defns("h"),
        heavy_chunk_calls("h")
    );
    let subdiv_program = analyze(&[
        ("app/main.cljs", &subdiv_main),
        ("app/heavy.cljs", &subdiv_heavy),
    ]);
    assert!(
        subdiv_program.exprs.len() > 6000,
        "expected subdivided startup+lazy program to exceed both 2048-expr thresholds, got {} exprs",
        subdiv_program.exprs.len()
    );
    let programs = [
        ("constants", fixture_program("constants")),
        (
            "methods-shapes-lazy",
            analyze(&[
                ("app/main.cljs", &large_startup),
                (
                    "app/editor.cljs",
                    "(ns app.editor)\n\
                     (defn start [n]\n\
                       (let [f (fn ([] :in-method) ([x] [x :in-method :editor-method :shared-startup]))]\n\
                         (pr-str [(f) (f n) {:shape-key n :other-key (inc n)}])))\n",
                ),
                ("app/reports.cljs", &reports),
            ]),
        ),
        ("subdivided-startup-and-lazy", subdiv_program),
        (
            "reflection-and-raw-js",
            analyze(&[
                (
                    "app/main.cljs",
                    "(ns app.main (:require [light.lazy :as lazy]))\n\
                     (def editor (lazy/loadable app.editor/start))\n\
                     (defn start []\n\
                       (-> (lazy/load editor)\n\
                           (.then (fn [f] (js/console.log (str *ns* \":\" (f))) nil))))\n",
                ),
                (
                    "app/editor.cljs",
                    "(ns app.editor)\n\
                     (defn start [] (let [x 41] (js* \"~{} = ~{} + 1\" x x) (str *ns* \"=\" x)))\n",
                ),
            ]),
        ),
    ];

    for (label, program) in &programs {
        for level in OptimizationLevel::ALL {
            for pseudo_names in [false, true] {
                if !level.advanced() && pseudo_names {
                    continue;
                }
                let mut opts = ApplicationOptions::new(level);
                opts.pseudo_names = pseudo_names;
                let prepared = prepare_application(program, opts);
                let serial = prepared.emit_chunks();
                let parallel = prepared.emit_chunks_with_slots(slots4);
                let parallel2 = prepared.emit_chunks_with_slots(slots4);

                // Each file has identical bytes across slot counts and repeated runs.
                assert_eq!(parallel, serial, "{label} {level} pseudo={pseudo_names}");
                assert_eq!(
                    parallel, parallel2,
                    "{label} repeated {level} pseudo={pseudo_names}"
                );

                let serial_files: Vec<(&str, &str)> = serial
                    .files
                    .iter()
                    .map(|f| (f.name.as_str(), f.source.as_str()))
                    .collect();
                let parallel_files: Vec<(&str, &str)> = parallel
                    .files
                    .iter()
                    .map(|f| (f.name.as_str(), f.source.as_str()))
                    .collect();
                let expected = run_modules(&serial_files, &serial.startup().name)
                    .unwrap_or_else(|e| panic!("serial {label} {level}: {e}"));
                let actual = run_modules(&parallel_files, &parallel.startup().name)
                    .unwrap_or_else(|e| panic!("parallel {label} {level}: {e}"));
                if *label == "subdivided-startup-and-lazy" {
                    // The 72 calls sum to 8453 in each chunk. The lazy
                    // entry also adds its base argument of 3.
                    assert_eq!(
                        actual,
                        printed(&parallel.startup().name, r"8453:8456\n"),
                        "{label} {level} pseudo={pseudo_names}"
                    );
                }
                assert_eq!(
                    actual, expected,
                    "runtime mismatch {label} {level} pseudo={pseudo_names}"
                );
            }
        }
    }
}
