//! Canonical public printing helpers and exact source phase evidence.
use super::optimization::{execute, readable};
use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel, analyze, analyze_with_macros, parse,
    prepare_application,
};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

#[test]
fn map_printer_helpers_match_clojurescript_in_both_phases() {
    let probe = r##"
        (defn print-map-probe [printer coll opts]
          (let [events (atom [])
                writer (reify IWriter
                         (-write [_ s] (swap! events conj s) :written)
                         (-flush [_] (swap! events conj :flushed)))
                print-one (fn [x w o]
                            (swap! events conj [x (identical? w writer) (identical? o opts)])
                            (pr-writer x w o))
                result (printer coll print-one writer opts)]
            [result @events]))

        (defn map-printer-probe []
          (let [prefix (partial cljs.core/print-prefix-map "#custom")
                named (array-map :app/x 1 'app/y 2)]
            [(print-map-probe print-map {} nil)
             (print-map-probe prefix {} nil)
             (binding [*print-namespace-maps* true]
               [(print-map-probe print-map named nil)
                (print-map-probe prefix named nil)
                (print-map-probe print-map (seq named) nil)
                (print-map-probe print-map (assoc named :other/z 3) {:print-length 1})])
             (binding [*print-length* 0]
               [(print-map-probe print-map named nil)
                (print-map-probe prefix named {:print-length 0 :more-marker "more"})
                (print-map-probe prefix {} {:print-length 0 :more-marker "more"})])
             (binding [*print-level* 2]
               (print-map-probe prefix
                 (array-map :x ["text" {:inner 1} 3] :y 2 :z 3)
                 {:readably false :print-length 2 :more-marker "more"}))
             (binding [*print-level* 0]
               (print-map-probe prefix named nil))
             (let [calls (atom 0)
                   custom (reify
                            IMap
                            (-dissoc [_ _] nil)
                            ISeqable
                            (-seq [_] (seq (array-map :app/a ["x"] :app/b 2)))
                            IPrintWithWriter
                            (-pr-writer [this w o]
                              (when (> (swap! calls inc) 2)
                                (throw (js/Error. "recursive map printer")))
                              (print-map this pr-writer w o)))]
               [(pr-str custom)
                (binding [*print-namespace-maps* true *print-length* 1] (pr-str custom))
                @calls])]))
    "##;
    // Output of (prn (map-printer-probe)) on ClojureScript 1.12.134.
    let expected = concat!(
        r##"[[:written ["{" "}"]] [:written ["#custom{" "}"]] "##,
        r##"[[:written ["#:app{" [:x true true] ":x" " " [1 true true] "1" ", " [y true true] "y" " " [2 true true] "2" "}"]] "##,
        r##"[:written ["#custom{" [:app/x true true] ":app/x" " " [1 true true] "1" ", " [app/y true true] "app/y" " " [2 true true] "2" "}"]] "##,
        r##"[:written ["{" [:app/x true true] ":app/x" " " [1 true true] "1" ", " [app/y true true] "app/y" " " [2 true true] "2" "}"]] "##,
        r##"[:written ["{" [:app/x true true] ":app/x" " " [1 true true] "1" ", " "..." "}"]]] "##,
        r##"[[:written ["{" "..." "}"]] [:written ["#custom{" "more" "}"]] [:written ["#custom{" "}"]]] "##,
        r##"[:written ["#custom{" [:x true true] ":x" " " [["text" {:inner 1} 3] true true] "[" "text" " " "#" " " "more" "]" ", " [:y true true] ":y" " " [2 true true] "2" ", " "more" "}"]] "##,
        r##"[:written ["#"]] ["{:app/a [\"x\"], :app/b 2}" "#:app{:a [\"x\"], ...}" 2]]"##,
    );
    let source = format!(
        "{probe}\n(defmacro map-printer-snapshot [] (pr-str (map-printer-probe)))\n(js/console.log (pr-str (map-printer-probe)))\n(js/console.log (map-printer-snapshot))"
    );
    let program =
        analyze_with_macros(&source, &parse(&source).unwrap(), &mut MacroHost::new()).unwrap();
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            execute(&js),
            format!("{expected}\n{expected}\n"),
            "at {level}"
        );
    }
}

