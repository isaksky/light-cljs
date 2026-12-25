use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};
use std::time::Instant;

use light_cljs::compiler_data::{
    CompilerLiteralKind, Datum, DatumKind, Form, FormId, FormKind, Name, Origin, Source,
};
use light_cljs::compiler_names::{core_macro, is_declaration_macro, is_definition_macro};
use light_cljs::compiler_reader::{
    BindingId, BindingKind, NamespaceView, ReaderWarning, ResolvedBinding, core_metadata,
    lower_form, select_cljs_with_warnings,
};
use light_cljs::value_hash;
use light_cljs::{
    AnalysisErrorKind, CollectionKind, NodeKind, NumberKind, Parser, PrefixKind, StringValue,
    SymbolicValue, SyntaxTree,
};

fn push_node_kind(out: &mut String, kind: &NodeKind) {
    match kind {
        NodeKind::Nil => out.push_str("Nil"),
        NodeKind::Boolean(b) => out.push_str(if *b { "Boolean(true)" } else { "Boolean(false)" }),
        NodeKind::Symbol => out.push_str("Symbol"),
        NodeKind::Keyword { auto_resolve } => out.push_str(if *auto_resolve {
            "Keyword(auto)"
        } else {
            "Keyword(plain)"
        }),
        NodeKind::Number(nk) => match nk {
            NumberKind::Integer => out.push_str("Number(Integer)"),
            NumberKind::BigInteger => out.push_str("Number(BigInteger)"),
            NumberKind::Float => out.push_str("Number(Float)"),
            NumberKind::Decimal => out.push_str("Number(Decimal)"),
            NumberKind::Ratio => out.push_str("Number(Ratio)"),
        },
        NodeKind::String(sv) => match sv {
            StringValue::Source(sp) => {
                let _ = write!(out, "String(Source:{}..{})", sp.start, sp.end);
            }
            StringValue::Decoded(units) => {
                out.push_str("String(Decoded:");
                for (i, u) in units.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    let _ = write!(out, "{u}");
                }
                out.push(')');
            }
        },
        NodeKind::Regex => out.push_str("Regex"),
        NodeKind::Character(ch) => {
            let _ = write!(out, "Character({})", *ch as u32);
        }
        NodeKind::SymbolicValue(sv) => match sv {
            SymbolicValue::Infinity => out.push_str("SymbolicValue(Inf)"),
            SymbolicValue::NegativeInfinity => out.push_str("SymbolicValue(-Inf)"),
            SymbolicValue::NaN => out.push_str("SymbolicValue(NaN)"),
        },
        NodeKind::Collection { kind, children } => {
            out.push_str("Collection(");
            match kind {
                CollectionKind::List => out.push_str("List"),
                CollectionKind::Vector => out.push_str("Vector"),
                CollectionKind::Map => out.push_str("Map"),
                CollectionKind::Set => out.push_str("Set"),
                CollectionKind::AnonymousFn => out.push_str("AnonymousFn"),
            }
            out.push_str(":[");
            for (i, cid) in children.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}", cid.0);
            }
            out.push_str("])");
        }
        NodeKind::Prefix { kind, form } => {
            out.push_str("Prefix(");
            match kind {
                PrefixKind::Quote => out.push_str("Quote"),
                PrefixKind::SyntaxQuote => out.push_str("SyntaxQuote"),
                PrefixKind::Unquote => out.push_str("Unquote"),
                PrefixKind::UnquoteSplicing => out.push_str("UnquoteSplicing"),
                PrefixKind::Deref => out.push_str("Deref"),
                PrefixKind::VarQuote => out.push_str("VarQuote"),
            }
            let _ = write!(out, ":{})", form.0);
        }
        NodeKind::Metadata { metadata, target } => {
            let _ = write!(out, "Metadata({},{})", metadata.0, target.0);
        }
        NodeKind::Discard { form } => {
            let _ = write!(out, "Discard({})", form.0);
        }
        NodeKind::ReadEval { form } => {
            let _ = write!(out, "ReadEval({})", form.0);
        }
        NodeKind::Tagged { tag, form } => {
            let _ = write!(out, "Tagged({},{})", tag.0, form.0);
        }
        NodeKind::Conditional { splicing, branches } => {
            let _ = write!(
                out,
                "Conditional({},{})",
                if *splicing { "splicing" } else { "plain" },
                branches.0
            );
        }
        NodeKind::NamespacedMap {
            auto_resolve,
            namespace,
            map,
        } => {
            let _ = write!(
                out,
                "NamespacedMap({},{}..{},{})",
                if *auto_resolve { "auto" } else { "plain" },
                namespace.start,
                namespace.end,
                map.0
            );
        }
        NodeKind::Argument { rest, index } => {
            out.push_str(if *rest {
                "Argument(rest,"
            } else {
                "Argument(pos,"
            });
            match index {
                Some(id) => {
                    let _ = write!(out, "{}", id.0);
                }
                None => out.push_str("none"),
            }
            out.push(')');
        }
    }
}

