//! Recursive JavaScript emission from resolved expressions; no name lookup.

use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    fmt::Write,
};

use crate::analyzer::{
    ExprContext, ExprId, ExprKind, FnMethod, GlobalId, LocalId, MethodDispatch, NamedLiteralId,
    PACKAGE_REGISTRY, Program, RecurTargetId, StringId,
};
use crate::call_shapes::{CallShapes, DirectCall, Entry, FunctionShape, LocalFunction, Placement};
use crate::core_operations::Type;
use crate::folding::Members;
use crate::inference::{Inference, Known};
use crate::program_fragment::visit_children;
use crate::runtime_manifest::{CORE_CELLS, CORE_HUB, CoreReference, RuntimeManifest};
use crate::runtime_slice::{
    ConstantPool, EmittedRuntime, NameUse, RecordKits, RuntimeEmbedding, RuntimeName, RuntimeRoots,
};
use crate::source_map::{Mark, Marks, SourceMapping};
use crate::value_hash::ConstantHashes;

mod chunked;
mod compiler_collections;
mod parallel;
pub(crate) use chunked::{ChunkConstant, EmittedChunk, emit_chunked_with_slots};
#[doc(hidden)]
pub use parallel::{EmittedCode, emit_application_parallel, emit_application_with_slots};

#[cfg(test)]
thread_local! {
    static BODY_EMISSIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod emission_pass_tests {
    #[test]
    fn dev_host_ext_exports() {
        use super::{CoreReference, RuntimeManifest, dev_host_ext_flag};
        let manifest = RuntimeManifest::embedded();
        for (key, reference) in manifest.core_references() {
            let target = match reference {
                CoreReference::Binding(binding) => binding,
                _ => "",
            };
            if dev_host_ext_flag(key, false) != 0 || dev_host_ext_flag(target, false) != 0 {
                assert_eq!(key, target);
                if dev_host_ext_flag(target, true) == 0 {
                    assert!(manifest.is_core_protocol(target), "{target}");
                }
            }
        }
    }

    #[test]
    fn record_kits_share_the_final_emission_and_types_carry_no_brand() {
        let source = "(defrecord R [a])
                      (let [r (->R 1) s (assoc r :b 2)]
                        (array (record? s) (= r (->R 1)) (hash s)))";
        let program = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        let mut options = crate::ApplicationOptions::new(crate::OptimizationLevel::Advanced);
        options.pseudo_names = true;
        let prepared = crate::prepare_application(&program, options);
        super::BODY_EMISSIONS.set(0);
        let plain = prepared.emit_js();
        assert_eq!(super::BODY_EMISSIONS.get(), 1);
        // Records are told by their prototypes' keyed kind (light-cljs-1037),
        // so no emission is spent choosing a brand.
        assert!(plain.contains("rt$defineType(function Type("));
        assert!(!plain.contains("rt$defineClass") && !plain.contains("rt$TypeBrand"));
        assert!(plain.contains("this.constructor === a1.constructor"));
        assert!(plain.contains("rt$recordEntriesHash"));
        super::BODY_EMISSIONS.set(0);
        let (mapped, _) = prepared.emit_js_mapped();
        assert_eq!(super::BODY_EMISSIONS.get(), 1);
        assert_eq!(plain, mapped);
    }

    #[test]
    fn record_kits_splice_all_arg_shapes_raw_segments_marks_and_hoisted_methods() {
        let line_col = |text: &str, byte: usize| -> (u32, u32) {
            let prefix = &text[..byte];
            let line = prefix.bytes().filter(|&b| b == b'\n').count() as u32;
            let tail = prefix.rsplit('\n').next().unwrap_or(prefix);
            let col = tail.encode_utf16().count() as u32;
            (line, col)
        };
        // Covers: sole + non-sole records, markers on/off, raw js* before and
        // after records, and a record inside a hoisted local function.
        let cases: &[(&str, Option<&str>, bool)] = &[
            // sole + non-sole, markers off, raw js* before and after, plus a
            // sentinel string after the spliced records to check main `marks`.
            (
                r#"(let [pre (js* "1 + 2")]
                     (defrecord Sole [a b])
                     (defn make-dynamic [x]
                       (defrecord Dyn [v])
                       (->Dyn x))
                     (let [post (js* "3 + 4")
                           r (->Sole pre post)
                           d (make-dynamic 9)]
                       (array (= r (->Sole 3 7)) (hash r) (= d d) (hash d) "after-main-record")))"#,
                Some("\"after-main-record\""),
                false,
            ),
            // sole + non-sole, markers on (protocol member named)
            (
                r#"(defrecord Marked [a])
                   (defn make-marked [x]
                     (defrecord DynMarked [v])
                     (->DynMarked x))
                   (let [r (->Marked 1)
                         d (make-marked 2)
                         _ (js* "~{}.cljs$core$IEquiv$" r)]
                     (array (= r (->Marked 1)) (hash r) (= d d) (hash d)))"#,
                None,
                false,
            ),
            // hoisted local function (multi-arity so call_shapes hoists it
            // into `constants.declarations`) defining a record followed by a
            // throw whose source-map position verifies `constant_marks`
            // relocation.
            (
                r#"(let [make (fn
                                ([x]
                                  (defrecord HoistedRec [k])
                                  (let [r (->HoistedRec x)]
                                    (when (nil? r)
                                      (throw "after-hoisted-record"))
                                    r))
                                ([x y] (+ x y)))]
                     (let [a (make 1) b (make 2)]
                       (array (= a b) (hash a) (make 3 4))))"#,
                Some("\"after-hoisted-record\""),
                true,
            ),
        ];
        for &(source, sentinel, expect_hoisted) in cases {
            let program = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
            for pseudo_names in [true, false] {
                let mut options =
                    crate::ApplicationOptions::new(crate::OptimizationLevel::Advanced);
                options.pseudo_names = pseudo_names;
                let prepared = crate::prepare_application(&program, options);
                if expect_hoisted {
                    assert!(
                        prepared.retention().constants.functions > 0,
                        "expected hoisted local function (pseudo={pseudo_names})"
                    );
                }
                super::BODY_EMISSIONS.set(0);
                let plain = prepared.emit_js();
                assert_eq!(super::BODY_EMISSIONS.get(), 1, "pseudo={pseudo_names}");
                assert!(
                    plain.contains("this.constructor"),
                    "missing equiv kit (pseudo={pseudo_names}): {plain}"
                );
                assert!(
                    plain.contains("IHash/-hash"),
                    "missing hash kit (pseudo={pseudo_names}): {plain}"
                );
                super::BODY_EMISSIONS.set(0);
                let (mapped, mapping) = prepared.emit_js_mapped();
                assert_eq!(super::BODY_EMISSIONS.get(), 1, "pseudo={pseudo_names}");
                assert_eq!(plain, mapped, "plain vs mapped mismatch");
                if let Some(needle) = sentinel {
                    let expected_byte = source.find(needle).unwrap();
                    let generated_byte = mapped.find(needle).unwrap();
                    let (line, col) = line_col(&mapped, generated_byte);
                    assert_eq!(
                        mapping.original(line, col),
                        Some((0, expected_byte)),
                        "source-map mismatch after record kit splice for {needle} (pseudo={pseudo_names})"
                    );
                }
            }
        }
    }

    #[test]
    fn unit_emission_handles_many_js_exposed_locals() {
        let mut source = String::from("(let [");
        for i in 0..256 {
            use std::fmt::Write;
            write!(source, "x{i} {i} ").unwrap();
        }
        source.push_str("]\n");
        for i in 0..256 {
            use std::fmt::Write;
            writeln!(source, "  (js* \"~{{}} = ~{{}} + 1\" x{i} x{i})").unwrap();
        }
        source.push_str("  x255)");
        let program = crate::analyze(&source, &crate::parse(&source).unwrap()).unwrap();
        let unit = super::emit_js_unit(&program);
        for i in 0..256 {
            assert!(
                unit.contains(&format!("let __light0_l{i} =")),
                "missing let declaration for l{i}"
            );
        }
    }

    #[test]
    fn js_exposed_locals_emit_let_directly_for_all_binding_forms() {
        let source = r#"(let [plain 1
                              exposed 2]
                          (js* "~{} = 20" exposed)
                          (loop [i 0 acc 0]
                            (js* "~{} = ~{} + 1" acc acc)
                            (if (< i 2)
                              (recur (inc i) acc)
                              (try
                                (throw (js/Error. "boom"))
                                (catch :default err
                                  (js* "~{} = 'caught'" err)
                                  (let [f (fn self
                                            ([x] (js* "~{} = null" self) x)
                                            ([x y] (+ x y)))
                                        t (this-as me (js* "~{} = 7" me) me)]
                                    [plain exposed acc err (f 1 2) t]))))))"#;
        let program = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        let find_local = |name: &str| {
            program
                .locals
                .iter()
                .position(|local| local.name == name)
                .unwrap_or_else(|| panic!("missing local {name}"))
        };
        let plain = find_local("plain");
        let exposed = find_local("exposed");
        let acc = find_local("acc");
        let i = find_local("i");
        let err = find_local("err");
        let self_fn = find_local("self");
        let me = find_local("me");

        let mut options = crate::ApplicationOptions::new(crate::OptimizationLevel::None);
        options.pseudo_names = true;
        let js = crate::prepare_application(&program, options).emit_js();
        assert!(!js.contains("let  "), "no double-space patch: {js}");
        assert!(js.contains(&format!("const __light0_l{plain} =")), "{js}");
        assert!(js.contains(&format!("const __light0_l{i} =")), "{js}");
        for id in [exposed, acc, err, self_fn, me] {
            assert!(
                js.contains(&format!("let __light0_l{id} =")),
                "expected `let __light0_l{id} =` in:\n{js}"
            );
            assert!(
                !js.contains(&format!("const __light0_l{id} =")),
                "unexpected `const __light0_l{id} =` in:\n{js}"
            );
        }
    }
}

/// The runtime unit that registers the build's key in the page's registry
/// as the runtime loads (docs/value-layout.md, section 1), which every
/// `Advanced` slice keeps; below `Advanced` the whole runtime holds it.
pub(crate) const RUNTIME_KEY_UNIT: &str = "runtimeKey";

// Dev units ship with the whole runtime. The bindings tracked by hostExt
// are exported from core under their own names. This lets an interactive
// form record escapes without building the tree shaker's dependency graph.
// dev_host_ext_exports checks the invariant against the runtime manifest.
fn dev_host_ext_flag(binding: &str, protocol_operand: bool) -> u8 {
    match binding {
        "ICounted" | "ICollection" | "ISeq" | "ISeqable" | "INext" | "IMap" | "ISet"
        | "IVector" | "IReduce" | "ISequential" | "IList" | "IRecord" | "IPrintWithWriter"
        | "IComparable" | "IEquiv" | "IMeta" | "Fn"
            if !protocol_operand =>
        {
            1
        }
        "compareProtocol" | "equivProtocol" | "metaProtocol" => 1,
        "seqProtocol" | "firstProtocol" | "restProtocol" | "nextProtocol" | "reduceProtocol" => 2,
        "prWriter" => 4,
        _ => 0,
    }
}

/// What `rt.core.<name>` holds in the embedded runtime's core table.
fn core_reference(name: &str) -> CoreReference<'static> {
    RuntimeManifest::embedded()
        .core_reference(name)
        .unwrap_or_else(|| {
            panic!("core operation `{name}` is missing from the runtime's core table")
        })
}

/// Emit one JavaScript expression whose value is the last source form (or nil).
/// The result is self-contained. The default Rust application preparation pass
/// runs first; use `prepare_application` to select options or reuse preparation.
pub fn emit_js(program: &Program) -> String {
    crate::application::prepare_application(program, Default::default()).emit_js()
}

/// Emit a prepared application. At `Advanced` the output reads runtime
/// bindings directly and embeds only the units those reads reach (see
/// [`crate::runtime_slice`]); see [`Application`] for the other decisions.
/// With `mapped`, also the output's source map ([`crate::source_map`]).
#[doc(hidden)]
pub fn emit_application(
    program: &Program,
    application: Application<'_>,
    module: bool,
    mapped: bool,
) -> (String, EmittedRuntime, Option<SourceMapping>) {
    emit_js_mode(
        program,
        None,
        false,
        None,
        Some(application),
        module,
        mapped,
        None,
        false,
        &[],
    )
}

/// What application preparation decided for emission.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct Application<'a> {
    /// Retained globals, by `GlobalId`. At `Advanced` a `defprotocol` defines
    /// only the retained ones of its protocol and methods.
    pub globals: &'a [bool],
    /// Calls specialized to a fixed arity entry.
    pub calls: &'a std::collections::HashMap<ExprId, usize>,
    /// At `Advanced`: read runtime bindings directly from a runtime slice. The
    /// runtime names of the core operations the program may replace, sorted; their
    /// reads and writes go through an output-level cell, `core$<name>`.
    pub direct: Option<&'a [&'static str]>,
    /// At `Advanced`: the program's inferred types, which lower truth tests
    /// and core calls.
    pub inference: Option<&'a Inference>,
    /// At `Advanced`: protocol method calls that read the implementation from
    /// the receiver's slot (`crate::rta`), with the slot each reads.
    pub methods: Option<&'a std::collections::HashMap<ExprId, String>>,
    /// At `Advanced`: lookups of constant keys in map literals with constant
    /// keys (or locals bound to them), with the index of the entry each reads
    /// (`crate::folding::entry_lookups`).
    pub entries: Option<&'a std::collections::HashMap<ExprId, usize>>,
    pub repeated_updates: Option<&'a crate::mixed_edit_fusion::RepeatedUpdates>,
    pub keyword_assocs: Option<&'a crate::edit_analysis::KeywordAssocs>,
    /// Calls on private maps in eligible conditional chains.
    pub cond_edits: Option<&'a crate::cond_edit_fusion::EditCalls>,
    /// Whether types get their static `getBasis` method, which at `Advanced`
    /// only a program that names it can call (`crate::rta`).
    pub basis: bool,
    /// At `Advanced`: the first expression that names `EMPTY`, a static of
    /// the runtime's types (`crate::rta`), where the slice roots the unit
    /// their `.statics` effects wait for.
    pub type_static: Option<ExprId>,
    /// At `Advanced`: the flag units of the upstream members and other
    /// statics of the runtime's types that the program names (`crate::rta`),
    /// each with the first expression naming it, which the slice roots: the
    /// effects defining a member wait for its flag.
    pub member_units: &'a [(&'static str, ExprId)],
    /// At `Advanced`: the units that install the record methods whose slots
    /// the program names (`crate::rta`), each with the first expression
    /// naming one, which the slice of a program with records roots.
    pub record_methods: &'a [(&'static str, ExprId)],
    /// At `Advanced`: the units the core protocol declarations the program
    /// names need (`crate::rta`), each with the first expression naming one,
    /// which the slice roots.
    pub protocol_declarations: &'a [(&'static str, ExprId)],
    /// At `Advanced`: the units the members of light.lazy's `Loadable` the
    /// program names need (`crate::rta`), each with the first expression
    /// naming one, which the slice roots.
    pub loadable_members: &'a [(&'static str, ExprId)],
    /// At `Advanced`: the first expression after which multimethods keep their
    /// tables in their atoms (`crate::rta`), where the slice roots the unit
    /// that the runtime's `MultiFn.tables` waits for.
    pub multi_tables: Option<ExprId>,
    /// At `Advanced`: whether multimethods keep their tables as arrays, where
    /// only they implement `IMultiFn` (`crate::rta`), so that `-add-method`
    /// calls `addMethodDirect` rather than the protocol's dispatcher.
    pub lean_multi: bool,
    /// At `Advanced`: when `lower_vary_meta` lowered fixed-arity `vary-meta`
    /// sites (only when `withMeta` is not kept elsewhere), the immutable-local
    /// table shared with the gate so emission evaluates the exact same
    /// non-function target predicate.
    pub vary_meta_mutable_locals: Option<&'a [bool]>,
    /// At `Advanced`: whether reachable code keeps full `filter` or `remove`
    /// (`crate::rta`), in which case 2-arity calls invoke them directly instead
    /// of emitting a separate `filterSeq`/`removeSeq`.
    pub keeps_full_filter: bool,
    pub keeps_full_remove: bool,
    /// At `Advanced`: `ExprKind::Var` symbol literals whose symbol is hoisted
    /// into the constant table (repeated scope or shared spelling).
    pub pooled_var_symbols: Option<&'a HashSet<NamedLiteralId>>,
    /// At `Advanced`: `ExprKind::Var` expressions eligible for `constVar`.
    pub const_vars: Option<&'a HashSet<ExprId>>,
    /// At `Advanced`: calls that name the method they run, and definitions
    /// that bind each method to an entry of its own (`crate::call_shapes`).
    pub shapes: Option<&'a CallShapes>,
    /// At `Advanced`: write terse output ([`crate::terse`]) rather than the
    /// readable output of `pseudo_names`.
    pub terse: bool,
}

/// Emit one ES module for a bundler instead of a bare expression. Each package
/// registry reference (see [`crate::analyzer::PACKAGE_REGISTRY`]) becomes a
/// module-local binding of a static import: `r/createElement` is
/// `import { createElement as $react$createElement } from "react"`, and an alias
/// used as a value imports the namespace object. Only references that survive
/// application preparation are imported. Only explicit module exports are public.
pub fn emit_esm(program: &Program) -> String {
    crate::application::prepare_application(program, Default::default()).emit_esm()
}

/// Emit a function accepting the session canonical runtime as its sole argument.
/// This shares runtime brands and bypasses optional application optimization.
pub fn emit_js_unit(program: &Program) -> String {
    emit_unit_mode(program, false)
}

/// Compile-time globals use the session demand registry; all semantic lowering is shared.
#[derive(Default)]
pub(crate) struct NamespaceRegistration {
    pub source: String,
    pub chunks: Vec<(String, std::ops::Range<usize>)>,
    deferred: bool,
}

/// The application already owns the analyzed body. Retain executable source
/// and only the immutable tables that lazy namespace registration reads.
pub(crate) struct DeferredUnit {
    // A proof from this compilation's IR. Never infer it from artifact text.
    #[cfg(light_bbp)]
    pub(crate) project_function: bool,
    source: String,
    tables: crate::reader_registration::ReaderTables,
}

impl DeferredUnit {
    #[cfg(test)]
    pub(crate) fn prepare(program: &Program) -> Self {
        Self::prepare_for(program, false)
    }

    pub(crate) fn prepare_for(program: &Program, forms: bool) -> Self {
        Self {
            #[cfg(light_bbp)]
            project_function: false,
            source: emit_deferred_for(program, forms),
            tables: crate::reader_registration::ReaderTables::of(program),
        }
    }

    /// A unit prepared in an earlier compilation and installed from its
    /// namespace's artifact (`crate::artifact_install`): its JavaScript, and
    /// the declarations its registration names.
    pub(crate) fn from_parts(
        source: String,
        namespaces: crate::arena::Arena<String>,
        globals: crate::arena::Arena<crate::analyzer::GlobalBinding>,
        reader_contexts: crate::reader_registration::ReaderContexts,
    ) -> Self {
        Self {
            #[cfg(light_bbp)]
            project_function: false,
            source,
            tables: crate::reader_registration::ReaderTables {
                namespaces,
                globals,
                reader_contexts,
            },
        }
    }

    /// Only a single, fixed method creates a plain closure without installing
    /// arity properties, reading runtime state, or evaluating user code. Check
    /// the emitter's entire prelude too (no hoisted constants, host extension
    /// flags, reify symbols or helpers). A raw template could escape the body.
    #[cfg(light_bbp)]
    pub(crate) fn check_project_function(&mut self, program: &Program) {
        let mut id = program.root;
        while let ExprKind::Do(items) = &program.exprs[id.0].kind {
            let [only] = items.as_slice() else { return };
            id = *only;
        }
        let ExprKind::Fn { methods, .. } = &program.exprs[id.0].kind else {
            return;
        };
        if methods.len() != 1
            || methods[0].rest.is_some()
            || methods[0].asynchronous
            || program.macro_functions.contains(&id)
            || self.source.len() > 4096
            || !(self.source.starts_with(concat!(
                "(__lightSessionRuntime) => (() => {\n",
                "  const rt = __lightSessionRuntime;\n",
                "  return (function"
            )) || self.source.starts_with(concat!(
                "(__lightSessionRuntime) => (() => {\n",
                "  const truth = (value) => value != null && value !== false;\n",
                "  const rt = __lightSessionRuntime;\n",
                "  return (function"
            )))
        {
            return;
        }
        // Eval parses the body even though it will not run. Keep large or
        // deeply nested code on the ordinary path: an engine nesting fault
        // at speculative parse time would turn a dormant body into an error.
        // Count even delimiters in strings, a conservative upper bound.
        if self
            .source
            .bytes()
            .filter(|&b| matches!(b, b'(' | b'[' | b'{' | b'?'))
            .count()
            > 64
        {
            return;
        }
        // Visit only this initializer's tree. Its resolution snapshot can
        // also contain unrelated expressions from older definitions.
        let mut pending = vec![(id, 0)];
        let mut visited = 0;
        while let Some((node, depth)) = pending.pop() {
            let kind = &program.exprs[node.0].kind;
            visited += 1;
            if depth > 12 || visited > 96 || matches!(kind, ExprKind::JsTemplate { .. }) {
                return;
            }
            visit_children(kind, |child| pending.push((child, depth + 1)));
        }
        self.project_function = true;
    }

    /// The reader contexts its registration names.
    pub(crate) fn reader_contexts(&self) -> &crate::reader_registration::ReaderContexts {
        &self.tables.reader_contexts
    }

    /// The tables its registration reads ([`crate::reader_registration`]).
    pub(crate) fn tables(&self) -> &crate::reader_registration::ReaderTables {
        &self.tables
    }

    /// The prepared compile-time JavaScript, as [`emit_runtime_unit`]
    /// returns it.
    pub(crate) fn code(&self) -> &str {
        &self.source
    }
}

/// The compile-time JavaScript of `program`'s unit, whose namespaces the
/// engine registers first ([`crate::reader_registration::register`]).
pub(crate) fn emit_runtime_unit(program: &Program) -> String {
    let mut registration = NamespaceRegistration {
        deferred: true,
        ..Default::default()
    };
    emit_unit_parts(program, true, Some(&mut registration))
}

#[cfg(test)]
fn emit_deferred_unit(program: &Program) -> String {
    emit_deferred_for(program, false)
}

fn emit_deferred_for(program: &Program, _forms: bool) -> String {
    #[cfg(light_bbp)]
    if _forms {
        return emit_native_macro_unit(program, true, &[]);
    }
    emit_runtime_unit(program)
}

// The same unit feeds the ordinary macro path and the snapshot. Don't
// evaluate the macroReaderFunction wrapper, read rt.core or touch arity
// properties here. In particular, inherited setters can observe the latter.
#[cfg(light_bbp)]
pub(crate) fn project_macro_factory(program: &Program, unit: &str) -> Option<String> {
    const PRELUDE: &str = concat!(
        "(__lightSessionRuntime) => (() => {\n",
        "  const rt = __lightSessionRuntime;\n",
        "  return "
    );
    const PRELUDE_WITH_TRUTH: &str = concat!(
        "(__lightSessionRuntime) => (() => {\n",
        "  const truth = (value) => value != null && value !== false;\n",
        "  const rt = __lightSessionRuntime;\n",
        "  return "
    );
    let mut id = program.root;
    while let ExprKind::Do(items) = &program.exprs[id.0].kind {
        let [only] = items.as_slice() else {
            return None;
        };
        id = *only;
    }
    let ExprKind::Fn {
        name: Some(name),
        methods,
    } = &program.exprs[id.0].kind
    else {
        return None;
    };
    let [method] = methods.as_slice() else {
        return None;
    };
    if method.asynchronous
        || program.macro_functions.contains(&id)
        || unit.len() > 4096
        || !(unit.starts_with(PRELUDE) || unit.starts_with(PRELUDE_WITH_TRUTH))
        || unit
            .bytes()
            .filter(|&b| matches!(b, b'(' | b'[' | b'{' | b'?'))
            .count()
            > 64
    {
        return None;
    }
    let mut pending = vec![(id, 0)];
    let mut visited = 0;
    while let Some((node, depth)) = pending.pop() {
        let kind = &program.exprs[node.0].kind;
        visited += 1;
        if depth > 12
            || visited > 96
            || matches!(
                kind,
                ExprKind::JsTemplate { .. }
                    | ExprKind::ExtendType { .. }
                    | ExprKind::DefProtocol { .. }
                    | ExprKind::DefType { .. }
                    | ExprKind::Reify { .. }
            )
        {
            return None;
        }
        visit_children(kind, |child| pending.push((child, depth + 1)));
    }
    // Only the method and dispatcher *bodies* are opaque. Verify the
    // signatures and each intervening byte, so an added initializer stays
    // cold. Match braces with the existing emitted-output lexer, including
    // strings, comments and regexes. Never use this as proof for artifacts.
    fn after_body<'a>(text: &'a str, head: &str) -> Option<&'a str> {
        let rest = text.strip_prefix(head)?;
        let tokens = crate::js_syntax::lex_section(rest, 0..rest.len(), false).ok()?;
        if tokens.first()?.text(rest) != "{" {
            return None;
        }
        let end = crate::js_syntax::partners(rest, &tokens)[0] as usize;
        rest.get(tokens.get(end)?.end as usize..)
    }
    let f = format!("l{}", name.0);
    let params = method
        .params
        .iter()
        .chain(&method.rest)
        .map(|id| format!("l{}", id.0))
        .collect::<Vec<_>>()
        .join(", ");
    let code = unit
        .strip_prefix(PRELUDE)
        .or_else(|| unit.strip_prefix(PRELUDE_WITH_TRUTH))?;
    if method.rest.is_none() {
        let tail = after_body(code, &format!("(function {f}({params}) "))?;
        if tail != ");\n})()\n" {
            return None;
        }
        return Some(format!(
            "runtime => {{ const fn = ({unit})(runtime); return () => fn; }}"
        ));
    }
    let n = method.params.len();
    let tail = after_body(
        code,
        &format!("(() => {{\n    const m0 = (function({params}) "),
    )?;
    let args = (0..=n)
        .map(|i| format!("a{i}"))
        .collect::<Vec<_>>()
        .join(", ");
    let tail = after_body(tail, &format!(");\n    const {f} = function({args}) "))?;
    let finish = format!(
        "    {f}.cljs$core$IFn$_invoke$arity$variadic = m0;\n    {f}.cljs$lang$maxFixedArity = {n};\n    {f}.cljs$lang$applyTo = rt.fnApplyTo(m0, {n});\n    return {f};\n"
    );
    let end = "  })();\n})()\n";
    if tail.strip_prefix(";\n")?.strip_prefix(&finish)? != end {
        return None;
    }
    let inert = unit.strip_suffix(end)?.strip_suffix(&finish)?;
    Some(format!(
        "{inert}    return () => {{\n{finish}    }};\n{end}"
    ))
}

#[cfg(all(test, light_bbp))]
#[test]
fn project_macro_requires_only_closures_before_demand() {
    for text in ["(fn sample [x] x)", "(fn sample [x & xs] xs)"] {
        let program = crate::analyze(text, &crate::parse(text).unwrap()).unwrap();
        let unit = emit_runtime_unit(&program);
        assert!(project_macro_factory(&program, &unit).is_some(), "{unit}");
        let changed = if text.contains('&') {
            unit.replacen("    const l", "    observe();\n    const l", 1)
        } else {
            unit.replacen("  });\n})()", "  }), observe();\n})()", 1)
        };
        assert_ne!(changed, unit);
        assert!(project_macro_factory(&program, &changed).is_none());
    }
}

pub(crate) fn emit_macro_for(
    program: &Program,
    _engine: &dyn crate::evaluator::MacroEvaluator,
) -> String {
    #[cfg(light_bbp)]
    let forms = _engine.goose().is_some();
    #[cfg(not(light_bbp))]
    let forms = false;
    emit_deferred_for(program, forms)
}

/// Native input scalars retain occurrence identity in form operations, and
/// unwrap at truth tests and explicit JavaScript interop boundaries.
#[cfg(light_bbp)]
pub(crate) fn emit_native_macro_unit(
    program: &Program,
    deferred: bool,
    replaced: &[&'static str],
) -> String {
    let mut registration = NamespaceRegistration {
        deferred,
        ..Default::default()
    };
    emit_js_mode(
        program,
        Some(UNIT_RUNTIME),
        deferred,
        None,
        None,
        false,
        false,
        deferred.then_some(&mut registration),
        true,
        replaced,
    )
    .0
}

/// The statements registering the namespaces of `tables` that `plan`
/// names, in its order, with the range of each namespace's statement
/// ([`crate::reader_registration`]).
pub(crate) fn emit_reader_registration(
    tables: &crate::reader_registration::ReaderTables,
    plan: &[crate::reader_registration::Planned<'_>],
) -> NamespaceRegistration {
    // The statements read names and reader contexts only, which the plan
    // and the tables give.
    let program = crate::analyzer::empty_program();
    let mut emitter = Emitter::new(
        &program,
        Setup {
            demand_roots: true,
            application_roots: false,
            module: false,
            mapped: false,
            application: None,
            direct: None,
            function_names: None,
            js_exposed_locals: None,
            unit_root: None,
            shared_tables: None,
            constant_slice: None,
        },
        true,
    );
    let mut source = String::new();
    for planned in plan {
        let from = source.len();
        if let Some(statement) = planned.row.source.get() {
            source.push_str(statement);
            emitter
                .registration_chunks
                .push((planned.namespace.to_owned(), from..source.len()));
            continue;
        }
        let names = planned
            .row
            .ids
            .iter()
            .map(|id| tables.globals[id.0].name.as_str());
        let context = planned.full.then(|| {
            tables
                .reader_contexts
                .get(planned.namespace)
                .map(|context| &**context)
        });
        emitter.namespace_registration(&mut source, planned.namespace, names, context);
        // Retain only statements owned by a pending callback, and skip
        // unusually large rows. Replay the exact text even with custom eval.
        if planned.retained() && source.len() - from <= 16 * 1024 {
            let _ = planned.row.source.set(source[from..].into());
        }
    }
    NamespaceRegistration {
        source,
        chunks: emitter.registration_chunks,
        deferred: false,
    }
}

#[cfg(test)]
mod deferred_storage_tests {
    use super::*;

    #[test]
    fn compiler_root_names_keep_value_escaping() {
        let mut actual = String::from("prefix$L");
        let mut expected = actual.clone();
        for ns in ["", "a.b", "$LKEY", "👩\n\"\\"] {
            for name in ["", "/", "$LHASH$LNAMES", "x$LKEY", "\0é\u{2028}🐧"] {
                write_root_name(&mut actual, ns, name);
                expected.push_str(&quoted(&format!("{ns}/{name}")));
            }
        }
        assert_eq!(actual, expected);
    }

    #[test]
    fn demand_reads_keep_runtime_spelling_and_roots() {
        let program = crate::analyzer::empty_program();
        let mut emitter = Emitter::new(
            &program,
            Setup {
                demand_roots: true,
                application_roots: false,
                module: false,
                mapped: false,
                application: None,
                direct: None,
                function_names: None,
                js_exposed_locals: None,
                unit_root: None,
                shared_tables: None,
                constant_slice: None,
            },
            true,
        );
        let mut expected = String::new();
        for (name, used) in [
            (RuntimeName::core("inc"), NameUse::Value),
            (RuntimeName::export("get"), NameUse::Call),
            (RuntimeName::export("keyword"), NameUse::Value),
            (RuntimeName::core("List"), NameUse::Extend),
            (RuntimeName::core("inc"), NameUse::Value),
        ] {
            emitter.write_runtime_read(name, used);
            assert!(emitter.runtime.contains(name.binding, name.member));
            expected.push_str(&emitter.runtime_read(name, None, used));
            assert_eq!(emitter.output, expected);
        }
    }

    #[test]
    fn independently_emitted_reify_sites_keep_distinct_types_and_stable_factory_identity() {
        let host = crate::MacroHost::new();
        for deferred in [false, true] {
            let engine = host.new_compiler_evaluator().unwrap();
            let bootstrap = crate::compiler_bootstrap::bind(engine.clone()).unwrap();
            let session = crate::compilation_session::CompilationSession::new();
            session.attach(&bootstrap, &host).unwrap();
            let mut sites = Vec::new();
            let code = [1, 2].map(|offset| {
                let text = format!(r#"(fn [x]
                    (js* "(() => {{ if (typeof __lightUnitReify0 !== 'undefined') throw new Error('captured compiler site'); return null; }})()")
                    (reify Object (toString [_] (str (+ x {offset})))))"#);
                let program = crate::analyze(&text, &crate::parse(&text).unwrap()).unwrap();
                sites.push(
                    program
                        .exprs
                        .iter()
                        .position(|e| matches!(e.kind, ExprKind::Reify { .. }))
                        .unwrap(),
                );
                if deferred {
                    emit_deferred_unit(&program)
                } else {
                    emit_js_unit(&program)
                }
            });
            assert_eq!(
                sites[0], sites[1],
                "fixture must reuse local expression IDs"
            );
            let source = format!(
                r#"rt => {{
                const af = ({}), bf = ({});
                const a = af(rt), again = af(rt), b = bf(rt);
                const a1 = a(10), a2 = again(20), b1 = b(10), b2 = b(20);
                const actual = JSON.stringify([a1.toString(), b1.toString(), a2.toString(), b2.toString(),
                    Object.getPrototypeOf(a1) === Object.getPrototypeOf(a2),
                    Object.getPrototypeOf(b1) === Object.getPrototypeOf(b2),
                    Object.getPrototypeOf(a1) !== Object.getPrototypeOf(b1)]);
                if (actual !== '["11","12","21","22",true,true,true]') throw new Error(actual);
                return null;
            }}"#,
                code[0], code[1]
            );
            let value = engine
                .evaluate_unit(&source)
                .unwrap_or_else(|e| panic!("deferred={deferred}: {e}"));
            engine.release(value).unwrap();
            engine
                .clone()
                .install_compiler_service(
                    "__lightCompileUnit",
                    std::rc::Rc::new(move |_, id| Ok(code[id as usize].clone())),
                )
                .unwrap();
            engine
                .register_compiler_root("sites/a", Some(0), false, "site-a", None)
                .unwrap();
            engine
                .register_compiler_root("sites/b", Some(1), false, "site-b", None)
                .unwrap();
            // Native lazy demand publishes each factory across tasks. A
            // task-owned object token would pass the direct calls above but
            // fail this publication; symbols are immutable shared values.
            let value = engine
                .evaluate_unit(
                    r#"rt => {
                const a = globalThis.__lightCompilerRoots['sites/a'];
                const b = globalThis.__lightCompilerRoots['sites/b'];
                const actual = JSON.stringify([a(30).toString(), b(30).toString()]);
                if (actual !== '["31","32"]') throw new Error(actual);
                return null;
            }"#,
                )
                .unwrap();
            engine.release(value).unwrap();
        }
    }

    #[test]
    fn prepared_source_matches_direct_emission_and_freezes_reader_registration() {
        for source in [
            "nil",
            "(defn f [x] (+ x 1))",
            "(def ^{:doc \"old metadata\"} x {:answer 42})",
            "(defprotocol P (f [this])) (defrecord R [x] P (f [this] x))",
            "(let [x 42] (reify Object (toString [this] (str x))))",
            "(js* \"((x) => x + 1)(~{})\" 41)",
        ] {
            let mut program = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
            let expected_code = emit_deferred_unit(&program);
            let expected_registration = crate::reader_registration::emit_every_namespace(
                &crate::reader_registration::ReaderTables::of(&program),
            );
            let prepared = DeferredUnit::prepare(&program);
            program.namespaces.push("later.namespace".into());
            if let Some(global) = program.globals.get_mut(0) {
                global.name = "later-name".into();
            }
            let registration = crate::reader_registration::emit_every_namespace(prepared.tables());
            assert_eq!(prepared.code(), expected_code, "{source}");
            assert!(
                expected_registration
                    .source
                    .contains("registerReaderNamespace(\"cljs.user\""),
                "{}",
                expected_registration.source
            );
            assert_eq!(
                registration.source, expected_registration.source,
                "{source}"
            );
            assert_eq!(
                registration.chunks, expected_registration.chunks,
                "{source}"
            );
        }
    }

    #[test]
    fn compile_time_unit_reduces_redundant_calls_and_wrappers() {
        let source = r##"(fn [m k]
          (let [v (or (:a m) (:b m))]
            (if (or (keyword? k) (symbol? k))
              [v :ok 'sym {:tag 'js} [:a :b] #{"#" "."}]
              (let [h (fn ([x] x) ([x y] (+ x y)))]
                (h v 1)))))"##;
        let program = crate::analyze(source, &crate::parse(source).unwrap()).unwrap();
        let unit = emit_runtime_unit(&program);
        assert!(
            !unit.contains("const truth =") && !unit.contains("truth("),
            "expected inlined truth without helper closure:\n{unit}"
        );
        assert!(
            !unit.contains("(function () {"),
            "expected no value-position IIFE wrappers:\n{unit}"
        );
        assert!(
            unit.contains("case 1: return m0.apply(this, arguments);")
                && unit.contains("case 2: return m1.apply(this, arguments);"),
            "dispatcher must retain dynamic .apply member lookup on exposed arity entries:\n{unit}"
        );
        assert!(
            unit.contains("(l8).call(null, l3, 1)"),
            "local fn calls must retain dynamic .call member lookup:\n{unit}"
        );
        assert!(
            unit.contains("  const k0 = rt.keyword(")
                && !unit.contains(" = rt.symbol(")
                && !unit.contains(" = rt.vectorFromArray(")
                && !unit.contains(" = rt.mapFromArray(")
                && !unit.contains(" = rt.setFromArray("),
            "only interned keywords should be hoisted; symbols and collections stay at eval sites:\n{unit}"
        );
        assert!(
            unit.contains("(rt.core.isKeyword).call(null,")
                && unit.contains("(rt.core.add).call(null,"),
            "core operations must retain dynamic .call path for with-redefs:\n{unit}"
        );

        // Retained dynamic cases: this-as preserves .apply(this, arguments), raw js* keeps
        // IIFE and hygiene-prefixes hoisted k0/operand0, unknown parameter keeps .call(null).
        let dynamic = r#"(fn [f x]
          (let [t (fn ([a] (this-as me [me a])) ([a b] (this-as me [me a b])))
                raw (let [y (js* "arguments.length")] (+ y x))]
            [(f x) (t x) (t x 1) raw :kw]))"#;
        let dyn_program = crate::analyze(dynamic, &crate::parse(dynamic).unwrap()).unwrap();
        let dyn_unit = emit_runtime_unit(&dyn_program);
        assert!(
            dyn_unit.contains(".apply(this, arguments)")
                && dyn_unit.contains(".call(null, ")
                && dyn_unit.contains("function () {")
                && dyn_unit.contains("_k0 = "),
            "expected retained dynamic paths and raw-js hygiene:\n{dyn_unit}"
        );

        // Ordinary application emission at OptimizationLevel::None is unchanged.
        let app_js = emit_js(&program);
        assert!(
            app_js.contains("const truth = (value) =>")
                && app_js.contains("m0.apply(this, arguments)"),
            "ordinary application JS should remain unchanged:\n{app_js}"
        );
    }

    #[test]
    fn compile_time_unit_semantics_preserve_dynamic_cases_on_engine() {
        let source = r##"(def ^:dynamic *bias* 10)
        (defn add-bias [x] (+ x *bias*))
        (defn multi
          ([x] (+ x 1))
          ([x y] (+ x y))
          ([x y & more] (+ x y (count more))))
        (defn this-multi
          ([x] (this-as me [(identical? me js/globalThis) x]))
          ([x y] (this-as me [(.-tag me) x y])))
        (deftype CallableBox [v]
          IFn
          (-invoke [_ x] (+ v x)))
        (deftype LateBox [v]
          IFn
          (-invoke [_ x] [:ifn (+ v x)]))
        (extend-type LateBox
          Object
          (call [self _ x] [:late (+ (.-v self) x)]))
        (defmacro exercise [sym]
          (let [log (atom [])
                bump (fn [tag val] (swap! log conj tag) val)
                ;; Single evaluation & truthiness for 0, "", NaN, false, nil
                t0 (if (or (bump :z 0) (bump :never-z 1)) :truthy-zero :bad)
                ts (if (or (bump :s "") (bump :never-s 1)) :truthy-empty :bad)
                tn (if (or (bump :n js/NaN) (bump :never-n 1)) :truthy-nan :bad)
                tf (if (or (bump :f false) (bump :t2 true)) :second :bad)
                ta (if (and (bump :a1 nil) (bump :never-a 1)) :bad :short-nil)
                ;; Value-position let/or/do/case and closures inside loop
                closures (loop [i 0 acc []]
                           (if (< i 3)
                             (recur (inc i)
                                    (conj acc (let [captured (do (bump :loop i) i)]
                                                (fn [] captured))))
                             (mapv (fn [f] (f)) acc)))
                cv (case :b :a 1 :b 2 3)
                ;; Multi-arity, variadic, invalid arity
                ma [(multi 5) (multi 5 6) (multi 5 6 7 8)]
                bad-arity (try (multi) (catch :default e (.-message e)))
                ;; this-as preservation through .call
                host #js {:tag :ok}
                tm [(.call this-multi host 1 2)]
                ;; with-redefs on core fn (direct + inside condition) and user helper
                redef-core (with-redefs [inc (fn [x] (+ x 100))
                                         string? (fn [_] :redef)]
                             [(inc 5) (if (or (string? 1) false) :hit :miss)])
                redef-user (with-redefs [add-bias (fn [x] (* x 3))] (add-bias 4))
                ;; dynamic binding
                dyn-bound (binding [*bias* 50] (add-bias 4))
                ;; callable non-functions and installed Object/call precedence (light-cljs-565)
                apply-unknown (fn [f x] (f x))
                box (->CallableBox 20)
                late (->LateBox 30)
                callables [(apply-unknown :k {:k 9})
                           (apply-unknown {:k 8} :k)
                           (apply-unknown [7 6] 1)
                           (apply-unknown #{:m} :m)
                           (apply-unknown box 5)
                           (.call late nil 5)
                           (apply-unknown late 5)]
                ;; Recursive named fn and mutual letfn
                fact ((fn f [n] (if (<= n 1) 1 (* n (f (dec n))))) 5)
                mut (letfn [(even? [n] (if (zero? n) true (odd? (dec n))))
                            (odd? [n] (if (zero? n) false (even? (dec n))))]
                      [(even? 4) (odd? 4)])
                ;; Throw inside short-circuit / condition
                caught (try (if (and true (throw (js/Error. "boom"))) :no :no)
                            (catch :default e (.-message e)))
                ;; Constant collection literals + gensym + &form/&env
                kw-coll (let [f (fn [] [:a :b {:tag 'js} #{"#" "."}])]
                          [(= (f) (f)) (identical? (first (f)) :a)])
                gs (gensym "g")
                form-head (first &form)
                has-env (map? &env)]
            (list 'quote
                  {:truth [t0 ts tn tf ta]
                   :log @log
                   :closures closures
                   :case cv
                   :multi ma
                   :bad-arity (boolean (re-find #"Invalid arity" bad-arity))
                   :this-multi tm
                   :redef [redef-core redef-user]
                   :dyn dyn-bound
                   :callables callables
                   :fact fact
                   :mut mut
                   :caught caught
                   :kw-coll kw-coll
                   :gs (and (symbol? gs) (not= gs (gensym "g")))
                   :form (= form-head 'exercise)
                   :env has-env
                   :sym sym})))
        (def redef-target 1)
        (defn read-redef-target [] redef-target)
        (defmacro check-redef [] (read-redef-target))
        (pr-str [(exercise hello) (check-redef)])"##;
        let mut host = crate::MacroHost::new();
        let parsed = crate::parse(source).unwrap();
        let program = crate::analyze_with_macros(source, &parsed, &mut host).unwrap();
        let js = emit_js(&program);
        let engine = host.new_compiler_evaluator().unwrap();
        let value = engine.evaluate_unit(&format!("rt => ({js})")).unwrap();
        let datum = engine
            .export_data(value, crate::form_bridge::ConversionLimits::default())
            .unwrap();
        engine.release(value).unwrap();
        let crate::compiler_data::DatumKind::String(units) = datum.kind() else {
            panic!("expected string datum");
        };
        let printed = String::from_utf16_lossy(units);

        // Redefinition across separate compilation builds on the same host/engine realm:
        let redef_source = "(def redef-target 2)
        (defn read-redef-target [] redef-target)
        (defmacro check-redef [] (read-redef-target))
        (pr-str (check-redef))";
        let redef_parsed = crate::parse(redef_source).unwrap();
        let redef_program =
            crate::analyze_with_macros(redef_source, &redef_parsed, &mut host).unwrap();
        let redef_js = emit_js(&redef_program);
        let redef_val = engine
            .evaluate_unit(&format!("rt => ({redef_js})"))
            .unwrap();
        let redef_datum = engine
            .export_data(redef_val, crate::form_bridge::ConversionLimits::default())
            .unwrap();
        engine.release(redef_val).unwrap();
        let crate::compiler_data::DatumKind::String(redef_units) = redef_datum.kind() else {
            panic!("expected string datum");
        };
        assert_eq!(String::from_utf16_lossy(redef_units), "2");
        let expected = concat!(
            "{:truth [:truthy-zero :truthy-empty :truthy-nan :second :short-nil], ",
            ":log [:z :s :n :f :t2 :a1 :loop :loop :loop], ",
            ":closures [0 1 2], ",
            ":case 2, ",
            ":multi [6 11 13], ",
            ":bad-arity true, ",
            ":this-multi [[:ok 1 2]], ",
            ":redef [[105 :hit] 12], ",
            ":dyn 54, ",
            ":callables [9 8 6 :m 25 [:late 35] [:late 35]], ",
            ":fact 120, ",
            ":mut [true false], ",
            ":caught \"boom\", ",
            ":kw-coll [true true], ",
            ":gs true, ",
            ":form true, ",
            ":env true, ",
            ":sym hello}"
        );
        // Note: redef-core tests `with-redefs [inc ...]` on a call to `(+ x 1)` inside multi
        // vs direct `(inc 5)` below — verify core `inc` is redefined when called directly!
        assert!(
            printed.contains(":truth [:truthy-zero :truthy-empty :truthy-nan :second :short-nil]")
                && printed.contains(":log [:z :s :n :f :t2 :a1 :loop :loop :loop]")
                && printed.contains(":closures [0 1 2]")
                && printed.contains(":case 2")
                && printed.contains(":multi [6 11 13]")
                && printed.contains(":bad-arity true")
                && printed.contains(":this-multi [[:ok 1 2]]")
                && printed.contains(":redef [[105 :hit] 12]")
                && printed.contains(":dyn 54")
                && printed.contains(":callables [9 8 6 :m 25 [:late 35] [:late 35]]")
                && printed.contains(":fact 120")
                && printed.contains(":mut [true false]")
                && printed.contains(":caught \"boom\"")
                && printed.contains(":kw-coll [true true]")
                && printed.contains(":gs true")
                && printed.contains(":form true")
                && printed.contains(":env true")
                && printed.contains(":sym hello")
                && printed.ends_with(" 1]"),
            "unexpected macro result:\n{printed}\nexpected pieces from:\n{expected}"
        );
    }

    fn eval_macro_pr_str(source: &str) -> String {
        let mut host = crate::MacroHost::new();
        let parsed = crate::parse(source).unwrap();
        let program = crate::analyze_with_macros(source, &parsed, &mut host).unwrap();
        let js = emit_js(&program);
        let engine = host.new_compiler_evaluator().unwrap();
        let value = engine.evaluate_unit(&format!("rt => ({js})")).unwrap();
        let datum = engine
            .export_data(value, crate::form_bridge::ConversionLimits::default())
            .unwrap();
        engine.release(value).unwrap();
        let crate::compiler_data::DatumKind::String(units) = datum.kind() else {
            panic!("expected string datum");
        };
        String::from_utf16_lossy(units)
    }

    #[test]
    fn compile_time_unit_preserves_mutable_invocation_members() {
        let source = r##"
        (defn mutate-call! [h]
          (set! (.-call h) (fn [_ x] (+ x 30))))
        (defmacro exercise []
          (let [direct (let [f (fn [x] 1)]
                         (set! (.-call f) (fn [_ x] 2))
                         (f 0))
                aliased (let [f (fn [x] 1)
                              g f]
                          (set! (.-call g) (fn [_ x] 20))
                          (f 0))
                escaped (let [f (fn [x] 1)]
                          (mutate-call! f)
                          (f 5))
                arity-apply (let [f (fn ([x] 1) ([x y] 2))]
                              (set! (.-apply (.-cljs$core$IFn$_invoke$arity$1 f))
                                    (fn [_ _] 99))
                              (f 0))
                arity-apply-this (let [f (fn ([x] (this-as me [(identical? me js/globalThis) x]))
                                             ([x y] (this-as me [(identical? me js/globalThis) x y])))]
                                   (set! (.-apply (.-cljs$core$IFn$_invoke$arity$1 f))
                                         (fn [_ _] 88))
                                   (f 0))]
            (list 'quote [direct aliased escaped arity-apply arity-apply-this])))
        (pr-str (exercise))
        "##;
        assert_eq!(eval_macro_pr_str(source), "[2 20 35 99 88]");
    }

    #[test]
    fn compile_time_unit_keyword_case_preserves_core_redefs() {
        let emitted_source = "(fn [x] (let [v (case x :a 1 :b 2 3)] v))";
        let program =
            crate::analyze(emitted_source, &crate::parse(emitted_source).unwrap()).unwrap();
        let unit = emit_runtime_unit(&program);
        assert!(
            !unit.contains("(function () {")
                && !unit.contains("keywordFqn")
                && unit.contains("rt.core.isKeyword(")
                && unit.contains("rt.core.str("),
            "keyword case_value in compile-time units must keep both core lookups without an IIFE:\n{unit}"
        );

        let source = r##"
        (defmacro exercise []
          (let [redef-kw (with-redefs [keyword? (fn [_] false)]
                           (let [v (case :a :a 1 2)] v))
                redef-str (with-redefs [str (fn [_] ":b")]
                            (let [v (case :a :a 1 :b 2 3)] v))
                normal (let [v (case :b :a 1 :b 2 3)] v)]
            (list 'quote [redef-kw redef-str normal])))
        (pr-str (exercise))
        "##;
        assert_eq!(eval_macro_pr_str(source), "[2 2 2]");
    }

    #[test]
    fn compile_time_unit_preserves_protocol_timing_and_literal_identity() {
        let proto_source = r##"
        (defmacro exercise []
          (let [c (do (specify! :b IEquiv (-equiv [_ _] true))
                      (count {:a 1 :b 2}))]
            c))
        (pr-str (exercise))
        "##;
        assert_eq!(eval_macro_pr_str(proto_source), "1");

        let identity_source = r##"
        (defmacro exercise []
          (let [mk-sym (fn [] 'sym)
                mk-vec (fn [] [:a :b])
                mk-list (fn [] '(:a :b))
                mk-map (fn [] {:a 1})
                mk-set (fn [] #{:a :b})
                mk-kw (fn [] :a)
                sym-id (identical? (mk-sym) (mk-sym))
                _ (set! (.-tag (mk-sym)) 1)
                sym-mut (.-tag (mk-sym))
                sym-spec (let [a 'other]
                           (specify! a IEquiv (-equiv [_ _] false))
                           (= 'other 'other))
                vec-id (identical? (mk-vec) (mk-vec))
                _ (set! (.-tag (mk-vec)) 1)
                vec-mut (.-tag (mk-vec))
                list-id (identical? (mk-list) (mk-list))
                map-id (identical? (mk-map) (mk-map))
                set-id (identical? (mk-set) (mk-set))
                kw-id (identical? (mk-kw) (mk-kw))]
            (list 'quote
                  [sym-id (nil? sym-mut) sym-spec
                   vec-id (nil? vec-mut)
                   list-id map-id set-id kw-id])))
        (pr-str (exercise))
        "##;
        assert_eq!(
            eval_macro_pr_str(identity_source),
            "[false true true false true false false false true]"
        );
    }

    #[test]
    fn compile_time_unit_short_circuit_preserves_clojure_truth_for_hinted_operands() {
        let source = r##"
        (defmacro exercise []
          (let [x 0
                a (if (let [t ^boolean x] (if t t false)) 1 2)
                b (if (let [t true] (if t ^boolean x t)) 1 2)
                c (if (and ^boolean x true) 1 2)
                d (if (or false ^boolean x) 1 2)
                nested (if (and ^boolean (or ^boolean x false) true) 1 2)
                direct (if ^boolean x 1 2)]
            (list 'quote [a b c d nested direct])))
        (pr-str (exercise))
        "##;
        assert_eq!(eval_macro_pr_str(source), "[1 1 1 1 1 2]");
    }

    #[test]
    fn compile_time_unit_short_circuit_preserves_reify_captures() {
        let emitted_source = r#"(fn []
          (if (let [t true] (if t (reify Object (toString [_] "x")) t)) 1 2))"#;
        let program =
            crate::analyze(emitted_source, &crate::parse(emitted_source).unwrap()).unwrap();
        let unit = emit_runtime_unit(&program);
        assert!(
            unit.contains("let l0;") || unit.contains("let l0 ="),
            "short_circuit_condition must not drop a temporary captured by reify:\n{unit}"
        );

        let source = r##"
        (defmacro exercise []
          (let [a (if (let [t true] (if t (reify Object (toString [_] "x")) t)) 1 2)
                b (if (let [t false] (if t t (reify Object (toString [_] "x")))) 1 2)
                c (if (let [t true]
                        (if t
                          (let [f (fn [] (reify Object (toString [_] "x")))] (f))
                          t))
                    1 2)
                d (if (let [t false] (if t (reify Object (toString [_] "x")) t)) 1 2)
                e (if (let [t true]
                        (if t
                          (let [t "shadowed"] (reify Object (toString [_] t)))
                          t))
                    1 2)]
            (list 'quote [a b c d e])))
        (pr-str (exercise))
        "##;
        assert_eq!(eval_macro_pr_str(source), "[1 1 1 2 1]");
    }
}

// This generated binding participates in the same raw-JavaScript hygiene as
// locals and helpers. It never needs a scan through unrelated prior literals.
const UNIT_RUNTIME: &str = "__lightSessionRuntime";

#[doc(hidden)]
pub fn emit_unit_mode(program: &Program, demand_roots: bool) -> String {
    emit_unit_parts(program, demand_roots, None)
}

fn emit_unit_parts(
    program: &Program,
    demand_roots: bool,
    registration: Option<&mut NamespaceRegistration>,
) -> String {
    emit_js_mode(
        program,
        Some(UNIT_RUNTIME),
        demand_roots,
        None,
        None,
        false,
        false,
        registration,
        false,
        &[],
    )
    .0
}

/// An interactive unit: a function of the runtime,
/// `(__lightInteractiveRuntime) => ...`, whose definitions live in the
/// application registry, `globalThis.__lightApplicationRoots$LKEY["ns/name"]`
/// ([`APPLICATION_ROOTS`]), which every unit of a session or a dev build
/// reads and writes.
#[derive(Clone, Copy)]
struct Interactive<'a> {
    /// Only embedded evaluators have the private collection helpers.
    compiler_collections: bool,
    /// A dev build unit: this namespace entry of the program, emitted
    /// instead of the program's root.
    entry: Option<ExprId>,
    /// The namespaces the unit registers with the runtime before its first
    /// form, in the program's order; `None` for every namespace of the
    /// program, as the first unit of a dev build does, since single-file
    /// output registers them all before its first form runs. Another unit of
    /// a dev build registers its own namespace, and a session's unit those
    /// whose registration changed since its last unit
    /// (`crate::dev_session`).
    registered: Option<&'a [&'a str]>,
    /// Of the namespaces `registered` names, those whose reader context the
    /// runtime has as registered before, each with the position in
    /// `namespace_globals` of its first definition the runtime does not
    /// have: the unit registers only those after it, so that the unit of a
    /// session's `def` does not grow with the definitions before it.
    added: &'a [(&'a str, usize)],
    /// The text before and after the unit function, such as the `define`
    /// call of a dev build unit.
    around: [&'a str; 2],
    /// For a session's form, the first of its own expressions: the ones
    /// before are those the session retains ([`FunctionNames`]).
    first_expr: usize,
    /// For a session's form, the program's globals of each namespace in ID
    /// order, which the registration lists without visiting every global.
    namespace_globals: Option<&'a NamespaceGlobals>,
    /// For a session's form, the program's namespaces by name, with their
    /// positions, through which the registration finds the registered ones.
    namespace_positions: Option<&'a HashMap<String, usize>>,
    /// For a dev build unit, the source map names of the whole program's
    /// functions, found once for every unit of the build
    /// ([`NamespaceUnits`]) instead of by each.
    function_names: Option<&'a FunctionNames<'a>>,
    /// For a dev build unit, the locals exposed to raw `js*` templates across
    /// the program, scanned once in [`NamespaceUnits`] instead of per unit.
    js_exposed_locals: Option<&'a [bool]>,
}

/// The globals of each namespace of a program, in ID order.
#[doc(hidden)]
pub type NamespaceGlobals = HashMap<String, crate::arena::Arena<GlobalId>>;

/// The position of `namespace`'s first added definition in `added`
/// ([`Interactive::added`]): a unit registers a few namespaces.
fn added_from(added: &[(&str, usize)], namespace: &str) -> Option<usize> {
    added
        .iter()
        .find(|(name, _)| *name == namespace)
        .map(|(_, from)| *from)
}

/// `application` carries the decisions of application preparation, including
/// whether to read a runtime slice directly (`Advanced`). The returned runtime
/// report lists every runtime name the output reads. With `mapped` the output
/// also has a source map. With `interactive` the output is an interactive
/// unit ([`Interactive`]) instead of an expression defining its own globals.
// Application and compiler unit emission share these explicit mode arguments.
#[allow(clippy::too_many_arguments)]
fn emit_js_mode(
    program: &Program,
    shared: Option<&str>,
    demand_roots: bool,
    interactive: Option<Interactive<'_>>,
    application: Option<Application<'_>>,
    module: bool,
    mapped: bool,
    detached_registration: Option<&mut NamespaceRegistration>,
    native_forms: bool,
    native_replacements: &[&'static str],
) -> (String, EmittedRuntime, Option<SourceMapping>) {
    let application_roots = interactive.is_some();
    let entry = interactive.and_then(|interactive| interactive.entry);
    let root = entry.unwrap_or(program.root);
    let registered = interactive.and_then(|interactive| interactive.registered);
    let added = interactive.map_or(&[][..], |interactive| interactive.added);
    let namespace_globals = interactive.and_then(|interactive| interactive.namespace_globals);
    let namespace_positions = interactive.and_then(|interactive| interactive.namespace_positions);
    let direct = application
        .and_then(|application| application.direct)
        .filter(|_| shared.is_none());
    let shapes = application
        .and_then(|application| application.shapes)
        .filter(|_| direct.is_some());
    let terse = direct.is_some() && application.is_some_and(|application| application.terse);
    let shared_names = interactive.and_then(|interactive| interactive.function_names);
    let own_names = (mapped && shared_names.is_none()).then(|| {
        FunctionNames::new(
            program,
            interactive.map_or(0, |interactive| interactive.first_expr),
        )
    });
    let function_names = if mapped {
        shared_names.or(own_names.as_ref())
    } else {
        None
    };
    let shared_exposed = interactive.and_then(|interactive| interactive.js_exposed_locals);
    let unit_root = shared.map(|_| root);
    // The prelude, the `let g<n>;` declarations and the program body.
    let body = |register_namespaces: bool| {
        #[cfg(test)]
        BODY_EMISSIONS.with(|count| count.set(count.get() + 1));
        let mut emitter = Emitter::new(
            program,
            Setup {
                demand_roots,
                application_roots,
                module,
                mapped,
                application,
                direct,
                function_names,
                js_exposed_locals: shared_exposed,
                unit_root,
                shared_tables: None,
                constant_slice: None,
            },
            register_namespaces,
        );
        emitter.native_forms = native_forms;
        if demand_roots && !native_forms {
            emitter.dev_keywords = Some(DevKeywordPool::default());
        }
        emitter.compiler_collections = interactive.is_some_and(|i| i.compiler_collections);
        emitter.unit_reify_sites = (shared == Some(UNIT_RUNTIME)).then(HashMap::new);
        if native_forms {
            emitter.index_native_unit(root);
            emitter
                .native_replaced_core
                .extend(native_replacements.iter().copied());
        }
        // A deferred definition's program contains its initializer alone,
        // usually wrapped in a Do; no Def node reaches the emitter there.
        emitter.native_multimethod_function = native_forms && emitter.function_value(root);
        emitter.output.push_str(PRELUDE_OPEN);
        if native_forms {
            // Truth tests are the engine's `__rt.cljTruth` ([`Emitter::truth_open`]):
            // no local `truth` closes over the task's runtime object.
        } else {
            emitter.output.push_str(PRELUDE_TRUTH);
        }
        let mut prelude_end = emitter.output.len();
        // At `Advanced` a single file's top-level definitions declare their
        // globals where they define them (light-cljs-1051), and the
        // declarations up front, written once the body is, list the rest.
        if direct.is_some() && shared.is_none() && !application_roots && !demand_roots {
            emitter.declared_in_place = Some(HashSet::new());
            emitter.top_statement = true;
        }
        emitter.operand_scope(false, |emitter| emitter.emit(root, ExprContext::Return));
        emitter.top_statement = false;
        let mut declarations = String::new();
        let mut declare = |name: String| {
            if !emitter
                .declared_in_place
                .as_ref()
                .is_some_and(|declared| declared.contains(&name))
            {
                writeln!(declarations, "  let {name};").unwrap();
            }
        };
        for global in 0..program.globals.len() {
            if application_roots || demand_roots {
                break;
            }
            if application.is_some_and(|application| !application.globals[global]) {
                continue;
            }
            // A function defined with method entries binds those, and the
            // global only for its dispatcher.
            if let Some(FunctionShape::Entries {
                function,
                dispatcher,
                ..
            }) = shapes.map(|shapes| shapes.function(GlobalId(global)))
            {
                if dispatcher {
                    declare(format!("g{global}"));
                }
                let ExprKind::Fn { methods, .. } = &program.exprs[function.0].kind else {
                    unreachable!("method entries of a fn")
                };
                let shapes = shapes.expect("entries come from call shapes");
                for index in 0..methods.len() {
                    if shapes.entry_used(GlobalId(global), index) {
                        declare(format!("g{global}_{index}"));
                    }
                }
                continue;
            }
            declare(format!("g{global}"));
        }
        emitter.insert(InsertPoint::at(prelude_end), &declarations);
        emitter.record_application_roots(application);
        // `Advanced` and compile-time output that tests no value with `truth`
        // does not declare it.
        if (emitter.inference.is_some() || (demand_roots && !native_forms)) && !emitter.truth_used {
            let start = PRELUDE_OPEN.len();
            emitter
                .output
                .replace_range(start..start + PRELUDE_TRUTH.len(), "");
            prelude_end -= PRELUDE_TRUTH.len();
            for range in &mut emitter.raw_segments {
                range.start -= PRELUDE_TRUTH.len();
                range.end -= PRELUDE_TRUTH.len();
            }
            for site in &mut emitter.record_kit_sites {
                site.range.start -= PRELUDE_TRUTH.len();
                site.range.end -= PRELUDE_TRUTH.len();
            }
            if let Some(marks) = &mut emitter.marks {
                marks.shift(start, -(PRELUDE_TRUTH.len() as isize));
            }
        }
        (emitter, prelude_end)
    };
    // Advanced output registers its namespaces only when the program reaches
    // reflection, which the roots of its body decide
    // (`RuntimeRoots::reach_reflection`): the body is emitted without the
    // registration, and again with it when those roots reach reflection.
    let slice = direct.is_some();
    let (emitter, prelude_end) = body(!slice);
    let (mut emitter, prelude_end) = if slice && emitter.runtime.reach_reflection() {
        body(true)
    } else {
        (emitter, prelude_end)
    };
    // A record type has its own `-equiv`, `-hash`, `-lookup` and `-assoc`,
    // which read its fields directly, where the slice installs the shared ones
    // (`Emitter::splice_record_kits`): splice them at the recorded `defineType`
    // call sites in one forward pass rather than re-emitting the body. A type's
    // constructor brands nothing: its prototype's keyed kind tells its
    // instances (light-cljs-1037), so no body is emitted again for brands.
    if slice
        && (!emitter.record_kit_sites.is_empty() || !emitter.constant_record_kit_sites.is_empty())
    {
        let record_kits = emitter.runtime.record_kits();
        if record_kits.any() {
            emitter.splice_record_kits(record_kits);
        }
    }
    if let Some(temporary) = emitter.native_invoke_temporary {
        let declaration = format!("  const temporary{temporary}_0 = {NATIVE_PREPARE_INVOKE};\n");
        emitter.insert(InsertPoint::at(prelude_end), &declaration);
    }
    if let Some(temporary) = emitter.native_call_member_temporary {
        let declaration = format!("  const temporary{temporary}_0 = {NATIVE_CALL_MEMBER};\n");
        emitter.insert(InsertPoint::at(prelude_end), &declaration);
    }
    #[cfg(debug_assertions)]
    check_runtime_reads(
        &emitter.output,
        &emitter.raw_segments,
        &emitter.runtime,
        &emitter.core_cells,
    );
    emitter.output.push_str("})()\n");
    if emitter.needs_host || emitter.needs_package {
        let host = helpers(emitter.needs_host, emitter.needs_package);
        let host = host.as_str();
        for range in &mut emitter.raw_segments {
            if range.start >= prelude_end {
                range.start += host.len();
                range.end += host.len();
            }
        }
        if let Some(marks) = &mut emitter.marks {
            marks.shift(prelude_end, host.len() as isize);
        }
        emitter.output.insert_str(prelude_end, host);
    }
    // Advanced application output embeds the units its runtime reads reach;
    // everything else keeps the whole runtime under the expression-kind test.
    let embed = if slice {
        !emitter.runtime.is_empty()
    } else {
        demand_roots
            || application_roots
            || !program.namespace_entries.is_empty()
            || emitter.needs_runtime
    };
    debug_assert!(
        embed || emitter.runtime.is_empty(),
        "emitted code reads the runtime without embedding it"
    );
    let mut embedding = RuntimeEmbedding::None;
    let mut runtime_bytes = 0;
    // The embedded runtime factory's range in the output.
    let mut runtime_segment = None;
    // The runtime's statement, which declares no compiler name.
    let mut runtime_statement = 0..0;
    let mut unit_bytes = None;
    // A terse ES module's slice, which may be written around the program's
    // function instead of as a factory (`crate::terse::terse_program_nested`):
    // its units by unit index and the bindings the factory returns.
    let mut around: Option<(Vec<bool>, Vec<&'static str>)> = None;
    if embed {
        if slice {
            // A runtime registers its key as it loads (`runtimeKey`).
            emitter.keep_runtime(RUNTIME_KEY_UNIT);
        }
        // At `Advanced` a namespace lists only the definitions the output keeps.
        let retained = |global: usize| {
            !slice || application.is_none_or(|application| application.globals[global])
        };
        let registration = if detached_registration.as_ref().is_some_and(|r| r.deferred) {
            String::new()
        } else {
            emitter.registration(
                registered,
                added,
                shared.is_none(),
                retained,
                namespace_globals.zip(namespace_positions),
            )
        };
        // Marks of the runtime text, by offset in `runtime`.
        let mut runtime_marks = Marks::default();
        let mut runtime = if let Some(parameter) = shared {
            format!("  const rt = {parameter};\n")
        } else if slice {
            // `const [rt$add, rt$symbol] = (() => { ...; return [add, symbol]; })();`
            embedding = RuntimeEmbedding::Slice;
            let (factory, bindings, bytes) =
                crate::runtime_slice::sliced_runtime(&emitter.runtime, terse);
            if terse && module {
                let kept = crate::runtime_slice::sliced_units(&emitter.runtime);
                around = Some((kept, bindings.clone()));
            }
            // Counted as the output writer writes them, keyed.
            unit_bytes = bytes.map(crate::runtime_slice::written_unit_bytes);
            runtime_bytes = crate::runtime_key::written_len(factory.trim());
            let pattern = bindings
                .iter()
                .map(|binding| format!("rt${binding}"))
                .collect::<Vec<_>>()
                .join(", ");
            let statement = format!("  const [{pattern}] = {};\n", factory.trim());
            if mapped {
                // Where the untrimmed factory would start.
                let at = statement.len() - 2 - factory.trim_end().len();
                if let Some(bytes) = &unit_bytes {
                    let kept = bytes.iter().map(|&bytes| bytes > 0).collect::<Vec<_>>();
                    let (text, marks) = crate::terse::terse_slice_marks(&kept, &bindings);
                    debug_assert_eq!(text, factory, "the terse slice is written again");
                    for (offset, source, name) in marks {
                        let origin = (crate::source_map::RUNTIME, source);
                        match name {
                            Some(name) => runtime_marks.named(at + offset, Some(origin), name),
                            None => runtime_marks.position(at + offset, origin.0, origin.1),
                        }
                    }
                } else {
                    runtime_marks.readable_slice(&factory, at);
                }
            }
            statement
        } else {
            embedding = RuntimeEmbedding::Whole;
            let whole = crate::runtime_manifest::RUNTIME.trim();
            // An application's output is keyed (`crate::runtime_key`).
            runtime_bytes = if application.is_some() {
                crate::runtime_key::written_len(whole)
            } else {
                whole.len()
            };
            let statement = format!(
                "  const rt = {};\n",
                crate::runtime_manifest::RUNTIME.trim()
            );
            if mapped {
                runtime_marks.whole_runtime("  const rt = ".len());
            }
            statement
        };
        let source_length = runtime.len();
        // Where the factory expression starts, after the readable runtime's
        // leading comment.
        let factory = runtime
            .find("(() =>")
            .or_else(|| runtime.find("(()=>"))
            .unwrap_or_default();
        // The cells of the core operations the program may replace start as the
        // operations: `let core$inc = rt$inc;`.
        for (name, initial) in &emitter.core_cells {
            writeln!(runtime, "  let core${name} = {initial};").unwrap();
        }
        for name in &emitter.native_core_bindings {
            writeln!(
                runtime,
                "  const {{value: nativeCore${name}, get: nativeCoreGetter${name}}} = rt.nativeCoreBinding(\"{name}\");"
            )
            .unwrap();
        }
        // The constant table follows the runtime it reads.
        let constants_at = runtime.len();
        if let Some(constants) = &emitter.constants {
            #[cfg(debug_assertions)]
            check_runtime_reads(
                &constants.declarations,
                &[],
                &emitter.runtime,
                &emitter.core_cells,
            );
            runtime.push_str(&constants.declarations);
        }
        if let Some(pool) = &emitter.dev_keywords {
            runtime.push_str(&pool.declarations);
        }
        let registration_at = runtime.len();
        if let Some(detached) = detached_registration {
            detached.source = registration;
            detached.chunks = std::mem::take(&mut emitter.registration_chunks);
        } else {
            runtime.push_str(&registration);
        }
        let host_ext_flags =
            emitter.dev_host_ext_flags | if emitter.core_method_write { 1 } else { 0 };
        if host_ext_flags != 0 {
            writeln!(runtime, "  rt.markHostExt?.({host_ext_flags});").unwrap();
        }
        for range in &mut emitter.raw_segments {
            if range.start >= prelude_end {
                range.start += runtime.len();
                range.end += runtime.len();
            }
        }
        if shared.is_none() {
            let segment = prelude_end + factory..prelude_end + source_length - 2;
            runtime_segment = Some(segment.clone());
            emitter.raw_segments.push(segment);
        }
        runtime_statement = prelude_end..prelude_end + source_length;
        if let Some(marks) = &mut emitter.marks {
            marks.shift(prelude_end, runtime.len() as isize);
            marks.absorb(runtime_marks, prelude_end);
            marks.place(&emitter.constant_marks, prelude_end + constants_at);
            // The core cells, the namespace registration, the host helpers
            // and the `let` declarations of definitions are the compiler's.
            for at in [source_length, registration_at, runtime.len()] {
                marks.unmapped(prelude_end + at);
            }
        }
        emitter.output.insert_str(prelude_end, &runtime);
    } else if let Some(constants) = emitter
        .constants
        .as_ref()
        .filter(|constants| !constants.declarations.is_empty())
    {
        // Without a runtime the table holds only hoisted methods
        // (light-cljs-228), which read none.
        let declarations = &constants.declarations;
        for range in &mut emitter.raw_segments {
            if range.start >= prelude_end {
                range.start += declarations.len();
                range.end += declarations.len();
            }
        }
        if let Some(marks) = &mut emitter.marks {
            marks.shift(prelude_end, declarations.len() as isize);
            marks.place(&emitter.constant_marks, prelude_end);
            marks.unmapped(prelude_end + declarations.len());
        }
        emitter.output.insert_str(prelude_end, declarations);
    }

    // Raw JavaScript is an escape hatch, but its user-authored identifiers must
    // not accidentally capture compiler locals or be captured by our helpers.
    // Terse output renames every compiler name anyway, to short names that no
    // raw text spells.
    let raw_js = emitter.has_raw_js;
    // Each compiler name of a local or definition names its token.
    if let Some(marks) = &mut emitter.marks {
        let mut skipped = emitter.raw_segments.clone();
        skipped.push(runtime_statement.clone());
        for (range, word) in crate::terse::scanned_names(&emitter.output, &skipped) {
            if let Some(name) = original_name(program, word) {
                marks.named(range.start, None, name);
            }
        }
    }
    // Include the shared-runtime parameter in raw-text hygiene. Only emitted
    // syntax can capture it; unrelated literals in prior snapshots cannot.
    // Unit emission never requests source maps or application minification.
    if shared == Some(UNIT_RUNTIME) {
        debug_assert!(!mapped && !terse);
        // A native unit's struct types exist once for every task that runs
        // its factory, which captures them (light-cljs-478).
        let mut open = String::new();
        let reify_sites = emitter.unit_reify_sites.as_ref().map_or(0, HashMap::len);
        if !emitter.native_types.is_empty() || reify_sites != 0 {
            open.push_str("(() => { ");
            for (index, ty) in emitter.native_types.iter().enumerate() {
                write!(open, "const __lightUnitType{index} = {ty}; ").unwrap();
            }
            // A local expression number is not a type identity across
            // independently emitted units. Keep opaque site tokens in the
            // factory's closure, shared by all calls of that factory. With
            // native forms each is a struct type of its own, which, unlike a
            // symbol the factory made, a definition or helper that captures
            // it can publish on the Goose compiler path (light-cljs-920).
            for index in 0..reify_sites {
                if emitter.native_forms {
                    write!(
                        open,
                        "const __lightUnitReify{index} = __rt.structType(\"reify\", __rt.formVector(), false, null); "
                    )
                    .unwrap();
                } else {
                    write!(open, "const __lightUnitReify{index} = Symbol(); ").unwrap();
                }
            }
            open.push_str("return ");
            emitter.output.push_str("; })()");
        }
        write!(open, "({UNIT_RUNTIME}) => ").unwrap();
        for range in &mut emitter.raw_segments {
            range.start += open.len();
            range.end += open.len();
        }
        emitter.output.insert_str(0, &open);
    }
    // A terse ES module, strict code throughout, writes its slice's units in
    // a function around the program's own rather than a factory whose
    // bindings the program destructures (light-cljs-1062), unless the
    // program could read a name they declare.
    let nested = around
        .zip(runtime_segment.clone())
        .and_then(|((kept, bindings), factory)| {
            crate::terse::terse_program_nested(
                &emitter.output,
                &emitter.raw_segments,
                runtime_statement.clone(),
                factory,
                &kept,
                &bindings,
                emitter.marks.as_mut(),
            )
        });
    let output = if let Some((output, bytes)) = nested {
        // Counted as the output writer writes them, keyed.
        let bytes = crate::runtime_slice::written_unit_bytes(bytes);
        runtime_bytes = bytes.iter().sum();
        unit_bytes = Some(bytes);
        output
    } else if terse {
        crate::terse::terse_program(
            &emitter.output,
            &emitter.raw_segments,
            runtime_segment,
            emitter.marks.as_mut(),
        )
    } else if raw_js {
        hygienic_js(emitter.output, emitter.raw_segments, emitter.marks.as_mut())
    } else {
        emitter.output
    };
    let output = match emitter.imports {
        Some(imports) => {
            let module = module_source(program, &imports, &output);
            if let Some(marks) = &mut emitter.marks {
                // `import ...; export default <output>;`
                marks.shift(0, (module.len() - output.trim_end().len() - 2) as isize);
            }
            module
        }
        None => output,
    };
    let output = match interactive {
        Some(Interactive {
            around: [before, after],
            ..
        }) => {
            let open = format!("{before}{INTERACTIVE_OPEN}");
            if let Some(marks) = &mut emitter.marks {
                marks.shift(0, open.len() as isize);
            }
            format!("{open}{output}; }}{after}")
        }
        None => output,
    };
    let mapping = emitter.marks.map(|marks| marks.finish(&output));
    let constants = emitter
        .constants
        .map_or_else(ConstantPool::default, |table| ConstantPool {
            entries: table.lazy.len(),
            composites: table.composites,
            functions: table.functions,
            lazy: table.lazy.iter().filter(|lazy| **lazy).count(),
            bytes: table.declarations.len(),
        });
    let runtime = EmittedRuntime {
        roots: emitter.runtime,
        embedding,
        bytes: runtime_bytes,
        unit_bytes,
        constants,
    };
    (output, runtime, mapping)
}

/// The declarations of the output's helpers: `host`, which reads a host
/// global, and `pkg`, which reads a package from the registry.
fn helpers(host: bool, package: bool) -> String {
    let mut helpers = String::new();
    if host {
        helpers.push_str("  const host = (name) => { if (!(name in globalThis)) throw new ReferenceError(name + \" is not defined\"); return globalThis[name]; };\n");
    }
    if package {
        writeln!(helpers, "  const pkg = (name) => {{ const registry = globalThis.{PACKAGE_REGISTRY}; if (registry == null || !(name in Object(registry))) throw new ReferenceError(\"JavaScript package \\\"\" + name + \"\\\" is not provided by globalThis.{PACKAGE_REGISTRY}\"); return registry[name]; }};").unwrap();
    }
    helpers
}

/// The names that source maps give the functions of `program`, by `fn`
/// expression (`ExprId`): its own name, else the definition or local it
/// initializes (through `do` and metadata). Those of the expressions from
/// `from` on are found when the names are made; those of the ones before,
/// which an interactive form's program retains from earlier forms and its
/// unit seldom emits, only when one is asked for, so that a unit's cost does
/// not grow with what the session retains.
///
/// The names it keeps are [`FunctionName`]s rather than text, so that it has
/// no interior-mutable borrow of the program and a dev build's units can
/// share one ([`NamespaceUnits`]).
struct FunctionNames<'a> {
    program: &'a Program,
    from: usize,
    /// By ID from `from`.
    names: Vec<Option<FunctionName>>,
    /// What the expressions from `from` on name before it, in order, and
    /// whether each replaces a name found earlier.
    earlier: Vec<(usize, FunctionName, bool)>,
    before: std::sync::OnceLock<Vec<Option<FunctionName>>>,
}

/// The local or definition whose name a function takes in a source map.
#[derive(Clone, Copy)]
enum FunctionName {
    Local(usize),
    Global(usize),
}

impl<'a> FunctionNames<'a> {
    fn new(program: &'a Program, from: usize) -> Self {
        let mut names = Self {
            program,
            from,
            names: vec![None; program.exprs.len().saturating_sub(from)],
            earlier: Vec::new(),
            before: Default::default(),
        };
        let mut found = std::mem::take(&mut names.names);
        let mut earlier = Vec::new();
        names.scan(from..program.exprs.len(), |id, name, replace| {
            if id < from {
                earlier.push((id, name, replace));
            } else if replace {
                found[id - from] = Some(name);
            } else {
                found[id - from].get_or_insert(name);
            }
        });
        names.names = found;
        names.earlier = earlier;
        names
    }
    /// Each name the expressions in `range` give, in their order: the
    /// function's ID and whether it replaces a name found earlier.
    fn scan(&self, range: std::ops::Range<usize>, mut name: impl FnMut(usize, FunctionName, bool)) {
        let program = self.program;
        let function = |mut id: ExprId| loop {
            match &program.exprs[id.0].kind {
                ExprKind::Do(items) if !items.is_empty() => id = *items.last().unwrap(),
                ExprKind::WithMeta { value, .. } => id = *value,
                ExprKind::Fn { name: None, .. } => break Some(id),
                _ => break None,
            }
        };
        for (index, expr) in range.clone().zip(program.exprs.range(range)) {
            match &expr.kind {
                ExprKind::Fn {
                    name: Some(local), ..
                } => name(index, FunctionName::Local(local.0), true),
                ExprKind::Def {
                    global,
                    init: Some(init),
                    ..
                } => {
                    if let Some(id) = function(*init) {
                        name(id.0, FunctionName::Global(global.0), true);
                    }
                }
                ExprKind::Let { bindings, .. }
                | ExprKind::LetFn { bindings, .. }
                | ExprKind::Loop { bindings, .. } => {
                    for (local, init) in bindings {
                        if let Some(id) = function(*init) {
                            name(id.0, FunctionName::Local(local.0), false);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    fn get(&self, id: usize) -> Option<&'a str> {
        let program = self.program;
        let text = |name: FunctionName| match name {
            FunctionName::Local(local) => program.locals[local].name.as_str(),
            FunctionName::Global(global) => program.globals[global].name.as_str(),
        };
        if id >= self.from {
            return self.names.get(id - self.from).copied().flatten().map(text);
        }
        self.before.get_or_init(|| {
            let mut names = vec![None; self.from];
            let mut write = |id: usize, name, replace| {
                if let Some(slot) = names.get_mut(id) {
                    if replace {
                        *slot = Some(name);
                    } else {
                        slot.get_or_insert(name);
                    }
                }
            };
            self.scan(0..self.from, &mut write);
            for &(id, name, replace) in &self.earlier {
                write(id, name, replace);
            }
            names
        })[id]
            .map(text)
    }
}

/// The source name of a compiler name the emitter writes for a local
/// (`l7`, a method entry `l5_0`) or a definition (`g3`, `g3_1`).
fn original_name<'p>(program: &'p Program, word: &str) -> Option<&'p str> {
    let (locals, rest) = match word.split_at_checked(1)? {
        ("l", rest) => (true, rest),
        ("g", rest) => (false, rest),
        _ => return None,
    };
    let number = rest.split('_').next()?;
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let number: usize = number.parse().ok()?;
    if locals {
        program.locals.get(number).map(|local| local.name.as_str())
    } else {
        program
            .globals
            .get(number)
            .map(|global| global.name.as_str())
    }
}

/// The opening of every emitted expression, followed by [`PRELUDE_TRUTH`].
const PRELUDE_OPEN: &str = "(() => {\n";
/// Clojure truthiness, which `if` tests use unless the test's type makes
/// JavaScript truthiness agree.
const PRELUDE_TRUTH: &str = "  const truth = (value) => value != null && value !== false;\n";
/// The opening of an interactive unit ([`Interactive`]), before its
/// expression.
const INTERACTIVE_OPEN: &str = "(__lightInteractiveRuntime) => { globalThis.__lightApplicationRoots$LKEY ??= Object.create(null); return ";
/// The application registry of interactive units ([`Interactive`]): its name
/// ends in the key placeholder, which a dev build's writer replaces with the
/// build's key, so two dev builds on one page keep their definitions apart
/// (docs/value-layout.md, section 1); at compile time it stays the
/// placeholder.
pub(crate) const APPLICATION_ROOTS: &str = "globalThis.__lightApplicationRoots$LKEY";
/// The end of an interactive unit, after its last statement.
pub(crate) const INTERACTIVE_CLOSE: &str = "})()\n; }";

/// The text of an interactive unit of a session's form up to its first
/// statement, where no raw JavaScript renamed its names: its function of
/// the runtime and the prelude, which binds the runtime to `rt`. What
/// follows, up to [`INTERACTIVE_CLOSE`], is statements that end with the
/// `return` of the form's value, whole lines of the unit, so units written
/// together ([`crate::dev_build::namespace_unit`]) can share this.
pub(crate) fn interactive_prelude() -> String {
    format!(
        "{INTERACTIVE_OPEN}{PRELUDE_OPEN}{PRELUDE_TRUTH}  const rt = __lightInteractiveRuntime;\n"
    )
}

/// Whether `kind` is an expression kind whose emission reads the runtime.
/// Below `Advanced` this decides whether the whole runtime is embedded.
fn expr_reads_runtime(kind: &ExprKind) -> bool {
    matches!(
        kind,
        ExprKind::Keyword(_)
            | ExprKind::Symbol(_)
            | ExprKind::List(_)
            | ExprKind::Vector(_)
            | ExprKind::Map(_)
            | ExprKind::Set(_)
            | ExprKind::LiteralMap(_)
            | ExprKind::LiteralSet(_)
            | ExprKind::CoreFn(_)
            | ExprKind::ReaderLiteral { .. }
            | ExprKind::WithMeta { .. }
            | ExprKind::Var { .. }
            | ExprKind::WithOutStr(_)
            | ExprKind::DefProtocol { .. }
            | ExprKind::ExtendType { .. }
            | ExprKind::ProtocolPredicate { .. }
            | ExprKind::Reify { .. }
            | ExprKind::DefType { .. }
            | ExprKind::LoadableType
            | ExprKind::Assert {
                message: Some(_),
                ..
            }
            | ExprKind::Case { strict: false, .. }
            | ExprKind::Case {
                keyword_tests: true,
                ..
            }
            | ExprKind::Case { default: None, .. }
    ) || matches!(kind, ExprKind::Fn { methods, .. } if methods.iter().any(|m| m.rest.is_some()))
}

/// Scan `program.exprs` once to populate `js_exposed_locals` and/or
/// `assignable_locals`.
fn scan_local_flags(
    program: &Program,
    compute_exposed: bool,
    compute_assignable: bool,
) -> (Vec<bool>, Vec<bool>) {
    let mut exposed = Vec::new();
    let mut assignable = if compute_assignable {
        vec![false; program.locals.len() + 1]
    } else {
        Vec::new()
    };
    for expr in program.exprs.iter() {
        match &expr.kind {
            ExprKind::JsTemplate { args, .. } => {
                for &arg in args {
                    if let ExprKind::Local(local) = program.exprs[arg.0].kind {
                        if compute_exposed {
                            if exposed.is_empty() {
                                exposed.resize(program.locals.len(), false);
                            }
                            exposed[local.0] = true;
                        }
                        if compute_assignable {
                            assignable[local.0] = true;
                        }
                    }
                }
            }
            ExprKind::Fn { methods, .. } if compute_assignable => {
                for method in methods {
                    for param in method.params.iter().chain(&method.rest) {
                        assignable[param.0] = true;
                    }
                }
            }
            ExprKind::Reify { methods, .. }
            | ExprKind::DefType { methods, .. }
            | ExprKind::ExtendType { methods, .. }
                if compute_assignable =>
            {
                for (_, method) in methods {
                    for param in method.params.iter().chain(&method.rest) {
                        assignable[param.0] = true;
                    }
                }
            }
            _ => (),
        }
    }
    (exposed, assignable)
}

/// Locals passed directly as arguments to a `js*` template in `program`,
/// which raw JavaScript may assign, so their declarations use `let` instead
/// of `const`. Empty when no local is exposed.
fn scan_js_exposed_locals(program: &Program) -> Vec<bool> {
    scan_local_flags(program, true, false).0
}

/// Locals passed directly to a `js*` template reachable from `root`, used for
/// compile-time and standalone interactive units whose `Program` retains an
/// unrelated frozen prefix.
fn scan_unit_js_exposed_locals(program: &Program, root: ExprId) -> HashSet<LocalId> {
    let mut exposed = HashSet::new();
    let mut pending = vec![root];
    let mut seen = HashSet::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            continue;
        }
        let kind = &program.exprs[id.0].kind;
        if let ExprKind::JsTemplate { args, .. } = kind {
            for &arg in args {
                if let ExprKind::Local(local) = program.exprs[arg.0].kind {
                    exposed.insert(local);
                }
            }
        }
        visit_children(kind, |child| pending.push(child));
    }
    exposed
}

/// Adjust `offset` by cumulative splice deltas `(end, delta)` in one forward
/// pass (falling back to binary search if an input offset moves backward).
fn shift_offset(
    offset: usize,
    shifts: &[(usize, isize)],
    cursor: &mut usize,
    prev: &mut usize,
) -> usize {
    if offset < *prev {
        *cursor = shifts.partition_point(|&(end, _)| end <= offset);
    } else {
        while *cursor < shifts.len() && shifts[*cursor].0 <= offset {
            *cursor += 1;
        }
    }
    *prev = offset;
    if *cursor > 0 {
        offset.wrapping_add_signed(shifts[*cursor - 1].1)
    } else {
        offset
    }
}

fn shift_ranges(ranges: &mut [std::ops::Range<usize>], shifts: &[(usize, isize)]) {
    let mut cursor = 0;
    let mut prev = 0;
    for range in ranges {
        let len = range.end - range.start;
        let start = shift_offset(range.start, shifts, &mut cursor, &mut prev);
        range.start = start;
        range.end = start + len;
    }
}

fn shift_marks(marks: &mut [Mark], shifts: &[(usize, isize)]) {
    let mut cursor = 0;
    let mut prev = 0;
    for mark in marks {
        mark.output = shift_offset(mark.output, shifts, &mut cursor, &mut prev);
    }
}

/// Write `["name"]` into `out` with the same keying rule as
/// [`Emitter::property_name`].
fn write_member(out: &mut String, name: &str) {
    out.push('[');
    let keyed = crate::analyzer::keyed_name(name);
    write_string(out, name.encode_utf16(), !keyed);
    out.push(']');
}

fn record_kit_parts(mut kits: RecordKits, inference: Option<&Inference>) -> RecordKits {
    kits.hash =
        kits.hash && inference.is_some_and(|inference| inference.facts().core_protocols_intact());
    kits
}

fn record_direct_runtime_read(
    runtime: &mut RuntimeRoots,
    binding: &'static str,
    site: Option<ExprId>,
) -> String {
    let resolved = RuntimeName::direct(binding, None);
    runtime.record(resolved, site, NameUse::Value);
    let manifest = RuntimeManifest::embedded();
    if manifest.is_core_dispatcher(binding) || manifest.is_core_protocol(binding) {
        runtime.record(RuntimeName::direct("extendType", None), site, NameUse::Keep);
    }
    resolved.to_string()
}

/// Write a record type's constructor reference inside a `new ...(...)` call.
/// For a sole top-level record (`sole`), the global is immutable and matches
/// the defining `Type`; otherwise fall back to `this.cljs$lang$record$$LKEY`
/// (the defining `Type` set by `decorateType`) so a `nil` rebind (e.g.
/// `with-redefs [R nil]`) matches `Type.currentConstructor?.() ?? Type`.
fn write_record_ctor(program: &Program, out: &mut String, global: GlobalId, sole: bool) {
    let name = &program.globals[global.0].name;
    if !sole {
        out.push('(');
    }
    if name.contains('.') {
        let path = crate::analyzer::munge_js_path(name);
        out.push_str("(host(");
        write_string(out, path[0].encode_utf16(), true);
        out.push(')');
        for member in &path[1..] {
            write_member(out, member);
        }
        out.push(')');
    } else {
        write!(out, "g{}", global.0).unwrap();
    }
    if !sole {
        out.push_str(" ?? this.cljs$lang$record$$LKEY)");
    }
}

#[allow(clippy::too_many_arguments)]
fn write_record_kit_into(
    program: &Program,
    out: &mut String,
    expr: ExprId,
    sole: bool,
    kits: RecordKits,
    field_keywords: &HashMap<&str, usize>,
    runtime: &mut RuntimeRoots,
) {
    let ExprKind::DefType { global, layout, .. } = &program.exprs[expr.0].kind else {
        unreachable!("a record definition")
    };
    let binding = &program.globals[global.0];
    let fields = &layout.fields;
    let members: Vec<String> = fields
        .iter()
        .map(|field| crate::analyzer::munge_js_member(field))
        .collect();
    let mut wrote = false;
    out.push('[');
    if kits.equiv {
        wrote = true;
        let equal_pair = record_direct_runtime_read(runtime, "equalPair", Some(expr));
        out.push_str(
            "[\"IEquiv/-equiv\", 2, function(a0, a1) { return a1 != null && this.constructor === a1.constructor",
        );
        for member in members.iter().map(String::as_str).chain(["__extmap"]) {
            out.push_str(" && ");
            out.push_str(&equal_pair);
            out.push_str("(this");
            write_member(out, member);
            out.push_str(", a1");
            write_member(out, member);
            out.push(')');
        }
        out.push_str("; }]");
    }
    if kits.hash {
        if wrote {
            out.push_str(", ");
        }
        wrote = true;
        let to_array = record_direct_runtime_read(runtime, "toArray", Some(expr));
        let hash_fn =
            (!fields.is_empty()).then(|| record_direct_runtime_read(runtime, "hash", Some(expr)));
        let record_entries_hash =
            record_direct_runtime_read(runtime, "recordEntriesHash", Some(expr));
        out.push_str("[\"IHash/-hash\", 1, function() { const h = this");
        write_member(out, "__hash");
        // The shared method reads every field and the extension map's
        // entries (`recordEntries`) before it hashes any of them.
        out.push_str("; if (h != null) return h; const ");
        for (index, member) in members.iter().enumerate() {
            write!(out, "v{index} = this").unwrap();
            write_member(out, member);
            out.push_str(", ");
        }
        out.push_str("e = this");
        write_member(out, "__extmap");
        out.push_str(", x = e == null ? null : ");
        out.push_str(&to_array);
        out.push_str("(e); let r = ");
        if fields.is_empty() {
            out.push('0');
        }
        for (index, field) in fields.iter().enumerate() {
            if index > 0 {
                out.push_str(" + ");
            }
            let units: Vec<u16> = field.encode_utf16().collect();
            let key = crate::value_hash::keyword(None, &units);
            write!(out, "({key} ^ {}(v{index}))", hash_fn.as_deref().unwrap()).unwrap();
        }
        // Each term is an `int32`, so their sum wraps as the shared
        // method's running `| 0` does.
        if fields.len() > 1 {
            out.push_str(" | 0");
        }
        // Then the extension map's entries, as the shared method adds them.
        out.push_str("; if (x != null) r = ");
        out.push_str(&record_entries_hash);
        out.push_str("(x, r); return this");
        write_member(out, "__hash");
        let name = format!("{}/{}", binding.namespace, binding.name);
        let units: Vec<u16> = name.encode_utf16().collect();
        let type_hash = crate::value_hash::string_hash(&units);
        write!(out, " = r ^ {type_hash}; }}]").unwrap();
    }
    if kits.lookup {
        if wrote {
            out.push_str(", ");
        }
        wrote = true;
        let get_fn = record_direct_runtime_read(runtime, "get", Some(expr));
        let kw_fqn = (!fields.is_empty())
            .then(|| record_direct_runtime_read(runtime, "keywordFqn", Some(expr)));
        // Arity 2 delegates through the receiver's 3-arity slot so
        // `extend-type` or `specify!` replacing only 3-arity `-lookup` still
        // governs 2-arity lookups, as upstream's `defrecord` does.
        out.push_str(
            "[\"cljs$core$ILookup$_lookup$arity$2$LKEY\", 2, function(a0, a1) { \
             return this.cljs$core$ILookup$_lookup$arity$3$LKEY(this, a1, null); }], \
             [\"cljs$core$ILookup$_lookup$arity$3$LKEY\", 3, function(a0, a1, a2) { ",
        );
        if fields.len() == 1 {
            let cid = field_keywords[fields[0].as_str()];
            write!(
                out,
                "if (a1 === k{cid} || {}(a1) === ",
                kw_fqn.as_deref().unwrap()
            )
            .unwrap();
            write_string(out, fields[0].encode_utf16(), true);
            out.push_str(") return this");
            write_member(out, &members[0]);
            out.push_str("; ");
        } else if fields.len() > 1 {
            for (field, member) in fields.iter().zip(&members) {
                let cid = field_keywords[field.as_str()];
                write!(out, "if (a1 === k{cid}) return this").unwrap();
                write_member(out, member);
                out.push_str("; ");
            }
            write!(out, "switch ({}(a1)) {{ ", kw_fqn.as_deref().unwrap()).unwrap();
            for (field, member) in fields.iter().zip(&members) {
                out.push_str("case ");
                write_string(out, field.encode_utf16(), true);
                out.push_str(": return this");
                write_member(out, member);
                out.push_str("; ");
            }
            out.push_str("} ");
        }
        out.push_str("return ");
        out.push_str(&get_fn);
        out.push_str("(this");
        write_member(out, "__extmap");
        out.push_str(", a1, a2); }]");
    }
    if kits.assoc {
        if wrote {
            out.push_str(", ");
        }
        let assoc_fn = record_direct_runtime_read(runtime, "assoc", Some(expr));
        let kw_fqn = (!fields.is_empty())
            .then(|| record_direct_runtime_read(runtime, "keywordFqn", Some(expr)));
        out.push_str("[\"cljs$core$IAssociative$_assoc$arity$3$LKEY\", 3, function(a0, a1, a2) { ");
        if fields.is_empty() {
            out.push_str("const m = this");
            write_member(out, "__meta");
            out.push_str(", e = ");
            out.push_str(&assoc_fn);
            out.push_str("(this");
            write_member(out, "__extmap");
            out.push_str(", a1, a2); return new ");
            write_record_ctor(program, out, *global, sole);
            out.push_str("(m, e, null); }]");
        } else if fields.len() == 1 {
            let cid = field_keywords[fields[0].as_str()];
            write!(
                out,
                "const h = a1 === k{cid} || {}(a1) === ",
                kw_fqn.as_deref().unwrap()
            )
            .unwrap();
            write_string(out, fields[0].encode_utf16(), true);
            out.push_str("; let m, e; if (!h) { m = this");
            write_member(out, "__meta");
            out.push_str("; e = ");
            out.push_str(&assoc_fn);
            out.push_str("(this");
            write_member(out, "__extmap");
            out.push_str(", a1, a2); } return new ");
            write_record_ctor(program, out, *global, sole);
            out.push_str("(h ? a2 : this");
            write_member(out, &members[0]);
            out.push_str(", h ? this");
            write_member(out, "__meta");
            out.push_str(" : m, h ? this");
            write_member(out, "__extmap");
            out.push_str(" : e, null); }]");
        } else {
            out.push_str("let i = -1; ");
            for (index, field) in fields.iter().enumerate() {
                let cid = field_keywords[field.as_str()];
                if index > 0 {
                    out.push_str("else ");
                }
                write!(out, "if (a1 === k{cid}) i = {index}; ").unwrap();
            }
            write!(out, "else switch ({}(a1)) {{ ", kw_fqn.as_deref().unwrap()).unwrap();
            for (index, field) in fields.iter().enumerate() {
                out.push_str("case ");
                write_string(out, field.encode_utf16(), true);
                write!(out, ": i = {index}; break; ").unwrap();
            }
            out.push_str("} let m, e; if (i < 0) { m = this");
            write_member(out, "__meta");
            out.push_str("; e = ");
            out.push_str(&assoc_fn);
            out.push_str("(this");
            write_member(out, "__extmap");
            out.push_str(", a1, a2); } return new ");
            write_record_ctor(program, out, *global, sole);
            out.push('(');
            for (index, member) in members.iter().enumerate() {
                write!(out, "i === {index} ? a2 : this").unwrap();
                write_member(out, member);
                out.push_str(", ");
            }
            out.push_str("i < 0 ? m : this");
            write_member(out, "__meta");
            out.push_str(", i < 0 ? e : this");
            write_member(out, "__extmap");
            out.push_str(", null); }]");
        }
    }
    out.push(']');
}

#[allow(clippy::too_many_arguments)]
fn splice_record_kits_into(
    program: &Program,
    output: &mut String,
    raw_segments: &mut [std::ops::Range<usize>],
    marks: Option<&mut [Mark]>,
    sites: Vec<RecordKitSite>,
    kits: RecordKits,
    field_keywords: &HashMap<&str, usize>,
    runtime: &mut RuntimeRoots,
) {
    if sites.is_empty() || !kits.any() {
        return;
    }
    let track_shifts = !raw_segments.is_empty() || marks.is_some();
    let mut shifts = Vec::with_capacity(if track_shifts { sites.len() } else { 0 });
    let original = std::mem::take(output);
    let mut spliced = String::with_capacity(original.len() + sites.len() * 512);
    let mut cursor = 0;
    let mut delta = 0isize;
    for site in sites {
        debug_assert!(site.range.start >= cursor);
        spliced.push_str(&original[cursor..site.range.start]);
        let before = spliced.len();
        spliced.push_str(site.prefix);
        write_record_kit_into(
            program,
            &mut spliced,
            site.expr,
            site.sole,
            kits,
            field_keywords,
            runtime,
        );
        let inserted = spliced.len() - before;
        delta += inserted as isize - site.range.len() as isize;
        if track_shifts {
            shifts.push((site.range.end, delta));
        }
        cursor = site.range.end;
    }
    spliced.push_str(&original[cursor..]);
    *output = spliced;
    if track_shifts {
        shift_ranges(raw_segments, &shifts);
        if let Some(marks) = marks {
            shift_marks(marks, &shifts);
        }
    }
}

/// Debug check that every runtime read in emitted code outside raw JavaScript
/// was recorded through [`Emitter::rt`]: each `rt.<binding>[.<member>]`, each
/// `rt$<binding>` (`Advanced`) and each `core$<name>` cell. A read the roots
/// miss would be absent from an `Advanced` runtime slice.
#[cfg(debug_assertions)]
fn check_runtime_reads(
    output: &str,
    raw: &[std::ops::Range<usize>],
    roots: &RuntimeRoots,
    core_cells: &[(&str, RuntimeName)],
) {
    let bytes = output.as_bytes();
    let identifier = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$');
    let mut raw = raw.to_vec();
    raw.sort_by_key(|range| range.start);
    let mut raw = raw.into_iter().peekable();
    let mut missing = Vec::new();
    let mut template_braces: Vec<bool> = Vec::new();
    let skip_template = |at: &mut usize, braces: &mut Vec<bool>| {
        while *at < bytes.len() {
            let byte = bytes[*at];
            if byte == b'\\' {
                *at = (*at + 2).min(bytes.len());
            } else if byte == b'`' {
                *at += 1;
                break;
            } else if byte == b'$' && bytes.get(*at + 1) == Some(&b'{') {
                *at += 2;
                braces.push(true);
                break;
            } else {
                *at += 1;
            }
        }
    };
    let mut at = 0;
    while at < bytes.len() {
        if let Some(range) = raw.next_if(|range| range.start <= at) {
            at = at.max(range.end);
            continue;
        }
        let start = at;
        if bytes[at] == b'"' {
            at += 1;
            while at < bytes.len() {
                let byte = bytes[at];
                at += if byte == b'\\' { 2 } else { 1 };
                if byte == b'"' {
                    break;
                }
            }
        } else if bytes[at] == b'`' {
            at += 1;
            skip_template(&mut at, &mut template_braces);
        } else if bytes[at] == b'{' {
            if !template_braces.is_empty() {
                template_braces.push(false);
            }
            at += 1;
        } else if bytes[at] == b'}' {
            at += 1;
            if template_braces.pop() == Some(true) {
                skip_template(&mut at, &mut template_braces);
            }
        } else if identifier(bytes[at]) {
            let end = raw.peek().map_or(bytes.len(), |range| range.start);
            while at < end && identifier(bytes[at]) {
                at += 1;
            }
            let token = &output[start..at];
            if start > 0 && bytes[start - 1] == b'.' {
                continue;
            }
            if let Some(binding) = token.strip_prefix("rt$") {
                if !roots.contains_direct(binding) {
                    missing.push(token.to_owned());
                }
                continue;
            }
            if let Some(name) = token.strip_prefix("core$") {
                // A chunk assigns another chunk's cell through its setter,
                // `core$inc$`.
                let name = name.strip_suffix('$').unwrap_or(name);
                if !core_cells.iter().any(|(cell, _)| *cell == name) {
                    missing.push(token.to_owned());
                }
                continue;
            }
            if token != "rt" {
                continue;
            }
            let mut parts = Vec::new();
            while parts.len() < 2 && bytes.get(at) == Some(&b'.') {
                let part = at + 1;
                let mut part_end = part;
                while part_end < end && identifier(bytes[part_end]) {
                    part_end += 1;
                }
                if part_end == part {
                    break;
                }
                parts.push(&output[part..part_end]);
                at = part_end;
            }
            let recorded = match parts[..] {
                [export] => roots.contains(export, None),
                [export, member] => roots.contains(export, Some(member)),
                _ => false,
            };
            if !recorded {
                missing.push(format!("rt.{}", parts.join(".")));
            }
        } else {
            at += 1;
        }
    }
    assert!(
        missing.is_empty(),
        "emitted runtime reads not recorded as runtime roots: {missing:?}"
    );
}

/// A package imported by bundler output, in first-reference order.
struct PackageImport {
    package: String,
    namespace: bool,
    exports: Vec<String>,
}

/// ASCII letters and digits are kept; every other UTF-8 byte becomes `_xx`.
/// The mapping is injective and never produces `$`, which separates the parts
/// of an import binding. No emitter local begins with `$`.
fn import_identifier_part(text: &str) -> String {
    let mut result = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() {
            result.push(byte.into());
        } else {
            write!(result, "_{byte:02x}").unwrap();
        }
    }
    result
}

fn namespace_import_binding(package: &str) -> String {
    format!("${}", import_identifier_part(package))
}

fn named_import_binding(package: &str, export: &str) -> String {
    format!(
        "${}${}",
        import_identifier_part(package),
        import_identifier_part(export)
    )
}

fn module_source(program: &Program, imports: &[PackageImport], expression: &str) -> String {
    let mut source = package_imports(program, imports, None);
    crate::module::export_prefix(program, &mut source);
    source.push_str(expression.trim_end());
    source.push_str(";\n");
    source
}

/// The static import statements of a module's package references.
fn package_imports(
    program: &Program,
    imports: &[PackageImport],
    sources: Option<&[usize]>,
) -> String {
    let mut source = String::new();
    let mut written = std::collections::HashSet::new();
    // When initialization order matters, interleave explicit effects with
    // the surviving ordinary imports in namespace / libspec order.
    if program.packages.iter().any(|(_, p)| p.side_effect) {
        for (index, package) in program.packages.iter() {
            if sources.is_some_and(|s| s.binary_search(index).is_err())
                || written.contains(package.name.as_str())
            {
                continue;
            }
            if let Some(import) = imports.iter().find(|i| i.package == package.name) {
                write_package_import(&mut source, import);
            } else if package.side_effect {
                writeln!(source, "import {};", quoted(&package.name)).unwrap();
            } else {
                continue;
            }
            written.insert(package.name.as_str());
        }
    }
    for import in imports {
        if !written.contains(import.package.as_str()) {
            write_package_import(&mut source, import);
        }
    }
    source
}

fn write_package_import(source: &mut String, import: &PackageImport) {
    let specifier = quoted(&import.package);
    if import.namespace {
        writeln!(
            source,
            "import * as {} from {specifier};",
            namespace_import_binding(&import.package)
        )
        .unwrap();
    }
    if !import.exports.is_empty() {
        let names = import
            .exports
            .iter()
            .map(|export| {
                format!(
                    "{export} as {}",
                    named_import_binding(&import.package, export)
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(source, "import {{ {names} }} from {specifier};").unwrap();
    }
}

/// A constant of the `Advanced` constant table, compared by emitted
/// structure: sites with equal keys share one table entry.
#[derive(Clone, PartialEq, Eq, Hash)]
enum ConstantKey<'a> {
    /// `rt$keyword(namespace, name)`; equal parts give the interned keyword.
    Keyword {
        namespace: Option<&'a [u16]>,
        name: Cow<'a, [u16]>,
    },
    /// `rt$symbol(namespace, name)`, a quoted symbol without metadata.
    Symbol {
        namespace: Option<&'a [u16]>,
        name: &'a [u16],
    },
    /// A composite constant of the pool (light-cljs-218): the runtime
    /// constructor its sites call below `Advanced` and its parts, whose nested
    /// constants are earlier entries. Keying on these rather than on runtime
    /// equality keeps reader-distinct forms apart (`[1]` and `'(1)` are `=`),
    /// and hash-consing the parts shares equal subterms.
    Composite {
        constructor: Composite,
        parts: Box<[ConstantPart<'a>]>,
    },
    /// The key shape of map literals with these distinct constant keys in
    /// this order (light-cljs-220), past 8 keys, `rt$hashMapShape([keys],
    /// [hashes])`, which sites read as `rt$hashMapFromShape(k<n>, [values])`
    /// and which also holds the hash trie; a literal of at most 8 builds its
    /// array map with no shape since light-cljs-1080
    /// (`rt$arrayMapOfLiteral`). With `set`, the shape of set literals whose first members
    /// are these, `rt$setShape([members])`, which sites read as
    /// `rt$setFromShape(k<n>, [other members])`.
    Shape {
        set: bool,
        keys: Box<[ConstantPart<'a>]>,
    },
    /// Method `method` of the local function `function`, which captures
    /// nothing and whose value never escapes, hoisted out of its scope
    /// (light-cljs-228; `crate::call_shapes::Placement::Hoisted`). Never lazy.
    Method { function: ExprId, method: usize },
}

impl ConstantKey<'_> {
    /// What the entry holds, as the size report of a chunked build names it:
    /// `:app.main/editor`, `'sym`, `vector of 3`, `map shape of 2 keys`,
    /// `method 0 of a function`.
    fn label(&self) -> String {
        let named = |namespace: Option<&[u16]>, name: &[u16]| match namespace {
            Some(namespace) => format!(
                "{}/{}",
                String::from_utf16_lossy(namespace),
                String::from_utf16_lossy(name)
            ),
            None => String::from_utf16_lossy(name),
        };
        match self {
            Self::Keyword { namespace, name } => format!(":{}", named(*namespace, name)),
            Self::Symbol { namespace, name } => format!("'{}", named(*namespace, name)),
            Self::Composite { constructor, parts } => {
                let (kind, count) = match constructor {
                    Composite::Vector => ("vector", parts.len()),
                    Composite::List => ("list", parts.len()),
                    Composite::ArrayMap | Composite::HashMap | Composite::LiteralMap => {
                        ("map", parts.len() / 2)
                    }
                    Composite::Set | Composite::CheckedSet | Composite::LiteralSet => {
                        ("set", parts.len())
                    }
                    Composite::WithMeta => return "value with metadata".to_owned(),
                    Composite::Uuid => return "uuid".to_owned(),
                };
                format!("{kind} of {count}")
            }
            Self::Shape { set: false, keys } => format!("map shape of {} keys", keys.len()),
            Self::Shape { set: true, keys } => format!("set shape of {} members", keys.len()),
            Self::Method { method, .. } => format!("method {method} of a function"),
        }
    }
}

/// How a composite constant is built, which is how its sites build it below
/// `Advanced`, so a pooled value differs from a per-site one only in identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Composite {
    /// `vectorFromArray([items])`.
    Vector,
    /// `listFromArray([items])`, a quoted list.
    List,
    /// `mapFromArray([k0, v0, ...])`, a map literal of at most 8 entries;
    /// `arrayMapFromArray` at `Advanced`, which builds no hash map.
    ArrayMap,
    /// `mapFromArrays([keys], [values])`, a map literal of more entries.
    HashMap,
    /// `setFromArray([items])`, a set literal of scalars, keywords and symbols;
    /// `arraySetFromArray` at `Advanced` for at most 8, which builds no hash
    /// set.
    Set,
    /// `literalSetFromArray([items])`, which throws on members equal at run
    /// time. Never pooled: hoisting would move the throw to load time.
    CheckedSet,
    /// `constantMapFromArray([k0, v0, ...])`, reader-distinct keys.
    LiteralMap,
    /// `constantSetFromArray([items])`, reader-distinct members.
    LiteralSet,
    /// `rt$withMeta(value, metadata)`: reader metadata on a constant
    /// collection or quoted symbol.
    WithMeta,
    /// `rt$uuid(text)`, a `#uuid` literal.
    Uuid,
}

/// A part of a composite constant: an inline scalar, an empty collection
/// singleton or another table entry.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ConstantPart<'a> {
    Nil,
    Bool(bool),
    /// The bits of the number, with one NaN; `-0` and `0` stay distinct.
    Number(u64),
    String(&'a [u16]),
    Empty(EmptyCollection),
    Entry(usize),
}

/// The empty collections every level reads from the runtime's `EMPTY`
/// singletons instead of allocating (light-cljs-218 tier 1), as upstream does.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum EmptyCollection {
    Vector,
    Map,
    Set,
    List,
}

impl EmptyCollection {
    /// The empty value of a `[]`, `{}`, `#{}` or `()` literal. A quoted
    /// `'#{}` (a `LiteralSet`) keeps its positional constructor.
    fn of(kind: &ExprKind) -> Option<Self> {
        match kind {
            ExprKind::Vector(items) if items.is_empty() => Some(Self::Vector),
            ExprKind::Map(items) if items.is_empty() => Some(Self::Map),
            ExprKind::Set(items) if items.is_empty() => Some(Self::Set),
            ExprKind::List(items) if items.is_empty() => Some(Self::List),
            _ => None,
        }
    }

    /// The core table name of the type whose `EMPTY` this is.
    fn core_type(self) -> &'static str {
        match self {
            Self::Vector => "PersistentVector",
            Self::Map => "PersistentArrayMap",
            Self::Set => "PersistentHashSet",
            Self::List => "List",
        }
    }
}

/// Constants of at least this many nodes (scalars, keywords, symbols and
/// collections, counted over the literal) are lazy cells, built on first
/// read: `let c<n>; const k<n> = () => c<n> ??= <initializer>;`, read as
/// `k<n>()`. Smaller ones are built while the output loads. A lazy cell
/// defers construction until first use and can cost V8 a second parse.
/// See benchmarks/compiler.md ("Constant collection pool").
const LAZY_CONSTANT_NODES: u32 = 1024;

/// The most operands a native compile-time unit passes to one counted
/// engine constructor (`__rt.formVector(…)`); larger literals and calls use
/// the runtime's array constructors, whose operand stack stays small.
/// `bbp_evaluator` tests that emission selects those constructors and that
/// they check what the inline forms check.
pub(crate) const NATIVE_CONSTRUCTOR_LIMIT: usize = 4096;

// Fixed calls retain the actual method and receiver in their operand slots.
// Keep native multimethod recognition out of each call site's syntax tree.
const NATIVE_CALL_MEMBER: &str = r#"(function(_, ...args) {
    return globalThis.__lightNativeRuntime.core.invokeMulti(this, args);
})"#;

/// Prepare native collection dispatch or read the legacy `.call` method before
/// evaluating arguments. Retain that method and its receiver across suspension;
/// the adapter captures no task-owned runtime object. The RegExp constructor
/// as a value makes shareable regexes (light-cljs-563).
const NATIVE_PREPARE_INVOKE: &str = r#"(f => {
    const value = __rt.formValue(f), kind = __rt.formKind(value);
    if (value === globalThis.__lightNativeRuntime.intrinsicRegExp) {
        return globalThis.__lightNativeRuntime.nativeRegExpCall(value);
    }
    if (kind === 'struct' && __rt.formName(__rt.structTypeOf(value)) === 'cljs.core/MultiFn') {
        return (m => (...a) => globalThis.__lightNativeRuntime.core.invokeMulti(m, a))(value);
    }
    if (kind === 'vector' || kind === 'map' || kind === 'set' || kind === 'keyword' || kind === 'symbol') {
        return (...a) => {
            if (kind !== 'vector' && (a.length < 1 || a.length > 2)) throw new Error('Invalid arity: ' + a.length);
            return __rt.cljInvoke(f, a[0], a.length > 1 ? a[1] : null, a.length);
        };
    }
    const call = value.call;
    return (...a) => Reflect.apply(call, value, [null, ...a]);
})"#;

/// What the pool knows about an expression (indexed by `ExprId`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConstantClass {
    Unknown,
    /// Not a constant the pool may hoist.
    Variable,
    /// A constant of this many nodes.
    Constant(u32),
}

/// A scalar, keyword or quoted symbol: the members of a set literal that
/// `setFromArray` builds without a duplicate check.
fn scalar_constant(kind: &ExprKind) -> bool {
    matches!(
        kind,
        ExprKind::Nil
            | ExprKind::Bool(_)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_)
            | ExprKind::Symbol(_)
    )
}

/// The runtime constructor of a collection literal, `with-meta` of a literal
/// or `#uuid` literal, and its items in constructor order; `None` for any
/// other expression. Empty collections are [`EmptyCollection`]s instead.
fn composite<'p>(program: &Program, kind: &'p ExprKind) -> Option<(Composite, Cow<'p, [ExprId]>)> {
    use crate::compiler_data::CompilerLiteralKind as K;
    let (constructor, items) = match kind {
        ExprKind::Vector(items) => (Composite::Vector, Cow::Borrowed(&items[..])),
        ExprKind::List(items) => (Composite::List, Cow::Borrowed(&items[..])),
        ExprKind::Map(items) if items.len() > 16 => (Composite::HashMap, Cow::Borrowed(&items[..])),
        ExprKind::Map(items) => (Composite::ArrayMap, Cow::Borrowed(&items[..])),
        // Reader-distinct constants retain the runtime's existing
        // Number-coercion policy. Dynamic member results need the pinned
        // checkout's duplicate check after all operands run.
        ExprKind::Set(items)
            if items
                .iter()
                .all(|item| scalar_constant(&program.exprs[item.0].kind)) =>
        {
            (Composite::Set, Cow::Borrowed(&items[..]))
        }
        ExprKind::Set(items) => (Composite::CheckedSet, Cow::Borrowed(&items[..])),
        ExprKind::LiteralMap(items) => (Composite::LiteralMap, Cow::Borrowed(&items[..])),
        ExprKind::LiteralSet(items) => (Composite::LiteralSet, Cow::Borrowed(&items[..])),
        // `#js` data keeps its compiler form `withMeta`.
        ExprKind::WithMeta { value, .. }
            if matches!(
                program.exprs[value.0].kind,
                ExprKind::ReaderLiteral {
                    kind: K::JsArray | K::JsObject,
                    quoted: true,
                    ..
                }
            ) =>
        {
            return None;
        }
        ExprKind::WithMeta { value, metadata } => {
            (Composite::WithMeta, Cow::Owned(vec![*value, *metadata]))
        }
        ExprKind::ReaderLiteral {
            kind: K::Uuid,
            items,
            ..
        } => (Composite::Uuid, Cow::Borrowed(&items[..])),
        _ => return None,
    };
    Some((constructor, items))
}

/// The size in nodes of the constant `id` evaluates to, or `None` when the
/// pool may not hoist it (docs/advanced-optimization.md, "Constant
/// collection literals"). Constants are scalars, keywords, quoted symbols,
/// `#uuid` literals, collection literals of constants and reader metadata of
/// a constant on a constant collection or symbol. Locals, globals, calls,
/// `js*`, `#js`, regexes (`lastIndex` is mutable), `#inst` (a mutable `Date`)
/// and `#queue` are not, and neither is a set literal whose members are not
/// all scalars, keywords or symbols, because its construction may throw.
/// Neither is a literal whose construction reads a core operation in
/// `replaced` (sorted runtime names), which a `set!` may change before an
/// evaluation: `with-meta`, `uuid`, or the type of an empty collection.
/// Memoized in `classes`, so classifying every literal of a program is linear.
/// The folder (light-cljs-221) classifies the collections it folds against
/// with the same function, so it folds exactly against what the pool holds.
pub(crate) fn constant_nodes(
    program: &Program,
    replaced: &[&str],
    classes: &mut [ConstantClass],
    id: ExprId,
) -> Option<u32> {
    match classes[id.0] {
        ConstantClass::Constant(nodes) => return Some(nodes),
        ConstantClass::Variable => return None,
        ConstantClass::Unknown => {}
    }
    let fixed = |name: &str| replaced.binary_search(&name).is_err();
    let kind = &program.exprs[id.0].kind;
    let nodes = if scalar_constant(kind) {
        Some(1)
    } else if let Some(empty) = EmptyCollection::of(kind) {
        fixed(empty.core_type()).then_some(1)
    } else {
        match composite(program, kind) {
            Some((Composite::CheckedSet, _)) | None => None,
            Some((Composite::WithMeta, _)) if !fixed("withMeta") => None,
            Some((Composite::Uuid, _)) if !fixed("uuid") => None,
            Some((Composite::WithMeta, items))
                if !matches!(
                    program.exprs[items[0].0].kind,
                    ExprKind::Vector(_)
                        | ExprKind::List(_)
                        | ExprKind::Map(_)
                        | ExprKind::Set(_)
                        | ExprKind::LiteralMap(_)
                        | ExprKind::LiteralSet(_)
                        | ExprKind::Symbol(_)
                        | ExprKind::WithMeta { .. }
                ) =>
            {
                None
            }
            Some((_, items)) => items.iter().try_fold(1u32, |nodes, &item| {
                Some(nodes.saturating_add(constant_nodes(program, replaced, classes, item)?))
            }),
        }
    };
    classes[id.0] = nodes.map_or(ConstantClass::Variable, ConstantClass::Constant);
    nodes
}

/// Named-literal lookup in [`ConstantTable`]: dense by `NamedLiteralId` in
/// serial whole-program emission, or compact sparse map per parallel slice.
enum NamedConstantMap {
    Dense(Vec<[Option<usize>; 2]>),
    Sparse(HashMap<(NamedLiteralId, bool), usize>),
}

/// Precomputed or lazily populated constant-node classification table.
enum ConstantClasses<'a> {
    Owned(Vec<ConstantClass>),
    Shared(&'a [ConstantClass]),
}

/// One constant entry recorded inside a parallel slice before ordered
/// canonical merge across slices (`crate::emitter::parallel` and `chunked`).
struct LocalConstant<'a> {
    key: ConstantKey<'a>,
    lazy: bool,
    value: String,
    finalized_order: usize,
    marks: Vec<Mark>,
    record_kit_sites: Vec<RecordKitSite>,
}

/// The constant table of `Advanced` application output
/// (docs/advanced-optimization.md, "Phase 1 constant table extension
/// points" and "Constant collection literals"). Every distinct constant the
/// emitted code reads is declared once, `const k<n> = <initializer>;`, at the
/// top of the output closure after the runtime slice, and each site reads
/// `k<n>`. Large composite constants are lazy cells instead,
/// `let c<n>; const k<n> = () => c<n> ??= <initializer>;`, read as `k<n>()`.
/// Entries are numbered and declared in first-use order, and an entry's
/// initializer is written before the entry is numbered, so the constants it
/// reads come first. Only emitted sites add entries, so constants are inert
/// for reachability.
struct ConstantTable<'p, 's> {
    /// The declarations, one line each (serial mode only).
    declarations: String,
    /// Entry numbers by key.
    numbers: HashMap<ConstantKey<'p>, usize>,
    /// Entry numbers by `NamedLiteralId` and kind (keyword, symbol), so a
    /// repeated site reads its number without hashing its spelling.
    named: NamedConstantMap,
    /// Whether each entry, by number, is a lazy cell.
    lazy: Vec<bool>,
    /// The number of composite entries.
    composites: usize,
    /// The number of hoisted method entries ([`ConstantKey::Method`]).
    functions: usize,
    /// What the pool knows about each expression, by `ExprId`.
    classes: ConstantClasses<'s>,
    /// The entries' hashes, which composite initializers embed
    /// (light-cljs-219), when the program extends no core protocol beyond its
    /// own types: then the runtime's `hash` of a constant is a function of
    /// its structure, which `crate::value_hash` computes.
    hashes: Option<ConstantHashes<'p>>,
    /// When `Some(s)`, slice-local parallel constant table naming constants
    /// `k{s}_{local}` / `c{s}_{local}` and collecting entries for ordered merge.
    slice_id: Option<usize>,
    /// Slice-local entries in local ID order (populated only when `slice_id.is_some()`).
    entries: Vec<LocalConstant<'p>>,
    /// Monotonic counter recording entry finalization order (children before
    /// composites, method bodies after the constants they reference).
    next_finalized: usize,
}

/// A test of membership in a set literal that emission writes as
/// comparisons (`Emitter::membership`).
struct Membership<'a> {
    /// The tested value.
    value: ExprId,
    /// The set literal's members, in order.
    members: &'a [ExprId],
    /// Whether they are keywords, compared by spelling; else strings and
    /// numbers, compared with `===`.
    keywords: bool,
    /// `contains?`, which gives a boolean; a call of the set or `get` gives
    /// the member or nil.
    contains: bool,
}

/// A function [`Emitter::iife_open`] opened, which [`Emitter::iife_close`]
/// closes.
struct Wrapper {
    /// An awaited async function, whose value is boxed.
    asynchronous: bool,
    /// Whether the function around it boxes its returned values.
    outer_boxed: bool,
    /// The method whose receiver is `this` around it, which a `function`
    /// wrapper rebinds ([`Emitter::this_target`]).
    outer_this: Option<RecurTargetId>,
    /// The lifted expression ([`Operands::lift`]) the function is in.
    outer_lift: Option<Lift>,
}

/// The first operand of a statement written as statements ahead of it
/// ([`Emitter::lift_head`]).
struct HeadLift {
    operand: usize,
    outer: Option<(ExprId, usize)>,
    outer_written: bool,
}

/// Where a lifted expression ([`Emitter::lifted`]) puts its value.
#[derive(Clone, Copy)]
enum Lifted {
    /// The local a statement-position `let` or `loop` binds to it.
    Local(LocalId),
    /// An operand local ([`Operands`]).
    Operand(usize),
}

/// A lifted expression being written ([`Emitter::lifted`]): its value goes
/// to `target`, and the labeled block `recur_<label>` around it ends there.
#[derive(Clone, Copy)]
struct Lift {
    target: Lifted,
    label: usize,
}

/// The locals `operand0`, `operand1`, ... of the function being written,
/// which hold the evaluated operands of devirtualized protocol method calls
/// ([`Emitter::direct_method_call`]) and which the function declares, `let
/// operand0, operand1;`, ahead of its body. Each call takes the ones from
/// `live` up while it evaluates its operands, so a call inside an operand
/// takes others, and gives them back once written.
#[derive(Default)]
struct Operands {
    /// The first local no operand being evaluated holds.
    live: usize,
    /// How many the function declares.
    declared: usize,
    /// Whether value-position `let`s may bind their locals in the blocks of
    /// this function ([`Emitter::hoists`]): in a function's body, not at the
    /// top level.
    hoists: bool,
    /// The locals of value-position `let`s that the statement being written
    /// declares ahead of it ([`Emitter::emit`]), `let l5, l6_0;`, with the
    /// method index of a local function's entry.
    hoisted: Vec<(LocalId, Option<usize>)>,
    /// Whether a statement of this function is being written, which
    /// declares [`Operands::hoisted`].
    statement: bool,
    /// The lifted expression being written whose value the statements in
    /// return position assign rather than return ([`Emitter::lifted`]).
    lift: Option<Lift>,
}

/// Where a method entry of a program protocol's method names its slot at
/// `Advanced` (`Emitter::object_methods`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum EntrySlots {
    /// In place of the key: a type's, a `reify`'s or a `specify!`'s, whose
    /// entries `installMethods` alone reads.
    InPlaceOfKey,
    /// As the entry's fourth item: an `extend-type` whose target may be a
    /// host type's name as it runs, where `extendType` reads the keys.
    AfterFunction,
    /// Nowhere: an `extend-type` of a host type's name, which installs no
    /// slot.
    None,
}

struct Emitter<'a, 's> {
    /// A private map's assoc site and the loop that owns its edit.
    compiler_edit: Option<(ExprId, RecurTargetId)>,
    compiler_collections: bool,
    native_forms: bool,
    /// Native units bind their immutable core functions once per factory call.
    native_core_bindings: Vec<&'static str>,
    native_replaced_core: HashSet<&'static str>,
    /// A protocol entry that receives its hidden receiver explicitly. Object,
    /// IFn and scope-sensitive methods retain the JavaScript receiver ABI.
    native_protocol_target: Option<RecurTargetId>,
    /// A function root or ordinary callback may publish with native state.
    /// Its runtime reads resolve in the calling task, like root reads.
    native_multimethod_function: bool,
    native_multimethod_arguments: HashSet<ExprId>,
    /// Direct operands already evaluated by `native_form_statements`, in
    /// occurrence order (the same ExprId can occur more than once), with
    /// the operand array's temporary name and slot index.
    native_arguments: std::collections::VecDeque<(ExprId, usize, usize)>,
    native_temporary: usize,
    native_invoke_temporary: Option<usize>,
    native_call_member_temporary: Option<usize>,
    /// [`Emitter::struct_fields`] by method, computed once each.
    struct_targets: std::cell::RefCell<HashMap<crate::analyzer::RecurTargetId, bool>>,
    /// In a native compile-time unit, the struct types its `deftype`s and
    /// `defrecord`s define, created once where the unit's factory is made
    /// (light-cljs-478): each the expression of `__lightUnitType<i>`.
    native_types: Vec<String>,
    /// Compile-time units share a runtime but not an expression arena.
    /// Application emission retains its whole-program numeric site IDs.
    unit_reify_sites: Option<HashMap<ExprId, usize>>,
    registration_chunks: Vec<(String, std::ops::Range<usize>)>,
    program: &'a Program,
    demand_roots: bool,
    application_roots: bool,
    /// Whether the output registers its namespaces with the runtime and
    /// switches `*ns*` at each namespace entry. Always below `Advanced`; at
    /// `Advanced` only for a program that reaches reflection.
    register_namespaces: bool,
    needs_host: bool,
    needs_package: bool,
    /// Bundler output binds packages with static imports instead of the registry.
    imports: Option<Vec<PackageImport>>,
    specialized_calls: Option<&'a std::collections::HashMap<ExprId, usize>>,
    /// At `Advanced`: the retained globals, by `GlobalId`.
    retained: Option<&'a [bool]>,
    /// At `Advanced`: devirtualized protocol method calls and their slots.
    direct_methods: Option<&'a std::collections::HashMap<ExprId, String>>,
    /// At `Advanced`: lookups that read a map entry by index.
    entry_lookups: Option<&'a std::collections::HashMap<ExprId, usize>>,
    repeated_updates: Option<&'a crate::mixed_edit_fusion::RepeatedUpdates>,
    keyword_assocs: Option<&'a crate::edit_analysis::KeywordAssocs>,
    cond_edits: Option<&'a crate::cond_edit_fusion::EditCalls>,
    /// Whether types get their static `getBasis` method: below `Advanced`
    /// always, at `Advanced` when the program names it.
    type_basis: bool,
    /// At `Advanced`: the units that install the record methods whose slots
    /// the program names, with the first expression naming one.
    record_methods: &'a [(&'static str, ExprId)],
    /// `Some` at `Advanced`: runtime reads are direct (`rt$add`), and these
    /// replaced core operations read through output-level cells.
    replaced_core: Option<&'a [&'static str]>,
    /// At `Advanced`: whether only multimethods implement `IMultiFn`
    /// ([`Application::lean_multi`]).
    lean_multi: bool,
    /// When `lower_vary_meta` lowered fixed-arity `vary-meta` sites, the shared
    /// immutable-local table ([`Application::vary_meta_mutable_locals`]).
    vary_meta_mutable_locals: Option<&'a [bool]>,
    /// At `Advanced`: whether full `filter` / `remove` are already kept.
    keeps_full_filter: bool,
    keeps_full_remove: bool,
    /// At `Advanced`: `ExprKind::Var` symbol literals hoisted into the constant table.
    pooled_var_symbols: Option<&'a HashSet<NamedLiteralId>>,
    /// At `Advanced`: `ExprKind::Var` expressions eligible for `constVar`.
    const_vars: Option<&'a HashSet<ExprId>>,
    /// The output-level cells used so far: the core runtime name and the
    /// direct read that initializes `core$<name>`.
    core_cells: Vec<(&'static str, RuntimeName)>,
    /// `Some` at `Advanced`: literal keywords and symbols read table constants.
    constants: Option<ConstantTable<'a, 's>>,
    output: String,
    indent: usize,
    captures: Vec<(LocalId, RecurTargetId)>,
    reify_captures: Vec<(LocalId, RecurTargetId)>,
    reify_receivers: Vec<RecurTargetId>,
    capture_resets: Vec<RecurTargetId>,
    field_resets: Vec<RecurTargetId>,
    /// Immutable locals known to satisfy `typeof local !== "function"` in the
    /// active scope (`implements? IWithMeta` branch or non-function `let`
    /// binding), matching `crate::application::lower_vary_meta`.
    non_fn_locals: Vec<LocalId>,
    /// Whether this emission emitted any raw `js*` template.
    has_raw_js: bool,
    /// Below `Advanced`: whether any emitted expression requires the runtime.
    needs_runtime: bool,
    // Upstream return-context def exits before its following test-property write.
    returned_definition: Option<ExprId>,
    /// Whether the innermost function being written is an `^:async` method,
    /// where a function the emitter wraps around expressions that `await` is
    /// an awaited `async` one ([`Emitter::iife_open`]).
    asynchronous: bool,
    /// Whether the innermost function being written is such an awaited
    /// wrapper, whose `return`s box their value ([`Emitter::return_open`]).
    boxed_return: bool,
    /// The operand locals of the innermost function being written, or `None`
    /// in code that may run apart from its function's evaluation (a thunk the
    /// emitter writes, such as a Var's), where a protocol call evaluates its
    /// operands as an applied arrow's arguments instead.
    operands: Option<Operands>,
    /// At `Advanced`: the type or `reify` method whose receiver is the `this`
    /// of the function being written, so that its field reads read `this`
    /// rather than its `self<n>` alias ([`Emitter::method_body`]).
    this_target: Option<RecurTargetId>,
    /// The methods written with a [`Emitter::this_target`] whose `self<n>`
    /// alias a nested function reads, so that they declare it.
    self_aliases: Vec<RecurTargetId>,
    /// The explicit receivers of those methods, innermost last, each with
    /// whether the output names it, so that its method assigns it `this`.
    receivers: Vec<(LocalId, bool)>,
    /// At `Advanced`: the dispatcher global of each program protocol method,
    /// by key ([`Emitter::defined_dispatcher`]), built on first use or shared.
    dispatchers: Dispatchers<'a, 's>,
    raw_segments: Vec<std::ops::Range<usize>>,
    /// Every runtime name written so far, the roots of an `Advanced` slice.
    runtime: RuntimeRoots,
    /// The callee being written of a plain `.call(null, ...)` of a core
    /// operation the program may replace, whose output-level cell the call
    /// reads without passing its value on ([`Emitter::runtime_read`]).
    cell_callee: Option<ExprId>,
    /// The innermost expression being emitted, to which runtime reads are attributed.
    site: Option<ExprId>,
    /// The protocol operand of the last `satisfies?` or `implements?` of a
    /// core protocol emitted, whose read does not escape
    /// ([`Emitter::escaped_dispatcher`]).
    protocol_operand: Option<ExprId>,
    /// The target of the last `extend-type` emitted when it is a runtime
    /// class the program never assigns (`PersistentTreeSet`), whose read
    /// makes no value of the class ([`NameUse::Extend`]).
    extended_class: Option<ExprId>,
    /// At `Advanced`: the program's inferred types (`crate::inference`).
    inference: Option<&'a Inference>,
    /// At `Advanced`: direct calls and method entries (`crate::call_shapes`).
    shapes: Option<&'a CallShapes>,
    /// Whether the output calls the prelude's `truth`.
    truth_used: bool,
    /// `defrecord` `defineType(...)` sites in `output` eligible for post-body
    /// `record_kit` splicing (`Advanced`, single-file).
    record_kit_sites: Vec<RecordKitSite>,
    /// Same, for `defrecord` definitions inside hoisted methods written into
    /// `constants.declarations`.
    constant_record_kit_sites: Vec<RecordKitSite>,
    /// With a source map: where the text of each expression starts
    /// ([`Emitter::mark`]), and the functions' and names' positions.
    marks: Option<Marks>,
    /// With a source map: the marks of the constant table, by offset in
    /// its declarations.
    constant_marks: Vec<Mark>,
    /// With a source map: the names of functions ([`FunctionNames`]).
    function_names: Option<&'s FunctionNames<'a>>,
    /// In a chunked build, the chunk being written and what the chunks
    /// share ([`chunked`]).
    chunks: Option<chunked::Chunks<'s>>,
    /// At `Advanced`: what each expression's evaluation reads or creates,
    /// by `ExprId`, as [`Emitter::scope_flags`] computes it on first use or
    /// reads from shared precomputed tables.
    scope_flags: ScopeFlags<'s>,
    /// Active `LocalId -> operand_index` map for value-position `let`s
    /// currently being written ([`Emitter::hoisted_let`]), paired with
    /// [`Emitter::operand_undo`] for O(1) lookup and O(active) memory.
    operand_locals: HashMap<LocalId, u32>,
    /// Undo log of `(LocalId, previous_operand)` entries pushed by
    /// [`Emitter::hoisted_let`] and drained on exit.
    operand_undo: Vec<(LocalId, Option<u32>)>,
    /// The number of labeled statements being written in the function
    /// being written, which numbers their labels: blocks of lifted
    /// expressions ([`Emitter::lifted`]) and, at `Advanced`, loops
    /// ([`Emitter::iteration`]).
    lifts: usize,
    /// At `Advanced`, active `(RecurTargetId, label)` stack for enclosing
    /// loops being written ([`Emitter::iteration`]), which their `recur`s
    /// continue.
    loop_labels: Vec<(RecurTargetId, u32)>,
    /// The lifted first operand of the statement being written and the
    /// operand local that holds its value ([`Emitter::lift_head`]).
    substitute: Option<(ExprId, usize)>,
    /// Whether the statement being written has read [`Emitter::substitute`].
    substituted: bool,
    /// By `LocalId`, then one more entry: whether something may assign the
    /// local once bound ([`Emitter::stable_local`]), built on first use by
    /// an application's emission or shared across parallel slices.
    assignable_locals: LocalFlags<'s>,
    /// Locals passed directly to `js*` templates, so their declarations emit
    /// `let` instead of `const` ([`Emitter::js_exposed_local`]).
    js_exposed_locals: JsExposedLocals<'s>,
    /// Root expression when emitting a compile-time or standalone interactive
    /// unit whose `Program` retains an unrelated frozen prefix.
    unit_root: Option<ExprId>,
    /// At `Advanced` in a single file: the compiler names of the globals
    /// (and method entries, `g3_1`) that a statement of the program's own
    /// function declares where it defines them, `var g3 = ...;`, so that
    /// the declarations up front leave them out ([`Emitter::declared_def`]);
    /// `None` where every global is declared up front.
    declared_in_place: Option<HashSet<String>>,
    /// Whether the statement about to be written is one of the program's
    /// own function: a form of the program's `do`, or of a `let` block
    /// there, outside any function, loop or `try` the emitter writes around
    /// it, where a `var` declares a global for the whole program.
    top_statement: bool,
    /// Whether the type definition being written is such a statement, whose
    /// assignments of the type and its factories declare them
    /// ([`Emitter::declared_product`]); `defined_type` takes it, so a type
    /// defined in one of its methods is not.
    declaring_type: bool,
    /// In an interactive/dev unit (`application_roots`), whether emitted code
    /// directly writes or deletes a core protocol method slot by name
    /// (`cljs$core$...$arity$...`), so the dev runtime activates `hostExt`.
    core_method_write: bool,
    /// In an interactive/dev unit (`application_roots`), bitmask of `hostExt`
    /// flags to mark at load because a core protocol or dispatcher escaped as
    /// a first-class JS value (`1` = all, `2` = seq, `4` = print).
    dev_host_ext_flags: u8,
    /// In a dev/interactive unit (`application_roots && !demand_roots`) or a
    /// compile-time unit (`demand_roots && !native_forms`), per-unit hoisted
    /// interned keyword constants (`const k0 = rt.keyword(...);`).
    dev_keywords: Option<DevKeywordPool<'a>>,
}

#[derive(Default)]
struct DevKeywordPool<'a> {
    declarations: String,
    numbers: HashMap<(Option<&'a [u16]>, &'a [u16]), usize>,
}

/// Saved positions in the emitter's buffers before a region that may need
/// declarations inserted ahead of it ([`Emitter::insert`]).
#[derive(Clone, Copy)]
struct InsertPoint {
    output: usize,
    marks: usize,
    raw: usize,
    record_kits: usize,
}

impl InsertPoint {
    fn at(output: usize) -> Self {
        Self {
            output,
            marks: 0,
            raw: 0,
            record_kits: 0,
        }
    }
}

/// A `defrecord` `defineType(...)` call site in `output` (or
/// `constants.declarations`) where a record kit may be spliced after the body
/// pass finishes ([`Emitter::splice_record_kits`]).
struct RecordKitSite {
    /// Byte range to replace: empty `at..at` when `markers` is false, or
    /// `at..at + 4` covering `null` when `markers` is true.
    range: std::ops::Range<usize>,
    /// The `DefType` expression (for `global`, `fields`, and runtime-root
    /// attribution).
    expr: ExprId,
    /// Prefix emitted before the kit: `""`, `", "`, or `", null, "`.
    prefix: &'static str,
    /// Whether the record's global is a sole top-level definition (never
    /// rebound), matching [`Emitter::sole_type`].
    sole: bool,
}

/// Pre-scanned locals passed directly to `js*` templates
/// ([`Emitter::js_exposed_local`]).
enum JsExposedLocals<'a> {
    Pending,
    Shared(&'a [bool]),
    Owned(Vec<bool>),
    Unit(HashSet<LocalId>),
}

/// Pre-scanned or lazily computed per-local boolean flags
/// ([`Emitter::stable_local`]).
enum LocalFlags<'a> {
    Pending,
    Shared(&'a [bool]),
    Owned(Vec<bool>),
}

/// Pre-scanned or lazily computed protocol dispatcher map
/// ([`Emitter::defined_dispatcher`]).
enum Dispatchers<'a, 's> {
    Pending,
    Shared(&'s HashMap<&'a str, GlobalId>),
    Owned(HashMap<&'a str, GlobalId>),
}

/// Pre-scanned or lazily computed per-expression scope flags
/// ([`Emitter::scope_flags`]).
enum ScopeFlags<'a> {
    Pending,
    Shared(&'a [u8]),
    Owned(Vec<u8>),
    Sparse(HashMap<ExprId, u8>),
}

/// What a fresh [`Emitter`] writes for ([`Emitter::new`]).
#[derive(Clone, Copy)]
struct Setup<'a, 's> {
    demand_roots: bool,
    application_roots: bool,
    module: bool,
    mapped: bool,
    application: Option<Application<'a>>,
    direct: Option<&'a [&'static str]>,
    function_names: Option<&'s FunctionNames<'a>>,
    js_exposed_locals: Option<&'s [bool]>,
    unit_root: Option<ExprId>,
    shared_tables: Option<&'s parallel::SharedTables<'a>>,
    constant_slice: Option<usize>,
}

impl<'a, 's> Emitter<'a, 's> {
    #[inline(always)]
    fn note_runtime_expr(&mut self, kind: &ExprKind) {
        if !self.needs_runtime && self.replaced_core.is_none() && expr_reads_runtime(kind) {
            self.needs_runtime = true;
        }
    }

    /// Populate `js_exposed_locals` (and `assignable_locals` when needed or
    /// at `Advanced`) in one linear pass over `program.exprs`.
    fn populate_local_flags(&mut self, need_assignable: bool) {
        let program = self.program;
        let compute_exposed = matches!(self.js_exposed_locals, JsExposedLocals::Pending);
        let compute_assignable = matches!(self.assignable_locals, LocalFlags::Pending)
            && (need_assignable || self.replaced_core.is_some());
        if !compute_exposed && !compute_assignable {
            return;
        }
        let (exposed, assignable) = scan_local_flags(program, compute_exposed, compute_assignable);
        if compute_exposed {
            self.js_exposed_locals = JsExposedLocals::Owned(exposed);
        }
        if compute_assignable {
            self.assignable_locals = LocalFlags::Owned(assignable);
        }
    }

    /// Whether `local` is passed directly to a `js*` template, which may
    /// assign it, so its declaration must use lexical `let` instead of `const`.
    fn js_exposed_local(&mut self, local: LocalId) -> bool {
        if matches!(self.js_exposed_locals, JsExposedLocals::Pending) {
            if let Some(root) = self.unit_root {
                let exposed = scan_unit_js_exposed_locals(self.program, root);
                self.js_exposed_locals = JsExposedLocals::Unit(exposed);
            } else {
                self.populate_local_flags(false);
            }
        }
        match &self.js_exposed_locals {
            JsExposedLocals::Shared(table) => table.get(local.0).copied().unwrap_or(false),
            JsExposedLocals::Owned(table) => table.get(local.0).copied().unwrap_or(false),
            JsExposedLocals::Unit(locals) => locals.contains(&local),
            JsExposedLocals::Pending => unreachable!(),
        }
    }

    /// `"let "` in direct application emission or when `local` is exposed to a
    /// `js*` template, else `"const "`.
    fn local_declaration_keyword(&mut self, local: LocalId) -> &'static str {
        if (self.replaced_core.is_some() && !self.native_forms) || self.js_exposed_local(local) {
            "let "
        } else {
            "const "
        }
    }

    fn insert_point(&self) -> InsertPoint {
        InsertPoint {
            output: self.output.len(),
            marks: self.marks_len(),
            raw: self.raw_segments.len(),
            record_kits: self.record_kit_sites.len(),
        }
    }

    /// Index only the code this native factory can emit. A deferred program's
    /// arenas also contain its frozen definition-time catalog, including other
    /// units' initializers. Global reads demand those units separately; they
    /// are not children of this unit. Explicit Var metadata remains a child.
    /// Cross-unit core writes come from the session's conservative source index
    /// (`SharedCatalog::native_replaced_core`), including later/generated writes.
    fn index_native_unit(&mut self, root: ExprId) {
        let program = self.program;
        let mut pending = vec![root];
        let mut seen = HashSet::new();
        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            match &program.exprs[id.0].kind {
                ExprKind::Call { callee, args }
                    if args.len() == 3
                        && matches!(
                            program.exprs[callee.0].kind,
                            ExprKind::CoreFn(crate::CoreFnId::AddMethod)
                        ) =>
                {
                    self.native_multimethod_arguments.insert(args[2]);
                }
                ExprKind::SetGlobal { target, .. } => self.index_native_core_target(*target),
                ExprKind::Binding { bindings, .. } => {
                    for &(target, _) in bindings {
                        self.index_native_core_target(target);
                    }
                }
                ExprKind::DefType {
                    record,
                    layout,
                    methods,
                    ..
                } => {
                    let native = !Self::mutable_type(*record, layout);
                    let mut targets = self.struct_targets.borrow_mut();
                    for (_, method) in methods {
                        targets.insert(method.target, native);
                    }
                }
                ExprKind::Reify { methods, .. } => {
                    let mut targets = self.struct_targets.borrow_mut();
                    for (_, method) in methods {
                        targets.insert(method.target, false);
                    }
                }
                _ => (),
            }
            visit_children(&program.exprs[id.0].kind, |child| pending.push(child));
        }
    }

    fn index_native_core_target(&mut self, mut target: ExprId) {
        while let ExprKind::Property { receiver, .. } | ExprKind::JsIndex { receiver, .. } =
            self.program.exprs[target.0].kind
        {
            target = receiver;
        }
        if let ExprKind::CoreFn(core) = self.program.exprs[target.0].kind {
            self.native_replaced_core.insert(core.runtime_name());
        }
    }

    /// A fresh emitter of `program` for `setup`, which registers its
    /// namespaces when `register_namespaces`.
    fn new(program: &'a Program, setup: Setup<'a, 's>, register_namespaces: bool) -> Self {
        let Setup {
            demand_roots,
            application_roots,
            module,
            mapped,
            application,
            direct,
            ..
        } = setup;
        let inference = application
            .and_then(|application| application.inference)
            .filter(|_| direct.is_some());
        let shapes = application
            .and_then(|application| application.shapes)
            .filter(|_| direct.is_some());
        Emitter {
            compiler_edit: None,
            compiler_collections: false,
            native_forms: false,
            native_core_bindings: Vec::new(),
            native_replaced_core: HashSet::new(),
            native_protocol_target: None,
            native_multimethod_function: false,
            native_multimethod_arguments: HashSet::new(),
            native_arguments: Default::default(),
            native_temporary: 0,
            native_invoke_temporary: None,
            native_call_member_temporary: None,
            struct_targets: Default::default(),
            native_types: Vec::new(),
            unit_reify_sites: None,
            registration_chunks: Vec::new(),
            program,
            demand_roots,
            application_roots,
            register_namespaces,
            needs_host: false,
            needs_package: false,
            imports: module.then(Vec::new),
            specialized_calls: application.map(|application| application.calls),
            retained: application
                .filter(|_| direct.is_some())
                .map(|application| application.globals),
            direct_methods: application
                .and_then(|application| application.methods)
                .filter(|_| direct.is_some()),
            entry_lookups: application
                .and_then(|application| application.entries)
                .filter(|_| direct.is_some()),
            repeated_updates: application
                .and_then(|a| a.repeated_updates)
                .filter(|calls| direct.is_some() && !calls.is_empty()),
            keyword_assocs: application
                .and_then(|a| a.keyword_assocs)
                .filter(|calls| direct.is_some() && !calls.is_empty()),
            cond_edits: application
                .and_then(|application| application.cond_edits)
                .filter(|calls| direct.is_some() && !calls.is_empty()),
            type_basis: direct.is_none() || application.is_none_or(|application| application.basis),
            record_methods: application
                .filter(|_| direct.is_some())
                .map_or(&[], |application| application.record_methods),
            replaced_core: direct,
            lean_multi: direct.is_some()
                && application.is_some_and(|application| application.lean_multi),
            vary_meta_mutable_locals: direct
                .and_then(|_| application.and_then(|app| app.vary_meta_mutable_locals)),
            keeps_full_filter: direct.is_none()
                || application.is_some_and(|application| application.keeps_full_filter),
            keeps_full_remove: direct.is_none()
                || application.is_some_and(|application| application.keeps_full_remove),
            pooled_var_symbols: direct
                .and_then(|_| application.and_then(|app| app.pooled_var_symbols)),
            const_vars: direct.and_then(|_| application.and_then(|app| app.const_vars)),
            core_cells: Vec::new(),
            constants: direct.map(|_| {
                let slice_id = setup.constant_slice;
                ConstantTable {
                    declarations: String::new(),
                    numbers: HashMap::new(),
                    named: if slice_id.is_some() {
                        NamedConstantMap::Sparse(HashMap::new())
                    } else {
                        NamedConstantMap::Dense(vec![[None; 2]; program.named_literals.len()])
                    },
                    lazy: Vec::new(),
                    composites: 0,
                    functions: 0,
                    classes: match setup.shared_tables {
                        Some(tables) if !tables.constant_classes.is_empty() => {
                            ConstantClasses::Shared(&tables.constant_classes)
                        }
                        _ => ConstantClasses::Owned(vec![
                            ConstantClass::Unknown;
                            program.exprs.len()
                        ]),
                    },
                    hashes: inference
                        .is_some_and(|inference| inference.facts().core_protocols_intact())
                        .then(ConstantHashes::default),
                    slice_id,
                    entries: Vec::new(),
                    next_finalized: 0,
                }
            }),
            output: String::new(),
            indent: 1,
            captures: Vec::new(),
            reify_captures: Vec::new(),
            reify_receivers: Vec::new(),
            capture_resets: Vec::new(),
            field_resets: Vec::new(),
            non_fn_locals: Vec::new(),
            has_raw_js: false,
            needs_runtime: false,
            returned_definition: None,
            asynchronous: false,
            boxed_return: false,
            operands: None,
            this_target: None,
            scope_flags: match setup.shared_tables {
                Some(tables) if !tables.scope_flags.is_empty() => {
                    ScopeFlags::Shared(&tables.scope_flags)
                }
                _ => ScopeFlags::Pending,
            },
            operand_locals: HashMap::new(),
            operand_undo: Vec::new(),
            lifts: 0,
            loop_labels: Vec::new(),
            substitute: None,
            substituted: false,
            assignable_locals: match setup.shared_tables {
                Some(tables) if !tables.assignable_locals.is_empty() => {
                    LocalFlags::Shared(&tables.assignable_locals)
                }
                _ => LocalFlags::Pending,
            },
            js_exposed_locals: match setup.js_exposed_locals.or_else(|| {
                setup
                    .shared_tables
                    .map(|tables| tables.js_exposed_locals.as_slice())
            }) {
                Some(table) => JsExposedLocals::Shared(table),
                None => JsExposedLocals::Pending,
            },
            unit_root: setup.unit_root,
            declared_in_place: None,
            top_statement: false,
            declaring_type: false,
            core_method_write: false,
            dev_host_ext_flags: 0,
            dev_keywords: (application_roots && !demand_roots && direct.is_none())
                .then(DevKeywordPool::default),

            self_aliases: Vec::new(),
            receivers: Vec::new(),
            dispatchers: match setup
                .shared_tables
                .and_then(|tables| tables.dispatchers.as_ref())
            {
                Some(map) => Dispatchers::Shared(map),
                None => Dispatchers::Pending,
            },
            raw_segments: Vec::new(),
            runtime: RuntimeRoots::default(),
            cell_callee: None,
            site: None,
            protocol_operand: None,
            extended_class: None,
            inference,
            shapes,
            truth_used: false,
            record_kit_sites: Vec::new(),
            constant_record_kit_sites: Vec::new(),
            marks: mapped.then(Marks::default),
            constant_marks: Vec::new(),
            function_names: setup.function_names,
            chunks: None,
        }
    }

    /// The registration of the program's namespaces with the runtime, which
    /// runs before its first form (only of those that `registered` names,
    /// when it names them), listing the definitions `retained` keeps; with
    /// `current`, `*ns*` is then the last namespace.
    ///
    /// Of a namespace in `added` the registration lists only the definitions
    /// from its position in the `indexes` on ([`Interactive::added`]), which
    /// the runtime adds to the reader context it has.
    fn registration(
        &mut self,
        registered: Option<&[&str]>,
        added: &[(&str, usize)],
        current: bool,
        retained: impl Fn(usize) -> bool,
        indexes: Option<(&NamespaceGlobals, &HashMap<String, usize>)>,
    ) -> String {
        let namespace_globals = indexes.map(|(globals, _)| globals);
        // Positions are positions in the indexes.
        let added = if namespace_globals.is_some() {
            added
        } else {
            &[]
        };
        let program = self.program;
        let mut registration = String::new();
        let register_namespaces = self.register_namespaces;
        // Group once in global ID order. Looking through every global for
        // every namespace repeats the complete catalog scan in each unit.
        let mut bindings: HashMap<&str, Vec<&str>> = HashMap::new();
        if let (true, Some(registered), Some(index)) =
            (register_namespaces, registered, namespace_globals)
        {
            // Only the registered namespaces' globals, from the index, and of
            // a namespace the unit adds to only those it adds.
            for namespace in registered {
                if bindings.contains_key(*namespace) {
                    continue;
                }
                let from = added_from(added, namespace).unwrap_or(0);
                for id in index
                    .get(*namespace)
                    .into_iter()
                    .flat_map(|ids| ids.tail_from(from))
                {
                    if retained(id.0) {
                        let global = &program.globals[id.0];
                        if !global.unbound {
                            bindings
                                .entry(&global.namespace)
                                .or_default()
                                .push(&global.name);
                        }
                    }
                }
            }
        } else if register_namespaces {
            for (id, global) in program.globals.iter().enumerate() {
                if retained(id) && !global.unbound {
                    bindings
                        .entry(&global.namespace)
                        .or_default()
                        .push(&global.name);
                }
            }
        }
        // The registered namespaces in the program's order: from the
        // positions when a session's unit has them, so that a unit visits
        // only those.
        let selected: Vec<&String> = match (indexes, registered) {
            (Some((_, positions)), Some(registered)) if register_namespaces => {
                let mut found = registered
                    .iter()
                    .filter_map(|namespace| positions.get(*namespace).map(|p| (*p, *namespace)))
                    .collect::<Vec<_>>();
                found.sort_unstable();
                found.dedup();
                found
                    .into_iter()
                    .map(|(position, _)| &program.namespaces[position])
                    .collect()
            }
            _ => program
                .namespaces
                .iter()
                .filter(|namespace| {
                    register_namespaces
                        && registered
                            .is_none_or(|registered| registered.contains(&namespace.as_str()))
                })
                .collect(),
        };
        for namespace in selected {
            let names = bindings
                .get(namespace.as_str())
                .into_iter()
                .flatten()
                .copied();
            if added_from(added, namespace).is_some() {
                self.namespace_registration(&mut registration, namespace, names, None);
                continue;
            }
            let context = program.reader_contexts.get(namespace);
            self.namespace_registration(
                &mut registration,
                namespace,
                names,
                Some(context.map(|context| &**context)),
            );
        }
        if current
            && register_namespaces
            && let Some(namespace) = program.namespaces.last()
        {
            let [current, the_ns, symbol] = [
                RuntimeName::core("currentNs"),
                RuntimeName::core("theNs"),
                RuntimeName::export("symbol"),
            ]
            .map(|name| self.runtime_read(name, None, NameUse::Value));
            writeln!(
                registration,
                "  {current} = {the_ns}({symbol}(null, {}));",
                quoted(namespace)
            )
            .unwrap();
        }
        registration
    }

    /// The statement of `namespace` in a registration: with `context`, its
    /// reader context (`None` for a namespace without one), the definitions
    /// `bindings` and its macros, which replace what the runtime has of the
    /// namespace; without, only the definitions `bindings`, which the
    /// runtime adds to the reader context it has.
    fn namespace_registration<'b>(
        &mut self,
        registration: &mut String,
        namespace: &str,
        bindings: impl Iterator<Item = &'b str>,
        context: Option<Option<&crate::analyzer::RuntimeReaderNamespace>>,
    ) {
        let demand_roots = self.demand_roots;
        let registration_start = registration.len();
        let previous = std::mem::take(&mut self.output);
        self.string_units(&namespace.encode_utf16().collect::<Vec<_>>());
        let literal = std::mem::replace(&mut self.output, previous);
        let register = self.runtime_read(
            RuntimeName::core("registerReaderNamespace"),
            None,
            NameUse::Value,
        );
        let Some(context) = context else {
            writeln!(
                registration,
                "  {register}({literal}, {{bindings: [{}]}}, true);",
                bindings.map(quoted).collect::<Vec<_>>().join(",")
            )
            .unwrap();
            if demand_roots {
                self.registration_chunks
                    .push((namespace.to_owned(), registration_start..registration.len()));
            }
            return;
        };
        writeln!(registration, "  {register}({literal}, {{aliases: [").unwrap();
        if let Some(context) = context {
            for (alias, target) in &context.aliases {
                writeln!(registration, "    [{}, {}],", quoted(alias), quoted(target)).unwrap();
            }
            registration.push_str("  ], refers: [\n");
            for (local, ns, original) in &context.refers {
                writeln!(
                    registration,
                    "    [{}, {}, {}],",
                    quoted(local),
                    quoted(ns),
                    quoted(original)
                )
                .unwrap();
            }
            writeln!(
                registration,
                "  ], excludes: [{}],",
                context
                    .excludes
                    .iter()
                    .map(|s| quoted(s))
                    .collect::<Vec<_>>()
                    .join(",")
            )
            .unwrap();
        } else {
            registration.push_str("  ],\n");
        }
        writeln!(
            registration,
            "  bindings: [{}]}});",
            bindings
                .map(quoted)
                .chain(
                    context
                        .into_iter()
                        .flat_map(|c| &c.macros)
                        .map(|name| quoted(name))
                )
                .collect::<Vec<_>>()
                .join(",")
        )
        .unwrap();
        if demand_roots {
            self.registration_chunks
                .push((namespace.to_owned(), registration_start..registration.len()));
        }
    }

    /// After the body is written, the runtime units an `Advanced` slice
    /// keeps for what the program names rather than reads (`crate::rta`).
    fn record_application_roots(&mut self, application: Option<Application<'_>>) {
        let Some(application) =
            application.filter(|_| self.replaced_core.is_some() && !self.runtime.is_empty())
        else {
            return;
        };
        // A host value the program builds may declare core protocols by
        // their masks or markers, which it names (`crate::rta`).
        // A chunked build keeps these units in startup: which chunk names
        // them is not recorded.
        if let Some(chunks) = &mut self.chunks {
            chunks.write_startup();
        }
        for &(unit, site) in application.protocol_declarations {
            self.runtime_root(RuntimeName::direct(unit, None), Some(site), NameUse::Keep);
        }
        // ... and read by name what the runtime's `Loadable` has as a
        // deftype would, which its effects add once these units are kept.
        for &(unit, site) in application.loadable_members {
            self.runtime_root(RuntimeName::direct(unit, None), Some(site), NameUse::Keep);
        }
        // Only code naming them reads the upstream fields and methods of the
        // runtime's types and their statics, so an `Advanced` slice keeps each
        // only then: each one it names keeps the effects defining it
        // (light-cljs-1077).
        for &(unit, site) in application.member_units {
            self.runtime_root(RuntimeName::direct(unit, None), Some(site), NameUse::Keep);
        }
        // Likewise the statics' `EMPTY`, which an empty literal reads too
        // (`empty_collection`).
        if let Some(site) = application.type_static {
            self.runtime_root(
                RuntimeName::direct(crate::runtime_slice::TYPE_STATICS_UNIT, None),
                Some(site),
                NameUse::Keep,
            );
        }
        // A core protocol's member the program writes by name may give a
        // runtime class's value a method that only `extend-type`'s lookup
        // reads (`extendedMethod`), as at every other level (light-cljs-1056).
        if let Some(site) = self
            .inference
            .and_then(|inference| inference.facts().core_method_write())
        {
            self.runtime_root(
                RuntimeName::direct("extendType", None),
                Some(site),
                NameUse::Keep,
            );
            // ... or set a runtime class's prototype slot to nil or false,
            // which the lookups then answer by their own paths, by the
            // class (`slotWrites`, light-cljs-1066).
            self.runtime_root(
                RuntimeName::direct("slotWrites", None),
                Some(site),
                NameUse::Keep,
            );
        }
        // Multimethods keep their tables in their atoms where the program
        // could see them or fill one past eight methods.
        if let Some(site) = application.multi_tables {
            self.runtime_root(
                RuntimeName::direct(crate::runtime_slice::MULTI_TABLES_UNIT, None),
                Some(site),
                NameUse::Keep,
            );
        }
    }

    /// Write a runtime read (`rt.keyword`, `rt.core.add`; `rt$keyword`,
    /// `rt$add` at `Advanced`) and record it as a root of the runtime slice.
    /// All emitted runtime reads go through here.
    fn rt(&mut self, name: RuntimeName) {
        self.write_runtime_read(name, NameUse::Value);
    }

    /// Canonical demand units use the name's ordinary spelling. Record the
    /// same use as runtime_read and format directly into the unit. Keep the
    /// live member lookup in the generated JavaScript on every evaluation.
    fn write_runtime_read(&mut self, name: RuntimeName, used: NameUse) {
        if self.demand_roots
            && !self.native_forms
            && !self.application_roots
            && self.replaced_core.is_none()
        {
            self.runtime_root(name, self.site, used);
            write!(self.output, "{name}").unwrap();
        } else {
            let text = self.runtime_read(name, self.site, used);
            self.output.push_str(&text);
        }
    }

    fn keep_edit_batches(&mut self, core: crate::CoreFnId, arity: Option<usize>) {
        match core {
            crate::CoreFnId::Assoc if arity.is_none_or(|n| n >= 6) => {
                self.keep_runtime("assocBatches")
            }
            crate::CoreFnId::Conj if arity.is_none_or(|n| (3..=33).contains(&n)) => {
                self.keep_runtime("conjBatches")
            }
            crate::CoreFnId::Dissoc if arity.is_none_or(|n| n >= 4) => {
                self.keep_runtime("dissocBatches")
            }
            _ => {}
        }
    }

    /// At `Advanced`, keep the unit declaring `binding` in the slice although
    /// the output does not read it: the runtime reaches it through a hook that
    /// its install effect fills in (`typeHooks`).
    fn keep_runtime(&mut self, binding: &'static str) {
        if self.replaced_core.is_some() {
            self.runtime_root(RuntimeName::direct(binding, None), self.site, NameUse::Keep);
        }
    }

    /// Record `name` as a root of the runtime slice
    /// ([`RuntimeRoots::record`]); in a chunked build also as a read of the
    /// chunk or constant being written ([`chunked::Chunks::runtime_root`]).
    fn runtime_root(&mut self, name: RuntimeName, site: Option<ExprId>, used: NameUse) {
        self.runtime.record(name, site, used);
        if let Some(chunks) = &mut self.chunks {
            chunks.runtime_root(name, site, used, false);
        }
    }

    /// [`Emitter::runtime_root`] of a name that startup reads for every
    /// chunk: the initial value of an output-level core cell, which startup
    /// declares.
    fn startup_root(&mut self, name: RuntimeName, site: Option<ExprId>, used: NameUse) {
        self.runtime.record(name, site, used);
        if let Some(chunks) = &mut self.chunks {
            chunks.runtime_root(name, site, used, true);
        }
    }

    /// The spelling of a runtime read attributed to `site`, recorded as a root
    /// with its use. At `Advanced` a core operation resolves through the core
    /// table: to a cell of `coreCells`, to the output-level cell `core$<name>`
    /// when the program may replace the operation, or else to the binding (or
    /// member of one) holding it.
    fn runtime_read(&mut self, name: RuntimeName, site: Option<ExprId>, used: NameUse) -> String {
        if self.native_forms && self.native_multimethod_function {
            self.runtime_root(name, site, used);
            return name
                .to_string()
                .replacen("rt.", "globalThis.__lightNativeRuntime.", 1);
        }
        if self.native_forms
            && name.binding == CORE_HUB
            && let Some(member) = name.member
            && crate::CoreFnId::ALL
                .iter()
                .find(|core| core.runtime_name() == member)
                .is_some_and(|core| core.operation().value == crate::core_operations::Type::FN)
            && !self.replaced(member)
        {
            self.runtime_root(name, site, used);
            if !self.native_core_bindings.contains(&member) {
                self.native_core_bindings.push(member);
            }
            // Unsupported entries are getters that throw on access. Keep
            // that access at its original site, before call operands run.
            return format!("(nativeCore${member} ?? nativeCoreGetter${member}())");
        }
        if self.replaced_core.is_none() {
            if self.application_roots && used == NameUse::Value {
                self.note_dev_host_ext_escape(name, site);
            }
            self.runtime_root(name, site, used);
            return name.to_string();
        }
        let public = match (name.binding, name.member) {
            (CORE_HUB, Some("PersistentHashSet")) => Some("publicHashSet"),
            (CORE_HUB, Some("PersistentArrayMap")) => Some("publicArrayMap"),
            _ => None,
        };
        if let Some(public) = public
            && used != NameUse::Extend
        {
            // The type's public constructor, which only a program naming the
            // type calls (light-cljs-231 for sets, light-cljs-247 for array
            // maps), and not to extend it.
            self.runtime_root(RuntimeName::direct(public, None), site, NameUse::Keep);
        }
        let resolved = match (name.binding, name.member) {
            (CORE_HUB, Some(member)) => match core_reference(member) {
                CoreReference::Cell(cell) => RuntimeName::direct(CORE_CELLS, Some(cell)),
                reference => {
                    let target = match reference {
                        CoreReference::Binding(binding) => RuntimeName::direct(binding, None),
                        CoreReference::Member(binding, member) => {
                            RuntimeName::direct(binding, Some(member))
                        }
                        CoreReference::Cell(_) => unreachable!(),
                    };
                    if self.replaced(member) {
                        // The cell `let core$inc = rt$inc;` holds the value.
                        self.runtime.record(target, site, NameUse::Value);
                        // A chunked build declares the cell in startup, and
                        // the value escapes from the chunks that read the
                        // cell other than to call it.
                        if let Some(chunks) = &mut self.chunks {
                            chunks.runtime_root(target, site, NameUse::Call, true);
                            let used = if self.cell_callee.is_some() && self.cell_callee == site {
                                NameUse::Call
                            } else {
                                used
                            };
                            chunks.runtime_root(target, site, used, false);
                        }
                        self.escaped_dispatcher(target, site, true);
                        if !self.core_cells.iter().any(|(name, _)| *name == member) {
                            self.core_cells.push((member, target));
                        }
                        return format!("core${member}");
                    }
                    target
                }
            },
            (binding, member) => RuntimeName::direct(binding, member),
        };
        self.runtime_root(resolved, site, used);
        if used == NameUse::Value {
            self.escaped_dispatcher(resolved, site, false);
        }
        resolved.to_string()
    }

    /// A core protocol dispatcher read as a value (`(aset -count "object" f)`)
    /// may gain implementations by type as `extend-type` gives them, which only
    /// `extendType` makes the runtime look up (`protocolHooks.external`), so
    /// the slice keeps it. Likewise a core protocol read as a value
    /// (`(aset ICounted "number" true)`) may gain types, which only the hooks
    /// `extendType` installs read (`protocolHooks.satisfies`, light-cljs-251),
    /// except as the operand of `satisfies?` or `implements?` where the program
    /// does not replace them. `startup`: the value is a core cell's, which
    /// startup declares.
    fn escaped_dispatcher(&mut self, name: RuntimeName, site: Option<ExprId>, startup: bool) {
        let manifest = RuntimeManifest::embedded();
        if name.member.is_none()
            && (manifest.is_core_dispatcher(name.binding)
                || manifest.is_core_protocol(name.binding) && site != self.protocol_operand)
        {
            let extend = RuntimeName::direct("extendType", None);
            if startup {
                self.startup_root(extend, site, NameUse::Keep);
            } else {
                self.runtime_root(extend, site, NameUse::Keep);
            }
            // Only core protocols and dispatchers consulted via `hostExt` need
            // to mark `hostExt` escaped when read as first-class values.
            let escaped = if manifest.is_core_protocol(name.binding)
                && site != self.protocol_operand
                && matches!(
                    name.binding,
                    "ICounted"
                        | "ICollection"
                        | "ISeq"
                        | "ISeqable"
                        | "INext"
                        | "IMap"
                        | "ISet"
                        | "IVector"
                        | "IReduce"
                        | "ISequential"
                        | "IList"
                        | "IRecord"
                        | "IPrintWithWriter"
                        | "IComparable"
                        | "IEquiv"
                        | "Fn"
                )
                || matches!(name.binding, "compareProtocol" | "equivProtocol")
            {
                Some("hostExtEscaped")
            } else if matches!(
                name.binding,
                "seqProtocol"
                    | "firstProtocol"
                    | "restProtocol"
                    | "nextProtocol"
                    | "reduceProtocol"
            ) {
                Some("hostExtSeqEscaped")
            } else if name.binding == "prWriter" {
                Some("hostExtPrintEscaped")
            } else {
                None
            };
            if let Some(binding) = escaped {
                let root = RuntimeName::direct(binding, None);
                if startup {
                    self.startup_root(root, site, NameUse::Keep);
                } else {
                    self.runtime_root(root, site, NameUse::Keep);
                }
            }
        }
    }

    /// Whether the program may replace the core operation with this runtime name,
    /// so that `Advanced` output reads it through an output-level cell.
    fn replaced(&self, name: &str) -> bool {
        self.native_replaced_core.contains(name)
            || self
                .replaced_core
                .is_some_and(|replaced| replaced.binary_search(&name).is_ok())
    }

    /// Whether a call of this core operation may be a plain call of its unit
    /// binding, `rt$add(1, 2)`: at `Advanced`, for an operation held by a
    /// binding of its own that the program never replaces and whose value is
    /// a function (the `value` column of src/core_operations.tsv; `INIT` is
    /// not). Members and cells keep `.call(null, ...)`.
    fn known_unit(&self, core: crate::CoreFnId) -> bool {
        self.replaced_core.is_some()
            && core.operation().value == crate::core_operations::Type::FN
            && matches!(
                core_reference(core.runtime_name()),
                CoreReference::Binding(_)
            )
            && !self.replaced(core.runtime_name())
    }

    /// At `Advanced`, the last argument of `protocolMethod` for a method
    /// with these fixed `arities` (receiver included) and no rest arguments,
    /// not extendable through metadata (light-cljs-265): a function that
    /// makes the method's dispatcher from the runtime's `m0` and the slot of
    /// each arity, `m1`, ... The dispatcher calls the receiver's slot with the
    /// receiver as `this`, as the shared path does, where it holds something,
    /// and otherwise gives the call to `m0`, which goes on from that read:
    /// `(m0, m1) => function (r0, a1 = undefined) { return r0 != null &&
    /// r0[m1] != null ? r0[m1](r0, a1) : m0(r0, a1); }`. The receiver test is
    /// upstream's `x != null && x.slot != null`, not optional chaining
    /// (`r0?.[m1] != null`), which took 3.56 against 2.85 ns a call of the
    /// gate's `protocol-on-record` (light-cljs-1022): the chained read joins
    /// the nil branch's `undefined` to the slot's value, which seems to keep
    /// V8 from folding the test of a slot it reads from a record's prototype.
    /// It is a function literal of the
    /// method's own, so that each method's dispatcher keeps call feedback of
    /// its own in the engine. It reads the slot twice to call it, as upstream's
    /// protocol functions do: the call through the property is what lets V8
    /// inline the implementations of a few types, where calling the value read
    /// once (`m2.call(r0, r0)`) took a third longer in the `protocol-dispatch`
    /// workload. The default value keeps the dispatcher's `length` 1. A method
    /// of one arity pads or cuts its arguments to it, as the shared path does;
    /// with several, the argument count selects the slot, and a count that
    /// selects none goes to `m0`.
    fn protocol_fast_path(&mut self, arities: &[usize]) {
        let slots = (1..=arities.len())
            .map(|index| format!(", m{index}"))
            .collect::<String>();
        let widest = arities.iter().copied().max().unwrap_or(1).max(1);
        let parameters = |arity: usize, defaulted: bool| {
            (0..arity)
                .map(|index| match index {
                    0 => "r0".to_owned(),
                    1 if defaulted => "a1 = undefined".to_owned(),
                    _ => format!("a{index}"),
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        write!(
            self.output,
            ", (m0{slots}) => function ({}) {{ ",
            parameters(widest, true)
        )
        .unwrap();
        if let [arity] = arities {
            let arguments = parameters(*arity, false);
            write!(
                self.output,
                "return r0 != null && r0[m1] != null ? r0[m1]({arguments}) : m0({arguments}); }}"
            )
            .unwrap();
            return;
        }
        for (index, arity) in arities.iter().enumerate() {
            if index > 0 {
                self.output.push_str("else ");
            }
            let slot = index + 1;
            write!(
                self.output,
                "if (arguments.length === {arity}) {{ if (r0 != null && r0[m{slot}] != null) return r0[m{slot}]({}); }} ",
                parameters(*arity, false)
            )
            .unwrap();
        }
        self.output.push_str("return m0.apply(null, arguments); }");
    }

    /// Dev-build counterpart of [`Emitter::escaped_dispatcher`]: records when a
    /// `hostExt`-tracked core protocol (outside `satisfies?`/`implements?`) or
    /// core dispatcher is read as a first-class JS value in a dev unit, so
    /// `rt.markHostExt(...)` invalidates the corresponding `hostExt` flags when
    /// the unit loads.
    fn note_dev_host_ext_escape(&mut self, name: RuntimeName, site: Option<ExprId>) {
        let binding = match (name.binding, name.member) {
            (CORE_HUB, Some(member)) => member,
            (binding, None) => binding,
            _ => return,
        };
        self.dev_host_ext_flags |= dev_host_ext_flag(binding, site == self.protocol_operand);
    }

    /// Dev-build variant of [`Emitter::protocol_direct_path`]: spells each
    /// arity's keyed slot name directly (`r0.ns$P$m$arity$2$LKEY`) so V8 uses
    /// a named LoadIC instead of a dynamic keyed lookup, reads the slot once
    /// per dispatch (preserving getter side-effects and custom `.apply`
    /// semantics), and delegates misses to `m0` (`protocolMethod`'s `miss`,
    /// which reads the live Var via its getter so hot reload and late host
    /// `extend-type` still take effect).
    fn protocol_named_fast_path(&mut self, key: &str, arities: &[usize]) {
        let widest = arities.iter().copied().max().unwrap_or(1).max(1);
        let parameters = |arity: usize, defaulted: bool| {
            (0..arity)
                .map(|index| match index {
                    0 => "r0".to_owned(),
                    1 if defaulted => "a1 = undefined".to_owned(),
                    _ => format!("a{index}"),
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        write!(
            self.output,
            ", (m0) => function ({}) {{ ",
            parameters(widest, true)
        )
        .unwrap();
        if let [arity] = arities {
            let slot = crate::rta::protocol_slot(key, *arity);
            let arguments = parameters(*arity, false);
            self.output.push_str("const f = r0 == null ? null : r0");
            self.keyed_member(&slot);
            write!(
                self.output,
                "; return f != null ? (f.apply === Function.prototype.apply ? f.call(r0, {arguments}) : f.apply(r0, [{arguments}])) : m0({arguments}); }}"
            )
            .unwrap();
            return;
        }
        for (index, arity) in arities.iter().enumerate() {
            if index > 0 {
                self.output.push_str("else ");
            }
            let slot = crate::rta::protocol_slot(key, *arity);
            let arguments = parameters(*arity, false);
            write!(
                self.output,
                "if (arguments.length === {arity}) {{ const f = r0 == null ? null : r0"
            )
            .unwrap();
            self.keyed_member(&slot);
            write!(
                self.output,
                "; if (f != null) return f.apply === Function.prototype.apply ? f.call(r0, {arguments}) : f.apply(r0, arguments); }} "
            )
            .unwrap();
        }
        self.output.push_str("return m0.apply(null, arguments); }");
    }

    /// At `Advanced`, the dispatcher of a protocol method of these fixed
    /// `arities`, as [`Emitter::protocol_fast_path`] makes it, written as
    /// the function itself (light-cljs-1069): its slots are named in the
    /// text, and the rest of the dispatch is its `protocolMiss`, which
    /// `protocolMethod` defines on it, read through the method's global,
    /// which nothing assigns ([`Emitter::unassigned_dispatcher`]). No
    /// function is called at load, so V8 compiles none: it compiles the
    /// dispatcher on its first call, as upstream's protocol functions are.
    ///
    /// ```text
    /// function (r0, a1 = undefined) { return r0 != null && r0["ns$P$m$arity$2$LKEY"]
    ///   != null ? r0["ns$P$m$arity$2$LKEY"](r0, a1) : g3["protocolMiss$LKEY"](r0, a1); }
    /// ```
    fn protocol_direct_path(&mut self, global: GlobalId, key: &str, arities: &[usize]) {
        let widest = arities.iter().copied().max().unwrap_or(1).max(1);
        let parameters = |arity: usize, defaulted: bool| {
            (0..arity)
                .map(|index| match index {
                    0 => "r0".to_owned(),
                    1 if defaulted => "a1 = undefined".to_owned(),
                    _ => format!("a{index}"),
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        write!(self.output, ", function ({}) {{ ", parameters(widest, true)).unwrap();
        if let [arity] = arities {
            let slot = crate::rta::protocol_slot(key, *arity);
            let arguments = parameters(*arity, false);
            self.output.push_str("return r0 != null && r0");
            self.keyed_member(&slot);
            self.output.push_str(" != null ? r0");
            self.keyed_member(&slot);
            write!(self.output, "({arguments}) : ").unwrap();
            self.global(global);
            self.keyed_member("protocolMiss$LKEY");
            write!(self.output, "({arguments}); }}").unwrap();
            return;
        }
        for (index, arity) in arities.iter().enumerate() {
            if index > 0 {
                self.output.push_str("else ");
            }
            let slot = crate::rta::protocol_slot(key, *arity);
            write!(
                self.output,
                "if (arguments.length === {arity}) {{ if (r0 != null && r0"
            )
            .unwrap();
            self.keyed_member(&slot);
            self.output.push_str(" != null) return r0");
            self.keyed_member(&slot);
            write!(self.output, "({}); }} ", parameters(*arity, false)).unwrap();
        }
        self.output.push_str("return ");
        self.global(global);
        self.keyed_member("protocolMiss$LKEY");
        self.output.push_str(".apply(null, arguments); }");
    }

    /// Whether the protocol method dispatcher `global` is a Var nothing
    /// assigns: only its `defprotocol` defines it
    /// ([`crate::inference::Definition::Protocol`]), read where emission
    /// reads globals directly.
    fn unassigned_dispatcher(&self, global: GlobalId) -> bool {
        use crate::inference::Definition;
        let Some(inference) = self.inference else {
            return false;
        };
        !self.demand_roots
            && !self.application_roots
            && matches!(
                inference.facts().definition(global),
                Definition::Protocol(_)
            )
    }

    /// Whether `callee` reads a global that holds a function that reads no
    /// `this`, so that a call of it may be a plain call, `g3(a, 2)`, instead
    /// of `(g3).call(null, a, 2)` (light-cljs-262): at `Advanced`, a
    /// positional or map factory (`->T`, `map->T`), an arrow, or a protocol
    /// method's dispatcher (`protocolMethod` in `src/js_runtime.js`), which
    /// only its `deftype`, `defrecord` or `defprotocol` defines and nothing
    /// assigns (`crate::inference::Definition`), read where inference knows
    /// it is defined: in a later top-level form than its definition. A read
    /// that may run first keeps `.call(null, ...)`, which throws before
    /// evaluating the arguments, as lower levels do.
    fn this_free_global(&self, callee: ExprId) -> bool {
        use crate::inference::{Definition, TypeRole};
        let (Some(inference), ExprKind::Global(global)) =
            (self.inference, &self.program.exprs[callee.0].kind)
        else {
            return false;
        };
        if self.demand_roots
            || self.application_roots
            || self.program.globals[global.0].name.contains('.')
            || inference.ty(callee) != Type::FN
        {
            return false;
        }
        match inference.facts().definition(*global) {
            Definition::Type {
                role: TypeRole::Factory | TypeRole::MapFactory,
                ..
            } => true,
            Definition::Protocol(definition) => matches!(
                &self.program.exprs[definition.0].kind,
                ExprKind::DefProtocol { methods, .. }
                    if methods.iter().any(|method| method.global == *global)
            ),
            _ => false,
        }
    }

    /// The spelling a keyword `case` switches on, or `otherwise` for a value
    /// that is not a keyword: `rt.core.isKeyword(caseValue) ?
    /// rt.core.str(caseValue).slice(1) : otherwise`, and at `Advanced`
    /// `rt$keywordFqn(caseValue)`, which is null for anything else.
    fn keyword_case_name(&mut self, otherwise: &str) {
        if self.constants.is_none() {
            self.rt(RuntimeName::core("isKeyword"));
            self.output.push_str("(caseValue) ? ");
            self.rt(RuntimeName::core("str"));
            write!(self.output, "(caseValue).slice(1) : {otherwise}").unwrap();
        } else if otherwise == "null" {
            self.rt(RuntimeName::export("keywordFqn"));
            self.output.push_str("(caseValue)");
        } else {
            self.output.push('(');
            self.rt(RuntimeName::export("keywordFqn"));
            write!(self.output, "(caseValue) ?? {otherwise})").unwrap();
        }
    }

    /// The number of the table entry for `key`, declaring it on first use:
    /// `initializer` writes the value expression, reading the runtime through
    /// [`Emitter::rt`] as usual (the first site is the one the retention
    /// report names). The entry is eager, or a lazy cell when `lazy` is set;
    /// an existing entry keeps how it was declared. Sites write the entry with
    /// [`Emitter::constant_reference`]. `Advanced` only. With a source map
    /// the initializer maps to the literal `origin`, else to the site.
    fn constant_entry(
        &mut self,
        key: ConstantKey<'a>,
        lazy: bool,
        origin: Option<ExprId>,
        initializer: impl FnOnce(&mut Self),
    ) -> usize {
        let constants = self
            .constants
            .as_ref()
            .expect("constants are hoisted at Advanced");
        if let Some(&number) = constants.numbers.get(&key) {
            return number;
        }
        let site = std::mem::take(&mut self.output);
        let raw = self.raw_segments.len();
        let record_sites = self.record_kit_sites.len();
        let marks = self.marks_len();
        self.mark(origin.or(self.site));
        // A chunked build records the entries the initializer reads.
        let enclosing = self
            .chunks
            .as_mut()
            .map(|chunks| chunks.begin_initializer());
        // A table entry is declared at the top of the output.
        self.without_operands(initializer);
        let initializer = match (&mut self.chunks, enclosing) {
            (Some(chunks), Some(enclosing)) => chunks.end_initializer(enclosing),
            _ => chunked::Initializer::default(),
        };
        debug_assert_eq!(
            self.raw_segments.len(),
            raw,
            "a constant holds raw JavaScript"
        );
        debug_assert_eq!(
            self.record_kit_sites.len(),
            record_sites,
            "a constant defines a record"
        );
        let value = std::mem::replace(&mut self.output, site);
        let number = self.constants.as_ref().unwrap().lazy.len();
        let slice_mode = self.constants.as_ref().unwrap().slice_id.is_some();
        let declared = if slice_mode {
            let entry_marks = self
                .marks
                .as_mut()
                .map_or_else(Vec::new, |m| m.split_off(marks));
            let constants = self.constants.as_mut().unwrap();
            let finalized_order = constants.next_finalized;
            constants.next_finalized += 1;
            constants.entries.push(LocalConstant {
                key: key.clone(),
                lazy,
                value,
                finalized_order,
                marks: entry_marks,
                record_kit_sites: Vec::new(),
            });
            0..0
        } else {
            let declaration = if lazy {
                format!("  let c{number}; const k{number} = () => c{number} ??= ")
            } else {
                format!("  const k{number} = ")
            };
            let at = self.constants.as_ref().unwrap().declarations.len() + declaration.len();
            self.take_marks(marks, at);
            let constants = self.constants.as_mut().unwrap();
            let start = constants.declarations.len();
            writeln!(constants.declarations, "{declaration}{value};").unwrap();
            start..constants.declarations.len()
        };
        let constants = self.constants.as_mut().unwrap();
        constants.composites += usize::from(matches!(key, ConstantKey::Composite { .. }));
        constants.lazy.push(lazy);
        if let Some(chunks) = &mut self.chunks {
            chunks.constant(number, initializer, key.label());
            chunks.declared(number, declared);
        }
        self.constants.as_mut().unwrap().numbers.insert(key, number);
        number
    }

    /// A read of table entry `number`: `k<n>`, or `k<n>()` for a lazy cell
    /// (`k<s>_<n>` in a parallel slice).
    fn constant_reference(&mut self, number: usize) {
        if let Some(chunks) = &mut self.chunks {
            chunks.read_constant(number, self.site);
        }
        let constants = self.constants.as_ref().unwrap();
        let lazy = constants.lazy[number];
        let call = if lazy { "()" } else { "" };
        if let Some(slice_id) = constants.slice_id {
            write!(self.output, "k{slice_id}_{number}{call}").unwrap();
        } else {
            write!(self.output, "k{number}{call}").unwrap();
        }
    }

    /// `rt.keyword(namespace, name)` or `rt.symbol(namespace, name)`.
    fn construct_named(&mut self, literal: NamedLiteralId, symbol: bool) {
        let name = &self.program.named_literals[literal.0];
        if self.native_forms {
            self.output.push_str(if symbol {
                "__rt.formSymbol("
            } else {
                "__rt.formKeyword("
            });
        } else {
            let constructor = if symbol { "symbol" } else { "keyword" };
            self.rt(RuntimeName::export(constructor));
            self.output.push('(');
        }
        if let Some(namespace) = name.namespace {
            self.string(namespace);
        } else {
            self.output.push_str("null");
        }
        self.output.push_str(", ");
        self.string(name.name);
        // No keyword carries its hash, at `Advanced` either: the runtime
        // computes it on the keyword's first `hash` and caches it in its
        // field, as upstream's `-hash` does. Its digits barely compress
        // (light-cljs-1050; docs/value-layout.md, section 7).
        self.output.push(')');
    }

    /// A keyword or quoted symbol literal: a table constant at `Advanced`, a
    /// unit-hoisted constant for keywords in dev builds, else
    /// `rt.keyword(namespace, name)` or `rt.symbol(namespace, name)`.
    fn named_literal(&mut self, literal: NamedLiteralId, symbol: bool) {
        if self.constants.is_none() {
            if !symbol && !self.native_forms && self.dev_keywords.is_some() {
                let entry = &self.program.named_literals[literal.0];
                let key = (
                    entry
                        .namespace
                        .map(|id| self.program.strings[id.0].as_slice()),
                    self.program.strings[entry.name.0].as_slice(),
                );
                let existing = self
                    .dev_keywords
                    .as_ref()
                    .unwrap()
                    .numbers
                    .get(&key)
                    .copied();
                let number = match existing {
                    Some(number) => number,
                    None => {
                        let number = self.dev_keywords.as_ref().unwrap().numbers.len();
                        self.dev_keywords
                            .as_mut()
                            .unwrap()
                            .numbers
                            .insert(key, number);
                        let saved = std::mem::take(&mut self.output);
                        write!(self.output, "  const k{number} = ").unwrap();
                        self.construct_named(literal, false);
                        self.output.push_str(";\n");
                        let decl = std::mem::replace(&mut self.output, saved);
                        self.dev_keywords
                            .as_mut()
                            .unwrap()
                            .declarations
                            .push_str(&decl);
                        number
                    }
                };
                write!(self.output, "k{number}").unwrap();
                return;
            }
            return self.construct_named(literal, symbol);
        }
        let number = self.named_entry(literal, symbol, None);
        self.constant_reference(number);
    }

    /// The table entry of a keyword or quoted symbol literal (`Advanced`).
    fn named_entry(
        &mut self,
        literal: NamedLiteralId,
        symbol: bool,
        origin: Option<ExprId>,
    ) -> usize {
        let constants = self.constants.as_ref().unwrap();
        let existing = match &constants.named {
            NamedConstantMap::Dense(table) => table[literal.0][usize::from(symbol)],
            NamedConstantMap::Sparse(map) => map.get(&(literal, symbol)).copied(),
        };
        if let Some(number) = existing {
            return number;
        }
        let program = self.program;
        let name = &program.named_literals[literal.0];
        let namespace = name.namespace.map(|id| &program.strings[id.0][..]);
        let name = &program.strings[name.name.0][..];
        let key = if symbol {
            ConstantKey::Symbol { namespace, name }
        } else {
            ConstantKey::Keyword {
                namespace,
                name: Cow::Borrowed(name),
            }
        };
        let number = self.constant_entry(key, false, origin, |emitter| {
            emitter.construct_named(literal, symbol)
        });
        let constants = self.constants.as_mut().unwrap();
        match &mut constants.named {
            NamedConstantMap::Dense(table) => {
                table[literal.0][usize::from(symbol)] = Some(number);
            }
            NamedConstantMap::Sparse(map) => {
                map.insert((literal, symbol), number);
            }
        }
        if let Some(hashes) = &mut constants.hashes {
            hashes.named(number, symbol, namespace, name);
        }
        number
    }

    /// At `Advanced`, write a constant collection literal, `with-meta` of
    /// one or `#uuid` literal `id` as a read of its pool entry and return
    /// true; an empty collection reads its singleton. Return false for
    /// anything else, which its site builds.
    fn pooled(&mut self, id: ExprId) -> bool {
        let Some(nodes) = self.constant_nodes(id) else {
            return false;
        };
        let part = self.constant_part(id, nodes >= LAZY_CONSTANT_NODES);
        self.part(part);
        true
    }

    /// The size of `id` when it is a constant the pool hoists (`Advanced`).
    fn constant_nodes(&mut self, id: ExprId) -> Option<u32> {
        let constants = self.constants.as_mut()?;
        let replaced = self.replaced_core.unwrap_or_default();
        match &mut constants.classes {
            ConstantClasses::Owned(classes) => constant_nodes(self.program, replaced, classes, id),
            ConstantClasses::Shared(classes) => match classes[id.0] {
                ConstantClass::Constant(nodes) => Some(nodes),
                ConstantClass::Variable => None,
                ConstantClass::Unknown => unreachable!("precomputed constant_classes"),
            },
        }
    }

    /// The part a constant contributes to its parent, declaring the pool
    /// entries of it and its nested constants bottom-up (hash-consing): equal
    /// subterms are one entry. New entries are lazy cells when `lazy` is set,
    /// so the parts of a lazy constant are built with it.
    fn constant_part(&mut self, id: ExprId, lazy: bool) -> ConstantPart<'a> {
        let program = self.program;
        let kind = &program.exprs[id.0].kind;
        if let Some(empty) = EmptyCollection::of(kind) {
            return ConstantPart::Empty(empty);
        }
        match kind {
            ExprKind::Nil => ConstantPart::Nil,
            ExprKind::Bool(value) => ConstantPart::Bool(*value),
            ExprKind::Number(value) => ConstantPart::Number(if value.is_nan() {
                f64::NAN.to_bits()
            } else {
                value.to_bits()
            }),
            ExprKind::String(string) => ConstantPart::String(&program.strings[string.0]),
            ExprKind::Keyword(literal) => {
                ConstantPart::Entry(self.named_entry(*literal, false, Some(id)))
            }
            ExprKind::Symbol(literal) => {
                ConstantPart::Entry(self.named_entry(*literal, true, Some(id)))
            }
            _ => {
                let (constructor, items) =
                    composite(program, kind).expect("a classified constant is a composite");
                let parts = items
                    .iter()
                    .map(|&item| self.constant_part(item, lazy))
                    .collect::<Box<[_]>>();
                let key = ConstantKey::Composite {
                    constructor,
                    parts: parts.clone(),
                };
                let (mut created, mut hash) = (false, None);
                let number = self.constant_entry(key, lazy, Some(id), |emitter| {
                    created = true;
                    hash = emitter
                        .constants
                        .as_ref()
                        .unwrap()
                        .hashes
                        .as_ref()
                        .and_then(|hashes| hashes.composite_hash(constructor, &parts));
                    // `withMeta` copies its value's hash, a `#uuid` caches its
                    // own, and a vector takes its hash in `vectorFromArray` so
                    // `VectorCell.hash` is initialized in the constructor
                    // without a post-construction field write.
                    let seeded = hash
                        .filter(|_| !matches!(constructor, Composite::WithMeta | Composite::Uuid));
                    let inline_hash = seeded.filter(|_| constructor == Composite::Vector);
                    let wrapped_hash = seeded.filter(|_| constructor != Composite::Vector);
                    if wrapped_hash.is_some() {
                        emitter.rt(RuntimeName::export("hashed"));
                        emitter.output.push('(');
                    }
                    emitter.construct(constructor, parts.len(), inline_hash, |emitter, index| {
                        emitter.part(parts[index]);
                    });
                    if let Some(hash) = wrapped_hash {
                        write!(emitter.output, ", {hash})").unwrap();
                    }
                });
                if let Some(hashes) = &mut self.constants.as_mut().unwrap().hashes
                    && created
                {
                    hashes.composite(number, constructor, parts, hash);
                }
                ConstantPart::Entry(number)
            }
        }
    }

    /// At `Advanced`, build a map or set literal on its key shape, a pooled
    /// [`ConstantKey::Shape`], and return true (light-cljs-220;
    /// docs/advanced-optimization.md, "Constant pool extension points"):
    ///
    /// - a map literal whose keys are distinct constants and whose values are
    ///   not all constants, `rt$arrayMapOfLiteral([k0, v0, k1, v1, ...])` of
    ///   its constant keys and values in turn, which needs no shape
    ///   (light-cljs-1080; before it `rt$mapFromShape(k<n>, [values])`), or
    ///   past 8 entries, where sites call `mapFromArrays`,
    ///   `rt$hashMapFromShape`;
    /// - a set literal whose first members are distinct scalar, keyword or
    ///   symbol constants and whose other members are not all such constants,
    ///   `rt$setFromShape(k<n>, [other members])`, which adds and checks the
    ///   other members in order as `literalSetFromArray` does.
    ///
    /// Values and members are evaluated in order, once each, as before; the
    /// keys need no lookups. Return false for any other literal, which its
    /// site builds. Telling keys apart needs the program's core protocols
    /// intact, as the pool's hashes do (`ConstantHashes`).
    fn shaped(&mut self, id: ExprId) -> bool {
        if self
            .constants
            .as_ref()
            .is_none_or(|constants| constants.hashes.is_none())
        {
            return false;
        }
        let program = self.program;
        match &program.exprs[id.0].kind {
            ExprKind::Map(items) => self.shaped_map(items),
            ExprKind::Set(items) => self.shaped_set(items),
            _ => false,
        }
    }

    /// [`Emitter::shaped`] for the items of a map literal.
    fn shaped_map(&mut self, items: &'a [ExprId]) -> bool {
        let mut lazy = Vec::with_capacity(items.len() / 2);
        for &key in items.iter().step_by(2) {
            let Some(nodes) = self.constant_nodes(key) else {
                return false;
            };
            lazy.push(nodes >= LAZY_CONSTANT_NODES);
        }
        let keys = items
            .iter()
            .step_by(2)
            .zip(&lazy)
            .map(|(&key, &lazy)| self.constant_part(key, lazy))
            .collect::<Box<[_]>>();
        let hashes = self.constants.as_ref().unwrap().hashes.as_ref().unwrap();
        let Some(key_hashes) = keys
            .iter()
            .map(|&key| hashes.part(key))
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        if !hashes.distinct(&keys) {
            return false;
        }
        // At most 8 entries: an array map of one new array of the keys and
        // values in turn, which it keeps, as upstream's literal does, with no
        // shape to copy the keys from at each evaluation (light-cljs-1080).
        // The keys are constants, so the values are still evaluated in
        // order, once each.
        if keys.len() <= 8 {
            let text = self.runtime_read(
                RuntimeName::direct("arrayMapOfLiteral", None),
                self.site,
                NameUse::Call,
            );
            self.output.push_str(&text);
            self.output.push_str("([");
            let values = items.iter().skip(1).step_by(2);
            for (index, (&key, &value)) in keys.iter().zip(values).enumerate() {
                if index > 0 {
                    self.output.push_str(", ");
                }
                self.part(key);
                self.output.push_str(", ");
                self.value(value);
            }
            self.output.push_str("])");
            return true;
        }
        // Past 8 entries the shape also holds the hash trie.
        let shape = ConstantKey::Shape {
            set: false,
            keys: keys.clone(),
        };
        let number = self.constant_entry(shape, lazy.contains(&true), None, |emitter| {
            emitter.rt(RuntimeName::export("hashMapShape"));
            emitter.output.push('(');
            emitter.parts(&keys);
            emitter.output.push_str(", [");
            for (index, hash) in key_hashes.iter().enumerate() {
                if index > 0 {
                    emitter.output.push_str(", ");
                }
                write!(emitter.output, "{hash}").unwrap();
            }
            emitter.output.push_str("])");
        });
        let values = items.iter().skip(1).step_by(2).copied();
        self.shaped_site("hashMapFromShape", number, values);
        true
    }

    /// [`Emitter::shaped`] for the members of a set literal.
    fn shaped_set(&mut self, items: &'a [ExprId]) -> bool {
        let program = self.program;
        let first = items
            .iter()
            .take_while(|item| scalar_constant(&program.exprs[item.0].kind))
            .count();
        // A literal of such constants only is pooled instead.
        if first == 0 || first == items.len() {
            return false;
        }
        let members = items[..first]
            .iter()
            .map(|&member| self.constant_part(member, false))
            .collect::<Box<[_]>>();
        let hashes = self.constants.as_ref().unwrap().hashes.as_ref().unwrap();
        if !hashes.distinct(&members) {
            return false;
        }
        let shape = ConstantKey::Shape {
            set: true,
            keys: members.clone(),
        };
        let number = self.constant_entry(shape, false, None, |emitter| {
            emitter.rt(RuntimeName::export("setShape"));
            emitter.output.push('(');
            emitter.parts(&members);
            emitter.output.push(')');
        });
        self.shaped_site("setFromShape", number, items[first..].iter().copied());
        true
    }

    /// `[part, ...]`.
    fn parts(&mut self, parts: &[ConstantPart<'a>]) {
        self.output.push('[');
        for (index, &part) in parts.iter().enumerate() {
            if index > 0 {
                self.output.push_str(", ");
            }
            self.part(part);
        }
        self.output.push(']');
    }

    /// A site built on shape entry `number`: `rt$<constructor>(k<n>, [items])`.
    fn shaped_site(
        &mut self,
        constructor: &'static str,
        number: usize,
        items: impl Iterator<Item = ExprId>,
    ) {
        self.rt(RuntimeName::export(constructor));
        self.output.push('(');
        self.constant_reference(number);
        self.output.push_str(", [");
        for (index, item) in items.enumerate() {
            if index > 0 {
                self.output.push_str(", ");
            }
            self.value(item);
        }
        self.output.push_str("])");
    }

    /// Write a constant part as an initializer or a site reads it.
    fn part(&mut self, part: ConstantPart<'a>) {
        match part {
            ConstantPart::Nil => self.output.push_str("null"),
            ConstantPart::Bool(value) => self.output.push_str(if value { "true" } else { "false" }),
            ConstantPart::Number(bits) => self.number(f64::from_bits(bits)),
            ConstantPart::String(units) => self.string_units(units),
            ConstantPart::Empty(empty) => self.empty_collection(empty),
            ConstantPart::Entry(number) => self.constant_reference(number),
        }
    }

    /// A number literal.
    fn number(&mut self, value: f64) {
        if value.is_nan() {
            self.output.push_str("NaN");
        } else if value == f64::INFINITY {
            self.output.push_str("Infinity");
        } else if value == f64::NEG_INFINITY {
            self.output.push_str("-Infinity");
        } else {
            write!(self.output, "{value}").unwrap();
        }
    }

    /// The runtime's empty singleton, `rt.core.PersistentVector.EMPTY`
    /// (`rt$PersistentVectorValue.EMPTY` at `Advanced`), which an empty
    /// literal reads at every level instead of allocating.
    fn empty_collection(&mut self, empty: EmptyCollection) {
        if self.native_forms {
            // A native unit builds its empty form; no closure reads the
            // task's runtime object for it.
            self.output.push_str(match empty {
                EmptyCollection::Vector => "__rt.formVector()",
                EmptyCollection::Map => {
                    "__rt.formReaderCollection(__rt.formLiteralMap(__rt.formVector()))"
                }
                EmptyCollection::Set => "__rt.formReaderCollection(__rt.formSet())",
                EmptyCollection::List => "__rt.formList()",
            });
            return;
        }
        let binding = match empty {
            EmptyCollection::Set => Some("PersistentHashSetValue"),
            EmptyCollection::Map => Some("PersistentArrayMapValue"),
            _ => None,
        };
        if let Some(binding) =
            binding.filter(|_| self.replaced_core.is_some() && !self.replaced(empty.core_type()))
        {
            // The type's binding: `#{}` and `{}` do not name the public
            // constructor (`publicHashSet`, `publicArrayMap`).
            self.rt(RuntimeName::direct(binding, None));
        } else {
            self.rt(RuntimeName::core(empty.core_type()));
        }
        if self.replaced_core.is_some() {
            // `EMPTY` is a static, which its type has only where the slice
            // keeps `typeStatics` (light-cljs-247).
            let site = self.site;
            self.runtime_root(
                RuntimeName::direct(crate::runtime_slice::TYPE_STATICS_UNIT, None),
                site,
                NameUse::Keep,
            );
        }
        self.output.push_str(".EMPTY");
    }

    // Quoted #js objects contain only compiler data. Canonicalize their
    // known string keys before emission, preserving JavaScript own-property
    // ordering and last writes, without capturing the task runtime.
    fn native_literal_object_items(&self, items: &[ExprId]) -> Vec<ExprId> {
        let mut positions: std::collections::HashMap<&[u16], usize> =
            std::collections::HashMap::new();
        let mut fields: Vec<(&[u16], ExprId, ExprId)> = Vec::new();
        for [key, value] in items.as_chunks::<2>().0 {
            let ExprKind::String(id) = self.program.exprs[key.0].kind else {
                unreachable!("quoted JS object keys are strings");
            };
            let units = &self.program.strings[id.0][..];
            if units.iter().copied().eq("__proto__".encode_utf16()) {
                continue;
            }
            if let Some(&index) = positions.get(units) {
                fields[index].2 = *value;
            } else {
                positions.insert(units, fields.len());
                fields.push((units, *key, *value));
            }
        }
        let array_index = |units: &[u16]| {
            if units.is_empty() || units.len() > 1 && units[0] == u16::from(b'0') {
                return None;
            }
            let mut index = 0u32;
            for unit in units {
                let digit = unit
                    .checked_sub(u16::from(b'0'))
                    .filter(|digit| *digit < 10)?;
                index = index.checked_mul(10)?.checked_add(u32::from(digit))?;
            }
            (index != u32::MAX).then_some(index)
        };
        fields.sort_by_key(|(units, _, _)| {
            array_index(units).map_or((true, 0), |index| (false, index))
        });
        fields
            .into_iter()
            .flat_map(|(_, key, value)| [key, value])
            .collect()
    }

    /// A call of a composite's runtime constructor with `count` items, which
    /// `item` writes by index: the one construction of both a pooled
    /// constant's initializer and a site that builds its value.
    fn construct(
        &mut self,
        constructor: Composite,
        count: usize,
        inline_hash: Option<i32>,
        mut item: impl FnMut(&mut Self, usize),
    ) {
        let mut items = |emitter: &mut Self, indexes: &mut dyn Iterator<Item = usize>| {
            for (position, index) in indexes.enumerate() {
                if position > 0 {
                    emitter.output.push_str(", ");
                }
                item(emitter, index);
            }
        };
        if self.native_forms
            && count <= NATIVE_CONSTRUCTOR_LIMIT
            && let Some(intrinsic) = match constructor {
                Composite::Vector => Some("formVector"),
                Composite::List => Some("formList"),
                Composite::ArrayMap => Some("formArrayMap"),
                Composite::HashMap => Some("formMap"),
                Composite::Set | Composite::CheckedSet => Some("formSet"),
                Composite::LiteralMap => Some("formLiteralMap"),
                Composite::LiteralSet => Some("formLiteralSet"),
                Composite::WithMeta => Some("cljWithExportedMeta"),
                Composite::Uuid => Some("formCompilerLiteral"),
            }
        {
            // A native unit's literal is the engine's form constructor
            // (light-cljs-477). Map items alternate keys and values.
            if constructor == Composite::HashMap {
                // A hash-map literal evaluates every key before any value
                // (`mapFromArrays`): two flat operand lists, then the map.
                self.output
                    .push_str("__rt.formReaderCollection(__rt.cljZipMap(__rt.formList(");
                items(self, &mut (0..count).step_by(2));
                self.output.push_str("), __rt.formList(");
                items(self, &mut (1..count).step_by(2));
                self.output.push_str(")))");
                return;
            }
            let ordered = matches!(
                constructor,
                Composite::ArrayMap
                    | Composite::Set
                    | Composite::CheckedSet
                    | Composite::LiteralMap
                    | Composite::LiteralSet
            );
            if ordered {
                self.output.push_str("__rt.formReaderCollection(");
            }
            // Dynamic set literals reject equal members after every operand
            // has run. Constant literals retain their positional storage.
            let check = match constructor {
                Composite::CheckedSet => Some((count, "Duplicate key")),
                _ => None,
            };
            if let Some((_, message)) = check {
                write!(
                    self.output,
                    "((value, count) => {{ if (__rt.formCount(value) !== count) \
                     throw new Error({message:?}); return value; }})("
                )
                .unwrap();
            }
            write!(self.output, "__rt.{intrinsic}(").unwrap();
            if constructor == Composite::Uuid {
                self.output.push_str("\"uuid\", ");
            }
            let positional = matches!(
                constructor,
                Composite::ArrayMap | Composite::LiteralMap | Composite::LiteralSet
            );
            if positional {
                self.output.push_str("__rt.formVector(");
            }
            items(self, &mut (0..count));
            self.output.push(')');
            if positional {
                self.output.push(')');
            }
            if let Some((expected, _)) = check {
                write!(self.output, ", {expected})").unwrap();
            }
            if ordered {
                self.output.push(')');
            }
            return;
        }
        self.rt(match constructor {
            Composite::Vector => RuntimeName::export("vectorFromArray"),
            Composite::List => RuntimeName::export("listFromArray"),
            // At `Advanced` an array-map literal keeps no hash map.
            Composite::ArrayMap if self.replaced_core.is_some() => {
                RuntimeName::direct("arrayMapFromArray", None)
            }
            Composite::ArrayMap => RuntimeName::export("mapFromArray"),
            Composite::HashMap => RuntimeName::export("mapFromArrays"),
            // ... and a set literal of at most 8 constants keeps no hash set
            // (light-cljs-231).
            Composite::Set if self.replaced_core.is_some() && count <= 8 => {
                RuntimeName::export("arraySetFromArray")
            }
            Composite::Set => RuntimeName::export("setFromArray"),
            Composite::CheckedSet => RuntimeName::export("literalSetFromArray"),
            Composite::LiteralMap => RuntimeName::export("constantMapFromArray"),
            Composite::LiteralSet => RuntimeName::export("constantSetFromArray"),
            // Constant-pool `WithMeta` entries only wrap collection literals
            // and symbols (`constant_nodes`), never functions, so at `Advanced`
            // (when `with-meta` is not replaced) they route through
            // `collectionWithMeta` and avoid retaining `fnWithMeta`/`apply`.
            Composite::WithMeta if self.replaced_core.is_some() && !self.replaced("withMeta") => {
                RuntimeName::direct("collectionWithMeta", None)
            }
            Composite::WithMeta => RuntimeName::core("withMeta"),
            Composite::Uuid => RuntimeName::core("uuid"),
        });
        match constructor {
            Composite::HashMap => {
                self.output.push_str("([");
                items(self, &mut (0..count).step_by(2));
                self.output.push_str("], [");
                items(self, &mut (1..count).step_by(2));
                self.output.push_str("])");
            }
            Composite::WithMeta | Composite::Uuid => {
                self.output.push('(');
                items(self, &mut (0..count));
                self.output.push(')');
            }
            _ => {
                self.output.push_str("([");
                items(self, &mut (0..count));
                self.output.push(']');
                if let Some(hash) = inline_hash {
                    write!(self.output, ", {hash}").unwrap();
                }
                self.output.push(')');
            }
        }
    }

    fn indentation(&mut self) {
        for _ in 0..self.indent {
            self.output.push_str("  ");
        }
    }

    fn local(&mut self, id: LocalId) {
        if let Some(&operand) = self.operand_locals.get(&id) {
            write!(self.output, "operand{operand}").unwrap();
            return;
        }
        for (receiver, named) in &mut self.receivers {
            *named |= *receiver == id;
        }
        write!(self.output, "l{}", id.0).unwrap();
    }

    /// The receiver of the type or `reify` method `target`, whose fields the
    /// code being written reads: `this` directly in its method's function,
    /// else the method's `self<n>` alias of it.
    fn receiver(&mut self, target: RecurTargetId) {
        if self.this_target == Some(target) {
            self.output.push_str("this");
        } else {
            if !self.self_aliases.contains(&target) {
                self.self_aliases.push(target);
            }
            write!(self.output, "self{}", target.0).unwrap();
        }
    }

    fn local_value(&mut self, id: LocalId) {
        if let Some((_, target)) = self.captures.iter().rev().find(|(local, _)| *local == id) {
            for (receiver, named) in &mut self.receivers {
                *named |= *receiver == id;
            }
            write!(self.output, "captures{}.l{}", target.0, id.0).unwrap();
        } else if let Some(target) = self
            .reify_captures
            .iter()
            .rev()
            .find(|(local, _)| *local == id)
            .map(|&(_, target)| target)
            .or_else(|| {
                self.program
                    .field_bindings
                    .get(&id)
                    .map(|&(target, _)| target)
            })
        {
            // A native struct's field is read by its source name
            // (light-cljs-478).
            if self.struct_target(target) && self.program.field_bindings.contains_key(&id) {
                self.output.push_str("__rt.structField(");
                self.receiver(target);
                self.output.push_str(", ");
                let name = self.program.locals[id.0].name.clone();
                self.string_units(&name.encode_utf16().collect::<Vec<_>>());
                self.output.push(')');
                return;
            }
            // A `reify` defines each captured local as a member munged the
            // same way (`mungeMember` in the runtime's `reify`), as a type
            // its fields.
            self.receiver(target);
            self.member(&crate::analyzer::munge_js_member(
                &self.program.locals[id.0].name,
            ));
        } else {
            self.local(id);
        }
    }

    fn global(&mut self, id: GlobalId) {
        let name = &self.program.globals[id.0].name;
        if name.contains('.') {
            self.needs_host = true;
            let path = crate::analyzer::munge_js_path(name);
            self.output.push_str("host(");
            self.property_name(&path[0]);
            self.output.push(')');
            for member in &path[1..] {
                self.member(member);
            }
        } else if self.application_roots {
            self.output.push_str(APPLICATION_ROOTS);
            self.output.push('[');
            let global = &self.program.globals[id.0];
            self.string_units(
                &format!("{}/{}", global.namespace, global.name)
                    .encode_utf16()
                    .collect::<Vec<_>>(),
            );
            self.output.push(']');
        } else if self.demand_roots {
            if self.native_forms {
                // A producer that adopted a catalog without applying it names
                // its registry here until its code reads the public global
                // (light-cljs-590, `lazyAdopt` in src/bbp_runtime.js).
                self.output.push_str("(__rt.cljReadRoot(globalThis.__lightCompilerRootReceiver ?? globalThis.__lightCompilerRoots, globalThis.__lightCompilerRootContext, ");
            } else {
                self.output
                    .push_str("globalThis[\"__lightCompilerRoots\"][");
            }
            let global = &self.program.globals[id.0];
            write_root_name(&mut self.output, &global.namespace, &global.name);
            self.output
                .push_str(if self.native_forms { "))" } else { "]" });
        } else {
            write!(self.output, "g{}", id.0).unwrap();
        }
    }

    /// [`Emitter::product`] at the start of a statement of a type's
    /// definition that assigns it, preceded by `var` where the statement
    /// declares it (`declare`, [`Emitter::declaring_type`]), as
    /// [`Emitter::declared_def`] declares a `def`'s global.
    fn declared_product(&mut self, id: GlobalId, declare: bool) {
        if declare && !self.program.globals[id.0].name.contains('.') {
            self.output.push_str("var ");
            self.declared_in_place
                .as_mut()
                .expect("declarations in place")
                .insert(format!("g{}", id.0));
        }
        self.product(id);
    }

    // Declaration products may be linked while the bundle is initializing.
    // Ordinary value references (including method bodies) still use demand roots.
    fn product(&mut self, id: GlobalId) {
        if self.demand_roots {
            let binding = &self.program.globals[id.0];
            let name = format!("{}/{}", binding.namespace, binding.name)
                .encode_utf16()
                .collect::<Vec<_>>();
            if self.native_forms {
                self.output
                    .push_str("globalThis.__lightCompilerProductTarget(");
                self.string_units(&name);
                self.output.push_str(")[");
            } else {
                self.output
                    .push_str("globalThis.__lightCompilerBundleProducts[");
            }
            self.string_units(&name);
            self.output.push(']');
        } else {
            self.global(id);
        }
    }

    fn compiler_binding(&self, id: ExprId) -> bool {
        self.demand_roots
            && matches!(self.program.exprs[id.0].kind,
            ExprKind::Global(g) if !self.program.globals[g.0].name.contains('.'))
    }

    fn binding_name(&mut self, id: ExprId) {
        let ExprKind::Global(g) = self.program.exprs[id.0].kind else {
            unreachable!()
        };
        let global = &self.program.globals[g.0];
        write_root_name(&mut self.output, &global.namespace, &global.name);
    }

    /// An assignment of the binding `target` writes: `target = value`, or in
    /// a chunk that does not own that binding, a call of the setter its
    /// owner exports, `g7$(value)`, whose value is the assigned value too
    /// (docs/code-splitting.md, "Assignment across chunks").
    fn assignment(&mut self, target: impl FnOnce(&mut Self), value: impl FnOnce(&mut Self)) {
        let start = self.output.len();
        target(self);
        if self
            .chunks
            .as_ref()
            .is_some_and(|chunks| chunks.assigns_through_setter(&self.output[start..]))
        {
            self.output.push_str("$(");
            value(self);
            self.output.push(')');
        } else {
            self.output.push_str(" = ");
            value(self);
        }
    }

    fn assignable(&mut self, id: ExprId) {
        if let ExprKind::JsGlobal(global) = self.program.exprs[id.0].kind {
            let program = self.program;
            if let Some((package, members)) = program.js_globals[global.0].package()
                && self.imports.is_some()
            {
                self.namespace_import(package);
                for member in members {
                    self.member(member);
                }
                return;
            }
            self.output.push_str("globalThis");
            for part in &self.program.js_globals[global.0].path {
                self.member(part);
            }
        } else {
            if let ExprKind::CoreFn(core) = self.program.exprs[id.0].kind {
                debug_assert!(
                    self.replaced_core.is_none()
                        || self.replaced(core.runtime_name())
                        || matches!(core_reference(core.runtime_name()), CoreReference::Cell(_)),
                    "Advanced output assigns `{}` without a cell",
                    core.runtime_name()
                );
            }
            self.value(id);
        }
    }

    /// Bundler output: reference the namespace object of `package`.
    fn namespace_import(&mut self, package: &str) {
        let imports = self.imports.as_mut().expect("bundler output");
        let index = Self::package_import(imports, package);
        imports[index].namespace = true;
        self.output.push_str(&namespace_import_binding(package));
    }

    fn package_import(imports: &mut Vec<PackageImport>, package: &str) -> usize {
        imports
            .iter()
            .position(|import| import.package == package)
            .unwrap_or_else(|| {
                imports.push(PackageImport {
                    package: package.to_owned(),
                    namespace: false,
                    exports: Vec::new(),
                });
                imports.len() - 1
            })
    }

    /// A package registry lookup. Unbundled output checks the registry at each
    /// use; bundler output names the export's import binding directly.
    fn package_reference(&mut self, package: &str, members: &[String]) {
        let Some(imports) = self.imports.as_mut() else {
            self.needs_package = true;
            self.output.push_str("pkg(");
            self.string_units(&package.encode_utf16().collect::<Vec<_>>());
            self.output.push(')');
            for member in members {
                self.member(member);
            }
            return;
        };
        let Some((export, rest)) = members.split_first() else {
            self.namespace_import(package);
            return;
        };
        let index = Self::package_import(imports, package);
        if !imports[index].exports.contains(export) {
            imports[index].exports.push(export.clone());
        }
        self.output.push_str(&named_import_binding(package, export));
        for member in rest {
            self.member(member);
        }
    }

    fn member(&mut self, name: &str) {
        self.output.push('[');
        self.property_name(name);
        self.output.push(']');
    }

    /// `["slot"]` for a protocol slot `crate::rta::protocol_slot` named,
    /// which holds the key's placeholder by construction.
    fn keyed_member(&mut self, slot: &str) {
        self.output.push('[');
        write_string(&mut self.output, slot.encode_utf16(), false);
        self.output.push(']');
    }

    /// `a0, a1, ...`: `count` positional parameters, or the same names as
    /// arguments.
    fn positional_params(&mut self, count: usize) {
        for index in 0..count {
            if index > 0 {
                self.output.push_str(", ");
            }
            write!(self.output, "a{index}").unwrap();
        }
    }

    fn arguments(&mut self, args: &[ExprId]) {
        for (index, &arg) in args.iter().enumerate() {
            if index > 0 {
                self.output.push_str(", ");
            }
            self.value(arg);
        }
    }

    /// This adapter is emitted only for the native compile-time runtime.
    /// It unwraps occurrences and converts nothing else (a native form is
    /// the same object in JavaScript, docs/native-macros.md, light-cljs-558),
    /// rejecting explicit interop with a non-struct form.
    fn interop_value(&mut self, value: ExprId) {
        if self.native_forms {
            self.rt(RuntimeName::export("nativeInterop"));
            self.output.push('(');
            self.value(value);
            self.output.push(')');
        } else {
            self.value(value);
        }
    }

    /// The receiver or an operand of a compiled member read or call, with
    /// the member's name: a non-struct native form is rejected there, except
    /// for `call`/`apply`, which apply a function to its operands.
    fn interop_receiver(&mut self, value: ExprId, member: &str) {
        if self.native_forms {
            self.rt(RuntimeName::export("nativeInterop"));
            self.output.push('(');
            self.value(value);
            self.output.push_str(", ");
            self.string_units(&member.encode_utf16().collect::<Vec<_>>());
            self.output.push(')');
        } else {
            self.value(value);
        }
    }

    /// Whether `callee` is the host `RegExp` constructor, `js/RegExp`.
    fn is_regexp_global(&self, callee: ExprId) -> bool {
        matches!(
            self.program.exprs[callee.0].kind,
            ExprKind::JsGlobal(global)
                if self.program.js_globals[global.0].package().is_none()
                    && self.program.js_globals[global.0].path == ["RegExp"]
        )
    }

    /// The operands of a host call, or of a member call with the member's
    /// name: those of `.call`/`.apply` pass through unchanged.
    fn interop_arguments(&mut self, args: &[ExprId], member: Option<&str>) {
        for (index, &arg) in args.iter().enumerate() {
            if index > 0 {
                self.output.push_str(", ");
            }
            match member {
                Some(member) => self.interop_receiver(arg, member),
                None => self.interop_value(arg),
            }
        }
    }

    /// Whether this emission targets a shared compile-time unit (`emit_runtime_unit`),
    /// executed by both BBP and V8, without changing ordinary application or dev output.
    fn compile_time_opt(&self) -> bool {
        self.demand_roots && !self.native_forms
    }

    /// `(and a b)` or `(or a b)` directly in condition position of a compile-time
    /// unit: `truth((let [t a] (if t b t)))` equals `truth(a) && truth(b)` and
    /// `truth((let [t a] (if t t b)))` equals `truth(a) || truth(b)` for every JS
    /// value whenever `t` is unused in `other` (including implicit `reify`
    /// captures), `other` does not recur outward, and removing the scope changes
    /// no `arguments`, `this` or raw `js*`.
    fn short_circuit_condition(&mut self, id: ExprId) -> Option<(ExprId, ExprId, bool)> {
        let ExprKind::Let { bindings, body } = &self.program.exprs[id.0].kind else {
            return None;
        };
        let (temporary, init, other, and) =
            crate::inference::short_circuit(self.program, bindings, *body)?;
        if recurs_outward(self.program, other) {
            return None;
        }
        let mut pending = vec![other];
        while let Some(node) = pending.pop() {
            match &self.program.exprs[node.0].kind {
                ExprKind::Local(local) if *local == temporary => return None,
                ExprKind::Reify { captures, .. } if captures.contains(&temporary) => return None,
                kind => visit_children(kind, |child| pending.push(child)),
            }
        }
        if self.scope_flags(id) & SCOPE_READ != 0 {
            return None;
        }
        Some((init, other, and))
    }

    /// Inlined Clojure truthiness of a value expression in a compile-time unit
    /// (`value != null && value !== false`). Never promotes a value-position
    /// `BooleanHint` into a JavaScript truth test.
    fn clojure_truth_condition(&mut self, id: ExprId) {
        match self.program.exprs[id.0].kind {
            ExprKind::BooleanHint(value) => {
                self.clojure_truth_condition(value);
            }
            ExprKind::Nil | ExprKind::Bool(false) => {
                self.output.push_str("false");
            }
            ExprKind::Bool(true)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_)
            | ExprKind::Symbol(_) => {
                self.output.push_str("true");
            }
            ExprKind::Local(local)
                if !self.program.field_bindings.contains_key(&local) && self.plain_local(local) =>
            {
                self.output.push('(');
                self.local_value(local);
                self.output.push_str(" != null && ");
                self.local_value(local);
                self.output.push_str(" !== false)");
            }
            _ => {
                if let Some((init, other, and)) = self.short_circuit_condition(id) {
                    self.output.push('(');
                    self.clojure_truth_condition(init);
                    self.output.push_str(if and { " && " } else { " || " });
                    self.clojure_truth_condition(other);
                    self.output.push(')');
                } else if let Some(operands) = self.operands.as_mut() {
                    let operand = operands.live;
                    operands.live = operand + 1;
                    operands.declared = operands.declared.max(operand + 1);
                    write!(self.output, "((operand{operand} = ").unwrap();
                    self.value(id);
                    write!(self.output, ") != null && operand{operand} !== false)").unwrap();
                    self.operands.as_mut().unwrap().live = operand;
                } else {
                    self.truth_open();
                    self.value(id);
                    self.output.push(')');
                }
            }
        }
    }

    /// An `if` test: `truth(test)`, or the test itself when it is a
    /// `BooleanHint` or, at `Advanced`, when its inferred type makes JavaScript
    /// truthiness agree with Clojure's (no number, string or host value).
    /// Compile-time units inline Clojure truthiness without calling the `truth`
    /// closure, preserving single evaluation via operand locals.
    fn condition(&mut self, id: ExprId) {
        if let Some(membership) = self.membership(id) {
            self.membership_value(&membership, true);
        } else if let ExprKind::BooleanHint(value) = self.program.exprs[id.0].kind {
            self.value(value);
        } else if self
            .inference
            .is_some_and(|inference| inference.value(id).truth_is_js())
        {
            self.value(id);
        } else if self.compile_time_opt() {
            self.clojure_truth_condition(id);
        } else {
            self.truth_open();
            self.value(id);
            self.output.push(')');
        }
    }

    /// The opening of a ClojureScript truth test of a value: `truth(`, or in
    /// a native compile-time unit the engine intrinsic `__rt.cljTruth(`.
    fn truth_open(&mut self) {
        if self.native_forms {
            self.output.push_str("__rt.cljTruth(");
        } else {
            self.truth_used = true;
            self.output.push_str("truth(");
        }
    }

    /// At `Advanced`, the operands of `(and a b)` or `(or a b)` that emit as
    /// `(a && b)` or `(a || b)`, and whether it is `and`: the expansion
    /// `(let [t a] (if t b t))` returns the same value when `a`'s type makes
    /// JavaScript truthiness agree with Clojure's and `t` is read only there
    /// (upstream's `and`/`or` pass). In value position the expansion's function
    /// scope goes away, so neither operand may read the enclosing `arguments`
    /// or contain raw JavaScript.
    fn short_circuit(&self, id: ExprId, value: bool) -> Option<(ExprId, ExprId, bool)> {
        let inference = self.inference?;
        let ExprKind::Let { bindings, body } = &self.program.exprs[id.0].kind else {
            return None;
        };
        let (temporary, init, other, and) =
            crate::inference::short_circuit(self.program, bindings, *body)?;
        // A `recur` in the other operand targets an enclosing loop or function
        // and must stay in statement position.
        if recurs_outward(self.program, other) {
            return None;
        }
        if inference.uses(temporary) != 2 || !inference.value(init).truth_is_js() {
            return None;
        }
        if value
            && [init, other]
                .into_iter()
                .any(|id| reads_function_scope(self.program, id))
        {
            return None;
        }
        Some((init, other, and))
    }

    fn short_circuit_value(&mut self, (init, other, and): (ExprId, ExprId, bool)) {
        self.output.push('(');
        self.value(init);
        self.output.push_str(if and { " && " } else { " || " });
        self.value(other);
        self.output.push(')');
    }

    /// `(a op b op ...)`.
    fn infix(&mut self, operator: &str, args: &[ExprId]) {
        self.output.push('(');
        for (index, &arg) in args.iter().enumerate() {
            if index > 0 {
                self.output.push_str(operator);
            }
            self.value(arg);
        }
        self.output.push(')');
    }

    /// `(prefix value suffix)`.
    fn wrapped(&mut self, prefix: &str, value: ExprId, suffix: &str) {
        self.output.push('(');
        self.output.push_str(prefix);
        self.value(value);
        self.output.push_str(suffix);
        self.output.push(')');
    }

    /// Whether reading `id` twice is reading it once: a literal or a local
    /// other than a mutable type field.
    fn repeatable(&self, id: ExprId) -> bool {
        match self.program.exprs[id.0].kind {
            ExprKind::Local(local) => !self.program.field_bindings.contains_key(&local),
            ExprKind::Nil
            | ExprKind::Bool(_)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_) => true,
            _ => false,
        }
    }

    /// A devirtualized protocol method call (`crate::rta`): the receiver's
    /// `slot` called with the receiver as `this` and first argument, as the
    /// dispatcher calls it, `(r)["ns$P$m$arity$2"](r, x)`. Unless reading
    /// every argument twice is reading it once, the arguments are evaluated
    /// first, in order, as for the dispatcher call, each argument that cannot
    /// be read twice, and each local before the last such argument, into an
    /// operand local of the function ([`Operands`]):
    /// `(operand0 = receiver, operand1 = x, operand0["ns$P$m$arity$2"](operand0, operand1))`.
    /// When that is the receiver alone, nothing runs between its evaluation
    /// and the call, which is `(operand0 = receiver)["ns$P$m$arity$2"](operand0, x)`
    /// (light-cljs-262). In code without operand locals the arguments are
    /// those of an applied arrow,
    /// `((r0, a1) => r0["ns$P$m$arity$2"](r0, a1))(receiver, x)`.
    fn direct_method_call(&mut self, slot: &str, args: &[ExprId]) {
        let (receiver, rest) = args
            .split_first()
            .expect("a protocol method takes its receiver");
        // The operand local each argument is read from, if any.
        let mut held: Vec<Option<usize>> = args
            .iter()
            .map(|arg| (!self.repeatable(*arg)).then_some(0))
            .collect();
        let Some(last) = held.iter().rposition(Option::is_some) else {
            self.output.push('(');
            self.value(*receiver);
            self.output.push(')');
            self.keyed_member(slot);
            self.output.push('(');
            self.arguments(args);
            self.output.push(')');
            return;
        };
        // A later argument may assign a local read before it (through a
        // `js*` hole), so such a local is held too.
        for (operand, &arg) in held[..last].iter_mut().zip(args) {
            if matches!(self.program.exprs[arg.0].kind, ExprKind::Local(_)) {
                *operand = Some(0);
            }
        }
        if let Some(operands) = &mut self.operands {
            let base = operands.live;
            let mut next = base;
            for operand in held.iter_mut().flatten() {
                *operand = next;
                next += 1;
            }
            operands.declared = operands.declared.max(next);
            let receiver_only = next == base + 1 && held[0].is_some();
            if receiver_only {
                // A call in the receiver may use the same local: it is done
                // before the assignment.
                write!(self.output, "(operand{base} = ").unwrap();
                self.value(*receiver);
                self.output.push(')');
            } else {
                self.output.push('(');
                for (&arg, operand) in args.iter().zip(&held) {
                    let Some(operand) = *operand else {
                        continue;
                    };
                    // The arguments before this one are held.
                    self.operands.as_mut().unwrap().live = operand;
                    write!(self.output, "operand{operand} = ").unwrap();
                    self.value(arg);
                    self.output.push_str(", ");
                }
                self.operands.as_mut().unwrap().live = base;
                match held[0] {
                    Some(operand) => write!(self.output, "operand{operand}").unwrap(),
                    None => {
                        self.output.push('(');
                        self.value(*receiver);
                        self.output.push(')');
                    }
                }
            }
            self.keyed_member(slot);
            self.output.push('(');
            for (index, (&arg, operand)) in args.iter().zip(&held).enumerate() {
                if index > 0 {
                    self.output.push_str(", ");
                }
                match *operand {
                    Some(operand) => write!(self.output, "operand{operand}").unwrap(),
                    None => self.value(arg),
                }
            }
            self.output.push(')');
            if !receiver_only {
                self.output.push(')');
            }
            return;
        }
        let names = (0..args.len())
            .map(|index| {
                if index == 0 {
                    "r0".to_owned()
                } else {
                    format!("a{index}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        write!(self.output, "(({names}) => r0").unwrap();
        self.member(slot);
        write!(self.output, "({names}))(").unwrap();
        self.value(*receiver);
        for arg in rest {
            self.output.push_str(", ");
            self.value(*arg);
        }
        self.output.push(')');
    }

    /// In a native compile-time unit, write a call of a core operation on
    /// forms as the engine's `__rt` intrinsic and return true
    /// in Goose. The operation runs in the VM, and no closure reaches a mutable
    /// runtime object through it, so helper values built with it publish.
    /// A keyword invocation is `get`. Other calls return false.
    fn native_call(&mut self, callee: ExprId, args: &[ExprId]) -> bool {
        use crate::CoreFnId as C;
        if matches!(
            self.program.exprs[callee.0].kind,
            ExprKind::CoreFn(C::AddMethod)
        ) && args.len() == 3
            && !self.replaced(C::AddMethod.runtime_name())
        {
            self.rt(RuntimeName::core("addMethod"));
            self.output.push('(');
            self.arguments(&args[..2]);
            self.output.push_str(", ");
            let previous = std::mem::replace(&mut self.native_multimethod_function, true);
            self.value(args[2]);
            self.native_multimethod_function = previous;
            self.output.push(')');
            return true;
        }
        let core = match self.program.exprs[callee.0].kind {
            ExprKind::Keyword(_) if matches!(args.len(), 1 | 2) => {
                self.output.push_str(if args.len() == 1 {
                    "__rt.cljGet2("
                } else {
                    "__rt.cljGet("
                });
                self.value(args[0]);
                self.output.push_str(", ");
                self.value(callee);
                if let Some(&default) = args.get(1) {
                    self.output.push_str(", ");
                    self.value(default);
                }
                self.output.push(')');
                return true;
            }
            ExprKind::CoreFn(core) if !self.replaced(core.runtime_name()) => core,
            _ => return false,
        };
        if core == C::Comp && args.is_empty() {
            self.rt(RuntimeName::core("identity"));
            return true;
        }
        if matches!(core, C::Identity | C::Comp | C::Partial) && args.len() == 1 {
            self.value(args[0]);
            return true;
        }
        if args.len() == 1 && self.native_transducer(core) {
            self.output.push('(');
            self.arguments(args);
            self.output.push(')');
            return true;
        }
        if self.native_combinator(core) {
            self.output.push('(');
            self.arguments(args);
            self.output.push(')');
            return true;
        }
        if self.native_numeric_call(core, args) {
            return true;
        }
        if self.native_chain(core, args) {
            return true;
        }
        let kind_test = |kind: &'static str| -> (&'static str, &'static str, bool, &'static str) {
            ("(__rt.formKind(", "formValue", false, kind)
        };
        // Text before the intrinsic, its name, whether a missing default
        // is passed as `null`, and the text after its call.
        let (before, intrinsic, null_default, after) = match (core, args.len()) {
            (C::Count, 1) => ("", "cljCount", false, ""),
            (C::Seq, 1) => ("", "cljSeq", false, ""),
            (C::First, 1) => ("", "cljFirst", false, ""),
            (C::Second, 1) => ("__rt.cljFirst(", "cljNext", false, ")"),
            (C::Rest, 1) => ("", "cljRest", false, ""),
            (C::Next, 1) => ("", "cljNext", false, ""),
            (C::Peek, 1) => ("", "cljPeek", false, ""),
            (C::Cons, 2) => ("", "cljCons", false, ""),
            (C::Nth, 2) => ("", "cljNth", false, ""),
            (C::Nth, 3) => ("", "cljNthOr", false, ""),
            (C::Get, 2) => ("", "cljGet2", false, ""),
            (C::Get, 3) => ("", "cljGet", false, ""),
            (C::Contains, 2) => ("", "cljContains", false, ""),
            (C::Assoc, 3) => ("", "cljAssoc", false, ""),
            (C::Dissoc, 2) => ("", "cljDissoc", false, ""),
            (C::Conj, 2) => ("", "cljConj", false, ""),
            (C::Disj, 2) => ("", "cljDisj", false, ""),
            (C::Meta, 1) => ("", "cljMeta", false, ""),
            (C::WithMeta, 2) => ("", "cljWithExportedMeta", false, ""),
            (C::Equal, 2) => ("", "formEquals", false, ""),
            (C::Hash, 1) => ("", "formHash", false, ""),
            (C::Concat, 0) => ("__rt.cljConcatAll(", "formList", false, ")"),
            (C::Not, 1) => ("(!", "cljTruth", false, ")"),
            (C::Boolean, 1) => ("", "cljTruth", false, ""),
            (C::IsZero, 1) => ("", "cljIsZero", false, ""),
            (C::IsFalse, 1) => ("", "cljIsFalse", false, ""),
            (C::IsString, 1) => ("(typeof ", "formValue", false, " === 'string')"),
            (C::Reduced, 1) => ("", "cljReduced", false, ""),
            (C::IsReduced, 1) => ("", "cljIsReduced", false, ""),
            (C::Unreduced, 1) => ("", "cljUnreduced", false, ""),
            (C::EnsureReduced, 1) => {
                self.output
                    .push_str("(x => __rt.cljIsReduced(x) ? x : __rt.cljReduced(x))(");
                self.value(args[0]);
                self.output.push(')');
                return true;
            }
            (C::IsNil, 1) => ("(", "formValue", false, " == null)"),
            (C::IsSome, 1) => ("(", "formValue", false, " != null)"),
            (C::IsEmpty, 1) => ("(", "cljSeq", false, " === null)"),
            (C::IsKeyword, 1) => kind_test(") === \"keyword\")"),
            (C::IsSymbol, 1) => kind_test(") === \"symbol\")"),
            (C::IsList, 1) => ("", "cljIsList", false, ""),
            (C::IsColl, 1) => ("", "cljIsColl", false, ""),
            (C::IsMapEntry, 1) => ("", "cljIsMapEntry", false, ""),
            (C::IsSequential, 1) => ("", "cljIsSequential", false, ""),
            (C::IsVector, 1) => ("", "cljIsVector", false, ""),
            // A record is a map too (light-cljs-478).
            (C::IsMap, 1) => (
                "((k) => k === \"map\" || k === \"record\")(__rt.formKind(",
                "formValue",
                false,
                "))",
            ),
            (C::IsSet, 1) => kind_test(") === \"set\")"),
            (C::IsSeq, 1) => ("", "cljIsSeq", false, ""),
            // Lazy and chunked sequences (light-cljs-479): what `for` and
            // `doseq` expand to, so that their helper values publish.
            (C::Realized, 1) => ("", "cljRealized", false, ""),
            (C::IsChunkedSeq, 1) => ("", "cljChunkedSeq", false, ""),
            (C::ChunkFirst, 1) => ("", "cljChunkFirst", false, ""),
            (C::ChunkRest, 1) => ("", "cljChunkRest", false, ""),
            (C::ChunkNext, 1) => ("", "cljChunkNext", false, ""),
            (C::ChunkCons, 2) => ("", "cljChunkCons", false, ""),
            (C::Chunk, 1) => ("", "freeze", false, ""),
            (C::NthProtocol, 2) => ("", "cljNth", false, ""),
            (C::NthProtocol, 3) => ("", "cljNthOr", false, ""),
            // The arithmetic `for` and `doseq` count chunks with, as the
            // runtime object's entries compute it on unwrapped operands.
            (C::Less | C::LessEqual | C::Greater | C::GreaterEqual, 2) => {
                let operator = match core {
                    C::Less => " < ",
                    C::LessEqual => " <= ",
                    C::Greater => " > ",
                    _ => " >= ",
                };
                self.output.push_str("(__rt.formValue(");
                self.value(args[0]);
                write!(self.output, "){operator}__rt.formValue(").unwrap();
                self.value(args[1]);
                self.output.push_str("))");
                return true;
            }
            (C::Inc | C::Dec, 1) => {
                self.output.push_str("(__rt.formValue(");
                self.value(args[0]);
                self.output
                    .push_str(if core == C::Inc { ") + 1)" } else { ") - 1)" });
                return true;
            }
            // A chunk buffer is a task-owned vector builder; its capacity
            // operand is evaluated and ignored.
            (C::ChunkBuffer, 1) => {
                self.output.push('(');
                self.value(args[0]);
                self.output.push_str(", __rt.vectorBuilder())");
                return true;
            }
            (C::ChunkAppend, 2) => {
                self.output.push_str("(__rt.builderConj(");
                self.arguments(args);
                self.output.push_str("), null)");
                return true;
            }
            (C::Vector, n) if n <= NATIVE_CONSTRUCTOR_LIMIT => ("", "formVector", false, ""),
            (C::List, n) if n <= NATIVE_CONSTRUCTOR_LIMIT => ("", "formList", false, ""),
            (C::HashSet, n) if n <= NATIVE_CONSTRUCTOR_LIMIT => {
                ("__rt.formReaderCollection(", "formSet", false, ")")
            }
            (C::HashMap, n) if n <= NATIVE_CONSTRUCTOR_LIMIT && n % 2 == 0 => {
                ("__rt.formReaderCollection(", "formMap", false, ")")
            }
            (C::ArrayMap, n) if n <= NATIVE_CONSTRUCTOR_LIMIT && n % 2 == 0 => (
                "__rt.formReaderCollection(__rt.formArrayMap(",
                "formVector",
                false,
                "))",
            ),
            (C::Concat, 2) => ("", "cljConcat", false, ""),
            // `(concat a b c …)`: one flat operand list, so a wide call
            // nests no deeper than a narrow one.
            (C::Concat, n) if n <= NATIVE_CONSTRUCTOR_LIMIT => {
                ("__rt.cljConcatAll(", "formList", false, ")")
            }
            (C::Keyword, 1) => ("", "cljKeyword", false, ""),
            (C::Keyword, 2) => ("", "cljKeywordNs", false, ""),
            (C::Symbol, 1) => ("", "cljSymbol", false, ""),
            (C::Symbol, 2) => ("", "cljSymbolNs", false, ""),
            (C::ListStar, 1) => ("", "cljSeq", false, ""),
            _ => return false,
        };
        self.output.push_str(before);
        write!(self.output, "__rt.{intrinsic}(").unwrap();
        self.arguments(args);
        if null_default {
            self.output.push_str(", null");
        }
        self.output.push(')');
        self.output.push_str(after);
        true
    }

    /// Variadic `conj` and `assoc`, and `list*` of two or more operands
    /// (light-cljs-918): one binary intrinsic a step, `(conj c x y)` as
    /// `cljConj(cljConj(c, x), y)`, `(assoc m k v k2 v2)` as two `cljAssoc`s
    /// and `(list* a b coll)` as `cljCons(a, cljCons(b, coll))`, inside an
    /// arrow function called on the operands, so that every operand is
    /// evaluated before the first step runs, as the runtime's variadic
    /// functions take them. An `assoc` with a key and no value stays the
    /// runtime's (its arity error).
    fn native_chain(&mut self, core: crate::CoreFnId, args: &[ExprId]) -> bool {
        use crate::CoreFnId as C;
        let n = args.len();
        let body = match core {
            C::Conj if n > 2 => {
                (1..n).fold("a0".to_string(), |c, i| format!("__rt.cljConj({c}, a{i})"))
            }
            C::Assoc if n > 3 && n % 2 == 1 => (1..n).step_by(2).fold("a0".to_string(), |m, i| {
                format!("__rt.cljAssoc({m}, a{i}, a{})", i + 1)
            }),
            C::ListStar if n > 1 => (0..n - 1).rev().fold(format!("a{}", n - 1), |s, i| {
                format!("__rt.cljCons(a{i}, {s})")
            }),
            _ => return false,
        };
        self.output.push_str("((");
        self.positional_params(n);
        write!(self.output, ") => {body})(").unwrap();
        self.arguments(args);
        self.output.push(')');
        true
    }

    /// Fixed operands avoid the runtime's rest arrays and reducer callbacks.
    /// Unwrap occurrences at the operator, retaining JavaScript nil, string,
    /// NaN and signed-zero coercion. Wider calls evaluate every operand before
    /// coercing any of them, including a comparison that short-circuits.
    fn native_numeric_call(&mut self, core: crate::CoreFnId, args: &[ExprId]) -> bool {
        use crate::CoreFnId as C;
        let (operator, comparison) = match core {
            C::Add => (" + ", false),
            C::Subtract => (" - ", false),
            C::Multiply => (" * ", false),
            C::Divide => (" / ", false),
            C::Less => (" < ", true),
            C::LessEqual => (" <= ", true),
            C::Greater => (" > ", true),
            C::GreaterEqual => (" >= ", true),
            _ => return false,
        };
        match args {
            [] => match core {
                C::Add => self.output.push('0'),
                C::Multiply => self.output.push('1'),
                _ => return false,
            },
            [arg] => match core {
                C::Add | C::Multiply => self.value(*arg),
                C::Subtract | C::Divide => {
                    self.output.push_str(if core == C::Subtract {
                        "(-__rt.formValue("
                    } else {
                        "(1 / __rt.formValue("
                    });
                    self.value(*arg);
                    self.output.push_str("))");
                }
                _ => self.wrapped("", *arg, ", true"),
            },
            _ => {
                let positional = args.len() > 2;
                let temporary = if positional {
                    self.operands.as_mut().map(|operands| {
                        let base = operands.live;
                        operands.live += args.len();
                        operands.declared = operands.declared.max(operands.live);
                        base
                    })
                } else {
                    None
                };
                if let Some(base) = temporary {
                    self.output.push('(');
                    for (index, &arg) in args.iter().enumerate() {
                        write!(self.output, "operand{} = ", base + index).unwrap();
                        self.value(arg);
                        self.output.push_str(", ");
                    }
                } else if positional {
                    self.output.push_str("((");
                    self.positional_params(args.len());
                    self.output.push_str(") => ");
                }
                self.output.push('(');
                let count = if comparison { args.len() - 1 } else { 1 };
                for pair in 0..count {
                    if pair > 0 {
                        self.output.push_str(" && ");
                    }
                    let operands = if comparison {
                        pair..pair + 2
                    } else {
                        0..args.len()
                    };
                    for (index, arg) in operands.enumerate() {
                        if index > 0 {
                            self.output.push_str(operator);
                        }
                        self.output.push_str("__rt.formValue(");
                        if let Some(base) = temporary {
                            write!(self.output, "operand{}", base + arg).unwrap();
                        } else if positional {
                            write!(self.output, "a{arg}").unwrap();
                        } else {
                            self.value(args[arg]);
                        }
                        self.output.push(')');
                    }
                }
                self.output.push(')');
                if let Some(base) = temporary {
                    self.output.push(')');
                    self.operands.as_mut().unwrap().live = base;
                } else if positional {
                    self.output.push_str(")(");
                    self.arguments(args);
                    self.output.push(')');
                }
            }
        }
        true
    }

    /// Whether `value` is provably not a JavaScript function (`typeof value !==
    /// "function"`), so `with-meta` at `Advanced` (when `cljs.core/with-meta`
    /// is not replaced) may route to `collectionWithMeta` without retaining
    /// `fnWithMeta` and `apply`.
    fn non_function_with_meta(&self, value: ExprId) -> bool {
        if self.replaced_core.is_none() || self.replaced("withMeta") {
            return false;
        }
        let Some(inference) = self.inference else {
            return false;
        };
        if let Some(mutable_locals) = self.vary_meta_mutable_locals
            && crate::application::is_non_fn_with_meta_target(
                self.program,
                inference.facts(),
                mutable_locals,
                &self.non_fn_locals,
                value,
                4,
            )
        {
            return true;
        }
        inference
            .ty(value)
            .intersection(Type::FN.union(Type::HOST))
            .is_never()
    }

    /// Delegate to the shared `implements? IWithMeta` branch guard predicate in
    /// `crate::application` when `vary-meta` lowering ran.
    fn implements_with_meta_local(&self, test: ExprId) -> Option<(LocalId, bool)> {
        let mutable_locals = self.vary_meta_mutable_locals?;
        self.replaced_core?;
        let inference = self.inference?;
        crate::application::implements_with_meta_local(
            self.program,
            inference.facts(),
            mutable_locals,
            test,
        )
    }

    /// Whether a `let` binding `(local, init)` establishes an immutable
    /// non-function local under the shared `crate::application` predicate.
    fn is_non_fn_binding(&self, local: LocalId, init: ExprId) -> bool {
        let Some(mutable_locals) = self.vary_meta_mutable_locals else {
            return false;
        };
        if self.replaced_core.is_none() || mutable_locals.get(local.0).copied().unwrap_or(false) {
            return false;
        }
        let Some(inference) = self.inference else {
            return false;
        };
        crate::application::is_non_fn_with_meta_target(
            self.program,
            inference.facts(),
            mutable_locals,
            &self.non_fn_locals,
            init,
            4,
        )
    }

    /// Whether `cljs.core/vec` calls at `Advanced` may route to `vecDirect`
    /// instead of `vec` (`into(vector(), value)`): `vec` is not replaced, core
    /// protocol slots are runtime-only (so neither `PersistentVector`/
    /// `TransientVector` protocol hooks nor host `Array`/`String`/`nil`
    /// extensions can intercept `vec`), and no program type implements
    /// `IVector`, `IMapEntry`, `IReduce`, or `IIterable`, constructs an
    /// `Eduction` or `ArrayChunk`, calls `-chunked-first`/`-drop-first`/
    /// `.chunk`/`.-chunk`, or lets a `chunk-first`/`chunk` value escape.
    fn direct_vec(&self) -> bool {
        if self.replaced_core.is_none() || self.replaced("vec") {
            return false;
        }
        self.inference.is_some_and(|inference| {
            let facts = inference.facts();
            facts.core_slots_runtime_only()
                && !facts.implements_vector()
                && !facts.implements_map_entry()
                && !facts.implements_reduce()
        })
    }

    /// A transducer factory captures only immutable inputs. Stateful reducers
    /// allocate their cells when applied, on the consuming task, and therefore
    /// cannot publish. Keep the core-value adapters in `bbp_runtime.js` equivalent.
    fn native_transducer(&mut self, core: crate::CoreFnId) -> bool {
        use crate::CoreFnId as C;
        let constructor = match core {
            C::Filter => {
                r#"f => rf => (...a) => {
                if (a.length === 0) return invoke(rf);
                if (a.length === 1) return invoke(rf, a[0]);
                if (a.length === 2) return __rt.cljTruth(invoke(f, a[1])) ? invoke(rf, ...a) : a[0];
                throw new Error('Invalid arity: ' + a.length);
            }"#
            }
            C::Remove => {
                r#"f => rf => (...a) => {
                if (a.length === 0) return invoke(rf);
                if (a.length === 1) return invoke(rf, a[0]);
                if (a.length === 2) return __rt.cljTruth(invoke(f, a[1])) ? a[0] : invoke(rf, ...a);
                throw new Error('Invalid arity: ' + a.length);
            }"#
            }
            // Only nil results are dropped; false is kept.
            C::Keep => {
                r#"f => rf => (...a) => {
                if (a.length === 0) return invoke(rf);
                if (a.length === 1) return invoke(rf, a[0]);
                if (a.length !== 2) throw new Error('Invalid arity: ' + a.length);
                const v = invoke(f, a[1]);
                return __rt.formValue(v) == null ? a[0] : invoke(rf, a[0], v);
            }"#
            }
            C::KeepIndexed => {
                r#"f => rf => {
                let i = -1;
                return (...a) => {
                    if (a.length === 0) return invoke(rf);
                    if (a.length === 1) return invoke(rf, a[0]);
                    if (a.length !== 2) throw new Error('Invalid arity: ' + a.length);
                    const v = invoke(f, ++i, a[1]);
                    return __rt.formValue(v) == null ? a[0] : invoke(rf, a[0], v);
                };
            }"#
            }
            C::MapSeq => {
                r#"f => rf => (...a) => {
                if (a.length < 2) return invoke(rf, ...a);
                return prepare(rf)(a[0], invoke(f, ...a.slice(1)));
            }"#
            }
            C::Mapcat => {
                r#"f => rf => (...a) => {
                if (a.length < 2) return invoke(rf, ...a);
                let result = a[0];
                for (let s = __rt.cljSeq(invoke(f, ...a.slice(1))); s !== null; s = __rt.cljNext(s)) {
                    result = invoke(rf, result, __rt.cljFirst(s));
                    if (__rt.cljIsReduced(result)) return result;
                }
                return result;
            }"#
            }
            C::PartitionAll => {
                r#"n => {
                const count = __rt.formValue(n);
                return rf => {
                    let buffer = __rt.formVector();
                    const flush = result => {
                        const group = buffer; buffer = __rt.formVector();
                        return invoke(rf, result, group);
                    };
                    return (...a) => {
                        if (a.length === 0) return invoke(rf);
                        if (a.length === 1) {
                            const result = __rt.formCount(buffer) === 0 ? a[0] : __rt.cljUnreduced(flush(a[0]));
                            return invoke(rf, result);
                        }
                        if (a.length !== 2) throw new Error('Invalid arity: ' + a.length);
                        buffer = __rt.formConj(buffer, a[1]);
                        return __rt.formCount(buffer) === count ? flush(a[0]) : a[0];
                    };
                };
            }"#
            }
            C::PartitionBy => {
                r#"f => rf => {
                const none = __rt.formKeyword('cljs.core', 'none');
                let buffer = __rt.formVector(), prior = none;
                const flush = result => {
                    const group = buffer; buffer = __rt.formVector();
                    return invoke(rf, result, group);
                };
                return (...a) => {
                    if (a.length === 0) return invoke(rf);
                    if (a.length === 1) {
                        const result = __rt.formCount(buffer) === 0 ? a[0] : __rt.cljUnreduced(flush(a[0]));
                        return invoke(rf, result);
                    }
                    if (a.length !== 2) throw new Error('Invalid arity: ' + a.length);
                    const previous = prior, key = invoke(f, a[1]); prior = key;
                    if (__rt.formEquals(previous, none) || __rt.formEquals(previous, key)) {
                        buffer = __rt.formConj(buffer, a[1]); return a[0];
                    }
                    const result = flush(a[0]);
                    if (!__rt.cljIsReduced(result)) buffer = __rt.formConj(buffer, a[1]);
                    return result;
                };
            }"#
            }
            _ => return false,
        };
        self.output
            .push_str("((prepare) => { const invoke = (f, ...a) => prepare(f)(...a); return (");
        self.output.push_str(constructor);
        self.output.push_str("); })(");
        self.native_prepare_invoke();
        self.output.push(')');
        true
    }

    /// Pure function constructors: their closures capture native persistent
    /// vectors, never the rest arrays or the task's runtime object. Keep the
    /// core-value adapters in `bbp_runtime.js` equivalent. Calls inside these
    /// closures still run on the task VM and may park at a helper dependency.
    fn native_combinator(&mut self, core: crate::CoreFnId) -> bool {
        use crate::CoreFnId as C;
        let constructor = match core {
            C::Identity => "x => x",
            C::Constantly => "x => (...a) => x",
            C::Complement => "f => (...a) => !__rt.cljTruth(invoke(f, ...a))",
            C::Comparator => {
                "f => (x, y) => __rt.cljTruth(invoke(f, x, y)) ? -1 : __rt.cljTruth(invoke(f, y, x)) ? 1 : 0"
            }
            C::Comp => {
                r#"(...fs) => {
                const n = fs.length;
                if (n === 0) return x => x;
                if (n === 1) return fs[0];
                const functions = fs.reduce((v, f) => __rt.formConj(v, f), __rt.formVector());
                return (...a) => {
                    let r = invoke(__rt.formNth(functions, n - 1), ...a);
                    for (let i = n - 2; i >= 0; i--) r = invoke(__rt.formNth(functions, i), r);
                    return r;
                };
            }"#
            }
            C::Partial => {
                r#"(...supplied) => {
                const f = supplied[0];
                if (supplied.length === 1) return f;
                const prefix = supplied.length === 0 ? __rt.formVector(undefined, undefined, undefined)
                    : supplied.slice(1).reduce((v, x) => __rt.formConj(v, x), __rt.formVector());
                return (...a) => {
                    const args = [];
                    for (let i = 0, n = __rt.formCount(prefix); i < n; i++) args.push(__rt.formNth(prefix, i));
                    return invoke(f, ...args, ...a);
                };
            }"#
            }
            C::Juxt => {
                r#"(...fs) => {
                const functions = fs.length === 0 ? __rt.formVector(undefined, undefined, undefined) : fs.reduce((v, f) => __rt.formConj(v, f), __rt.formVector());
                return (...a) => {
                    let result = __rt.formVector();
                    for (let i = 0, n = __rt.formCount(functions); i < n; i++) result = __rt.formConj(result, invoke(__rt.formNth(functions, i), ...a));
                    return result;
                };
            }"#
            }
            C::Fnil => {
                r#"(f, ...ds) => {
                const n = ds.length;
                if (n < 1 || n > 3) throw new Error('Invalid arity: ' + (n + 1));
                const defaults = ds.reduce((v, x) => __rt.formConj(v, x), __rt.formVector());
                return (...a) => {
                    // The legacy callable's missing fixed arity takes its
                    // variadic branch with three undefined operands.
                    if (a.length < (n === 1 ? 1 : 2)) a.length = 3;
                    for (let i = 0; i < n && i < a.length; i++) if (__rt.formValue(a[i]) == null) a[i] = __rt.formNth(defaults, i);
                    return invoke(f, ...a);
                };
            }"#
            }
            _ => return false,
        };
        // This small invocation adapter has the runtime's callable-collection
        // semantics. It captures no runtime object and preserves occurrences.
        self.output.push_str("((invoke) => (");
        self.output.push_str(constructor);
        self.output.push_str("))((f, ...a) => ");
        self.native_prepare_invoke();
        self.output.push_str("(f)(...a))");
        true
    }

    fn lowered_call(&mut self, callee: ExprId, args: &[ExprId]) -> bool {
        let Some(inference) = self.inference else {
            return false;
        };
        match self.program.exprs[callee.0].kind {
            // `(:k m)` is the runtime's own `get` of the keyword, whether or
            // not the program replaces `cljs.core/get` ([`Self::keyword_get`]).
            ExprKind::Keyword(literal) => match args {
                [receiver] => {
                    self.field_read(inference, *receiver, literal)
                        || self.site_call(inference, crate::CoreFnId::Get, &[*receiver, callee])
                }
                [receiver, not_found] => self.site_call(
                    inference,
                    crate::CoreFnId::Get,
                    &[*receiver, callee, *not_found],
                ),
                _ => false,
            },
            ExprKind::CoreFn(core) if !self.replaced(core.runtime_name()) => {
                self.lowered_core_call(inference, core, args)
            }
            _ => false,
        }
    }

    fn lowered_core_call(
        &mut self,
        inference: &Inference,
        core: crate::CoreFnId,
        args: &[ExprId],
    ) -> bool {
        use crate::CoreFnId as C;
        // Operations whose runtime definition is a JavaScript operator on its
        // arguments (src/js_runtime.js): a call with these many arguments is
        // that operator, whatever the argument types.
        let comparison = match core {
            C::Less => Some(" < "),
            C::LessEqual => Some(" <= "),
            C::Greater => Some(" > "),
            C::GreaterEqual => Some(" >= "),
            _ => None,
        };
        // The variadic bit operations (light-cljs-1020): two arguments are the
        // operator, and the runtime folds wider calls from the left
        // (`numericFold`), as these left-associative operators group. The
        // runtime reads every argument before it coerces any, and a coercion
        // runs code (`valueOf`), so a wider call is the operators only when
        // its later operands read the same value after that code
        // ([`Emitter::pure_operand`]: no parameter or local a `js*` hole may
        // assign).
        let bitwise = match core {
            C::BitAnd => Some(" & "),
            C::BitOr => Some(" | "),
            C::BitXor => Some(" ^ "),
            C::BitAndNot => Some(" & ~"),
            _ => None,
        };
        match (core, args) {
            (C::Distinct, [] | [_]) if inference.facts().core_slots_runtime_only() => {
                self.write_runtime_read(RuntimeName::direct("distinctKeys", None), NameUse::Call);
                self.output.push('(');
                self.arguments(args);
                self.output.push(')');
            }
            (C::Add, []) => self.output.push('0'),
            (C::Multiply, []) => self.output.push('1'),
            (C::Add | C::Multiply, [value]) => self.value(*value),
            (C::Add, _) => self.infix(" + ", args),
            (C::Multiply, _) => self.infix(" * ", args),
            (C::Subtract, [value]) => self.wrapped("- ", *value, ""),
            (C::Subtract, [_, _, ..]) => self.infix(" - ", args),
            (C::Divide, [value]) => self.wrapped("1 / ", *value, ""),
            (C::Divide, [_, _, ..]) => self.infix(" / ", args),
            (C::Inc, [value]) => self.wrapped("", *value, " + 1"),
            (C::Dec, [value]) => self.wrapped("", *value, " - 1"),
            (_, [value]) if comparison.is_some() => self.wrapped("", *value, ", true"),
            (_, [_, _]) if comparison.is_some() => self.infix(comparison.unwrap(), args),
            // A chain compares neighbors, short-circuiting like the runtime's
            // loop, which reads each argument once.
            (_, [_, _, _, ..])
                if comparison.is_some() && args.iter().all(|arg| self.repeatable(*arg)) =>
            {
                self.output.push('(');
                for (index, pair) in args.windows(2).enumerate() {
                    if index > 0 {
                        self.output.push_str(" && ");
                    }
                    self.value(pair[0]);
                    self.output.push_str(comparison.unwrap());
                    self.value(pair[1]);
                }
                self.output.push(')');
            }
            (_, [_, _]) if bitwise.is_some() => self.infix(bitwise.unwrap(), args),
            (_, [_, _, rest @ ..])
                if bitwise.is_some() && rest.iter().all(|arg| self.pure_operand(*arg)) =>
            {
                self.infix(bitwise.unwrap(), args)
            }
            // The fixed-arity bit operations, as their runtime definitions
            // write them.
            (C::BitNot, [value]) => self.wrapped("~", *value, ""),
            (C::BitShiftLeft, [_, _]) => self.infix(" << ", args),
            (C::BitShiftRight, [_, _]) => self.infix(" >> ", args),
            (C::UnsignedBitShiftRight | C::BitShiftRightZeroFill, [_, _]) => {
                self.infix(" >>> ", args)
            }
            (C::BitClear | C::BitFlip | C::BitSet | C::BitTest, [value, bit]) => {
                let (before, operator, after) = match core {
                    C::BitClear => ("(", " & ~(1 << ", "))"),
                    C::BitFlip => ("(", " ^ (1 << ", "))"),
                    C::BitSet => ("(", " | (1 << ", "))"),
                    _ => ("((", " & (1 << ", ")) !== 0)"),
                };
                self.output.push_str(before);
                self.value(*value);
                self.output.push_str(operator);
                self.value(*bit);
                self.output.push_str(after);
            }
            // `array` is `(...args) => args`: a fresh array of the evaluated
            // arguments in order, which a literal also is (light-cljs-1021).
            // The literal's elements keep their kind (small integers, say),
            // where a rest parameter's are generic.
            (C::Array, _) => {
                self.output.push('[');
                self.arguments(args);
                self.output.push(']');
            }
            (C::Identical, [_, _]) => self.infix(" === ", args),
            (C::IsNil, [value]) => self.wrapped("", *value, " == null"),
            (C::IsSome, [value]) => self.wrapped("", *value, " != null"),
            (C::IsTrue, [value]) => self.wrapped("", *value, " === true"),
            (C::IsFalse, [value]) => self.wrapped("", *value, " === false"),
            (C::ALength, [value]) => self.wrapped("(", *value, ").length"),
            (C::IsZero, [value]) => self.wrapped("", *value, " === 0"),
            (C::IsPositive, [value]) => self.wrapped("", *value, " > 0"),
            (C::IsNegative, [value]) => self.wrapped("", *value, " < 0"),
            // Typed lowerings. `not` is `x == null || x === false`.
            (C::Not, [value]) if inference.value(*value).truth_is_js() => {
                self.wrapped("!", *value, "")
            }
            (C::Boolean, [value]) if Type::BOOLEAN.contains(inference.ty(*value)) => {
                self.value(*value)
            }
            (C::Equal | C::NotEqual, [left, right]) => {
                return self.equality(inference, *left, *right, core == C::NotEqual);
            }
            (C::NumericEqual, [_, _])
                if inference.facts().core_protocols_intact()
                    && args
                        .iter()
                        .all(|arg| Type::NUMBER.contains(inference.ty(*arg))) =>
            {
                self.infix(" === ", args)
            }
            // An atom without options has neither metadata nor a validator,
            // so it keeps none of the option parsing (`seqToMap`, `into`).
            (C::Atom, [value]) if !self.replaced(C::AtomType.runtime_name()) => {
                self.output.push_str("new ");
                self.rt(RuntimeName::core(C::AtomType.runtime_name()));
                self.output.push('(');
                self.value(*value);
                self.output.push_str(", null, null, null)");
            }
            (C::Str, _) => return self.str_call(inference, args),
            (C::Count, [value]) => {
                return self.count(inference, *value) || self.site_call(inference, core, args);
            }
            // Only multimethods have `-add-method` where their tables are
            // arrays (`crate::rta`).
            (C::AddMethod, _) if self.lean_multi => {
                self.rt(RuntimeName::direct("addMethodDirect", None));
                self.output.push('(');
                for (index, arg) in args.iter().enumerate() {
                    if index > 0 {
                        self.output.push_str(", ");
                    }
                    self.value(*arg);
                }
                self.output.push(')');
            }
            (C::Nth, [vector, index] | [vector, index, _]) => {
                return self.nth(inference, *vector, *index, args.get(2).copied())
                    || self.site_call(inference, core, args);
            }
            (C::WithMeta, [value, metadata]) if self.non_function_with_meta(*value) => {
                let text = self.runtime_read(
                    RuntimeName::direct("collectionWithMeta", None),
                    self.site,
                    NameUse::Call,
                );
                self.output.push_str(&text);
                self.output.push('(');
                self.value(*value);
                self.output.push_str(", ");
                self.value(*metadata);
                self.output.push(')');
            }
            (C::Vec, [value]) if self.direct_vec() => {
                let text = self.runtime_read(
                    RuntimeName::direct("vecDirect", None),
                    self.site,
                    NameUse::Call,
                );
                self.output.push_str(&text);
                self.output.push('(');
                self.value(*value);
                self.output.push(')');
            }
            (C::Filter, [pred, coll])
                if self.replaced_core.is_some() && !self.keeps_full_filter =>
            {
                let text = self.runtime_read(
                    RuntimeName::direct("filterSeq", None),
                    self.site,
                    NameUse::Call,
                );
                self.output.push_str(&text);
                self.output.push('(');
                self.value(*pred);
                self.output.push_str(", ");
                self.value(*coll);
                self.output.push(')');
            }
            (C::Remove, [pred, coll])
                if self.replaced_core.is_some() && !self.keeps_full_remove =>
            {
                let text = self.runtime_read(
                    RuntimeName::direct("removeSeq", None),
                    self.site,
                    NameUse::Call,
                );
                self.output.push_str(&text);
                self.output.push('(');
                self.value(*pred);
                self.output.push_str(", ");
                self.value(*coll);
                self.output.push(')');
            }
            (C::Satisfies | C::Implements, [protocol, value]) => {
                if let ExprKind::CoreFn(proto) = self.program.exprs[protocol.0].kind
                    && !self.replaced(proto.runtime_name())
                    && inference.facts().core_predicate_mask_only(proto)
                {
                    let entry = match proto {
                        C::ICollection => Some("isCollSite"),
                        C::IList => Some("isListSite"),
                        C::ISequential => Some("isSequentialSite"),
                        C::IVector => Some("isVectorSite"),
                        C::IMap => Some("isMapSite"),
                        C::ISet => Some("isSetSite"),
                        C::IRecord => Some("isRecordSite"),
                        C::IDeref => Some("isDerefSite"),
                        C::ISeq => Some("isSeqSite"),
                        _ => None,
                    };
                    if let Some(entry) = entry {
                        let text = self.runtime_read(
                            RuntimeName::direct(entry, None),
                            self.site,
                            NameUse::Call,
                        );
                        self.output.push_str(&text);
                        self.output.push('(');
                        self.value(*value);
                        self.output.push(')');
                        return true;
                    }
                }
                return false;
            }
            (C::Get, [receiver, key]) => {
                return match self.program.exprs[key.0].kind {
                    ExprKind::Keyword(literal) => self.field_read(inference, *receiver, literal),
                    _ => false,
                } || self.site_call(inference, core, args);
            }
            _ => return self.site_call(inference, core, args),
        }
        true
    }

    /// At `Advanced`, a call of a core operation whose runtime function calls
    /// a value's keyed slot first (its slot-first wrapper, docs/value-layout.md
    /// section 3), at a fixed arity, as a call of the operation's call-site
    /// entry (light-cljs-1016): `(count x)` is `rt$countSite(x)`, `(:k m)` and
    /// `(get m :k)` are `rt$getSite(m, k)`. The entry calls the receiver's
    /// keyed slot where it holds one, `x.cljs$core$ICounted$_count$arity$1$<key>(x)`,
    /// and the operation otherwise, so a host value (nil, a string, an array,
    /// a host object) takes the operation's own order. It reads no keyed kind,
    /// as the wrappers do, which takes a program in which only values with a
    /// keyed kind (the runtime's classes, the program's types and `reify`
    /// values) can hold a core protocol's slot
    /// ([`ProgramFacts::core_slots_runtime_only`](crate::inference::ProgramFacts::core_slots_runtime_only));
    /// a program that gives a host object one (`specify!`, an `extend-type` of
    /// its constructor, a member written by name) keeps the operation's call.
    /// The entries are each 47 to 75 bytes of bytecode, which V8 inlines into
    /// the call site. Writing the slot test at every call site instead
    /// measured no faster once it kept `noBranch` and the wrappers' truth
    /// test, and would grow workload 200k's output by about half (its 16,000
    /// calls of these operations).
    fn site_call(&mut self, inference: &Inference, core: crate::CoreFnId, args: &[ExprId]) -> bool {
        use crate::CoreFnId as C;
        if !inference.facts().core_slots_runtime_only() {
            return false;
        }
        let entry = match (core, args.len()) {
            (C::Count, 1) => "countSite",
            (C::Nth, 2) => "nthSite",
            (C::Nth, 3) => "nthSite3",
            (C::NthProtocol, 2) => "nthProtocolSite2",
            (C::Get, 2) => "getSite",
            (C::Get, 3) => "getSite3",
            (C::First, 1) => "firstSite",
            (C::Rest, 1) => "restSite",
            (C::Next, 1) => "nextSite",
            (C::Seq, 1) => "seqSite",
            (C::Peek, 1) => "peekSite",
            (C::Conj, 2) => "conjSite",
            (C::Assoc, 3) => "assocSite",
            (C::Update, 3) => "updateSite3",
            (C::Update, 4) => "updateSite4",
            (C::Reduce, 3) => "reduceSite3",
            (C::Dissoc, 2) => "dissocSite",
            (C::Contains, 2) => "containsSite",
            (C::Deref, 1) => "derefSite",
            (C::IsColl, 1) if inference.facts().core_predicate_mask_only(C::ICollection) => {
                "isCollSite"
            }
            (C::IsSeq, 1) if inference.facts().core_predicate_mask_only(C::ISeq) => "isSeqSite",
            (C::IsList, 1) if inference.facts().core_predicate_mask_only(C::IList) => "isListSite",
            (C::IsSequential, 1) if inference.facts().core_predicate_mask_only(C::ISequential) => {
                "isSequentialSite"
            }
            (C::IsVector, 1) if inference.facts().core_predicate_mask_only(C::IVector) => {
                "isVectorSite"
            }
            (C::IsMap, 1) if inference.facts().core_predicate_mask_only(C::IMap) => "isMapSite",
            (C::IsSet, 1) if inference.facts().core_predicate_mask_only(C::ISet) => "isSetSite",
            (C::IsRecord, 1) if inference.facts().core_predicate_mask_only(C::IRecord) => {
                "isRecordSite"
            }
            _ => return false,
        };
        let text = self.runtime_read(RuntimeName::direct(entry, None), self.site, NameUse::Call);
        self.output.push_str(&text);
        self.output.push('(');
        self.arguments(args);
        self.output.push(')');
        true
    }

    /// `(str ...)` at `Advanced`, as upstream's `str` macro writes it
    /// (light-cljs-1023): `""` for no operand, and otherwise each operand's
    /// text joined with `+`, ``("a" + `${i}` + rt$strOne(x))``, with no rest
    /// array, callback or `join` (11 times shadow-cljs's time on
    /// `str-concat` before). A string operand is its own text; a number's or
    /// a boolean's is a template's, which V8 converts faster than `+` of a
    /// string and a number (13 against 18 ns on `str-concat`'s shape); any
    /// other one's is `rt$strOne`'s, which may run code (a `toString`, a
    /// printing). The runtime's `str` evaluates every operand before it takes
    /// any one's text, so an operand evaluated after such code must be a
    /// [`Emitter::pure_operand`]; otherwise the call stays the runtime's.
    fn str_call(&mut self, inference: &Inference, args: &[ExprId]) -> bool {
        let own_text = Type::STRING.union(Type::NUMBER).union(Type::BOOLEAN);
        let plain = |id: ExprId| {
            let ty = inference.ty(id);
            !ty.is_never() && own_text.contains(ty)
        };
        let coded = args.iter().position(|&arg| !plain(arg));
        if let Some(first) = coded
            && !args[first + 1..].iter().all(|&arg| self.pure_operand(arg))
        {
            return false;
        }
        if args.is_empty() {
            self.output.push_str("\"\"");
            return true;
        }
        // One operand is its text alone: its value, a template or a call.
        let joined = args.len() > 1;
        if joined {
            self.output.push('(');
        }
        for (index, &arg) in args.iter().enumerate() {
            if index > 0 {
                self.output.push_str(" + ");
            }
            if inference.ty(arg) == Type::STRING {
                self.value(arg);
            } else if plain(arg) {
                self.output.push_str("`${");
                self.value(arg);
                self.output.push_str("}`");
            } else {
                let text = self.runtime_read(
                    RuntimeName::direct("strOne", None),
                    self.site,
                    NameUse::Call,
                );
                self.output.push_str(&text);
                self.output.push('(');
                self.value(arg);
                self.output.push(')');
            }
        }
        if joined {
            self.output.push(')');
        }
        true
    }

    /// `(= a b)` (or `not=`): `===` when a primitive (boolean, number or
    /// string) decides it, and for a keyword literal the lowering that 208's
    /// constant table documents, `x === k<n> || rt$keywordFqn(x) === "k"`
    /// (or only the spelling test when `x` cannot be read twice). Both need the
    /// core protocols intact, since `=` dispatches `IEquiv` on its first
    /// operand; with the primitive or literal second, the first must not be an
    /// instance of a program type when the program implements `IEquiv`. A
    /// program that writes `IEquiv`'s method by name may have given any
    /// operand a method, a keyword constant too, so its `=` is the runtime's,
    /// which calls it as at every other level (light-cljs-1061).
    fn equality(&mut self, inference: &Inference, left: ExprId, right: ExprId, not: bool) -> bool {
        let facts = inference.facts();
        if !facts.core_protocols_intact() || facts.equiv_by_name() {
            return false;
        }
        let primitive = Type::BOOLEAN.union(Type::NUMBER).union(Type::STRING);
        let program_types = Type::RECORD.union(Type::OBJECT);
        let (left_type, right_type) = (inference.ty(left), inference.ty(right));
        let plain_left =
            !facts.implements_equiv() || left_type.intersection(program_types).is_never();
        if primitive.contains(left_type) || primitive.contains(right_type) && plain_left {
            self.infix(if not { " !== " } else { " === " }, &[left, right]);
            return true;
        }
        let literal = |id: ExprId| match self.program.exprs[id.0].kind {
            ExprKind::Keyword(literal) => Some(literal),
            _ => None,
        };
        let (value, literal) = match (literal(left), literal(right)) {
            (_, Some(literal)) if plain_left => (left, literal),
            (Some(literal), _) => (right, literal),
            _ => return false,
        };
        let name = &self.program.named_literals[literal.0];
        let mut spelling = Vec::new();
        if let Some(namespace) = name.namespace {
            spelling.extend_from_slice(&self.program.strings[namespace.0]);
            spelling.push('/' as u16);
        }
        spelling.extend_from_slice(&self.program.strings[name.name.0]);
        if not {
            self.output.push('!');
        }
        self.output.push('(');
        if self.repeatable(value) {
            self.value(value);
            self.output.push_str(" === ");
            self.named_literal(literal, false);
            self.output.push_str(" || ");
        }
        self.rt(RuntimeName::export("keywordFqn"));
        self.output.push('(');
        self.value(value);
        self.output.push_str(") === ");
        self.string_units(&spelling);
        self.output.push(')');
        true
    }

    /// `(count x)`: `.length` of a string or JavaScript array, and the keyed
    /// `cnt` field of a flat vector, its own store.
    fn count(&mut self, inference: &Inference, value: ExprId) -> bool {
        if !inference.facts().core_protocols_intact() {
            return false;
        }
        let inferred = inference.value(value);
        if Type::STRING.contains(inferred.ty)
            || inferred.known == Known::Array && Type::HOST.contains(inferred.ty)
        {
            self.output.push('(');
            self.value(value);
            self.output.push_str(").length");
            return true;
        }
        if inferred.known == Known::Vector && Type::VECTOR.contains(inferred.ty) {
            self.rt(RuntimeName::export("vectorStore"));
            self.output.push('(');
            self.value(value);
            self.output.push_str(").cnt$LKEY");
            return true;
        }
        false
    }

    /// At `Advanced`, a call that asks whether a value is a member of a set
    /// literal of keywords, or of strings and numbers, `(s x)`, `(contains? s
    /// x)` or `(get s x)` (light-cljs-221 for keywords in an `if` test;
    /// light-cljs-231; docs/advanced-optimization.md, "Constant folding
    /// extension points"). The set has at most 8 members, so it is an array
    /// set (`arraySetFromArray`, `setFromArray`, `constantSetFromArray`)
    /// whose lookup compares the value with each member without hashing it:
    /// a string or number key with `===`, any other key by `equalPair`. With
    /// core protocols intact and no program `IEquiv`, a value is `=` to a
    /// keyword exactly when it is a keyword of the same spelling, and to a
    /// string or number exactly when it is `===` to it, and comparing it runs
    /// no code (a sequential or map value checks the other value's kind
    /// first). So the test compares `keywordFqn` of the value, or the value,
    /// with each member in order, and finds the member a lookup finds. A
    /// member is truthy, so in an `if` test `get` agrees with `contains?`.
    fn membership(&self, test: ExprId) -> Option<Membership<'a>> {
        let program = self.program;
        let facts = self.inference?.facts();
        if !facts.core_protocols_intact() || facts.implements_equiv() {
            return None;
        }
        let ExprKind::Call { callee, args } = &program.exprs[test.0].kind else {
            return None;
        };
        let (set, value, contains) = match (&program.exprs[callee.0].kind, &args[..]) {
            (
                ExprKind::CoreFn(core @ (crate::CoreFnId::Contains | crate::CoreFnId::Get)),
                [set, value],
            ) if !self.replaced(core.runtime_name()) => {
                (*set, *value, *core == crate::CoreFnId::Contains)
            }
            (ExprKind::Set(_) | ExprKind::LiteralSet(_), [value]) => (*callee, *value, false),
            _ => return None,
        };
        let (ExprKind::Set(members) | ExprKind::LiteralSet(members)) = &program.exprs[set.0].kind
        else {
            return None;
        };
        Some(Membership {
            value,
            members,
            keywords: crate::folding::members(program, members)? == Members::Keywords,
            contains,
        })
    }

    /// What a [`Emitter::membership`] test compares with each member: the
    /// value's spelling, `rt$keywordFqn(x)` (null for any other value), or
    /// the value itself.
    fn membership_subject(&mut self, membership: &Membership) {
        if membership.keywords {
            self.rt(RuntimeName::export("keywordFqn"));
            self.output.push('(');
            self.value(membership.value);
            self.output.push(')');
        } else {
            self.value(membership.value);
        }
    }

    /// The literal a [`Emitter::membership`] test compares with `member`: a
    /// keyword's spelling, or the string or number.
    fn member_label(&mut self, member: ExprId, keywords: bool) {
        match self.program.exprs[member.0].kind {
            ExprKind::Keyword(literal) if keywords => {
                self.string_units(&crate::folding::spelling(self.program, literal));
            }
            _ => self.value(member),
        }
    }

    /// A [`Emitter::membership`] test in value position: a boolean for
    /// `contains?` (or wherever only its truth matters, `boolean`), else the
    /// member a lookup finds or nil, as a conditional expression over the
    /// members, `(caseValue => caseValue === "a" ? k0 : caseValue === "b" ?
    /// k1 : null)(rt$keywordFqn(x))`. The subject is read in place where it
    /// is read once (one member), or where reading it again is reading it
    /// once (a local compared with strings or numbers).
    fn membership_value(&mut self, membership: &Membership, boolean: bool) {
        let members = membership.members;
        let Some((last, _)) = members.split_last() else {
            // Nothing is a member of the empty set; the value is still
            // evaluated.
            self.output.push('(');
            self.value(membership.value);
            self.output
                .push_str(if boolean { ", false)" } else { ", null)" });
            return;
        };
        let inline =
            members.len() == 1 || !membership.keywords && self.repeatable(membership.value);
        self.output
            .push_str(if inline { "(" } else { "((caseValue) => " });
        for &member in members {
            if inline {
                self.membership_subject(membership);
            } else {
                self.output.push_str("caseValue");
            }
            self.output.push_str(" === ");
            self.member_label(member, membership.keywords);
            if boolean {
                if member != *last {
                    self.output.push_str(" || ");
                }
            } else {
                self.output.push_str(" ? ");
                self.value(member);
                self.output.push_str(" : ");
            }
        }
        if !boolean {
            self.output.push_str("null");
        }
        if !inline {
            self.output.push_str(")(");
            self.membership_subject(membership);
        }
        self.output.push(')');
    }

    /// An `if` on a [`Emitter::membership`] test as a `switch` on the tested
    /// value's spelling or the value, one `case` per member before the branch
    /// it selects.
    fn membership_switch(
        &mut self,
        membership: &Membership,
        yes: ExprId,
        no: ExprId,
        context: ExprContext,
    ) {
        let members = membership.members;
        self.indentation();
        self.output.push_str("switch (");
        self.membership_subject(membership);
        self.output.push_str(") {\n");
        self.indent += 1;
        for (index, &member) in members.iter().enumerate() {
            self.indentation();
            self.output.push_str("case ");
            self.member_label(member, membership.keywords);
            self.output.push_str(if index + 1 == members.len() {
                ": {\n"
            } else {
                ":\n"
            });
        }
        if !members.is_empty() {
            self.indent += 1;
            self.emit(yes, context);
            self.indentation();
            self.output.push_str("break;\n");
            self.indent -= 1;
            self.indentation();
            self.output.push_str("}\n");
        }
        self.indentation();
        self.output.push_str("default: {\n");
        self.indent += 1;
        self.emit(no, context);
        self.indent -= 1;
        self.indentation();
        self.output.push_str("}\n");
        self.indent -= 1;
        self.indentation();
        self.output.push_str("}\n");
    }

    /// `(nth v i)` and `(nth v i not-found)` on a flat vector with a number
    /// index: the runtime's direct index path, `vectorNth` on the payload.
    fn nth(
        &mut self,
        inference: &Inference,
        vector: ExprId,
        index: ExprId,
        not_found: Option<ExprId>,
    ) -> bool {
        let inferred = inference.value(vector);
        if !inference.facts().core_protocols_intact()
            || inferred.known != Known::Vector
            || !Type::VECTOR.contains(inferred.ty)
            || !Type::NUMBER.contains(inference.ty(index))
        {
            return false;
        }
        self.rt(RuntimeName::export("vectorNth"));
        self.output.push('(');
        self.rt(RuntimeName::export("vectorStore"));
        self.output.push('(');
        self.value(vector);
        self.output.push_str("), ");
        self.value(index);
        self.output.push_str(", ");
        match not_found {
            Some(not_found) => self.value(not_found),
            None => self.rt(RuntimeName::export("missing")),
        }
        self.output.push(')');
        true
    }

    /// `(:k m)` and `(:k m d)` at every level: the runtime's `get(m, :k)` and
    /// `get(m, :k, d)`, which is what the keyword's `call` does once it has
    /// tested the keyword's brand and counted its arguments (light-cljs-370).
    /// The callee is a keyword literal, so the brand test passes and the
    /// keyword, which has no effects, may be read after the receiver. It is the
    /// runtime's own `get` (`rt.get`, `rt$get`), which the keyword calls, not
    /// the core operation `cljs.core/get`, which a program may replace. Any
    /// other argument count keeps `.call`, whose arity error it throws.
    fn keyword_get(&mut self, keyword: ExprId, receiver: ExprId, not_found: Option<ExprId>) {
        let site = self.site.replace(keyword);
        self.write_runtime_read(RuntimeName::export("get"), NameUse::Call);
        self.site = site;
        self.output.push('(');
        self.value(receiver);
        self.output.push_str(", ");
        self.value(keyword);
        if let Some(not_found) = not_found {
            self.output.push_str(", ");
            self.value(not_found);
        }
        self.output.push(')');
    }

    /// `(:k rec)` or `(get rec :k)` on a record of a known program type with a
    /// field `k`: the field's property, which the record's `ILookup` reads.
    fn field_read(
        &mut self,
        inference: &Inference,
        receiver: ExprId,
        literal: NamedLiteralId,
    ) -> bool {
        let inferred = inference.value(receiver);
        let facts = inference.facts();
        let Known::Instance(global) = inferred.known else {
            return false;
        };
        if !Type::RECORD.contains(inferred.ty)
            || !facts.core_protocols_intact()
            || facts.implements_lookup(global)
        {
            return false;
        }
        let Some((definition, true)) = facts.program_type(global) else {
            return false;
        };
        let program = self.program;
        let ExprKind::DefType { layout, .. } = &program.exprs[definition.0].kind else {
            return false;
        };
        let name = &program.named_literals[literal.0];
        let Ok(spelling) = String::from_utf16(&program.strings[name.name.0]) else {
            return false;
        };
        if name.namespace.is_some() || !layout.fields.contains(&spelling) {
            return false;
        }
        self.output.push('(');
        self.value(receiver);
        self.output.push(')');
        self.member(&crate::analyzer::munge_js_member(&spelling));
        true
    }

    fn string(&mut self, id: StringId) {
        self.string_units(&self.program.strings[id.0]);
    }

    /// A string literal of `units`: a value or a name the runtime reads by
    /// its spelling, which never holds a runtime key placeholder
    /// ([`crate::runtime_key`]), so the output writer never changes it.
    fn string_units(&mut self, units: &[u16]) {
        write_string(&mut self.output, units.iter().copied(), true);
    }

    /// A string literal of `name`, a property name the emitter writes in
    /// brackets (`x["name"]`): a keyed name, the shape of a protocol slot,
    /// marker or mask ending in the key's placeholder as the analyzer keys
    /// one ([`crate::analyzer::keyed_name`]), keeps the placeholder the
    /// output writer replaces with the build's key; any other name is
    /// written as a value is, so a host property whose name ends in the
    /// placeholder's spelling keeps it.
    fn property_name(&mut self, name: &str) {
        let keyed = crate::analyzer::keyed_name(name);
        write_string(&mut self.output, name.encode_utf16(), !keyed);
    }

    fn emit(&mut self, id: ExprId, context: ExprContext) {
        let site = self.site.replace(id);
        // The statements of `id` declare the locals of the value-position
        // `let`s in them that the block around them binds ([`Emitter::hoists`]).
        let start = self.insert_point();
        let outer = match &mut self.operands {
            Some(operands) if operands.hoists && context != ExprContext::Value => Some((
                std::mem::take(&mut operands.hoisted),
                std::mem::replace(&mut operands.statement, true),
            )),
            _ => None,
        };
        self.mark(Some(id));
        self.emit_expr(id, context);
        if let Some((hoisted, statement)) = outer {
            let operands = self.operands.as_mut().expect("the statement's function");
            operands.statement = statement;
            let hoisted = std::mem::replace(&mut operands.hoisted, hoisted);
            self.declare_hoisted(start, hoisted);
        }
        self.site = site;
        self.mark(site);
    }

    /// Declare `hoisted` ([`Operands::hoisted`]) at `start` of the
    /// statements that bind them: `let l5, l6_0;`.
    fn declare_hoisted(&mut self, start: InsertPoint, mut hoisted: Vec<(LocalId, Option<usize>)>) {
        if hoisted.is_empty() {
            return;
        }
        // A `let` written twice binds its locals once.
        hoisted.sort_unstable_by_key(|&(local, entry)| (local.0, entry));
        hoisted.dedup();
        let mut declaration = "  ".repeat(self.indent);
        declaration.push_str("let ");
        for (index, (local, entry)) in hoisted.into_iter().enumerate() {
            if index > 0 {
                declaration.push_str(", ");
            }
            write!(declaration, "l{}", local.0).unwrap();
            if let Some(entry) = entry {
                write!(declaration, "_{entry}").unwrap();
            }
        }
        declaration.push_str(";\n");
        self.insert(start, &declaration);
    }

    /// With a source map, the output from here on is the text of `id`: of
    /// the expression being written, or after a nested expression's text,
    /// of the expression around it again.
    fn mark(&mut self, id: Option<ExprId>) {
        if let (Some(marks), Some(id)) = (&mut self.marks, id) {
            let expr = &self.program.exprs[id.0];
            // The root `do` and other spans that name no source text.
            if !expr.span.is_empty() {
                marks.position(
                    self.output.len(),
                    self.program.expr_source_index(expr),
                    expr.span.start,
                );
            }
        }
    }

    /// With a source map, the `function` keyword about to be written starts
    /// the function of the current `fn` expression, which source maps name
    /// ([`FunctionNames`]): a stack trace names a frame by its function's
    /// first token.
    fn function_mark(&mut self) {
        let (Some(marks), Some(site)) = (&mut self.marks, self.site) else {
            return;
        };
        if let Some(name) = self.function_names.and_then(|names| names.get(site.0)) {
            let expr = &self.program.exprs[site.0];
            let origin = (!expr.span.is_empty())
                .then_some((self.program.expr_source_index(expr), expr.span.start));
            marks.named(self.output.len(), origin, name);
        }
    }

    /// The number of marks so far, from which [`Emitter::take_marks`] takes
    /// those of text written into another buffer.
    fn marks_len(&self) -> usize {
        self.marks.as_ref().map_or(0, |marks| marks.list.len())
    }

    /// The marks since `start` ([`Emitter::marks_len`]), of text that goes
    /// to the constant table at offset `at` of its declarations.
    fn take_marks(&mut self, start: usize, at: usize) {
        if let Some(marks) = &mut self.marks {
            let taken = marks.split_off(start);
            self.constant_marks
                .extend(taken.into_iter().map(|mark| Mark {
                    output: mark.output + at,
                    ..mark
                }));
        }
    }

    /// At a namespace's entry in output that registers namespaces, switch
    /// `*ns*` to it.
    fn namespace_entry(&mut self, id: ExprId) {
        if self.register_namespaces
            && let Some(namespace) = self.program.namespace_entries.get(&id)
        {
            self.indentation();
            self.rt(RuntimeName::core("currentNs"));
            self.output.push_str(" = ");
            self.rt(RuntimeName::core("theNs"));
            self.output.push('(');
            self.rt(RuntimeName::export("symbol"));
            writeln!(self.output, "(null, {}));", quoted(namespace)).unwrap();
        }
    }

    fn emit_expr(&mut self, id: ExprId, context: ExprContext) {
        self.note_runtime_expr(&self.program.exprs[id.0].kind);
        // Only this statement, and the forms of a `do` that it is, are the
        // program function's own statements.
        let top = std::mem::take(&mut self.top_statement);
        if context == ExprContext::Value {
            self.value(id);
            return;
        }
        self.namespace_entry(id);
        // A discarded `nil`, such as a definition application preparation
        // removed, is no statement at `Advanced`, and neither is a discarded
        // definition without a value (`declare`), which assigns nothing.
        if context == ExprContext::Discard
            && self.replaced_core.is_some()
            && matches!(
                self.program.exprs[id.0].kind,
                ExprKind::Nil
                    | ExprKind::Def {
                        init: None,
                        test: None,
                        once: false,
                        ..
                    }
            )
        {
            return;
        }
        if let Some(parts) = self.short_circuit(id, false) {
            self.indentation();
            if context == ExprContext::Return {
                self.return_open();
            }
            self.short_circuit_value(parts);
            if context == ExprContext::Return {
                self.return_close();
            }
            self.output.push_str(";\n");
            return;
        }
        match &self.program.exprs[id.0].kind {
            ExprKind::JsTemplate { segments, args } => {
                self.indentation();
                if context == ExprContext::Return {
                    self.return_open();
                }
                self.js_template(segments, args);
                if context == ExprContext::Return {
                    self.return_close();
                }
                self.output.push_str(";\n");
            }
            ExprKind::WithOutStr(body) => {
                self.indentation();
                let (print_fn, print_newline) = (
                    RuntimeName::core("printFn"),
                    RuntimeName::core("printNewline"),
                );
                self.output
                    .push_str("{ let text = \"\"; const savedPrint = ");
                self.rt(print_fn);
                self.output.push_str(", savedNewline = ");
                self.rt(print_newline);
                self.output.push_str(";\n");
                self.indent += 1;
                self.indentation();
                self.rt(print_fn);
                self.output
                    .push_str(" = value => { text += value == null ? \"\" : value; }; ");
                self.rt(print_newline);
                self.output.push_str(" = true;\n");
                self.indentation();
                self.output.push_str("try {\n");
                self.indent += 1;
                self.emit(*body, ExprContext::Discard);
                self.indent -= 1;
                self.indentation();
                self.output.push_str("} finally { ");
                self.rt(print_fn);
                self.output.push_str(" = savedPrint; ");
                self.rt(print_newline);
                self.output.push_str(" = savedNewline; }\n");
                if context == ExprContext::Return {
                    self.indentation();
                    self.return_open();
                    self.output.push_str("text");
                    self.return_close();
                    self.output.push_str(";\n");
                }
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            ExprKind::Binding { bindings, body } => {
                self.indentation();
                self.output.push_str("{\n");
                self.indent += 1;
                // Compiler scope saves overlays without demanding the root.
                // Every initializer still sees the outer environment.
                for (i, (target, _)) in bindings.iter().enumerate() {
                    self.note_core_method_write(*target);
                    self.indentation();
                    write!(self.output, "const saved{i} = ").unwrap();
                    if self.compiler_binding(*target) {
                        self.output
                            .push_str("globalThis.__lightSaveCompilerBinding(");
                        self.binding_name(*target);
                        self.output.push(')');
                    } else {
                        self.value(*target);
                    }
                    writeln!(self.output, "; let installed{i} = false;").unwrap();
                }
                for (i, (_, init)) in bindings.iter().enumerate() {
                    self.indentation();
                    write!(self.output, "const temporary{i} = ").unwrap();
                    self.value(*init);
                    self.output.push_str(";\n");
                }
                self.indentation();
                self.output.push_str("try {\n");
                self.indent += 1;
                for (i, (target, _)) in bindings.iter().enumerate() {
                    self.indentation();
                    if self.compiler_binding(*target) {
                        self.output.push_str("globalThis.__lightBindCompilerRoot(");
                        self.binding_name(*target);
                        writeln!(self.output, ", temporary{i});").unwrap();
                    } else {
                        self.assignment(
                            |emitter| emitter.assignable(*target),
                            |emitter| write!(emitter.output, "temporary{i}").unwrap(),
                        );
                        self.output.push_str(";\n");
                    }
                    self.indentation();
                    writeln!(self.output, "installed{i} = true;").unwrap();
                }
                self.emit(*body, context);
                self.indent -= 1;
                self.indentation();
                self.output.push_str("} finally {\n");
                self.indent += 1;
                for (i, (target, _)) in bindings.iter().enumerate().rev() {
                    self.indentation();
                    write!(self.output, "if (installed{i}) ").unwrap();
                    if self.compiler_binding(*target) {
                        self.output
                            .push_str("globalThis.__lightRestoreCompilerBinding(");
                        self.binding_name(*target);
                        writeln!(self.output, ", saved{i});").unwrap();
                    } else {
                        self.assignment(
                            |emitter| emitter.assignable(*target),
                            |emitter| write!(emitter.output, "saved{i}").unwrap(),
                        );
                        self.output.push_str(";\n");
                    }
                }
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            ExprKind::Loop {
                target,
                bindings,
                body,
            } => {
                self.indentation();
                self.output.push_str("{\n");
                self.indent += 1;
                // Initializers see preceding lexical bindings, before the fresh
                // per-iteration copies come into scope.
                for &(local, init) in bindings {
                    if self.lifts(init) {
                        self.indentation();
                        self.output.push_str("let ");
                        self.local(local);
                        self.output.push_str(";\n");
                        self.lifted(init, Lifted::Local(local));
                        continue;
                    }
                    let head = self.lift_head(init);
                    let keyword = self.local_declaration_keyword(local);
                    self.indentation();
                    self.output.push_str(keyword);
                    self.local(local);
                    self.output.push_str(" = ");
                    self.value(init);
                    self.output.push_str(";\n");
                    self.head_written(head);
                    self.local_callback(local, init);
                }
                let outer = self.compiler_edit;
                if self.compiler_collections {
                    self.compiler_edit = self.map_edit(*target, bindings, *body);
                }
                self.iteration(*target, *body, context);
                self.compiler_edit = outer;
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            ExprKind::Recur { target, args } => {
                self.indentation();
                self.output.push_str("{\n");
                self.indent += 1;
                for (index, &arg) in args.iter().enumerate() {
                    self.indentation();
                    write!(self.output, "const next{index} = ").unwrap();
                    self.value(arg);
                    self.output.push_str(";\n");
                }
                for index in 0..args.len() {
                    self.indentation();
                    writeln!(self.output, "r{}_{index} = next{index};", target.0).unwrap();
                }
                // Upstream emits non-strict formal parameters: its arguments
                // object aliases supplied parameter slots. Preserve this even
                // though loop iteration locals are copied for closure capture.
                for (index, slot) in self.program.recur_targets[target.0]
                    .argument_slots
                    .iter()
                    .enumerate()
                {
                    if let Some(slot) = slot {
                        self.indentation();
                        writeln!(
                            self.output,
                            "if (arguments.length > {slot}) arguments[{slot}] = next{index};"
                        )
                        .unwrap();
                    }
                }
                if self.field_resets.contains(target) {
                    self.indentation();
                    writeln!(self.output, "self{} = null;", target.0).unwrap();
                }
                if self.capture_resets.contains(target) {
                    self.indentation();
                    writeln!(self.output, "captures{} = null;", target.0).unwrap();
                }
                self.indentation();
                match self.loop_labels.iter().rev().find(|&&(t, _)| t == *target) {
                    Some(&(_, label)) if self.shapes.is_some() => {
                        writeln!(self.output, "continue recur_{label};").unwrap();
                    }
                    _ => writeln!(self.output, "continue recur{};", target.0).unwrap(),
                }
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            ExprKind::Throw(value) => {
                self.indentation();
                self.output.push_str("throw ");
                self.value(*value);
                self.output.push_str(";\n");
            }
            ExprKind::Try {
                body,
                catches,
                finally,
            } => {
                if catches.is_empty() && finally.is_none() {
                    self.emit(*body, context);
                    return;
                }
                self.indentation();
                self.output.push_str("try {\n");
                self.indent += 1;
                self.emit(*body, context);
                self.indent -= 1;
                self.indentation();
                self.output.push('}');
                if !catches.is_empty() {
                    self.output.push_str(" catch (caught) {\n");
                    self.indent += 1;
                    for (index, catch) in catches.iter().enumerate() {
                        self.indentation();
                        self.output
                            .push_str(if index == 0 { "if (" } else { "else if (" });
                        if let Some(class) = catch.class {
                            self.output.push_str("caught instanceof ");
                            self.value(class);
                        } else {
                            self.output.push_str("true");
                        }
                        self.output.push_str(") {\n");
                        self.indent += 1;
                        let keyword = self.local_declaration_keyword(catch.binding);
                        self.indentation();
                        self.output.push_str(keyword);
                        self.local(catch.binding);
                        self.output.push_str(" = caught;\n");
                        self.emit(catch.body, context);
                        self.indent -= 1;
                        self.indentation();
                        self.output.push_str("}\n");
                    }
                    self.indentation();
                    self.output.push_str("else { throw caught; }\n");
                    self.indent -= 1;
                    self.indentation();
                    self.output.push('}');
                }
                if let Some(finally) = finally {
                    self.output.push_str(" finally {\n");
                    self.indent += 1;
                    self.emit(*finally, ExprContext::Discard);
                    self.indent -= 1;
                    self.indentation();
                    self.output.push('}');
                }
                self.output.push('\n');
            }
            ExprKind::Case {
                strict,
                keyword_tests,
                test,
                branches,
                default,
            } => {
                self.indentation();
                self.output.push_str("{ const caseValue = ");
                self.value(*test);
                self.output.push_str(";\n");
                self.indent += 1;
                let switch = *strict || *keyword_tests;
                if switch {
                    self.indentation();
                    if *keyword_tests {
                        self.output.push_str("switch (");
                        self.keyword_case_name("null");
                        self.output.push_str(") {\n");
                    } else {
                        self.output.push_str("switch (caseValue) {\n");
                    }
                    self.indent += 1;
                }
                for (index, &(constant, branch)) in branches.iter().enumerate() {
                    self.indentation();
                    if switch {
                        self.output.push_str("case ");
                        if *keyword_tests {
                            let ExprKind::Keyword(name) = self.program.exprs[constant.0].kind
                            else {
                                unreachable!()
                            };
                            let name = &self.program.named_literals[name.0];
                            let mut spelling = Vec::new();
                            if let Some(namespace) = name.namespace {
                                spelling.extend_from_slice(&self.program.strings[namespace.0]);
                                spelling.push('/' as u16);
                            }
                            spelling.extend_from_slice(&self.program.strings[name.name.0]);
                            self.string_units(&spelling);
                        } else {
                            self.value(constant);
                        }
                        self.output.push_str(": {\n");
                    } else {
                        self.output
                            .push_str(if index == 0 { "if (" } else { "else if (" });
                        self.rt(RuntimeName::core("equal"));
                        self.output.push_str("(caseValue, ");
                        self.value(constant);
                        self.output.push_str(")) {\n");
                    }
                    self.indent += 1;
                    self.emit(branch, context);
                    if switch {
                        self.indentation();
                        self.output.push_str("break;\n");
                    }
                    self.indent -= 1;
                    self.indentation();
                    self.output.push_str("}\n");
                }
                self.indentation();
                self.output.push_str(if switch {
                    "default: {\n"
                } else if branches.is_empty() {
                    "{\n"
                } else {
                    "else {\n"
                });
                self.indent += 1;
                if let Some(default) = default {
                    self.emit(*default, context);
                } else {
                    self.indentation();
                    self.output
                        .push_str("throw new Error(\"No matching clause: \" + ");
                    if *keyword_tests {
                        self.output.push('(');
                        self.keyword_case_name("\"\"");
                        self.output.push_str("));\n");
                    } else {
                        self.rt(RuntimeName::export("displayStr"));
                        self.output.push_str("(caseValue));\n");
                    }
                }
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
                if switch {
                    self.indent -= 1;
                    self.indentation();
                    self.output.push_str("}\n");
                }
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            ExprKind::If { test, yes, no } if self.membership(*test).is_some() => {
                let membership = self.membership(*test).unwrap();
                self.membership_switch(&membership, *yes, *no, context);
            }
            ExprKind::If { test, yes, no } if self.lifts(*test) => {
                let guard = self.implements_with_meta_local(*test);
                let operand = self.lifted_operand(*test);
                self.indentation();
                self.output.push_str("if (");
                let js = self
                    .inference
                    .is_some_and(|inference| inference.value(*test).truth_is_js());
                if js {
                    write!(self.output, "operand{operand}").unwrap();
                } else {
                    self.truth_open();
                    write!(self.output, "operand{operand})").unwrap();
                }
                self.output.push_str(") {\n");
                self.indent += 1;
                if let Some((local, false)) = guard {
                    self.non_fn_locals.push(local);
                }
                self.emit(*yes, context);
                if matches!(guard, Some((_, false))) {
                    self.non_fn_locals.pop();
                }
                self.indent -= 1;
                self.indentation();
                self.output.push_str("} else {\n");
                self.indent += 1;
                if let Some((local, true)) = guard {
                    self.non_fn_locals.push(local);
                }
                self.emit(*no, context);
                if matches!(guard, Some((_, true))) {
                    self.non_fn_locals.pop();
                }
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            ExprKind::If { test, yes, no } => {
                let guard = self.implements_with_meta_local(*test);
                let head = self.lift_head(*test);
                self.indentation();
                self.output.push_str("if (");
                self.condition(*test);
                self.output.push_str(") {\n");
                self.head_written(head);
                self.indent += 1;
                if let Some((local, false)) = guard {
                    self.non_fn_locals.push(local);
                }
                self.emit(*yes, context);
                if matches!(guard, Some((_, false))) {
                    self.non_fn_locals.pop();
                }
                self.indent -= 1;
                self.indentation();
                self.output.push_str("} else {\n");
                self.indent += 1;
                if let Some((local, true)) = guard {
                    self.non_fn_locals.push(local);
                }
                self.emit(*no, context);
                if matches!(guard, Some((_, true))) {
                    self.non_fn_locals.pop();
                }
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            ExprKind::Do(exprs) => {
                if exprs.is_empty() && context == ExprContext::Return {
                    self.indentation();
                    self.return_open();
                    self.output.push_str("null");
                    self.return_close();
                    self.output.push_str(";\n");
                }
                for (index, &expr) in exprs.iter().enumerate() {
                    self.top_statement = top;
                    self.emit(
                        expr,
                        if index + 1 == exprs.len() {
                            context
                        } else {
                            ExprContext::Discard
                        },
                    );
                }
                self.top_statement = false;
            }
            ExprKind::ThisAs { binding, body } => {
                let keyword = self.local_declaration_keyword(*binding);
                self.indentation();
                self.output.push_str("{ ");
                self.output.push_str(keyword);
                self.local(*binding);
                self.output
                    .push_str(" = (this == null ? globalThis : Object(this));\n");
                self.indent += 1;
                self.emit(*body, context);
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            ExprKind::Let { bindings, body } => {
                self.indentation();
                self.output.push_str("{\n");
                self.indent += 1;
                let non_fn_base = self.non_fn_locals.len();
                for &(local, init) in bindings {
                    let non_fn = self.is_non_fn_binding(local, init);
                    if let Some(function) = self.local_function(local) {
                        self.local_entries(init, function, false);
                    } else if self.lifts(init) {
                        self.indentation();
                        self.output.push_str("let ");
                        self.local(local);
                        self.output.push_str(";\n");
                        self.lifted(init, Lifted::Local(local));
                    } else {
                        let head = self.lift_head(init);
                        let keyword = self.local_declaration_keyword(local);
                        self.indentation();
                        self.output.push_str(keyword);
                        self.local(local);
                        self.output.push_str(" = ");
                        self.value(init);
                        self.output.push_str(";\n");
                        self.head_written(head);
                        self.local_callback(local, init);
                    }
                    if non_fn {
                        self.non_fn_locals.push(local);
                    }
                }
                // A `var` in the block declares a global for the program.
                self.top_statement = top;
                self.emit(*body, context);
                self.non_fn_locals.truncate(non_fn_base);
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            ExprKind::LetFn { bindings, body } => {
                self.indentation();
                self.output.push_str("{\n");
                self.indent += 1;
                // Each entry into the block creates fresh slots, including
                // within recur iterations. Closures capture these slots, so
                // every peer is visible regardless of declaration order.
                // A local function with method entries binds those instead,
                // which only the bodies of the peers and the block read.
                for &(local, _) in bindings {
                    if self.local_function(local).is_some() {
                        continue;
                    }
                    self.indentation();
                    self.output.push_str("let ");
                    self.local(local);
                    self.output.push_str(";\n");
                }
                for &(local, init) in bindings {
                    if let Some(function) = self.local_function(local) {
                        self.local_entries(init, function, false);
                        continue;
                    }
                    self.indentation();
                    self.local(local);
                    self.output.push_str(" = ");
                    self.value(init);
                    self.output.push_str(";\n");
                    self.local_callback(local, init);
                }
                self.top_statement = top;
                self.emit(*body, context);
                self.indent -= 1;
                self.indentation();
                self.output.push_str("}\n");
            }
            // A discarded collection, keyword or symbol constant has no effect
            // at `Advanced`, so it adds no table entry.
            kind if context == ExprContext::Discard
                && !matches!(
                    kind,
                    ExprKind::Nil | ExprKind::Bool(_) | ExprKind::Number(_) | ExprKind::String(_)
                )
                && self.constant_nodes(id).is_some() => {}
            ExprKind::Def { .. }
                if top && context == ExprContext::Discard && self.declares_in_place(id) =>
            {
                self.declared_def(id);
            }
            ExprKind::DefProtocol { .. }
                if top && context == ExprContext::Discard && self.declares_protocol(id) =>
            {
                self.indentation();
                self.protocol_form(id, true);
            }
            // At `Advanced` a type's definition is statements of the function
            // it is in (light-cljs-264); one of the program's function
            // declares the globals it defines.
            ExprKind::DefType { .. } if self.defines_constructor(id) => {
                self.indentation();
                self.declaring_type = top && self.declared_in_place.is_some();
                self.defined_type(id);
                self.declaring_type = false;
                if context == ExprContext::Return {
                    self.return_open();
                    self.defined_type_value(id);
                    self.return_close();
                    self.output.push(';');
                }
                self.output.push('\n');
            }
            _ => {
                let head = self.lift_head(id);
                self.indentation();
                if context == ExprContext::Return {
                    self.return_open();
                }
                let previous = self.returned_definition;
                self.returned_definition = (context == ExprContext::Return).then_some(id);
                self.value(id);
                self.returned_definition = previous;
                if context == ExprContext::Return {
                    self.return_close();
                }
                self.output.push_str(";\n");
                self.head_written(head);
            }
        }
    }

    /// The loop of `target`, `recur5: while (true) { ... }`. At `Advanced`
    /// its label numbers it among the labeled statements around it in the
    /// function being written, `recur_0`, as a lifted block's does
    /// ([`Emitter::lifted`]): the same few labels in every function, as the
    /// same few names, compress better than a label per loop
    /// (light-cljs-424).
    fn iteration(&mut self, target: RecurTargetId, body: ExprId, context: ExprContext) {
        let frame = &self.program.recur_targets[target.0];
        for (index, &param) in frame.params.iter().enumerate() {
            self.indentation();
            write!(self.output, "let r{}_{index} = ", target.0).unwrap();
            self.local(param);
            self.output.push_str(";\n");
        }
        self.indentation();
        let numbered = self.shapes.is_some();
        if numbered {
            let label = self.lifts;
            self.lifts += 1;
            self.loop_labels.push((target, label as u32));
            writeln!(self.output, "recur_{label}: while (true) {{").unwrap();
        } else {
            writeln!(self.output, "recur{}: while (true) {{", target.0).unwrap();
        }
        self.indent += 1;
        for (index, &param) in frame.params.iter().enumerate() {
            let keyword = self.local_declaration_keyword(param);
            self.indentation();
            self.output.push_str(keyword);
            self.local(param);
            if frame.receiver_from_this && index == 0 {
                if self.native_protocol_target == Some(target) {
                    writeln!(self.output, " = receiver{};", target.0).unwrap();
                } else {
                    self.output.push_str(" = this;\n");
                }
            } else {
                writeln!(self.output, " = r{}_{index};", target.0).unwrap();
            }
        }
        self.emit(body, context);
        if context == ExprContext::Discard {
            self.indentation();
            self.output.push_str("break;\n");
        }
        if numbered {
            self.loop_labels.pop();
            self.lifts -= 1;
        }
        self.indent -= 1;
        self.indentation();
        self.output.push_str("}\n");
    }

    fn method_with_ifn_captures(
        &mut self,
        name: Option<LocalId>,
        method: &FnMethod,
        ifn_call: bool,
    ) {
        self.method_function(name, method, ifn_call, true);
    }

    /// Whether `method`, a type or `reify` method, reads its fields from
    /// `this` (light-cljs-264): at `Advanced`, unless its `recur` resets its
    /// receiver or captures (see [`Emitter::method_body`]).
    fn through_this(&self, method: &FnMethod, ifn_call: bool) -> bool {
        let target = method.target;
        let used = self.program.recur_targets[target.0].used;
        let type_method = self.program.type_methods.contains(&target);
        let field_reset = ifn_call && type_method && used;
        let capture_reset = ifn_call && used && !method.captures.is_empty();
        (type_method || self.reify_receivers.contains(&target))
            && self.replaced_core.is_some()
            && !field_reset
            && !capture_reset
    }

    /// The function of `method`, `(function(l5) {...})`, without the
    /// parentheses unless `parenthesized`. A type or `reify` method that reads
    /// its fields from `this` ([`Emitter::through_this`]) assigns its explicit
    /// receiver `this` only where the output names it, and declares no
    /// parameter for a receiver that is its only parameter and unnamed.
    fn method_function(
        &mut self,
        name: Option<LocalId>,
        method: &FnMethod,
        ifn_call: bool,
        parenthesized: bool,
    ) {
        if parenthesized {
            self.output.push('(');
        }
        self.function_mark();
        if method.asynchronous {
            self.output.push_str("async ");
        }
        self.output.push_str("function");
        if let Some(name) = name {
            self.output.push(' ');
            self.local(name);
        }
        let outer_asynchronous = std::mem::replace(&mut self.asynchronous, method.asynchronous);
        let outer_boxed = std::mem::take(&mut self.boxed_return);
        // The function has a `this` of its own.
        let outer_this = self.this_target.take();
        let through_this = self.through_this(method, ifn_call);
        let receiver = method.params.first().copied().filter(|_| through_this);
        let deferred = receiver.is_some() && method.params.len() == 1 && method.rest.is_none();
        self.output.push('(');
        let params_at = self.insert_point();
        if !deferred {
            for (index, param) in method.params.iter().chain(method.rest.iter()).enumerate() {
                if index > 0 {
                    self.output.push_str(", ");
                }
                self.local(*param);
            }
        }
        self.output.push_str(") {\n");
        self.indent += 1;
        let body_at = self.insert_point();
        if let Some(receiver) = receiver {
            self.receivers.push((receiver, false));
        }
        self.operand_scope(true, |emitter| {
            emitter.method_body(method, ifn_call, through_this)
        });
        if let Some(receiver) = receiver
            && self.receivers.pop().is_some_and(|(_, named)| named)
        {
            let assignment = format!("{}l{} = this;\n", "  ".repeat(self.indent), receiver.0);
            self.insert(body_at, &assignment);
            if deferred {
                self.insert(params_at, &format!("l{}", receiver.0));
            }
        }
        self.asynchronous = outer_asynchronous;
        self.boxed_return = outer_boxed;
        self.this_target = outer_this;
        self.indent -= 1;
        self.indentation();
        self.output.push('}');
        if parenthesized {
            self.output.push(')');
        }
    }

    /// The statements of `method`'s function, after its opening brace.
    fn method_body(&mut self, method: &FnMethod, ifn_call: bool, through_this: bool) {
        let explicit_receiver = self.native_protocol_target == Some(method.target);
        if explicit_receiver {
            self.indentation();
            write!(self.output, "const receiver{} = ", method.target.0).unwrap();
            self.local(method.params[0]);
            self.output.push_str(";\n");
        }
        let field_reset = ifn_call
            && self.program.type_methods.contains(&method.target)
            && self.program.recur_targets[method.target.0].used;
        if field_reset {
            self.field_resets.push(method.target);
        }
        // In the pinned CLJS IFn .call adapter, the implicit receiver parameter
        // aliases the hidden field-access receiver and recur sets it to nil.
        // Captured outer-local reads then throw; the direct invoke entry keeps
        // its receiver. Preserve this observable distinction, including reads
        // delayed inside a returned closure.
        let capture_reset = ifn_call
            && self.program.recur_targets[method.target.0].used
            && !method.captures.is_empty();
        // A type or `reify` method that reads its fields from `this` where no
        // function inside it rebinds `this` declares its `self<n>` alias of
        // `this` only for such a function: upstream's prologue without its
        // dead statements (light-cljs-264).
        let start = self.insert_point();
        if through_this {
            self.this_target = Some(method.target);
        } else if self.reify_receivers.contains(&method.target)
            || self.program.type_methods.contains(&method.target)
        {
            self.indentation();
            write!(
                self.output,
                "{} self{} = ",
                if field_reset { "let" } else { "const" },
                method.target.0
            )
            .unwrap();
            if explicit_receiver {
                writeln!(self.output, "receiver{};", method.target.0).unwrap();
            } else {
                self.output.push_str("this;\n");
            }
            if !explicit_receiver && let Some(receiver) = method.params.first() {
                self.indentation();
                self.local(*receiver);
                self.output.push_str(" = this;\n");
            }
        }
        if self.program.recur_targets[method.target.0].receiver_from_this
            && !explicit_receiver
            && !self.reify_receivers.contains(&method.target)
            && !self.program.type_methods.contains(&method.target)
            && let Some(receiver) = method.params.first()
        {
            // Ordinary extensions rebind the explicit receiver without gaining
            // the hidden field receiver reserved for annotated type methods.
            self.indentation();
            self.local(*receiver);
            self.output.push_str(" = this;\n");
        }
        let previous_captures = self.captures.len();
        if capture_reset {
            self.indentation();
            write!(self.output, "let captures{} = {{", method.target.0).unwrap();
            for (index, &capture) in method.captures.iter().enumerate() {
                if index > 0 {
                    self.output.push_str(", ");
                }
                let reify = self.reify_receivers.contains(&method.target);
                if reify {
                    self.output.push_str("get ");
                }
                self.local(capture);
                self.output
                    .push_str(if reify { "() { return " } else { ": " });
                self.local_value(capture);
                if reify {
                    self.output.push_str("; }");
                }
            }
            self.output.push_str("};\n");
            self.captures
                .extend(method.captures.iter().map(|&id| (id, method.target)));
            self.capture_resets.push(method.target);
        }
        if self.program.recur_targets[method.target.0].used {
            self.iteration(method.target, method.body, ExprContext::Return);
        } else {
            self.emit(method.body, ExprContext::Return);
        }
        self.captures.truncate(previous_captures);
        if field_reset {
            self.field_resets.pop();
        }
        if capture_reset {
            self.capture_resets.pop();
        }
        if through_this {
            self.this_target = None;
            if let Some(index) = self.self_aliases.iter().position(|t| *t == method.target) {
                self.self_aliases.swap_remove(index);
                let alias = format!(
                    "{}const self{} = this;\n",
                    "  ".repeat(self.indent),
                    method.target.0
                );
                self.insert(start, &alias);
            }
        }
    }

    /// Insert `text` into the output at `at`, the buffer positions when the
    /// text after it began, moving that text's marks, raw segments and record
    /// kit splice sites.
    fn insert(&mut self, at: InsertPoint, text: &str) {
        if text.is_empty() {
            return;
        }
        self.output.insert_str(at.output, text);
        for range in &mut self.raw_segments[at.raw..] {
            range.start += text.len();
            range.end += text.len();
        }
        for site in &mut self.record_kit_sites[at.record_kits..] {
            site.range.start += text.len();
            site.range.end += text.len();
        }
        if let Some(list) = &mut self.marks {
            for mark in list.list[at.marks..]
                .iter_mut()
                .filter(|mark| mark.output >= at.output)
            {
                mark.output += text.len();
            }
        }
    }

    /// Write the statements of a function's body with `body`, declaring the
    /// operand locals ([`Operands`]) they use ahead of them. Value-position
    /// `let`s bind their locals in its blocks where `hoists`. Labels do not
    /// reach into a function, so its labeled statements number theirs from
    /// 0 ([`Emitter::lifts`]).
    fn operand_scope(&mut self, hoists: bool, body: impl FnOnce(&mut Self)) {
        let start = self.insert_point();
        let outer = self.operands.replace(Operands {
            hoists,
            ..Operands::default()
        });
        let lifts = std::mem::replace(&mut self.lifts, 0);
        body(self);
        self.lifts = lifts;
        let declared = std::mem::replace(&mut self.operands, outer).map_or(0, |o| o.declared);
        if declared == 0 {
            return;
        }
        let mut declaration = "  ".repeat(self.indent);
        declaration.push_str("let ");
        for index in 0..declared {
            if index > 0 {
                declaration.push_str(", ");
            }
            write!(declaration, "operand{index}").unwrap();
        }
        declaration.push_str(";\n");
        // The body's marks and raw segments follow the declaration.
        self.insert(start, &declaration);
    }

    /// Write `body`, which may run apart from the evaluation of the function
    /// being written, without that function's operand locals.
    fn without_operands(&mut self, body: impl FnOnce(&mut Self)) {
        let outer = self.operands.take();
        body(self);
        self.operands = outer;
    }

    /// Open a function that is called where it is written, around the
    /// expression `id` of the function being written: `(function () {` (or
    /// `(() => {` when `arrow`). When `id` awaits, in an `^:async` method,
    /// the function is an awaited async one, `(await (async function () {`,
    /// as upstream's `iife-open` writes it, so that the `await` stays legal.
    /// Its `return`s then box their value ([`Emitter::return_open`]), which
    /// [`Emitter::iife_close`] unboxes, `(await ...)[0]`: unlike upstream's,
    /// such a wrapper never adopts a Promise that its expression produces,
    /// so a value is the same whether or not `Advanced` removes the wrapper
    /// (folding a `let`, a `do` as a comma expression). A wrapper whose
    /// expression does not await stays a plain function.
    fn iife_open(&mut self, id: ExprId, arrow: bool) -> Wrapper {
        let asynchronous = self.asynchronous && crate::program_fragment::awaits(self.program, id);
        self.output
            .push_str(if asynchronous { "(await (async " } else { "(" });
        self.output
            .push_str(if arrow { "() => {" } else { "function () {" });
        Wrapper {
            asynchronous,
            outer_boxed: std::mem::replace(&mut self.boxed_return, asynchronous),
            outer_lift: self
                .operands
                .as_mut()
                .and_then(|operands| operands.lift.take()),
            outer_this: if arrow {
                self.this_target
            } else {
                self.this_target.take()
            },
        }
    }

    /// Close and call a function [`Emitter::iife_open`] opened.
    fn iife_close(&mut self, wrapper: Wrapper) {
        self.output.push_str("})()");
        if wrapper.asynchronous {
            self.output.push_str(")[0]");
        }
        self.boxed_return = wrapper.outer_boxed;
        self.this_target = wrapper.outer_this;
        if let Some(operands) = &mut self.operands {
            operands.lift = wrapper.outer_lift;
        }
    }

    /// Begin returning a value from the function being written: `return `,
    /// or `return [` in an awaited wrapper ([`Emitter::iife_open`]).
    fn return_open(&mut self) {
        if let Some(lift) = self.operands.as_ref().and_then(|operands| operands.lift) {
            match lift.target {
                Lifted::Local(local) => self.local(local),
                Lifted::Operand(operand) => write!(self.output, "operand{operand}").unwrap(),
            }
            self.output.push_str(" = ");
            return;
        }
        self.output.push_str(if self.boxed_return {
            "return ["
        } else {
            "return "
        });
    }

    /// End a value [`Emitter::return_open`] began.
    fn return_close(&mut self) {
        if let Some(lift) = self.operands.as_ref().and_then(|operands| operands.lift) {
            write!(self.output, "; break recur_{}", lift.label).unwrap();
            return;
        }
        if self.boxed_return {
            self.output.push(']');
        }
    }

    fn function_value(&self, mut id: ExprId) -> bool {
        loop {
            match &self.program.exprs[id.0].kind {
                ExprKind::Do(items) if !items.is_empty() => id = *items.last().unwrap(),
                ExprKind::WithMeta { value, .. } => id = *value,
                ExprKind::Let { body, .. } | ExprKind::LetFn { body, .. } => id = *body,
                ExprKind::Fn { .. } => return !self.program.macro_functions.contains(&id),
                _ => return false,
            }
        }
    }

    fn definition_value(&mut self, id: ExprId) {
        // A referenced dispatcher can be compiled in another namespace before
        // its MultiFn consumer is analyzed. Function roots use consuming-task
        // runtime reads and shareable arity dispatchers, just like inline
        // methods. Actual user captures still undergo publication.
        let previous = self.native_multimethod_function;
        if self.native_forms && self.function_value(id) {
            self.native_multimethod_function = true;
        }
        self.callback_value(id);
        self.native_multimethod_function = previous;
    }

    fn function(&mut self, name: Option<LocalId>, methods: &[FnMethod], macro_function: bool) {
        // Any ordinary callback can be retained by memoize, including one
        // passed through a first-class constructor or another helper. Resolve
        // runtime reads in its consumer just as for function roots. User
        // captures still undergo the engine's publication check.
        let previous = self.native_multimethod_function;
        if self.native_forms && !macro_function {
            self.native_multimethod_function = true;
        }
        self.function_with_ifn_captures(name, methods, macro_function, false);
        self.native_multimethod_function = previous;
    }

    fn function_with_ifn_captures(
        &mut self,
        name: Option<LocalId>,
        methods: &[FnMethod],
        macro_function: bool,
        ifn_call: bool,
    ) {
        if methods.len() == 1 && methods[0].rest.is_none() {
            // A single fixed method deliberately retains ordinary JS missing/
            // extra argument behavior, with no dispatcher or runtime prelude.
            self.method_with_ifn_captures(name, &methods[0], ifn_call);
            return;
        }
        let entries: Vec<String> = (0..methods.len())
            .map(|index| format!("m{index}"))
            .collect();
        let apply_null =
            self.native_forms && !macro_function && methods.iter().any(|m| m.rest.is_some());
        if self.native_forms && !macro_function && name.is_some() {
            // Define the methods inside a named dispatcher so they capture
            // its immutable self binding, rather than a forward binding cell
            // that cannot publish with a memoized callback.
            if apply_null {
                self.output.push_str("__rt.fnApplyNull(");
            }
            // A discarded named fn must remain an expression, so JavaScript
            // cannot hoist a declaration into its enclosing scope.
            self.output.push('(');
            self.named_dispatcher(&entries, methods, macro_function, name);
            self.output.push(')');
            if apply_null {
                self.output.push(')');
            }
            return;
        }
        self.output.push_str("(() => {\n");
        self.indent += 1;
        for (entry, method) in entries.iter().zip(methods) {
            self.indentation();
            write!(self.output, "const {entry} = ").unwrap();
            self.method_with_ifn_captures(None, method, ifn_call);
            self.output.push_str(";\n");
        }
        let keyword = name.map_or("const ", |name| self.local_declaration_keyword(name));
        let function = name.map_or_else(|| "f".into(), |name| format!("l{}", name.0));
        self.indentation();
        write!(self.output, "{keyword}{function} = ").unwrap();
        self.dispatcher(&entries, methods, macro_function);
        self.output.push_str(";\n");
        self.arity_properties(&function, &entries, methods, macro_function, true);
        self.indentation();
        if apply_null {
            // Preserve applyTo's null receiver without mutable JS arity
            // properties that would prevent the function from publishing.
            writeln!(self.output, "return __rt.fnApplyNull({function});").unwrap();
        } else {
            writeln!(self.output, "return {function};").unwrap();
        }
        self.indent -= 1;
        self.indentation();
        self.output.push_str("})()");
    }

    /// The `arguments.length` dispatcher over methods bound to `entries`:
    /// `function(a0, a1) { switch (arguments.length) { ... } }`. Over
    /// `^:async` methods it is an `async function`, as upstream's front
    /// function of a multi-arity or variadic `fn` is, so an arity error
    /// rejects the call's Promise instead of throwing.
    fn dispatcher(&mut self, entries: &[String], methods: &[FnMethod], macro_function: bool) {
        self.named_dispatcher(entries, methods, macro_function, None);
    }

    fn named_dispatcher(
        &mut self,
        entries: &[String],
        methods: &[FnMethod],
        macro_function: bool,
        name: Option<LocalId>,
    ) {
        self.function_mark();
        if methods.iter().any(|method| method.asynchronous) {
            self.output.push_str("async ");
        }
        self.output.push_str("function");
        if let Some(name) = name {
            write!(self.output, " l{}", name.0).unwrap();
        }
        self.output.push('(');
        let count = if macro_function {
            1
        } else {
            methods
                .iter()
                .map(|m| m.params.len() + usize::from(m.rest.is_some()))
                .max()
                .unwrap()
        };
        for index in 0..count {
            if index > 0 {
                self.output.push_str(", ");
            }
            write!(self.output, "a{index}").unwrap();
        }
        self.output.push_str(") {\n");
        self.indent += 1;
        if name.is_some() {
            for (entry, method) in entries.iter().zip(methods) {
                self.indentation();
                write!(self.output, "const {entry} = ").unwrap();
                self.method_with_ifn_captures(None, method, false);
                self.output.push_str(";\n");
            }
        }
        self.indentation();
        self.output.push_str("switch (arguments.length) {\n");
        self.indent += 1;
        for (entry, method) in entries
            .iter()
            .zip(methods)
            .filter(|(_, m)| m.rest.is_none())
        {
            self.indentation();
            writeln!(
                self.output,
                "case {}: return {entry}.apply(this, arguments);",
                method.params.len()
            )
            .unwrap();
        }
        self.indentation();
        if let Some((entry, method)) = entries.iter().zip(methods).find(|(_, m)| m.rest.is_some()) {
            // A multi-arity variadic function rejects counts that match no fixed
            // arity and are below the variadic arm's fixed prefix (light-cljs-1231).
            // Emit `case` labels for every uncovered count below the prefix so V8
            // keeps a single Smi dispatch with no extra bytecode in `default:`;
            // omit them when every count below the prefix already has a fixed
            // `case` or when the function is single-arity variadic.
            let prefix = method.params.len();
            let min_arity = if macro_function { 2 } else { 0 };
            let uncovered: Vec<usize> = if methods.len() > 1 {
                (min_arity..prefix)
                    .filter(|&arity| {
                        !methods
                            .iter()
                            .any(|m| m.rest.is_none() && m.params.len() == arity)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            if !uncovered.is_empty() {
                let arity_expr = if macro_function {
                    "(arguments.length - 2)"
                } else {
                    "arguments.length"
                };
                for arity in &uncovered {
                    writeln!(self.output, "case {arity}:").unwrap();
                    self.indentation();
                }
                writeln!(
                    self.output,
                    "  throw new Error(\"Invalid arity: \" + {arity_expr});"
                )
                .unwrap();
                self.indentation();
            }
            write!(self.output, "default: return {entry}.call(this, ").unwrap();
            for i in 0..prefix {
                write!(self.output, "arguments[{i}], ").unwrap();
            }
            if self.native_forms && self.native_multimethod_function {
                // A native variadic dispatcher must not capture the task's
                // runtime just to construct its immutable rest argument.
                writeln!(
                    self.output,
                    "((args) => {{ if (args.length <= {}) return null; let rest = __rt.formList(); for (let i = args.length - 1; i >= {}; i--) rest = __rt.formConj(rest, args[i]); return rest; }})(arguments));",
                    method.params.len(), method.params.len()
                )
                .unwrap();
            } else {
                self.rt(RuntimeName::export("fnRest"));
                writeln!(self.output, "(arguments, {prefix}));").unwrap();
            }
        } else {
            self.output.push_str(if macro_function {
                "default: throw new Error(\"Invalid arity: \" + (arguments.length - 2));\n"
            } else {
                "default: throw new Error(\"Invalid arity: \" + arguments.length);\n"
            });
        }
        self.indent -= 1;
        self.indentation();
        self.output.push_str("}\n");
        self.indent -= 1;
        self.indentation();
        self.output.push('}');
    }

    /// The arity properties of the dispatcher `function` over methods bound to
    /// `entries`: one statement each, or with `statements` false, each after
    /// `, ` as the items of a comma expression.
    fn arity_properties(
        &mut self,
        function: &str,
        entries: &[String],
        methods: &[FnMethod],
        macro_function: bool,
        statements: bool,
    ) {
        // Native calls use the dispatcher itself, including through apply.
        // Attaching the legacy arity acceleration properties would allocate
        // a mutable JS property record and prevent ordinary callbacks from
        // publishing with memoized state or multimethod tables. Macro functions
        // keep the properties the host uses to check their public arity.
        if self.native_forms && self.native_multimethod_function && !macro_function {
            return;
        }
        let end = if statements { ";\n" } else { "" };
        let start = |emitter: &mut Self| {
            if statements {
                emitter.indentation();
            } else {
                emitter.output.push_str(", ");
            }
        };
        for (entry, method) in entries.iter().zip(methods) {
            start(self);
            if method.rest.is_some() {
                write!(
                    self.output,
                    "{function}.cljs$core$IFn$_invoke$arity$variadic = {entry}{end}"
                )
                .unwrap();
                start(self);
                write!(
                    self.output,
                    "{function}.cljs$lang$maxFixedArity = {}{end}",
                    method.params.len()
                )
                .unwrap();
                start(self);
                write!(self.output, "{function}.cljs$lang$applyTo = ").unwrap();
                self.rt(RuntimeName::export("fnApplyTo"));
                write!(self.output, "({entry}, {}){end}", method.params.len()).unwrap();
            } else {
                write!(
                    self.output,
                    "{function}.cljs$core$IFn$_invoke$arity${} = {entry}{end}",
                    method.params.len()
                )
                .unwrap();
            }
        }
        if macro_function && methods.iter().all(|method| method.rest.is_none()) {
            start(self);
            write!(
                self.output,
                "{function}.cljs$lang$maxFixedArity = {}{end}",
                methods
                    .iter()
                    .map(|method| method.params.len())
                    .max()
                    .unwrap()
            )
            .unwrap();
        }
    }

    /// The definition of `global`, whose initializer `init` is the `fn`
    /// expression `function` in one-form `do`s, with each method bound to an
    /// entry of its own (`FunctionShape::Entries`, `crate::call_shapes`):
    /// `(g3_0 = function() {...}, g3_1 = function(l2) {...})`. With a
    /// `dispatcher` the global is the dispatcher over the same entries, with
    /// its arity properties, and the value of the definition. The dispatcher
    /// reads the entries' bindings, or with `Some(true)` (a definition that
    /// may run again, which rebinds them) holds this evaluation's entries.
    /// `declared` writes it as the statement that declares what it binds
    /// ([`Emitter::declared_def`]), `var g3_0 = ..., g3 = ...;`, with the
    /// dispatcher's arity properties as statements after it.
    fn method_entries(
        &mut self,
        global: GlobalId,
        init: ExprId,
        function: ExprId,
        dispatcher: Option<bool>,
        declared: bool,
    ) {
        let _ = init;
        let program = self.program;
        let ExprKind::Fn { methods, .. } = &program.exprs[function.0].kind else {
            unreachable!("method entries of a fn")
        };
        let site = self.site.replace(function);
        let entries: Vec<String> = (0..methods.len())
            .map(|index| format!("g{}_{index}", global.0))
            .collect();
        self.output.push_str(if declared { "var " } else { "(" });
        // Without a dispatcher, only the methods a direct call selects
        // (light-cljs-421).
        let shapes = self.shapes.expect("entries come from call shapes");
        let mut bound = 0;
        for (index, (entry, method)) in entries.iter().zip(methods).enumerate() {
            if !shapes.entry_used(global, index) {
                continue;
            }
            if bound > 0 {
                self.output.push_str(", ");
            }
            bound += 1;
            write!(self.output, "{entry} = ").unwrap();
            if declared {
                self.declared_in_place
                    .as_mut()
                    .expect("declarations in place")
                    .insert(entry.clone());
            }
            self.method_with_ifn_captures(None, method, false);
        }
        if bound == 0 && !declared {
            self.output.push_str("null");
        }
        let separator = if bound == 0 { "" } else { ", " };
        if declared && dispatcher.is_some() {
            self.declared_in_place
                .as_mut()
                .expect("declarations in place")
                .insert(format!("g{}", global.0));
        }
        match dispatcher {
            // Declared in place, `var g3_0 = ..., g3 = ...;`, and then the
            // arity properties as statements of their own.
            Some(false) if declared => {
                let name = format!("g{}", global.0);
                write!(self.output, "{separator}{name} = ").unwrap();
                self.dispatcher(&entries, methods, false);
                self.output.push_str(";\n");
                self.arity_properties(&name, &entries, methods, false, true);
                self.site = site;
                return;
            }
            Some(false) => {
                let name = format!("g{}", global.0);
                write!(self.output, ", {name} = ").unwrap();
                self.dispatcher(&entries, methods, false);
                self.arity_properties(&name, &entries, methods, false, false);
                write!(self.output, ", {name}").unwrap();
            }
            // `g3 = (() => { const m0 = g3_0; ...; return f; })()`.
            Some(true) => {
                let name = format!("g{}", global.0);
                let separator = if declared { separator } else { ", " };
                writeln!(self.output, "{separator}{name} = (() => {{").unwrap();
                self.indent += 1;
                let held: Vec<String> = (0..methods.len())
                    .map(|index| format!("m{index}"))
                    .collect();
                for (held, entry) in held.iter().zip(&entries) {
                    self.indentation();
                    writeln!(self.output, "const {held} = {entry};").unwrap();
                }
                self.indentation();
                self.output.push_str("const f = ");
                self.dispatcher(&held, methods, false);
                self.output.push_str(";\n");
                self.arity_properties("f", &held, methods, false, true);
                self.indentation();
                self.output.push_str("return f;\n");
                self.indent -= 1;
                self.indentation();
                self.output.push_str("})()");
                if !declared {
                    write!(self.output, ", {name}").unwrap();
                }
            }
            None => (),
        }
        self.output.push_str(if declared { ";\n" } else { ")" });
        self.site = site;
    }

    /// The bindings of the local function `function` with method entries,
    /// bound by `local` to `init` (a `fn` in one-form `do`s), in place of the
    /// local's: `const l5_0 = function(l6) {...};` for each method that a call
    /// selects and that reads the scope ([`Placement::Scoped`]). Hoisted
    /// methods are constant table entries, declared at their first call
    /// ([`Emitter::hoisted_method`]). In a value-position `let` that
    /// [`Emitter::hoists`] (`hoisted`), each is an assignment, `l5_0 =
    /// function(l6) {...}, `, to a local of the function being written.
    fn local_entries(&mut self, init: ExprId, function: &LocalFunction, hoisted: bool) {
        let _ = init;
        let program = self.program;
        let ExprKind::Fn { methods, .. } = &program.exprs[function.function.0].kind else {
            unreachable!("entries of a fn")
        };
        let site = self.site.replace(function.function);
        for (index, (method, placement)) in methods.iter().zip(&function.placements).enumerate() {
            if *placement != Placement::Scoped {
                continue;
            }
            if hoisted {
                self.hoist(function.local, Some(index));
                write!(self.output, "l{}_{index} = ", function.local.0).unwrap();
                self.method_with_ifn_captures(None, method, false);
                self.output.push_str(", ");
            } else {
                self.indentation();
                write!(self.output, "const l{}_{index} = ", function.local.0).unwrap();
                self.method_with_ifn_captures(None, method, false);
                self.output.push_str(";\n");
            }
        }
        self.site = site;
    }

    /// The constant table entry of method `method` of the local function
    /// `function` (`Placement::Hoisted`), `const k<n> = function(l6) {...};`,
    /// declared on first use. The method reads no local of an enclosing
    /// scope, so it is written as at the top level. Its entry is numbered
    /// before its body is written, so that the body can call it and the other
    /// hoisted methods it reaches; the body runs only after the table loads.
    fn hoisted_method(&mut self, function: ExprId, method: usize) -> usize {
        let key = ConstantKey::Method { function, method };
        let constants = self
            .constants
            .as_mut()
            .expect("methods are hoisted at Advanced");
        if let Some(&number) = constants.numbers.get(&key) {
            return number;
        }
        let number = constants.lazy.len();
        let slice_mode = constants.slice_id.is_some();
        constants.lazy.push(false);
        constants.functions += 1;
        if slice_mode {
            constants.entries.push(LocalConstant {
                key: key.clone(),
                lazy: false,
                value: String::new(),
                finalized_order: 0,
                marks: Vec::new(),
                record_kit_sites: Vec::new(),
            });
        }
        if let Some(chunks) = &mut self.chunks {
            chunks.method(number, key.label());
        }
        self.constants.as_mut().unwrap().numbers.insert(key, number);
        let program = self.program;
        let ExprKind::Fn { methods, .. } = &program.exprs[function.0].kind else {
            unreachable!("a hoisted method of a fn")
        };
        let output = std::mem::take(&mut self.output);
        let record_kit_sites = std::mem::take(&mut self.record_kit_sites);
        let indent = std::mem::replace(&mut self.indent, 1);
        let captures = std::mem::take(&mut self.captures);
        let reify_captures = std::mem::take(&mut self.reify_captures);
        let reify_receivers = std::mem::take(&mut self.reify_receivers);
        let capture_resets = std::mem::take(&mut self.capture_resets);
        let field_resets = std::mem::take(&mut self.field_resets);
        let returned_definition = self.returned_definition.take();
        let site = self.site.replace(function);
        let raw = self.raw_segments.len();
        let marks = self.marks_len();
        self.method_with_ifn_captures(None, &methods[method], false);
        debug_assert_eq!(
            self.raw_segments.len(),
            raw,
            "a hoisted method holds raw JavaScript"
        );
        self.site = site;
        self.returned_definition = returned_definition;
        self.field_resets = field_resets;
        self.capture_resets = capture_resets;
        self.reify_receivers = reify_receivers;
        self.reify_captures = reify_captures;
        self.captures = captures;
        self.indent = indent;
        let value = std::mem::replace(&mut self.output, output);
        let hoisted_sites = std::mem::replace(&mut self.record_kit_sites, record_kit_sites);
        if slice_mode {
            let entry_marks = self
                .marks
                .as_mut()
                .map_or_else(Vec::new, |m| m.split_off(marks));
            let constants = self.constants.as_mut().unwrap();
            let finalized_order = constants.next_finalized;
            constants.next_finalized += 1;
            let entry = &mut constants.entries[number];
            entry.value = value;
            entry.finalized_order = finalized_order;
            entry.marks = entry_marks;
            entry.record_kit_sites = hoisted_sites;
        } else {
            let declaration = format!("  const k{number} = ");
            let at = self.constants.as_ref().unwrap().declarations.len() + declaration.len();
            self.take_marks(marks, at);
            for mut site in hoisted_sites {
                site.range.start += at;
                site.range.end += at;
                self.constant_record_kit_sites.push(site);
            }
            let declarations = &mut self.constants.as_mut().unwrap().declarations;
            let start = declarations.len();
            writeln!(declarations, "{declaration}{value};").unwrap();
            // A chunked build declares the method in the chunk of its function.
            if let Some(chunks) = &mut self.chunks {
                chunks.declared(number, start..declarations.len());
            }
        }
        number
    }

    /// A call whose method is chosen at compile time (`crate::call_shapes`):
    /// its entry, `g3_1(a)`, `l5_1(a)` or `k4(a)`, or the callee itself when it
    /// is the method, `g3(a, b)`. A variadic method receives the rest sequence
    /// its dispatcher would build, `g3_2(a, rt$fnRest([b, c], 0))`, or `null`.
    /// A method that may read `this` keeps `.call(null, ...)`.
    fn direct_call(&mut self, callee: ExprId, args: &[ExprId], direct: DirectCall) {
        match direct.entry {
            Some(Entry::Global { global, method }) => {
                write!(self.output, "g{}_{method}", global.0).unwrap();
            }
            Some(Entry::Scoped { local, method }) => {
                write!(self.output, "l{}_{method}", local.0).unwrap();
            }
            Some(Entry::Hoisted { function, method }) => {
                let number = self.hoisted_method(function, method);
                self.constant_reference(number);
            }
            // A member read, `captures3.l5`, would pass its object as `this`.
            None => match self.program.exprs[callee.0].kind {
                ExprKind::Local(local) if !self.plain_local(local) => {
                    self.output.push_str("(0, ");
                    self.value(callee);
                    self.output.push(')');
                }
                _ => self.value(callee),
            },
        }
        let mut first = !direct.receiver;
        self.output
            .push_str(if direct.receiver { ".call(null" } else { "(" });
        let fixed = direct.rest.unwrap_or(args.len());
        for &arg in &args[..fixed] {
            if !std::mem::take(&mut first) {
                self.output.push_str(", ");
            }
            self.value(arg);
        }
        if direct.rest.is_some() {
            if !first {
                self.output.push_str(", ");
            }
            if args.len() > fixed {
                self.rt(RuntimeName::export("fnRest"));
                self.output.push_str("([");
                self.arguments(&args[fixed..]);
                self.output.push_str("], 0)");
            } else {
                self.output.push_str("null");
            }
        }
        self.output.push(')');
    }

    /// At `Advanced`, the local function that the `let` or `letfn` local
    /// `local` binds, when its methods are bound to entries without a
    /// dispatcher (`crate::call_shapes`, "Local functions").
    fn local_function(&self, local: LocalId) -> Option<&'a LocalFunction> {
        self.shapes.and_then(|shapes| shapes.local_function(local))
    }

    /// Whether [`Emitter::local_value`] writes `id` as an identifier, rather
    /// than a member read.
    fn plain_local(&self, id: LocalId) -> bool {
        !self.captures.iter().any(|(local, _)| *local == id)
            && !self.reify_captures.iter().any(|(local, _)| *local == id)
            && !self.program.field_bindings.contains_key(&id)
    }

    /// Whether the `do` form `id` may be a comma expression in value
    /// position: none of its forms reads the function scope (`arguments`, or
    /// `this` from raw JavaScript), which a function around them would
    /// replace, or holds a definition with `:test` metadata, which skips its
    /// test when it is the value a function returns, or enters a namespace.
    /// The [`SCOPE_READ`], [`SCOPE_CLOSURE`] and [`SCOPE_STATEMENT`] flags of
    /// `id`, computed for it and the expressions in it once per emission,
    /// each from its children's. A function's body has a scope of its own,
    /// so it adds none.
    fn scope_flags(&mut self, id: ExprId) -> u8 {
        if let ScopeFlags::Shared(flags) = self.scope_flags {
            debug_assert!(flags[id.0] & SCOPE_DONE != 0);
            return flags[id.0];
        }
        let program = self.program;
        let own_flags = |id: ExprId| -> Option<u8> {
            match program.exprs[id.0].kind {
                ExprKind::JsArguments
                | ExprKind::CopyArguments(_)
                | ExprKind::JsTemplate { .. }
                // A statement-position `this-as` reads the `this` of the
                // function around it, which a wrapper gives its own.
                | ExprKind::ThisAs { .. }
                | ExprKind::Def { test: Some(_), .. } => Some(SCOPE_READ),
                ExprKind::Fn { .. } | ExprKind::Reify { .. } => Some(SCOPE_CLOSURE),
                // A type's methods may read the scope's locals.
                ExprKind::DefType { .. } | ExprKind::ExtendType { .. } => {
                    Some(SCOPE_READ | SCOPE_CLOSURE)
                }
                _ if program.namespace_entries.contains_key(&id) => Some(SCOPE_READ),
                _ => None,
            }
        };
        let statement_flag = |id: ExprId| -> u8 {
            match program.exprs[id.0].kind {
                ExprKind::Loop { .. }
                | ExprKind::Case { default: None, .. }
                | ExprKind::Throw(_)
                | ExprKind::Binding { .. }
                | ExprKind::WithOutStr(_)
                | ExprKind::Try { .. } => SCOPE_STATEMENT,
                _ => 0,
            }
        };
        if matches!(self.scope_flags, ScopeFlags::Pending) && self.unit_root.is_some() {
            self.scope_flags = ScopeFlags::Sparse(HashMap::new());
        }
        if let ScopeFlags::Sparse(flags) = &mut self.scope_flags {
            if let Some(&done) = flags.get(&id) {
                return done;
            }
            let mut pending = vec![(id, false)];
            while let Some((id, expanded)) = pending.pop() {
                if flags.contains_key(&id) {
                    continue;
                }
                if let Some(own) = own_flags(id) {
                    flags.insert(id, own | SCOPE_DONE);
                    continue;
                }
                if expanded {
                    let mut computed = SCOPE_DONE | statement_flag(id);
                    visit_children(&program.exprs[id.0].kind, |child| {
                        computed |= flags[&child];
                    });
                    flags.insert(id, computed);
                } else {
                    pending.push((id, true));
                    visit_children(&program.exprs[id.0].kind, |child| {
                        if !flags.contains_key(&child) {
                            pending.push((child, false));
                        }
                    });
                }
            }
            return flags[&id];
        }
        let flags = match &mut self.scope_flags {
            ScopeFlags::Pending => {
                self.scope_flags = ScopeFlags::Owned(vec![0; program.exprs.len()]);
                let ScopeFlags::Owned(flags) = &mut self.scope_flags else {
                    unreachable!()
                };
                flags
            }
            ScopeFlags::Owned(flags) => flags,
            ScopeFlags::Shared(_) | ScopeFlags::Sparse(_) => unreachable!(),
        };
        if flags[id.0] & SCOPE_DONE != 0 {
            return flags[id.0];
        }
        let mut pending = vec![(id, false)];
        while let Some((id, expanded)) = pending.pop() {
            if flags[id.0] & SCOPE_DONE != 0 {
                continue;
            }
            if let Some(own) = own_flags(id) {
                flags[id.0] = own | SCOPE_DONE;
                continue;
            }
            if expanded {
                let mut computed = SCOPE_DONE | statement_flag(id);
                visit_children(&program.exprs[id.0].kind, |child| {
                    computed |= flags[child.0];
                });
                flags[id.0] = computed;
            } else {
                pending.push((id, true));
                visit_children(&program.exprs[id.0].kind, |child| {
                    if flags[child.0] & SCOPE_DONE == 0 {
                        pending.push((child, false));
                    }
                });
            }
        }
        flags[id.0]
    }

    /// Whether the value-position `let` or `letfn` `id` is the comma
    /// expression `(l5 = init, body)` rather than a function called where it
    /// is written (light-cljs-420), its locals declared ahead of the statement
    /// it is in ([`Emitter::emit`]): at `Advanced` or in a compile-time unit
    /// in a function's body, where no form in it reads the function scope that
    /// a wrapper would replace ([`Emitter::sequence_keeps_scope`]). The
    /// statement runs once for each evaluation of the `let`, so the block
    /// around it gives each evaluation, such as one per loop iteration, fresh
    /// locals for functions to capture.
    fn hoists(&mut self, id: ExprId) -> bool {
        (self.lowers_statements()
            || (self.compile_time_opt()
                && self
                    .operands
                    .as_ref()
                    .is_some_and(|operands| operands.hoists && operands.statement)))
            && self.scope_flags(id) & SCOPE_READ == 0
    }

    /// Whether a value-position statement being written may be lowered
    /// without a wrapper ([`Emitter::hoists`], [`Emitter::lifts`]): at
    /// `Advanced`, which only an application's emission is, in a function's
    /// body. Below it, as in every compile-time and interactive unit, nothing
    /// is lifted, so [`Emitter::head`] asks nothing of the program
    /// (light-cljs-425).
    fn lowers_statements(&self) -> bool {
        self.shapes.is_some()
            && self
                .operands
                .as_ref()
                .is_some_and(|operands| operands.hoists && operands.statement)
    }

    /// The value-position `let` or `letfn` that [`Emitter::hoists`]:
    /// `(l5 = init, l6_0 = function () {...}, body)`, declaring its locals
    /// ahead of the statement it is in.
    /// Where no function in it may capture its locals, they are operand
    /// locals of the function being written instead ([`Operands`]), each
    /// taken from `live` up until its body is written, `(operand0 = init,
    /// body)`: a few names, each read throughout the program, compress
    /// better than a fresh name per `let`.
    fn hoisted_let(&mut self, id: ExprId, bindings: &[(LocalId, ExprId)], body: ExprId) {
        self.output.push('(');
        let non_fn_base = self.non_fn_locals.len();
        if self.scope_flags(id) & SCOPE_CLOSURE == 0 {
            let operands = self.operands.as_ref().expect("a function body hoists");
            let base = operands.live;
            let saved_undo = self.operand_undo.len();
            for &(local, init) in bindings {
                let non_fn = self.is_non_fn_binding(local, init);
                let operand = self.operands.as_ref().unwrap().live;
                write!(self.output, "operand{operand} = ").unwrap();
                self.value(init);
                self.output.push_str(", ");
                let operands = self.operands.as_mut().unwrap();
                operands.live = operand + 1;
                operands.declared = operands.declared.max(operand + 1);
                let prev = self.operand_locals.insert(local, operand as u32);
                self.operand_undo.push((local, prev));
                if non_fn {
                    self.non_fn_locals.push(local);
                }
            }
            self.value(body);
            self.non_fn_locals.truncate(non_fn_base);
            for (local, prev) in self.operand_undo.drain(saved_undo..).rev() {
                match prev {
                    Some(operand) => {
                        self.operand_locals.insert(local, operand);
                    }
                    None => {
                        self.operand_locals.remove(&local);
                    }
                }
            }
            self.operands.as_mut().unwrap().live = base;
            self.output.push(')');
            return;
        }
        for &(local, init) in bindings {
            let non_fn = self.is_non_fn_binding(local, init);
            if let Some(function) = self.local_function(local) {
                self.local_entries(init, function, true);
            } else {
                self.hoist(local, None);
                self.local(local);
                self.output.push_str(" = ");
                self.value(init);
                self.output.push_str(", ");
            }
            if non_fn {
                self.non_fn_locals.push(local);
            }
        }
        self.value(body);
        self.non_fn_locals.truncate(non_fn_base);
        self.output.push(')');
    }

    /// Whether the value-position expression `id`, the first that a
    /// statement evaluates (a `let` or `loop` binding's initializer, or an
    /// `if`'s test), is statements ahead of it ([`Emitter::lifted`]) rather
    /// than a function called where it is written (light-cljs-420): at
    /// `Advanced` in a function's body, where it reads no function scope that
    /// a wrapper would replace, for an expression that only a wrapper writes
    /// in value position, and a `let` or `if` with one in it.
    fn lifts(&mut self, id: ExprId) -> bool {
        if !self.lowers_statements() {
            return false;
        }
        let flags = self.scope_flags(id);
        if flags & SCOPE_READ != 0 {
            return false;
        }
        match &self.program.exprs[id.0].kind {
            ExprKind::Loop { .. }
            | ExprKind::Case { default: None, .. }
            | ExprKind::Throw(_)
            | ExprKind::Binding { .. }
            | ExprKind::WithOutStr(_) => true,
            ExprKind::Try {
                catches, finally, ..
            } => !catches.is_empty() || finally.is_some(),
            ExprKind::Let { .. } => {
                flags & SCOPE_STATEMENT != 0 && self.short_circuit(id, true).is_none()
            }
            ExprKind::LetFn { .. } => flags & SCOPE_STATEMENT != 0,
            ExprKind::If { .. } => flags & SCOPE_STATEMENT != 0,
            _ => false,
        }
    }

    /// The expression `id` that [`Emitter::lifts`] as statements in a
    /// labeled block, `recur_0: { ... }`, in which each value it returns is
    /// assigned to `target` instead, `l5 = value; break recur_0;`. A label
    /// need differ only from those of the blocks around it, so it numbers
    /// the lifted blocks around it: the same few labels, as the same few
    /// names, compress better than a label per block.
    fn lifted(&mut self, id: ExprId, target: Lifted) {
        let label = self.lifts;
        self.lifts += 1;
        self.indentation();
        writeln!(self.output, "recur_{label}: {{").unwrap();
        self.indent += 1;
        let operands = self.operands.as_mut().expect("a function body lifts");
        let outer = operands.lift.replace(Lift { target, label });
        self.emit(id, ExprContext::Return);
        self.operands.as_mut().unwrap().lift = outer;
        self.lifts -= 1;
        self.indent -= 1;
        self.indentation();
        self.output.push_str("}\n");
    }

    /// Where the value-position expression `id` is the first a statement
    /// evaluates, and its [`Emitter::head`] is an expression in it, write
    /// that expression as statements into an operand local, which `id` reads
    /// in its place until [`Emitter::head_written`]: `boolean(operand0)`
    /// rather than `boolean((function () {...})())`.
    fn lift_head(&mut self, id: ExprId) -> Option<HeadLift> {
        let head = self.head(id)?;
        if head == id {
            return None;
        }
        let operand = self.lifted_operand(head);
        // The statement's other operands take operand locals after it.
        self.operands.as_mut().unwrap().live = operand + 1;
        let outer = self.substitute.replace((head, operand));
        let outer_written = std::mem::replace(&mut self.substituted, false);
        Some(HeadLift {
            operand,
            outer,
            outer_written,
        })
    }

    /// The expression in the value-position expression `id` that
    /// [`Emitter::lifts`] and that `id` evaluates before anything else with
    /// an effect, or whose evaluation could change, does: `id` itself, or
    /// the head of the first argument that is no [`Emitter::pure_operand`]
    /// of a call whose callee nothing assigns (a core function the program
    /// does not replace, a [`Emitter::stable_local`], or a global defined
    /// once by a top-level `def`, `crate::call_shapes`), of an `if`'s test,
    /// or of the first initializer or form of a `let` or `do` written as a
    /// comma expression. No evaluation inside a function runs a top-level
    /// `def`, so such a global reads the same before and after the head.
    ///
    /// Only [`Emitter::lifts`] gives a head, so where it lifts nothing
    /// ([`Emitter::lowers_statements`]) there is none, and no
    /// [`Emitter::stable_local`] is asked for.
    fn head(&mut self, id: ExprId) -> Option<ExprId> {
        if !self.lowers_statements() {
            return None;
        }
        let program = self.program;
        let mut node = id;
        loop {
            if self.lifts(node) {
                return Some(node);
            }
            node = match &program.exprs[node.0].kind {
                ExprKind::Call { callee, args } => {
                    let pure = match program.exprs[callee.0].kind {
                        ExprKind::CoreFn(core) => !self.replaced(core.runtime_name()),
                        ExprKind::Local(local) => self.stable_local(local),
                        // Nothing assigns the global after its definition.
                        ExprKind::Global(global) => self
                            .shapes
                            .is_some_and(|shapes| shapes.defined_once(global)),
                        _ => false,
                    };
                    if !pure || self.short_circuit(node, true).is_some() {
                        return None;
                    }
                    args.iter().copied().find(|&arg| !self.pure_operand(arg))?
                }
                ExprKind::If { test, .. } => {
                    if self.membership(*test).is_some() {
                        return None;
                    }
                    match program.exprs[test.0].kind {
                        ExprKind::BooleanHint(value) => value,
                        _ => *test,
                    }
                }
                ExprKind::Let { bindings, .. }
                    if self.short_circuit(node, true).is_none() && self.hoists(node) =>
                {
                    match self.local_function(bindings.first()?.0) {
                        Some(_) => return None,
                        None => bindings[0].1,
                    }
                }
                ExprKind::Do(items) if self.sequence_keeps_scope(node) => items
                    .iter()
                    .copied()
                    .find(|&item| !self.pure_operand(item))?,
                _ => return None,
            };
        }
    }

    /// Whether evaluating `id` has no effect, and gives the same value
    /// whatever is evaluated before it: a literal, a
    /// [`Emitter::stable_local`], or a global defined once by a top-level
    /// `def` ([`Emitter::head`]).
    fn pure_operand(&mut self, id: ExprId) -> bool {
        match self.program.exprs[id.0].kind {
            ExprKind::Nil
            | ExprKind::Bool(_)
            | ExprKind::Number(_)
            | ExprKind::String(_)
            | ExprKind::Keyword(_) => true,
            ExprKind::Local(local) => self.stable_local(local),
            // Nothing assigns the global after its definition.
            ExprKind::Global(global) => self
                .shapes
                .is_some_and(|shapes| shapes.defined_once(global)),
            _ => false,
        }
    }

    /// Whether nothing assigns the local `local` once bound, so that its
    /// read can follow another expression's evaluation: it is written as an
    /// identifier, is no function's parameter (which an escaped `arguments`
    /// object aliases) and no raw `js*` hole (which may assign it).
    /// Only an application's emission asks ([`Emitter::head`]), whose
    /// program is the unit it writes, so the one scan of the program per
    /// emission costs what writing it does: a compile-time unit's program,
    /// which holds every expression before it, is never scanned.
    fn stable_local(&mut self, local: LocalId) -> bool {
        if !self.plain_local(local) {
            return false;
        }
        if matches!(self.assignable_locals, LocalFlags::Pending) {
            self.populate_local_flags(true);
        }
        match &self.assignable_locals {
            LocalFlags::Shared(flags) => !flags[local.0],
            LocalFlags::Owned(flags) => !flags[local.0],
            LocalFlags::Pending => unreachable!(),
        }
    }

    /// The statement that [`Emitter::lift_head`] lifted the head of is
    /// written: its operand local is free again.
    fn head_written(&mut self, lift: Option<HeadLift>) {
        if let Some(HeadLift {
            operand,
            outer,
            outer_written,
        }) = lift
        {
            debug_assert!(self.substituted, "a statement reads its lifted head");
            self.substitute = outer;
            self.substituted = outer_written;
            self.operands.as_mut().unwrap().live = operand;
        }
    }

    /// The expression `id` that [`Emitter::lifts`], into the operand local
    /// it returns, which the statements after them read.
    fn lifted_operand(&mut self, id: ExprId) -> usize {
        let operands = self.operands.as_mut().expect("a function body lifts");
        let operand = operands.live;
        // Nothing in it may take the operand local, as a `finally` clause
        // runs after the assignment.
        operands.live = operand + 1;
        operands.declared = operands.declared.max(operand + 1);
        self.lifted(id, Lifted::Operand(operand));
        self.operands.as_mut().unwrap().live = operand;
        operand
    }

    /// At `Advanced`, a value-position `case` with a default as a chain of
    /// conditional expressions on an operand local holding its test's value
    /// (light-cljs-420), where its statement form tests it with `switch` or
    /// `equal`: `(operand0 = x, operand0 === 1 ? a : operand0 === 2 ? b : c)`,
    /// a keyword's fully qualified name for keyword tests. No function scope
    /// that a wrapper would replace is read in it.
    fn case_value(
        &mut self,
        strict: bool,
        keyword_tests: bool,
        test: ExprId,
        branches: &[(ExprId, ExprId)],
        default: ExprId,
    ) {
        let operands = self.operands.as_mut().expect("case operands");
        let operand = operands.live;
        operands.live = operand + 1;
        operands.declared = operands.declared.max(operand + 1);
        write!(self.output, "(operand{operand} = ").unwrap();
        if keyword_tests {
            if self.constants.is_none() {
                self.value(test);
                write!(self.output, ", operand{operand} = ").unwrap();
                self.rt(RuntimeName::core("isKeyword"));
                write!(self.output, "(operand{operand}) ? ").unwrap();
                self.rt(RuntimeName::core("str"));
                write!(self.output, "(operand{operand}).slice(1) : null").unwrap();
            } else {
                self.rt(RuntimeName::export("keywordFqn"));
                self.output.push('(');
                self.value(test);
                self.output.push(')');
            }
        } else {
            self.value(test);
        }
        self.output.push_str(", ");
        for &(constant, branch) in branches {
            if keyword_tests {
                let ExprKind::Keyword(name) = self.program.exprs[constant.0].kind else {
                    unreachable!("keyword tests")
                };
                let name = &self.program.named_literals[name.0];
                let mut spelling = Vec::new();
                if let Some(namespace) = name.namespace {
                    spelling.extend_from_slice(&self.program.strings[namespace.0]);
                    spelling.push('/' as u16);
                }
                spelling.extend_from_slice(&self.program.strings[name.name.0]);
                write!(self.output, "operand{operand} === ").unwrap();
                self.string_units(&spelling);
            } else if strict {
                write!(self.output, "operand{operand} === ").unwrap();
                self.value(constant);
            } else {
                self.rt(RuntimeName::core("equal"));
                write!(self.output, "(operand{operand}, ").unwrap();
                self.value(constant);
                self.output.push(')');
            }
            self.output.push_str(" ? ");
            self.value(branch);
            self.output.push_str(" : ");
        }
        self.value(default);
        self.output.push(')');
        self.operands.as_mut().unwrap().live = operand;
    }

    /// Declare `l5` (or entry `l5_0`) ahead of the statement being written
    /// ([`Emitter::hoists`]).
    fn hoist(&mut self, local: LocalId, entry: Option<usize>) {
        self.operands
            .as_mut()
            .expect("a function body hoists")
            .hoisted
            .push((local, entry));
    }

    fn sequence_keeps_scope(&self, id: ExprId) -> bool {
        let program = self.program;
        let ExprKind::Do(items) = &program.exprs[id.0].kind else {
            return false;
        };
        if items
            .iter()
            .any(|item| program.namespace_entries.contains_key(item))
        {
            return false;
        }
        let mut pending = vec![id];
        while let Some(id) = pending.pop() {
            match program.exprs[id.0].kind {
                ExprKind::JsArguments
                | ExprKind::CopyArguments(_)
                | ExprKind::JsTemplate { .. }
                | ExprKind::Def { test: Some(_), .. } => return false,
                ExprKind::Fn { .. } => (),
                _ => visit_children(&program.exprs[id.0].kind, |child| pending.push(child)),
            }
        }
        true
    }

    /// A `do` in value position as a comma expression, `(a(), b)`, without
    /// the forms before the last whose evaluation has no effect, or as its
    /// last form alone.
    fn sequence(&mut self, items: &[ExprId]) {
        let Some((&last, before)) = items.split_last() else {
            self.output.push_str("null");
            return;
        };
        let mut effects = Vec::new();
        for &item in before {
            let kind = &self.program.exprs[item.0].kind;
            if !(matches!(
                kind,
                ExprKind::Nil | ExprKind::Bool(_) | ExprKind::Number(_) | ExprKind::String(_)
            ) || self.constant_nodes(item).is_some())
            {
                effects.push(item);
            }
        }
        if effects.is_empty() {
            self.value(last);
            return;
        }
        self.output.push('(');
        for item in effects {
            self.value(item);
            self.output.push_str(", ");
        }
        self.value(last);
        self.output.push(')');
    }

    /// A record type's methods are the runtime's: `makeType` and `defineType`
    /// read them from `typeHooks`, and a method whose slot the program names
    /// is installed where a unit of its effect's `when:` list is kept.
    fn record_runtime(&mut self) {
        self.keep_runtime("recordMethods");
        for &(unit, site) in self.record_methods {
            self.runtime_root(RuntimeName::direct(unit, None), Some(site), NameUse::Keep);
        }
    }

    /// `["x", "y"]`, a type's field names.
    fn type_field_names(&mut self, fields: &[String]) {
        self.output.push('[');
        for (index, field) in fields.iter().enumerate() {
            if index > 0 {
                self.output.push_str(", ");
            }
            self.string_units(&field.encode_utf16().collect::<Vec<_>>());
        }
        self.output.push(']');
    }

    /// Whether methods use JavaScript field access: mutable fields enter
    /// the task runtime's resolver and effect lanes. Raw `deftype*` bodies
    /// and mutable records retain ordinary JavaScript instances.
    fn mutable_type(record: bool, layout: &crate::analyzer::TypeLayout) -> bool {
        if layout.body.is_some() {
            return !record;
        }
        layout.mutable
    }

    /// Whether the method `target` reads fields directly: not
    /// [`Emitter::mutable_type`]. A field read with no type method target
    /// reads a struct unless a field of `target` is mutable. A record's
    /// `^:mutable __hash` does not count: a native record caches its hash
    /// in an atomic, idempotent slot instead.
    fn struct_fields(&self, target: crate::analyzer::RecurTargetId) -> bool {
        *self
            .struct_targets
            .borrow_mut()
            .entry(target)
            .or_insert_with(|| {
                let owner = self.program.exprs.iter().find_map(|expr| match &expr.kind {
                    ExprKind::DefType {
                        record,
                        layout,
                        methods,
                        ..
                    } if methods.iter().any(|(_, m)| m.target == target) => {
                        Some(!Self::mutable_type(*record, layout))
                    }
                    _ => None,
                });
                if let Some(owner) = owner {
                    return owner;
                }
                !self
                    .program
                    .field_bindings
                    .iter()
                    .any(|(local, &(t, mutable))| {
                        mutable
                            && t == target
                            && !(self.program.locals[local.0].name == "__hash"
                                && self.record_target(target))
                    })
            })
    }

    /// Whether the method `target` is a record's: its type has the
    /// record's `__extmap` field.
    fn record_target(&self, target: crate::analyzer::RecurTargetId) -> bool {
        self.program
            .field_bindings
            .iter()
            .any(|(local, &(t, _))| t == target && self.program.locals[local.0].name == "__extmap")
    }

    /// Whether field reads of the method `target` read a native struct: in a
    /// native compile-time unit, a type without mutable fields.
    fn struct_target(&self, target: crate::analyzer::RecurTargetId) -> bool {
        self.native_forms && self.struct_fields(target)
    }

    /// A `deftype` or `defrecord` in a native compile-time unit
    /// (light-cljs-478; docs/native-macros.md, "Protocols and types"): the
    /// runtime's `nativeType` makes the type and installs its methods in
    /// the protocol tables. Mutable deftypes use versioned field cells;
    /// raw bodies and mutable records retain task-owned host instances.
    /// The factories of a struct type construct with `__rt.structNew` and
    /// `__rt.recordFromMap`.
    fn native_def_type(
        &mut self,
        id: ExprId,
        record: bool,
        global: GlobalId,
        layout: &crate::analyzer::TypeLayout,
        methods: &[(MethodDispatch, FnMethod)],
    ) {
        let crate::analyzer::TypeLayout {
            constructor,
            body,
            map_constructor,
            fields,
            ..
        } = layout;
        let mutable = (record || layout.body.is_some()) && Self::mutable_type(record, layout);
        let wrapper = self.iife_open(id, true);
        self.output.push(' ');
        self.product(global);
        self.output.push_str(" = ");
        self.rt(RuntimeName::export("nativeType"));
        self.output.push('(');
        self.type_field_names(fields);
        self.output.push_str(", ");
        self.object_methods(methods, None, EntrySlots::InPlaceOfKey);
        write!(self.output, ", {record}, ").unwrap();
        self.type_name(global);
        // The constructor of a mutable type's instances, and of the
        // JavaScript view a struct's interop reads (`(.-x s)`).
        let members = Self::type_members(fields, record);
        self.output.push_str(", function(");
        self.positional_params(members.len());
        self.output.push_str(") {");
        self.field_assignments(&members);
        // The type itself, made once with the unit's factory.
        let binding = &self.program.globals[global.0];
        let name = format!("{}/{}", binding.namespace, binding.name);
        let names = fields
            .iter()
            .map(|f| quoted(f))
            .collect::<Vec<_>>()
            .join(", ");
        // The fields' JavaScript member names: the struct's own properties.
        let member_names = members[..fields.len()]
            .iter()
            .map(|m| quoted(m))
            .collect::<Vec<_>>()
            .join(", ");
        let index = self.native_types.len();
        let type_intrinsic = if layout.mutable && !mutable {
            "mutableStructType"
        } else {
            "structType"
        };
        self.native_types.push(format!(
            "__rt.{type_intrinsic}({}, __rt.formVector({names}), {record}, __rt.formVector({member_names}))",
            quoted(&name)
        ));
        write!(self.output, " }}, {mutable}, __lightUnitType{index}, ").unwrap();
        self.type_field_names(&members[..fields.len()]);
        self.output.push_str("); ");
        if let Some(constructor) = constructor {
            self.product(*constructor);
            if mutable {
                self.output.push_str(" = (...args) => new ");
                self.global(global);
                self.output.push_str("(...args); ");
            } else {
                self.output.push_str(" = (");
                self.positional_params(fields.len());
                self.output.push_str(") => __rt.structNew(");
                self.global(global);
                for index in 0..fields.len() {
                    write!(self.output, ", a{index}").unwrap();
                }
                self.output.push_str("); ");
            }
        }
        if let Some(map_constructor) = map_constructor
            && mutable
        {
            self.product(*map_constructor);
            self.output.push_str(
                " = () => { throw new Error(\"unsupported operation: map-> of a native macro record with mutable fields\"); }; ",
            );
        } else if let Some(map_constructor) = map_constructor {
            self.product(*map_constructor);
            self.output.push_str(" = value => __rt.recordFromMap(");
            self.global(global);
            self.output.push_str(", value); ");
        }
        self.return_open();
        if let Some(body) = body {
            self.value(*body);
        } else {
            self.product(global);
        }
        self.return_close();
        self.output.push_str("; ");
        self.iife_close(wrapper);
    }

    /// `"ns/T"`, the name of the type that `global` holds.
    fn type_name(&mut self, global: GlobalId) {
        let binding = &self.program.globals[global.0];
        self.string_units(
            &format!("{}/{}", binding.namespace, binding.name)
                .encode_utf16()
                .collect::<Vec<_>>(),
        );
    }

    /// The members a type's constructor assigns, in order: each field under
    /// the name its reads use (`self["w"]`), so that the runtime munges no
    /// name per instance, and a record's three slots.
    fn type_members(fields: &[String], record: bool) -> Vec<String> {
        fields
            .iter()
            .map(|field| crate::analyzer::munge_js_member(field))
            .chain(
                record
                    .then_some(["__meta", "__extmap", "__hash"].map(String::from))
                    .into_iter()
                    .flatten(),
            )
            .collect()
    }

    /// ` this["x"] = a0; this["y"] = a1;`: a constructor's assignments of its
    /// positional parameters to `members`.
    fn field_assignments(&mut self, members: &[String]) {
        for (index, member) in members.iter().enumerate() {
            if member == "__proto__" {
                // An own field like any other: assigning it would set the
                // instance's prototype.
                write!(
                    self.output,
                    " Object.defineProperty(this, \"__proto__\", {{value: a{index}, writable: true, enumerable: true, configurable: true}});"
                )
                .unwrap();
                continue;
            }
            self.output.push_str(" this");
            self.member(member);
            write!(self.output, " = a{index};").unwrap();
        }
    }

    /// The positional factory `constructor` of the type `global`.
    fn type_factory(
        &mut self,
        record: bool,
        global: GlobalId,
        constructor: GlobalId,
        fields: &[String],
        declare: bool,
    ) {
        self.declared_product(constructor, declare);
        if record {
            // A record's factory passes its fields by position.
            self.output.push_str(" = (");
            self.positional_params(fields.len());
            self.output.push_str(") => new ");
            self.global(global);
            self.output.push('(');
            self.positional_params(fields.len());
            if !fields.is_empty() {
                self.output.push_str(", ");
            }
            self.output.push_str("null, null, null); ");
        } else {
            // A saved factory constructs the type's current definition, which
            // may have more fields.
            self.output.push_str(" = (...args) => new ");
            self.global(global);
            self.output.push_str("(...args); ");
        }
    }

    /// The static `getBasis` of the type `global`, where the program has it:
    /// at `Advanced` only a program that names `getBasis` has it
    /// (`crate::rta`), as Closure removes unread properties.
    fn type_basis(&mut self, global: GlobalId, fields: &[String]) {
        if self.type_basis {
            self.product(global);
            self.output.push_str(".getBasis = () => ");
            self.rt(RuntimeName::core("vector"));
            self.output.push('(');
            for (index, field) in fields.iter().enumerate() {
                if index > 0 {
                    self.output.push_str(", ");
                }
                self.rt(RuntimeName::export("symbol"));
                self.output.push_str("(null, ");
                self.string_units(&field.encode_utf16().collect::<Vec<_>>());
                self.output.push(')');
            }
            self.output.push_str("); ");
        }
    }

    /// `map->R`, the map factory `map_constructor` of the record `global`.
    fn map_factory(&mut self, global: GlobalId, map_constructor: GlobalId, declare: bool) {
        self.declared_product(map_constructor, declare);
        self.output.push_str(" = value => ");
        self.rt(RuntimeName::export("recordFromMap"));
        self.output.push('(');
        self.global(global);
        self.output.push_str(", value); ");
    }

    /// At `Advanced`, the statements that define the `deftype` or `defrecord`
    /// type `id` (light-cljs-264), without a function around them: its
    /// constructor is a function of its own, which assigns the fields and a
    /// record's three slots, and `defineType` decorates it, so that V8 keeps
    /// each type's construction monomorphic and the type costs little more
    /// than its own text:
    ///
    /// ```text
    /// g2 = rt$defineType(function Type(a0, a1, a2, a3, a4) { this["w"] = a0;
    ///   ...; }, "cljs.user/Rect w h", [[g1, 1, function() {...}]], 1);
    ///   g3 = (a0, a1) => new g2(a0, a1, null, null, null);
    /// ```
    ///
    /// The constructor brands nothing: `defineType` gives the prototype its
    /// keyed kind, which tells the instances (light-cljs-1037; before, a
    /// `TypeBrand` or a class's own private field did where a slice read
    /// brands).
    ///
    /// A record's `currentConstructor` is there only where the program may
    /// define the type again ([`Emitter::sole_type`]).
    fn defined_type(&mut self, id: ExprId) {
        let program = self.program;
        let ExprKind::DefType {
            record,
            global,
            layout,
            methods,
        } = &program.exprs[id.0].kind
        else {
            unreachable!("a program type with a constructor")
        };
        let crate::analyzer::TypeLayout {
            constructor: Some(constructor),
            map_constructor,
            fields,
            ..
        } = layout.as_ref()
        else {
            unreachable!("a program type with a constructor")
        };
        let (record, global) = (*record, *global);
        // Only this definition's own statements declare: a type defined in
        // one of its methods is a value there.
        let declare = std::mem::take(&mut self.declaring_type);
        self.declared_product(global, declare);
        self.output.push_str(" = ");
        self.rt(RuntimeName::direct("defineType", None));
        if record {
            self.record_runtime();
        }
        let members = Self::type_members(fields, record);
        // The function's name is the type's `name`, as at lower levels.
        self.output.push_str("(function Type(");
        self.positional_params(members.len());
        self.output.push_str(") {");
        self.field_assignments(&members);
        self.output.push_str(" }, ");
        // "ns/T field ...", the type's name and field names.
        let binding = &program.globals[global.0];
        let name = format!("{}/{}", binding.namespace, binding.name);
        if std::iter::once(&name)
            .chain(fields)
            .any(|name| name.contains(' '))
        {
            self.output.push('[');
            self.type_name(global);
            for field in fields {
                self.output.push_str(", ");
                self.string_units(&field.encode_utf16().collect::<Vec<_>>());
            }
            self.output.push(']');
        } else {
            let names = std::iter::once(name.as_str())
                .chain(fields.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(" ");
            self.string_units(&names.encode_utf16().collect::<Vec<_>>());
        }
        self.output.push_str(", ");
        self.object_methods(methods, Some(id), EntrySlots::InPlaceOfKey);
        if record {
            self.output.push_str(", 1");
            // A program that names a protocol member or mask keeps a record's
            // markers ([`crate::inference::ProgramFacts::protocol_members_named`]).
            let markers = self
                .inference
                .is_none_or(|inference| inference.facts().protocol_members_named());
            let sole = self.sole_type(global);
            if !sole {
                self.output.push_str(", () => ");
                self.global(global);
            } else if markers {
                self.output.push_str(", null");
            }
            if self.chunks.is_none() {
                if markers {
                    self.output.push_str(", ");
                    let start = self.output.len();
                    self.output.push_str("null");
                    self.record_kit_sites.push(RecordKitSite {
                        range: start..self.output.len(),
                        expr: id,
                        prefix: "",
                        sole,
                    });
                    self.output.push_str(", true");
                } else {
                    let at = self.output.len();
                    self.record_kit_sites.push(RecordKitSite {
                        range: at..at,
                        expr: id,
                        prefix: if sole { ", null, " } else { ", " },
                        sole,
                    });
                }
            } else if markers {
                self.output.push_str(", null, true");
            }
        }
        self.output.push_str("); ");
        // `crate::rta` keeps the factory only where the program reads it.
        if self.retained.is_none_or(|retained| retained[constructor.0]) {
            self.type_factory(record, global, *constructor, fields, declare);
        }
        self.type_basis(global, fields);
        if let Some(map_constructor) = map_constructor {
            self.map_factory(global, *map_constructor, declare);
        }
    }

    /// At `Advanced`, splice each record type's own `-equiv` and `-hash` into
    /// its `defineType(...)` call sites in one linear forward pass, shifting
    /// `raw_segments` and `marks` in one linear pass (light-cljs-267,
    /// light-cljs-1095). The runtime's `recordMethods.equiv` and
    /// `recordMethods.hash` walk `Type.fieldNames` and read each field by its
    /// name, a keyed load that V8 leaves megamorphic whatever the type, and
    /// the shared hash builds a map entry per field. These read each field as
    /// the constructor writes it, and the hash adds the fields' keyword hashes
    /// and the type name's string hash as constants ([`crate::value_hash`];
    /// the hash is written only where core protocols are intact, so that no
    /// extension replaces a keyword's hash), so that they compute what the
    /// shared ones do, reading in the same order, with the same `__hash`
    /// cache:
    ///
    /// ```text
    /// [["IEquiv/-equiv", 2, function(a0, a1)
    ///   { return a1 != null && this.constructor === a1.constructor
    ///   && rt$equalPair(this["w"], a1["w"]) && ... && rt$equalPair(
    ///   this["__extmap"], a1["__extmap"]); }], ["IHash/-hash", 1,
    ///   function() { const h = this["__hash"]; if (h != null) return h;
    ///   const v0 = this["w"], ..., e = this["__extmap"], x = e == null ?
    ///   null : rt$toArray(e); let r = (k0 ^ rt$hash(v0)) + ... | 0; if (x
    ///   != null) r = rt$recordEntriesHash(x, r); return this["__hash"] =
    ///   r ^ k; }]]
    /// ```
    ///
    /// The kit is `defineType`'s last argument, whose entries follow the
    /// shared methods and replace them, as those replace a program's own:
    /// one definition of the type's slots, where a call of
    /// `installMethods` after `defineType` defined them twice
    /// (light-cljs-1069).
    fn splice_record_kits(&mut self, record_kits: RecordKits) {
        let kits = self.record_kit_parts(record_kits);
        if !kits.any() {
            return;
        }
        let mut field_keywords: HashMap<&'a str, usize> = HashMap::new();
        if kits.lookup || kits.assoc {
            let constants = self
                .constants
                .as_mut()
                .expect("constant table for record kits");
            for site in self
                .record_kit_sites
                .iter()
                .chain(&self.constant_record_kit_sites)
            {
                let ExprKind::DefType { layout, .. } = &self.program.exprs[site.expr.0].kind else {
                    unreachable!("a record definition")
                };
                for field in &layout.fields {
                    if field_keywords.contains_key(field.as_str()) {
                        continue;
                    }
                    let units: Vec<u16> = field.encode_utf16().collect();
                    let key = ConstantKey::Keyword {
                        namespace: None,
                        name: Cow::Owned(units),
                    };
                    let cid = if let Some(&number) = constants.numbers.get(&key) {
                        number
                    } else {
                        let number = constants.lazy.len();
                        let kw = record_direct_runtime_read(
                            &mut self.runtime,
                            "keyword",
                            Some(site.expr),
                        );
                        write!(constants.declarations, "  const k{number} = {kw}(null, ").unwrap();
                        write_string(&mut constants.declarations, field.encode_utf16(), true);
                        constants.declarations.push_str(");\n");
                        constants.lazy.push(false);
                        constants.numbers.insert(key, number);
                        number
                    };
                    field_keywords.insert(field.as_str(), cid);
                }
            }
        }
        if !self.record_kit_sites.is_empty() {
            let sites = std::mem::take(&mut self.record_kit_sites);
            splice_record_kits_into(
                self.program,
                &mut self.output,
                &mut self.raw_segments,
                self.marks.as_mut().map(|marks| marks.list.as_mut_slice()),
                sites,
                kits,
                &field_keywords,
                &mut self.runtime,
            );
        }
        if !self.constant_record_kit_sites.is_empty() {
            let sites = std::mem::take(&mut self.constant_record_kit_sites);
            let declarations = &mut self
                .constants
                .as_mut()
                .expect("constant table for hoisted record")
                .declarations;
            splice_record_kits_into(
                self.program,
                declarations,
                &mut [],
                (!self.constant_marks.is_empty()).then_some(self.constant_marks.as_mut_slice()),
                sites,
                kits,
                &field_keywords,
                &mut self.runtime,
            );
        }
    }

    /// Which of a record's own `-equiv`, `-hash`, `-lookup` and `-assoc`
    /// [`Emitter::splice_record_kits`] writes: the hash only where no program
    /// extension can replace `IHash` of a keyword, whose hashes it holds as
    /// constants, as for the constant pool's.
    fn record_kit_parts(&self, record_kits: RecordKits) -> RecordKits {
        record_kit_parts(record_kits, self.inference)
    }

    /// The value of the type definition `id` that [`Emitter::defined_type`]
    /// writes: the type.
    fn defined_type_value(&mut self, id: ExprId) {
        let ExprKind::DefType { global, .. } = self.program.exprs[id.0].kind else {
            unreachable!("a type definition")
        };
        self.product(global);
    }

    /// At `Advanced`, whether the type `global` is defined once: only a
    /// top-level form defines it, which runs once, and nothing assigns it
    /// (`crate::inference::Definition::Type`), so that the type is always the
    /// current definition of itself. A `defrecord` in a function defines a
    /// new type at each call.
    fn sole_type(&self, global: GlobalId) -> bool {
        !self.demand_roots
            && !self.application_roots
            && self.inference.is_some_and(|inference| {
                let facts = inference.facts();
                matches!(
                    facts.definition(global),
                    crate::inference::Definition::Type { definition, .. }
                        if facts.top_position(definition).is_some()
                )
            })
    }

    /// Whether emission writes the type definition `id` with a constructor of
    /// its own ([`Emitter::defined_type`]): at `Advanced`, a `deftype` or
    /// `defrecord` with a positional factory, unless a field takes the name
    /// of a mask, which `makeType`'s constructor assigns after the fields.
    fn defines_constructor(&self, id: ExprId) -> bool {
        let ExprKind::DefType { layout, .. } = &self.program.exprs[id.0].kind else {
            return false;
        };
        layout.constructor.is_some()
            && self.replaced_core.is_some()
            && !layout.fields.iter().any(|field| {
                crate::analyzer::munge_js_member(field)
                    .strip_prefix("cljs$lang$protocol_mask$partition")
                    .is_some_and(|rest| rest == "0$" || rest == "1$")
            })
    }

    /// At `Advanced`, the dispatcher of the program protocol method `key` that
    /// a method entry of the type definition `owner` may name instead of the
    /// key, as `installMethods` finds the key of a dispatcher in
    /// `protocolKeys` (light-cljs-264): only its `defprotocol` defines it,
    /// nothing assigns it, that form still defines it (`crate::rta` removes
    /// unread dispatchers), and it is a top-level form before `owner`, which
    /// is one too, so the dispatcher exists when the type is defined.
    fn defined_dispatcher(&mut self, key: &str, owner: ExprId) -> Option<GlobalId> {
        use crate::inference::Definition;
        let program = self.program;
        let facts = self.inference?.facts();
        if self.demand_roots || self.application_roots {
            return None;
        }
        let owner = facts.top_position(owner)?;
        let dispatchers: &HashMap<&'a str, GlobalId> = match &mut self.dispatchers {
            Dispatchers::Shared(map) => map,
            Dispatchers::Owned(map) => map,
            Dispatchers::Pending => {
                let map = program
                    .protocols
                    .values()
                    .flatten()
                    .map(|method| (method.key.as_str(), method.global))
                    .collect();
                self.dispatchers = Dispatchers::Owned(map);
                let Dispatchers::Owned(map) = &self.dispatchers else {
                    unreachable!()
                };
                map
            }
        };
        let global = *dispatchers.get(key)?;
        let Definition::Protocol(protocol) = facts.definition(global) else {
            return None;
        };
        let ExprKind::DefProtocol { methods, .. } = &program.exprs[protocol.0].kind else {
            return None;
        };
        (methods.iter().any(|method| method.global == global)
            && facts.top_position(protocol).is_some_and(|at| at < owner)
            && !program.globals[global.0].name.contains('.'))
        .then_some(global)
    }

    /// The function of a method entry; at `Advanced` one of a single fixed
    /// method has no parentheses, as an array item needs none.
    fn entry_function(&mut self, method: &FnMethod, ifn_call: bool) {
        if method.rest.is_none() {
            self.method_function(None, method, ifn_call, self.replaced_core.is_none());
        } else {
            self.function_with_ifn_captures(None, std::slice::from_ref(method), false, ifn_call);
        }
    }

    /// Whether emission names a program protocol's slots where the runtime
    /// needs them ([`Emitter::object_methods`], `protocolMethod`'s `names`),
    /// so that the output writer's table of slot codes for `protocolSlot`
    /// leaves them out (docs/value-layout.md, section 1, "Short names at
    /// `:advanced`"): at `Advanced`.
    fn names_program_slots(&self) -> bool {
        self.replaced_core.is_some() && !self.native_forms
    }

    /// Whether the protocol method whose dispatcher is `dispatcher`
    /// ([`Emitter::defined_dispatcher`]) declares `arity`, so that its
    /// `protocolMethod` names the slot ([`Emitter::names_program_slots`]).
    fn declared_arity(&self, dispatcher: GlobalId, arity: usize) -> bool {
        let Some(crate::inference::Definition::Protocol(protocol)) = self
            .inference
            .map(|inference| inference.facts().definition(dispatcher))
        else {
            return false;
        };
        let ExprKind::DefProtocol { methods, .. } = &self.program.exprs[protocol.0].kind else {
            return false;
        };
        methods.iter().any(|method| {
            method.global == dispatcher
                && method.arities.contains(&arity)
                && !method.arities.contains(&0)
        })
    }

    /// `[["ns/P/m", 1, function(l5) {...}], ...]`, the method entries of a
    /// type, `reify` or extension. Those of the type definition `owner` name
    /// a protocol method by its dispatcher where they can
    /// ([`Emitter::defined_dispatcher`]), whose `protocolMethod` names its
    /// slots. At `Advanced` ([`Emitter::names_program_slots`]) another
    /// entry of a program protocol's method names its slot as `slots`
    /// says, which `installMethods` takes: in place of the key,
    /// `["ns$P$m$arity$1$LKEY", 1, function(l5) {...}]`, or as its fourth
    /// item, `["ns/P/m", 1, function(l5) {...}, "ns$P$m$arity$1$LKEY"]`.
    fn object_methods(
        &mut self,
        methods: &[(MethodDispatch, FnMethod)],
        owner: Option<ExprId>,
        slots: EntrySlots,
    ) {
        self.output.push('[');
        for (index, (dispatch, method)) in methods.iter().enumerate() {
            if index > 0 {
                self.output.push_str(", ");
            }
            self.output.push('[');
            let arity = method.params.len() + if method.rest.is_some() { 2 } else { 0 };
            let mut slot = None;
            let ifn = match dispatch {
                MethodDispatch::Protocol(key) => {
                    let names =
                        slots != EntrySlots::None && self.names_program_slots() && arity > 0;
                    match owner
                        .and_then(|owner| self.defined_dispatcher(key, owner))
                        .filter(|&dispatcher| !names || self.declared_arity(dispatcher, arity))
                    {
                        Some(dispatcher) => self.global(dispatcher),
                        None if names && slots == EntrySlots::InPlaceOfKey => {
                            let slot = crate::rta::protocol_slot(key, arity);
                            write_string(&mut self.output, slot.encode_utf16(), false);
                        }
                        None => {
                            self.string_units(&key.encode_utf16().collect::<Vec<_>>());
                            if names {
                                slot = Some(crate::rta::protocol_slot(key, arity));
                            }
                        }
                    }
                    false
                }
                MethodDispatch::Builtin(name) => {
                    // The runtime's branches for the values of a core protocol
                    // wait for its unit (`PROTOCOL_ROOTS`).
                    if name.starts_with("Object/")
                        || (name == "IFn/-invoke" && method.rest.is_some())
                    {
                        self.keep_runtime("complexMethods");
                    }
                    let protocol = name.split_once('/').map_or(name.as_str(), |(p, _)| p);
                    if let Some(root) = crate::runtime_slice::PROTOCOL_ROOTS
                        .iter()
                        .find(|root| **root == protocol)
                    {
                        self.keep_runtime(root);
                    }
                    if arity == 0
                        && self.names_program_slots()
                        && slots != EntrySlots::None
                        && name.contains('/')
                    {
                        if slots == EntrySlots::AfterFunction {
                            self.string_units(&name.encode_utf16().collect::<Vec<_>>());
                            self.output.push_str(", 0, null, ");
                        }
                        let marker = crate::rta::protocol_slot(name, 0);
                        write_string(&mut self.output, marker.encode_utf16(), false);
                        self.output.push(']');
                        continue;
                    }
                    self.string_units(&name.encode_utf16().collect::<Vec<_>>());
                    name == "IFn/-invoke"
                }
            };
            write!(self.output, ", {arity}, ").unwrap();
            // Callable adapters supply the receiver as the first argument;
            // their rest binding still needs the ordinary fn dispatcher.
            let direct = self.native_forms
                && !ifn
                && !matches!(dispatch, MethodDispatch::Builtin(name) if name.starts_with("Object/"))
                && method.rest.is_none()
                && !method.params.is_empty()
                && self.scope_flags(method.body) & SCOPE_READ == 0;
            let enclosing_target = self.native_protocol_target;
            if direct {
                self.native_protocol_target = Some(method.target);
            }
            self.entry_function(method, ifn);
            self.native_protocol_target = enclosing_target;
            if let Some(slot) = slot {
                self.output.push_str(", ");
                write_string(&mut self.output, slot.encode_utf16(), false);
            }
            if ifn {
                self.output.push_str(", ");
                self.entry_function(method, false);
            }
            if method.rest.is_some() {
                if ifn {
                    write!(self.output, ", {}", method.params.len()).unwrap();
                } else if matches!(dispatch, MethodDispatch::Builtin(name) if name.starts_with("Object/"))
                {
                    write!(self.output, ", null, {}", method.params.len()).unwrap();
                }
            }
            // The native runtime installs an `Object` method under the
            // member name interop reads (`(.foo-bar x)` reads `foo_bar`), as
            // the legacy `installMethods` munges it: the entry's sixth item.
            if let MethodDispatch::Builtin(name) = dispatch
                && let Some(member) = name.strip_prefix("Object/")
                && self.native_forms
            {
                if method.rest.is_none() {
                    self.output.push_str(", null, null");
                }
                self.output.push_str(", ");
                let member = crate::analyzer::munge_js_member(member);
                self.string_units(&member.encode_utf16().collect::<Vec<_>>());
            }
            if direct {
                self.output.push_str(", null, null, null, true");
            }
            self.output.push(']');
        }
        self.output.push(']');
    }

    fn note_core_method_write(&mut self, target: ExprId) {
        if !self.application_roots || self.core_method_write {
            return;
        }
        let is_core_method = |name: &str| {
            name.starts_with("cljs$core$")
                && name.contains("$arity$")
                && crate::analyzer::keyed_name(name)
        };
        self.core_method_write = match &self.program.exprs[target.0].kind {
            ExprKind::Property { property, .. } => is_core_method(property),
            ExprKind::JsGlobal(global) => self.program.js_globals[global.0]
                .path
                .iter()
                .any(|component| is_core_method(component)),
            _ => false,
        };
    }

    fn js_template(&mut self, segments: &[String], args: &[ExprId]) {
        self.has_raw_js = true;
        if self.application_roots && !self.core_method_write {
            for &arg in args {
                self.note_core_method_write(arg);
            }
            if segments.iter().any(|segment| {
                segment.contains("cljs$core$")
                    && segment.contains("$arity$")
                    && segment.contains(crate::rta::RUNTIME_KEY)
            }) {
                self.core_method_write = true;
            }
        }
        for (index, segment) in segments.iter().enumerate() {
            let start = self.output.len();
            self.output.push_str(segment);
            self.raw_segments.push(start..self.output.len());
            if let Some(&arg) = args.get(index) {
                self.value(arg);
            }
        }
    }

    fn value(&mut self, id: ExprId) {
        let previous_multimethod = self.native_multimethod_function;
        if self.native_forms && self.native_multimethod_arguments.contains(&id) {
            self.native_multimethod_function = true;
        }
        let site = self.site.replace(id);
        self.mark(Some(id));
        if self
            .native_arguments
            .front()
            .is_some_and(|&(arg, _, _)| arg == id)
        {
            let (_, temporary, slot) = self.native_arguments.pop_front().unwrap();
            write!(self.output, "temporary{temporary}_0[{slot}]").unwrap();
        } else if self.native_forms && self.deep_native_form(id) {
            let wrapper = self.iife_open(id, true);
            self.output.push('\n');
            self.indent += 1;
            let temporary = self.native_form_statements(id);
            self.indentation();
            self.return_open();
            write!(self.output, "temporary{temporary}_0[0]").unwrap();
            self.return_close();
            self.output.push_str(";\n");
            self.indent -= 1;
            self.indentation();
            self.iife_close(wrapper);
        } else {
            self.value_expr(id);
        }
        self.site = site;
        self.mark(site);
        self.native_multimethod_function = previous_multimethod;
    }

    /// The eagerly evaluated operands of native syntax-quote constructors.
    /// These calls bypass JavaScript property lookup already; extracting
    /// their operands preserves evaluation order, throws and lazy realization.
    /// Stop at other calls, branches and closures so they keep their scope
    /// and conditional evaluation. Legacy/application emission never uses this.
    fn native_form_arguments(&self, id: ExprId) -> Option<Cow<'a, [ExprId]>> {
        use crate::{CoreFnId as C, compiler_data::CompilerLiteralKind as K};
        if let ExprKind::ReaderLiteral {
            kind,
            items,
            quoted: true,
        } = &self.program.exprs[id.0].kind
        {
            match kind {
                K::JsArray => return Some(Cow::Borrowed(items)),
                K::JsObject => return Some(Cow::Owned(self.native_literal_object_items(items))),
                _ => {}
            }
        }
        let ExprKind::Call { callee, args } = &self.program.exprs[id.0].kind else {
            return None;
        };
        let ExprKind::CoreFn(core) = self.program.exprs[callee.0].kind else {
            return None;
        };
        if self.replaced(core.runtime_name()) {
            return (args.len() <= NATIVE_CONSTRUCTOR_LIMIT)
                .then_some(Cow::Borrowed(args.as_ref()));
        }
        match (core, args.len()) {
            (C::Seq | C::Sequence, 1) | (C::WithMeta | C::Cons, 2) => {
                Some(Cow::Borrowed(args.as_ref()))
            }
            (C::List | C::Vector | C::Concat, n) if n <= NATIVE_CONSTRUCTOR_LIMIT => {
                Some(Cow::Borrowed(args.as_ref()))
            }
            _ => None,
        }
    }

    /// A syntax quote expands each source level into several nested seq,
    /// concat and list calls. Keep the engine's weighted nesting limit of
    /// 256, rather than spending it on compiler-generated constructor trees.
    /// Three constructor levels leave room for the surrounding macro body.
    fn deep_native_form(&self, id: ExprId) -> bool {
        let mut pending = vec![(id, 0)];
        while let Some((id, depth)) = pending.pop() {
            if let Some(args) = self.native_form_arguments(id) {
                if depth == 2 {
                    return true;
                }
                pending.extend(args.iter().map(|&arg| (arg, depth + 1)));
            }
        }
        false
    }

    /// Evaluate a constructor tree as shallow statements in left-to-right
    /// postorder. One local holds an operand stack, reusing consumed slots
    /// and dropping their references after each constructor. Thus wide or
    /// deep trees do not spend a frontend local on every node. Neither
    /// effectful operands nor constructors are deduplicated. An explicit
    /// worklist adds no recursion to the emitter's Rust stack.
    fn native_form_statements(&mut self, id: ExprId) -> usize {
        let outer = std::mem::take(&mut self.native_arguments);
        let temporary = self.native_temporary;
        self.native_temporary += 1;
        self.indentation();
        writeln!(self.output, "const temporary{temporary}_0 = [];").unwrap();
        let mut pending = vec![(id, false, None)];
        let mut values = 0;
        while let Some((id, ready, prepared)) = pending.pop() {
            let operands = self.native_form_arguments(id);
            let args = operands.as_deref();
            if !ready && let Some(args) = args {
                // A replaced constructor remains an ordinary callable. Save
                // its callee and `.call` before any operand effects, then use
                // the same shallow traversal as intrinsic constructors.
                let prepared = match self.program.exprs[id.0].kind {
                    ExprKind::Call { callee, .. } if matches!(self.program.exprs[callee.0].kind, ExprKind::CoreFn(core) if self.replaced(core.runtime_name())) =>
                    {
                        let slot = values;
                        values += 1;
                        self.indentation();
                        write!(self.output, "temporary{temporary}_0[{slot}] = ").unwrap();
                        self.native_prepare_invoke();
                        self.output.push('(');
                        self.value(callee);
                        self.output.push_str(");\n");
                        Some(slot)
                    }
                    _ => None,
                };
                pending.push((id, true, prepared));
                pending.extend(args.iter().rev().map(|&arg| (arg, false, None)));
                continue;
            }
            let first = values - args.map_or(0, |args| args.len());
            let destination = prepared.unwrap_or(first);
            if let Some(args) = args {
                self.native_arguments = args
                    .iter()
                    .enumerate()
                    .map(|(index, &arg)| (arg, temporary, first + index))
                    .collect();
            }
            self.indentation();
            write!(self.output, "temporary{temporary}_0[{destination}] = ").unwrap();
            // The constructor's arguments read the operand slots above. A leaf
            // emits normally, including any independent quote in its body.
            if let Some(slot) = prepared {
                write!(self.output, "temporary{temporary}_0[{slot}](").unwrap();
                self.arguments(args.unwrap());
                self.output.push(')');
            } else if args.is_some() {
                let site = self.site.replace(id);
                self.mark(Some(id));
                self.value_expr(id);
                self.site = site;
            } else {
                self.value(id);
            }
            debug_assert!(self.native_arguments.is_empty());
            self.output.push_str(";\n");
            if args.is_some_and(|args| args.len() > 1 || prepared.is_some() && !args.is_empty()) {
                self.indentation();
                writeln!(
                    self.output,
                    "temporary{temporary}_0.length = {};",
                    destination + 1
                )
                .unwrap();
            }
            values = destination + 1;
        }
        self.native_arguments = outer;
        debug_assert_eq!(values, 1);
        temporary
    }

    /// Keep the callable adapter out of deeply scoped constructor leaves.
    /// It runs before the arguments, as before, but its function body is
    /// parsed once at the unit's top level rather than at each call site.
    fn native_prepare_invoke(&mut self) {
        debug_assert!(self.native_forms);
        let temporary = *self.native_invoke_temporary.get_or_insert_with(|| {
            let temporary = self.native_temporary;
            self.native_temporary += 1;
            temporary
        });
        write!(self.output, "temporary{temporary}_0").unwrap();
    }

    /// Fixed calls keep the callee, its `.call` read and operands in the
    /// enclosing frame. This preserves the adapter's evaluation order across
    /// suspension without allocating a closure, a rest array and a spread
    /// array on every call. Wider calls retain the bounded generic adapter.
    /// The RegExp constructor makes shareable regexes (light-cljs-563).
    fn native_fixed_invoke(&mut self, callee: ExprId, args: &[ExprId]) -> bool {
        if !(1..=2).contains(&args.len()) {
            return false;
        }
        let Some(operands) = self.operands.as_mut() else {
            return false;
        };
        let base = operands.live;
        operands.live += 3 + args.len();
        operands.declared = operands.declared.max(operands.live);
        write!(self.output, "(operand{base} = ").unwrap();
        self.value(callee);
        write!(
            self.output,
            ", operand{} = __rt.cljCallable(operand{base}), operand{} = operand{} ? null : __rt.formValue(operand{base}) === globalThis.__lightNativeRuntime.intrinsicRegExp ? globalThis.__lightNativeRuntime.nativeRegExpMember : __rt.cljCallMember(operand{base}, ",
            base + 1,
            base + 2,
            base + 1,
        )
        .unwrap();
        let member = *self.native_call_member_temporary.get_or_insert_with(|| {
            let temporary = self.native_temporary;
            self.native_temporary += 1;
            temporary
        });
        write!(self.output, "temporary{member}_0), ").unwrap();
        for (index, &arg) in args.iter().enumerate() {
            write!(self.output, "operand{} = ", base + 3 + index).unwrap();
            self.value(arg);
            self.output.push_str(", ");
        }
        write!(
            self.output,
            "operand{} ? __rt.cljInvoke(operand{base}, operand{}, ",
            base + 1,
            base + 3,
        )
        .unwrap();
        if args.len() == 2 {
            write!(self.output, "operand{}", base + 4).unwrap();
        } else {
            self.output.push_str("null");
        }
        write!(
            self.output,
            ", {}) : __rt.call(__rt.formValue(operand{base}), operand{}, null",
            args.len(),
            base + 2,
        )
        .unwrap();
        for index in 0..args.len() {
            write!(self.output, ", operand{}", base + 3 + index).unwrap();
        }
        self.output.push_str("))");
        self.operands.as_mut().unwrap().live = base;
        true
    }

    fn value_expr(&mut self, id: ExprId) {
        self.note_runtime_expr(&self.program.exprs[id.0].kind);
        if let Some((head, operand)) = self.substitute
            && head == id
        {
            self.substituted = true;
            write!(self.output, "operand{operand}").unwrap();
            return;
        }
        if let Some(parts) = self.short_circuit(id, true) {
            self.short_circuit_value(parts);
            return;
        }
        // Every nesting level of a value pays this function's frame. Kinds
        // that need more than a call have a function of their own, so that
        // the frame holds only the dispatch: a 128-level constructor tree
        // fits a test thread's 2 MiB stack unoptimized (light-cljs-1027).
        match &self.program.exprs[id.0].kind {
            ExprKind::Nil => self.output.push_str("null"),
            ExprKind::Loadable { .. } => self.loadable_value(id),
            ExprKind::LoadableType => self.rt(RuntimeName::export("Loadable")),
            ExprKind::Construct { .. } => self.construct_value(id),
            ExprKind::Assert { .. } => self.assert_value(id),
            ExprKind::Reify { .. } => self.reify_value(id),
            ExprKind::DefType { .. } => self.def_type_value(id),
            ExprKind::JsArguments => self.output.push_str("arguments"),
            ExprKind::JsTemplate { .. }
            | ExprKind::JsIndex { .. }
            | ExprKind::JsDelete { .. }
            | ExprKind::QualifiedMethod { .. }
            | ExprKind::CopyArguments(_) => self.js_form_value(id),
            ExprKind::DefProtocol { .. }
            | ExprKind::ProtocolPredicate { .. }
            | ExprKind::ExtendType { .. } => self.protocol_form_value(id),
            ExprKind::Bool(value) => self.output.push_str(if *value { "true" } else { "false" }),
            ExprKind::Number(value) => self.number(*value),
            ExprKind::String(id) => self.string(*id),
            // At `Advanced`, constant literals read the pool.
            ExprKind::Vector(_)
            | ExprKind::List(_)
            | ExprKind::Map(_)
            | ExprKind::Set(_)
            | ExprKind::LiteralMap(_)
            | ExprKind::LiteralSet(_)
            | ExprKind::WithMeta { .. }
            | ExprKind::ReaderLiteral { .. }
                if self.pooled(id) => {}
            ExprKind::ReaderLiteral { .. } => self.reader_literal_value(id),
            ExprKind::DefinitionTest { .. }
            | ExprKind::NamespaceView { .. }
            | ExprKind::WithMeta { .. } => self.wrapper_value(id),
            ExprKind::Var { .. } => self.var_value(id),
            ExprKind::Keyword(literal) => self.named_literal(*literal, false),
            ExprKind::Symbol(literal) => self.named_literal(*literal, true),
            ExprKind::Vector(_)
            | ExprKind::List(_)
            | ExprKind::Map(_)
            | ExprKind::Set(_)
            | ExprKind::LiteralMap(_)
            | ExprKind::LiteralSet(_) => self.collection_value(id),
            ExprKind::CoreFn(core) => {
                let used = if self.extended_class == Some(id) {
                    NameUse::Extend
                } else if self.application_roots && self.cell_callee == Some(id) {
                    NameUse::Call
                } else {
                    NameUse::Value
                };
                self.keep_edit_batches(*core, None);
                self.write_runtime_read(RuntimeName::core(core.runtime_name()), used);
            }
            ExprKind::Local(local) => self.local_value(*local),
            ExprKind::Global(global) => self.global(*global),
            ExprKind::JsGlobal(_) => self.js_global_value(id),
            ExprKind::BooleanHint(value) => self.value(*value),
            ExprKind::Exists(_) | ExprKind::BindingExists(_) => self.exists_value(id),
            ExprKind::SetGlobal { .. } => self.set_global_value(id),
            ExprKind::Def { .. } => self.def_value(id),
            ExprKind::InstanceOf { .. } => self.instance_of_value(id),
            ExprKind::Property { .. } | ExprKind::MethodCall { .. } => self.member_value(id),
            ExprKind::If { test, yes, no } => {
                let guard = self.implements_with_meta_local(*test);
                self.output.push('(');
                self.condition(*test);
                self.output.push_str(" ? ");
                if let Some((local, false)) = guard {
                    self.non_fn_locals.push(local);
                }
                self.value(*yes);
                if matches!(guard, Some((_, false))) {
                    self.non_fn_locals.pop();
                }
                self.output.push_str(" : ");
                if let Some((local, true)) = guard {
                    self.non_fn_locals.push(local);
                }
                self.value(*no);
                if matches!(guard, Some((_, true))) {
                    self.non_fn_locals.pop();
                }
                self.output.push(')');
            }
            ExprKind::ThisAs { .. } => {
                // CLJS value-context this-as has an ordinary function scope;
                // its implicit receiver is the global object, not lexical this.
                let wrapper = self.iife_open(id, false);
                self.output.push('\n');
                self.indent += 1;
                self.emit(id, ExprContext::Return);
                self.indent -= 1;
                self.indentation();
                self.iife_close(wrapper);
            }
            ExprKind::Try {
                body,
                catches,
                finally,
            } if catches.is_empty() && finally.is_none() => {
                // A clause-free try is its do body. In particular a single
                // value must not introduce a new JavaScript arguments scope.
                if let ExprKind::Do(forms) = &self.program.exprs[body.0].kind
                    && forms.len() <= 1
                {
                    if let Some(&form) = forms.first() {
                        self.value(form);
                    } else {
                        self.output.push_str("null");
                    }
                } else {
                    self.value(*body);
                }
            }
            // At `Advanced` and in compile-time units, a `do` in value
            // position is a comma expression, where that keeps the function
            // scope its forms see.
            ExprKind::Do(items)
                if (self.shapes.is_some() || self.compile_time_opt())
                    && self.sequence_keeps_scope(id) =>
            {
                self.sequence(items);
            }
            ExprKind::Let { bindings, body } | ExprKind::LetFn { bindings, body }
                if self.hoists(id) =>
            {
                self.hoisted_let(id, bindings, *body);
            }
            ExprKind::Case {
                strict,
                keyword_tests,
                test,
                branches,
                default: Some(default),
            } if (self.shapes.is_some()
                || (self.compile_time_opt() && (*strict || *keyword_tests)))
                && self.operands.is_some()
                && self.scope_flags(id) & SCOPE_READ == 0 =>
            {
                self.case_value(*strict, *keyword_tests, *test, branches, *default);
            }
            ExprKind::WithOutStr(_)
            | ExprKind::Binding { .. }
            | ExprKind::Do(_)
            | ExprKind::Let { .. }
            | ExprKind::LetFn { .. }
            | ExprKind::Loop { .. }
            | ExprKind::Try { .. }
            | ExprKind::Throw(_)
            | ExprKind::Case { .. } => {
                let wrapper = self.iife_open(id, false);
                self.output.push('\n');
                self.indent += 1;
                self.emit(id, ExprContext::Return);
                self.indent -= 1;
                self.indentation();
                self.iife_close(wrapper);
            }
            ExprKind::Await(value) => {
                self.output.push_str("(await ");
                self.value(*value);
                self.output.push(')');
            }
            ExprKind::Fn { name, methods } => {
                let macro_function = self.program.macro_functions.contains(&id);
                if macro_function {
                    self.rt(RuntimeName::core("macroReaderFunction"));
                    self.output.push('(');
                }
                self.function(*name, methods, macro_function);
                if macro_function {
                    self.output.push(')');
                }
            }
            ExprKind::Recur { .. } => unreachable!("analysis forbids recur in value position"),
            ExprKind::Call { .. } => self.call_value(id),
        }
    }

    /// [`Self::value_expr`] of a lazily loaded target: a chunk's importer,
    /// or a resident getter.
    fn loadable_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            // A target in a chunk that may not have evaluated yet: an
            // importer of that chunk, which startup's `lazy$` gives a `load`
            // that calls it (`chunked`).
            ExprKind::Loadable { target, class }
                if self
                    .chunks
                    .as_ref()
                    .is_some_and(|chunks| chunks.importer(self.program, *target).is_some()) =>
            {
                self.lazy_loadable(*target, *class);
            }
            // A resident target: no importer, and a getter of the target's
            // current value, or of nil for a namespace.
            ExprKind::Loadable { target, class } => {
                self.output.push_str("new ");
                self.value(*class);
                self.output.push_str("(null, () => ");
                match self.program.lazy_targets[target.0].global {
                    Some(global) => self.global(global),
                    None => self.output.push_str("null"),
                }
                self.output.push(')');
            }
            _ => unreachable!("loadable_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a construction: `new`, or in a native
    /// compile-time unit a struct, regex or lazy seq.
    fn construct_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            // `(lazy-seq …)` in a native compile-time unit: the engine's
            // once-realized lazy sequence of the thunk (light-cljs-479), when
            // the other constructor operands are the literal `nil`s the
            // analyzer gives `lazy-seq`; any other construction is the
            // runtime object's `LazySeq`.
            ExprKind::Construct { callee, args }
                if self.native_forms
                    && matches!(
                        self.program.exprs[callee.0].kind,
                        ExprKind::CoreFn(crate::CoreFnId::LazySeq)
                    )
                    && args.len() == 4
                    && [0, 2, 3]
                        .iter()
                        .all(|&i| matches!(self.program.exprs[args[i].0].kind, ExprKind::Nil)) =>
            {
                self.output.push_str("__rt.lazySeq(");
                self.value(args[1]);
                self.output.push(')');
            }
            // In a native compile-time unit, a constructor that is a struct
            // type (an immutable `deftype` or `defrecord`, light-cljs-478)
            // makes the engine's native struct; `RegExp` (a local alias,
            // `(let [R js/RegExp] (R. …))`) a shareable regex value
            // (light-cljs-563); any other is `new`. The callee and then the
            // arguments are evaluated once, in order.
            ExprKind::Construct { callee, args }
                if self.native_forms
                    && !matches!(self.program.exprs[callee.0].kind, ExprKind::JsGlobal(_)) =>
            {
                self.output.push_str("((c");
                for index in 0..args.len() {
                    write!(self.output, ", a{index}").unwrap();
                }
                self.output
                    .push_str(") => __rt.formKind(c) === \"type\" ? __rt.structNew(c");
                for index in 0..args.len() {
                    write!(self.output, ", a{index}").unwrap();
                }
                self.output.push_str(") : ");
                self.rt(RuntimeName::export("nativeConstruct"));
                self.output.push_str("(c");
                for index in 0..args.len() {
                    write!(self.output, ", a{index}").unwrap();
                }
                self.output.push_str("))(");
                self.value(*callee);
                for (index, arg) in args.iter().enumerate() {
                    self.output.push_str(", ");
                    let previous = self.native_multimethod_function;
                    if index == 1
                        && matches!(
                            self.program.exprs[callee.0].kind,
                            ExprKind::CoreFn(crate::CoreFnId::MultiFn)
                        )
                    {
                        self.native_multimethod_function = true;
                    }
                    self.value(*arg);
                    self.native_multimethod_function = previous;
                }
                self.output.push(')');
            }
            // `(js/RegExp. …)` in a native compile-time unit makes a
            // shareable regex value, like `re-pattern` (light-cljs-563), so
            // atoms and published helpers can hold it.
            ExprKind::Construct { callee, args }
                if self.native_forms && self.is_regexp_global(*callee) =>
            {
                // The constructor is read before the operands.
                self.rt(RuntimeName::export("nativeRegExp"));
                self.output.push('(');
                self.value(*callee);
                self.output.push_str(")(");
                self.interop_arguments(args, None);
                self.output.push(')');
            }
            ExprKind::Construct { callee, args } => {
                self.output.push_str("new ");
                // Host resolution is an implementation call, not a source call.
                // Preserve upstream new/call precedence for actual expressions.
                let host = matches!(self.program.exprs[callee.0].kind, ExprKind::JsGlobal(_));
                if host {
                    self.output.push('(');
                }
                self.value(*callee);
                if host {
                    self.output.push(')');
                }
                self.output.push('(');
                for (index, arg) in args.iter().enumerate() {
                    if index > 0 {
                        self.output.push_str(", ");
                    }
                    if host {
                        self.interop_value(*arg);
                    } else {
                        self.value(*arg);
                    }
                }
                self.output.push(')');
            }
            _ => unreachable!("construct_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of an `assert` in value position.
    fn assert_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::Assert {
                test,
                message,
                form,
            } => {
                let wrapper = self.iife_open(id, true);
                if self.inference.is_some() {
                    self.output.push_str(" if (!(");
                    self.condition(*test);
                } else {
                    self.output.push_str(" if (!");
                    self.truth_open();
                    self.value(*test);
                }
                self.output
                    .push_str(")) throw new Error(\"Assert failed: \" + ");
                if let Some(message) = message {
                    self.rt(RuntimeName::export("displayStr"));
                    self.output.push('(');
                    self.value(*message);
                    self.output.push_str(") + \"\\n\" + ");
                }
                self.string(*form);
                self.output.push_str("); ");
                self.return_open();
                self.output.push_str("null");
                self.return_close();
                self.output.push_str("; ");
                self.iife_close(wrapper);
            }
            _ => unreachable!("assert_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a `reify` object.
    fn reify_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::Reify {
                metadata,
                captures,
                methods,
            } => {
                self.rt(RuntimeName::export("reify"));
                if let Some(sites) = &mut self.unit_reify_sites {
                    let next = sites.len();
                    let site = *sites.entry(id).or_insert(next);
                    write!(self.output, "(__lightUnitReify{site}, [").unwrap();
                } else {
                    write!(self.output, "({}, [", id.0).unwrap();
                }
                for (index, local) in captures.iter().enumerate() {
                    if index > 0 {
                        self.output.push_str(", ");
                    }
                    self.string_units(
                        &self.program.locals[local.0]
                            .name
                            .encode_utf16()
                            .collect::<Vec<_>>(),
                    );
                }
                self.output.push_str("], [");
                for (index, local) in captures.iter().enumerate() {
                    if index > 0 {
                        self.output.push_str(", ");
                    }
                    self.local_value(*local);
                }
                self.output.push_str("], () => ");
                let old_captures = self.reify_captures.len();
                let old_receivers = self.reify_receivers.len();
                // Each method closes over its own receiver. Nested functions
                // keep that receiver even after the method returns.
                self.output.push('[');
                for (index, method) in methods.iter().enumerate() {
                    if index > 0 {
                        self.output.push_str(", ...");
                    } else {
                        self.output.push_str("...");
                    }
                    self.reify_captures
                        .extend(captures.iter().map(|&local| (local, method.1.target)));
                    self.reify_receivers.push(method.1.target);
                    let enclosing_resets = self.captures.clone();
                    self.captures.retain(|(local, _)| !captures.contains(local));
                    self.object_methods(
                        std::slice::from_ref(method),
                        None,
                        EntrySlots::InPlaceOfKey,
                    );
                    self.captures = enclosing_resets;
                    self.reify_captures.truncate(old_captures);
                    self.reify_receivers.truncate(old_receivers);
                }
                self.output.push_str("], ");
                if let Some(metadata) = metadata {
                    self.value(*metadata);
                } else {
                    self.output.push_str("null");
                }
                self.output.push(')');
            }
            _ => unreachable!("reify_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a `deftype` or `defrecord` definition.
    fn def_type_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::DefType { .. } if self.defines_constructor(id) => {
                let wrapper = self.iife_open(id, true);
                self.output.push(' ');
                self.defined_type(id);
                self.return_open();
                self.defined_type_value(id);
                self.return_close();
                self.output.push_str("; ");
                self.iife_close(wrapper);
            }
            ExprKind::DefType {
                record,
                global,
                layout,
                methods,
            } if self.native_forms => self.native_def_type(id, *record, *global, layout, methods),
            ExprKind::DefType {
                record,
                global,
                layout,
                methods,
            } => {
                let crate::analyzer::TypeLayout {
                    constructor,
                    body,
                    masks,
                    map_constructor,
                    fields,
                    ..
                } = layout.as_ref();
                let wrapper = self.iife_open(id, true);
                self.output.push(' ');
                self.product(*global);
                self.output.push_str(" = ");
                self.rt(RuntimeName::export("makeType"));
                if *record && constructor.is_some() {
                    self.record_runtime();
                }
                self.output.push('(');
                self.type_field_names(fields);
                self.output.push_str(", ");
                self.object_methods(methods, None, EntrySlots::InPlaceOfKey);
                self.output.push_str(if *record {
                    if constructor.is_some() {
                        ", true"
                    } else {
                        ", \"raw\""
                    }
                } else {
                    ", false"
                });
                if let Some(masks) = masks {
                    self.output.push_str(", ");
                    self.rt(RuntimeName::export("typeMasks"));
                    self.output.push('(');
                    self.value(*masks);
                    self.output.push(')');
                } else {
                    self.output.push_str(", null");
                }
                self.output.push_str(", ");
                self.type_name(*global);
                let members = Self::type_members(fields, *record);
                if *record && constructor.is_some() {
                    self.output.push_str(", () => ");
                    self.global(*global);
                } else if !members.is_empty() {
                    self.output.push_str(", null");
                }
                if !members.is_empty() {
                    self.output.push_str(", function(");
                    self.positional_params(members.len());
                    self.output.push_str(") {");
                    self.field_assignments(&members);
                    self.output.push_str(" }");
                }
                self.output.push_str("); ");
                if let Some(constructor) = constructor {
                    // `crate::rta` keeps the factory only where the program
                    // reads it.
                    if self.retained.is_none_or(|retained| retained[constructor.0]) {
                        self.type_factory(*record, *global, *constructor, fields, false);
                    }
                    self.type_basis(*global, fields);
                    self.product(*global);
                    self.output.push_str(".cljs$lang$type = true; ");
                    if !*record {
                        self.product(*global);
                        self.output.push_str(".cljs$lang$ctorStr = ");
                        self.type_name(*global);
                        self.output.push_str("; ");
                    }
                }
                if let Some(map_constructor) = map_constructor {
                    self.map_factory(*global, *map_constructor, false);
                }
                self.return_open();
                if let Some(body) = body {
                    self.value(*body);
                } else {
                    self.product(*global);
                }
                self.return_close();
                self.output.push_str("; ");
                self.iife_close(wrapper);
            }
            _ => unreachable!("def_type_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of raw JavaScript, an index or delete, a qualified
    /// method value or an arguments copy.
    fn js_form_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::JsTemplate { segments, args } => {
                self.output.push('(');
                self.js_template(segments, args);
                self.output.push(')');
            }
            ExprKind::JsIndex { receiver, indices } => {
                self.output.push('(');
                self.interop_value(*receiver);
                self.output.push(')');
                for index in indices {
                    self.output.push('[');
                    self.interop_value(*index);
                    self.output.push(']');
                }
            }
            ExprKind::JsDelete { receiver, key } => {
                if self.application_roots
                    && !self.core_method_write
                    && let ExprKind::String(text) = self.program.exprs[key.0].kind
                {
                    let name = String::from_utf16_lossy(&self.program.strings[text.0]);
                    if name.contains("cljs$core$") && name.contains("$arity$") {
                        self.core_method_write = true;
                    }
                }
                self.output.push_str("(delete (");
                self.interop_value(*receiver);
                self.output.push_str(")[");
                self.interop_value(*key);
                self.output.push_str("])");
            }
            ExprKind::QualifiedMethod { class, method } => {
                // The class is read in a `function` of its own `this`.
                let outer_this = self.this_target.take();
                if let Some(method) = method {
                    self.output
                        .push_str("(function (x, ...args) { return Reflect.apply(");
                    self.without_operands(|emitter| emitter.value(*class));
                    self.output.push_str(".prototype");
                    self.member(method);
                    self.output.push_str(", x, args); })");
                } else {
                    self.output
                        .push_str("(function (...args) { return Reflect.construct(");
                    self.without_operands(|emitter| emitter.value(*class));
                    self.output.push_str(", args); })");
                }
                self.this_target = outer_this;
            }
            ExprKind::CopyArguments(dest) => {
                self.output.push_str("((dest) => { for (let i = 0; i < arguments.length; i++) dest.push(arguments[i]); return null; })(");
                self.value(*dest);
                self.output.push(')');
            }
            _ => unreachable!("js_form_value of another kind"),
        }
    }

    /// Whether the protocol definition `id`, a discarded statement of the
    /// program's own function, declares the globals it defines there,
    /// `var g3 = ..., g4 = ...;` ([`Emitter::protocol_form_value`]): at
    /// `Advanced` in a single file, where it defines any.
    fn declares_protocol(&self, id: ExprId) -> bool {
        let ExprKind::DefProtocol {
            global, methods, ..
        } = &self.program.exprs[id.0].kind
        else {
            return false;
        };
        self.declared_in_place.is_some()
            && self.shapes.is_some()
            && (!methods.is_empty() || self.retained.is_none_or(|retained| retained[global.0]))
    }

    /// [`Self::value_expr`] of a protocol definition, predicate or extension.
    fn protocol_form_value(&mut self, id: ExprId) {
        self.protocol_form(id, false);
    }

    /// Emit a marker test when the operand names its protocol declaration.
    fn stable_protocol_predicate(&mut self, protocol: ExprId, value: ExprId, key: &str) {
        let temporaries = self.operands.as_mut().map(|operands| {
            let first = operands.live;
            operands.live += 2;
            operands.declared = operands.declared.max(operands.live);
            first
        });
        let (protocol_local, receiver_local) = if let Some(first) = temporaries {
            let protocol_local = format!("operand{first}");
            let receiver_local = format!("operand{}", first + 1);
            write!(self.output, "({protocol_local} = ").unwrap();
            self.value(protocol);
            write!(self.output, ", {receiver_local} = ").unwrap();
            self.value(value);
            self.output.push_str(", ");
            (Cow::Owned(protocol_local), Cow::Owned(receiver_local))
        } else {
            self.output.push_str("((r0, r1) => ");
            (Cow::Borrowed("r0"), Cow::Borrowed("r1"))
        };
        // A read before the declaration still takes the fallback.
        write!(
            self.output,
            "{protocol_local} != null && {receiver_local} != null && {receiver_local}"
        )
        .unwrap();
        self.keyed_member(&crate::rta::protocol_slot(key, 0));
        self.output.push_str(" === ");
        self.rt(RuntimeName::direct("protocolSentinel", None));
        self.output.push_str(" || ");
        self.rt(RuntimeName::direct("protocolFallback", None));
        write!(self.output, "({protocol_local}, {receiver_local})").unwrap();
        if let Some(first) = temporaries {
            self.operands.as_mut().unwrap().live = first;
        } else {
            self.output.push_str(")(");
            self.arguments(&[protocol, value]);
        }
        self.output.push(')');
    }

    /// [`Emitter::protocol_form_value`], or with `declared` the statement
    /// of a protocol definition that declares the globals it defines
    /// ([`Emitter::declares_protocol`]).
    fn protocol_form(&mut self, id: ExprId, declared: bool) {
        match &self.program.exprs[id.0].kind {
            ExprKind::DefProtocol {
                global,
                methods,
                via_metadata,
            } => {
                // At `Advanced` the assignments are a comma expression
                // (light-cljs-420); they read no function scope.
                let comma = self.shapes.is_some();
                let separator = if comma { ", " } else { "; " };
                self.output.push_str(if declared {
                    "var "
                } else if comma {
                    "("
                } else {
                    "(() => { "
                });
                let declare = |emitter: &mut Self, global: GlobalId, first: bool| {
                    if declared {
                        if !first {
                            emitter.output.push_str(separator);
                        }
                        emitter
                            .declared_in_place
                            .as_mut()
                            .expect("declarations in place")
                            .insert(format!("g{}", global.0));
                    }
                };
                let mut first = true;
                // At `Advanced` the protocol value exists only when something
                // reads it (`crate::rta`), and so do the dispatchers, which
                // rapid type analysis leaves in `methods`.
                if self.retained.is_none_or(|retained| retained[global.0]) {
                    declare(self, *global, first);
                    first = false;
                    self.product(*global);
                    self.output.push_str(" = ");
                    self.rt(RuntimeName::export("protocol"));
                    self.output.push('(');
                    let binding = &self.program.globals[global.0];
                    self.string_units(
                        &format!("{}/{}", binding.namespace, binding.name)
                            .encode_utf16()
                            .collect::<Vec<_>>(),
                    );
                    if self.names_program_slots() {
                        let key = format!("{}/{}", binding.namespace, binding.name);
                        let marker = crate::rta::protocol_slot(&key, 0);
                        self.output.push_str(", ");
                        write_string(&mut self.output, marker.encode_utf16(), false);
                    }
                    self.output.push(')');
                    if !declared {
                        self.output.push_str(separator);
                    }
                }
                for method in methods {
                    declare(self, method.global, first);
                    first = false;
                    self.product(method.global);
                    self.output.push_str(" = ");
                    self.rt(RuntimeName::export("protocolMethod"));
                    // The dispatcher reads these from `typeHooks`.
                    if *via_metadata {
                        self.keep_runtime("metadataMethod");
                    }
                    if method.variadic.is_some() {
                        self.keep_runtime("fnRest");
                    }
                    self.output.push('(');
                    self.string_units(&method.key.encode_utf16().collect::<Vec<_>>());
                    self.output.push_str(", ");
                    let b = &self.program.globals[method.global.0];
                    self.string_units(
                        &format!("{}/{}", b.namespace, b.name)
                            .encode_utf16()
                            .collect::<Vec<_>>(),
                    );
                    write!(
                        self.output,
                        ", {:?}, {}, {}, ",
                        method.arities,
                        via_metadata,
                        method
                            .variadic
                            .map_or_else(|| "null".into(), |n| n.to_string())
                    )
                    .unwrap();
                    // The getter reads the method's Var where the program
                    // may assign it; else the method is its Var's value, and
                    // no getter is compiled on an extension's first read
                    // (light-cljs-1069).
                    let unassigned = self.unassigned_dispatcher(method.global);
                    if unassigned {
                        self.output.push_str("null");
                    } else {
                        self.output.push_str("() => ");
                        self.global(method.global);
                    }
                    // Dev/interactive units (`application_roots && !demand_roots`)
                    // have no compile-time declaration demand, so non-metadata,
                    // non-variadic protocol methods can take the same direct
                    // slot-calling fast path as release builds while keeping
                    // their live Var getter for hot reload and late `extend-type`.
                    let dev_fast = self.application_roots
                        && !self.demand_roots
                        && !*via_metadata
                        && method.variadic.is_none()
                        && !method.arities.is_empty()
                        && !method.arities.contains(&0);
                    let fast =
                        (self.inference.is_some() && !*via_metadata && method.variadic.is_none())
                            || dev_fast;
                    let named = self.names_program_slots()
                        && !method.arities.is_empty()
                        && !method.arities.contains(&0);
                    let direct = fast && named && unassigned;
                    if direct {
                        self.protocol_direct_path(method.global, &method.key, &method.arities);
                    } else if dev_fast {
                        self.protocol_named_fast_path(&method.key, &method.arities);
                    } else if fast {
                        self.protocol_fast_path(&method.arities);
                    }
                    // Its slots as the text names them, which the method
                    // entries naming the dispatcher reach too
                    // ([`Emitter::object_methods`]).
                    if named {
                        self.output.push_str(if fast { ", [" } else { ", null, [" });
                        for (index, arity) in method.arities.iter().enumerate() {
                            if index > 0 {
                                self.output.push_str(", ");
                            }
                            let slot = crate::rta::protocol_slot(&method.key, *arity);
                            write_string(&mut self.output, slot.encode_utf16(), false);
                        }
                        self.output.push(']');
                    }
                    if direct {
                        self.output.push_str(", true");
                    }
                    self.output.push(')');
                    if !declared {
                        self.output.push_str(separator);
                    }
                }
                self.output.push_str(if declared {
                    ";\n"
                } else if comma {
                    "undefined)"
                } else {
                    "return undefined; })()"
                });
            }
            ExprKind::ProtocolPredicate {
                protocol,
                value,
                key,
                direct,
            } => {
                let advanced = self.replaced_core.is_some();
                let stable_protocol = advanced
                    && !*direct
                    && !self.application_roots
                    && !self.demand_roots
                    && self.inference.is_some_and(|inference| {
                        use crate::inference::Definition;
                        let ExprKind::Global(global) = self.program.exprs[protocol.0].kind else {
                            return false;
                        };
                        if self.program.globals[global.0].name.contains('.') {
                            return false;
                        }
                        let Definition::Protocol(definition) = inference.facts().definition(global)
                        else {
                            return false;
                        };
                        matches!(self.program.exprs[definition.0].kind,
                            ExprKind::DefProtocol { global: declared, .. } if global == declared)
                    });
                if stable_protocol {
                    self.stable_protocol_predicate(*protocol, *value, key);
                } else if *direct
                    && (advanced || self.application_roots && !self.demand_roots)
                    && self.repeatable(*value)
                {
                    let slot = crate::rta::protocol_slot(key, 0);
                    self.output.push('(');
                    self.value(*value);
                    self.output.push_str(" != null && (");
                    self.value(*value);
                    self.output.push(')');
                    self.keyed_member(&slot);
                    self.output.push_str(" === ");
                    self.rt(if advanced {
                        RuntimeName::direct("protocolSentinel", None)
                    } else {
                        RuntimeName::core("protocolSentinel")
                    });
                    self.output.push(')');
                } else {
                    self.rt(RuntimeName::export("protocolPredicate"));
                    self.output.push('(');
                    if *direct {
                        self.output.push_str("null");
                    } else {
                        self.value(*protocol);
                    }
                    self.output.push_str(", ");
                    self.string_units(&key.encode_utf16().collect::<Vec<_>>());
                    self.output.push_str(", ");
                    self.value(*value);
                    if *direct && self.names_program_slots() {
                        let marker = crate::rta::protocol_slot(key, 0);
                        self.output.push_str(", ");
                        write_string(&mut self.output, marker.encode_utf16(), false);
                        self.output.push(')');
                    } else {
                        write!(self.output, ", {})", direct).unwrap();
                    }
                }
            }
            ExprKind::ExtendType {
                instance,
                return_target,
                target,
                methods,
            } => {
                // At `Advanced`, an extension touching only program-defined
                // protocols (methods and namespace-qualified 0-arity protocol
                // markers) needs neither core-protocol patching nor `hostExt`
                // nor `installMethods`.
                let user_only = self.replaced_core.is_some()
                    && methods.iter().all(|(dispatch, method)| match dispatch {
                        MethodDispatch::Protocol(_) => true,
                        MethodDispatch::Builtin(key) => {
                            method.params.is_empty() && method.rest.is_none() && key.contains('/')
                        }
                    });
                if user_only {
                    let helper = if *instance {
                        "installUserMethods"
                    } else if matches!(self.program.exprs[target.0].kind, ExprKind::String(_)) {
                        "extendUserHost"
                    } else {
                        "extendUserType"
                    };
                    self.rt(RuntimeName::direct(helper, None));
                } else {
                    self.rt(RuntimeName::export(if *instance {
                        "extendInstance"
                    } else {
                        "extendType"
                    }));
                }
                if !user_only && !*instance && self.replaced_core.is_some() {
                    // `extendType` patches the dispatcher it finds in
                    // `coreDispatchers` by key, so a sliced runtime keeps the
                    // dispatcher of every core protocol method extended here.
                    for (dispatch, _) in methods {
                        if let MethodDispatch::Builtin(key) = dispatch
                            && let Some(binding) = RuntimeManifest::embedded().core_dispatcher(key)
                        {
                            self.runtime_root(
                                RuntimeName::direct(binding, None),
                                self.site,
                                NameUse::Keep,
                            );
                        }
                    }
                }
                // A runtime type (`PersistentVector`) the program never
                // assigns (`set!`), which could make it a host type's name.
                let runtime_class = matches!(
                    self.program.exprs[target.0].kind,
                    ExprKind::CoreFn(core)
                        if core
                            .runtime_name()
                            .starts_with(|c: char| c.is_ascii_uppercase())
                            && !self.replaced(core.runtime_name())
                );
                // Extending it makes no value of it, so where nothing else
                // keeps it whole, the slice keeps its prototype alone
                // (`NameUse::Extend`).
                if runtime_class && !*instance && self.replaced_core.is_some() {
                    self.extended_class = Some(*target);
                }
                self.output.push('(');
                self.value(*target);
                self.extended_class = None;
                self.output.push_str(", ");
                // `extendType` of a host type's name (`number`, `default`)
                // fills dispatch tables by key and installs no slot; of a
                // value that may be a string as it runs, unlike a program
                // type or a runtime type, an entry keeps its key.
                let slots = match self.program.exprs[target.0].kind {
                    _ if *instance => EntrySlots::InPlaceOfKey,
                    ExprKind::String(_) => EntrySlots::None,
                    ExprKind::CoreFn(_) if runtime_class => EntrySlots::InPlaceOfKey,
                    ExprKind::Global(global)
                        if self.inference.is_some_and(|inference| {
                            matches!(
                                inference.facts().definition(global),
                                crate::inference::Definition::Type {
                                    role: crate::inference::TypeRole::Constructor,
                                    ..
                                }
                            )
                        }) =>
                    {
                        EntrySlots::InPlaceOfKey
                    }
                    _ => EntrySlots::AfterFunction,
                };
                self.object_methods(methods, None, slots);
                if *instance {
                    write!(self.output, ", {return_target}").unwrap();
                }
                self.output.push(')');
            }
            _ => unreachable!("protocol_form_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a tagged or `#js` reader literal that is not pooled.
    fn reader_literal_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::ReaderLiteral {
                kind,
                items,
                quoted,
            } => {
                use crate::compiler_data::CompilerLiteralKind as K;
                if self.native_forms && *quoted && matches!(kind, K::JsArray | K::JsObject) {
                    let object = *kind == K::JsObject;
                    let canonical;
                    let items = if object {
                        canonical = self.native_literal_object_items(items);
                        &canonical[..]
                    } else {
                        &items[..]
                    };
                    self.output.push_str(if object {
                        "__rt.formCompilerLiteral(\"js-object\", "
                    } else {
                        "__rt.formCompilerLiteral(\"js-array\", "
                    });
                    self.construct(
                        if object {
                            Composite::LiteralMap
                        } else {
                            Composite::Vector
                        },
                        items.len(),
                        None,
                        |emitter, index| emitter.value(items[index]),
                    );
                    self.output.push(')');
                    return;
                }
                if self.native_forms
                    && (matches!(kind, K::Uuid | K::Queue)
                        || *quoted && matches!(kind, K::Regex | K::Instant))
                {
                    let tag = match kind {
                        K::Regex => "regex",
                        K::Instant => "instant",
                        K::Uuid => "uuid",
                        K::Queue => "queue",
                        _ => unreachable!(),
                    };
                    write!(self.output, "__rt.formCompilerLiteral({tag:?}, ").unwrap();
                    if *kind == K::Queue {
                        self.construct(Composite::Vector, items.len(), None, |emitter, index| {
                            emitter.value(items[index])
                        });
                    } else {
                        self.arguments(items);
                    }
                    self.output.push(')');
                    return;
                }
                let (constructor, open) = match (kind, quoted) {
                    (K::JsArray, true) => (Some(RuntimeName::compiler_forms("jsArray")), "(["),
                    (K::JsObject, true) => (Some(RuntimeName::compiler_forms("jsObject")), "(["),
                    _ => match kind {
                        K::BigInteger => unreachable!("integers lower to Number"),
                        K::Regex => (Some(RuntimeName::core("rePattern")), "("),
                        K::Instant => (None, "new Date("),
                        K::Uuid => (Some(RuntimeName::core("uuid")), "("),
                        K::JsArray => (None, "["),
                        K::JsObject => (Some(RuntimeName::export("jsObject")), "(["),
                        K::Queue => (Some(RuntimeName::export("queueFromArray")), "(["),
                    },
                };
                if let Some(constructor) = constructor {
                    self.rt(constructor);
                }
                self.output.push_str(open);
                self.arguments(items);
                self.output.push_str(match (kind, quoted) {
                    (K::JsArray, true) => "])",
                    _ => match kind {
                        K::JsArray => "]",
                        K::JsObject | K::Queue => "])",
                        _ => ")",
                    },
                });
            }
            _ => unreachable!("reader_literal_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a value wrapped by a definition test, a
    /// namespace view or metadata.
    fn wrapper_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::DefinitionTest { value, unit } => {
                if self.demand_roots {
                    write!(self.output, "globalThis.__lightCompilerTest({unit})").unwrap();
                } else {
                    self.value(*value);
                }
            }
            ExprKind::NamespaceView { namespace, value } => {
                if self.native_forms {
                    self.output.push_str("(__rt.effect(65527,");
                    self.string(*namespace);
                    self.output.push_str(") ? ");
                    self.value(*value);
                    self.output
                        .push_str(" : __rt.formArrayMap(__rt.formVector()))");
                } else {
                    self.value(*value);
                }
            }
            ExprKind::WithMeta { value, metadata } => {
                // `#js` data keeps its compiler form `withMeta`.
                let core = composite(self.program, &self.program.exprs[id.0].kind).is_some();
                if core && self.non_function_with_meta(*value) {
                    let text = self.runtime_read(
                        RuntimeName::direct("collectionWithMeta", None),
                        self.site,
                        NameUse::Call,
                    );
                    self.output.push_str(&text);
                } else {
                    self.rt(if core {
                        RuntimeName::core("withMeta")
                    } else {
                        RuntimeName::compiler_forms("withMeta")
                    });
                }
                self.output.push('(');
                self.value(*value);
                self.output.push_str(", ");
                self.value(*metadata);
                self.output.push(')');
            }
            _ => unreachable!("wrapper_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a `var` object.
    fn var_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::Var {
                definition,
                value,
                symbol,
                metadata,
            } => {
                if !self.demand_roots
                    && *definition
                    && self.const_vars.is_some_and(|vars| vars.contains(&id))
                {
                    self.rt(RuntimeName::direct("constVar", None));
                    self.output.push('(');
                    self.value(*value);
                } else {
                    self.rt(RuntimeName::export(if *definition {
                        "definitionVar"
                    } else {
                        "makeVar"
                    }));
                    self.output.push_str("(() => ");
                    self.without_operands(|emitter| emitter.value(*value));
                }
                self.output.push_str(", ");
                if self
                    .pooled_var_symbols
                    .is_some_and(|symbols| symbols.contains(symbol))
                {
                    self.named_literal(*symbol, true);
                } else {
                    self.construct_named(*symbol, true);
                }
                if let Some(metadata) = metadata {
                    self.output.push_str(", ");
                    self.value(*metadata);
                }
                if self.demand_roots && *definition {
                    if metadata.is_none() {
                        self.output.push_str(", null");
                    }
                    self.output
                        .push_str(", globalThis.__lightCompilerVarMetadata(");
                    let literal = &self.program.named_literals[symbol.0];
                    let namespace = literal
                        .namespace
                        .map(|id| String::from_utf16_lossy(&self.program.strings[id.0]))
                        .unwrap_or_default();
                    let name = String::from_utf16_lossy(&self.program.strings[literal.name.0]);
                    self.string_units(
                        &format!("{namespace}/{name}")
                            .encode_utf16()
                            .collect::<Vec<_>>(),
                    );
                    self.output.push(')');
                }
                self.output.push(')');
            }
            _ => unreachable!("var_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a collection literal that is not pooled.
    fn collection_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            // Below `Advanced`, and for literals that are not constants, each
            // evaluation builds the value; empty literals read the runtime's
            // singletons at every level. At `Advanced` a map or set literal
            // with distinct constant keys or first members builds on its key
            // shape.
            kind @ (ExprKind::Vector(_)
            | ExprKind::List(_)
            | ExprKind::Map(_)
            | ExprKind::Set(_)
            | ExprKind::LiteralMap(_)
            | ExprKind::LiteralSet(_)) => {
                let program = self.program;
                if let Some(empty) = EmptyCollection::of(kind) {
                    self.empty_collection(empty);
                } else if self.shaped(id) {
                } else if let ExprKind::Vector(items) = kind
                    && self.replaced_core.is_some()
                    && items.len() <= 32
                {
                    // At `Advanced` a vector literal of at most 32 items is a
                    // vector of its new array as the tail, with no copy and
                    // no trie, as upstream builds one (light-cljs-1023).
                    let text = self.runtime_read(
                        RuntimeName::direct("vectorOfTail", None),
                        self.site,
                        NameUse::Call,
                    );
                    self.output.push_str(&text);
                    self.output.push_str("([");
                    self.arguments(items);
                    self.output.push_str("])");
                } else {
                    let (constructor, items) = composite(program, kind).unwrap();
                    self.construct(constructor, items.len(), None, |emitter, index| {
                        emitter.value(items[index]);
                    });
                }
            }
            _ => unreachable!("collection_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a JavaScript global or package import.
    fn js_global_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::JsGlobal(global) => {
                let program = self.program;
                if let Some((package, members)) = program.js_globals[global.0].package() {
                    self.package_reference(package, members);
                    return;
                }
                self.needs_host = true;
                let path = &self.program.js_globals[global.0].path;
                write!(self.output, "host(\"{}\")", path[0]).unwrap();
                for part in &path[1..] {
                    self.member(part);
                }
            }
            _ => unreachable!("js_global_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of an existence test of a binding or JavaScript path.
    fn exists_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::Exists(value) | ExprKind::BindingExists(value) => {
                let value = if let ExprKind::BooleanHint(value) = self.program.exprs[value.0].kind {
                    value
                } else {
                    *value
                };
                if self.compiler_binding(value) {
                    if self.native_forms {
                        self.rt(RuntimeName::core("nativeRootExists"));
                        self.output.push('(');
                        self.binding_name(value);
                        self.output.push_str(
                            if matches!(self.program.exprs[id.0].kind, ExprKind::BindingExists(_)) {
                                ", true)"
                            } else {
                                ", false)"
                            },
                        );
                        return;
                    }
                    self.output.push_str(
                        if matches!(self.program.exprs[id.0].kind, ExprKind::BindingExists(_)) {
                            "globalThis.__lightHasCompilerRoot("
                        } else {
                            "globalThis.__lightCompilerRootExists("
                        },
                    );
                    self.binding_name(value);
                    self.output.push(')');
                    return;
                }
                self.output.push('(');
                let program = self.program;
                if let ExprKind::JsGlobal(global) = program.exprs[value.0].kind
                    && let Some((package, members)) = program.js_globals[global.0].package()
                    && self.imports.is_some()
                {
                    // A named import of a missing export fails at link time;
                    // the namespace object can be probed.
                    self.output.push_str("typeof ");
                    self.namespace_import(package);
                    self.output.push_str(" !== \"undefined\"");
                    for i in 0..members.len() {
                        self.output.push_str(" && typeof ");
                        self.namespace_import(package);
                        for member in &members[..=i] {
                            self.member(member);
                        }
                        self.output.push_str(" !== \"undefined\"");
                    }
                } else if let ExprKind::JsGlobal(global) = self.program.exprs[value.0].kind {
                    let path = &self.program.js_globals[global.0].path;
                    for i in 0..path.len() {
                        if i > 0 {
                            self.output.push_str(" && ");
                        }
                        self.output.push_str("typeof globalThis");
                        for part in &path[..=i] {
                            self.member(part);
                        }
                        self.output.push_str(" !== \"undefined\"");
                    }
                } else {
                    self.output.push_str("typeof ");
                    self.value(value);
                    self.output.push_str(" !== \"undefined\"");
                }
                self.output.push(')');
            }
            _ => unreachable!("exists_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a `set!` of a global, property or index.
    fn set_global_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::SetGlobal { target, value } => {
                self.note_core_method_write(*target);
                if self.native_forms && self.compiler_binding(*target) {
                    self.output.push_str("globalThis.__lightSetCompilerRoot(");
                    self.binding_name(*target);
                    self.output.push_str(", ");
                    self.value(*value);
                    self.output.push(')');
                    return;
                }
                if self.native_forms
                    && let ExprKind::Property { receiver, property } =
                        &self.program.exprs[target.0].kind
                {
                    // The assignment itself stays in this (sloppy) unit, so a
                    // rejected host store follows the caller's mode; the
                    // runtime only prepares the value for its receiver. The
                    // receiver is demanded exactly as a member read's
                    // (`ExprKind::Property`): only in a unit with demand roots.
                    self.output.push_str(
                        "((__lightStoreReceiver, __lightStoreValue) => __lightStoreReceiver",
                    );
                    self.member(property);
                    self.output.push_str(" = ");
                    self.rt(RuntimeName::export("nativeStoreValue"));
                    self.output
                        .push_str("(__lightStoreReceiver, __lightStoreValue))(");
                    if self.demand_roots {
                        self.rt(RuntimeName::export("declarationReceiver"));
                    }
                    self.output.push('(');
                    self.interop_receiver(*receiver, property);
                    self.output.push_str("), ");
                    self.value(*value);
                    self.output.push(')');
                    return;
                }
                let interop = matches!(
                    self.program.exprs[target.0].kind,
                    ExprKind::JsGlobal(_) | ExprKind::Property { .. } | ExprKind::JsIndex { .. }
                );
                self.output.push('(');
                self.assignment(
                    |emitter| emitter.assignable(*target),
                    |emitter| {
                        if interop {
                            emitter.interop_value(*value)
                        } else {
                            emitter.value(*value)
                        }
                    },
                );
                self.output.push(')');
            }
            _ => unreachable!("set_global_value of another kind"),
        }
    }

    /// Whether the discarded `def` `id`, a statement of the program's own
    /// function, declares its global there ([`Emitter::declared_def`]): at
    /// `Advanced` in a single file, for a definition with a value and no
    /// test of a global the output binds (not a host path), unless it binds
    /// nothing, as a function with method entries none of which a call
    /// selects and without a dispatcher does.
    fn declares_in_place(&self, id: ExprId) -> bool {
        if self.declared_in_place.is_none() {
            return false;
        }
        let ExprKind::Def {
            global,
            init: Some(_),
            test: None,
            ..
        } = &self.program.exprs[id.0].kind
        else {
            return false;
        };
        if self.program.globals[global.0].name.contains('.') {
            return false;
        }
        match self.shapes.map(|shapes| shapes.function(*global)) {
            Some(FunctionShape::Entries {
                function,
                dispatcher,
                ..
            }) => {
                let ExprKind::Fn { methods, .. } = &self.program.exprs[function.0].kind else {
                    unreachable!("method entries of a fn")
                };
                let shapes = self.shapes.expect("entries come from call shapes");
                dispatcher || (0..methods.len()).any(|index| shapes.entry_used(*global, index))
            }
            _ => true,
        }
    }

    /// The discarded `def` `id` as the statement that declares its global,
    /// where [`Emitter::declares_in_place`]: `var g3 = ...;`, and a
    /// `defonce`'s `var g3 = typeof g3 === "undefined" ? ... : g3;`. A
    /// `var` anywhere in the program's function is hoisted to its start, so
    /// a read before the definition runs, such as the `defonce`'s test, a
    /// `declare`d global's or one in a function called earlier, finds
    /// `undefined`, as it did with the global declared up front by `let`.
    fn declared_def(&mut self, id: ExprId) {
        let ExprKind::Def {
            global,
            init: Some(init),
            once,
            ..
        } = &self.program.exprs[id.0].kind
        else {
            unreachable!("a declared def has a value")
        };
        let (global, init, once) = (*global, *init, *once);
        self.indentation();
        if let Some(FunctionShape::Entries {
            function,
            dispatcher,
            rerun,
        }) = self.shapes.map(|shapes| shapes.function(global))
        {
            self.method_entries(global, init, function, dispatcher.then_some(rerun), true);
            return;
        }
        self.declared_in_place
            .as_mut()
            .expect("declarations in place")
            .insert(format!("g{}", global.0));
        self.output.push_str("var ");
        self.global(global);
        self.output.push_str(" = ");
        if once {
            self.output.push_str("typeof ");
            self.global(global);
            self.output.push_str(" === \"undefined\" ? ");
            self.definition_value(init);
            self.output.push_str(" : ");
            self.global(global);
        } else {
            self.definition_value(init);
        }
        self.output.push_str(";\n");
    }

    /// [`Self::value_expr`] of a `def` in value position.
    fn def_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::Def {
                global,
                init,
                test,
                once,
            } => {
                if self.demand_roots && !self.program.globals[global.0].name.contains('.') {
                    let binding = &self.program.globals[global.0];
                    let name = format!("{}/{}", binding.namespace, binding.name)
                        .encode_utf16()
                        .collect::<Vec<_>>();
                    // An `await` cannot be in the synchronous initializer
                    // thunk, so in an `^:async` method the thunk returns
                    // values evaluated before the call, and a `defonce`
                    // first asks whether it keeps an earlier value.
                    let awaits = self.asynchronous
                        && [*init, *test]
                            .into_iter()
                            .flatten()
                            .any(|id| crate::program_fragment::awaits(self.program, id));
                    if awaits && *once {
                        self.output.push_str("(globalThis.__lightCompilerRootKept(");
                        self.string_units(&name);
                        self.output.push_str(") ? null : ");
                    }
                    self.output
                        .push_str("globalThis.__lightDefineCompilerRoot(");
                    self.string_units(&name);
                    self.output.push_str(", ");
                    if let Some(init) = init
                        && awaits
                    {
                        self.output.push_str("((value, test) => () => (");
                        if test.is_some() {
                            self.output.push_str("value.cljs$lang$test = test, ");
                        }
                        self.output.push_str("value))(");
                        self.definition_value(*init);
                        if let Some(test) = test {
                            self.output.push_str(", ");
                            self.value(*test);
                        }
                        self.output.push(')');
                    } else if let Some(init) = init {
                        self.output.push_str("() => ");
                        self.without_operands(|emitter| {
                            if let Some(test) = test {
                                emitter.output.push_str("{ const value = ");
                                emitter.definition_value(*init);
                                emitter.output.push_str("; value.cljs$lang$test = ");
                                emitter.value(*test);
                                emitter.output.push_str("; return value; }");
                            } else {
                                emitter.output.push('(');
                                emitter.definition_value(*init);
                                emitter.output.push(')');
                            }
                        });
                    } else {
                        self.output.push_str("null");
                    }
                    write!(self.output, ", {once})").unwrap();
                    if awaits && *once {
                        self.output.push(')');
                    }
                    return;
                }
                if let Some(init) = init
                    && let Some(FunctionShape::Entries {
                        function,
                        dispatcher,
                        rerun,
                    }) = self.shapes.map(|shapes| shapes.function(*global))
                {
                    self.method_entries(
                        *global,
                        *init,
                        function,
                        dispatcher.then_some(rerun),
                        false,
                    );
                    return;
                }
                self.output.push('(');
                if *once {
                    self.output.push_str("typeof ");
                    self.global(*global);
                    self.output.push_str(" === \"undefined\" ? ");
                }
                if let Some(init) = init {
                    self.output.push('(');
                    self.global(*global);
                    self.output.push_str(" = ");
                    self.definition_value(*init);
                    if let Some(test) = test
                        && self.returned_definition != Some(id)
                    {
                        self.output.push_str(", ");
                        self.global(*global);
                        self.output.push_str("[\"cljs$lang$test\"] = ");
                        self.value(*test);
                        self.output.push_str(", ");
                        self.global(*global);
                    }
                    self.output.push(')');
                } else {
                    self.output.push_str("void 0");
                }
                if *once {
                    self.output.push_str(" : null");
                }
                self.output.push(')');
            }
            _ => unreachable!("def_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of an `instance?` test.
    fn instance_of_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            // A native struct type is not a constructor: `instance?` of one
            // compares the value's type (light-cljs-478); the value and then
            // the class are evaluated once, as `x instanceof c` does.
            ExprKind::InstanceOf { class, value }
                if self.native_forms
                    && !matches!(self.program.exprs[class.0].kind, ExprKind::JsGlobal(_)) =>
            {
                self.output.push_str("((x, c) => ");
                self.rt(RuntimeName::core("isInstance"));
                self.output.push_str("(c, x))(");
                self.value(*value);
                self.output.push_str(", ");
                self.value(*class);
                self.output.push(')');
            }
            ExprKind::InstanceOf { class, value } => {
                self.output.push('(');
                if matches!(self.program.exprs[class.0].kind, ExprKind::JsGlobal(_)) {
                    self.interop_value(*value);
                } else {
                    self.value(*value);
                }
                self.output.push_str(" instanceof ");
                self.value(*class);
                self.output.push(')');
            }
            _ => unreachable!("instance_of_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a property read or method call.
    fn member_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::Property { receiver, property } => {
                if self.demand_roots {
                    self.rt(RuntimeName::export("declarationReceiver"));
                    self.output.push('(');
                } else {
                    self.output.push('(');
                }
                self.interop_receiver(*receiver, property);
                self.output.push(')');
                self.member(property);
            }
            ExprKind::MethodCall {
                receiver,
                method,
                args,
            } => {
                if self.demand_roots {
                    self.rt(RuntimeName::export("declarationReceiver"));
                    self.output.push('(');
                } else {
                    self.output.push('(');
                }
                self.interop_receiver(*receiver, method);
                self.output.push(')');
                self.member(method);
                self.output.push('(');
                self.interop_arguments(args, Some(method));
                self.output.push(')');
            }
            _ => unreachable!("member_value of another kind"),
        }
    }

    /// [`Self::value_expr`] of a call: each level of a constructor tree such
    /// as `(list (list …))`.
    fn call_value(&mut self, id: ExprId) {
        match &self.program.exprs[id.0].kind {
            ExprKind::Call { callee, args } => {
                if self.compiler_collections && self.compiler_collection(id, *callee, args) {
                    return;
                }
                if let ExprKind::CoreFn(
                    core @ (crate::CoreFnId::Satisfies | crate::CoreFnId::Implements),
                ) = self.program.exprs[callee.0].kind
                    && !self.replaced(core.runtime_name())
                {
                    // `(satisfies? ICounted x)` reads the protocol's table
                    // without writing it, unless the program replaces it.
                    self.protocol_operand = args.first().copied();
                }
                if let Some(&index) = self.entry_lookups.and_then(|lookups| lookups.get(&id)) {
                    // `rt$mapValueAt(m, i)`: the entry of a map whose
                    // literal makes one entry per key, in order.
                    let map = match self.program.exprs[callee.0].kind {
                        ExprKind::Local(_) => *callee,
                        _ => args[0],
                    };
                    self.rt(RuntimeName::export("mapValueAt"));
                    self.output.push('(');
                    self.value(map);
                    write!(self.output, ", {index})").unwrap();
                    return;
                }
                if let Some(membership) = self.membership(id) {
                    self.membership_value(&membership, membership.contains);
                    return;
                }
                if let Some(run) = self.repeated_updates.and_then(|calls| calls.get(&id)) {
                    let ExprKind::Map(items) = &self.program.exprs[run.base.0].kind else {
                        unreachable!("repeated update requires a map literal")
                    };
                    let text = self.runtime_read(
                        RuntimeName::direct("repeatUpdateLiteral", None),
                        self.site,
                        NameUse::Call,
                    );
                    self.output.push_str(&text);
                    self.output.push_str("([");
                    self.arguments(items);
                    write!(self.output, "], {}, ", run.slot).unwrap();
                    self.value(run.updater);
                    write!(self.output, ", {})", run.count).unwrap();
                    return;
                }
                let edit = self
                    .keyword_assocs
                    .and_then(|calls| calls.get(&id))
                    .map(|batch| ("assocKeywords", batch.as_slice()))
                    .or_else(|| {
                        self.cond_edits
                            .and_then(|calls| calls.get(&id))
                            .map(|&entry| (entry, args.as_slice()))
                    });
                if let Some((entry, args)) = edit {
                    let text = self.runtime_read(
                        RuntimeName::direct(entry, None),
                        self.site,
                        NameUse::Call,
                    );
                    self.output.push_str(&text);
                    self.output.push('(');
                    self.arguments(args);
                    self.output.push(')');
                    return;
                }
                if self.native_forms && self.is_regexp_global(*callee) {
                    // `(js/RegExp …)`: as the constructor above, keeping
                    // `RegExp(r)`'s identity (light-cljs-563).
                    self.rt(RuntimeName::export("nativeRegExpCall"));
                    self.output.push('(');
                    self.value(*callee);
                    self.output.push_str(")(");
                    self.interop_arguments(args, None);
                    self.output.push(')');
                    return;
                }
                if self.native_forms && self.native_call(*callee, args) {
                    return;
                }
                if self.lowered_call(*callee, args) {
                    return;
                }
                if let Some(slot) = self.direct_methods.and_then(|methods| methods.get(&id)) {
                    self.direct_method_call(slot, args);
                    return;
                }
                if let (ExprKind::Keyword(_), [receiver, rest @ ..]) =
                    (&self.program.exprs[callee.0].kind, args.as_slice())
                    && rest.len() <= 1
                {
                    self.keyword_get(*callee, *receiver, rest.first().copied());
                    return;
                }
                if let ExprKind::CoreFn(core) = self.program.exprs[callee.0].kind
                    && (self.known_unit(core)
                        || self.native_forms
                            && core.operation().value == crate::core_operations::Type::FN
                            && !self.replaced(core.runtime_name()))
                {
                    self.keep_edit_batches(core, Some(args.len()));
                    // `rt$add(1, 2)`: a core operation in a unit binding of its
                    // own. Only called, its value does not escape, so the slice
                    // leaves out its variadic arity ABI (`install:` units).
                    let site = self.site.replace(*callee);
                    if self.replaced_core.is_none() {
                        self.needs_runtime = true;
                    }
                    let text = self.runtime_read(
                        RuntimeName::core(core.runtime_name()),
                        self.site,
                        NameUse::Call,
                    );
                    self.output.push_str(&text);
                    self.site = site;
                    self.output.push('(');
                    // The callback itself never escapes these builtins. A
                    // one-argument comp, in contrast, returns its argument.
                    for (i, &arg) in args.iter().enumerate() {
                        if i > 0 {
                            self.output.push_str(", ");
                        }
                        let callback = match core {
                            crate::CoreFnId::Mapv | crate::CoreFnId::SortBy => {
                                i == 0 && args.len() >= 2
                            }
                            crate::CoreFnId::Comp => args.len() > 1,
                            _ => false,
                        };
                        if callback
                            && self.replaced_core.is_some()
                            && !self.replaced(core.runtime_name())
                            && let ExprKind::CoreFn(
                                f @ (crate::CoreFnId::KeyProtocol | crate::CoreFnId::ValProtocol),
                            ) = self.program.exprs[arg.0].kind
                            && !self.replaced(f.runtime_name())
                        {
                            let text = self.runtime_read(
                                RuntimeName::core(f.runtime_name()),
                                Some(arg),
                                NameUse::Call,
                            );
                            self.output.push_str(&text);
                        } else {
                            self.value(arg);
                        }
                    }
                    self.output.push(')');
                    return;
                }
                if let Some(direct) = self.shapes.and_then(|shapes| shapes.call(id)) {
                    self.direct_call(*callee, args, direct);
                    return;
                }
                if self.this_free_global(*callee)
                    && self
                        .specialized_calls
                        .is_none_or(|calls| !calls.contains_key(&id))
                {
                    // `g3(a, 2)`: a factory or dispatcher reads no `this`.
                    self.value(*callee);
                    self.output.push('(');
                    self.arguments(args);
                    self.output.push(')');
                    return;
                }
                let specialized = self.specialized_calls.and_then(|calls| calls.get(&id));
                if self.native_forms
                    && specialized.is_none()
                    && !matches!(self.program.exprs[callee.0].kind, ExprKind::JsGlobal(_))
                {
                    if self.native_fixed_invoke(*callee, args) {
                        return;
                    }
                    self.native_prepare_invoke();
                    self.output.push('(');
                    self.value(*callee);
                    self.output.push_str(")(");
                    self.arguments(args);
                    self.output.push(')');
                    return;
                }
                self.output.push('(');
                let cell = match self.program.exprs[callee.0].kind {
                    ExprKind::CoreFn(core) if specialized.is_none() => {
                        self.application_roots
                            || (self.chunks.is_some() && self.replaced(core.runtime_name()))
                    }
                    _ => false,
                };
                let enclosing = std::mem::replace(
                    &mut self.cell_callee,
                    if cell { Some(*callee) } else { None },
                );
                self.value(*callee);
                self.cell_callee = enclosing;
                if let Some(arity) = specialized {
                    write!(self.output, ".cljs$core$IFn$_invoke$arity${arity}").unwrap();
                }
                if matches!(self.program.exprs[callee.0].kind, ExprKind::JsGlobal(_)) {
                    // A JS path is a host invocation and retains its final receiver.
                    self.output.push_str(")(");
                    self.interop_arguments(args, None);
                } else {
                    self.output.push_str(").call(null");
                    if !args.is_empty() {
                        self.output.push_str(", ");
                    }
                    self.arguments(args);
                }
                self.output.push(')');
            }
            _ => unreachable!("call_value of another kind"),
        }
    }
}

/// [`Emitter::scope_flags`]: computed.
const SCOPE_DONE: u8 = 1;
/// [`Emitter::scope_flags`]: the evaluation reads the function scope
/// (`arguments`, or `this` from raw JavaScript), holds a definition with
/// `:test` metadata or enters a namespace, which a function around it would
/// change ([`Emitter::sequence_keeps_scope`]), or defines or extends a type.
const SCOPE_READ: u8 = 2;
/// [`Emitter::scope_flags`]: the evaluation creates a function, which may
/// capture the locals around it.
const SCOPE_CLOSURE: u8 = 4;
/// [`Emitter::scope_flags`]: the evaluation has an expression that only a
/// function called where it is written evaluates in value position, such as
/// a `loop` ([`Emitter::lifts`]).
const SCOPE_STATEMENT: u8 = 8;

/// Whether `id` contains a `recur` to a target outside it: one not inside a
/// nested function or loop of its own.
fn recurs_outward(program: &Program, id: ExprId) -> bool {
    let mut pending = vec![id];
    while let Some(id) = pending.pop() {
        match program.exprs[id.0].kind {
            ExprKind::Recur { .. } => return true,
            ExprKind::Fn { .. } | ExprKind::Loop { .. } => (),
            _ => visit_children(&program.exprs[id.0].kind, |child| pending.push(child)),
        }
    }
    false
}

fn reads_function_scope(program: &Program, id: ExprId) -> bool {
    let mut pending = vec![id];
    while let Some(id) = pending.pop() {
        match program.exprs[id.0].kind {
            ExprKind::JsArguments | ExprKind::CopyArguments(_) | ExprKind::JsTemplate { .. } => {
                return true;
            }
            ExprKind::Fn { .. } => (),
            _ => visit_children(&program.exprs[id.0].kind, |child| pending.push(child)),
        }
    }
    false
}

// The compiler emits only quoted strings and ordinary identifier tokens outside
// explicitly recorded raw segments; the runtime body is also excluded here.
// Every name the emitted code binds (`crate::terse::compiler_name`) gets the
// hygiene prefix, so raw text can name only its holes and host globals:
// advanced preparation relies on that to treat `js*` as an opaque leaf. Terse
// `Advanced` output renames the same names (`crate::terse::terse_program`).
// `optimization::raw_js_names_resolve_only_to_holes_and_host_globals` in
// tests/compiler checks it from raw text in each scope the emitter creates.
fn hygienic_js(
    source: String,
    raw: Vec<std::ops::Range<usize>>,
    marks: Option<&mut Marks>,
) -> String {
    let prefix = crate::terse::hygiene_prefix(&source, &raw);
    let (output, anchors) =
        crate::terse::rename_compiler_names(&source, &raw, |word| format!("{prefix}{word}"));
    if let Some(marks) = marks {
        marks.relocate(|offset| Some(crate::terse::renamed_offset(&anchors, offset)));
    }
    output
}

/// Interactive application roots live in the application heap, never the
/// macro heap. The unit registers every namespace of the program.
#[cfg(all(test, light_native))]
pub(crate) fn emit_interactive_unit(program: &Program) -> String {
    emit_interactive(program, None, &[], false, 0, None, false).0
}

/// The interactive unit of a session's form, which registers the namespaces
/// `registered` of the program, with the source map of its text, whose
/// source index 0 is the source the program's form was read from.
///
/// The program's expressions before `first_expr` are those the session
/// retains, and `namespace_globals` indexes its globals. Of the namespaces
/// in `added`, the unit registers only the definitions from their positions
/// in `namespace_globals` on ([`Interactive::added`]).
#[doc(hidden)]
pub fn emit_mapped_interactive_unit(
    program: &Program,
    registered: &[&str],
    added: &[(&str, usize)],
    first_expr: usize,
    namespace_globals: &NamespaceGlobals,
    namespace_positions: &HashMap<String, usize>,
    compiler_collections: bool,
) -> (String, SourceMapping) {
    let (unit, mapping) = emit_interactive(
        program,
        Some(registered),
        added,
        true,
        first_expr,
        Some((namespace_globals, namespace_positions)),
        compiler_collections,
    );
    (unit, mapping.expect("a mapped emission has a source map"))
}

fn emit_interactive(
    program: &Program,
    registered: Option<&[&str]>,
    added: &[(&str, usize)],
    mapped: bool,
    first_expr: usize,
    indexes: Option<(&NamespaceGlobals, &HashMap<String, usize>)>,
    compiler_collections: bool,
) -> (String, Option<SourceMapping>) {
    let interactive = Interactive {
        compiler_collections,
        entry: None,
        registered,
        added,
        around: ["", ""],
        first_expr,
        namespace_globals: indexes.map(|(globals, _)| globals),
        namespace_positions: indexes.map(|(_, positions)| positions),
        function_names: None,
        js_exposed_locals: None,
    };
    let (unit, _, mapping) = emit_js_mode(
        program,
        Some("__lightInteractiveRuntime"),
        false,
        Some(interactive),
        None,
        false,
        mapped,
        None,
        false,
        &[],
    );
    (unit, mapping)
}

/// What the units of one dev build ([`crate::dev_build`]) of a program share,
/// found once for the build: the source map names of the program's
/// functions and its globals by namespace. Each unit then visits only its
/// namespace's expressions and definitions, so that emitting the build does
/// not grow with the square of the program (light-cljs-992).
#[doc(hidden)]
pub struct NamespaceUnits<'a> {
    program: &'a Program,
    function_names: FunctionNames<'a>,
    js_exposed_locals: Vec<bool>,
    namespace_globals: NamespaceGlobals,
    namespace_positions: HashMap<String, usize>,
}

impl<'a> NamespaceUnits<'a> {
    pub(crate) fn new(program: &'a Program) -> Self {
        let mut namespace_globals = NamespaceGlobals::new();
        for (id, global) in program.globals.iter().enumerate() {
            namespace_globals
                .entry(global.namespace.clone())
                .or_default()
                .push(GlobalId(id));
        }
        let mut namespace_positions = HashMap::new();
        for (position, namespace) in program.namespaces.iter().enumerate() {
            namespace_positions
                .entry(namespace.clone())
                .or_insert(position);
        }
        Self {
            program,
            function_names: FunctionNames::new(program, 0),
            js_exposed_locals: scan_js_exposed_locals(program),
            namespace_globals,
            namespace_positions,
        }
    }

    /// The sorted declared Var names of `namespace` (excluding host paths and
    /// the synthetic entry value), passed to `dev.define` so reloads know which
    /// Vars the namespace's unit defined.
    pub(crate) fn namespace_declared_names(&self, namespace: &str) -> Vec<&str> {
        let mut names = self
            .namespace_globals
            .get(namespace)
            .into_iter()
            .flat_map(|ids| ids.iter())
            .filter_map(|id| {
                let global = &self.program.globals[id.0];
                (global.declared
                    && !global.name.contains('.')
                    && global.name != crate::analyzer::ENTRY_VALUE)
                    .then_some(global.name.as_str())
            })
            .collect::<Vec<_>>();
        names.sort_unstable();
        names.dedup();
        names
    }

    /// The unit for the namespace entry `entry` of the program: its
    /// interactive unit between `before` and `after`, and the source map of
    /// the result. The unit registers its namespace, or with
    /// `every_namespace` every namespace of the program.
    pub(crate) fn emit(
        &self,
        entry: ExprId,
        every_namespace: bool,
        [before, after]: [&str; 2],
    ) -> (String, SourceMapping) {
        let program = self.program;
        let own = [program.namespace_entries[&entry].as_str()];
        let interactive = Interactive {
            compiler_collections: false,
            entry: Some(entry),
            registered: (!every_namespace).then_some(&own[..]),
            added: &[],
            around: [before, after],
            first_expr: 0,
            namespace_globals: Some(&self.namespace_globals),
            namespace_positions: Some(&self.namespace_positions),
            function_names: Some(&self.function_names),
            js_exposed_locals: Some(&self.js_exposed_locals),
        };
        let (unit, _, mapping) = emit_js_mode(
            program,
            Some("__lightInteractiveRuntime"),
            false,
            Some(interactive),
            None,
            false,
            true,
            None,
            false,
            &[],
        );
        (unit, mapping.expect("a mapped emission has a source map"))
    }
}

/// The registration of the namespaces `registered` of `program` (every
/// namespace with `None`) with the runtime, as an interactive unit makes it
/// after its [`interactive_prelude`]: statements that register each one's
/// reader context and definitions with the runtime `rt`. With `indexes`, a
/// session's globals of each namespace and the namespaces' positions in
/// `program`, only the registered namespaces' globals are visited, not every
/// global of the program.
#[doc(hidden)]
pub fn emit_namespace_registration(
    program: &Program,
    registered: Option<&[&str]>,
    indexes: Option<(&NamespaceGlobals, &HashMap<String, usize>)>,
) -> String {
    let mut emitter = Emitter::new(
        program,
        Setup {
            demand_roots: false,
            application_roots: true,
            module: false,
            mapped: false,
            application: None,
            direct: None,
            function_names: None,
            js_exposed_locals: None,
            unit_root: None,
            shared_tables: None,
            constant_slice: None,
        },
        true,
    );
    emitter.registration(registered, &[], false, |_| true, indexes)
}

/// A readable JavaScript string literal; non-ASCII and controls are escaped.
/// The namespace registration spells its names this way: the passes that
/// rename compiler names skip string literals, so a name needs no escapes,
/// which made TodoMVC's registration four times its size (light-cljs-979).
fn quoted(text: &str) -> String {
    let mut out = String::new();
    write_string(&mut out, text.encode_utf16(), true);
    out
}

/// Quote the whole root key as a value without a joined String or UTF-16 buffer.
fn write_root_name(out: &mut String, namespace: &str, name: &str) {
    let units = namespace
        .encode_utf16()
        .chain([u16::from(b'/')])
        .chain(name.encode_utf16());
    write_string(out, units, true);
}

/// Append a JavaScript string literal of `units`; non-ASCII and controls
/// are escaped. With `values`, the `$` that starts a runtime key placeholder
/// ([`crate::runtime_key`]) is written `\u0024`, so a value or a name read
/// by its spelling never holds one and the output writer, which replaces
/// the placeholders with the build's key, never changes it.
fn write_string(out: &mut String, units: impl Iterator<Item = u16>, values: bool) {
    const KEY: &[u8] = crate::runtime_key::KEY_PLACEHOLDER.as_bytes();
    const HASH: &[u8] = crate::runtime_key::HASH_PLACEHOLDER.as_bytes();
    const NAMES: &[u8] = crate::runtime_key::NAMES_PLACEHOLDER.as_bytes();
    out.push('"');
    let start = out.len();
    for unit in units {
        match unit {
            0x22 => out.push_str("\\\""),
            0x5c => out.push_str("\\\\"),
            0x20..=0x7e => out.push(char::from_u32(unit.into()).unwrap()),
            _ => write!(out, "\\u{unit:04x}").unwrap(),
        }
        // A placeholder is complete at its last byte, `Y`, `H` or `S`.
        if values
            && matches!(unit, 0x59 | 0x48 | 0x53)
            && let Some(placeholder) = [KEY, HASH, NAMES]
                .into_iter()
                .find(|placeholder| out.as_bytes()[start..].ends_with(placeholder))
        {
            let at = out.len() - placeholder.len();
            out.replace_range(at..at + 1, "\\u0024");
        }
    }
    out.push('"');
}

#[cfg(test)]
mod namespace_unit_tests {
    use super::*;

    /// A dev build unit emitted on its own, finding the function names and
    /// the registered globals in the whole program, as each unit did before
    /// [`NamespaceUnits`]: its text and its source map.
    fn unit_alone(program: &Program, entry: ExprId, every_namespace: bool) -> (String, String) {
        let own = [program.namespace_entries[&entry].as_str()];
        let interactive = Interactive {
            compiler_collections: false,
            entry: Some(entry),
            registered: (!every_namespace).then_some(&own[..]),
            added: &[],
            around: ["define(", ");\n"],
            first_expr: 0,
            namespace_globals: None,
            namespace_positions: None,
            function_names: None,
            js_exposed_locals: None,
        };
        let (unit, _, mapping) = emit_js_mode(
            program,
            Some("__lightInteractiveRuntime"),
            false,
            Some(interactive),
            None,
            false,
            true,
            None,
            false,
            &[],
        );
        (unit, mapping.unwrap().to_json(None, &[], false))
    }

    /// The units of a dev build share their function names and global index
    /// (light-cljs-992) and are byte for byte what each unit emitted on its
    /// own writes, source maps included.
    #[test]
    fn shared_namespace_units_match_units_emitted_alone() {
        for (example, entry) in [("dev", "app.main"), ("features", "app.main")] {
            let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/examples"))
                .join(example);
            let mut host = crate::MacroHost::new();
            let (program, _) = crate::compiler::analyze_namespace_entry_with_sources(
                entry,
                &[root],
                &mut host,
                crate::analyzer::AnalysisOptions::default(),
                &mut Vec::new(),
            )
            .unwrap();
            assert!(program.namespaces.len() > 2, "{example}");
            let units = NamespaceUnits::new(&program);
            let mut named = false;
            for (index, namespace) in program.namespaces.iter().enumerate() {
                let (&entry, _) = program
                    .namespace_entries
                    .iter()
                    .find(|(_, name)| *name == namespace)
                    .unwrap();
                let (unit, mapping) = units.emit(entry, index == 0, ["define(", ");\n"]);
                let shared = (unit, mapping.to_json(None, &[], false));
                let alone = unit_alone(&program, entry, index == 0);
                assert_eq!(shared, alone, "{example} {namespace}");
                assert!(shared.0.contains("registerReaderNamespace"), "{}", shared.0);
                named |= shared.1.contains("\"names\":[\"");
            }
            assert!(named, "{example}: some unit names a function");
        }
    }

    #[test]
    fn namespace_units_is_sync() {
        fn assert_sync<T: Sync>() {}
        assert_sync::<NamespaceUnits<'_>>();
    }

    #[test]
    fn hoisted_let_operand_locals_restore_nested_mappings_and_scale() {
        // Nested value-position `let`s inside a call argument must allocate
        // distinct operand slots while nested, then restore outer mappings so
        // the outer body still reads its own operand slots cleanly. Use a
        // runtime expression and two calls so `:advanced` neither folds nor
        // single-call-inlines `run`.
        let nested_src = r#"(defn run [x]
          (js/JSON.stringify
            (let [a (js/Math.floor (+ x 1))
                  b (let [c (js/Math.floor (+ a 2))
                          d (js/Math.floor (+ c 3))]
                      (+ c d))
                  e (js/Math.floor (+ a b))]
              (array a b e))))
          (array (run (js* "10")) (run (js* "20")))"#;
        let program = crate::analyze(nested_src, &crate::parse(nested_src).unwrap()).unwrap();
        let mut opts = crate::ApplicationOptions::new(crate::OptimizationLevel::Advanced);
        opts.pseudo_names = true;
        let prepared = crate::prepare_application(&program, opts);
        let js = prepared.emit_js();
        assert!(js.contains("operand0"), "expected operand locals:\n{js}");
        assert!(
            js.contains("operand1"),
            "expected nested operand locals:\n{js}"
        );
        let out = std::process::Command::new("node")
            .args(["-e", &format!("console.log(JSON.stringify({js}))")])
            .output()
            .expect("node available");
        assert!(
            out.status.success(),
            "node failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            r#"["[11,29,40]","[21,49,70]"]"#
        );

        // Large closure-free value-position `let` (1,500 bindings) must keep
        // O(1) operand-local lookup without quadratic blowup.
        let count = 1500usize;
        let mut bindings = String::new();
        let mut reads = String::new();
        for i in 0..count {
            use std::fmt::Write;
            if i == 0 {
                writeln!(bindings, "v0 (js/Math.floor x)").unwrap();
            } else {
                writeln!(bindings, "v{i} (js/Math.floor (+ v{} 1))", i - 1).unwrap();
            }
            write!(reads, " v{i}").unwrap();
        }
        let large_src = format!(
            "(defn wide [x] (js/JSON.stringify (let [{bindings}] (array{reads}))))\n\
             (array (wide (js* \"0\")) (wide (js* \"1\")))"
        );
        let large_prog = crate::analyze(&large_src, &crate::parse(&large_src).unwrap()).unwrap();
        let mut opts = crate::ApplicationOptions::new(crate::OptimizationLevel::Advanced);
        opts.pseudo_names = true;
        let large_prepared = crate::prepare_application(&large_prog, opts);
        let large_js = large_prepared.emit_js();
        assert!(large_js.contains(&format!("operand{}", count - 1)));
    }
}
