//! Output size ratchet and cross-level differential execution for a fixed set of
//! small programs (docs/advanced-optimization.md, Phase 0).
//!
//! Every fixture has one byte ceiling per optimization level for the emitted
//! JavaScript expression (`prepare_application(..).emit_js()`, bytes before gzip).
//! The ratchet fails when any output grows past its ceiling. The fixtures and
//! their ceilings live in tests/support/ratchet_fixtures.rs, which says how to
//! move a ceiling; benches/compiler.rs `--levels` measures startup for the same
//! set. Print the current table with
//! `cargo nextest run --test compiler size_ratchet:: --no-capture`.
//!
//! Every fixture also pins `ApplicationStats::removed_definitions` per level, so
//! a change in what preparation removes shows up next to the sizes.
//!
//! The same fixtures run in Node at every level and must print the same output
//! as `OptimizationLevel::None`, the oracle.
#[path = "../support/ratchet_fixtures.rs"]
pub(super) mod ratchet_fixtures;

use super::optimization::execute;
use crate::temp_dir::TempDir;
use light_cljs::analyzer::AnalysisOptions;
use light_cljs::chunks::ChunkedOutput;
use light_cljs::compiler::{analyze_namespace_entry, analyze_namespace_entry_with_provider};
use light_cljs::source_provider::{LoadError, LoadRequest, SourceInput};
use light_cljs::{
    ApplicationOptions, ChunkedRetention, MacroHost, OptimizationLevel, Program, analyze, parse,
    prepare_application,
};
use ratchet_fixtures::{
    FEATURES_CHUNK_CEILINGS, FIXTURES, Fixture, NAMESPACE_FIXTURES, NamespaceFixture,
};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

fn program(fixture: &Fixture) -> Program {
    let source = fixture.source;
    analyze(source, &parse(source).unwrap())
        .unwrap_or_else(|error| panic!("{}: {error}", fixture.name))
}

