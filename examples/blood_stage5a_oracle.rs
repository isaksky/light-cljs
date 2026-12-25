use light_cljs::OptimizationLevel;
use light_cljs::js_syntax;
use light_cljs::runtime_key::{self, RuntimeKey, StemCounts};
use light_cljs::runtime_manifest::{self, RootUse, RuntimeManifest, UnitId};
use light_cljs::runtime_slice::{
    self, ChunkSlice, NameUse, RuntimeName, RuntimeRoots,
};
use light_cljs::sha256::{self, Fingerprint, Sha256};
use light_cljs::source_map::{self, Marks, MappedText, SourceFile};
use light_cljs::terse;
use std::env;
use std::time::Instant;

fn escape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn kind_name(k: js_syntax::Kind) -> &'static str {
    match k {
        js_syntax::Kind::Name => "Name",
        js_syntax::Kind::Private => "Private",
        js_syntax::Kind::Punct => "Punct",
        js_syntax::Kind::Number => "Number",
        js_syntax::Kind::Str => "Str",
        js_syntax::Kind::Template => "Template",
        js_syntax::Kind::TemplateHead => "TemplateHead",
        js_syntax::Kind::TemplateMiddle => "TemplateMiddle",
        js_syntax::Kind::TemplateTail => "TemplateTail",
        js_syntax::Kind::Regex => "Regex",
    }
}

fn run_sha256(out: &mut String) {
    let inputs: [&str; 10] = [
        "",
        "a",
        "abc",
        "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
        &"x".repeat(55),
        &"x".repeat(56),
        &"x".repeat(63),
        &"x".repeat(64),
        &"x".repeat(65),
        &"z".repeat(1000),
    ];
    for (i, s) in inputs.iter().enumerate() {
        let d = sha256::digest(s.as_bytes());
        out.push_str(&format!("sha256|{i}|{}\n", sha256::hex(&d)));
    }
    // Streaming multi-chunk update
    let mut h = Sha256::new();
    h.update(b"hello ");
    h.update(b"world! ");
    h.update("😀".repeat(25).as_bytes());
    h.update(&[0u8; 64]);
    out.push_str(&format!("sha256|stream|{}\n", sha256::hex(&h.finish())));
    // Fingerprint framing
    let mut fp = Fingerprint::new("stage5a-oracle-domain");
    fp.bytes(b"\x00\x01\x02\xff");
    fp.text("ab");
    fp.text("c");
    fp.text_pieces(["de", "f", "ghij"], 7);
    fp.number(0x0102030405060708);
    fp.flag(true);
    fp.flag(false);
    let inner = sha256::digest(b"inner");
    fp.digest(&inner);
    fp.count(42);
    fp.absent();
    fp.present();
    fp.optional_text(Some("opt"));
    fp.optional_text(None);
    out.push_str(&format!("sha256|fp|{}\n", sha256::hex(&fp.finish())));
    // Embedded runtime asset hashes
    out.push_str(&format!(
        "sha256|ann|{}\n",
        sha256::hex(&sha256::digest(runtime_manifest::ANNOTATED_RUNTIME.as_bytes()))
    ));
    out.push_str(&format!(
        "sha256|rt|{}\n",
        sha256::hex(&sha256::digest(runtime_manifest::RUNTIME.as_bytes()))
    ));
    out.push_str(&format!(
        "sha256|dev|{}\n",
        sha256::hex(&sha256::digest(runtime_manifest::DEV_RUNTIME.as_bytes()))
    ));
}

fn js_cases() -> Vec<&'static str> {
    vec![
        "function f(x, y) { const z = x + y; return z; }",
        "if (a) /foo[\\]/]bar/gi; const b = (a) / 2; const c = a / 3;",
        "const t = `a${1 + `b${{c: 2}.c}`}d`;",
        "const r = a?.b?.3:4; const e = x >>>= 1; const p = {a, b: 1, [k]: v, m(z){return z;}};",
        "function g(a = 1, {b, c: d} = {}) { var h = 2; { var h = 3; let k = 4; } return h + a + b + d; }",
        "const q = 1\n+ 2\nconst w = 3\nreturn\n4;",
        "try { throw new Error('x'); } catch (e) { console.log(e); } finally { cleanup(); }",
        "class Foo extends Bar { static { this.x = 1; } #p = 2; get y() { return this.#p; } }",
        "for (const [a, b] of xs) { if (a) continue label; } for (var i = 0; i < 3; i++) ;",
        "switch (x) { case 1: ; break; default: do ; while (false); }",
        "const f = async (x) => await g(x); const h = async function* gen(y) { yield* y; };",
        "const a = 1; const b = 2; var c = 3; var d = 4; if (t) var e = 5; var f = 6;",
        "const re = return_val / 2; function z() { return /abc/; }",
        "const s = \"a\\\"b\\\\\n\";".trim(),
        "const s2 = 'line\\\r\ncont'; const n = 1_000e+2 + 0x1f + 0o7 + 0b101;",
        "const o = {delete: 1, return: 2}; const x = o.return / 2;",
    ]
}

