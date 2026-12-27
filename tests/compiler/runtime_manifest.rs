//! The runtime unit manifest (src/runtime_manifest.rs) over the real runtime:
//! headers validate against the bodies, the units concatenate back to both the
//! annotated file and the embedded runtime, and every unit is reachable from
//! the export list.
//!
//! After editing src/js_runtime.js, rewrite every `requires:` list with
//! `LIGHT_CLJS_UPDATE_RUNTIME_MANIFEST=1 cargo test --test compiler runtime_manifest::`
//! and review the header diff.

use light_cljs::evaluator::RUNTIME_SOURCE;
use light_cljs::runtime_manifest::{
    ANNOTATED_RUNTIME, ECMASCRIPT_GLOBALS, RUNTIME, RootUse, RuntimeManifest, UnitId,
    is_header_line,
};
use light_cljs::runtime_slice::{TYPE_STATICS, UPSTREAM_MEMBERS};

fn manifest() -> &'static RuntimeManifest<'static> {
    RuntimeManifest::embedded()
}

#[test]
fn export_wrapper_is_validated_and_preserved() {
    assert_eq!(manifest().exports.wrapper, None);
    let source = ANNOTATED_RUNTIME
        .replace(
            "  //@exports\n  return Object.freeze({",
            "  //@unit wrapExports\n  function wrapExports(exports) { return exports; }\n  //@exports\n  return wrapExports(Object.freeze({",
        )
        .replace("});\n})()\n", "}));\n})()\n");
    let wrapped = RuntimeManifest::parse(&source).unwrap();
    wrapped.validate().unwrap();
    assert_eq!(wrapped.exports.wrapper, Some("wrapExports"));
    let wrapper = wrapped.unit_named("wrapExports").unwrap();
    assert!(wrapped.export_roots().contains(&wrapper));
    let mut kept = vec![true; wrapped.units.len()];
    assert_eq!(
        wrapped.sliced_text(&kept, &wrapped.exports.names),
        wrapped.runtime_text()
    );
    assert!(wrapped.runtime_text().ends_with("}));\n})()\n"));
    kept[wrapper.0] = false;
    assert!(
        wrapped
            .sliced_text(&kept, &[])
            .ends_with("  return Object.freeze({});\n})()\n")
    );
    let missing = source.replace("return wrapExports(", "return missingBoot(");
    let errors = RuntimeManifest::parse(&missing)
        .unwrap()
        .validate()
        .unwrap_err();
    assert_eq!(
        errors
            .iter()
            .map(|error| error.message.as_str())
            .collect::<Vec<_>>(),
        ["returns the exports through `missingBoot`, which no unit declares"]
    );
}

/// A kind test of a value that may be a host object at compile time, and
/// the compile-time runtime's text in its place (build.rs `STAMPED_MARKER`).
const STAMPED_MARKER: &str = "/*@stamped*/";
const STAMPED_TEST: &str = "stamped(value) && ";
const EXCEPTION_MESSAGE_MARKER: &str = "/*@exmsg*/";
const EXCEPTION_MESSAGE_RECORD: &str =
    "if (typeof message === \"string\") exceptionMessages.set(target, message);";

#[test]
fn every_unit_declares_exactly_the_runtime_bindings_it_references() {
    let manifest = manifest();
    if std::env::var_os("LIGHT_CLJS_UPDATE_RUNTIME_MANIFEST").is_some() {
        let updated = manifest.with_computed_requires();
        if updated != ANNOTATED_RUNTIME {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/js_runtime.js");
            std::fs::write(&path, &updated).unwrap();
        }
        let reparsed = RuntimeManifest::parse(&updated).unwrap();
        if let Err(errors) = reparsed.validate() {
            panic!(
                "requires were rewritten, but the manifest is still invalid:\n{}",
                errors
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\n")
            );
        }
        return;
    }
    if let Err(errors) = manifest.validate() {
        panic!(
            "the runtime manifest is out of date with src/js_runtime.js:\n{}\n\nFix the headers or run \
             LIGHT_CLJS_UPDATE_RUNTIME_MANIFEST=1 cargo test --test compiler runtime_manifest:: \
             and review the diff.",
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}

#[test]
fn hidden_edges_and_stale_requires_in_the_runtime_fail_validation() {
    let messages = |source: &str| {
        RuntimeManifest::parse(source)
            .unwrap()
            .validate()
            .unwrap_err()
            .into_iter()
            .map(|error| error.message)
            .collect::<Vec<_>>()
    };
    let unit = "  //@unit popBang requires: popBangProtocol\n  function popBang(value) { return popBangProtocol(value); }\n";
    assert!(ANNOTATED_RUNTIME.contains(unit));
    // A new reference to the printer is a hidden edge until it is declared.
    let hidden = ANNOTATED_RUNTIME.replace(
        unit,
        &unit.replace("return popBangProtocol", "print; return popBangProtocol"),
    );
    assert_eq!(
        messages(&hidden),
        ["unit `popBang`: references `print` (declared by unit `print`) but does not require it"]
    );
    // A local that shadows a runtime binding is not an edge.
    let shadowed = ANNOTATED_RUNTIME.replace(
        unit,
        &unit.replace(
            "return popBangProtocol",
            "const print = 1; return print && popBangProtocol",
        ),
    );
    RuntimeManifest::parse(&shadowed)
        .unwrap()
        .validate()
        .unwrap();
    // Dropping a reference leaves a stale require.
    let stale = ANNOTATED_RUNTIME.replace(unit, &unit.replace("popBangProtocol(value)", "value"));
    assert_eq!(
        messages(&stale),
        ["unit `popBang`: requires `popBangProtocol` but never references it"]
    );
}

/// The runtime key's placeholders (docs/value-layout.md, section 1), which
/// the output writer replaces: the key's ends a keyed name wherever the
/// runtime text holds it (`value.store$LKEY`, `stem + "$LKEY"`), and the
/// hash's is one string literal, which only the `runtimeKey` unit holds.
#[test]
fn runtime_key_placeholders_end_keyed_names() {
    let manifest = manifest();
    let unit = &manifest.units[manifest.unit_named("runtimeKey").unwrap().0];
    assert_eq!(ANNOTATED_RUNTIME.matches("$LHASH").count(), 1);
    assert!(ANNOTATED_RUNTIME[unit.body_range.clone()].contains("})(\"$LKEY\", \"$LHASH\");"));
    assert!(ANNOTATED_RUNTIME.matches("$LKEY").count() > 50);
    let messages = |source: &str| {
        RuntimeManifest::parse(source)
            .unwrap()
            .validate()
            .unwrap_err()
            .into_iter()
            .map(|error| error.message)
            .collect::<Vec<_>>()
    };
    let unit = "  function mungeMember(name) { return /^[a-zA-Z0-9_$]+$/.test(name) ? name : name.replace(/[-:+><=~!@#'\"%^&*|{}[\\]\\/\\\\?]/g, c => memberMunging[c]); }\n";
    assert!(ANNOTATED_RUNTIME.contains(unit));
    // Each text is a member call on the unit's result (light-cljs-1017).
    let with = |text: &str| {
        let changed = unit.replace(
            "memberMunging[c]); }",
            &format!("memberMunging[c]).{text}; }}"),
        );
        ANNOTATED_RUNTIME.replace(unit, &changed)
    };
    let misplaced = "`$LKEY` appears other than as a keyed name's suffix";
    for text in [
        "join(\"\") + \" $LKEY\"",
        "join(\"\") + \"$LKEYS\"",
        "join(\"$LKEY_\")",
        "join(\"\") /* the `$LKEY` */",
    ] {
        assert_eq!(messages(&with(text)), [misplaced], "{text}");
    }
    for text in ["join(\"\") + \"$LKEY\"", "join(\"\") + \"$$LKEY\""] {
        RuntimeManifest::parse(&with(text))
            .unwrap()
            .validate()
            .unwrap();
    }
    assert_eq!(
        messages(&with("join(\"$LHASH\")")),
        ["`$LHASH` appears again: only the `runtimeKey` unit holds it"]
    );
    assert_eq!(
        messages(&with("join(\"\") + \"x$LHASH\"")),
        [
            "`$LHASH` appears other than as a whole string literal",
            "`$LHASH` appears again: only the `runtimeKey` unit holds it"
        ]
    );
}

/// Load-time code that mutates state is an effect the header must declare:
/// top-level statements, and calls of a `mutator` (installing methods,
/// registering a core protocol dispatcher, setting a builtin type's prototype).
#[test]
fn undeclared_load_time_effects_fail_validation() {
    let messages = |source: &str| {
        RuntimeManifest::parse(source)
            .unwrap()
            .validate()
            .unwrap_err()
            .into_iter()
            .map(|error| error.message)
            .collect::<Vec<_>>()
    };
    let header = "  //@unit write effect requires: coreMethod, writerValue\n";
    assert!(ANNOTATED_RUNTIME.contains(header));
    let undeclared = ANNOTATED_RUNTIME.replace(header, &header.replace(" effect", ""));
    assert_eq!(
        messages(&undeclared),
        ["unit `write`: calls mutator `coreMethod` while loading but is not marked `effect`"]
    );
    // Calling a mutator inside a function body is not a load-time effect.
    let unit = "  //@unit popBang requires: popBangProtocol\n  function popBang(value) { return popBangProtocol(value); }\n";
    assert!(ANNOTATED_RUNTIME.contains(unit));
    let deferred = ANNOTATED_RUNTIME.replace(
        unit,
        "  //@unit popBang requires: installMethods, popBangProtocol\n  function popBang(value) { installMethods(value, []); return popBangProtocol(value); }\n",
    );
    assert_ne!(deferred, ANNOTATED_RUNTIME);
    RuntimeManifest::parse(&deferred)
        .unwrap()
        .validate()
        .unwrap();
    // A type's prototype is set by an effect attached to its constructor.
    let setup = "  //@unit KeywordValue.type effect: KeywordValue requires: builtinType, keywordPrototype,\n  //@ KeywordValue\n  builtinType(KeywordValue, keywordPrototype);\n";
    assert!(ANNOTATED_RUNTIME.contains(setup));
    let hidden = ANNOTATED_RUNTIME.replace(
        setup,
        "  //@unit KeywordType requires: builtinType, KeywordValue, keywordPrototype\n  const KeywordType = builtinType(KeywordValue, keywordPrototype);\n",
    );
    assert_eq!(
        messages(&hidden),
        [
            "unit `KeywordType`: calls mutator `builtinType` while loading but is not marked `effect`"
        ]
    );
    // Every dispatcher registration is a declarator the manifest can list.
    let registration = "const write = coreMethod(\"IWriter/-write\"";
    assert!(ANNOTATED_RUNTIME.contains(registration));
    let indirect = ANNOTATED_RUNTIME.replace(
        registration,
        "const write = (0, coreMethod)(\"IWriter/-write\"",
    );
    let errors = RuntimeManifest::parse(&indirect).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0]
            .message
            .starts_with("unit `write`: `coreMethod` registers a core protocol dispatcher by key"),
        "{}",
        errors[0]
    );
}

#[test]
fn units_concatenate_back_to_the_annotated_file_and_the_embedded_runtime() {
    let manifest = manifest();
    assert_eq!(manifest.annotated_text(), ANNOTATED_RUNTIME);
    // The embedded runtime is the annotated file without its header lines,
    // which is what build.rs writes and what the shared path embeds.
    let stripped = ANNOTATED_RUNTIME
        .split_inclusive('\n')
        .filter(|line| !is_header_line(line))
        .collect::<String>();
    assert_eq!(manifest.runtime_text(), RUNTIME);
    assert_eq!(stripped, RUNTIME);
    // The compile-time evaluators run it with the compiler's own hooks,
    // whole lines that output never embeds (build.rs `compiler_runtime`).
    let hook = |line: &str| {
        [
            "gensymLog",
            "gensymScope",
            "encode.peak",
            "encode.active",
            "readerViews",
            "environmentExtensions",
            "interpreterDispatch",
            "compilerFolds",
            "environmentRows",
            "bridgeValue",
            "namespaceLog",
        ]
        .iter()
        .any(|hook| line.contains(hook))
    };
    for name in [
        "gensymLog",
        "gensymScope",
        "encode.peak",
        "encode.active",
        "readerViews",
        "environmentExtensions",
        "interpreterDispatch",
        "compilerFolds",
        "environmentRows",
        "bridgeValue",
        "namespaceLog",
    ] {
        assert!(
            RUNTIME_SOURCE.contains(name) && !RUNTIME.contains(name),
            "{name}"
        );
    }
    // ... and with each runtime class constructor's brand marker as the
    // compile-time stamp (docs/value-layout.md, section 4), and each marked
    // vector test (`inspect`) testing the stamp first.
    assert!(RUNTIME.contains("/*@brand*/") && !RUNTIME.contains("stamp(this);"));
    assert!(!RUNTIME_SOURCE.contains("/*@brand*/"));
    assert!(RUNTIME.contains(STAMPED_MARKER) && !RUNTIME.contains(STAMPED_TEST));
    assert!(!RUNTIME_SOURCE.contains(STAMPED_MARKER));
    assert!(
        RUNTIME.contains(EXCEPTION_MESSAGE_MARKER) && !RUNTIME.contains(EXCEPTION_MESSAGE_RECORD)
    );
    assert!(!RUNTIME_SOURCE.contains(EXCEPTION_MESSAGE_MARKER));
    assert!(!RUNTIME.contains("lazyRealizationDetail"));
    let (before_lazy_detail, lazy_detail_and_rest) = RUNTIME_SOURCE
        .split_once("    const isNativeError = Error.isError;\n")
        .unwrap();
    let after_lazy_detail = lazy_detail_and_rest
        .find("    let terminal = null;\n")
        .unwrap();
    assert_eq!(
        [
            before_lazy_detail,
            &lazy_detail_and_rest[after_lazy_detail..]
        ]
        .concat()
        .split_inclusive('\n')
        .filter(|line| !hook(line))
        .collect::<String>()
        .replace(" compiledCall, compiledFold, compiledNumeric, compiledRange, compiledMapStep, compiledZipmap,", "")
        .replace("(bridgeBrand || stamped(v))", "stamped(v)")
        .replace("stamp(this);", "/*@brand*/")
        .replace(STAMPED_TEST, STAMPED_MARKER)
        .replace(EXCEPTION_MESSAGE_RECORD, EXCEPTION_MESSAGE_MARKER)
        .replace(" + lazyRealizationDetail(error)", ""),
        RUNTIME
    );
    assert!(!RUNTIME.contains("//@"));
    // The seam that anchor-patching tests and the emitter rely on.
    assert!(RUNTIME.starts_with("// Original bounded runtime"));
    assert_eq!(RUNTIME.matches("// Original bounded runtime").count(), 1);
    assert!(RUNTIME.trim_end().ends_with("})()"));
    // Every byte belongs to exactly one part, in order.
    let mut offset = manifest.prologue.end;
    for unit in &manifest.units {
        assert_eq!(unit.header_range.start, offset, "unit `{}`", unit.name);
        assert_eq!(
            unit.header_range.end, unit.body_range.start,
            "unit `{}`",
            unit.name
        );
        offset = unit.body_range.end;
    }
    assert_eq!(manifest.exports.header_range.start, offset);
    assert_eq!(manifest.exports.body_range.end, ANNOTATED_RUNTIME.len());
    // A slice that keeps every unit and exports the export list is the
    // runtime itself, so slices differ from it only in what they leave out.
    assert_eq!(
        manifest.sliced_text(&vec![true; manifest.units.len()], &manifest.exports.names),
        RUNTIME
    );
}

