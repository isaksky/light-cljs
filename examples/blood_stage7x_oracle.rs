// Differential oracle for Stage 7X: Method JIT + call-shape planning.
use light_cljs::evaluator::EvaluatorOptions;
use light_cljs::test_runner::{TextOutput, run_script};
use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::Instant;

fn run_expr(src: &str) -> String {
    let limits = EvaluatorOptions::default();
    let wrapped = format!("(() => {{ const __r = (() => {{ {src} }})(); console.log(__r); globalThis.lightCljsTestPassed = true; }})()");
    let buf = Rc::new(RefCell::new(String::new()));
    let bc = buf.clone();
    let out: TextOutput = Rc::new(move |s| { bc.borrow_mut().push_str(s); Ok(()) });
    let err: TextOutput = Rc::new(|_| Ok(()));
    run_script(&wrapped, &limits, out, err).unwrap_or_else(|e| panic!("run_script failed ({e}) on: {src}"));
    buf.borrow().trim_end_matches('\n').to_string()
}

fn best_of_5(src: &str) -> (u64, String) {
    let mut best = u64::MAX;
    let mut chk = String::new();
    for _ in 0..5 {
        let t0 = Instant::now();
        let v = run_expr(src);
        let dt = t0.elapsed().as_nanos() as u64;
        if dt < best { best = dt; }
        chk = v;
    }
    (best, chk)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "parity".to_string());
    let mut out_bytes = Vec::new();
    match mode.as_str() {
        "parity" => {
            let cases: Vec<(&str, &str)> = vec![
                ("fib-21", "function fib(n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); } return String(fib(21));"),
                ("fib-closure-20", "const fib = function f(n) { return n < 2 ? n : f(n - 1) + f(n - 2); }; return String(fib(20));"),
                ("mutual-rec-even-odd", "function even(n) { return n === 0 ? true : odd(n - 1); } function odd(n) { return n === 0 ? false : even(n - 1); } return String(even(120) + ':' + odd(121) + ':' + even(121));"),
                ("tak-14-10-6", "function tak(x, y, z) { return y < x ? tak(tak(x - 1, y, z), tak(y - 1, z, x), tak(z - 1, x, y)) : z; } return String(tak(14, 10, 6));"),
                ("ack-3-6", "function ack(m, n) { return m === 0 ? n + 1 : n === 0 ? ack(m - 1, 1) : ack(m - 1, ack(m, n - 1)); } return String(ack(3, 6));"),
                ("multi-arg-6", "function sum6(a, b, c, d, e, f) { return a + b + c + d + e + f; } let acc = 0; for (let i = 0; i < 100; i++) acc += sum6(i, i + 1, i + 2, i + 3, i + 4, i + 5); return String(acc);"),
                ("higher-order-fn", "function inc(x) { return x + 1; } function dbl(x) { return x * 2; } function apply(fn, x) { return fn(x); } let s = 0; for (let i = 0; i < 50; i++) s += apply(i % 2 === 0 ? inc : dbl, i); return String(s);"),
                ("loop-in-fn", "function sumLoop(n) { let s = 0; for (let i = 0; i < n; i++) s = (s + i) | 0; return s; } let t = 0; for (let r = 0; r < 25; r++) t = (t + sumLoop(1000 + r)) | 0; return String(t);"),
                ("bitwise-in-fn", "function mix(x, y) { return ((x ^ y) + ((x & y) << 1) - (y >>> 1)) | 0; } let s = 17; for (let i = 0; i < 200; i++) s = mix(s, i * 3 + 1); return String(s);"),
                ("mixed-type-deopt", "function add(a, b) { return a + b; } let s = 0; for (let i = 0; i < 40; i++) s = add(s, i); return String(s) + ':' + add('ab', 'cd') + ':' + add(10, 20);"),
                ("nan-negzero-cmp", "function f(a, b) { return (a < b ? 1 : 0) + (a <= b ? 2 : 0) + (a === b ? 4 : 0) + (a % b === 0 ? 8 : 0); } return String(f(NaN, 1) + ':' + f(1, NaN) + ':' + f(-4, 2) + ':' + f(7, 3) + ':' + (1 / (-4 % 2) < 0));"),
                ("global-reassign", "globalThis.g = 1; function addG(x) { return x + globalThis.g; } let s = 0; for (let i = 0; i < 30; i++) s += addG(i); globalThis.g = 10; for (let i = 0; i < 30; i++) s += addG(i); return String(s);"),
                ("method-call-this", "const box = { v: 7, add(n) { return n <= 0 ? 0 : n + this.add(n - 1); }, getV(x) { return typeof x; } }; function run(b) { let s = 0; for (let i = 0; i < 40; i++) s += b.add(5); return s + ':' + b.getV(1) + ':' + b.getV('a') + ':' + b.getV(true) + ':' + b.getV(undefined) + ':' + b.getV(null); } return String(run(box));"),
                ("combined-loop-and-method", "function helper(x) { return (x * 3 + 1) | 0; } let total = 0; for (let i = 0; i < 500; i++) total = (total + helper(i)) | 0; return String(total);"),
            ];
            for (name, src) in cases {
                let v = run_expr(src);
                let _ = writeln!(out_bytes, "{name}\t{v}");
            }
        }
        "bench" => {
            let benches: Vec<(&str, &str)> = vec![
                ("vm-fib-rec", "function fib(n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); } return fib(21);"),
                ("vm-fib-28", "function fib(n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); } return fib(28);"),
                ("vm-tak", "function tak(x, y, z) { return y < x ? tak(tak(x - 1, y, z), tak(y - 1, z, x), tak(z - 1, x, y)) : z; } return tak(18, 12, 6);"),
                ("vm-mutual-rec", "function even(n) { return n === 0 ? 1 : odd(n - 1); } function odd(n) { return n === 0 ? 0 : even(n - 1); } let s = 0; for (let i = 0; i < 100; i++) s += even(400); return s;"),
                ("vm-call-chain", "function f1(x) { return x + 1; } function f2(x) { return f1(x) * 2; } function f3(x) { return f2(x) - 3; } function f4(x) { return f3(x) ^ x; } let s = 0; for (let i = 0; i < 10000; i++) s = (s + f4(i)) | 0; return s;"),
                ("vm-loop-in-fn", "function sumLoop(n) { let s = 0; for (let i = 0; i < n; i++) s = (s + i) | 0; return s; } let t = 0; for (let r = 0; r < 100; r++) t = (t + sumLoop(1000)) | 0; return t;"),
            ];
            for (name, src) in benches {
                let (ns, chk) = best_of_5(src);
                let _ = writeln!(out_bytes, "BENCH {name} {:.3} {chk}", ns as f64 / 1_000_000.0);
            }
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out_bytes).expect("write stdout");
}
