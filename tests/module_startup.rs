//! Public contracts of a module, independently of expression evaluation.
use std::{fs, path::PathBuf, process::Command};

struct Project(PathBuf);
impl Project {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("light-module-{name}-{}", std::process::id()));
        fs::create_dir_all(root.join("src/demo")).unwrap();
        Self(root)
    }
    fn write(&self, name: &str, source: &str) {
        fs::write(self.0.join(name), source).unwrap();
    }
    fn run(&self, exe: &str, args: &[&str]) -> String {
        let output = Command::new(exe)
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{exe} {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }
    fn build(&self, args: &[&str]) -> String {
        self.run(env!("CARGO_BIN_EXE_light-cljs"), args)
    }
    fn node(&self, source: &str) -> String {
        self.run("node", &["--input-type=module", "-e", source])
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn module_roots_are_independent_of_source_order_and_cache_state() {
    let p = Project::new("roots");
    p.write(
        "light-cljs.edn",
        r#"{:source-paths ["src"]
      :builds {:app {:target :esm :output-dir "out"
        :modules {:main {:entries [demo.setup demo.extra]
                         :init-fn demo.app/init
                         :exports {sum demo.api/add default demo.api/add}}}}}}"#,
    );
    p.write(
        "src/demo/setup.cljs",
        "(ns demo.setup) (js/console.log \"setup\")",
    );
    p.write(
        "src/demo/extra.cljs",
        "(ns demo.extra) (js/console.log \"extra\")",
    );
    p.write(
        "src/demo/api.cljs",
        "(ns demo.api) (defn add [a b] (+ a b))",
    );
    for reverse in [false, true] {
        let mut forms = [
            "(defn init [] (js/console.log \"init\") (fn [] (js/console.log \"NEVER\")))",
            "(defn dead [x] (js/console.log \"UNUSED_TRAILING\" x))",
        ];
        if reverse {
            forms.reverse();
        }
        p.write(
            "src/demo/app.cljs",
            &format!(
                "(ns demo.app (:require [demo.setup])) (def effect (js/console.log \"effect\")) {}",
                forms.join("\n")
            ),
        );
        for (command, file) in [("compile", "index.mjs"), ("release", "demo.setup.js")] {
            for uncached in [true, false, false] {
                let mut args = vec![command, "app"];
                if uncached {
                    args.push("--no-cache");
                }
                p.build(&args);
                let output=p.node(&format!("import add, {{sum}} from './out/{file}'; await import('./out/{file}'); console.log(add(1,2),sum(2,3))"));
                assert_eq!(output, "setup\nextra\neffect\ninit\n3 5\n");
                if command == "release" {
                    assert!(
                        !fs::read_to_string(p.0.join("out/demo.setup.js"))
                            .unwrap()
                            .contains("UNUSED_TRAILING")
                    );
                }
            }
        }
    }
}

#[test]
fn no_implicit_start_or_export_and_plan_changes_invalidate_output() {
    let p = Project::new("plan");
    p.write(
        "src/demo/app.cljs",
        r#"(ns demo.app)
        (js/console.log "loaded")
        (defn first-call [] (js/console.log "first"))
        (defn second-call [] (js/console.log "second"))
        (defn add [x y] (js/console.log "UNUSED_TRAILING") (+ x y))"#,
    );
    for (flags, expected) in [
        (vec![], "loaded\n\n"),
        (
            vec!["--init-fn", "demo.app/first-call"],
            "loaded\nfirst\n\n",
        ),
        (
            vec![
                "--init-fn",
                "demo.app/second-call",
                "--export",
                "run=demo.app/first-call",
            ],
            "loaded\nsecond\nrun\n",
        ),
        (
            vec!["--export", "default=demo.app/first-call"],
            "loaded\ndefault\n",
        ),
    ] {
        let mut args = vec![
            "release",
            "--source-paths",
            "src",
            "--entry",
            "demo.app",
            "--esm",
        ];
        args.extend(flags);
        let js = p.build(&args);
        assert!(!js.contains("UNUSED_TRAILING"));
        p.write("app.mjs", &js);
        assert_eq!(
            p.node("import * as app from './app.mjs';console.log(Object.keys(app).join(','))"),
            expected
        );
    }
    p.build(&[
        "compile",
        "--source-paths",
        "src",
        "--entry",
        "demo.app",
        "--out-dir",
        "dev",
    ]);
    assert_eq!(
        p.node("import './dev/index.js';console.log(await globalThis.__lightDevLoaded)"),
        "loaded\nundefined\n"
    );
}

#[test]
fn public_names_can_overlap_private_chunk_bindings() {
    let p = Project::new("split");
    let sources = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/features");
    for level in ["none", "prepare", "advanced"] {
        p.build(&[
            "release",
            "--source-paths",
            sources,
            "--out-dir",
            "split",
            "--optimize",
            level,
            "--export",
            "a=app.main/start",
            "--export",
            "b=app.main/start",
            "--export",
            "g1=app.main/start",
        ]);
        let out = p.node("import {a,b,g1} from './split/app.main.js'; console.log(a === b && b === g1); await a()");
        assert!(
            out.starts_with("menu: Editor | Reports\ntrue\n"),
            "{level} {out}"
        );
        assert!(
            out.contains("editor:") && out.contains("reports:"),
            "{level} {out}"
        );
    }
}

#[test]
fn malformed_or_unresolved_roots_are_build_errors() {
    let p = Project::new("invalid");
    p.write(
        "src/demo/app.cljs",
        "(ns demo.app) (defn add [x y] (+ x y)) (def value 1)",
    );
    for (args, diagnostic) in [
        (vec!["--init-fn", "add"], "qualified"),
        (vec!["--init-fn", "demo.app/add"], "zero arguments"),
        (vec!["--init-fn", "demo.app/value"], "zero arguments"),
        (vec!["--export", "sum=demo.app/missing"], "not defined"),
        (vec!["--export", "bad-name=demo.app/add"], "invalid export"),
        (
            vec![
                "--export",
                "sum=demo.app/add",
                "--export",
                "sum=demo.app/value",
            ],
            "duplicate export",
        ),
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .current_dir(&p.0)
            .args(["release", "--source-paths", "src", "--esm"])
            .args(&args)
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success() && result.stdout.is_empty() && error.contains(diagnostic),
            "{args:?}: {error}"
        );
    }
}

