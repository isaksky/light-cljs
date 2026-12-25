// Differential oracle for Stage 7B: bbp-vm Layer 1 foundations.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{
    export_schema, gs_std_std, js_image, js_lexer, js_lower, js_syntax, language_tag, number_text,
    program, vm,
};
use std::io::{self, Write};
use std::time::Instant;

fn fnv_u64(mut h: u64, v: u64) -> u64 {
    for i in 0..8 {
        h = (h ^ ((v >> (i * 8)) & 0xff)).wrapping_mul(0x100000001b3);
    }
    h
}

fn fnv_bytes(bs: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bs {
        h = (h ^ (b as u64)).wrapping_mul(0x100000001b3);
    }
    h
}

fn push_hex_u64(out: &mut Vec<u8>, v: u64) {
    let _ = write!(out, "{v:016x}");
}

fn lexeme_code(k: js_lexer::Lexeme) -> u64 {
    match k {
        js_lexer::Lexeme::End => 0,
        js_lexer::Lexeme::Invalid => 1,
        js_lexer::Lexeme::Identifier => 2,
        js_lexer::Lexeme::Number => 3,
        js_lexer::Lexeme::BigInt => 4,
        js_lexer::Lexeme::String => 5,
        js_lexer::Lexeme::Punctuation => 6,
        js_lexer::Lexeme::RegExp => 7,
        js_lexer::Lexeme::Template => 8,
    }
}

fn prog_err_name(e: program::Error) -> &'static str {
    match e {
        program::Error::None => "None",
        program::Error::Header => "Header",
        program::Error::Version => "Version",
        program::Error::Limits => "Limits",
        program::Error::Truncated => "Truncated",
        program::Error::Source => "Source",
        program::Error::Range => "Range",
        program::Error::Reference => "Reference",
        program::Error::Operation => "Operation",
        program::Error::Branch => "Branch",
        program::Error::Trailing => "Trailing",
    }
}