#[test]
fn slices_keep_units_in_runtime_order_and_attribute_them_to_the_first_root() {
    let manifest = manifest();
    let unit = |name| manifest.unit_named(name).unwrap();
    let roots = [
        unit("jsObject"),
        unit("protocol"),
        unit("core"),
        unit("mungeMember"),
    ];
    let first = manifest.reached_by(&roots);
    assert_eq!(
        first.iter().map(Option::is_some).collect::<Vec<_>>(),
        manifest.reachable(roots)
    );
    assert_eq!(first[unit("jsObject").0], Some(0));
    for (index, reached) in manifest.reachable([unit("protocol")]).iter().enumerate() {
        if *reached {
            assert_eq!(
                first[index],
                Some(1),
                "unit `{}`",
                manifest.units[index].name
            );
        }
    }
    // A root whose closure earlier roots already cover adds nothing.
    let core = manifest.reachable([unit("core")]);
    assert!(core[unit("mungeMember").0]);
    assert!(!first.contains(&Some(3)));
    for (index, reached) in first.iter().enumerate() {
        assert_eq!(
            *reached == Some(2),
            core[index] && *reached != Some(1) && *reached != Some(0)
        );
    }

    let kept = manifest.reachable([unit("protocol")]);
    let sliced = manifest.sliced_text(&kept, &["protocol"]);
    let mut expected = RUNTIME[..manifest.prologue.len()].to_owned();
    for (index, unit) in manifest.units.iter().enumerate() {
        if kept[index] {
            expected.push_str(&ANNOTATED_RUNTIME[unit.body_range.clone()]);
        }
    }
    expected.push_str("  return Object.freeze({protocol});\n})()\n");
    assert_eq!(sliced, expected);
}

/// The names of `names` ([`UPSTREAM_MEMBERS`], or [`TYPE_STATICS`] but
/// `EMPTY`) that a unit's text defines, each named as a
/// string (`"has-nil?"` in a field list), an object key (`first: "..."`),
/// an accessor or method of an object literal (`get xform()`, `sval() {`)
/// or an assigned property (`.forceChunk = `, `.fromArray = `).
fn defined_members(body: &str, names: &[&'static str]) -> Vec<&'static str> {
    names
        .iter()
        .copied()
        .filter(|&name| name != "EMPTY")
        .filter(|name| {
            let written = name.replace("_QMARK_", "?");
            let written = if name.starts_with('_') {
                written
            } else {
                written.replace('_', "-")
            };
            [
                format!("\"{written}\""),
                format!("{name}: \""),
                format!("get {name}()"),
                format!("\n    {name}("),
                format!(".{name} = "),
            ]
            .iter()
            .any(|pattern| {
                let word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
                body.match_indices(pattern.as_str()).any(|(at, _)| {
                    // `meta: "` within `_meta: "` is not the key `meta`.
                    !pattern.starts_with(word) || !body[..at].ends_with(word)
                })
            })
        })
        .collect()
}

/// Units the export list does not reach; any other unreached unit is dead
/// code. The compiler, macro host and REPL reach the `compile-time` units
/// through the shared runtime's exports (`compilerForms`, `compilerFormBridge`,
/// `setDeclarationDemand`, ...), and `core` reaches the reader and the
/// namespace registry; a pellet that stops exporting compile-time machinery
/// lists its units here. The flags of `UPSTREAM_MEMBERS` are the conditions
/// of the types' `.fields` effects, which only an `Advanced` program that
/// names the member roots (light-cljs-238, light-cljs-1077). (`defineType`, which decorates the
/// constructors only `Advanced` emission writes, is reached through
/// `Loadable.type` since light-cljs-272.) `mapEntry.lean`, `entryPrototype`,
/// `MapEntryType.lean` and `mapEntry.equiv` build map entries and give them
/// their members and equality where no vector can be built (`unless:
/// makeVector`, light-cljs-247), which the export list builds. `typeStatics`
/// is the condition of the types' `.statics` effects, which only an
/// `Advanced` program that names one of `TYPE_STATICS` or reads an empty
/// literal roots (light-cljs-247); the reader keeps the queue's. It and the
/// flags of the members and the other statics count as roots here.
/// `multiTables` is a condition of `MultiFn.tables`, which only an
/// `Advanced` program that could see the tables of its multimethods
/// otherwise roots, and `addMethodDirect` is `-add-method` where only
/// multimethods implement `IMultiFn`, which only `Advanced` output calls
/// (light-cljs-239). `TypeBrand`, `ClassBrand`, its `TypeBrand.type`
/// extension and `defineClass` brand no type the emitter writes since
/// light-cljs-1037; they stay compile-time units (docs/value-layout.md,
/// section 4). `stamp` brands the runtime's class values at compile
/// time only: build.rs (`compiler_runtime`) turns each class constructor's
/// `/*@brand*/` into a call of it (docs/value-layout.md, section 4).
/// `mapValueAt` is the entry lookup of a map literal that only
/// `Advanced` output reads (light-cljs-221, light-cljs-1034).
const UNREACHABLE_FROM_EXPORTS: &[&str] = &[
    "stamp",
    "hostExtEscaped",
    "hostExtEscaped.on",
    "hostExtSeqEscaped",
    "hostExtSeqEscaped.on",
    "hostExtPrintEscaped",
    "hostExtPrintEscaped.on",
    // Direct odd-trailing merge for `seqToMap` when `into` is not kept
    // (`unless: into`, light-cljs-1210).
    "seqToMap.direct",
    "mapValueAt",
    // The constructor of map literals of at most 8 distinct constant keys
    // that only `Advanced` output calls (light-cljs-1080).
    "arrayMapOfLiteral",
    "entryPrototype",
    "MapEntryType.lean",
    "keywordBatch",
    // The constructor of vector literals that only `Advanced` output calls
    // (light-cljs-1023).
    "vectorOfTail",
    // The call-site entries that `:advanced` output calls (light-cljs-1016).
    "countSite",
    "nthSite",
    "nthSite3",
    "nthProtocolSite2",
    "getSite",
    "getSite3",
    "firstSite",
    "restSite",
    "nextSite",
    "seqSite",
    "peekSite",
    "conjSite",
    "assocSite",
    "assocKeywords",
    "updateSite3",
    "updateSite4",
    "reduceSite3",
    "dissocSite",
    "condAssocOwn",
    "condDissocOwn",
    "condUpdateOwn",
    "containsSite",
    "derefSite",
    "isCollSite",
    "isSeqSite",
    "isListSite",
    "isSequentialSite",
    "isVectorSite",
    "isMapSite",
    "isSetSite",
    "isRecordSite",
    "isDerefSite",
    "distinctKeys",
    "mapEntry.equiv",
    // The lookups' own paths where a program writes a core protocol
    // method's member by name (light-cljs-1066), and the seq walk's
    // (light-cljs-1071).
    "slotWrites",
    "slotWrites.count",
    "slotWrites.nth",
    "slotWrites.get",
    "slotWrites.contains",
    "slotWrites.peek",
    "slotWrites.conj",
    "slotWrites.conjOwn",
    "slotWrites.entryNth",
    "slotWrites.assoc",
    "slotWrites.dissoc",
    "slotWrites.disj",
    "slotWrites.pop",
    "slotWrites.seq",
    "slotWrites.first",
    "slotWrites.rest",
    "slotWrites.next",
    "slotWrites.reduce",
    "slotWrites.reduceKv",
    "slotWrites.equalPair",
    "slotWrites.hash",
    "slotWrites.objectEquiv",
    "slotWrites.hostExt",
    "protocolFallback",
    "multiTables",
    "addMethodDirect",
    "removeLocalWatch",
    // Rooted directly at repeated unary updates on a map literal.
    "repeatUpdateLiteral",
    // Direct-root Var constructor for immutable top-level definitions at
    // `Advanced` (light-cljs-1223).
    "constVar",
    // Non-definition Var metadata reader, omitted when `definitionVar` or
    // `constVar` is live (`unless: constVar, definitionVar`, light-cljs-1222/1223).
    "VarCell.meta",
    // Direct vector-building `vec` helper and its map/set kind hooks that only
    // `Advanced` output calls (light-cljs-1203).
    "vecDirect",
    "makeMap.vec",
    "makeSet.vec",
    // The runtime class test of `slotWrites` alone since the protocol
    // lookup reads the keyed kind once itself (light-cljs-1075).
    "runtimeKind",
    // Program-protocol-only extension helpers that only `Advanced` output calls
    // (light-cljs-1201).
    "installUserMethods",
    "extendUserType",
    "mapEntry.lean",
    // Direct plain-map conversion for declared-field record `dissoc` when
    // `into` is not kept (`unless: into`, light-cljs-1214).
    "recordDissoc.direct",
    "TypeBrand",
    "ClassBrand",
    "ClassBrand.types",
    "defineClass",
    "recordFromLiteral",
    // Direct 2-arity `filter`/`remove` helpers that only `Advanced` output
    // calls when full `filter`/`remove` are not already kept (light-cljs-1205).
    "filterSeq",
    "filterSeq.unchunked",
    "filterSeq.chunked",
    "filterSeq.filter",
    "removeSeq",
    "strScalar",
];

/// The string-literal protocol method keys of `text` (`"IHash/-hash"`), each
/// with whether it is the first item of a method entry (`["IHash/-hash", 1,
/// ...]`), which installs an implementation rather than dispatching it.
fn method_keys(text: &str) -> Vec<(&str, bool)> {
    let mut keys = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else { break };
        let literal = &after[..end];
        let entry = rest[..start].trim_end().ends_with('[');
        if literal.starts_with('I')
            && literal.split_once("/-").is_some_and(|(protocol, method)| {
                protocol.chars().all(char::is_alphanumeric) && !method.is_empty()
            })
        {
            keys.push((literal, entry));
        }
        rest = &after[end + 1..];
    }
    keys
}

/// The number and the core protocol method key, or core protocol, that a
/// unit registers for the protocol machinery, `keyTexts[30] =
/// "ILookup/-lookup";` (light-cljs-358). The generic operations
/// read it as `methodKeys(30)`.
fn key_install(text: &str) -> Option<(usize, &str)> {
    text.lines().find_map(|line| {
        let (number, call) = line
            .trim()
            .strip_prefix("keyTexts[")?
            .split_once("] = \"")?;
        Some((number.parse().ok()?, call.strip_suffix("\";")?))
    })
}

/// The numbers of the resolved keys a unit reads (`methodKeys(30)`), other
/// than the one it installs.
fn key_reads(text: &str) -> Vec<usize> {
    text.match_indices("methodKeys(")
        .filter_map(|(start, needle)| {
            let after = &text[start + needle.len()..];
            after.split_once(')')?.0.parse().ok()
        })
        .collect()
}

/// The hook tables a conditional effect may fill in (`typeHooks.rest =
/// fnRest`), each read as `<table>.<key>`, and the core cells, whose initial
/// value such an effect may set (`coreCells.rand = hostRand`). `multiHooks`
/// holds the persistent path of multimethods' tables (`MultiFn.tables`).
const HOOK_TABLES: [&str; 7] = [
    "typeHooks",
    "kindHooks",
    "protocolHooks",
    "printHooks",
    "hostHooks",
    "coreCells",
    "multiHooks",
];

/// The `<table>.<key>` hooks a unit body fills in.
/// The keyed protocol slots a unit body assigns on a prototype
/// (`T.prototype.cljs$core$ICounted$_count$arity$1$LKEY = ...`), as `.name`.
/// Include slots installed via the shared KeySeqCell prototype binding.
fn installed_slots(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.trim().split_once(" = ").map(|(target, _)| target))
        .filter_map(|target| {
            target
                .split_once(".prototype")
                .map(|(_, slot)| slot)
                .or_else(|| target.strip_prefix("projectionProto"))
        })
        .filter(|slot| slot.contains("$arity$") && slot.ends_with("$LKEY"))
        .collect()
}

fn installed_hooks(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.trim().split_once(" = ").map(|(hook, _)| hook))
        .filter(|hook| {
            hook.split_once('.').is_some_and(|(table, key)| {
                HOOK_TABLES.contains(&table)
                    && !key.is_empty()
                    && key.chars().all(|c| c.is_ascii_alphanumeric())
            })
        })
        .collect()
}

