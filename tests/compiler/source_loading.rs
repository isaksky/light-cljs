//! Loading sources through the parse queue (docs/compiler-concurrency.md,
//! "Source discovery and readiness"): the source order, entry value,
//! diagnostics and dependency manifest of a pooled load, at one slot and at
//! four, equal those of the depth-first walk that reads each source where
//! it reaches it, which is how a provider without a concurrent variant is
//! still called, on the calling thread.
use crate::temp_dir::TempDir;
use light_cljs::analyzer::{AnalysisOptions, AnalysisWarning};
use light_cljs::compiler::{
    EntryRecorders, analyze_namespace_entry_recorded,
    analyze_namespace_entry_recorded_with_provider,
};
use light_cljs::dependency_manifest::{Candidate, DependencyManifest, SourceKind, SourceOrigin};
use light_cljs::scheduler::Slots;
use light_cljs::source_provider::{
    FileSourceProvider, LoadError, LoadRequest, ResourceProvider, SourceInput, SourceProvider,
};
use light_cljs::{CompileStats, MacroHost, NamespaceCompileError, emit_js};
use std::{cell::RefCell, fs, path::PathBuf, rc::Rc, sync::Mutex};

struct Roots(Vec<TempDir>);

impl Roots {
    fn new(count: usize) -> Self {
        Self((0..count).map(|_| TempDir::new("cljs-loading")).collect())
    }
    fn write(&self, root: usize, path: &str, source: &str) -> &Self {
        let path = self.0[root].join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
        self
    }
    fn paths(&self) -> Vec<PathBuf> {
        self.0.iter().map(|root| root.path().clone()).collect()
    }
    fn canonical(&self) -> Vec<PathBuf> {
        self.0
            .iter()
            .map(|root| light_cljs::canonical_path::canonicalize(root.path()).unwrap())
            .collect()
    }
}

/// Source roots without the concurrent variant: the loader calls them where
/// its depth-first walk reaches each namespace, as before the parse queue.
struct Serial(FileSourceProvider);

impl SourceProvider for Serial {
    fn load(&self, request: &LoadRequest) -> Result<Option<SourceInput>, LoadError> {
        self.0.load(request)
    }
    fn load_traced(
        &self,
        request: &LoadRequest,
        tried: &mut Vec<Candidate>,
    ) -> Result<Option<SourceInput>, LoadError> {
        self.0.load_traced(request, tried)
    }
    fn resources(&self) -> Option<Rc<dyn ResourceProvider>> {
        self.0.resources()
    }
}

/// What a compilation made: its JavaScript, its source files in source
/// order, its manifest and warnings; or its error with the warnings before it.
type Made = Result<
    (
        String,
        Vec<PathBuf>,
        DependencyManifest,
        Vec<AnalysisWarning>,
    ),
    (NamespaceCompileError, Vec<AnalysisWarning>),
>;

fn compile(roots: &Roots, entry: &str, slots: Option<usize>) -> Made {
    let mut warnings = Vec::new();
    let mut manifest = DependencyManifest::default();
    let options = AnalysisOptions {
        warning_mode: true,
        ..Default::default()
    };
    let recorders = EntryRecorders {
        manifest: Some(&mut manifest),
        slots: Slots::new(slots.unwrap_or(1)).unwrap(),
        ..Default::default()
    };
    let mut macros = MacroHost::new();
    let analyzed = match slots {
        Some(_) => analyze_namespace_entry_recorded(
            entry,
            &roots.paths(),
            &mut macros,
            options,
            &mut warnings,
            recorders,
        ),
        None => analyze_namespace_entry_recorded_with_provider(
            entry,
            &Serial(FileSourceProvider::new(roots.canonical())),
            &mut macros,
            options,
            &mut warnings,
            recorders,
        ),
    };
    match analyzed {
        Ok((program, files)) => Ok((
            emit_js(&program),
            files.into_iter().map(|(path, _)| path).collect(),
            manifest,
            warnings,
        )),
        Err(error) => Err((error, warnings)),
    }
}

/// The compilation of `entry` by the depth-first walk, checked to equal the
/// pooled one at one slot and at four.
fn loaded(roots: &Roots, entry: &str) -> Made {
    let serial = compile(roots, entry, None);
    for slots in [1, 4] {
        // Several rounds, so that completion order varies.
        for _ in 0..4 {
            assert_eq!(compile(roots, entry, Some(slots)), serial, "{slots} slots");
        }
    }
    serial
}

/// The source files of a compilation, by name under its roots.
fn order(made: &Made) -> Vec<String> {
    let (_, files, _, _) = made.as_ref().expect("compiles");
    files
        .iter()
        .map(|path| {
            let path = path.to_string_lossy().replace('\\', "/");
            let at = path.find("/app/").or_else(|| path.find("<first-party>"));
            path[at.unwrap_or(0)..].to_owned()
        })
        .collect()
}

fn error(made: &Made) -> &NamespaceCompileError {
    &made.as_ref().expect_err("fails").0
}

#[test]
fn a_diamond_loads_its_shared_dependency_once_in_depth_first_order() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.left :as l] [app.right :as r]))\n[(l/f) (r/f)]\n",
        )
        .write(
            0,
            "app/left.cljs",
            "(ns app.left (:require [app.base :as b]))\n(defn f [] (b/g :left))\n",
        )
        .write(
            0,
            "app/right.cljs",
            "(ns app.right (:require [app.base :as b] [app.tail]))\n(defn f [] (b/g :right))\n",
        )
        .write(
            0,
            "app/base.cljs",
            "(ns app.base (:require [app.leaf :as leaf]))\n(defn g [k] [k leaf/x])\n",
        )
        .write(0, "app/leaf.cljs", "(ns app.leaf)\n(def x 1)\n")
        .write(0, "app/tail.cljs", "(ns app.tail)\n(def y 2)\n");
    let made = loaded(&roots, "app.main");
    assert_eq!(
        order(&made),
        [
            "/app/leaf.cljs",
            "/app/base.cljs",
            "/app/left.cljs",
            "/app/tail.cljs",
            "/app/right.cljs",
            "/app/main.cljs"
        ]
    );
    // `--stats` times each source's job, in source order, at four slots.
    let mut stats = CompileStats::default();
    light_cljs::compiler::analyze_namespace_entry_recorded(
        "app.main",
        &roots.paths(),
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
        EntryRecorders {
            stats: Some(&mut stats),
            slots: Slots::new(4).unwrap(),
            ..Default::default()
        },
    )
    .unwrap();
    let trace = stats.trace.expect("a trace");
    assert_eq!(trace.namespaces.len(), 6);
    assert!(trace.namespaces.iter().all(|ns| !ns.load.is_zero()));
    assert!(
        !trace
            .stage(light_cljs::compile_trace::Stage::Load)
            .time
            .is_zero()
    );
}