fn run_js_syntax(out: &mut String) {
    let manifest = RuntimeManifest::embedded();
    // 1. Tricky JS edge cases
    for (i, src) in js_cases().into_iter().enumerate() {
        let label = format!("case{i}");
        emit_js_case(out, &label, src);
    }
    // 2. assign_existing_vars
    let av_cases = [
        ("var x = 1, y = 2;", vec!["x"]),
        ("var x;", vec!["x"]),
        ("for (var x of xs) f(x);", vec!["x"]),
        ("function g() { var x = 1; return x; } var x = 2;", vec!["x"]),
        ("\"use strict\"; var a = 1, b = 2;", vec!["a"]),
        ("var z = 3;", vec!["x"]),
    ];
    for (i, (src, locs)) in av_cases.iter().enumerate() {
        let res = js_syntax::assign_existing_vars(src, locs);
        match res {
            Some(s) => out.push_str(&format!("assign|{i}|Some|{}\n", escape_field(&s))),
            None => out.push_str(&format!("assign|{i}|None\n")),
        }
    }
    // 3. NameGenerator first 120 names
    let mut ngen = js_syntax::NameGenerator::default();
    let names: Vec<String> = (0..120).map(|_| ngen.next().unwrap()).collect();
    out.push_str(&format!("namegen|{}\n", names.join(",")));
    // 4. First 120 real units from src/js_runtime.js (every 15th unit to cover whole file)
    let mut idx = 0usize;
    let mut count = 0usize;
    while idx < manifest.units.len() && count < 120 {
        let u = &manifest.units[idx];
        let body = &manifest.source()[u.body_range.clone()];
        emit_js_case(out, &format!("u{idx}"), body);
        idx += 19;
        count += 1;
    }
}

fn emit_js_case(out: &mut String, label: &str, src: &str) {
    match js_syntax::lex(src, 0..src.len()) {
        Err(e) => {
            out.push_str(&format!("js|{label}|lexerr|{}|{}\n", e.offset, e.message));
        }
        Ok(toks) => {
            let mut th = Sha256::new();
            for t in &toks {
                th.update(format!("{}:{}:{}:{};", kind_name(t.kind), t.start, t.end, u8::from(t.newline_before)).as_bytes());
            }
            out.push_str(&format!(
                "js|{label}|toks|{}|{}\n",
                toks.len(),
                sha256::hex(&th.finish())
            ));
            match js_syntax::analyze(src, &toks) {
                Err((off, msg)) => out.push_str(&format!("js|{label}|anerr|{off}|{}\n", escape_field(&msg))),
                Ok(f) => {
                    out.push_str(&format!(
                        "js|{label}|facts|{}|{}|{}|{}|{}|{}|{}|{}\n",
                        f.declares.join(","),
                        f.references.join(","),
                        f.load_time_calls.join(","),
                        f.load_time_runs.join(","),
                        f.assigns.join(","),
                        f.call_time_assigns.join(","),
                        f.load_time_appends.join(","),
                        f.has_effect_statements
                    ));
                }
            }
            let ttxt = js_syntax::terse(src, &toks);
            out.push_str(&format!(
                "js|{label}|terse|{}\n",
                sha256::hex(&sha256::digest(ttxt.as_bytes()))
            ));
        }
    }
}