/// The runtime binding a unit body wraps in a top-level statement, if any:
/// replacing it with a wrapper of itself, as `seq = behindProtocol(seq, ...)`
/// and `nth = (operation => ...)(nth)` do, or replacing a method of it, as
/// `maps.has = ...` does (light-cljs-258). Assigning a member of a hook
/// table installs a hook instead.
fn wrapped_binding(text: &str) -> Option<&str> {
    text.lines().find_map(|line| {
        let statement = line
            .strip_prefix("  ")
            .filter(|rest| !rest.starts_with(' '))?;
        let (target, _) = statement.split_once(" = ")?;
        let (name, method) = target.split_once('.').unwrap_or((target, ""));
        let identifier = |text: &str| text.chars().all(|c| c.is_ascii_alphanumeric());
        (!name.is_empty()
            && identifier(name)
            && identifier(method)
            && if method.is_empty() {
                text.contains(&format!("({name}, ")) || text.contains(&format!("({name});"))
            } else {
                !HOOK_TABLES.contains(&name)
            })
        .then_some(name)
    })
}

/// Whether `text` reads `hook`: `kindHooks.seqMap`, but not
/// `kindHooks.seqMapX` or an assignment to it.
fn reads_hook(text: &str, hook: &str) -> bool {
    text.match_indices(hook).any(|(start, _)| {
        let after = &text[start + hook.len()..];
        let assigned = after.trim_start().starts_with('=') && !after.trim_start().starts_with("==");
        let before = &text[..start];
        let member = before.ends_with('.') && !before.ends_with("...");
        !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$')
            && !assigned
            && !member
            && !before.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$')
    })
}

/// The kind table entries a unit body fills in (`kindTables[2][1] = ...`,
/// light-cljs-237), as the kind's number and the operation's index.
fn installed_kind_entries(text: &str) -> Vec<(u32, u32)> {
    text.lines()
        .filter_map(|line| {
            let (target, _) = line.trim().split_once(" = ")?;
            let (kind, index) = target
                .strip_prefix("kindTables[")?
                .strip_suffix(']')?
                .split_once("][")?;
            Some((kind.parse().ok()?, index.parse().ok()?))
        })
        .collect()
}

/// The operation a unit wraps behind its kinds' branches, with the index of
/// its entries: `seq = (operation => ...)(seq)`, whose function calls
/// `kindTables[...][0]`.
fn branches_wrapper(text: &str) -> Option<(&str, u32)> {
    let name = text.lines().find_map(|line| {
        let (name, _) = line.strip_prefix("  ")?.split_once(" = (operation => ")?;
        Some(name)
    })?;
    let (_, after) = text.split_once("kindTables[kind & 15][")?;
    let index = after[..after.find(']')?].parse().ok()?;
    text.trim_end()
        .ends_with(&format!("({name});"))
        .then_some((name, index))
}

/// An `effect: ... when:` unit installs what only some code can use, and its
/// `when:` list must name exactly that code. A unit wrapping an operation
/// names the operation. A unit installing protocol
/// methods (`recordMethods.hash` adds `IHash/-hash` for records) is needed
/// where one of them can be dispatched: its list names every unit whose body
/// holds one of its keys other than as a method entry, or for a unit wrapping
/// an operation, the operation. A unit filling in
/// hooks (`typeHooks.rest = fnRest`, `kindHooks.seqVector = ...`) names every
/// unit that reads one of them; a reader that is itself an effect stands for
/// its own `when:` list, or else its targets, unless the list names the
/// effect itself (`when: makeMap.equiv`), which only that effect keeps. A new
/// dispatch site or hook read fails here until the list names it.
#[test]
fn conditional_effects_name_every_unit_that_can_use_them() {
    let manifest = manifest();
    let body = |unit: UnitId| &ANNOTATED_RUNTIME[manifest.units[unit.0].body_range.clone()];
    let mut checked = 0;
    for (index, unit) in manifest.units.iter().enumerate() {
        let id = UnitId(index);
        if unit
            .effect
            .as_ref()
            .is_none_or(|effect| effect.when.is_empty())
            || OWNED_TYPE_DECORATIONS.contains(&unit.name)
        {
            continue;
        }
        let installed: Vec<&str> = method_keys(body(id))
            .into_iter()
            .filter_map(|(key, entry)| entry.then_some(key))
            .collect();
        // A reader that is itself an effect stands for its `when:` list, or
        // else its targets, unless this list names the effect itself.
        let conditions_of = |reader: UnitId| -> Vec<UnitId> {
            match &manifest.units[reader.0].effect {
                Some(effect) if effect.when.is_empty() => effect
                    .targets
                    .iter()
                    .filter_map(|target| manifest.unit_of(target))
                    .collect(),
                // A list may name the effect itself, kept only with a
                // target, instead of its conditions.
                Some(_) if manifest.conditions(id).contains(&reader) => vec![reader],
                Some(_) => manifest.conditions(reader).to_vec(),
                None => vec![reader],
            }
        };
        let users: Vec<UnitId> = if let Some((number, _)) = key_install(body(id)) {
            // A resolved key is needed where a unit reads it.
            (0..manifest.units.len())
                .map(UnitId)
                .filter(|&other| other != id && key_reads(body(other)).contains(&number))
                .flat_map(conditions_of)
                .collect()
        } else if !installed.is_empty() {
            // A unit dispatches a key it names, or whose resolved key it reads.
            let resolved: Vec<usize> = (0..manifest.units.len())
                .filter_map(|other| key_install(body(UnitId(other))))
                .filter(|(_, key)| installed.contains(key))
                .map(|(number, _)| number)
                .collect();
            (0..manifest.units.len())
                .map(UnitId)
                .filter(|&other| {
                    other != id
                        && key_install(body(other)).is_none()
                        && (method_keys(body(other))
                            .iter()
                            .any(|(key, entry)| !entry && installed.contains(key))
                            || key_reads(body(other))
                                .iter()
                                .any(|number| resolved.contains(number)))
                })
                // A dispatch site in a unit wrapping an operation, or in a
                // kind table entry (light-cljs-358), is needed wherever the
                // operation is.
                .flat_map(|user| {
                    if wrapped_binding(body(user)).is_some()
                        || !installed_kind_entries(body(user)).is_empty()
                    {
                        manifest.conditions(user).to_vec()
                    } else {
                        vec![user]
                    }
                })
                .collect()
        } else if unit.name.ends_with(".fields")
            || unit.name.ends_with(".metaField")
            || [
                "PersistentArrayMapValue.threshold",
                "PersistentHashMapValue.fromArrays",
            ]
            .contains(&unit.name)
        {
            // A type's upstream fields and methods, and its statics other than
            // `EMPTY`, each of which only code naming it reads: the flag of
            // each member the unit defines (`member_unit`, light-cljs-1077),
            // and `resetMeta` where it defines `meta`, which `reset-meta!`
            // assigns.
            let members = defined_members(
                body(id),
                if unit.name.ends_with(".fields") || unit.name.ends_with(".metaField") {
                    UPSTREAM_MEMBERS
                } else {
                    TYPE_STATICS
                },
            );
            members
                .iter()
                .filter(|&&member| member == "meta")
                .map(|_| "resetMeta".to_string())
                .chain(members.iter().map(|member| format!("member_{member}")))
                .map(|binding| manifest.unit_of(&binding).expect("a member's flag"))
                .collect()
        } else if unit.name.ends_with(".statics") {
            // A type's statics, which only code naming them or an empty
            // literal reads (`typeStatics`, light-cljs-247), and the
            // reader the queue's.
            let mut readers = vec![manifest.unit_of("typeStatics").unwrap()];
            if unit.name == "PersistentQueueValue.statics" {
                readers.push(manifest.unit_of("reader").unwrap());
            }
            readers
        } else if !installed_slots(body(id)).is_empty() {
            // A runtime class's keyed slot (docs/value-layout.md, section 3)
            // is needed where the slot-first wrapper reading it is: wherever
            // the operation it wraps is; or where a function that reads it
            // first is (the chunk operations' `chunkFirst` and the others,
            // light-cljs-1029); or where an upstream-shaped path names it for
            // the shared step that reads a class's slot (`fallbackMethod`,
            // light-cljs-1078).
            let slots = installed_slots(body(id));
            (0..manifest.units.len())
                .map(UnitId)
                .filter(|&other| {
                    other != id
                        && installed_slots(body(other)).is_empty()
                        && slots.iter().any(|slot| {
                            body(other).contains(slot)
                                || body(other).contains(&format!("\"{}\"", &slot[1..]))
                        })
                })
                .flat_map(|user| {
                    if wrapped_binding(body(user)).is_some() {
                        manifest.conditions(user).to_vec()
                    } else {
                        vec![user]
                    }
                })
                .collect()
        } else if unit.name == "installMethods.extended" {
            // Only these callers can merge existing entries, install Object
            // or variadic methods, or roll back an installation.
            [
                "complexMethods",
                "declarationTransaction",
                "extendInstance",
                "extendType",
            ]
            .into_iter()
            .map(|name| manifest.unit_of(name).unwrap())
            .collect()
        } else if unit.name.ends_with("Batch") {
            // These optional fast paths have ordinary single-edit fallbacks.
            // The emitter roots the flag for a large call or an escaped value.
            let flag = match unit.name {
                "PersistentVectorValue.conjBatch" => "conjBatches",
                "PersistentArrayMapValue.assocBatch" | "PersistentHashMapValue.assocBatch" => {
                    "assocBatches"
                }
                "PersistentArrayMapValue.dissocBatch" => "dissocBatches",
                _ => panic!("unknown batch effect {}", unit.name),
            };
            vec![manifest.unit_of(flag).unwrap()]
        } else if unit.name.starts_with("operationPaths.") {
            // A unit putting an operation's own path in front of its
            // upstream-shaped path (`operationPaths.count`, light-cljs-1078)
            // is needed only where a compiler session can set that path.
            vec![
                manifest
                    .unit_of("setDeclarationDemand")
                    .expect("the declaration demand"),
            ]
        } else if let Some(wrapped) = wrapped_binding(body(id)) {
            // A unit wrapping an operation (`seq = behindProtocol(seq, ...)`)
            // is needed wherever the operation is.
            vec![
                manifest
                    .unit_of(wrapped)
                    .expect("a wrapped runtime binding"),
            ]
        } else if let Some((_, after)) = body(id).split_once(".prototype[kindOps] = ") {
            // A type's kind number that waits (views, light-cljs-237) is
            // needed where a wrapper reading one of its kind's entries is.
            let kind: u32 = after[..after.find(';').unwrap()].parse().unwrap();
            let entries: Vec<u32> = (0..manifest.units.len())
                .flat_map(|other| installed_kind_entries(body(UnitId(other))))
                .filter(|(of, _)| *of == kind)
                .map(|(_, index)| index)
                .collect();
            (0..manifest.units.len())
                .map(UnitId)
                .filter(|&other| {
                    branches_wrapper(body(other)).is_some_and(|(_, index)| entries.contains(&index))
                })
                .collect()
        } else if unit.name == "MapEntryType.vector" || unit.name == "mapEntry.vector" {
            // Map entries are vectors with the vectors' members where
            // vectors can be built, and else stores of two items with members
            // of their own (`mapEntry.lean`, `MapEntryType.lean`,
            // light-cljs-247).
            vec![manifest.unit_of("makeVector").unwrap()]
        } else if unit.name == "seqToMap.into" {
            // `seqToMap` delegates odd trailing collections to `into` when the
            // slice already keeps `into`, and otherwise uses `seqToMap.direct`
            // without pulling `into` or transients (light-cljs-1210).
            vec![manifest.unit_of("into").unwrap()]
        } else if unit.name == "recordDissoc.into" {
            // `recordMethods.dissoc` delegates declared-field record->map
            // conversion to `into` when the slice already keeps `into`, and
            // otherwise uses `recordDissoc.direct` without pulling `into` or
            // transients (light-cljs-1214).
            vec![manifest.unit_of("into").unwrap()]
        } else if unit.name == "filterSeq.chunked" {
            // `filterSeq` takes its chunked step when a chunked seq, range,
            // vector, `IChunkedSeq` implementation, or core protocol extension
            // can exist, and otherwise uses `filterSeq.unchunked` without chunk
            // or range machinery (light-cljs-1205).
            [
                "ChunkedCons",
                "ChunkedSeqValue",
                "IChunkedSeq",
                "extendInstance",
                "extendType",
                "makeVector",
                "rangeNode",
            ]
            .into_iter()
            .map(|name| manifest.unit_of(name).unwrap())
            .collect()
        } else if unit.name == "filterSeq.filter" {
            // `filterSeq` delegates to `filter` when `filter` is already kept
            // in the slice (e.g. 1-arity `filter` + 2-arity `remove`,
            // light-cljs-1205).
            vec![manifest.unit_of("filter").unwrap()]
        } else if unit.name == "MultiFn.tables" {
            // Multimethods keep their tables in their atoms where a unit other
            // than `addMethod` and `getMethod`, which this one fills in, reads
            // or writes them; a helper that only such units call stands for
            // them. So they do where the program builds a `MultiFn` with
            // atoms of its own (`->MultiFn`), or roots `multiTables`
            // (light-cljs-239).
            let fields = [
                ".method_table",
                ".prefer_table",
                ".method_cache",
                ".cached_hierarchy",
            ];
            let readers: Vec<UnitId> = (0..manifest.units.len())
                .map(UnitId)
                .filter(|&other| {
                    other != id
                        && manifest.units[other.0].name != "MultiFn"
                        && fields.iter().any(|field| body(other).contains(field))
                })
                .collect();
            let helper = |reader: UnitId| {
                let binding = manifest.units[reader.0].name;
                manifest
                    .units
                    .iter()
                    .enumerate()
                    .filter(|(_, other)| other.requires.contains(&binding))
                    .all(|(other, _)| other == id.0 || readers.contains(&UnitId(other)))
            };
            readers
                .iter()
                .copied()
                .filter(|&reader| !helper(reader))
                .chain(
                    ["MultiFnFactory", "multiTables"]
                        .map(|binding| manifest.unit_of(binding).unwrap()),
                )
                .collect()
        } else {
            let hooks = installed_hooks(body(id));
            // A kind table entry is read where its operation's wrapper is.
            let entries: Vec<u32> = installed_kind_entries(body(id))
                .into_iter()
                .map(|(_, index)| index)
                .collect();
            assert!(
                !hooks.is_empty() || !entries.is_empty(),
                "`{}` installs neither protocol methods, a hook, a kind table entry nor a wrapper",
                unit.name
            );
            (0..manifest.units.len())
                .map(UnitId)
                .filter(|&other| {
                    other != id
                        && (hooks.iter().any(|hook| reads_hook(body(other), hook))
                            || branches_wrapper(body(other))
                                .is_some_and(|(_, index)| entries.contains(&index)))
                })
                .flat_map(conditions_of)
                .collect()
        };
        let mut expected: Vec<&str> = users
            .iter()
            .map(|user| manifest.units[user.0].name)
            .collect();
        let mut listed: Vec<&str> = manifest
            .conditions(id)
            .iter()
            .map(|condition| manifest.units[condition.0].name)
            .collect();
        expected.sort_unstable();
        expected.dedup();
        listed.sort_unstable();
        assert_eq!(listed, expected, "`when:` of unit `{}`", unit.name);
        checked += 1;
    }
    // The record methods, the five type hooks, the kind hooks (ten of them
    // the printer's), the protocol hooks (two installs each of the protocol
    // tests and one per core dispatcher since light-cljs-251), the printer's
    // hooks, the initial values of four core cells, the protocol wrappers of
    // seven operations, the brand readers of `typeFields` and `recordTypes`
    // and the record wrappers of `maps` and `mapKinds` (light-cljs-258), the
    // hash-map trie hook of `copyEntries` (light-cljs-235; the tries' wrappers
    // of `lookup` are `get.trie`'s and `get.members`' hooks since
    // light-cljs-302), the upstream fields of 28 types, the deref hook of
    // light.lazy's `Loadable` (light-cljs-272),
    // and the units filling in the kind tables' entries for lazy seqs and
    // cells that no kind hook unit fills in (9), wrapping five operations
    // behind them, and giving two view types and their `first` a kind
    // (light-cljs-237), and map entries as vectors with the vectors'
    // members, their equality where no vector can be built, the sorted entry
    // search and the sequential, UUID and Var tests of structural equality,
    // the install of the array map's public constructor, the wrappers of
    // `lookup` for sets, transients and sorted maps, the symbols' wrapper of structural equality and the statics
    // of six types (light-cljs-247), and the tables of multimethods, the items
    // of vectors that `isa?` compares, and the global hierarchy's `atom` and
    // `isa?`'s `supers` where protocol implementations can see them
    // (light-cljs-239), and the 68 resolved protocol keys, `methodKey` for the
    // core dispatchers and the slot reads of `get` and `contains?`, and the
    // 17 kind table entries of vectors, maps, sets and queues, the wrappers
    // of `nth`, `get`, `conj` and `assoc` behind them and the trie search of
    // `get.maps` (light-cljs-358), and the branches of `get` for sets, with
    // their trie search, and of `seq`, `count`, `nth` and `get` for map entries
    // (light-cljs-373), and the 12 branches of `first` and `rest` for vectors,
    // maps, sets, queues and map entries and of `next` for vectors and map
    // entries (light-cljs-375), the seq type of hash maps (light-cljs-983),
    // and the slot read of a keyword key's array-map search (light-cljs-989),
    // and the six keyed slots of persistent vectors with the six slot-first
    // wrappers reading them (light-cljs-1009), and the ten keyed slots of
    // indexed and chunked seqs and a vector's `-seq` with the four
    // slot-first wrappers of `first`, `rest`, `next` and `seq`, less the
    // removed hook of a chunked seq's `vec` field (light-cljs-1010), and a
    // symbol's metadata copy (light-cljs-1011), and the 17 keyed slots of
    // lazy seqs, chunked conses, chunks and the chunk protocols of chunked
    // seqs with the chunked conses' two hooks of `firstSeq` and `restSeq`
    // (light-cljs-1029), and the 47 keyed slots of lists, conses, ranges,
    // repeats, iterates, cycles, key and value seqs, `re-seq`'s conses and
    // sorted maps' seqs (light-cljs-1030), and the 17 keyed slot units of
    // subvectors, map entries (seven each) and transient vectors (three)
    // (light-cljs-1028), and the 17 keyed slots of array, hash and sorted
    // maps with the slot-first wrappers of `dissoc` and `contains?` reading
    // two of them (light-cljs-1012), and the three hooks of the maps' fields
    // that `maps` and `lookup` read (light-cljs-1034), and less those two of
    // `maps`, a hash map's lookup hook and the four map transient units of
    // their own fields (light-cljs-1036), less the brand readers of
    // `typeFields` and `recordTypes` and the record wrappers of `maps` and
    // `mapKinds`, as records are told by their kinds (light-cljs-1037), and
    // the five hooks of a sorted set's tree map and a var's copy
    // (light-cljs-1038), and the 30 `-equiv` and `-hash` slots of the runtime's
    // classes with the slot-first wrappers of `=` and `hash` (light-cljs-1014),
    // and the keywords' and symbols' `-equiv` slots (light-cljs-1040), less
    // the kind tables' 55 branch and wrapper units and the five protocol
    // wrappers of `seq`, `first`, `rest`, `next` and `count` (light-cljs-1015),
    // and the seven `-count`, `-seq`, `-conj` and `-lookup` slots of the hash
    // sets and queues and the three `-contains-key?` slots of the vectors,
    // subvectors and map entries (light-cljs-1046), and the nine `-reduce` and
    // `-kv-reduce` slot units of the vectors, subvectors and maps
    // with the slot-first wrappers of `reduce` and `reduce-kv`
    // (light-cljs-1055), and the `-reduce` slot units of the hash and array
    // sets and the indexed seqs (light-cljs-1059), and the 13 `-first`,
    // `-rest`, `-next`, `-seq` and `-count` slot units of the map seqs
    // (light-cljs-1064), and the 11 `-conj!`, `-assoc!` and `-persistent!`
    // slot units of the transient vectors, maps and sets (light-cljs-1065),
    // less the slot-first wrappers of `seq`, `first`, `rest` and `next`, and
    // the `-seq` slots of the three maps and the sorted set, the queue's and
    // a chunk's `-first`, the iterator seq's and RSeq's slots, and the hooks
    // of `firstSeq` and `restSeq` for `extend-type` (light-cljs-1054), and the
    // 21 `-count`, `-nth`, `-lookup` and `-peek` slot units light-cljs-1066 gave
    // the views, the sorted map seq and set, chunk buffers, transients, integer
    // ranges, lists and queues, less the five slot-first wrappers of `count`,
    // `nth`, `get`, `contains?` and `peek`, and the five `slotWrites`
    // effects that set their own paths where a program writes a core
    // protocol method's member by name; and the 11 `-conj`, `-disjoin` and
    // `-pop` slot units light-cljs-1068 gave the lists, the sets, the
    // vectors, a map entry and the queue, less the three slot-first wrappers
    // of `conj`, `assoc` and `dissoc`, and its five `slotWrites` effects; the
    // four `slotWrites` effects that set `seq`'s, `first`'s, `rest`'s and
    // `next`'s (light-cljs-1071); the eight `-reduce` slot units
    // light-cljs-1072 gave the classes the old path walked with walks of their
    // own and its two `slotWrites` effects, less the slot-first wrappers of
    // `reduce` and `reduce-kv`; the 29 `-meta` slot units of the
    // collections and seqs (light-cljs-1070); light-cljs-1074's hash of
    // the UUIDs and vars (`uuidValue.hash`) and its three `slotWrites`
    // effects, less the slot-first wrappers of `=` and `hash`; and the four
    // `-as-transient` and four `-with-meta` slot units of the editable
    // collections (light-cljs-1067); and the two `slotWrites` effects of
    // `into`'s `-conj` and a map entry's `-nth` (light-cljs-1076); and the 16
    // effects that put the operations' own paths in front of their
    // upstream-shaped paths where `setDeclarationDemand` is kept
    // (`operationPaths.count` and the others, light-cljs-1078); and the 20
    // `.metaField` effects that define the types' `meta` apart from their
    // other fields, the array map's `HASHMAP_THRESHOLD` and the hash map's
    // `fromArray` and `fromArrays` apart from their `EMPTY`, each waiting for
    // its members' flags (light-cljs-1077); plus the six `hostExt` effects
    // (`hostExt.core`, `hostExtEscaped.on`, `hostExtSeqEscaped.on`,
    // `hostExtPrintEscaped.on`, `hostExt.hook`, `slotWrites.hostExt`),
    // `Atom.deref`, and the two printer hook units (`printSeq.hook`,
    // `printWriter.hook`); and the three map seqs' `-reduce` slot units and
    // the array map seq's `seq` and `drop` hooks (light-cljs-1081);
    // `makeVector.toArray` and `makeVector.apply` (light-cljs-1084);
    // `makeMap.intoMap` (light-cljs-1109); `protocolHooks.clearMeta`
    // (light-cljs-1202); `makeMap.vec`, `makeSet.vec` (light-cljs-1203);
    // `seqToMap.into` (light-cljs-1210); `recordDissoc.into`
    // (light-cljs-1214); `filterSeq.chunked`, `filterSeq.filter`
    // (light-cljs-1205); `PersistentHashSetValue.disjPath`,
    // `treeSetConstructor.disjPath`, `makeReify.meta`, `vectorCellCopy`,
    // `mapCellCopy`, `setQueueCopy` (light-cljs-1207); `fnWithMeta.print`
    // (light-cljs-1217); `VarCell.meta`, `extendInstance.varCopy` (light-cljs-1222);
    // `VarCell.apply`, `MetaFnCell.apply` (light-cljs-1230);
    // `VarCell.deref` (light-cljs-1223); `MultiFn.apply`,
    // `installMethods.apply` (light-cljs-1236) and `VectorCell.copy`.
    // B+ edits, deletion repair, empty, reverse, seek and backing map overrides.
    // `PersistentHashMapValue.assocBatch` (light-cljs-1277).
    // `PersistentVectorValue.conjBatch` (light-cljs-1268).
    // `PersistentArrayMapValue.assocBatch` (light-cljs-1266).
    // `PersistentArrayMapValue.dissocBatch` (light-cljs-1267).
    // SymbolCell.printKey when a namespace map may contain symbol keys.
    // installMethods.extended for Object, variadic and live declarations.
    // buildSortedMap.empty preserves paged storage through empty.
    assert_eq!(checked, 673);
}

