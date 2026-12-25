//! Rust application preparation regressions.
use crate::temp_dir::TempDir;
use light_cljs::{
    ApplicationOptions, GlobalId, MacroHost, OptimizationLevel, Program, analyze,
    analyze_with_macros, compile_namespace, emit_js, parse, prepare_application,
};
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

fn program(source: &str) -> Program {
    analyze(source, &parse(source).unwrap()).unwrap_or_else(|error| panic!("{source}\n{error}"))
}
/// Run `js` as a Node script and return its stdout; a nonzero exit fails.
pub(crate) fn execute(js: &str) -> String {
    let node = std::env::var_os("NODE").unwrap_or_else(|| "node".into());
    // Large scripts (e.g. unoptimized multi-form programs near 1 MB) can
    // exhaust Windows CreateProcess (32 KiB) or macOS argv/stack limits if
    // passed via `--eval`; pipe via stdin.
    let output = if js.len() > 8_192 {
        let mut child = Command::new(node)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("optimization tests require Node");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(js.as_bytes())
            .expect("failed writing script to Node stdin");
        child
            .wait_with_output()
            .expect("optimization tests require Node")
    } else {
        Command::new(node)
            .args(["--eval", js])
            .output()
            .expect("optimization tests require Node")
    };
    assert!(
        output.status.success(),
        "{}\n{js}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
/// Options at `level` whose `Advanced` output keeps the compiler's names, the
/// runtime as written and the emitter's layout
/// ([`ApplicationOptions::pseudo_names`]), for tests that read the output's
/// text. Tests that run programs use the terse default.
pub(crate) fn readable(level: OptimizationLevel) -> ApplicationOptions {
    let mut options = ApplicationOptions::new(level);
    options.pseudo_names = true;
    options
}
/// Run `source` at every optimization level in Node, printing its value as
/// `JSON.stringify` gives it, and require every level to print what `None`
/// (the oracle) prints; returns that output. The protocol, record, reify,
/// type and extension suites run their programs through this, so rapid type
/// analysis (light-cljs-211) and every other `Advanced` pass see them.
/// Keyed names the program prints are compared with each output's key
/// written as the placeholder (docs/value-layout.md, section 1).
pub(crate) fn json_at_every_level(source: &str) -> String {
    let program = analyze(
        source,
        &parse(source).unwrap_or_else(|error| panic!("{source}: {error}")),
    )
    .unwrap_or_else(|error| panic!("{source}: {error}"));
    let outputs = OptimizationLevel::ALL.map(|level| {
        let prepared = prepare_application(&program, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        let printed = execute(&format!("console.log(JSON.stringify({js}));"));
        whole_names(&prepared, &js, &printed)
    });
    for (level, output) in OptimizationLevel::ALL.iter().zip(&outputs).skip(1) {
        assert_eq!(output, &outputs[0], "at {level}: {source}");
    }
    outputs[0].clone()
}
/// `printed`, what `js`, the output of `prepared`, printed, with each short
/// keyed name of an `Advanced` output written whole (light-cljs-1048) and the
/// output's key as the placeholder, as every level prints them.
pub(crate) fn whole_names(
    prepared: &light_cljs::PreparedApplication,
    js: &str,
    printed: &str,
) -> String {
    let Some(key) = light_cljs::runtime_key::RuntimeKey::written(js) else {
        return printed.to_owned();
    };
    let names = prepared
        .short_names()
        .into_iter()
        .collect::<std::collections::HashMap<_, _>>();
    let prefix = format!("${}", key.key());
    let mut whole = String::with_capacity(printed.len());
    let mut rest = printed;
    while let Some(at) = rest.find(&prefix) {
        let after = &rest[at + prefix.len()..];
        let code = after
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(after.len());
        let short = &rest[at..at + prefix.len() + code];
        whole.push_str(&rest[..at]);
        whole.push_str(names.get(short).map_or(short, String::as_str));
        rest = &rest[at + short.len()..];
    }
    whole.push_str(rest);
    key.unapply(&whole)
}
/// Print the value of the expression `js` with `console.log`.
fn result(js: &str) -> String {
    execute(&format!("console.log({js});"))
}
/// Every optimization level prints `expected`.
fn both(source: &str, expected: &str) {
    let program = program(source);
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&program, ApplicationOptions::new(level));
        assert_eq!(
            result(&prepared.emit_js()),
            expected,
            "optimize={level}: {source}"
        );
    }
}

/// light-cljs-419: where raw text binds a local's hole again in a scope
/// inside the local's, the same compiler name has two declarations one of
/// which shadows the other, and the scope analysis cannot tell every
/// occurrence's binding (a parameter initializer sees the outer one, not
/// the body's `var`; a `var` in a `catch` of the same name assigns the
/// catch parameter). Such locals keep one name for the spelling, as before
/// locals were named per scope.
#[test]
fn raw_js_holes_that_shadow_their_local_keep_their_bindings() {
    for (source, expected) in [
        (
            r#"(let [x (js* "10") y (js* "0")]
                 (js* "(function(~{} = ~{}) { var ~{} = 20; return ~{}; })()" y x x y))"#,
            "10\n",
        ),
        (
            r#"(let [x (js* "10") y (js* "0")]
                 (js* "(({a: ~{} = ~{}}) => { var ~{} = 20; return ~{}; })({})" y x x y))"#,
            "10\n",
        ),
        (
            r#"(let [x 5]
                 (pr-str [(js* "(function() { try { throw 1; } catch (~{}) { var ~{} = 2; } return ~{}; })()" x x x) x]))"#,
            "[nil 5]\n",
        ),
        (
            r#"(fn? (let [x 3] (js* "(function(~{}) { return ~{}; })" x x)))"#,
            "true\n",
        ),
    ] {
        both(source, expected);
    }
}

#[test]
fn raw_js_var_holes_assign_lexical_locals_without_losing_iteration_captures() {
    for (source, expected) in [
        (
            r#"(let [props #js {:a 4 :z 8} x (js* "undefined") rest (js* "undefined")]
                (js* "var {~{}: ~{}, ...~{}} = ~{}" "a" x rest props)
                (pr-str [x (.-z rest)]))"#,
            "[4 8]\n",
        ),
        (
            r#"(let [x 4] (js* "var ~{x}; var raw = ~{x} + 1, ~{x} = raw * 2") x)"#,
            "10\n",
        ),
        (
            r#"(let [x 1] (js* "if (true) { var {a: ~{} = 7} = {}; }
                              for (var ~{} of [2, 3]) { ~{} += 1; }" x x x) x)"#,
            "4\n",
        ),
        (
            r#"(let [x 1] (js* "for (var ~{} = 0, raw = 2; ~{} < raw; ~{}++) {}" x x x) x)"#,
            "2\n",
        ),
        (
            r#"(let [x 1] (pr-str [(js* "(function() { var ~{} = 7; return ~{}; })()" x x) x]))"#,
            "[7 1]\n",
        ),
        (r#"(let [x 1] (js* "~{} = 9" x) x)"#, "9\n"),
        (
            r#"(loop [i 0 out []]
              (if (< i 3)
                (let [x (js* "undefined")]
                  (js* "var {a: ~{}} = {a: ~{}}" x i)
                  (recur (inc i) (conj out (fn [] x))))
                (pr-str (mapv (fn [f] (f)) out))))"#,
            "[0 1 2]\n",
        ),
        (
            r#"(loop [i 0 out []]
              (if (< i 3)
                (do (js* "var ~{} = ~{} + 1" i i)
                    (recur i (conj out (fn [] i))))
                (pr-str (mapv (fn [f] (f)) out))))"#,
            "[1 2 3]\n",
        ),
        (
            r#"(let [x 1]
              (js* "var {a: ~{}, b: raw = ~{} + 3} = {a: 2}; ~{} = raw" x x x)
              x)"#,
            "5\n",
        ),
    ] {
        both(source, expected);
    }
}

#[test]
fn macro_only_helpers_are_removed_after_expansion_but_shared_helpers_survive() {
    let source = r#"
      (def optimizer-only-constant "OPTIMIZER_MACRO_ONLY_SENTINEL")
      (defn optimizer-only-helper [] optimizer-only-constant)
      (defmacro expanded [] (count (optimizer-only-helper)))
      (expanded)"#;
    let mut host = MacroHost::new();
    let program = analyze_with_macros(source, &parse(source).unwrap(), &mut host).unwrap();
    let off = prepare_application(&program, ApplicationOptions::new(OptimizationLevel::None));
    let on = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Prepare),
    );
    assert!(off.emit_js().contains("OPTIMIZER_MACRO_ONLY_SENTINEL"));
    assert!(!on.emit_js().contains("OPTIMIZER_MACRO_ONLY_SENTINEL"));
    assert!(on.stats().removed_definitions >= 2);
    assert_eq!(result(&off.emit_js()), result(&on.emit_js()));
    assert_eq!(emit_js(&program), on.emit_js());
    assert!(!on.emit_js().contains("__lightCompilerRoots"));
    both(
        r#"(def factor 2) (defn twice [x] (* factor x))
        (defmacro doubled [x] (twice x)) (pr-str [(doubled 21) (twice 21)])"#,
        "[42 42]\n",
    );
}

#[test]
fn unused_initializers_and_standalone_effects_keep_order_and_run_once() {
    let program = program(
        r#"
      (def never-read (js/connect))
      (js/trace.push "standalone")
      (def also-unused (js/trace.push "initializer"))
      (js/trace.push "last")
      42"#,
    );
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            execute(&format!(
                "globalThis.trace=[];globalThis.connect=()=>{{trace.push('connect');return 7;}};console.log({js});console.log(JSON.stringify(trace));"
            )),
            "42\n[\"connect\",\"standalone\",\"initializer\",\"last\"]\n"
        );
    }
}

#[test]
fn discarded_throwing_initializer_still_aborts_after_prior_effects() {
    let program = program(
        r#"(js/trace.push "before")
        (def unused (throw (js/Error. "optimizer-boom")))
        (js/trace.push "after") 42"#,
    );
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            execute(&format!(
                "globalThis.trace=[];try{{{js};}}catch(e){{console.log(e.message);}}console.log(JSON.stringify(trace));"
            )),
            "optimizer-boom\n[\"before\"]\n"
        );
    }
}

#[test]
fn specialization_preserves_mutable_callees_vars_and_dynamic_bindings() {
    both(
        r#"(defn f [] 1) (def saved f) (def f (fn [] 2))
        (pr-str [(saved) (f)])"#,
        "[1 2]\n",
    );
    both(
        r#"(defn f [x] (+ 1 x))
        (pr-str [(f (do (set! f (fn [x] (+ 10 x))) 2)) (f 2)])"#,
        "[3 12]\n",
    );
    both(
        r#"(def ^:dynamic f (fn [] 1))
        (pr-str [(binding [f (fn [] 2)] (f)) (f)
                 (with-redefs [f (fn [] 3)] (f)) (f)])"#,
        "[2 1 3 1]\n",
    );
    both(
        r#"(defn f [] 1) (def v (var f)) (def saved-v v) (def f (fn [] 2))
        (pr-str [(v) (@v) (identical? v saved-v) (:name (meta v))])"#,
        "[2 2 true f]\n",
    );
}

#[test]
fn retained_protocol_extensions_change_saved_dispatch() {
    both(
        r#"(defprotocol P (f [x])) (def saved f)
        (extend-type number P (f [x] (+ x 1)))
        (def before (saved 4))
        (extend-type number P (f [x] (+ x 2)))
        (pr-str [before (saved 4) (f 4)])"#,
        "[5 6 6]\n",
    );
}

#[test]
fn explicit_exports_retain_otherwise_unused_definitions() {
    let program = program(
        r#"(def exported "OPTIMIZER_EXPORT_SENTINEL")
        (def private-value "OPTIMIZER_PRIVATE_SENTINEL") 42"#,
    );
    let exported = GlobalId(
        program
            .globals
            .iter()
            .position(|binding| binding.name == "exported")
            .unwrap(),
    );
    let without = prepare_application(
        &program,
        ApplicationOptions::new(OptimizationLevel::Prepare),
    );
    let with = prepare_application(
        &program,
        ApplicationOptions {
            optimize: OptimizationLevel::Prepare,
            exports: vec![exported],
            defines: Vec::new(),
            no_inlining: false,
            no_folding: false,
            pseudo_names: false,
            runtime_key: None,
        },
    );
    assert!(!without.emit_js().contains("OPTIMIZER_EXPORT_SENTINEL"));
    assert!(with.emit_js().contains("OPTIMIZER_EXPORT_SENTINEL"));
    assert!(!with.emit_js().contains("OPTIMIZER_PRIVATE_SENTINEL"));
    assert_eq!(
        without.stats().removed_definitions,
        with.stats().removed_definitions + 1
    );
    assert_eq!(result(&with.emit_js()), "42\n");
}

/// A temporary source root, removed on drop. Its path has the same length for
/// every root of one test process, since output quotes it in source metadata
/// that size comparisons (generated_optimization) measure.
pub(crate) struct Sources(pub(crate) TempDir);
impl Sources {
    pub(crate) fn new() -> Self {
        Self(TempDir::new("cljs-optimization"))
    }
    /// Write `source` at the relative path `name`, creating its directories.
    pub(crate) fn write(&self, name: &str, source: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
}
#[test]
fn macro_only_require_retains_namespace_initialization_effects() {
    let sources = Sources::new();
    sources.write(
        "tools.cljs",
        r#"(ns tools)
      (def unused (js/trace.push "tools-initializer"))
      (js/trace.push "tools-standalone")
      (defn helper [] "OPTIMIZER_NAMESPACE_SENTINEL")
      (defmacro answer [] (count (helper)))"#,
    );
    sources.write(
        "app.cljs",
        r#"(ns app (:require [tools :refer [answer]]))
      (js/trace.push "app") (answer)"#,
    );
    let js = compile_namespace("app", std::slice::from_ref(sources.0.path())).unwrap();
    assert!(!js.contains("OPTIMIZER_NAMESPACE_SENTINEL"));
    assert_eq!(
        execute(&format!(
            "globalThis.trace=[];{js};console.log(JSON.stringify(trace));"
        )),
        "[\"tools-initializer\",\"tools-standalone\",\"app\"]\n"
    );
}

#[test]
fn immutable_multi_arity_and_core_targets_specialize_in_rust() {
    for source in [
        "(defn f ([x] x) ([x y] (+ x y))) (f 21 21)",
        "(def f +) (f 21 21)",
    ] {
        let program = program(source);
        let on = prepare_application(&program, ApplicationOptions::default());
        let off = prepare_application(&program, ApplicationOptions::new(OptimizationLevel::None));
        assert_eq!(on.stats().specialized_calls, 1, "{source}");
        assert_eq!(off.stats().specialized_calls, 0, "{source}");
        assert_eq!(result(&on.emit_js()), "42\n");
        assert_eq!(result(&off.emit_js()), "42\n");
        assert_eq!(on.emit_js(), on.emit_js());
    }
}

#[test]
fn inert_macro_data_and_functions_containing_raw_js_do_not_become_runtime_roots() {
    let source = r#"
        (def data {:only "PURE_MAP_SENTINEL"})
        (def choices #{:a :b})
        (defn raw-helper [] (js* "41 + 1"))
        (defmacro value [] (get data :only) (contains? choices :a) (raw-helper))
        (value)"#;
    let program = program(source);
    let prepared = prepare_application(&program, Default::default());
    assert_eq!(prepared.stats().removed_definitions, 3);
    let js = prepared.emit_js();
    assert!(!js.contains("PURE_MAP_SENTINEL"));
    assert!(!js.contains("41 + 1"));
    assert_eq!(result(&js), "42\n");
}

#[test]
fn observed_definition_results_and_nonconstant_set_failures_are_preserved() {
    both("(def f 42)", "42\n");
    let source = r#"(def one 1) (def other 1)
        (def unused #{one other}) 42"#;
    let p = program(source);
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&p, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            execute(&format!(
                "try {{{js};}} catch (e) {{console.log(e.message.includes('Duplicate'));}}"
            )),
            "true\n"
        );
    }
}

#[test]
fn mutable_escaped_dynamic_and_raw_targets_disable_fixed_entry_specialization() {
    for source in [
        "(defn f ([x] x) ([x y] (+ x y))) (defn f ([x] x) ([x y] (+ x y))) (f 21 21)",
        "(defn f ([x] x) ([x y] (+ x y))) (def saved f) (f 21 21)",
        "(defn f ([x] x) ([x y] (+ x y))) (def v (var f)) (f 21 21)",
        "(def ^:dynamic f (fn ([x] x) ([x y] (+ x y)))) (f 21 21)",
        "(defn f ([x] x) ([x y] (+ x y))) (with-redefs [f (fn [x y] 0)] (f 1 2)) (f 21 21)",
        "(defn f ([x] x) ([x y] (+ x y))) (js* \"null\") (f 21 21)",
    ] {
        let p = program(source);
        let on = prepare_application(&p, Default::default());
        assert_eq!(on.stats().specialized_calls, 0, "{source}");
        assert_eq!(result(&on.emit_js()), "42\n", "{source}");
    }
}

/// Print the value of the expression `js`, or the message it throws, and then
/// the JSON of `globalThis.trace`, which starts empty.
fn traced(js: &str) -> String {
    execute(&format!(
        "globalThis.trace = [];\ntry {{ console.log({js}); }} catch (error) {{ console.log('threw', error.message); }}\nconsole.log(JSON.stringify(trace));"
    ))
}

/// Phase 2 step 6 of docs/advanced-optimization.md: at `Advanced`, unread
/// definitions whose initializers only call pure core operations on inert
/// arguments, bind locals, branch, add metadata or construct program types are
/// removed. `Prepare` keeps them, and its output is unchanged.
#[test]
fn advanced_removes_unused_definitions_with_pure_initializers() {
    let source = r#"
      (defrecord Point [x y])
      (deftype Box [v])
      (def label (str "PURE_STR" (+ 1 2)))
      (def pair (vector "PURE_VECTOR" (inc 1)))
      (def table (hash-map :a "PURE_HASH_MAP" :b (* 2 3)))
      (def small (array-map :a "PURE_ARRAY_MAP"))
      (def size (count ["PURE_COUNT" (- 5 1)]))
      (def nested {:a (str "PURE_NESTED") :b [(inc 1)]})
      (def bound (let [n (+ 1 2) s (str "PURE_LET" n)] (if (pos? n) s "no")))
      (def tagged (with-meta ["PURE_META"] {:tag (inc 1)}))
      (def origin (->Point "PURE_FACTORY" 0))
      (def boxed (Box. "PURE_NEW"))
      (def looked-up (get {:k "PURE_GET"} :k))
      (def named (do (str "PURE_DO") (keyword "PURE_KEYWORD")))
      (pr-str [(:x (->Point 1 2)) (.-v (Box. 3))])"#;
    let p = program(source);
    let sentinels = |js: &str| js.matches("\"PURE_").count();
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&p, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        let removed = if level.advanced() { 12 } else { 0 };
        assert_eq!(prepared.stats().removed_definitions, removed, "{level}");
        assert_eq!(
            sentinels(&js),
            if level.advanced() { 0 } else { 13 },
            "{level}"
        );
        assert_eq!(result(&js), "[1 3]\n", "{level}");
    }
    assert_eq!(
        emit_js(&p),
        prepare_application(&p, ApplicationOptions::default()).emit_js()
    );
}

