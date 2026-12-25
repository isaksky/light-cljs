use std::env;
use std::fmt::Write as _;
use std::io::{self, Read, Write};
use std::time::Instant;

use light_cljs::compiler_binding_macros;
use light_cljs::compiler_bootstrap;
use light_cljs::compiler_data::{
    CompilerLiteralKind, DataBuilder, Datum, DatumKind, Form, FormId, FormKind, Name, Origin,
    Source,
};
use light_cljs::compiler_destructuring;
use light_cljs::compiler_reader::{lower_form, select_cljs_with_warnings, ReaderWarning};
use light_cljs::core_operations::{self, Calls, Purity, Term};
use light_cljs::native_core_macros;
use light_cljs::{CollectionKind, CoreFnId, Parser};

fn decode_hex(hex: &str) -> Vec<u8> {
    let bytes = hex.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i + 1 < bytes.len() {
        let hi = (bytes[i] as char).to_digit(16).unwrap_or(0) as u8;
        let lo = (bytes[i + 1] as char).to_digit(16).unwrap_or(0) as u8;
        out.push((hi << 4) | lo);
        i += 2;
    }
    out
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
        out.push_str("M:\n");
        push_form_tree(out, form, m, indent + 1);
    }
    if let FormKind::Collection { children, .. } = &node.kind {
        for child in children {
            push_form_tree(out, form, *child, indent + 1);
        }
    }
}

fn read_single_form(name: &str, text: &str) -> Result<Form, String> {
    let source = Source::new(name, text);
    let mut parser = Parser::new(source.text()).retaining_discards();
    let mut roots = Vec::new();
    while let Some(id) = parser.read_form().map_err(|e| format!("PARSE_ERR {e:?}"))? {
        roots.push(id);
    }
    let mut discards = parser.discarded().to_vec();
    let mut tree = light_cljs::SyntaxTree {
        nodes: parser.into_nodes(),
        roots,
    };
    let mut warnings: Vec<ReaderWarning> = Vec::new();
    select_cljs_with_warnings(source.text(), &mut tree, &mut discards, Some(&mut warnings))
        .map_err(|e| format!("SEL_ERR {:?}", e.kind))?;
    let view = light_cljs::compiler_reader::NamespaceView::new("cljs.user", &source);
    let root = *tree.roots.first().ok_or_else(|| "EMPTY".to_owned())?;
    lower_form(&source, &tree, root, &view, &discards)
        .map_err(|e| format!("READ_ERR {}", e.message))
}

fn format_term(t: Term) -> String {
    match t {
        Term::Type(ty) => ty.to_string(),
        Term::Argument(i) => format!("a{i}"),
        Term::Element(i) => format!("e{i}"),
        Term::Arguments(i) => format!("a{i}+"),
        Term::Elements(i) => format!("e{i}+"),
        Term::State(i) => format!("s{i}"),
        Term::Returns(i) => format!("r{i}"),
    }
}

fn format_desc(terms: &[Term]) -> String {
    terms
        .iter()
        .map(|t| format_term(*t))
        .collect::<Vec<_>>()
        .join("|")
}

fn format_purity(p: Purity) -> &'static str {
    match p {
        Purity::Pure => "pure",
        Purity::Allocates => "allocates",
        Purity::Throws => "throws",
        Purity::Effect => "effect",
    }
}

fn format_calls(c: Calls) -> &'static str {
    match c {
        Calls::None => "-",
        Calls::Dispatch => "dispatch",
        Calls::Invoke => "invoke",
    }
}

fn dump_core_ops(out: &mut String, stdin: &str) {
    let ops = core_operations::operations();
    let _ = writeln!(out, "COUNT {}", ops.len());
    for (row, &id) in CoreFnId::ALL.iter().enumerate() {
        let op = &ops[row];
        let arities_s = match &op.arities {
            None => "-".to_owned(),
            Some(list) => list
                .iter()
                .map(|a| {
                    let mut p = a
                        .params
                        .iter()
                        .map(|t| t.to_string())
                        .collect::<Vec<_>>()
                        .join(",");
                    if let Some(r) = a.rest {
                        if !p.is_empty() {
                            p.push(',');
                        }
                        let _ = write!(p, "&{r}");
                    }
                    let cbs = a
                        .callbacks
                        .iter()
                        .map(|cb| {
                            let cs = cb
                                .calls
                                .iter()
                                .map(|args| {
                                    args.iter()
                                        .map(|d| format_desc(&d.terms))
                                        .collect::<Vec<_>>()
                                        .join(",")
                                })
                                .collect::<Vec<_>>()
                                .join(";");
                            format!("cb{}({cs})", cb.index)
                        })
                        .collect::<Vec<_>>()
                        .join("|");
                    let ret = a
                        .returns
                        .map(|t| format!(":{t}"))
                        .unwrap_or_default();
                    format!("[{p}]{ret}{{{cbs}}}")
                })
                .collect::<Vec<_>>()
                .join(" "),
        };
        let elems_s = op
            .elements
            .as_ref()
            .map(|d| format_desc(&d.terms))
            .unwrap_or_else(|| "-".to_owned());
        let units_s = if op.units.is_empty() {
            "-".to_owned()
        } else {
            op.units.join(",")
        };
        let arity_bits: String = (0..=6)
            .map(|n| if id.accepts_direct_arity(n) { '1' } else { '0' })
            .collect();
        let _ = writeln!(
            out,
            "{row}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{arity_bits}",
            op.variant,
            op.name,
            id.runtime_name(),
            op.value,
            arities_s,
            op.returns,
            elems_s,
            op.otherwise,
            format_purity(op.purity),
            format_calls(op.calls),
            units_s
        );
    }
    for line in stdin.lines() {
        let name = line.trim();
        if name.is_empty() {
            continue;
        }
        match CoreFnId::resolve(name) {
            Some(id) => {
                let _ = writeln!(out, "RESOLVE\t{name}\t{}", id.operation().variant);
            }
            None => {
                let _ = writeln!(out, "RESOLVE\t{name}\tNONE");
            }
        }
    }
}

