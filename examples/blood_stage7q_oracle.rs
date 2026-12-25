// Differential oracle for Stage 7Q: Promise, microtasks, async/await, and combinators.
use light_cljs::evaluator::EvaluatorOptions;
use light_cljs::test_runner::{RunOutcome, TextOutput, run_script};
use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::Instant;

fn js_cases() -> Vec<(&'static str, &'static str)> {
    vec![
        ("prom-resolve-then", "Promise.resolve(21).then(x => x * 2).then(x => console.log(x)); globalThis.lightCljsTestPassed = true;"),
        ("prom-reject-catch", "Promise.reject('boom').catch(e => console.log('caught:' + e)); globalThis.lightCljsTestPassed = true;"),
        ("prom-throw-in-executor", "new Promise(() => { throw 'ex'; }).catch(e => console.log(e)); globalThis.lightCljsTestPassed = true;"),
        ("prom-single-settle", "new Promise((res, rej) => { res(1); res(2); rej('no'); }).then(x => console.log(x)); globalThis.lightCljsTestPassed = true;"),
        ("prom-chain-throw", "Promise.resolve(1).then(() => { throw 'err'; }).then(() => console.log('skip')).catch(e => console.log(e)); globalThis.lightCljsTestPassed = true;"),
        ("prom-passthrough", "Promise.resolve(99).then(null).then(x => console.log(x)); globalThis.lightCljsTestPassed = true;"),
        ("prom-passthrough-rej", "Promise.reject('p').then(x => console.log(x)).catch(e => console.log(e)); globalThis.lightCljsTestPassed = true;"),
        ("prom-finally-ok", "Promise.resolve(7).finally(() => console.log('fin')).then(x => console.log(x)); globalThis.lightCljsTestPassed = true;"),
        ("prom-finally-err", "Promise.reject('bad').finally(() => console.log('fin')).catch(e => console.log(e)); globalThis.lightCljsTestPassed = true;"),
        ("prom-microtask-order", "const log = []; log.push('a'); queueMicrotask(() => log.push('m1')); Promise.resolve().then(() => log.push('p1')).then(() => log.push('p2')); queueMicrotask(() => { log.push('m2'); console.log(log.join(',')); }); log.push('b'); globalThis.lightCljsTestPassed = true;"),
        ("prom-all", "Promise.all([Promise.resolve(1), 2, Promise.resolve(3)]).then(a => console.log(a.join(','))); globalThis.lightCljsTestPassed = true;"),
        ("prom-all-empty", "Promise.all([]).then(a => console.log(a.length)); globalThis.lightCljsTestPassed = true;"),
        ("prom-all-rej", "Promise.all([Promise.resolve(1), Promise.reject('x')]).catch(e => console.log(e)); globalThis.lightCljsTestPassed = true;"),
        ("prom-all-settled", "Promise.allSettled([Promise.resolve(5), Promise.reject('e')]).then(a => console.log(a.map(x => x.status + ':' + (x.value !== undefined ? x.value : x.reason)).join(','))); globalThis.lightCljsTestPassed = true;"),
        ("prom-race", "Promise.race([Promise.resolve('first'), Promise.resolve('second')]).then(v => console.log(v)); globalThis.lightCljsTestPassed = true;"),
        ("prom-any", "Promise.any([Promise.reject('a'), Promise.resolve('ok'), Promise.reject('b')]).then(v => console.log(v)); globalThis.lightCljsTestPassed = true;"),
        ("prom-any-empty", "Promise.any([]).catch(e => console.log(e.name)); globalThis.lightCljsTestPassed = true;"),
        ("prom-with-resolvers", "const wr = Promise.withResolvers(); wr.promise.then(v => console.log(v)); wr.resolve(123); globalThis.lightCljsTestPassed = true;"),
        ("prom-self-cycle", "let r; const p = new Promise(res => { r = res; }); r(p); p.catch(e => console.log(e.name)); globalThis.lightCljsTestPassed = true;"),
        ("prom-thenable", "Promise.resolve({ then(res) { res(55); res(66); } }).then(v => console.log(v)); globalThis.lightCljsTestPassed = true;"),
        ("async-basic", "(async () => { const a = await Promise.resolve(20); const b = await 22; console.log(a + b); })(); globalThis.lightCljsTestPassed = true;"),
        ("async-try-catch", "(async () => { try { await Promise.reject('nope'); console.log('bad'); } catch (e) { console.log('ok:' + e); } })(); globalThis.lightCljsTestPassed = true;"),
        ("async-nested", "async function inc(x) { return (await Promise.resolve(x)) + 1; } (async () => { console.log(await inc(await inc(40))); })(); globalThis.lightCljsTestPassed = true;"),
        ("async-return-promise", "async function f() { return Promise.resolve(77); } f().then(v => console.log(v)); globalThis.lightCljsTestPassed = true;"),
        ("async-throw", "async function f() { throw 'kapow'; } f().catch(e => console.log(e)); globalThis.lightCljsTestPassed = true;"),
        ("prom-unhandled", "Promise.reject('unhandled!'); globalThis.lightCljsTestPassed = true;"),
    ]
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "js".to_string());
    let mut out_bytes = Vec::new();
    let limits = EvaluatorOptions::default();
    match mode.as_str() {
        "js" => {
            for (name, src) in js_cases() {
                let buf = Rc::new(RefCell::new(String::new()));
                let bc = buf.clone();
                let out: TextOutput = Rc::new(move |s| { bc.borrow_mut().push_str(s); Ok(()) });
                let err: TextOutput = Rc::new(|_| Ok(()));
                let wrapped = format!("(() => {{ {src} }})()");
                match run_script(&wrapped, &limits, out, err) {
                    Ok(outcome) => {
                        let tag = match outcome {
                            RunOutcome::Passed => "ok",
                            RunOutcome::Failed => "fail",
                            RunOutcome::Unfinished => "unfinished",
                        };
                        let text = buf.borrow();
                        let trimmed = text.strip_suffix('\n').unwrap_or(&text);
                        let _ = writeln!(out_bytes, "{name} {tag} {trimmed}");
                    }
                    Err(msg) => {
                        let _ = writeln!(out_bytes, "{name} err {msg}");
                    }
                }
            }
        }
        "bench" => {
            let script = "(() => { let total = 0; function step(n) { if (n === 0) { console.log(total); globalThis.lightCljsTestPassed = true; return; } let p = Promise.resolve(0); for (let i = 0; i < 20; i++) { p = p.then(x => x + 1); } p.then(x => { total += x; step(n - 1); }); } step(50); })()";
            let buf = Rc::new(RefCell::new(String::new()));
            let bc = buf.clone();
            let out: TextOutput = Rc::new(move |s| { bc.borrow_mut().push_str(s); Ok(()) });
            let err: TextOutput = Rc::new(|_| Ok(()));
            let t0 = Instant::now();
            let _ = run_script(script, &limits, out, err).expect("bench");
            let dt = t0.elapsed().as_nanos() as u64;
            let sum = buf.borrow().trim().to_string();
            let _ = writeln!(out_bytes, "bench vm-promise-chain ms={:.3} checksum={sum}", dt as f64 / 1_000_000.0);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out_bytes).expect("write stdout");
}