/// The program of `fixture`, from its entry over its in-memory source root.
fn namespace_program(fixture: &NamespaceFixture) -> Program {
    let files = fixture.files;
    let provider = |request: &LoadRequest| -> Result<Option<SourceInput>, LoadError> {
        let namespace = String::from_utf16_lossy(request.namespace.name());
        let path = format!("{}.cljs", namespace.replace('.', "/").replace('-', "_"));
        Ok(files
            .iter()
            .find(|(file, _)| *file == path)
            .map(|(file, source)| SourceInput::new(*file, *source)))
    };
    analyze_namespace_entry_with_provider(
        fixture.entry,
        &provider,
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap_or_else(|error| panic!("{}: {error}", fixture.name))
}

/// A program the ratchet pins, from [`FIXTURES`] or [`NAMESPACE_FIXTURES`].
struct Pinned {
    name: &'static str,
    program: Program,
    ceilings: [usize; 3],
    removed: [usize; 3],
    printed: &'static str,
}

/// Every pinned program, the fixtures of one source text first.
fn pinned() -> Vec<Pinned> {
    FIXTURES
        .iter()
        .map(|fixture| Pinned {
            name: fixture.name,
            program: program(fixture),
            ceilings: fixture.ceilings,
            removed: fixture.removed,
            printed: fixture.printed,
        })
        .chain(NAMESPACE_FIXTURES.iter().map(|fixture| Pinned {
            name: fixture.name,
            program: namespace_program(fixture),
            ceilings: fixture.ceilings,
            removed: fixture.removed,
            printed: fixture.printed,
        }))
        .collect()
}

fn emit(program: &Program, level: OptimizationLevel) -> String {
    prepare_application(program, ApplicationOptions::new(level)).emit_js()
}

/// Run `js` in Node and `console.log` its value, except that a function prints
/// as `#function`: Node would list its compiler-owned ABI properties, whose
/// names a level may change.
fn printed(js: &str) -> String {
    execute(&format!(
        "const value = {js};\nconsole.log(typeof value === \"function\" ? \"#function\" : value);"
    ))
}

pub(crate) fn thousands(n: usize) -> String {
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

#[test]
fn emitted_sizes_stay_under_their_ceilings() {
    let mut table = format!("{:<16}", "bytes / ceiling");
    for level in OptimizationLevel::ALL {
        write!(table, " {:>20}", level.name()).unwrap();
    }
    table.push('\n');
    let mut exceeded = Vec::new();
    for fixture in pinned() {
        write!(table, "{:<16}", fixture.name).unwrap();
        for (level, ceiling) in OptimizationLevel::ALL.into_iter().zip(fixture.ceilings) {
            let size = emit(&fixture.program, level).len();
            let mark = if size > ceiling {
                exceeded.push(format!("{} at {level}", fixture.name));
                '!'
            } else {
                ' '
            };
            let cell = format!("{} / {}", thousands(size), thousands(ceiling));
            write!(table, " {cell:>19}{mark}").unwrap();
        }
        table.push('\n');
    }
    println!("{table}");
    assert!(
        exceeded.is_empty(),
        "emitted JavaScript grew past its ratchet ceiling for {}; \
         shrink the output or raise the ceiling with a reason (marked !):\n{table}",
        exceeded.join(", ")
    );
}

#[test]
fn removed_definitions_match_each_fixture() {
    for fixture in pinned() {
        let removed = OptimizationLevel::ALL.map(|level| {
            prepare_application(&fixture.program, ApplicationOptions::new(level))
                .stats()
                .removed_definitions
        });
        assert_eq!(
            removed, fixture.removed,
            "{}: removed definitions at none, prepare, advanced",
            fixture.name
        );
    }
}

#[test]
fn fixtures_print_identical_results_at_every_level() {
    for fixture in pinned() {
        let outputs = OptimizationLevel::ALL.map(|level| printed(&emit(&fixture.program, level)));
        assert_eq!(
            outputs[0], fixture.printed,
            "{} at none (the oracle)",
            fixture.name
        );
        for (level, output) in OptimizationLevel::ALL.into_iter().zip(&outputs).skip(1) {
            assert_eq!(output, &outputs[0], "{} at {level}", fixture.name);
        }
    }
}

/// The Phase 1 exit criterion of docs/code-splitting.md (light-cljs-272): at
/// `advanced`, `features` costs under 200 bytes per `light.lazy/loadable` site
/// more than `features-direct`, the same example reading its two targets
/// directly, the `Loadable` type and `light.lazy/load` included.
#[test]
fn features_loadable_sites_cost_under_200_bytes_each_at_advanced() {
    let size = |name: &str| {
        let fixture = NAMESPACE_FIXTURES
            .iter()
            .find(|fixture| fixture.name == name)
            .unwrap();
        emit(&namespace_program(fixture), OptimizationLevel::Advanced).len()
    };
    let (loadables, direct) = (size("features"), size("features-direct"));
    let sites = 2;
    assert!(
        loadables < direct + 200 * sites,
        "features is {loadables} bytes at advanced, features-direct {direct}: {} bytes a site",
        loadables.saturating_sub(direct) / sites
    );
}

/// The `eight-records` fixture with its first `records` records and its first
/// `deftypes` deftypes.
fn types_program(records: usize, deftypes: usize) -> String {
    const BODIES: [&str; 8] = [
        "(+ a b)", "(- a b)", "(* a b)", "(+ b a)", "(- b a)", "(* b a)", "(+ a a)", "(* b b)",
    ];
    let mut source = String::from("(defprotocol Shape (area [s]))\n");
    for (index, body) in BODIES.iter().enumerate().take(records) {
        writeln!(
            source,
            "(defrecord R{} [a b] Shape (area [_] {body}))",
            index + 1
        )
        .unwrap();
    }
    for (index, body) in BODIES.iter().rev().enumerate().take(deftypes) {
        writeln!(
            source,
            "(deftype T{} [a b] Shape (area [_] {body}))",
            index + 1
        )
        .unwrap();
    }
    let values: Vec<String> = (1..=records)
        .map(|n| format!("(->R{n} {n} {})", n + 1))
        .chain((1..=deftypes).map(|n| format!("(T{n}. {} {})", n + 8, n + 9)))
        .collect();
    write!(
        source,
        "(reduce (fn [t s] (+ t (area s) (.-a s))) 0 [{}])",
        values.join(" ")
    )
    .unwrap();
    source
}

/// light-cljs-264: at `Advanced` each record of `eight-records` past the
/// first adds at most 230 bytes, and each deftype at most 200: a type is its
/// constructor, method entries and factory, around the runtime's
/// `defineType` (benchmarks/compiler.md, "Per-type output"). Since
/// light-cljs-346 the constructor is a class with a brand of its own and its
/// check, 10 bytes more than the function a record had (220).
#[test]
fn each_type_of_eight_records_costs_at_most_its_budget() {
    let fixture = FIXTURES
        .iter()
        .find(|fixture| fixture.name == "eight-records")
        .unwrap();
    assert_eq!(types_program(8, 8), fixture.source);
    let size = |records, deftypes| {
        let source = types_program(records, deftypes);
        let program = analyze(&source, &parse(&source).unwrap()).unwrap();
        emit(&program, OptimizationLevel::Advanced).len()
    };
    let added = |sizes: Vec<usize>| -> Vec<usize> {
        sizes.windows(2).map(|pair| pair[1] - pair[0]).collect()
    };
    let records = added((1..=8).map(|records| size(records, 8)).collect());
    let deftypes = added((1..=8).map(|deftypes| size(8, deftypes)).collect());
    println!("bytes per extra record: {records:?}\nbytes per extra deftype: {deftypes:?}");
    assert!(records.iter().all(|&bytes| bytes <= 230), "{records:?}");
    assert!(deftypes.iter().all(|&bytes| bytes <= 200), "{deftypes:?}");
}

/// `protocols` protocols of two one-argument methods, all implemented by one
/// record, with every method called as a value.
fn protocols_program(protocols: usize) -> String {
    let mut source = String::new();
    let mut implementations = String::new();
    let mut methods = Vec::new();
    for n in 1..=protocols {
        writeln!(source, "(defprotocol P{n} (p{n}a [x]) (p{n}b [x]))").unwrap();
        write!(
            implementations,
            " P{n} (p{n}a [_] (+ v {n})) (p{n}b [_] (* v {n}))"
        )
        .unwrap();
        methods.extend([format!("p{n}a"), format!("p{n}b")]);
    }
    writeln!(source, "(defrecord R [v]{implementations})").unwrap();
    write!(
        source,
        "(reduce + 0 (map #(% (->R 2)) [{}]))",
        methods.join(" ")
    )
    .unwrap();
    source
}

/// light-cljs-265: at `Advanced` each protocol of two methods past the first
/// adds at most 400 bytes (upstream `:advanced` adds 488 for the same
/// program; benchmarks/compiler.md, "Per-method protocol dispatchers"), of
/// which each method's own dispatcher is about 60 (53 before light-cljs-1022
/// tested its receiver as `r0 != null`), and since light-cljs-1058 its
/// slot's name, about 15, which the slot-code table no longer holds (350
/// before); 398 since light-cljs-1069, whose dispatcher is the function
/// itself and spells its slot twice, as upstream's does, where a factory
/// V8 compiled at load took the slot (375 before).
#[test]
fn each_two_method_protocol_costs_at_most_its_budget() {
    let size = |protocols| {
        let source = protocols_program(protocols);
        let program = analyze(&source, &parse(&source).unwrap()).unwrap();
        let js = emit(&program, OptimizationLevel::Advanced);
        let expected: usize = (1..=protocols).map(|n| 2 + 3 * n).sum();
        assert_eq!(
            execute(&format!("console.log({js});")),
            format!("{expected}\n")
        );
        js.len()
    };
    let sizes: Vec<usize> = (1..=4).map(size).collect();
    let added: Vec<usize> = sizes.windows(2).map(|pair| pair[1] - pair[0]).collect();
    println!("bytes per extra two-method protocol: {added:?}");
    assert!(added.iter().all(|&bytes| bytes <= 400), "{added:?}");
}

/// The chunked build of `program` at `Advanced` and its size report.
fn advanced_chunks(program: &Program) -> (ChunkedOutput, ChunkedRetention) {
    let prepared = prepare_application(
        program,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let (output, report) = prepared.emit_chunks_reported();
    (
        output,
        report.expect("an `Advanced` build of several chunks has a size report"),
    )
}

/// light-cljs-280 (docs/code-splitting.md, "Phase 3"): at `advanced` each
/// file of the `features` fixture's chunked build stays under its ceiling in
/// [`FEATURES_CHUNK_CEILINGS`], and the build writes exactly those files.
#[test]
fn features_chunk_sizes_stay_under_their_ceilings() {
    let fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "features")
        .unwrap();
    let (output, report) = advanced_chunks(&namespace_program(fixture));
    let mut table = format!("{:<28} {:>20}\n", "chunk", "bytes / ceiling");
    let mut exceeded = Vec::new();
    for (file, chunk) in output.files.iter().zip(&report.chunks) {
        assert_eq!(chunk.bytes, file.source.len(), "{}", file.name);
        let ceiling = FEATURES_CHUNK_CEILINGS
            .iter()
            .find(|(name, _)| *name == file.name)
            .map(|&(_, ceiling)| ceiling);
        let size = file.source.len();
        let mark = if ceiling.is_none_or(|ceiling| size > ceiling) {
            exceeded.push(file.name.clone());
            '!'
        } else {
            ' '
        };
        let cell = format!(
            "{} / {}",
            thousands(size),
            ceiling.map_or("none".to_owned(), thousands)
        );
        writeln!(table, "{:<28} {cell:>19}{mark}", file.name).unwrap();
    }
    println!("{table}");
    assert!(
        exceeded.is_empty(),
        "a chunk of the features example grew past its ratchet ceiling or has none: {}; \
         shrink it or raise the ceiling with a reason (marked !):\n{table}",
        exceeded.join(", ")
    );
    assert_eq!(
        output
            .files
            .iter()
            .map(|file| file.name.as_str())
            .collect::<Vec<_>>(),
        FEATURES_CHUNK_CEILINGS
            .iter()
            .map(|&(name, _)| name)
            .collect::<Vec<_>>()
    );
}

/// The bytes of startup's chunk loading in examples/features at `advanced`,
/// which the Goal's startup target does not count by the user's decision of
/// 2026-10-20 (docs/code-splitting.md, "Open questions", "Startup's chunk
/// loading"): the runtime's `Loadable` type (255), the `lazy$` helper with
/// its binding (249; `chunks::terse_chunks_write_their_runtime_units_at_module_level`
/// bounds it), the two sites' `lazy$` calls and import thunks (97 more than
/// the `nil`s the application without its features has), and
/// `light.lazy/Loadable`'s definition (11), measured by light-cljs-353 on
/// master `8221e3b`. The application without its features cannot need any
/// of it, so the startup check takes it out before comparing.
const FEATURES_STARTUP_LOADER: usize = 612;

/// How many bytes the startup chunk of examples/features may exceed the
/// application without its features by at `advanced`, not counting the
/// units startup holds only for the features or [`FEATURES_STARTUP_LOADER`].
/// Measured 172 on master `030e618`: the export lines through which the
/// features read startup's runtime (96) and the longer names of a program
/// that holds its features. Rounded up to the next 100 bytes, under the
/// Goal's 200 bytes per `loadable` (400 here). The starting slack of
/// light-cljs-280, the larger of 10% and 1,000 bytes, was 1,500 when chunk
/// loading still counted (1,487 bytes over, before light-cljs-353). 300
/// since light-cljs-1011 (201 over), whose keyword constants carry their
/// hashes.
const FEATURES_STARTUP_SLACK: usize = 300;

/// The analyzed program of entry `app.main` under the source root `root`.
fn root_program(root: &Path) -> Program {
    analyze_namespace_entry(
        "app.main",
        &[root.to_path_buf()],
        &mut MacroHost::new(),
        AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap_or_else(|error| panic!("{}: {error}", root.display()))
}

/// `text` with each `light.lazy/loadable` form, `(lazy/loadable ...)` or
/// `(light.lazy/loadable ...)`, replaced by `nil`.
fn without_loadables(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = ["(lazy/loadable ", "(light.lazy/loadable "]
        .iter()
        .filter_map(|form| rest.find(form))
        .min()
    {
        out.push_str(&rest[..start]);
        let mut depth = 0;
        let end = rest[start..]
            .char_indices()
            .find_map(|(at, c)| {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                (depth == 0).then_some(start + at + 1)
            })
            .expect("a closed loadable form");
        out.push_str("nil");
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Write the sources under `from` into `to` without the files `removed`,
/// and with each loadable form `nil`, as `bb benchmarks/features.bb`
/// generates its variants.
fn copy_without(from: &Path, to: &Path, removed: &[PathBuf]) {
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            fs::create_dir_all(&target).unwrap();
            copy_without(&path, &target, removed);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "cljs")
            && !removed.contains(&path)
        {
            let text = fs::read_to_string(&path).unwrap();
            fs::write(&target, without_loadables(&text)).unwrap();
        }
    }
}

/// light-cljs-280 (docs/code-splitting.md, "Phase 3", tests): the startup
/// chunk of examples/features at `advanced` is the application without its
/// features, generated from the sources with its loadables `nil` and the
/// feature namespaces absent, within [`FEATURES_STARTUP_SLACK`], once the
/// units startup holds only for the features are taken out, those the size
/// report attributes to another chunk's roots (runtime units that share a
/// binding with a unit startup needs), and the chunk loading the Goal does not
/// count, [`FEATURES_STARTUP_LOADER`].
#[test]
fn features_startup_is_the_application_without_its_features_within_its_slack() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/features");
    let program = root_program(&example);
    let removed = program
        .lazy_namespaces
        .iter()
        .map(|namespace| {
            example.join(format!(
                "{}.cljs",
                namespace.replace('.', "/").replace('-', "_")
            ))
        })
        .collect::<Vec<_>>();
    assert_eq!(removed.len(), 2, "{removed:?}");
    let dir = TempDir::new("features-without-features");
    copy_without(&example, &dir, &removed);
    let lower = root_program(&dir);
    assert!(lower.lazy_namespaces.is_empty());
    let lower = prepare_application(&lower, ApplicationOptions::new(OptimizationLevel::Advanced))
        .emit_esm()
        .len();
    let (output, report) = advanced_chunks(&program);
    let startup = output.startup().source.len();
    let held = report.chunks[0]
        .units
        .iter()
        .filter(|unit| unit.root.is_some_and(|(chunk, _)| chunk != 0))
        .map(|unit| unit.bytes)
        .sum::<usize>();
    let counted = startup - held - FEATURES_STARTUP_LOADER;
    println!(
        "startup {startup} bytes, {held} of them units only the features need and \
         {FEATURES_STARTUP_LOADER} chunk loading: {counted}; without its features {lower}; \
         slack {FEATURES_STARTUP_SLACK}"
    );
    assert!(
        counted <= lower + FEATURES_STARTUP_SLACK,
        "startup is {startup} bytes, {held} of them units only the features need and \
         {FEATURES_STARTUP_LOADER} chunk loading, so {counted} against {lower} for the \
         application without its features: {} over, slack {FEATURES_STARTUP_SLACK}",
        counted.saturating_sub(lower)
    );
}

/// light-cljs-1171: at `Advanced`, a program whose only use of `cljs.pprint`
/// is data-only `pprint` drops `cl-format` (its directive table, numeral
/// tables, and formatters) and `code-dispatch`.
#[test]
fn cljs_pprint_data_only_drops_cl_format_and_code_dispatch() {
    let find = |name: &str| {
        NAMESPACE_FIXTURES
            .iter()
            .find(|fixture| fixture.name == name)
            .unwrap()
    };
    let pprint_only = emit(
        &namespace_program(find("cljs-pprint-only")),
        OptimizationLevel::Advanced,
    );
    let cl_format_only = emit(
        &namespace_program(find("cljs-pprint-format")),
        OptimizationLevel::Advanced,
    );
    for forbidden in [
        "vigintillion",
        "thousand",
        "Not enough arguments for format",
        "Too many parameters for directive",
        "Infinite loop!",
        "Control-",
    ] {
        assert!(
            !pprint_only.contains(forbidden),
            "data-only cljs.pprint output unexpectedly kept cl-format string {forbidden:?}"
        );
    }
    assert!(
        pprint_only.len() + 50_000 < cl_format_only.len(),
        "expected cljs-pprint-only ({}) to be at least 50 KB smaller than cljs-pprint-format ({})",
        pprint_only.len(),
        cl_format_only.len()
    );
}

/// light-cljs-1196: at `Advanced`, a program requiring `cljs.math` (through
/// `clojure.math`) that calls only `sqrt` and `floor-div` drops the unused
/// bit-twiddling, rounding, and exact-arithmetic functions (`IEEE-fmod`,
/// `IEEE-remainder`, `ulp`, `scalb`, `next-after`, `copy-sign`, `get-exponent`,
/// `ceil`, `floor`, `floor-mod`, and `*-exact`), checked by distinctive emitted
/// strings/constants (confirmed present when those functions are called) as
/// well as the >= 4 KB size gap.
#[test]
fn cljs_math_sqrt_and_floor_div_drops_bit_twiddling_and_unused_functions() {
    let fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "cljs-math-basic")
        .unwrap();
    let basic = emit(&namespace_program(fixture), OptimizationLevel::Advanced);
    for forbidden in [
        "Signed zero",
        "Unexpected Null passed to ceil",
        "Unexpected Null passed to floor",
        "Integer overflow",
        "floor-mod called with non-safe-integer arguments",
    ] {
        assert!(
            !basic.contains(forbidden),
            "cljs-math-basic at advanced unexpectedly kept string {forbidden:?}"
        );
    }

    // Compare against a program with the same map/keyword/printer runtime
    // baseline without `clojure.math` (`floor-div` retains `ex-info` maps):
    // requiring the library for `sqrt` and `floor-div` stays within 1.5 KB of
    // the baseline, proving the top-level endianness probe and private
    // constants do not drag in the bit-twiddling functions.
    let baseline_fixture = NamespaceFixture {
        name: "cljs-math-baseline",
        entry: "app.main",
        files: &[(
            "app/main.cljs",
            "(ns app.main)
             (enable-console-print!)
             (prn {:a 1 :b [1 2 3]})
             nil",
        )],
        ceilings: [0, 0, 0],
        removed: [0, 0, 0],
        printed: "",
    };
    let baseline = emit(
        &namespace_program(&baseline_fixture),
        OptimizationLevel::Advanced,
    );
    assert!(
        basic.len() <= baseline.len() + 1_500,
        "cljs-math-basic ({}) grew more than 1.5 KB over baseline without cljs.math ({})",
        basic.len(),
        baseline.len()
    );

    // Compare against a program that actually calls the bit-twiddling functions:
    // each distinctive token must appear when called and be absent from `basic`,
    // and the stripped basic build must be meaningfully smaller.
    let bit_twiddling_fixture = NamespaceFixture {
        name: "cljs-math-bit-twiddling",
        entry: "app.main",
        files: &[(
            "app/main.cljs",
            "(ns app.main (:require [clojure.math :as m]))
             (enable-console-print!)
             (prn (m/sqrt 9) (m/floor-div 7 2) (m/IEEE-remainder 5.0 4.0) (m/ulp 1.0) (m/scalb 2.0 4) (m/next-after 1.0 2.0) (m/copy-sign 1.0 -2.0) (m/get-exponent 4.0))
             nil",
        )],
        ceilings: [0, 0, 0],
        removed: [0, 0, 0],
        printed: "",
    };
    let bit_twiddling = emit(
        &namespace_program(&bit_twiddling_fixture),
        OptimizationLevel::Advanced,
    );
    for (marker, owner) in [
        ("Signed zero", "IEEE-fmod"),
        ("2145386495", "IEEE-remainder (0x7FDFFFFF)"),
        ("MIN_VALUE", "ulp / next-after"),
        ("1024", "ulp / get-exponent"),
        ("-1023", "ulp / get-exponent"),
        ("511", "scalb"),
        ("4294967295", "next-after / add64 / IEEE-fmod (0xFFFFFFFF)"),
        ("?7:0", "copy-sign"),
    ] {
        assert!(
            bit_twiddling.contains(marker),
            "expected bit-twiddling program to retain {owner} marker {marker:?}"
        );
        assert!(
            !basic.contains(marker),
            "cljs-math-basic at advanced unexpectedly kept {owner} marker {marker:?}"
        );
    }
    assert!(
        basic.len() + 4_000 < bit_twiddling.len(),
        "expected cljs-math-basic ({}) to be at least 4 KB smaller than bit-twiddling program ({})",
        basic.len(),
        bit_twiddling.len()
    );
}

/// light-cljs-1200: at `Advanced`, an unused `(:require [cljs.math])` or
/// `(:require [clojure.math])` drops all unused top-level defs (`E`, `PI`,
/// `little-endian?`, `HI`/`LO`, `Zero`, `power-of-two` calls, etc.) through
/// general purity rules, matching the no-require baseline byte-for-byte.
#[test]
fn cljs_math_unused_require_drops_all_top_level_defs() {
    let baseline_fixture = NamespaceFixture {
        name: "unused-math-baseline",
        entry: "app.main",
        files: &[(
            "app/main.cljs",
            "(ns app.main)
             (js/console.log 1)
             nil",
        )],
        ceilings: [0, 0, 0],
        removed: [0, 0, 0],
        printed: "",
    };
    let baseline = emit(
        &namespace_program(&baseline_fixture),
        OptimizationLevel::Advanced,
    );
    for (req, files) in [
        (
            "cljs.math",
            &[(
                "app/main.cljs",
                "(ns app.main (:require [cljs.math]))\n(js/console.log 1)\nnil",
            )][..],
        ),
        (
            "clojure.math",
            &[(
                "app/main.cljs",
                "(ns app.main (:require [clojure.math]))\n(js/console.log 1)\nnil",
            )][..],
        ),
    ] {
        let fixture = NamespaceFixture {
            name: req,
            entry: "app.main",
            files,
            ceilings: [0, 0, 0],
            removed: [0, 0, 0],
            printed: "",
        };
        let js = emit(&namespace_program(&fixture), OptimizationLevel::Advanced);
        for forbidden in [
            "Math",
            "ArrayBuffer",
            "Uint32Array",
            "Float64Array",
            "Uint8Array",
            "Assert failed",
            "857870592",
            "2146435072",
        ] {
            assert!(
                !js.contains(forbidden),
                "unused {req} require at advanced unexpectedly kept {forbidden:?}: {js}"
            );
        }
        assert_eq!(
            js.len(),
            baseline.len(),
            "unused {req} require ({} B) should match baseline ({} B): {js}",
            js.len(),
            baseline.len()
        );
        assert_eq!(printed(&js), "1\nnull\n", "{req}");
    }
}

/// light-cljs-1199: at `Advanced`, an unused `(:require [clojure.datafy])`
/// drops all seven empty `extend-protocol` calls on `js/Error` and runtime
/// constructors (`ExceptionInfo`, `Var`, `Reduced`, `Atom`, `Volatile`,
/// `Delay`) through general empty-extension elimination in `src/rta.rs`,
/// matching the no-require baseline byte-for-byte with zero runtime units.
#[test]
fn clojure_datafy_unused_require_drops_empty_extensions() {
    let baseline_fixture = NamespaceFixture {
        name: "unused-datafy-baseline",
        entry: "app.main",
        files: &[(
            "app/main.cljs",
            "(ns app.main)
             (js/console.log \"ok\")
             nil",
        )],
        ceilings: [0, 0, 0],
        removed: [0, 0, 0],
        printed: "",
    };
    let baseline = emit(
        &namespace_program(&baseline_fixture),
        OptimizationLevel::Advanced,
    );
    let datafy_fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "clojure-datafy-require")
        .unwrap();
    let prepared = prepare_application(
        &namespace_program(datafy_fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let js = prepared.emit_js();
    for forbidden in [
        "\"Error\"",
        "extendType",
        "ExceptionInfo",
        "Var",
        "Reduced",
        "Atom",
        "Volatile",
        "Delay",
    ] {
        assert!(
            !js.contains(forbidden),
            "unused clojure.datafy require at advanced unexpectedly kept {forbidden:?}: {js}"
        );
    }
    assert!(
        prepared.retention().units.is_empty(),
        "unused clojure.datafy require should embed zero runtime units, got {}",
        prepared.retention().units.len()
    );
    assert_eq!(
        js.len(),
        baseline.len(),
        "unused clojure.datafy require ({} B) should match baseline ({} B): {js}",
        js.len(),
        baseline.len()
    );
    assert_eq!(printed(&js), "ok\nnull\n");
}

/// light-cljs-1201: at `Advanced`, `clojure-core-protocols` extends only
/// program-defined protocols (`Datafiable`, `Navigable`), so it routes through
/// `extendUserHost` and drops `extendType` and its core-protocol patching units.
#[test]
fn clojure_core_protocols_drops_core_extension_patching_at_advanced() {
    let fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "clojure-core-protocols")
        .unwrap();
    let prepared = prepare_application(
        &namespace_program(fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.retention();
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let units: Vec<&str> = report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    assert!(
        units.contains(&"extendUserHost"),
        "expected extendUserHost in clojure-core-protocols:\n{report}"
    );
    for forbidden in [
        "extendType",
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
    ] {
        assert!(
            !units.contains(&forbidden),
            "clojure-core-protocols should drop `{forbidden}`:\n{report}"
        );
    }
    assert_eq!(printed(&prepared.emit_js()), fixture.printed);
}

/// light-cljs-1202: at `Advanced`, `clojure-zip` only attaches metadata to
/// provably non-function values (vectors and `vec` results), so it routes
/// through `collectionWithMeta` and drops `withMeta`, `fnWithMeta`, `apply`,
/// `applyDirect`, `applyFixed`, `applyTo`, `makeIFn`, `MetaFnCell`,
/// `ifnPrototype`, and `ifnInvokeEntry`.
#[test]
fn clojure_zip_drops_fn_with_meta_and_apply_at_advanced() {
    let fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "clojure-zip")
        .unwrap();
    let prepared = prepare_application(
        &namespace_program(fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.retention();
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let units: Vec<&str> = report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    assert!(
        units.contains(&"collectionWithMeta"),
        "expected collectionWithMeta in clojure-zip:\n{report}"
    );
    for forbidden in [
        "withMeta",
        "fnWithMeta",
        "fnWithMeta.meta",
        "apply",
        "applyDirect",
        "applyFixed",
        "applyTo",
        "makeIFn",
        "MetaFnCell",
        "ifnPrototype",
        "ifnInvokeEntry",
    ] {
        assert!(
            !units.contains(&forbidden),
            "clojure-zip should drop `{forbidden}`:\n{report}"
        );
    }
    assert_eq!(printed(&prepared.emit_js()), fixture.printed);
}

/// light-cljs-1203: at `Advanced`, `clojure-data` routes `(vec x)` calls
/// through `vecDirect` and drops `vec`, `into`, `transduce`, `transient`,
/// `persistentBang`, `conjBangOwn`, `makeMap.intoMap`, `makeMap.transient`,
/// `makeMap.assocTransient`, `makeMap.persist`, `makeSet.conjTransient`, and
/// `hashNodeAssocTransient`; in `clojure-zip`, `rt$vecDirect(...)` likewise
/// drops all of those units from its root attribution (leaving `into` only on
/// the separate `rt$seqToMap(...)` root).
#[test]
fn vec_direct_drops_into_and_transients_in_standard_namespace_fixtures() {
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();

    // 1. `clojure-data` drops `into`, `transduce`, and map/set transients
    // completely from its runtime slice.
    let data_fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "clojure-data")
        .unwrap();
    let data_prepared = prepare_application(
        &namespace_program(data_fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let data_report = data_prepared.retention();
    let data_units: Vec<&str> = data_report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    assert!(
        data_units.contains(&"vecDirect"),
        "expected vecDirect in clojure-data:\n{data_report}"
    );
    for forbidden in [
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
        "makeSet.conjTransient",
        "hashNodeAssocTransient",
        "TransientVectorCell",
    ] {
        assert!(
            !data_units.contains(&forbidden),
            "clojure-data should drop `{forbidden}`:\n{data_report}"
        );
    }
    assert_eq!(printed(&data_prepared.emit_js()), data_fixture.printed);

    // 2. `clojure-zip` routes `vec` through `vecDirect` so `rt$vecDirect(...)`
    // retains none of `into`, `transduce`, `makeMap.intoMap`,
    // `makeMap.transient`, or `hashNodeAssocTransient`.
    let zip_fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "clojure-zip")
        .unwrap();
    let zip_prepared = prepare_application(
        &namespace_program(zip_fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let zip_report = zip_prepared.retention();
    let zip_text = zip_report.to_string();
    assert!(
        zip_text.contains("rt$vecDirect("),
        "expected rt$vecDirect root in clojure-zip:\n{zip_text}"
    );
    assert!(
        !zip_text.contains("rt$vec("),
        "clojure-zip should not root rt$vec:\n{zip_text}"
    );
    for unit_name in [
        "into",
        "transduce",
        "makeMap.intoMap",
        "makeMap.transient",
        "hashNodeAssocTransient",
    ] {
        let attributed_to_vec = zip_report.units.iter().any(|entry| {
            manifest.unit(entry.unit).name == unit_name
                && entry
                    .root
                    .is_some_and(|root| zip_report.roots[root].name.binding == "vecDirect")
        });
        assert!(
            !attributed_to_vec,
            "clojure-zip should not retain `{unit_name}` through rt$vecDirect:\n{zip_text}"
        );
    }
    assert_eq!(printed(&zip_prepared.emit_js()), zip_fixture.printed);
}

/// light-cljs-1210: at `Advanced`, `seq-to-map-destructuring` uses `seqToMap`
/// without `into`, so `seqToMap.direct` (`unless: into`) runs and drops
/// `into`, `transduce`, `transient`, `persistentBang`, `conjBangOwn`, `assoc`,
/// `mapFromArray`, `makeMap.intoMap`, `makeMap.transient`, `makeMap.assocTransient`,
/// `makeMap.persist`, `makeMap.conjTransient`, `hashNodeAssocTransient`, and
/// `makeSet.conjTransient`.
#[test]
fn seq_to_map_destructuring_drops_into_and_transients_at_advanced() {
    let fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "seq-to-map-destructuring")
        .unwrap();
    let prepared = prepare_application(
        &namespace_program(fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.retention();
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let units: Vec<&str> = report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    for expected in ["seqToMap", "seqToMap.direct"] {
        assert!(
            units.contains(&expected),
            "expected `{expected}` in seq-to-map-destructuring:\n{report}"
        );
    }
    for forbidden in [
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
        "assoc",
        "mapFromArray",
    ] {
        assert!(
            !units.contains(&forbidden),
            "seq-to-map-destructuring should drop `{forbidden}`:\n{report}"
        );
    }
    assert_eq!(printed(&prepared.emit_js()), fixture.printed);
}

/// light-cljs-1210: with `vecDirect` (`light-cljs-1203`) and `seqToMap.direct`
/// both in place, `clojure-zip` at `Advanced` drops `into`, `transduce`,
/// `transient`, `persistentBang`, `conjBangOwn`, `makeMap.intoMap`,
/// `makeMap.transient`, `makeMap.assocTransient`, `makeMap.persist`,
/// `makeMap.conjTransient`, `hashNodeAssocTransient`, and
/// `makeSet.conjTransient` completely from its runtime slice.
#[test]
fn clojure_zip_drops_into_and_transients_at_advanced() {
    let fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "clojure-zip")
        .unwrap();
    let prepared = prepare_application(
        &namespace_program(fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.retention();
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let units: Vec<&str> = report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    for expected in ["seqToMap", "seqToMap.direct", "vecDirect"] {
        assert!(
            units.contains(&expected),
            "expected `{expected}` in clojure-zip:\n{report}"
        );
    }
    for forbidden in [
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
    ] {
        assert!(
            !units.contains(&forbidden),
            "clojure-zip should drop `{forbidden}`:\n{report}"
        );
    }
    assert_eq!(printed(&prepared.emit_js()), fixture.printed);
}

/// light-cljs-1214: decoupling `recordMethods.dissoc` from `into` via
/// manifest-selected `recordDissoc.direct` (`unless: into`) removes the last
/// light-cljs-1214 + light-cljs-1207: `std-all-five` selects `seqToMap.direct`
/// and `vecDirect`, drops `into`/transients completely, and (after
/// `light-cljs-1207` conditions `disj` set/dissoc hooks and `collectionWithMeta`
/// type-copy hooks) also drops `dissoc`, `recordMethods.dissoc`, `recordDissoc`,
/// `setDisjoin`, `PersistentHashSetValue`, `setPrototype`, `arrayMapDissoc`,
/// `hashMapDissoc`, `setQueueCopy`, `metaFunctions`, and `ReifyCell`.
#[test]
fn std_all_five_selects_seq_to_map_direct_and_drops_into_at_advanced() {
    let fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "std-all-five")
        .unwrap();
    let prepared = prepare_application(
        &namespace_program(fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.retention();
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let units: Vec<&str> = report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    for expected in ["seqToMap", "seqToMap.direct", "vecDirect"] {
        assert!(
            units.contains(&expected),
            "expected `{expected}` in std-all-five:\n{report}"
        );
    }
    for forbidden in [
        "recordMethods.dissoc",
        "recordDissoc",
        "recordDissoc.direct",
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
        "setDisjoin",
        "PersistentHashSetValue",
        "setPrototype",
        "makeSet",
        "dissoc",
        "dissocOf",
        "arrayMapDissoc",
        "hashMapDissoc",
        "setQueueCopy",
        "metaFunctions",
        "ReifyCell",
    ] {
        assert!(
            !units.contains(&forbidden),
            "std-all-five should drop `{forbidden}`:\n{report}"
        );
    }
    assert_eq!(printed(&prepared.emit_js()), fixture.printed);
}

/// light-cljs-1207: `clojure-data` omits set-disjoin, map-dissoc, and
/// unreachable type-copy units at `Advanced`.
#[test]
fn clojure_data_drops_disj_set_dissoc_and_unused_copy_units_at_advanced() {
    let fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "clojure-data")
        .unwrap();
    let prepared = prepare_application(
        &namespace_program(fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.retention();
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let units: Vec<&str> = report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    for forbidden in [
        "setDisjoin",
        "PersistentHashSetValue",
        "PersistentHashSetValue.disjoinSlot",
        "setPrototype",
        "makeSet",
        "HashSetCell",
        "dissoc",
        "dissocOf",
        "dissocEntries",
        "arrayMapDissoc",
        "hashMapDissoc",
        "hashNodeRemove",
        "setQueueCopy",
        "metaFunctions",
        "reifyCells",
        "ReifyCell",
        "makeReify.meta",
    ] {
        assert!(
            !units.contains(&forbidden),
            "clojure-data should drop `{forbidden}`:\n{report}"
        );
    }
    assert_eq!(printed(&prepared.emit_js()), fixture.printed);
}

/// light-cljs-1214: when a program keeps `into` for other reasons (such as
/// `record-dissoc-with-into`), `recordMethods.dissoc` selects the 1-line
/// `recordDissoc.into` body and omits `recordDissoc.direct` completely.
#[test]
fn record_dissoc_with_into_reuses_into_at_advanced() {
    let fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "record-dissoc-with-into")
        .unwrap();
    let prepared = prepare_application(
        &namespace_program(fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let report = prepared.retention();
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let units: Vec<&str> = report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    for expected in [
        "recordMethods.dissoc",
        "recordDissoc",
        "recordDissoc.into",
        "into",
    ] {
        assert!(
            units.contains(&expected),
            "expected `{expected}` in record-dissoc-with-into:\n{report}"
        );
    }
    assert!(
        !units.contains(&"recordDissoc.direct"),
        "record-dissoc-with-into should drop `recordDissoc.direct`:\n{report}"
    );
    assert_eq!(printed(&prepared.emit_js()), fixture.printed);
}

/// light-cljs-1206: extending a called protocol onto `Var` without constructing
/// any `Var` (`var-extend-only`, `clojure-datafy`, `std-all-five`) keeps only
/// `Var`'s prototype carrier and drops `Var.ctor`, `Var.prototype`,
/// `varPrototype`, `VarCell`, `VarCell.type`, and `makeVar` (and in
/// `var-extend-only`, also drops `apply`, `applyDirect`, `applyFixed`,
/// `ifnPrototype`, `ifnApply`, and `makeIFn`).
#[test]
fn var_extend_only_and_datafy_drop_make_var_at_advanced() {
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let var_fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "var-extend-only")
        .unwrap();
    let var_prepared = prepare_application(
        &namespace_program(var_fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let var_report = var_prepared.retention();
    let var_units: Vec<&str> = var_report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    assert!(
        var_units.contains(&"Var"),
        "expected `Var` in var-extend-only:\n{var_report}"
    );
    for forbidden in [
        "Var.ctor",
        "Var.prototype",
        "varPrototype",
        "VarCell",
        "VarCell.type",
        "makeVar",
        "apply",
        "applyDirect",
        "applyFixed",
        "ifnPrototype",
        "ifnApply",
        "makeIFn",
    ] {
        assert!(
            !var_units.contains(&forbidden),
            "var-extend-only should drop `{forbidden}`:\n{var_report}"
        );
    }
    assert_eq!(printed(&var_prepared.emit_js()), var_fixture.printed);

    for name in ["clojure-datafy", "std-all-five"] {
        let fixture = NAMESPACE_FIXTURES
            .iter()
            .find(|fixture| fixture.name == name)
            .unwrap();
        let prepared = prepare_application(
            &namespace_program(fixture),
            ApplicationOptions::new(OptimizationLevel::Advanced),
        );
        let report = prepared.retention();
        let units: Vec<&str> = report
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect();
        assert!(
            units.contains(&"Var"),
            "expected `Var` in {name}:\n{report}"
        );
        for forbidden in [
            "Var.ctor",
            "Var.prototype",
            "varPrototype",
            "VarCell",
            "VarCell.type",
            "makeVar",
        ] {
            assert!(
                !units.contains(&forbidden),
                "{name} should drop `{forbidden}`:\n{report}"
            );
        }
        assert_eq!(printed(&prepared.emit_js()), fixture.printed);
    }
}

/// light-cljs-1204: lowering fixed-arity `(vary-meta x f a1 ... an)` at
/// `Advanced` eliminates `varyMeta`, `withMeta`, `fnWithMeta`, `MetaFnCell`,
/// `fnWithMeta.meta`, and escaped `rt$assoc` value roots in `clojure-datafy`
/// and `std-all-five` (and drops `apply` in `clojure-datafy`), while keeping
/// `varyMeta` without paying for both forms when `vary-meta` escapes as a value
/// (`vary-meta-as-value`).
#[test]
fn clojure_datafy_and_all_five_drop_vary_meta_and_escaped_assoc_at_advanced() {
    use light_cljs::runtime_slice::NameUse;
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();

    for name in ["clojure-datafy", "std-all-five"] {
        let fixture = NAMESPACE_FIXTURES
            .iter()
            .find(|fixture| fixture.name == name)
            .unwrap();
        let prepared = prepare_application(
            &namespace_program(fixture),
            ApplicationOptions::new(OptimizationLevel::Advanced),
        );
        let report = prepared.retention();
        let units: Vec<&str> = report
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect();
        for expected in ["collectionWithMeta", "assocSite", "meta"] {
            assert!(
                units.contains(&expected),
                "{name}: expected `{expected}` in slice:\n{report}"
            );
        }
        for forbidden in [
            "varyMeta",
            "withMeta",
            "fnWithMeta",
            "MetaFnCell",
            "fnWithMeta.meta",
        ] {
            assert!(
                !units.contains(&forbidden),
                "{name}: should omit `{forbidden}`:\n{report}"
            );
        }
        if name == "clojure-datafy" {
            for forbidden in ["apply", "applyDirect", "applyFixed"] {
                assert!(
                    !units.contains(&forbidden),
                    "{name}: should omit `{forbidden}`:\n{report}"
                );
            }
            assert!(
                !report
                    .roots
                    .iter()
                    .any(|root| root.name.binding == "assoc" && root.used == NameUse::Value),
                "{name}: should not root `rt$assoc` as an escaped value:\n{report}"
            );
        }
        assert_eq!(printed(&prepared.emit_js()), fixture.printed);
    }

    for kept_name in [
        "vary-meta-as-value",
        "vary-meta-many-sites",
        "vary-meta-dead-assoc-fn",
    ] {
        let kept_fixture = NAMESPACE_FIXTURES
            .iter()
            .find(|fixture| fixture.name == kept_name)
            .unwrap();
        let kept = prepare_application(
            &namespace_program(kept_fixture),
            ApplicationOptions::new(OptimizationLevel::Advanced),
        );
        let kept_report = kept.retention();
        let kept_units: Vec<&str> = kept_report
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect();
        assert!(
            kept_units.contains(&"varyMeta"),
            "{kept_name} should keep `varyMeta`:\n{kept_report}"
        );
        assert!(
            !kept_units.contains(&"assocSite"),
            "{kept_name} should not also pull `assocSite`:\n{kept_report}"
        );
        assert_eq!(printed(&kept.emit_js()), kept_fixture.printed);
    }

    let both_fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "implements-with-meta-both-branches")
        .unwrap();
    let both = prepare_application(
        &namespace_program(both_fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let both_report = both.retention();
    assert!(
        !both_report
            .roots
            .iter()
            .any(|root| root.name.binding == "collectionWithMeta"),
        "implements-with-meta-both-branches should not root `collectionWithMeta`:\n{both_report}"
    );
    assert_eq!(printed(&both.emit_js()), both_fixture.printed);

    let fn_param_fixture = NAMESPACE_FIXTURES
        .iter()
        .find(|fixture| fixture.name == "implements-with-meta-fn-param")
        .unwrap();
    let fn_param = prepare_application(
        &namespace_program(fn_param_fixture),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let fn_param_report = fn_param.retention();
    let fn_param_units: Vec<&str> = fn_param_report
        .units
        .iter()
        .map(|entry| manifest.unit(entry.unit).name)
        .collect();
    assert!(
        fn_param_units.contains(&"collectionWithMeta"),
        "implements-with-meta-fn-param should use `collectionWithMeta`:\n{fn_param_report}"
    );
    for forbidden in [
        "varyMeta",
        "withMeta",
        "fnWithMeta",
        "MetaFnCell",
        "fnWithMeta.meta",
        "apply",
        "applyDirect",
        "applyFixed",
    ] {
        assert!(
            !fn_param_units.contains(&forbidden),
            "implements-with-meta-fn-param should omit `{forbidden}`:\n{fn_param_report}"
        );
    }
    assert_eq!(printed(&fn_param.emit_js()), fn_param_fixture.printed);
}

/// light-cljs-1205: standalone 2-arity `(remove pred coll)` and `(filter pred coll)`
/// without vectors/ranges/chunks lower to `removeSeq`/`filterSeq` + `filterSeq.unchunked`
/// and omit `complement`, `apply`, 1-arity transducer machinery, and chunk/range units;
/// `clojure-data` and `std-all-five` lower `(remove ...)` to `removeSeq` + `filterSeq.chunked`
/// and drop `remove`, `filter`, `reducingFunction`, `collectionArity`, and `complement`;
/// `filter-both-arities`, `filter-1arity-only`, and `filter-as-value` keep `filter`
/// inline and omit `filterSeq` so they stay at 0 B growth vs `master`.
#[test]
fn filter_remove_two_arity_split_units_at_advanced() {
    let manifest = light_cljs::runtime_manifest::RuntimeManifest::embedded();
    let check_fixture = |name: &str, expected: &[&str], forbidden: &[&str]| {
        let fixture = NAMESPACE_FIXTURES
            .iter()
            .find(|fixture| fixture.name == name)
            .unwrap();
        let prepared = prepare_application(
            &namespace_program(fixture),
            ApplicationOptions::new(OptimizationLevel::Advanced),
        );
        let report = prepared.retention();
        let units: Vec<&str> = report
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect();
        for unit in expected {
            assert!(
                units.contains(unit),
                "expected `{unit}` in {name}:\n{report}"
            );
        }
        for unit in forbidden {
            assert!(
                !units.contains(unit),
                "{name} should drop `{unit}`:\n{report}"
            );
        }
        assert_eq!(printed(&prepared.emit_js()), fixture.printed);
    };

    let unchunked_forbidden = [
        "filter",
        "remove",
        "filterSeq.chunked",
        "filterSeq.filter",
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
    check_fixture(
        "remove-2arity-list",
        &["removeSeq", "filterSeq", "filterSeq.unchunked"],
        &unchunked_forbidden,
    );
    check_fixture(
        "filter-2arity-list",
        &["filterSeq", "filterSeq.unchunked"],
        &unchunked_forbidden,
    );
    for name in [
        "filter-both-arities",
        "filter-1arity-only",
        "filter-as-value",
    ] {
        check_fixture(
            name,
            &[
                "filter",
                "transform",
                "reducingFunction",
                "fixedFn1",
                "fixedFn2",
            ],
            &[
                "filterSeq",
                "filterSeq.unchunked",
                "filterSeq.chunked",
                "filterSeq.filter",
                "remove",
                "removeSeq",
                "complement",
            ],
        );
    }
    for name in ["clojure-data", "std-all-five"] {
        check_fixture(
            name,
            &["removeSeq", "filterSeq", "filterSeq.chunked"],
            &[
                "remove",
                "filter",
                "filterSeq.unchunked",
                "filterSeq.filter",
                "reducingFunction",
                "collectionArity",
                "complement",
            ],
        );
    }
}
