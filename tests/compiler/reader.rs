use crate::temp_dir::TempDir;
use light_cljs::{MacroHost, compile, compile_with_macros};
use std::io::Write;
use std::process::{Command, Stdio};
fn run(js: &str) -> String {
    let mut child = Command::new("node")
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
        .write_all(format!("console.log({js});").as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
/// Runs `script` with Node from its standard input: a script that embeds the
/// whole runtime (about 1 MB) overflows Node's stack as a `-e` argument.
fn node_script(script: &str) -> std::process::Output {
    let mut child = Command::new("node")
        .arg("-")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
fn check(source: &str, expected: &str) {
    let js = compile(source).unwrap_or_else(|e| panic!("{source}: {e}"));
    #[cfg(light_native)]
    {
        let embedded = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
        let value = embedded.evaluate_js(&format!("String({js})")).unwrap();
        assert_eq!(
            embedded.string(value).unwrap(),
            expected,
            "embedded engine: {source}"
        );
    }
    assert_eq!(run(&js), format!("{expected}\n"));
}

#[test]
fn complete_pinned_syntax_quote_and_tagged_bodies_execute_in_both_engines() {
    use light_cljs::compiler_data::Name;
    let root =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reader-coverage");
    for (namespace, assertions) in [
        ("cljs.syntax-quote-test", "4"),
        ("cljs.tagged-literals-test", "5"),
    ] {
        let mut host = MacroHost::new();
        host.register_compiler_data_reader(Name::new(Some("cljs"), "tag"), "identity")
            .unwrap();
        let js = light_cljs::compile_namespace_with_macros(
            namespace,
            std::slice::from_ref(&root),
            &mut host,
        )
        .unwrap();
        assert_eq!(run(&js), format!("{assertions}\n"));
        #[cfg(light_native)]
        {
            let e = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
            assert_eq!(
                e.number(e.evaluate_js(&js).unwrap()).unwrap().to_string(),
                assertions
            );
        }
    }
}

#[test]
fn reader_api_arities_and_rest_execute_in_application_and_macro_phases() {
    let root =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reader-coverage");
    let js = light_cljs::compile_namespace("reader.api", &[root]).unwrap();
    assert_eq!(run(&js), "true\n");
    #[cfg(light_native)]
    {
        let e = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
        assert_eq!(
            e.string(e.evaluate_js(&format!("String({js})")).unwrap())
                .unwrap(),
            "true"
        );
    }
}

#[test]
fn spelling_metadata_gensyms_and_public_tagged_data_execute_in_both_phases() {
    check(
        r#"(let [s "\ud800\udc00\udfff" a `[x# x#] b `[x# x#]]
        (and (= [(.-length s) (.charCodeAt s 0) (.charCodeAt s 1) (.charCodeAt s 2)] [3 55296 56320 57343])
             (= (first a) (second a)) (not= (first a) (first b))
             (= (meta ^:outer ^{:inner 2} [1]) {:outer true :inner 2})
             (= (meta '^"Type" café) {:tag "Type"})
             (= (meta '^:quoted café) {:quoted true})
             (= (#(vector % #_ %3 %&) 1 2 3 4) [1 '(4)])
             (= '#::{:a 1 :_/b 2} {:cljs.user/a 1 :b 2})
             (tagged-literal? (tagged-literal 't [1]))
             (= (:tag (tagged-literal 't [1])) 't)
             (= (:form (tagged-literal 't [1])) [1])
             (not (tagged-literal? [1]))))"#,
        "true",
    );
    let mut host = MacroHost::new();
    let js = compile_with_macros(
        r#"(defmacro reader-check []
        (let [a `[x# x#] b `[x# x#] tagged (tagged-literal 't [1])]
          (and (= (first a) (second a)) (not= (first a) (first b))
               (tagged-literal? tagged) (= (:tag tagged) 't) (= (:form tagged) [1])
               (= (meta ^:phase [1]) {:phase true}))))
        (reader-check)"#,
        &mut host,
    )
    .unwrap();
    assert_eq!(run(&js), "true\n");
    #[cfg(light_native)]
    {
        let e = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
        assert_eq!(
            e.string(e.evaluate_js(&format!("String({js})")).unwrap())
                .unwrap(),
            "true"
        );
    }
}

#[test]
fn parser_acceptance_does_not_hide_contextual_reader_errors_or_numeric_duplicates() {
    use light_cljs::compiler_data::Source;
    for (text, diagnostic, offending, related) in [
        ("::absent/x", "MissingAlias", "::absent/x", None),
        ("#::absent{:x 1}", "MissingAlias", "absent", None),
        ("#unknown/tag 1", "UnknownTag", "#unknown/tag 1", None),
        ("^:x 1", "InvalidMetadataTarget", "1", Some("^:x 1")),
        ("#(%3/2)", "InvalidAnonymousArgument", "%3/2", None),
        (
            "[{:x 0} #_{1/2 :a 2/4 :b} {}]",
            "DuplicateMapKey",
            "2/4",
            Some("1/2"),
        ),
        (
            "[{:x 0} #_{1/2 :a 0.5 :b} {1 :a 2/2 :b}]",
            "DuplicateMapKey",
            "2/2",
            Some("1"),
        ),
        ("{1 :a 1N :b}", "DuplicateMapKey", "1N", Some("1")),
        ("{1 :a 2/2 :b}", "DuplicateMapKey", "2/2", Some("1")),
        ("{1.0 :a 1e0 :b}", "DuplicateMapKey", "1e0", Some("1.0")),
        ("{1M :a 1.00M :b}", "DuplicateMapKey", "1.00M", Some("1M")),
    ] {
        assert!(light_cljs::parse(text).is_ok(), "syntax only: {text}");
        let source = Source::new("reader.cljs", text);
        let error = MacroHost::new().read_compiler_form(&source).unwrap_err();
        assert!(error.message.contains(diagnostic), "{text}: {error}");
        assert_eq!(error.span.text(), offending, "{text}");
        assert_eq!(error.related.as_ref().map(|s| s.text()), related, "{text}");
    }
    // Wide distinct integers remain distinct in reader data, even when their
    // Number representations collide in the application runtime.
    for text in [
        "{9007199254740992 :a 9007199254740993 :b}",
        "#{9007199254740992 9007199254740993}",
        "{1 :a 1.0 :b}",
        "{0 :a -0.0 :b}",
        "{1 :a 1M :b}",
        "{[1] :a [1.0] :b}",
    ] {
        let source = Source::new("reader.cljs", text);
        assert!(MacroHost::new().read_compiler_form(&source).is_ok());
    }
    for (text, duplicate) in [
        ("#{1 1N}", "1N"),
        ("#{1 2/2}", "2/2"),
        ("#{1M 1.00M}", "1.00M"),
    ] {
        assert!(light_cljs::parse(text).is_ok());
        let light_cljs::CompileError::Analysis(error) = compile(text).unwrap_err() else {
            panic!()
        };
        assert_eq!(
            &text[error.span], duplicate,
            "duplicate readable data: {text}"
        );
    }
    for text in ["#{1 1.0}", "#{0 -0.0}", "#{1 1M}"] {
        assert!(compile(text).is_ok(), "distinct reader categories: {text}");
    }
}

#[cfg(light_native)]
#[test]
fn cljc_selection_metadata_and_inactive_forms_have_distinct_phase_evidence() {
    use light_cljs::compiler_data::Name;
    use light_cljs::{EvalOptions, EvalSession, source_provider::SourceInput};
    let mut session = EvalSession::new(EvalOptions {
        data_readers: vec![(
            Name::new(None, "counter"),
            "(let [n (atom 0)] (fn [x] [x (swap! n inc)]))".into(),
        )],
        ..Default::default()
    })
    .unwrap();
    let input = SourceInput::new(
        "selected.cljc",
        r#"(let [f #(vector % #?(:clj %3 :cljs %2))]
        [(f 1 2) #?(:default 3 :cljs 4) #?(:other 0 :cljs 7)
         ^:flag [#?@(:cljs [1 2])]
         #?(:clj #unknown/tag 1 :cljs 8)
         #?(:clj {1 :a 1N :b} :cljs 9)
         #?(:clj #counter 10 :cljs #counter 11)])"#,
    );
    assert!(light_cljs::parse(&input.source).is_ok());
    let value = session.eval_source(&input).unwrap().value;
    assert_eq!(
        session.print(value).unwrap(),
        "[[1 2] 3 7 [1 2] 8 9 [11 1]]"
    );
    session.release(value).unwrap();
    for (text, offending) in [
        ("#?(:clj 1 :cljs 2)", "#?(:clj 1 :cljs 2)"),
        ("[1 #?@(:cljs 2)]", "#?@(:cljs 2)"),
        ("{:a #?(:clj 1)}", "{:a #?(:clj 1)}"),
    ] {
        let filename = if text.starts_with("#?") {
            "rejected.cljs"
        } else {
            "rejected.cljc"
        };
        assert!(light_cljs::parse(text).is_ok());
        let error = session
            .eval_source(&SourceInput::new(filename, text))
            .unwrap_err();
        assert_eq!(error.location.unwrap().text(), offending);
    }
    for text in [r#"#?(:cljs 1 :clj "\q")"#, "#?(:cljs 1 :clj {:a})"] {
        let error = light_cljs::parse(text).unwrap_err();
        assert!(text.get(error.span).is_some());
        assert!(
            session
                .eval_source(&SourceInput::new("malformed.cljc", text))
                .is_err()
        );
    }
    let value = session.eval_string("42").unwrap().value;
    assert_eq!(session.print(value).unwrap(), "42");
    session.release(value).unwrap();
    let input = SourceInput::new("owned-diagnostic.cljc", "\n[λ #?@(:cljs 2)]");
    let error = session.read_forms(&input).unwrap_err();
    drop(session);
    assert_eq!(error.location.as_ref().unwrap().text(), "#?@(:cljs 2)");
    assert!(error.to_string().starts_with("owned-diagnostic.cljc:2:5:"));
}
#[test]
fn reader_values() {
    for (source, expected) in [
        (
            r#"(= [\a \tab 9007199254740993 2/2 1N 1M] ["a" "\t" 9007199254740992 1 1 1])"#,
            "true",
        ),
        (r#"(js/Number.isNaN ##NaN)"#, "true"),
        (r#"(= (re-find #"(?i)a(b)" "AB") ["AB" "B"])"#, "true"),
        (r#"(= (re-matches #"a+" "aa") "aa")"#, "true"),
        (
            r#"(= #inst "2010-11-12T13:14:15.666-05:00" #inst "2010-11-12T18:14:15.666Z")"#,
            "true",
        ),
        (r#"(identical? #inst "2000" #inst "2000")"#, "false"),
        (
            r#"(= #uuid "550E8400-E29B-41D4-A716-446655440000" #uuid "550e8400-e29b-41d4-a716-446655440000")"#,
            "true",
        ),
        (
            r#"(identical? #uuid "1-1-1-1-1" #uuid "1-1-1-1-1")"#,
            "false",
        ),
        (
            r#"(pr-str #inst "1582-10-04T23:59:59.999")"#,
            "#inst \"1582-10-04T23:59:59.999-00:00\"",
        ),
        (r#"(pr-str #queue [1 2 3])"#, "#queue [1 2 3]"),
        (
            r#"(= '#queue [x] '(cljs.core/into cljs.core.PersistentQueue.EMPTY [x]))"#,
            "true",
        ),
        (r#"(= (.-x #js {:x 3}) 3)"#, "true"),
        (r#"(= (name (.-x '#js {:x foo})) "foo")"#, "true"),
        (r#"(= ((fn* [] #js [1 2])) #js [1 2])"#, "false"),
        (r#"(#(+ % %3) 1 2 3)"#, "4"),
        (r#"(= (#(vector % %&) 1 2 3) [1 '(2 3)])"#, "true"),
        (r#"(= (#(vector %&) ) [nil])"#, "true"),
        (r#"(= `foo 'cljs.user/foo)"#, "true"),
        (r#"(= `+ 'cljs.core/+)"#, "true"),
        (
            r#"(let* [x 3] (= `[a ~x ~@[4 5]] '[cljs.user/a 3 4 5]))"#,
            "true",
        ),
        (r#"(= (meta ^:x [1]) {:x true})"#, "true"),
        (r#"(= (meta '^String foo) {:tag 'String})"#, "true"),
        (r#"(let* [^String x 1] x)"#, "1"),
        (r#"(def x 2) (def v #'x) (def x 3) @v"#, "3"),
        (r#"(def x (fn* [] 4)) (#'x)"#, "4"),
        (
            r#"(= #:x{:a 1 :_/b 2 :other/c 3} {:x/a 1 :b 2 :other/c 3})"#,
            "true",
        ),
        (r#"(= '#:x{a 1 _/b 2} '{x/a 1 b 2})"#, "true"),
    ] {
        check(source, expected);
    }
}
#[test]
fn macro_values_keep_semantic_types() {
    let mut h = MacroHost::new();
    let source = r#"(defmacro same [x] x) (defmacro value [] [#inst "2000" #uuid "1-1-1-1-1" #"a"])
        (= [(inst? (nth (value) 0)) (uuid? (nth (value) 1)) (regexp? (nth (value) 2)) (same (#(+ % %2) 1 2))] [true true true 3])"#;
    assert_eq!(run(&compile_with_macros(source, &mut h).unwrap()), "true\n");
}
#[test]
fn invalid_reader_syntax_stays_located() {
    for source in [
        r#"#inst "2023-02-29""#,
        r#"#uuid "bad""#,
        "#js {:a/x 1}",
        "#js 1",
        "#queue 1",
        "#unknown 1",
        "#(#(%))",
        "#(%1.5)",
        "`~@x",
        "#=(js/console.log 1)",
    ] {
        assert!(compile(source).is_err(), "{source}");
    }
}

#[test]
fn configured_readers_run_once_and_keep_effect_order_including_discards() {
    use light_cljs::compiler_data::Name;
    let mut host = MacroHost::new();
    // Reader functions own counters in the fresh canonical JS compilation heap.
    // Discarded and untaken forms are still read in source order; host reuse
    // preserves reader configuration and creates fresh mutable reader roots.
    let reader = "(let [seen (atom 0)] (fn [x] [x (swap! seen inc)]))";
    host.register_compiler_data_reader(Name::new(Some("test"), "tag"), reader)
        .unwrap();
    let source = "#_ #test/tag 1 (assert (= [2 2] (let [x #test/tag 2] (if false #test/tag 3 x)))) #_ #test/tag 4 (= [5 5] #test/tag 5)";
    assert_eq!(
        run(&compile_with_macros(source, &mut host).unwrap()),
        "true\n"
    );
    assert_eq!(
        run(&compile_with_macros("(= [5 1] #test/tag 5)", &mut host).unwrap()),
        "true\n"
    );
    host.register_compiler_data_reader(Name::new(None, "inst"), "(fn [x] x)")
        .unwrap();
    assert_eq!(
        run(&compile_with_macros("#inst 5", &mut host).unwrap()),
        "5\n"
    );
    assert_eq!(
        run(&compile_with_macros("(= ::x :cljs.user/x)", &mut host).unwrap()),
        "true\n"
    );
    for source in ["@missing", "#'missing", "#js {:x missing}"] {
        let light_cljs::CompileError::Analysis(error) = compile(source).unwrap_err() else {
            panic!()
        };
        assert_eq!(&source[error.span], "missing");
    }
}

#[test]
fn host_types_and_lazy_regex_tails_have_direct_runtime_observations() {
    check(
        r#"(= (first ^:x [10000000000000000000000000000000000000000/2]) 5000000000000000000000000000000000000000)"#,
        "true",
    );
    // Historical Number-collapsing counts were 1. Both complete source forms
    // now independently return 2 in both pins; literal-numeric-contracts.json
    // retains their original expected packets alongside canonical outcomes.
    check(
        r#"(count ^:x {1000000000000000000000 1 1000000000000000000001 2})"#,
        "2",
    );
    check(
        r#"(count ^:x #{1000000000000000000000 1000000000000000000001})"#,
        "2",
    );
    check(r#"(= (with-meta nil {:x true}) nil)"#, "true");
    check(r#"(def x 1) (let* [x 2] @#'x)"#, "1");
    check(r#"(def ^:flag x 1) (:flag (meta #'x))"#, "true");
    check(r#"(:flag (meta ^:flag (fn* [] 1)))"#, "true");
    check(r#"(@#'count [1 2])"#, "2");
    check(r#"(#(+ %1/1 %2) 2 3)"#, "5");
    check(r#"(def map 1) (= `map 'cljs.user/map)"#, "true");
    check(r#"(js/Array.isArray #js [1 2])"#, "true");
    check(r#"(.toISOString #inst "0001")"#, "0001-01-01T00:00:00.000Z");
    check(
        r#"(= (re-seq #"f(.)o" "foo foo") '(["foo" "o"] ["foo" "o"]))"#,
        "true",
    );
    check(r#"(= (re-seq #"" "a") '("" ""))"#, "true");
    check(
        r#"(= (meta (with-meta (list 1 2) {:x true})) {:x true})"#,
        "true",
    );
    check(r#"(= (first (with-meta () {})) nil)"#, "true");
}

#[test]
fn compiler_forms_and_ir_survive_host_teardown_without_native_roots() {
    use light_cljs::compiler_data::{DatumView, FormKind, Source};
    let input = String::from(r#"^:kept {:z [#js [1] "\ud800"] :a #uuid "1-1-1-1-1"}"#);
    let source = Source::new("owned.cljs", input.clone());
    let mut host = MacroHost::new();
    let form = host.read_compiler_form(&source).unwrap().unwrap();
    assert_eq!(form.span().source().id(), source.id());
    // Owned compiler forms outlive the entire host without native roots.
    let program_source = format!("(count {input})");
    let program = light_cljs::analyze_with_macros(
        &program_source,
        &light_cljs::parse(&program_source).unwrap(),
        &mut host,
    )
    .unwrap();
    let error_source = Source::new("bad.cljs", "\n#uuid \"bad\"");
    let error = host.read_compiler_form(&error_source).unwrap_err();
    drop(host);
    drop(source);
    drop(error_source);
    drop(input);
    drop(program_source);
    assert!(matches!(
        form.node().kind,
        FormKind::Collection {
            kind: light_cljs::CollectionKind::Map,
            ..
        }
    ));
    let children = form.children();
    assert_eq!(
        children
            .iter()
            .map(|c| c.span().text().to_owned())
            .collect::<Vec<_>>(),
        [":z", r#"[#js [1] "\ud800"]"#, ":a", r#"#uuid "1-1-1-1-1""#]
    );
    let DatumView::String(text) = children[1].children()[1].data().inspect() else {
        panic!()
    };
    assert_eq!(&*text, &[0xd800]);
    assert!(form.metadata().is_some());
    assert!(error.to_string().starts_with("bad.cljs:2:"));
    let js = light_cljs::emit_js(&program);
    assert_eq!(run(&js), "2\n");
}

#[test]
fn compiler_forms_can_be_constructed_without_any_evaluator() {
    use light_cljs::compiler_data::{Datum, DatumKind, DatumView, Form, Name, Origin, Source};
    let source = Source::new("supplied", "");
    let meta = Datum::new(DatumKind::Collection {
        kind: light_cljs::CollectionKind::Map,
        children: vec![
            Datum::new(DatumKind::Keyword(Name::new(None, "flag"))),
            Datum::new(DatumKind::Boolean(true)),
        ]
        .into(),
    });
    let data = Datum::new(DatumKind::Collection {
        kind: light_cljs::CollectionKind::Vector,
        children: vec![
            Datum::new(DatumKind::Symbol(Name::from_utf16(
                Some(&[0xdc00]),
                &[0xd800],
            ))),
            Datum::new(DatumKind::Double(-0.0)),
        ]
        .into(),
    })
    .with_metadata(meta);
    let form = Form::from_data(data, source.span(0..0).unwrap(), Origin::SuppliedData);
    drop(source);
    assert_eq!(form.node().origin, Origin::SuppliedData);
    assert!(form.metadata().is_some());
    let DatumView::Symbol(name) = form.children()[0].data().inspect() else {
        panic!()
    };
    assert_eq!(name.namespace(), Some([0xdc00].as_slice()));
    assert_eq!(name.name(), &[0xd800]);
    let DatumView::Double(number) = form.children()[1].data().inspect() else {
        panic!()
    };
    assert_eq!(number.to_bits(), (-0.0_f64).to_bits());
}

#[test]
fn runtime_reader_uses_dynamic_namespace_and_restores_nested_reads() {
    check(
        r##"(pr-str (let [events (atom [])]
      [(read-string "::x")
       (binding [*ns* (create-ns 'other)]
         (swap! events conj (read-string "::x"))
         (binding [*ns* (create-ns 'inner)] (swap! events conj (read-string "::x")))
         (swap! events conj (read-string "::x"))
         (try (binding [*ns* (create-ns 'throwing)] (read-string "::missing/x"))
              (catch :default _ (swap! events conj (read-string "::x"))))
         (read-string "`local"))
       (read-string "::x") @events (second (read-string "`nil?"))]))"##,
        "[:cljs.user/x (quote other/local) :cljs.user/x [:other/x :inner/x :other/x :other/x] cljs.core/nil?]",
    );
}

#[test]
fn runtime_reader_registers_aliases_refers_and_source_namespace_entries() {
    let root = TempDir::new("cljs-reader-context");
    std::fs::create_dir_all(root.join("reader")).unwrap();
    std::fs::write(
        root.join("reader/dep.cljs"),
        r##"(ns reader.dep) (def value 9) (def observed (read-string "::value"))"##,
    )
    .unwrap();
    std::fs::write(
        root.join("reader/app.cljs"),
        r##"
      (ns reader.app (:require [reader.dep :as d :refer [value]]) (:refer-clojure :exclude [map]))
      (def local 1)
      (defmacro inc [] 1)
      (defmacro reader-probe []
        (and (= (ns-name *ns*) 'reader.app)
             (= (read-string "::d/x") :reader.dep/x)
             (= (second (read-string "`value")) 'reader.dep/value)
             (= (second (read-string "`local")) 'reader.app/local)
             (= (second (read-string "`map")) 'reader.app/map)
             (= (second (read-string "`inc")) 'reader.app/inc)))
      (def source-agrees (= [::local ::d/value '#::d{:x 1 :_/y 2} `d/value `local `value `map]
         [(read-string "::local") (read-string "::d/value") (read-string "#::d{:x 1 :_/y 2}")
          (second (read-string "`d/value")) (second (read-string "`local"))
          (second (read-string "`value")) (second (read-string "`map"))]))
      (and (reader-probe) source-agrees (= reader.dep/observed :reader.dep/value)
           (= (ns-name *ns*) 'reader.app)
           (= (read-string "#::{:x 1}") {:reader.app/x 1})
           (= (read-string "::d/value") :reader.dep/value)
           (= (second (read-string "`value")) 'reader.dep/value)
           (= (second (read-string "`local")) 'reader.app/local)
           (= (second (read-string "`map")) 'reader.app/map)
           (= (second (read-string "`inc")) `inc))"##,
    )
    .unwrap();
    let js =
        light_cljs::compile_namespace("reader.app", std::slice::from_ref(root.path())).unwrap();
    #[cfg(light_native)]
    {
        let e = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
        assert_eq!(
            e.string(e.evaluate_js(&format!("String({js})")).unwrap())
                .unwrap(),
            "true"
        );
    }
    assert_eq!(run(&js), "true\n");
}

/// A macro defined after a form the end-of-namespace drain analyzes is one of
/// its namespace's bindings at run time, as upstream, where it is the
/// namespace's Var: a syntax quote of its name resolves there, not in
/// cljs.core (light-cljs-362).
#[test]
fn runtime_reader_binds_macros_defined_after_a_drained_unit() {
    let root = TempDir::new("cljs-reader-later-macro");
    std::fs::write(
        root.join("app.cljs"),
        r##"(ns app) (defmacro one [] 1) (def value (one)) (defmacro repeat [] 2)
            (pr-str [value (second (read-string "`repeat")) (second (read-string "`one"))])"##,
    )
    .unwrap();
    let js = light_cljs::compile_namespace("app", std::slice::from_ref(root.path())).unwrap();
    assert_eq!(run(&js), "[1 app/repeat app/one]\n");
}

/// A namespace that binds a special form's name, as clojure.spec.alpha binds
/// `def` with its macro, still reads the special form unqualified in a syntax
/// quote at run time, as its source's own syntax quote does and as upstream,
/// where syntax quote leaves special symbols alone before any namespace lookup
/// (light-cljs-368).
#[test]
fn runtime_reader_leaves_special_forms_a_namespace_binds_unqualified() {
    let root = TempDir::new("cljs-reader-bound-special");
    std::fs::create_dir_all(root.join("app")).unwrap();
    std::fs::write(
        root.join("app/dep.cljs"),
        "(ns app.dep) (defmacro new [] 3) (defmacro dep [] 4)",
    )
    .unwrap();
    // Bound by a macro, excluded from cljs.core, referred from a dependency,
    // and `&`, which nothing binds.
    std::fs::write(
        root.join("app/m.cljs"),
        r##"(ns app.m (:refer-clojure :exclude [var]) (:require [app.dep :refer [new dep]]))
            (defmacro def [] 1) (defmacro catch [] 2)
            (pr-str [(read-string "`def") `def (read-string "`catch") `catch
                     (read-string "`var") `var (read-string "`new") `new
                     (read-string "`&") `& (read-string "`dep") `dep])"##,
    )
    .unwrap();
    let js = light_cljs::compile_namespace("app.m", std::slice::from_ref(root.path())).unwrap();
    assert_eq!(
        run(&js),
        "[(quote def) def (quote catch) catch (quote var) var (quote new) new \
         (quote &) & (quote app.dep/dep) app.dep/dep]\n"
    );
}

#[cfg(light_native)]
#[test]
fn runtime_reader_macro_and_reused_session_contexts_are_explicit() {
    use light_cljs::{EvalOptions, EvalSession};
    let mut session = EvalSession::new(EvalOptions {
        namespace: "reader.session".into(),
        aliases: vec![("d".into(), "reader.dep".into())],
        ..Default::default()
    })
    .unwrap();
    for text in [
        r##"[(read-string "::x") (read-string "::d/x") (second (read-string "`d/x"))]"##,
        r##"(defmacro read-context [] (list 'quote [(read-string "::x") (read-string "::d/x") (second (read-string "`d/x"))])) (read-context)"##,
    ] {
        let value = session.eval_string(text).unwrap().value;
        assert_eq!(
            session.print(value).unwrap(),
            "[:reader.session/x :reader.dep/x reader.dep/x]"
        );
        session.release(value).unwrap();
    }
    session.eval_string("(in-ns 'reader.other)").unwrap();
    let value = session.eval_string(r##"[(read-string "::x") (binding [*ns* (the-ns 'reader.session)] (read-string "::d/x"))]"##).unwrap().value;
    assert_eq!(
        session.print(value).unwrap(),
        "[:reader.other/x :reader.dep/x]"
    );
    session.release(value).unwrap();
    session.eval_string("(in-ns 'reader.session)").unwrap();
    let value = session
        .eval_string(r##"(read-string "::d/x")"##)
        .unwrap()
        .value;
    assert_eq!(session.print(value).unwrap(), ":reader.dep/x");
    session.release(value).unwrap();
}

#[test]
fn runtime_reader_profiles_missing_alias_locations_and_nested_tag_reads() {
    let checks = r##"
      const c = rt.core;
      c.currentNs = c.registerReaderNamespace('reader.outer', {aliases: [['d','reader.dep']]});
      for (const text of ['::absent/x', '#::absent{:x 1}']) {
        assert.throws(() => c.readString(text), e => e.category === 'reader' &&
          e.source === '<read-string>' && e.line === 1 && e.column > 1 && /Missing namespace alias: absent/.test(e.message));
      }
      for (const read of [c.ednReadString,c.readerReadString]) {
        for (const text of ['::x','#::{:x 1}','`x']) assert.throws(() => read(text));
      }
      c.readerRegisterTagParser(rt.symbol(null,'nested'), value => {
        const saved = c.currentNs; c.currentNs = c.createNs(rt.symbol(null,'reader.inner'));
        try { return c.readString('::x'); } finally { c.currentNs = saved; }
      });
      assert.equal(c.prStr(c.readString('[::x #nested 0 ::x]')), '[:reader.outer/x :reader.inner/x :reader.outer/x]');
      c.readerRegisterTagParser(rt.symbol(null,'bad'), value => {
        const saved = c.currentNs; c.currentNs = c.createNs(rt.symbol(null,'reader.inner'));
        try { return c.readString('::absent/x'); } finally { c.currentNs = saved; }
      });
      assert.throws(() => c.readString('#bad 0'), /Missing namespace alias/);
      // A chunked cons a tag parser gives is a sequence, alone, nested and as a
      // tail (the Sol review of light-cljs-1029, finding 1).
      c.readerRegisterTagParser(rt.symbol(null,'chunked'), value => c.chunkCons(c.arrayChunk([1, 2]), value));
      c.readerRegisterTagParser(rt.symbol(null,'tail'), value => c.cons(0, c.chunkCons(c.arrayChunk([1, 2]), value)));
      assert.equal(c.prStr(c.readString('#chunked nil')), '(1 2)');
      assert.equal(c.prStr(c.readString('[#chunked nil {:k #chunked (3)}]')), '[(1 2) {:k (1 2 3)}]');
      assert.equal(c.prStr(c.readString('(#tail (3))')), '((0 1 2 3))');
      assert.equal(c.prStr(c.readString('::x')), ':reader.outer/x');
      assert.throws(() => c.readString('#=(1)'), /Unsupported dispatch syntax/);
      const env = c.hashMap(rt.keyword(null,'ns'), c.hashMap(rt.keyword(null,'name'), rt.symbol(null,'reader.caller'),
        rt.keyword(null,'requires'), c.hashMap(rt.symbol(null,'d'), rt.symbol(null,'reader.dep'))));
      const macro = c.macroReaderFunction(() => c.prStr(c.vector(c.readString('::x'),c.readString('::d/x'))));
      assert.equal(macro(null,env), '[:reader.caller/x :reader.dep/x]');
      const badMacro = c.macroReaderFunction(() => c.readString('::absent/x'));
      assert.throws(() => badMacro(null,env), /Missing namespace alias/);
      assert.equal(c.prStr(c.readString('::d/x')), ':reader.dep/x');
      assert.equal(c.prStr(c.readString('::x')), ':reader.outer/x');
    "##;
    let script = format!(
        "const assert = require('node:assert/strict'); const rt = {}; {}",
        include_str!("../../src/js_runtime.js"),
        checks
    );
    let output = node_script(&script);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    #[cfg(light_native)]
    #[cfg(light_native)]
    let script = format!(
        "(() => {{ const rt = {}; const assert = {{equal: (a,b) => {{if (a !== b) throw Error(a+' != '+b);}}, throws: (f,test) => {{try {{f();}} catch(e) {{ if (test === undefined || (typeof test === 'function' ? test(e) : test.test(e.message))) return; throw e;}} throw Error('Expected failure');}} }}; {}; return true; }})()",
        include_str!("../../src/js_runtime.js"),
        checks
    );
    #[cfg(light_native)]
    {
        let e = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
        e.evaluate_js(&script).unwrap();
    }
}

#[test]
fn runtime_reader_core_name_inventory_matches_the_source_reader_tables() {
    let runtime = include_str!("../../src/js_runtime.js");
    let line = runtime
        .lines()
        .find(|line| line.contains("const readerCoreNames = new Set("))
        .unwrap();
    let names = line
        .split('"')
        .nth(1)
        .unwrap()
        .split(' ')
        .collect::<std::collections::BTreeSet<_>>();
    let expected = [
        include_str!("../../src/core_public_bindings.tsv"),
        include_str!("../../src/core_var_metadata.tsv"),
    ]
    .into_iter()
    .flat_map(str::lines)
    .filter_map(|line| line.split_once('\t').map(|(name, _)| name))
    .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        names, expected,
        "Regenerate runtime reader core names when pinned source tables change"
    );
}

#[test]
fn anonymous_nonpositive_bindings_execute_in_application_and_macro_phases() {
    let original = "(let [f '#(%0 %-1)] [(count (second f)) (count (nth f 2))])";
    let row = include_str!("../fixtures/sci-outcomes.tsv")
        .lines()
        .find(|line| line.starts_with("sci-reader-anonymous-nonpositive\t"))
        .unwrap();
    assert_eq!(row.split('\t').nth(2), Some(original));
    check(&format!("(pr-str {original})"), "[2 2]");
    let root =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reader-coverage");
    let js = light_cljs::compile_namespace("reader.nonpositive", &[root]).unwrap();
    assert_eq!(run(&js), "[true [true 1] 0]\n");
    #[cfg(light_native)]
    {
        let e = light_cljs::evaluator::Evaluator::new(Default::default()).unwrap();
        assert_eq!(
            e.string(e.evaluate_js(&js).unwrap()).unwrap(),
            "[true [true 1] 0]"
        );
    }
}

#[test]
fn anonymous_bindings_retain_source_and_expansion_provenance() {
    use light_cljs::compiler_data::{DatumView, Form, Origin, Source};
    let source = Source::new("anonymous.cljs", "#(%0 %-1 %& %-2 %2)");
    let mut host = MacroHost::new();
    let f = host.read_compiler_form(&source).unwrap().unwrap();
    let parts = f.children();
    assert_eq!(f.node().origin, Origin::AnonymousFunction);
    assert_eq!(f.span().text(), source.text());
    let params = parts[1].children();
    let body = parts[2].children();
    assert_eq!(params.len(), 4);
    assert_eq!(body.len(), 5);
    let symbol = |form: &Form| match form.data().inspect() {
        DatumView::Symbol(name) => name,
        other => panic!("expected symbol, got {other:?}"),
    };
    assert_eq!(symbol(&params[3]), symbol(&body[1]));
    assert_eq!(symbol(&body[1]), symbol(&body[2]));
    assert_eq!(symbol(&params[1]), symbol(&body[4]));
    for (item, text) in body.iter().zip(["%0", "%-1", "%&", "%-2", "%2"]) {
        assert_eq!(item.node().origin, Origin::AnonymousArgument);
        assert_eq!(item.span().text(), text);
        assert_eq!(item.span().source().id(), source.id());
    }
    for param in params {
        assert_eq!(param.node().origin, Origin::AnonymousArgument);
        assert_eq!(param.span().text(), source.text());
    }
    for (text, offending) in [
        ("(#(%0) 1)", "%0"),
        ("(#(%-2) 1)", "%-2"),
        ("%0", "%0"),
        ("%-1", "%-1"),
        ("(defmacro pass [form] form) (pass #(%0))", "%0"),
    ] {
        let error = compile_with_macros(text, &mut host).unwrap_err();
        let light_cljs::CompileError::Analysis(error) = error else {
            panic!("{error}")
        };
        assert_eq!(&text[error.span.clone()], offending);
        assert!(error.to_string().contains("nresolved"), "{error}");
    }
    assert!(
        host.read_compiler_form(&Source::new("nested.cljs", "#(#(%-1))"))
            .is_err()
    );
    assert!(
        host.read_compiler_form(&Source::new("invalid.cljs", "#(%3/2)"))
            .is_err()
    );
    let reused = host
        .read_compiler_form(&Source::new("reuse.cljs", "#(%-1 %&)"))
        .unwrap()
        .unwrap();
    assert_eq!(reused.children()[1].children().len(), 2);
    assert_ne!(
        symbol(&body[1]),
        symbol(&reused.children()[2].children()[0])
    );
}

/// The program of `entry` over in-memory namespace sources.
fn namespace_program(entry: &str, files: &[(&str, &str)]) -> light_cljs::Program {
    use light_cljs::source_provider::{LoadError, LoadRequest, SourceInput};
    let provider = |request: &LoadRequest| -> Result<Option<SourceInput>, LoadError> {
        let relative = String::from_utf16_lossy(request.namespace.name())
            .replace('.', "/")
            .replace('-', "_");
        Ok(files
            .iter()
            .find(|(path, _)| {
                path.strip_suffix(".cljs")
                    .or_else(|| path.strip_suffix(".cljc"))
                    .is_some_and(|stem| stem == relative)
            })
            .map(|(path, source)| SourceInput::new(*path, *source)))
    };
    light_cljs::compiler::analyze_namespace_entry_with_provider(
        entry,
        &provider,
        &mut MacroHost::new(),
        light_cljs::analyzer::AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn local_macro_shadows_referred_value_in_syntax_quote() {
    // A macro declared after a refer of the same name wins both in the
    // compiler's reader (the call expands) and in the macro session's
    // (syntax-quote qualifies to this namespace), also once the referred
    // Var is declared in the reader's view.
    let program = namespace_program(
        "app",
        &[
            ("dep.cljs", "(ns dep) (defn value [] 1)"),
            (
                "app.cljs",
                "(ns app (:require [dep :refer [value]]))
                 (defmacro value [] 2)
                 (defmacro resolved [] (list 'quote (second (read-string \"`value\"))))
                 (def answer (value))
                 [answer (resolved) (dep/value)]",
            ),
        ],
    );
    assert_eq!(
        crate::canonical_json::node_stdout(&format!(
            "const rt = {}; console.log(rt.core.prStr(({})(rt)));",
            light_cljs::evaluator::RUNTIME_SOURCE,
            light_cljs::emitter::emit_js_unit(&program)
        )),
        "[2 app/value 1]\n",
        "Node"
    );
    // Evaluating an analyzed program needs the embedded evaluator; Node ran it above.
    #[cfg(light_native)]
    {
        let e = light_cljs::evaluator::Evaluator::new(
            light_cljs::evaluator::EvaluatorOptions::default(),
        )
        .unwrap();
        assert_eq!(
            e.print(e.evaluate(&program).unwrap()).unwrap(),
            "[2 app/value 1]"
        );
    }
}

#[test]
fn discarded_and_unselected_ratio_literals_are_never_lowered() {
    use light_cljs::compiler_data::{Name, Source};
    // Discarded non-integral ratios in compile mode (top-level, nested, chained,
    // metadata, maps, huge ratios, macros, syntax-quote, anonymous functions).
    for (source, expected) in [
        ("(pr-str [1 #_4/5 2])", "[1 2]"),
        ("(pr-str [1 #_(foo 314159/100000) 2])", "[1 2]"),
        ("#_4/5 1", "1"),
        ("#_4/5", "null"),
        ("(pr-str [1 #_#_4/5 3/4 2])", "[1 2]"),
        ("(pr-str [1 #_^{:a 4/5} x 2])", "[1 2]"),
        ("(pr-str [1 #_{1/2 :a 1/3 :b} 2])", "[1 2]"),
        ("(pr-str [1 #_{1/2 :a 0.5 :b} 2])", "[1 2]"),
        (
            "(pr-str [1 #_99999999999999999999999999999999999999/3 2])",
            "[1 2]",
        ),
        ("(pr-str `[1 #_4/5 2])", "[1 2]"),
        ("(#(+ % #_4/5) 7)", "7"),
        ("(pr-str [4/2 +4/2 -4/2 0/5 -0/5])", "[2 2 -2 0 0]"),
    ] {
        check(source, expected);
    }

    // Discarded ratio inside a macro body and alongside a data reader whose
    // side effects still run in source order, including huge ratios (> i64).
    let mut host = MacroHost::new();
    host.register_compiler_data_reader(
        Name::new(Some("test"), "tag"),
        "(let [seen (atom 0)] (fn [x] [x (swap! seen inc)]))",
    )
    .unwrap();
    let js = compile_with_macros(
        r#"(defmacro dropped [] [1 #_4/5 2])
           #_4/5 #_#test/tag 1 #_#test/tag 99999999999999999999/7
           (pr-str [(dropped) #test/tag 2])"#,
        &mut host,
    )
    .unwrap();
    assert_eq!(run(&js), "[[1 2] [2 3]]\n");

    // Duplicate ratio keys (both i64 and huge) inside a discarded map are still
    // rejected; distinct huge ratios and a huge ratio beside its f64 value stay
    // distinct. Zero-denominator and malformed ratios fail in the parser even under #_.
    for dup in [
        "[1 #_{1/2 :a 2/4 :b} 2]",
        "[1 #_{99999999999999999999/2 :a 199999999999999999998/4 :b} 2]",
        "[1 #_{99999999999999999999/2 :a 299999999999999999997/6 :b} 2]",
    ] {
        let err = MacroHost::new()
            .read_compiler_form(&Source::new("dup.cljs", dup))
            .unwrap_err();
        assert!(err.message.contains("DuplicateMapKey"), "{dup}: {err}");
    }
    for distinct in [
        "(pr-str [1 #_{99999999999999999999/2 :a 199999999999999999999/4 :b} 2])",
        "(pr-str [1 #_{99999999999999999999/2 :a 5.0e19 :b} 2])",
    ] {
        check(distinct, "[1 2]");
    }
    for bad in ["4/0", "0/0", "4/-2", "#_4/0 1", "#_0/0 1"] {
        assert!(
            light_cljs::parse(bad).is_err(),
            "expected parse error: {bad}"
        );
    }

    // Discard-only input with a non-integral ratio reads as None.
    assert!(
        MacroHost::new()
            .read_compiler_form(&Source::new("discard.cljs", "#_4/5"))
            .unwrap()
            .is_none()
    );

    // Inactive reader conditional branches and discarded ratios in .cljc files.
    let root = TempDir::new("cljc-ratio-discards");
    std::fs::write(
        root.join("app.cljc"),
        r#"(ns app)
           #_4/5
           #_#?(:cljs 4/5)
           #_#{1/2 0.5}
           (pr-str [#?(:clj 4/5 :cljs 1)
                    #?(:clj (foo 314159/100000) :cljs 2)
                    #?(:clj 4/5)
                    #_4/5
                    #_(foo 314159/100000)
                    3])"#,
    )
    .unwrap();
    let js = light_cljs::compile_namespace("app", std::slice::from_ref(root.path())).unwrap();
    assert_eq!(run(&js), "[1 2 3]\n");

    // Discarded duplicate sets in .cljc still fail with "duplicate set member",
    // both via compile_namespace and via the compile --entry CLI.
    for (i, dup_set) in ["#_#{1 1} 2", "#_#_#{1 1} 3 2", "#_[1 #_#{1 1} 2] 3"]
        .into_iter()
        .enumerate()
    {
        let ns = format!("bad-set-{i}");
        std::fs::write(
            root.join(format!("bad_set_{i}.cljc")),
            format!("(ns {ns}) {dup_set}"),
        )
        .unwrap();
        let ns_err =
            light_cljs::compile_namespace(&ns, std::slice::from_ref(root.path())).unwrap_err();
        assert!(
            ns_err.message.contains("duplicate set member"),
            "{ns}.cljc ({dup_set}): {ns_err}"
        );
    }
    let cli_dup = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "compile",
            "--no-cache",
            "--entry",
            "bad-set-0",
            "--source-paths",
        ])
        .arg(root.path())
        .output()
        .unwrap();
    assert!(!cli_dup.status.success(), "compile accepted bad-set-0");
    let stderr = String::from_utf8(cli_dup.stderr).unwrap();
    assert!(
        stderr.contains("duplicate set member"),
        "compile bad-set-0: {stderr}"
    );

    // Runtime read-string / cljs.reader still reads ratios as JS Numbers and drops #_ ratios.
    check(
        r#"(pr-str [(read-string "4/5")
                    (read-string "4/2")
                    (read-string "[1 #_4/5 2]")])"#,
        "[0.8 2 [1 2]]",
    );
    std::fs::write(
        root.join("runtime_ratio.cljs"),
        r#"(ns runtime-ratio (:require [cljs.reader :as r] [clojure.edn :as edn]))
           (pr-str [(r/read-string "4/5")
                    (r/read-string "4/2")
                    (r/read-string "[1 #_4/5 2]")
                    (edn/read-string "[1 #_4/5 2]")])"#,
    )
    .unwrap();
    let js =
        light_cljs::compile_namespace("runtime-ratio", std::slice::from_ref(root.path())).unwrap();
    assert_eq!(run(&js), "[0.8 2 [1 2] [1 2]]\n");

    // CLI compile and -e for discarded and unselected ratio literals.
    for (args, expected) in [
        (&["-e", "[1 #_4/5 2]"][..], "[1 2]\n"),
        (&["-e", "[1 #_(foo 314159/100000) 2]"][..], "[1 2]\n"),
        (&["-e", "#_4/5 1"][..], "1\n"),
        (
            &["-e", "[1 #?(:clj 4/5 :cljs 2) #?(:clj 3/4)]"][..],
            "[1 2]\n",
        ),
        (&["-e", "[4/2 +4/2 -4/2 0/5 -0/5]"][..], "[2 2 -2 0 0]\n"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            expected,
            "{args:?}"
        );
    }
    let compile_out = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "debug",
            "compile",
            "-e",
            "(pr-str [1 #_4/5 #_(foo 314159/100000) 2])",
        ])
        .output()
        .unwrap();
    assert!(
        compile_out.status.success(),
        "{}",
        String::from_utf8_lossy(&compile_out.stderr)
    );
    assert_eq!(
        run(&String::from_utf8(compile_out.stdout).unwrap()),
        "[1 2]\n"
    );
}

#[test]
fn undiscarded_non_integral_ratio_literals_fail_with_located_error_naming_literal() {
    use light_cljs::compiler_data::Source;
    // Reader API (MacroHost::read_compiler_form) reports the literal, never Lower(NumericOverflow).
    for (source, literal) in [
        ("(+ 1 4/5)", "4/5"),
        ("'4/5", "4/5"),
        ("(- 1 -314159/100000)", "-314159/100000"),
        ("[#_1 4/5]", "4/5"),
    ] {
        let err = MacroHost::new()
            .read_compiler_form(&Source::new("ratio.cljs", source))
            .unwrap_err();
        assert!(
            err.message.contains("non-integral ratio literal")
                && err.message.contains(literal)
                && !err.message.contains("NumericOverflow"),
            "{source}: {err}"
        );
        assert_eq!(err.span.text(), literal, "{source}");
    }

    // -e CLI gives a located error naming the literal, not Lower(NumericOverflow).
    for (source, literal, col) in [
        ("(+ 1 4/5)", "4/5", 6),
        ("'4/5", "4/5", 2),
        ("[#_1 314159/100000]", "314159/100000", 6),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(["-e", source])
            .output()
            .unwrap();
        assert!(!output.status.success(), "-e accepted {source}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            stderr.contains(&format!("1:{col}:"))
                && stderr.contains("non-integral ratio literal")
                && stderr.contains(literal)
                && !stderr.contains("NumericOverflow"),
            "-e {source}: {stderr}"
        );
    }

    // compile CLI rejects both direct and reader-expanded undiscarded ratios
    // with a located message naming the literal, never Lower(NumericOverflow).
    for (source, literal, col) in [
        ("(+ 1 4/5)", "4/5", 6),
        ("[#_1 4/5]", "4/5", 6),
        ("(defmacro m [] 4/5) (m)", "4/5", 16),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(["debug", "compile", "-e", source])
            .output()
            .unwrap();
        assert!(!output.status.success(), "compile accepted {source}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            stderr.contains(&format!("1:{col}:"))
                && stderr.contains("non-integral ratio literal")
                && stderr.contains(literal)
                && stderr.contains("is not a valid ClojureScript constant")
                && !stderr.contains("NumericOverflow"),
            "compile {source}: {stderr}"
        );
    }
}

#[test]
fn read_eval_skipped_in_suppressed_regions_and_rejected_when_selected() {
    use std::fs;

    // Issue #4: unsupported #= in unselected #? / #?@ branches and under #_ is skipped.
    let dir = TempDir::new("read-eval-suppressed");
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::write(
        dir.join("a/core.cljc"),
        "(ns a.core)\n\
         (def x #?(:clj #=(js/console.log 1) :cljs 3))\n\
         (def nested #?(:clj (let [y (do #=(js/console.log 1))] y) :cljs 4))\n\
         (def spliced [1 #?@(:clj [#=(js/console.log 1)] :cljs [2 3])])\n\
         (def unmatched [1 #?@(:clj [#=(js/console.log 1)]) 2])\n\
         (def discarded #_ #=(js/console.log 1) 5)\n\
         (def discarded-in-selected #?(:cljs #_ #=(js/console.log 1) 6))\n\
         (def discarded-conditional #_ #?(:cljs #=(js/console.log 1)) 7)\n\
         (def discarded-splice [#_ #?@(:cljs [#=(js/console.log 1) 8])])\n\
         (def discarded-overflow #_ #=(+ 9007199254740991 1) 9)\n\
         (pr-str [x nested spliced unmatched discarded discarded-in-selected discarded-conditional discarded-splice discarded-overflow])\n",
    )
    .unwrap();
    let js = light_cljs::compile_namespace("a.core", std::slice::from_ref(dir.path())).unwrap();
    assert_eq!(run(&js), "[3 4 [1 2 3] [1 2] 5 6 7 [8] 9]\n");

    // #_ #=(...) also compiles in standalone .cljs expressions.
    check("#_ #=(js/console.log 1) 3", "3");
    check("(pr-str [1 #_ #=(js/console.log 1) 2])", "[1 2]");

    // Issue #4 exact repro through `-e` CLI.
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "-e",
            "(ns a.core)\n(def x #?(:clj #=(js/console.log 1) :cljs 3))\nx",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "3\n");

    // Selected unsupported #= errors in .cljc namespace compilation with exact
    // position, single location, and single `(bytes a..b)` suffix.
    for (body, line, col) in [
        ("#=(js/console.log 1)", 2, 1),
        ("(def x #?(:clj 1 :cljs #=(js/console.log 1)))", 2, 24),
        ("(def x #?(:cljs (do #=(js/console.log 1))))", 2, 21),
        ("(def x #?(:lcljs #=(js/console.log 1) :cljs 3))", 2, 18),
        ("(def x #?(:default #=(js/console.log 1)))", 2, 20),
        ("(def x [#?@(:cljs [#=(js/console.log 1)])])", 2, 20),
        ("(def x [#_ #?@(:cljs [1 #=(js/console.log 1)])])", 2, 25),
    ] {
        fs::write(dir.join("a/bad.cljc"), format!("(ns a.bad)\n{body}\n")).unwrap();
        let err =
            light_cljs::compile_namespace("a.bad", std::slice::from_ref(dir.path())).unwrap_err();
        assert_eq!(err.line_column, Some((line, col)), "{body}: {err}");
        let text = err.to_string();
        assert!(
            text.contains("#=")
                && text.contains("js/console.log")
                && text.contains("literal")
                && text.contains("macro")
                && text.contains("def"),
            "{body}: {text}"
        );
        let loc = format!(":{line}:{col}:");
        assert_eq!(
            text.matches(&loc).count(),
            1,
            "duplicated location in {body}: {text}"
        );
        assert_eq!(
            text.matches("(bytes ").count(),
            1,
            "duplicated bytes suffix in {body}: {text}"
        );
    }

    // Selected unsupported #= via `-e` CLI has exact position, single location,
    // and no duplicated `(bytes a..b)` suffix.
    for (source, col) in [
        ("#=(js/console.log 1)", 1),
        ("(def x #=(js/console.log 1))", 8),
        ("(def x #?(:clj 1 :cljs #=(js/console.log 1)))", 24),
        ("[#?@(:cljs [#=(js/console.log 1)])]", 13),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(["-e", source])
            .output()
            .unwrap();
        assert!(!output.status.success(), "-e accepted {source}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        let loc = format!("1:{col}:");
        assert!(
            stderr.contains(&loc)
                && stderr.contains("#=")
                && stderr.contains("js/console.log")
                && stderr.contains("literal")
                && stderr.contains("macro")
                && stderr.contains("def"),
            "-e {source}: {stderr}"
        );
        assert_eq!(
            stderr.matches(&loc).count(),
            1,
            "duplicated location in -e {source}: {stderr}"
        );
        assert_eq!(
            stderr.matches("(bytes ").count(),
            1,
            "duplicated bytes suffix in -e {source}: {stderr}"
        );
    }

    // REPL skips suppressed #=, folds supported #=, and rejects unsupported #=
    // without duplicated location or bytes.
    let mut child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            b"#?(:clj #=(js/console.log 1) :cljs 3)\n\
              #=(* 1000 60 60 24 365)\n\
              #=(* 2 #=(+ 3 4))\n\
              #=(js/console.log 1)\n\
              #?(:cljs #=(js/console.log 1))\n\
              #_ #=(js/console.log 1) 4\n",
        )
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "3\n31536000000\n14\n4\n"
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    let error_lines: Vec<_> = stderr.lines().collect();
    assert_eq!(error_lines.len(), 2, "{stderr}");
    for line in error_lines {
        assert!(
            line.contains("#=")
                && line.contains("js/console.log")
                && line.contains("literal")
                && line.contains("macro")
                && line.contains("def"),
            "{line}"
        );
        assert_eq!(line.matches("(bytes ").count(), 1, "{line}");
    }
}

#[test]
fn read_eval_folds_selected_integer_arithmetic_and_rejects_unsupported_forms() {
    use light_cljs::compiler_data::Name;
    use std::fs;

    // Issue #4 motivating example compiles to the folded integer literal 31536000000.
    let dir = TempDir::new("read-eval-fold");
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::write(
        dir.join("a/core.cljc"),
        "(ns a.core\n\
           (:refer-clojure :exclude [+])\n\
           (:require [cljs.core :as core]))\n\
         (def millis-per-year #=(* 1000 60 60 24 365))\n\
         (def nested #=(* 2 #=(+ 3 4)))\n\
         (def quoted '#=(* 2 #=(+ 3 4)))\n\
         (def quoted-vec '[a #=(* 2 #=(+ 3 4))])\n\
         (def syntax-quoted `[#=(* 2 #=(+ 3 4))])\n\
         (def in-cond #?(:clj #=(js/console.log 1) :cljs #=(* 2 #=(+ 3 4))))\n\
         (def in-splice [#?@(:cljs [#=(* 2 #=(+ 3 4)) #=(inc 14)])])\n\
         (def cond-arg #=(+ 1 #?(:cljs 2 :clj (nope))))\n\
         (def splice-arg #=(+ #?@(:cljs [1 2 3] :clj [x])))\n\
         (def discard-inside #=(+ 1 #_ #=(js/console.log 1) 2))\n\
         (def discard-splice-keep [#_ #?@(:cljs [1 #=(+ 1 2)])])\n\
         (def ignores-local (let [+ (fn [& _] :wrong)] #=(+ 1 2)))\n\
         (def in-case (case 14 #=(* 2 #=(+ 3 4)) :matched :miss))\n\
         (def in-map {#=(+ 1 2) :ok})\n\
         (pr-str [millis-per-year nested quoted quoted-vec syntax-quoted in-cond in-splice cond-arg splice-arg discard-inside discard-splice-keep ignores-local in-case (get in-map 3)])\n",
    )
    .unwrap();
    let js = light_cljs::compile_namespace("a.core", std::slice::from_ref(dir.path())).unwrap();
    assert!(
        js.contains("31536000000"),
        "expected folded literal 31536000000 in emitted JS"
    );
    assert_eq!(
        run(&js),
        "[31536000000 14 14 [a 14] [14] 14 [14 15] 3 6 3 [3] 3 :matched :ok]\n"
    );

    // Every allowed head, both qualifications, arity boundaries, signed and radix
    // operands, and both safe-integer endpoints.
    for (expr, expected) in [
        ("#=(+)", "0"),
        ("#=(cljs.core/+)", "0"),
        ("#=(+ 7)", "7"),
        ("#=(cljs.core/+ 1 2 3)", "6"),
        ("#=(*)", "1"),
        ("#=(cljs.core/*)", "1"),
        ("#=(* 7)", "7"),
        ("#=(cljs.core/* 2 3 4)", "24"),
        ("#=(- 7)", "-7"),
        ("#=(cljs.core/- 7)", "-7"),
        ("#=(- -7)", "7"),
        ("#=(- +7)", "-7"),
        ("#=(- 0)", "0"),
        ("#=(- 10 3 2)", "5"),
        ("#=(cljs.core/- 10 3 2)", "5"),
        ("#=(inc 5)", "6"),
        ("#=(cljs.core/inc -1)", "0"),
        ("#=(dec 5)", "4"),
        ("#=(cljs.core/dec 0)", "-1"),
        ("#=(+ +10 -3 -0 +0)", "7"),
        ("#=(+ 0x10 010 2r101 36rz)", "64"),
        ("#=(+ -0x10 -010 -2R101 +16Rff)", "226"),
        ("#=(* 2 #=(+ 3 4))", "14"),
        ("'#=(* 2 #=(+ 3 4))", "14"),
        ("#=(+ 9007199254740991)", "9007199254740991"),
        ("#=(+ -9007199254740991)", "-9007199254740991"),
        ("#=(+ 9007199254740990 1)", "9007199254740991"),
        ("#=(- -9007199254740990 1)", "-9007199254740991"),
        ("#=(- 9007199254740991)", "-9007199254740991"),
        ("#=(- -9007199254740991)", "9007199254740991"),
        ("#=(inc 9007199254740990)", "9007199254740991"),
        ("#=(dec -9007199254740990)", "-9007199254740991"),
        ("#=(* 9007199254740991 -1)", "-9007199254740991"),
        ("#=(+ 0x1fffffffffffff)", "9007199254740991"),
        ("#=(+ -0x1fffffffffffff)", "-9007199254740991"),
    ] {
        check(expr, expected);
    }

    // Positive `-e` CLI checks.
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "-e",
            "(def millis-per-year #=(* 1000 60 60 24 365)) [millis-per-year '#=(* 2 #=(+ 3 4))]",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "[31536000000 14]\n"
    );

    // Rejected forms: unsupported heads, aliases, non-lists, arities, argument
    // shapes, unsafe literals, and intermediate/result overflows.
    for (source, expected_col, reason_hint) in [
        ("#=(+ 1 (* 2 3))", 1, "(* 2 3)"),
        ("#=(js/console.log 1)", 1, "js/console.log"),
        ("#=foo", 1, "foo"),
        ("#=1", 1, "1"),
        ("#=[+ 1 2]", 1, "[+ 1 2]"),
        ("#=()", 1, "empty"),
        ("#=(1 2)", 1, "symbol"),
        ("#=(/ 4 2)", 1, "/"),
        ("#=(quot 4 2)", 1, "quot"),
        ("#=(rem 4 2)", 1, "rem"),
        ("#=(str 1)", 1, "str"),
        ("#=(clojure.core/+ 1 2)", 1, "clojure.core/+"),
        ("#=(c/+ 1 2)", 1, "c/+"),
        ("#=(-)", 1, "argument"),
        ("#=(cljs.core/-)", 1, "argument"),
        ("#=(inc)", 1, "argument"),
        ("#=(cljs.core/inc)", 1, "argument"),
        ("#=(inc 1 2)", 1, "argument"),
        ("#=(cljs.core/inc 1 2)", 1, "argument"),
        ("#=(dec)", 1, "argument"),
        ("#=(cljs.core/dec)", 1, "argument"),
        ("#=(dec 1 2)", 1, "argument"),
        ("#=(cljs.core/dec 1 2)", 1, "argument"),
        ("#=(+ 1.5 1)", 1, "1.5"),
        ("#=(+ 1.0 1)", 1, "1.0"),
        ("#=(+ 1e2 1)", 1, "1e2"),
        ("#=(+ 1/2 1)", 1, "1/2"),
        ("#=(+ 4/2 1)", 1, "4/2"),
        ("#=(+ 1N 1)", 1, "1N"),
        ("#=(+ 1M 1)", 1, "1M"),
        ("#=(+ 1 x)", 1, "x"),
        ("#=(+ 1 '2)", 1, "'2"),
        ("#=(+ 1 [2])", 1, "[2]"),
        ("#=(+ 1 \"2\")", 1, "\"2\""),
        ("#=(+ 1 ##Inf)", 1, "##Inf"),
        ("#=(+ 1 #inst \"2020-01-01\")", 1, "#inst"),
        ("#=(+ 9007199254740992)", 1, "9007199254740992"),
        ("#=(+ -9007199254740992)", 1, "-9007199254740992"),
        ("#=(+ 0x20000000000000)", 1, "0x20000000000000"),
        (
            "#=(+ 9999999999999999999999999999999999999999)",
            1,
            "9999999999999999999999999999999999999999",
        ),
        ("#=(* 0 9007199254740992)", 1, "9007199254740992"),
        ("#=(+ 9007199254740991 1)", 1, "overflow"),
        ("#=(- -9007199254740991 1)", 1, "overflow"),
        ("#=(inc 9007199254740991)", 1, "overflow"),
        ("#=(dec -9007199254740991)", 1, "overflow"),
        ("#=(- 9007199254740991 -1 1)", 1, "overflow"),
        ("#=(+ 9007199254740991 1 -1)", 1, "overflow"),
        ("#=(* 9007199254740991 2 0)", 1, "overflow"),
        ("#=(* 9007199254740991 9007199254740991)", 1, "overflow"),
        ("#=(* 2 #=(/ 4 2))", 8, "/"),
        ("#=(+ 1 #=(inc 9007199254740991))", 8, "overflow"),
    ] {
        fs::write(
            dir.join("a/reject.cljc"),
            format!("(ns a.reject (:require [cljs.core :as c]))\n{source}\n"),
        )
        .unwrap();
        let err = light_cljs::compile_namespace("a.reject", std::slice::from_ref(dir.path()))
            .unwrap_err();
        assert_eq!(err.line_column, Some((2, expected_col)), "{source}: {err}");
        let text = err.to_string();
        assert!(
            text.contains("#=")
                && text.contains(reason_hint)
                && text.contains("inc")
                && text.contains("dec")
                && text.contains("9007199254740991")
                && text.contains("literal")
                && text.contains("macro")
                && text.contains("def"),
            "{source}: {text}"
        );
        let loc = format!(":2:{expected_col}:");
        assert_eq!(
            text.matches(&loc).count(),
            1,
            "duplicated location in {source}: {text}"
        );
    }

    // A rejected #= argument must not invoke a registered data reader.
    let mut host = MacroHost::new();
    host.register_compiler_data_reader(
        Name::new(Some("test"), "boom"),
        "(fn [_] (throw (js/Error. \"BOOM_DATA_READER_CALLED\")))",
    )
    .unwrap();
    host.register_compiler_data_reader(
        Name::new(Some("test"), "count"),
        "(let [n (atom 0)] (fn [x] [(swap! n inc) x]))",
    )
    .unwrap();
    for bad in [
        "#=(+ 1 #test/boom 2)",
        "#=(+ 1 #=(+ #test/boom 2))",
        "#=(js/console.log #test/boom 1)",
        "#=(inc #test/boom 1 2)",
        "#=(+ 1 #_ #test/boom 2 (* 3 4))",
    ] {
        let err = compile_with_macros(bad, &mut host).unwrap_err().to_string();
        assert!(
            !err.contains("BOOM_DATA_READER_CALLED") && err.contains("#="),
            "{bad}: {err}"
        );
    }
    let err = compile_with_macros("#=(+ 1 #test/count 2)", &mut host)
        .unwrap_err()
        .to_string();
    assert!(err.contains("#="), "{err}");
    // Verify the reader counter was never incremented by the rejected #= form.
    assert_eq!(
        run(&compile_with_macros("(pr-str #test/count :after)", &mut host).unwrap()),
        "[1 :after]\n"
    );

    // Folded #= integers share reader map-key identity with ordinary integer literals.
    let dup = compile("{3 :a #=(+ 1 2) :b}").unwrap_err().to_string();
    assert!(dup.contains("DuplicateMapKey"), "{dup}");
    check(
        "(pr-str (= (count {3.0 :a 3 :b}) (count {3.0 :a #=(+ 1 2) :b})))",
        "true",
    );
}

#[test]
fn conditional_skips_trailing_features_and_reports_reached_reserved_feature() {
    use std::fs;

    // Issue #5: trailing feature keys after a selected branch (including `:else`,
    // `:none`, and non-keywords) are skipped for both `#?` and `#?@`.
    let dir = TempDir::new("conditional-trailing-features");
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::write(
        dir.join("a/core.cljc"),
        "(ns a.core)\n\
         (def x #?(:clj 1 :cljs 2 :jank (cpp/== 1 2) :else false))\n\
         (def with-none #?(:clj 1 :cljs 3 :none false))\n\
         (def lcljs-first #?(:lcljs 4 :cljs 5 :else false))\n\
         (def default-first #?(:default 6 :none false))\n\
         (def spliced-else [1 #?@(:clj [9] :cljs [2 3] :jank [(cpp/== 1 2)] :else [false])])\n\
         (def spliced-none [1 #?@(:clj [9] :cljs [4 5] :none [false])])\n\
         (def non-kw-after #?(:cljs 7 x 8))\n\
         (def nested-unselected #?(:clj #?(:jank 1 :else 2) :cljs 9))\n\
         (def discard-after-match #?(:cljs 10 (#_ #unknown/tag 1 :k) 11 #_ #unknown/tag 12))\n\
         (pr-str [x with-none lcljs-first default-first spliced-else spliced-none non-kw-after nested-unselected discard-after-match])\n",
    )
    .unwrap();
    let js = light_cljs::compile_namespace("a.core", std::slice::from_ref(dir.path())).unwrap();
    assert_eq!(run(&js), "[2 3 4 6 [1 2 3] [1 4 5] 7 9 10]\n");

    // Issue #5 exact repro through `-e` CLI.
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "-e",
            "(ns a.core)\n(def x #?(:clj 1 :cljs 2 :jank (cpp/== 1 2) :else false))\nx",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "2\n");

    // Reached reserved features error in `.cljc` compilation with exact column,
    // naming the reserved feature and suggesting `:default`.
    for (body, feature, col) in [
        ("(def x #?(:clj 1 :else 2))", ":else", 18),
        ("(def x #?(:clj 1 :none 2))", ":none", 18),
        ("(def x [#?@(:clj [1] :else [2])])", ":else", 22),
        ("(def x [#?@(:clj [1] :none [2])])", ":none", 22),
        ("(def x #?(:cljs #?(:clj 1 :else 2)))", ":else", 27),
    ] {
        fs::write(dir.join("a/bad.cljc"), format!("(ns a.bad)\n{body}\n")).unwrap();
        let err =
            light_cljs::compile_namespace("a.bad", std::slice::from_ref(dir.path())).unwrap_err();
        assert_eq!(err.line_column, Some((2, col)), "{body}: {err}");
        let text = err.to_string();
        assert!(
            text.contains(feature)
                && text.contains(":default")
                && !text.contains("InvalidConditional"),
            "{body}: {text}"
        );
    }

    // Reached `:else` through `-e` CLI reports the reserved feature and suggests `:default`.
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args(["-e", "#?(:clj 1 :else 2)"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("1:11:")
            && stderr.contains(":else")
            && stderr.contains(":default")
            && !stderr.contains("InvalidConditional"),
        "{stderr}"
    );

    // `:lcljs` unreachable-branch warning still triggers even when a reserved
    // feature appears between the selected branch and the unreachable `:lcljs`.
    fs::write(
        dir.join("a/warn.cljc"),
        "(ns a.warn)\n(def v #?(:cljs 1 :else 2 :lcljs 3))\n(defn -main [] (println v))\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "--warnings",
            "--source-paths",
            dir.path().to_str().unwrap(),
            "-m",
            "a.warn",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "1\n");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("[unreachable-reader-branch]")
            && stderr.contains(":lcljs reader conditional branch after :cljs is never read"),
        "{stderr}"
    );
}