fn run_runtime_manifest(out: &mut String) {
    let m = RuntimeManifest::embedded();
    out.push_str(&format!("rm|count|{}\n", m.units.len()));
    out.push_str(&format!("rm|exports|{}\n", m.exports.names.join(",")));
    out.push_str(&format!("rm|wrapper|{:?}\n", m.exports.wrapper));
    // Digest of all unit metadata
    let mut fp = Sha256::new();
    for u in &m.units {
        fp.update(
            format!(
                "{}|{}|{}|{}|{}|{}|{}|{}\n",
                u.name,
                u.body_range.start,
                u.body_range.end,
                u8::from(u.compile_time),
                u8::from(u.mutator),
                u8::from(u.has_effect_statements),
                u.requires.join(","),
                u.declares.join(",")
            )
            .as_bytes(),
        );
    }
    out.push_str(&format!("rm|meta|{}\n", sha256::hex(&fp.finish())));
    // Validate embedded manifest
    out.push_str(&format!("rm|validate|{}\n", m.validate().is_ok()));
    // Check computed_requires matches across all units
    let mut cr_ok = 0usize;
    for i in 0..m.units.len() {
        let cr = m.computed_requires(UnitId(i));
        let mut sorted_req = m.units[i].requires.clone();
        sorted_req.sort_by(|a, b| a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()).then(a.cmp(b)));
        if cr == sorted_req {
            cr_ok += 1;
        }
    }
    out.push_str(&format!("rm|cr_ok|{cr_ok}\n"));
    // Core references & dispatchers
    let mut core_keys: Vec<_> = m.core_references().map(|(k, v)| {
        let desc = match v {
            runtime_manifest::CoreReference::Binding(b) => format!("B:{b}"),
            runtime_manifest::CoreReference::Member(b, mem) => format!("M:{b}.{mem}"),
            runtime_manifest::CoreReference::Cell(c) => format!("C:{c}"),
        };
        format!("{k}={desc}")
    }).collect();
    core_keys.sort();
    out.push_str(&format!(
        "rm|core|{}|{}\n",
        core_keys.len(),
        sha256::hex(&sha256::digest(core_keys.join("\n").as_bytes()))
    ));
    let disp_checks = ["ICounted/-count", "ILookup/-lookup", "IEquiv/-equiv", "ISeqable/-seq", "missing/foo"];
    for dk in disp_checks {
        out.push_str(&format!("rm|disp|{dk}|{:?}\n", m.core_dispatcher(dk)));
    }
    // Reachability & reached_by_uses across subsets
    let subsets: Vec<(&str, Vec<(&str, RootUse)>)> = vec![
        ("add_call", vec![("add", RootUse::Call)]),
        ("add_val", vec![("add", RootUse::Value)]),
        ("vec_call", vec![("vector", RootUse::Call)]),
        ("vec_val", vec![("vector", RootUse::Value)]),
        ("kw_sym", vec![("keyword", RootUse::Value), ("symbol", RootUse::Value)]),
        ("ext_vec", vec![("PersistentVectorValue", RootUse::Extend)]),
        ("map_get", vec![("mapFromArray", RootUse::Value), ("get", RootUse::Call)]),
        ("reduce", vec![("reduce", RootUse::Call), ("conj", RootUse::Call)]),
        ("str_pr", vec![("prStr", RootUse::Call), ("displayStr", RootUse::Call)]),
        ("multi", vec![("defmulti", RootUse::Call), ("MultiFn", RootUse::Value)]),
        ("lazy", vec![("LazySeq", RootUse::Value), ("seq", RootUse::Call)]),
        ("atom", vec![("atom", RootUse::Call), ("deref", RootUse::Call)]),
    ];
    for (name, items) in &subsets {
        let roots: Vec<(UnitId, RootUse)> = items
            .iter()
            .filter_map(|(b, u)| m.unit_of(b).map(|id| (id, *u)))
            .collect();
        let reached = m.reached_by_uses(&roots);
        let mut h = Sha256::new();
        let mut n_kept = 0usize;
        let mut kept_bool = vec![false; m.units.len()];
        for (i, r) in reached.iter().enumerate() {
            if let Some(idx) = r {
                n_kept += 1;
                kept_bool[i] = true;
                h.update(format!("{i}:{idx};").as_bytes());
            }
        }
        out.push_str(&format!(
            "rm|reach|{name}|{n_kept}|{}\n",
            sha256::hex(&h.finish())
        ));
        let bindings: Vec<&str> = items.iter().map(|(b, _)| *b).filter(|b| m.unit_of(b).is_some()).collect();
        let sb = m.sliced_bindings_text(&kept_bool, &bindings);
        out.push_str(&format!(
            "rm|sb|{name}|{}\n",
            sha256::hex(&sha256::digest(sb.as_bytes()))
        ));
    }
    // Signatures on 3-root split
    let d1 = m.unit_of("add").unwrap();
    let d2 = m.unit_of("keyword").unwrap();
    let d3 = m.unit_of("symbol").unwrap();
    let sig_demands = vec![
        (d1, RootUse::Call, [1u64].as_slice()),
        (d2, RootUse::Value, [2u64].as_slice()),
        (d3, RootUse::Value, [4u64].as_slice()),
    ];
    let sigs = m.signatures(&sig_demands, 1);
    let mut sh = Sha256::new();
    for (i, s) in sigs.iter().enumerate() {
        if s[0] != 0 {
            sh.update(format!("{i}:{};", s[0]).as_bytes());
        }
    }
    out.push_str(&format!("rm|sigs|{}\n", sha256::hex(&sh.finish())));
    // Placeholder errors
    let pe_cases = [
        "const a = x.$LKEY;",
        "const b = \"$LKEY\";",
        "const c = $LKEY;",
        "const d = \"$LHASH\"; const e = \"$LHASH\";",
        "const f = \"$LNAMES\"; const g = \"$LNAMES\";",
    ];
    for (i, s) in pe_cases.iter().enumerate() {
        let errs = runtime_manifest::placeholder_errors(s);
        out.push_str(&format!("rm|pe|{i}|{}\n", errs.len()));
    }
}

