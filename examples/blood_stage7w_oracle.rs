// Differential oracle for Stage 7W: numeric-loop JIT + interpreter hot-loop tuning.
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
                ("sum-global-50k", "let s = 0; for (let i = 0; i < 50000; i++) { s = (s + i) | 0; } return String(s);"),
                ("sum-local-50k", "function f(n) { let s = 0; for (let i = 0; i < n; i++) { s = s + i; } return s; } return String(f(50000));"),
                ("bitwise-loop", "function f(n) { let x = 1; for (let i = 0; i < n; i++) { x = (x ^ (i << 1)) | 0; } return x; } return String(f(10000));"),
                ("f64-math-loop", "function f(n) { let s = 1.5; for (let i = 1; i < n; i++) { s = s + (i * 0.25) - (i % 3); } return s; } return String(f(4000));"),
                ("nested-loops", "function f() { let s = 0; for (let i = 0; i < 50; i++) { for (let j = 0; j < 200; j++) { s = (s + i + j) | 0; } } return s; } return String(f());"),
                ("mid-loop-break", "function f(n) { let s = 0; for (let i = 0; i < n; i++) { if (i === 1234) { s += 7; break; } s += i; } return s; } return String(f(5000));"),
                ("overflow-widen", "function f() { let s = 562949953421310; for (let i = 0; i < 5000; i++) { s = s + 1000000000000; } return s; } return String(f());"),
                ("arr-elem-read", "function f() { const a = []; for (let i = 0; i < 64; i++) a.push(i + 1); let s = 0; for (let r = 0; r < 100; r++) { for (let i = 0; i < a.length; i++) s = (s + a[i]) | 0; } return s; } return String(f());"),
                ("ta-i32-read", "function f() { const a = new Int32Array(512); for (let i = 0; i < 512; i++) a[i] = i * 3 + 1; let s = 0; for (let i = 0; i < a.length; i++) s = (s + a[i]) | 0; return s; } return String(f());"),
                ("ta-f64-read", "function f() { const a = new Float64Array(128); for (let i = 0; i < 128; i++) a[i] = i + 0.5; let s = 0; for (let i = 0; i < a.length; i++) s += a[i]; return s; } return String(f());"),
                ("vm-typed-array", "const a = new Int32Array(2048); let total = 0; for (let r = 0; r < 10; r++) { a.fill(r + 1); for (let i = 1; i < a.length; i++) a[i] = (a[i] + a[i - 1]) | 0; total = (total + a[a.length - 1]) | 0; } return String(total);"),
                ("vm-fib-rec", "function fib(n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); } return String(fib(21));"),
            ];
            for (name, src) in cases {
                let v = run_expr(src);
                let _ = writeln!(out_bytes, "{name}\t{v}");
            }
        }
        "bench" => {
            let benches: Vec<(&str, &str)> = vec![
                ("vm-loop-sum", "let s = 0; for (let i = 0; i < 50000; i++) { s = (s + i) | 0; } return s;"),
                ("vm-loop-sum-1m", "function sum1m(n) { let s = 0; for (let i = 0; i < n; i++) { s = (s + i) | 0; } return s; } return sum1m(1000000);"),
                ("vm-fib-rec", "function fib(n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); } return fib(21);"),
                ("vm-typed-array", "const a = new Int32Array(2048); let total = 0; for (let r = 0; r < 10; r++) { a.fill(r + 1); for (let i = 1; i < a.length; i++) a[i] = (a[i] + a[i - 1]) | 0; total = (total + a[a.length - 1]) | 0; } return total;"),
                ("vm-ta-read-sum", "function rd() { const a = new Int32Array(4096); for (let i = 0; i < 4096; i++) a[i] = (i & 255) + 1; let s = 0; for (let r = 0; r < 50; r++) { for (let i = 0; i < 4096; i++) s = (s + a[i]) | 0; } return s; } return rd();"),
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