#[test]
fn a_static_cycle_reports_its_path_from_the_walk_whatever_finished_first() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.ok] [app.a] [app.missing]))\n1\n",
        )
        .write(0, "app/ok.cljs", "(ns app.ok)\n")
        .write(0, "app/a.cljs", "(ns app.a (:require [app.b]))\n")
        .write(0, "app/b.cljs", "(ns app.b (:require [app.c]))\n")
        .write(0, "app/c.cljs", "(ns app.c (:require [app.a]))\n");
    let made = loaded(&roots, "app.main");
    let failure = error(&made);
    assert_eq!(
        failure.message,
        "namespace dependency cycle: app.a -> app.b -> app.c -> app.a"
    );
    assert!(failure.path.as_ref().unwrap().ends_with("app/c.cljs"));
    // The walk meets the missing source first when it comes first.
    roots.write(
        0,
        "app/main.cljs",
        "(ns app.main (:require [app.ok] [app.missing] [app.a]))\n1\n",
    );
    let made = loaded(&roots, "app.main");
    let failure = error(&made);
    assert_eq!(
        failure.message,
        "namespace app.missing not found: expected app/missing.lcljs, .cljs or .cljc in explicit source roots; if app.missing is a JavaScript package, require it as a string: [\"app.missing\" :as ...]"
    );
    assert!(failure.path.as_ref().unwrap().ends_with("app/main.cljs"));
    assert_eq!(failure.line_column, Some((1, 34)));
    // A package required as a symbol is told to use the string form.
    roots.write(
        0,
        "app/main.cljs",
        "(ns app.main (:require [react :as react]))\n(react/createElement \"a\")\n",
    );
    let made = loaded(&roots, "app.main");
    let failure = error(&made);
    assert_eq!(
        failure.message,
        "namespace react not found: expected react.lcljs, .cljs or .cljc in explicit source roots; if react is a JavaScript package, require it as a string: [\"react\" :as ...]"
    );
    assert_eq!(failure.line_column, Some((1, 25)));
}

#[test]
fn a_parse_error_deep_in_the_graph_is_reported_where_the_walk_meets_it() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.a] [app.bad]))\n1\n",
        )
        .write(0, "app/a.cljs", "(ns app.a (:require [app.worse]))\n")
        .write(0, "app/worse.cljs", "(ns app.worse)\n(def x [1 2)\n")
        .write(0, "app/bad.cljs", "(ns app.bad)\n(def y \"open\n");
    let made = loaded(&roots, "app.main");
    let failure = error(&made);
    assert!(failure.path.as_ref().unwrap().ends_with("app/worse.cljs"));
    assert_eq!(failure.line_column.map(|(line, _)| line), Some(2));
    // A source that names another namespace than its file.
    roots.write(0, "app/a.cljs", "(ns app.other)\n");
    let made = loaded(&roots, "app.main");
    assert_eq!(
        error_message(&made),
        "declared namespace app.other does not match requested namespace app.a"
    );
}

fn error_message(made: &Made) -> &str {
    &error(made).message
}

#[test]
fn extension_precedence_and_ambiguity_across_roots() {
    let roots = Roots::new(2);
    roots
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.both :as both] [app.portable :as p]))\n(pr-str [both/x p/y])\n",
        )
        .write(0, "app/both.lcljs", "(ns app.both)\n(def x :lcljs)\n")
        .write(0, "app/both.cljs", "(ns app.both)\n(def x :cljs)\n")
        .write(
            1,
            "app/portable.cljc",
            "(ns app.portable)\n(def y #?(:clj :jvm :lcljs :js :cljs :upstream))\n",
        );
    let made = loaded(&roots, "app.main");
    assert_eq!(
        order(&made),
        ["/app/both.lcljs", "/app/portable.cljc", "/app/main.cljs"]
    );
    let (js, _, _, warnings) = made.as_ref().expect("compiles");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        "[:lcljs :js]\n"
    );
    roots.write(1, "app/both.lcljs", "(ns app.both)\n(def x :other)\n");
    let made = loaded(&roots, "app.main");
    assert!(
        error_message(&made).starts_with("ambiguous namespace app.both: "),
        "{made:?}"
    );
}

#[test]
fn host_first_party_and_rewritten_requires_resolve_as_before() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [goog.string :as gstring] [goog.explicit :as ge] \
             [clojure.string :as str] [clojure.extra :as extra]))\n\
             [(gstring/trim \" x \") ge/v (str/upper-case \"a\") extra/z]\n",
        )
        .write(0, "goog/explicit.cljs", "(ns goog.explicit)\n(def v 1)\n")
        .write(0, "cljs/extra.cljs", "(ns cljs.extra)\n(def z 2)\n");
    let made = loaded(&roots, "app.main");
    let names = order(&made);
    assert_eq!(names.len(), 4, "{names:?}");
    assert!(names[0].ends_with("goog/explicit.cljs"), "{names:?}");
    assert_eq!(names[1], "<first-party>/clojure/string.cljs");
    assert!(names[2].ends_with("cljs/extra.cljs"), "{names:?}");
    assert_eq!(names[3], "/app/main.cljs");
}

#[test]
fn raw_directives_after_the_ns_form_are_edges() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/main.cljs",
            "(ns app.main)\n(def a 1)\n(require '[app.late :as late])\n\
             (do (require 'app.later))\n[a late/x]\n",
        )
        .write(
            0,
            "app/late.cljs",
            "(ns app.late (:require [app.shared]))\n(def x 2)\n",
        )
        .write(
            0,
            "app/later.cljs",
            "(ns app.later (:require [app.shared]))\n",
        )
        .write(0, "app/shared.cljs", "(ns app.shared)\n");
    let made = loaded(&roots, "app.main");
    assert_eq!(
        order(&made),
        [
            "/app/shared.cljs",
            "/app/late.cljs",
            "/app/later.cljs",
            "/app/main.cljs"
        ]
    );
}

