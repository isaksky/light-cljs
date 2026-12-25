// Differential oracle for Stage 7R: generators (function*, yield, yield*) and TypedArrays.
use light_cljs::evaluator::EvaluatorOptions;
use light_cljs::test_runner::{RunOutcome, TextOutput, run_script};
use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::Instant;

fn js_cases() -> Vec<(&'static str, &'static str)> {
    vec![
        ("gen-basic", "function* g() { yield 1; yield 2; yield 3; } const a = []; for (const x of g()) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("gen-send", "function* g() { const x = yield 10; const y = yield x + 5; return y * 2; } const it = g(); console.log(it.next().value, it.next(3).value, it.next(4).value, it.next().done); globalThis.lightCljsTestPassed = true;"),
        ("gen-return", "function* g() { try { yield 1; yield 2; } finally { console.log('fin'); } } const it = g(); console.log(it.next().value, it.return(99).value, it.next().done); globalThis.lightCljsTestPassed = true;"),
        ("gen-return-start", "function* g() { yield 1; } const it = g(); const r = it.return(7); console.log(r.value, r.done, it.next().done); globalThis.lightCljsTestPassed = true;"),
        ("gen-throw-caught", "function* g() { try { yield 1; } catch (e) { yield 'c:' + e; } } const it = g(); console.log(it.next().value, it.throw('boom').value, it.next().done); globalThis.lightCljsTestPassed = true;"),
        ("gen-throw-uncaught", "function* g() { yield 1; } const it = g(); it.next(); try { it.throw('die'); } catch (e) { console.log('e:' + e, it.next().done); } globalThis.lightCljsTestPassed = true;"),
        ("gen-yield-star", "function* inner() { yield 'a'; yield 'b'; } function* outer() { yield 0; yield* inner(); yield 1; } const a = []; for (const x of outer()) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("gen-yield-star-arr", "function* g() { yield* [10, 20, 30]; } const a = []; for (const x of g()) a.push(x); console.log(a.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("gen-reentry", "let it; function* g() { try { it.next(); } catch (e) { yield e.name; } } it = g(); console.log(it.next().value); globalThis.lightCljsTestPassed = true;"),
        ("gen-empty", "function* g() {} const r = g().next(); console.log(r.value, r.done); globalThis.lightCljsTestPassed = true;"),
        ("gen-return-val", "function* g() { yield 1; return 42; } const it = g(); console.log(it.next().value, it.next().value, it.next().value); globalThis.lightCljsTestPassed = true;"),
        ("gen-loop", "function* range(n) { for (let i = 0; i < n; i++) yield i; } let s = 0; for (const x of range(100)) s += x; console.log(s); globalThis.lightCljsTestPassed = true;"),
        ("ta-alias", "const ab = new ArrayBuffer(8); const u8 = new Uint8Array(ab); const i32 = new Int32Array(ab); i32[0] = 0x04030201; console.log(u8[0], u8[1], u8[2], u8[3]); globalThis.lightCljsTestPassed = true;"),
        ("ta-is-view", "const ab = new ArrayBuffer(4); console.log(ArrayBuffer.isView(ab), ArrayBuffer.isView(new DataView(ab)), ArrayBuffer.isView(new Int8Array(ab)), ArrayBuffer.isView([])); globalThis.lightCljsTestPassed = true;"),
        ("ta-i8-u8", "const a = new Int8Array([-1, 127, 128, 255]); const b = new Uint8Array([-1, 127, 128, 255]); console.log(a.join(','), b.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("ta-u8-clamped", "const c = new Uint8ClampedArray([-5, 0.5, 1.5, 2.5, 3.5, 254.6, 300, NaN, Infinity, -Infinity]); console.log(c.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("ta-i16-u16", "const a = new Int16Array([-1, 32767, 32768]); const b = new Uint16Array([-1, 32767, 32768]); console.log(a.join(','), b.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("ta-i32-u32", "const a = new Int32Array([-1, 2147483647, 2147483648]); const b = new Uint32Array([-1, 2147483647, 2147483648]); console.log(a.join(','), b.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("ta-f32", "const f = new Float32Array([1.5, 0.1, -0.0, NaN, Infinity, -Infinity]); console.log(f[0], Math.round(f[1] * 1e7), Number.isNaN(f[3]), f[4], f[5]); globalThis.lightCljsTestPassed = true;"),
        ("ta-f64", "const f = new Float64Array([3.141592653589793, -2.5, 0]); console.log(f.join(','), f.byteLength, f.BYTES_PER_ELEMENT); globalThis.lightCljsTestPassed = true;"),
        ("ta-bi64", "const b = new BigInt64Array(3); b[0] = -42n; b[1] = 9223372036854775807n; b[2] = -9223372036854775808n; console.log(String(b[0]), String(b[1]), String(b[2])); globalThis.lightCljsTestPassed = true;"),
        ("ta-bu64", "const b = new BigUint64Array(2); b[0] = 0n; b[1] = 18446744073709551615n; console.log(String(b[0]), String(b[1])); globalThis.lightCljsTestPassed = true;"),
        ("ta-subarray", "const a = new Int32Array([10, 20, 30, 40, 50]); const s = a.subarray(1, -1); s[1] = 99; console.log(a.join(','), s.byteOffset, s.byteLength); globalThis.lightCljsTestPassed = true;"),
        ("ta-slice", "const a = new Uint8Array([1, 2, 3, 4]); const s = a.slice(1, 3); s[0] = 99; console.log(a.join(','), s.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("ta-set-fill", "const a = new Int32Array(5); a.fill(7, 1, 4); a.set([1, 2], 2); console.log(a.join(',')); globalThis.lightCljsTestPassed = true;"),
        ("ta-hof", "const a = new Int32Array([1, 2, 3, 4]); const out = []; a.forEach((x, i) => out.push(x * i)); console.log(out.join(','), a.reduce((p, c) => p + c, 0)); globalThis.lightCljsTestPassed = true;"),
        ("ta-search", "const a = new Int32Array([5, 10, 15, 10]); console.log(a.indexOf(10), a.indexOf(10, 2), a.includes(15), a.includes(99), a.at(-2)); globalThis.lightCljsTestPassed = true;"),
        ("ta-reverse", "const a = new Uint16Array([1, 2, 3, 4, 5]); a.reverse(); console.log(a.toString()); globalThis.lightCljsTestPassed = true;"),
        ("ta-iter", "const a = new Uint8Array([4, 5, 6]); const out = []; for (const x of a) out.push(x); console.log(out.join(','), Array.from(a).join(':')); globalThis.lightCljsTestPassed = true;"),
        ("ta-offset-view", "const ab = new ArrayBuffer(12); const a = new Int32Array(ab, 4, 2); a[0] = 11; a[1] = 22; console.log(a.byteOffset, a.length, a.buffer === ab, a.join(',')); globalThis.lightCljsTestPassed = true;"),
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
                        let _ = writeln!(out_bytes, "{name} {tag} {trimmed}");
                    }
                    Err(msg) => {
                        let _ = writeln!(out_bytes, "{name} err {msg}");
                    }
                }
            }
        }
        "bench" => {
            let s_gen = "(() => { function* range(n) { for (let i = 0; i < n; i++) yield i; } let s = 0; for (const x of range(5000)) s += x; console.log(s); globalThis.lightCljsTestPassed = true; })()";
            let s_ta = "(() => { const a = new Int32Array(2048); let total = 0; for (let r = 0; r < 10; r++) { a.fill(r + 1); for (let i = 1; i < a.length; i++) a[i] = (a[i] + a[i - 1]) | 0; total = (total + a[a.length - 1]) | 0; } console.log(total); globalThis.lightCljsTestPassed = true; })()";
            let t0 = Instant::now();
            let (_, c_gen) = run_one(s_gen, &limits).expect("gen bench");
            let d_gen = t0.elapsed().as_nanos() as u64;
            let t1 = Instant::now();
            let (_, c_ta) = run_one(s_ta, &limits).expect("ta bench");
            let d_ta = t1.elapsed().as_nanos() as u64;
            let _ = writeln!(out_bytes, "bench vm-gen-sum ms={:.3} checksum={}", d_gen as f64 / 1_000_000.0, c_gen.trim());
            let _ = writeln!(out_bytes, "bench vm-typed-array ms={:.3} checksum={}", d_ta as f64 / 1_000_000.0, c_ta.trim());
        }
        other => {
            eprintln!("unknown mode: {other}");
            std::process::exit(2);
        }
    }
    io::stdout().write_all(&out_bytes).expect("write stdout");
}