fn run_number() -> Vec<u8> {
    let mut out = Vec::new();
    let flt_cases: &[&str] = &[
        "0", "-0", "+0", "0.0", "-0.0", "1", "-1", "42", "123456789", "9007199254740991",
        "9007199254740992", "9007199254740993", "18446744073709551615", "0.1", "0.2", "0.3",
        "0.5", "0.25", "0.125", "1.2345678901234567", "3.141592653589793", "2.718281828459045",
        "1.0000000000000002", "1.0000000000000001", "1e0", "1e1", "1e22", "1e23", "1e-22", "1e-23",
        "1e27", "1e-27", "1e28", "1e-28", "1e308", "1.7976931348623157e308", "1.7976931348623159e308",
        "1e309", "1e-308", "2.2250738585072014e-308", "2.225073858507201e-308", "5e-324",
        "2.5e-324", "2.4e-324", "4.9406564584124654e-324", "1e-325", "1e-400", "1e400",
        "123456789012345678901234567890", "123456789012345678901234567890e-20",
        "99999999999999999999999999999e-50", "1.234567890123456789012345678901234567890e100",
        "72057594037927935e-100", "73177642807474129e-20", "9007199254740993e22",
        "1.4489974452386991", "8.9884656743115795e307", "inf", "-inf", "+inf", "nan",
        "", "abc", "1e", "1e+", "1.2x", ".5", "1.", "-nan", "+nan",
        "1000000000000000000.5", "9999999999999999.999", "0.000000000000000000001",
        "2.22507385850720113605740979670913197593481954635164564e-308",
        "2.22507385850720125957382210615568621719507036619412767e-308",
        "1.1754943508222875e-38", "3.4028234663852886e38", "1234567890123456789",
        "9223372036854775807", "9223372036854775808", "9223372036854775809",
        "000000000000000000001.5", "1.50000000000000000000", "4503599627370497",
    ];
    for s in flt_cases {
        let mut copy = s.as_bytes().to_vec();
        let (v, ok) = gs_std_std::parse_flt(&mut copy);
        let _ = write!(out, "pf {s} {} ", if ok { "ok" } else { "err" });
        push_hex_u64(&mut out, number_text::bits(v));
        out.push(b'\n');
    }

    let lit_cases: &[&str] = &[
        "", "0", "-0", "Infinity", "+Infinity", "-Infinity", "0x0", "0xff", "0XDEADBEEF",
        "0x1fffffffffffff", "0x1fffffffffffff01", "0x2000000000000001", "0x100000000000000000",
        "0o77", "0O777", "0b101010", "0B111111111111111111111111111111111111111111111111111111",
        "0x", "0xgg", "0o8", "0b2", "1.5e-3", ".25", "1.", "1e", "abc", "+123.45", "-1e309",
    ];
    for s in lit_cases {
        let v = number_text::parse_literal(s.as_bytes());
        let dl = number_text::decimal_literal(s.as_bytes());
        let _ = write!(out, "pl {s} {} ", if dl { "1" } else { "0" });
        push_hex_u64(&mut out, v.to_bits());
        out.push(b'\n');
    }

    let dec_vals: &[f64] = &[
        0.0, -0.0, 1.0, -1.0, 0.1, 0.2, 0.3, 1.5, 42.0, -123.456, 1e20, 1e21, -1e21,
        1e-6, 1e-7, 9.999999999999999e-7, 1.7976931348623157e308, -1.7976931348623157e308,
        5e-324, 2.2250738585072014e-308, f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
    ];
    let mut buf = ArenaVec::<u8>::new();
    for &x in dec_vals {
        buf.clear();
        number_text::append_decimal(&mut buf, x);
        out.extend_from_slice(b"ad ");
        push_hex_u64(&mut out, x.to_bits());
        out.push(b' ');
        out.extend_from_slice(&buf[..]);
        out.push(b'\n');

        if x.is_finite() && x != 0.0 {
            let mut dg = ArenaVec::<u8>::new();
            let sh = number_text::shortest(x.abs(), &mut dg);
            let _ = write!(out, "sh {sh} ");
            out.extend_from_slice(&dg[..]);
            out.push(b'\n');
        }
    }

    let rad_vals: &[f64] = &[
        0.0, -0.0, 1.0, 255.0, -255.0, 0.1, 0.5, 0.25, 1.5, 123.456, 1e20, 5e-324, f64::INFINITY,
        f64::NAN,
    ];
    for &x in rad_vals {
        for r in [2i64, 8, 10, 16, 36] {
            buf.clear();
            let w = number_text::append_radix(&mut buf, x, r);
            let _ = write!(out, "ar {r} {w} ");
            out.extend_from_slice(&buf[..]);
            out.push(b'\n');
        }
    }

    let fx_vals: &[f64] = &[
        0.0, -0.0, 1.23456, -1.23456, 9.999, 0.0049, 0.005, 1e20, 1e21, f64::INFINITY, f64::NAN,
    ];
    for &x in fx_vals {
        for p in [0i64, 1, 2, 5, 20] {
            buf.clear();
            let w = number_text::append_fixed(&mut buf, x, p);
            let _ = write!(out, "af {p} {w} ");
            out.extend_from_slice(&buf[..]);
            out.push(b'\n');
        }
    }

    let sg_vals: &[f64] = &[
        0.0, -0.0, 1234.5, 0.00001234, 0.0000001234, 9.999, 1e21, f64::INFINITY, f64::NAN,
    ];
    for &x in sg_vals {
        for pr in [0i64, 1, 3, 6, 15] {
            for ex in [false, true] {
                if pr == 0 && !ex {
                    continue;
                }
                buf.clear();
                let w = number_text::append_significant(&mut buf, x, pr, ex);
                let _ = write!(out, "as {pr} {} {w} ", if ex { "e" } else { "p" });
                out.extend_from_slice(&buf[..]);
                out.push(b'\n');
            }
        }
    }

    let pi_cases: &[(&str, i64)] = &[
        ("0", 0), ("42", 10), ("-42", 10), ("+42", 10), ("0x1f", 0), ("0x1f", 16),
        ("0x1f", 10), ("-0XFF", 0), ("zz", 36), ("123456789012345678901234567890", 10),
        ("1", 1), ("1", 37), ("", 10), ("+abc", 16),
        ("99999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999", 10),
    ];
    for &(s, r) in pi_cases {
        let (v8, n8) = number_text::parse_int__u8(s.as_bytes(), r);
        let u: Vec<u16> = s.encode_utf16().collect();
        let (v16, n16) = number_text::parse_int__u16(&u, r);
        let _ = write!(out, "pi {r} {n8} ");
        push_hex_u64(&mut out, v8.to_bits());
        let _ = write!(out, " {n16} ");
        push_hex_u64(&mut out, v16.to_bits());
        out.push(b'\n');
    }

    let pfl_cases: &[&str] = &[
        "", "0", "-0", "Infinity", "-Infinity", "+Infinity", "3.14px", ".5", "-1.2e+3x",
        "1e-324", "1e400", "abc", "12e", "12e-", "0000.000", "-0.0e10",
        "1.234567890123456789012345678901234567890123456789",
    ];
    for s in pfl_cases {
        let (v8, n8) = number_text::parse_float__u8(s.as_bytes());
        let u: Vec<u16> = s.encode_utf16().collect();
        let (v16, n16) = number_text::parse_float__u16(&u);
        let _ = write!(out, "pfl {n8} ");
        push_hex_u64(&mut out, v8.to_bits());
        let _ = write!(out, " {n16} ");
        push_hex_u64(&mut out, v16.to_bits());
        out.push(b'\n');
    }
    out
}