#[test]
fn a_lazy_target_that_requires_its_requester_appends_its_closure() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.util :as util]))\n\
             (def page (light.lazy/loadable app.page/start))\n\
             (fn [] (util/twice \"main\"))\n",
        )
        .write(0, "app/util.cljs", "(ns app.util)\n(defn twice [s] (str s s))\n")
        .write(
            0,
            "app/page.cljs",
            "(ns app.page (:require [app.main :as main] [app.util :as util] [app.extra :as extra]))\n\
             (defn start [] [(util/twice extra/text) main/page])\n",
        )
        .write(
            0,
            "app/extra.cljs",
            "(ns app.extra (:require [app.deep]))\n(def text \"x\")\n",
        )
        .write(0, "app/deep.cljs", "(ns app.deep)\n");
    let made = loaded(&roots, "app.main");
    assert_eq!(
        order(&made),
        [
            "/app/util.cljs",
            "<first-party>/light/lazy.cljs",
            "/app/main.cljs",
            "/app/deep.cljs",
            "/app/extra.cljs",
            "/app/page.cljs"
        ]
    );
    // A lazy target's own missing dependency is reported at its require.
    roots.write(
        0,
        "app/extra.cljs",
        "(ns app.extra (:require [app.gone]))\n",
    );
    let made = loaded(&roots, "app.main");
    assert!(
        error(&made)
            .path
            .as_ref()
            .unwrap()
            .ends_with("app/extra.cljs")
    );
    assert!(error_message(&made).starts_with("namespace app.gone not found"));
}

#[test]
fn a_thread_affine_provider_is_called_on_the_calling_thread_in_walk_order() {
    let files: &[(&str, &str)] = &[
        (
            "app.main",
            "(ns app.main (:require [app.b] [app.a] [clojure.set]))\n1\n",
        ),
        ("app.a", "(ns app.a (:require [app.c]))\n"),
        ("app.b", "(ns app.b (:require [app.c] [app.a]))\n"),
        ("app.c", "(ns app.c)\n"),
    ];
    // Not `Send`: the loader may not move it to a worker.
    let calls = Rc::new(RefCell::new(Vec::new()));
    let caller = std::thread::current().id();
    let provider = {
        let calls = calls.clone();
        move |request: &LoadRequest| {
            assert_eq!(std::thread::current().id(), caller);
            let name = String::from_utf16_lossy(request.namespace.name());
            let requester = String::from_utf16_lossy(request.requesting_namespace.name());
            calls.borrow_mut().push(format!("{name}<{requester}"));
            Ok(files
                .iter()
                .find(|(file, _)| *file == name)
                .map(|(file, source)| SourceInput::new(format!("{file}.cljs"), *source)))
        }
    };
    for slots in [1, 4] {
        calls.borrow_mut().clear();
        analyze_namespace_entry_recorded_with_provider(
            "app.main",
            &provider,
            &mut MacroHost::new(),
            AnalysisOptions::default(),
            &mut Vec::new(),
            EntryRecorders {
                slots: Slots::new(slots).unwrap(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            *calls.borrow(),
            [
                "app.main<app.main",
                "clojure.set<app.main",
                "cljs.set<app.main",
                "app.b<app.main",
                "app.c<app.b",
                "app.a<app.b",
                "clojure.set<app.main",
            ]
        );
    }
}

/// Source roots that opt into concurrent loading, recording the thread of
/// each request.
struct Counted {
    roots: FileSourceProvider,
    threads: Mutex<Vec<(String, Option<String>)>>,
}

impl SourceProvider for Counted {
    fn load(&self, request: &LoadRequest) -> Result<Option<SourceInput>, LoadError> {
        let name = String::from_utf16_lossy(request.namespace.name());
        let thread = std::thread::current().name().map(str::to_owned);
        self.threads.lock().unwrap().push((name, thread));
        self.roots.load(request)
    }
    fn concurrent(&self) -> Option<&(dyn SourceProvider + Send + Sync)> {
        Some(self)
    }
}

#[test]
fn a_concurrent_provider_is_asked_once_per_namespace_on_the_workers() {
    let roots = Roots::new(1);
    roots.write(
        0,
        "app/main.cljs",
        "(ns app.main (:require [app.n0] [app.n1] [app.n2] [app.n3] [app.n4] [app.n5]))\n",
    );
    for index in 0..6 {
        roots.write(
            0,
            &format!("app/n{index}.cljs"),
            &format!("(ns app.n{index} (:require [app.shared]))\n"),
        );
    }
    roots.write(0, "app/shared.cljs", "(ns app.shared)\n");
    for slots in [1, 4] {
        let provider = Counted {
            roots: FileSourceProvider::new(roots.canonical()),
            threads: Mutex::new(Vec::new()),
        };
        let (_, files) = analyze_namespace_entry_recorded_with_provider(
            "app.main",
            &provider,
            &mut MacroHost::new(),
            AnalysisOptions::default(),
            &mut Vec::new(),
            EntryRecorders {
                slots: Slots::new(slots).unwrap(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(files.len(), 8);
        assert!(files[0].0.ends_with("app/shared.cljs"));
        let threads = provider.threads.into_inner().unwrap();
        let mut names: Vec<_> = threads.iter().map(|(name, _)| name.clone()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), threads.len(), "each asked once: {threads:?}");
        let caller = std::thread::current().name().map(str::to_owned);
        for (name, thread) in &threads {
            if slots == 1 {
                assert_eq!(thread, &caller, "{name}");
            } else {
                let thread = thread.as_deref().unwrap_or_default();
                assert!(thread.starts_with("light-cljs-worker-"), "{name}: {thread}");
            }
        }
    }
}

#[test]
fn a_static_source_error_stops_the_build_before_any_application_macro_runs() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.early] [app.later]))\n1\n",
        )
        .write(
            0,
            "app/early.cljs",
            "(ns app.early)\n(defmacro boom [] (throw (js/Error. \"effect-ran\")))\n(boom)\n",
        )
        .write(
            0,
            "app/later.cljs",
            "(ns app.later (:require [app.gone]))\n",
        );
    let made = loaded(&roots, "app.main");
    assert!(
        error_message(&made).starts_with("namespace app.gone not found"),
        "{made:?}"
    );
    // The fixture's macro does run once the graph is whole.
    roots.write(0, "app/gone.cljs", "(ns app.gone)\n");
    let made = loaded(&roots, "app.main");
    assert!(error_message(&made).contains("effect-ran"), "{made:?}");
}