fn diff_destructure(out: &mut String, stdin: &str) {
    let c = DataBuilder;
    for (idx, line) in stdin.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, '\t');
        let op = parts.next().unwrap_or("");
        let hex = parts.next().unwrap_or("");
        let src = String::from_utf8(decode_hex(hex)).unwrap_or_default();
        let form = match read_single_form("destructure.cljs", &src) {
            Ok(f) => f,
            Err(e) => {
                let _ = writeln!(out, "CASE {idx} READ_FAIL {e}");
                continue;
            }
        };
        let name = Name::new(Some("cljs.core"), op);
        match compiler_destructuring::expand(&c, &form, &name) {
            Ok(Some(expanded)) => {
                let _ = writeln!(out, "CASE {idx} SOME");
                push_form_tree(out, &expanded, expanded.id(), 0);
            }
            Ok(None) => {
                let _ = writeln!(out, "CASE {idx} NONE");
            }
            Err(e) => {
                let _ = writeln!(out, "CASE {idx} ERR {e}");
            }
        }
    }
}

fn diff_binding(out: &mut String, stdin: &str) {
    let mut c = DataBuilder;
    for (idx, line) in stdin.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, '\t');
        let kind = parts.next().unwrap_or("");
        let hex = parts.next().unwrap_or("");
        let src = String::from_utf8(decode_hex(hex)).unwrap_or_default();
        if kind == "defmacro" {
            let form = match read_single_form("binding.cljs", &src) {
                Ok(f) => f,
                Err(e) => {
                    let _ = writeln!(out, "CASE {idx} READ_FAIL {e}");
                    continue;
                }
            };
            match compiler_bootstrap::lower_declaration(&form) {
                Ok((name, def_form, fn_form)) => {
                    let _ = writeln!(out, "CASE {idx} DEFMACRO {name}");
                    out.push_str("DEF:\n");
                    push_form_tree(out, &def_form, def_form.id(), 0);
                    out.push_str("FN:\n");
                    push_form_tree(out, &fn_form, fn_form.id(), 0);
                }
                Err(e) => {
                    let _ = writeln!(out, "CASE {idx} ERR {e}");
                }
            }
            continue;
        }
        // Prefix two dummy nil entries so args[0..2] are (&form, &env) matching Rust ABI.
        let wrapped = format!("(nil nil {src})");
        let form = match read_single_form("binding.cljs", &wrapped) {
            Ok(f) => f,
            Err(e) => {
                let _ = writeln!(out, "CASE {idx} READ_FAIL {e}");
                continue;
            }
        };
        let args = match form.data().kind() {
            DatumKind::Collection { children, .. } => children.to_vec(),
            _ => {
                let _ = writeln!(out, "CASE {idx} ERR expected list");
                continue;
            }
        };
        let res = match kind {
            "let" => compiler_binding_macros::let_macro(&mut c, &args),
            "loop" => compiler_binding_macros::loop_macro(&mut c, &args),
            "fn" => compiler_binding_macros::fn_macro(&mut c, &args),
            "letfn" => compiler_binding_macros::letfn_macro(&mut c, &args),
            "defn" => compiler_binding_macros::defn_macro(&mut c, &args),
            "defn-" => compiler_binding_macros::private_defn(&mut c, &args),
            _ => Err(format!("unknown kind {kind}")),
        };
        match res {
            Ok(d) => {
                let _ = write!(out, "CASE {idx} OK ");
                push_datum(out, &d);
                out.push('\n');
            }
            Err(e) => {
                let _ = writeln!(out, "CASE {idx} ERR {e}");
            }
        }
    }
}