fn run_runtime_key(out: &mut String) {
    let t1 = "const x = a.cnt$LKEY + b.cnt$LKEY + c.cljs$core$ICounted$_count$arity$1$LKEY + d.cljs$lang$kind$$LKEY; const h = \"$LHASH\"; const n = \"$LNAMES\";";
    let t2 = "const y = e.cnt$LKEY + f.foo$LKEY + \"\\u0061$LKEY\" + \"__lightDev$LKEY\" + $LKEYX;";
    for lvl in [OptimizationLevel::None, OptimizationLevel::Prepare, OptimizationLevel::Advanced] {
        let rk = RuntimeKey::release([t1, t2], lvl, None);
        out.push_str(&format!("rk|rel|{}|{}|{:?}\n", lvl.name(), rk.key(), rk.hash()));
        let rk_opt = RuntimeKey::release([t1, t2], lvl, Some("my-custom-key"));
        out.push_str(&format!("rk|relk|{}|{}|{:?}\n", lvl.name(), rk_opt.key(), rk_opt.hash()));
    }
    let joined = format!("{t1}{t2}");
    let rkp = RuntimeKey::release_pieces([t1, t2], joined.len(), OptimizationLevel::Advanced, None);
    out.push_str(&format!("rk|relp|{}|{:?}\n", rkp.key(), rkp.hash()));
    let dev = RuntimeKey::dev("dev-build-1");
    out.push_str(&format!("rk|dev|{}|{:?}\n", dev.key(), dev.hash()));
    let short = RuntimeKey::release([t1, t2], OptimizationLevel::Advanced, None).shortened([t1, t2]);
    let applied = short.apply(&joined);
    out.push_str(&format!("rk|short_apply|{}\n", escape_field(&applied)));
    let pairs: Vec<String> = short.short_names().into_iter().map(|(a, b)| format!("{a}={b}")).collect();
    out.push_str(&format!("rk|short_names|{}\n", pairs.join(",")));
    out.push_str(&format!("rk|growth|{}|{}\n", short.written_growth(&joined), runtime_key::growth(&joined)));
    let un = short.unapply(&applied);
    out.push_str(&format!("rk|unapply|{}\n", escape_field(&un)));
    // apply_pieces
    let ap = short.apply_pieces(vec![t1.to_string(), "".to_string(), t2.to_string()], light_cljs::scheduler::Slots::ONE);
    out.push_str(&format!("rk|apply_pieces|{}\n", ap == applied));
    // apply_mapped
    let mut marks = Marks::default();
    marks.position(0, 0, 0);
    marks.position(15, 0, 10);
    marks.position(60, 0, 20);
    let mut mapping = marks.finish(&joined);
    let am = short.apply_mapped(&joined, &mut mapping);
    let json = mapping.to_json(None, &[SourceFile { url: "a.cljs", text: "012345678901234567890123456789" }], false);
    out.push_str(&format!("rk|apply_mapped|{}|{}\n", am == applied, escape_field(&json)));
    // StemCounts merge + shortened_from_counts
    let mut sc1 = StemCounts::of(t1);
    sc1.merge(StemCounts::of(t2));
    let from_sc = RuntimeKey::release([t1, t2], OptimizationLevel::Advanced, None).shortened_from_counts(sc1);
    out.push_str(&format!("rk|from_sc|{}\n", from_sc.apply(&joined) == applied));
    // keyed_by_member
    for (i, s) in ["x.foo$LKEY", "\"foo$LKEY\"", "x.cljs$core$ICounted$_count$arity$1$LKEY", "x.$LKEYX"].iter().enumerate() {
        out.push_str(&format!("rk|kbm|{i}|{}\n", runtime_key::keyed_by_member(s)));
    }
    // written
    let rt_reg = "globalThis[Symbol.for(\"light-cljs.runtime-keys\")](\"$$$q7kx0abc\",\"0123456789abcdef\")".replace("$$$", "$");
    let w = RuntimeKey::written(&rt_reg);
    out.push_str(&format!("rk|written|{:?}\n", w.as_ref().map(|k| (k.key(), k.hash()))));
    let w2 = RuntimeKey::written("Symbol.for(\"light-cljs.runtime-keys\");reg(\"$q7kx0abc\", \"0123456789abcdef\")");
    out.push_str(&format!("rk|written2|{:?}\n", w2.as_ref().map(|k| (k.key(), k.hash()))));
}

