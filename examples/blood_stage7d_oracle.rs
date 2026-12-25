// Differential oracle for Stage 7D: complete BBP JS compiler.
use bbp_host::IsolateArena;
use bbp_host::bbp_rt::ArenaVec;
use bbp_host::bbp_vm::{js_lexer, js_lower, js_syntax, program};
use std::fs;
use std::io::{self, Write};
use std::time::Instant;

fn fnv_bytes(bs: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bs {
        h = (h ^ (b as u64)).wrapping_mul(0x100000001b3);
    }
    h
}

fn err_name(e: program::Error) -> &'static str {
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

fn repo_files() -> &'static [&'static str] {
    &[
        "src/bbp_reader.js",
        "src/build_services.js",
        "src/compiler_chunks.js",
        "src/compiler_folds.js",
        "src/compiler_maps.js",
        "src/compiler_roots.js",
        "src/dev_client.js",
        "src/goose/intrinsics.js",
        "src/goose/project_cursor.js",
        "src/goose/project_evaluate.js",
        "src/goose/services.js",
        "src/js_runtime.js",
        "src/v8_services.js",
    ]
}

fn compile_bytes(source: &[u8], mode: js_syntax::Mode, strict: bool, site: &[u8]) -> (bool, bool, Vec<u8>) {
    let mut p = js_syntax::Tree {
        external: ArenaVec::new(),
        site: ArenaVec::new(),
        parameter_end: 0,
        source: ArenaVec::new(),
        cur: js_lexer::Token {
            kind: js_lexer::Lexeme::End,
            start: 0,
            end: 0,
            newline: false,
            escaped: false,
            external: false,
        },
        previous: 0,
        root: 0,
        message: ArenaVec::new(),
        error_at: 0,
        refused: false,
        nodes: ArenaVec::new(),
        scopes: ArenaVec::new(),
        bindings: ArenaVec::new(),
        functions: ArenaVec::new(),
        captures: ArenaVec::new(),
        depth: 0,
        in_function: false,
        context: 0,
        no_in: false,
        mode,
        inherited_strict: strict,
    };
    p.site.append_slice(site);
    let mut out = ArenaVec::new();
    let ok = js_lower::compile(&mut p, source, &mut out);
    let bytes = if ok {
        out[..].to_vec()
    } else {
        p.message[..].to_vec()
    };
    (ok, p.refused, bytes)
}

fn compile_runtime_bytes(
    units: &[u16],
    mode: js_syntax::Mode,
    strict: bool,
    param_units: i64,
    site: &[u8],
) -> (bool, bool, Vec<u8>) {
    let mut out = ArenaVec::new();
    let (ok, refused) = js_lower::compile_runtime(&mut out, units, mode, strict, param_units, site);
    (ok, refused, out[..].to_vec())
}

fn extract_site(outer_src: &str, strict: bool, site_idx: i64) -> Vec<u8> {
    let (ok, _, gsp) = compile_bytes(outer_src.as_bytes(), js_syntax::Mode::Script, strict, &[]);
    assert!(ok);
    let l = program::layout(&gsp);
    let count = program::word(&gsp, l.tail);
    assert!(site_idx < count);
    let row = l.sites + (site_idx * 20);
    let off = program::word(&gsp, row + 12) as usize;
    let len = program::word(&gsp, row + 16) as usize;
    let start = l.records as usize + off;
    gsp[start..start + len].to_vec()
}

fn utf8_to_u16(s: &str) -> Vec<u16> {
    let mut out = ArenaVec::new();
    let _ = js_lexer::decode(&mut out, s.as_bytes(), false, false);
    out[..].to_vec()
}