#[test]
fn reloaded_units_refresh_dev_exports_without_restarting() {
    let p = Project::new("reload");
    p.write("package.json", r#"{"type":"module"}"#);
    let args = [
        "compile",
        "--source-paths",
        "src",
        "--out-dir",
        "dev",
        "--init-fn",
        "demo.app/init",
        "--export",
        "getCount=demo.app/read-count",
    ];
    for n in [1, 2] {
        p.write(
            "src/demo/app.cljs",
            &format!(
                r#"(ns demo.app)
          (defonce state (atom 0))
          (defn init [] (js/console.log "init") (swap! state inc))
          (defn read-count [] (+ (* 10 @state) {n}))
          (defn ^:dev/after-load refresh [] (js/console.log "reload") (swap! state inc))"#
            ),
        );
        p.build(&args);
        if n == 1 {
            fs::copy(p.0.join("dev/demo.app.js"), p.0.join("dev/first.js")).unwrap();
        }
    }
    fs::rename(p.0.join("dev/demo.app.js"), p.0.join("dev/next.js")).unwrap();
    fs::rename(p.0.join("dev/first.js"), p.0.join("dev/demo.app.js")).unwrap();
    assert_eq!(
        p.node(
            r#"import {getCount} from './dev/index.mjs';
        console.log(getCount());
        await import('./dev/next.js');
        globalThis.__lightDev.roots['demo.app/refresh']();
        console.log(getCount());"#
        ),
        "init\n11\nreload\n22\n"
    );
    p.build(&[
        "compile",
        "--source-paths",
        "src",
        "--out-dir",
        "dev",
        "--entry",
        "demo.app",
    ]);
    assert!(!p.0.join("dev/index.mjs").exists());
}

#[test]
fn namespace_macros_see_statement_context_and_embedding_keeps_expression_values() {
    let p = Project::new("context");
    p.write(
        "src/demo/app.cljs",
        r#"(ns demo.app)
      (defmacro context [] (list 'js/console.log (str (:context &env))))
      (context)"#,
    );
    for jobs in ["1", "4", "1"] {
        let output = p.build(&[
            "compile",
            "--jobs",
            jobs,
            "--entry",
            "demo.app",
            "--source-paths",
            "src",
            "--esm",
        ]);
        p.write("statement.mjs", &output);
        assert_eq!(p.node("import './statement.mjs'"), ":statement\n");
    }
    p.write(
        "src/demo/app.cljs",
        "(ns demo.app) (defn add [x y] (+ x y)) (add 20 22)",
    );
    let js = light_cljs::compile_namespace("demo.app", &[p.0.join("src")]).unwrap();
    p.write("expression.mjs", &format!("console.log({js})"));
    assert_eq!(p.node("import './expression.mjs'"), "42\n");
}

#[test]
fn init_can_load_a_lazy_feature_and_an_explicit_export_makes_it_eager() {
    let p = Project::new("lazy-init");
    p.write(
        "src/demo/app.cljs",
        r#"(ns demo.app (:require [light.lazy :as lazy]))
        (def feature (lazy/loadable demo.feat/run))
        (defn init []
          (js/console.log "init" (lazy/loaded? feature))
          (.then (lazy/load feature) (fn [run] (run))))"#,
    );
    p.write(
        "src/demo/feat.cljs",
        r#"(ns demo.feat) (js/console.log "loaded") (defn run [] (js/console.log "done"))"#,
    );
    let mut flags = vec![
        "release",
        "--source-paths",
        "src",
        "--init-fn",
        "demo.app/init",
        "--out-dir",
        "out",
    ];
    p.build(&flags);
    assert_eq!(
        p.node("import './out/demo.app.js'"),
        "init false\nloaded\ndone\n"
    );
    flags.extend(["--export", "run=demo.feat/run"]);
    p.build(&flags);
    assert_eq!(
        p.node("import {run} from './out/demo.app.js'"),
        "loaded\ninit true\ndone\n"
    );
}
