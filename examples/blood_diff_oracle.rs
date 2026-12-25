use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read, Write};

use light_cljs::{
    CollectionKind, ErrorKind, LexError, NodeKind, NumberKind, ParseError, PrefixKind,
    StringValue, SymbolicValue, TokenKind, Tokenizer, parse,
};

fn push_tok_kind(out: &mut String, kind: TokenKind) {
    match kind {
        TokenKind::OpenParen => out.push_str("OpenParen"),
        TokenKind::CloseParen => out.push_str("CloseParen"),
        TokenKind::OpenBracket => out.push_str("OpenBracket"),
        TokenKind::CloseBracket => out.push_str("CloseBracket"),
        TokenKind::OpenBrace => out.push_str("OpenBrace"),
        TokenKind::CloseBrace => out.push_str("CloseBrace"),
        TokenKind::Atom => out.push_str("Atom"),
        TokenKind::String => out.push_str("String"),
        TokenKind::Regex => out.push_str("Regex"),
        TokenKind::Character => out.push_str("Character"),
        TokenKind::Comment => out.push_str("Comment"),
        TokenKind::Quote => out.push_str("Quote"),
        TokenKind::SyntaxQuote => out.push_str("SyntaxQuote"),
        TokenKind::Unquote => out.push_str("Unquote"),
        TokenKind::UnquoteSplicing => out.push_str("UnquoteSplicing"),
        TokenKind::Deref => out.push_str("Deref"),
        TokenKind::Metadata => out.push_str("Metadata"),
        TokenKind::SetStart => out.push_str("SetStart"),
        TokenKind::AnonymousFnStart => out.push_str("AnonymousFnStart"),
        TokenKind::VarQuote => out.push_str("VarQuote"),
        TokenKind::Discard => out.push_str("Discard"),
        TokenKind::ReaderConditional => out.push_str("ReaderConditional"),
        TokenKind::ReaderConditionalSplicing => out.push_str("ReaderConditionalSplicing"),
        TokenKind::NamespacedMap => out.push_str("NamespacedMap"),
        TokenKind::AutoNamespacedMap => out.push_str("AutoNamespacedMap"),
        TokenKind::SymbolicValue => out.push_str("SymbolicValue"),
        TokenKind::ReadEval => out.push_str("ReadEval"),
        TokenKind::Dispatch => out.push_str("Dispatch"),
        TokenKind::Error(e) => {
            out.push_str("Error(");
            match e {
                LexError::UnterminatedString => out.push_str("UnterminatedString"),
                LexError::UnterminatedRegex => out.push_str("UnterminatedRegex"),
                LexError::MissingCharacter => out.push_str("MissingCharacter"),
                LexError::MissingDispatch => out.push_str("MissingDispatch"),
                LexError::UnreadableForm => out.push_str("UnreadableForm"),
            }
            out.push(')');
        }
    }
}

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

fn push_parse_error(out: &mut String, err: &ParseError) {
    out.push_str("ERR ");
    match &err.kind {
        ErrorKind::Lexical(e) => {
            out.push_str("Lexical(");
            match e {
                LexError::UnterminatedString => out.push_str("UnterminatedString"),
                LexError::UnterminatedRegex => out.push_str("UnterminatedRegex"),
                LexError::MissingCharacter => out.push_str("MissingCharacter"),
                LexError::MissingDispatch => out.push_str("MissingDispatch"),
                LexError::UnreadableForm => out.push_str("UnreadableForm"),
            }
            out.push(')');
        }
        ErrorKind::UnexpectedDelimiter(c) => {
            let _ = write!(out, "UnexpectedDelimiter({})", *c as u32);
        }
        ErrorKind::MismatchedDelimiter { expected, found } => {
            let _ = write!(
                out,
                "MismatchedDelimiter({},{})",
                *expected as u32, *found as u32
            );
        }
        ErrorKind::UnexpectedEof(msg) => {
            if *msg == "a form" {
                out.push_str("UnexpectedEof(Form)");
            } else {
                out.push_str("UnexpectedEof(ClosingDelimiter)");
            }
        }
        ErrorKind::NestingLimit => out.push_str("NestingLimit"),
        ErrorKind::OddMap => out.push_str("OddMap"),
        ErrorKind::InvalidNumber => out.push_str("InvalidNumber"),
        ErrorKind::InvalidSymbol => out.push_str("InvalidSymbol"),
        ErrorKind::InvalidKeyword => out.push_str("InvalidKeyword"),
        ErrorKind::InvalidEscape => out.push_str("InvalidEscape"),
        ErrorKind::InvalidCharacter => out.push_str("InvalidCharacter"),
        ErrorKind::InvalidMetadata => out.push_str("InvalidMetadata"),
        ErrorKind::InvalidTag => out.push_str("InvalidTag"),
        ErrorKind::InvalidConditional => out.push_str("InvalidConditional"),
        ErrorKind::ReservedConditionalFeature(f) => {
            let _ = write!(out, "ReservedConditionalFeature({f})");
        }
        ErrorKind::InvalidNamespace => out.push_str("InvalidNamespace"),
        ErrorKind::InvalidSymbolicValue => out.push_str("InvalidSymbolicValue"),
        ErrorKind::InvalidArgument => out.push_str("InvalidArgument"),
        ErrorKind::NestedAnonymousFunction => out.push_str("NestedAnonymousFunction"),
    }
    let _ = write!(out, " {}..{} ", err.span.start, err.span.end);
    match &err.related {
        Some(r) => {
            let _ = write!(out, "{}..{}", r.start, r.end);
        }
        None => out.push_str("none"),
    }
    out.push('\n');
}

fn dump_source(out: &mut String, source: &str, mode: &str) {
    if mode == "tokens" {
        for tok in Tokenizer::new(source) {
            push_tok_kind(out, tok.kind);
            let _ = writeln!(out, " {}..{}", tok.span.start, tok.span.end);
        }
    } else {
        match parse(source) {
            Ok(tree) => {
                out.push_str("OK roots=[");
                for (i, r) in tree.roots.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    let _ = write!(out, "{}", r.0);
                }
                let _ = writeln!(out, "] nodes={}", tree.nodes.len());
                for (i, node) in tree.nodes.iter().enumerate() {
                    let _ = write!(out, "{i} ");
                    push_node_kind(out, &node.kind);
                    let _ = writeln!(out, " {}..{}", node.span.start, node.span.end);
                }
            }
            Err(err) => push_parse_error(out, &err),
        }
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

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("usage: blood_diff_oracle <dump-tokens|dump-ast|diff-hex-tokens|diff-hex-ast>");
        std::process::exit(2);
    };
    let mut out = String::new();
    match cmd {
        "dump-tokens" | "dump-ast" => {
            let mode = if cmd == "dump-tokens" { "tokens" } else { "ast" };
            for path in &args[1..] {
                let src = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
                let _ = writeln!(out, "=== FILE {path} ===");
                dump_source(&mut out, &src, mode);
            }
        }
        "diff-hex-tokens" | "diff-hex-ast" => {
            let mode = if cmd == "diff-hex-tokens" {
                "tokens"
            } else {
                "ast"
            };
            let mut input = String::new();
            io::stdin().read_to_string(&mut input).unwrap();
            let mut idx = 0usize;
            for line in input.lines() {
                if line.is_empty() {
                    continue;
                }
                let src = decode_hex(line);
                let _ = writeln!(out, "=== CASE {idx} ===");
                dump_source(&mut out, &src, mode);
                idx += 1;
            }
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(out.as_bytes()).unwrap();
}