fn push_repo_line(out: &mut Vec<u8>, rel: &str, strict: bool, src: &[u8]) {
    let (ok, refused, data) = compile_bytes(src, js_syntax::Mode::Script, strict, &[]);
    let _ = write!(
        out,
        "repo {rel} strict={} ok={} refused={} ",
        if strict { 1 } else { 0 },
        if ok { 1 } else { 0 },
        if refused { 1 } else { 0 }
    );
    if ok {
        let val = program::validate(&data);
        let l = program::layout(&data);
        let funcs = program::word(&data, 12);
        let consts = program::word(&data, 16);
        let ops = program::word(&data, 24);
        let sites = program::word(&data, l.tail);
        let pats = program::word(&data, l.patterns);
        let _ = writeln!(
            out,
            "val={} len={} fnv={:016x} funcs={funcs} ops={ops} consts={consts} sites={sites} pats={pats} err=",
            err_name(val),
            data.len(),
            fnv_bytes(&data)
        );
    } else {
        out.extend_from_slice(b"val=None len=0 fnv=0000000000000000 funcs=0 ops=0 consts=0 sites=0 pats=0 err=");
        out.extend_from_slice(&data);
        out.push(b'\n');
    }
}

fn push_corpus_result(out: &mut Vec<u8>, idx: usize, name: &str, ok: bool, refused: bool, data: &[u8]) {
    let _ = write!(
        out,
        "corpus {idx} {name} ok={} refused={} ",
        if ok { 1 } else { 0 },
        if refused { 1 } else { 0 }
    );
    if ok {
        let val = program::validate(data);
        let _ = writeln!(
            out,
            "val={} len={} fnv={:016x} err=",
            err_name(val),
            data.len(),
            fnv_bytes(data)
        );
    } else {
        out.extend_from_slice(b"val=None len=0 fnv=0000000000000000 err=");
        out.extend_from_slice(data);
        out.push(b'\n');
    }
}

struct CorpusCase {
    name: &'static str,
    src: &'static str,
    strict: bool,
    mode: u8,
}