fn push_u16_vec(out: &mut String, units: &[u16]) {
    out.push('[');
    for (i, u) in units.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{u}");
    }
    out.push(']');
}

fn push_name(out: &mut String, name: &Name) {
    match name.namespace() {
        Some(ns) => {
            push_u16_vec(out, ns);
            out.push('/');
        }
        None => out.push_str("-/"),
    }
    push_u16_vec(out, name.name());
}

fn push_origin(out: &mut String, origin: &Origin) {
    match origin {
        Origin::Source => out.push_str("Source"),
        Origin::SuppliedData => out.push_str("SuppliedData"),
        Origin::MacroExpansion(n) => {
            out.push_str("MacroExpansion(");
            push_name(out, n);
            out.push(')');
        }
        Origin::Quote => out.push_str("Quote"),
        Origin::SyntaxQuote => out.push_str("SyntaxQuote"),
        Origin::Unquote => out.push_str("Unquote"),
        Origin::UnquoteSplicing => out.push_str("UnquoteSplicing"),
        Origin::Deref => out.push_str("Deref"),
        Origin::VarQuote => out.push_str("VarQuote"),
        Origin::Metadata => out.push_str("Metadata"),
        Origin::AnonymousFunction => out.push_str("AnonymousFunction"),
        Origin::AnonymousArgument => out.push_str("AnonymousArgument"),
        Origin::ReadEval => out.push_str("ReadEval"),
        Origin::DataReader(n) => {
            out.push_str("DataReader(");
            push_name(out, n);
            out.push(')');
        }
    }
}

fn push_lit_kind(out: &mut String, kind: CompilerLiteralKind) {
    match kind {
        CompilerLiteralKind::BigInteger => out.push_str("BigInteger"),
        CompilerLiteralKind::Regex => out.push_str("Regex"),
        CompilerLiteralKind::Instant => out.push_str("Instant"),
        CompilerLiteralKind::Uuid => out.push_str("Uuid"),
        CompilerLiteralKind::JsArray => out.push_str("JsArray"),
        CompilerLiteralKind::JsObject => out.push_str("JsObject"),
        CompilerLiteralKind::Queue => out.push_str("Queue"),
    }
}

fn push_datum(out: &mut String, datum: &Datum) {
    match datum.kind() {
        DatumKind::Nil => out.push_str("Nil"),
        DatumKind::Boolean(b) => out.push_str(if *b { "Bool(true)" } else { "Bool(false)" }),
        DatumKind::Integer(v) => {
            let _ = write!(out, "Int({v})");
        }
        DatumKind::Double(v) => {
            // Canonicalize NaN payload bits so Rust and Blood match cleanly.
            let bits = if v.is_nan() {
                f64::NAN.to_bits()
            } else {
                v.to_bits()
            };
            let _ = write!(out, "F64({bits:016x})");
        }
        DatumKind::Ratio {
            numerator,
            denominator,
        } => {
            let _ = write!(out, "Ratio({numerator}/{denominator})");
        }
        DatumKind::Character(c) => {
            let _ = write!(out, "Char({c})");
        }
        DatumKind::String(u) => {
            out.push_str("Str(");
            push_u16_vec(out, u);
            out.push(')');
        }
        DatumKind::Symbol(n) => {
            out.push_str("Sym(");
            push_name(out, n);
            out.push(')');
        }
        DatumKind::Keyword(n) => {
            out.push_str("Kw(");
            push_name(out, n);
            out.push(')');
        }
        DatumKind::Collection { kind, children } => {
            let tag = match kind {
                CollectionKind::List => "List",
                CollectionKind::Vector => "Vec",
                CollectionKind::Map => "Map",
                CollectionKind::Set => "Set",
                CollectionKind::AnonymousFn => "AnonFn",
            };
            let _ = write!(out, "{tag}[");
            for (i, child) in children.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                push_datum(out, child);
            }
            out.push(']');
        }
        DatumKind::CompilerLiteral { kind, payload } => {
            out.push_str("Lit(");
            push_lit_kind(out, *kind);
            out.push(',');
            push_datum(out, payload);
            out.push(')');
        }
    }
    if let Some(m) = datum.metadata() {
        out.push('^');
        push_datum(out, &m);
    }
}