/// The decorations of a type the runtime owns for a library, `light.lazy`'s
/// `Loadable` (light-cljs-272), which `an_owned_type_is_decorated_wherever_it_can_be_observed`
/// checks instead of the test above.
const OWNED_TYPE_DECORATIONS: &[&str] = &["Loadable.name", "Loadable.type", "Loadable.dispatch"];

/// `Loadable` gets what a `deftype` implementing IDeref has where code can
/// observe it. Its names (`Loadable.name`) are needed by every unit reading
/// a constructor's `cljs$lang$ctorStr`, and by the readers of `typeNames`,
/// which require it. Its protocols as `defineType` installs them
/// (`Loadable.type`) are needed where a program defines types of its own
/// (`decorateType`), and wherever a unit looks a protocol up by mask or by
/// slot: every reader of a protocol mask requires `protocolMaskNames` for the
/// mask's index, and every slot lookup goes through `protocolSlot`. Its IDeref
/// dispatches to another implementation (`Loadable.dispatch`) wherever one can
/// be given, which `extend-type` and `specify!` do through `installMethods`.
#[test]
fn an_owned_type_is_decorated_wherever_it_can_be_observed() {
    let manifest = manifest();
    let body = |unit: UnitId| &ANNOTATED_RUNTIME[manifest.units[unit.0].body_range.clone()];
    let unit = |name: &str| {
        UnitId(
            manifest
                .units
                .iter()
                .position(|unit| unit.name == name)
                .unwrap_or_else(|| panic!("unit `{name}`")),
        )
    };
    let names = |units: &[UnitId]| {
        let mut names: Vec<&str> = units.iter().map(|u| manifest.units[u.0].name).collect();
        names.sort_unstable();
        names
    };
    let reads = |text: &str, member: &str| {
        text.match_indices(member).any(|(start, _)| {
            let after = text[start + member.len()..].trim_start();
            !(after.starts_with('=') && !after.starts_with("=="))
        })
    };
    let others = || {
        (0..manifest.units.len())
            .map(UnitId)
            .filter(|&other| !OWNED_TYPE_DECORATIONS.contains(&manifest.units[other.0].name))
    };
    let mut expected: Vec<UnitId> = others()
        .filter(|&other| reads(body(other), "cljs$lang$ctorStr"))
        .collect();
    expected.push(manifest.unit_of("typeNames").unwrap());
    assert_eq!(
        names(manifest.conditions(unit("Loadable.name"))),
        names(&expected),
        "`when:` of unit `Loadable.name`"
    );
    let (masks, slots) = (unit("protocolMaskNames"), unit("protocolSlot"));
    for other in others() {
        let text = body(other);
        if reads(text, "\"cljs$lang$protocol_mask$partition\"") && !text.contains("] = mask") {
            assert!(
                manifest.dependencies(other).contains(&masks),
                "`{}` reads a protocol mask without `protocolMaskNames`",
                manifest.units[other.0].name
            );
        }
        if text.contains("protocolSlot(") && other != slots {
            assert!(
                manifest.dependencies(other).contains(&slots),
                "`{}` looks up a protocol slot without `protocolSlot`",
                manifest.units[other.0].name
            );
        }
    }
    assert_eq!(
        names(manifest.conditions(unit("Loadable.type"))),
        names(&[unit("decorateType"), masks, slots]),
        "`when:` of unit `Loadable.type`"
    );
    let install = unit("installMethods");
    for extension in ["extendType", "extendInstance"] {
        assert!(
            manifest.dependencies(unit(extension)).contains(&install),
            "`{extension}` installs methods without `installMethods`"
        );
    }
    assert_eq!(
        names(manifest.conditions(unit("Loadable.dispatch"))),
        names(&[install]),
        "`when:` of unit `Loadable.dispatch`"
    );
    // A program can also read the marker and slots, the masks or the names
    // by naming them, where the slice roots the unit `LOADABLE_MEMBERS`
    // lists (light-cljs-296): a condition of the decoration adding them,
    // which keeps it and nothing the decoration does not keep itself.
    let loadable = unit("Loadable");
    let decorations = [
        ("cljs$core$IDeref$", "Loadable.type"),
        ("cljs$lang$protocol_mask$partition", "Loadable.type"),
        ("cljs$lang$ctorStr", "Loadable.name"),
        ("cljs$lang$type", "Loadable.name"),
    ];
    let mut listed = Vec::new();
    for (members, condition) in light_cljs::runtime_slice::LOADABLE_MEMBERS {
        let condition = manifest.unit_of(condition).unwrap();
        for member in *members {
            listed.push(*member);
            let (_, decoration) = decorations
                .iter()
                .find(|(name, _)| name == member)
                .unwrap_or_else(|| panic!("no decoration adds `{member}`"));
            let decoration = unit(decoration);
            assert!(
                manifest.conditions(decoration).contains(&condition),
                "`{member}` roots `{}`, which `{}` does not wait for",
                manifest.units[condition.0].name,
                manifest.units[decoration.0].name
            );
            assert!(!manifest.reachable([loadable])[decoration.0]);
            assert_eq!(
                manifest.reachable([loadable, condition]),
                manifest.reachable([loadable, decoration]),
                "`{member}`"
            );
        }
    }
    listed.sort_unstable();
    let mut added: Vec<&str> = decorations.iter().map(|(name, _)| *name).collect();
    added.sort_unstable();
    assert_eq!(listed, added);
}

