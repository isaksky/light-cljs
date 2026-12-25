// Differential oracle for Stage 7V: GC, ephemerons, reclamation, and bounded heap growth.
use light_cljs::evaluator::EvaluatorOptions;
use light_cljs::runtime_manifest::DEV_RUNTIME;
use light_cljs::test_runner::{TextOutput, run_script};
use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::Instant;

fn run_script_str(src: &str) -> String {
    let limits = EvaluatorOptions::default();
    let buf = Rc::new(RefCell::new(String::new()));
    let bc = buf.clone();
    let out: TextOutput = Rc::new(move |s| { bc.borrow_mut().push_str(s); Ok(()) });
    let err: TextOutput = Rc::new(|_| Ok(()));
    run_script(src, &limits, out, err).unwrap_or_else(|e| panic!("run_script failed ({e}) on: {}", &src[..src.len().min(120)]));
    buf.borrow().trim_end_matches('\n').to_string()
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "parity".to_string());
    let mut out_bytes = Vec::new();
    match mode.as_str() {
        "parity" => {
            let cases: Vec<(&str, String)> = vec![
                ("temp-obj-closure-churn", r#"(() => {
                    let acc = 0;
                    for (let i = 0; i < 20000; i++) {
                        const o = { a: i, b: i + 1, c: [i, i * 2] };
                        const f = (x) => x + o.a;
                        acc += f(o.b) - o.c[0];
                    }
                    console.log(String(acc));
                    globalThis.lightCljsTestPassed = true;
                })()"#.to_string()),
                ("temp-string-churn", r#"(() => {
                    let last = '';
                    let total = 0;
                    for (let i = 0; i < 10000; i++) {
                        const s = 'item-' + i + '-' + (i * 7);
                        total += s.length;
                        if (i === 9999) last = s;
                    }
                    console.log(total + '|' + last);
                    globalThis.lightCljsTestPassed = true;
                })()"#.to_string()),
                ("temp-bigint-churn", r#"(() => {
                    let sum = 0n;
                    const base = 9007199254740993n;
                    for (let i = 0n; i < 3000n; i++) {
                        sum += (base + i) - base;
                    }
                    console.log(sum.toString());
                    globalThis.lightCljsTestPassed = true;
                })()"#.to_string()),
                ("temp-buffer-ta-churn", r#"(() => {
                    let sum = 0;
                    for (let i = 0; i < 120; i++) {
                        const ab = new ArrayBuffer(2048);
                        const ta = new Int32Array(ab);
                        const dv = new DataView(ab);
                        ta[0] = i;
                        ta[1] = i * 3;
                        dv.setInt32(8, i * 5, true);
                        sum += ta[0] + ta[1] + dv.getInt32(8, true);
                    }
                    console.log(String(sum));
                    globalThis.lightCljsTestPassed = true;
                })()"#.to_string()),
                ("cycles-and-survive", r#"(() => {
                    for (let i = 0; i < 800; i++) {
                        const a = { i };
                        const b = { peer: a };
                        a.peer = b;
                    }
                    const r1 = { tag: 'alpha' };
                    const r2 = { tag: 'beta', back: r1 };
                    r1.next = r2;
                    console.log(r1.next.back.tag + ':' + r1.next.tag);
                    globalThis.lightCljsTestPassed = true;
                })()"#.to_string()),
                ("complex-objects-survive", r#"(() => {
                    class Base { constructor(x) { this.x = x; } val() { return this.x * 2; } }
                    class Sub extends Base {
                        #s = 0;
                        constructor(x) { super(x); this.#s = x + 5; }
                        read() { return super.val() + this.#s; }
                    }
                    const sub = new Sub(11);
                    function mkArgs(a, b) { a = a + 3; return [arguments[0], arguments[1], b]; }
                    const ar = mkArgs(4, 9);
                    const prx = new Proxy({ k: 7 }, { get(t, p) { return p === 'k' ? t.k * 3 : t[p]; } });
                    const rev = Proxy.revocable({ z: 99 }, {});
                    function add(a, b) { return this.base + a + b; }
                    const bfn = add.bind({ base: 100 }, 20);
                    for (let i = 0; i < 600; i++) { ({ pad: i }); }
                    const zv = rev.proxy.z;
                    rev.revoke();
                    let threw = false;
                    try { void rev.proxy.z; } catch (e) { threw = true; }
                    console.log([sub.read(), ar.join(','), prx.k, zv, threw, bfn(3)].join('|'));
                    globalThis.lightCljsTestPassed = true;
                })()"#.to_string()),
                ("weakmap-weakset-ephemeron", r#"(() => {
                    globalThis.wm = new WeakMap();
                    globalThis.ws = new WeakSet();
                    const k1 = { id: 1 }, k2 = { id: 2 }, k3 = { id: 3 };
                    globalThis.wm.set(k1, k2);
                    globalThis.wm.set(k2, k3);
                    globalThis.wm.set(k3, { ans: 42 });
                    globalThis.ws.add(k1);
                    globalThis.k1 = k1;
                    for (let i = 0; i < 500; i++) {
                        const dk = { i };
                        globalThis.wm.set(dk, { back: dk });
                        globalThis.ws.add(dk);
                    }
                    const a = globalThis.wm.get(globalThis.k1);
                    const b = globalThis.wm.get(a);
                    const c = globalThis.wm.get(b);
                    console.log(c.ans + '|' + globalThis.ws.has(globalThis.k1) + '|' + globalThis.wm.has(globalThis.k1));
                    globalThis.lightCljsTestPassed = true;
                })()"#.to_string()),
                ("generator-survive", r#"(() => {
                    function* gen(n) {
                        let x = n;
                        const d = yield x;
                        x += d;
                        yield x;
                        return x * 2;
                    }
                    globalThis.g = gen(10);
                    globalThis.g0 = globalThis.g.next().value;
                    for (let i = 0; i < 600; i++) { ({ g: i }); }
                    const a = globalThis.g.next(5).value;
                    const b = globalThis.g.next().value;
                    console.log(globalThis.g0 + '|' + a + '|' + b);
                    globalThis.lightCljsTestPassed = true;
                })()"#.to_string()),
                ("promise-async-gc", r#"(() => {
                    async function chain(n) {
                        let acc = 0;
                        for (let i = 0; i < n; i++) {
                            const o = { v: await Promise.resolve(i) };
                            acc += o.v;
                        }
                        console.log(String(acc));
                        globalThis.lightCljsTestPassed = true;
                    }
                    chain(100);
                })()"#.to_string()),
                ("rt-repeated-eval-gc", format!(r#"(() => {{
                    globalThis.__lightRt = {DEV_RUNTIME};
                    const rt = globalThis.__lightRt;
                    const c = rt.core;
                    let last = '';
                    for (let r = 0; r < 20; r++) {{
                        let acc = 0;
                        for (let i = 0; i < 20; i++) {{
                            const v = rt.vector(i, i + 1, i + 2);
                            const m = rt.mapFromArray([rt.keyword(null, 'k'), v]);
                            acc += c.prStr(m).length;
                        }}
                        last = String(acc);
                    }}
                    console.log(last);
                    globalThis.lightCljsTestPassed = true;
                }})()"#)),
            ];
            for (name, src) in cases {
                let v = run_script_str(&src);
                let _ = writeln!(out_bytes, "{name}\t{v}");
            }
        }
        "bench" => {
            let b1 = r#"(() => {
                let acc = 0;
                for (let i = 0; i < 50000; i++) {
                    const o = { a: i, b: i + 1 };
                    const f = (x) => x + o.a;
                    acc += f(o.b) - i;
                }
                console.log(String(acc));
                globalThis.lightCljsTestPassed = true;
            })()"#;
            let t0 = Instant::now();
            let r1 = run_script_str(b1);
            let d1 = t0.elapsed().as_nanos() as u64;

            let b2 = r#"(() => {
                let total = 0;
                for (let i = 0; i < 50000; i++) {
                    const s = 'item-' + i + '-' + (i * 3);
                    total += s.length;
                }
                console.log(String(total));
                globalThis.lightCljsTestPassed = true;
            })()"#;
            let t1 = Instant::now();
            let r2 = run_script_str(b2);
            let d2 = t1.elapsed().as_nanos() as u64;

            let b3 = r#"(() => {
                let sum = 0;
                for (let i = 0; i < 200; i++) {
                    const ab = new ArrayBuffer(16384);
                    const u8 = new Uint8Array(ab);
                    u8[0] = i & 255;
                    u8[16383] = (i * 3) & 255;
                    sum += u8[0] + u8[16383];
                }
                console.log(String(sum));
                globalThis.lightCljsTestPassed = true;
            })()"#;
            let t2 = Instant::now();
            let r3 = run_script_str(b3);
            let d3 = t2.elapsed().as_nanos() as u64;

            let boot_only = format!("(() => {{ globalThis.__lightRt = {DEV_RUNTIME}; globalThis.lightCljsTestPassed = true; }})()");
            let tb0 = Instant::now();
            let _ = run_script_str(&boot_only);
            let d_boot = tb0.elapsed().as_nanos() as u64;

            let rt_script = format!(r#"(() => {{
                globalThis.__lightRt = {DEV_RUNTIME};
                const rt = globalThis.__lightRt;
                const c = rt.core;
                let sum = 0;
                for (let r = 0; r < 50; r++) {{
                    let acc = 0;
                    for (let i = 0; i < 40; i++) {{
                        const v = rt.vector(i, i + 1, i + 2);
                        const m = rt.mapFromArray([rt.keyword(null, 'k'), v]);
                        acc += c.prStr(m).length;
                    }}
                    sum += acc;
                }}
                console.log(String(sum));
                globalThis.lightCljsTestPassed = true;
            }})()"#);
            let t3 = Instant::now();
            let r4 = run_script_str(&rt_script);
            let d4_total = t3.elapsed().as_nanos() as u64;
            let d4 = d4_total.saturating_sub(d_boot);

            let _ = writeln!(out_bytes, "INFO gc-rt-50-rounds boot_ms={:.3} total_ms={:.3}", d_boot as f64 / 1_000_000.0, d4_total as f64 / 1_000_000.0);
            let _ = writeln!(out_bytes, "BENCH gc-obj-closure-50k {:.3} {r1}", d1 as f64 / 1_000_000.0);
            let _ = writeln!(out_bytes, "BENCH gc-string-50k {:.3} {r2}", d2 as f64 / 1_000_000.0);
            let _ = writeln!(out_bytes, "BENCH gc-buffer-200x16k {:.3} {r3}", d3 as f64 / 1_000_000.0);
            let _ = writeln!(out_bytes, "BENCH gc-rt-50-rounds {:.3} {r4}", d4 as f64 / 1_000_000.0);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out_bytes).expect("write stdout");
}
