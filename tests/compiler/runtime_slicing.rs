//! Advanced-mode runtime slicing (docs/advanced-optimization.md, Phase 1
//! steps 2 to 4): `Advanced` output reads runtime bindings directly and
//! embeds only the runtime units those reads reach over the unit manifest, and
//! `PreparedApplication::retention()` reports each embedded unit with the root
//! and source span that first demanded it. Runtime effects are demand-driven:
//! a core function the output only calls leaves out its variadic arity ABI, a
//! builtin type's members travel with its constructor, and an `extend-type` of
//! a core protocol keeps the dispatcher the runtime patches by key.
//!
//! The emitter records every runtime read it writes; in debug builds it also
//! checks that no `rt.`, `rt$` or `core$` read in the output escaped that
//! record, so every test that emits code at any level checks the roots.

use super::optimization::{execute, readable};
use light_cljs::runtime_manifest::{RUNTIME, RootUse, RuntimeManifest, UnitId};
use light_cljs::runtime_slice::{Demand, RuntimeEmbedding, RuntimeName};
use light_cljs::{
    ApplicationOptions, OptimizationLevel, PreparedApplication, Program, analyze, parse,
    prepare_application,
};

fn manifest() -> &'static RuntimeManifest<'static> {
    RuntimeManifest::embedded()
}

fn program(source: &str) -> Program {
    analyze(source, &parse(source).unwrap()).unwrap_or_else(|error| panic!("{source}\n{error}"))
}

/// The prepared program with readable `Advanced` output (`pseudo_names`),
/// whose slice the tests compare with the manifest's text.
fn prepared(source: &str, level: OptimizationLevel) -> PreparedApplication {
    prepare_application(&program(source), readable(level))
}

/// The output at `level`, terse at `Advanced`, which the programs run as.
fn terse(source: &str, level: OptimizationLevel) -> String {
    prepare_application(&program(source), ApplicationOptions::new(level)).emit_js()
}

/// The units these roots keep, indexed by `UnitId`.
fn kept(roots: &[(UnitId, RootUse)]) -> Vec<bool> {
    manifest()
        .reached_by_uses(roots)
        .iter()
        .map(Option::is_some)
        .collect()
}

/// The `Advanced` runtime declaration for these root units and bindings: their
/// closure, returning the bindings in the given order, which the output
/// destructures into `rt$<binding>` constants.
fn slice(units: &[(UnitId, RootUse)], bindings: &[&str]) -> (String, String) {
    let manifest = manifest();
    let kept = kept(units);
    let factory = manifest.sliced_bindings_text(&kept, bindings);
    let pattern = bindings
        .iter()
        .map(|binding| format!("rt${binding}"))
        .collect::<Vec<_>>()
        .join(", ");
    (
        format!("  const [{pattern}] = {};\n", factory.trim()),
        factory,
    )
}

/// Programs whose emission reads every kind of runtime name the emitter
/// writes: core operations, value constructors, reader literals, quoted
/// compiler forms, Vars, metadata, protocols, types, records, reify,
/// variadic functions, `case`, `assert` and `with-out-str`. Operands that
/// would be constants read a string's length, so that constant folding
/// (light-cljs-214) leaves the call.
const PROGRAMS: &[&str] = &[
    r#"(max 1 (.-length "ab"))"#,
    "(defn kind [k] (case k :a 1 :b 2 3)) (pr-str [(kind :a) (kind :c) (case 2 1 :x 2 :y)])",
    r#"(pr-str {:a 1} #{:b} '(c) [1 2] (with-meta [1] {:m 1}) (var inc))"#,
    r#"(with-out-str (print #queue [1 2] #uuid "00000000-0000-0000-0000-000000000000"
                       (re-find #"a+" "baa") '#js [1] '#js {:a 1}))"#,
    r#"(.-a #js {"a" 7})"#,
    "(defprotocol Area (area [shape])) (defrecord Rect [w h] Area (area [_] (* w h)))
     (extend-type number Area (area [n] n))
     (pr-str [(area (->Rect 3 4)) (area 5) (satisfies? Area 5) (map->Rect {:w 1 :h 2})])",
    "(deftype Box [v]) (let [x 2 r (reify IFn (-invoke [_ y] (+ x y)))]
       (pr-str [(.-v (Box. 1)) (r 3) ((fn [& xs] (count xs)) 1 2)]))",
    r#"(try (assert (= 1 2) "no") (catch :default e (ex-message e)))"#,
];

#[test]
fn advanced_output_embeds_exactly_the_units_its_runtime_reads_reach() {
    let manifest = manifest();
    for source in PROGRAMS {
        let advanced = prepared(source, OptimizationLevel::Advanced);
        let report = advanced.retention();
        assert_eq!(report.level, OptimizationLevel::Advanced);
        assert_eq!(report.embedding, RuntimeEmbedding::Slice, "{source}");
        let js = advanced.emit_js();
        let units = report
            .roots
            .iter()
            .map(|root| (root.unit, root.root_use()))
            .collect::<Vec<_>>();
        for root in &report.roots {
            assert!(root.name.direct, "{source}: {}", root.name);
            assert_eq!(manifest.unit_of(root.name.binding), Some(root.unit));
            assert_eq!(
                js.contains(&root.name.to_string()),
                root.read(),
                "{source}: {}",
                root.name
            );
        }
        // No slice keeps the `core` hub.
        assert!(
            !report
                .units
                .iter()
                .any(|unit| unit.name == "core" || unit.name == "core.seal"),
            "{source}"
        );
        let kept = kept(&units);
        assert_eq!(
            report
                .units
                .iter()
                .map(|unit| unit.unit)
                .collect::<Vec<_>>(),
            (0..kept.len())
                .filter(|&index| kept[index])
                .map(UnitId)
                .collect::<Vec<_>>(),
            "{source}"
        );
        let mut bindings = Vec::new();
        for root in report.roots.iter().filter(|root| root.read()) {
            if !bindings.contains(&root.name.binding) {
                bindings.push(root.name.binding);
            }
        }
        let (declaration, factory) = slice(&units, &bindings);
        // The runtime text holds the key's placeholder, which the output
        // writer replaces (docs/value-layout.md, section 1).
        let unkeyed = light_cljs::runtime_key::unkeyed(&js);
        assert!(
            unkeyed.contains(&declaration),
            "{source}: the output embeds the slice"
        );
        // Outside the runtime, Advanced output reads it only directly.
        assert!(
            !unkeyed.replacen(&declaration, "", 1).contains("rt."),
            "{source}"
        );
        // Counted as written, with the key (docs/value-layout.md, section 1).
        assert_eq!(
            report.runtime_bytes,
            light_cljs::runtime_key::written_len(factory.trim())
        );
        let whole = prepared(source, OptimizationLevel::Prepare).emit_js();
        assert!(
            light_cljs::runtime_key::unkeyed(&whole).contains(RUNTIME.trim()),
            "{source}"
        );
        assert!(js.len() < whole.len(), "{source}");
        let none = execute(&format!(
            "console.log({});",
            prepared(source, OptimizationLevel::None).emit_js()
        ));
        assert_eq!(
            execute(&format!("console.log({js});")),
            none,
            "{source}: readable advanced prints what none prints"
        );
        assert_eq!(
            execute(&format!(
                "console.log({});",
                terse(source, OptimizationLevel::Advanced)
            )),
            none,
            "{source}: advanced prints what none prints"
        );
    }
}

#[test]
fn bundler_modules_embed_the_same_slice() {
    for source in PROGRAMS {
        for options in [
            ApplicationOptions::new(OptimizationLevel::Advanced),
            readable(OptimizationLevel::Advanced),
        ] {
            let advanced = prepare_application(&program(source), options);
            // Each output's key is its own text's: compared as written
            // with the placeholder.
            let js = light_cljs::runtime_key::unkeyed(&advanced.emit_js());
            let module = light_cljs::runtime_key::unkeyed(&advanced.emit_esm());
            if !js.contains("=(()=>{\"use strict\";") {
                assert_eq!(module, format!("{};\n", js.trim_end()), "{source}");
            } else {
                // A terse module writes the slice's units in a function
                // around the program's own rather than the expression's
                // factory and its binding list (light-cljs-1062), and prints
                // what the expression prints.
                assert!(
                    module.starts_with("(()=>{")
                        && module.contains("return(()=>{")
                        && !module.contains("\"use strict\""),
                    "{module}"
                );
                let module = format!("export default {module}");
                let printed = execute(&format!(
                    "import(\"data:text/javascript,\" + encodeURIComponent({module:?})).then((m) => console.log(m.default));"
                ));
                assert_eq!(printed, execute(&format!("console.log({js});")), "{source}");
            }
        }
    }
}

#[test]
fn levels_below_advanced_embed_the_whole_runtime_and_programs_without_reads_none() {
    let manifest = manifest();
    for level in [OptimizationLevel::None, OptimizationLevel::Prepare] {
        let application = prepared("(+ 1 2)", level);
        let report = application.retention();
        assert_eq!(report.embedding, RuntimeEmbedding::Whole);
        assert_eq!(report.units.len(), manifest.units.len());
        assert_eq!(
            report.runtime_bytes,
            light_cljs::runtime_key::written_len(RUNTIME.trim())
        );
        assert!(light_cljs::runtime_key::unkeyed(&application.emit_js()).contains(RUNTIME.trim()));
        // Units no root reaches are embedded only because the runtime is whole.
        let roots = report
            .roots
            .iter()
            .map(|root| (root.unit, root.root_use()))
            .collect::<Vec<_>>();
        let kept = kept(&roots);
        for unit in &report.units {
            assert_eq!(unit.root.is_some(), kept[unit.unit.0], "{}", unit.name);
        }
        assert!(report.units.iter().any(|unit| unit.root.is_none()));
        assert!(report.to_string().contains("whole runtime"));
    }
    for level in OptimizationLevel::ALL {
        let application = prepared("(js/console.log (if (js/Math.random) 1 2))", level);
        let report = application.retention();
        assert_eq!(report.embedding, RuntimeEmbedding::None, "{level}");
        assert!(report.roots.is_empty() && report.units.is_empty());
        assert_eq!(report.runtime_bytes, 0);
        assert!(!application.emit_js().contains("const rt ="));
        assert_eq!(
            report.to_string(),
            format!("{level}: no runtime embedded\n")
        );
    }
}