fn run_source_map(out: &mut String) {
    let urls = [
        "{}\n",
        "ab",
        "a",
        "hello world 😀",
        "",
    ];
    for (i, s) in urls.iter().enumerate() {
        out.push_str(&format!("sm|url|{i}|{}\n", source_map::data_url(s)));
    }
    let jstrs = ["hello", "a\"b\\c\nd\re\tf\x01\u{2028}\u{2029}😀"];
    for (i, s) in jstrs.iter().enumerate() {
        let mut jb = String::new();
        source_map::json_string(&mut jb, s);
        out.push_str(&format!("sm|jstr|{i}|{}\n", escape_field(&jb)));
    }
    // Marks operations: position, named, unmapped, shift, split_off, place, absorb, relocate
    let mut m1 = Marks::default();
    m1.position(0, 0, 0);
    m1.position(3, 0, 4);
    m1.position(4, 0, 4);
    m1.named(5, None, "alpha");
    m1.unmapped(6);
    m1.position(8, 0, 11);
    let mut m2 = Marks::default();
    m2.position(0, 1, 2);
    m2.named(2, Some((1, 5)), "beta");
    m1.absorb(m2, 9);
    let code = "a\u{00e9}b\nc;\nd\nf(g);";
    let sources = [
        SourceFile { url: "in.cljs", text: "(a b)\n  (\u{00e9} d)" },
        SourceFile { url: "b.cljs", text: "(f g h)" },
    ];
    let map1 = m1.finish(code);
    let j1 = map1.to_json(Some("out.js"), &sources, true);
    out.push_str(&format!("sm|j1|{}\n", escape_field(&j1)));
    out.push_str(&format!("sm|orig|{:?}|{:?}\n", map1.original(0, 2), map1.original(1, 1)));
    // >8 sources compaction
    let urls2: Vec<String> = (0..15).map(|i| format!("s{i:02}.cljs")).collect();
    let texts2: Vec<String> = (0..15).map(|i| format!("(def v{i} {i})\n")).collect();
    let srcs2: Vec<SourceFile<'_>> = urls2.iter().zip(&texts2).map(|(u, t)| SourceFile { url: u, text: t }).collect();
    let mut m3 = Marks::default();
    let mut code3 = String::new();
    for (idx, &src_i) in [14usize, 12, 10, 8, 6, 4, 2, 0, 13, 1].iter().enumerate() {
        if idx > 0 { code3.push('\n'); }
        m3.position(code3.len(), src_i, 5);
        code3.push_str("x;");
    }
    let j3 = m3.finish(&code3).to_json(None, &srcs2, false);
    out.push_str(&format!("sm|j3|{}\n", escape_field(&j3)));
    // Supplementary UTF-16 & CRLF
    let mut m4 = Marks::default();
    let code4 = "f(\r\n  x\u{1f600}y\n);\ng\nh";
    m4.position(0, 0, 5);
    m4.unmapped(14);
    let j4 = m4.finish(code4).to_json(None, &[SourceFile { url: "u.cljs", text: "\u{1f600} (f x)" }], false);
    out.push_str(&format!("sm|j4|{}\n", escape_field(&j4)));
    // MappedText
    let mut mt = MappedText::default();
    mt.push_str("head;");
    mt.push_mapped(code, &map1, &[0, 1]);
    let jmt = mt.mapping.to_json(Some("mt.js"), &sources, false);
    out.push_str(&format!("sm|mt|{}\n", escape_field(&jmt)));
    // whole_runtime & readable_slice hashes
    let mut mw = Marks::default();
    mw.whole_runtime(0);
    let rt_trim = runtime_manifest::RUNTIME.trim();
    let jw = mw.finish(rt_trim).to_json(None, &[], false);
    out.push_str(&format!("sm|whole_rt|{}\n", sha256::hex(&sha256::digest(jw.as_bytes()))));
}