fn push_form_tree(out: &mut String, form: &Form, id: FormId, indent: usize) {
    let f = form.at(id).unwrap();
    let node = f.node();
    let sp = f.span().bytes();
    for _ in 0..indent {
        out.push(' ');
    }
    let kind_str = match &node.kind {
        FormKind::Scalar => "S",
        FormKind::Collection {
            kind: CollectionKind::List,
            ..
        } => "L",
        FormKind::Collection {
            kind: CollectionKind::Vector,
            ..
        } => "V",
        FormKind::Collection {
            kind: CollectionKind::Map,
            ..
        } => "M",
        FormKind::Collection {
            kind: CollectionKind::Set,
            ..
        } => "T",
        FormKind::Collection {
            kind: CollectionKind::AnonymousFn,
            ..
        } => "A",
    };
    let _ = write!(out, "{kind_str} {}..{} ", sp.start, sp.end);
    push_origin(out, &node.origin);
    out.push(' ');
    push_datum(out, &f.data());
    out.push('\n');
    if let Some(m) = node.metadata {
        for _ in 0..indent {
            out.push(' ');
        }
        out.push_str(" META:\n");
        push_form_tree(out, form, m, indent + 2);
    }
    if let FormKind::Collection { children, .. } = &node.kind {
        for &child in children.iter() {
            push_form_tree(out, form, child, indent + 2);
        }
    }
}

fn parse_with_discards(source: &str) -> Result<(SyntaxTree, Vec<light_cljs::NodeId>), String> {
    let mut parser = Parser::new(source).retaining_discards();
    let mut roots = Vec::new();
    while let Some(id) = parser
        .read_form()
        .map_err(|e| format!("PARSE_ERR {:?} {}..{}", e.kind, e.span.start, e.span.end))?
    {
        roots.push(id);
    }
    let discards = parser.discarded().to_vec();
    let tree = SyntaxTree {
        nodes: parser.into_nodes(),
        roots,
    };
    Ok((tree, discards))
}

fn dump_select(out: &mut String, source: &str) {
    let (mut tree, mut discards) = match parse_with_discards(source) {
        Ok(v) => v,
        Err(msg) => {
            let _ = writeln!(out, "{msg}");
            return;
        }
    };
    let mut warnings: Vec<ReaderWarning> = Vec::new();
    match select_cljs_with_warnings(source, &mut tree, &mut discards, Some(&mut warnings)) {
        Ok(()) => {
            out.push_str("OK roots=[");
            for (i, r) in tree.roots.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}", r.0);
            }
            out.push_str("] discards=[");
            for (i, d) in discards.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}", d.0);
            }
            let _ = writeln!(out, "] nodes={} warnings={}", tree.nodes.len(), warnings.len());
            for (i, node) in tree.nodes.iter().enumerate() {
                let _ = write!(out, "{i} ");
                push_node_kind(out, &node.kind);
                let _ = writeln!(out, " {}..{}", node.span.start, node.span.end);
            }
            for w in warnings {
                let _ = writeln!(
                    out,
                    "WARN {} {}..{} {}",
                    w.kind, w.span.start, w.span.end, w.message
                );
            }
        }
        Err(e) => {
            let msg = match e.kind {
                AnalysisErrorKind::InvalidForm(m) => m,
                _ => "other",
            };
            let _ = writeln!(out, "SEL_ERR {}..{} {msg}", e.span.start, e.span.end);
        }
    }
}

fn make_ctx_view(source: &Source) -> NamespaceView {
    let mut view = NamespaceView::new("definition", source);
    view.aliases
        .insert(Name::new(None, "a"), Name::new(None, "library"));
    view.refers
        .insert(Name::new(None, "r"), Name::new(Some("other"), "r"));
    view.excludes.insert(Name::new(None, "+"));
    view.bindings.insert(
        Name::new(None, "same"),
        ResolvedBinding {
            id: BindingId(7),
            kind: BindingKind::Macro,
            name: Name::new(Some("definition"), "same"),
        },
    );
    view
}