#[test]
fn namespace_clauses_may_be_vectors_as_reader_splicing_leaves_them() {
    // `#?@(:cljs [[:require ...]])` splices a vector clause into `ns`, which
    // upstream's ns parser destructures like a list.
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/main.cljc",
            "(ns app.main\n  #?@(:cljs [[:require [app.dep :as dep]]])\n  \
             [:refer-clojure :exclude [inc]])\n(defn inc [x] (+ x dep/step))\n(inc 1)\n",
        )
        .write(0, "app/dep.cljs", "(ns app.dep)\n(def step 2)\n");
    let made = loaded(&roots, "app.main");
    assert_eq!(order(&made), ["/app/dep.cljs", "/app/main.cljc"]);
}

#[test]
fn metadata_on_a_namespace_clause_is_ignored() {
    // The reader attaches `^{...}` to the clause after it; upstream's ns
    // parser reads the clause and ignores its metadata.
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/main.cljs",
            "(ns app.main\n  \"Doc.\"\n  ^{:added \"0.4.0\"}\n  (:refer-clojure :exclude [inc])\n  \
             ^:private (:require [app.dep :as dep]))\n(defn inc [x] (+ x dep/step))\n(inc 1)\n",
        )
        .write(0, "app/dep.cljs", "(ns app.dep)\n(def step 2)\n");
    let made = loaded(&roots, "app.main");
    assert_eq!(order(&made), ["/app/dep.cljs", "/app/main.cljs"]);
}

#[test]
fn lcljs_precedes_cljs_in_one_root_without_opening_cljs() {
    let roots = Roots::new(1);
    // Write invalid UTF-8 to foo.cljs so opening it would fail even if probed.
    let cljs_path = roots.0[0].join("a/foo.cljs");
    fs::create_dir_all(cljs_path.parent().unwrap()).unwrap();
    fs::write(&cljs_path, [0xff, 0xfe, 0xfd]).unwrap();
    roots
        .write(0, "a/foo.lcljs", "(ns a.foo)\n(def value :from-lcljs)\n")
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [a.foo :as foo]))\n(pr-str foo/value)\n",
        );
    let made = loaded(&roots, "app.main");
    let (js, files, manifest, warnings) = made.as_ref().expect("compiles");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(files[0].ends_with("a/foo.lcljs"), "{files:?}");
    assert!(files[1].ends_with("app/main.cljs"), "{files:?}");
    let foo = manifest.record(manifest.id("a.foo").unwrap());
    assert_eq!(foo.source.kind, SourceKind::Lcljs);
    let lookup = manifest.lookup(foo.source.lookup);
    assert_eq!(
        lookup.candidates,
        [
            Candidate {
                path: roots.canonical()[0].join("a/foo.lcljs"),
                present: true,
            },
            Candidate {
                path: roots.canonical()[0].join("a/foo.cljc"),
                present: false,
            },
        ]
    );
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        ":from-lcljs\n"
    );
}

#[test]
fn lcljs_in_one_root_overrides_cljs_in_another_without_ambiguity() {
    let roots = Roots::new(2);
    // Put overrides second to verify extension-before-root precedence.
    roots
        .write(0, "a/foo.cljs", "(ns a.foo)\n(def value :vendor)\n")
        .write(1, "a/foo.lcljs", "(ns a.foo)\n(def value :override)\n")
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [a.foo :as foo]))\n(pr-str foo/value)\n",
        );
    let made = loaded(&roots, "app.main");
    let (js, files, manifest, warnings) = made.as_ref().expect("compiles");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(files[0], roots.canonical()[1].join("a/foo.lcljs"));
    let foo = manifest.record(manifest.id("a.foo").unwrap());
    assert_eq!(foo.source.kind, SourceKind::Lcljs);
    let canonical = roots.canonical();
    assert_eq!(
        manifest.lookup(foo.source.lookup).candidates,
        [
            Candidate {
                path: canonical[0].join("a/foo.lcljs"),
                present: false,
            },
            Candidate {
                path: canonical[1].join("a/foo.lcljs"),
                present: true,
            },
            Candidate {
                path: canonical[0].join("a/foo.cljc"),
                present: false,
            },
            Candidate {
                path: canonical[1].join("a/foo.cljc"),
                present: false,
            },
        ]
    );
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        ":override\n"
    );
}

#[test]
fn lcljs_in_two_roots_is_ambiguous() {
    let roots = Roots::new(2);
    roots
        .write(0, "a/foo.lcljs", "(ns a.foo)\n(def value :first)\n")
        .write(1, "a/foo.lcljs", "(ns a.foo)\n(def value :second)\n")
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [a.foo :as foo]))\nfoo/value\n",
        );
    let made = loaded(&roots, "app.main");
    assert!(
        error_message(&made).starts_with("ambiguous namespace a.foo: "),
        "{made:?}"
    );
}

#[test]
fn lcljs_selects_reader_conditionals_with_lcljs_first_in_order_and_warns_when_unreachable() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "a/foo.lcljs",
            "(ns a.foo\n  #?@(:lcljs [(:require [a.dep :as dep])] :cljs [(:require missing.dep)]))\n\
             (def v [#?(:clj :jvm :lcljs :lcljs :cljs :cljs)\n\
                     #?(:cljs :cljs-first :lcljs :never)\n\
                     #?(:default :fallback :lcljs :never)\n\
                     dep/n])\n",
        )
        .write(0, "a/dep.lcljs", "(ns a.dep)\n(def n #?(:lcljs 7 :cljs 8))\n")
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [a.foo :as foo]))\n(pr-str foo/v)\n",
        );
    let made = loaded(&roots, "app.main");
    let (js, _, _, warnings) = made.as_ref().expect("compiles");
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        "[:lcljs :cljs-first :fallback 7]\n"
    );
    let messages: Vec<_> = warnings
        .iter()
        .map(|w| (w.kind, w.message.as_str()))
        .collect();
    assert_eq!(
        messages,
        [
            (
                "unreachable-reader-branch",
                ":lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs"
            ),
            (
                "unreachable-reader-branch",
                ":lcljs reader conditional branch after :default is never read; place :lcljs before :default"
            ),
        ]
    );
}

#[test]
fn lcljs_in_source_root_overrides_bundled_library() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "clojure/zip.lcljs",
            "(ns clojure.zip)\n\
             (defn vector-zip [x] #?(:lcljs [:overridden-zip x] :cljs [:wrong x]))\n",
        )
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [clojure.zip :as z]))\n(pr-str (z/vector-zip [1 2]))\n",
        );
    let made = loaded(&roots, "app.main");
    let (js, files, manifest, warnings) = made.as_ref().expect("compiles");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(files[0], roots.canonical()[0].join("clojure/zip.lcljs"));
    let zip = manifest.record(manifest.id("clojure.zip").unwrap());
    assert_eq!(zip.source.origin, SourceOrigin::Provider);
    assert_eq!(zip.source.kind, SourceKind::Lcljs);
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        "[:overridden-zip [1 2]]\n"
    );
}