fn run_terse(out: &mut String) {
    let m = RuntimeManifest::embedded();
    // 1. compiler_name
    let cnames = ["l0", "g3_1", "k0", "c2", "m1", "a0", "r5_0", "next0", "saved1", "temporary1", "captures4", "self4", "recur5", "installed1", "operand0", "rt$add", "core$inc", "g7$", "lazy$", "truth", "text", "f", "host", "pkg", "__lightSessionRuntime", "__lightUnitReify0", "console", "foo", "x"];
    let cflags: Vec<&str> = cnames.iter().map(|w| if terse::compiler_name(w) { "1" } else { "0" }).collect();
    out.push_str(&format!("terse|cname|{}\n", cflags.join("")));
    // 2. keeps_spelling
    let ksp: Vec<&str> = ["Atom", "LazySeq", "add", "foo"].iter().map(|w| if terse::keeps_spelling(w) { "1" } else { "0" }).collect();
    out.push_str(&format!("terse|ksp|{}\n", ksp.join("")));
    // 3. hygiene_prefix
    out.push_str(&format!("terse|hp|{}\n", terse::raw_hygiene_prefix(["__light0_a __light1_b"].into_iter())));
    // 4. terse_slice & terse_slice_marks
    let slices: Vec<(&str, Vec<&str>)> = vec![
        ("small", vec!["isObject", "keywordOf"]),
        ("arith", vec!["add", "subtract", "multiply"]),
        ("coll", vec!["vector", "mapFromArray", "get", "assoc", "conj"]),
        ("seq", vec!["seq", "first", "next", "reduce"]),
    ];
    for (name, bs) in &slices {
        let roots: Vec<(UnitId, RootUse)> = bs.iter().filter_map(|b| m.unit_of(b).map(|id| (id, RootUse::Value))).collect();
        let reached = m.reached_by_uses(&roots);
        let kept: Vec<bool> = reached.iter().map(Option::is_some).collect();
        let (txt, ub) = terse::terse_slice(&kept, bs);
        let ub_sum: usize = ub.iter().sum();
        out.push_str(&format!("terse|slice|{name}|{ub_sum}|{}\n", sha256::hex(&sha256::digest(txt.as_bytes()))));
        let (mtxt, smarks) = terse::terse_slice_marks(&kept, bs);
        let mut mh = Sha256::new();
        for (off, src_off, nm) in &smarks {
            mh.update(format!("{off}:{src_off}:{:?};", nm).as_bytes());
        }
        out.push_str(&format!(
            "terse|smarks|{name}|{}|{}|{}\n",
            mtxt == txt,
            smarks.len(),
            sha256::hex(&mh.finish())
        ));
    }
    // 5. terse_program corpus (including raw js*, comments, parens, dotted members, fallback)
    let prog_cases: Vec<(&str, &str, Vec<(usize, usize)>)> = vec![
        ("basic", "const l0 = 1; const l1 = l0 + 2;", vec![]),
        ("fn_scope", "function f0(l0, l1) { const l2 = l0 + l1; return (l2); } function f1(l3) { return l3; }", vec![]),
        ("dotted", "const l0 = x[\"length\"] + x[\"f\"] + x[\"a-b\"];", vec![]),
        ("parens", "const l0 = ((1 + 2)); const l1 = (x.y); const l2 = (function(a0) { return (a0); });", vec![]),
        ("raw_ok", "const l0 = 1; const l1 = /* keep */ foo(l0); const l2 = l1;", vec![(25, 36)]),
        ("raw_fallback", "const l0 = 1; const l1 = \"hole l0 end\";", vec![(25, 38)]),
        ("operands", "const g0 = (operand0 = 1, truth(operand0) ? operand0 : 2); const g1 = (operand0 = 3, operand0);", vec![]),
        ("nested_fn", "const g0 = function(a0, a1) { return a0 + a1; }; const g1 = g0(1, 2); g1;", vec![]),
    ];
    for (name, src, raw_pairs) in &prog_cases {
        let raw: Vec<_> = raw_pairs.iter().map(|&(a, b)| a..b).collect();
        let mut marks = Marks::default();
        marks.position(0, 0, 0);
        if src.len() > 10 { marks.position(10, 0, 5); }
        let res = terse::terse_program(src, &raw, None, Some(&mut marks));
        let json = marks.finish(&res).to_json(None, &[SourceFile { url: "p.cljs", text: src }], false);
        out.push_str(&format!(
            "terse|prog|{name}|{}|{}\n",
            escape_field(&res),
            sha256::hex(&sha256::digest(json.as_bytes()))
        ));
    }
    // 6. terse_texts_with_slots
    let ttexts = vec![
        terse::Text { source: "export const g0 = 1; export const g1 = g0 + 2;", raw: vec![], runtime: None, units: None },
        terse::Text { source: "const l0 = g0 + g1; console.log(l0);", raw: vec![], runtime: None, units: None },
    ];
    let (outs, _tmap) = terse::terse_texts_with_slots(&ttexts, light_cljs::scheduler::Slots::ONE);
    out.push_str(&format!("terse|texts|{}\n", escape_field(&outs.join("||"))));
    // 7. terse_program_slices
    let mut sm1 = Marks::default();
    sm1.position(0, 0, 0);
    let mut sm2 = Marks::default();
    sm2.position(0, 0, 5);
    let ps = terse::terse_program_slices(
        vec![
            terse::TerseSlice { source: "const truth = a => a != null && a !== false;\n", raw: &[], marks: Some(sm1), k_prefix: None, remap: &[] },
            terse::TerseSlice { source: "const k0_0 = 1; const g0 = k0_0 + 2;\n", raw: &[], marks: Some(sm2), k_prefix: Some("k0_"), remap: &[0] },
            terse::TerseSlice { source: "const g1 = g0 + k0;\n", raw: &[], marks: None, k_prefix: None, remap: &[] },
        ],
        &["k0".to_string()],
        None,
        "",
        false,
        true,
        true,
        light_cljs::scheduler::Slots::ONE,
    );
    let joined = ps.pieces.concat();
    out.push_str(&format!("terse|pslices|{}\n", escape_field(&joined)));
    // 8. terse_program_nested
    let add_roots = vec![(m.unit_of("add").unwrap(), RootUse::Value)];
    let add_kept: Vec<bool> = m.reached_by_uses(&add_roots).iter().map(Option::is_some).collect();
    let (add_factory, _) = terse::terse_slice(&add_kept, &["add"]);
    let nested_src = format!("const [rt$add] = {add_factory}; const g0 = rt$add(1, 2);");
    let stmt_end = format!("const [rt$add] = {add_factory};").len();
    let fac_start = "const [rt$add] = ".len();
    let fac_end = fac_start + add_factory.len();
    let mut nmarks = Marks::default();
    nmarks.position(0, 0, 0);
    nmarks.position(stmt_end + 1, 0, 5);
    match terse::terse_program_nested(
        &nested_src,
        &[fac_start..fac_end],
        0..stmt_end,
        fac_start..fac_end,
        &add_kept,
        &["add"],
        Some(&mut nmarks),
    ) {
        Some((ntxt, nub)) => {
            let nsum: usize = nub.iter().sum();
            let njson = nmarks.finish(&ntxt).to_json(None, &[SourceFile { url: "n.cljs", text: &nested_src }], false);
            out.push_str(&format!(
                "terse|nested|Some|{nsum}|{}|{}\n",
                sha256::hex(&sha256::digest(ntxt.as_bytes())),
                sha256::hex(&sha256::digest(njson.as_bytes()))
            ));
        }
        None => out.push_str("terse|nested|None\n"),
    }
    // 9. terse_module_units
    let (mod_txt, mod_ub) = terse::terse_module_units(&add_kept, |w| if w == "rt$add" { "A" } else { "B" });
    let mod_sum: usize = mod_ub.iter().sum();
    out.push_str(&format!(
        "terse|mod|{mod_sum}|{}\n",
        sha256::hex(&sha256::digest(mod_txt.as_bytes()))
    ));
}

