// Differential oracle for Stage 6H-3: namespace_artifact & artifact_codec (LCLJSART v16).
// Zero edits to Rust src/ or crates/.
use light_cljs::analyzer::CoreFnId;
use light_cljs::artifact_codec::{self, DecodeError, DecodeLimits, Dependency, ManifestFields};
use light_cljs::cache_key::{DependencyKey, FrontEndKey};
use light_cljs::dependency_manifest::{
    BroadView, Candidate, DeclarationView, ExternalInput, ResolvedResource, ResourceDependency,
};
use light_cljs::namespace_artifact::*;
use light_cljs::sha256;
use std::fmt::Write as _;
use std::fs;
use std::time::Instant;

fn fnv_bytes(bs: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bs {
        h = (h ^ (b as u64)).wrapping_mul(0x100_0000_01b3);
    }
    h
}

fn d_pat(seed: u8) -> [u8; 32] {
    let mut bs = [0u8; 32];
    for i in 0..32 {
        bs[i] = seed ^ (i as u8);
    }
    sha256::digest(&bs)
}

fn u16_of(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn mk_fn_method() -> FnMethod {
    FnMethod {
        params: vec![LocalRef(0)],
        rest: Some(LocalRef(1)),
        body: ExprRef(0),
        target: RecurRef(0),
        captures: vec![LocalRef(0)],
        asynchronous: true,
    }
}

fn mk_proto_method() -> ProtocolMethod {
    ProtocolMethod {
        global: GlobalRef::Own(0),
        key: "pm_key".to_owned(),
        arities: vec![1, 2],
        variadic: Some(3),
    }
}

fn mk_view() -> RegistrationView {
    RegistrationView {
        own_globals: 1,
        added: vec![AddedGlobal {
            namespace: "synth.ns".to_owned(),
            name: "added1".to_owned(),
            flags: GlobalFlags {
                type_descriptor: true,
                declared: true,
                constant: false,
                define: true,
                boolean_tag: false,
            },
        }],
        reader_context: Some(ReaderContext {
            aliases: vec![("a".to_owned(), "b".to_owned())],
            refers: vec![("x".to_owned(), "y".to_owned(), "z".to_owned())],
            excludes: vec!["map".to_owned()],
            macros: vec!["m1".to_owned()],
        }),
    }
}

fn mk_code() -> RelocatableCode {
    RelocatableCode {
        text: "globalThis.__lightCompilerTest(0)".to_owned(),
        units: vec![((31, 32), UnitRef(0))],
    }
}

fn mk_rich_datum() -> Datum {
    let lone = vec![65u16, 0xd83d, 0xde00, 0xd800];
    let meta = Datum {
        kind: DatumKind::Collection {
            kind: CollectionKind::Map,
            children: vec![
                Datum {
                    kind: DatumKind::Keyword(Some(u16_of("ns")), u16_of("k")),
                    metadata: None,
                },
                Datum {
                    kind: DatumKind::Boolean(true),
                    metadata: None,
                },
            ],
        },
        metadata: None,
    };
    Datum {
        kind: DatumKind::Collection {
            kind: CollectionKind::Vector,
            children: vec![
                Datum { kind: DatumKind::Nil, metadata: None },
                Datum { kind: DatumKind::Boolean(false), metadata: None },
                Datum { kind: DatumKind::Integer(-123_456_789), metadata: None },
                Datum { kind: DatumKind::Double(-0.0), metadata: None },
                Datum { kind: DatumKind::Ratio { numerator: -3, denominator: 7 }, metadata: None },
                Datum { kind: DatumKind::Character(0x03bb), metadata: None },
                Datum { kind: DatumKind::String(lone), metadata: None },
                Datum { kind: DatumKind::Symbol(None, u16_of("sym")), metadata: None },
                Datum {
                    kind: DatumKind::CompilerLiteral {
                        kind: CompilerLiteralKind::Regex,
                        payload: Box::new(Datum {
                            kind: DatumKind::String(u16_of("^a+$")),
                            metadata: None,
                        }),
                    },
                    metadata: None,
                },
            ],
        },
        metadata: Some(Box::new(meta)),
    }
}

fn mk_expr(kind: ExprKind, idx: u32) -> Expr {
    let context = match idx % 3 {
        0 => ExprContext::Value,
        1 => ExprContext::Discard,
        _ => ExprContext::Return,
    };
    Expr {
        kind,
        span: (0, 1),
        context,
        source: SourceRef::Own,
        compile_half: (idx % 2) == 1,
    }
}

fn push_datum_compact(out: &mut String, d: &Datum) {
    if let Some(m) = &d.metadata {
        out.push('^');
        push_datum_compact(out, m);
        out.push(' ');
    }
    let push_opt = |out: &mut String, ns: &Option<Vec<u16>>, nm: &[u16]| {
        if let Some(nsu) = ns {
            out.push_str(&String::from_utf16_lossy(nsu));
            out.push('/');
        }
        out.push_str(&String::from_utf16_lossy(nm));
    };
    match &d.kind {
        DatumKind::Nil => out.push_str("nil"),
        DatumKind::Boolean(v) => out.push_str(if *v { "true" } else { "false" }),
        DatumKind::Integer(v) => write!(out, "{v}").unwrap(),
        DatumKind::Double(v) => write!(out, "f64:{:016x}", v.to_bits()).unwrap(),
        DatumKind::Ratio { numerator, denominator } => write!(out, "{numerator}/{denominator}").unwrap(),
        DatumKind::Character(v) => write!(out, "\\u{v:04x}").unwrap(),
        DatumKind::String(u) => write!(out, "str({}):{}", u.len(), String::from_utf16_lossy(u)).unwrap(),
        DatumKind::Symbol(ns, nm) => push_opt(out, ns, nm),
        DatumKind::Keyword(ns, nm) => {
            out.push(':');
            push_opt(out, ns, nm);
        }
        DatumKind::Collection { kind, children } => {
            let (open, close) = match kind {
                CollectionKind::List => ("(", ")"),
                CollectionKind::AnonymousFn => ("#(", ")"),
                CollectionKind::Vector => ("[", "]"),
                CollectionKind::Map => ("{", "}"),
                CollectionKind::Set => ("#{", "}"),
            };
            out.push_str(open);
            for (i, ch) in children.iter().enumerate() {
                if i > 0 { out.push(' '); }
                push_datum_compact(out, ch);
            }
            out.push_str(close);
        }
        DatumKind::CompilerLiteral { kind, payload } => {
            write!(out, "#light-cljs/{kind:?} ").unwrap();
            push_datum_compact(out, payload);
        }
    }
}

fn describe_summary(a: &NamespaceArtifact) -> String {
    let mut out = String::new();
    let h = &a.header;
    write!(
        out,
        "ns={} path={} len={} ext={:?} rc={} entry={} root={} pol={},{},{:?}",
        h.namespace,
        h.path,
        h.source_length,
        h.extension,
        h.reader_conditionals as u8,
        h.entry as u8,
        h.root.0,
        h.policy.warning_mode as u8,
        h.policy.checked_arrays as u8,
        h.policy.array_checks
    )
    .unwrap();
    if let Some(hf) = &h.compile_half {
        write!(out, " half={}:{}:{:?}", hf.path, hf.source_length, hf.extension).unwrap();
    }
    if let Some(sn) = &h.source_name {
        write!(out, " sname={sn}").unwrap();
    }
    out.push('\n');
    let d = &a.declarations;
    writeln!(
        out,
        "decl globals={} protos={} recc={} fields={} tm={} mfn={} macros={} aliases={} reqs={} refers={} excl={} jsref={} imp={} ren={} nsimp={} lazy={}",
        d.globals.len(),
        d.protocols.len(),
        d.record_constructors.len(),
        d.field_bindings.len(),
        d.type_methods.len(),
        d.macro_functions.len(),
        d.macros.len(),
        d.aliases.len(),
        d.requires.len(),
        d.refers.len(),
        d.excludes.len(),
        d.js_refers.len(),
        d.imports.len(),
        d.renames.len(),
        d.namespace_imports.len(),
        d.lazy_targets.len()
    )
    .unwrap();
    for m in &d.macros {
        write!(out, "macro {} gen={} meta=", m.name, m.generation).unwrap();
        push_datum_compact(&mut out, &m.metadata);
        out.push('\n');
    }
    if let Some(ns) = &d.namespace_symbol {
        out.push_str("nssym=");
        push_datum_compact(&mut out, ns);
        out.push('\n');
    }
    if let Some(nd) = &d.namespace_doc {
        out.push_str("nsdoc=");
        push_datum_compact(&mut out, nd);
        out.push('\n');
    }
    writeln!(
        out,
        "ir exprs={} locals={} recurs={} strings={} names={} jsg={}",
        a.ir.exprs.len(),
        a.ir.locals.len(),
        a.ir.recur_targets.len(),
        a.ir.strings.len(),
        a.ir.named_literals.len(),
        a.ir.js_globals.len()
    )
    .unwrap();
    writeln!(
        out,
        "patches={} units={} regs={} warns={} exps={} refns={} refg={} reg={}",
        a.patches.len(),
        a.units.units.len(),
        a.units.registrations.len(),
        a.diagnostics.warnings.len(),
        a.diagnostics.expansions.len(),
        a.references.namespaces.len(),
        a.references.globals.len(),
        a.registry.len()
    )
    .unwrap();
    if let Some(b) = &a.bodies {
        writeln!(
            out,
            "bodies exprs={} declg={} patches={} ph={} charges={}",
            b.ir.exprs.len(),
            b.declarations.globals.len(),
            b.patches.len(),
            b.placeholders.len(),
            b.charges.len()
        )
        .unwrap();
    }
    out
}

fn build_synthetic() -> (NamespaceArtifact, ManifestFields) {
    let e = ExprRef(0);
    let l = LocalRef(0);
    let r = RecurRef(0);
    let s = StringRef(0);
    let s1 = StringRef(1);
    let n = NamedRef(0);
    let u = UnitRef(0);
    let last_core = CoreFnId::ALL[CoreFnId::ALL.len() - 1];
    let kinds = vec![
        ExprKind::Nil,
        ExprKind::Bool(true),
        ExprKind::Number(-3.25),
        ExprKind::String(s),
        ExprKind::ReaderLiteral { kind: CompilerLiteralKind::BigInteger, items: vec![e], quoted: true },
        ExprKind::DefinitionTest { value: e, unit: u },
        ExprKind::WithMeta { value: e, metadata: e },
        ExprKind::Var { definition: true, value: e, symbol: n, metadata: Some(VarMetadata::Expr(e)) },
        ExprKind::Keyword(n),
        ExprKind::Symbol(n),
        ExprKind::List(vec![e, e]),
        ExprKind::Vector(vec![e]),
        ExprKind::Map(vec![e, e]),
        ExprKind::Set(vec![]),
        ExprKind::LiteralMap(vec![e, e]),
        ExprKind::LiteralSet(vec![e]),
        ExprKind::CoreFn(last_core),
        ExprKind::Local(l),
        ExprKind::Global(GlobalRef::Own(0)),
        ExprKind::JsGlobal(JsGlobalRef(0)),
        ExprKind::ThisAs { binding: l, body: e },
        ExprKind::JsArguments,
        ExprKind::JsTemplate { segments: vec!["a".into(), "b".into()], args: vec![e] },
        ExprKind::JsIndex { receiver: e, indices: vec![e] },
        ExprKind::JsDelete { receiver: e, key: e },
        ExprKind::QualifiedMethod { class: e, method: Some("foo".into()) },
        ExprKind::CopyArguments(e),
        ExprKind::DefProtocol { global: GlobalRef::Own(0), methods: vec![mk_proto_method()], via_metadata: true },
        ExprKind::ProtocolPredicate { protocol: e, value: e, key: "P".into(), direct: false },
        ExprKind::ExtendType { instance: true, return_target: false, target: e, methods: vec![(MethodDispatch::Protocol("p".into()), mk_fn_method())] },
        ExprKind::Reify { metadata: Some(e), captures: vec![l], methods: vec![(MethodDispatch::Builtin("toString".into()), mk_fn_method())] },
        ExprKind::DefType {
            record: true,
            global: GlobalRef::External(0),
            methods: vec![],
            layout: Box::new(TypeLayout {
                constructor: Some(GlobalRef::Own(0)),
                body: Some(e),
                masks: Some(e),
                map_constructor: Some(GlobalRef::External(0)),
                fields: vec!["f1".into()],
                mutable: true,
            }),
        },
        ExprKind::Construct { callee: e, args: vec![e] },
        ExprKind::Assert { test: e, message: Some(e), form: s },
        ExprKind::Def { global: GlobalRef::Own(0), init: Some(e), test: Some(e), once: true },
        ExprKind::SetGlobal { target: e, value: e },
        ExprKind::Binding { bindings: vec![(e, e)], body: e },
        ExprKind::WithOutStr(e),
        ExprKind::Exists(e),
        ExprKind::Loadable { target: LazyRef(0), class: e },
        ExprKind::LoadableType,
        ExprKind::BindingExists(e),
        ExprKind::BooleanHint(e),
        ExprKind::Property { receiver: e, property: "len".into() },
        ExprKind::MethodCall { receiver: e, method: "push".into(), args: vec![e] },
        ExprKind::If { test: e, yes: e, no: e },
        ExprKind::Do(vec![e]),
        ExprKind::Let { bindings: vec![(l, e)], body: e },
        ExprKind::LetFn { bindings: vec![(l, e)], body: e },
        ExprKind::Loop { target: r, bindings: vec![(l, e)], body: e },
        ExprKind::Recur { target: r, args: vec![e] },
        ExprKind::Throw(e),
        ExprKind::Await(e),
        ExprKind::Try { body: e, catches: vec![CatchClause { class: Some(e), binding: l, body: e }], finally: Some(e) },
        ExprKind::Case { strict: true, keyword_tests: false, test: e, branches: vec![(e, e)], default: Some(e) },
        ExprKind::Fn { name: Some(l), methods: vec![mk_fn_method()] },
        ExprKind::Call { callee: e, args: vec![e] },
        ExprKind::InstanceOf { class: e, value: e },
        ExprKind::NamespaceView { namespace: s1, value: e },
        ExprKind::Var { definition: false, value: e, symbol: n, metadata: Some(VarMetadata::Global(GlobalRef::External(0))) },
        ExprKind::Var { definition: false, value: e, symbol: n, metadata: None },
    ];
    let exprs = kinds
        .into_iter()
        .enumerate()
        .map(|(i, k)| mk_expr(k, i as u32))
        .collect();
    let ir = SemanticIr {
        exprs,
        locals: vec![
            LocalBinding { name: "x".into(), span: (0, 1), source: SourceRef::Own },
            LocalBinding { name: "rest".into(), span: (1, 2), source: SourceRef::Namespace(0) },
        ],
        recur_targets: vec![RecurTarget {
            params: vec![l],
            protocol_impl: true,
            receiver_from_this: false,
            used: true,
            argument_slots: vec![Some(0), None],
        }],
        strings: vec![u16_of("hello"), u16_of("ns_v")],
        named_literals: vec![NamedLiteral { namespace: Some(s1), name: s }],
        js_globals: vec![vec!["Math".into(), "max".into()]],
    };
    let decls = Declarations {
        globals: vec![Global {
            namespace: "synth.ns".into(),
            name: "g0".into(),
            flags: GlobalFlags { type_descriptor: false, declared: true, constant: true, define: true, boolean_tag: true },
            metadata: Some(e),
            span: (0, 5),
            source: SourceRef::Own,
            private: Some(false),
            function: true,
            binding: Some(BindingKind::Value),
        }],
        protocols: vec![(GlobalRef::Own(0), vec![mk_proto_method()])],
        record_constructors: vec![GlobalRef::Own(0)],
        field_bindings: vec![(l, r, true)],
        type_methods: vec![r],
        macro_functions: vec![e],
        macros: vec![MacroDeclaration {
            name: "my-mac".into(),
            generation: 2,
            metadata: mk_rich_datum(),
            definition: Site { source: "src/synth/ns.cljc".into(), bytes: (0, 10) },
            code: mk_code(),
            view: mk_view(),
        }],
        aliases: vec![("s".into(), "clojure.string".into())],
        requires: vec!["dep.a".into()],
        refers: vec![("join".into(), "clojure.string".into(), "join".into())],
        excludes: vec!["get".into()],
        js_refers: vec![
            ("M".into(), JsRefer::Global("Math".into())),
            ("P".into(), JsRefer::Package("pkg-x".into(), Some("exp".into()))),
        ],
        reader_context: ReaderContext {
            aliases: vec![("s".into(), "clojure.string".into())],
            refers: vec![],
            excludes: vec!["get".into()],
            macros: vec!["my-mac".into()],
        },
        imports: vec![Import { namespace: "host.mod".into(), alias: Some("hm".into()), refers: vec!["Fn".into()] }],
        renames: vec![("m".into(), "dep.a".into(), "orig".into())],
        namespace_imports: vec![("Date".into(), "Date".into())],
        namespace_symbol: Some(Datum { kind: DatumKind::Symbol(None, u16_of("synth.ns")), metadata: None }),
        namespace_doc: Some(Datum { kind: DatumKind::String(u16_of("Synthetic doc")), metadata: None }),
        lazy_targets: vec![LazyTarget { site: ExprRef(39), namespace: "dep.a".into(), global: Some(GlobalRef::External(0)) }],
    };
    let bodies = Bodies {
        ir: SemanticIr {
            exprs: vec![Expr { kind: ExprKind::Nil, span: (0, 1), context: ExprContext::Return, source: SourceRef::Own, compile_half: false }],
            ..Default::default()
        },
        declarations: Declarations::default(),
        patches: vec![GlobalPatch {
            global: GlobalRef::External(0),
            flags: GlobalFlags { type_descriptor: false, declared: true, constant: false, define: false, boolean_tag: false },
            metadata: None,
        }],
        references: References {
            namespaces: vec!["dep.a".into()],
            globals: vec![ExternalGlobal { namespace: "dep.a".into(), name: "ext".into(), declared: true, private: None, function: false }],
        },
        placeholders: vec![(e, e)],
        charges: vec![UnitCharge {
            unit: u,
            warnings: 1,
            expansions: vec![ChargedExpansion { operator: Some("my-mac".into()), call: (0, 3), nodes: 4 }],
        }],
    };
    let units = DeferredUnits {
        units: vec![
            Unit { name: UnitName::Var("synth.ns/g0".into()), generation: 1, analyses: 2, emitted: true, code: mk_code(), view: mk_view(), extension_frontier: 1 },
            Unit { name: UnitName::Declaration, generation: 1, analyses: 1, emitted: false, code: RelocatableCode::default(), view: RegistrationView::default(), extension_frontier: 0 },
            Unit { name: UnitName::Test("g0 :test#2".into()), generation: 1, analyses: 1, emitted: false, code: RelocatableCode::default(), view: RegistrationView::default(), extension_frontier: 0 },
        ],
        registrations: vec![
            Registration::Root { name: "synth.ns/g0".into(), unit: Some(u), test: Some(UnitRef(2)), once: true, location: "src/synth/ns.cljs:1:1".into() },
            Registration::Bundle {
                products: vec!["synth.ns/g0".into()],
                unit: UnitRef(1),
                extensions: vec![
                    Extension { protocol: "P".into(), selector: Some("s".into()), identity: ExtensionIdentity::Method(7) },
                    Extension { protocol: "Q".into(), selector: None, identity: ExtensionIdentity::Text("k".into()) },
                ],
                once: false,
                group: true,
                location: "src/synth/ns.cljs:2:1".into(),
            },
        ],
    };
    let diagnostics = Diagnostics {
        warnings: vec![Warning { kind: "undeclared-var".into(), message: "oops".into(), span: (0, 4), source: SourceRef::Own, compile_half: true }],
        expansions: vec![MacroExpansion {
            macro_namespace: "dep.a".into(),
            name: "mac".into(),
            generation: 1,
            call: (0, 3),
            source: SourceRef::Namespace(0),
            definition: Site { source: "src/dep/a.cljc".into(), bytes: (0, 9) },
        }],
    };
    let art = NamespaceArtifact {
        header: Header {
            namespace: "synth.ns".into(),
            path: "src/synth/ns.cljs".into(),
            source_length: 120,
            extension: SourceExtension::Lcljs,
            reader_conditionals: true,
            compile_half: Some(Box::new(CompileHalfHeader { path: "src/synth/ns.cljc".into(), source_length: 40, extension: SourceExtension::Cljc })),
            source_name: Some("synth/ns.cljs".into()),
            entry: false,
            root: e,
            policy: AnalysisPolicy { warning_mode: true, checked_arrays: true, array_checks: ArrayChecks::Warn },
        },
        declarations: decls,
        ir,
        patches: vec![GlobalPatch {
            global: GlobalRef::Own(0),
            flags: GlobalFlags { type_descriptor: false, declared: true, constant: false, define: true, boolean_tag: false },
            metadata: Some(e),
        }],
        units,
        diagnostics,
        references: References {
            namespaces: vec!["dep.a".into()],
            globals: vec![ExternalGlobal { namespace: "dep.a".into(), name: "ext".into(), declared: true, private: Some(true), function: true }],
        },
        names: GeneratedNames {
            from: Counters { syntax_quote: 1, anonymous: 2, binding: 3, destructure: 4 },
            to: Counters { syntax_quote: 5, anonymous: 6, binding: 7, destructure: 8 },
            gensym_to: 9,
            gensyms: vec![u16_of("G__9")],
        },
        accounting: Some(Accounting {
            expansions: 3, generated_nodes: 10, node_peak: 12, macro_depth: 1, analysis_depth: 2, unit_depth: 1, conversion_peak: 5,
        }),
        registry: vec![
            RegistryEntry { namespace: "synth.ns".into(), registered: false, unit: None },
            RegistryEntry { namespace: "dep.a".into(), registered: true, unit: Some(UnitDispatch::Definition) },
            RegistryEntry { namespace: "dep.b".into(), registered: true, unit: Some(UnitDispatch::Bundle) },
            RegistryEntry { namespace: "dep.c".into(), registered: true, unit: Some(UnitDispatch::Coordinator) },
        ],
        bodies: Some(Box::new(bodies)),
        live: Live::default(),
    };
    let mut components = [[0u8; 32]; 8];
    for (i, c) in components.iter_mut().enumerate() {
        *c = d_pat((i + 10) as u8);
    }
    let fields = ManifestFields {
        front_end_key: FrontEndKey {
            digest: d_pat(1),
            components,
            dependencies: vec![DependencyKey { namespace: "dep.a".into(), kinds: 3, key: d_pat(40) }],
        },
        emission_key: d_pat(2),
        dependencies: vec![Dependency { namespace: "dep.a".into(), kinds: 5 }],
        inputs: vec![
            ExternalInput::Resource(ResourceDependency {
                path: "res.edn".into(),
                candidates: vec![Candidate { path: "src/res.edn".into(), present: true }],
                found: Some(ResolvedResource { identity: Some("id1".into()), sha256: d_pat(50), bytes: 12 }),
                stable: true,
            }),
            ExternalInput::Resource(ResourceDependency {
                path: "res2.edn".into(),
                candidates: vec![],
                found: Some(ResolvedResource { identity: None, sha256: d_pat(51), bytes: 0 }),
                stable: false,
            }),
            ExternalInput::Resource(ResourceDependency { path: "missing.edn".into(), candidates: vec![], found: None, stable: true }),
            ExternalInput::Namespace("dep.a".into()),
            ExternalInput::Provider { token: "tok".into(), fingerprint: "fp".into() },
            ExternalInput::Configuration { sha256: d_pat(52) },
            ExternalInput::View(BroadView::Namespaces),
            ExternalInput::View(BroadView::Declarations),
            ExternalInput::View(BroadView::Config),
        ],
        coarse: true,
        declarations: Some(DeclarationView { interface: d_pat(60), prefix: Some(d_pat(61)) }),
        absent: vec!["ghost.ns".into()],
        no_cache: true,
        always: false,
    };
    (art, fields)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("synthetic") => {
            let out_path = &args[2];
            let (art, fields) = build_synthetic();
            let depth = art.validate_with_depth().expect("validate");
            let bytes = artifact_codec::encode(&art, &fields).expect("encode");
            fs::write(out_path, &bytes).expect("write");
            let lim = DecodeLimits::default();
            let (m, art2) = artifact_codec::decode(&bytes, &lim, &|| false).expect("decode");
            let re = artifact_codec::encode(&art2, &m.fields).expect("reencode");
            let re_eq = u8::from(re == bytes);
            print!(
                "len={} sha={} depth={depth} re_eq={re_eq}\n{}",
                bytes.len(),
                sha256::hex(&sha256::digest(&bytes)),
                describe_summary(&art2)
            );
        }
        Some("inspect") => {
            let bytes = fs::read(&args[2]).expect("read");
            let lim = DecodeLimits::default();
            let me = artifact_codec::manifest_end(&bytes).unwrap_or(0);
            let m = artifact_codec::read_manifest_prefix(&bytes[..me as usize], bytes.len() as u64, &lim).expect("manifest_prefix");
            let (m2, art) = artifact_codec::decode(&bytes, &lim, &|| false).expect("decode");
            let depth = art.validate_with_depth().expect("validate");
            let re = artifact_codec::encode(&art, &m2.fields).expect("reencode");
            let byte_eq = u8::from(re == bytes);
            print!(
                "me={me} len={} re_len={} byte_eq={byte_eq} depth={depth} sha={} mns={}\n{}",
                bytes.len(),
                re.len(),
                sha256::hex(&sha256::digest(&bytes)),
                m.namespace,
                describe_summary(&art)
            );
        }
        Some("errors") => {
            let errs = [
                DecodeError::BadMagic,
                DecodeError::Version(15),
                DecodeError::ByteOrder,
                DecodeError::Truncated("header"),
                DecodeError::Limit { what: "entries", value: 9, limit: 4 },
                DecodeError::Layout("sections out of order"),
                DecodeError::Integrity("manifest"),
                DecodeError::Tag { what: "datum", tag: 99 },
                DecodeError::Index { what: "string", index: 5, len: 2 },
                DecodeError::Overflow("ir"),
                DecodeError::Text("strings"),
                DecodeError::TooDeep(1024),
                DecodeError::Trailing("sections"),
                DecodeError::CoreTable,
                DecodeError::Cancelled,
                DecodeError::Invalid("expression 0 contains itself".into()),
            ];
            for (i, e) in errs.iter().enumerate() {
                println!("err {i} {e}");
            }
        }
        Some("bench") => {
            let blobs: Vec<Vec<u8>> = args[2..].iter().map(|p| fs::read(p).expect("read")).collect();
            let lim = DecodeLimits::default();
            for _ in 0..20 {
                for b in &blobs {
                    let _ = artifact_codec::decode(b, &lim, &|| false).expect("decode");
                }
            }
            let mut best_dec = u128::MAX;
            let mut chk_dec = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                let mut s = 0u64;
                for _ in 0..20 {
                    for b in &blobs {
                        let (_, art) = artifact_codec::decode(b, &lim, &|| false).expect("decode");
                        s = s.wrapping_add(art.ir.exprs.len() as u64);
                    }
                }
                let dt = t0.elapsed().as_nanos();
                chk_dec = s;
                best_dec = best_dec.min(dt);
            }
            let decoded: Vec<_> = blobs.iter().map(|b| artifact_codec::decode(b, &lim, &|| false).expect("decode")).collect();
            let mut best_enc = u128::MAX;
            let mut chk_enc = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                let mut s = 0u64;
                for _ in 0..20 {
                    for (m, a) in &decoded {
                        let bs = artifact_codec::encode(a, &m.fields).expect("encode");
                        s = s.wrapping_add(fnv_bytes(&bs));
                    }
                }
                let dt = t0.elapsed().as_nanos();
                chk_enc = s;
                best_enc = best_enc.min(dt);
            }
            println!("bench artifact-decode ms={:.3} checksum={chk_dec}", best_dec as f64 / 1_000_000.0);
            println!("bench artifact-encode ms={:.3} checksum={chk_enc}", best_enc as f64 / 1_000_000.0);
        }
        _ => {
            eprintln!("usage: blood_stage6h3_oracle <synthetic OUT|inspect IN|errors|bench FILES...>");
            std::process::exit(2);
        }
    }
}