fn corpus_cases() -> &'static [CorpusCase] {
    &[
        CorpusCase { name: "empty", src: "", strict: false, mode: 0 },
        CorpusCase { name: "arith", src: "1 + 2 * 3 - 4 / 2 % 3 ** 2;", strict: false, mode: 0 },
        CorpusCase { name: "precedence", src: "(1 + 2) * (3 - 4) << 2 >> 1 >>> 1 & 7 | 8 ^ 3;", strict: false, mode: 0 },
        CorpusCase { name: "compare", src: "a == b; a != b; a === b; a !== b; a < b; a <= b; a > b; a >= b; 'k' in o; x instanceof C;", strict: false, mode: 0 },
        CorpusCase { name: "logical", src: "a && b || c; (a && b) ?? c; a ?? (b || c); a ? b ? c : d : e;", strict: false, mode: 0 },
        CorpusCase { name: "assign-compound", src: "a = 1; a += 2; a -= 3; a *= 4; a /= 5; a %= 6; a **= 2; a <<= 1; a >>= 1; a >>>= 1; a &= 7; a |= 8; a ^= 9;", strict: false, mode: 0 },
        CorpusCase { name: "assign-logical", src: "a &&= b; a ||= c; a ??= d; o.p &&= x; o[k] ||= y; o.p ??= z;", strict: false, mode: 0 },
        CorpusCase { name: "update", src: "let x = 0; ++x; x++; --x; x--; ++o.p; o[k]--;", strict: false, mode: 0 },
        CorpusCase { name: "unary", src: "!a; ~a; +a; -a; typeof a; typeof undef; void 0; delete o.p; delete o[k]; delete 1;", strict: false, mode: 0 },
        CorpusCase { name: "delete-ident-sloppy", src: "var a = 1; delete a; delete globalX;", strict: false, mode: 0 },
        CorpusCase { name: "delete-ident-strict", src: "delete x;", strict: true, mode: 0 },
        CorpusCase { name: "numbers", src: "0; 42; 3.14159265; 1e-10; 1_000_000; 0xff_aa; 0b1010_0101; 0o77; 123456789012345678901234567890n; 0x10_20n;", strict: false, mode: 0 },
        CorpusCase { name: "octal-sloppy", src: "077; 089;", strict: false, mode: 0 },
        CorpusCase { name: "octal-strict", src: "077;", strict: true, mode: 0 },
        CorpusCase { name: "strings", src: "'a\\nb\\tc\\r\\v\\f\\b\\0\\x41\\u0042\\u{1F600}'; \"line\\\ncont\";", strict: false, mode: 0 },
        CorpusCase { name: "regexp", src: "/abc/gimsu; /a\\/b[c/d]+e$/v; let x = 10 / 2; x /= 5; const r = /=foo/g;", strict: false, mode: 0 },
        CorpusCase { name: "templates", src: "`plain`; `hi ${a} and ${b + 1}!`; tag`raw\\n\\u{ZZ}${x}end`;", strict: false, mode: 0 },
        CorpusCase { name: "arrays", src: "[1, , 2, ...xs, 3,];", strict: false, mode: 0 },
        CorpusCase { name: "objects", src: "({ a, b = 1, c: 2, [k]: 3, get p() { return 1; }, set p(v) {}, get [g]() { return 2; }, set [g](v) {}, *m(x) { yield x; }, async am() {}, __proto__: proto, ...rest });", strict: false, mode: 0 },
        CorpusCase { name: "dup-proto", src: "({ __proto__: a, '__proto__': b });", strict: false, mode: 0 },
        CorpusCase { name: "fn-decl-expr", src: "function f(a, b) { return a + b; } const g = function named(x) { return x ? named(x - 1) : 0; };", strict: false, mode: 0 },
        CorpusCase { name: "fn-params-complex", src: "function f(a = 1, { b, c: [d = 2, ...e] } = {}, ...rest) { return arguments.length; }", strict: false, mode: 0 },
        CorpusCase { name: "fn-mapped-args", src: "function f(a, b) { arguments[0] = 9; return function() { return a + b; }; }", strict: false, mode: 0 },
        CorpusCase { name: "fn-strict-params-err", src: "function f(a = 1) { 'use strict'; return a; }", strict: false, mode: 0 },
        CorpusCase { name: "arrows", src: "const a = x => x + 1; const b = (x, y) => ({ x, y }); const c = async x => await x; const d = async () => 1; const e = async(1, 2);", strict: false, mode: 0 },
        CorpusCase { name: "closures-captures", src: "function outer(a) { let b = 1; const c = 2; function mid() { return () => a + b++ + c; } return mid(); }", strict: false, mode: 0 },
        CorpusCase { name: "let-loop-cells", src: "const fns = []; for (let i = 0; i < 3; i++) { fns.push(() => i); }", strict: false, mode: 0 },
        CorpusCase { name: "var-hoist-block", src: "{ var x = 1; function h() { return x; } } x += 2;", strict: false, mode: 0 },
        CorpusCase { name: "class-basic", src: "class A { x = 1; #p = 2; get #q() { return this.#p; } set #q(v) { this.#p = v; } [k] = 3; [m]() { return this.#q; } static s = 4; static #sp = 5; static { this.#sp += 1; } static sm() { return this.#sp; } }", strict: false, mode: 0 },
        CorpusCase { name: "class-derived", src: "class B extends A { constructor(...args) { super(...args); this.z = super.foo(1); super.bar += 2; super[k] = 3; } method() { return #p in this; } }", strict: false, mode: 0 },
        CorpusCase { name: "class-expr-default-ctor", src: "const C = class Named extends Base { f = () => new.target; };", strict: false, mode: 0 },
        CorpusCase { name: "class-static-err", src: "class X { static prototype() {} }", strict: false, mode: 0 },
        CorpusCase { name: "class-priv-dup-err", src: "class X { #a; #a; }", strict: false, mode: 0 },
        CorpusCase { name: "generators", src: "function* g(xs) { yield; yield 1; yield* xs; return 2; } async function* ag(xs) { yield await 1; yield* xs; return await 2; }", strict: false, mode: 0 },
        CorpusCase { name: "for-loops", src: "for (;;) { break; } for (var k in o) { continue; } for (const [a, b] of xs) { f(a, b); } async function g(xs) { for await (let x of xs) { if (x) break; } }", strict: false, mode: 0 },
        CorpusCase { name: "for-destructure-super", src: "class B extends A { m() { for (super.x of [1]) {} for ([a, super[k]] of [[1, 2]]) {} } }", strict: false, mode: 0 },
        CorpusCase { name: "labels-switch", src: "outer: while (true) { do { switch (x) { case 1: break; case 2: continue outer; default: break outer; } } while (y); }", strict: false, mode: 0 },
        CorpusCase { name: "try-catch-finally", src: "try { a(); } catch ({ message = 'e' }) { b(message); } finally { c(); } try { d(); } catch { e(); } try { f(); } finally { g(); }", strict: false, mode: 0 },
        CorpusCase { name: "with-sloppy", src: "function f(o, a) { with (o) { let b = 1; a = x + b; delete y; return () => z; } }", strict: false, mode: 0 },
        CorpusCase { name: "with-strict-err", src: "with (o) { x; }", strict: true, mode: 0 },
        CorpusCase { name: "optional-chain", src: "a?.b; a?.b.c; a?.(); a?.b(1, 2); a?.[k]; (a?.b).c; a?.b?.(1, ...args);", strict: false, mode: 0 },
        CorpusCase { name: "optional-new-err", src: "new a?.b();", strict: false, mode: 0 },
        CorpusCase { name: "optional-tag-err", src: "a?.b`x`;", strict: false, mode: 0 },
        CorpusCase { name: "destructure-rest-assign", src: "({ a = 1, [k]: b = 2, ...rest } = src); [x = 1, , y, ...tail] = arr;", strict: false, mode: 0 },
        CorpusCase { name: "unicode-ident", src: "const caf\\u00e9 = 1; const \\u{61}b = caf\\u00e9 + ab;", strict: false, mode: 0 },
        CorpusCase { name: "dup-escaped-err", src: "let a = 1; let \\u0061 = 2;", strict: false, mode: 0 },
        CorpusCase { name: "intrinsics-core", src: "const v = __rt.vector(1, 2); const m = __rt.map('a', 1, 'b', 2); __rt.call(f, o, 1, 2); __rt.effect(12, v); __rt.atomCas(a, 1, 2); __rt.count(v); __rt.nth(v, 0); __rt.get(m, 'a'); __rt.getOr(m, 'a', 0); __rt.assoc(m, 'c', 3); __rt.dissoc(m, 'c'); __rt.conj(v, 3); __rt.popLast(v); const vb = __rt.vectorBuilder(); const mb = __rt.mapBuilder(); __rt.builderConj(vb, 1); __rt.builderAssoc(mb, 'k', 2); __rt.freeze(vb); __rt.atomNew(0); __rt.atomLoad(a); __rt.reduce(f, 0, v); __rt.need(x); __rt.needAll(x, y); __rt.formList(1, 2); __rt.formVector(1); __rt.formMap('k', 1); __rt.formSet(1, 2); __rt.structNew(1, 2);", strict: false, mode: 0 },
        CorpusCase { name: "intrinsic-bare-err", src: "const f = __rt;", strict: false, mode: 0 },
        CorpusCase { name: "intrinsic-unknown-err", src: "__rt.noSuchOp(1);", strict: false, mode: 0 },
        CorpusCase { name: "intrinsic-arity-err", src: "__rt.count(1, 2);", strict: false, mode: 0 },
        CorpusCase { name: "intrinsic-map-odd-err", src: "__rt.map('a');", strict: false, mode: 0 },
        CorpusCase { name: "intrinsic-effect-bad-err", src: "__rt.effect(70000, 1);", strict: false, mode: 0 },
        CorpusCase { name: "direct-eval-outer-fn", src: "function f(a, b) { let c = 3; return eval('a + b + c'); }", strict: false, mode: 0 },
        CorpusCase { name: "direct-eval-outer-class", src: "class D extends B { #p = 1; m() { return eval('super.x + this.#p'); } }", strict: false, mode: 0 },
        CorpusCase { name: "indirect-eval-sloppy", src: "var g = 1; let l = 2; function h() { return g + l; }", strict: false, mode: 1 },
        CorpusCase { name: "indirect-eval-strict", src: "var g = 1; let l = 2; function h() { return g + l; }", strict: true, mode: 1 },
        CorpusCase { name: "err-illegal-return", src: "return 1;", strict: false, mode: 0 },
        CorpusCase { name: "err-newline-throw", src: "throw\n1;", strict: false, mode: 0 },
        CorpusCase { name: "err-unary-exp", src: "-a ** 2;", strict: false, mode: 0 },
        CorpusCase { name: "err-nullish-mix", src: "a ?? b && c;", strict: false, mode: 0 },
        CorpusCase { name: "err-super-outside", src: "function f() { return super.x; }", strict: false, mode: 0 },
        CorpusCase { name: "err-new-target-outside", src: "new.target;", strict: false, mode: 0 },
        CorpusCase { name: "err-for-await-sync", src: "for await (const x of xs) {}", strict: false, mode: 0 },
        CorpusCase { name: "err-dup-binding", src: "let x = 1; const x = 2;", strict: false, mode: 0 },
        CorpusCase { name: "err-self-assign-strict", src: "(function f() { f = 1; })();", strict: true, mode: 0 },
        CorpusCase { name: "err-dup-param-strict", src: "function f(a, a) { return a; }", strict: true, mode: 0 },
        CorpusCase { name: "dup-param-sloppy", src: "function f(a, a) { return a; }", strict: false, mode: 0 },
        CorpusCase { name: "strict-eval-var-err", src: "let eval = 1;", strict: true, mode: 0 },
        CorpusCase { name: "strict-keyword-err", src: "let interface = 1;", strict: true, mode: 0 },
        CorpusCase { name: "shebang-comment", src: "#!/usr/bin/env node\n/* block */ // line\nconst x = 1;", strict: false, mode: 0 },
    ]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let repo_root = args.get(2).map(|s| s.as_str()).unwrap_or(".");
    let mut arena = IsolateArena::new(256 * 1024 * 1024).expect("arena");
    let mut out = Vec::new();
    arena.with(|| match mode {
        "repo" => {
            for rel in repo_files() {
                let full = format!("{repo_root}/{rel}");
                let bytes = fs::read(&full).unwrap_or_else(|e| panic!("read {full}: {e}"));
                push_repo_line(&mut out, rel, false, &bytes);
                push_repo_line(&mut out, rel, true, &bytes);
            }
        }
        "corpus" => {
            let cases = corpus_cases();
            let mut idx = 0usize;
            for c in cases {
                let m = if c.mode == 1 {
                    js_syntax::Mode::IndirectEval
                } else {
                    js_syntax::Mode::Script
                };
                let (ok, refused, data) = compile_bytes(c.src.as_bytes(), m, c.strict, &[]);
                push_corpus_result(&mut out, idx, c.name, ok, refused, &data);
                idx += 1;
            }

            let s_sloppy = extract_site("function f(a, b) { let c = 3; return eval('x'); }", false, 0);
            let u_de1 = utf8_to_u16("var d = a + b + c; d;");
            let (ok1, ref1, d1) = compile_runtime_bytes(&u_de1, js_syntax::Mode::DirectEval, false, 0, &s_sloppy);
            push_corpus_result(&mut out, idx, "direct-eval-sloppy", ok1, ref1, &d1);
            idx += 1;

            let u_dec = utf8_to_u16("var c = 10;");
            let (ok1b, ref1b, d1b) = compile_runtime_bytes(&u_dec, js_syntax::Mode::DirectEval, false, 0, &s_sloppy);
            push_corpus_result(&mut out, idx, "direct-eval-conflict", ok1b, ref1b, &d1b);
            idx += 1;

            let s_strict = extract_site("function f(a) { 'use strict'; const b = 2; return eval('x'); }", false, 0);
            let u_de2 = utf8_to_u16("var c = a + b; c;");
            let (ok2, ref2, d2) = compile_runtime_bytes(&u_de2, js_syntax::Mode::DirectEval, false, 0, &s_strict);
            push_corpus_result(&mut out, idx, "direct-eval-strict", ok2, ref2, &d2);
            idx += 1;

            let s_class = extract_site("class D extends B { #p = 1; constructor() { super(); eval('x'); } m() { return eval('y'); } }", false, 0);
            let u_de3 = utf8_to_u16("this.#p + new.target.name + super.x;");
            let (ok3, ref3, d3) = compile_runtime_bytes(&u_de3, js_syntax::Mode::DirectEval, false, 0, &s_class);
            push_corpus_result(&mut out, idx, "direct-eval-ctor", ok3, ref3, &d3);
            idx += 1;

            let s_with = extract_site("function f(o) { with (o) { return eval('x'); } }", false, 0);
            let u_de4 = utf8_to_u16("x = y + 1; delete z;");
            let (ok4, ref4, d4) = compile_runtime_bytes(&u_de4, js_syntax::Mode::DirectEval, false, 0, &s_with);
            push_corpus_result(&mut out, idx, "direct-eval-with", ok4, ref4, &d4);
            idx += 1;

            let (ok_bad, ref_bad, d_bad) = compile_runtime_bytes(&u_de1, js_syntax::Mode::DirectEval, false, 0, b"BAD!");
            push_corpus_result(&mut out, idx, "direct-eval-bad-site", ok_bad, ref_bad, &d_bad);
            idx += 1;

            let u_dyn1 = utf8_to_u16("function anonymous(a, b = 1\n) {\nreturn a + b;\n}");
            let (okd1, refd1, dd1) = compile_runtime_bytes(&u_dyn1, js_syntax::Mode::DynamicFunction, false, 29, &[]);
            push_corpus_result(&mut out, idx, "dynamic-fn-ok", okd1, refd1, &dd1);
            idx += 1;

            let u_dyn2 = utf8_to_u16("function anonymous(a) { return a; }");
            let (okd2, refd2, dd2) = compile_runtime_bytes(&u_dyn2, js_syntax::Mode::DynamicFunction, false, 10, &[]);
            push_corpus_result(&mut out, idx, "dynamic-fn-bad-boundary", okd2, refd2, &dd2);
            idx += 1;

            let (okd3, refd3, dd3) = compile_runtime_bytes(&u_dyn2, js_syntax::Mode::DynamicFunction, false, 0, &[]);
            push_corpus_result(&mut out, idx, "dynamic-fn-zero-boundary", okd3, refd3, &dd3);
        }
        "bench" => {
            let rt_bytes = fs::read(format!("{repo_root}/src/js_runtime.js")).expect("js_runtime.js");
            let mut small_sources = Vec::new();
            for rel in repo_files() {
                if *rel == "src/js_runtime.js" {
                    continue;
                }
                small_sources.push(fs::read(format!("{repo_root}/{rel}")).expect(rel));
            }
            let cases = corpus_cases();

            let _ = compile_bytes(&rt_bytes, js_syntax::Mode::Script, false, &[]);
            let mut rt_times = Vec::new();
            let mut rt_sum = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                let (ok, _, gsp) = compile_bytes(&rt_bytes, js_syntax::Mode::Script, false, &[]);
                let ns = t0.elapsed().as_nanos() as u64;
                assert!(ok);
                rt_sum = fnv_bytes(&gsp);
                rt_times.push(ns);
            }
            rt_times.sort();
            let _ = writeln!(out, "bench js-compile-runtime ms={:.3} checksum={rt_sum}", rt_times[2] as f64 / 1_000_000.0);

            let mut repo_times = Vec::new();
            let mut repo_sum = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                let mut s = 0u64;
                for _ in 0..10 {
                    for src in &small_sources {
                        let (ok, _, gsp) = compile_bytes(src, js_syntax::Mode::Script, false, &[]);
                        assert!(ok);
                        s ^= fnv_bytes(&gsp);
                    }
                }
                let ns = t0.elapsed().as_nanos() as u64;
                repo_sum = s;
                repo_times.push(ns);
            }
            repo_times.sort();
            let _ = writeln!(out, "bench js-compile-repo ms={:.3} checksum={repo_sum}", repo_times[2] as f64 / 1_000_000.0);

            let mut corp_times = Vec::new();
            let mut corp_sum = 0u64;
            for _ in 0..5 {
                let t0 = Instant::now();
                let mut s = 0u64;
                for _ in 0..20 {
                    for c in cases {
                        let m = if c.mode == 1 {
                            js_syntax::Mode::IndirectEval
                        } else {
                            js_syntax::Mode::Script
                        };
                        let (ok, _, data) = compile_bytes(c.src.as_bytes(), m, c.strict, &[]);
                        s = (s ^ (if ok { 1 } else { 0 }) ^ (data.len() as u64)).wrapping_mul(0x100000001b3);
                    }
                }
                let ns = t0.elapsed().as_nanos() as u64;
                corp_sum = s;
                corp_times.push(ns);
            }
            corp_times.sort();
            let _ = writeln!(out, "bench js-compile-corpus ms={:.3} checksum={corp_sum}", corp_times[2] as f64 / 1_000_000.0);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    });
    io::stdout().write_all(&out).expect("write stdout");
}