fn run_runtime_slice(out: &mut String) {
    for name in ["EMPTY", "tail", "fromArrays", "meta", "nonexistent"] {
        out.push_str(&format!("rs|mu|{name}|{:?}\n", runtime_slice::member_unit(name)));
    }
    let mut rr = RuntimeRoots::default();
    rr.record(RuntimeName::direct("add", None), None, NameUse::Call);
    rr.record(RuntimeName::direct("keyword", None), None, NameUse::Value);
    rr.record(RuntimeName::direct("get", None), None, NameUse::Call);
    let rk = rr.record_kits();
    out.push_str(&format!("rs|kits|{}|{}|{}|{}\n", rk.equiv, rk.hash, rk.lookup, rk.assoc));
    out.push_str(&format!("rs|refl|{}\n", rr.reach_reflection()));
    let (txt_r, bs_r, ub_r) = runtime_slice::sliced_runtime(&rr, false);
    out.push_str(&format!(
        "rs|sr_read|{}|{}|{}\n",
        bs_r.join(","),
        ub_r.is_some(),
        sha256::hex(&sha256::digest(txt_r.as_bytes()))
    ));
    let (txt_t, bs_t, ub_t) = runtime_slice::sliced_runtime(&rr, true);
    let wub = runtime_slice::written_unit_bytes(ub_t.unwrap());
    let wsum: usize = wub.iter().sum();
    out.push_str(&format!(
        "rs|sr_terse|{}|{}|{}\n",
        bs_t.join(","),
        wsum,
        sha256::hex(&sha256::digest(txt_t.as_bytes()))
    ));
    let mut rr_refl = RuntimeRoots::default();
    rr_refl.record(RuntimeName::direct("coreCells", Some("currentNs")), None, NameUse::Value);
    out.push_str(&format!("rs|refl_yes|{}\n", rr_refl.reach_reflection()));
    // unit_signatures & factory_parameters & chunk_factories
    let mut r1 = RuntimeRoots::default();
    r1.record(RuntimeName::direct("add", None), None, NameUse::Call);
    let mut r2 = RuntimeRoots::default();
    r2.record(RuntimeName::direct("vector", None), None, NameUse::Value);
    let sigs = runtime_slice::unit_signatures(&[(&r1, &[1u64]), (&r2, &[2u64])], 1);
    let kept0: Vec<bool> = sigs.iter().map(|s| s[0] & 1 != 0).collect();
    let kept1: Vec<bool> = sigs.iter().map(|s| s[0] == 2).collect();
    let p1 = runtime_slice::factory_parameters(&kept1);
    out.push_str(&format!("rs|fparams|{}\n", p1.join(",")));
    let cfs = runtime_slice::chunk_factories(
        &[
            ChunkSlice { kept: kept0, parameters: vec![], returned: vec!["add"] },
            ChunkSlice { kept: kept1, parameters: p1, returned: vec!["vector"] },
        ],
        true,
    );
    let cf_hashes: Vec<String> = cfs.iter().map(|(t, _)| sha256::hex(&sha256::digest(t.as_bytes()))).collect();
    out.push_str(&format!("rs|cf|{}\n", cf_hashes.join(",")));
}

