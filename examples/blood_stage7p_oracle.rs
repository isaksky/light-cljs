// Stage 7P benchmark oracle: compiles & executes a 50-invocation user defmacro program in Rust light-cljs.
use light_cljs::eval_session::{EvalOptions, EvalSession};
use std::io::{self, Write};
use std::time::Instant;

fn build_macro_bench_src() -> String {
    let mut s = String::from("(defmacro add-scaled [a b] `(+ (* ~a 3) ~b))\n(+");
    for k in 0..50u64 {
        s.push_str(&format!(" (add-scaled {k} 1)"));
    }
    s.push_str(")\n");
    s
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let mut out = Vec::new();
    match mode {
        "bench" => {
            let src = build_macro_bench_src();
            let t0 = Instant::now();
            let mut session = EvalSession::new(EvalOptions::default()).expect("session");
            let v = session.eval_string(&src).expect("eval").value;
            let chk = session.print(v).expect("print");
            session.release(v).expect("rel");
            let dt = t0.elapsed().as_nanos() as u64;
            let _ = writeln!(out, "bench macro-50x ms={:.3} checksum={chk}", dt as f64 / 1_000_000.0);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out).expect("write stdout");
}
