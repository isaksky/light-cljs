// Differential oracle for Stage 7T: direct/indirect eval, new Function, URIError, and EvalError.
use light_cljs::evaluator::EvaluatorOptions;
use light_cljs::test_runner::{RunOutcome, TextOutput, run_script};
use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::Instant;

fn js_cases() -> Vec<(&'static str, &'static str)> {
    vec![
        ("eval-basic", "console.log(eval('1 + 2 * 3')); globalThis.lightCljsTestPassed = true;"),
        ("eval-non-str", "const o = { a: 1 }; console.log(eval(42), eval(true), eval(null), eval(undefined), eval(), eval(o) === o); globalThis.lightCljsTestPassed = true;"),
        ("eval-lexical-read", "const a = 10; let b = 20; console.log(eval('a + b')); globalThis.lightCljsTestPassed = true;"),
        ("eval-lexical-write", "let x = 1; eval('x = 99'); console.log(x); globalThis.lightCljsTestPassed = true;"),
        ("eval-closure", "function make(n) { return () => eval('n * 3'); } console.log(make(7)()); globalThis.lightCljsTestPassed = true;"),
        ("eval-nested", "function f(a) { const b = 3; return eval('a + b + eval(\"a * b\")'); } console.log(f(5)); globalThis.lightCljsTestPassed = true;"),
        ("eval-strict", "'use strict'; var s = 1; eval('var s = 2;'); console.log(s); globalThis.lightCljsTestPassed = true;"),
        ("eval-shadow", "const eval = s => 'local:' + s; console.log(eval('ok')); globalThis.lightCljsTestPassed = true;"),
        ("eval-indirect-comma", "globalThis.gv = 100; function f() { const gv = 7; return [eval('gv'), (0, eval)('gv')]; } console.log(f().join(',')); globalThis.lightCljsTestPassed = true;"),
        ("eval-indirect-global", "globalThis.gv2 = 55; function f() { const gv2 = 9; return globalThis.eval('gv2'); } console.log(f()); globalThis.lightCljsTestPassed = true;"),
        ("eval-indirect-alias", "globalThis.gv3 = 12; const e = eval; function f() { const gv3 = 34; return e('gv3'); } console.log(f()); globalThis.lightCljsTestPassed = true;"),
        ("eval-spread", "const a = ['4 + 5']; console.log(eval(...a)); globalThis.lightCljsTestPassed = true;"),
        ("eval-this", "function f() { return eval('this.v'); } console.log(f.call({ v: 77 })); globalThis.lightCljsTestPassed = true;"),
        ("eval-new-target", "function C() { return eval('new.target === C'); } console.log(new C(), C()); globalThis.lightCljsTestPassed = true;"),
        ("eval-syntax-err", "try { eval('let ='); } catch (e) { console.log(e.name, e instanceof SyntaxError); } globalThis.lightCljsTestPassed = true;"),
        ("eval-ref-err", "try { eval('noSuchVarXYZ'); } catch (e) { console.log(e.name); } globalThis.lightCljsTestPassed = true;"),
        ("fn-zero", "const f = new Function(); console.log(typeof f, f(), f.name); globalThis.lightCljsTestPassed = true;"),
        ("fn-body-only", "const f = new Function('return 42'); console.log(f()); globalThis.lightCljsTestPassed = true;"),
        ("fn-multi-param", "const f = new Function('a', 'b', 'return a + b * 10'); console.log(f(3, 4)); globalThis.lightCljsTestPassed = true;"),
        ("fn-comma-param", "const f = Function('a, b', 'return a * b'); console.log(f(6, 7)); globalThis.lightCljsTestPassed = true;"),
        ("fn-default-rest", "const f = new Function('a = 5', '...r', 'return a + r.length'); console.log(f(undefined, 1, 2, 3)); globalThis.lightCljsTestPassed = true;"),
        ("fn-global-scope", "globalThis.fx = 88; function outer() { const fx = 11; return new Function('return fx')(); } console.log(outer()); globalThis.lightCljsTestPassed = true;"),
        ("fn-coerce-arg", "const f = new Function({ toString() { return 'x'; } }, { toString() { return 'return x + 1'; } }); console.log(f(9)); globalThis.lightCljsTestPassed = true;"),
        ("fn-syntax-inject", "try { new Function('a) {', 'return 1'); } catch (e) { console.log(e.name); } globalThis.lightCljsTestPassed = true;"),
        ("fn-symbol-err", "try { new Function(Symbol('s')); } catch (e) { console.log(e.name); } globalThis.lightCljsTestPassed = true;"),
        ("err-uri-ctor", "const e = new URIError('bad'); console.log(e.name, e.message, e instanceof URIError, e instanceof Error, Error.isError(e)); globalThis.lightCljsTestPassed = true;"),
        ("err-uri-decode", "try { decodeURI('%E0%A4%A'); } catch (e) { console.log(e.name, e instanceof URIError); } globalThis.lightCljsTestPassed = true;"),
        ("err-eval-ctor", "const e = new EvalError('ev'); console.log(e.name, e.message, e instanceof EvalError, e instanceof Error, Error.isError(e)); globalThis.lightCljsTestPassed = true;"),
    ]
}

