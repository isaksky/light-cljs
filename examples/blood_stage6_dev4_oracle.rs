// Differential oracle for Stage 6W-4: EvalSession (pub Rust light_cljs APIs only).
// Zero edits to Rust src/ or crates/.
use light_cljs::compiler_data::{Datum, DatumKind, Name};
use light_cljs::eval_session::{
    EvalOptions, EvalSession, FileLoadRequest, UnhandledRejections,
};
use light_cljs::source_provider::{FileSourceProvider, SourceInput};
use std::cell::RefCell;
use std::env;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::rc::Rc;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: blood_stage6_dev4_oracle <case_dir> [--bench <iters>]");
        std::process::exit(2);
    }
    let case_dir = PathBuf::from(&args[1]);
    let bench_iters: usize = if args.len() >= 4 && args[2] == "--bench" {
        args[3].parse().unwrap_or(0)
    } else {
        0
    };

    if bench_iters > 0 {
        let mut s = EvalSession::new(EvalOptions::default()).expect("EvalSession::new");
        let mut sum: i64 = 0;
        for i in 0..bench_iters {
            let r = s.eval_string(&format!("(+ {i} 1)")).expect("eval");
            let n = s.number(r.value).expect("number") as i64;
            let _ = s.release(r.value);
            sum += n;
        }
        println!("bench_checksum={sum}");
        return;
    }

    let mut out = String::new();
    let mut opts = EvalOptions::default();
    opts.source_provider = Some(Rc::new(FileSourceProvider::new(vec![case_dir.clone()])));
    opts.file_provider = Some(Rc::new(|req: &FileLoadRequest| {
        let text = match std::fs::read_to_string(&req.path) {
            Ok(t) => t,
            Err(_) => return Ok(None),
        };
        Ok(Some(SourceInput::new(req.path.clone(), text)))
    }));
    let mut s = EvalSession::new(opts).expect("EvalSession::new");

    // 1. eval_basic
    let r1 = match s.eval_string("(def x 20) (+ x 22)") {
        Ok(r) => s.print(r.value).unwrap_or_else(|_| "ERR".into()),
        Err(e) => format!("ERR:{}", e.message),
    };
    let _ = writeln!(out, "eval_basic={r1}");

    // 2. require_v1
    let r2 = match s.eval_string("(require '[demo.a :as a]) (a/greet \"a\")") {
        Ok(r) => s.string(r.value).unwrap_or_else(|_| "ERR".into()),
        Err(e) => format!("ERR:{}", e.message),
    };
    let _ = writeln!(out, "require_v1={r2}");

    // 3. require_reload
    let a_path = case_dir.join("demo/a.cljs");
    let a_v2_path = case_dir.join("demo/a_v2.cljs");
    if let Ok(v2) = std::fs::read_to_string(&a_v2_path) {
        let _ = std::fs::write(&a_path, v2);
    }
    let r3 = match s.eval_string("(require '[demo.a] :reload) (demo.a/greet \"b\")") {
        Ok(r) => s.string(r.value).unwrap_or_else(|_| "ERR".into()),
        Err(e) => format!("ERR:{}", e.message),
    };
    let _ = writeln!(out, "require_reload={r3}");

    // 4. policy_deny
    let mut po = EvalOptions::default();
    po.policy.deny.insert(Name::new(Some("clojure.core"), "inc"));
    let mut ps = EvalSession::new(po).expect("policy session");
    let r4 = u8::from(ps.eval_string("(inc 1)").is_err());
    let _ = writeln!(out, "policy_deny={r4}");

    // 5. bind_lookup
    let b99 = s.value(&Datum::new(DatumKind::Double(99.0))).expect("b99");
    s.bind("custom", b99).expect("bind");
    let lk = s.lookup("custom").and_then(|h| s.number(h)).map(|n| n as i64).unwrap_or(-1);
    let bl_sum = s.eval_string("(+ custom 1)").and_then(|r| s.number(r.value)).map(|n| n as i64).unwrap_or(-1);
    let _ = writeln!(out, "bind_lookup={lk},{bl_sum}");

    // 6. with_bindings_ok
    let b77 = s.value(&Datum::new(DatumKind::Double(77.0))).expect("b77");
    let wb_in = s
        .with_bindings(&[("custom".into(), b77)], |sess| {
            let r = sess.eval_string("custom")?;
            sess.print(r.value)
        })
        .unwrap_or_else(|e| format!("ERR:{}", e.message));
    let wb_after = s.lookup("custom").and_then(|h| s.number(h)).map(|n| n as i64).unwrap_or(-1);
    let _ = writeln!(out, "with_bindings_ok={wb_in},{wb_after}");

    // 7. with_bindings_err_restore
    let b55 = s.value(&Datum::new(DatumKind::Double(55.0))).expect("b55");
    let wb_err = u8::from(
        s.with_bindings(&[("custom".into(), b55)], |_sess| -> Result<String, _> {
            Err(light_cljs::eval_session::EvalDiagnostic {
                message: "boom".into(),
                location: None,
                data: None,
            })
        })
        .is_err(),
    );
    let wb_after2 = s.lookup("custom").and_then(|h| s.number(h)).map(|n| n as i64).unwrap_or(-1);
    let _ = writeln!(out, "with_bindings_err_restore={wb_err},{wb_after2}");

    // 8. analyze_ok + 9. analyze_cross_session
    let forms = s.read_forms(&SourceInput::new("<an>.cljs", "(+ 7 8)")).expect("read_forms");
    let af = s.analyze(&forms[0]).expect("analyze");
    let ev_s = match s.evaluate(&af) {
        Ok(r) => s.print(r.value).unwrap_or_else(|_| "ERR".into()),
        Err(e) => format!("ERR:{}", e.message),
    };
    let s2 = s.fresh_session().expect("fresh");
    let cross = match s2.evaluate(&af) {
        Err(e) => u8::from(e.message.contains("another session")),
        Ok(_) => 0,
    };
    let _ = writeln!(out, "analyze_ok={ev_s}");
    let _ = writeln!(out, "analyze_cross_session={cross}");

    // 10. invoke
    let fn_r = s.eval_string("(fn [a b] (+ a b))").expect("fn");
    let a5 = s.value(&Datum::new(DatumKind::Double(5.0))).expect("a5");
    let b7 = s.value(&Datum::new(DatumKind::Double(7.0))).expect("b7");
    let inv_s = match s.invoke(fn_r.value, &[a5, b7]) {
        Ok(h) => s.print(h).unwrap_or_else(|_| "ERR".into()),
        Err(e) => format!("ERR:{}", e.message),
    };
    let _ = writeln!(out, "invoke={inv_s}");

    // 11. print_opts
    let mut pr_opts = EvalOptions::default();
    pr_opts.print.length = Some(2);
    let mut pr_s = EvalSession::new(pr_opts).expect("pr_s");
    let pr_val = match pr_s.eval_string("(range 5)") {
        Ok(r) => pr_s.print(r.value).unwrap_or_else(|_| "ERR".into()),
        Err(e) => format!("ERR:{}", e.message),
    };
    let _ = writeln!(out, "print_opts={pr_val}");

    // 12. source_limit
    let mut sl_opts = EvalOptions::default();
    sl_opts.max_source_bytes = 4;
    let mut sl_s = EvalSession::new(sl_opts).expect("sl_s");
    let sl_ok = match sl_s.eval_string("(+ 1 2)") {
        Err(e) => u8::from(e.message.contains("source byte limit")),
        Ok(_) => 0,
    };
    let _ = writeln!(out, "source_limit={sl_ok}");

    // 13. output_limit
    let mut ol_opts = EvalOptions::default();
    ol_opts.max_output_bytes = 4;
    let mut ol_s = EvalSession::new(ol_opts).expect("ol_s");
    let ol_ok = match ol_s.eval_string("(range 20)") {
        Ok(r) => match ol_s.print(r.value) {
            Err(e) => u8::from(e.message.contains("output byte limit")),
            Ok(_) => 0,
        },
        Err(_) => 0,
    };
    let _ = writeln!(out, "output_limit={ol_ok}");

    // 14. load_file_ok, 15. load_file_clj, 16. load_file_cycle
    let extra_path = case_dir.join("extra.cljs").to_string_lossy().to_string();
    let lf_ok = match s.load_file(&extra_path) {
        Ok(r) => s.print(r.value).unwrap_or_else(|_| "ERR".into()),
        Err(e) => format!("ERR:{}", e.message),
    };
    let lf_clj = match s.load_file("bad.clj") {
        Err(e) => u8::from(e.message.contains("retired")),
        Ok(_) => 0,
    };
    let cyc_path = case_dir.join("cycle.cljs").to_string_lossy().to_string();
    let lf_cyc = match s.load_file(&cyc_path) {
        Err(e) => u8::from(e.message.contains("file load cycle")),
        Ok(_) => 0,
    };
    let _ = writeln!(out, "load_file_ok={lf_ok}");
    let _ = writeln!(out, "load_file_clj={lf_clj}");
    let _ = writeln!(out, "load_file_cycle={lf_cyc}");

    // 17. rej_report & 18. rej_fail
    let mut rr_opts = EvalOptions::default();
    rr_opts.unhandled_rejections = UnhandledRejections::Report;
    let mut rr_s = EvalSession::new(rr_opts).expect("rr_s");
    let rr_ok = u8::from(rr_s.eval_string("(js/Promise.reject \"boom\")").is_ok());
    let rr_rejs = rr_s.take_unhandled_rejections();
    let rr_has = u8::from(rr_rejs.len() == 1 && rr_rejs[0].contains("boom"));
    let _ = writeln!(out, "rej_report={rr_ok},{rr_has}");

    let mut rf_opts = EvalOptions::default();
    rf_opts.unhandled_rejections = UnhandledRejections::Fail;
    let mut rf_s = EvalSession::new(rf_opts).expect("rf_s");
    let rf_ok = match rf_s.eval_string("(js/Promise.reject \"boom\")") {
        Err(e) => u8::from(e.message.contains("unhandled promise rejection") && e.message.contains("boom")),
        Ok(_) => 0,
    };
    let _ = writeln!(out, "rej_fail={rf_ok}");

    // 19. warnings
    let ws = Rc::new(RefCell::new(Vec::new()));
    let ws_clone = ws.clone();
    let mut w_opts = EvalOptions::default();
    w_opts.warning_mode = true;
    w_opts.warnings = Some(Rc::new(move |d| {
        ws_clone.borrow_mut().push(d.message.clone());
        Ok(())
    }));
    let mut w_s = EvalSession::new(w_opts).expect("w_s");
    let _ = w_s.eval_string("no-such-var-xyz");
    let w_flag = u8::from(!ws.borrow().is_empty());
    let _ = writeln!(out, "warnings={w_flag}");

    // 20. macroexpand
    fn datum_contains(d: &Datum, want_sym: &str, want_num: i64) -> (bool, bool) {
        match d.kind() {
            DatumKind::Symbol(n) => (String::from_utf16_lossy(n.name()) == want_sym, false),
            DatumKind::Integer(v) => (false, *v == want_num),
            DatumKind::Collection { children, .. } => {
                let mut hs = false;
                let mut hn = false;
                for c in children {
                    let (a, b) = datum_contains(c, want_sym, want_num);
                    hs |= a;
                    hn |= b;
                }
                (hs, hn)
            }
            _ => (false, false),
        }
    }
    let _ = s.eval_string("(defmacro dbl [x] (list '+ x x))");
    let mf = s.read_forms(&SourceInput::new("<me>.cljs", "(dbl 3)")).expect("me read");
    let me_ok = match s.macroexpand(&mf[0], true) {
        Ok(f) => {
            let (hs, hn) = datum_contains(&f.data(), "+", 3);
            u8::from(hs && hn)
        }
        Err(_) => 0,
    };
    let _ = writeln!(out, "macroexpand={me_ok}");

    // 21. reset_fresh
    let rf_a = u8::from(s.reset().is_ok());
    let rf_b = u8::from(s.eval_string("custom").is_err());
    let _ = writeln!(out, "reset_fresh={rf_a},{rf_b}");

    print!("{out}");
}