fn dump_lower(out: &mut String, name: &str, text: &str, use_ctx: bool) {
    let source = Source::new(name, text);
    let (mut tree, mut discards) = match parse_with_discards(source.text()) {
        Ok(v) => v,
        Err(msg) => {
            let _ = writeln!(out, "{msg}");
            return;
        }
    };
    let mut warnings: Vec<ReaderWarning> = Vec::new();
    if let Err(e) =
        select_cljs_with_warnings(source.text(), &mut tree, &mut discards, Some(&mut warnings))
    {
        let msg = match e.kind {
            AnalysisErrorKind::InvalidForm(m) => m,
            _ => "other",
        };
        let _ = writeln!(out, "SEL_ERR {}..{} {msg}", e.span.start, e.span.end);
        return;
    }
    let view = if use_ctx {
        make_ctx_view(&source)
    } else {
        NamespaceView::new("cljs.user", &source)
    };
    let _ = writeln!(out, "LOWER roots={}", tree.roots.len());
    for (ri, &root) in tree.roots.iter().enumerate() {
        match lower_form(&source, &tree, root, &view, &discards) {
            Ok(form) => {
                let _ = writeln!(out, "ROOT {ri}");
                push_form_tree(out, &form, form.id(), 0);
            }
            Err(e) => {
                let rel = match e.related {
                    Some(r) => format!("{}..{}", r.bytes().start, r.bytes().end),
                    None => "none".into(),
                };
                let _ = writeln!(
                    out,
                    "READ_ERR {ri} {}..{} {rel} {}",
                    e.span.bytes().start,
                    e.span.bytes().end,
                    e.message
                );
            }
        }
    }
}

fn dump_hashes(out: &mut String) {
    let utf16 = |s: &str| -> Vec<u16> { s.encode_utf16().collect() };
    for s in [
        "",
        "a",
        "abc",
        "Aa",
        "BB",
        "cljs.core",
        "\u{1F600}",
        "00000000-0000-0000-0000-00000000000a",
    ] {
        let _ = writeln!(out, "str {s:?} {}", value_hash::string(&utf16(s)));
    }
    let _ = writeln!(out, "str_lone_d800 {}", value_hash::string(&[0xD800]));
    for v in [
        0.0f64,
        -0.0,
        1.0,
        -5.0,
        1.5,
        0.1,
        1e300,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        9_007_199_254_740_991.0,
        9_007_199_254_740_992.0,
        2_147_483_647.0,
        2_147_483_648.0,
        -2_147_483_648.0,
        4_294_967_296.0,
    ] {
        let _ = writeln!(out, "num {:016x} {}", v.to_bits(), value_hash::number(v));
    }
    let _ = writeln!(out, "bool_t {}", value_hash::boolean(true));
    let _ = writeln!(out, "bool_f {}", value_hash::boolean(false));
    for (ns, name) in [
        (None, "a"),
        (None, "x"),
        (Some("a"), "b"),
        (Some("cljs.core"), "map"),
        (Some("foo"), "\u{1F600}"),
    ] {
        let nsu = ns.map(utf16);
        let nu = utf16(name);
        let _ = writeln!(
            out,
            "kw {:?}/{} {}",
            ns,
            name,
            value_hash::keyword(nsu.as_deref(), &nu)
        );
        let _ = writeln!(
            out,
            "sym {:?}/{} {}",
            ns,
            name,
            value_hash::symbol(nsu.as_deref(), &nu)
        );
    }
    let a = value_hash::keyword(None, &utf16("a"));
    let b = value_hash::keyword(None, &utf16("b"));
    let _ = writeln!(out, "ord_empty {}", value_hash::ordered([]));
    let _ = writeln!(
        out,
        "ord_12 {}",
        value_hash::ordered([value_hash::number(1.0), value_hash::number(2.0)])
    );
    let _ = writeln!(out, "unord_empty {}", value_hash::unordered([]));
    let _ = writeln!(
        out,
        "unord_12 {}",
        value_hash::unordered([value_hash::number(1.0), value_hash::number(2.0)])
    );
    let _ = writeln!(
        out,
        "map_a1 {}",
        value_hash::map([(a, value_hash::number(1.0))])
    );
    let _ = writeln!(
        out,
        "map_1a1b {}",
        value_hash::map([(value_hash::number(1.0), a), (value_hash::number(1.0), b)])
    );
    for name in [
        "let", "defn", "deftype", "defmacro", "delay", "await", "inc", "map", "bogus",
        "with-out-str", "cond->", "reify", "exists?",
    ] {
        let _ = writeln!(
            out,
            "name {name} cm={} dm={} defm={} meta={}",
            core_macro(name),
            is_declaration_macro(name),
            is_definition_macro("cljs.core", name),
            core_metadata(name).is_some()
        );
    }
    let source = Source::new("q.cljs", "");
    let view = make_ctx_view(&source);
    for (ns, name) in [
        (Some("a"), "x"),
        (None, "r"),
        (None, "+"),
        (None, "same"),
        (None, "inc"),
        (None, "Exception"),
        (None, "Foo."),
        (None, "local"),
        (Some("unknown"), "z"),
    ] {
        let q = view.qualify(&Name::new(ns, name));
        out.push_str("qual ");
        push_name(out, &q);
        out.push('\n');
    }
}