#[test]
fn two_file_cljc_and_cljs_macros_helpers_and_consumer_require() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/foo.cljc",
            "(ns app.foo)\n\
             (defn scale [n] (* n 2))\n\
             (defmacro twice [x] `(+ (scale ~x) ~x))\n\
             #?(:clj (def jvm-only :never) :cljs (def tag :from-cljc))\n",
        )
        .write(
            0,
            "app/foo.cljs",
            "(ns app.foo)\n\
             (def init-val (twice 5))\n\
             (defn compute [n] (twice n))\n",
        )
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.foo :as f :refer [twice compute]]))\n\
             (pr-str [(twice 3) (compute 4) (f/scale 5) f/init-val f/tag])\n",
        );
    let made = loaded(&roots, "app.main");
    let (js, files, _, warnings) = made.as_ref().expect("compiles");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(
        files
            .iter()
            .map(|p| p.file_name().unwrap().to_str().unwrap())
            .collect::<Vec<_>>(),
        ["foo.cljs", "main.cljs", "foo.cljc"]
    );
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        "[9 12 10 15 :from-cljc]\n"
    );
}

#[test]
fn two_file_lcljs_and_cljc_does_not_read_cljs_supports_cross_root_and_rejects_ambiguous_cljc() {
    let roots = Roots::new(2);
    // Invalid UTF-8 in foo.cljs and bar.clj proves neither is ever read.
    let cljs_path = roots.0[0].join("app/foo.cljs");
    fs::create_dir_all(cljs_path.parent().unwrap()).unwrap();
    fs::write(&cljs_path, [0xff, 0xfe, 0xfd]).unwrap();
    let clj_path = roots.0[0].join("app/bar.clj");
    fs::write(&clj_path, [0xff, 0xfe, 0xfd]).unwrap();
    roots
        .write(
            0,
            "app/foo.cljc",
            "(ns app.foo)\n\
             (defmacro twice [x] `(+ ~x ~x))\n",
        )
        .write(
            1,
            "app/foo.lcljs",
            "(ns app.foo)\n\
             (defn run [n] #?(:lcljs (twice n) :cljs (nonexistent)))\n",
        )
        .write(0, "app/bar.cljs", "(ns app.bar)\n(def b 42)\n")
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.foo :refer [twice run]] [app.bar :as bar]))\n\
             (pr-str [(twice 7) (run 10) bar/b])\n",
        );
    let made = loaded(&roots, "app.main");
    let (js, _, _, warnings) = made.as_ref().expect("compiles");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        "[14 20 42]\n"
    );

    // A second app/foo.cljc in root 1 is an ambiguous namespace error even
    // though app/foo.lcljs resolved cleanly.
    roots.write(1, "app/foo.cljc", "(ns app.foo)\n(def extra 1)\n");
    let made = loaded(&roots, "app.main");
    let msg = error_message(&made);
    let msg_norm = msg.replace('\\', "/");
    assert!(
        msg.starts_with("ambiguous namespace app.foo: "),
        "expected ambiguous namespace error, got: {msg}"
    );
    assert!(msg_norm.contains("app/foo.cljc"), "{msg}");
}

#[test]
fn two_file_ns_form_union_self_require_and_metadata_precedence() {
    let roots = Roots::new(1);
    roots
        .write(0, "app/dep_a.cljs", "(ns app.dep-a)\n(def a 10)\n")
        .write(0, "app/dep_b.cljs", "(ns app.dep-b)\n(def b 20)\n")
        .write(
            0,
            "app/both_meta.cljc",
            "(ns ^{:from :cljc :only-cljc true} app.both-meta\n\
               \"cljc doc\"\n\
               (:refer-clojure :exclude [inc] :rename {count cnt})\n\
               (:require [app.dep-a :as da :refer [a]]\n\
                         [app.both-meta :as self]))\n\
             (defmacro ns-info []\n\
               (let [ns-map (:ns &env)\n\
                     m (meta (:name ns-map))]\n\
                 {:doc (:doc ns-map)\n\
                  :from (:from m)\n\
                  :only-cljc (:only-cljc m)\n\
                  :only-rt (:only-rt m)}))\n\
             (defmacro add-a [x] `(+ ~x a))\n",
        )
        .write(
            0,
            "app/both_meta.cljs",
            "(ns ^{:from :rt :only-rt true} app.both-meta\n\
               \"runtime doc\"\n\
               (:refer-clojure :exclude [dec] :rename {first fst})\n\
               (:require [app.dep-b :as db :refer [b]]\n\
                         [app.both-meta :refer [add-a]]))\n\
             (defn inc [x] (+ x 100))\n\
             (defn dec [x] (- x 100))\n\
             (def info (ns-info))\n\
             (def vals-check [(add-a 1) da/a db/b b (cnt [1 2 3]) (fst [9 8]) (inc 1) (dec 1) (self/inc 2)])\n",
        )
        .write(
            0,
            "app/cljc_meta.cljc",
            "(ns ^{:tag :from-cljc} app.cljc-meta\n\
               \"cljc fallback doc\"\n\
               (:require-global [Math]))\n\
             (defmacro ns-info []\n\
               (let [ns-map (:ns &env)\n\
                     m (meta (:name ns-map))]\n\
                 {:doc (:doc ns-map) :tag (:tag m)}))\n",
        )
        .write(
            0,
            "app/cljc_meta.cljs",
            "(ns app.cljc-meta\n\
               (:require [app.cljc-meta]))\n\
             (def info (ns-info))\n\
             (def floor-val (.floor Math 3.7))\n",
        )
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.both-meta :as bm] [app.cljc-meta :as cm]))\n\
             (pr-str [bm/info bm/vals-check cm/info cm/floor-val])\n",
        );
    let made = loaded(&roots, "app.main");
    let (js, _, _, warnings) = made.as_ref().expect("compiles");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        "[{:doc \"runtime doc\", :from :rt, :only-cljc nil, :only-rt true} [11 10 20 20 3 9 101 -99 102] {:doc \"cljc fallback doc\", :tag :from-cljc} 3]\n"
    );
}