#[test]
fn retention_attributes_each_unit_to_the_first_root_and_its_source_span() {
    let manifest = manifest();
    // `*ns*` reaches reflection, so the output registers its namespaces. The
    // length is no constant, so `mod` is called (light-cljs-214).
    let source = r#"#js {"a" 1} (mod 7 (.-length "ab")) *ns*"#;
    let report = prepared(source, OptimizationLevel::Advanced).retention();
    let expression = |text: &str| {
        let start = source.find(text).unwrap();
        (start, start + text.len())
    };
    let roots = report
        .roots
        .iter()
        .map(|root| {
            let site = match &root.demand {
                Demand::Expression {
                    source_index, span, ..
                } => {
                    assert_eq!(*source_index, 0);
                    Some((span.start, span.end))
                }
                Demand::NamespaceRegistration => None,
            };
            (root.name, site)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        roots,
        [
            (
                RuntimeName::direct("jsObject", None),
                Some(expression(r#"#js {"a" 1}"#))
            ),
            (RuntimeName::direct("mod", None), Some(expression("mod"))),
            (
                RuntimeName::direct("coreCells", Some("currentNs")),
                Some(expression("*ns*"))
            ),
            // Every slice registers the build's key.
            (RuntimeName::direct("runtimeKey", None), None),
            (RuntimeName::direct("registerReaderNamespace", None), None),
            (RuntimeName::direct("theNs", None), None),
            (RuntimeName::direct("symbol", None), None),
        ]
    );
    // `jsObject` alone keeps its own unit; every later root adds the units of
    // its closure that earlier roots do not reach: `*ns*` its cell object, the
    // namespace registration the registry and the symbol machinery.
    let attributed = |root: usize| {
        report
            .units
            .iter()
            .filter(|unit| unit.root == Some(root))
            .map(|unit| unit.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(attributed(0), ["jsObject"]);
    // `mod` is a unit of its own.
    assert_eq!(attributed(1), ["mod"]);
    let units = report
        .roots
        .iter()
        .map(|root| (root.unit, root.root_use()))
        .collect::<Vec<_>>();
    for root in 1..report.roots.len() {
        let before = kept(&units[..root]);
        let after = kept(&units[..=root]);
        assert_eq!(
            attributed(root),
            manifest
                .units
                .iter()
                .enumerate()
                .filter(|&(index, _)| after[index] && !before[index])
                .map(|(_, unit)| unit.name)
                .collect::<Vec<_>>(),
            "{}",
            report.roots[root].name
        );
    }
    assert!(!attributed(2).is_empty() && !attributed(3).is_empty());
    assert_eq!(
        report.unit_bytes(),
        report.units.iter().map(|unit| unit.bytes).sum::<usize>()
    );

    let table = report.to_string();
    let mut lines = table.lines();
    assert_eq!(
        lines.next().unwrap(),
        format!(
            "advanced: runtime slice, {} of {} units, {} unit bytes, {} runtime bytes",
            report.units.len(),
            manifest.units.len(),
            thousands(report.unit_bytes()),
            thousands(report.runtime_bytes)
        )
    );
    let row = |line: &str| line.split_whitespace().collect::<Vec<_>>().join(" ");
    let rows = table.lines().map(row).collect::<Vec<_>>();
    let unit_bytes = manifest
        .unit(manifest.unit_of("jsObject").unwrap())
        .body_range
        .len();
    for expected in [
        "root units bytes first demanded by".to_owned(),
        format!("rt$jsObject 1 {unit_bytes} source 0, bytes 0..11"),
        "unit bytes root first demanded by".to_owned(),
        format!("jsObject {unit_bytes} rt$jsObject source 0, bytes 0..11"),
    ] {
        assert!(
            rows.contains(&expected),
            "missing row {expected:?}:\n{table}"
        );
    }
    let (start, end) = expression("mod");
    let mod_row = format!(" rt$mod(...) source 0, bytes {start}..{end}");
    assert!(
        rows.iter()
            .any(|row| row.starts_with("rt$theNs ") && row.ends_with(" namespace registration")),
        "{table}"
    );
    assert_eq!(
        rows.iter().filter(|row| row.ends_with(&mod_row)).count(),
        attributed(1).len()
    );
}

fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// Every export the emitter can read, sliced alone, is a runtime factory that
/// evaluates and freezes exactly the requested exports. Exports whose closures
/// are equal share one run.
#[test]
fn the_slice_for_each_export_evaluates_on_its_own() {
    let manifest = manifest();
    let mut groups: Vec<(Vec<bool>, Vec<&str>)> = Vec::new();
    for &export in &manifest.exports.names {
        let kept = manifest.reachable([manifest.unit_of(export).unwrap()]);
        match groups.iter_mut().find(|(group, _)| *group == kept) {
            Some((_, exports)) => exports.push(export),
            None => groups.push((kept, vec![export])),
        }
    }
    assert!(groups.len() > 1);
    for (kept, exports) in &groups {
        let factory = manifest.sliced_text(kept, exports);
        let printed = execute(&format!(
            "const rt = {};\nconsole.log(JSON.stringify([Object.isFrozen(rt), Object.keys(rt), \
             Object.values(rt).every(value => value !== undefined)]));",
            factory.trim()
        ));
        let expected = format!(
            "[true,[{}],true]\n",
            exports
                .iter()
                .map(|name| format!("\"{name}\""))
                .collect::<Vec<_>>()
                .join(",")
        );
        assert_eq!(printed, expected, "{exports:?}");
    }
}

/// The units an `Advanced` report embeds, by name.
fn embedded(application: &PreparedApplication) -> Vec<&'static str> {
    application
        .retention()
        .units
        .iter()
        .map(|unit| unit.name)
        .collect()
}

/// Runs a program at every level and returns what it prints, which must be
/// the same at each.
fn same_at_every_level(source: &str) -> String {
    let printed = OptimizationLevel::ALL.map(|level| {
        let js = terse(source, level);
        execute(&format!("console.log({js});"))
    });
    assert_eq!(printed[0], printed[1], "{source}: prepare");
    assert_eq!(printed[0], printed[2], "{source}: advanced");
    printed[2].clone()
}

/// A core function's variadic arity ABI (`cljs$lang$applyTo` and friends, read
/// by `apply`) is an `install:` unit: kept where the function's value escapes,
/// left out where the program only calls it.
#[test]
fn plain_calls_leave_out_the_variadic_arity_that_escaping_values_keep() {
    // A bit operation chain whose later operand runs code stays a call of
    // the runtime (light-cljs-1020), which evaluates every operand first.
    for (called, applied, install) in [
        (
            "(bit-xor 1 2 (js/Math.abs 4))",
            "(apply bit-xor [1 2 (js/Math.abs 4)])",
            "bitXor.variadic",
        ),
        (
            "(bit-and 1 2 (js/Math.abs 4))",
            "(apply bit-and [1 2 (js/Math.abs 4)])",
            "bitAnd.variadic",
        ),
        (
            "(bit-or 1 2 (js/Math.abs 4))",
            "(apply bit-or [1 2 (js/Math.abs 4)])",
            "bitOr.variadic",
        ),
    ] {
        let call = prepared(called, OptimizationLevel::Advanced);
        let report = call.retention();
        let root = &report.roots[0];
        assert_eq!(root.root_use(), RootUse::Call, "{called}");
        assert!(report.to_string().contains(&format!("{}(...)", root.name)));
        assert!(!embedded(&call).contains(&install), "{called}");
        // The call keeps its own unit and helpers (`bitOperation`,
        // `numericFold`) and the key's registration (`runtimeKey`), and
        // nothing else: without reflection there is no namespace
        // registration.
        assert!(report.units.len() <= 4, "{called}:\n{report}");
        let apply = prepared(applied, OptimizationLevel::Advanced);
        assert!(embedded(&apply).contains(&install), "{applied}");
        assert_eq!(
            same_at_every_level(called),
            same_at_every_level(applied),
            "{called}"
        );
    }
    // Calls of `+` and `<` (light-cljs-210) and of the bit operations
    // (light-cljs-1020) are JavaScript operators at `Advanced` and read no
    // runtime; their values keep the install.
    for (called, applied, install) in [
        ("(+ 1 2 3)", "(apply + [1 2 3])", "add.variadic"),
        ("(< 1 2 3)", "(apply < [1 2 3])", "less.variadic"),
        (
            "(bit-xor 1 2 4)",
            "(apply bit-xor [1 2 4])",
            "bitXor.variadic",
        ),
        (
            "(bit-and 1 2 4)",
            "(apply bit-and [1 2 4])",
            "bitAnd.variadic",
        ),
        ("(bit-or 1 2 4)", "(apply bit-or [1 2 4])", "bitOr.variadic"),
    ] {
        let call = prepared(called, OptimizationLevel::Advanced);
        assert_eq!(
            call.retention().embedding,
            RuntimeEmbedding::None,
            "{called}"
        );
        let apply = prepared(applied, OptimizationLevel::Advanced);
        assert!(embedded(&apply).contains(&install), "{applied}");
        assert_eq!(
            same_at_every_level(called),
            same_at_every_level(applied),
            "{called}"
        );
    }
    // A value read keeps the install; here the host reads the ABI.
    let source = "(let [f +] (.-cljs$lang$maxFixedArity f))";
    assert!(embedded(&prepared(source, OptimizationLevel::Advanced)).contains(&"add.variadic"));
    assert_eq!(same_at_every_level(source), "2\n");
}

/// `extendType` patches the core protocol dispatcher it finds by key, so an
/// `extend-type` of a core protocol method keeps that dispatcher even where
/// nothing calls it: the runtime's generic dispatch reads the patch. Without
/// it, `reduce` with an init would find no 3-arity method and throw.
#[test]
fn extended_core_protocols_keep_their_dispatchers() {
    let source = "(extend-type number IReduce (-reduce [n f] [:two n]))
                  (pr-str [(reduce + 0 5) (reduce + 5)])";
    let advanced = prepared(source, OptimizationLevel::Advanced);
    let report = advanced.retention();
    let kept = report
        .roots
        .iter()
        .find(|root| root.name.binding == "reduceProtocol")
        .unwrap_or_else(|| panic!("{report}"));
    assert!(!kept.read());
    assert!(report.to_string().contains("(rt$reduceProtocol)"));
    let js = advanced.emit_js();
    assert!(js.contains("coreMethod(\"IReduce/-reduce\""));
    assert!(!js.contains("rt$reduceProtocol"));
    assert_eq!(same_at_every_level(source), "[[:two 5] [:two 5]]\n");
}

/// light-cljs-1052: an `extend-type` or `extend-protocol` of a runtime class
/// makes no value of it. Where nothing else keeps the class whole, the slice
/// keeps only its prototype, which `extendType` writes onto and whose kind it
/// reads (its type units), and none of its slots or the helpers only they
/// reach. A program that can make a value of the class, by a core function,
/// a constant, a macro's constant or the reader, keeps the slots, and the
/// extension's method applies to the value.
#[test]
fn a_runtime_class_only_extended_keeps_its_prototype_alone() {
    let extension = "(defprotocol P (p [x]))
                     (defmacro built [] (list 'sorted-set 2 1))
                     (defmacro literal [] (sorted-set 2 1))
                     (extend-protocol P
                       cljs.core/PersistentTreeSet (p [s] [:tree (count s) (first s)])
                       default (p [_] :other))";
    // The operations that dispatch to the slots below.
    let uses = "[(p #{2 1}) (p [1]) (count #{1 2}) (first #{3}) (contains? #{1} 1)
                 (= #{1} #{1}) (hash #{1}) (str #{4}) (satisfies? P #{1}) (satisfies? P [1])]";
    let slots = [
        "TreeSetCell.members",
        "TreeSetCell.seq",
        "TreeSetCell.count",
        "TreeSetCell.lookup",
        "treeSetConstructor.equivSlot",
        "treeSetConstructor.hashSlot",
    ];
    let prototype = [
        "treeSetConstructor",
        "treeSetConstructor.type",
        "TreeSetCell.type",
    ];
    // A sorted set a macro returns is a set literal, as upstream reads it:
    // a hash set.
    let source = format!("{extension} (pr-str [(p (literal)) {uses}])");
    let extended = prepared(&source, OptimizationLevel::Advanced);
    let report = extended.retention();
    let root = report
        .roots
        .iter()
        .find(|root| root.name.binding == "treeSetConstructor")
        .unwrap_or_else(|| panic!("{report}"));
    assert_eq!(root.root_use(), RootUse::Extend);
    assert!(
        report
            .to_string()
            .contains("rt$treeSetConstructor (extended)")
    );
    let units = embedded(&extended);
    for kept in prototype {
        assert!(units.contains(&kept), "{kept}:\n{report}");
    }
    for left_out in slots {
        assert!(!units.contains(&left_out), "{left_out}:\n{report}");
    }
    assert_eq!(
        same_at_every_level(&source),
        "[:other [:other :other 2 3 true true 1978132887 \"#{4}\" true true]]\n"
    );
    // A value of the class, however the program makes it, keeps them all.
    for (built, answer) in [
        ("(sorted-set 2 1)", "[:tree 2 1]"),
        ("(into (sorted-set) [3 1 2])", "[:tree 3 1]"),
        ("(disj (sorted-set-by > 1 2 3) 2)", "[:tree 2 3]"),
        ("(built)", "[:tree 2 1]"),
        (
            "(cljs.core/PersistentTreeSet. nil (sorted-map 5 nil) nil)",
            "[:tree 1 5]",
        ),
    ] {
        let source = format!("{extension} (pr-str [(p {built}) {uses}])");
        let units = embedded(&prepared(&source, OptimizationLevel::Advanced));
        for kept in slots.iter().chain(&prototype) {
            assert!(units.contains(kept), "{kept}: {built}");
        }
        assert_eq!(
            same_at_every_level(&source),
            format!("[{answer} [:other :other 2 3 true true 1978132887 \"#{{4}}\" true true]]\n"),
            "{built}"
        );
    }
    // So does a read of the class as a value other than to extend it.
    let read =
        format!("{extension} (pr-str [(some? (.-prototype cljs.core/PersistentTreeSet)) {uses}])");
    let units = embedded(&prepared(&read, OptimizationLevel::Advanced));
    for kept in slots {
        assert!(units.contains(&kept), "{kept}");
    }
}

/// light-cljs-1052, for every runtime class: extending one that the program
/// never builds leaves the answers for the values it does build as they
/// were, among them values of classes the class shares a prototype or a
/// kind with, and the extension applies wherever one of its values comes
/// from a constant, a macro or the reader.
#[test]
fn extending_runtime_classes_keeps_the_answers_of_every_value() {
    let values = "(into [nil 1 :k 'k [1] {:a 1} #{1} (list 1) (seq [1 2]) (range 3) (map inc [1])
                         (subvec [1 2] 1) (first {:a 1}) (atom 1) (sorted-map 1 2)
                         (seq (sorted-map 1 2)) (transient []) (volatile! 1) (delay 1) (reduced 1)
                         (ex-info \"x\" {}) (zipmap (range 20) (range 20)) (read-string \"#{3}\")
                         (read-string \"[4]\")]
                        (constants))";
    for class in [
        "PersistentTreeSet",
        "PersistentTreeMap",
        "PersistentHashSet",
        "PersistentHashMap",
        "PersistentQueue",
        "MapEntry",
        "Subvec",
        "MultiFn",
        "UUID",
        "Keyword",
        "Symbol",
        "PersistentVector",
        "ExceptionInfo",
        "TransientVector",
        "Delay",
        "Atom",
    ] {
        let source = format!(
            "(defprotocol P (p [x]))
             (defmacro constants [] [:mk (list 'quote 'ms) #{{5}} (list 'quote [8])])
             (extend-protocol P cljs.core/{class} (p [_] :extended) default (p [_] :other))
             (let [values {values}]
               (pr-str (map p values) (map #(satisfies? P %) values)))"
        );
        let printed = same_at_every_level(&source);
        let extended = printed.matches(":extended").count();
        let expected = match class {
            "PersistentHashSet" | "PersistentVector" => 3,
            "Keyword" | "Symbol" => 2,
            "PersistentTreeMap" | "PersistentHashMap" | "MapEntry" | "Subvec" | "ExceptionInfo"
            | "TransientVector" | "Delay" | "Atom" => 1,
            _ => 0,
        };
        assert_eq!(extended, expected, "{class}: {printed}");
    }
}

/// light-cljs-1052, from the Sol review: a class kept for its prototype
/// keeps the effect that defines it, `MapEntryType.vector`, which waits for
/// `makeVector` and assigns the class (without it the type unit read the
/// prototype of an undefined class as the output loaded), and drops its
/// members, `Eduction.members` (marked `values`), which a value brings back.
#[test]
fn a_class_kept_for_its_prototype_keeps_its_definition_and_drops_its_members() {
    let source = "(defprotocol P (p [x]))
                  (extend-protocol P cljs.core/MapEntry (p [_] 1) default (p [_] 2))
                  (pr-str [(p [3]) (p 4)])";
    let units = embedded(&prepared(source, OptimizationLevel::Advanced));
    assert!(units.contains(&"MapEntryType.vector") && units.contains(&"MapEntryType.type"));
    assert!(!units.contains(&"MapEntryType.nth"), "a slot");
    assert_eq!(same_at_every_level(source), "[2 2]\n");
    let extension = "(defprotocol P (p [x]))
                     (extend-protocol P cljs.core/Eduction (p [_] :eduction) default (p [_] :other))";
    let only = format!("{extension} (pr-str [(p 1) (p [1])])");
    let units = embedded(&prepared(&only, OptimizationLevel::Advanced));
    assert!(units.contains(&"Eduction.kind") && !units.contains(&"Eduction.members"));
    assert_eq!(same_at_every_level(&only), "[:other :other]\n");
    let built = format!(
        "{extension} (pr-str [(p (eduction (map inc) [1])) (vec (eduction (map inc) [1]))])"
    );
    assert!(embedded(&prepared(&built, OptimizationLevel::Advanced)).contains(&"Eduction.members"));
    assert_eq!(same_at_every_level(&built), "[:eduction [2]]\n");
}

/// light-cljs-1052: every runtime class `cljs.core` names, extended alone by
/// a program that builds other values, loads and answers as below
/// `:advanced`; a name that is no type (a protocol) fails to extend alike.
#[test]
fn every_runtime_class_extended_alone_answers_at_every_level() {
    let mut names = light_cljs::CoreFnId::ALL
        .iter()
        .map(|core| core.operation().name)
        .filter(|name| name.starts_with(|c: char| c.is_ascii_uppercase()))
        .collect::<Vec<_>>();
    names.sort_unstable();
    names.dedup();
    assert!(names.len() > 40, "{names:?}");
    for name in names {
        let source = format!(
            "(defprotocol P (p [x]))
             (def extended
               (try (extend-protocol P cljs.core/{name} (p [_] :extended)) :extended
                    (catch :default _ :no-type)))
             (extend-protocol P default (p [_] :other))
             (pr-str [extended (p 1) (p [3]) (p {{:a 1}}) (p :k) (p (seq [1 2])) (= [1] (list 1))
                      (count #{{1 2}}) (str (range 3)) (first {{:b 2}})])"
        );
        same_at_every_level(&source);
    }
}

/// A builtin type's prototype setup, members and static fields are effects of
/// its constructor: a program keeps those of the types it can construct.
#[test]
fn builtin_type_members_travel_with_their_constructors() {
    let vector = prepared("[1 2 3]", OptimizationLevel::Advanced);
    let units = embedded(&vector);
    for kept in ["PersistentVectorValue", "PersistentVectorValue.type"] {
        assert!(units.contains(&kept), "{kept}");
    }
    // The upstream fields only where the program names one (light-cljs-238),
    // and the statics only where it names one or reads an empty literal
    // (light-cljs-247).
    for left_out in [
        "PersistentVectorValue.fields",
        "typeStatics",
        "PersistentVectorValue.statics",
        "Eduction.members",
        "UUIDType",
        "TransientVectorType",
        "Delay",
        "ChunkBuffer.fields",
    ] {
        assert!(!units.contains(&left_out), "{left_out}");
    }
    let source = "(pr-str [(.-EMPTY cljs.core/PersistentVector) (.-cnt [1 2]) \
                  (.-arr (array-map :a 1)) (.-val (reduced 3)) (.-ns 'a/b) @(delay 4) \
                  (vec (eduction (map inc) [1 2])) (persistent! (conj! (transient []) 1)) \
                  (.indexOf (list 1 2 3) 3) (vec (js/Array.from (range 3))) \
                  (cljs.core/PersistentHashMap.fromArrays #js [:k] #js [1])])";
    assert_eq!(
        same_at_every_level(source),
        "[[] 2 #js [:a 1] 3 \"a\" 4 [2 3] [1] 2 [0 1 2] {:k 1}]\n"
    );
    let named = embedded(&prepared(source, OptimizationLevel::Advanced));
    for kept in [
        "member_cnt",
        "PersistentVectorValue.fields",
        "typeStatics",
        "PersistentVectorValue.statics",
        "PersistentHashMapValue.statics",
        "member_fromArrays",
        "PersistentHashMapValue.fromArrays",
    ] {
        assert!(named.contains(&kept), "{kept}");
    }
    // Each member and other static only where the program names it
    // (light-cljs-1077): this one names no vector's `meta` nor `tail`, and
    // no `HASHMAP_THRESHOLD`.
    for left_out in [
        "PersistentVectorValue.metaField",
        "member_tail",
        "PersistentArrayMapValue.threshold",
    ] {
        assert!(!named.contains(&left_out), "{left_out}");
    }
    let empty = embedded(&prepared(
        "(js/console.log [] {})",
        OptimizationLevel::Advanced,
    ));
    for statics in [
        "typeStatics",
        "PersistentVectorValue.statics",
        "PersistentArrayMapValue.statics",
    ] {
        assert!(empty.contains(&statics), "{statics}");
    }
    assert!(!empty.contains(&"PersistentArrayMapValue.threshold"));
}

#[test]
fn two_file_size_report_attributes_both_halves_to_their_own_sources() {
    let dir = crate::temp_dir::TempDir::new("cljs-two-file-size-report");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let foo_cljc = "\
(ns foo)
;; padding so cljc byte offsets are distinct from foo.cljs
(defn cljc-fn [x]
  (mod x (.-length \"ab\")))
";
    let foo_cljs = "\
(ns foo)
(defn rt-fn [x]
  (max x (.-length \"abc\")))
";
    let feat_cljc = "\
(ns feat)
;; padding in feat.cljc
(def cljc-val (mod 9 (.-length \"xy\")))
";
    let feat_cljs = "\
(ns feat)
(def rt-val (max 3 (.-length \"xyz\")))
(defn go [] (+ cljc-val rt-val))
";
    let app_cljs = "\
(ns app (:require [foo] [light.lazy :as lazy]))
(def loader (lazy/loadable feat/go))
(js/console.log (foo/cljc-fn 7) (foo/rt-fn 2) loader)
";
    std::fs::write(src.join("foo.cljc"), foo_cljc).unwrap();
    std::fs::write(src.join("foo.cljs"), foo_cljs).unwrap();
    std::fs::write(src.join("feat.cljc"), feat_cljc).unwrap();
    std::fs::write(src.join("feat.cljs"), feat_cljs).unwrap();
    std::fs::write(src.join("app.cljs"), app_cljs).unwrap();

    let (program, files) = light_cljs::compiler::analyze_namespace_entry_with_sources(
        "app",
        &[src],
        &mut light_cljs::MacroHost::new(),
        Default::default(),
        &mut Vec::new(),
    )
    .expect("two-file program analyzes");

    let prepared = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );

    // 1. Single-file `--size-report` (`RetentionReport::roots`).
    let report = prepared.retention();
    let report_text = report.to_string();
    let check_root = |name: &'static str, expected_file: &str, expected_slice: &str| {
        let root = report
            .roots
            .iter()
            .find(|r| r.name == RuntimeName::direct(name, None))
            .unwrap_or_else(|| panic!("missing root {name} in:\n{report_text}"));
        let Demand::Expression {
            source_index, span, ..
        } = &root.demand
        else {
            panic!(
                "expected expression demand for {name}, got {:?}",
                root.demand
            );
        };
        let (path, text) = &files[*source_index];
        assert!(
            path.ends_with(expected_file),
            "root {name} mapped to source {source_index} ({}), expected {expected_file}\n{report_text}",
            path.display()
        );
        assert_eq!(
            &text[span.clone()],
            expected_slice,
            "root {name} span {span:?} in {}",
            path.display()
        );
        assert!(
            report_text.contains(&format!(
                "source {source_index}, bytes {}..{}",
                span.start, span.end
            )),
            "report missing formatted demand for {name}:\n{report_text}"
        );
    };
    check_root("mod", "foo.cljc", "mod");
    check_root("max", "foo.cljs", "max");

    // 2. Chunked `--size-report` (`ChunkedRetention::definitions` and `roots`).
    let (_, chunk_report) = prepared.emit_chunks_reported();
    let chunk_report = chunk_report.expect("chunked build produces ChunkedRetention");
    let chunk_text = chunk_report.to_string();
    let all_defs: Vec<_> = chunk_report
        .chunks
        .iter()
        .flat_map(|c| c.definitions.iter())
        .collect();
    for (def_name, expected_file) in [("feat/cljc-val", "feat.cljc"), ("feat/rt-val", "feat.cljs")]
    {
        let def = all_defs
            .iter()
            .find(|d| d.name == def_name)
            .unwrap_or_else(|| panic!("missing definition {def_name} in:\n{chunk_text}"));
        let Demand::Expression {
            source_index, span, ..
        } = &def.demand.1
        else {
            panic!(
                "expected expression demand for {def_name}: {:?}",
                def.demand
            );
        };
        let (path, text) = &files[*source_index];
        assert!(
            path.ends_with(expected_file),
            "definition {def_name} mapped to source {source_index} ({}), expected {expected_file}\n{chunk_text}",
            path.display()
        );
        assert!(
            text[span.clone()].contains(def_name.split('/').nth(1).unwrap()),
            "definition {def_name} span {span:?} in {} sliced {:?}",
            path.display(),
            &text[span.clone()]
        );
    }
}

/// light-cljs-1201: extending only program-defined protocols (`extend-type`,
/// `extend-protocol`, `specify!`, `specify`) at `Advanced` uses the slim
/// `extendUserHost` / `extendUserType` / `installUserMethods` helpers instead
/// of `extendType` / `extendInstance`, dropping core-protocol patching,
/// `hostExt`, `installMethods`, `ifnPrototype`, and sequence/core-dispatch
/// hooks while preserving exact semantics across every target and protocol
/// shape.
#[test]
fn user_only_extend_type_drops_core_protocol_patching_units() {
    const FORBIDDEN_CORE_PATCHING: &[&str] = &[
        "extendType",
        "extendInstance",
        "installMethods",
        "coreProtocolNames",
        "coreProtocolsByName",
        "extendedMethod",
        "externalMethod",
        "protocolHooks.external",
        "protocolHooks.programMethod",
        "protocolHooks.satisfies",
        "protocolHooks.implements",
        "builtinCoreImplementation",
        "isCoreExtension",
        "markSeqSlot",
        "hostExt",
        "ifnPrototype",
        "ifnInvokeEntry",
    ];

    // 1. Host-type targets (`nil`, `default`, `object`, `number`, `string`,
    // `boolean`, `array`, `function`), multi-arity methods, wrong-arity error,
    // and static `satisfies?` / `implements?`.
    let host_only = r#"
        (defprotocol Describe
          (desc [x] [x tag]))
        (extend-protocol Describe
          nil
          (desc ([_] "nil") ([_ t] (str t ":nil")))
          number
          (desc ([n] (str "num:" n)) ([n t] (str t ":" (+ n 1))))
          string
          (desc ([s] (str "str:" s)) ([s t] (str t ":" s)))
          boolean
          (desc ([b] (str "bool:" b)) ([b t] (str t ":" b)))
          array
          (desc ([a] (str "arr:" (.-length a))) ([a t] (str t ":" (.-length a))))
          function
          (desc ([f] (str "fn:" (f 3))) ([f t] (str t ":" (f 4))))
          object
          (desc ([o] (str "obj:" (.-k o))) ([o t] (str t ":" (.-k o))))
          default
          (desc ([x] (str "def:" x)) ([x t] (str t ":" x))))
        (let [bad-arity (try (desc 1 "a" "b") (catch :default e (.-message e)))]
          (js/JSON.stringify
            #js [(desc nil) (desc nil "t")
                 (desc 5) (desc 5 "n")
                 (desc "hi") (desc "hi" "s")
                 (desc true) (desc false "b")
                 (desc #js [1 2]) (desc #js [1] "a")
                 (desc #(+ % 1)) (desc #(+ % 1) "f")
                 (desc #js {:k 9}) (desc #js {:k 9} "o")
                 (satisfies? Describe 5) (implements? Describe 5)
                 (satisfies? Describe nil) (implements? Describe nil)
                 (satisfies? Describe #js {:k 1}) (implements? Describe #js {:k 1})
                 (.includes bad-arity "Invalid arity")]))
    "#;
    let host_prepared = prepared(host_only, OptimizationLevel::Advanced);
    let host_units = embedded(&host_prepared);
    assert!(
        host_units.contains(&"extendUserHost"),
        "expected extendUserHost:\n{}",
        host_prepared.retention()
    );
    assert!(!host_units.contains(&"extendUserType"));
    assert!(!host_units.contains(&"installUserMethods"));
    for unit in FORBIDDEN_CORE_PATCHING {
        assert!(
            !host_units.contains(unit),
            "host-only user extend-protocol should drop `{unit}`:\n{}",
            host_prepared.retention()
        );
    }
    for seq_unit in ["seqOf", "firstOf", "restSeq", "nthOf", "countOf"] {
        assert!(
            !host_units.contains(&seq_unit),
            "host-only user extend-protocol should drop `{seq_unit}`:\n{}",
            host_prepared.retention()
        );
    }
    same_at_every_level(host_only);

    // 1b. `:extend-via-metadata true` with host-type extension.
    let via_meta = r#"
        (defprotocol MetaProto
          :extend-via-metadata true
          (mp [x] [x tag]))
        (extend-protocol MetaProto
          nil (mp ([_] "nil") ([_ t] (str t ":nil")))
          default (mp ([x] (str "def:" x)) ([x t] (str t ":" x))))
        (let [m (with-meta {:a 1} {`mp (fn ([_] "meta") ([_ t] (str "meta:" t)))})]
          (pr-str [(mp nil) (mp 5 "n") (mp m) (mp m "t")]))
    "#;
    let via_meta_prepared = prepared(via_meta, OptimizationLevel::Advanced);
    let via_meta_units = embedded(&via_meta_prepared);
    assert!(via_meta_units.contains(&"extendUserHost"));
    for unit in [
        "extendType",
        "installMethods",
        "coreProtocolNames",
        "extendedMethod",
        "protocolHooks.satisfies",
        "protocolHooks.external",
        "isCoreExtension",
        "markSeqSlot",
    ] {
        assert!(
            !via_meta_units.contains(&unit),
            "via-metadata user extend-protocol should drop `{unit}`:\n{}",
            via_meta_prepared.retention()
        );
    }
    same_at_every_level(via_meta);

    // 2. Constructor targets (`js/Object`, `js/Error`, `js/Array`, `Atom`,
    // `js/String`), marker protocols (0 methods), return values of
    // `extend-type`, runtime-computed targets (string, constructor, and
    // invalid target throwing TypeError), `set!`-replaced core binding target,
    // `set!`-replaced protocol method Var, and `specify!` / `specify`.
    let ctor_and_instance = r#"
        (defprotocol Tag)
        (defprotocol Val (val-of [x]))
        (defprotocol Mut (mut-fn [x]))
        (def tag-ctor-ret (some? (extend-type js/Array Tag)))
        (def tag-host-ret (extend-type number Tag))
        (def empty-ret (extend-type js/Date))
        (extend-protocol Val
          js/Object (val-of [o] (str "obj:" (.-v o)))
          js/Error (val-of [e] (str "err:" (.-message e)))
          js/String (val-of [s] (str "str:" s))
          Atom (val-of [a] (str "atom:" @a)))
        (defn extend-dynamic [t label]
          (extend-type t Val (val-of [x] (str label ":" x))))
        (extend-dynamic "boolean" "dyn-bool")
        (let [Ctor (fn [x] (this-as this (set! (.-x this) x)))]
          (extend-type Ctor Val (val-of [this] (str "dyn-ctor:" (.-x this))))
          (def dyn-inst (Ctor. 77)))
        (def bad-target-err
          (try (extend-dynamic 42 "bad")
               (catch :default e (instance? js/TypeError e))))
        ;; Replaced core binding pointing to a host type string at runtime.
        (let [saved cljs.core/Volatile]
          (set! cljs.core/Volatile "number")
          (extend-type Volatile Val (val-of [n] (str "replaced-core:" (+ n 10))))
          (set! cljs.core/Volatile saved))
        ;; Replaced user protocol method Var before extend-type.
        (def custom-mut (fn [x] (str "custom:" x)))
        (set! mut-fn custom-mut)
        (extend-type number Mut (mut-fn [n] (str "mut:" n)))
        ;; specify! on user protocol only (non-enumerable slots).
        (def spec-obj (specify! #js {:v 1} Val (val-of [o] (str "spec:" (.-v o))) Tag))
        (def obj-keys (js/Object.keys #js {:a 1}))
        (js/JSON.stringify
          #js [tag-ctor-ret tag-host-ret empty-ret
               (satisfies? Tag #js []) (implements? Tag #js [])
               (satisfies? Tag 1) (implements? Tag 1)
               (satisfies? Tag spec-obj) (implements? Tag spec-obj)
               (val-of #js {:v 3})
               (val-of (js/Error. "boom"))
               (val-of "abc")
               (val-of (atom 9))
               (val-of true)
               (val-of dyn-inst)
               bad-target-err
               (val-of 5)
               (= (js* "typeof ~{}" (aget custom-mut "number")) "function")
               ((aget custom-mut "number") 8)
               (val-of spec-obj)
               (.-length obj-keys)])
    "#;
    let ctor_prepared = prepared(ctor_and_instance, OptimizationLevel::Advanced);
    let ctor_units = embedded(&ctor_prepared);
    assert!(ctor_units.contains(&"extendUserType"));
    assert!(ctor_units.contains(&"installUserMethods"));
    assert!(ctor_units.contains(&"extendUserHost"));
    for unit in FORBIDDEN_CORE_PATCHING {
        if *unit == "hostExt" {
            // `atom` / `deref` keeps `hostExt` independently of `extendType`.
            continue;
        }
        assert!(
            !ctor_units.contains(unit),
            "user-only constructor/instance extend-type should drop `{unit}`:\n{}",
            ctor_prepared.retention()
        );
    }
    same_at_every_level(ctor_and_instance);

    // 3. Dynamic `satisfies?` and `implements?` with a user protocol held in
    // a local variable (exercises `satisfies` / `implementsProtocol` directly).
    let dynamic_pred = r#"
        (defprotocol DynTag)
        (extend-protocol DynTag
          js/Array
          nil
          default)
        (let [p DynTag]
          (pr-str [(satisfies? p #js []) (implements? p #js [])
                   (satisfies? p nil) (implements? p nil)
                   (satisfies? p 42) (implements? p 42)]))
    "#;
    let dyn_prepared = prepared(dynamic_pred, OptimizationLevel::Advanced);
    let dyn_units = embedded(&dyn_prepared);
    assert!(dyn_units.contains(&"extendUserType"));
    assert!(!dyn_units.contains(&"extendType"));
    assert!(!dyn_units.contains(&"installMethods"));
    assert!(!dyn_units.contains(&"protocolHooks.satisfies"));
    assert!(!dyn_units.contains(&"extendedMethod"));
    same_at_every_level(dynamic_pred);
}

/// light-cljs-1201 keep-direction coverage: extending any core protocol, core
/// marker protocol, `IFn`, `Object`, mixed user+core extension, reading a core
/// protocol/dispatcher as a value, replacing `satisfies?`, or writing a core
/// protocol slot directly must keep full `extendType` / `extendInstance` and
/// match the `None` oracle.
#[test]
fn core_protocol_ifn_object_and_escaped_extensions_keep_extend_type() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "core protocol on host type",
            "(extend-type number ICounted (-count [n] (+ n 100)))
             (pr-str [(count 7) (satisfies? ICounted 7)])",
            "extendType",
        ),
        (
            "core ISeq/ISeqable on host type",
            "(extend-type number
               ISeqable (-seq [n] (when (pos? n) n))
               ISeq (-first [n] n) (-rest [n] (dec n)))
             (pr-str [(first 3) (first (rest 3)) (satisfies? ISeq 3)])",
            "extendType",
        ),
        (
            "core marker protocol with zero methods",
            "(extend-type js/Date ISequential)
             (let [d (js/Date. 0)]
               (pr-str [(sequential? d) (satisfies? ISequential d) (implements? ISequential d)]))",
            "extendType",
        ),
        (
            "IFn extension (fixed and variadic)",
            "(deftype Adder [n])
             (extend-type Adder
               IFn
               (-invoke ([this x] (+ (.-n this) x))
                        ([this x y & more] (+ (.-n this) x y (count more)))))
             (let [a (Adder. 10)]
               (pr-str [(a 5) (a 1 2 3 4) (ifn? a)]))",
            "extendType",
        ),
        (
            "Object method extension",
            "(deftype Label [s])
             (extend-type Label
               Object
               (toString [this] (str \"Label:\" (.-s this)))
               (greet ([this] (.-s this)) ([this who] (str (.-s this) \" \" who))))
             (let [l (Label. \"hi\")]
               (pr-str [(.toString l) (.greet l) (.greet l \"world\")]))",
            "extendType",
        ),
        (
            "mixed user and core protocol in one extend-type",
            "(defprotocol U (u [x]))
             (extend-type number
               U (u [n] (* n 2))
               ICounted (-count [n] n))
             (pr-str [(u 4) (count 4) (satisfies? U 4) (satisfies? ICounted 4)])",
            "extendType",
        ),
        (
            "mixed user and core protocol in specify!",
            "(defprotocol U (u [x]))
             (let [o (specify! #js {}
                       U (u [_] :u)
                       ICounted (-count [_] 42))]
               (pr-str [(u o) (count o) (satisfies? U o) (satisfies? ICounted o)]))",
            "extendInstance",
        ),
        (
            "escaped core protocol mutated via aset",
            "(aset ICounted \"number\" true)
             (aset -count \"number\" (fn [n] (+ n 5)))
             (pr-str [(satisfies? ICounted 3) (count 3)])",
            "extendType",
        ),
        (
            "replaced satisfies? with core protocol",
            "(let [orig satisfies?]
               (set! satisfies? (fn [p x] (orig p x)))
               (pr-str (satisfies? ICounted [1 2])))",
            "extendType",
        ),
    ];

    for &(label, source, expected_unit) in cases {
        let adv = prepared(source, OptimizationLevel::Advanced);
        let units = embedded(&adv);
        assert!(
            units.contains(&expected_unit),
            "{label}: expected `{expected_unit}` in slice:\n{}",
            adv.retention()
        );
        same_at_every_level(source);
    }
}

/// light-cljs-1201: user-only `extend-protocol` produces identical runtime
/// behaviour and drops `extendType` across uncached, cached, parallel `--jobs`,
/// and chunked builds.
#[test]
fn user_only_extend_type_consistent_across_cache_jobs_and_chunks() {
    use light_cljs::analyzer::AnalysisOptions;
    use light_cljs::compile_cache::{CacheOptions, CompileCache};
    use light_cljs::compiler::{EntryRecorders, analyze_namespace_entry_recorded};
    use light_cljs::scheduler::Slots;

    let dir = crate::temp_dir::TempDir::new("cljs-1201-cache-jobs");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        src.join("proto.cljs"),
        "(ns proto)
         (defprotocol Show (show [x]))
         (extend-protocol Show
           nil (show [_] \"nil\")
           number (show [n] (str \"#\" n))
           default (show [x] (str \"?\" x)))",
    )
    .unwrap();
    std::fs::write(
        src.join("feat.cljs"),
        "(ns feat (:require [proto]))
         (defn run [] (proto/show 99))",
    )
    .unwrap();
    std::fs::write(
        src.join("app.cljs"),
        "(ns app (:require [proto] [clojure.core.protocols :as p] [light.lazy :as lazy]))
         (def loader (lazy/loadable feat/run))
         (defn main []
           (js/console.log (proto/show nil) (proto/show 7) (p/nav {:a 1} :a 1) (some? loader)))
         (main)",
    )
    .unwrap();

    let build =
        |jobs: usize, cache_dir: Option<&std::path::Path>| -> (PreparedApplication, String) {
            let mut host = light_cljs::MacroHost::new();
            let options = AnalysisOptions::default();
            let mut cache = cache_dir.map(|dir| {
                CompileCache::open(
                    &CacheOptions {
                        dir: dir.to_path_buf(),
                        ..Default::default()
                    },
                    &host,
                    options,
                    "app",
                )
            });
            let mut warnings = Vec::new();
            let slots = Slots::new(jobs).unwrap();
            let (program, _) = analyze_namespace_entry_recorded(
                "app",
                std::slice::from_ref(&src),
                &mut host,
                options,
                &mut warnings,
                EntryRecorders {
                    cache: cache.as_mut(),
                    slots,
                    ..Default::default()
                },
            )
            .expect("analyze app");
            if let Some(mut cache) = cache {
                cache.finish();
            }
            let prepared = light_cljs::prepare_owned_application_with_slots(
                program,
                ApplicationOptions::new(OptimizationLevel::Advanced),
                slots,
            );
            let js = prepared.emit_js_with_slots(slots);
            (prepared, js)
        };

    let cache_dir = dir.join("cache");
    let (uncached_j1, js_uncached_j1) = build(1, None);
    let (cached_cold_j1, js_cached_cold_j1) = build(1, Some(&cache_dir));
    let (cached_warm_j1, js_cached_warm_j1) = build(1, Some(&cache_dir));
    let (uncached_j4, js_uncached_j4) = build(4, None);
    let (cached_warm_j4, js_cached_warm_j4) = build(4, Some(&cache_dir));

    let expected_stdout = execute(&js_uncached_j1);
    assert_eq!(expected_stdout, "nil #7 1 true\n");
    for (label, built, js) in [
        ("uncached_j1", &uncached_j1, &js_uncached_j1),
        ("cached_cold_j1", &cached_cold_j1, &js_cached_cold_j1),
        ("cached_warm_j1", &cached_warm_j1, &js_cached_warm_j1),
        ("uncached_j4", &uncached_j4, &js_uncached_j4),
        ("cached_warm_j4", &cached_warm_j4, &js_cached_warm_j4),
    ] {
        let units = embedded(built);
        assert!(units.contains(&"extendUserHost"), "{label}");
        assert!(!units.contains(&"extendType"), "{label}");
        assert!(!units.contains(&"coreProtocolNames"), "{label}");
        assert!(!units.contains(&"extendedMethod"), "{label}");
        assert_eq!(execute(js), expected_stdout, "{label} stdout mismatch");
    }

    let (_, chunk_report) = uncached_j1.emit_chunks_reported();
    let chunk_report = chunk_report.expect("chunked report");
    let chunk_text = chunk_report.to_string();
    assert!(
        chunk_text.contains("extendUserHost") && !chunk_text.contains("rt$extendType"),
        "chunked build should use extendUserHost, not extendType:\n{chunk_text}"
    );
}

/// light-cljs-1202: at `Advanced`, `with-meta`, reader metadata (`^{...}`),
/// constant-pooled `Composite::WithMeta`, `vec`, and `set` on provably
/// non-function values route to `collectionWithMeta` and drop `withMeta`,
/// `fnWithMeta`, `MetaFnCell`, and `apply` while preserving exact `None`
/// behaviour (including calling the result of `with-meta`).
#[test]
fn non_function_with_meta_drops_fn_with_meta_and_apply() {
    const FORBIDDEN_FN_META: &[&str] = &[
        "withMeta",
        "fnWithMeta",
        "fnWithMeta.meta",
        "MetaFnCell",
        "apply",
        "applyDirect",
        "applyFixed",
        "applyTo",
        "makeIFn",
        "ifnPrototype",
        "ifnInvokeEntry",
    ];

    // 1. Collection literals, reader metadata (constant-pooled and dynamic),
    // `if` of collections, `vec`/`set` on unknown inputs, nested `with-meta`,
    // `nil`, symbols, and calling results of `with-meta`.
    let collections = r#"
        (defn tag-vec [xs tag]
          (let [v (with-meta (vec xs) {:tag tag})
                v2 (with-meta v {:tag2 tag})
                s (with-meta (set xs) {:s tag})
                branch (with-meta (if (= tag :a) [10 20] [30 40]) {:b tag})
                dyn-reader ^{:dyn tag} [100 200]
                const-reader ^{:const 1} [7 8]
                const-sym ^{:sym true} 'alpha
                m (with-meta {:k 42} {:m 1})
                l (with-meta '(1 2) {:l 1})
                st (with-meta #{:k} {:st 1})
                n (with-meta nil {:n 1})]
            [(meta v) (v 1) (meta v2) (meta s) (s 2)
             (meta branch) (branch 0)
             (meta dyn-reader) (dyn-reader 1)
             (meta const-reader) (const-reader 0)
             (meta const-sym) (const-sym {'alpha 9})
             (meta m) (m :k) (meta l) (first l)
             (meta st) (st :k) n (meta n)]))
        (let [raw (js/Array. 1 2 3)]
          (pr-str [(tag-vec raw :a) (tag-vec '(4 5) :b)]))
    "#;
    let adv_colls = prepared(collections, OptimizationLevel::Advanced);
    let units = embedded(&adv_colls);
    assert!(
        units.contains(&"collectionWithMeta"),
        "expected collectionWithMeta:\n{}",
        adv_colls.retention()
    );
    for forbidden in FORBIDDEN_FN_META {
        assert!(
            !units.contains(forbidden),
            "collections with-meta should drop `{forbidden}`:\n{}",
            adv_colls.retention()
        );
    }
    same_at_every_level(collections);
    // Routing is Advanced-only: None and Prepare keep `withMeta` / do not
    // directly emit `collectionWithMeta`.
    for level in [OptimizationLevel::None, OptimizationLevel::Prepare] {
        let js = prepared(collections, level).emit_js();
        assert!(
            !js.contains("rt.collectionWithMeta") && !js.contains("rt$collectionWithMeta"),
            "{level:?} should not rewrite with-meta to collectionWithMeta"
        );
    }

    // 2. Records, records implementing IFn, records implementing IWithMeta,
    // deftypes implementing IFn/IWithMeta, and reify implementing IFn:
    // all have `typeof === "object"` so `collectionWithMeta` preserves exact
    // semantics without retaining `withMeta`, `fnWithMeta`, or `apply`.
    let records_and_types = r#"
        (defrecord PlainRec [x])
        (defrecord CallRec [x]
          IFn
          (-invoke [_ y] (+ x y)))
        (defrecord CustomMetaRec [x m]
          IMeta
          (-meta [_] m)
          IWithMeta
          (-with-meta [_ m2] (CustomMetaRec. x m2)))
        (deftype BoxFn [x m]
          IFn
          (-invoke [_ y] (* x y))
          IMeta
          (-meta [_] m)
          IWithMeta
          (-with-meta [_ m2] (BoxFn. x m2)))
        (deftype NoMetaFn [x]
          IFn
          (-invoke [_ y] (+ x y)))
        (let [p (with-meta (->PlainRec 1) {:p true})
              c (with-meta (->CallRec 10) {:c true})
              cm (with-meta (->CustomMetaRec 2 nil) {:cm true})
              bf (with-meta (BoxFn. 6 nil) {:bf true})
              nm-err (try (with-meta (NoMetaFn. 3) {:nm true})
                          (catch :default e (.-message e)))
              rf (with-meta (reify IFn (-invoke [_ y] (+ y 100))) {:rf true})]
          (pr-str [(:x p) (meta p)
                   (c 5) (meta c)
                   (:x cm) (meta cm)
                   (bf 7) (meta bf)
                   nm-err
                   (rf 23) (meta rf)]))
    "#;
    let adv_types = prepared(records_and_types, OptimizationLevel::Advanced);
    let type_units = embedded(&adv_types);
    assert!(
        type_units.contains(&"collectionWithMeta"),
        "expected collectionWithMeta:\n{}",
        adv_types.retention()
    );
    for forbidden in [
        "withMeta",
        "fnWithMeta",
        "fnWithMeta.meta",
        "MetaFnCell",
        "apply",
        "applyDirect",
        "applyFixed",
        "applyTo",
    ] {
        assert!(
            !type_units.contains(&forbidden),
            "records/deftypes/reify with-meta should drop `{forbidden}`:\n{}",
            adv_types.retention()
        );
    }
    same_at_every_level(records_and_types);

    // 3. Var (`#'add1`): `typeof` is `"object"`, so `with-meta` routes through
    // `collectionWithMeta` + `makeVar.copy` and drops `withMeta`/`fnWithMeta`
    // while keeping the returned var callable with its new metadata.
    let var_case = r#"
        (defn add1 [x] (+ x 1))
        (let [v (with-meta #'add1 {:tag :v})]
          (pr-str [(meta v) (v 41)]))
    "#;
    let adv_var = prepared(var_case, OptimizationLevel::Advanced);
    let var_units = embedded(&adv_var);
    assert!(var_units.contains(&"collectionWithMeta"));
    for forbidden in ["withMeta", "fnWithMeta", "fnWithMeta.meta", "MetaFnCell"] {
        assert!(
            !var_units.contains(&forbidden),
            "var with-meta should drop `{forbidden}`:\n{}",
            adv_var.retention()
        );
    }
    same_at_every_level(var_case);
}

/// light-cljs-1202: the opposite direction — whenever the target is a function,
/// may be a function at run time, comes from a custom `IWithMeta`/`IVector`/
/// `ISet` that could return a function, is a multimethod, or `with-meta` is
/// replaced or used as a value, `Advanced` keeps `withMeta`/`fnWithMeta` (or
/// `protocolHooks.clearMeta` for `vec`/`set` on extended `js/Function`)
/// and matches `None` identically.
#[test]
fn function_or_unknown_with_meta_keeps_with_meta_and_matches_none() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "plain fn with-meta and call",
            r#"(let [f (with-meta (fn [x] (+ x 1)) {:doc "inc"})]
                 (pr-str [(meta f) (f 41) (fn? f) (ifn? f)]))"#,
            "fnWithMeta",
        ),
        (
            "reader metadata on fn and call",
            r#"(let [f ^{:doc "mul"} (fn [x y] (* x y))]
                 (pr-str [(meta f) (f 6 7)]))"#,
            "fnWithMeta",
        ),
        (
            "core fn with-meta and call",
            r#"(let [f (with-meta inc {:k 1})]
                 (pr-str [(meta f) (f 9)]))"#,
            "fnWithMeta",
        ),
        (
            "nested with-meta on fn",
            r#"(let [f1 (with-meta (fn [x] (+ x 10)) {:a 1})
                     f2 (with-meta f1 {:b 2})]
                 (pr-str [(meta f1) (meta f2) (f1 5) (f2 5)]))"#,
            "fnWithMeta",
        ),
        (
            "record constructor and factory with-meta",
            r#"(defrecord Box [v])
               (let [c (with-meta Box {:ctor true})
                     f (with-meta ->Box {:factory true})]
                 (pr-str [(meta c) (meta f) (:v (f 7))]))"#,
            "fnWithMeta",
        ),
        (
            "runtime-chosen fn or vector",
            r#"(defn pick [flag]
                 (let [v (if flag [10 20] (fn [i] (+ i 100)))
                       w (with-meta v {:picked flag})]
                   [(meta w) (w 1)]))
               (pr-str [(pick true) (pick false)])"#,
            "fnWithMeta",
        ),
        (
            "unknown parameter from host/JS",
            r#"(defn tag-any [x]
                 (let [w (with-meta x {:tagged true})]
                   [(meta w) (w 1)]))
               (let [f (js* "((n) => n + 50)")]
                 (pr-str [(tag-any [10 20]) (tag-any f)]))"#,
            "fnWithMeta",
        ),
        (
            "deftype IVector+IWithMeta returning fn through vec then with-meta",
            r#"(deftype WeirdVec []
                 IVector
                 (-assoc-n [this _ _] this)
                 IWithMeta
                 (-with-meta [_ _] (fn [x] (+ x 99))))
               (let [w (with-meta (vec (WeirdVec.)) {:from :weird-vec})]
                 (pr-str [(meta w) (w 1)]))"#,
            "fnWithMeta",
        ),
        (
            "deftype ISet+IWithMeta returning fn through set then with-meta",
            r#"(deftype WeirdSet []
                 ISet
                 (-disjoin [this _] this)
                 IWithMeta
                 (-with-meta [_ _] (fn [x] (+ x 88))))
               (let [w (with-meta (set (WeirdSet.)) {:from :weird-set})]
                 (pr-str [(meta w) (w 2)]))"#,
            "fnWithMeta",
        ),
        (
            "deftype IWithMeta returning fn passed to second with-meta",
            r#"(deftype MetaToFn []
                 IWithMeta
                 (-with-meta [_ _] (fn [x] (+ x 77))))
               (let [w (with-meta (with-meta (MetaToFn.) {:step 1}) {:step 2})]
                 (pr-str [(meta w) (w 3)]))"#,
            "fnWithMeta",
        ),
        (
            "multimethod plain and extended with IWithMeta",
            r#"(defmulti mm identity)
               (defmethod mm :a [_] :alpha)
               (let [err (try (with-meta mm {:m 1}) (catch :default e (.-message e)))]
                 (extend-type MultiFn
                   IWithMeta
                   (-with-meta [this _] this))
                 (pr-str [err (= mm (with-meta mm {:m 2})) (mm :a)]))"#,
            "withMeta",
        ),
        (
            "replaced with-meta via set!",
            r#"(let [calls (atom 0)
                     orig with-meta]
                 (set! with-meta (fn [x m] (swap! calls inc) (orig x m)))
                 (let [v (with-meta [1 2] {:a 1})
                       r ^{:b 2} [3 4]]
                   (pr-str [@calls (meta v) (meta r)])))"#,
            "withMeta",
        ),
        (
            "replaced with-meta via with-redefs",
            r#"(let [orig with-meta]
                 (with-redefs [with-meta (fn [x m] (orig x (assoc m :wrapped true)))]
                   (pr-str [(meta (with-meta [1 2] {:a 1}))
                            (meta ^{:b 2} [3 4])])))"#,
            "withMeta",
        ),
        (
            "first-class with-meta value",
            r#"(pr-str (mapv meta (map with-meta [[1] (fn [x] x)] [{:a 1} {:b 2}])))"#,
            "fnWithMeta",
        ),
        (
            "extend-type js/Function IVector with vec",
            r#"(extend-type function
                 IVector
                 (-assoc-n [this _ _] this))
               (let [f (vec (fn [x] (+ x 5)))]
                 (pr-str [(meta f) (f 10)]))"#,
            "protocolHooks.clearMeta",
        ),
        (
            "specify! on fn with ISet and set",
            r#"(let [f (specify! (fn [x] (+ x 6))
                         ISet
                         (-disjoin [this _] this))
                     s (set f)]
                 (pr-str [(meta s) (s 10)]))"#,
            "protocolHooks.clearMeta",
        ),
        (
            "with-meta on #js array throws like None",
            r#"(pr-str (try (with-meta #js [1 2] {:a 1}) (catch :default e (.-message e))))"#,
            "withMeta",
        ),
    ];

    for &(label, source, expected_unit) in cases {
        let adv = prepared(source, OptimizationLevel::Advanced);
        let units = embedded(&adv);
        assert!(
            units.contains(&expected_unit),
            "{label}: expected `{expected_unit}` in slice:\n{}",
            adv.retention()
        );
        same_at_every_level(source);
    }
}

/// light-cljs-1202: non-function `with-meta` routing produces identical
/// behaviour and drops `withMeta`/`fnWithMeta`/`apply` across uncached,
/// cached, parallel `--jobs`, and chunked builds.
#[test]
fn non_function_with_meta_consistent_across_cache_jobs_and_chunks() {
    use light_cljs::analyzer::AnalysisOptions;
    use light_cljs::compile_cache::{CacheOptions, CompileCache};
    use light_cljs::compiler::{EntryRecorders, analyze_namespace_entry_recorded};
    use light_cljs::scheduler::Slots;

    let dir = crate::temp_dir::TempDir::new("cljs-1202-cache-jobs");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        src.join("worker.cljs"),
        "(ns worker)
         (defn tag [xs]
           (with-meta (vec xs) {:tagged true}))",
    )
    .unwrap();
    std::fs::write(
        src.join("app.cljs"),
        "(ns app (:require [clojure.zip :as z] [light.lazy :as lazy]))
         (def loader (lazy/loadable worker/tag))
         (defn main []
           (let [loc (-> (z/vector-zip [1 [2 3] 4]) z/down z/right z/down (z/replace 20))
                 v ^{:k 1} [10 20]]
             (js/console.log (pr-str [(z/root loc) (meta v) (v 1) (some? loader)]))))
         (main)",
    )
    .unwrap();

    let build =
        |jobs: usize, cache_dir: Option<&std::path::Path>| -> (PreparedApplication, String) {
            let mut host = light_cljs::MacroHost::new();
            let options = AnalysisOptions::default();
            let mut cache = cache_dir.map(|dir| {
                CompileCache::open(
                    &CacheOptions {
                        dir: dir.to_path_buf(),
                        ..Default::default()
                    },
                    &host,
                    options,
                    "app",
                )
            });
            let mut warnings = Vec::new();
            let slots = Slots::new(jobs).unwrap();
            let (program, _) = analyze_namespace_entry_recorded(
                "app",
                std::slice::from_ref(&src),
                &mut host,
                options,
                &mut warnings,
                EntryRecorders {
                    cache: cache.as_mut(),
                    slots,
                    ..Default::default()
                },
            )
            .expect("analyze app");
            if let Some(mut cache) = cache {
                cache.finish();
            }
            let prepared = light_cljs::prepare_owned_application_with_slots(
                program,
                ApplicationOptions::new(OptimizationLevel::Advanced),
                slots,
            );
            let js = prepared.emit_js_with_slots(slots);
            (prepared, js)
        };

    let cache_dir = dir.join("cache");
    let (uncached_j1, js_uncached_j1) = build(1, None);
    let (cached_cold_j1, js_cached_cold_j1) = build(1, Some(&cache_dir));
    let (cached_warm_j1, js_cached_warm_j1) = build(1, Some(&cache_dir));
    let (uncached_j4, js_uncached_j4) = build(4, None);
    let (cached_warm_j4, js_cached_warm_j4) = build(4, Some(&cache_dir));

    let expected_stdout = execute(&js_uncached_j1);
    assert_eq!(expected_stdout, "[[1 [20 3] 4] {:k 1} 20 true]\n");
    for (label, built, js) in [
        ("uncached_j1", &uncached_j1, &js_uncached_j1),
        ("cached_cold_j1", &cached_cold_j1, &js_cached_cold_j1),
        ("cached_warm_j1", &cached_warm_j1, &js_cached_warm_j1),
        ("uncached_j4", &uncached_j4, &js_uncached_j4),
        ("cached_warm_j4", &cached_warm_j4, &js_cached_warm_j4),
    ] {
        let units = embedded(built);
        assert!(units.contains(&"collectionWithMeta"), "{label}");
        assert!(!units.contains(&"withMeta"), "{label}");
        assert!(!units.contains(&"fnWithMeta"), "{label}");
        assert!(!units.contains(&"apply"), "{label}");
        assert_eq!(execute(js), expected_stdout, "{label} stdout mismatch");
    }

    let (_, chunk_report) = uncached_j1.emit_chunks_reported();
    let chunk_report = chunk_report.expect("chunked report");
    let chunk_text = chunk_report.to_string();
    assert!(
        chunk_text.contains("collectionWithMeta") && !chunk_text.contains("rt$withMeta"),
        "chunked build should use collectionWithMeta, not withMeta:\n{chunk_text}"
    );
}

/// light-cljs-1203: at `Advanced`, `(vec x)` in programs with intact core
/// slots and no custom `IReduce`/`Eduction` routes through `vecDirect`,
/// dropping `vec`, `into`, `transduce`, `transient`, `persistentBang`,
/// `conjBangOwn`, `TransientVectorCell`, and map/set transient machinery while
/// keeping exact `None` parity across every input kind (including small maps,
/// vectors, subvecs, map entries, arrays, strings, lists, lazy seqs, ranges,
/// repeats, sets, queues, JS iterables, user `ISeqable`/`IIterable`/`IVector`/
/// `IMapEntry`/`ICounted` types, transients, and non-collection values).
#[test]
fn vec_direct_drops_into_and_transients_and_matches_none() {
    const FORBIDDEN_INTO_TRANSIENTS: &[&str] = &[
        "vec",
        "into",
        "transduce",
        "transient",
        "persistentBang",
        "conjBangOwn",
        "makeMap.intoMap",
        "makeMap.transient",
        "makeMap.assocTransient",
        "makeMap.persist",
        "PersistentHashMapValue",
        "hashNodeAssoc",
        "hashNodeAssocTransient",
        "mapConj",
        "makeSet.conjTransient",
        "TransientVectorCell",
    ];

    // 1. `vec` + small array maps drops `into`, `transduce`, hash map, and
    // transient machinery completely at `Advanced`, and only routes at
    // `Advanced` (`None` and `Prepare` keep `vec`).
    let vec_and_small_maps = r#"
        (let [m {:a 1 :b 2}
              v1 (vec '(1 2 3))
              v2 (vec m)
              v3 (vec (with-meta [4 5] {:m true}))
              v4 (vec nil)
              v5 (vec #js [6 7 8])
              v6 (vec "hi")
              v7 (vec (first m))]
          (pr-str [v1 v2 v3 (meta v3) v4 v5 v6 v7]))
    "#;
    let adv_small = prepared(vec_and_small_maps, OptimizationLevel::Advanced);
    let small_units = embedded(&adv_small);
    assert!(
        small_units.contains(&"vecDirect"),
        "expected vecDirect:\n{}",
        adv_small.retention()
    );
    for forbidden in FORBIDDEN_INTO_TRANSIENTS {
        assert!(
            !small_units.contains(forbidden),
            "vec + small maps should drop `{forbidden}`:\n{}",
            adv_small.retention()
        );
    }
    same_at_every_level(vec_and_small_maps);
    for level in [OptimizationLevel::None, OptimizationLevel::Prepare] {
        let js = prepared(vec_and_small_maps, level).emit_js();
        assert!(
            !js.contains("rt.vecDirect") && !js.contains("rt$vecDirect"),
            "{level:?} should not rewrite vec to vecDirect"
        );
    }

    // 2. Comprehensive parity across every input kind, small and >32/>1056
    // sizes, user types implementing ISeqable/ICounted, JS iterables,
    // sparse/mutated arrays, surrogate-pair strings, public
    // PersistentArrayMap/List constructors, transients passed to `vec`, and
    // values that only look like collections.
    let all_inputs = r#"
        (deftype CustomSeq [xs]
          ISeqable
          (-seq [_] (seq xs)))
        (deftype CustomCountedSeq [xs]
          ICounted
          (-count [_] 999)
          ISeqable
          (-seq [_] (seq xs)))
        (defrecord Rec [a b])
        (let [attempt (fn [f] (try [:ok (f)] (catch :default e [:err (.-message e)])))
              mut-arr #js [1 2 3]
              v-mut (vec mut-arr)
              _ (aset mut-arr 0 99)
              big-arr (js/Array. 40)
              _ (dotimes [i 40] (aset big-arr i (* i 2)))
              sparse (js/Array. 3)
              _ (aset sparse 1 :mid)
              v-meta (with-meta [10 20] {:k 1})
              v-big (vec (range 1100))
              v-big-meta (with-meta v-big {:big true})
              sv (subvec v-big 10 50)
              sv-meta (with-meta sv {:sv true})
              pv-ctor (PersistentVector. {:ctor true} 2 5 PersistentVector.EMPTY_NODE #js [7 8] nil)
              q (conj cljs.core/PersistentQueue.EMPTY :q1 :q2 :q3)
              js-set (js/Set. #js [10 20 30])
              js-map (js/Map. #js [#js ["x" 1] #js ["y" 2]])
              typed (js/Int32Array. #js [4 5 6])
              fake-vec (js/Object.create (.-prototype PersistentVector))
              big-map (zipmap (range 40) (range 40))
              big-set (set (range 40))]
          (pr-str
            [(vec nil)
             (vec [])
             (vec [1 2 3])
             (vec v-meta) (meta (vec v-meta)) (identical? v-meta (vec v-meta))
             (let [u (vector 1 2)] (identical? u (vec u)))
             (count v-big) (nth v-big 0) (nth v-big 32) (nth v-big 1056) (nth v-big 1099)
             (meta (vec v-big-meta)) (count (vec v-big-meta))
             (vec sv) (meta (vec sv-meta)) (vec sv-meta)
             (vec pv-ctor) (meta (vec pv-ctor))
             (vec (first {:k :v}))
             (vec (first (sorted-map :a 1 :b 2)))
             v-mut
             (vec #js [])
             (vec big-arr)
             (vec sparse)
             (vec "")
             (vec "hello")
             (vec "a\uD83D\uDE00b")
             (count (vec (.repeat "z" 45)))
             (vec '())
             (vec '(1 2 3))
             (count (vec (apply list (range 45))))
             (vec (cons 0 '(1 2)))
             (vec (map inc (range 5)))
             (count (vec (map inc (range 45))))
             (vec (range 0))
             (vec (range 5))
             (count (vec (range 45)))
             (vec (range 0 3 0.5))
             (vec (concat [:quux] (range 16 47) [:foo] [:quux] (range 41 57) [:bar]))
             (vec (repeat 4 :r))
             (count (vec (repeat 40 :r)))
             (vec {})
             (vec {:a 1 :b 2})
             (count (vec big-map))
             (vec (sorted-map :b 2 :a 1))
             (vec (->Rec 1 2))
             (vec #{})
             (count (vec #{1 2 3}))
             (count (vec big-set))
             (vec (sorted-set 3 1 2))
             (vec q)
             (vec js-set)
             (count (vec js-map))
             (vec typed)
             (vec (CustomSeq. [7 8 9]))
             (vec (CustomCountedSeq. [4 5]))
             (vec (PersistentArrayMap. nil 1 #js [:a 1 :b 2] nil))
             (vec (List. nil 1 [2 3] 99 nil))
             (count (vec (rest (range 40))))
             (vec (rseq [1 2 3 4]))
             (count (vec (next (seq v-big))))
             (attempt #(vec (transient [1 2])))
             (attempt #(vec (transient {:a 1})))
             (attempt #(vec (transient #{1})))
             (attempt #(vec #js {:a 1}))
             (attempt #(vec #js {:length 3}))
             (attempt #(vec 42))
             (attempt #(vec true))
             (attempt #(vec :kw))
             (attempt #(vec 'sym))
             (try [:ok (vec (fn [] 1))] (catch :default e [:err (>= (.indexOf (.-message e) "is not ISeqable") 0)]))
             (attempt #(let [r (vec fake-vec)] (identical? r fake-vec)))]))
    "#;
    let adv_all = prepared(all_inputs, OptimizationLevel::Advanced);
    let all_units = embedded(&adv_all);
    assert!(
        all_units.contains(&"vecDirect"),
        "expected vecDirect for all-inputs program:\n{}",
        adv_all.retention()
    );
    assert!(
        !all_units.contains(&"vec"),
        "all-inputs program should not retain general `vec`:\n{}",
        adv_all.retention()
    );
    same_at_every_level(all_inputs);
}

/// light-cljs-1203: the opposite direction — whenever a program implements
/// `IReduce`, uses `eduction`/`Eduction`, extends a core protocol onto a
/// built-in/host type (`TransientVector`, `PersistentVector`, `array`,
/// `string`, `nil`, `function`), writes a core slot by name, replaces `vec`,
/// or uses `vec` as a first-class value, `Advanced` keeps the general `vec`
/// path and matches `None` identically.
#[test]
fn vec_keeps_general_path_when_direct_proof_is_missing() {
    let cases: &[(&str, &str)] = &[
        (
            "deftype implementing normal IReduce",
            r#"(deftype MyRange [n]
                 IReduce
                 (-reduce [_ f init]
                   (loop [i 0 acc init]
                     (if (< i n) (recur (inc i) (f acc i)) acc))))
               (pr-str (vec (MyRange. 5)))"#,
        ),
        (
            "deftype IReduce calling conj! directly on init",
            r#"(deftype DirectConj []
                 IReduce
                 (-reduce [_ _ init] (conj! init :via-conj-bang)))
               (pr-str (vec (DirectConj.)))"#,
        ),
        (
            "deftype IReduce returning another transient",
            r#"(deftype SwapTransient []
                 IReduce
                 (-reduce [_ _ _] (assoc! (transient {}) :swapped 1)))
               (pr-str (vec (SwapTransient.)))"#,
        ),
        (
            "deftype IReduce returning non-transient throws like None",
            r#"(deftype BadRed []
                 IReduce
                 (-reduce [_ _ _] "not-a-transient"))
               (pr-str (try (vec (BadRed.)) (catch :default e (.-message e))))"#,
        ),
        (
            "deftype IReduce returning un-unwrapped reduced throws like None",
            r#"(deftype ReducedRed []
                 IReduce
                 (-reduce [_ f init] (reduced (f init 1))))
               (pr-str (try (vec (ReducedRed.)) (catch :default e (.-message e))))"#,
        ),
        (
            "eduction with normal and custom-completion transducers",
            r#"(let [normal (vec (eduction (map inc) (filter odd?) [1 2 3 4]))
                     custom-xf (fn [rf]
                                 (fn
                                   ([] (rf))
                                   ([acc] (rf (conj! acc :from-complete)))
                                   ([acc x] (rf acc x))))
                     custom (vec (eduction custom-xf [10 20]))]
                 (pr-str [normal custom]))"#,
        ),
        (
            "extend-type TransientVector ITransientCollection -conj! and -persistent!",
            r#"(def seen (atom []))
               (extend-type TransientVector
                 ITransientCollection
                 (-conj! [t x] (swap! seen conj x) t)
                 (-persistent! [_] [:persisted @seen]))
               (pr-str (vec (list 1 2 3)))"#,
        ),
        (
            "extend-type PersistentVector IEditableCollection",
            r#"(extend-type PersistentVector
                 IEditableCollection
                 (-as-transient [_]
                   (reify ITransientCollection
                     (-conj! [this x] this)
                     (-persistent! [_] [:custom-editable]))))
               (pr-str (vec (list 1 2)))"#,
        ),
        (
            "extend-type array ISeqable",
            r#"(extend-type array
                 ISeqable
                 (-seq [_] (list :ext-arr)))
               (pr-str (vec #js [1 2 3]))"#,
        ),
        (
            "specify! array IReduce",
            r#"(let [a (specify! #js [1 2]
                         IReduce
                         (-reduce [_ f init] (f init :spec-arr)))]
                 (pr-str (vec a)))"#,
        ),
        (
            "extend-type string ISeqable",
            r#"(extend-type string
                 ISeqable
                 (-seq [_] (list :ext-str)))
               (pr-str (vec "abc"))"#,
        ),
        (
            "extend-type nil ISeqable",
            r#"(extend-type nil
                 ISeqable
                 (-seq [_] (list :ext-nil)))
               (pr-str (vec nil))"#,
        ),
        (
            "extend-type function IVector",
            r#"(extend-type function
                 IVector
                 (-assoc-n [f _ _] f))
               (let [f (fn [x] (+ x 1))
                     v (vec f)]
                 (pr-str [(meta v) (v 41)]))"#,
        ),
        (
            "replaced cljs.core/vec",
            r#"(let [orig vec]
                 (set! cljs.core/vec (fn [x] [:replaced (orig x)]))
                 (let [r (vec '(1 2))]
                   (set! cljs.core/vec orig)
                   (pr-str r)))"#,
        ),
        (
            "first-class vec value",
            r#"(let [f vec]
                 (pr-str [(mapv f ['(1 2) '(3 4)]) (identical? f vec)]))"#,
        ),
        (
            "direct core protocol slot write on JS array",
            r#"(let [a #js [1 2]]
                 (set! (.-cljs$core$IReduce$_reduce$arity$3 a)
                       (fn [_ f init] (f init :slot-write)))
                 (pr-str (vec a)))"#,
        ),
        (
            "deftype implementing IIterable",
            r#"(deftype CustomIter [xs]
                 IIterable
                 (-iterator [_]
                   (let [i (atom 0)]
                     (js-obj
                       "hasNext" (fn [] (< @i (.-length xs)))
                       "next" (fn [] (let [v (aget xs @i)] (swap! i inc) v))))))
               (pr-str (vec (CustomIter. #js [11 12 13])))"#,
        ),
        (
            "array-chunk (IReduce, not ISeqable) keeps general vec path",
            r#"(pr-str [(vec (array-chunk #js [1 2 3])) (vec (array-chunk #js [1 2 3 4 5] 1 3))])"#,
        ),
        (
            "chunk-buffer chunk escaping to vec keeps general vec path",
            r#"(let [b (chunk-buffer 32)]
                 (chunk-append b 1)
                 (chunk-append b 2)
                 (pr-str (vec (chunk b))))"#,
        ),
        (
            "ChunkBuffer .chunk method passed to vec keeps general vec path",
            r#"(let [b (chunk-buffer 32)]
                 (chunk-append b 1)
                 (chunk-append b 2)
                 (pr-str (vec (.chunk b))))"#,
        ),
        (
            "ChunkedCons .-chunk field passed to vec keeps general vec path",
            r#"(let [s (seq (for [x (range 6) :when (even? x)] x))]
                 (pr-str (vec (.-chunk s))))"#,
        ),
        (
            "direct chunk-first passed to vec keeps general vec path",
            r#"(let [v (into [] (range 40))]
                 (pr-str (vec (chunk-first (seq v)))))"#,
        ),
        (
            "let-bound chunk-first escaping to vec keeps general vec path",
            r#"(let [v (into [] (range 40))
                     c (chunk-first (seq v))]
                 (pr-str (vec c)))"#,
        ),
        (
            "deftype implementing IMapEntry keeps general vec path",
            r#"(deftype CustomEntry [k v]
                 IMapEntry
                 (-key [_] k)
                 (-val [_] v))
               (pr-str (vec (CustomEntry. :ek :ev)))"#,
        ),
        (
            "deftype implementing IVector keeps general vec path",
            r#"(deftype CustomVecWithMeta [m]
                 IVector
                 (-assoc-n [this _ _] this)
                 IMeta
                 (-meta [_] m)
                 IWithMeta
                 (-with-meta [_ m2] (CustomVecWithMeta. m2)))
               (deftype CustomVecNoMeta []
                 IVector
                 (-assoc-n [this _ _] this))
               (let [cv (vec (CustomVecWithMeta. {:keep 1}))
                     err (try [:ok (vec (CustomVecNoMeta.))]
                              (catch :default e [:err (.-message e)]))]
                 (pr-str [(meta cv) err]))"#,
        ),
    ];

    for &(label, source) in cases {
        let adv = prepared(source, OptimizationLevel::Advanced);
        let units = embedded(&adv);
        assert!(
            units.contains(&"vec"),
            "{label}: expected general `vec` in slice:\n{}",
            adv.retention()
        );
        assert!(
            !units.contains(&"vecDirect"),
            "{label}: should not emit `vecDirect` when proof is missing:\n{}",
            adv.retention()
        );
        same_at_every_level(source);
    }
}

/// light-cljs-1213: every `ArrayChunk` consumer (`reduce` with/without init,
/// `reduced` early exit, `count`, `nth` in/out of range, `-drop-first`,
/// `chunk-cons`/`chunk-rest`/`chunk-next`, `doseq`, `for`, `vec`, `into`,
/// `mapv`) respects both `off` and `end` at `none`, `prepare`, and `advanced`,
/// including partial and empty `chunk-buffer` chunks.
#[test]
fn array_chunk_respects_offset_and_end_at_every_level() {
    let source = r#"
      (let [a #js [1 2 3 4 5]
            c-full (array-chunk a)
            c-off (array-chunk a 1)
            c-end (array-chunk a 0 3)
            c-mid (array-chunk a 1 3)
            c-one (array-chunk #js [1 9 3] 1 2)
            c-empty-arr (array-chunk #js [])
            c-empty-0 (array-chunk a 0 0)
            c-empty-mid (array-chunk a 2 2)
            c-empty-end (array-chunk a 5 5)
            c-nil-false (array-chunk #js [:before nil false :after] 1 3)
            b-part (doto (chunk-buffer 32) (chunk-append 1) (chunk-append 2))
            c-part (chunk b-part)
            c-buf-empty (chunk (chunk-buffer 32))
            s-walk (chunk-cons c-mid (chunk-cons c-part (list 9)))
            s-for-part (seq (for [x (range 10) :when (even? x)] x))
            c-for-part (chunk-first s-for-part)
            seen-3 (atom [])
            seen-2 (atom [])
            r3 (reduce (fn [acc x]
                         (swap! seen-3 conj x)
                         (if (= x 3) (reduced [:stop acc]) (+ acc x)))
                       0
                       (array-chunk a 1 4))
            r2 (reduce (fn [acc x]
                         (swap! seen-2 conj x)
                         (if (= x 3) (reduced [:stop acc]) (+ acc x)))
                       (array-chunk a 1 4))
            one-calls (atom 0)
            r-one (reduce (fn [acc x] (swap! one-calls inc) (+ acc x)) c-one)
            doseq-out (atom [])
            _ (doseq [x s-walk] (swap! doseq-out conj x))
            for-out (vec (for [x s-walk] (* x 10)))
            d1 (-drop-first c-mid)
            d2 (-drop-first d1)
            d-err (try (-drop-first d2) (catch js/Error e (.-message e)))]
        (pr-str
          [[:counts [(count c-full) (count c-off) (count c-end) (count c-mid)
                     (count c-one) (count c-empty-arr) (count c-empty-0)
                     (count c-empty-mid) (count c-empty-end)
                     (count c-part) (count c-buf-empty) (count c-for-part)]]
           [:reduce-no-init [(reduce + c-full) (reduce + c-off) (reduce + c-end)
                             (reduce + c-mid) (reduce + c-one) (reduce + c-empty-arr)
                             (reduce + c-empty-0) (reduce + c-empty-mid)
                             (reduce + c-empty-end) (reduce + c-part)
                             (reduce + c-buf-empty) (reduce + c-for-part)]]
           [:reduce-init [(reduce + 10 c-full) (reduce + 10 c-off) (reduce + 10 c-end)
                          (reduce + 10 c-mid) (reduce + 10 c-one) (reduce + 10 c-empty-arr)
                          (reduce + 10 c-empty-0) (reduce + 10 c-empty-mid)
                          (reduce + 10 c-empty-end) (reduce + 10 c-part)
                          (reduce + 10 c-buf-empty) (reduce + 10 c-for-part)]]
           [:reduced [r3 @seen-3 r2 @seen-2 r-one @one-calls]]
           [:vec [(vec c-full) (vec c-off) (vec c-end) (vec c-mid) (vec c-one)
                  (vec c-empty-arr) (vec c-empty-0) (vec c-empty-mid) (vec c-empty-end)
                  (vec c-nil-false) (vec c-part) (vec c-buf-empty) (vec c-for-part)]]
           [:into [(into [] c-mid) (into [0] c-part) (into [:keep] c-empty-mid)
                   (into [] c-buf-empty)]]
           [:mapv [(mapv inc c-mid) (mapv #(* % 10) c-part) (mapv inc c-empty-mid)
                   (mapv inc c-buf-empty)]]
           [:nth [(nth c-mid 0) (nth c-mid 1) (nth c-mid 2) (nth c-mid 10)
                  (nth c-mid 0 :x) (nth c-mid 1 :x)
                  (nth c-mid 2 :x) (nth c-mid -1 :x) (nth c-empty-mid 0 :x)
                  (nth c-part 0 :x) (nth c-part 1 :x) (nth c-part 2 :x)
                  (nth c-buf-empty 0 :x)]]
           [:drop [(count d1) (vec d1) (reduce + d1) (reduce + 10 d1)
                   (count d2) (vec d2) (reduce + d2) (reduce + 10 d2) d-err]]
           [:walk [(first s-walk) (vec (rest s-walk)) (vec (next s-walk))
                   (vec (chunk-first s-walk)) (vec (chunk-rest s-walk))
                   (vec (chunk-next s-walk)) (chunk-next (chunk-cons c-mid nil))
                   (vec s-walk) (into [] s-walk) (mapv inc s-walk)
                   (reduce + s-walk) (reduce + 10 s-walk)]]
           [:doseq-for [@doseq-out for-out]]]))"#;

    let expected = concat!(
        "[[:counts [5 4 3 2 1 0 0 0 0 2 0 5]] ",
        "[:reduce-no-init [15 14 6 5 9 0 0 0 0 3 0 20]] ",
        "[:reduce-init [25 24 16 15 19 10 10 10 10 13 10 30]] ",
        "[:reduced [[:stop 2] [2 3] [:stop 2] [3] 9 0]] ",
        "[:vec [[1 2 3 4 5] [2 3 4 5] [1 2 3] [2 3] [9] [] [] [] [] [nil false] [1 2] [] [0 2 4 6 8]]] ",
        "[:into [[2 3] [0 1 2] [:keep] []]] ",
        "[:mapv [[3 4] [10 20] [] []]] ",
        "[:nth [2 3 4 nil 2 3 :x :x :x 1 2 :x :x]] ",
        "[:drop [1 [3] 3 13 0 [] 0 10 \"-drop-first of empty chunk\"]] ",
        "[:walk [2 [3 1 2 9] [3 1 2 9] [2 3] [1 2 9] [1 2 9] nil [2 3 1 2 9] [2 3 1 2 9] [3 4 2 3 10] 17 27]] ",
        "[:doseq-for [[2 3 1 2 9] [20 30 10 20 90]]]]",
    );
    assert_eq!(same_at_every_level(source).trim(), expected);

    // Also verify `vecDirect` remains enabled for `for` producing a partial
    // chunk inside `ChunkedCons`, and respects its `end` bound.
    let direct_partial = r#"(pr-str (vec (for [x (range 10) :when (even? x)] x)))"#;
    let adv = prepared(direct_partial, OptimizationLevel::Advanced);
    let units = embedded(&adv);
    assert!(units.contains(&"vecDirect"), "{}", adv.retention());
    assert!(!units.contains(&"vec"), "{}", adv.retention());
    assert_eq!(same_at_every_level(direct_partial).trim(), "[0 2 4 6 8]");

    // Verify exact values for `.chunk` and `.-chunk` escaping to `vec` across
    // all levels (both disable `vecDirect`).
    let method_chunk = r#"(let [b (chunk-buffer 32)] (chunk-append b 1) (chunk-append b 2) (pr-str (vec (.chunk b))))"#;
    assert_eq!(same_at_every_level(method_chunk).trim(), "[1 2]");
    let prop_chunk =
        r#"(let [s (seq (for [x (range 6) :when (even? x)] x))] (pr-str (vec (.-chunk s))))"#;
    assert_eq!(same_at_every_level(prop_chunk).trim(), "[0 2 4]");

    // String-accessed chunks (`aget`, `unchecked-get`, `js/Reflect.get`) keep
    // `vecDirect` at `advanced` and still match `none` via `vecDirect`'s own
    // `ArrayChunk` branch, including sliced, partial, empty, and forced-range
    // chunks.
    let string_chunk_access = r#"
      (let [s (seq (for [x (range 6) :when (even? x)] x))
            b (chunk-buffer 32)
            _ (chunk-append b 1)
            _ (chunk-append b 2)
            b-empty (chunk-buffer 32)
            c-part (.call (aget b "chunk") b)
            c-empty (.call (aget b-empty "chunk") b-empty)
            s-sliced (next s)
            r (range 0.5 3.5 1.0)
            _ (.call (aget r "forceChunk") r)]
        (pr-str [(vec (aget s "chunk"))
                 (vec (unchecked-get s "chunk"))
                 (vec (js/Reflect.get s "chunk"))
                 (vec (aget s-sliced "chunk"))
                 (vec c-part)
                 (vec c-empty)
                 (vec (aget r "chunk"))]))"#;
    let adv_str = prepared(string_chunk_access, OptimizationLevel::Advanced);
    let units_str = embedded(&adv_str);
    assert!(units_str.contains(&"vecDirect"), "{}", adv_str.retention());
    assert!(!units_str.contains(&"vec"), "{}", adv_str.retention());
    assert_eq!(
        same_at_every_level(string_chunk_access).trim(),
        "[[0 2 4] [0 2 4] [0 2 4] [2 4] [1 2] [] [0.5 1.5 2.5]]"
    );

    let range_chunk_err = r#"(pr-str (try (vec (aget (chunk-cons (chunk-first (range 5)) nil) "chunk")) (catch js/Error e (.-message e))))"#;
    assert_eq!(
        same_at_every_level(range_chunk_err).trim(),
        "\"[object Object] is not ISeqable\""
    );
}

/// light-cljs-1203: `vecDirect` routing produces identical behaviour and drops
/// `into`/`transduce`/map transients across uncached, cached, parallel
/// `--jobs`, and chunked builds.
#[test]
fn vec_direct_consistent_across_cache_jobs_and_chunks() {
    use light_cljs::analyzer::AnalysisOptions;
    use light_cljs::compile_cache::{CacheOptions, CompileCache};
    use light_cljs::compiler::{EntryRecorders, analyze_namespace_entry_recorded};
    use light_cljs::scheduler::Slots;

    let dir = crate::temp_dir::TempDir::new("cljs-1203-cache-jobs");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        src.join("worker.cljs"),
        "(ns worker)
         (defn pack [xs] (vec xs))",
    )
    .unwrap();
    std::fs::write(
        src.join("app.cljs"),
        "(ns app (:require [clojure.data :as data] [light.lazy :as lazy]))
         (def loader (lazy/loadable worker/pack))
         (defn main []
           (let [d (data/diff {:a 1 :b 2 :c [1 2]} {:a 1 :b 3 :c [1 4]})
                 v (vec '(10 20 30))]
             (js/console.log (pr-str [d v (vec #js [4 5]) (some? loader)]))))
         (main)",
    )
    .unwrap();

    let build =
        |jobs: usize, cache_dir: Option<&std::path::Path>| -> (PreparedApplication, String) {
            let mut host = light_cljs::MacroHost::new();
            let options = AnalysisOptions::default();
            let mut cache = cache_dir.map(|dir| {
                CompileCache::open(
                    &CacheOptions {
                        dir: dir.to_path_buf(),
                        ..Default::default()
                    },
                    &host,
                    options,
                    "app",
                )
            });
            let mut warnings = Vec::new();
            let slots = Slots::new(jobs).unwrap();
            let (program, _) = analyze_namespace_entry_recorded(
                "app",
                std::slice::from_ref(&src),
                &mut host,
                options,
                &mut warnings,
                EntryRecorders {
                    cache: cache.as_mut(),
                    slots,
                    ..Default::default()
                },
            )
            .expect("analyze app");
            if let Some(mut cache) = cache {
                cache.finish();
            }
            let prepared = light_cljs::prepare_owned_application_with_slots(
                program,
                ApplicationOptions::new(OptimizationLevel::Advanced),
                slots,
            );
            let js = prepared.emit_js_with_slots(slots);
            (prepared, js)
        };

    let cache_dir = dir.join("cache");
    let (uncached_j1, js_uncached_j1) = build(1, None);
    let (cached_cold_j1, js_cached_cold_j1) = build(1, Some(&cache_dir));
    let (cached_warm_j1, js_cached_warm_j1) = build(1, Some(&cache_dir));
    let (uncached_j4, js_uncached_j4) = build(4, None);
    let (cached_warm_j4, js_cached_warm_j4) = build(4, Some(&cache_dir));

    let expected_stdout = execute(&js_uncached_j1);
    assert_eq!(
        expected_stdout,
        "[({:c [nil 2], :b 2} {:c [nil 4], :b 3} {:c [1], :a 1}) [10 20 30] [4 5] true]\n"
    );
    for (label, built, js) in [
        ("uncached_j1", &uncached_j1, &js_uncached_j1),
        ("cached_cold_j1", &cached_cold_j1, &js_cached_cold_j1),
        ("cached_warm_j1", &cached_warm_j1, &js_cached_warm_j1),
        ("uncached_j4", &uncached_j4, &js_uncached_j4),
        ("cached_warm_j4", &cached_warm_j4, &js_cached_warm_j4),
    ] {
        let units = embedded(built);
        assert!(units.contains(&"vecDirect"), "{label}");
        assert!(!units.contains(&"vec"), "{label}");
        assert!(!units.contains(&"into"), "{label}");
        assert!(!units.contains(&"transduce"), "{label}");
        assert!(!units.contains(&"makeMap.transient"), "{label}");
        assert!(!units.contains(&"hashNodeAssocTransient"), "{label}");
        assert_eq!(execute(js), expected_stdout, "{label} stdout mismatch");
    }

    let (_, chunk_report) = uncached_j1.emit_chunks_reported();
    let chunk_report = chunk_report.expect("chunked report");
    let chunk_text = chunk_report.to_string();
    assert!(
        chunk_text.contains("vecDirect")
            && !chunk_text.contains("rt$into")
            && !chunk_text.lines().any(|line| line
                .split_whitespace()
                .any(|tok| tok == "vec" || tok == "rt$vec")),
        "chunked build should use vecDirect and omit general vec/into:\n{chunk_text}"
    );
}

#[test]
fn vec_direct_and_vector_trie_preserve_frozen_leaves() {
    // Vectors built through `vectorTrie` (`apply vector` and 34+ element
    // literals) still freeze their 32-element trie leaves so shared seq chunks
    // cannot mutate a persistent vector.
    let shared_source = r#"
        (defn leaf-array [v]
          (let [chunk (chunk-first (seq v))]
            (some (fn [k]
                    (let [x (aget chunk k)]
                      (when (and (js/Array.isArray x) (= 32 (.-length x))) x)))
                  (js/Object.keys chunk))))
        (defn check-frozen [v]
          (let [leaf (leaf-array v)
                frozen? (js/Object.isFrozen leaf)
                _ (try (aset leaf 0 :boom) (catch js/TypeError _ nil))
                strict-outcome (try
                                 ((js/Function. "a" "\"use strict\"; a[0] = 99;") leaf)
                                 :no-throw
                                 (catch js/TypeError _ :frozen))]
            [frozen? strict-outcome (first v)]))
        (let [v-apply (apply vector (range 100))
              v-lit [0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
                     16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31
                     32 33]]
          (js/console.log (pr-str [(check-frozen v-apply)
                                   (check-frozen v-lit)])))
    "#;
    let none = prepared(shared_source, OptimizationLevel::None);
    let advanced = prepared(shared_source, OptimizationLevel::Advanced);
    let expected = "[[true :frozen 0] [true :frozen 0]]\n";
    assert_eq!(execute(&none.emit_js()), expected);
    assert_eq!(execute(&advanced.emit_js()), expected);

    // At `advanced`, `(vec (range 100))` routes through `vecDirect`'s own
    // unfrozen packed trie builder, producing unfrozen packed leaves with the
    // same trie shape as `none` (`into`/transients) while leaving shared
    // `vectorTrie` untouched.
    let vec_source = r#"
        (defn root-leaf [v]
          (some (fn [k]
                  (let [x (aget v k)]
                    (when (and (js/Array.isArray x)
                               (pos? (.-length x))
                               (js/Array.isArray (aget x 0))
                               (= 32 (.-length (aget x 0))))
                      (aget x 0))))
                (js/Object.keys v)))
        (let [v (vec (range 100))
              leaf (root-leaf v)
              frozen? (js/Object.isFrozen leaf)]
          (js/console.log (pr-str [frozen? (count v) (first v) (nth v 99)])))
    "#;
    let vec_none = prepared(vec_source, OptimizationLevel::None);
    let vec_advanced = prepared(vec_source, OptimizationLevel::Advanced);
    let units = embedded(&vec_advanced);
    assert!(units.contains(&"vecDirect"));
    assert!(!units.contains(&"vec"));
    assert!(!units.contains(&"into"));
    assert_eq!(execute(&vec_none.emit_js()), "[false 100 0 99]\n");
    assert_eq!(execute(&vec_advanced.emit_js()), "[false 100 0 99]\n");

    // Mutating the public `.-arr` copy never mutates the persistent vector at
    // either `none` or `advanced`.
    let public_arr_source = r#"
        (let [v (vec (range 100))]
          (aset (.-arr (chunk-first (seq v))) 0 :boom)
          (js/console.log (pr-str (first v))))
    "#;
    assert_eq!(
        execute(&prepared(public_arr_source, OptimizationLevel::None).emit_js()),
        "0\n"
    );
    assert_eq!(
        execute(&prepared(public_arr_source, OptimizationLevel::Advanced).emit_js()),
        "0\n"
    );
}

/// light-cljs-1203: vectors built by `vecDirect` across all 14 trie-level
/// boundary sizes (`0` through `32^4 + 1 = 1,048,577`) and every major input
/// source (`range`, JS array with post-mutation, realized lazy seq, `(vec v1)`,
/// and `v1` after transient mutation) behave identically to `(into [] (range n))`
/// across persistent and transient vector operations, plus large-offset ranges.
#[test]
fn vec_direct_boundary_sizes_and_operations_match_into_and_none() {
    let source = r#"
        (def full-sizes [0 1 31 32 33 1023 1024 1025 1056 1057 32768 32769 32800])
        (defn summ [v]
          [(count v)
           (hash v)
           (when (pos? (count v)) [(nth v 0) (peek v)])
           (reduce + 0 v)])
        (defn full-ops [v n]
          [(summ v)
           (summ (conj v :x))
           (summ (conj (conj v 1) 2))
           (when (pos? n) (summ (pop v)))
           (when (> n 1) (summ (pop (pop v))))
           (when (pos? n) (summ (assoc v 0 :a (dec n) :z)))
           (summ (assoc v n :end))
           (when (> n 1024) (summ (assoc v 31 :q 32 :r 1024 :s)))
           (summ (subvec v (quot n 3) (- n (quot n 4))))
           (summ (persistent! (-> (transient v) (conj! 1) (conj! 2) (pop!) (assoc! 0 :t))))
           (when (pos? n) (summ (persistent! (pop! (transient v)))))
           (try (nth v n) (catch :default _ :oor))
           (nth v n :nf)
           (nth v -1 :nf)
           (get v n :nf)
           (= v (into [] (range n)))
           (= v (vec (range n)))
           (when (< n 2000) (pr-str v))
           (count (seq v))
           (first (rseq v))
           (reduce-kv (fn [a k x] (+ a k x)) 0 v)
           (identical? nil (meta v))
           (meta (with-meta v {:m 1}))
           (vector? v)
           (count (into v v))])
        (defn fast-summ [v]
          (let [c (count v)]
            [c
             (nth v 0)
             (nth v 31)
             (nth v 32)
             (nth v 1024)
             (nth v 32768)
             (nth v (min (dec c) 1048544))
             (peek v)]))
        (defn fast-ops [v n]
          [(fast-summ v)
           (fast-summ (conj v :x))
           (fast-summ (conj (conj v 1) 2))
           (fast-summ (pop v))
           (fast-summ (pop (pop v)))
           (fast-summ (assoc v 0 :a 31 :q 32 :r 1024 :s 32768 :u 1048544 :w (dec n) :z))
           (fast-summ (assoc v n :end))
           (fast-summ (subvec v (quot n 3) (- n (quot n 4))))
           (fast-summ (persistent! (-> (transient v) (conj! 1) (conj! 2) (pop!) (assoc! 0 :t))))
           (fast-summ (persistent! (pop! (transient v))))
           (try (nth v n) (catch :default _ :oor))
           (nth v n :nf)
           (nth v -1 :nf)
           (get v n :nf)
           (first (seq v))
           (first (rseq v))
           (identical? nil (meta v))
           (meta (with-meta v {:m 1}))
           (vector? v)])
        (let [mismatches (atom [])
              check! (fn [label n actual expected]
                       (when (not= actual expected)
                         (swap! mismatches conj [label n])))]
          (doseq [n full-sizes]
            (let [a (to-array (range n))
                  v1 (vec (range n))
                  v2 (vec a)
                  v3 (vec (doall (map identity (range n))))
                  v4 (into [] (range n))
                  _ (aset a 0 :mutated)
                  expected (full-ops v4 n)]
              (check! :vec-range n (full-ops v1 n) expected)
              (check! :vec-arr n (full-ops v2 n) expected)
              (check! :vec-lazy n (full-ops v3 n) expected)
              (let [t (transient v1)]
                (dotimes [i (min n 40)] (assoc! t i :T))
                (conj! t :T2))
              (check! :after-transient n (full-ops v1 n) expected)
              (check! :vec-of-vec n (full-ops (vec v1) n) expected)))
          (let [n 1048577
                a (to-array (range n))
                v1 (vec (range n))
                v2 (vec a)
                v3 (vec (doall (map identity (range n))))
                v4 (into [] (range n))
                _ (aset a 0 :mutated)
                expected (fast-ops v4 n)
                h4 (hash v4)
                sum4 (reduce + 0 v4)
                kv4 (reduce-kv (fn [acc k x] (+ acc k x)) 0 v4)]
            (check! :big-vec-range n (fast-ops v1 n) expected)
            (check! :big-vec-arr n (fast-ops v2 n) expected)
            (check! :big-vec-lazy n (fast-ops v3 n) expected)
            (check! :big-eq-hash n
                    [(= v1 v4) (= v2 v4) (= v3 v4)
                     (= (hash v1) h4) (= (hash v2) h4) (= (hash v3) h4)
                     (= (reduce + 0 v1) sum4)
                     (= (reduce-kv (fn [acc k x] (+ acc k x)) 0 v1) kv4)]
                    [true true true true true true true true])
            (let [t (transient v1)]
              (dotimes [i 40] (assoc! t i :T))
              (conj! t :T2))
            (check! :big-after-transient n (fast-ops v1 n) expected)
            (check! :big-vec-of-vec n (fast-ops (vec v1) n) expected))
          (let [br-vec (vec (range 9007199254740980 9007199254740990))
                br-into (into [] (range 9007199254740980 9007199254740990))]
            (check! :bigrange 10 [br-vec (count br-vec)] [br-into 10])
            (js/console.log (pr-str [@mismatches (count br-vec) (first br-vec) (peek br-vec)]))))
    "#;
    let none = prepared(source, OptimizationLevel::None);
    let advanced = prepared(source, OptimizationLevel::Advanced);
    let units = embedded(&advanced);
    assert!(
        units.contains(&"vecDirect"),
        "expected vecDirect in boundary test:\n{}",
        advanced.retention()
    );
    assert!(
        !units.contains(&"vec"),
        "boundary test should not emit general `vec`:\n{}",
        advanced.retention()
    );
    let expected = "[[] 10 9007199254740980 9007199254740989]\n";
    assert_eq!(execute(&none.emit_js()), expected);
    assert_eq!(execute(&advanced.emit_js()), expected);
}

/// light-cljs-1210: `seqToMap` (`seq-to-map-for-destructuring`, map
/// destructuring of rest/seq values, `atom` with options, `clj->js`,
/// `iteration`) selects `seqToMap.direct` (`unless: into`) when the program
/// does not keep `into`, omitting `into`, `transduce`, `transient`,
/// `persistentBang`, `conjBangOwn`, and map/set transient machinery while
/// matching `None`, `Prepare`, and `seqToMap.into` across every map invariant,
/// entry shape, bad-entry error message, and protocol override.
#[test]
fn seq_to_map_drops_into_and_transients_at_advanced() {
    let manifest = manifest();
    let embedded = |app: &PreparedApplication| -> Vec<&str> {
        app.retention()
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect()
    };
    let same_at_every_level = |source: &str| {
        let none = execute(&terse(source, OptimizationLevel::None));
        let prepare = execute(&terse(source, OptimizationLevel::Prepare));
        let advanced = execute(&terse(source, OptimizationLevel::Advanced));
        assert_eq!(prepare, none, "Prepare differed from None for:\n{source}");
        assert_eq!(advanced, none, "Advanced differed from None for:\n{source}");
        none
    };

    const FORBIDDEN: &[&str] = &[
        "seqToMap.into",
        "into",
        "transduce",
        "transient",
        "persistentBang",
        "conjBangOwn",
        "makeMap.intoMap",
        "makeMap.transient",
        "makeMap.assocTransient",
        "makeMap.persist",
        "makeMap.conjTransient",
        "hashNodeAssocTransient",
        "makeSet.conjTransient",
    ];

    let drop_cases: &[(&str, &str)] = &[
        (
            "keyword-arg rest destructuring and apply",
            r#"(defn add [& {:keys [a b c] :or {c 0}}] (+ a b c))
               (js/console.log
                 (add :a 1 :b 2)
                 (add :a 1 {:b 2 :c 3})
                 (add {:a 4 :b 5})
                 (apply add :a 10 [{:b 20 :c 30}]))"#,
        ),
        (
            "atom with options",
            r#"(let [a (atom 1 :meta {:tag :ok} :validator pos?)]
                 (js/console.log (pr-str [@a (meta a)])))"#,
        ),
        (
            "clj->js with options",
            r#"(js/console.log (js/JSON.stringify (clj->js {:a 1} :keyword-fn #(str "k_" (name %)))))"#,
        ),
        (
            "iteration with options",
            r#"(js/console.log (pr-str (take 3 (iteration inc :initk 0))))"#,
        ),
        (
            "promotion threshold, key order, duplicates, nil keys, metadata, collisions",
            r#"(deftype CollideKey [id]
                 IHash (-hash [_] 42)
                 IEquiv (-equiv [_ other] (and (instance? CollideKey other) (= id (.-id other)))))
               (let [m-empty (seq-to-map-for-destructuring (list))
                     m-nil (seq-to-map-for-destructuring nil)
                     m-s-nil (seq-to-map-for-destructuring (list nil))
                     m-s-meta (seq-to-map-for-destructuring (list ^:m {:a 1}))
                     m-9-even (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 :k9 9))
                     m-7-1 (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 {:k8 8}))
                     m-7-3 (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 {:k8 8 :k9 9 :k10 10 :k1 99}))
                     m-8-dupe (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 {:k1 99}))
                     m-8-1 (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 {:k9 9}))
                     m-2-20 (seq-to-map-for-destructuring (list :k1 1 :k2 2 {:k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 :k9 9 :k10 10 :k11 11 :k12 12 :k13 13 :k14 14 :k15 15 :k16 16 :k17 17 :k18 18 :k19 19 :k20 20 :k21 21 :k22 22}))
                     m-9-empty (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 :k9 9 {}))
                     m-9-dupe (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 :k9 9 {:k1 77}))
                     m-9-new (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 :k9 9 {:k10 10}))
                     m-nil-8 (seq-to-map-for-destructuring (list nil 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 {nil 99}))
                     m-nil-9 (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 {nil 88}))
                     m-t-meta (seq-to-map-for-destructuring (list :a 1 ^:m {:b 2}))
                     k1 (with-meta 'x {:v 1})
                     k2 (with-meta 'x {:v 2})
                     m-kmeta-am (seq-to-map-for-destructuring (list k1 10 {k2 20}))
                     m-kmeta-hm (seq-to-map-for-destructuring (list k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 {:k9 9 k2 20}))
                     c1 (->CollideKey 1) c2 (->CollideKey 2) c3 (->CollideKey 3)
                     m-col (seq-to-map-for-destructuring (list c1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 {c2 2 c3 3 c1 10}))]
                 (js/console.log (pr-str
                   [m-empty m-nil m-s-nil [m-s-meta (meta m-s-meta)]
                    [(instance? PersistentArrayMap m-9-even) (count m-9-even)]
                    [(instance? PersistentArrayMap m-7-1) (keys m-7-1)]
                    [(instance? PersistentHashMap m-7-3) (count m-7-3) (:k1 m-7-3) (:k10 m-7-3)]
                    [(instance? PersistentArrayMap m-8-dupe) (:k1 m-8-dupe) (keys m-8-dupe)]
                    [(instance? PersistentHashMap m-8-1) (count m-8-1) (:k9 m-8-1)]
                    [(instance? PersistentHashMap m-2-20) (count m-2-20) (:k1 m-2-20) (:k22 m-2-20)]
                    [(instance? PersistentArrayMap m-9-empty) (count m-9-empty)]
                    [(instance? PersistentArrayMap m-9-dupe) (:k1 m-9-dupe)]
                    [(instance? PersistentHashMap m-9-new) (count m-9-new) (:k10 m-9-new)]
                    [(instance? PersistentArrayMap m-nil-8) (get m-nil-8 nil)]
                    [(instance? PersistentHashMap m-nil-9) (get m-nil-9 nil)]
                    [m-t-meta (meta m-t-meta)]
                    [(get m-kmeta-am 'x) (meta (first (keys m-kmeta-am)))]
                    [(instance? PersistentHashMap m-kmeta-hm) (get m-kmeta-hm 'x) (meta (key (find m-kmeta-hm 'x)))]
                    [(instance? PersistentHashMap m-col) (count m-col) (get m-col c1) (get m-col c2) (get m-col c3)]])))"#,
        ),
        (
            "trailing collection types, custom entries, and bad-entry errors",
            r#"(deftype CustomEntry [k v] IMapEntry (-key [_] k) (-val [_] v))
               (deftype CustomIndexed [a b] IIndexed (-nth [_ i] (if (= i 0) a b)) (-nth [_ i nf] (if (= i 0) a (if (= i 1) b nf))))
               (deftype CustomVec [a b] IVector (-assoc-n [this _ _] this) IFn (-invoke [_ i] (if (= i 0) a b)))
               (defrecord Rec [b c])
               (defn err [f] (try (pr-str (f)) (catch :default e (str "ERR:" (.-message e)))))
               (let [hm (hash-map :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 :k9 9 :k10 10)]
                 (js/console.log (pr-str
                   [(seq-to-map-for-destructuring (list :a 1 nil))
                    (seq-to-map-for-destructuring (list :a 1 [[:b 2] [:c 3] [:a 9]]))
                    (seq-to-map-for-destructuring (list :a 1 [nil {:b 2} {:c 3}]))
                    (seq-to-map-for-destructuring (list :a 1 [(subvec [:x :b 2] 1)]))
                    (seq-to-map-for-destructuring (list :a 1 (seq {:b 2 :c 3})))
                    (seq-to-map-for-destructuring (list :a 1 (map identity {:b 2 :c 3})))
                    (seq-to-map-for-destructuring (list :a 1 #js [[:b 2] [:c 3]]))
                    (seq-to-map-for-destructuring (list :a 1 (sorted-map :b 2 :c 3)))
                    (seq-to-map-for-destructuring (list :a 1 (->Rec 2 3)))
                    (seq-to-map-for-destructuring (list :a 1 (PersistentArrayMap. nil 2 #js [:b 2 :c 3] nil)))
                    (let [m (seq-to-map-for-destructuring (list :k1 100 :extra 0 hm))]
                      [(instance? PersistentHashMap m) (count m) (:k1 m) (:extra m) (:k10 m)])
                    (let [m (seq-to-map-for-destructuring (list :k1 1 :k2 2 :k3 3 :k4 4 [[:k5 5] [:k6 6] [:k7 7] [:k8 8] [:k9 9]]))]
                      [(instance? PersistentHashMap m) (count m) (:k9 m)])
                    (seq-to-map-for-destructuring (list :a 1 [(->CustomEntry :b 2)]))
                    (seq-to-map-for-destructuring (list :a 1 [(->CustomVec :b 2)]))
                    (seq-to-map-for-destructuring (list :a 1 (reify IReduce (-reduce [_ f init] (f (f init [:b 2]) [:c 3])))))
                    (seq-to-map-for-destructuring (list :a 1 (reify ISeqable (-seq [_] (list [:b 2] [:c 3])))))
                    (seq-to-map-for-destructuring (list :a 1 [[:b 2 3]]))
                    (err #(seq-to-map-for-destructuring (list :a 1 [[:only]])))
                    (err #(seq-to-map-for-destructuring (list :a 1 [42])))
                    (err #(seq-to-map-for-destructuring (list :a 1 ["ab"])))
                    (err #(seq-to-map-for-destructuring (list :a 1 [(list :b 2)])))
                    (err #(seq-to-map-for-destructuring (list :a 1 [(->CustomIndexed :b 2)])))
                    (err #(seq-to-map-for-destructuring (list :a 1 42)))
                    (err #(seq-to-map-for-destructuring (list :a 1 [:b 2])))
                    (err #(seq-to-map-for-destructuring (list :a 1 (reify IReduce (-reduce [_ f init] (reduced (f init [:b 2])))))))])))"#,
        ),
        (
            "protocol overrides and mid-walk extend-type",
            r#"(let [e (specify! (first {:b 2}) IMapEntry (-key [_] :k-ov) (-val [_] 99))
                     m1 (seq-to-map-for-destructuring (list :a 1 [e]))
                     t (specify! {:b 2} IReduce (-reduce [_ f init] (f init [:ov 77])))
                     m2 (seq-to-map-for-destructuring (list :a 1 t))]
                 (js/console.log (pr-str [m1 m2])))
               (def fired1 (atom false))
               (deftype TriggerAssoc [id]
                 IHash (-hash [_] (+ 100 id))
                 IEquiv (-equiv [_ other]
                   (when (not @fired1)
                     (reset! fired1 true)
                     (extend-type PersistentArrayMap
                       IAssociative (-assoc [m k v] (js/console.log "custom-assoc") m)))
                   (and (instance? TriggerAssoc other) (= id (.-id other)))))
               (let [m (seq-to-map-for-destructuring (list (->TriggerAssoc 1) :v1 {(->TriggerAssoc 2) :v2 :c 3}))]
                 (js/console.log "mw1" (count m) (:c m)))
               (def fired2 (atom false))
               (deftype TriggerEntry [id]
                 IHash (-hash [_] (+ 200 id))
                 IEquiv (-equiv [_ other]
                   (when (not @fired2)
                     (reset! fired2 true)
                     (extend-type MapEntry
                       IMapEntry
                       (-key [_] :ov-mid)
                       (-val [_] 555)))
                   (and (instance? TriggerEntry other) (= id (.-id other)))))
               (let [m (seq-to-map-for-destructuring (list (->TriggerEntry 1) :v1 {(->TriggerEntry 2) :v2 :c 3}))]
                 (js/console.log "mw2" (count m) (:ov-mid m) (:c m)))"#,
        ),
    ];

    for &(label, source) in drop_cases {
        let adv = prepared(source, OptimizationLevel::Advanced);
        let units = embedded(&adv);
        for expected in ["seqToMap", "seqToMap.direct"] {
            assert!(
                units.contains(&expected),
                "{label}: expected `{expected}` in slice:\n{}",
                adv.retention()
            );
        }
        for &forbidden in FORBIDDEN {
            assert!(
                !units.contains(&forbidden),
                "{label}: should drop `{forbidden}`:\n{}",
                adv.retention()
            );
        }
        let direct_out = same_at_every_level(source);
        // Cross-check `seqToMap.direct` against `seqToMap.into` by keeping
        // `into` in a companion build so `Advanced` selects `seqToMap.into`.
        let with_into_source = format!("(def _keep_into (into {{}} []))\n{source}");
        let into_adv = prepared(&with_into_source, OptimizationLevel::Advanced);
        let into_units = embedded(&into_adv);
        assert!(
            into_units.contains(&"seqToMap.into") && !into_units.contains(&"seqToMap.direct"),
            "{label}: companion build should select `seqToMap.into`:\n{}",
            into_adv.retention()
        );
        assert_eq!(
            execute(&into_adv.emit_js()),
            direct_out,
            "{label}: `seqToMap.direct` differed from `seqToMap.into`"
        );
    }
}

/// light-cljs-1210 (opposite direction): when the program already keeps `into`,
/// `seqToMap` reuses it via `seqToMap.into` and omits `seqToMap.direct`,
/// matching `None` and `Prepare`.
#[test]
fn seq_to_map_reuses_into_when_program_keeps_into() {
    let manifest = manifest();
    let source = r#"(defn add [& {:keys [a b c] :or {c 0}}] (+ a b c))
                    (js/console.log (pr-str [(into {} [[:x 1]]) (add :a 1 :b 2) (add :a 1 {:b 2 :c 3})]))"#;
    let adv = prepared(source, OptimizationLevel::Advanced);
    let units: Vec<&str> = adv
        .retention()
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    for expected in ["seqToMap", "seqToMap.into", "into"] {
        assert!(
            units.contains(&expected),
            "expected `{expected}` in slice:\n{}",
            adv.retention()
        );
    }
    assert!(
        !units.contains(&"seqToMap.direct"),
        "should omit `seqToMap.direct` when `into` is kept:\n{}",
        adv.retention()
    );
    let none = execute(&terse(source, OptimizationLevel::None));
    let prepare = execute(&terse(source, OptimizationLevel::Prepare));
    let advanced = execute(&terse(source, OptimizationLevel::Advanced));
    assert_eq!(prepare, none);
    assert_eq!(advanced, none);
}

/// light-cljs-1210: `seqToMap.direct` produces identical behaviour and drops
/// `into` / transients across uncached, cached, parallel `--jobs`, and chunked
/// builds.
#[test]
fn seq_to_map_consistent_across_cache_jobs_and_chunks() {
    use light_cljs::analyzer::AnalysisOptions;
    use light_cljs::compile_cache::{CacheOptions, CompileCache};
    use light_cljs::compiler::{EntryRecorders, analyze_namespace_entry_recorded};
    use light_cljs::scheduler::Slots;

    let manifest = manifest();
    let embedded = |app: &PreparedApplication| -> Vec<&str> {
        app.retention()
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect()
    };

    let dir = crate::temp_dir::TempDir::new("cljs-1210-cache-jobs");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        src.join("worker.cljs"),
        "(ns worker)
         (defn combine [& {:keys [a b c] :or {c 0}}] (+ a b c))",
    )
    .unwrap();
    std::fs::write(
        src.join("app.cljs"),
        "(ns app (:require [light.lazy :as lazy]))
         (def loader (lazy/loadable worker/combine))
         (defn local [& {:keys [x y] :or {y 10}}] (+ x y))
         (defn main []
           (js/console.log (pr-str [(local :x 1 {:y 2}) (local :x 5) (some? loader)])))
         (main)",
    )
    .unwrap();

    let build =
        |jobs: usize, cache_dir: Option<&std::path::Path>| -> (PreparedApplication, String) {
            let mut host = light_cljs::MacroHost::new();
            let options = AnalysisOptions::default();
            let mut cache = cache_dir.map(|dir| {
                CompileCache::open(
                    &CacheOptions {
                        dir: dir.to_path_buf(),
                        ..Default::default()
                    },
                    &host,
                    options,
                    "app",
                )
            });
            let mut warnings = Vec::new();
            let slots = Slots::new(jobs).unwrap();
            let (program, _) = analyze_namespace_entry_recorded(
                "app",
                std::slice::from_ref(&src),
                &mut host,
                options,
                &mut warnings,
                EntryRecorders {
                    cache: cache.as_mut(),
                    slots,
                    ..Default::default()
                },
            )
            .expect("analyze app");
            if let Some(mut cache) = cache {
                cache.finish();
            }
            let prepared = light_cljs::prepare_owned_application_with_slots(
                program,
                ApplicationOptions::new(OptimizationLevel::Advanced),
                slots,
            );
            let js = prepared.emit_js_with_slots(slots);
            (prepared, js)
        };

    let cache_dir = dir.join("cache");
    let (uncached_j1, js_uncached_j1) = build(1, None);
    let (cached_cold_j1, js_cached_cold_j1) = build(1, Some(&cache_dir));
    let (cached_warm_j1, js_cached_warm_j1) = build(1, Some(&cache_dir));
    let (uncached_j4, js_uncached_j4) = build(4, None);
    let (cached_warm_j4, js_cached_warm_j4) = build(4, Some(&cache_dir));

    let expected_stdout = execute(&js_uncached_j1);
    assert_eq!(expected_stdout, "[3 15 true]\n");
    for (label, built, js) in [
        ("uncached_j1", &uncached_j1, &js_uncached_j1),
        ("cached_cold_j1", &cached_cold_j1, &js_cached_cold_j1),
        ("cached_warm_j1", &cached_warm_j1, &js_cached_warm_j1),
        ("uncached_j4", &uncached_j4, &js_uncached_j4),
        ("cached_warm_j4", &cached_warm_j4, &js_cached_warm_j4),
    ] {
        let units = embedded(built);
        assert!(units.contains(&"seqToMap.direct"), "{label}");
        assert!(!units.contains(&"seqToMap.into"), "{label}");
        assert!(!units.contains(&"into"), "{label}");
        assert!(!units.contains(&"transduce"), "{label}");
        assert!(!units.contains(&"makeMap.intoMap"), "{label}");
        assert!(!units.contains(&"makeMap.transient"), "{label}");
        assert!(!units.contains(&"hashNodeAssocTransient"), "{label}");
        assert_eq!(execute(js), expected_stdout, "{label} stdout mismatch");
    }

    let (_, chunk_report) = uncached_j1.emit_chunks_reported();
    let chunk_report = chunk_report.expect("chunked report");
    let chunk_text = chunk_report.to_string();
    assert!(
        chunk_text.contains("seqToMap.direct") && !chunk_text.contains("rt$into"),
        "chunked build should use seqToMap.direct and omit into:\n{chunk_text}"
    );
}

/// light-cljs-1215: `seqToMap.direct` constructs a fresh `ArrayMapCell` in
/// `fin` instead of mutating `cnt$LKEY` in place (preserving V8's `const`
/// field descriptor on `ArrayMapCell.cnt$LKEY`), and every downstream map
/// operation on maps of sizes `0/1/2/4/8/9/10/16/33`, trailing collection
/// kinds, metadata, hash collisions, and bad-entry errors matches `None`,
/// `Prepare`, and `seqToMap.into`.
#[test]
fn seq_to_map_direct_downstream_operations_and_fresh_array_map_cell() {
    let manifest = manifest();
    let direct_unit = manifest.unit(
        manifest
            .unit_named("seqToMap.direct")
            .expect("seqToMap.direct unit"),
    );
    let direct_body = &manifest.source()[direct_unit.body_range.clone()];
    assert!(
        direct_unit.requires.contains(&"ArrayMapCell"),
        "`seqToMap.direct` must directly require `ArrayMapCell` to construct fresh cells in `fin`"
    );
    assert!(
        !direct_body.contains(".cnt$LKEY ="),
        "`seqToMap.direct` must not mutate `cnt$LKEY` on an existing `ArrayMapCell`:\n{direct_body}"
    );

    let source = r#"
        (deftype CollideKey [id]
          IHash (-hash [_] 42)
          IEquiv (-equiv [_ other] (and (instance? CollideKey other) (= id (.-id other)))))
        (def ks (vec (map #(keyword (str "k" %)) (range 40))))
        (defn tail-hm [from to]
          (apply hash-map (mapcat (fn [i] [(nth ks i) i]) (range from to))))
        (defn odd-args [n tail]
          (concat (mapcat (fn [i] [(nth ks i) i]) (range (- n tail)))
                  [(tail-hm (- n tail) n)]))
        (defn exercise [label m]
          (let [k0 (nth ks 0)
                k1 (nth ks 1)
                k-miss :missing-key
                m-assoc-old (assoc m k0 777)
                m-assoc-new (assoc m :added 999)
                m-dissoc-hit (dissoc m k0)
                m-dissoc-miss (dissoc m k-miss)
                m-meta (with-meta m {:tag label})
                m-conj (conj m [:conj-k 555])
                s (seq m)
                rkv-sum (reduce-kv (fn [a _ v] (+ a (if (number? v) v 0))) 0 m)
                red-cnt (reduce (fn [a _] (inc a)) 0 m)]
            [label
             (instance? PersistentArrayMap m)
             (instance? PersistentHashMap m)
             (count m)
             (get m k0 :nf)
             (get m k1 :nf)
             (get m k-miss :nf)
             (contains? m k0)
             (contains? m k-miss)
             (some? (find m k0))
             (nil? (find m k-miss))
             (count m-assoc-old) (get m-assoc-old k0)
             (count m-assoc-new) (get m-assoc-new :added) (instance? PersistentHashMap m-assoc-new)
             (count m-dissoc-hit) (contains? m-dissoc-hit k0)
             (count m-dissoc-miss) (= m m-dissoc-miss)
             (if s (count s) 0) (count (keys m)) (count (vals m))
             rkv-sum red-cnt
             (count m-conj) (get m-conj :conj-k)
             (count (empty m))
             (meta m) (meta m-meta) (= m m-meta)
             (= (hash m) (hash m-dissoc-miss))]))
        (defn err [f] (try (pr-str (f)) (catch :default e (str "ERR:" (.-message e)))))
        (let [c1 (->CollideKey 1) c2 (->CollideKey 2) c3 (->CollideKey 3)
              k1 (with-meta 'sym {:v 1}) k2 (with-meta 'sym {:v 2})
              cases
              [["empty" (seq-to-map-for-destructuring (list))]
               ["size-1-nil" (seq-to-map-for-destructuring (list :k0 0 nil))]
               ["size-1-empty" (seq-to-map-for-destructuring (list :k0 0 {}))]
               ["size-2-odd" (seq-to-map-for-destructuring (odd-args 2 1))]
               ["size-2-dupe" (seq-to-map-for-destructuring (list :k0 0 {:k0 99 :k1 1}))]
               ["even-4" (seq-to-map-for-destructuring (mapcat (fn [i] [(nth ks i) i]) (range 4)))]
               ["size-8-7+1" (seq-to-map-for-destructuring (odd-args 8 1))]
               ["size-8-dupe" (seq-to-map-for-destructuring (list :k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 {:k0 88}))]
               ["size-9-8+1" (seq-to-map-for-destructuring (odd-args 9 1))]
               ["size-10-7+3" (seq-to-map-for-destructuring (concat (mapcat (fn [i] [(nth ks i) i]) (range 7)) [(assoc (tail-hm 7 10) :k0 55)]))]
               ["size-16" (seq-to-map-for-destructuring (odd-args 16 4))]
               ["size-33" (seq-to-map-for-destructuring (odd-args 33 20))]
               ["trail-sorted" (seq-to-map-for-destructuring (list :k0 0 (sorted-map :k1 1 :k2 2)))]
               ["trail-pub-am" (seq-to-map-for-destructuring (list :k0 0 (PersistentArrayMap. nil 2 #js [:k1 1 :k2 2] nil)))]
               ["trail-meta" (seq-to-map-for-destructuring (list :k0 0 ^:m {:k1 1}))]
               ["single-meta" (seq-to-map-for-destructuring (list ^:m {:k0 0 :k1 1}))]
               ["key-meta-am" (seq-to-map-for-destructuring (list k1 10 {k2 20}))]
               ["collide" (seq-to-map-for-destructuring (list c1 1 :k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 {c2 2 c3 3 c1 10}))]]
              col-m (second (last cases))
              kmeta-m (second (nth cases 16))]
          (js/console.log (pr-str
            [(vec (map (fn [[lbl m]] (exercise lbl m)) cases))
             [(get col-m c1) (get col-m c2) (get col-m c3) (get (dissoc col-m c2) c2 :gone) (get (assoc col-m c2 22) c2)]
             [(get kmeta-m 'sym) (meta (first (keys kmeta-m)))]
             [(err #(seq-to-map-for-destructuring (list :k0 0 42)))
              (err #(seq-to-map-for-destructuring (list :k0 0 [[:only]])))
              (err #(seq-to-map-for-destructuring (list :k0 0 ["ab"])))]])))
    "#;

    // Separate trailing-record check (no `dissoc`, which currently retains `into`
    // via `recordMethods.dissoc` until `light-cljs-1214`) so `seqToMap.direct`
    // runs on trailing records as well.
    let record_source = r#"
        (defrecord PairRec [k1 k2])
        (let [m (seq-to-map-for-destructuring (list :k0 0 (->PairRec 1 2)))]
          (js/console.log (pr-str
            [(instance? PersistentArrayMap m)
             (count m) (:k0 m) (:k1 m) (:k2 m)
             (count (seq m)) (count (assoc m :k3 3))
             (reduce-kv (fn [a _ v] (+ a v)) 0 m)
             (= m {:k0 0 :k1 1 :k2 2}) (= (hash m) (hash {:k0 0 :k1 1 :k2 2}))])))
    "#;

    for (label, case_src) in [("main", source), ("trailing-record", record_source)] {
        let adv = prepared(case_src, OptimizationLevel::Advanced);
        let units: Vec<&str> = adv
            .retention()
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect();
        assert!(units.contains(&"seqToMap.direct"), "{label}");
        assert!(units.contains(&"ArrayMapCell"), "{label}");
        for forbidden in ["seqToMap.into", "into", "transduce", "transient"] {
            assert!(
                !units.contains(&forbidden),
                "{label}: should omit `{forbidden}`:\n{}",
                adv.retention()
            );
        }

        let none_out = execute(&terse(case_src, OptimizationLevel::None));
        let prep_out = execute(&terse(case_src, OptimizationLevel::Prepare));
        let adv_out = execute(&adv.emit_js());
        assert_eq!(prep_out, none_out, "{label}: Prepare differed from None");
        assert_eq!(adv_out, none_out, "{label}: Advanced differed from None");

        let with_into = format!("(def _keep_into (into {{}} []))\n{case_src}");
        let into_adv = prepared(&with_into, OptimizationLevel::Advanced);
        let into_units: Vec<&str> = into_adv
            .retention()
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect();
        assert!(
            into_units.contains(&"seqToMap.into") && !into_units.contains(&"seqToMap.direct"),
            "{label}"
        );
        assert_eq!(
            execute(&into_adv.emit_js()),
            none_out,
            "{label}: `seqToMap.direct` differed from `seqToMap.into`"
        );
    }
}

#[test]
fn record_dissoc_drops_into_and_transients_at_advanced() {
    const FORBIDDEN: &[&str] = &[
        "recordDissoc.into",
        "seqToMap.into",
        "into",
        "transduce",
        "transient",
        "persistentBang",
        "conjBangOwn",
        "makeMap.intoMap",
        "makeMap.transient",
        "makeMap.assocTransient",
        "makeMap.persist",
        "makeMap.conjTransient",
        "makeSet.conjTransient",
    ];

    let core_source = r#"
        (defprotocol Extra (extra-val [this]))
        (defrecord R0 [])
        (defrecord R1 [a])
        (defrecord R2 [class z])
        (defrecord R8 [f0 f1 f2 f3 f4 f5 f6 f7])
        (defrecord R9 [f0 f1 f2 f3 f4 f5 f6 f7 f8])
        (defrecord R20 [f0 f1 f2 f3 f4 f5 f6 f7 f8 f9 f10 f11 f12 f13 f14 f15 f16 f17 f18 f19])
        (defrecord RProto [a b]
          Extra
          (extra-val [_] (+ a b)))
        (deftype CustomEntry [k v]
          IMapEntry
          (-key [_] k)
          (-val [_] v))
        (deftype CustomSeq [xs]
          ISeqable
          (-seq [_] (seq xs)))
        (defn kw-opt [& {:keys [k] :or {k 5}}] k)
        (let [kind (fn [x]
                     (cond
                       (record? x) :record
                       (instance? PersistentArrayMap x) :array-map
                       (instance? PersistentHashMap x) :hash-map
                       :else :other))
              r0 (assoc (->R0) :x 1)
              r1 (with-meta (assoc (->R1 nil) :e 2) {:tag :m1})
              r2 (assoc (->R2 1 2) nil :nv)
              r8 (with-meta (->R8 0 1 2 3 4 5 6 7) {:tag :m8})
              r8-dup (R8. 0 1 2 3 4 5 6 7 {:tag :m8d} {:f0 99} nil)
              r8+1 (with-meta (assoc r8 :e0 100) {:tag :m81})
              r9 (->R9 0 1 2 3 4 5 6 7 8)
              r20 (->R20 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19)
              r20e (assoc r20
                          :e0 100 :e1 101 :e2 102 :e3 103 :e4 104
                          :e5 105 :e6 106 :e7 107 :e8 108 :e9 109
                          nil :nv "Aa" :k1 "BB" :k2 :nilv nil)
              rp (assoc (->RProto 3 4) :e 9)
              r-sorted (R1. 1 {:ms 1} (sorted-map :z 3 :a 1 :m 2) nil)
              r-custom-seq (R1. 1 {:mr 1} (->CustomSeq [[:k1 10] [:k2 20]]) nil)
              r-custom-entry (R1. 1 {:me 1} (->CustomSeq [(->CustomEntry :ek1 11) (->CustomEntry :ek2 22)]) nil)
              r-pos-pam (R1. 1 {:mp 1} (PersistentArrayMap. nil 1 #js [:kept 10 :extra 20] nil) nil)
              d0-miss (dissoc (->R0) :x)
              d0-ext (dissoc r0 :x)
              d1-field (dissoc r1 :a)
              d1-ext (dissoc r1 :e)
              d1-miss (dissoc r1 :missing)
              d1-plain (dissoc (->R1 nil) :a)
              d2-field (dissoc r2 :z)
              d8-field (dissoc r8 :f0)
              d8-dup (dissoc r8-dup :f1)
              d81-field (dissoc r8+1 :f0)
              d9-field (dissoc r9 :f4)
              d20-field (dissoc r20 :f10)
              d20e-field (dissoc r20e :f10)
              dp-field (dissoc rp :a)
              dp-ext (dissoc rp :e)
              dp-miss (dissoc rp :missing)
              ds-field (dissoc r-sorted :a)
              dc-field (dissoc r-custom-seq :a)
              de-field (dissoc r-custom-entry :a)
              dpam-field (dissoc r-pos-pam :a)]
          (js/console.log
            (pr-str
              [(kw-opt)
               [(kind d0-miss) (count d0-miss)]
               [(kind d0-ext) (count d0-ext) (get d0-ext :x)]
               [(kind d1-field) (meta d1-field) (keys d1-field) (get d1-field :e)]
               [(kind d1-ext) (meta d1-ext) (get d1-ext :e)]
               [(kind d1-miss) (meta d1-miss) (get d1-miss :e)]
               [(kind d1-plain) (count d1-plain)]
               [(kind d2-field) (keys d2-field) (get d2-field nil) (contains? d2-field nil) (get d2-field :z)]
               [(kind d8-field) (meta d8-field) (keys d8-field)]
               [(kind d8-dup) (meta d8-dup) (keys d8-dup) (get d8-dup :f0)]
               [(kind d81-field) (meta d81-field) (count d81-field) (get d81-field :e0)]
               [(kind d9-field) (count d9-field) (contains? d9-field :f4) (count (keys d9-field))]
               [(kind d20-field) (count d20-field) (contains? d20-field :f10) (count (keys d20-field))]
               [(kind d20e-field) (count d20e-field) (get d20e-field nil) (get d20e-field "Aa")
                (get d20e-field "BB") (contains? d20e-field :nilv) (get d20e-field :nilv)]
               [(kind dp-field) (satisfies? Extra dp-field) (get dp-field :b)]
               [(kind dp-ext) (satisfies? Extra dp-ext) (extra-val dp-ext) (get dp-ext :a)]
               [(kind dp-miss) (satisfies? Extra dp-miss) (extra-val dp-miss) (get dp-miss :a)]
               [(kind ds-field) (meta ds-field) (keys ds-field)]
               [(kind dc-field) (meta dc-field) (seq dc-field)]
               [(kind de-field) (meta de-field) (seq de-field)]
               [(kind dpam-field) (meta dpam-field) (seq dpam-field)]])))
    "#;

    let adv = prepared(core_source, OptimizationLevel::Advanced);
    let units = embedded(&adv);
    for expected in [
        "recordMethods.dissoc",
        "recordDissoc",
        "recordDissoc.direct",
        "seqToMap",
        "seqToMap.direct",
    ] {
        assert!(
            units.contains(&expected),
            "expected `{expected}` in slice:\n{}",
            adv.retention()
        );
    }
    for &forbidden in FORBIDDEN {
        assert!(
            !units.contains(&forbidden),
            "record dissoc should drop `{forbidden}`:\n{}",
            adv.retention()
        );
    }

    let expected_out = "[5 [:record 0] [:record 0 nil] [:array-map {:tag :m1} (:e) 2] [:record {:tag :m1} nil] [:record {:tag :m1} 2] [:array-map 0] [:array-map (:class nil) :nv true nil] [:array-map {:tag :m8} (:f1 :f2 :f3 :f4 :f5 :f6 :f7)] [:array-map {:tag :m8d} (:f0 :f2 :f3 :f4 :f5 :f6 :f7) 99] [:hash-map {:tag :m81} 8 100] [:hash-map 8 false 8] [:hash-map 19 false 19] [:hash-map 33 :nv :k1 :k2 true nil] [:array-map false 4] [:record true 7 3] [:record true 7 3] [:array-map {:ms 1} (:m :z)] [:array-map {:mr 1} ([:k1 10] [:k2 20])] [:array-map {:me 1} ([:ek1 11] [:ek2 22])] [:array-map {:mp 1} ([:kept 10] [:extra 20])]]\n";
    let none_out = execute(&terse(core_source, OptimizationLevel::None));
    let prep_out = execute(&terse(core_source, OptimizationLevel::Prepare));
    let adv_out = execute(&adv.emit_js());
    assert_eq!(none_out, expected_out, "None output mismatch");
    assert_eq!(prep_out, expected_out, "Prepare output mismatch");
    assert_eq!(adv_out, expected_out, "Advanced output mismatch");

    // Verify `recordDissoc.direct` fallback parity without `into`: inline and
    // extended `IReduce`, `extend-type` `ISeqable`, `specify!`, and global
    // `extend-type MapEntry IMapEntry` overrides.
    let direct_override_source = r#"
        (defrecord R8 [f0 f1 f2 f3 f4 f5 f6 f7])
        (defrecord RInlineRed [a b]
          IReduce
          (-reduce [_ f] (f [:ired 1] [:ired 2]))
          (-reduce [_ f init] (f (f init [:ired 1]) [:ired 2])))
        (defrecord RExtRed [a b])
        (extend-type RExtRed
          IReduce
          (-reduce
            ([_ f] (f [:er 1] [:er 2]))
            ([_ f init] (f (f init [:er 1]) [:er 2]))))
        (defrecord RExtSeq [a b])
        (let [d-ir (dissoc (RInlineRed. 1 2) :a)
              d-er (dissoc (RExtRed. 1 2) :a)
              sp (specify! (RExtSeq. 1 2)
                   ISeqable (-seq [_] (list [:sp 7])))
              d-sp (dissoc sp :a)]
          (extend-type RExtSeq
            ISeqable
            (-seq [_] (list [:sx 1] [:sy 2])))
          (let [d-es (dissoc (RExtSeq. 1 2) :a)]
            (extend-type MapEntry
              IMapEntry
              (-key [_] :ov-k)
              (-val [_] 999))
            (let [d-ov (dissoc (assoc (->R8 0 1 2 3 4 5 6 7) :e0 100) :f0)]
              (js/console.log (pr-str [d-ir d-er d-sp d-es d-ov (count d-ov)])))))
    "#;
    let ov_adv = prepared(direct_override_source, OptimizationLevel::Advanced);
    let ov_units = embedded(&ov_adv);
    assert!(ov_units.contains(&"recordDissoc.direct"));
    assert!(!ov_units.contains(&"into"));
    let expected_ov = "[{:ired 2} {:er 2} {:sp 7} {:sx 1, :sy 2} {:ov-k 999} 1]\n";
    assert_eq!(
        execute(&terse(direct_override_source, OptimizationLevel::None)),
        expected_ov
    );
    assert_eq!(
        execute(&terse(direct_override_source, OptimizationLevel::Prepare)),
        expected_ov
    );
    assert_eq!(execute(&ov_adv.emit_js()), expected_ov);
}

#[test]
fn record_dissoc_reuses_into_when_program_keeps_into() {
    let source = r#"
        (defrecord R9 [f0 f1 f2 f3 f4 f5 f6 f7 f8])
        (defrecord R3 [a b c])
        (let [d (dissoc (assoc (->R9 0 1 2 3 4 5 6 7 8) :x 1 nil 2) :f0)
              d3 (dissoc (assoc (->R3 1 2 3) :x 1) :a)]
          (js/console.log (pr-str [(count d) (into {} d) (merge d3 {:z 1})])))
    "#;
    let adv = prepared(source, OptimizationLevel::Advanced);
    let units = embedded(&adv);
    for expected in [
        "recordMethods.dissoc",
        "recordDissoc",
        "recordDissoc.into",
        "into",
    ] {
        assert!(
            units.contains(&expected),
            "expected `{expected}` when program keeps `into`:\n{}",
            adv.retention()
        );
    }
    assert!(
        !units.contains(&"recordDissoc.direct"),
        "program keeping `into` should drop `recordDissoc.direct`:\n{}",
        adv.retention()
    );
    let expected = "[10 {nil 2, :f8 8, :f1 1, :f5 5, :f3 3, :f2 2, :f7 7, :x 1, :f6 6, :f4 4} {:b 2, :c 3, :x 1, :z 1}]\n";
    assert_eq!(execute(&terse(source, OptimizationLevel::None)), expected);
    assert_eq!(
        execute(&terse(source, OptimizationLevel::Prepare)),
        expected
    );
    assert_eq!(execute(&adv.emit_js()), expected);
}

#[test]
fn var_extended_alone_omits_make_var_and_apply() {
    let omitted = [
        "Var.ctor",
        "Var.prototype",
        "varPrototype",
        "VarCell",
        "VarCell.type",
        "makeVar",
        "definitionVar",
        "constVar",
        "apply",
        "applyDirect",
        "applyFixed",
        "applyFixedLiveArray",
        "applyTo",
        "ifnPrototype",
        "ifnApply",
        "ifnMethods",
        "makeIFn",
    ];

    // Exact minimal reproduction from light-cljs-1206: extending a called
    // protocol onto `Var` without constructing any `Var` keeps only `Var`'s
    // prototype carrier (`RootUse::Extend`).
    let minimal =
        "(defprotocol P (m [x])) (extend-type Var P (m [_] 1)) (js/console.log (m (js/Object.)))";
    let minimal_adv = prepared(minimal, OptimizationLevel::Advanced);
    let report = minimal_adv.retention();
    let root = report
        .roots
        .iter()
        .find(|root| root.name.binding == "Var")
        .unwrap_or_else(|| panic!("{report}"));
    assert_eq!(root.root_use(), RootUse::Extend);
    assert!(report.to_string().contains("rt$Var (extended)"));
    let units = embedded(&minimal_adv);
    assert!(units.contains(&"Var"), "expected `Var` carrier:\n{report}");
    for forbidden in omitted {
        assert!(
            !units.contains(&forbidden),
            "extending Var alone should omit `{forbidden}`:\n{report}"
        );
    }

    // Executable user-protocol form with `default` (no Var constructed):
    // identical output at all three levels and omits all 16 units.
    let runnable_user = r#"
        (defprotocol P (m [x]))
        (extend-protocol P
          Var (m [_] :var)
          default (m [_] :other))
        (js/console.log (pr-str [(m (js/Object.)) (m 42) (satisfies? P (js/Object.))]))
    "#;
    let runnable_user_adv = prepared(runnable_user, OptimizationLevel::Advanced);
    let runnable_user_units = embedded(&runnable_user_adv);
    assert!(runnable_user_units.contains(&"Var"));
    for forbidden in omitted {
        assert!(
            !runnable_user_units.contains(&forbidden),
            "user extend-protocol Var should omit `{forbidden}`:\n{}",
            runnable_user_adv.retention()
        );
    }
    let expected_user = "[:other :other true]\n";
    assert_eq!(
        execute(&terse(runnable_user, OptimizationLevel::None)),
        expected_user
    );
    assert_eq!(
        execute(&terse(runnable_user, OptimizationLevel::Prepare)),
        expected_user
    );
    assert_eq!(execute(&runnable_user_adv.emit_js()), expected_user);

    // Core-protocol extension on `Var` without constructing any `Var`:
    // `extendType` keeps `installMethods`/`ifnPrototype` for general core
    // dispatch, while `rt$Var (extended)` still drops `Var.ctor`,
    // `Var.prototype`, `varPrototype`, `VarCell`, `makeVar`, and `apply`.
    let runnable_core = r#"
        (extend-type Var
          ICounted (-count [_] 99))
        (js/console.log (pr-str [(count [1 2 3]) (count "ab")]))
    "#;
    let runnable_core_adv = prepared(runnable_core, OptimizationLevel::Advanced);
    let runnable_core_units = embedded(&runnable_core_adv);
    assert!(runnable_core_units.contains(&"Var"));
    for forbidden in [
        "Var.ctor",
        "Var.prototype",
        "varPrototype",
        "VarCell",
        "VarCell.type",
        "makeVar",
        "definitionVar",
        "constVar",
        "apply",
        "applyDirect",
        "applyFixed",
        "applyFixedLiveArray",
        "applyTo",
        "makeIFn",
    ] {
        assert!(
            !runnable_core_units.contains(&forbidden),
            "core extend-type Var should omit `{forbidden}`:\n{}",
            runnable_core_adv.retention()
        );
    }
    let expected_core = "[3 2]\n";
    assert_eq!(
        execute(&terse(runnable_core, OptimizationLevel::None)),
        expected_core
    );
    assert_eq!(
        execute(&terse(runnable_core, OptimizationLevel::Prepare)),
        expected_core
    );
    assert_eq!(execute(&runnable_core_adv.emit_js()), expected_core);
}

#[test]
fn var_construction_and_invocation_keep_make_var_and_apply_across_levels() {
    let required = [
        "Var",
        "Var.ctor",
        "Var.prototype",
        "varPrototype",
        "VarCell",
        "VarCell.type",
        "apply",
        "applyDirect",
        "applyFixed",
    ];

    // Every escaping Var construction or value-use site keeps `Var.ctor`,
    // `Var.prototype`, `makeVar`, and `apply`.
    for (label, source) in [
        (
            "var-special-escaping",
            "(def x 10) (let [v (var x)] (js/console.log @v))",
        ),
        (
            "reader-var-escaping",
            "(def x 10) (let [v #'x] (js/console.log @v))",
        ),
        (
            "positional-factory",
            "(js/console.log ((->Var (fn [] (fn [a] (+ a 1))) 'ns/f {:k 1}) 5))",
        ),
        (
            "constructor-new",
            "(js/console.log ((Var. (fn [] (fn [a] (+ a 1))) 'ns/f {:k 1}) 5))",
        ),
        ("resolve-form", "(def x 10) (js/console.log @(resolve 'x))"),
        (
            "var-as-value",
            "(let [f Var] (js/console.log ((f (fn [] (fn [a] (+ a 1))) 'ns/f nil) 5)))",
        ),
    ] {
        let adv = prepared(source, OptimizationLevel::Advanced);
        let units = embedded(&adv);
        for kept in required {
            assert!(
                units.contains(&kept),
                "{label} should keep `{kept}`:\n{}",
                adv.retention()
            );
        }
    }

    // Non-escaping `@(var x)`, `@#'x`, and `(#'f 41)` lower directly to live
    // binding reads/calls at `advanced` (light-cljs-1228) and drop Var units.
    for (label, source, expected) in [
        (
            "var-special-deref",
            "(def x 10) (js/console.log @(var x))",
            "10\n",
        ),
        (
            "reader-var-deref",
            "(def x 10) (js/console.log @#'x)",
            "10\n",
        ),
        (
            "literal-var-call",
            "(defn f [x] (+ x 1)) (js/console.log (#'f 41))",
            "42\n",
        ),
    ] {
        let adv = prepared(source, OptimizationLevel::Advanced);
        let units = embedded(&adv);
        for omitted in [
            "constVar",
            "definitionVar",
            "makeVar",
            "VarCell",
            "varPrototype",
            "extendInstance.varCopy",
            "makeIFn",
        ] {
            assert!(
                !units.contains(&omitted),
                "{label} should omit `{omitted}`:\n{}",
                adv.retention()
            );
        }
        assert_eq!(execute(&adv.emit_js()), expected, "{label}");
    }

    // Full behavioral matrix: `(var x)`, `#'x` calls (0..5 args, variadic, and
    // `apply` with >20 args), `deref`, `set!`/`with-redefs`/`binding`, metadata
    // (`meta`, `with-meta`, `vary-meta`, `:doc`, `:test`, `(test #'...)`),
    // `var?`, `instance? Var`, `(type #'x)`, `=`/`hash`, vars as map keys,
    // printing, and `extend-type`/`extend-protocol` on `Var` called on both a
    // real Var and a non-Var in the same program.
    let matrix = r#"
        (defprotocol P (m [x]))
        (extend-protocol P
          Var (m [v] [:var (.-sym v) @v])
          default (m [x] [:other x]))
        (def ^:dynamic *dyn* 1)
        (def ^{:doc "counter"} x 10)
        (defn ^{:test (fn [] :tested)} f
          ([] :a0)
          ([a] [:a1 a])
          ([a b] [:a2 (+ a b)])
          ([a b c] [:a3 (+ a b c)])
          ([a b c d] [:a4 (+ a b c d)])
          ([a b c d e] [:a5 (+ a b c d e)])
          ([a b c d e & more] [:am (+ a b c d e (count more))]))
        (let [vx (var x)
              vf #'f
              v-ctor (->Var (fn [] (fn [k] (* k 2))) (.-sym vx) {:tag :ctor})
              v-new (Var. (fn [] (fn [k] (* k 3))) 'custom/v {:tag :new})
              v-res (resolve 'x)
              v-meta (with-meta vx {:w 1})
              v-vary (vary-meta v-meta assoc :v 2)
              v-type ((type vx) (fn [] 77) 'typed/v {:t true})
              before-set @vx
              _ (set! x 11)
              after-set @vx
              during-redef (with-redefs [x 99] [x @vx])
              after-redef @vx
              during-bind (binding [*dyn* 22] [*dyn* @#'*dyn*])
              after-bind @#'*dyn*
              mp {vx :hit v-new :new-hit}]
          (js/console.log
            (pr-str
              [(vf)
               (vf 1)
               (vf 1 2)
               (vf 1 2 3)
               (vf 1 2 3 4)
               (vf 1 2 3 4 5)
               (apply vf [])
               (apply vf [1 2 3])
               (apply vf (range 22))
               before-set after-set during-redef after-redef during-bind after-bind
               (:doc (meta vx))
               (:name (meta vx))
               (meta v-meta)
               (meta v-vary)
               (.-_meta v-ctor)
               (test vf) (test vx)
               (var? vx) (var? v-ctor) (var? v-new) (var? v-res) (var? (js/Object.))
               (instance? Var vx) (instance? Var v-ctor) (instance? Var v-new) (instance? Var (js/Object.))
               (= (type vx) Var) @v-type (meta v-type)
               (= vx v-ctor) (= vx v-res) (= vx v-new)
               (= (hash vx) (hash v-ctor))
               (get mp v-ctor) (get mp v-new)
               (str vx) (pr-str v-new)
               (m vx) (m v-new) (m 42)
               (satisfies? P vx) (satisfies? P 42)
               (v-ctor 4) (v-new 4)])))
    "#;
    let adv = prepared(matrix, OptimizationLevel::Advanced);
    let units = embedded(&adv);
    for kept in required {
        assert!(
            units.contains(&kept),
            "matrix should keep `{kept}`:\n{}",
            adv.retention()
        );
    }
    let none_out = execute(&terse(matrix, OptimizationLevel::None));
    let prep_out = execute(&terse(matrix, OptimizationLevel::Prepare));
    let adv_out = execute(&adv.emit_js());
    let expected_matrix = "[:a0 [:a1 1] [:a2 3] [:a3 6] [:a4 10] [:a5 15] :a0 [:a3 6] [:am 27] 10 11 [99 99] 11 [22 22] 1 \"counter\" x {:w 1} {:w 1, :v 2} {:tag :ctor} :ok :no-test true true true true false true true true false true 77 {:t true} true true false true :hit :new-hit \"#'cljs.user/x\" \"#'custom/v\" [:var cljs.user/x 11] [:var custom/v #object[Function]] [:other 42] true true 8 12]\n";
    assert_eq!(none_out, expected_matrix, "None output mismatch");
    assert_eq!(prep_out, expected_matrix, "Prepare vs None mismatch");
    assert_eq!(adv_out, expected_matrix, "Advanced vs None mismatch");

    // Multi-namespace: a library namespace returns a Var while `app.main`
    // extends `Var` without constructing one itself.
    let provider = |request: &light_cljs::source_provider::LoadRequest| {
        let ns = String::from_utf16_lossy(request.namespace.name());
        let src = match ns.as_str() {
            "lib.vars" => Some((
                "lib/vars.cljs",
                "(ns lib.vars)\n(defn bump [n] (+ n 10))\n(defn get-var [] #'bump)\n",
            )),
            "app.main" => Some((
                "app/main.cljs",
                "(ns app.main (:require [lib.vars :as lv]))\n\
                 (defprotocol P (m [x]))\n\
                 (extend-protocol P Var (m [v] [(v 5) (@v 6) (var? v) (instance? Var v)]) default (m [_] :other))\n\
                 (js/console.log (pr-str [(m (lv/get-var)) (m :k)]))\n",
            )),
            _ => None,
        };
        Ok(src.map(|(file, text)| light_cljs::source_provider::SourceInput::new(file, text)))
    };
    let prog = light_cljs::compiler::analyze_namespace_entry_with_provider(
        "app.main",
        &provider,
        &mut light_cljs::MacroHost::new(),
        light_cljs::analyzer::AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
    let ns_adv = prepare_application(&prog, readable(OptimizationLevel::Advanced));
    let ns_units = embedded(&ns_adv);
    for kept in required {
        assert!(
            ns_units.contains(&kept),
            "library-returned Var should keep `{kept}`:\n{}",
            ns_adv.retention()
        );
    }
    let expected_ns = "[[15 16 true true] :other]\n";
    assert_eq!(
        execute(
            &prepare_application(&prog, ApplicationOptions::new(OptimizationLevel::None)).emit_js()
        ),
        expected_ns
    );
    assert_eq!(
        execute(
            &prepare_application(&prog, ApplicationOptions::new(OptimizationLevel::Prepare))
                .emit_js()
        ),
        expected_ns
    );
    assert_eq!(execute(&ns_adv.emit_js()), expected_ns);
}

/// light-cljs-1205 (omission direction): standalone 2-arity `filter` and
/// `remove` calls without chunked seqs, ranges, vectors, `IChunkedSeq`, or core
/// protocol extensions select `filterSeq.unchunked` and omit `filter`, `remove`,
/// `filterSeq.chunked`, `complement`, `apply`, transducer machinery, and
/// chunk/range units while matching the `None` oracle.
#[test]
fn two_arity_filter_and_remove_omit_transducers_complement_and_chunks_at_advanced() {
    let forbidden = [
        "filter",
        "remove",
        "filterSeq.chunked",
        "complement",
        "callable2",
        "apply",
        "applyDirect",
        "applyFixed",
        "transform",
        "reducingFunction",
        "fixedFn1",
        "fixedFn2",
        "collectionArity",
        "isChunkedSeq",
        "arrayChunk",
        "ArrayChunkCell",
        "chunkCons",
        "ChunkedCons",
        "chunkFirst",
        "chunkRest",
        "chunkItem",
        "chunkStore",
        "ownedChunkFirst",
        "ownedChunkRest",
        "dropFirstChunk",
        "RangeCell",
        "RangeValue",
        "IntegerRangeCell",
        "IntegerRangeValue",
        "forceRangeChunk",
        "rangeNode",
    ];
    for (label, source, is_remove, expected_out) in [
        (
            "remove-list",
            "(js/console.log (first (remove odd? (quote (1 2 3 4)))))",
            true,
            "2\n",
        ),
        (
            "filter-list",
            "(js/console.log (first (filter odd? (quote (1 2 3 4)))))",
            false,
            "1\n",
        ),
        (
            "remove-unchunked-lazy-string-array-nil",
            "(defn my-lazy [n] (lazy-seq (when (< n 10) (cons n (my-lazy (inc n))))))
             (def seen #js [0])
             (def r1 (first (remove (fn [x] (aset seen 0 (inc (aget seen 0))) (<= x 4)) (my-lazy 0))))
             (defn mp ([x] (odd? x)) ([x y] (= x y)))
             (js/console.log r1 (aget seen 0) (first (remove mp (quote (1 3 4 5)))) (first (remove odd? nil)) (first (remove #(= % \"a\") \"abc\")) (first (remove odd? #js [1 2 3])))",
            true,
            "5 6 4 null b 2\n",
        ),
        (
            "filter-unchunked-lazy-string-array-nil",
            "(defn my-lazy [n] (lazy-seq (when (< n 10) (cons n (my-lazy (inc n))))))
             (def seen #js [0])
             (def f1 (first (filter (fn [x] (aset seen 0 (inc (aget seen 0))) (> x 4)) (my-lazy 0))))
             (defn mp ([x] (odd? x)) ([x y] (= x y)))
             (js/console.log f1 (aget seen 0) (first (filter mp (quote (2 4 5 6)))) (first (filter odd? nil)) (first (filter #(= % \"b\") \"abc\")) (first (filter odd? #js [2 3 4])))",
            false,
            "5 6 5 null b 3\n",
        ),
    ] {
        let adv = prepared(source, OptimizationLevel::Advanced);
        let units = embedded(&adv);
        assert!(
            units.contains(&"filterSeq") && units.contains(&"filterSeq.unchunked"),
            "{label} should keep `filterSeq` and `filterSeq.unchunked`:\n{}",
            adv.retention()
        );
        if is_remove {
            assert!(
                units.contains(&"removeSeq"),
                "{label} should keep `removeSeq`:\n{}",
                adv.retention()
            );
        } else {
            assert!(
                !units.contains(&"removeSeq"),
                "{label} should omit `removeSeq`:\n{}",
                adv.retention()
            );
        }
        for unit in forbidden {
            assert!(
                !units.contains(&unit),
                "{label} should omit `{unit}`:\n{}",
                adv.retention()
            );
        }
        let none_out = execute(&terse(source, OptimizationLevel::None));
        let prep_out = execute(&terse(source, OptimizationLevel::Prepare));
        let adv_out = execute(&adv.emit_js());
        assert_eq!(none_out, expected_out, "{label}: None vs exact expected");
        assert_eq!(prep_out, expected_out, "{label}: Prepare vs exact expected");
        assert_eq!(adv_out, expected_out, "{label}: Advanced vs exact expected");
    }
}

/// light-cljs-1205 (opposite direction & conservative proof): every 1-arity
/// transducer call, escaping value use, wrong-arity call, or replaced core var
/// keeps the full `filter`/`remove` function; every chunked seq, range, vector,
/// `IChunkedSeq` implementation, or core protocol extension keeps
/// `filterSeq.chunked` and omits `filterSeq.unchunked`; and the full behavioral
/// matrix matches `None` across `Prepare` and `Advanced`.
#[test]
fn filter_and_remove_transducers_values_chunks_and_matrix_match_none() {
    // 1. Transducer, value, wrong-arity, and replacement uses keep full `filter`/`remove`
    // and omit `filterSeq` when `filter` itself is already kept.
    for (label, source, expected_units, forbidden_units, expected_out) in [
        (
            "filter-transducer-into",
            "(js/console.log (pr-str (into [] (filter odd?) [1 2 3 4])))",
            &[
                "filter",
                "transform",
                "reducingFunction",
                "fixedFn1",
                "fixedFn2",
            ][..],
            &[
                "filterSeq",
                "filterSeq.unchunked",
                "filterSeq.chunked",
                "filterSeq.filter",
            ][..],
            "[1 3]\n",
        ),
        (
            "remove-transducer-transduce",
            "(js/console.log (transduce (remove odd?) + 0 (range 10)))",
            &[
                "remove",
                "filter",
                "transform",
                "reducingFunction",
                "fixedFn1",
                "fixedFn2",
            ][..],
            &[
                "filterSeq",
                "filterSeq.unchunked",
                "filterSeq.chunked",
                "filterSeq.filter",
                "removeSeq",
                "complement",
                "apply",
            ][..],
            "20\n",
        ),
        (
            "filter-1arity-plus-remove-2arity",
            "(js/console.log (pr-str [(into [] (filter odd?) [1 2 3 4]) (vec (remove odd? [1 2 3 4]))]))",
            &["filter", "removeSeq", "filterSeq", "filterSeq.filter"][..],
            &[
                "filterSeq.unchunked",
                "filterSeq.chunked",
                "remove",
                "complement",
            ][..],
            "[[1 3] [2 4]]\n",
        ),
        (
            "filter-value-map",
            "(js/console.log (pr-str (mapv vec (map filter [odd? even?] [[1 2 3] [1 2 3]]))))",
            &["filter", "transform", "reducingFunction"][..],
            &[
                "filterSeq",
                "filterSeq.unchunked",
                "filterSeq.chunked",
                "filterSeq.filter",
            ][..],
            "[[1 3] [2]]\n",
        ),
        (
            "remove-value-apply",
            "(js/console.log (pr-str (vec (apply remove [odd? [1 2 3 4]]))))",
            &["remove", "filter", "transform", "reducingFunction"][..],
            &[
                "filterSeq",
                "filterSeq.unchunked",
                "filterSeq.chunked",
                "removeSeq",
                "complement",
            ][..],
            "[2 4]\n",
        ),
        (
            "filter-value-partial",
            "(js/console.log (pr-str (vec ((partial filter odd?) [1 2 3 4]))))",
            &["filter", "transform", "reducingFunction"][..],
            &[
                "filterSeq",
                "filterSeq.unchunked",
                "filterSeq.chunked",
                "filterSeq.filter",
            ][..],
            "[1 3]\n",
        ),
        (
            "remove-value-partial",
            "(js/console.log (pr-str (vec ((partial remove odd?) [1 2 3 4]))))",
            &["remove", "filter", "transform", "reducingFunction"][..],
            &[
                "filterSeq",
                "filterSeq.unchunked",
                "filterSeq.chunked",
                "removeSeq",
                "complement",
            ][..],
            "[2 4]\n",
        ),
        (
            "filter-wrong-arity",
            "(js/console.log (try (filter odd? (quote (1)) (quote (2))) (catch :default e (.-message e))))",
            &["filter", "collectionArity"][..],
            &["filterSeq", "filterSeq.chunked", "filterSeq.unchunked"][..],
            "Invalid arity: 3\n",
        ),
        (
            "remove-wrong-arity",
            "(js/console.log (try (remove) (catch :default e (.-message e))))",
            &["remove", "collectionArity"][..],
            &[
                "filterSeq",
                "filterSeq.chunked",
                "filterSeq.unchunked",
                "complement",
            ][..],
            "Invalid arity: 0\n",
        ),
        (
            "filter-realization-time-arity1-slot",
            "(def p (fn [x] (= x 1)))
             (def s (filter p (quote (1 2 3 4))))
             (set! (.-cljs$core$IFn$_invoke$arity$1 p) (fn [x] (= x 3)))
             (js/console.log (first s))",
            &["filterSeq.unchunked"][..],
            &["filter", "filterSeq.chunked", "removeSeq"][..],
            "3\n",
        ),
        (
            "replaced-filter-remove",
            "(def of filter) (def or-fn remove) (def hits (atom 0))
             (set! filter (fn [p c] (swap! hits inc) (of p c)))
             (set! remove (fn [p c] (swap! hits inc) (or-fn p c)))
             (js/console.log (first (filter odd? (quote (2 3)))) (first (remove odd? (quote (1 4)))) @hits)",
            &["filter", "remove"][..],
            &["filterSeq", "removeSeq"][..],
            "3 4 2\n",
        ),
    ] {
        let adv = prepared(source, OptimizationLevel::Advanced);
        let units = embedded(&adv);
        for unit in expected_units {
            assert!(
                units.contains(unit),
                "{label} should keep `{unit}`:\n{}",
                adv.retention()
            );
        }
        for unit in forbidden_units {
            assert!(
                !units.contains(unit),
                "{label} should omit `{unit}`:\n{}",
                adv.retention()
            );
        }
        let none_out = execute(&terse(source, OptimizationLevel::None));
        let prep_out = execute(&terse(source, OptimizationLevel::Prepare));
        let adv_out = execute(&adv.emit_js());
        assert_eq!(none_out, expected_out, "{label}: None vs exact expected");
        assert_eq!(prep_out, expected_out, "{label}: Prepare vs exact expected");
        assert_eq!(adv_out, expected_out, "{label}: Advanced vs exact expected");
    }

    // 2. Chunked-seq / range / vector / `IChunkedSeq` sources keep `filterSeq.chunked`.
    for (label, source, extra_expected, expected_out) in [
        (
            "chunked-vector",
            "(defn mp ([x] (odd? x)) ([x y] (= x y)))
             (js/console.log (first (filter odd? [2 4 5 6])) (first (remove odd? [1 3 4 5])) (first (filter mp [2 4 7])) (first (remove mp [1 3 8])) (pr-str (first (filter :a [{:b 1} {:a 9}]))) (first (filter #{3 5} (quote (1 2 3 4)))) (first (filter {2 :ok} (quote (1 2 3)))))",
            &["filterSeq.chunked", "ChunkedSeqValue"][..],
            "5 4 7 8 {:a 9} 3 2\n",
        ),
        (
            "chunked-range",
            "(defn my-lazy [n] (lazy-seq (when (< n 10) (cons n (my-lazy (inc n))))))
             (def seen-f (atom 0))
             (def seen-r (atom 0))
             (def seen-uf (atom 0))
             (def seen-ur (atom 0))
             (def f1 (first (filter (fn [x] (swap! seen-f inc) (> x 35)) (range 70))))
             (def r1 (first (take 1 (remove (fn [x] (swap! seen-r inc) (<= x 35)) (range 70)))))
             (def uf1 (first (take 1 (filter (fn [x] (swap! seen-uf inc) (> x 2)) (my-lazy 0)))))
             (def ur1 (first (take 1 (remove (fn [x] (swap! seen-ur inc) (<= x 2)) (my-lazy 0)))))
             (js/console.log f1 r1 @seen-f @seen-r uf1 ur1 @seen-uf @seen-ur (chunked-seq? (seq (filter even? (vec (range 32))))) (chunked-seq? (seq (filter even? (vec (range 33))))))",
            &["filterSeq.chunked", "rangeNode", "IntegerRangeCell", "forceRangeChunk"][..],
            "36 36 64 64 3 3 4 4 false true\n",
        ),
        (
            "chunked-deftype-IChunkedSeq",
            "(def touched (atom 0))
             (deftype MyChunk [arr]
               ICounted (-count [_] (.-length arr))
               IIndexed (-nth [_ i] (swap! touched inc) (aget arr i)) (-nth [_ i nf] (if (< i (.-length arr)) (aget arr i) nf)))
             (deftype MyCSeq [chunks idx]
               ISeqable (-seq [this] (when (< idx (.-length chunks)) this))
               ISeq (-first [_] (aget (aget chunks idx) 0)) (-rest [_] (MyCSeq. chunks (inc idx)))
               IChunkedSeq (-chunked-first [_] (MyChunk. (aget chunks idx))) (-chunked-rest [_] (MyCSeq. chunks (inc idx))))
             (let [s (MyCSeq. #js [#js [1 2 3] #js [4 5 6]] 0)]
               (js/console.log (first (filter even? s)) (first (remove odd? s)) @touched))",
            &["filterSeq.chunked", "IChunkedSeq"][..],
            "2 2 6\n",
        ),
        (
            "chunked-reify-IChunkedSeq",
            "(def cs (reify ISeqable (-seq [this] this) ISeq (-first [_] 1) (-rest [_] ())
                       IChunkedSeq (-chunked-first [_] (array-chunk #js [1 2 3])) (-chunked-rest [_] ())))
             (js/console.log (first (filter even? cs)) (first (remove odd? cs)))",
            &["filterSeq.chunked", "IChunkedSeq"][..],
            "2 2\n",
        ),
        (
            "chunked-extend-type-IChunkedSeq",
            "(deftype Box [xs] ISeqable (-seq [this] this) ISeq (-first [_] (aget xs 0)) (-rest [_] ()))
             (extend-type Box IChunkedSeq (-chunked-first [this] (array-chunk (.-xs this))) (-chunked-rest [_] ()))
             (js/console.log (first (filter even? (Box. #js [1 2 3]))) (first (remove odd? (Box. #js [1 2 3]))))",
            &["filterSeq.chunked", "IChunkedSeq"][..],
            "2 2\n",
        ),
        (
            "chunked-specify-IChunkedSeq",
            "(def o (specify! #js {} ISeqable (-seq [this] this) ISeq (-first [_] 1) (-rest [_] ())
                      IChunkedSeq (-chunked-first [_] (array-chunk #js [1 2 3])) (-chunked-rest [_] ())))
             (js/console.log (first (filter even? o)) (first (remove odd? o)))",
            &["filterSeq.chunked", "IChunkedSeq"][..],
            "2 2\n",
        ),
    ] {
        let adv = prepared(source, OptimizationLevel::Advanced);
        let units = embedded(&adv);
        for unit in extra_expected {
            assert!(
                units.contains(unit),
                "{label} should keep `{unit}`:\n{}",
                adv.retention()
            );
        }
        assert!(
            !units.contains(&"filterSeq.unchunked"),
            "{label} should omit `filterSeq.unchunked`:\n{}",
            adv.retention()
        );
        let none_out = execute(&terse(source, OptimizationLevel::None));
        let prep_out = execute(&terse(source, OptimizationLevel::Prepare));
        let adv_out = execute(&adv.emit_js());
        assert_eq!(none_out, expected_out, "{label}: None vs exact expected");
        assert_eq!(prep_out, expected_out, "{label}: Prepare vs exact expected");
        assert_eq!(adv_out, expected_out, "{label}: Advanced vs exact expected");
    }

    // 3. Full differential matrix covering all collection kinds, transducers,
    // value uses, non-boolean predicates, IFn predicates, `reduced`, laziness
    // realization counts, chunk boundaries at 32/33, infinite seqs + `take`,
    // wrong-arity errors, and unchanged `complement`.
    let matrix = r#"
        (defn unchunked-lazy [xs]
          (lazy-seq (when-let [s (seq xs)] (cons (first s) (unchunked-lazy (rest s))))))
        (defn multi-pred ([x] (odd? x)) ([x y] (= x y)))
        (deftype OddIFn [] IFn (-invoke [_ x] (odd? x)))
        (def log-u (atom []))
        (def log-c (atom []))
        (def log-r (atom []))
        (let [v-small [1 2 3 4 5]
              v-32 (vec (range 32))
              v-33 (vec (range 33))
              v-70 (vec (range 70))
              lst (quote (1 2 3 4 5))
              rng (range 10)
              rng-33 (range 33)
              rng-70 (range 70)
              rng-float (range 0 5 0.5)
              lz-u (unchunked-lazy (range 10))
              lz-c (map identity (range 40))
              st #{1 2 3 4 5}
              mp {:a 1 :b 2 :c 3}
              s "a1b2c3"
              arr #js [1 2 3 4 5]
              _ (first (filter (fn [x] (swap! log-u conj x) (> x 3)) (unchunked-lazy (range 20))))
              _ (first (filter (fn [x] (swap! log-c conj x) (> x 3)) (range 70)))
              _ (first (remove (fn [x] (swap! log-r conj x) (<= x 3)) (range 70)))
              b32-f (filter even? v-32)
              b33-f (filter even? v-33)
              b32-r (remove even? v-32)
              b33-r (remove even? v-33)
              nb-preds [(fn [x] (when (even? x) 0))
                        (fn [x] (when (even? x) ""))
                        (fn [x] (when (even? x) :ok))
                        (fn [x] (if (even? x) false nil))
                        (fn [x] (if (even? x) js/undefined true))]
              red-f (transduce (filter odd?) (fn ([r] r) ([r x] (if (> x 5) (reduced r) (conj r x)))) [] (range 20))
              red-r (transduce (remove odd?) (fn ([r] r) ([r x] (if (> x 6) (reduced r) (conj r x)))) [] (range 20))
              xf-comp (comp (filter #(> % 1)) (remove #(= % 4)))
              as-val [(mapv vec (map filter [odd? even?] [[1 2 3 4] [1 2 3 4]]))
                      (mapv vec (map remove [odd? even?] [[1 2 3 4] [1 2 3 4]]))
                      (vec (apply filter [odd? [1 2 3 4]]))
                      (vec (apply remove [odd? [1 2 3 4]]))
                      (vec ((partial filter odd?) [1 2 3 4]))
                      (vec ((partial remove odd?) [1 2 3 4]))
                      (into [] ((comp (filter odd?) (remove #(= % 3))) conj) [1 2 3 4 5])]
              ifn-res [(vec (filter :a [{:a 1} {:b 2} {:a false} {:a nil}]))
                       (vec (remove :a [{:a 1} {:b 2} {:a false} {:a nil}]))
                       (vec (filter #{2 4} [1 2 3 4 5]))
                       (vec (remove #{2 4} [1 2 3 4 5]))
                       (vec (filter {1 :x 3 false 4 nil 5 0} [1 2 3 4 5]))
                       (vec (remove {1 :x 3 false 4 nil 5 0} [1 2 3 4 5]))
                       (vec (filter multi-pred lst))
                       (vec (remove multi-pred lst))
                       (vec (filter (->OddIFn) lst))
                       (vec (remove (->OddIFn) lst))]
              comp-check [((complement (fn [] false)))
                          ((complement odd?) 2)
                          ((complement =) 1 2)
                          ((complement =) 1 1 1 2)]
              err-f0 (try (filter) (catch :default e (.-message e)))
              err-f3 (try (filter odd? [1] [2]) (catch :default e (.-message e)))
              err-r0 (try (remove) (catch :default e (.-message e)))
              err-r3 (try (remove odd? [1] [2]) (catch :default e (.-message e)))
              inf-f (vec (take 5 (filter #(zero? (mod % 3)) (range))))
              inf-r (vec (take 5 (remove even? (iterate inc 0))))]
          (js/console.log
            (pr-str
              [(vec (filter odd? v-small)) (vec (remove odd? v-small)) (filterv odd? v-small)
               (vec (filter odd? lst)) (vec (remove odd? lst)) (filterv odd? lst)
               (vec (filter odd? rng)) (vec (remove odd? rng)) (filterv odd? rng)
               (vec (filter #(== 0 (mod % 1)) rng-float)) (vec (remove #(== 0 (mod % 1)) rng-float))
               (vec (filter odd? lz-u)) (vec (remove odd? lz-u))
               (vec (filter odd? lz-c)) (vec (remove odd? lz-c))
               (sort (filter odd? st)) (sort (remove odd? st))
               (sort-by key (filter #(odd? (val %)) mp)) (sort-by key (remove #(odd? (val %)) mp))
               (vec (filter #(= % "1") s)) (vec (remove #(= % "1") s))
               (vec (filter odd? nil)) (vec (remove odd? nil)) (filterv odd? nil)
               (vec (filter odd? arr)) (vec (remove odd? arr)) (filterv odd? arr)
               (vec b32-f) (vec b33-f) (vec b32-r) (vec b33-r)
               (chunked-seq? (seq b32-f)) (chunked-seq? (seq b33-f))
               (chunked-seq? (seq b32-r)) (chunked-seq? (seq b33-r))
               (chunked-seq? (seq (filter odd? rng-33))) (chunked-seq? (seq (remove odd? rng-70)))
               (vec (filter odd? v-70)) (vec (remove odd? v-70))
               (mapv #(vec (filter % [1 2 3 4])) nb-preds)
               (mapv #(vec (remove % [1 2 3 4])) nb-preds)
               red-f red-r
               (into [] xf-comp [1 2 3 4 5])
               (transduce xf-comp + 0 [1 2 3 4 5])
               (vec (sequence xf-comp [1 2 3 4 5]))
               (vec (eduction xf-comp [1 2 3 4 5]))
               as-val ifn-res comp-check
               @log-u (count @log-c) (count @log-r)
               inf-f inf-r
               err-f0 err-f3 err-r0 err-r3])))
    "#;
    let adv = prepared(matrix, OptimizationLevel::Advanced);
    let none_out = execute(&terse(matrix, OptimizationLevel::None));
    let prep_out = execute(&terse(matrix, OptimizationLevel::Prepare));
    let adv_out = execute(&adv.emit_js());
    assert_eq!(prep_out, none_out, "matrix: Prepare vs None mismatch");
    assert_eq!(adv_out, none_out, "matrix: Advanced vs None mismatch");
    // Unchunked laziness realizes 0..4 (5 items); chunked laziness realizes one 32-item chunk.
    assert!(
        adv_out.contains("[0 1 2 3 4] 32 32"),
        "expected unchunked [0 1 2 3 4] and chunked 32/32 realization counts:\n{adv_out}"
    );
    // At None/Prepare, non-function remove predicate preserves master's `fn.call` error text.
    let bad_remove = "(js/console.log (try (first (remove 123 (quote (1 2)))) (catch :default e (.-message e))))";
    assert_eq!(
        execute(&terse(bad_remove, OptimizationLevel::None)),
        "fn.call is not a function\n"
    );
    assert_eq!(
        execute(&terse(bad_remove, OptimizationLevel::Prepare)),
        "fn.call is not a function\n"
    );
}

#[test]
fn disj_and_collection_with_meta_condition_set_dissoc_and_copy_units() {
    // 1. Standalone `disj` without constructing sets omits set-disjoin,
    // hash-set constructor/prototype, and map-dissoc units.
    let disj_no_sets = r#"
        (let [f (fn [s] [(disj) (disj s) (disj s :a) (disj s :a :b) (disj s :a :b :c)])]
          (js/console.log (pr-str (f nil))))
    "#;
    let adv_disj = prepared(disj_no_sets, OptimizationLevel::Advanced);
    let disj_units = embedded(&adv_disj);
    for forbidden in [
        "setDisjoin",
        "PersistentHashSetValue",
        "PersistentHashSetValue.disjoinSlot",
        "treeSetConstructor",
        "treeSetConstructor.disjoinSlot",
        "setPrototype",
        "makeSet",
        "HashSetCell",
        "dissoc",
        "dissocOf",
        "dissocEntries",
        "arrayMapDissoc",
        "hashMapDissoc",
        "hashNodeRemove",
    ] {
        assert!(
            !disj_units.contains(&forbidden),
            "disj without sets should omit `{forbidden}`:\n{}",
            adv_disj.retention()
        );
    }
    let expected_disj_nil = "[nil nil nil nil nil]\n";
    assert_eq!(
        execute(&terse(disj_no_sets, OptimizationLevel::None)),
        expected_disj_nil
    );
    assert_eq!(
        execute(&terse(disj_no_sets, OptimizationLevel::Prepare)),
        expected_disj_nil
    );
    assert_eq!(execute(&adv_disj.emit_js()), expected_disj_nil);

    // 2. `with-meta` on a symbol without constructing vectors, maps, sets,
    // queues, vars, reify, or meta-functions omits all unrelated copy units.
    let wm_sym_only = r#"
        (let [s (with-meta 'foo/bar nil)]
          (js/console.log (name s) (namespace s) (nil? (meta s))))
    "#;
    let adv_sym = prepared(wm_sym_only, OptimizationLevel::Advanced);
    let sym_units = embedded(&adv_sym);
    for forbidden in [
        "vectorCellCopy",
        "mapCellCopy",
        "setQueueCopy",
        "vars",
        "makeVar.copy",
        "metaFunctions",
        "fnWithMeta.meta",
        "reifyCells",
        "ReifyCell",
        "makeReify.meta",
    ] {
        assert!(
            !sym_units.contains(&forbidden),
            "with-meta on symbol should omit `{forbidden}`:\n{}",
            adv_sym.retention()
        );
    }
    let expected_sym = "bar foo true\n";
    assert_eq!(
        execute(&terse(wm_sym_only, OptimizationLevel::None)),
        expected_sym
    );
    assert_eq!(
        execute(&terse(wm_sym_only, OptimizationLevel::Prepare)),
        expected_sym
    );
    assert_eq!(execute(&adv_sym.emit_js()), expected_sym);

    // 3. `with-meta` on a vector without maps keeps `vectorCellCopy` and omits
    // `mapCellCopy`, `setQueueCopy`, `metaFunctions`, `reifyCells`, `ReifyCell`.
    let wm_vec_only = r#"
        (let [v (with-meta [1 2 3] nil)]
          (js/console.log (count v) (nth v 1) (nil? (meta v))))
    "#;
    let adv_vec = prepared(wm_vec_only, OptimizationLevel::Advanced);
    let vec_units = embedded(&adv_vec);
    assert!(vec_units.contains(&"vectorCellCopy"));
    for forbidden in [
        "mapCellCopy",
        "setQueueCopy",
        "metaFunctions",
        "reifyCells",
        "ReifyCell",
        "makeReify.meta",
    ] {
        assert!(
            !vec_units.contains(&forbidden),
            "with-meta on vector should omit `{forbidden}`:\n{}",
            adv_vec.retention()
        );
    }
    assert_eq!(execute(&adv_vec.emit_js()), "3 2 true\n");

    // 4. `with-meta` on a map keeps `mapCellCopy` and omits `setQueueCopy`,
    // `metaFunctions`, `reifyCells`, `ReifyCell`, and `makeReify.meta` (maps
    // pull `mapEntry` -> `mapEntry.meta` -> `makeVector` -> `vectorCellCopy`
    // because `(with-meta map-entry m)` returns a vector).
    let wm_map_only = r#"
        (let [m (with-meta {:a 1} nil)]
          (js/console.log (:a m) (nil? (meta m))))
    "#;
    let adv_map = prepared(wm_map_only, OptimizationLevel::Advanced);
    let map_units = embedded(&adv_map);
    assert!(map_units.contains(&"mapCellCopy"));
    for forbidden in [
        "setQueueCopy",
        "metaFunctions",
        "reifyCells",
        "ReifyCell",
        "makeReify.meta",
    ] {
        assert!(
            !map_units.contains(&forbidden),
            "with-meta on map should omit `{forbidden}`:\n{}",
            adv_map.retention()
        );
    }
    assert_eq!(execute(&adv_map.emit_js()), "1 true\n");

    // 5. Positive direction: `disj` on hash sets (array/trie/public ctor),
    // sorted sets (default/custom comparator/public ctor), nil, and custom
    // `ISet` with 0..3 keys, missing keys, and metadata preserved.
    let disj_matrix = r#"
        (deftype CustomSet [xs]
          ISet
          (-disjoin [_ k] (CustomSet. (vec (remove #(= % k) xs)))))
        (let [hs (with-meta #{:a :b :c :d} {:m :hs})
              hs-miss (disj hs :z)
              hs-miss2 (disj hs :z :y)
              hs1 (disj hs :b)
              hs2 (disj hs :a :c)
              hs3 (disj hs :a :b :c)
              big (with-meta (set (conj (vec (range 12)) nil)) {:m :big})
              big1 (disj big nil)
              big3 (disj big 0 5 11)
              big-miss (disj big 99 100)
              phs (PersistentHashSet. {:m :phs} {:x 1 :y 2 :z 3} nil)
              phs2 (disj phs :x :z)
              ss (with-meta (sorted-set :a :b :c :d) {:m :ss})
              ss-miss (disj ss :z)
              ss-miss2 (disj ss :z :y)
              ss1 (disj ss :b)
              ss2 (disj ss :a :c)
              ss3 (disj ss :a :b :c)
              ss-rev (with-meta (sorted-set-by > 1 2 3 4) {:m :rev})
              ss-rev2 (disj ss-rev 2 4)
              pts (PersistentTreeSet. {:m :pts} (sorted-map :p 1 :q 2 :r 3) nil)
              pts2 (disj pts :p :r)
              cs (disj (CustomSet. [1 2 3 4]) 2 4)
              applied (apply disj hs [:a :d])]
          (js/console.log
            (pr-str
              [(identical? hs hs-miss) (identical? hs hs-miss2)
               (count hs1) (contains? hs1 :b) (meta hs1)
               (count hs2) (contains? hs2 :d) (meta hs2)
               (vec hs3) (meta hs3)
               (count big1) (contains? big1 nil) (meta big1)
               (count big3) (contains? big3 5) (meta big3)
               (identical? big big-miss)
               (vec phs2) (meta phs2)
               (identical? ss ss-miss) (identical? ss ss-miss2)
               (vec ss1) (meta ss1)
               (vec ss2) (meta ss2)
               (vec ss3) (meta ss3)
               (vec ss-rev2) (meta ss-rev2)
               (vec pts2) (meta pts2)
               (.-xs cs)
               (count applied) (contains? applied :b) (contains? applied :a) (meta applied)
               (disj nil :a) (disj nil :a :b :c)])))
    "#;
    let adv_disj_pos = prepared(disj_matrix, OptimizationLevel::Advanced);
    let disj_pos_units = embedded(&adv_disj_pos);
    for required in [
        "setDisjoin",
        "PersistentHashSetValue",
        "PersistentHashSetValue.disjoinSlot",
        "treeSetConstructor",
        "treeSetConstructor.disjoinSlot",
        "setPrototype",
        "dissoc",
        "arrayMapDissoc",
        "hashMapDissoc",
    ] {
        assert!(
            disj_pos_units.contains(&required),
            "disj matrix should keep `{required}`:\n{}",
            adv_disj_pos.retention()
        );
    }
    let expected_disj_matrix = "[true true 3 false {:m :hs} 2 true {:m :hs} [:d] {:m :hs} 12 false {:m :big} 10 false {:m :big} true [:y] {:m :phs} true true [:a :c :d] {:m :ss} [:b :d] {:m :ss} [:d] {:m :ss} [3 1] {:m :rev} [:q] {:m :pts} [1 3] 2 true false {:m :hs} nil nil]\n";
    assert_eq!(
        execute(&terse(disj_matrix, OptimizationLevel::None)),
        expected_disj_matrix
    );
    assert_eq!(
        execute(&terse(disj_matrix, OptimizationLevel::Prepare)),
        expected_disj_matrix
    );
    assert_eq!(execute(&adv_disj_pos.emit_js()), expected_disj_matrix);

    // 6. Positive direction: `with-meta`, `vary-meta`, `clone`, and `dissoc`
    // across every collection kind, Var, reify, record, fn, and MetaFn.
    let wm_dissoc_matrix = r#"
        (defrecord Box [a b])
        (defn inc1 [n] (+ n 1))
        (let [v-small (with-meta [1 2 3] {:k :vs})
              v-big (vary-meta (vec (range 40)) assoc :k :vb)
              sv (with-meta (subvec v-big 5 8) {:k :sv})
              sv-ctor (with-meta (Subvec. nil [10 20 30] 1 3 nil) {:k :svc})
              me (with-meta (first {:x 1}) {:k :me})
              am (with-meta {:a 1 :b 2} {:k :am})
              hm (with-meta (zipmap (range 12) (range 12)) {:k :hm})
              sm (with-meta (sorted-map :b 2 :a 1) {:k :sm})
              hs (with-meta #{:a :b} {:k :hs})
              ts (with-meta (sorted-set :b :a) {:k :ts})
              q (with-meta #queue [4 5] {:k :q})
              lst (with-meta '(7 8) {:k :lst})
              elst (with-meta '() {:k :elst})
              cs (with-meta (cons 9 '(10)) {:k :cs})
              ls (with-meta (lazy-seq [11 12]) {:k :ls})
              rng (with-meta (range 3) {:k :rng})
              rep (with-meta (repeat 2 :r) {:k :rep})
              it (with-meta (iterate inc 0) {:k :it})
              cyc (with-meta (cycle [1 2]) {:k :cyc})
              sym (with-meta 'ns/s {:k :sym})
              vr (with-meta #'inc1 {:k :vr})
              rf (with-meta (reify Object (toString [_] "rf")) {:k :rf})
              rec (with-meta (->Box 1 2) {:k :rec})
              f1 (with-meta inc1 {:k :f1})
              f2 (with-meta f1 {:k :f2})
              dam (dissoc am :a)
              dhm (dissoc hm 0 5 11)
              dsm (dissoc sm :a)
              drec-decl (dissoc (assoc rec :c 3) :a)
              drec-ext (dissoc (assoc rec :c 3) :c)]
          (js/console.log
            (pr-str
              [(meta v-small) (meta (clone v-small)) (clone v-small)
               (meta v-big) (count (clone v-big))
               (meta sv) (clone sv)
               (meta sv-ctor) (clone sv-ctor)
               (meta me) me
               (meta am) (clone am)
               (meta hm) (count (clone hm))
               (meta sm) (vec (keys (clone sm)))
               (meta hs) (count (clone hs))
               (meta ts) (vec (clone ts))
               (meta q) (vec (clone q))
               (meta lst) lst (meta elst) elst
               (meta cs) (vec cs)
               (meta ls) (vec ls)
               (meta rng) (vec (clone rng))
               (meta rep) (vec rep)
               (meta it) (vec (take 2 it))
               (meta cyc) (vec (take 3 cyc))
               (meta sym) sym
               (meta vr) (@vr 9)
               (meta rf) (str rf)
               (meta rec) (meta (clone rec)) (:a rec)
               (meta f1) (f1 3) (meta f2) (f2 4)
               dam (meta dam)
               (count dhm) (contains? dhm 5) (meta dhm)
               (vec (keys dsm)) (meta dsm)
               (map? drec-decl) (record? drec-decl) (:b drec-decl) (:c drec-decl) (meta drec-decl)
               (record? drec-ext) (:a drec-ext) (contains? drec-ext :c) (meta drec-ext)])))
    "#;
    let adv_wm = prepared(wm_dissoc_matrix, OptimizationLevel::Advanced);
    let wm_units = embedded(&adv_wm);
    for required in [
        "vectorCellCopy",
        "mapCellCopy",
        "setQueueCopy",
        "makeVar.copy",
        "fnWithMeta.meta",
        "vars",
        "metaFunctions",
        "arrayMapDissoc",
        "hashMapDissoc",
        "treeMapDissoc",
        "recordMethods.dissoc",
    ] {
        assert!(
            wm_units.contains(&required),
            "with-meta/dissoc matrix should keep `{required}`:\n{}",
            adv_wm.retention()
        );
    }
    let expected_wm = "[{:k :vs} {:k :vs} [1 2 3] {:k :vb} 40 {:k :sv} [5 6 7] {:k :svc} [20 30] {:k :me} [:x 1] {:k :am} {:a 1, :b 2} {:k :hm} 12 {:k :sm} [:a :b] {:k :hs} 2 {:k :ts} [:a :b] {:k :q} [4 5] {:k :lst} (7 8) {:k :elst} () {:k :cs} [9 10] {:k :ls} [11 12] {:k :rng} [0 1 2] {:k :rep} [:r :r] {:k :it} [0 1] {:k :cyc} [1 2 1] {:k :sym} ns/s {:k :vr} 10 {:k :rf} \"rf\" {:k :rec} {:k :rec} 1 {:k :f1} 4 {:k :f2} 5 {:b 2} {:k :am} 9 false {:k :hm} [:b] {:k :sm} true false 2 3 {:k :rec} true 1 false {:k :rec}]\n";
    assert_eq!(
        execute(&terse(wm_dissoc_matrix, OptimizationLevel::None)),
        expected_wm
    );
    assert_eq!(
        execute(&terse(wm_dissoc_matrix, OptimizationLevel::Prepare)),
        expected_wm
    );
    assert_eq!(execute(&adv_wm.emit_js()), expected_wm);
}

/// light-cljs-1220: `SubvecValue` constructs `SubvecCell` with its final
/// `meta$LKEY` and `hash$LKEY` upfront (via `vectorView` / `subvecOfTrie`),
/// and vector/subvec `conj`/`assoc`/`pop`/`empty` pass `preservedMeta` into
/// `VectorCell`/`VectorViewCell` construction instead of mutating `meta$LKEY`
/// via `setMeta` afterwards (eliminating V8 `dependent field type constness
/// changed` deoptimizations in `meta`, `vectorConj`, `vectorAssoc`, and
/// `vectorPop`). Behaviour matches across `None`, `Prepare`, and `Advanced`.
#[test]
fn subvec_and_vector_updates_construct_meta_and_hash_upfront() {
    let manifest = manifest();
    let subvec_unit = manifest.unit(
        manifest
            .unit_named("SubvecValue")
            .expect("SubvecValue unit"),
    );
    let subvec_body = &manifest.source()[subvec_unit.body_range.clone()];
    assert!(
        !subvec_body.contains(".meta$LKEY =") && !subvec_body.contains(".hash$LKEY ="),
        "`SubvecValue` must construct `SubvecCell` with meta/hash upfront:\n{subvec_body}"
    );
    for unit_name in [
        "PersistentVectorValue.conj",
        "PersistentVectorValue.assoc",
        "vectorPopSlot",
        "SubvecValue.popSlot",
        "SubvecValue.assocSlot",
    ] {
        let unit = manifest.unit(manifest.unit_named(unit_name).expect(unit_name));
        assert!(
            unit.requires.contains(&"preservedMeta"),
            "`{unit_name}` should pass metadata via `preservedMeta`"
        );
        assert!(
            !unit.requires.contains(&"setMeta"),
            "`{unit_name}` should not require `setMeta` for post-construction writes"
        );
    }

    let source = r#"
        (let [m {:tag 1 :k 2}
              v (with-meta [10 20 30 40 50] m)
              vu (with-meta [10 20 30] js/undefined)
              sv (with-meta (subvec [10 20 30 40 50] 1 4) m)
              sv-ctor (cljs.core/Subvec. m [10 20 30 40 50] 1 4 777)
              sv-nil (cljs.core/Subvec. nil [10 20 30 40 50] 1 4 nil)
              sv-undef (cljs.core/Subvec. js/undefined [10 20 30 40 50] 1 4 js/undefined)
              sv-fb (cljs.core/Subvec. m #js [100 200 300 400] 1 3 888)
              c1 (conj v 60)
              a1 (assoc v 0 99)
              a2 (assoc v 0 99 1 88)
              p1 (pop v)
              p0 (pop (with-meta [1] m))
              e1 (empty v)
              sva (assoc sv 0 99)
              svp (pop sv)
              svc (conj sv 99)]
          (js/console.log
            (pr-str
              [(meta c1) c1
               (meta a1) a1
               (meta a2) a2
               (meta p1) p1
               (meta p0) p0
               (meta e1) e1
               (undefined? (meta (conj vu 40)))
               (undefined? (meta (assoc vu 0 99)))
               (undefined? (meta (pop vu)))
               (undefined? (meta (empty vu)))
               (meta sva) sva
               (meta svp) svp
               (meta svc) svc
               (meta sv-ctor) (hash sv-ctor) sv-ctor
               (meta sv-nil) sv-nil
               (undefined? (meta sv-undef)) sv-undef
               (meta sv-fb) (hash sv-fb) sv-fb])))
    "#;
    let none_out = execute(&terse(source, OptimizationLevel::None));
    let prep_out = execute(&terse(source, OptimizationLevel::Prepare));
    let adv_out = execute(&terse(source, OptimizationLevel::Advanced));
    assert_eq!(prep_out, none_out);
    assert_eq!(adv_out, none_out);
    assert!(
        none_out.contains("{:tag 1, :k 2} 777 [20 30 40]"),
        "unexpected output: {none_out}"
    );
    assert!(
        none_out.contains("{:tag 1, :k 2} 888 [200 300]"),
        "unexpected output: {none_out}"
    );
}

#[test]
fn sorted_set_pages_and_backing_map_are_demand_driven() {
    let units = |source| embedded(&prepared(source, OptimizationLevel::Advanced));
    let ordinary = units("(do (extend-type Atom ICounted (-count [_] 1)) (conj #{} 1))");
    for name in [
        "bSetStore",
        "bSetCursor",
        "bSetMap",
        "bSetOverrides",
        "bSetEdit",
    ] {
        assert!(!ordinary.contains(&name), "{name}");
    }
    let insert = units("(conj (sorted-set) 1)");
    for name in ["bSetStore", "bSetEdit"] {
        assert!(insert.contains(&name), "{name}");
    }
    for name in [
        "bSetRepair",
        "bSetMap",
        "treePut",
        "treeRemove",
        "buildSortedSet.from",
    ] {
        assert!(!insert.contains(&name), "{name}");
    }
    assert!(units("(disj (sorted-set 1) 1)").contains(&"bSetRepair"));
    assert!(units("(.-tree-map (sorted-set 1))").contains(&"bSetMap"));
    assert!(units("(subseq (sorted-set 1) >= 0)").contains(&"buildSortedSet.from"));
}

#[test]
fn sorted_set_lookup_across_the_first_split() {
    let source = r#"
        (let [xs (range 0 66 2)
              s (into (sorted-set) xs)
              by-pair (into (sorted-set-by #(compare (quot %1 2) (quot %2 2))) xs)
              supplied (PersistentTreeSet. nil {2 :two} nil)
              t (disj s 32)]
          (pr-str [(get s 0) (get s 32) (get s 34) (get s 64)
                   (get s 33 :missing) (get s 66 :missing)
                   (get by-pair 33) (get by-pair 65)
                   (get supplied 2) (get supplied 3 :missing)
                   (get (conj s nil) -1 :missing) (get t 32 :missing) (get s 32)]))"#;
    assert_eq!(
        same_at_every_level(source),
        "[0 32 34 64 :missing :missing 32 64 2 :missing :missing :missing 32]\n"
    );
}

#[test]
fn sorted_set_cursors_and_public_map_are_stable_across_levels() {
    // A slice that only walks a B+ cursor still needs the inherited
    // projection slots, even without a call to keys or vals.
    assert_eq!(
        same_at_every_level("(first (next (rseq (sorted-set 3 1 2))))"),
        "2\n"
    );
    assert_eq!(
        same_at_every_level("(first (-sorted-seq-from (sorted-set 3 1 2) 2 true))"),
        "2\n"
    );
    let source = r#"
        (let [xs (range 2050)
              s (with-meta (apply sorted-set-by > xs) {:a 1})
              t (reduce disj s (range 0 2050 2))
              u (into (empty t) xs)
              ks (with-meta (seq t) {:cursor true})
              m (.-tree-map s) k (with-meta [1] {:first true})
              reps (sorted-set-by #(compare (count %1) (count %2)) k [2] [1 2])]
          (pr-str [(count s) (count t) (= s u) (= t (set (range 1 2050 2)))
                   (= (hash s) (hash (set xs))) (meta t) (meta ks) (first (next ks))
                   (reduce + 0 (take 3 ks)) (reduce + (take 3 (rseq t)))
                   (vec (subseq t >= 68 < 58))
                   (vec (rsubseq t > 66 <= 58))
                   (identical? k (get reps [9])) (identical? reps (conj reps [8]))
                   (identical? t (disj t 2)) (vec (sorted-set 1 nil 1 0))
                   (instance? PersistentTreeMap m) (identical? m (.-tree-map (clone s)))
                   (identical? (-comparator s) (-comparator m))
                   (count m) (get m 1024 :absent) (first (keys m))
                   (count (conj s 2050)) (count s)]))"#;
    assert_eq!(
        same_at_every_level(source),
        "[2050 1025 true true true {:a 1} {:cursor true} 2047 6141 9 [67 65 63 61 59] [59 61 63 65] true true true [nil 0 1] true true true 2050 nil 2049 2051 2050]\n"
    );
    for change in [
        "(specify! (.-tree-map s) ICounted (-count [_] 9))",
        "(extend-type PersistentTreeMap ICounted (-count [_] 9))",
        "(set! (.. PersistentTreeMap -prototype -cljs$core$ICounted$_count$arity$1) (fn [_] 9))",
    ] {
        let source = format!("(let [s (sorted-set 1 2)] {change} (count s))");
        assert_eq!(same_at_every_level(&source), "9\n", "{change}");
    }
    let edits = r#"
        (let [s (sorted-set 1 2) m (.-tree-map s)]
          (specify! m
            IAssociative (-assoc [_ k v] (sorted-map 42 nil))
            IMap (-dissoc [_ k] (sorted-map 16 nil))
            IEmptyableCollection (-empty [_] (sorted-map 7 nil)))
          (pr-str [(vec (conj s 3)) (vec (disj s 1)) (vec (empty s))]))"#;
    assert_eq!(same_at_every_level(edits), "[[42] [16] [7]]\n");
}

#[test]
fn map_projections_resume_after_changes_to_sequence_slots() {
    let source = r#"
        (let [xs (vals {:a 1 :b 2 :c 3})
              before (reduce + 0 xs)]
          (set! (.-cljs$core$ISeq$_rest$arity$1 xs) (fn [_] (list 42)))
          (pr-str [before (reduce + 0 xs) (vec (next xs))]))"#;
    assert_eq!(same_at_every_level(source), "[6 43 [42]]\n");
    let change = r#"
        (let [s (vals {:a 1 :b 2 :c 3 :d 4})]
          (pr-str (reduce (fn [a x]
                            (when (= x 2)
                              (extend-type PersistentArrayMapSeq INext (-next [_] nil)))
                            (conj a x)) [] s)))"#;
    assert_eq!(same_at_every_level(change), "[1 2]\n");
}

#[test]
fn hamt_batch_assoc_slices_without_public_transients() {
    let hamt_source = r#"
        (let [base (hash-map :a 1 :b 2 :c 3 :d 4 :e 5 :f 6 :g 7 :h 8 :i 9)
              r1 (assoc base :a 10 :j 11 :k 12 :l 13)
              r2 (assoc base :a 20 :m 14 :n 15)]
          (js/console.log (pr-str [(count base) (get base :a) (count r1) (get r1 :a) (count r2) (get r2 :a)])))
    "#;
    let adv = prepared(hamt_source, OptimizationLevel::Advanced);
    let kept_units: Vec<&str> = adv.retention().units.iter().map(|u| u.name).collect();
    assert!(
        kept_units.contains(&"hashMapAssocBatch"),
        "HAMT multi-pair assoc should retain `hashMapAssocBatch`: {kept_units:?}"
    );
    assert!(
        kept_units.contains(&"PersistentHashMapValue.assocBatch"),
        "HAMT multi-pair assoc should retain `PersistentHashMapValue.assocBatch`: {kept_units:?}"
    );
    for forbidden in [
        "TransientHashMapType",
        "TransientHashMapCell",
        "TransientArrayMapType",
        "TransientArrayMapCell",
        "TransientVectorType",
        "TransientHashSetType",
        "asTransient",
        "persistTransient",
        "assocTransient",
        "hashNodeAssocTransient",
        "editableTransient",
    ] {
        assert!(
            !kept_units.contains(&forbidden),
            "HAMT multi-pair assoc must not pull transient unit `{forbidden}`: {kept_units:?}"
        );
    }
    let none_out = execute(&terse(hamt_source, OptimizationLevel::None));
    let adv_out = execute(&terse(hamt_source, OptimizationLevel::Advanced));
    assert_eq!(adv_out, none_out);
    assert_eq!(adv_out, "[9 1 12 10 11 20]\n");

    // Exercise the profitable path in the actual minified runtime. Comparing
    // descriptors by keyed string must still work after key substitution.
    let with_metadata = r#"
        (let [plain (hash-map 1 0)
              base (with-meta plain :tag)
              _ (js/startCounting)
              edited (assoc base 1 1 1 2 1 3 1 4)
              copies (js/stopCounting)]
          (js/console.log copies (get base 1) (get edited 1) (= :tag (meta edited)))
          (js/startCounting)
          (let [two (assoc base 1 1 1 2)]
            (js/console.log (js/stopCounting) (get two 1)))
          (js/startCounting)
          (let [three (assoc base 1 1 1 2 1 3)]
            (js/console.log (js/stopCounting) (get three 1)))
          (js/startCounting)
          (let [untagged (assoc plain 1 1 1 2 1 3)]
            (js/console.log (js/stopCounting) (get untagged 1))))
    "#;
    let counter = r#"
        const slice = Array.prototype.slice;
        let copies = 0;
        globalThis.startCounting = () => {
          copies = 0;
          Array.prototype.slice = function (...args) { copies++; return slice.apply(this, args); };
        };
        globalThis.stopCounting = () => { Array.prototype.slice = slice; return copies; };
    "#;
    for level in [OptimizationLevel::None, OptimizationLevel::Advanced] {
        let js = terse(with_metadata, level);
        assert_eq!(
            execute(&format!("{counter}\n{js}")),
            "1 0 4 true\n2 2\n1 3\n3 3\n"
        );
    }

    // A program with no PersistentHashMap must slice out `hashMapAssocBatch`.
    let no_hamt_source = r#"
        (let [m {:a 1 :b 2}]
          (js/console.log (:a m) (:b m)))
    "#;
    let no_hamt_adv = prepared(no_hamt_source, OptimizationLevel::Advanced);
    let no_hamt_units: Vec<&str> = no_hamt_adv
        .retention()
        .units
        .iter()
        .map(|u| u.name)
        .collect();
    for forbidden in ["hashMapAssocBatch", "PersistentHashMapValue.assocBatch"] {
        assert!(
            !no_hamt_units.contains(&forbidden),
            "program without PersistentHashMap must not keep `{forbidden}`: {no_hamt_units:?}"
        );
    }
}

const ARRAY_MAP_SLICE_COUNTER: &str = r#"
        const slice = Array.prototype.slice;
        let copies = 0;
        globalThis.startCounting = () => {
          Array.prototype.slice = function (...args) { copies++; return slice.apply(this, args); };
        };
        globalThis.stopCounting = () => { Array.prototype.slice = slice; return copies; };
    "#;

fn check_array_map_batch_slice(program: &str, unit: &str) {
    let advanced = prepared(program, OptimizationLevel::Advanced);
    let units = &advanced.retention().units;
    assert!(units.iter().any(|u| u.name == unit));
    for u in units {
        assert!(
            !matches!(
                u.name,
                "TransientArrayMapCell"
                    | "TransientHashMapCell"
                    | "asTransient"
                    | "editableTransient"
                    | "assocTransient"
                    | "removeTransient"
                    | "makeMap.dissocTransient"
                    | "persistTransient"
                    | "hashNodeAssocTransient"
            ),
            "unexpected {}",
            u.name
        );
    }
    let lookup = prepared("(get (array-map 1 2) 1)", OptimizationLevel::Advanced);
    assert!(!lookup.retention().units.iter().any(|u| u.name == unit));
}

#[test]
fn array_map_batch_assoc_copies_once_without_transients() {
    let program = r#"
        (let [m (with-meta (array-map 0 0 1 1) :tag)
              _ (js/startCounting)
              r (assoc m 0 10 1 11 2 20 0 12 3)
              copies (js/stopCounting)]
          (js/console.log copies (get m 0) (count m) (get r 0) (count r)
                         (nil? (get r 3 42)) (= :tag (meta r))))
    "#;
    for level in [OptimizationLevel::None, OptimizationLevel::Advanced] {
        let js = terse(program, level);
        assert_eq!(
            execute(&format!("{ARRAY_MAP_SLICE_COUNTER}\n{js}")),
            "0 0 2 12 4 true true\n"
        );
    }
    check_array_map_batch_slice(program, "PersistentArrayMapValue.assocBatch");
}

#[test]
fn array_map_batch_dissoc_keeps_order_without_transients() {
    let program = r#"
        (let [m (with-meta (array-map 0 10 1 11 2 12 3 13 4 14 nil 15) :tag)
              _ (js/startCounting)
              r (dissoc m 1 1 nil 9 2 3)
              copies (js/stopCounting)]
          (js/console.log copies (pr-str r) (count m) (get m 1) (= :tag (meta r))))
    "#;
    // The full runtime exposes the host equality dispatcher. Both misses
    // take a slice there. The advanced slice can reuse the first hit.
    for (level, slices) in [
        (OptimizationLevel::None, 2),
        (OptimizationLevel::Advanced, 0),
    ] {
        let js = terse(program, level);
        assert_eq!(
            execute(&format!("{ARRAY_MAP_SLICE_COUNTER}\n{js}")),
            format!("{slices} {{0 10, 4 14}} 6 11 true\n")
        );
    }
    check_array_map_batch_slice(program, "PersistentArrayMapValue.dissocBatch");
}

#[test]
fn fixed_collection_edits_do_not_keep_variadic_batch_paths() {
    let source = "(let [m (assoc (hash-map :a 1) :b 2)] (pr-str (conj [] (dissoc m :a))))";
    let app = prepared(source, OptimizationLevel::Advanced);
    for unit in &app.retention().units {
        assert!(
            !unit.name.ends_with("Batch") && unit.name != "batchSlot",
            "{}",
            unit.name
        );
    }
    assert_eq!(same_at_every_level(source), "[{:b 2}]\n");
}

#[test]
fn distinct_uses_private_persistent_keys_only_without_core_extensions() {
    let source = r#"
        (let [xs [nil 1 2 3 4 5 6 7 8 9 10 9 nil :a :a [1] [1]]]
          (pr-str [(vec (distinct xs)) (into [] (distinct) xs)]))"#;
    let app = prepared(source, OptimizationLevel::Advanced);
    assert!(
        app.retention()
            .units
            .iter()
            .any(|u| u.name == "distinctKeys")
    );
    assert!(
        !app.retention()
            .units
            .iter()
            .any(|u| u.name == "PersistentHashSetValue")
    );
    assert_eq!(
        same_at_every_level(source),
        "[[nil 1 2 3 4 5 6 7 8 9 10 :a [1]] [nil 1 2 3 4 5 6 7 8 9 10 :a [1]]]\n"
    );
    let extended = "(extend-type PersistentHashSet ICollection (-conj [s x] s)) (pr-str (vec (distinct [1 1])))";
    assert_eq!(same_at_every_level(extended), "[1 1]\n");
}

#[test]
fn fixed_callable_types_skip_extended_method_installation() {
    let fixed = r#"
        (deftype Adder [n] IFn (-invoke [_ x] (+ n x)))
        (let [a (Adder. 4) b (reify IFn (-invoke [_] 3))]
          (pr-str [(a 2) (b) (apply a [3])]))"#;
    let extended = r#"
        (deftype Named [s] Object (toString [_] s))
        (.toString (Named. "text"))"#;
    for (source, expected, needs_extended) in
        [(fixed, "[6 3 7]\n", false), (extended, "text\n", true)]
    {
        let app = prepared(source, OptimizationLevel::Advanced);
        assert_eq!(
            app.retention()
                .units
                .iter()
                .any(|u| u.name == "installMethods.extended"),
            needs_extended,
        );
        assert_eq!(same_at_every_level(source), expected);
    }
}

#[test]
fn read_only_entry_callbacks_do_not_keep_protocol_mutation() {
    let source = "(pr-str (mapv val (sort-by (comp name key) {:b 2 :a 1})))";
    let app = prepared(source, OptimizationLevel::Advanced);
    assert!(!app.retention().units.iter().any(|u| u.name == "extendType"));
    assert_eq!(same_at_every_level(source), "[1 2]\n");
}