fn run_lang() -> Vec<u8> {
    let mut out = Vec::new();
    let tags: &[&str] = &[
        "", "e", "en", "eng", "engl", "english", "en-US", "EN-us", "en-419", "en-12", "en-1234",
        "zh-Hant-TW", "zh-Hans-CN", "sr-Cyrl-RS", "de-DE-1996", "sl-rozaj-biske", "de-DE-1996-1996",
        "de-CH-1901", "de-1901-1901", "en-GB-oed", "x-private", "x-a-12345678", "x-123456789", "x-",
        "en-x-foo-bar", "en-x-", "en-u-co-phonebook", "en-u-co-dictionary", "en-u-co-bad",
        "en-u-co-a1", "en-u-ca-gregory-nu-latn", "en-u-attr-ca-buddhist", "en-u-ca-islamic-civil",
        "en-u-1a-abc", "en-u-a1-abc", "en-u-co-ab", "en-u-co", "en-u-ca-gregory-u-nu-latn",
        "en-t-de-DE", "en-t-de-DE-t0-und", "en-t-d0-ascii", "en-t-m0-names-prprname",
        "en-t-d0", "en-t-d0-ab", "en-t-1234", "en-t-en-US-x0-foo", "en-a-ext", "en-a-e",
        "en-a-123456789", "en-a-foo-b-bar", "en-a-foo-a-bar", "en-0-abc", "en-9-abc",
        "en--US", "-en", "en-", "en_US", "a-b", "en-1234-abc", "en-u-co-phonebook-t-fr-FR-x-zz",
    ];
    for t in tags {
        let u: Vec<u16> = t.encode_utf16().collect();
        let r = language_tag::language_subtag(&u);
        let _ = writeln!(out, "lt {t} {r}");
    }
    let non_ascii: [u16; 4] = [101, 110, 45, 200];
    let _ = writeln!(out, "lt_na {}", language_tag::language_subtag(&non_ascii));
    let long_tag = vec![97u16; 512];
    let _ = writeln!(out, "lt_long {}", language_tag::language_subtag(&long_tag));

    for op in [7i64, 73, 8, 9, 33, 34, 38, 75, 39, 76, 40, 77, 41] {
        let v = vm::number_binary(op, 7.5, 2.5);
        let _ = write!(out, "nb {op} ");
        match v {
            vm::Value::Undefined => out.push(b'u'),
            vm::Value::Null => out.push(b'n'),
            vm::Value::Bool { value } => out.push(if value { b't' } else { b'f' }),
            vm::Value::Number { value } => push_hex_u64(&mut out, value.to_bits()),
            vm::Value::Object { id } => {
                let _ = write!(out, "{id}");
            }
        }
        out.push(b'\n');
    }
    out.extend_from_slice(b"vm ok\n");
    out
}