/// The removal above never drops a throw, an effect, code that arguments
/// supply, or a call of an operation the program replaces: these keep their
/// sentinel at `Advanced` and print the same value and trace at every level.
#[test]
fn advanced_keeps_initializers_that_may_throw_run_code_or_see_replaced_operations() {
    for (source, expected) in [
        // `throws` rows stay although this call returns.
        (r#"(def unused (into {} [["KEPT_INTO" 1]])) 42"#, "42\n[]\n"),
        // A `hash-map` call without a value for its last key throws.
        (
            r#"(def unused (hash-map "KEPT_ODD" 1 :b)) 42"#,
            "threw No value supplied for key: :b\n[]\n",
        ),
        // `invoke` rows run their function arguments.
        (
            r#"(def unused (mapv (fn [x] (.push js/trace x) x) ["KEPT_MAPV"])) 42"#,
            "42\n[\"KEPT_MAPV\"]\n",
        ),
        // Outside its domain an operation may do anything.
        (r#"(def unused (inc "KEPT_DOMAIN")) 42"#, "42\n[]\n"),
        // `set!` replaces a core operation everywhere.
        (
            r#"(set! cljs.core/vector (fn [& xs] (.push js/trace "replaced") xs))
            (def unused (vector "KEPT_SET")) 42"#,
            "42\n[\"replaced\"]\n",
        ),
        // A core protocol extended to a runtime type reaches program code.
        (
            r#"(extend-type PersistentVector ICounted
                (-count [v] (.push js/trace "count") 99))
            (def unused (count ["KEPT_EXTENSION"])) 42"#,
            "42\n[\"count\"]\n",
        ),
        // A replaced type or positional factory is no longer a constructor.
        (
            r#"(deftype T [x]) (set! T (fn [x] (.push js/trace x)))
            (def unused (T. "KEPT_TYPE")) 42"#,
            "42\n[\"KEPT_TYPE\"]\n",
        ),
        (
            r#"(defrecord R [x]) (set! ->R (fn [x] (.push js/trace x)))
            (def unused (->R "KEPT_FACTORY")) 42"#,
            "42\n[\"KEPT_FACTORY\"]\n",
        ),
        // An alias of a function is inert (light-cljs-421), but not of one
        // with a host path name: its read is of a property, whose object may
        // have changed.
        (
            r#"(set! js/hostDefs (js-obj)) (def hostDefs.f (fn [] "KEPT_DOTTED"))
            (set! js/hostDefs nil) (def unused hostDefs.f) 42"#,
            "threw Cannot read properties of null (reading 'f')\n[]\n",
        ),
        // Forward-declared globals with unsafe definitions or read ordering
        // stay intact at every level (light-cljs-1175).
        (
            r#"(declare f) (defn f [x] ["KEPT_TWICE_1" x]) (defn f [x] ["KEPT_TWICE_2" x])
            (def m (memoize f)) 42"#,
            "42\n[]\n",
        ),
        (
            r#"(declare f) (defn f [x] ["KEPT_SET" x]) (def m (memoize f))
            (set! f (fn [x] [:reassigned x])) 42"#,
            "42\n[]\n",
        ),
        (
            r#"(declare f) (def m (memoize f)) (defn f [x] ["KEPT_LATE" x]) 42"#,
            "42\n[]\n",
        ),
    ] {
        let p = program(source);
        for level in OptimizationLevel::ALL {
            let prepared = prepare_application(&p, ApplicationOptions::new(level));
            let js = prepared.emit_js();
            assert!(js.contains("KEPT_"), "{level}: {source}");
            assert_eq!(traced(&js), expected, "{level}: {source}");
        }
    }
}

/// Forward-declared functions redefined in another namespace (via `set!` or
/// `with-redefs`), never defined, or read before their `defn` keep today's
/// behaviour across `none`, `prepare`, and `advanced` (light-cljs-1175).
#[test]
fn forward_declared_unsafe_cases_preserve_behaviour_across_namespaces_and_levels() {
    // Reading a forward-declared global before its `defn` runs captures
    // `undefined`, so calling the memoized wrapper or calling `f` directly at
    // load time throws `TypeError` at all levels.
    both(
        r#"(declare f)
           (def m (memoize f))
           (defn f [x] [:ok x])
           (pr-str (try (m 1) (catch js/TypeError _ :type-error)))"#,
        ":type-error\n",
    );
    both(
        r#"(declare f)
           (def x (try (f 1) (catch js/TypeError _ :type-error)))
           (defn f [y] [:ok y])
           (pr-str x)"#,
        ":type-error\n",
    );
    // Forward-declared `^:dynamic` var rebound with `binding` still sees the
    // new value at every level (`binding` marks the global assigned).
    both(
        r#"(declare ^:dynamic *x*)
           (def ^:dynamic *x* 1)
           (pr-str [(binding [*x* 2] *x*) *x*])"#,
        "[2 1]\n",
    );
    // Non-top-level uninitialized `def` carrying `:test` (`test: Some(_)`)
    // keeps the global unknown and removes nothing at `advanced`, while
    // top-level `(declare ^{:test ...} f)` (which attaches no executable test)
    // matches across all levels.
    {
        let p = program(
            r#"(let [] (def ^{:test (fn [] 1)} f))
               (defn f [x] ["KEPT_UNINIT_TEST" x])
               (def m (memoize f))
               (js/console.log 1)"#,
        );
        for level in OptimizationLevel::ALL {
            let prepared = prepare_application(&p, ApplicationOptions::new(level));
            assert_eq!(prepared.stats().removed_definitions, 0, "{level}");
            let js = prepared.emit_js();
            assert!(js.contains("KEPT_UNINIT_TEST"), "{level}");
            assert_eq!(execute(&format!("{js};")), "1\n", "{level}");
        }
        both(
            r#"(declare ^{:test (fn [] 1)} f)
               (defn f [x] ["DECL_TEST_PAYLOAD" x])
               (def m (memoize f))
               (pr-str (f 1))"#,
            "[\"DECL_TEST_PAYLOAD\" 1]\n",
        );
    }
    // A `declare` that is never defined keeps `memoize` and its global alive.
    {
        let p = program("(declare f) (def m (memoize f)) (js/console.log 1)");
        for level in OptimizationLevel::ALL {
            let prepared = prepare_application(&p, ApplicationOptions::new(level));
            assert_eq!(prepared.stats().removed_definitions, 0, "{level}");
            let js = prepared.emit_js();
            assert_eq!(execute(&format!("{js};")), "1\n", "{level}");
        }
    }
    // Redefined in another namespace via `set!` or `with-redefs`.
    for (label, b_source) in [
        (
            "set!",
            "(ns lib.b (:require [lib.a]))\n\
             (set! lib.a/f (fn [x] [:redefined x]))\n\
             (js/console.log 1)\n",
        ),
        (
            "with-redefs",
            "(ns lib.b (:require [lib.a]))\n\
             (with-redefs [lib.a/f (fn [x] [:redefined x])] (js/console.log 1))\n",
        ),
    ] {
        let sources = Sources::new();
        sources.write(
            "lib/a.cljs",
            "(ns lib.a)\n\
             (declare f)\n\
             (defn f [x] [\"KEPT_CROSS_NS\" x])\n\
             (def m (memoize f))\n",
        );
        sources.write("lib/b.cljs", b_source);
        let program = light_cljs::compiler::analyze_namespace_entry(
            "lib.b",
            std::slice::from_ref(sources.0.path()),
            &mut MacroHost::new(),
            light_cljs::analyzer::AnalysisOptions::default(),
            &mut Vec::new(),
        )
        .unwrap();
        for level in OptimizationLevel::ALL {
            let prepared = prepare_application(&program, ApplicationOptions::new(level));
            let js = prepared.emit_js();
            assert!(
                js.contains("KEPT_CROSS_NS"),
                "{label} at {level} should keep f and m"
            );
            assert_eq!(execute(&format!("{js};")), "1\n", "{label} at {level}");
        }
    }
    // `declare` before `deftype`/`defprotocol` keeps `extend-type` and
    // `satisfies?` sound when evaluated before the type/protocol definition.
    both(
        r#"(declare T)
           (def res (try (extend-type T IHash (-hash [_] 77)) (catch js/TypeError _ :type-error)))
           (deftype T [x])
           (pr-str res)"#,
        ":type-error\n",
    );
    both(
        r#"(declare P)
           (def before (try (satisfies? P 1) (catch js/TypeError _ :type-error)))
           (defprotocol P (pm [this]))
           (pr-str before)"#,
        ":type-error\n",
    );
    // A dotted host path is never an inert dispatch function for `defmulti`.
    let dotted = program(
        r#"(set! js/hostDefs (js-obj))
           (def hostDefs.k (fn [x] x))
           (set! js/hostDefs nil)
           (defmulti m hostDefs.k)
           42"#,
    );
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&dotted, ApplicationOptions::new(level)).emit_js();
        assert_eq!(
            traced(&js),
            "threw Cannot read properties of null (reading 'k')\n[]\n",
            "{level}"
        );
    }
}