/// What values a kind hook handles: those of payload stores, built by every
/// unit that writes to one, or a narrower kind only the listed units build.
/// `Maps` is the payload stores without records, which `maps.records` adds
/// to the `maps` store but which answer the operations reading these hooks
/// through their own methods (`kind_hooks_skip_records`).
enum Kind {
    Stores(&'static [&'static str]),
    Maps(&'static [&'static str]),
    Units(&'static [&'static str]),
}

/// Every `kindHooks` entry and its kind. A hook that several units install,
/// each for its own kind, has an entry per unit, `<hook>/<unit>`.
const KIND_HOOKS: &[(&str, Kind)] = &[
    // Lazy seqs (`LazySeqCell`), which only `LazySeq` builds.
    ("seqLazy", Kind::Units(&["LazySeq"])),
    ("seqQueue", Kind::Stores(&["queues"])),
    ("seqVector", Kind::Stores(&["vectors"])),
    ("seqMap", Kind::Stores(&["maps"])),
    // An array map's seq, its index cell (light-cljs-1081).
    (
        "seqArrayMap",
        Kind::Units(&["ArrayMapCell", "makeMap", "PersistentArrayMapValue"]),
    ),
    // Sorted maps' seqs, of their trees (light-cljs-1035).
    ("seqTree", Kind::Units(&["treeMapConstructor"])),
    ("seqSet", Kind::Stores(&["sets"])),
    // Hash maps' tries, which `get.maps` (light-cljs-358) and `lookup`
    // (light-cljs-302) search.
    ("trieValue", Kind::Units(&["PersistentHashMapValue"])),
    // An array map's and a hash map's lookup, which `lookup` reads of the
    // maps' fields (light-cljs-1034, light-cljs-1036), and their `assoc` and
    // `dissoc`, the operations' own paths, and a hash map's traversal.
    ("arrayMapLookup", Kind::Units(&["ArrayMapCell"])),
    ("hashMapLookup", Kind::Units(&["HashMapCell"])),
    ("assocArrayMap", Kind::Units(&["PersistentArrayMapValue"])),
    (
        "assocArrayMapBatch",
        Kind::Units(&["PersistentArrayMapValue"]),
    ),
    ("assocHashMap", Kind::Units(&["PersistentHashMapValue"])),
    (
        "assocHashMapBatch",
        Kind::Units(&["PersistentHashMapValue"]),
    ),
    ("dissocArrayMap", Kind::Units(&["PersistentArrayMapValue"])),
    (
        "dissocArrayMapBatch",
        Kind::Units(&["PersistentArrayMapValue"]),
    ),
    ("dissocHashMap", Kind::Units(&["PersistentHashMapValue"])),
    ("hashMapTraversal", Kind::Units(&["PersistentHashMapValue"])),
    // A sorted map's lookup, `assoc`, `dissoc`, `find`, `reduce-kv` and
    // traversal, and its tree of entries for `makeMap`, of its fields
    // (light-cljs-1035).
    ("treeMapLookup", Kind::Units(&["TreeMapCell"])),
    ("treeOfEntries", Kind::Units(&["TreeMapCell"])),
    ("treeMapPairs", Kind::Units(&["TreeMapCell"])),
    ("treeMapEntries", Kind::Units(&["TreeMapCell"])),
    ("treeEntryAt", Kind::Units(&["TreeMapCell"])),
    ("treeKvReduce", Kind::Units(&["TreeMapCell"])),
    ("emptyPageMap", Kind::Units(&["buildSortedMap"])),
    // A sorted set's members, seq, comparator, count and lookup, of its tree
    // map (light-cljs-1038).
    ("treeSetMembers", Kind::Units(&["TreeSetCell"])),
    ("setBacking", Kind::Units(&["TreeSetCell"])),
    ("bSetEdit", Kind::Units(&["buildSortedSet"])),
    ("bSetRemove", Kind::Units(&["buildSortedSet"])),
    ("bSetEmpty", Kind::Units(&["buildSortedSet"])),
    ("bSetReverse", Kind::Units(&["buildSortedSet"])),
    ("bSetFrom", Kind::Units(&["buildSortedSet"])),
    ("treeSetSeq", Kind::Units(&["TreeSetCell"])),
    // Fast plain-`VectorCell` copy and `with-meta` without `Reflect.construct`.
    ("vectorCellCopy", Kind::Units(&["VectorCell"])),
    ("vectorWithMeta", Kind::Units(&["VectorCell"])),
    // A var's copy for `with-meta`, which any `VarCell` can reach (light-cljs-1038, light-cljs-1223).
    ("varCopy", Kind::Units(&["VarCell"])),
    // Copying `specify! IFn` slots onto a `with-meta` Var copy (light-cljs-1222).
    ("varSpecify", Kind::Units(&["extendInstance"])),
    // A var's metadata read (`metaOf`), installed directly by `definitionVar.meta`
    // or by `VarCell.meta` when `definitionVar` and `constVar` are absent
    // (light-cljs-1222, light-cljs-1223).
    ("varMeta/VarCell.meta", Kind::Units(&["VarCell"])),
    (
        "varMeta/definitionVar.meta",
        Kind::Units(&["constVar", "definitionVar"]),
    ),
    // Var deref hook for `derefProtocol`, installed when `VarCell` is live
    // (light-cljs-1223).
    ("varDeref", Kind::Units(&["VarCell"])),
    // Lazy-tail `apply` unwrap hooks for Vars (kind 45) and MetaFns (kind 46) (light-cljs-1230).
    ("unwrapVar", Kind::Units(&["VarCell"])),
    ("unwrapMeta", Kind::Units(&["MetaFnCell"])),
    // Lazy-tail `apply` hooks for MultiFn (kind 41) and variadic IFn types (light-cljs-1236).
    ("applyMulti", Kind::Units(&["MultiFn"])),
    ("applyIFn", Kind::Units(&["installMethods"])),
    ("treeSetComparator", Kind::Units(&["TreeSetCell"])),
    ("treeSetCount", Kind::Units(&["TreeSetCell"])),
    ("treeSetLookup", Kind::Units(&["TreeSetCell"])),
    ("assocTreeMap", Kind::Units(&["treeMapConstructor"])),
    ("dissocTreeMap", Kind::Units(&["treeMapConstructor"])),
    // Hash sets' tries, which `get.sets` (light-cljs-373) and `lookup.sets`
    // (light-cljs-302) search.
    ("trieMember", Kind::Units(&["publicHashSet", "putMember"])),
    // A hash map's trie and a hash set's, which `copyEntries` copies where it
    // is not an array (light-cljs-302).
    (
        "copyTrie",
        Kind::Units(&["PersistentHashMapValue", "publicHashSet", "putMember"]),
    ),
    // light.lazy's loadables, which `deref` asks for (light-cljs-302).
    ("isLoadable", Kind::Units(&["Loadable"])),
    // Views with a `vec` slot, which the public ChunkedSeq constructor builds.
    ("restChunkedSeq", Kind::Units(&["ChunkedSeqValue"])),
    // Views of queues.
    ("restQueue", Kind::Stores(&["queues"])),
    ("equivMap", Kind::Maps(&["maps"])),
    ("equivSet", Kind::Stores(&["sets"])),
    // Collections `str` prints: sequential values, maps and sets.
    (
        "strCollection",
        Kind::Stores(&[
            "vectors",
            "cells",
            "views",
            "queues",
            "lazyValues",
            "maps",
            "sets",
        ]),
    ),
    // Two vectors compare their items where no protocol implementation
    // exists; other sequential values walk their seqs. Vectors' builder
    // installs the full comparison, and map entries one of two items where
    // no vector can be built (`unless: makeVector`, light-cljs-247).
    (
        "equivVectors/makeVector.equiv",
        Kind::Units(&["makeVector"]),
    ),
    ("equivVectors/mapEntry.equiv", Kind::Units(&["mapEntry"])),
    (
        "equivSequential",
        Kind::Stores(&["cells", "views", "queues", "lazyValues"]),
    ),
    // The sequential values other than vectors that equality and hashing
    // compare by their items, and UUIDs and Vars, which compare their text
    // and symbol (light-cljs-247).
    (
        "comparedSeq",
        Kind::Stores(&["cells", "views", "queues", "lazyValues"]),
    ),
    ("equivNamed", Kind::Stores(&["uuids", "vars"])),
    ("hashNamed", Kind::Stores(&["uuids", "vars"])),
    ("conjQueue", Kind::Stores(&["queues"])),
    ("conjVector", Kind::Stores(&["vectors"])),
    // Vectors with slots and a source, which the public Subvec constructor
    // builds.
    ("conjSubvec", Kind::Units(&["SubvecValue"])),
    ("assocSubvec", Kind::Units(&["SubvecValue"])),
    ("conjMap", Kind::Stores(&["maps"])),
    ("conjSet", Kind::Stores(&["sets"])),
    // Maps with an `arr` slot: array maps from the public constructor.
    (
        "assocArrayMapSlots",
        Kind::Units(&["PersistentArrayMapValue"]),
    ),
    ("assocVector", Kind::Stores(&["vectors"])),
    ("withMetaFn", Kind::Stores(&["metaFunctions"])),
    ("entryVector", Kind::Stores(&["mapEntries"])),
    ("withMetaLazy", Kind::Units(&["LazySeq"])),
    // Cells of one kind, each built only by the listed unit.
    ("withMetaRange", Kind::Units(&["rangeNode"])),
    ("withMetaChunkedCons", Kind::Units(&["ChunkedCons"])),
    ("chunkedConsFirst", Kind::Units(&["ChunkedCons"])),
    ("chunkedConsRest", Kind::Units(&["ChunkedCons"])),
    ("withMetaRepeat", Kind::Units(&["RepeatValue"])),
    ("withMetaIterate", Kind::Units(&["iterateNode"])),
    ("withMetaCycle", Kind::Units(&["cycleNode"])),
    ("withMetaChunkedSeq", Kind::Units(&["ChunkedSeqValue"])),
    // Records, told by their prototypes' kind since light-cljs-1037, which
    // only a program that keeps `recordMethods` defines.
    ("withMetaRecord", Kind::Units(&["recordMethods"])),
    ("lookupTransient", Kind::Stores(&["transients"])),
    // Vectors other than map entries, whose lookup reads their tail.
    ("nthVector", Kind::Units(&["makeVector"])),
    // Vectors other than map entries, whose tail holds the items `isa?`
    // compares.
    ("isaItems", Kind::Units(&["makeVector"])),
    ("entryIndex", Kind::Maps(&["maps", "sets"])),
    // Sorted maps and sets, which only their constructors build.
    (
        "sortedEntryIndex",
        Kind::Units(&["treeMapConstructor", "treeSetConstructor"]),
    ),
    // Maps and sets of the hash-map kind, and records. A set has another
    // kind than array-map only where `putMember` promoted it or the public
    // constructor (`publicHashSet`) took its map's kind (light-cljs-231).
    (
        "hashTraversal",
        Kind::Units(&["PersistentHashMapValue", "publicHashSet", "putMember"]),
    ),
    // The seq type of a hash-map kind map, which `seqMap` reads beside
    // `hashTraversal` (light-cljs-983).
    (
        "hashMapSeqType",
        Kind::Units(&["PersistentHashMapValue", "publicHashSet", "putMember"]),
    ),
    (
        "seqHashMap",
        Kind::Units(&["PersistentHashMapValue", "publicHashSet", "putMember"]),
    ),
    (
        "hashEntryIndex",
        Kind::Units(&[
            "PersistentHashMapValue",
            "publicHashSet",
            "putMember",
            "recordMethods",
        ]),
    ),
    (
        "putHashEntry",
        Kind::Units(&[
            "PersistentHashMapValue",
            "publicHashSet",
            "putMember",
            "makeTransient",
        ]),
    ),
    // Hash maps, whose payload is a trie (light-cljs-235), transient maps
    // that `assoc!` promotes to one, and hash sets, whose members are a trie
    // where `putMember` promoted them or the public constructor took a hash
    // map's kind (light-cljs-236), and their transients.
    (
        "trieEntry",
        Kind::Units(&[
            "PersistentHashMapValue",
            "assocTransient",
            "publicHashSet",
            "putMember",
        ]),
    ),
    ("dissocTrie", Kind::Units(&["PersistentHashMapValue"])),
    ("disjTrie", Kind::Units(&["publicHashSet", "putMember"])),
    // The map of a set of another kind than array-map.
    ("hashSetMap", Kind::Units(&["publicHashSet", "putMember"])),
    // Hash sets with public slots, which only their public constructor
    // builds; a sorted set holds its tree map in a field (light-cljs-1038).
    ("countPublicSet", Kind::Units(&["publicHashSet"])),
    ("nthChunk", Kind::Stores(&["chunks"])),
    ("nthTransient", Kind::Stores(&["transients"])),
    // A transient of a kind comes from a persistent value of that kind.
    ("persistVector", Kind::Stores(&["vectors"])),
    ("persistMap", Kind::Stores(&["maps"])),
    // The map transients' operations (light-cljs-1036).
    ("transientMap", Kind::Stores(&["maps"])),
    ("transientMapLookup", Kind::Stores(&["maps"])),
    ("assocTransientMap", Kind::Stores(&["maps"])),
    ("dissocTransientMap", Kind::Stores(&["maps"])),
    ("intoMap", Kind::Stores(&["maps"])),
    ("persistSet", Kind::Stores(&["sets"])),
    ("transientVector", Kind::Stores(&["vectors"])),
    ("conjTransientVector", Kind::Stores(&["vectors"])),
    ("assocTransientVector", Kind::Stores(&["vectors"])),
    ("conjTransientMap", Kind::Stores(&["maps"])),
    ("conjTransientSet", Kind::Stores(&["sets"])),
    ("transientEntryIndex", Kind::Stores(&["sets"])),
    ("countTransient", Kind::Stores(&["transients"])),
    // Values `count` walks: cells (those without a count), lazy seqs and host
    // iterators' seqs.
    (
        "countSeq",
        Kind::Stores(&["cells", "lazyValues", "iteratorSeqs"]),
    ),
    ("countTreeSeq", Kind::Units(&["treeMapSeqConstructor"])),
    (
        "hashSequential",
        Kind::Stores(&["vectors", "cells", "views", "queues", "lazyValues"]),
    ),
    // The printer's branch for each kind, chained through one hook, which
    // each unit adding a kind's printer names (`print/<unit>`).
    ("print/ExceptionInfo.print", Kind::Units(&["ExceptionInfo"])),
    ("print/makeTransient.print", Kind::Stores(&["transients"])),
    ("print/Atom.print", Kind::Stores(&["atoms", "volatiles"])),
    ("print/Delay.print", Kind::Stores(&["delays"])),
    (
        "print/makeKeyword.print",
        Kind::Stores(&["keywords", "symbols", "vars"]),
    ),
    ("print/uuidValue.print", Kind::Stores(&["uuids"])),
    ("print/fnWithMeta.print", Kind::Stores(&["metaFunctions"])),
    ("print/makeVector.print", Kind::Stores(&["vectors"])),
    (
        "print/cons.print",
        Kind::Stores(&["cells", "views", "queues", "lazyValues"]),
    ),
    ("print/makeMap.print", Kind::Stores(&["maps"])),
    ("print/makeSet.print", Kind::Stores(&["sets"])),
    // Values whose metadata the printer prints (`metaValue`).
    (
        "printMetadata",
        Kind::Stores(&[
            "symbols",
            "vectors",
            "maps",
            "sets",
            "cells",
            "views",
            "queues",
            "lazyValues",
            "vars",
            "atoms",
            "metaFunctions",
            "reifyValues",
        ]),
    ),
    (
        "iteratorArrayMap",
        Kind::Units(&["PersistentArrayMapValue"]),
    ),
    ("iteratorVector", Kind::Stores(&["vectors"])),
    ("vectorToArray", Kind::Stores(&["vectors"])),
    ("applyVector", Kind::Stores(&["vectors"])),
    ("dropArrayMapSeq", Kind::Units(&["ArrayMapIndexCell"])),
    ("dropChunkedSeq", Kind::Units(&["ChunkedSeqValue"])),
    ("dropVector", Kind::Stores(&["vectors"])),
    ("chunkedVectorRest", Kind::Units(&["ChunkedSeqValue"])),
    ("reduceIterate", Kind::Units(&["iterateNode"])),
    ("reduceCycle", Kind::Units(&["cycleNode"])),
    // Keys of these kinds lift a namespace out of a printed map.
    ("namespaceOf", Kind::Stores(&["keywords", "symbols"])),
    // A symbol's metadata copy (light-cljs-1011).
    ("symbolCopy", Kind::Stores(&["symbols"])),
    ("unqualified", Kind::Stores(&["keywords", "symbols"])),
    ("vecMap", Kind::Maps(&["maps"])),
    (
        "vecSet",
        Kind::Units(&["HashSetCell", "makeSet", "PersistentHashSetValue"]),
    ),
    ("disjHashSet", Kind::Units(&["PersistentHashSetValue"])),
    ("disjTreeSet", Kind::Units(&["treeSetConstructor"])),
    ("isMetaFn", Kind::Stores(&["metaFunctions"])),
    ("reifyCopy", Kind::Units(&["ReifyCell"])),
    ("vectorCopy", Kind::Stores(&["vectors"])),
    ("mapCopy", Kind::Maps(&["maps"])),
    ("setQueueCopy", Kind::Stores(&["sets", "queues"])),
    ("vecConj", Kind::Units(&["PersistentVectorValue"])),
    ("vecConjBatch", Kind::Units(&["PersistentVectorValue"])),
];

