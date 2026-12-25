// Differential oracle for Stage 7S: async generators, for-await, ES2023 Array methods, stable merge sort, and Error.isError.
use light_cljs::evaluator::EvaluatorOptions;
use light_cljs::test_runner::{RunOutcome, TextOutput, run_script};
use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::Instant;

fn js_cases() -> Vec<(&'static str, &'static str)> {
    vec![
        ("agen-basic", "async function* g() { yield 1; yield 2; yield 3; } (async () => { const a = []; for await (const x of g()) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-await-body", "async function* g() { yield await Promise.resolve(10); yield await Promise.resolve(20); } (async () => { const a = []; for await (const x of g()) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-concurrent-next", "async function* g() { yield await Promise.resolve('a'); yield 'b'; yield await Promise.resolve('c'); } const it = g(); Promise.all([it.next(), it.next(), it.next(), it.next()]).then(rs => { console.log(rs.map(r => r.value + ':' + r.done).join(',')); globalThis.lightCljsTestPassed = true; });"),
        ("agen-send", "async function* g() { const x = yield 10; const y = yield x + 5; return y * 2; } (async () => { const it = g(); console.log((await it.next()).value, (await it.next(3)).value, (await it.next(4)).value, (await it.next()).done); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-return-finally", "async function* g() { try { yield 1; yield 2; } finally { console.log('fin'); } } (async () => { const it = g(); console.log((await it.next()).value, (await it.return(99)).value, (await it.next()).done); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-return-promise", "async function* g() { try { yield 1; } finally { console.log('fin'); } } (async () => { const it = g(); const a = await it.next(); const b = await it.return(Promise.resolve(77)); console.log(a.value, b.value, b.done); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-return-start", "async function* g() { yield 1; } (async () => { const it = g(); const r = await it.return(Promise.resolve(7)); console.log(r.value, r.done, (await it.next()).done); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-return-completed", "async function* g() { yield 1; } (async () => { const it = g(); await it.next(); await it.next(); const r = await it.return(Promise.resolve(88)); console.log(r.value, r.done); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-throw-caught", "async function* g() { try { yield 1; } catch (e) { yield 'c:' + e; } } (async () => { const it = g(); console.log((await it.next()).value, (await it.throw('boom')).value, (await it.next()).done); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-throw-uncaught", "async function* g() { yield 1; } (async () => { const it = g(); await it.next(); try { await it.throw('die'); } catch (e) { console.log('e:' + e, (await it.next()).done); } globalThis.lightCljsTestPassed = true; })();"),
        ("agen-throw-start", "async function* g() { yield 1; } (async () => { const it = g(); try { await it.throw('early'); } catch (e) { console.log('e:' + e, (await it.next()).done); } globalThis.lightCljsTestPassed = true; })();"),
        ("agen-yield-star", "async function* inner() { yield await Promise.resolve('a'); yield 'b'; } async function* outer() { yield 0; yield* inner(); yield 1; } (async () => { const a = []; for await (const x of outer()) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-yield-star-sync", "async function* g() { yield* [10, 20]; } (async () => { const a = []; for await (const x of g()) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true; })();"),
        ("agen-tag-proto", "async function* g() {} const it = g(); console.log(Object.prototype.toString.call(it), it[Symbol.asyncIterator]() === it); globalThis.lightCljsTestPassed = true;"),
        ("forawait-arr-prom", "(async () => { const a = []; for await (const x of [Promise.resolve(1), 2, Promise.resolve(3)]) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true; })();"),
        ("forawait-sync-gen", "function* g() { yield Promise.resolve(4); yield 5; yield Promise.resolve(6); } (async () => { const a = []; for await (const x of g()) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true; })();"),
        ("forawait-custom-async", "const src = { [Symbol.asyncIterator]() { let i = 0; return { next() { i++; return Promise.resolve(i <= 3 ? { value: i * 10, done: false } : { value: undefined, done: true }); } }; } }; (async () => { const a = []; for await (const x of src) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true; })();"),
        ("forawait-non-iter", "(async () => { try { for await (const x of null) {} } catch (e) { console.log(e.name); } globalThis.lightCljsTestPassed = true; })();"),
        ("arr-sort-stable", "const a = [{k:3,i:0},{k:1,i:1},{k:2,i:2},{k:1,i:3},{k:3,i:4},{k:2,i:5},{k:1,i:6},{k:2,i:7},{k:3,i:8},{k:1,i:9},{k:2,i:10},{k:3,i:11}]; a.sort((x,y) => x.k - y.k); console.log(a.map(o => o.k + ':' + o.i).join(',')); globalThis.lightCljsTestPassed = true;"),
        ("arr-sort-undef", "const a = [3, undefined, 1, undefined, 2]; let c = 0; a.sort((x,y) => { c++; return x - y; }); console.log(a.map(String).join(','), c > 0); globalThis.lightCljsTestPassed = true;"),
        ("arr-sort-default-str", "const a = [10, 2, 1, 20, 'a', 'B']; a.sort(); console.log(a.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("arr-sort-bad-cmp", "try { [1, 2].sort(123); } catch (e) { console.log(e.name); } globalThis.lightCljsTestPassed = true;"),
        ("arr-to-sorted", "const a = [3, 1, 2, 10]; const b = a.toSorted(); const c = a.toSorted((x,y) => x - y); console.log(a.join(','), b.join(','), c.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("arr-to-reversed", "const a = [1, 2, 3, 4]; console.log(a.toReversed().join(','), a.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("arr-to-spliced", "const a = [1, 2, 3, 4]; console.log(a.toSpliced().join(','), a.toSpliced(2).join(','), a.toSpliced(1, 2, 9, 8).join(','), a.toSpliced(-1, 1, 7).join(','), a.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("arr-with", "const a = [10, 20, 30]; let err = ''; try { a.with(5, 1); } catch (e) { err = e.name; } console.log(a.with(1, 99).join(','), a.with(-1, 77).join(','), a.join(','), err); globalThis.lightCljsTestPassed = true;"),
        ("arr-find-last", "const ctx = { m: 2 }; const a = [1, 2, 3, 4, 5]; console.log(a.findLast(function(x) { return x % this.m === 0; }, ctx), a.findLast(x => x > 9)); globalThis.lightCljsTestPassed = true;"),
        ("arr-find-last-idx", "const a = [1, 2, 3, 4, 5]; console.log(a.findLastIndex(x => x < 4), a.findLastIndex(x => x > 9)); globalThis.lightCljsTestPassed = true;"),
        ("arr-copy-within", "const a = [1, 2, 3, 4, 5]; a.copyWithin(2, 0, 3); const b = [1, 2, 3, 4, 5]; b.copyWithin(0, 2, 5); const c = [1, 2, 3, 4, 5]; c.copyWithin(-2, -3, -1); console.log(a.join(','), b.join(','), c.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("arr-iter-identity", "console.log(Array.prototype[Symbol.iterator] === Array.prototype.values); globalThis.lightCljsTestPassed = true;"),
        ("arr-keys-entries", "const a = ['x', 'y', 'z']; console.log(Array.from(a.keys()).join(','), Array.from(a.values()).join(','), Array.from(a.entries()).map(p => p.join(':')).join(',')); globalThis.lightCljsTestPassed = true;"),
        ("arr-sort-nan-cmp", "const a = [3, 1, 2]; a.sort(() => NaN); console.log(a.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("err-is-error", "console.log(Error.isError(new Error('a')), Error.isError(new TypeError('b')), Error.isError(new RangeError('c')), Error.isError(new SyntaxError('d')), Error.isError(new ReferenceError('e')), Error.isError({}), Error.isError(null), Error.isError(undefined), Error.isError('x'), Error.isError(42)); globalThis.lightCljsTestPassed = true;"),
        ("err-is-error-sub", "class MyErr extends Error {} console.log(Error.isError(new MyErr('z')), Error.isError({ name: 'Error', message: 'm' })); globalThis.lightCljsTestPassed = true;"),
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
            let s_ag = "(() => { async function* gen(n) { for (let i = 0; i < n; i++) yield i; } (async () => { let total = 0; for (let r = 0; r < 5; r++) { for await (const x of gen(200)) total = (total + x) | 0; } console.log(total); globalThis.lightCljsTestPassed = true; })(); })()";
            let s_sort = "(() => { let s = 12345; const base = []; for (let i = 0; i < 500; i++) { s = (s * 25173 + 13849) & 0xFFFF; base.push(s); } let total = 0; for (let r = 0; r < 5; r++) { const a = base.slice(); a.sort((x, y) => x - y); const b = base.toSorted((x, y) => y - x); total = (total + a[0] + a[499] + b[0] + b[499]) | 0; } console.log(total); globalThis.lightCljsTestPassed = true; })()";
            let _ = run_one(s_ag, &limits);
            let _ = run_one(s_sort, &limits);
            let mut c_ag = String::new();
            let t0 = Instant::now();
            for _ in 0..5 {
                let (_, c) = run_one(s_ag, &limits).expect("async gen bench");
                c_ag = c.trim().to_string();
            }
            let d_ag = t0.elapsed().as_nanos() as u64;
            let mut c_sort = String::new();
            let t1 = Instant::now();
            for _ in 0..5 {
                let (_, c) = run_one(s_sort, &limits).expect("array sort bench");
                c_sort = c.trim().to_string();
            }
            let d_sort = t1.elapsed().as_nanos() as u64;
            let _ = writeln!(out_bytes, "BENCH vm-async-gen {:.3} {}", d_ag as f64 / 1_000_000.0, c_ag);
            let _ = writeln!(out_bytes, "BENCH vm-array-sort {:.3} {}", d_sort as f64 / 1_000_000.0, c_sort);
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out_bytes).expect("write stdout");
}