fn run_one(src: &str, limits: &EvaluatorOptions) -> Result<(RunOutcome, String), String> {
    let buf = Rc::new(RefCell::new(String::new()));
    let bc = buf.clone();
    let out: TextOutput = Rc::new(move |s| { bc.borrow_mut().push_str(s); Ok(()) });
    let err: TextOutput = Rc::new(|_| Ok(()));
    let outcome = run_script(src, limits, out, err)?;
    let text = buf.borrow().clone();
    Ok((outcome, text))
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "js".to_string());
    let mut out_bytes = Vec::new();
    let limits = EvaluatorOptions::default();
    match mode.as_str() {
        "js" => {
            for (name, src) in js_cases() {
                let wrapped = format!("(() => {{ {src} }})()");
                match run_one(&wrapped, &limits) {
                    Ok((outcome, text)) => {
                        let tag = match outcome {
                            RunOutcome::Passed => "ok",
                            RunOutcome::Failed => "fail",
                            RunOutcome::Unfinished => "unfinished",
                        };
                        let trimmed = text.strip_suffix('\n').unwrap_or(&text);
                        let _ = writeln!(out_bytes, "{name}\t{tag}\t{trimmed}");
                    }
                    Err(msg) => {
                        let _ = writeln!(out_bytes, "{name}\terr\t{msg}");
                    }
                }
            }
        }
        "bench" => {
            let s_eval = "(() => { let total = 0; for (let i = 0; i < 50; i++) { total = (total + eval(i + ' * 2 + 1')) | 0; } console.log(total); globalThis.lightCljsTestPassed = true; })()";
            let s_fn = "(() => { let total = 0; for (let i = 0; i < 50; i++) { const f = new Function('a', 'b', 'return a + b + ' + i); total = (total + f(i, 3)) | 0; } console.log(total); globalThis.lightCljsTestPassed = true; })()";
            let _ = run_one(s_eval, &limits);
            let _ = run_one(s_fn, &limits);
            let mut c_eval = String::new();
            let t0 = Instant::now();
            for _ in 0..5 {
                let (_, c) = run_one(s_eval, &limits).expect("eval bench");
                c_eval = c.trim().to_string();
            }
            let d_eval = t0.elapsed().as_nanos() as u64;
            let mut c_fn = String::new();
            let t1 = Instant::now();
            for _ in 0..5 {
                let (_, c) = run_one(s_fn, &limits).expect("fn bench");
                c_fn = c.trim().to_string();
            }
            let d_fn = t1.elapsed().as_nanos() as u64;
            let _ = writeln!(out_bytes, "BENCH vm-eval-compile {:.3} {}", d_eval as f64 / 1_000_000.0, c_eval);
            let _ = writeln!(out_bytes, "BENCH vm-new-function {:.3} {}", d_fn as f64 / 1_000_000.0, c_fn);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out_bytes).expect("write stdout");
}
