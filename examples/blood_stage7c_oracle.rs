// Differential oracle for Stage 7C: complete RegExp engine.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{
    export_schema, js_image, js_lexer, js_syntax, program, regexp_compile, regexp_match,
};
use std::io::{self, Write};
use std::time::Instant;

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

fn compile_cases() -> &'static [(&'static str, &'static str, i64)] {
    &[
        ("", "", 1_000_000),
        ("abc", "", 1_000_000),
        ("abc", "dgimsuy", 1_000_000),
        ("abc", "v", 1_000_000),
        ("abc", "uv", 1_000_000),
        ("abc", "gg", 1_000_000),
        ("abc", "z", 1_000_000),
        ("^a+b*?c{2,4}?$", "m", 1_000_000),
        ("(a|b|c)(?:d)(?=e)(?!f)(?<=g)(?<!h)", "s", 1_000_000),
        ("(?<name>[a-z]+)-\\k<name>", "i", 1_000_000),
        ("(?<\\u0061>x)\\k<\\u0061>", "u", 1_000_000),
        ("(?i:abc)(?-i:def)(?ms-i:.)", "", 1_000_000),
        ("(?im-i:a)", "", 1_000_000),
        ("(?x:a)", "", 1_000_000),
        ("(?-:a)", "", 1_000_000),
        ("[a-z0-9_]", "", 1_000_000),
        ("[^\\d\\s\\W]", "", 1_000_000),
        ("[a-\\d]", "", 1_000_000),
        ("[a-\\d]", "u", 1_000_000),
        ("[z-a]", "", 1_000_000),
        ("[unclosed", "", 1_000_000),
        ("(unclosed", "", 1_000_000),
        ("unmatched)", "", 1_000_000),
        ("*bad", "", 1_000_000),
        ("a{3,2}", "", 1_000_000),
        ("(?<=a)+", "", 1_000_000),
        ("(?=a)+", "", 1_000_000),
        ("(?=a)+", "u", 1_000_000),
        ("^+a", "", 1_000_000),
        ("a{1,}", "", 1_000_000),
        ("a{1", "", 1_000_000),
        ("a{1", "u", 1_000_000),
        ("{1}", "", 1_000_000),
        ("{", "u", 1_000_000),
        ("\\x41\\u0042\\u{1F600}\\0\\n\\r\\f\\t\\v\\b\\cA", "u", 1_000_000),
        ("\\uD83D\\uDE00", "u", 1_000_000),
        ("\\123\\07\\c9", "", 1_000_000),
        ("\\1", "", 1_000_000),
        ("\\1", "u", 1_000_000),
        ("\\k<missing>", "u", 1_000_000),
        ("\\kbad", "u", 1_000_000),
        ("\\p{ASCII}", "u", 1_000_000),
        ("\\P{ASCII}", "u", 1_000_000),
        ("\\p{gc=Letter}", "u", 1_000_000),
        ("\\p{General_Category=Decimal_Number}", "u", 1_000_000),
        ("\\p{sc=Greek}", "u", 1_000_000),
        ("\\p{Script_Extensions=Latin}", "u", 1_000_000),
        ("\\p{Bad=Val}", "u", 1_000_000),
        ("\\p{NoSuchProp}", "u", 1_000_000),
        ("[\\p{Script=Greek}]", "u", 1_000_000),
        ("\\p{", "u", 1_000_000),
        ("\\p", "u", 1_000_000),
        ("[[a-z]--[aeiou]]", "v", 1_000_000),
        ("[\\p{ASCII}&&\\p{Letter}]", "v", 1_000_000),
        ("[\\q{abc|a|}]", "v", 1_000_000),
        ("\\p{RGI_Emoji}", "v", 1_000_000),
        ("\\p{RGI_Emoji_Flag_Sequence}", "v", 1_000_000),
        ("\\P{RGI_Emoji}", "v", 1_000_000),
        ("[^\\q{ab}]", "v", 1_000_000),
        ("[a&&b--c]", "v", 1_000_000),
        ("[a&&&b]", "v", 1_000_000),
        ("[\\&\\-\\!\\#]", "v", 1_000_000),
        ("[!!]", "v", 1_000_000),
        ("[]", "v", 1_000_000),
        ("[^]", "v", 1_000_000),
        ("[^a]", "v", 1_000_000),
        ("(?<=\\p{RGI_Emoji})!", "v", 1_000_000),
        ("(a)(b)(c)", "", 5),
        ("a\\", "", 1_000_000),
        ("\\/", "u", 1_000_000),
        ("\\a", "u", 1_000_000),
        ("\\c_", "", 1_000_000),
        ("[\\c_]", "", 1_000_000),
        ("(?<w>a)(?<w>b)\\k<w>", "", 1_000_000),
    ]
}