/// A kind hook is the branch of a generic operation for one kind of value,
/// installed by an effect whose targets build that kind (`effect: makeVector
/// when: seq`). A unit that builds the kind but is not a target could build a
/// value whose branch is missing, so every unit that writes to a kind's store
/// must be a target. (Effect units that write to a store only update values
/// of the type they belong to.) A new hook, or a new unit building a kind,
/// fails here until the targets name it.
#[test]
fn kind_hooks_are_installed_wherever_their_kind_can_be_built() {
    let manifest = manifest();
    let body = |unit: usize| &ANNOTATED_RUNTIME[manifest.units[unit].body_range.clone()];
    let writers = |store: &str| -> Vec<&str> {
        // Keywords and symbols are classes, with no store: their builders
        // construct the class (docs/value-layout.md, light-cljs-1011); so
        // are the cells, lists, conses and the other seqs of `cellOf`
        // (light-cljs-1030).
        let classes: &[&str] = match store {
            "keywords" => &["KeywordCell"],
            "symbols" => &["SymbolCell"],
            "cells" => &[
                "ListCell",
                "EmptyListCell",
                "ConsCell",
                "ReSeqCell",
                "IntegerRangeCell",
                "RangeCell",
                "RepeatCell",
                "IterateCell",
                "CycleCell",
                "KeySeqCell",
                "BSetSeq",
                "TreeMapStackCell",
                "ArrayMapIndexCell",
                "NodeSeqCell",
                "ArrayNodeSeqCell",
            ],
            _ => &[],
        };
        let mut calls = vec![format!("{store}.set("), format!("{store}.add(")];
        calls.extend(classes.iter().map(|class| format!("new {class}(")));
        // A unit declaring a binding, or an effect defining one of its targets
        // (`mapEntry = ...` in `mapEntry.lean`, light-cljs-247), which is
        // then the writer.
        let mut writers: Vec<&str> = (0..manifest.units.len())
            .filter(|&unit| {
                calls.iter().any(|call| {
                    body(unit).match_indices(call.as_str()).any(|(start, _)| {
                        !body(unit)[..start].ends_with(|c: char| {
                            c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '.'
                        })
                    })
                })
            })
            .flat_map(|unit| {
                let unit = &manifest.units[unit];
                if !unit.declares.is_empty() {
                    return vec![unit.name];
                }
                unit.effect
                    .iter()
                    .flat_map(|effect| effect.targets.iter().copied())
                    .filter(|target| unit.assigns.contains(target))
                    .collect()
            })
            .collect();
        // Since light-cljs-258 `makeType` writes no store: it brands an
        // instance, and the effects wrapping `recordTypes`, `maps` and
        // `mapKinds` (`recordTypes.brands`, `maps.records`) answer those
        // stores for records from the brand, so their targets build those
        // kinds.
        for unit in 0..manifest.units.len() {
            if wrapped_binding(body(unit)) == Some(store)
                && let Some(effect) = &manifest.units[unit].effect
            {
                writers.extend(effect.targets.iter().copied());
            }
        }
        writers
    };
    // Ordinary records inherit their kind. Classes and journaled types
    // install it directly. Both paths still require recordMethods.
    let decorate_type = body(manifest.unit_named("decorateType").unwrap().0);
    assert!(decorate_type.contains("record && typeHooks.recordBase(Type, fresh)"));
    assert!(decorate_type.contains("if (!base) p.cljs$lang$kind$$LKEY = record ? 65 : 64;"));
    let records = body(manifest.unit_named("recordMethods").unwrap().0);
    assert!(records.contains("base.cljs$lang$kind$$LKEY = 65;"));
    assert!(records.contains("Type.prototype = new RecordBase();"));
    // So the hooks a record reaches (`makeMap.seq`, `makeMap.print`,
    // `str.collections`, ...) wait for `recordMethods`, which only a program
    // with records keeps; none waits for `makeType`, which every `deftype`
    // keeps (light-cljs-254).
    for unit in &manifest.units {
        if let Some(effect) = &unit.effect {
            assert!(
                !effect.targets.contains(&"makeType"),
                "`{}` targets `makeType`; records wait for `recordMethods`",
                unit.name
            );
        }
    }
    let mut seen = Vec::new();
    for (index, unit) in manifest.units.iter().enumerate() {
        let hooks: Vec<&str> = installed_hooks(body(index))
            .into_iter()
            .filter_map(|hook| hook.strip_prefix("kindHooks."))
            .collect();
        if hooks.is_empty() {
            continue;
        }
        let effect = unit
            .effect
            .as_ref()
            .expect("a kind hook install is an effect");
        assert!(!effect.when.is_empty(), "`{}` needs `when:`", unit.name);
        for hook in hooks {
            let (key, kind) = KIND_HOOKS
                .iter()
                .find(|(key, _)| *key == hook || key.split_once('/') == Some((hook, unit.name)))
                .unwrap_or_else(|| panic!("kind hook `{hook}` is not in KIND_HOOKS"));
            let builders = match kind {
                Kind::Stores(stores) => stores.iter().flat_map(|store| writers(store)).collect(),
                Kind::Maps(stores) => stores
                    .iter()
                    .flat_map(|store| writers(store))
                    .filter(|&builder| builder != "recordMethods")
                    .collect(),
                Kind::Units(units) => units.to_vec(),
            };
            for builder in builders {
                assert!(
                    effect.targets.contains(&builder),
                    "`{}` installs `kindHooks.{hook}` but `{builder}`, which builds its kind, is not a target",
                    unit.name
                );
            }
            seen.push(*key);
        }
    }
    seen.sort_unstable();
    let mut listed: Vec<&str> = KIND_HOOKS.iter().map(|(key, _)| *key).collect();
    listed.sort_unstable();
    assert_eq!(seen, listed);
}