#[test]
fn two_file_ns_header_errors_report_both_files_and_positions() {
    // 1. Namespace name/path mismatch in .cljc half and in runtime half.
    {
        let roots = Roots::new(1);
        roots
            .write(0, "app/bad.cljc", "(ns app.wrong)\n")
            .write(0, "app/bad.cljs", "(ns app.bad)\n")
            .write(0, "app/main.cljs", "(ns app.main (:require [app.bad]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(
            err.path
                .as_ref()
                .is_some_and(|p| p.ends_with("app/bad.cljc")),
            "{err:?}"
        );
        assert_eq!(err.line_column, Some((1, 5)));
        assert!(
            err.message.contains(
                "declared namespace app.wrong does not match requested namespace app.bad"
            ),
            "{err}"
        );
    }
    {
        let roots = Roots::new(1);
        roots
            .write(0, "app/bad.cljc", "(ns app.bad)\n")
            .write(0, "app/bad.cljs", "(ns app.wrong)\n")
            .write(0, "app/main.cljs", "(ns app.main (:require [app.bad]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(
            err.path
                .as_ref()
                .is_some_and(|p| p.ends_with("app/bad.cljs")),
            "{err:?}"
        );
        assert_eq!(err.line_column, Some((1, 5)));
        assert!(
            err.message.contains(
                "declared namespace app.wrong does not match requested namespace app.bad"
            ),
            "{err}"
        );
    }

    // 2. Conflicting alias across halves names both files and line:col.
    {
        let roots = Roots::new(1);
        roots
            .write(0, "app/a.cljs", "(ns app.a) (def x 1)")
            .write(0, "app/b.cljs", "(ns app.b) (def x 2)")
            .write(
                0,
                "app/foo.cljc",
                "(ns app.foo\n  (:require [app.a :as dep]))\n",
            )
            .write(
                0,
                "app/foo.cljs",
                "(ns app.foo\n  (:require [app.b :as dep]))\n",
            )
            .write(0, "app/main.cljs", "(ns app.main (:require [app.foo]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(
            err.message.contains("conflicting namespace alias dep"),
            "{err}"
        );
        let msg_norm = err.message.replace('\\', "/");
        assert!(msg_norm.contains("app/foo.cljc:2:"), "{err}");
        assert!(msg_norm.contains("app/foo.cljs:2:"), "{err}");
    }

    // 3. Conflicting :refer across halves names both files and line:col.
    {
        let roots = Roots::new(1);
        roots
            .write(0, "app/a.cljs", "(ns app.a) (def x 1)")
            .write(0, "app/b.cljs", "(ns app.b) (def x 2)")
            .write(
                0,
                "app/foo.cljc",
                "(ns app.foo\n  (:require [app.a :refer [x]]))\n",
            )
            .write(
                0,
                "app/foo.cljs",
                "(ns app.foo\n  (:require [app.b :refer [x]]))\n",
            )
            .write(0, "app/main.cljs", "(ns app.main (:require [app.foo]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(err.message.contains("conflicting refer x"), "{err}");
        let msg_norm = err.message.replace('\\', "/");
        assert!(msg_norm.contains("app/foo.cljc:2:"), "{err}");
        assert!(msg_norm.contains("app/foo.cljs:2:"), "{err}");
    }

    // 4. Conflicting :refer-clojure :rename across halves names both files.
    {
        let roots = Roots::new(1);
        roots
            .write(
                0,
                "app/foo.cljc",
                "(ns app.foo\n  (:refer-clojure :rename {count size}))\n",
            )
            .write(
                0,
                "app/foo.cljs",
                "(ns app.foo\n  (:refer-clojure :rename {first size}))\n",
            )
            .write(0, "app/main.cljs", "(ns app.main (:require [app.foo]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(err.message.contains("conflicting refer size"), "{err}");
        let msg_norm = err.message.replace('\\', "/");
        assert!(msg_norm.contains("app/foo.cljc:2:"), "{err}");
        assert!(msg_norm.contains("app/foo.cljs:2:"), "{err}");
    }

    // 5. Conflicting :import global across halves names both files.
    {
        let roots = Roots::new(1);
        roots
            .write(
                0,
                "app/foo.cljc",
                "(ns app.foo\n  (:require-global [Math :as M]))\n",
            )
            .write(
                0,
                "app/foo.cljs",
                "(ns app.foo\n  (:require-global [Date :as M]))\n",
            )
            .write(0, "app/main.cljs", "(ns app.main (:require [app.foo]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(err.message.contains("conflicting global refer M"), "{err}");
        let msg_norm = err.message.replace('\\', "/");
        assert!(msg_norm.contains("app/foo.cljc:2:"), "{err}");
        assert!(msg_norm.contains("app/foo.cljs:2:"), "{err}");
    }

    // 6. Retired macro clauses remain errors in both halves (including self-require).
    for (cljc, cljs, expected_file) in [
        (
            "(ns app.foo (:require-macros [app.foo]))\n",
            "(ns app.foo)\n",
            "app/foo.cljc",
        ),
        (
            "(ns app.foo)\n",
            "(ns app.foo (:require-macros [app.foo]))\n",
            "app/foo.cljs",
        ),
        (
            "(ns app.foo)\n",
            "(ns app.foo (:require [app.foo :include-macros true]))\n",
            "app/foo.cljs",
        ),
        (
            "(ns app.foo (:use-macros [app.foo :only [m]]))\n",
            "(ns app.foo)\n",
            "app/foo.cljc",
        ),
        (
            "(ns app.foo)\n",
            "(ns app.foo (:require [app.foo :refer-macros [m]]))\n",
            "app/foo.cljs",
        ),
    ] {
        let roots = Roots::new(1);
        roots
            .write(0, "app/foo.cljc", cljc)
            .write(0, "app/foo.cljs", cljs)
            .write(0, "app/main.cljs", "(ns app.main (:require [app.foo]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(
            err.path
                .as_ref()
                .is_some_and(|p| p.ends_with(expected_file)),
            "expected {expected_file}, got {err:?}"
        );
        assert!(err.message.contains("is retired; import macros"), "{err}");
    }
}

#[test]
fn two_file_duplicate_definitions_and_phase_conflicts_report_both_files() {
    // 1. Duplicate def / defn / defmacro / defprotocol / deftype across halves.
    for (cljc, cljs, name) in [
        (
            "(ns app.foo)\n(def x 1)\n",
            "(ns app.foo)\n(def x 2)\n",
            "app.foo/x",
        ),
        (
            "(ns app.foo)\n(defn f [a] a)\n",
            "(ns app.foo)\n(defn f [a] (+ a 1))\n",
            "app.foo/f",
        ),
        (
            "(ns app.foo)\n(defmacro m [x] x)\n",
            "(ns app.foo)\n(defmacro m [x] `(+ ~x 1))\n",
            "app.foo/m",
        ),
        (
            "(ns app.foo)\n(defprotocol P (p [this]))\n",
            "(ns app.foo)\n(defprotocol P (p [this]))\n",
            "app.foo/P",
        ),
        (
            "(ns app.foo)\n(deftype T [a])\n",
            "(ns app.foo)\n(deftype T [a])\n",
            "app.foo/T",
        ),
        // Macro-generated duplicate definition in runtime half.
        (
            "(ns app.foo)\n(def x 1)\n(defmacro mk [] '(def x 2))\n",
            "(ns app.foo)\n(mk)\n",
            "app.foo/x",
        ),
    ] {
        let roots = Roots::new(1);
        roots
            .write(0, "app/foo.cljc", cljc)
            .write(0, "app/foo.cljs", cljs)
            .write(0, "app/main.cljs", "(ns app.main (:require [app.foo]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(
            err.message
                .contains(&format!("{name} is defined in both halves:")),
            "expected duplicate def for {name}, got: {err}"
        );
        let msg_norm = err.message.replace('\\', "/");
        assert!(msg_norm.contains("app/foo.cljc:2:"), "{err}");
        assert!(msg_norm.contains("app/foo.cljs:2:"), "{err}");
        assert!(
            err.path
                .as_ref()
                .is_some_and(|p| p.ends_with("app/foo.cljs")),
            "{err:?}"
        );
    }

    // 2. Forward (declare f) in .cljc + (defn f ...) in .cljs is allowed.
    {
        let roots = Roots::new(1);
        roots
            .write(
                0,
                "app/foo.cljc",
                "(ns app.foo)\n(declare helper)\n(defmacro call-it [x] `(helper ~x))\n",
            )
            .write(
                0,
                "app/foo.cljs",
                "(ns app.foo)\n(defn helper [x] (* x 3))\n(def out (call-it 7))\n",
            )
            .write(
                0,
                "app/main.cljs",
                "(ns app.main (:require [app.foo :as foo]))\nfoo/out\n",
            );
        let made = loaded(&roots, "app.main");
        let (js, _, _, _) = made.as_ref().expect("declare + defn compiles");
        assert_eq!(
            crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
            "21\n"
        );
    }

    // 3. Macro in .cljc + ordinary Var in .cljs, and ordinary Var in .cljc + macro in .cljs.
    for (cljc, cljs) in [
        (
            "(ns app.foo)\n(defmacro clash [x] x)\n",
            "(ns app.foo)\n(defn clash [x] x)\n",
        ),
        (
            "(ns app.foo)\n(defn clash [x] x)\n",
            "(ns app.foo)\n(defmacro clash [x] x)\n",
        ),
    ] {
        let roots = Roots::new(1);
        roots
            .write(0, "app/foo.cljc", cljc)
            .write(0, "app/foo.cljs", cljs)
            .write(0, "app/main.cljs", "(ns app.main (:require [app.foo]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(
            err.message
                .contains("binding app.foo/clash cannot change between an ordinary Var and a compile-time macro"),
            "{err}"
        );
        let msg_norm = err.message.replace('\\', "/");
        assert!(msg_norm.contains("app/foo.cljc:2:"), "{err}");
        assert!(msg_norm.contains("app/foo.cljs:2:"), "{err}");
    }
}

#[test]
fn two_file_diagnostics_warnings_var_metadata_and_reflection() {
    // 1. Compile errors (both top-level and inside deferred defn) report the right half.
    for (cljc, cljs, expected_file, expected_lc) in [
        (
            "(ns app.foo)\n(def x (let [a]))\n",
            "(ns app.foo)\n(def y 1)\n",
            "app/foo.cljc",
            (2, 8),
        ),
        (
            "(ns app.foo)\n(defn f [] (let [a]))\n",
            "(ns app.foo)\n(def y 1)\n",
            "app/foo.cljc",
            (2, 12),
        ),
        (
            "(ns app.foo)\n(def x 1)\n",
            "(ns app.foo)\n(def y (let [a]))\n",
            "app/foo.cljs",
            (2, 8),
        ),
        (
            "(ns app.foo)\n(def x 1)\n",
            "(ns app.foo)\n(defn g [] (let [a]))\n",
            "app/foo.cljs",
            (2, 12),
        ),
    ] {
        let roots = Roots::new(1);
        roots
            .write(0, "app/foo.cljc", cljc)
            .write(0, "app/foo.cljs", cljs)
            .write(0, "app/main.cljs", "(ns app.main (:require [app.foo]))\n");
        let made = loaded(&roots, "app.main");
        let err = error(&made);
        assert!(
            err.path
                .as_ref()
                .is_some_and(|p| p.ends_with(expected_file)),
            "expected {expected_file}, got {err:?}"
        );
        assert_eq!(err.line_column, Some(expected_lc), "{err:?}");
    }

    // 2. Warnings, Var :file/:line/:column metadata, and ns-interns/ns-publics/all-ns.
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/foo.cljc",
            "(ns app.foo)\n\
             (def from-cljc #?(:cljs 1 :lcljs 2))\n\
             (defn warn-cljc [] missing-in-cljc)\n\
             (defmacro make-var [sym v] `(def ~sym ~v))\n",
        )
        .write(
            0,
            "app/foo.lcljs",
            "(ns app.foo)\n\
             (def from-lcljs #?(:cljs 10 :lcljs 20))\n\
             (make-var from-macro 30)\n\
             (defn warn-lcljs [] missing-in-lcljs)\n",
        )
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.foo :as foo]))\n\
             (let [m1 (meta #'foo/from-cljc)\n\
                   m2 (meta #'foo/from-lcljs)\n\
                   m3 (meta #'foo/from-macro)\n\
                   interns (set (keys (ns-interns 'app.foo)))\n\
                   publics (set (keys (ns-publics 'app.foo)))\n\
                   matching-ns (count (filter #(= 'app.foo (ns-name %)) (all-ns)))]\n\
               (pr-str [(boolean (re-find #\"app[/\\\\]foo\\.cljc$\" (:file m1))) (:line m1)\n\
                        (boolean (re-find #\"app[/\\\\]foo\\.lcljs$\" (:file m2))) (:line m2)\n\
                        (boolean (re-find #\"app[/\\\\]foo\\.lcljs$\" (:file m3))) (:line m3)\n\
                        (contains? interns 'from-cljc) (contains? interns 'from-lcljs) (contains? interns 'from-macro)\n\
                        (contains? publics 'from-cljc) (contains? publics 'from-lcljs)\n\
                        matching-ns]))\n",
        );
    let made = loaded(&roots, "app.main");
    let (js, _, _, warnings) = made.as_ref().expect("compiles");
    assert_eq!(
        crate::canonical_json::node_stdout(&format!("console.log(({js}));")),
        "[true 2 true 2 true 3 true true true true true 1]\n"
    );
    let cljc_warnings: Vec<_> = warnings
        .iter()
        .filter(|w| {
            w.file
                .as_deref()
                .is_some_and(|f| f.replace('\\', "/").ends_with("app/foo.cljc"))
        })
        .map(|w| w.kind)
        .collect();
    let lcljs_warnings: Vec<_> = warnings
        .iter()
        .filter(|w| {
            w.file
                .as_deref()
                .is_some_and(|f| f.replace('\\', "/").ends_with("app/foo.lcljs"))
        })
        .map(|w| w.kind)
        .collect();
    assert_eq!(
        cljc_warnings,
        ["unreachable-reader-branch", "undeclared-var"],
        "{warnings:?}"
    );
    assert_eq!(
        lcljs_warnings,
        ["unreachable-reader-branch", "undeclared-var"],
        "{warnings:?}"
    );

    // CLI --warnings stderr prints each warning with its own half's file path.
    let cli = std::process::Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "compile",
            "--no-cache",
            "--warnings",
            "--entry",
            "app.main",
            "--source-paths",
        ])
        .arg(roots.0[0].path())
        .output()
        .unwrap();
    assert!(
        cli.status.success(),
        "{}",
        String::from_utf8_lossy(&cli.stderr)
    );
    let stderr = String::from_utf8(cli.stderr).unwrap();
    let cljc_path =
        light_cljs::canonical_path::canonicalize(roots.0[0].path().join("app/foo.cljc")).unwrap();
    let lcljs_path =
        light_cljs::canonical_path::canonicalize(roots.0[0].path().join("app/foo.lcljs")).unwrap();
    assert_eq!(
        stderr,
        format!(
            "WARNING: {}:2:27: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 39..45)\n\
             WARNING: {}:3:20: Use of undeclared Var app.foo/missing-in-cljc [undeclared-var] (bytes 69..84)\n\
             WARNING: {}:2:29: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 41..47)\n\
             WARNING: {}:4:21: Use of undeclared Var app.foo/missing-in-lcljs [undeclared-var] (bytes 98..114)\n",
            cljc_path.display(),
            cljc_path.display(),
            lcljs_path.display(),
            lcljs_path.display(),
        )
    );
}

#[test]
fn two_file_multi_namespace_jobs_1_and_4_and_release_cli() {
    let roots = Roots::new(1);
    roots
        .write(
            0,
            "app/log.cljs",
            "(ns app.log)\n(def events (atom []))\n(defn note! [e] (swap! events conj e) e)\n",
        )
        .write(
            0,
            "app/m1.cljc",
            "(ns app.m1 (:require [app.log :as log]))\n\
             (log/note! :m1-cljc)\n\
             (defn h1 [x] (+ x 1))\n\
             (defmacro wrap1 [x] `(h1 ~x))\n",
        )
        .write(
            0,
            "app/m1.cljs",
            "(ns app.m1 (:require [app.log :as log]))\n\
             (log/note! :m1-cljs)\n\
             (defn f1 [x] (wrap1 (* x 2)))\n\
             (defn f1b [x] (+ (f1 x) (h1 x)))\n",
        )
        .write(
            0,
            "app/m2.cljc",
            "(ns app.m2 (:require [app.log :as log] [app.m1 :refer [wrap1]]))\n\
             (log/note! :m2-cljc)\n\
             (defn h2 [x] (wrap1 (+ x 10)))\n\
             (defmacro wrap2 [x] `(h2 ~x))\n",
        )
        .write(
            0,
            "app/m2.lcljs",
            "(ns app.m2 (:require [app.log :as log]))\n\
             (log/note! #?(:lcljs :m2-lcljs :cljs :wrong))\n\
             (defn f2 [x] (wrap2 x))\n",
        )
        .write(
            0,
            "app/m3.cljc",
            "(ns app.m3 (:require [app.log :as log] [app.m2 :refer [wrap2]]))\n\
             (log/note! :m3-cljc)\n\
             (defmacro wrap3 [x] `(+ (wrap2 ~x) 100))\n",
        )
        .write(
            0,
            "app/m3.cljs",
            "(ns app.m3 (:require [app.log :as log] [app.m1 :as m1]))\n\
             (log/note! :m3-cljs)\n\
             (defn f3 [x] (+ (wrap3 x) (m1/f1b x)))\n",
        )
        .write(
            0,
            "app/main.cljs",
            "(ns app.main (:require [app.log :as log] [app.m1 :as m1] [app.m2 :as m2] [app.m3 :as m3]))\n\
             (js/console.log (pr-str [@log/events (m1/f1b 3) (m2/f2 3) (m3/f3 3)]))\n",
        );

    let expected = "[[:m1-cljc :m1-cljs :m2-cljc :m2-lcljs :m3-cljc :m3-cljs] 11 14 125]\n";
    let made = loaded(&roots, "app.main");
    let (js, _, _, warnings) = made.as_ref().expect("compiles");
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(crate::canonical_json::node_stdout(js), expected);

    for subcmd in ["compile", "release"] {
        let mut outputs = Vec::new();
        for jobs in ["1", "4"] {
            let cli = std::process::Command::new(env!("CARGO_BIN_EXE_light-cljs"))
                .args([
                    subcmd,
                    "--no-cache",
                    "--jobs",
                    jobs,
                    "--entry",
                    "app.main",
                    "--source-paths",
                ])
                .arg(roots.0[0].path())
                .output()
                .unwrap();
            assert!(
                cli.status.success(),
                "{subcmd} --jobs {jobs} failed: {}",
                String::from_utf8_lossy(&cli.stderr)
            );
            let out_js = String::from_utf8(cli.stdout).unwrap();
            assert_eq!(
                crate::canonical_json::node_stdout(&out_js),
                expected,
                "{subcmd} --jobs {jobs}"
            );
            outputs.push(out_js);
        }
        assert_eq!(outputs[0], outputs[1], "{subcmd} --jobs 1 vs --jobs 4");
    }
}