fn run_compile() -> Vec<u8> {
    let mut out = Vec::new();
    for (i, &(pat, flags, budget)) in compile_cases().iter().enumerate() {
        let pu: Vec<u16> = pat.encode_utf16().collect();
        let fu: Vec<u16> = flags.encode_utf16().collect();
        let mut bytes = ArenaVec::<u8>::new();
        let spent = regexp_compile::compile_runtime_budgeted(&mut bytes, &pu, &fu, budget);
        let bs = &bytes[..];
        let pl = program::pattern_layout(bs, 0);
        let verr = program::validate_patterns(bs, pl, 0, false);
        let p = program::pattern_at(bs, pl, 0);
        let _ = write!(
            out,
            "c {i} {} {spent} {} {} ",
            p.failure,
            bs.len(),
            prog_err_name(verr)
        );
        push_hex_u64(&mut out, fnv_bytes(bs));
        out.push(b'\n');
    }

    let mut tree = js_syntax::Tree::default();
    let src = b"/(?<w>[a-z]+)-\\k<w>/gi";
    tree.source.append_slice(src);
    tree.cur = js_lexer::scan_regexp(&tree.source[..], 0);
    let cur = tree.cur;
    let root = js_syntax::add(&mut tree, js_syntax::Kind::Script, cur, 0, 0, 0, 0, 0);
    tree.functions.push(js_syntax::Function {
        node: root,
        strict: true,
        simple: true,
        ..Default::default()
    });
    let mut o = js_image::Output::default();
    js_image::begin_function(&mut tree, &mut o, 0);
    regexp_compile::literal(&mut tree, &mut o, cur);
    let _ = js_image::emit(&mut o, export_schema::opcode__Return, 0);
    js_image::finish_function(&mut tree, &mut o);
    let mut img = ArenaVec::<u8>::new();
    js_image::write_image(&mut img, &tree, &o);
    let ierr = program::validate(&img[..]);
    let _ = write!(out, "lit {} {} ", img.len(), prog_err_name(ierr));
    push_hex_u64(&mut out, fnv_bytes(&img[..]));
    out.push(b'\n');

    let mut o2 = js_image::Output::default();
    let p_ab: Vec<u16> = "ab".encode_utf16().collect();
    let f_g: Vec<u16> = "g".encode_utf16().collect();
    let cf = regexp_compile::compile(&mut o2, &p_ab, &f_g, 0);
    let _ = writeln!(out, "dir {cf} {}", o2.pattern_ops.len());
    out
}

fn load_compiled(pat: &str, flags: &str) -> (program::Pattern, ArenaVec<program::PatternOp>) {
    let pu: Vec<u16> = pat.encode_utf16().collect();
    let fu: Vec<u16> = flags.encode_utf16().collect();
    let mut bytes = ArenaVec::<u8>::new();
    let _ = regexp_compile::compile_runtime_budgeted(&mut bytes, &pu, &fu, 1_000_000);
    let bs = &bytes[..];
    let pl = program::pattern_layout(bs, 0);
    let p = program::pattern_at(bs, pl, 0);
    let total = (p.instructions + p.members + p.names) as i64;
    let mut ops = ArenaVec::<program::PatternOp>::new();
    for i in 0..total {
        ops.push(program::pattern_op(bs, pl, i));
    }
    (p, ops)
}

fn dump_match_line(out: &mut Vec<u8>, tag: &str, idx: usize, st: i64, used: i64, caps: &[i64]) {
    let _ = write!(out, "{tag} {idx} {st} {used} ");
    for &c in caps {
        let _ = write!(out, "{c},");
    }
    out.push(b'\n');
}

