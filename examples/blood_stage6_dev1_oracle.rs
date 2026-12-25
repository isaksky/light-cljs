// Differential oracle for Stage 6W-1: eval_compiler (via pub Rust DevSession/EvalSession/NamePolicy).
// Zero edits to Rust src/ or crates/.
use light_cljs::compiler_data::{DatumKind, Name};
use light_cljs::dev_session::DevSession;
use light_cljs::eval_session::{EvalOptions, EvalSession, NamePolicy};
use light_cljs::source_provider::SourceInput;
use std::collections::HashSet;
use std::env;
use std::fmt::Write as _;

fn b(v: bool) -> u8 {
    if v { 1 } else { 0 }
}

fn permits(p: &NamePolicy, ns: Option<&str>, name: &str, exposed: bool) -> bool {
    let n = Name::new(ns, name);
    let canon_ns = ns.unwrap_or("cljs.core");
    let canon_ns = if canon_ns == "clojure.core" { "cljs.core" } else { canon_ns };
    let canon = Name::new(Some(canon_ns), name);
    let _ = n;
    p.unrestricted
        || (!p.deny.iter().any(|x| {
            let xns = x.namespace().map(String::from_utf16_lossy);
            let xns = match xns.as_deref() {
                None | Some("clojure.core") => "cljs.core",
                Some(s) => s,
            };
            Name::new(Some(xns), &String::from_utf16_lossy(x.name())) == canon
        }) && (!exposed
            || p.allow.as_ref().is_none_or(|allow| {
                allow.iter().any(|x| {
                    let xns = x.namespace().map(String::from_utf16_lossy);
                    let xns = match xns.as_deref() {
                        None | Some("clojure.core") => "cljs.core",
                        Some(s) => s,
                    };
                    Name::new(Some(xns), &String::from_utf16_lossy(x.name())) == canon
                })
            })))
}

fn datum_contains_symbol(form: &light_cljs::compiler_data::Form, needle: &str) -> bool {
    fn walk(d: &light_cljs::compiler_data::Datum, needle: &str) -> bool {
        match d.kind() {
            DatumKind::Symbol(n) => String::from_utf16_lossy(n.name()) == needle,
            DatumKind::Collection { children, .. } => children.iter().any(|x| walk(x, needle)),
            _ => false,
        }
    }
    walk(&form.data(), needle)
}