fn run_lexer() -> Vec<u8> {
    let mut out = Vec::new();
    for rel in [
        "src/bbp_reader.js",
        "src/build_services.js",
        "src/goose/services.js",
        "src/goose/intrinsics.js",
        "src/js_runtime.js",
    ] {
        let src = std::fs::read(rel).expect(rel);
        let mut h: u64 = 0xcbf29ce484222325;
        let mut count: u64 = 0;
        let mut hist = [0u64; 9];
        let mut pos: i64 = 0;
        loop {
            let tok = js_lexer::scan(&src, pos);
            let code = lexeme_code(tok.kind);
            hist[code as usize] += 1;
            h = fnv_u64(h, code);
            h = fnv_u64(h, tok.start as u64);
            h = fnv_u64(h, tok.end as u64);
            let flags = (if tok.newline { 1u64 } else { 0 })
                | (if tok.escaped { 2 } else { 0 })
                | (if tok.external { 4 } else { 0 });
            h = fnv_u64(h, flags);
            count += 1;
            if tok.kind == js_lexer::Lexeme::End || tok.kind == js_lexer::Lexeme::Invalid {
                break;
            }
            pos = tok.end;
        }
        let _ = write!(out, "file ../../{rel} {} {count} ", src.len());
        for k in 0..9 {
            let _ = write!(out, "{},", hist[k]);
        }
        push_hex_u64(&mut out, h);
        out.push(b'\n');
    }

    let corpus = "#!/usr/bin/env node\nlet \\u0061 = 0x1_0n + 0b10_1 + 0o7_7 + 1.5e-2 + .5 + 077 + 0_1 + 00n;\n/* multi\nline */ 'a\\nb' \"c\\\r\nd\" === !== >>>= >>> ... ?. ?.1 **= &&= ||= ??= => ++ --\nconst café = λ + `unclosed";
    let cb = corpus.as_bytes();
    let mut p: i64 = 0;
    loop {
        let tok = js_lexer::scan(cb, p);
        let _ = writeln!(
            out,
            "tok {} {} {} {}{}",
            lexeme_code(tok.kind),
            tok.start,
            tok.end,
            if tok.newline { 1 } else { 0 },
            if tok.escaped { 1 } else { 0 }
        );
        if tok.kind == js_lexer::Lexeme::End {
            break;
        }
        p = if tok.end > p { tok.end } else { p + 1 };
    }

    for s in ["/abc/gi", "/[a/b]c/u", "/a\\/b/ms", "/unterm\nx", "/a\\"] {
        let t = js_lexer::scan_regexp(s.as_bytes(), 0);
        let _ = writeln!(out, "re {} {}", lexeme_code(t.kind), t.end);
    }
    for s in ["`hello`", "`a ${b}`", "`esc \\` end`", "`unclosed", "`$"] {
        let t = js_lexer::scan_template(s.as_bytes(), 0);
        let _ = writeln!(out, "tpl {} {}", lexeme_code(t.kind), t.end);
    }
    for s in [
        "a\\nb\\rc\\td\\be\\vf\\f",
        "\\u0041\\x42\\u{1F600}",
        "\\0",
        "\\07",
        "\\123",
        "\\\r\nX",
        "a\r\nb\rc",
    ] {
        for strict in [false, true] {
            let mut u = ArenaVec::<u16>::new();
            let ok = js_lexer::decode(&mut u, s.as_bytes(), true, strict);
            let _ = write!(
                out,
                "dec {} {} ",
                if strict { "s" } else { "l" },
                if ok { "1" } else { "0" }
            );
            for &c in u.as_slice() {
                let _ = write!(out, "{c},");
            }
            out.push(b'\n');
        }
    }
    let sur: [u16; 6] = [0x41, 0xd83d, 0xde00, 0xd800, 0x00e9, 0x4e2d];
    let mut enc = ArenaVec::<u8>::new();
    js_lexer::encode_source(&mut enc, &sur);
    out.extend_from_slice(b"enc ");
    push_hex_u64(&mut out, fnv_bytes(&enc[..]));
    let _ = writeln!(out, " {}", enc.len());
    let mut wf = ArenaVec::<u8>::new();
    js_lexer::append_wtf8(&mut wf, 0x1f600);
    let _ = writeln!(out, "wf {}", wf.len());

    for cp in [36i64, 95, 65, 97, 48, 0x00e9, 0x03bb, 0x4e2d, 0x200c, 0x200d, 0x1f600, 0x00aa] {
        let _ = writeln!(
            out,
            "ic {cp} {}{}",
            if js_lexer::identifier_char(cp, true) { 1 } else { 0 },
            if js_lexer::identifier_char(cp, false) { 1 } else { 0 }
        );
    }
    out
}