fn run_match() -> Vec<u8> {
    let mut out = Vec::new();
    let u16_cases: &[(&str, &str, &str, i64, i64)] = &[
        ("abc", "", "xxabcyy", 0, 1_000_000),
        ("abc", "y", "xxabc", 0, 1_000_000),
        ("abc", "y", "xxabc", 2, 1_000_000),
        ("abc", "d", "xxabc", 0, 1_000_000),
        ("a.b", "", "a\nb_aXb", 0, 1_000_000),
        ("a.b", "s", "a\nb_aXb", 0, 1_000_000),
        ("^foo$", "m", "x\nfoo\ny", 0, 1_000_000),
        ("^foo$", "", "x\nfoo\ny", 0, 1_000_000),
        ("\\bword\\b", "", "aword word!", 0, 1_000_000),
        ("\\Bword\\B", "", "xwordy word", 0, 1_000_000),
        ("\\bſ\\b", "iu", "ſ", 0, 1_000_000),
        ("\\bK\\b", "iu", "k", 0, 1_000_000),
        ("k", "iu", "K", 0, 1_000_000),
        ("k", "i", "K", 0, 1_000_000),
        ("(a+)(a+)", "", "aaaa", 0, 1_000_000),
        ("(a+?)(a+)", "", "aaaa", 0, 1_000_000),
        ("(?:a|)*b", "", "aaab", 0, 1_000_000),
        ("(a*){2,3}", "", "aaa", 0, 1_000_000),
        ("(?:(a)|(b))c\\1\\2", "", "acaa", 0, 1_000_000),
        ("(?<w>[a-z]+)-\\k<w>", "i", "foo-FOO", 0, 1_000_000),
        ("(?<w>a)(?<w>b)\\k<w>", "", "abb", 0, 1_000_000),
        ("a(?=b)b", "", "ac ab", 0, 1_000_000),
        ("a(?!b)c", "", "ab ac", 0, 1_000_000),
        ("(?<=\\$)\\d+", "", "cost $42", 0, 1_000_000),
        ("(?<!\\$)\\d+", "", "$42 99", 0, 1_000_000),
        ("(?<=([a-z]+)-\\1)!", "i", "ab-AB!", 0, 1_000_000),
        ("(?<=([a-z]+))!", "", "xyz!", 0, 1_000_000),
        ("(?i:abc)(?-i:def)", "", "ABCdef", 0, 1_000_000),
        ("(?i:abc)(?-i:def)", "", "ABCDEF", 0, 1_000_000),
        ("\\d+\\s+\\w+", "", "  123\tfoo_4", 0, 1_000_000),
        ("[[a-z]&&[^aeiou]]+", "v", "aeiouxyz!", 0, 1_000_000),
        ("[[a-z]--[aeiou]]+", "v", "abecidofu", 0, 1_000_000),
        ("[\\p{ASCII}&&\\p{Letter}]+", "v", "αβ12ab!", 0, 1_000_000),
        ("[\\q{ab|a|abc}]!", "v", "abc!", 0, 1_000_000),
        ("[\\q{ab|a}]b", "v", "ab", 0, 1_000_000),
        ("[\\q{ab|a}&&\\q{a|c}]", "v", "ab a", 0, 1_000_000),
        ("[\\q{ab|a}--\\q{a}]", "v", "a ab", 0, 1_000_000),
        ("\\p{RGI_Emoji}", "v", "x 👨‍👩‍👧‍👦 y", 0, 1_000_000),
        ("\\p{RGI_Emoji_Flag_Sequence}", "v", "go 🇺🇸!", 0, 1_000_000),
        ("(?<=\\p{RGI_Emoji})!", "v", "👨‍👩‍👧‍👦!", 0, 1_000_000),
        ("(?<=[\\q{ab|abc}])!", "v", "abc!", 0, 1_000_000),
        ("[\\q{ABC}]+", "vi", "abc", 0, 1_000_000),
        ("[^a-z]+", "u", "abcαβ123", 0, 1_000_000),
        ("\\p{Script=Greek}+", "u", "123 αβγ 456", 0, 1_000_000),
        ("\\P{Script=Latin}+", "u", "abcαβγ", 0, 1_000_000),
        ("😀", "u", "x😀y", 2, 1_000_000),
        (".", "u", "😀", 1, 1_000_000),
        ("(?<=😀).", "u", "😀x", 0, 1_000_000),
        ("[\\p{Letter}]", "vi", "Σ", 0, 1_000_000),
        ("a+a+a+b", "", "aaaaaaaaaa", 0, 20),
        ("abc", "", "abc", 10, 1_000_000),
    ];
    for (i, &(pat, flags, text, from, budget)) in u16_cases.iter().enumerate() {
        let (p, ops) = load_compiled(pat, flags);
        let tu: Vec<u16> = text.encode_utf16().collect();
        let mut m = regexp_match::Matcher {
            allowance: budget,
            ..Default::default()
        };
        let st = regexp_match::search__u16(&mut m, &ops[..], p, &tu, from);
        dump_match_line(&mut out, "m16", i, st, m.used, &m.caps[..]);
    }

    let u8_cases: &[(&str, &str, &str, i64, i64)] = &[
        ("abc", "", "xxabcyy", 0, 1_000_000),
        ("abc", "y", "xxabc", 2, 1_000_000),
        ("abc", "d", "xxabc", 0, 1_000_000),
        ("a.b", "s", "a\nb", 0, 1_000_000),
        ("^foo$", "m", "x\nfoo\ny", 0, 1_000_000),
        ("\\bword\\b", "", "aword word!", 0, 1_000_000),
        ("(?<w>[a-z]+)-\\k<w>", "i", "foo-FOO", 0, 1_000_000),
        ("(?<=\\$)\\d+", "", "cost $42", 0, 1_000_000),
        ("(?<=([a-z]+)-\\1)!", "i", "ab-AB!", 0, 1_000_000),
        ("[[a-z]--[aeiou]]+", "v", "abecidofu", 0, 1_000_000),
        ("[\\q{ab|a|abc}]!", "v", "abc!", 0, 1_000_000),
        ("[\\q{ab|a}]b", "v", "ab", 0, 1_000_000),
        ("[\\q{ab|a}&&\\q{a|c}]", "v", "ab a", 0, 1_000_000),
        ("[\\q{ab|a}--\\q{a}]", "v", "a ab", 0, 1_000_000),
        ("(?<=[\\q{ab|abc}])!", "v", "abc!", 0, 1_000_000),
        ("[\\p{ASCII}&&\\p{Letter}]+", "v", "12ab!", 0, 1_000_000),
        ("[\\q{ABC}]+", "vi", "abc", 0, 1_000_000),
        ("\\p{Script=Latin}+", "u", "123abc456", 0, 1_000_000),
        ("a+a+a+b", "", "aaaaaaaaaa", 0, 20),
        ("abc", "", "abc", 10, 1_000_000),
    ];
    for (i, &(pat, flags, text, from, budget)) in u8_cases.iter().enumerate() {
        let (p, ops) = load_compiled(pat, flags);
        let mut m = regexp_match::Matcher {
            allowance: budget,
            ..Default::default()
        };
        let st = regexp_match::search__u8(&mut m, &ops[..], p, text.as_bytes(), from);
        dump_match_line(&mut out, "m8", i, st, m.used, &m.caps[..]);
    }
    out
}