fn run_oracle() -> String {
    let mut out = String::new();

    // 1. NamePolicy parity
    let p_def = NamePolicy::default();
    let _ = writeln!(
        out,
        "policy_default={},{},{},{}",
        b(permits(&p_def, Some("cljs.core"), "inc", true)),
        b(permits(&p_def, Some("clojure.core"), "inc", true)),
        b(permits(&p_def, None, "inc", true)),
        b(permits(&p_def, Some("js"), "console.log", true)),
    );

    let mut p_deny = NamePolicy::default();
    p_deny.deny.insert(Name::new(Some("clojure.core"), "eval"));
    let _ = writeln!(
        out,
        "policy_deny={},{},{}",
        b(permits(&p_deny, Some("cljs.core"), "eval", false)),
        b(permits(&p_deny, None, "eval", true)),
        b(permits(&p_deny, Some("cljs.core"), "inc", true)),
    );

    let mut allow = HashSet::new();
    allow.insert(Name::new(None, "inc"));
    allow.insert(Name::new(Some("demo.app"), "ok"));
    let p_allow = NamePolicy {
        allow: Some(allow),
        deny: HashSet::new(),
        unrestricted: false,
    };
    let _ = writeln!(
        out,
        "policy_allow={},{},{},{},{},{}",
        b(permits(&p_allow, Some("cljs.core"), "inc", true)),
        b(permits(&p_allow, Some("demo.app"), "ok", true)),
        b(permits(&p_allow, Some("demo.app"), "secret", true)),
        b(permits(&p_allow, Some("demo.app"), "secret", false)),
        b(permits(&p_allow, Some("cljs.core"), "inc", true)),
        b(permits(&p_allow, Some("cljs.core"), "dec", true)),
    );

    let mut p_unr = NamePolicy::default();
    p_unr.deny.insert(Name::new(Some("cljs.core"), "inc"));
    p_unr.unrestricted = true;
    let _ = writeln!(
        out,
        "policy_unrestricted={}",
        b(permits(&p_unr, Some("cljs.core"), "inc", true)),
    );

    // 2. ns flags + clojure fallback + requires
    let opts = EvalOptions::default();
    let dev = DevSession::new(&opts).expect("DevSession::new");
    let ns_src = SourceInput::new(
        "demo/a.cljs",
        "(ns ^:dev/once demo.a {:dev/always true} (:require [clojure.pprint :as pp]))",
    );
    let actions = dev.source(&ns_src);
    let ns_ok = !actions
        .iter()
        .any(|a| matches!(a, light_cljs::dev_session::Action::Error(_)));
    let reqs = dev.requires("demo.a").join(",");
    let _ = writeln!(
        out,
        "ns_ok={} ns={} once={} always={} reqs={reqs}",
        b(ns_ok),
        dev.namespace(),
        b(dev.namespace_flag("demo.a", "once")),
        b(dev.namespace_flag("demo.a", "always")),
    );

    // 3. dev_hooks ordering + async flags
    let h_src = SourceInput::new(
        "demo/h.cljs",
        "(ns demo.h)\n(defn ^:dev/before-load pre [] 1)\n(defn ^:dev/after-load-async post [] 2)\n",
    );
    let _ = dev.source(&h_src);
    let [bef, aft] = dev.hooks(&["demo.h".to_string()]);
    let bef_s = bef
        .iter()
        .map(|h| format!("{}:{}", h.name, b(h.asynchronous)))
        .collect::<Vec<_>>()
        .join(",");
    let aft_s = aft
        .iter()
        .map(|h| format!("{}:{}", h.name, b(h.asynchronous)))
        .collect::<Vec<_>>()
        .join(",");
    let _ = writeln!(out, "hooks before={bef_s} after={aft_s}");

    // 4. macroexpand once & full
    let mut eval = EvalSession::new(opts).expect("EvalSession::new");
    let forms = eval
        .read_forms(&SourceInput::new("m.cljs", "(when-not false 1)"))
        .expect("read_forms");
    let ex1 = eval.macroexpand(&forms[0], true).expect("macroexpand once");
    let ex2 = eval.macroexpand(&forms[0], false).expect("macroexpand full");
    let _ = writeln!(
        out,
        "macro_once_has_when={}",
        b(datum_contains_symbol(&ex1, "when"))
    );
    let _ = writeln!(
        out,
        "macro_full_has_when={}",
        b(datum_contains_symbol(&ex2, "when"))
    );
    let _ = writeln!(
        out,
        "macro_full_has_if={}",
        b(datum_contains_symbol(&ex2, "if"))
    );

    // 5. rollback via load_namespace_file (failing reload preserves previous vars)
    let ok_src = SourceInput::new(
        "demo/rb.cljs",
        "(ns demo.rb)\n(def keep-v 10)\n(defn keep-f [x] (+ x keep-v))\n",
    );
    let _ = dev.load_namespace_file("demo.rb", &ok_src);
    let bad_src = SourceInput::new(
        "demo/rb.cljs",
        "(ns demo.rb)\n(def gone-v 20)\n(def broken (no-such/var))\n",
    );
    let _ = dev.load_namespace_file("demo.rb", &bad_src);
    let _ = eval.eval_string("(ns demo.rb) (def keep-v 10) (defn keep-f [x] (+ x keep-v))");
    let keep_v_ok = eval.eval_string("keep-v").is_ok();
    let keep_f_ok = eval.eval_string("(keep-f 5)").is_ok();
    let gone_v_ok = eval.eval_string("gone-v").is_ok();
    let _ = writeln!(out, "rollback={},{},{}", b(keep_v_ok), b(keep_f_ok), b(gone_v_ok));

    out
}

fn run_bench(iters: usize) -> String {
    let opts = EvalOptions::default();
    let mut checksum: u64 = 0;
    for i in 0..iters {
        let dev = DevSession::new(&opts).expect("DevSession::new");
        let ns_name = format!("demo.b{i}");
        let code = format!(
            "(ns {ns_name} {{:dev/always true}} (:require [clojure.string :as s]))\n(def a {i})\n(defn ^:dev/before-load pre [] a)\n(defn ^:dev/after-load post [] a)\n"
        );
        let actions = dev.source(&SourceInput::new("demo/b.cljs", &code));
        let ok: u64 = if actions
            .iter()
            .any(|a| matches!(a, light_cljs::dev_session::Action::Error(_)))
        {
            0
        } else {
            1
        };
        let [bef, aft] = dev.hooks(std::slice::from_ref(&ns_name));
        let reqs = dev.requires(&ns_name);
        let fl: u64 = if dev.namespace_flag(&ns_name, "always") { 1 } else { 0 };
        checksum += ok * 100 + bef.len() as u64 * 10 + aft.len() as u64 * 3 + reqs.len() as u64 + fl;
    }
    format!("iters={iters} checksum={checksum}\n")
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("oracle");
    let text = if mode == "bench" {
        let n: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
        run_bench(n)
    } else {
        run_oracle()
    };
    print!("{text}");
}