/// A record is in the `maps` store, but the hooks of `Kind::Maps` need not
/// wait for `makeType` (light-cljs-246): wherever an operation could pass a
/// record to them, the record answers through its own method first.
/// Equality reaches `kindHooks.equivMap` only from the old path
/// (`equalPairPath`, `structuralEqualPair`), which dispatches `IEquiv`
/// through `protocolHooks.builtin` first, from a map's `-equiv` slot
/// (`mapEquiv`, light-cljs-1014), which passes no record to it, and from
/// `selfEquiv`, which passes it a map (light-cljs-1074);
/// `recordMethods.equiv` and that hook wait for `equalPairOf` and
/// `equalPairPath`, which keeps `structuralEqualPair`. `kindHooks.entryIndex` is read by `lookup`,
/// which a record reaches only from `get`, after `protocolHooks.programMethod`
/// finds `recordMethods.lookup`: both wait for `get`. The other callers of
/// `lookup` take maps and sets: their own prototypes' methods, set
/// equality, whose other value implements `ISet`, and `get.maps`, the branch
/// of `get` for maps (light-cljs-358), which a record, whose type has no kind,
/// never reaches.
#[test]
fn kind_hooks_skip_records() {
    let manifest = manifest();
    let unit = |name: &str| manifest.unit_named(name).unwrap();
    let body = |name: &str| &ANNOTATED_RUNTIME[manifest.units[unit(name).0].body_range.clone()];
    let waits_for = |effect: &str, condition: &str| {
        assert!(
            manifest.conditions(unit(effect)).contains(&unit(condition)),
            "`{effect}` waits for `{condition}`"
        );
    };
    for effect in ["recordMethods.equiv", "protocolHooks.builtin"] {
        waits_for(effect, "equalPairOf");
        waits_for(effect, "equalPairPath");
    }
    // Every unit keeping `structuralEqualPair` is the old path
    // (`equalPairPath`), but for the effects waiting for it, which wrap it
    // (`structuralEqualPair.symbols`).
    let structural = unit("structuralEqualPair");
    for requirer in manifest.units.iter().filter(|other| {
        other.requires.contains(&"structuralEqualPair")
            && !manifest.conditions(unit(other.name)).contains(&structural)
    }) {
        // `slotWrites.objectEquiv` passes it only a runtime class's value
        // (`slotWrites` tests a kind below 64), never a record.
        assert!(
            requirer.name == "equalPairPath" || requirer.name == "slotWrites.objectEquiv",
            "`{}` keeps `structuralEqualPair` without `equalPairPath`",
            requirer.name
        );
    }
    let callers = |callee: &str| {
        let call = format!("{callee}(");
        manifest
            .units
            .iter()
            .filter(|other| {
                let text = &ANNOTATED_RUNTIME[other.body_range.clone()];
                text.match_indices(&call).any(|(start, _)| {
                    !text[..start]
                        .ends_with(|c: char| c.is_ascii_alphanumeric() || c == '.' || c == '_')
                })
            })
            .map(|other| other.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        callers("structuralEqualPair"),
        [
            "equalPairPath",
            "structuralEqualPair",
            "slotWrites.objectEquiv"
        ]
    );
    assert_eq!(
        callers("lookup"),
        [
            "mapPrototype",
            "setPrototype",
            "lookup",
            "getPath",
            "makeSet.equiv"
        ]
    );
    for effect in [
        "recordMethods.lookup",
        "protocolHooks.ownMethod",
        "protocolHooks.programMethod",
    ] {
        waits_for(effect, "getOf");
    }
    assert!(
        body("installMethods.ILookupLookupKey").contains("keyTexts[30] = \"ILookup/-lookup\";")
    );
    assert!(body("getOf").contains("protocolHooks.programMethod?.(value, methodKeys(30)"));
}

/// `PROTOCOL_ROOTS` are exactly the core protocols that conditional effects
/// target, and every runtime unit that installs a marker of one, as
/// `Eduction` does for `ISequential`, is a target of those effects too. Records
/// implement only `ISeqable`, whose one effect, `count.seqs`, they never need:
/// `count` asks their `ICounted` method first.
#[test]
fn protocol_roots_are_the_protocols_effects_wait_for() {
    use light_cljs::runtime_slice::PROTOCOL_ROOTS;
    let manifest = manifest();
    let protocols = &manifest.units[manifest.unit_named("coreProtocolNames").unwrap().0].requires;
    let mut targeted = Vec::new();
    for (index, effect_unit) in manifest.units.iter().enumerate() {
        let Some(effect) = effect_unit.effect.as_ref().filter(|e| !e.when.is_empty()) else {
            continue;
        };
        for &protocol in effect
            .targets
            .iter()
            .chain(&effect.when)
            .filter(|t| protocols.contains(t))
        {
            targeted.push(protocol);
            let marker = format!("[\"{protocol}\", 0, null]");
            for installer in &manifest.units {
                let text = &ANNOTATED_RUNTIME[installer.body_range.clone()];
                if !text.contains(&marker) {
                    continue;
                }
                let owners: Vec<&str> = match &installer.effect {
                    Some(own) if installer.declares.is_empty() => own.targets.clone(),
                    _ => installer.declares.clone(),
                };
                assert!(
                    owners
                        .iter()
                        .any(|owner| effect.targets.contains(owner) || effect.when.contains(owner)),
                    "`{}` implements `{protocol}`, so `{}` targets or waits on one of {owners:?}",
                    installer.name,
                    manifest.units[index].name
                );
            }
        }
    }
    targeted.sort_unstable();
    targeted.dedup();
    assert_eq!(targeted, PROTOCOL_ROOTS);
    // The record protocols' markers are a unit of their own (light-cljs-1017).
    let record = ["recordMarkers", "recordMethods"]
        .map(|name| {
            &ANNOTATED_RUNTIME[manifest.units[manifest.unit_named(name).unwrap().0]
                .body_range
                .clone()]
        })
        .concat();
    let unit = |name: &str| manifest.unit_named(name).unwrap();
    let implements = |protocol: &str| {
        record
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| word == protocol)
    };
    for protocol in PROTOCOL_ROOTS {
        let implemented = implements(protocol);
        if *protocol != "ISeqable" {
            assert!(!implemented, "records implement `{protocol}`");
            continue;
        }
        // `count.seqs` installs the branch of `count` for values implementing
        // `ISeqable` without `ICounted`; `count` asks a value's `ICounted`
        // method first (light-cljs-1015; its protocol wrapper before), which
        // `recordMethods.count` gives a record wherever `count` is kept.
        assert!(implemented);
        let effects: Vec<&str> = manifest
            .units
            .iter()
            .filter(|other| {
                other
                    .effect
                    .as_ref()
                    .is_some_and(|effect| effect.targets.contains(protocol))
            })
            .map(|other| other.name)
            .collect();
        assert_eq!(effects, ["count.seqs"]);
        for effect in ["count.seqs", "recordMethods.count"] {
            assert!(
                manifest.conditions(unit(effect)).contains(&unit("countOf")),
                "`{effect}` waits for `countOf`"
            );
        }
        assert_eq!(
            manifest.conditions(unit("count.seqs")),
            [unit("countOf"), unit("countPath")]
        );
        assert!(implements("ICounted"));
    }
}

/// `RECORD_METHODS` lists exactly the methods that the effects of
/// `recordMethods` install, at the arities they install, each with a unit of
/// the installing effect's `when:` list, which the slice of a program naming
/// one of its slots roots (light-cljs-250).
#[test]
fn record_methods_name_a_condition_of_the_effect_installing_each() {
    use light_cljs::runtime_slice::RECORD_METHODS;
    let manifest = manifest();
    let mut installed = Vec::new();
    for unit in &manifest.units {
        let Some(effect) = unit
            .effect
            .as_ref()
            .filter(|effect| effect.targets == ["recordMethods"] && !effect.when.is_empty())
        else {
            continue;
        };
        let text = &ANNOTATED_RUNTIME[unit.body_range.clone()];
        // Method entries: `["ILookup/-lookup", 2, function ...]`.
        for (start, _) in text.match_indices("[\"") {
            let Some((key, rest)) = text[start + 2..].split_once("\", ") else {
                continue;
            };
            let arity = rest.split(',').next().unwrap_or("");
            if method_keys(&format!("[\"{key}\"")) != [(key, true)]
                || arity.is_empty()
                || !arity.chars().all(|c| c.is_ascii_digit())
            {
                continue;
            }
            let (_, _, condition) = RECORD_METHODS
                .iter()
                .find(|(listed, ..)| *listed == key)
                .unwrap_or_else(|| panic!("`{}` installs `{key}`", unit.name));
            assert!(
                effect.when.contains(condition),
                "`{}` waits for {:?}, not `{condition}`",
                unit.name,
                effect.when
            );
            installed.push((key, arity.parse::<usize>().unwrap()));
        }
    }
    installed.sort_unstable();
    let mut listed: Vec<(&str, usize)> = RECORD_METHODS
        .iter()
        .flat_map(|(key, arities, _)| arities.iter().map(move |&arity| (*key, arity)))
        .collect();
    listed.sort_unstable();
    assert_eq!(installed, listed);
}

#[test]
fn conditional_effects_wait_for_a_condition() {
    let manifest = manifest();
    let unit = |name: &str| manifest.unit_named(name).unwrap();
    // A record type alone keeps no record method; `count` keeps its own.
    let kept = manifest.reachable([unit("recordMethods")]);
    assert!(!kept[unit("recordMethods.count").0]);
    for roots in [
        [unit("recordMethods"), unit("count")],
        [unit("count"), unit("recordMethods")],
    ] {
        let kept = manifest.reachable(roots);
        assert!(kept[unit("recordMethods.count").0]);
        assert!(!kept[unit("recordMethods.print").0]);
    }
    // ... and `count` alone keeps none.
    assert!(!manifest.reachable([unit("count")])[unit("recordMethodTable").0]);
}

/// The units that share state through another unit's binding
/// (`RuntimeManifest::sharers`), which a chunked build keeps in that unit's
/// chunk (light-cljs-279): the effects that wrap an operation by assigning
/// its binding, the readers of a binding a function assigns after the
/// runtime loads, and the effects that append to a list another unit
/// enumerates (`recordMethods.*` to `recordMethodTable`), and the two
/// definitions of `mapEntry` and `MapEntryType` (light-cljs-247). The hash
/// tries' and `Loadable`'s wrappers install hooks instead since
/// light-cljs-302, so that they go with the values they handle; the seven
/// protocol wrappers stay (light-cljs-355), and the five `slotWrites`
/// wrappers of the lookups' upstream-shaped paths join them (light-cljs-1066), and
/// the updates' five (light-cljs-1068) and the seq walk's four (light-cljs-1071),
/// and the effects kept with `setDeclarationDemand` that put the operations' own paths in front
/// of sixteen of them (`operationPaths.count` and the others, light-cljs-1078).
/// `builtin` reads the demand itself, as `keyMethod` does, since
/// light-cljs-1075 tells a runtime class's slot method from its read.
/// A new one moves no unit out of its binding's chunk.
#[test]
fn units_assigning_a_binding_share_its_unit() {
    let manifest = manifest();
    let mut shared = Vec::new();
    for (index, unit) in manifest.units.iter().enumerate() {
        for &sharer in manifest.sharers(UnitId(index)) {
            shared.push(format!("{} <- {}", unit.name, manifest.unit(sharer).name));
        }
    }
    shared.sort();
    assert_eq!(
        shared,
        [
            "MapEntryType <- MapEntryType.lean",
            "MapEntryType <- MapEntryType.vector",
            "Var <- Var.ctor",
            "assocOf <- operationPaths.assoc",
            "assocOf <- slotWrites.assoc",
            "conjOf <- operationPaths.conj",
            "conjOf <- slotWrites.conj",
            "conjOwn <- slotWrites.conjOwn",
            "containsOf <- operationPaths.contains",
            "containsOf <- slotWrites.contains",
            "containsPath <- contains.own",
            "countOf <- operationPaths.count",
            "countOf <- slotWrites.count",
            "declarationJournal <- MultiFn.tables",
            "declarationJournal <- declarationTransaction",
            "declarationJournal <- installMethods",
            "declarationJournal <- installUserMethods",
            "declarationJournal <- multiState",
            "declarationJournal <- recordMethods",
            "demandProtocol <- MultiFn.tables",
            "demandProtocol <- builtin",
            "demandProtocol <- declarationReceiver",
            "demandProtocol <- demandKey",
            "demandProtocol <- directMethod",
            "demandProtocol <- extendedMethod",
            "demandProtocol <- keyMarker",
            "demandProtocol <- keyMethod",
            "demandProtocol <- methods",
            "demandProtocol <- preferMethod",
            "demandProtocol <- prefers",
            "demandProtocol <- protocolHooks.implements",
            "demandProtocol <- protocolHooks.satisfies",
            "demandProtocol <- protocolMethod",
            "demandProtocol <- protocolPredicate",
            "demandProtocol <- removeMethod",
            "demandProtocol <- resetMulti",
            "demandProtocol <- satisfies",
            "demandProtocol <- setDeclarationDemand",
            "disjOf <- operationPaths.disj",
            "disjOf <- slotWrites.disj",
            "dissocOf <- operationPaths.dissoc",
            "dissocOf <- slotWrites.dissoc",
            "equalPairOf <- slotWrites.equalPair",
            "filterSeq <- filterSeq.chunked",
            "filterSeq <- filterSeq.filter",
            "filterSeq <- filterSeq.unchunked",
            "firstOf <- operationPaths.first",
            "firstOf <- slotWrites.first",
            "gensymCounter <- gensym",
            "getOf <- operationPaths.get",
            "getOf <- slotWrites.get",
            "getPath <- get.own",
            "globalHierarchy <- getGlobalHierarchy",
            "hashOf <- slotWrites.hash",
            "identityCounter <- objectHash",
            "lookup <- lookup.sets",
            "lookup <- lookup.transients",
            "lookup <- lookup.tree",
            "macroexpandServices <- expansionService",
            "macroexpandServices <- setMacroexpandServices",
            "mapConj <- slotWrites.entryNth",
            "mapEntry <- mapEntry.lean",
            "mapEntry <- mapEntry.vector",
            "nextOf <- operationPaths.next",
            "nextOf <- slotWrites.next",
            "nthOf <- operationPaths.nth",
            "nthOf <- slotWrites.nth",
            "nthPath <- nth.protocol",
            "objectEquiv <- slotWrites.objectEquiv",
            "patchDeclaration <- declarationTransaction",
            "patchDeclaration <- extendType",
            "patchDeclaration <- installMethods",
            "patchDeclaration <- installUserMethods",
            "peekOf <- operationPaths.peek",
            "peekOf <- slotWrites.peek",
            "popOf <- operationPaths.pop",
            "popOf <- slotWrites.pop",
            "recordDissoc <- recordDissoc.direct",
            "recordDissoc <- recordDissoc.into",
            "recordMethodTable <- recordMethods.assoc",
            "recordMethodTable <- recordMethods.clone",
            "recordMethodTable <- recordMethods.conj",
            "recordMethodTable <- recordMethods.contains",
            "recordMethodTable <- recordMethods.count",
            "recordMethodTable <- recordMethods.dissoc",
            "recordMethodTable <- recordMethods.equiv",
            "recordMethodTable <- recordMethods.hash",
            "recordMethodTable <- recordMethods.iterator",
            "recordMethodTable <- recordMethods.kvReduce",
            "recordMethodTable <- recordMethods.lookup",
            "recordMethodTable <- recordMethods.meta",
            "recordMethodTable <- recordMethods.print",
            "recordMethodTable <- recordMethods.seq",
            "recordMethodTable <- recordMethods.withMeta",
            "reduceKvOf <- operationPaths.reduceKv",
            "reduceKvOf <- slotWrites.reduceKv",
            "reduceOf <- operationPaths.reduce",
            "reduceOf <- slotWrites.reduce",
            "reducePath <- reduce.protocol",
            "restOf <- operationPaths.rest",
            "restOf <- slotWrites.rest",
            "seqOf <- operationPaths.seq",
            "seqOf <- slotWrites.seq",
            "seqToMap <- seqToMap.direct",
            "seqToMap <- seqToMap.into",
            "setDeclaration <- declarationTransaction",
            "setDeclaration <- extendType",
            "setDeclaration <- protocol",
            "setDeclaration <- protocolMethod",
            "structuralEqualPair <- structuralEqualPair.symbols",
            "tapDraining <- drainTaps",
            "tapDraining <- tapGreater",
            "tapLimit <- configureHostHooks",
            "tapLimit <- drainTaps",
            "tapLimit <- tapGreater",
            "treeSetBacking <- treeSetBacking.overrides",
        ]
    );
}