fn run_bench() -> Vec<u8> {
    let mut out = Vec::new();
    let pats: &[(&str, &str)] = &[
        ("(?<w>[a-z]+)-\\k<w>", "i"),
        ("\\p{Script=Greek}+", "u"),
        ("\\p{RGI_Emoji}", "v"),
        ("[[a-z]--[aeiou]]+", "v"),
        ("(?<=\\$)\\d+(?:\\.\\d+)?", ""),
        ("^([a-z0-9_.-]+)@([a-z0-9.-]+)\\.([a-z]{2,})$", "i"),
        ("(?i:function)\\s+(?<name>[a-z_$][\\w$]*)", ""),
        ("[\\q{foo|foobar|bar}]", "v"),
        ("(?:https?|ftp)://[^\\s/$.?#].[^\\s]*", "i"),
        ("\\b(?:const|let|var|return|if|else|for|while)\\b", ""),
    ];
    let p_u16s: Vec<Vec<u16>> = pats.iter().map(|(p, _)| p.encode_utf16().collect()).collect();
    let f_u16s: Vec<Vec<u16>> = pats.iter().map(|(_, f)| f.encode_utf16().collect()).collect();
    let mut bytes = ArenaVec::<u8>::new();
    let t0 = Instant::now();
    let mut cs1: u64 = 0;
    for _ in 0..50 {
        for i in 0..p_u16s.len() {
            bytes.clear();
            let spent = regexp_compile::compile_runtime_budgeted(
                &mut bytes,
                &p_u16s[i],
                &f_u16s[i],
                1_000_000,
            );
            cs1 = cs1.wrapping_add((spent as u64).wrapping_add(bytes.len() as u64));
        }
    }
    let _ = writeln!(
        out,
        "bench re-compile ms={:.3} checksum={}",
        t0.elapsed().as_secs_f64() * 1000.0,
        std::hint::black_box(cs1)
    );

    let mut hay = String::new();
    for _ in 0..100 {
        hay.push_str("hello αβγ cost $42 foo-FOO 👨‍👩‍👧‍👦 xyz123 ");
    }
    let hay_u16: Vec<u16> = hay.encode_utf16().collect();
    let compiled_u16: Vec<(program::Pattern, ArenaVec<program::PatternOp>)> = [
        ("(?<w>[a-z]+)-\\k<w>", "i"),
        ("\\p{Script=Greek}+", "u"),
        ("\\p{RGI_Emoji}", "v"),
        ("(?<=\\$)\\d+", ""),
        ("[[a-z]--[aeiou]]+", "v"),
    ]
    .iter()
    .map(|(p, f)| load_compiled(p, f))
    .collect();
    let mut m = regexp_match::Matcher {
        allowance: 1_000_000,
        ..Default::default()
    };
    let t1 = Instant::now();
    let mut cs2: u64 = 0;
    for _ in 0..50 {
        for (p, ops) in &compiled_u16 {
            let st = regexp_match::search__u16(&mut m, &ops[..], *p, &hay_u16, 0);
            cs2 = cs2.wrapping_add((st as u64).wrapping_add(m.caps[1] as u64));
        }
    }
    let _ = writeln!(
        out,
        "bench re-match-u16 ms={:.3} checksum={}",
        t1.elapsed().as_secs_f64() * 1000.0,
        std::hint::black_box(cs2)
    );

    let js_vec = std::fs::read("src/bbp_reader.js").expect("src/bbp_reader.js");
    let js_slice = &js_vec[..js_vec.len().min(16384)];
    let compiled_u8: Vec<(program::Pattern, ArenaVec<program::PatternOp>)> = [
        ("function\\s+([a-z_][a-z0-9_]*)", ""),
        ("\\breturn\\b", ""),
        ("[0-9]+", ""),
        ("[[a-z]--[aeiou]]{4}", "v"),
        ("[\\q{undefined|null|true|false}]", "v"),
    ]
    .iter()
    .map(|(p, f)| load_compiled(p, f))
    .collect();
    let t2 = Instant::now();
    let mut cs3: u64 = 0;
    for _ in 0..100 {
        for (p, ops) in &compiled_u8 {
            let st = regexp_match::search__u8(&mut m, &ops[..], *p, js_slice, 0);
            cs3 = cs3.wrapping_add((st as u64).wrapping_add(m.caps[1] as u64));
        }
    }
    let _ = writeln!(
        out,
        "bench re-match-u8 ms={:.3} checksum={}",
        t2.elapsed().as_secs_f64() * 1000.0,
        std::hint::black_box(cs3)
    );
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut arena = IsolateArena::new(64 * 1024 * 1024).expect("mmap arena");
    let bytes = arena.with(|| match cmd {
        "compile" => run_compile(),
        "match" => run_match(),
        "bench" => run_bench(),
        _ => {
            eprintln!("usage: blood_stage7c_oracle <compile|match|bench>");
            std::process::exit(2);
        }
    });
    io::stdout().write_all(&bytes).unwrap();
}