fn datum_from_sym_name(c: &DataBuilder, name: &str) -> Datum {
    // Parse dummy "(sym)" to obtain Datum without touching private DataBuilder::symbol.
    let form = read_single_form("gs.cljs", name).unwrap();
    let _ = c;
    form.data()
}

fn diff_native(out: &mut String, stdin: &str) {
    let c = DataBuilder;
    for (idx, line) in stdin.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, '\t');
        let name = parts.next().unwrap_or("");
        let hex = parts.next().unwrap_or("");
        let src = String::from_utf8(decode_hex(hex)).unwrap_or_default();
        let is_nat = native_core_macros::native(name);
        let form = match read_single_form("native.cljs", &src) {
            Ok(f) => f,
            Err(e) => {
                let _ = writeln!(out, "CASE {idx} READ_FAIL {e}");
                continue;
            }
        };
        let mut next_id: u64 = 1;
        let mut gs = |prefixes: &[&str]| -> Result<Vec<Datum>, String> {
            let mut res = Vec::with_capacity(prefixes.len());
            for prefix in prefixes {
                let n = next_id;
                next_id += 1;
                res.push(datum_from_sym_name(&c, &format!("{prefix}7_{n}")));
            }
            Ok(res)
        };
        match native_core_macros::expand(name, &form.data(), "user", &mut gs) {
            Ok(Some(expanded)) => {
                let _ = write!(
                    out,
                    "CASE {idx} nat={} SOME next={next_id} ",
                    if is_nat { 1 } else { 0 }
                );
                push_datum(out, &expanded);
                out.push('\n');
            }
            Ok(None) => {
                let _ = writeln!(
                    out,
                    "CASE {idx} nat={} NONE next={next_id}",
                    if is_nat { 1 } else { 0 }
                );
            }
            Err(e) => {
                let _ = writeln!(
                    out,
                    "CASE {idx} nat={} ERR next={next_id} {e}",
                    if is_nat { 1 } else { 0 }
                );
            }
        }
    }
}

fn datum_node_count(d: &Datum) -> u64 {
    let mut n = 1u64;
    if let DatumKind::Collection { children, .. } = d.kind() {
        for c in children {
            n += datum_node_count(c);
        }
    }
    if let Some(m) = d.metadata() {
        n += datum_node_count(&m);
    }
    n
}

fn bench_stage3a(out: &mut String, stdin: &str) {
    let tsv = include_str!("../src/core_operations.tsv");
    let mut cases: Vec<(String, Datum)> = Vec::new();
    for line in stdin.lines() {
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, '\t');
        let name = parts.next().unwrap_or("");
        let hex = parts.next().unwrap_or("");
        let src = String::from_utf8(decode_hex(hex)).unwrap_or_default();
        if let Ok(f) = read_single_form("bench.cljs", &src) {
            cases.push((name.to_owned(), f.data()));
        }
    }
    let c = DataBuilder;
    let run_once = || -> u64 {
        let ops = core_operations::parse_table(tsv).unwrap();
        let mut checksum = ops.len() as u64;
        for (name, call) in &cases {
            let mut next_id: u64 = 1;
            checksum = checksum.wrapping_add(next_id);
            let mut gs = |prefixes: &[&str]| -> Result<Vec<Datum>, String> {
                let mut res = Vec::with_capacity(prefixes.len());
                for prefix in prefixes {
                    let n = next_id;
                    next_id += 1;
                    res.push(datum_from_sym_name(&c, &format!("{prefix}7_{n}")));
                }
                Ok(res)
            };
            if let Ok(Some(exp)) = native_core_macros::expand(name, call, "user", &mut gs) {
                checksum = checksum.wrapping_add(datum_node_count(&exp));
            }
            drop(gs);
            checksum = checksum.wrapping_add(next_id);
        }
        checksum
    };
    let _ = run_once();
    let iters = 5usize;
    let start = Instant::now();
    let mut last = 0u64;
    for _ in 0..iters {
        last = run_once();
    }
    let avg_ms = start.elapsed().as_secs_f64() * 1000.0 / iters as f64;
    let _ = writeln!(out, "RUST_STAGE3A avg_ms={avg_ms:.3} checksum={last} cases={}", cases.len());
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("usage: blood_stage3a_oracle <dump-core-ops|diff-hex-destructure|diff-hex-binding|diff-hex-native|bench-stage3a>");
        std::process::exit(2);
    };
    let mut stdin = String::new();
    io::stdin().read_to_string(&mut stdin).unwrap();
    let mut out = String::with_capacity(65536);
    match cmd {
        "dump-core-ops" => dump_core_ops(&mut out, &stdin),
        "diff-hex-destructure" => diff_destructure(&mut out, &stdin),
        "diff-hex-binding" => diff_binding(&mut out, &stdin),
        "diff-hex-native" => diff_native(&mut out, &stdin),
        "bench-stage3a" => bench_stage3a(&mut out, &stdin),
        other => {
            eprintln!("unknown subcommand: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(out.as_bytes()).unwrap();
}