/// At `Advanced`, a forward-declared global whose only initialized definition
/// is an earlier top-level `fn` literal is an inert target for `memoize` and
/// aliases, removing both the wrapper and the dead function (light-cljs-1175).
#[test]
fn advanced_removes_forward_declared_function_targets_for_memoize_and_aliases() {
    let source = r#"
        (declare f)
        (defn f [x] ["big-dead-payload" x])
        (def m (memoize f))
        (js/console.log 1)"#;
    let p = program(source);
    let baseline = prepare_application(
        &program("(js/console.log 1)"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&p, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        assert_eq!(execute(&format!("{js};")), "1\n", "{level}");
        if level.advanced() {
            assert!(!js.contains("big-dead-payload"), "{js}");
            assert_eq!(prepared.stats().removed_definitions, 3);
            let units: Vec<_> = prepared
                .retention()
                .units
                .iter()
                .map(|unit| {
                    light_cljs::runtime_manifest::RuntimeManifest::embedded()
                        .unit(unit.unit)
                        .name
                })
                .collect();
            assert!(!units.contains(&"memoize"), "memoize retained: {units:?}");
            assert_eq!(
                js.len(),
                baseline.len(),
                "advanced output should match baseline"
            );
        }
    }
    // Equivalent bare declaration shapes (`declare` + `defonce`, uninitialized
    // `(def f)`, and multi-name `(declare a f b)`) also drop `f`, `m`, and
    // `memoize` at `advanced` and match `baseline` output.
    for (label, variant) in [
        (
            "declare-defonce",
            "(declare f) (defonce f (fn [x] [\"P\" x])) (def m (memoize f)) (js/console.log 1)",
        ),
        (
            "uninit-def",
            "(def f) (defn f [x] [\"P\" x]) (def m (memoize f)) (js/console.log 1)",
        ),
        (
            "multi-declare",
            "(declare a f b) (defn f [x] [\"P\" x]) (def m (memoize f)) (js/console.log 1)",
        ),
    ] {
        let vp = program(variant);
        for level in OptimizationLevel::ALL {
            let prepared = prepare_application(&vp, ApplicationOptions::new(level));
            let js = prepared.emit_js();
            assert_eq!(execute(&format!("{js};")), "1\n", "{label} at {level}");
            if level.advanced() {
                assert!(!js.contains("\"P\""), "{label}: {js}");
                assert_eq!(
                    js.len(),
                    baseline.len(),
                    "{label}: advanced output should match baseline"
                );
            }
        }
    }
    // Live calls of the memoized forward-declared function still work at every level.
    both(
        r#"(declare f)
           (defn f [x] ["live-payload" x])
           (def m (memoize f))
           (pr-str [(m 1) (m 1)])"#,
        "[[\"live-payload\" 1] [\"live-payload\" 1]]\n",
    );
    // Cross-namespace unused memoize of a forward-declared function is also removed.
    let sources = Sources::new();
    sources.write(
        "lib/a.cljs",
        "(ns lib.a)\n\
         (declare f)\n\
         (defn f [x] [\"CROSS_NS_DEAD\" x])\n\
         (def m (memoize f))\n",
    );
    sources.write(
        "lib/b.cljs",
        "(ns lib.b (:require [lib.a]))\n\
         (js/console.log 1)\n",
    );
    let ns_program = light_cljs::compiler::analyze_namespace_entry(
        "lib.b",
        std::slice::from_ref(sources.0.path()),
        &mut MacroHost::new(),
        light_cljs::analyzer::AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&ns_program, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        assert_eq!(execute(&format!("{js};")), "1\n", "{level}");
        assert_eq!(js.contains("CROSS_NS_DEAD"), !level.advanced(), "{level}");
    }
}

/// Invalid regex literals, invalid constant `(re-pattern ...)` calls, dynamic
/// `(re-pattern s)` calls, and replaced/redefined/shadowed `re-pattern` calls
/// must keep their throwing and side-effecting behaviour at every optimization
/// level even when unread (light-cljs-1176).
#[test]
fn invalid_and_dynamic_regexes_preserve_throwing_and_effects_at_every_level() {
    // Unread invalid regex literals and constant `(re-pattern ...)` calls must
    // still throw `SyntaxError` (or `TypeError` for non-strings) at load time.
    for source in [
        r#"(def ^:private r #"(") 42"#,
        r#"(def ^:private r #"[a") 42"#,
        r#"(def ^:private r #"*") 42"#,
        r#"(def ^:private r #"+") 42"#,
        r#"(def ^:private r #"a*+") 42"#,
        r#"(def ^:private r #"^+") 42"#,
        r#"(def ^:private r #"(?<=a)+") 42"#,
        r#"(def ^:private r #"a{2,1}") 42"#,
        r#"(def ^:private r #"[z-a]") 42"#,
        r#"(def ^:private r #"[a--b]") 42"#,
        r#"(def ^:private r #"(?u)\a") 42"#,
        r#"(def ^:private r #"(?u)\-") 42"#,
        r#"(def ^:private r #"(?u)\1") 42"#,
        r#"(def ^:private r #"(?u)[\w-a]") 42"#,
        r#"(def ^:private r #"(?u)\u{110000}") 42"#,
        r#"(def ^:private r #"(?x)abc") 42"#,
        r#"(def ^:private r #"(?ii)abc") 42"#,
        r#"(def ^:private r #"(?<1a>x)") 42"#,
        r#"(def ^:private r #"(?<a>x)(?<a>y)") 42"#,
        r#"(def ^:private r #"(?u)\k<missing>") 42"#,
        r#"(def ^:private r #"(?a)x") 42"#,
        r#"(def ^:private r #"a)") 42"#,
        r#"(def ^:private r (re-pattern "(")) 42"#,
        r#"(def ^:private r (re-pattern "a{2,1}")) 42"#,
        r#"(def ^:private r (re-pattern "(?u)\\a")) 42"#,
        r#"(def ^:private r (re-pattern 123)) 42"#,
        r#"(def ^:private r (mapv re-pattern ["("])) 42"#,
        r#"(def ^:private r (with-meta #"abc" {:a 1})) 42"#,
        // Dynamic `(re-pattern s)` on a non-constant string.
        r#"(def s "(") (def ^:private r (re-pattern s)) 42"#,
        r#"(def ^:private r (let [s "["] (re-pattern s))) 42"#,
        r#"(def a (atom "(")) (def ^:private r (re-pattern @a)) 42"#,
        r#"(set! js/hostBadPat "[") (def ^:private r (re-pattern js/hostBadPat)) 42"#,
    ] {
        let p = program(source);
        let oracle = traced(
            &prepare_application(&p, ApplicationOptions::new(OptimizationLevel::None)).emit_js(),
        );
        assert!(
            oracle.starts_with("threw "),
            "expected oracle throw for `{source}`, got: {oracle}"
        );
        for level in OptimizationLevel::ALL {
            let js = prepare_application(&p, ApplicationOptions::new(level)).emit_js();
            assert_eq!(traced(&js), oracle, "{level}: {source}");
        }
    }
    // Truly dynamic (non-constant) `(re-pattern s)` stays untouched at every level.
    for (source, sentinel) in [
        (
            r#"(def a (atom "KEEP_DYNAMIC_ATOM")) (def ^:private r (re-pattern @a)) 42"#,
            "KEEP_DYNAMIC_ATOM",
        ),
        (
            r#"(def s (if (.-x js/globalThis) "KEEP_BRANCH" "OTHER")) (def ^:private r (re-pattern s)) 42"#,
            "KEEP_BRANCH",
        ),
    ] {
        let p = program(source);
        for level in OptimizationLevel::ALL {
            let js = prepare_application(&p, ApplicationOptions::new(level)).emit_js();
            assert!(js.contains(sentinel), "{level}: {js}");
            assert_eq!(traced(&js), "42\n[]\n", "{level}");
        }
    }
    // Replaced `cljs.core/re-pattern` (via `set!`, `with-redefs`, or a `js*`
    // hole) keeps both regex literals and `(re-pattern "...")` calls at every level.
    for (source, expected) in [
        (
            r#"(set! cljs.core/re-pattern (fn [s] (.push js/trace s) (js/RegExp. s)))
               (def ^:private r1 #"lit")
               (def ^:private r2 (re-pattern "call"))
               42"#,
            "42\n[\"lit\",\"call\"]\n",
        ),
        (
            r#"(with-redefs [cljs.core/re-pattern (fn [s] (.push js/trace s) (js/RegExp. s))]
                 (re-pattern "inside"))
               (def ^:private r #"after")
               42"#,
            "42\n[\"inside\"]\n",
        ),
        // Shadowed `re-pattern` in a `let` is not `cljs.core/re-pattern`.
        (
            r#"(def ^:private r (let [re-pattern (fn [s] (.push js/trace s) s)] (re-pattern "local")))
               42"#,
            "42\n[\"local\"]\n",
        ),
    ] {
        let p = program(source);
        for level in OptimizationLevel::ALL {
            let js = prepare_application(&p, ApplicationOptions::new(level)).emit_js();
            assert_eq!(traced(&js), expected, "{level}: {source}");
        }
    }
    // `re-pattern` appearing in a `js*` hole is treated as potentially replaced.
    let js_hole = program(
        r#"(js* "void ~{}" cljs.core/re-pattern)
           (def ^:private r #"KEPT_JS_HOLE")
           42"#,
    );
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&js_hole, ApplicationOptions::new(level)).emit_js();
        assert!(js.contains("KEPT_JS_HOLE"), "{level}: {js}");
        assert_eq!(traced(&js), "42\n[]\n", "{level}");
    }
    // Engine-version-dependent syntax outside the ES2021-safe subset (such as
    // lookbehind and the ES2022 `d` flag) stays a root at `Advanced` so older
    // engines that reject it still throw at load time.
    for (source, sentinel) in [
        (r#"(def ^:private r #"(?<=a)b") 42"#, "(?<=a)b"),
        (r#"(def ^:private r #"(?d)a") 42"#, "(?d)a"),
    ] {
        let p = program(source);
        for level in OptimizationLevel::ALL {
            let prepared = prepare_application(&p, ApplicationOptions::new(level));
            let js = prepared.emit_js();
            assert_eq!(prepared.stats().removed_definitions, 0, "{level}: {source}");
            assert!(js.contains(sentinel), "{level}: {js}");
            assert_eq!(traced(&js), "42\n[]\n", "{level}: {source}");
        }
    }
    // Redefined `re-pattern` in a namespace (`:refer-clojure :exclude [re-pattern]`)
    // is not `cljs.core/re-pattern`.
    let sources = Sources::new();
    sources.write(
        "app/redef.cljs",
        "(ns app.redef (:refer-clojure :exclude [re-pattern]))\n\
         (defn re-pattern [s] (.push js/trace s) s)\n\
         (def ^:private r (re-pattern \"redefined\"))\n\
         42\n",
    );
    let redef_program = light_cljs::compiler::analyze_namespace_entry(
        "app.redef",
        std::slice::from_ref(sources.0.path()),
        &mut MacroHost::new(),
        light_cljs::analyzer::AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&redef_program, ApplicationOptions::new(level)).emit_js();
        assert_eq!(traced(&js), "42\n[\"redefined\"]\n", "{level}");
    }
}

/// At `Advanced`, unread top-level definitions initialized with syntactically
/// valid regex literals or `(re-pattern "...")` on valid constant strings are
/// inert and removed along with `rePattern`, while live regexes (including
/// inline flags and mutable `lastIndex`) behave identically at every level
/// (light-cljs-1176).
#[test]
fn advanced_removes_unread_valid_regex_literals_and_re_pattern_calls() {
    let baseline = prepare_application(
        &program("(js/console.log 1)"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    // Exact pellet input: drops `r` and `rt$rePattern` at `Advanced`.
    let single = program(
        r#"(def ^:private r #"^[\s\xa0]*$")
           (js/console.log 1)"#,
    );
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&single, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        assert_eq!(execute(&format!("{js};")), "1\n", "{level}");
        if level.advanced() {
            assert_eq!(prepared.stats().removed_definitions, 1);
            let units: Vec<_> = prepared
                .retention()
                .units
                .iter()
                .map(|unit| {
                    light_cljs::runtime_manifest::RuntimeManifest::embedded()
                        .unit(unit.unit)
                        .name
                })
                .collect();
            assert!(
                !units.contains(&"rePattern"),
                "rePattern retained: {units:?}"
            );
            assert_eq!(
                js.len(),
                baseline.len(),
                "advanced output should match baseline"
            );
        } else {
            assert_eq!(prepared.stats().removed_definitions, 0, "{level}");
        }
    }
    // Diverse valid regex literals and constant `(re-pattern ...)` calls are all dropped.
    let many = program(
        r#"(def ^:private r1 #"^[\s\xa0]*$")
           (def ^:private r2 #"^([vV]|#|('.)|([+-]?\d+)|(?=,))")
           (def ^:private r3 #"(?i)foo")
           (def ^:private r4 #"(?m)^bar$")
           (def ^:private r5 #"(?gimsy)baz")
           (def ^:private r6 '#"quoted\s+text")
           (def ^:private r7 [#"a+?" {:k (re-pattern "^[a-z-]+$")}])
           (def ^:private r8 (re-pattern "(?i)hello"))
           (js/console.log 1)"#,
    );
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&many, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        assert_eq!(execute(&format!("{js};")), "1\n", "{level}");
        if level.advanced() {
            assert_eq!(prepared.stats().removed_definitions, 8);
            assert_eq!(
                js.len(),
                baseline.len(),
                "advanced output should match baseline"
            );
        }
    }
    // Live regexes (including inline flags and stateful `lastIndex`) keep exact behaviour.
    both(
        r#"(def ws #"^[\s\xa0]*$")
           (def ci #"(?i)foo")
           (def ml #"(?m)^bbb")
           (def rp (re-pattern "(?i)bar"))
           (def g1 #"(?g)a")
           (def g2 #"(?g)a")
           (re-find g1 "aba")
           (pr-str [(some? (re-matches ws " \u00a0\t"))
                    (re-find ci "FOO")
                    (re-find ml "aaa\nbbb")
                    (re-find rp "BAR")
                    (.-flags ci)
                    (.-lastIndex g1)
                    (.-lastIndex g2)])"#,
        "[true \"FOO\" \"bbb\" \"BAR\" \"i\" 1 0]\n",
    );
    // Cross-namespace unread valid regex literal is dropped at `Advanced`.
    let sources = Sources::new();
    sources.write(
        "lib/re.cljs",
        "(ns lib.re)\n\
         (def ^:private dead-re #\"^DEAD_REGEX_SENTINEL[\\s\\xa0]*$\")\n\
         (def ^:private dead-rp (re-pattern \"^DEAD_RP_SENTINEL$\"))\n",
    );
    sources.write(
        "lib/main.cljs",
        "(ns lib.main (:require [lib.re]))\n\
         (js/console.log 1)\n",
    );
    let ns_program = light_cljs::compiler::analyze_namespace_entry(
        "lib.main",
        std::slice::from_ref(sources.0.path()),
        &mut MacroHost::new(),
        light_cljs::analyzer::AnalysisOptions::default(),
        &mut Vec::new(),
    )
    .unwrap();
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&ns_program, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        assert_eq!(execute(&format!("{js};")), "1\n", "{level}");
        assert_eq!(
            js.contains("DEAD_REGEX_SENTINEL"),
            !level.advanced(),
            "{level}"
        );
        assert_eq!(
            js.contains("DEAD_RP_SENTINEL"),
            !level.advanced(),
            "{level}"
        );
    }
}

/// Raw text that terse output's lexer may read otherwise than an engine (a
/// regular expression after a block, a name before a no-break space, an
/// HTML-like comment) keeps the hygienic layout at `Advanced`
/// (light-cljs-294), so it runs as at every other level; raw text the lexer
/// reads exactly, with its comments, is terse and runs the same.
#[test]
fn raw_js_the_terse_lexer_may_misread_runs_the_same_at_every_level() {
    for (source, expected, terse) in [
        (
            r#"(let [x 1]
                 (js* "(() => { let r; if (true) {} / x /.test('x') ? r = 'bad' : r = 'ok'; return r + ~{}; })()" x))"#,
            "ok1\n",
            false,
        ),
        (
            "(let [x 41] (pr-str [(js* \"typeof a\u{a0}\") (js* \"typeof b\u{a0}\") (inc x)]))",
            "[\"undefined\" \"undefined\" 42]\n",
            false,
        ),
        (
            r#"(let [x (js/Math.abs 1)] (+ x x (js* "2 <!-- 3\n")))"#,
            "4\n",
            false,
        ),
        (
            r#"(let [x 4] (js* "(() => { // a line comment
                 return ( // and another
                   /*#__PURE__*/ ~{} / 2); })()" x))"#,
            "2\n",
            true,
        ),
    ] {
        both(source, expected);
        let js = prepare_application(
            &program(source),
            ApplicationOptions::new(OptimizationLevel::Advanced),
        )
        .emit_js();
        assert_eq!(!js.contains("__light0_"), terse, "{source}\n{js}");
    }
}

/// Phase 2 step 7 of docs/advanced-optimization.md: at `Advanced`, retained raw
/// JavaScript no longer roots every top-level form or disables specialization
/// (see [`raw_js_names_resolve_only_to_holes_and_host_globals`]). Its holes are
/// ordinary children, so a definition a hole reads is kept, and a global in a
/// hole, which raw text could assign, is never specialized.
#[test]
fn advanced_treats_raw_javascript_as_an_opaque_leaf() {
    // `f` throws for other arguments, which keeps it from being inlined
    // (light-cljs-214), so its call is specialized.
    let p = program(
        r#"(def unused "RAW_UNUSED_SENTINEL")
        (js* "void 0")
        (defn f ([x] x) ([x y] (if (number? x) (+ x y) (throw (js/Error. "number")))))
        (f 21 21)"#,
    );
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&p, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        let advanced = usize::from(level.advanced());
        assert_eq!(prepared.stats().removed_definitions, advanced, "{level}");
        assert_eq!(prepared.stats().specialized_calls, advanced, "{level}");
        assert_eq!(js.contains("RAW_UNUSED_SENTINEL"), !level.advanced());
        assert_eq!(result(&js), "42\n", "{level}");
    }
    let p = program(
        r#"(def kept "RAW_HOLE_SENTINEL")
        (js* "trace.push(~{})" kept)
        (defn f ([x] x) ([x y] (+ x y)))
        (js* "~{} = function () { return 0; }" f)
        (f 21 21)"#,
    );
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&p, ApplicationOptions::new(level));
        assert_eq!(prepared.stats().removed_definitions, 0, "{level}");
        assert_eq!(prepared.stats().specialized_calls, 0, "{level}");
        assert_eq!(
            traced(&prepared.emit_js()),
            "0\n[\"RAW_HOLE_SENTINEL\"]\n",
            "{level}"
        );
    }
}

/// Raw `js*` text in `context`: report to the harness of
/// [`raw_js_names_resolve_only_to_holes_and_host_globals`], with a direct eval
/// that resolves names in the raw text's own scope. The raw text also writes
/// `names`, comma-separated identifiers, in a function it never calls.
fn probe(context: &str, names: &str) -> String {
    format!("(js* \"__probe('{context}', (__probeCode) => eval(__probeCode), () => [{names}])\")")
}

/// Advanced mode treats `js*` as an opaque leaf rather than an escape to every
/// definition, because the compiler renames every identifier it emits away
/// from raw text (docs/advanced-optimization.md, Phase 2 step 7). This checks
/// that claim from inside raw text: in every scope where the emitter binds
/// names (functions, arities, the method entries of local functions with
/// hoisted siblings, loops, closures, `try`, `case`, `binding`,
/// `with-out-str`, type and `reify` methods, `letfn`, `this-as`,
/// initializers, the operand locals of devirtualized protocol calls and the
/// top level), each identifier token of the whole output, with the hygiene
/// prefix removed, must resolve exactly as it does at global scope. A new
/// emitter construct that binds names should get a probe here.
///
/// Terse `Advanced` output names the compiler's bindings with short names that
/// avoid each identifier raw text writes (light-cljs-294), not with the
/// prefix, so an identifier that only an eval builds may name one; that is
/// unsupported (docs/advanced-optimization.md, "Advanced-mode contract").
/// There the probes write each identifier of the program compiled without
/// them, and those are the names tried.
#[test]
fn raw_js_names_resolve_only_to_holes_and_host_globals() {
    let contexts = [
        "deftype-method",
        "record-method",
        "fn",
        "multi-arity-1",
        "multi-arity-2",
        "variadic",
        "local-multi-arity",
        "loop",
        "loop-closure",
        "catch",
        "finally",
        "keyword-case",
        "number-case",
        "string-case",
        "binding",
        "with-redefs",
        "with-out-str",
        "reify",
        "letfn",
        "this-as",
        "let",
        "initializer",
        "operands",
        "top-level",
    ];
    let source = |names: &str| {
        let p = |context: &str| {
            assert!(contexts.contains(&context), "{context}");
            probe(context, names)
        };
        format!(
            r#"
        (deftype T [x] Object (toString [this] {} "t"))
        (defprotocol P (method [this a]))
        (defrecord R [x] P (method [this a] {} (+ x a)))
        (def ^:dynamic *d* 1)
        (defn fixed [a b] {} (+ a b))
        (defn multi ([a] {} a) ([a b] {} (+ a b)))
        (defn variadic [a & more] {} (apply + a more))
        (defn local-arities [n]
          (let [pure (fn ([a] (* a 2)) ([a b] (* a b)))
                scoped (fn ([a] {} (+ a n)) ([a b] (+ (pure a b) n)))]
            [(scoped 1) (scoped 1 2) (pure 3)]))
        (defn looping [n]
          (loop [i 0 fs []]
            (if (< i n)
              (recur (inc i) (conj fs (fn [] {} i)))
              (do {} (mapv #(%) fs)))))
        (defn caught [] (try (throw (js/Error. "x")) (catch :default e {} (.-message e)) (finally {})))
        (defn cases [k n s]
          [(case k :a (do {} 1)) (case n 1 (do {} 2)) (case s "s" (do {} 3) 4)])
        (defn bound [] (binding [*d* 2] {} *d*))
        (defn redefined [] (with-redefs [fixed (fn [a b] 0) inc dec] {} (+ (fixed 1 2) (inc 1))))
        (defn printed [] (with-out-str {} (print "x")))
        (defn reified [y] (str (reify Object (toString [_] {} (str y)))))
        (defn letfns [] (letfn [(a [] {} 1) (b [] (a))] (b)))
        (defn this-as-fn [] (this-as t {} 1))
        (defn let-fn [] (let [x 1 y (inc x)] {} (+ x y)))
        (def initialized (let [v (js/Math.max 1 2)] {} v))
        (defn operands [n] (let [a (method (->R n) (inc n))] {} a))
        (defn table [] [{}])
        (defn constants [] [(count (table)) (:a {{:a [1 2]}}) '(x y)])
        {}
        (pr-str [(constants) (str (T. 1)) (method (->R 1) 2) (fixed 1 2) (multi 1) (multi 1 2)
                 (variadic 1 2 3) (local-arities 1) (looping 2) (caught) (cases :a 1 "s") (bound)
                 (redefined) (printed) (reified 3) (letfns) (this-as-fn) (let-fn)
                 initialized (operands 1)])"#,
            p("deftype-method"),
            p("record-method"),
            p("fn"),
            p("multi-arity-1"),
            p("multi-arity-2"),
            p("variadic"),
            p("local-multi-arity"),
            p("loop-closure"),
            p("loop"),
            p("catch"),
            p("finally"),
            p("keyword-case"),
            p("number-case"),
            p("string-case"),
            p("binding"),
            p("with-redefs"),
            p("with-out-str"),
            p("reify"),
            p("letfn"),
            p("this-as"),
            p("let"),
            p("initializer"),
            p("operands"),
            // A constant large enough to be a lazy cell (`c<n>`), which
            // `(constants)` fills before the other probes run.
            (0..1024)
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join(" "),
            p("top-level"),
        )
    };
    let ran = {
        let mut contexts = contexts.to_vec();
        contexts.sort_unstable();
        format!("[\"{}\"]", contexts.join("\",\""))
    };
    // The identifier tokens of the program's text. `arguments` and `this` are
    // the raw text's own function context, and `__probeCode` is the probe's
    // parameter. The harness's names are global.
    let identifiers = r#"[...new Set(program.toString().match(/[A-Za-z_$][\w$]*/g)
  .map(name => name.replace(/^__light\d+_/, "")))]
  .filter(name => !["arguments", "this", "__probeCode"].includes(name))"#;
    for level in OptimizationLevel::ALL {
        let emit = |source: &str| {
            prepare_application(&program(source), ApplicationOptions::new(level)).emit_js()
        };
        let js = emit(&source(""));
        // The names to try: the identifiers of this output, or at `Advanced`
        // those of the output without names in the probes, which the probes
        // then write (those a reference can spell).
        let (js, names) = if level.advanced() {
            let listed = execute(&format!(
                r#"const program = () => (
{js}
);
const reference = (name) => {{ try {{ Function(`"use strict"; return () => [${{name}}];`); return true; }} catch {{ return false; }} }};
console.log({identifiers}.filter(reference).join(", "));"#
            ));
            let listed = listed.trim();
            assert!(listed.split(", ").count() > 100, "{listed}");
            let names = format!("{:?}", listed.split(", ").collect::<Vec<_>>());
            let js = emit(&source(listed));
            assert!(!js.contains("__light0_"), "terse names at {level}");
            (js, names)
        } else {
            (js, identifiers.to_owned())
        };
        let harness = format!(
            r#"const program = () => (
{js}
);
const names = {names};
const kind = (resolve) => {{ try {{ return resolve(); }} catch (error) {{ return error.name; }} }};
const ran = new Set(), leaks = [];
globalThis.__probe = (context, evalHere) => {{
  ran.add(context);
  for (const name of names) {{
    const local = kind(() => evalHere("typeof " + name));
    if (local !== kind(() => (0, eval)("typeof " + name))) leaks.push(context + ": " + name + " is " + local);
  }}
}};
const value = program();
console.log(JSON.stringify(leaks));
console.log(JSON.stringify([...ran].sort()));
console.log(value);"#
        );
        let output = execute(&harness);
        let lines: Vec<_> = output.lines().collect();
        assert_eq!(
            lines[0], "[]",
            "raw text resolves compiler names at {level}"
        );
        assert_eq!(lines[1], ran, "probes that ran at {level}");
        assert_eq!(
            lines[2],
            r#"[[1024 [1 2] (x y)] "t" 3 3 1 3 6 [2 3 6] [0 1] "x" [1 2 3] 2 0 "x" "3" 1 1 3 2 3]"#,
            "{level}"
        );
    }
}

/// light-cljs-420: at `Advanced` a value-position `let`, `case`, `loop`,
/// `try` or `binding` is a comma expression, a conditional chain, or
/// statements ahead of the statement that evaluates it first, not a function
/// called where it is written. Each program prints the oracle's value at
/// every level: closures made in a loop capture each iteration's locals,
/// effects keep their order, and the program writes the given number of
/// wrappers, which it needs where an effect precedes the expression.
#[test]
fn value_position_statements_keep_values_and_order_without_wrappers() {
    for (source, expected, wrappers) in [
        // A value-position `let` whose function captures its local, once per
        // iteration of the loop around it.
        (
            r#"(defn captured [n]
                 (loop [i 0 acc []]
                   (if (< i n)
                     (recur (inc i) (conj acc (let [j (* i 10)] (fn [] (+ j i)))))
                     acc)))
               (pr-str (mapv (fn [g] (g)) (captured 3)))"#,
            r#""[0 11 22]""#,
            0,
        ),
        // `case` in value position, on numbers, strings and keywords.
        (
            r#"(defn kind [x] (+ 1 (case x 1 10 "s" 20 30)))
               (defn word [x] (str "w" (case x :a "A" :b/c "C" "D")))
               (pr-str [(kind 1) (kind "s") (kind nil) (word :a) (word :b/c) (word :z)])"#,
            r#""[11 21 31 \"wA\" \"wC\" \"wD\"]""#,
            0,
        ),
        // A loop that an `if`'s test calls, and `try` and `binding` as the
        // first operands of their statements.
        (
            r#"(def ^:dynamic *depth* 1)
               (defn all-pos [xs]
                 (if (boolean (loop [s xs] (if (seq s) (if (neg? (first s)) false (recur (rest s))) true)))
                   :ok :bad))
               (defn safe [x]
                 (str "r" (try (if (pos? x) x (throw (ex-info "neg" {}))) (catch :default _ -1))))
               (defn deeper [] (+ 1 (binding [*depth* 5] *depth*)))
               (pr-str [(all-pos [1 2]) (all-pos [1 -2]) (safe 3) (safe -3) (deeper) *depth*])"#,
            r#""[:ok :bad \"r3\" \"r-1\" 6 1]""#,
            0,
        ),
        // An effect before the loop stays before it: the `let` around the
        // loop keeps its wrapper, a comma expression's.
        (
            r#"(def trace (atom []))
               (defn t [x] (swap! trace conj x) x)
               (defn ordered []
                 (+ (t 1) (let [y (t 2)] (loop [i 0] (if (< i 2) (recur (inc i)) (t (+ y i)))))))
               (pr-str [(ordered) @trace])"#,
            r#""[5 [1 2 4]]""#,
            1,
        ),
    ] {
        assert_eq!(
            json_at_every_level(source),
            format!("{expected}\n"),
            "{source}"
        );
        let program = program(source);
        let js = prepare_application(&program, readable(OptimizationLevel::Advanced)).emit_js();
        // The program after the runtime's factory, in the function that
        // returns its value.
        let start = js.find("\n})();\n").unwrap_or_else(|| panic!("{js}"));
        let body = &js[start + "\n})();\n".len()..];
        assert!(
            body.matches("(function () {").count() == wrappers
                && body.matches("})()").count() == wrappers + 1,
            "{source}\n{body}"
        );
    }
}

/// light-cljs-420: a lifted expression keeps what its wrapper gave it and
/// what the statement read before it: a `this-as` in it sees the wrapper's
/// receiver, a global that a `def` in a function assigns is read before the
/// expression, and so is a parameter that the escaped `arguments` object
/// aliases.
#[test]
fn lifted_heads_keep_receivers_and_reads_their_evaluation_could_change() {
    for (source, expected) in [
        (
            "(deftype T [] Object (check [this] (let [x (loop [] (this-as t (identical? t this)))] x)))
             (.check (T.))",
            "false",
        ),
        (
            "(declare x)
             (defn f [n] (vector x (loop [] (def x n) 0)))
             (pr-str [(f 1) (f 2)])",
            r#""[[nil 0] [1 0]]""#,
        ),
        (
            "(defn f [x] (let [a (js-arguments) change (fn [] (aset a 0 2))] (+ x (loop [] (change) 0))))
             (f 1)",
            "1",
        ),
    ] {
        assert_eq!(json_at_every_level(source), format!("{expected}\n"), "{source}");
    }
}

/// light-cljs-424: at `Advanced` a loop's label numbers it among the
/// labeled statements around it in its function, as a lifted block's does,
/// so every function's outermost loop is `recur_0`; a function inside a loop
/// numbers its own from 0 again. Each `recur` still continues its own loop.
#[test]
fn loop_labels_number_the_labeled_statements_around_them_per_function() {
    let source = "(defn total [n] (loop [i 0 acc 0] (if (< i n) (recur (inc i) (+ acc i)) acc)))
         (defn grid [n]
           (loop [i 0 acc []]
             (if (< i n)
               (recur (inc i)
                      (conj acc (loop [j 0 row []] (if (< j i) (recur (inc j) (conj row j)) row))))
               acc)))
         (defn makers [n]
           (loop [i 0 acc []]
             (if (< i n)
               (recur (inc i) (conj acc (fn [] (loop [k i s 0] (if (pos? k) (recur (dec k) (+ s k)) s)))))
               acc)))
         (pr-str [(total 4) (grid 3) (mapv (fn [f] (f)) (makers 4))])";
    assert_eq!(
        json_at_every_level(source),
        "\"[6 [[] [0] [0 1]] [0 1 3 6]]\"\n"
    );
    let js = prepare_application(&program(source), readable(OptimizationLevel::Advanced)).emit_js();
    let start = js.find("\n})();\n").unwrap_or_else(|| panic!("{js}"));
    let body = &js[start..];
    let labels = body
        .match_indices(": while (true) {")
        .map(|(at, _)| {
            let name = &body[..at];
            &name[name.rfind(char::is_whitespace).unwrap() + 1..]
        })
        .collect::<Vec<_>>();
    assert_eq!(
        labels,
        ["recur_0", "recur_0", "recur_1", "recur_0", "recur_0"],
        "{body}"
    );
}

/// Run the ES module `esm` in Node and return what its default export's
/// value prints with `console.log`.
fn module_result(esm: &str) -> String {
    // These are standalone expressions. The test host explicitly publishes the result.
    let esm = format!("export default {esm}");
    execute(&format!(
        "import(\"data:text/javascript,\" + encodeURIComponent({esm:?})).then((m) => console.log(m.default));"
    ))
}

/// light-cljs-1051: at `Advanced` a single file declares each global where a
/// statement of the program's function defines it, `var g3 = ...;`, rather
/// than in a `let` list up front. A global read before its definition runs
/// still reads `undefined`, and a `defonce` keeps its first value. The
/// runtime stays a factory, whose `"use strict"` covers it alone: the
/// program outside a module stays sloppy code.
#[test]
fn advanced_declares_globals_where_they_are_defined() {
    let source = r#"
        (declare later)
        (defn early [] (if (undefined? later) :unset later))
        (def before (early))
        (defonce once (atom 1))
        (defonce once (atom 2))
        (defprotocol P (p [this]))
        (deftype T [x] P (p [_] x))
        (defrecord R [y])
        (defn multi ([] 0) ([a] a) ([a b] (+ a b)))
        (let [k 10] (def in-let (+ k 1)))
        (def later 5)
        (pr-str [before @once (p (->T 3)) (:y (map->R {:y 4})) (multi) (multi 1) (multi 1 2)
                 in-let (early)])"#;
    let expected = "[:unset 1 3 4 0 1 3 11 5]\n";
    both(source, expected);
    let prepared = prepare_application(
        &program(source),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    // An ES module writes the slice around the program's function instead
    // (light-cljs-1062).
    let js = prepared.emit_js();
    assert!(js.contains("=(()=>{\"use strict\";"), "{js}");
    for js in [js, prepared.emit_esm()] {
        assert!(js.contains(";var ") || js.contains("}var "), "{js}");
    }
    assert_eq!(module_result(&prepared.emit_esm()), expected);
    // Every top-level definition declares its global.
    let readable =
        prepare_application(&program(source), readable(OptimizationLevel::Advanced)).emit_js();
    assert!(!readable.contains("\n  let g"), "{readable}");
    for declared in ["var g", "  const [rt$"] {
        assert!(readable.contains(declared), "{declared}: {readable}");
    }
    // A sloppy program stays sloppy outside a module: raw text's `this`,
    // and `js-arguments`, which aliases the parameters.
    let source = r#"(defn sloppy [] (js* "(function () { return this === undefined; })()"))
                    (defn aliased [x] (aset (js-arguments) 0 9) x)
                    (def kept (atom 0))
                    (pr-str [(sloppy) (aliased 2) @kept])"#;
    both(source, "[false 9 0]\n");
}

/// light-cljs-1062: a terse ES module writes the runtime slice's units in a
/// function around the program's own, `(()=>{<units>return(()=>{...})()})()`,
/// where a root is named as the program names it, rather than a factory
/// whose returned array the program destructures. A root that keeps its
/// spelling, `Atom`, is read by a short alias. The units' names capture no
/// host global that raw text reads, and raw text that could read one the
/// units declare under its spelling (`typeof Atom`, a direct `eval`) keeps
/// the factory, whose bindings it cannot see.
#[test]
fn advanced_modules_write_the_slice_around_the_program() {
    let source = r#"
        (def a (atom {:n 1}))
        (swap! a update :n inc)
        (defrecord R [x])
        (pr-str [@a (map inc [1 2 3]) (->R (keyword "k")) (into #{} (range 3))
                 (.toUpperCase "probe")])"#;
    let expected = "[{:n 2} (2 3 4) #cljs.user.R{:x :k} #{0 1 2} \"PROBE\"]\n";
    both(source, expected);
    let advanced = ApplicationOptions::new(OptimizationLevel::Advanced);
    let prepared = prepare_application(&program(source), advanced.clone());
    let esm = prepared.emit_esm();
    assert!(
        esm.starts_with("(()=>{") && esm.contains("return(()=>{"),
        "{esm}"
    );
    assert!(
        !esm.contains("use strict") && !esm.contains("]=(()=>{"),
        "{esm}"
    );
    // The program reads `Atom` through a short alias, which continues the
    // `const` statement after it.
    let program_text = &esm[esm.find("return(()=>{").unwrap()..];
    assert!(program_text.contains("=Atom,"), "{program_text}");
    assert_eq!(program_text.matches("Atom").count(), 1, "{program_text}");
    assert_eq!(module_result(&esm), expected);
    // Its source map places the program's text where the source has it.
    let (mapped, mapping) = prepared.emit_esm_mapped();
    assert_eq!(mapped, esm);
    let at = esm.find("\"probe\"").expect("the literal");
    let line = esm[..at].matches('\n').count() as u32;
    let column = (at - esm[..at].rfind('\n').map_or(0, |newline| newline + 1)) as u32;
    let (_, byte) = mapping.original(line, column).expect("a program position");
    assert!(
        source[byte..].starts_with("\"probe\""),
        "{}",
        &source[byte..]
    );
    // Output that is no module, and readable output, keep the factory.
    assert!(prepared.emit_js().contains("=(()=>{\"use strict\";"));
    let readable = prepare_application(&program(source), readable(OptimizationLevel::Advanced));
    assert!(readable.emit_esm().contains("  const [rt$"));

    // Every one-letter name, which the units' bindings would otherwise take
    // first, read as a host global by raw text.
    let letters = ('a'..='z')
        .chain('A'..='Z')
        .chain(['$'])
        .collect::<Vec<_>>();
    let reads = letters
        .iter()
        .map(|letter| format!("typeof {letter}"))
        .collect::<Vec<_>>()
        .join(",");
    let source = format!(
        r#"(let [v (atom (vec (range 3)))]
             (swap! v conj (count (str (keyword "x"))))
             (str (js/JSON.stringify (js* "[{reads}]")) @v))"#
    );
    let esm = prepare_application(&program(&source), advanced.clone()).emit_esm();
    assert!(esm.contains("return(()=>{"), "{esm}");
    let undefined = vec!["\"undefined\""; letters.len()].join(",");
    assert_eq!(module_result(&esm), format!("[{undefined}][0 1 2 2]\n"));

    // Comments of raw text right after where the list was stay.
    let source =
        r#"(js* "/*#__PURE__*/ String(1)") (js* "// a line\n0") (pr-str (deref (atom 0)))"#;
    let esm = prepare_application(&program(source), advanced.clone()).emit_esm();
    assert!(esm.contains("return(()=>{"), "{esm}");
    for comment in ["/*#__PURE__*/", "// a line"] {
        assert!(esm.contains(comment), "{comment}: {esm}");
    }
    assert_eq!(module_result(&esm), "0\n");

    // Raw text that could read `Atom`, as written, with an escape or through
    // a direct `eval`, keeps the factory.
    for raw in [
        "typeof Atom",
        r"typeof \\u0041tom",
        r#"eval(\"typeof At\" + \"om\")"#,
    ] {
        let source = format!(r#"(let [a (atom 0)] (swap! a inc) (str @a (js* "{raw}")))"#);
        let esm = prepare_application(&program(&source), advanced.clone()).emit_esm();
        // An escape keeps the hygienic layout, `] = (()=>{`.
        assert!(esm.contains("(()=>{\"use strict\";"), "{raw}: {esm}");
        assert_eq!(module_result(&esm), "1undefined\n", "{raw}");
    }
}

/// At `Advanced`, unread top-level `def`/`defonce` bindings whose initializers
/// read immutable `Math`/`Number` constants, allocate and locally mutate fresh
/// typed arrays, read earlier scalar defs, or call pure local helpers (even
/// with provably passing `assert`s) are dropped, while live reads and every
/// impure or throwing initializer keep exact behaviour across `none`,
/// `prepare`, and `advanced` (light-cljs-1200).
#[test]
fn advanced_drops_pure_top_level_initializers_and_keeps_used_or_effectful_ones() {
    let baseline = prepare_application(
        &program("(js/console.log 1)"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    let pure_unused = program(
        "(def E Math/E)
         (def PI Number/MAX_VALUE)
         (defn probe []
           (let [a (js/ArrayBuffer. 4)
                 i (js/Uint32Array. a)
                 b (js/Uint8Array. a)]
             (aset i 0 0x33221100)
             (zero? (aget b 0))))
         (defonce little-endian? (probe))
         (def hi (if little-endian? 1 0))
         (def lo (- 1 hi))
         (def buf-pair
           (let [a (js/ArrayBuffer. 16)
                 d (js/Float64Array. a)
                 b (js/Uint8Array. a)]
             (aset d 0 0.0)
             (aset d 1 0.0)
             (aset b (if little-endian? 15 8) -0x80)
             d))
         (defn pack [h l]
           (let [a (js/ArrayBuffer. 8)
                 f (js/Float64Array. a)
                 i (js/Uint32Array. a)]
             (aset i lo l)
             (aset i hi h)
             (aget f 0)))
         (defn checked [n]
           (assert (and (>= n -1022) (<= n 1023)))
           (pack (bit-and (bit-shift-left (+ n 1023) 20) 0x7FF00000) 0))
         (def up (checked 512))
         (def down (checked -512))
         (js/console.log 1)",
    );
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&pure_unused, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        assert_eq!(execute(&format!("{js};")), "1\n", "{level}");
        if level.advanced() {
            assert_eq!(prepared.stats().removed_definitions, 11);
            assert_eq!(
                js.len(),
                baseline.len(),
                "advanced output should match baseline: {js}"
            );
        }
    }

    // Used pure defs stay intact and compute identical values across levels.
    both(
        "(def E Math/E)
         (def max-n Number/MAX_SAFE_INTEGER)
         (defn probe []
           (let [a (js/ArrayBuffer. 4)
                 i (js/Uint32Array. a)
                 b (js/Uint8Array. a)]
             (aset i 0 0x33221100)
             (zero? (aget b 0))))
         (defonce little-endian? (probe))
         (def hi (if little-endian? 1 0))
         (def lo (- 1 hi))
         (defn pack [h l]
           (let [a (js/ArrayBuffer. 8)
                 f (js/Float64Array. a)
                 i (js/Uint32Array. a)]
             (aset i lo l)
             (aset i hi h)
             (aget f 0)))
         (defn checked [n]
           (assert (and (>= n -1022) (<= n 1023)))
           (pack (bit-and (bit-shift-left (+ n 1023) 20) 0x7FF00000) 0))
         (def two-cubed (checked 3))
         (pr-str [(> E 2.7) (= max-n 9007199254740991) (= (+ hi lo) 1) two-cubed])",
        "[true true true 8]\n",
    );

    // Every kind of throwing or side-effecting initializer is kept and behaves
    // identically in Node across all optimization levels.
    let run_catching = |js: &str| {
        execute(&format!(
            "try {{ {js}; console.log(\"ok\"); }} catch (e) {{ console.log(e.name + \":\" + String(e.message).slice(0, 20)); }}"
        ))
    };
    for source in [
        // Failing assert inside pure-looking helper.
        "(defn checked [n] (assert (and (>= n -10) (<= n 10))) n) (def bad (checked 20)) 1",
        // Negative ArrayBuffer length throws RangeError.
        "(def bad (js/ArrayBuffer. -1)) 1",
        // Misaligned TypedArray view throws RangeError.
        "(def bad (let [a (js/ArrayBuffer. 3)] (js/Uint32Array. a))) 1",
        // Out-of-range TypedArray offset+length throws RangeError.
        "(def bad (let [a (js/ArrayBuffer. 8)] (js/Uint32Array. a 4 2))) 1",
        // Non-numeric aset value invoking throwing valueOf or Symbol coercion.
        "(def bad (let [t (js/Uint32Array. 2)] (aset t 0 #js {:valueOf (fn [] (throw (js/Error. \"boom\")))}) t)) 1",
        "(def bad (let [t (js/Uint32Array. 2)] (aset t 0 (js/Symbol. \"x\")) t)) 1",
        // Non-numeric aset key invoking throwing toString.
        "(def bad (let [t (js/Uint32Array. 2)] (aset t #js {:toString (fn [] (throw (js/Error. \"kboom\")))} 1) t)) 1",
        // Recursive helper overflows the stack.
        "(defn inf [x] (inf x)) (def bad (inf 1)) 1",
    ] {
        let p = program(source);
        let outputs = OptimizationLevel::ALL.map(|level| {
            let prepared = prepare_application(&p, ApplicationOptions::new(level));
            run_catching(&prepared.emit_js())
        });
        assert_ne!(outputs[0], "ok\n", "oracle should have thrown for {source}");
        assert_eq!(outputs[1], outputs[0], "prepare mismatch for {source}");
        assert_eq!(outputs[2], outputs[0], "advanced mismatch for {source}");
    }

    // At `Advanced`, a `^boolean`-tagged function returning `0` fails a JS-truthy
    // `assert` and must not be dropped as inert.
    let hinted_zero = program("(defn ^boolean zero-val [] 0) (def bad (assert (zero-val))) 1");
    let hinted_js = prepare_application(
        &hinted_zero,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();
    assert!(
        run_catching(&hinted_js).starts_with("Error:Assert failed"),
        "expected advanced assert on ^boolean 0 to throw: {hinted_js}"
    );

    // Mutating a shared external typed array is an observable effect and stays.
    both(
        "(def shared (js/Uint32Array. 2))
         (def unused-mutator (aset shared 0 42))
         (aget shared 0)",
        "42\n",
    );

    // Side-effecting helper call stays (inlining may drop the single-use wrapper
    // after inlining its console.log into `unused`, so `unused` itself runs).
    let noisy = program(
        "(defn log-it [x] (js/console.log \"side\" x) x)
         (def unused (log-it 7))
         nil",
    );
    for level in OptimizationLevel::ALL {
        let prepared = prepare_application(&noisy, ApplicationOptions::new(level));
        let js = prepared.emit_js();
        assert!(js.contains("\"side\""), "{level}: {js}");
        assert_eq!(execute(&format!("{js};")), "side 7\n", "{level}");
    }

    // Documented behavior: an unused def reading Math/E is dropped at Advanced
    // (assuming unmodified host Math).
    let math_e = prepare_application(
        &program("(def unused Math/E) (js/console.log 1)"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    assert_eq!(math_e.stats().removed_definitions, 1);
    assert_eq!(math_e.emit_js(), baseline);

    // Kept-direction helper cases: reassigned with set!, defined twice,
    // rebound with binding (^:dynamic), rebound with with-redefs, and
    // variadic-only arity. Each unused def's initializer call must stay in
    // the advanced output.
    for (label, source, marker) in [
        (
            "set!-reassigned helper",
            "(defn h [x] (+ x 1))
             (set! h (fn [x] (+ x 2)))
             (def unused (h 71001))
             (js/console.log 1)",
            "71001",
        ),
        (
            "defined-twice helper",
            "(defn h [x] (+ x 1))
             (defn h [x] (+ x 2))
             (def unused (h 71002))
             (js/console.log 1)",
            "71002",
        ),
        (
            "binding-rebound ^:dynamic helper",
            "(defn ^:dynamic h [x] (+ x 1))
             (defn use-it [] (binding [h (fn [x] (+ x 2))] (h 1)))
             (def unused (h 71003))
             (js/console.log (use-it))",
            "71003",
        ),
        (
            "with-redefs-rebound helper",
            "(defn h [x] (+ x 1))
             (defn use-it [] (with-redefs [h (fn [x] (+ x 2))] (h 1)))
             (def unused (h 71004))
             (js/console.log (use-it))",
            "71004",
        ),
        (
            "variadic-only helper",
            "(defn h [& xs] (count xs))
             (def unused (h 71005 71006))
             (js/console.log 1)",
            "71005",
        ),
    ] {
        let p = program(source);
        let prepared =
            prepare_application(&p, ApplicationOptions::new(OptimizationLevel::Advanced));
        let js = prepared.emit_js();
        assert_eq!(
            prepared.stats().removed_definitions,
            0,
            "{label}: unused def should stay: {js}"
        );
        assert!(
            js.contains(marker),
            "{label}: unused def initializer call ({marker}) should stay in advanced output: {js}"
        );
        let expected = execute(&format!(
            "{};",
            prepare_application(&p, ApplicationOptions::new(OptimizationLevel::None)).emit_js()
        ));
        assert_eq!(execute(&format!("{js};")), expected, "{label}");
    }
}

/// light-cljs-1199: at `Advanced`, discarded `extend-type` / `extend-protocol`
/// forms whose methods are all stripped by rapid type analysis are also
/// dropped when targeting unreplaced runtime constructors (`Var`, `Atom`,
/// `Delay`, `Reduced`, `Volatile`, `ExceptionInfo`, `PersistentVector`, ...)
/// or unmodified standard ECMAScript built-in constructors (`js/Error`,
/// `js/Map`, `js/Date`, ...). Every observable variant stays intact and
/// matches the `None` oracle.
#[test]
fn advanced_drops_empty_extend_type_on_known_constructors_and_keeps_observable_variants() {
    let baseline = prepare_application(
        &program("(js/console.log 1)"),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    )
    .emit_js();

    // Dropped direction: uncalled protocol extended onto runtime constructors
    // and standard ECMAScript built-in constructors at top level.
    let dropped_source = "(defprotocol Unused (u [x]))
         (extend-protocol Unused
           js/Error (u [_] :err)
           js/TypeError (u [_] :terr)
           js/Map (u [_] :map)
           js/Set (u [_] :set)
           js/Date (u [_] :date)
           js/RegExp (u [_] :re)
           js/Array (u [_] :arr)
           js/Object (u [_] :obj)
           js/Uint8Array (u [_] :u8)
           ExceptionInfo (u [_] :ex)
           Var (u [_] :var)
           Reduced (u [_] :red)
           Atom (u [_] :atom)
           Volatile (u [_] :vol)
           Delay (u [_] :del)
           PersistentVector (u [_] :vec)
           PersistentTreeSet (u [_] :tset))
         (js/console.log 1)";
    let dropped_prog = program(dropped_source);
    let dropped_adv = prepare_application(
        &dropped_prog,
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let dropped_js = dropped_adv.emit_js();
    assert!(
        dropped_adv.retention().units.is_empty(),
        "empty extend-protocol on known constructors should keep 0 runtime units, got {}:\n{dropped_js}",
        dropped_adv.retention().units.len()
    );
    assert_eq!(
        dropped_js, baseline,
        "dropped empty extensions should match baseline byte-for-byte"
    );
    for level in OptimizationLevel::ALL {
        let js = prepare_application(&dropped_prog, ApplicationOptions::new(level)).emit_js();
        assert_eq!(execute(&format!("{js};")), "1\n", "{level}");
    }

    // Discarded empty extend-type inside a function body also drops completely.
    let fn_dropped = prepare_application(
        &program(
            "(defprotocol Unused (u [x]))
             (defn run [] (extend-type Var Unused (u [_] :inner)) (extend-type js/Error Unused (u [_] :err)) (js/console.log 1))
             (run)",
        ),
        ApplicationOptions::new(OptimizationLevel::Advanced),
    );
    let fn_dropped_js = fn_dropped.emit_js();
    assert!(fn_dropped.retention().units.is_empty(), "{fn_dropped_js}");
    for forbidden in ["extendType", "Var", "\"Error\""] {
        assert!(
            !fn_dropped_js.contains(forbidden),
            "{forbidden}: {fn_dropped_js}"
        );
    }
    assert_eq!(execute(&format!("{fn_dropped_js};")), "1\n");

    // Kept direction (1): called protocol method, `satisfies?`-observed
    // protocol, value-position extend-type, and core protocol extension.
    both(
        "(defprotocol P (m [x]))
         (extend-protocol P
           js/Error (m [e] (.-message e))
           Atom (m [a] @a))
         (pr-str [(m (js/Error. \"boom\")) (m (atom 7))])",
        "[\"boom\" 7]\n",
    );
    both(
        "(defprotocol P (m [x]))
         (extend-type js/Error P (m [_] 1))
         (extend-type Atom P (m [_] 2))
         (pr-str [(satisfies? P (js/Error. \"x\")) (satisfies? P (atom 0)) (satisfies? P 1)])",
        "[true true false]\n",
    );
    both(
        "(defprotocol P (m [x]))
         (def ret (extend-type Var P (m [_] :v)))
         (pr-str [(fn? ret) (nil? (extend-type js/Error))])",
        "[true true]\n",
    );
    both(
        "(extend-type js/Error ICounted (-count [_] 42))
         (count (js/Error. \"x\"))",
        "42\n",
    );

    // Kept direction (2): side-effecting host global getter target and
    // `specify!` (`instance == true`) target expressions must still run.
    for (label, source, expected) in [
        (
            "host global getter target",
            "(defprotocol P (m [x]))
             (js/Object.defineProperty js/globalThis \"sideTarget\"
               #js {:get (fn [] (js/console.log \"target-side\") js/Error)
                    :configurable true})
             (extend-type js/sideTarget P (m [_] 1))
             nil",
            "target-side\n",
        ),
        (
            "specify! target expression",
            "(defprotocol P (m [x]))
             (specify! (do (js/console.log \"spec-side\") #js {}) P (m [_] 1))
             nil",
            "spec-side\n",
        ),
    ] {
        let side_prog = program(source);
        for level in OptimizationLevel::ALL {
            let js = prepare_application(&side_prog, ApplicationOptions::new(level)).emit_js();
            assert_eq!(execute(&format!("{js};")), expected, "{label} at {level}");
        }
    }

    // Kept direction (3): every throwing / non-constructor / replaced target
    // must keep its extend-type call and throw identically across all levels.
    let run_catching = |js: &str| {
        execute(&format!(
            "try {{ {js}; console.log(\"ok\"); }} catch (e) {{ console.log(e.name); }}"
        ))
    };
    for (label, source) in [
        (
            "set!-reassigned runtime constructor",
            "(defprotocol P (m [x]))
             (set! cljs.core/Var nil)
             (extend-type Var P (m [_] 1))
             nil",
        ),
        (
            "set!-reassigned shared-runtime-name factory",
            "(defprotocol P (m [x]))
             (set! cljs.core/->Delay nil)
             (extend-type Delay P (m [_] 1))
             nil",
        ),
        (
            "with-redefs-rebound runtime constructor",
            "(defprotocol P (m [x]))
             (with-redefs [cljs.core/Atom nil]
               (extend-type Atom P (m [_] 1)))
             nil",
        ),
        (
            "lowercase arrow-fn core binding (no prototype)",
            "(defprotocol P (m [x]))
             (extend-type inc P (m [_] 1))
             nil",
        ),
        (
            "non-function core dynamic var",
            "(defprotocol P (m [x]))
             (extend-type *print-length* P (m [_] 1))
             nil",
        ),
        (
            "non-constructor host global js/Math",
            "(defprotocol P (m [x]))
             (extend-type js/Math P (m [_] 1))
             nil",
        ),
        (
            "non-constructor host global js/JSON",
            "(defprotocol P (m [x]))
             (extend-type js/JSON P (m [_] 1))
             nil",
        ),
        (
            "prototype-less host constructor js/Proxy",
            "(defprotocol P (m [x]))
             (extend-type js/Proxy P (m [_] 1))
             nil",
        ),
        (
            "unknown host global",
            "(defprotocol P (m [x]))
             (extend-type js/NoSuchHostCtorForExtendTest P (m [_] 1))
             nil",
        ),
        (
            "multi-segment host global property",
            "(defprotocol P (m [x]))
             (extend-type js/Object.noSuchProp P (m [_] 1))
             nil",
        ),
        (
            "local non-constructor target",
            "(defprotocol P (m [x]))
             (let [x nil] (extend-type x P (m [_] 1)))
             nil",
        ),
        (
            "global def non-constructor target",
            "(defprotocol P (m [x]))
             (def bad nil)
             (extend-type bad P (m [_] 1))
             nil",
        ),
    ] {
        let p = program(source);
        let outputs = OptimizationLevel::ALL.map(|level| {
            let js = prepare_application(&p, ApplicationOptions::new(level)).emit_js();
            run_catching(&js)
        });
        assert_ne!(
            outputs[0], "ok\n",
            "{label}: oracle should have thrown, got ok"
        );
        assert_eq!(outputs[1], outputs[0], "{label}: prepare mismatch");
        assert_eq!(outputs[2], outputs[0], "{label}: advanced mismatch");
    }
}

/// light-cljs-1204: at `Advanced` (when `vary-meta`, `with-meta`, and `meta`
/// are not replaced and `vary-meta` does not escape as a value), fixed-arity
/// `(vary-meta x f a1 ... an)` lowers to single-evaluation `with-meta` +
/// direct `(f (meta x) a1 ... an)` so `rt$varyMeta` / `apply` are dropped and
/// `f` (e.g. `assoc`) stays a direct call instead of escaping as a value root.
/// Covers both directions (lowered vs. kept) and full differential parity
/// against the `None` oracle across value kinds, callable kinds, arities 0..5,
/// error text, and side-effect evaluation order.
#[test]
fn advanced_lowers_fixed_arity_vary_meta_and_preserves_semantics() {
    use light_cljs::runtime_manifest::RuntimeManifest;
    use light_cljs::runtime_slice::NameUse;

    let manifest = RuntimeManifest::embedded();
    let unit_names = |app: &light_cljs::PreparedApplication| -> Vec<&'static str> {
        app.retention()
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect()
    };
    let has_value_root = |app: &light_cljs::PreparedApplication, binding: &str| -> bool {
        app.retention()
            .roots
            .iter()
            .any(|root| root.name.binding == binding && root.used == NameUse::Value)
    };
    let check_levels = |label: &str, source: &str| -> (light_cljs::PreparedApplication, String) {
        let p = program(source);
        let none = prepare_application(&p, ApplicationOptions::new(OptimizationLevel::None));
        let prepare = prepare_application(&p, ApplicationOptions::new(OptimizationLevel::Prepare));
        let advanced =
            prepare_application(&p, ApplicationOptions::new(OptimizationLevel::Advanced));
        let none_out = execute(&format!("console.log({});", none.emit_js()));
        let prepare_out = execute(&format!("console.log({});", prepare.emit_js()));
        let advanced_out = execute(&format!("console.log({});", advanced.emit_js()));
        assert_eq!(prepare_out, none_out, "{label}: prepare differed from none");
        assert_eq!(
            advanced_out, none_out,
            "{label}: advanced differed from none"
        );
        (advanced, none_out)
    };

    // Lowered direction (1): non-function fixed-arity calls drop `varyMeta`,
    // `withMeta`, `fnWithMeta`, `apply`, and escaped `rt$assoc`.
    for (label, source) in [
        (
            "vector with assoc",
            "(pr-str (let [v (vary-meta [1 2] assoc :a 1)] [v (meta v)]))",
        ),
        (
            "implements? IWithMeta positive guard",
            "(defprotocol P (wrap [x]))
             (extend-protocol P
               Atom (wrap [a] [(deref a)])
               default (wrap [x] x))
             (let [v (wrap (atom 1))
                   r (if (implements? IWithMeta v) (vary-meta v assoc :k 1) v)]
               (pr-str [r (meta r)]))",
        ),
        (
            "implements? IWithMeta negated guard",
            "(defprotocol P (wrap [x]))
             (extend-protocol P
               Atom (wrap [a] [(deref a)])
               default (wrap [x] x))
             (let [v (wrap (atom 2))
                   r (if-not (implements? IWithMeta v) v (vary-meta v assoc :k 2))]
               (pr-str [r (meta r)]))",
        ),
        (
            "dead escaping vary-meta removed by retain",
            "(defn unused [] vary-meta)
             (pr-str (meta (vary-meta {:x 1} assoc :a 1)))",
        ),
    ] {
        let (adv, _) = check_levels(label, source);
        let units = unit_names(&adv);
        for forbidden in ["varyMeta", "withMeta", "fnWithMeta", "apply"] {
            assert!(
                !units.contains(&forbidden),
                "{label}: expected `{forbidden}` to be dropped:\n{}",
                adv.retention()
            );
        }
        assert!(
            !has_value_root(&adv, "assoc"),
            "{label}: `assoc` should not be a NameUse::Value root:\n{}",
            adv.retention()
        );
        assert!(
            units.contains(&"collectionWithMeta"),
            "{label}: expected `collectionWithMeta`:\n{}",
            adv.retention()
        );
        // None and Prepare keep vary-meta unlowered.
        let p = program(source);
        let prep_js = prepare_application(&p, readable(OptimizationLevel::Prepare)).emit_js();
        assert!(
            prep_js.contains("varyMeta"),
            "{label}: Prepare should keep varyMeta unlowered"
        );
    }

    // Function and MetaFnCell targets: when `withMeta`/`fnWithMeta` must stay,
    // `lower_vary_meta` keeps `rt$varyMeta` rather than growing the bundle.
    for (label, source) in [
        (
            "function and MetaFnCell (assoc kept)",
            "(let [f (vary-meta (fn [x] (+ x 1)) assoc :a 1)
                   g (if (implements? IWithMeta f) (vary-meta f assoc :b 2) f)]
               (pr-str [(f 10) (meta f) (g 10) (meta g)]))",
        ),
        (
            "function and MetaFnCell (merge kept when withMeta stays)",
            "(let [f (vary-meta (fn [x] (+ x 1)) merge {:a 1})
                   g (if (implements? IWithMeta f) (vary-meta f merge {:b 2}) f)]
               (pr-str [(f 10) (meta f) (g 10) (meta g)]))",
        ),
        (
            "dead protocol method assoc must not fool gate on fn target (repro 1)",
            "(def log (atom []))
             (deftype WM [m]
               IMeta (-meta [_] (swap! log conj :meta-called) m)
               IWithMeta (-with-meta [_ m2] (swap! log conj :withmeta-called) (WM. m2)))
             (defprotocol P (pm [m k]))
             (extend-type PersistentArrayMap P (pm [m k] (assoc m :pm k)))
             (let [r (vary-meta (fn [] 7) assoc :a 1)]
               (pr-str [(r) (meta r) @log]))",
        ),
        (
            "dead protocol method assoc with fn-with-meta target (repro 2)",
            "(defprotocol P (pm [m k]))
             (extend-type PersistentArrayMap P (pm [m k] (assoc m :pm k)))
             (let [r (vary-meta (with-meta (fn [] 7) {:b 2}) assoc :a 1)]
               (pr-str [(r) (meta r)]))",
        ),
        (
            "set! of global x inside argument",
            "(def g-x (with-meta [1] {:g 1}))
             (let [r (vary-meta g-x merge
                       (do (set! g-x (with-meta [2] {:other 1})) {:k 1}))]
               (pr-str [r (meta r) g-x (meta g-x)]))",
        ),
        (
            "x = fn with metadata",
            "(let [r (vary-meta (with-meta (fn [] 7) {:b 2}) merge {:a 1})]
               (pr-str [(r) (meta r)]))",
        ),
        (
            "x = Var",
            "(defn myf [] 1)
             (let [r (vary-meta #'myf merge {:a 1})]
               (pr-str [(meta r)]))",
        ),
    ] {
        let (adv, _) = check_levels(label, source);
        let units = unit_names(&adv);
        assert!(
            units.contains(&"varyMeta"),
            "{label}: expected `varyMeta` to be kept:\n{}",
            adv.retention()
        );
    }

    // Emitter `implements? IWithMeta` guard must stay inactive when no
    // `vary-meta` was lowered (no extra `collectionWithMeta` export on a
    // program with `with-meta` in both branches).
    {
        let source = "(defn probe [x]
                        (if (implements? IWithMeta x)
                          (with-meta x {:a 1})
                          (with-meta x {:b 2})))
                      (let [r1 (probe [1])
                            r2 (probe (fn [] 9))]
                        (pr-str [(meta r1) (r2) (meta r2)]))";
        let (adv, out) = check_levels("implements? IWithMeta both branches no vary-meta", source);
        assert_eq!(out, "[{:a 1} 9 {:b 2}]\n");
        let js = adv.emit_js();
        assert!(
            !adv.retention()
                .roots
                .iter()
                .any(|root| root.name.binding == "collectionWithMeta"),
            "should not root `collectionWithMeta` when `withMeta` is kept:\n{}\n{js}",
            adv.retention()
        );
    }

    // Bare-collection nil-meta lowering: `(vary-meta [(t :x 1)] assoc (t :a1 :a) (t :a2 1))`
    // evaluates `x`, `a1`, `a2` in exact order with no `vary_meta_` temporaries and no `meta` call.
    {
        let source = "(let [log (atom [])
                            t (fn [tag v] (swap! log conj tag) v)
                            r (vary-meta [(t :x 1)] assoc (t :a1 :a) (t :a2 1))]
                        (pr-str [r (meta r) @log]))";
        let (adv, out) = check_levels("bare collection nil-meta zero temps", source);
        assert_eq!(out, "[[1] {:a 1} [:x :a1 :a2]]\n");
        let units = unit_names(&adv);
        assert!(!units.contains(&"varyMeta"), "{}", adv.retention());
        let readable_adv =
            prepare_application(&program(source), readable(OptimizationLevel::Advanced)).emit_js();
        assert!(
            !readable_adv.contains("vary_meta_"),
            "bare collection site should not introduce temporaries:\n{readable_adv}"
        );
    }

    // Kept direction: `varyMeta` MUST stay when `vary-meta`/`with-meta`/`meta`
    // is replaced, when `vary-meta` escapes as a value or through `apply`, when
    // called at an unlowered arity, or when whole-program lowering does not pay.
    for (label, source) in [
        (
            "vary-meta replaced via set!",
            "(let [orig vary-meta]
               (set! cljs.core/vary-meta (fn [x f & xs] (with-meta x {:replaced-vm true})))
               (let [r (meta (vary-meta [1] assoc :a 1))]
                 (set! cljs.core/vary-meta orig)
                 (pr-str r)))",
        ),
        (
            "vary-meta replaced via with-redefs",
            "(with-redefs [vary-meta (fn [x f & xs] (with-meta x {:redef-vm true}))]
               (pr-str (meta (vary-meta [1] assoc :a 1))))",
        ),
        (
            "with-meta replaced via with-redefs",
            "(with-redefs [with-meta (fn [x m] [:wrapped x m])]
               (pr-str (vary-meta [1] assoc :a 1)))",
        ),
        (
            "meta replaced via with-redefs",
            "(with-redefs [meta (fn [_] {:fake 9})]
               (pr-str (meta (vary-meta [1] assoc :a 1))))",
        ),
        (
            "vary-meta passed to js* hole",
            "(let [_ (js* \"(~{})\" vary-meta)]
               (pr-str (meta (vary-meta [1] assoc :a 1))))",
        ),
        (
            "with-meta passed to js* hole",
            "(let [_ (js* \"(~{})\" with-meta)]
               (pr-str (meta (vary-meta [1] assoc :a 1))))",
        ),
        (
            "meta passed to js* hole",
            "(let [_ (js* \"(~{})\" meta)]
               (pr-str (meta (vary-meta [1] assoc :a 1))))",
        ),
        (
            "vary-meta escapes as local value alongside fixed-arity call",
            "(let [g vary-meta]
               (pr-str [(meta (g [1] assoc :a 1)) (meta (vary-meta [2] assoc :b 2))]))",
        ),
        (
            "vary-meta passed through apply alongside fixed-arity call",
            "(pr-str [(meta (apply vary-meta [1] assoc [:a 1]))
                      (meta (vary-meta [2] assoc :b 2))])",
        ),
        (
            "vary-meta passed through map/partial alongside fixed-arity call",
            "(pr-str [(mapv meta (map vary-meta [[1]] [assoc] [:a] [1]))
                      (meta ((partial vary-meta [3]) assoc :c 1))
                      (meta (vary-meta [2] assoc :b 1))])",
        ),
        (
            "vary-meta referenced as escaping var",
            "(let [v (var vary-meta)]
               (pr-str [(meta (v [1] assoc :a 1))
                        (meta (vary-meta [2] assoc :b 2))]))",
        ),
        (
            "vary-meta called at arity 1 alongside fixed-arity call",
            "(pr-str [(meta (vary-meta [1] assoc :a 1))
                      (try (vary-meta [1]) (catch :default e (.-name e)))])",
        ),
        (
            "unprofitable: apply + withMeta kept and assocSite would be added",
            "(defn tag [x] (vary-meta x assoc :block? true))
             (pr-str [(apply + [1 2 3]) (meta (tag (fn [] 1))) (meta (tag [1]))])",
        ),
        (
            "unprofitable: apply kept and many vary-meta sites",
            "(defn step [x y]
               (let [m0 (vary-meta x assoc :k0 y)
                     m1 (vary-meta m0 assoc :k1 y)
                     m2 (vary-meta m1 assoc :k2 y)
                     m3 (vary-meta m2 assoc :k3 y)
                     m4 (vary-meta m3 assoc :k4 y)
                     m5 (vary-meta m4 assoc :k5 y)
                     v0 (vary-meta [y] update :c (fnil + 0) 1)
                     v1 (vary-meta [y] update :c (fnil + 0) 2)]
                 [(apply + [y 1]) (count (meta m5)) (:c (meta v0)) (:c (meta v1))]))
             (pr-str (step {:a 1} 3))",
        ),
    ] {
        let (adv, _) = check_levels(label, source);
        let units = unit_names(&adv);
        assert!(
            units.contains(&"varyMeta"),
            "{label}: expected `varyMeta` to be kept:\n{}",
            adv.retention()
        );
    }

    // Shadowed by local (`let`, `fn` param) and `:refer-clojure :exclude`:
    for (label, source) in [
        (
            "shadowed by let local",
            "(let [vary-meta (fn [x f & xs] [:shadowed x (count xs)])]
               (pr-str (vary-meta [1] assoc :a 1)))",
        ),
        (
            "shadowed by fn parameter",
            "((fn [vary-meta] (pr-str (vary-meta [1] assoc :a 1)))
               (fn [x f & xs] [:param x (count xs)]))",
        ),
        (
            "non-escaping literal var call of vary-meta (light-cljs-1228)",
            "(pr-str [(meta ((var vary-meta) [1] assoc :a 1))
                      (meta (vary-meta [2] assoc :b 2))])",
        ),
    ] {
        let (adv, _) = check_levels(label, source);
        let units = unit_names(&adv);
        assert!(
            !units.contains(&"varyMeta"),
            "{label}: shadowed call should not embed `varyMeta`:\n{}",
            adv.retention()
        );
    }
    {
        use light_cljs::analyzer::AnalysisOptions;
        use light_cljs::compiler::analyze_namespace_entry_with_provider;
        use light_cljs::source_provider::{LoadError, LoadRequest, SourceInput};
        let provider = |request: &LoadRequest| -> Result<Option<SourceInput>, LoadError> {
            if String::from_utf16_lossy(request.namespace.name()) == "shadow-vm" {
                Ok(Some(SourceInput::new(
                    "shadow_vm.cljs",
                    "(ns shadow-vm (:refer-clojure :exclude [vary-meta]))
                     (defn vary-meta [x f & xs] [:excluded x (count xs)])
                     (pr-str (vary-meta [1] assoc :a 1))",
                )))
            } else {
                Ok(None)
            }
        };
        let p = analyze_namespace_entry_with_provider(
            "shadow-vm",
            &provider,
            &mut MacroHost::new(),
            AnalysisOptions::default(),
            &mut Vec::new(),
        )
        .expect("analyze shadow-vm");
        let none = prepare_application(&p, ApplicationOptions::new(OptimizationLevel::None));
        let prep = prepare_application(&p, ApplicationOptions::new(OptimizationLevel::Prepare));
        let adv = prepare_application(&p, ApplicationOptions::new(OptimizationLevel::Advanced));
        let none_out = execute(&format!("console.log({});", none.emit_js()));
        assert_eq!(
            execute(&format!("console.log({});", prep.emit_js())),
            none_out
        );
        assert_eq!(
            execute(&format!("console.log({});", adv.emit_js())),
            none_out
        );
        assert_eq!(none_out, "[:excluded [1] 2]\n");
        assert!(
            !unit_names(&adv).contains(&"varyMeta"),
            "excluded vary-meta should not embed `varyMeta`:\n{}",
            adv.retention()
        );
    }

    // `implements? IWithMeta` guard must NOT bypass `withMeta` when
    // `extend-type function IWithMeta` or replaced `implements?` applies.
    for (label, source) in [
        (
            "extend-type function IWithMeta",
            "(extend-type function
               IMeta (-meta [_] {:ext true})
               IWithMeta (-with-meta [f m] (with-meta [m] {:from-fn true})))
             (let [v (fn [x] x)
                   r (if (implements? IWithMeta v) (vary-meta v assoc :k 1) :no)]
               (pr-str [r (meta r)]))",
        ),
        (
            "implements? replaced via with-redefs",
            "(with-redefs [implements? (fn [_ _] true)]
               (let [v (fn [x] (+ x 5))
                     r (if (implements? IWithMeta v) (vary-meta v assoc :k 1) :no)]
                 (pr-str [(r 2) (meta r)])))",
        ),
    ] {
        let _ = check_levels(label, source);
    }

    // Comprehensive differential probe matrix at None, Prepare, and Advanced:
    // - x: array-map, hash-map, vector, set, list, symbol, function, MetaFnCell,
    //   Var, record, deftype (IMeta+IWithMeta / IMeta-only), reify, nil,
    //   non-IMeta values (same error text).
    // - f: assoc, dissoc, merge, update, local fn, inline fn, top-level defn,
    //   keyword (0 & 1 extra), map (0 & 1 extra), set, multimethod, Var,
    //   redefined Var, replaced core fn (tested separately below), js/obj.method.
    // - extra arities 0..5, nested vary-meta, side effects in every position,
    //   and nil callee with custom IMeta side effects.
    let probe = r#"
        (def probe-var 42)
        (defrecord Rec [a b])
        (deftype CustomMeta [v m log]
          IMeta (-meta [_] (when log (swap! log conj :meta)) m)
          IWithMeta (-with-meta [_ nm]
            (when log (swap! log conj [:with-meta nm]))
            (CustomMeta. v nm log)))
        (deftype OnlyIMeta [v m log]
          IMeta (-meta [_] (when log (swap! log conj :only-meta)) m))
        (defn top-fn
          ([m] (assoc m :top 0))
          ([m a] (assoc m :top a))
          ([m a b] (assoc m :top [a b])))
        (defmulti mm (fn [m & _] (:kind m)))
        (defmethod mm :inc [m k n] (update m k (fnil + 0) n))
        (defmethod mm :default [m & xs] (assoc m :def (vec xs)))
        (def redef-f (fn [m a] (assoc m :ver 1 :a a)))
        (def js-box #js {:tag "BOX" :m (fn [m k] (this-as t (assoc m :this-tag (when t (.-tag t)) :k k)))})
        (defn capture-err [thunk]
          (try
            [:ok (thunk)]
            (catch :default e [:err (.-name e) (.-message e)])))
        (let [am (with-meta {:a 1} {:m 1})
              hm (with-meta {:k0 0 :k1 1 :k2 2 :k3 3 :k4 4 :k5 5 :k6 6 :k7 7 :k8 8 :k9 9} {:m 2})
              vc (with-meta [1 2 3] {:m 3 :sub {:inner 7}})
              st (with-meta #{1 2} {:m 4})
              ls (with-meta '(1 2) {:m 5})
              sy (with-meta 'foo/bar {:m 6})
              fn0 (fn [x] (+ x 10))
              fnm (with-meta (fn [x] (+ x 20)) {:m 7})
              vr (with-meta #'probe-var {:m 8})
              rc (with-meta (->Rec 1 2) {:m 9})
              dt (CustomMeta. :dt {:m 10} nil)
              rf (reify
                   IMeta (-meta [_] {:m 11})
                   IWithMeta (-with-meta [_ nm] [:reify-wm nm]))
              local-f (fn [m & xs] (assoc m :local (vec xs)))
              order-log (atom [])
              order-target (CustomMeta. :ord {:init 0} order-log)
              order-res (vary-meta
                          (do (swap! order-log conj :x) order-target)
                          (do (swap! order-log conj :f)
                              (fn [m a b c]
                                (swap! order-log conj [:call m a b c])
                                (assoc m :a a :b b :c c)))
                          (do (swap! order-log conj :a1) 1)
                          (do (swap! order-log conj :a2) 2)
                          (do (swap! order-log conj :a3) 3))
              redef-res (vary-meta [1] redef-f
                          (do (set! redef-f (fn [m a] (assoc m :ver 2 :a a))) :arg))
              nil-call-log (atom [])
              nil-call-err (capture-err
                             #(vary-meta (OnlyIMeta. :x {:ok 1} nil-call-log) nil))
              non-meta-log (atom [])
              non-meta-errs (mapv (fn [bad]
                                    (capture-err
                                      #(vary-meta bad
                                         (fn [m] (swap! non-meta-log conj [bad m]) {:k 1}))))
                                  [42 "hi" :kw true #js {}])
              nil-log (atom [])
              nil-res (vary-meta nil (fn [m a] (swap! nil-log conj [m a]) {:k a}) :z)
              js-arg-mut ((fn [x]
                            (let [a (js-arguments)]
                              (vary-meta x
                                (fn [m k v] (assoc m k v))
                                (do (aset a 0 [999]) :k)
                                1)))
                          [1 2])
              arities (mapv meta
                        [(vary-meta vc local-f)
                         (vary-meta vc local-f 1)
                         (vary-meta vc local-f 1 2)
                         (vary-meta vc local-f 1 2 3)
                         (vary-meta vc local-f 1 2 3 4)
                         (vary-meta vc local-f 1 2 3 4 5)])
              nested (vary-meta (vary-meta [1] assoc :a 1) assoc :b 2)]
          (pr-str
            {:kinds [(meta (vary-meta am assoc :k 1))
                     (meta (vary-meta hm assoc :k 2))
                     (meta (vary-meta vc assoc :k 3))
                     (meta (vary-meta st assoc :k 4))
                     (meta (vary-meta ls assoc :k 5))
                     (meta (vary-meta sy assoc :k 6))
                     (let [r (vary-meta fn0 assoc :k 7)] [(r 5) (meta r)])
                     (let [r (vary-meta fnm assoc :k 8)] [(r 5) (meta r)])
                     (meta (vary-meta vr assoc :k 9))
                     (meta (vary-meta rc assoc :k 10))
                     (meta (vary-meta dt assoc :k 11))
                     (vary-meta rf assoc :k 12)]
             :callables [(meta (vary-meta vc dissoc :m))
                         (meta (vary-meta vc merge {:x 1} {:y 2}))
                         (meta (vary-meta vc update :m + 5))
                         (meta (vary-meta vc top-fn))
                         (meta (vary-meta vc top-fn :one))
                         (meta (vary-meta vc top-fn :one :two))
                         (meta (vary-meta vc (fn [m a] (assoc m :inl a)) :ok))
                         (meta (vary-meta vc :sub))
                         (meta (vary-meta am :sub {:fallback true}))
                         (meta (vary-meta am {nil {:from-nil true} {:m 1} {:from-m 1}}))
                         (meta (vary-meta am {:other 1} {:map-nf true}))
                         (meta (vary-meta am #{{:m 1}}))
                         (meta (vary-meta (with-meta [1] {:kind :inc :n 2}) mm :n 3))
                         (meta (vary-meta vc mm :p :q))
                         (meta (vary-meta vc #'assoc :via-var 1))
                         (meta redef-res)
                         (meta (vary-meta am (.-m js-box) :js))]
             :arities arities
             :nested [(vec nested) (meta nested)]
             :order [(meta order-res) @order-log]
             :nil [nil-res @nil-log]
             :nil-callee [(first nil-call-err) (second nil-call-err) @nil-call-log]
             :non-meta [non-meta-errs @non-meta-log]
             :js-arg-mut [js-arg-mut (meta js-arg-mut)]}))
    "#;
    // Standalone lowered differential cases (each verified to omit `varyMeta`
    // at Advanced and match the `None` oracle on values, metadata, side-effect
    // order, and errors): evaluation order across 0..=5 extra args, mid-call
    // `set!` / `binding` redefinitions, every callable kind, every target kind,
    // and `implements? IWithMeta` branches.
    let lowered_cases: &[(&str, &str)] = &[
        (
            "order 0 extra args",
            "(let [log (atom []) t (fn [k] (swap! log conj k))
                   r (vary-meta (do (t :x) [1])
                       (do (t :f) (fn [m] (swap! log conj [:call m]) {:z 1})))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "order 1 extra arg (dissoc)",
            "(let [log (atom []) t (fn [k] (swap! log conj k))
                   r (vary-meta (do (t :x) (with-meta [1] {:k 1 :j 2}))
                       (do (t :f) dissoc) (do (t :a1) :k))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "order 2 extra args (assoc)",
            "(let [log (atom []) t (fn [k] (swap! log conj k))
                   r (vary-meta (do (t :x) {:a 1})
                       (do (t :f) assoc) (do (t :a1) :k) (do (t :a2) 1))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "order 3 extra args (conj)",
            "(let [log (atom []) t (fn [k] (swap! log conj k))
                   r (vary-meta (do (t :x) '(1))
                       (do (t :f) conj) (do (t :a1) [:a 1]) (do (t :a2) [:b 2]) (do (t :a3) [:c 3]))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "order 4 extra args (assoc)",
            "(let [log (atom []) t (fn [k] (swap! log conj k))
                   r (vary-meta (do (t :x) [])
                       (do (t :f) assoc) (do (t :a1) :a) (do (t :a2) 1) (do (t :a3) :b) (do (t :a4) 2))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "order 5 extra args (assoc)",
            "(let [log (atom []) t (fn [k] (swap! log conj k))
                   r (vary-meta (do (t :x) [])
                       (do (t :f) assoc)
                       (do (t :a1) :a) (do (t :a2) 1) (do (t :a3) :b) (do (t :a4) 2) (do (t :a5) :c))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "set! of def'd f inside argument must not be seen",
            "(def log (atom []))
             (defn t [k] (swap! log conj k))
             (defn myf2 [m k] (assoc m :orig k))
             (let [r (vary-meta (do (t :x) [1]) myf2
                       (do (set! myf2 (fn [m k] {:redef k})) (t :a1) 1))]
               (pr-str [r (meta r) @log (myf2 {} 2)]))",
        ),
        (
            "dynamic f under binding with set! inside argument",
            "(def log (atom []))
             (defn t [k] (swap! log conj k))
             (def ^:dynamic *dyn* assoc)
             (let [r (binding [*dyn* assoc]
                       (vary-meta (do (t :x) [1]) *dyn*
                         (do (set! *dyn* dissoc) (t :a1) :k) (do (t :a2) 1)))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "f = keyword",
            "(let [log (atom []) t (fn [k] (swap! log conj k))
                   r (vary-meta (do (t :x) (with-meta [1] {:k {:hit 1}})) (do (t :f) :k))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "f = map",
            "(let [log (atom []) t (fn [k] (swap! log conj k))
                   r (vary-meta (do (t :x) (with-meta [1] {:q 2})) (do (t :f) {{:q 2} {:found 1}}))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "f = set",
            "(let [log (atom []) t (fn [k] (swap! log conj k))
                   r (vary-meta (do (t :x) (with-meta [1] {:q 2})) (do (t :f) #{{:q 2}}))]
               (pr-str [r (meta r) @log]))",
        ),
        (
            "f = multimethod",
            "(defmulti mm (fn [m & _] :x))
             (defmethod mm :x [m a] (assoc m :mm a))
             (let [r (vary-meta {} mm 1)]
               (pr-str [r (meta r)]))",
        ),
        (
            "f = protocol method",
            "(defprotocol P (pm [m k]))
             (extend-type PersistentArrayMap P (pm [m k] (assoc m :pm k)))
             (extend-type nil P (pm [m k] {:pm k}))
             (let [r (vary-meta [1] pm 1)]
               (pr-str [r (meta r)]))",
        ),
        (
            "f = JS fn",
            "(let [r (vary-meta (with-meta [1] #js {:a 1}) js/Object.keys)]
               (pr-str [r (vec (meta r))]))",
        ),
        (
            "x = record",
            "(defrecord R [a])
             (let [r (vary-meta (->R 1) assoc :a 1)]
               (pr-str [(:a r) (meta r)]))",
        ),
        (
            "x = deftype with IWithMeta and side-effect log",
            "(def log (atom []))
             (defn t [k] (swap! log conj k))
             (deftype WM [m]
               IMeta (-meta [_] (swap! log conj :meta-called) m)
               IWithMeta (-with-meta [_ m2] (swap! log conj :withmeta-called) (WM. m2)))
             (let [r (vary-meta (do (t :x) (WM. {:w 1})) (do (t :f) assoc) (do (t :a1) :a) 1)]
               (pr-str [(meta r) @log]))",
        ),
        (
            "x = deftype with IFn + IWithMeta",
            "(def log (atom []))
             (deftype FW [m]
               IFn (-invoke [_ a] [:fw a])
               IMeta (-meta [_] m)
               IWithMeta (-with-meta [_ m2] (swap! log conj :fw-withmeta) (FW. m2)))
             (let [r (vary-meta (FW. {:w 1}) assoc :a 1)]
               (pr-str [(r 3) (meta r) @log]))",
        ),
        (
            "x = deftype with only IMeta (exact same error text and log)",
            "(def log (atom []))
             (defn t [k] (swap! log conj k))
             (deftype OM [m]
               IMeta (-meta [_] (swap! log conj :meta-called) m))
             (let [r (try [:ok (vary-meta (do (t :x) (OM. {:w 1})) assoc (do (t :a1) :a) 1)]
                          (catch :default e [:err (.-name e) (.-message e)]))]
               (pr-str [r @log]))",
        ),
        (
            "x = non-IMeta number (exact same error text and log)",
            "(def log (atom []))
             (defn t [k] (swap! log conj k))
             (let [r (try [:ok (vary-meta (do (t :x) 5) assoc (do (t :a1) :a) 1)]
                          (catch :default e [:err (.-name e) (.-message e)]))]
               (pr-str [r @log]))",
        ),
        (
            "x = nil",
            "(pr-str (vary-meta nil assoc :a 1))",
        ),
        (
            "implements? IWithMeta on FW, MetaFnCell, plain fn, not, specify!",
            "(deftype FW [m]
               IFn (-invoke [_ a] [:fw a])
               IMeta (-meta [_] m)
               IWithMeta (-with-meta [_ m2] (FW. m2)))
             (defn probe [x]
               (if (implements? IWithMeta x)
                 (let [r (vary-meta x assoc :z 1)]
                   [(if (fn? r) (r 4) :non-fn) (meta r)])
                 :no))
             (let [n1 (let [x [1]] (if (not (implements? IWithMeta x)) :no (meta (vary-meta x assoc :n 1))))]
               (pr-str [(probe (FW. {:w 1}))
                        (probe (fn [a] a))
                        n1
                        (meta (vary-meta [1] assoc :a 1))]))",
        ),
    ];
    for &(label, source) in lowered_cases {
        let (adv, _) = check_levels(label, source);
        let units = unit_names(&adv);
        assert!(
            !units.contains(&"varyMeta"),
            "{label}: expected lowered case to omit `varyMeta`:\n{}",
            adv.retention()
        );
    }

    // Accepted nil-callee error wording difference (docs/advanced-optimization.md):
    // at a lowered site, `f = nil` fails at the exact same point (after `x`,
    // `f`, all args, and `(meta x)` run) with a TypeError reading `'call'`
    // instead of `apply`'s `'cljs$lang$applyTo'`.
    {
        let source = "(def log (atom []))
                      (defn t [k] (swap! log conj k))
                      (deftype WM [m]
                        IMeta (-meta [_] (swap! log conj :meta-called) m)
                        IWithMeta (-with-meta [_ m2] (WM. m2)))
                      (let [r (try [:ok (vary-meta (do (t :x) (WM. {:w 1})) (do (t :f) nil) (do (t :a1) 1))]
                                   (catch :default e [:err (.-name e) (.-message e)]))]
                        (pr-str [r @log]))";
        let p = program(source);
        let none = prepare_application(&p, ApplicationOptions::new(OptimizationLevel::None));
        let adv = prepare_application(&p, ApplicationOptions::new(OptimizationLevel::Advanced));
        assert!(
            !unit_names(&adv).contains(&"varyMeta"),
            "nil-callee case should lower:\n{}",
            adv.retention()
        );
        let none_out = execute(&format!("console.log({});", none.emit_js()));
        let adv_out = execute(&format!("console.log({});", adv.emit_js()));
        assert!(
            none_out.contains("TypeError")
                && none_out.contains("cljs$lang$applyTo")
                && none_out.contains("[:x :f :a1 :meta-called]"),
            "unexpected None output: {none_out}"
        );
        assert!(
            adv_out.contains("TypeError")
                && adv_out.contains("call")
                && adv_out.contains("[:x :f :a1 :meta-called]"),
            "unexpected Advanced output: {adv_out}"
        );
    }

    // Combined differential probe matrix at None, Prepare, and Advanced:
    // verifies exact semantic equivalence across all kinds/callables together.
    let _ = check_levels("differential probe matrix", probe);

    // Replaced `assoc` mutated mid-call during `a1` evaluation: `f` must
    // capture the pre-mutation `assoc` binding before `a1` mutates it.
    let replaced_f_source = r#"
        (let [orig assoc]
          (with-redefs [assoc (fn [m k v] {:first [m k v]})]
            (let [r (vary-meta [1] assoc
                      (do (set! cljs.core/assoc (fn [m k v] {:second [m k v]})) :k)
                      9)]
              (set! cljs.core/assoc orig)
              (pr-str (meta r)))))
    "#;
    let (adv_rf, _) = check_levels("replaced f mutated during arg eval", replaced_f_source);
    assert!(
        !unit_names(&adv_rf).contains(&"varyMeta"),
        "{}",
        adv_rf.retention()
    );
}

/// light-cljs-1204: `vary-meta` lowering drops `varyMeta` and produces
/// identical output across uncached, cached, parallel `--jobs`, and chunked
/// builds.
#[test]
fn advanced_vary_meta_consistent_across_cache_jobs_and_chunks() {
    use light_cljs::analyzer::AnalysisOptions;
    use light_cljs::compile_cache::{CacheOptions, CompileCache};
    use light_cljs::compiler::{EntryRecorders, analyze_namespace_entry_recorded};
    use light_cljs::runtime_manifest::RuntimeManifest;
    use light_cljs::scheduler::Slots;

    let manifest = RuntimeManifest::embedded();
    let embedded = |app: &light_cljs::PreparedApplication| -> Vec<&str> {
        app.retention()
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect()
    };

    let dir = TempDir::new("cljs-1204-cache-jobs");
    let src = dir.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        src.join("worker.cljs"),
        "(ns worker)
         (defn tag [x k v] (if (implements? IWithMeta x) (vary-meta x assoc k v) x))",
    )
    .unwrap();
    fs::write(
        src.join("app.cljs"),
        "(ns app (:require [clojure.datafy :as d] [light.lazy :as lazy]))
         (def loader (lazy/loadable worker/tag))
         (defn main []
           (let [df (d/datafy (atom {:k 1}))
                 v (vary-meta [1 2] assoc :tag :ok)]
             (js/console.log (pr-str [df (meta v) (some? loader)]))))
         (main)",
    )
    .unwrap();

    let build = |jobs: usize,
                 cache_dir: Option<&std::path::Path>|
     -> (light_cljs::PreparedApplication, String) {
        let mut host = MacroHost::new();
        let options = AnalysisOptions::default();
        let mut cache = cache_dir.map(|dir| {
            CompileCache::open(
                &CacheOptions {
                    dir: dir.to_path_buf(),
                    ..Default::default()
                },
                &host,
                options,
                "app",
            )
        });
        let mut warnings = Vec::new();
        let slots = Slots::new(jobs).unwrap();
        let (program, _) = analyze_namespace_entry_recorded(
            "app",
            std::slice::from_ref(&src),
            &mut host,
            options,
            &mut warnings,
            EntryRecorders {
                cache: cache.as_mut(),
                slots,
                ..Default::default()
            },
        )
        .expect("analyze app");
        if let Some(mut cache) = cache {
            cache.finish();
        }
        let prepared = light_cljs::prepare_owned_application_with_slots(
            program,
            ApplicationOptions::new(OptimizationLevel::Advanced),
            slots,
        );
        let js = prepared.emit_js_with_slots(slots);
        (prepared, js)
    };

    let cache_dir = dir.join("cache");
    let (uncached_j1, js_uncached_j1) = build(1, None);
    let (cached_cold_j1, js_cached_cold_j1) = build(1, Some(&cache_dir));
    let (cached_warm_j1, js_cached_warm_j1) = build(1, Some(&cache_dir));
    let (uncached_j4, js_uncached_j4) = build(4, None);
    let (cached_warm_j4, js_cached_warm_j4) = build(4, Some(&cache_dir));

    let expected_stdout = execute(&js_uncached_j1);
    assert_eq!(expected_stdout, "[[{:k 1}] {:tag :ok} true]\n");
    for (label, built, js) in [
        ("uncached_j1", &uncached_j1, &js_uncached_j1),
        ("cached_cold_j1", &cached_cold_j1, &js_cached_cold_j1),
        ("cached_warm_j1", &cached_warm_j1, &js_cached_warm_j1),
        ("uncached_j4", &uncached_j4, &js_uncached_j4),
        ("cached_warm_j4", &cached_warm_j4, &js_cached_warm_j4),
    ] {
        let units = embedded(built);
        assert!(!units.contains(&"varyMeta"), "{label}");
        assert_eq!(execute(js), expected_stdout, "{label} stdout mismatch");
    }

    let (_, chunk_report) = uncached_j1.emit_chunks_reported();
    let chunk_report = chunk_report.expect("chunked report");
    let chunk_text = chunk_report.to_string();
    assert!(
        !chunk_text.contains("varyMeta"),
        "chunked build should omit varyMeta:\n{chunk_text}"
    );
}

/// light-cljs-1204: gate and emitter share one `implements? IWithMeta` /
/// non-function target predicate so function parameters (and `let` aliases /
/// side-effecting targets inside guarded branches) agree in both single-file
/// and lazy-chunk builds, preserving identical output across `fn`, `fn` with
/// metadata, multimethod, `Var`, `deftype` with `IFn + IWithMeta`, and host
/// JS functions — inside positive branches, negated branches, and outside.
#[test]
fn advanced_vary_meta_implements_with_meta_shared_predicate_and_lazy_chunk() {
    use light_cljs::runtime_manifest::RuntimeManifest;

    let manifest = RuntimeManifest::embedded();
    let unit_names = |app: &light_cljs::PreparedApplication| -> Vec<&'static str> {
        app.retention()
            .units
            .iter()
            .map(|entry| manifest.unit(entry.unit).name)
            .collect()
    };
    let check_levels = |label: &str, source: &str| -> light_cljs::PreparedApplication {
        let p = program(source);
        let none = prepare_application(&p, ApplicationOptions::new(OptimizationLevel::None));
        let prepare = prepare_application(&p, ApplicationOptions::new(OptimizationLevel::Prepare));
        let advanced =
            prepare_application(&p, ApplicationOptions::new(OptimizationLevel::Advanced));
        let none_out = execute(&format!("console.log({});", none.emit_js()));
        let prepare_out = execute(&format!("console.log({});", prepare.emit_js()));
        let advanced_out = execute(&format!("console.log({});", advanced.emit_js()));
        assert_eq!(prepare_out, none_out, "{label}: prepare differed from none");
        assert_eq!(
            advanced_out, none_out,
            "{label}: advanced differed from none"
        );
        advanced
    };

    // 1. Parameter guarded by `implements? IWithMeta` with `fn`, multimethod,
    //    and JS function callers — plus `let` alias, side-effecting `do`, and
    //    nested `vary-meta` inside the guarded branch — all lower cleanly and
    //    drop `withMeta`/`fnWithMeta`/`MetaFnCell`/`varyMeta`/`apply`.
    for (label, source) in [
        (
            "param guarded with fn, multimethod, js fn, vec",
            "(defmulti mm (fn [x] x))
             (defn dm [v] (if (implements? IWithMeta v) (vary-meta v assoc :o 1) :no))
             (pr-str (dm (fn [] 1)) (dm mm) (dm js/Math.max) (meta (dm [1])))",
        ),
        (
            "param guarded in value-position let with fn and vec",
            "(defn dm [v] (let [r (if (implements? IWithMeta v) (vary-meta v assoc :o 1) :no)] r))
             (pr-str (dm (fn [] 1)) (meta (dm [1])))",
        ),
        (
            "let alias and side-effecting do target inside guarded param",
            "(def log (array))
             (defn dm [v]
               (if (implements? IWithMeta v)
                 (let [w (vary-meta (do (.push log :hit) v) assoc :a 1)]
                   (vary-meta w assoc :b 2))
                 :no))
             (pr-str (dm (fn [] 1)) (dm js/Math.max) (meta (dm [1])) log)",
        ),
    ] {
        let adv = check_levels(label, source);
        let units = unit_names(&adv);
        assert!(
            units.contains(&"collectionWithMeta"),
            "{label}: expected collectionWithMeta:\n{}",
            adv.retention()
        );
        for forbidden in [
            "varyMeta",
            "withMeta",
            "fnWithMeta",
            "MetaFnCell",
            "apply",
            "applyDirect",
            "applyFixed",
        ] {
            assert!(
                !units.contains(&forbidden),
                "{label}: expected `{forbidden}` to be dropped:\n{}",
                adv.retention()
            );
        }
    }

    // 2. Full value-kind matrix (lowered): `fn`, JS function, multimethod,
    //    `Var`, `deftype` with `IFn + IWithMeta`, `deftype` with `IWithMeta`,
    //    `defrecord`, vector, `nil` — inside positive branch, negated branch,
    //    and outside. Drops `varyMeta`/`withMeta`/`fnWithMeta`/`MetaFnCell`.
    let lowered_matrix = r#"
      (defn run [name thunk]
        (try
          (let [v (thunk)] [name :ok (pr-str v) (pr-str (meta v))])
          (catch :default e [name :err (str (.-message e))])))
      (defn myf [m & xs] (assoc m :myf (count xs)))
      (deftype FW [m]
        IFn (-invoke [_ a] [:fw a])
        IMeta (-meta [_] m)
        IWithMeta (-with-meta [_ m2] (FW. m2)))
      (deftype WM [m]
        IMeta (-meta [_] m)
        IWithMeta (-with-meta [_ m2] (WM. m2)))
      (defrecord R [a])
      (defmulti mm (fn [m & _] :x))
      (defmethod mm :x [m & xs] :mm)
      (defn dm [v] (if (implements? IWithMeta v) (vary-meta v assoc :o 1) [:no (fn? v)]))
      (defn dmn [v] (if-not (implements? IWithMeta v) [:no (fn? v)] (vary-meta v assoc :o 2)))
      (pr-str
        [(run :fn #(dm (fn [] 1)))
         (run :jsfn #(dm js/Math.max))
         (run :mm #(dm mm))
         (run :var #(meta (dm (var myf))))
         (run :fw #(let [r (dm (FW. {:w 1}))] [(r 3) (meta r)]))
         (run :wm #(dm (WM. {:w 1})))
         (run :rec #(dm (->R 1)))
         (run :vec #(dm (with-meta [1] {:q 1})))
         (run :nil #(dm nil))
         (run :n-fn #(dmn (fn [] 1)))
         (run :n-jsfn #(dmn js/Math.max))
         (run :n-mm #(dmn mm))
         (run :n-var #(meta (dmn (var myf))))
         (run :n-fw #(let [r (dmn (FW. {:w 1}))] [(r 3) (meta r)]))
         (run :out-fw #(let [r (vary-meta (FW. {:w 1}) assoc :a 1)] [(r 3) (meta r)]))
         (run :out-wm #(vary-meta (WM. {:w 1}) assoc :a 1))
         (run :out-rec #(vary-meta (->R 1) assoc :a 1))])
    "#;
    let adv_matrix = check_levels("lowered value-kind matrix", lowered_matrix);
    let matrix_units = unit_names(&adv_matrix);
    assert!(
        matrix_units.contains(&"collectionWithMeta"),
        "lowered value-kind matrix should use `collectionWithMeta`:\n{}",
        adv_matrix.retention()
    );
    for forbidden in ["varyMeta", "withMeta"] {
        assert!(
            !matrix_units.contains(&forbidden),
            "lowered value-kind matrix should drop `{forbidden}`:\n{}",
            adv_matrix.retention()
        );
    }

    // 3. Full value-kind matrix (non-lowered: adds `fn` with metadata and
    //    unguarded `Var`/`mm` outside the branch so `withMeta` stays):
    //    must keep `varyMeta` and match `None` identically.
    let not_lowered_matrix = r#"
      (defn run [name thunk]
        (try
          (let [v (thunk)] [name :ok (pr-str v) (pr-str (meta v))])
          (catch :default e [name :err (str (.-message e))])))
      (defn myf [m & xs] (assoc m :myf (count xs)))
      (deftype FW [m]
        IFn (-invoke [_ a] [:fw a])
        IMeta (-meta [_] m)
        IWithMeta (-with-meta [_ m2] (FW. m2)))
      (defmulti mm (fn [m & _] :x))
      (defmethod mm :x [m & xs] :mm)
      (defn dm [v] (if (implements? IWithMeta v) (vary-meta v assoc :o 1) [:no (fn? v)]))
      (defn dmn [v] (if-not (implements? IWithMeta v) [:no (fn? v)] (vary-meta v assoc :o 2)))
      (pr-str
        [(run :fn #(dm (fn [] 1)))
         (run :fnmeta #(let [r (dm (with-meta (fn [] 1) {:b 2}))] [(r) (meta r)]))
         (run :n-fnmeta #(let [r (dmn (with-meta (fn [] 1) {:b 2}))] [(r) (meta r)]))
         (run :out-fn #(let [r (vary-meta (fn [] 5) assoc :a 1)] [(r) (meta r)]))
         (run :out-var #(meta (vary-meta (var myf) assoc :a 1)))
         (run :out-mm #(vary-meta mm assoc :a 1))
         (run :out-jsfn #(let [r (vary-meta js/Math.max assoc :a 1)] [(r 2 9) (meta r)]))])
    "#;
    let adv_not_lowered = check_levels("not-lowered value-kind matrix", not_lowered_matrix);
    assert!(
        unit_names(&adv_not_lowered).contains(&"varyMeta"),
        "not-lowered value-kind matrix should keep `varyMeta`:\n{}",
        adv_not_lowered.retention()
    );

    // 4. Soundness edge cases that must NOT lower (and must match `None`):
    //    custom `IWithMeta` returning a plain JS function, `js/Function.`,
    //    reader metadata on a function literal, and `js-arguments` mutating a
    //    parameter guarded by `implements? IWithMeta`.
    for (label, source) in [
        (
            "custom IWithMeta returning plain JS fn",
            "(deftype Weird [x]
               IMeta (-meta [_] nil)
               IWithMeta (-with-meta [_ m] (fn [] [x m])))
             (let [r (vary-meta (vary-meta (Weird. 4) assoc :a 1) assoc :b 2)]
               (pr-str [(r) (meta r)]))",
        ),
        (
            "js/Function constructor target",
            "(let [r (vary-meta (js/Function. \"return 9\") assoc :a 1)]
               (pr-str [(r) (meta r)]))",
        ),
        (
            "reader metadata on fn literal alongside vary-meta",
            "(let [f ^{:a 1} (fn [] 3)
                   v (vary-meta [1] assoc :b 2)]
               (pr-str [(f) (meta f) (meta v)]))",
        ),
        (
            "parameter mutated through js-arguments after implements? guard",
            "(defn evil [a] (aset a 0 (fn [] 8)))
             (defn dm [v]
               (if (implements? IWithMeta v)
                 (do (evil (js-arguments))
                     (vary-meta v assoc :o 1))
                 :no))
             (let [r (dm [1])]
               (pr-str [(r) (meta r)]))",
        ),
    ] {
        let adv = check_levels(label, source);
        assert!(
            unit_names(&adv).contains(&"varyMeta"),
            "{label}: expected `varyMeta` to stay:\n{}",
            adv.retention()
        );
    }

    // 5. Lazy-chunk build: `dm` (with `implements? IWithMeta` param and
    //    `vary-meta`, invoked on `fn`, multimethod, `js/Math.max`, and `[1]`)
    //    lives in a lazy chunk loaded via `light.lazy/loadable`. Both runtime
    //    retention and emitted chunk execution match `None` and drop `withMeta`
    //    / `fnWithMeta` / `MetaFnCell` / `varyMeta` / `apply`.
    {
        use light_cljs::analyzer::AnalysisOptions;
        use light_cljs::compiler::{EntryRecorders, analyze_namespace_entry_recorded};

        let dir = TempDir::new("cljs-1204-lazy-chunk");
        let src = dir.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::write(
            src.join("worker.cljs"),
            "(ns worker)
             (defmulti mm (fn [x] x))
             (defn dm [v] (if (implements? IWithMeta v) (vary-meta v assoc :o 1) :no))
             (defn run [] (pr-str (dm (fn [] 1)) (dm mm) (dm js/Math.max) (meta (dm [1]))))",
        )
        .unwrap();
        fs::write(
            src.join("app.cljs"),
            "(ns app (:require [light.lazy :as lazy]))
             (def loader (lazy/loadable worker/run))
             (-> (lazy/load loader)
                 (.then (fn [f] (js/console.log (f)))))",
        )
        .unwrap();

        let mut host = MacroHost::new();
        let mut warnings = Vec::new();
        let (prog, _) = analyze_namespace_entry_recorded(
            "app",
            std::slice::from_ref(&src),
            &mut host,
            AnalysisOptions::default(),
            &mut warnings,
            EntryRecorders::default(),
        )
        .expect("analyze lazy app");

        let none_js =
            prepare_application(&prog, ApplicationOptions::new(OptimizationLevel::None)).emit_js();
        let adv = prepare_application(&prog, ApplicationOptions::new(OptimizationLevel::Advanced));
        let (chunks, report) = adv.emit_chunks_reported();
        let report = report.expect("chunked report");
        let chunk_units: Vec<&str> = report
            .chunks
            .iter()
            .flat_map(|chunk| chunk.units.iter())
            .map(|entry| manifest.unit(entry.unit).name)
            .collect();
        for forbidden in [
            "varyMeta",
            "withMeta",
            "fnWithMeta",
            "MetaFnCell",
            "apply",
            "applyDirect",
            "applyFixed",
        ] {
            assert!(
                !chunk_units.contains(&forbidden),
                "lazy-chunk build should drop `{forbidden}`:\n{report}"
            );
        }
        assert!(
            chunks.files.len() >= 2,
            "expected entry + lazy chunk, got {}",
            chunks.files.len()
        );
        let out_dir = dir.join("out");
        fs::create_dir_all(&out_dir).unwrap();
        fs::write(out_dir.join("package.json"), r#"{"type":"module"}"#).unwrap();
        for file in &chunks.files {
            fs::write(out_dir.join(&file.name), &file.source).unwrap();
        }
        let none_out = execute(&none_js);
        let entry_path = out_dir.join(&chunks.files[0].name);
        let chunk_run = std::process::Command::new("node")
            .arg(&entry_path)
            .output()
            .expect("node runs chunk entry");
        assert!(
            chunk_run.status.success(),
            "chunk entry failed: {}",
            String::from_utf8_lossy(&chunk_run.stderr)
        );
        let chunk_out = String::from_utf8_lossy(&chunk_run.stdout).into_owned();
        assert_eq!(chunk_out, ":no :no :no {:o 1}\n");
        assert_eq!(chunk_out, none_out);
    }
}

#[test]
fn re_frame_200k_advanced_lowerings_and_mask_only_predicates() {
    // 1. Mask-only predicates, satisfies?/implements?, alength, true?/false?,
    //    boolean, nthProtocolSite2, updateSite3/4 (preserving .call getter
    //    order), reduceSite3, and 5-arg assoc staying on rt$assoc.
    let source = r#"
(deftype Box [v]
  IDeref (-deref [_] v))
(defrecord Rec [a])
(def global-v 42)
(defn run [x b arr]
  (let [r (Rec. 1)
        bx (Box. 7)
        at (atom 3)
        rf (reify IDeref (-deref [_] 9))
        dl (delay 11)
        vo (volatile! 13)
        rd (reduced 15)
        q (conj cljs.core/PersistentQueue.EMPTY :q1 :q2)
        it (seq (.values #js [10 20]))
        rng (chunk-first (seq (range 5)))
        preds [(coll? x) (seq? x) (list? x) (sequential? x) (vector? x)
               (map? x) (set? x) (record? x)
               (satisfies? ICollection x) (implements? ICollection x)
               (satisfies? ISeq it) (implements? ISeq it)
               (satisfies? ISeq rng) (implements? ISeq rng)
               (satisfies? ISeq q) (implements? IList (list 1))
               (satisfies? ISequential [1]) (implements? IVector [1])
               (satisfies? IMap r) (implements? IRecord r)
               (satisfies? ISet #{1})
               (satisfies? IDeref bx) (implements? IDeref bx)
               (satisfies? IDeref at) (implements? IDeref at)
               (satisfies? IDeref #'global-v) (implements? IDeref #'global-v)
               (satisfies? IDeref rf) (implements? IDeref rf)
               (satisfies? IDeref dl) (satisfies? IDeref vo)
               (satisfies? IDeref rd) (satisfies? IDeref :not-deref)
               (true? b) (false? b) (boolean (true? b)) (alength arr)
               (reduce + 0 [1 2 3 4])
               (-nth [10 20 30] 1)
               (assoc [1 2 3] 0 9 2 8)
               (update {:k 1} :k inc)
               (update {:k 1} :k + 5)]]
    preds))
(let [log (atom [])
      cm (reify
           ILookup
           (-lookup [_ k] (swap! log conj [:lookup k]) 5)
           (-lookup [_ k _] (swap! log conj [:lookup k]) 5)
           IAssociative
           (-assoc [_ k v] (swap! log conj [:assoc k v]) {k v})
           (-contains-key? [_ _] true))
      f (fn [old extra] (+ old extra))
      _ (js/Object.defineProperty f "call"
          #js {:configurable true
               :get (fn []
                      (swap! log conj :call-getter)
                      (fn [_ old extra] (* old extra)))})
      u3 (update cm :a (let [g (fn [old] (+ old 1))]
                         (js/Object.defineProperty g "call"
                           #js {:configurable true
                                :get (fn []
                                       (swap! log conj :call-getter-3)
                                       (fn [_ old] (+ old 10)))})
                         g))
      u4 (update cm :b f 3)]
  (clj->js [(run {:a 1} true #js [1 2 3])
            (run [1 2] false #js [])
            (run (list 1) nil #js [9])
            u3 u4 @log]))
"#;
    let out = json_at_every_level(source);
    assert!(
        out.contains("[\"lookup\",\"a\"],\"call-getter-3\""),
        "expected lookup before .call getter in updateSite3: {out}"
    );
    assert!(
        out.contains("[\"lookup\",\"b\"],\"call-getter\""),
        "expected lookup before .call getter in updateSite4: {out}"
    );

    let prog = program(source);
    let adv_js = prepare_application(&prog, readable(OptimizationLevel::Advanced)).emit_js();
    for expected in [
        "rt$isCollSite(",
        "rt$isSeqSite(",
        "rt$isListSite(",
        "rt$isSequentialSite(",
        "rt$isVectorSite(",
        "rt$isMapSite(",
        "rt$isSetSite(",
        "rt$isRecordSite(",
        "rt$isDerefSite(",
        "rt$nthProtocolSite2(",
        "rt$updateSite3(",
        "rt$updateSite4(",
        "rt$reduceSite3(",
    ] {
        assert!(
            adv_js.contains(expected),
            "expected `{expected}` in advanced output"
        );
    }
    assert!(
        !adv_js.contains("assocSite5"),
        "5-arg assoc must not emit assocSite5"
    );
}

#[test]
fn extend_type_disables_only_extended_mask_only_predicate() {
    let source = r#"
(deftype Custom [v])
(extend-type Custom
  IMap
  (-dissoc [this _] this))
(defn check [x]
  [(map? x) (satisfies? IMap x) (implements? IMap x)
   (vector? x) (satisfies? IVector x)])
(clj->js [(check (Custom. 1)) (check {:a 1}) (check [1 2])])
"#;
    let out = json_at_every_level(source);
    assert_eq!(
        out,
        "[[true,true,true,false,false],[true,true,true,false,false],[false,false,false,true,true]]\n"
    );
    let prog = program(source);
    let adv_js = prepare_application(&prog, readable(OptimizationLevel::Advanced)).emit_js();
    assert!(
        !adv_js.contains("rt$isMapSite("),
        "extended IMap must not lower to isMapSite"
    );
    assert!(
        adv_js.contains("rt$isVectorSite("),
        "unextended IVector should still lower to isVectorSite"
    );
}

#[test]
fn callbacks_can_extend_sequence_protocols_between_steps() {
    // Only sliced builds can assume the core protocol tables have not escaped.
    for (source, expected) in [
        (
            r#"(reduce (fn [n x]
                      (when (= x 1) (extend-type List INext (-next [_] nil)))
                      (inc n)) 0 (list 1 2 3))"#,
            "1",
        ),
        (
            r#"(reduce (fn [n x]
                      (when (= x 2) (extend-type ChunkedCons INext (-next [s] (list (first s)))))
                      (+ n x)) 0 (chunk-cons (array-chunk #js [1 2 3]) nil))"#,
            "5",
        ),
        (
            r#"(reduce (fn [n x]
                      (when (= x 1) (extend-type ArrayChunk ICounted (-count [_] 1)))
                      (+ n x)) 0 (chunk-cons (array-chunk #js [1 2 3]) (list 4)))"#,
            "5",
        ),
        (
            r#"(let [p (every-pred (constantly false))]
              (extend-type List ISeq (-first [_] (constantly true)))
              (p 1))"#,
            "true",
        ),
    ] {
        assert_eq!(json_at_every_level(source).trim(), expected, "{source}");
    }
}

#[test]
fn escaped_protocol_table_stays_live_for_predicates() {
    let source = r#"
      (defn check [x] (array (map? x) (satisfies? IMap x) (implements? IMap x)))
      (let [x #js {} before (check x)]
        (aset IMap "object" true)
        (array before (check x)))"#;
    assert_eq!(
        json_at_every_level(source).trim(),
        "[[false,false,false],[true,true,false]]"
    );
}

#[test]
fn reduce_site_preserves_reducer_lookup_for_nil() {
    let source = r#"
      (defn run [coll]
        (let [calls (atom 0)
              rf (fn [a b] (+ a b))]
          (js/Object.defineProperty rf "call"
            #js {:get (fn [] (swap! calls inc) nil)})
          (array (reduce rf 42 coll) @calls)))
      (run nil)"#;
    assert_eq!(json_at_every_level(source).trim(), "[42,1]");
}