#[test]
fn unused_map_printer_helpers_drop_at_advanced() {
    for (source, map, prefix, expected) in [
        (
            r#"(js/console.log (pr-str {:x (js/Number "1")}))"#,
            false,
            false,
            "{:x 1}\n",
        ),
        (
            r##"(cljs.core/print-prefix-map "#" {:x 1} pr-writer (reify IWriter (-write [_ s] (js/console.log s))) nil)"##,
            false,
            true,
            "#{\n:x\n \n1\n}\n",
        ),
        (
            r#"(print-map {:x 1} (fn [_ w o] (-write w (:tag o)))
                  (reify IWriter (-write [_ s] (js/console.log s)))
                  {:tag "unused" :print-length 0 :more-marker "more"})"#,
            true,
            true,
            "{\nmore\n}\n",
        ),
    ] {
        let program = analyze(source, &parse(source).unwrap()).unwrap();
        let js = prepare_application(&program, readable(OptimizationLevel::Advanced)).emit_js();
        assert_eq!(js.contains("function printMap("), map);
        assert_eq!(js.contains("function printPrefixMap("), prefix);
        assert_eq!(execute(&js), expected);
    }
}

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn unhex(s: &str) -> String {
    String::from_utf8(
        s.as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
            .collect(),
    )
    .unwrap()
}
fn observe(script: &str, artifact: &std::path::Path) -> Vec<(String, String)> {
    let mut observed = Vec::new();
    #[cfg(light_v8)]
    {
        let context = crate::embedded_js::EmbeddedJs::new();
        let embedded = match context.string(script) {
            Ok(value) => value,
            Err(error) => format!("HARNESS_ERROR:{error:?}"),
        };
        fs::write(artifact.join("embedded.raw"), &embedded).unwrap();
        observed.push(("embedded engine".into(), embedded));
    }
    let mut child = Command::new(std::env::var("NODE").unwrap())
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(format!("console.log({script});").as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    fs::write(artifact.join("script.js"), script).unwrap();
    fs::write(
        artifact.join("node.stdin"),
        format!("console.log({script});"),
    )
    .unwrap();
    fs::write(artifact.join("node.stdout"), &out.stdout).unwrap();
    fs::write(artifact.join("node.stderr"), &out.stderr).unwrap();
    fs::write(
        artifact.join("node.exit"),
        out.status.code().unwrap_or(-1).to_string(),
    )
    .unwrap();
    observed.push((
        "Node".into(),
        if out.status.success() && out.stderr.is_empty() {
            String::from_utf8(out.stdout).unwrap().trim().into()
        } else {
            format!("HARNESS_ERROR:{}", String::from_utf8_lossy(&out.stderr))
        },
    ));
    observed
}

fn both(source: &str, expected: &str, host: &mut MacroHost) {
    let js = light_cljs::compile_with_macros(source, host).unwrap();
    let anchor = " = // Original bounded runtime";
    assert_eq!(js.matches(anchor).count(), 1);
    let captured = js.replacen(
        anchor,
        " = globalThis.lightRuntime = // Original bounded runtime",
        1,
    );
    let script = format!(
        "(() => {{const value={captured};return ({})(globalThis.lightRuntime)('regression',()=>value);}})()",
        include_str!("../support/sci_execution_observation.js")
    );
    #[cfg(light_v8)]
    let context = crate::embedded_js::EmbeddedJs::new();
    #[cfg(light_v8)]
    let actual = context.string(&script).unwrap();
    #[cfg(light_v8)]
    assert_eq!(actual, expected, "embedded engine: {source}");
    let output = Command::new("node").args(["-p", &script]).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        expected,
        "Node: {source}"
    );
}

#[test]
fn public_print_helper_contracts_preserve_callbacks_options_failures_and_sessions() {
    let mut reused = MacroHost::new();
    for row in include_str!("../fixtures/compiler-public-print-helpers.tsv")
        .lines()
        .filter(|r| !r.starts_with('#'))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let expected = fields[2].replacen(fields[0], "regression", 1);
        for reuse in [false, true] {
            let mut fresh = MacroHost::new();
            let host = if reuse { &mut reused } else { &mut fresh };
            both(fields[1], &expected, host);
            both(
                &format!(
                    "(defmacro witness [] (list 'quote (do {}))) (witness)",
                    fields[1]
                ),
                &expected,
                host,
            );
        }
    }
}