fn decode_hex(hex: &str) -> String {
    let bytes: Vec<u8> = hex
        .as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

fn bench_stage2(paths: &[String]) {
    let files: Vec<(String, String)> = paths
        .iter()
        .map(|p| (p.clone(), fs::read_to_string(p).unwrap()))
        .collect();
    let total_bytes: usize = files.iter().map(|(_, s)| s.len()).sum();
    let run_once = || -> (usize, usize) {
        let mut ok_forms = 0usize;
        let mut nodes = 0usize;
        for (name, text) in &files {
            let source = Source::new(name.as_str(), text.as_str());
            let Ok((mut tree, mut discards)) = parse_with_discards(source.text()) else {
                continue;
            };
            nodes += tree.nodes.len();
            let mut warnings = Vec::new();
            if select_cljs_with_warnings(
                source.text(),
                &mut tree,
                &mut discards,
                Some(&mut warnings),
            )
            .is_err()
            {
                continue;
            }
            let view = NamespaceView::new("cljs.user", &source);
            for &root in &tree.roots {
                if let Ok(form) = lower_form(&source, &tree, root, &view, &discards) {
                    ok_forms += form.nodes().len();
                }
            }
        }
        (nodes, ok_forms)
    };
    let (w_nodes, w_forms) = run_once();
    let iters = 5;
    let start = Instant::now();
    let mut sum = 0usize;
    for _ in 0..iters {
        let (n, f) = run_once();
        sum ^= n + f;
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0 / (iters as f64);
    println!(
        "RUST_STAGE2 files={} bytes={} nodes={} form_nodes={} avg_ms={:.3} checksum={}",
        files.len(),
        total_bytes,
        w_nodes,
        w_forms,
        elapsed_ms,
        sum
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("usage: blood_stage2_oracle <cmd>");
        std::process::exit(2);
    };
    let mut out = String::new();
    match cmd {
        "dump-select" => {
            for path in &args[1..] {
                let src = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
                let _ = writeln!(out, "=== FILE {path} ===");
                dump_select(&mut out, &src);
            }
        }
        "diff-hex-select" => {
            let mut input = String::new();
            io::stdin().read_to_string(&mut input).unwrap();
            for (idx, line) in input.lines().filter(|l| !l.is_empty()).enumerate() {
                let src = decode_hex(line);
                let _ = writeln!(out, "=== CASE {idx} ===");
                dump_select(&mut out, &src);
            }
        }
        "dump-lower" => {
            for path in &args[1..] {
                let src = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
                let _ = writeln!(out, "=== FILE {path} ===");
                dump_lower(&mut out, path, &src, false);
            }
        }
        "diff-hex-lower" | "diff-hex-lower-ctx" => {
            let use_ctx = cmd == "diff-hex-lower-ctx";
            let mut input = String::new();
            io::stdin().read_to_string(&mut input).unwrap();
            for (idx, line) in input.lines().filter(|l| !l.is_empty()).enumerate() {
                let src = decode_hex(line);
                let _ = writeln!(out, "=== CASE {idx} ===");
                dump_lower(&mut out, "case.cljs", &src, use_ctx);
            }
        }
        "dump-hashes" => dump_hashes(&mut out),
        "bench-stage2" => {
            bench_stage2(&args[1..]);
            return;
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(out.as_bytes()).unwrap();
}