fn run_bench() {
    let m = RuntimeManifest::embedded();
    let mut unit_bodies: Vec<&str> = Vec::new();
    let mut idx = 0usize;
    while idx < m.units.len() && unit_bodies.len() < 150 {
        unit_bodies.push(&m.source()[m.units[idx].body_range.clone()]);
        idx += 16;
    }
    let mut rr = RuntimeRoots::default();
    rr.record(RuntimeName::direct("vector", None), None, NameUse::Value);
    rr.record(RuntimeName::direct("mapFromArray", None), None, NameUse::Value);
    rr.record(RuntimeName::direct("get", None), None, NameUse::Call);
    let kept = runtime_slice::sliced_units(&rr);
    let bindings = rr.direct_bindings();
    let prog = "const g0 = 1; function f0(l0, l1) { return (l0 + l1 + g0); } const g1 = f0(x[\"length\"], 2);";
    let key_src = "const x = a.cnt$LKEY + b.cnt$LKEY + c.cljs$core$ICounted$_count$arity$1$LKEY;";

    let run_once = || -> u64 {
        let mut sum: u64 = 0;
        for body in &unit_bodies {
            let toks = js_syntax::lex(body, 0..body.len()).unwrap();
            let t = js_syntax::terse(body, &toks);
            sum = sum.wrapping_add(t.len() as u64);
        }
        let (ts, _) = terse::terse_slice(&kept, &bindings);
        sum = sum.wrapping_add(ts.len() as u64);
        let tp = terse::terse_program(prog, &[], None, None);
        sum = sum.wrapping_add(tp.len() as u64);
        let rk = RuntimeKey::release([key_src], OptimizationLevel::Advanced, None).shortened([key_src]);
        let ap = rk.apply(key_src);
        sum = sum.wrapping_add(ap.len() as u64);
        let mut mk = Marks::default();
        mk.position(0, 0, 0);
        mk.position(10, 0, 10);
        let j = mk.finish(&tp).to_json(None, &[SourceFile { url: "p.cljs", text: prog }], false);
        sum = sum.wrapping_add(j.len() as u64);
        sum
    };

    let _ = run_once();
    let mut times_ns = Vec::new();
    let mut checksum = 0u64;
    for _ in 0..5 {
        let start = Instant::now();
        checksum = run_once();
        times_ns.push(start.elapsed().as_nanos() as u64);
    }
    times_ns.sort();
    let median_ms = times_ns[2] as f64 / 1_000_000.0;
    println!("rust stage5a median_ms={median_ms:.3} checksum={checksum}");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("--bench") {
        run_bench();
        return;
    }
    let suite = args.get(1).map(String::as_str).unwrap_or("--all");
    let mut out = String::new();
    match suite {
        "sha256" => run_sha256(&mut out),
        "js_syntax" => run_js_syntax(&mut out),
        "runtime_manifest" => run_runtime_manifest(&mut out),
        "runtime_key" => run_runtime_key(&mut out),
        "source_map" => run_source_map(&mut out),
        "terse" => run_terse(&mut out),
        "runtime_slice" => run_runtime_slice(&mut out),
        _ => {
            run_sha256(&mut out);
            run_js_syntax(&mut out);
            run_runtime_manifest(&mut out);
            run_runtime_key(&mut out);
            run_source_map(&mut out);
            run_terse(&mut out);
            run_runtime_slice(&mut out);
        }
    }
    print!("{out}");
}