/// The units that call `name` or `namespace`. Where only messages can read a
/// multimethod's name, `Advanced` names it by the text of its symbol
/// (`multi_names` in src/rta.rs), whose `name` differs, so a unit that calls
/// them must never pass them a multimethod or be reached only through `name`,
/// `namespace`, `-name` or `-namespace`, which keep the symbol: the ident
/// predicates, `derive`, `definitionVar`, `printMap`, `makeKeyword.namespaceOf` and
/// `cljToJs` call them on keywords and symbols only, `nameProtocol` and
/// `namespaceProtocol` are `-name` and `-namespace`, and the others are
/// compile-time or the core table that reflection reads. A new caller fails
/// here until it is checked (light-cljs-239).
#[test]
fn units_calling_name_or_namespace_are_known() {
    let manifest = manifest();
    let callers: Vec<&str> = manifest
        .units
        .iter()
        .filter(|unit| unit.requires.contains(&"name") || unit.requires.contains(&"namespace"))
        .map(|unit| unit.name)
        .collect();
    assert_eq!(
        callers,
        [
            "isSimpleIdent",
            "isQualifiedIdent",
            "isSimpleKeyword",
            "isQualifiedKeyword",
            "isSimpleSymbol",
            "isQualifiedSymbol",
            "compilerFormBridge",
            "derive",
            "definitionVar.meta",
            "compilerMacroVar",
            "printMap",
            "makeKeyword.namespaceOf",
            "cljToJs",
            "nameProtocol",
            "namespaceProtocol",
            "core"
        ]
    );
}

#[test]
fn every_unit_is_reachable_from_the_export_list() {
    // Or from the flags an `Advanced` program roots where it names an
    // upstream member or a static of the runtime's types (light-cljs-1077).
    let manifest = manifest();
    let flags = UPSTREAM_MEMBERS
        .iter()
        .chain(TYPE_STATICS)
        .map(|&name| light_cljs::runtime_slice::member_unit(name).unwrap())
        .map(|flag| manifest.unit_of(flag).expect("a member's flag"));
    let edits = [
        "assocBatches",
        "conjBatches",
        "dissocBatches",
        "complexMethods",
    ]
    .map(|flag| manifest.unit_of(flag).expect("a batch edit flag"));
    let reachable = manifest.reachable(
        manifest
            .export_roots()
            .into_iter()
            .chain(flags)
            .chain(edits),
    );
    let unreachable = manifest
        .units
        .iter()
        .zip(&reachable)
        .filter(|(_, reached)| !**reached)
        .map(|(unit, _)| unit.name)
        .collect::<Vec<_>>();
    assert_eq!(unreachable, UNREACHABLE_FROM_EXPORTS);
}

#[test]
fn names_bindings_and_effect_targets_resolve_to_units() {
    let manifest = manifest();
    assert!(ECMASCRIPT_GLOBALS.is_sorted());
    for (index, unit) in manifest.units.iter().enumerate() {
        let id = UnitId(index);
        assert_eq!(manifest.unit_named(unit.name), Some(id));
        for binding in &unit.declares {
            assert_eq!(manifest.unit_of(binding), Some(id), "binding `{binding}`");
        }
        if let Some(effect) = &unit.effect {
            for target in &effect.targets {
                let owner = manifest.unit_of(target).unwrap();
                let attached = if effect.install {
                    manifest.attached_installs(owner)
                } else {
                    manifest.attached_effects(owner)
                };
                assert!(attached.contains(&id), "unit `{}`", unit.name);
            }
        }
    }
    let unit = |name| manifest.unit_named(name).unwrap();
    // Effects travel with the bindings they mutate, and only with them; kind
    // hooks also with the bindings that build their kind, here the sequential
    // branches of `count`, structural equality, hashing, `str` and the
    // printer, and the cells' kind table entries (light-cljs-237), and the
    // test of the sequential values equality compares by items
    // (light-cljs-247).
    assert_eq!(
        manifest.attached_effects(unit("ListValue")),
        [
            unit("ListValue.type"),
            unit("count.seqs"),
            unit("ListValue.firstSlot"),
            unit("ListValue.restSlot"),
            unit("ListValue.nextSlot"),
            unit("ListValue.seqSlot"),
            unit("ListValue.countSlot"),
            unit("ListValue.peekSlot"),
            unit("ListValue.conjSlot"),
            unit("ListValue.popSlot"),
            unit("cons.equiv"),
            unit("cons.compared"),
            unit("makeVector.hash"),
            unit("ListValue.equivSlot"),
            unit("ListValue.hashSlot"),
            unit("ListValue.masks"),
            unit("ListValue.metaSlot"),
            unit("printsMeta.print"),
            unit("cons.print"),
            unit("printSequential.seq"),
            unit("str.collections"),
            unit("ListValue.fields"),
            unit("ListValue.metaField"),
            unit("ListValue.members"),
            unit("ListValue.statics")
        ]
    );
    let list = manifest.reachable([unit("ListValue")]);
    assert!(list[unit("ListValue.members").0] && !list[unit("Eduction.members").0]);
    // A type's upstream fields wait for a program that names one, each its
    // own flag; `meta` also for one that assigns it through `reset-meta!`
    // (light-cljs-1077).
    assert!(!list[unit("ListValue.fields").0] && !list[unit("ListValue.metaField").0]);
    for (condition, fields, meta) in [
        ("member_first", true, false),
        ("member___hash", true, false),
        ("member_meta", false, true),
        ("resetMeta", false, true),
        ("member_cnt", false, false),
    ] {
        let kept = manifest.reachable([unit("ListValue"), unit(condition)]);
        assert_eq!(
            (
                kept[unit("ListValue.fields").0],
                kept[unit("ListValue.metaField").0]
            ),
            (fields, meta),
            "{condition}"
        );
        assert!(!kept[unit("Cons.fields").0] && !kept[unit("Cons.metaField").0]);
    }
    // Installs travel with a binding whose value escapes: a value root or a
    // kept unit that requires it. A root the program only calls keeps none.
    assert!(manifest.attached_effects(unit("add")).is_empty());
    assert_eq!(
        manifest.attached_installs(unit("add")),
        [unit("add.variadic")]
    );
    assert!(manifest.reachable([unit("add")])[unit("add.variadic").0]);
    let called = manifest.reached_by_uses(&[(unit("add"), RootUse::Call)]);
    assert_eq!(
        called.iter().filter(|first| first.is_some()).count(),
        1,
        "a called `add` keeps only itself"
    );
    let escaped = manifest.reached_by_uses(&[
        (unit("add"), RootUse::Call),
        (unit("uncheckedAdd"), RootUse::Call),
    ]);
    assert_eq!(escaped[unit("add.variadic").0], Some(1));
    assert!(!manifest.reachable([unit("keywordOf")])[unit("add.variadic").0]);
    // The core hub reaches every operation; its cells reach none of the hub.
    let core = manifest.reachable([unit("core")]);
    for kept in ["reader", "coreCells", "core.seal", "namespaces.cljsUser"] {
        assert!(core[unit(kept).0], "{kept}");
    }
    assert!(!manifest.reachable([unit("coreCells")])[unit("core").0]);
    let namespaces = manifest.reachable([unit("namespaces")]);
    for effect in ["namespaces.cljsUser", "namespaces.cljsCore"] {
        assert!(namespaces[unit(effect).0], "{effect}");
    }
    // Every `coreMethod` registration is in the dispatcher table.
    let dispatchers = ANNOTATED_RUNTIME.matches(" = coreMethod(\"").count();
    assert_eq!(dispatchers, 65);
    assert_eq!(
        manifest.core_dispatcher("ICounted/-count"),
        Some("countProtocol")
    );
    assert_eq!(manifest.core_dispatcher("IWriter/-write"), Some("write"));
    assert_eq!(manifest.core_dispatcher("ICounted"), None);
}

/// Per-unit sizes for benchmarks/compiler.md, as TSV: body bytes (with the
/// unit's comments and blank lines), the number of required bindings, effect
/// targets (`own` for bare `effect`), and the units and bytes that keeping
/// this unit alone keeps. Run with
/// `cargo test --test compiler runtime_manifest::print_runtime_unit_sizes -- --ignored --nocapture`.
#[test]
#[ignore = "measurement; prints the unit table"]
fn print_runtime_unit_sizes() {
    let manifest = manifest();
    println!("unit\tbytes\trequires\teffect\treach_units\treach_bytes");
    for (index, unit) in manifest.units.iter().enumerate() {
        let effect = match &unit.effect {
            None => String::new(),
            Some(effect) if effect.targets.is_empty() => "own".into(),
            Some(effect) if effect.install => format!("install:{}", effect.targets.join(",")),
            Some(effect) => effect.targets.join(","),
        };
        let reach = manifest.reachable([UnitId(index)]);
        let (units, bytes) = manifest
            .units
            .iter()
            .zip(&reach)
            .filter(|(_, kept)| **kept)
            .fold((0, 0), |(units, bytes), (unit, _)| {
                (units + 1, bytes + unit.body_range.len())
            });
        println!(
            "{}\t{}\t{}\t{effect}\t{units}\t{bytes}",
            unit.name,
            unit.body_range.len(),
            unit.requires.len()
        );
    }
}

/// No type the emitter writes brands its instances since light-cljs-1037:
/// a program's types, records and `reify` values are told by their
/// prototypes' keyed kinds (`decorateType`), so `TypeBrand`, `ClassBrand`
/// and `defineClass` are compile-time units that only each other require,
/// and no release or dev output keeps them (docs/value-layout.md, section 4).
#[test]
fn type_brands_are_compile_time_units_no_other_unit_requires() {
    let manifest = manifest();
    for name in ["TypeBrand", "ClassBrand", "ClassBrand.types", "defineClass"] {
        let unit = &manifest.units[manifest.unit_named(name).expect("brand unit").0];
        assert!(unit.compile_time, "`{name}` is a compile-time unit");
    }
    let readers = manifest
        .units
        .iter()
        .filter(|unit| {
            unit.requires
                .iter()
                .any(|name| ["TypeBrand", "ClassBrand"].contains(name))
        })
        .map(|unit| unit.name)
        .collect::<Vec<_>>();
    assert_eq!(readers, ["ClassBrand.types", "defineClass"]);
}

/// The generic operations pass the protocol lookups (`ownMethod`,
/// `extendedMethod`, `builtin`, `ownProtocol` and the `satisfies` hooks) a key
/// resolved on first use, read by number (`methodKeys(30)`), never
/// a key's text, which the lookups sliced and looked up in maps on every call
/// wherever `installMethods` is kept (light-cljs-358). Every number read has
/// one install, and the lookups take nothing apart.
#[test]
fn protocol_lookups_take_keys_resolved_on_demand() {
    let manifest = manifest();
    let body = |unit: usize| &ANNOTATED_RUNTIME[manifest.units[unit].body_range.clone()];
    let mut installed = std::collections::BTreeMap::new();
    for unit in 0..manifest.units.len() {
        if let Some((number, key)) = key_install(body(unit)) {
            assert!(
                installed.insert(number, key).is_none(),
                "`methodKeys[{number}]` installed twice"
            );
        }
    }
    assert_eq!(
        installed.keys().copied().collect::<Vec<_>>(),
        (0..installed.len()).collect::<Vec<_>>()
    );
    let mut sites = 0;
    for unit in 0..manifest.units.len() {
        let text = body(unit);
        for lookup in [
            "protocolHooks.programMethod?.(",
            "protocolHooks.builtin?.(",
            "protocolHooks.satisfies?.(",
            "protocolHooks.implements?.(",
            "implementing?.(",
        ] {
            for (start, _) in text.match_indices(lookup) {
                let arguments = &text[start + lookup.len()..];
                let key = if lookup.contains("satisfies")
                    || lookup.contains("implements")
                    || lookup.starts_with("implementing")
                {
                    arguments
                } else {
                    &arguments[arguments.find(", ").unwrap() + 2..]
                };
                assert!(
                    !key.starts_with('"'),
                    "`{}` passes a key's text: {}",
                    manifest.units[unit].name,
                    &arguments[..arguments.find(')').unwrap_or(arguments.len())]
                );
                sites += 1;
            }
        }
        for number in key_reads(text) {
            assert!(
                installed.contains_key(&number),
                "`{}` reads `methodKeys[{number}]`, which nothing installs",
                manifest.units[unit].name
            );
        }
    }
    assert!(sites >= 100, "{sites} dispatch sites");
    for lookup in [
        "ownMethod",
        "ownProtocol",
        "builtin",
        "extendedMethod",
        "extendedDeclared",
        "externalMethod",
    ] {
        let text = body(manifest.unit_of(lookup).unwrap().0);
        for parsing in [
            ".slice(",
            ".split(",
            "indexOf(",
            "protocolMasks.get(",
            "protocolSlot(",
        ] {
            assert!(!text.contains(parsing), "`{lookup}` calls `{parsing}`");
        }
    }
}

/// `installMethods.apply` invokes `typeHooks.applyTo` rather than requiring
/// `fnApplyTo` directly so programs with `installMethods` + `apply` and no
/// variadic methods do not pull `fnApplyTo` in. Compiled variadic methods
/// always root `fnApplyTo`, which activates `fnApplyTo.install` whenever
/// `installMethods.apply` is selected (light-cljs-1236).
#[test]
fn install_methods_apply_relies_on_fn_apply_to_install() {
    let manifest = manifest();
    let unit = |name: &str| {
        UnitId(
            manifest
                .units
                .iter()
                .position(|u| u.name == name)
                .unwrap_or_else(|| panic!("unit `{name}`")),
        )
    };
    let install_apply = unit("installMethods.apply");
    let fn_apply_to = unit("fnApplyTo");
    let fn_apply_to_install = unit("fnApplyTo.install");
    let body = &ANNOTATED_RUNTIME[manifest.units[install_apply.0].body_range.clone()];
    assert!(
        reads_hook(body, "typeHooks.applyTo"),
        "`installMethods.apply` should dispatch through `typeHooks.applyTo`"
    );
    assert!(
        !manifest.dependencies(install_apply).contains(&fn_apply_to),
        "`installMethods.apply` must not require `fnApplyTo` directly"
    );
    assert!(
        manifest
            .conditions(fn_apply_to_install)
            .contains(&install_apply),
        "`fnApplyTo.install` must wait on `installMethods.apply`"
    );

    let with_variadic = manifest.reachable([unit("installMethods"), unit("apply"), fn_apply_to]);
    assert!(with_variadic[install_apply.0]);
    assert!(with_variadic[fn_apply_to_install.0]);

    let fixed_only = manifest.reachable([unit("installMethods"), unit("apply")]);
    assert!(fixed_only[install_apply.0]);
    assert!(!fixed_only[fn_apply_to.0]);
    assert!(!fixed_only[fn_apply_to_install.0]);
}