fn write_u32_le_at(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn emit_gsp_files(dir: &str) {
    std::fs::create_dir_all(dir).expect("create gsp dir");
    for (rel, out_name) in [
        ("src/bbp_reader.js", "bbp_reader.gsp"),
        ("src/build_services.js", "build_services.gsp"),
        ("src/goose/services.js", "services.gsp"),
        ("src/goose/intrinsics.js", "intrinsics.gsp"),
        ("src/js_runtime.js", "js_runtime.gsp"),
    ] {
        let src = std::fs::read(rel).expect(rel);
        let mut arena = IsolateArena::new(128 * 1024 * 1024).expect("mmap arena");
        let bytes = arena.with(|| {
            let mut tree = js_syntax::Tree {
                inherited_strict: true,
                ..Default::default()
            };
            let mut out = ArenaVec::<u8>::new();
            assert!(js_lower::compile(&mut tree, &src, &mut out), "compile {rel}");
            assert!(program::validate(&out[..]) == program::Error::None, "validate {rel}");
            out.as_slice().to_vec()
        });
        std::fs::write(format!("{dir}/{out_name}"), &bytes).expect("write gsp");
    }
}

fn run_image(gsp_dir: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut p = js_syntax::Tree::default();
    let src = b"const foo = 42; 0x123456789abcdef0123n; 0o77n; 0b1011n; 123n; 'hi\\n'; 077;";
    p.source.append_slice(src);
    p.cur = js_lexer::scan(&p.source[..], 0);
    let _ = js_syntax::eat(&mut p, b"const");
    let name_node = js_syntax::name_token(&mut p);
    js_syntax::expect(&mut p, b"=");
    let lit_tok = js_lexer::scan(&p.source[..], p.cur.start);
    let lit_node = js_syntax::add(&mut p, js_syntax::Kind::Literal, lit_tok, 0, 0, 0, 0, 0);
    let _ = js_syntax::advance(&mut p);
    let mut list = js_syntax::List::default();
    js_syntax::link(&mut p, &mut list, name_node);
    js_syntax::link(&mut p, &mut list, lit_node);
    let llen = js_syntax::list_length(&p, list.first);
    let _ = js_syntax::join(&mut p, js_syntax::Kind::Declaration, lit_tok, name_node, lit_node, 0);
    js_syntax::semi(&mut p);
    let _ = writeln!(out, "syn {llen} {}", p.nodes.len());

    let t_hex = js_lexer::scan(&p.source[..], 16);
    let t_oct = js_lexer::scan(&p.source[..], t_hex.end + 1);
    let t_bin = js_lexer::scan(&p.source[..], t_oct.end + 1);
    let t_dec = js_lexer::scan(&p.source[..], t_bin.end + 1);
    let t_str = js_lexer::scan(&p.source[..], t_dec.end + 1);
    let t_sloppy = js_lexer::scan(&p.source[..], t_str.end + 1);

    let mut p2 = js_syntax::Tree::default();
    p2.source.append_slice(src);
    let root_tok = js_lexer::scan(&p2.source[..], 0);
    let root = js_syntax::add(&mut p2, js_syntax::Kind::Script, root_tok, 0, 0, 0, 0, 0);
    p2.functions.push(js_syntax::Function {
        node: root,
        strict: false,
        simple: true,
        ..Default::default()
    });

    let mut o = js_image::Output::default();
    js_image::begin_function(&mut p2, &mut o, 0);
    js_image::push_number(&mut o, 0.0);
    js_image::push_number(&mut o, -0.0);
    js_image::push_number(&mut o, 0.0);
    js_image::push_number(&mut o, -0.0);
    js_image::push_number(&mut o, 3.14159);
    js_image::push_null(&mut o);
    js_image::push_boolean(&mut o, true);
    js_image::push_boolean(&mut o, false);
    js_image::bigint_literal(&mut p2, &mut o, t_hex);
    js_image::bigint_literal(&mut p2, &mut o, t_oct);
    js_image::bigint_literal(&mut p2, &mut o, t_bin);
    js_image::bigint_literal(&mut p2, &mut o, t_dec);
    let _ = js_image::temp(&mut o);
    js_image::named(&mut o, export_schema::opcode__GetGlobal, b"globalName");
    js_image::name_op(&mut p2, &mut o, export_schema::opcode__GetGlobal, t_str);
    let _ = js_image::numeric_value(&mut p2, t_sloppy, false);
    let j_idx = js_image::emit(&mut o, export_schema::opcode__Jump, 0);
    let target_pc = o.pc;
    js_image::patch(&mut o, j_idx, target_pc);
    let _ = js_image::emit(&mut o, export_schema::opcode__Return, 0);
    for k in 0..40 {
        let s = format!("k_{k}");
        let _ = js_image::string_index(&mut o, s.as_bytes());
    }
    let _ = js_image::name_index(&mut p2, &mut o, lit_tok);
    js_image::finish_function(&mut p2, &mut o);
    let mut img_bytes = ArenaVec::<u8>::new();
    js_image::write_image(&mut img_bytes, &p2, &o);
    let syn_err = program::validate(&img_bytes[..]);
    let _ = write!(out, "synth {} {} ", img_bytes.len(), prog_err_name(syn_err));
    push_hex_u64(&mut out, fnv_bytes(&img_bytes[..]));
    out.push(b'\n');

    let mut first_gsp = Vec::new();
    for name in [
        "bbp_reader.gsp",
        "build_services.gsp",
        "services.gsp",
        "intrinsics.gsp",
        "js_runtime.gsp",
    ] {
        let gs = std::fs::read(format!("{gsp_dir}/{name}")).expect(name);
        let err = program::validate(&gs);
        let l = program::layout(&gs);
        let pl = program::pattern_layout(&gs, l.patterns);
        let np = program::word(&gs, pl.counts);
        let nops = program::word(&gs, pl.counts + 4);
        let _ = writeln!(
            out,
            "gsp {name} {} {} {},{},{},{},{} {np},{nops}",
            gs.len(),
            prog_err_name(err),
            l.functions,
            l.constants,
            l.instructions,
            l.patterns,
            l.end
        );
        if np > 0 {
            let pat = program::pattern_at(&gs, pl, 0);
            let pop = program::pattern_op(&gs, pl, 0);
            let _ = writeln!(out, "pat0 {},{},{}", pat.op, pat.instructions, pop.kind);
        }
        if first_gsp.is_empty() {
            first_gsp = gs;
        }
    }

    let base = &first_gsp;
    let _ = writeln!(out, "mut trunc {}", prog_err_name(program::validate(&base[..16])));
    let mut m2 = base.clone();
    m2[0] = 88;
    let _ = writeln!(out, "mut header {}", prog_err_name(program::validate(&m2)));
    let mut m3 = base.clone();
    write_u32_le_at(&mut m3, 4, 6);
    let _ = writeln!(out, "mut version {}", prog_err_name(program::validate(&m3)));
    let mut m4 = base.clone();
    write_u32_le_at(&mut m4, 12, 0);
    let _ = writeln!(out, "mut limits {}", prog_err_name(program::validate(&m4)));
    let mut m5 = base.clone();
    m5.push(0);
    let _ = writeln!(out, "mut trailing {}", prog_err_name(program::validate(&m5)));
    let mut m6 = base.clone();
    if program::word(base, 8) > 0 {
        m6[32] = 0xff;
    }
    let _ = writeln!(out, "mut source {}", prog_err_name(program::validate(&m6)));
    let bl = program::layout(base);
    let mut m7 = base.clone();
    write_u32_le_at(&mut m7, bl.instructions as usize, 0x00ffffff);
    let _ = writeln!(out, "mut op {}", prog_err_name(program::validate(&m7)));
    let mut m8 = base.clone();
    write_u32_le_at(&mut m8, bl.functions as usize, 999999);
    let _ = writeln!(out, "mut range {}", prog_err_name(program::validate(&m8)));
    let mut m9 = base.clone();
    write_u32_le_at(&mut m9, (bl.constants + 4) as usize, 0x7fffffff);
    let _ = writeln!(out, "mut const_ref {}", prog_err_name(program::validate(&m9)));
    let bad_pat = [0u8; 12];
    let bpl = program::pattern_layout(&bad_pat, 0);
    let _ = writeln!(
        out,
        "mut pat_img {}",
        prog_err_name(program::validate_patterns(&bad_pat, bpl, 0, false))
    );
    out
}

fn run_bench(gsp_dir: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let flts: &[&str] = &[
        "0", "3.141592653589793", "1.2345678901234567e-100", "1.7976931348623157e308",
        "5e-324", "12345.6789", "9007199254740993e22", "2.2250738585072014e-308",
        "99999999999999999999999999999e-50", "42",
    ];
    let mut bufs: Vec<Vec<u8>> = flts.iter().map(|s| s.as_bytes().to_vec()).collect();
    let t0 = Instant::now();
    let mut cs1: u64 = 0;
    for _ in 0..2000 {
        for b in &mut bufs {
            let (v, ok) = gs_std_std::parse_flt(b);
            cs1 ^= std::hint::black_box(v.to_bits());
            if ok {
                cs1 = cs1.wrapping_add(1);
            }
        }
    }
    let _ = writeln!(out, "bench parse-flt ms={:.3} checksum={cs1}", t0.elapsed().as_secs_f64() * 1000.0);

    let js_src = std::fs::read("src/js_runtime.js").expect("js_runtime.js");
    let t1 = Instant::now();
    let mut cs2: u64 = 0;
    for _ in 0..3 {
        let mut pos: i64 = 0;
        loop {
            let tok = js_lexer::scan(&js_src, pos);
            cs2 = cs2.wrapping_add(lexeme_code(tok.kind).wrapping_add(tok.end as u64));
            if tok.kind == js_lexer::Lexeme::End || tok.kind == js_lexer::Lexeme::Invalid {
                break;
            }
            pos = tok.end;
        }
    }
    let _ = writeln!(
        out,
        "bench js-lexer ms={:.3} checksum={}",
        t1.elapsed().as_secs_f64() * 1000.0,
        std::hint::black_box(cs2)
    );

    let g_src = std::fs::read(format!("{gsp_dir}/js_runtime.gsp")).expect("js_runtime.gsp");
    let t2 = Instant::now();
    let mut cs3: u64 = 0;
    for _ in 0..3 {
        if program::validate(&g_src) == program::Error::None {
            cs3 = cs3.wrapping_add(1);
        }
    }
    let _ = writeln!(
        out,
        "bench gsp-validate ms={:.3} checksum={}",
        t2.elapsed().as_secs_f64() * 1000.0,
        std::hint::black_box(cs3)
    );

    let keys: Vec<Vec<u8>> = (0..100).map(|i| format!("constant_key_name_{i}").into_bytes()).collect();
    let t3 = Instant::now();
    let mut cs4: u64 = 0;
    let mut o = js_image::Output::default();
    for _ in 0..500 {
        for k in &keys {
            cs4 = cs4.wrapping_add(js_image::string_index(&mut o, k) as u64);
        }
    }
    let _ = writeln!(
        out,
        "bench const-dedup ms={:.3} checksum={}",
        t3.elapsed().as_secs_f64() * 1000.0,
        std::hint::black_box(cs4)
    );
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let gsp_dir = args.get(2).map(|s| s.as_str()).unwrap_or("experiments/blood-cljs/target/stage7b_gsp");
    if cmd == "emit-gsp" {
        emit_gsp_files(gsp_dir);
        return;
    }
    let mut arena = IsolateArena::new(64 * 1024 * 1024).expect("mmap arena");
    let bytes = arena.with(|| match cmd {
        "number" => run_number(),
        "lang" => run_lang(),
        "lexer" => run_lexer(),
        "image" => run_image(gsp_dir),
        "bench" => run_bench(gsp_dir),
        _ => {
            eprintln!("usage: blood_stage7b_oracle <emit-gsp|number|lang|lexer|image|bench> [gsp-dir]");
            std::process::exit(2);
        }
    });
    io::stdout().write_all(&bytes).unwrap();
}