#[test]
fn writer_macro_results_reject_and_reused_hosts_recover_without_phase_state() {
    let mut host = MacroHost::new();
    let source = "(defmacro bad [] (->StringBufferWriter #js {:append identity})) (bad)";
    let error = light_cljs::compile_with_macros(source, &mut host)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("Unsupported macro result") && error.contains("bad"),
        "{error}"
    );
    let source = r#"(def writes (atom 0))
      (defn call [] (let [writer (->StringBufferWriter #js {:append (fn [s] (swap! writes inc))})] (-write writer "x") @writes))
      (defmacro phase [] (call))
      [(phase) @writes (call) @writes (phase) @writes]"#;
    let expected = r#"{"id":"regression","outcome":{"status":"returned","value":{"$vector":[1,0,1,1,2,1]}},"trace":[],"stdout":""}"#;
    both(source, expected, &mut host);
    both(source, expected, &mut host);
}
#[test]
#[ignore = "explicit public printing helper actual phase audit"]
fn public_print_helpers_execute_in_fresh_and_reused_macro_hosts() {
    let root = PathBuf::from(std::env::var("LIGHT_SCI_CLJC_ACCEPTED_ROOT").unwrap());
    let input = fs::read_to_string(root.join("input.tsv")).unwrap();
    let mut out = fs::File::create(root.join("observations.tsv")).unwrap();
    let mut reused = MacroHost::new();
    let warmup = light_cljs::compile_with_macros(
        "(defmacro cljc-ready [] (+ 20 22)) (cljc-ready)",
        &mut reused,
    )
    .unwrap();
    fs::write(root.join("warmup.js"), &warmup).unwrap();
    for row in input.lines() {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 2);
        let (id, original) = (fields[0], unhex(fields[1]));
        for reuse in [false, true] {
            for phase in [false, true] {
                let variant = format!(
                    "{}-{}",
                    if phase { "macro" } else { "application" },
                    if reuse { "reused" } else { "fresh" }
                );
                let source = if phase {
                    format!(
                        "(ns user)\n(defmacro upstream [] (list 'quote (do {original})))\n(defn run [observe] (upstream))\nrun\n"
                    )
                } else {
                    format!("(ns user)\n(defn run [observe] (do {original}))\nrun\n")
                };
                let sources = root.join(id).join(&variant);
                fs::create_dir_all(&sources).unwrap();
                fs::write(sources.join("user.cljc"), &source).unwrap();
                let mut fresh = MacroHost::new();
                match light_cljs::compile_namespace_with_macros(
                    "user",
                    std::slice::from_ref(&sources),
                    if reuse { &mut reused } else { &mut fresh },
                ) {
                    Err(e) => {
                        fs::write(sources.join("rejection.txt"), e.to_string()).unwrap();
                        writeln!(
                            out,
                            "{id}\t{variant}\trejected\t{}\t{}",
                            hex(&source),
                            hex(&e.to_string())
                        )
                        .unwrap();
                    }
                    Ok(js) => {
                        let anchor = " = // Original bounded runtime";
                        assert_eq!(js.matches(anchor).count(), 1);
                        let captured = js.replacen(
                            anchor,
                            " = globalThis.lightRuntime = // Original bounded runtime",
                            1,
                        );
                        let script = format!(
                            "(() => {{const run={captured};return ({})(globalThis.lightRuntime)('{id}',observe=>run(observe));}})()",
                            include_str!("../support/sci_execution_observation.js")
                        );
                        fs::write(sources.join("compiled.js"), &js).unwrap();
                        for (engine, raw) in observe(&script, &sources) {
                            writeln!(
                                out,
                                "{id}\t{variant}\t{engine}\t{}\t{}\t{}\t{}",
                                hex(&source),
                                hex(&js),
                                hex(&raw),
                                if reuse { hex(&warmup) } else { "-".into() }
                            )
                            .unwrap();
                        }
                    }
                }
            }
        }
    }
    assert_eq!(input.lines().count(), 10);
    out.flush().unwrap();
}
