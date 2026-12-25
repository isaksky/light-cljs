//! JavaScript package libspecs: registry lowering, bundler ES modules, the REPL
//! and diagnostics. Contract rows live in tests/fixtures/contracts.
use crate::json::Json;
use crate::temp_dir::TempDir;
#[cfg(light_native)]
use light_cljs::EvalOptions;
#[cfg(light_native)]
use light_cljs::EvalSession;
use light_cljs::analyzer::AnalysisOptions;
use light_cljs::compiler::{
    analyze_module, compile_namespace_esm, compile_namespace_with_warnings,
};
use light_cljs::{
    ApplicationOptions, MacroHost, OptimizationLevel, PACKAGE_REGISTRY, compile_namespace,
    prepare_application,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const ROOT: &str = "tests/fixtures/compiler-namespaces/npm-packages";

fn manifest(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn node() -> Command {
    Command::new(std::env::var_os("NODE").unwrap_or_else(|| "node".into()))
}

fn run_node(command: &mut Command) -> String {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// A temporary project directory, removed when the test ends.
struct Project(TempDir);
impl Project {
    fn new() -> Self {
        Self(TempDir::new("cljs-npm-packages"))
    }
    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

fn contract_rows(text: &str, prefix: &str) -> Vec<Json> {
    text.lines()
        .filter(|line| line.contains(&format!("\"id\":\"{prefix}")))
        .map(Json::parse)
        .collect()
}

#[test]
fn package_contract_cases_execute_against_a_host_registry() {
    let mut rows = contract_rows(
        include_str!("../fixtures/contracts/namespace-cases.jsonl"),
        "light-npm-package-",
    );
    assert_eq!(
        rows.len(),
        5,
        "alias, refer/rename, default, names, missing"
    );
    // The :require-global fixture shares the same js_refers bookkeeping.
    rows.extend(contract_rows(
        include_str!("../fixtures/contracts/namespace-cases.jsonl"),
        "cljs-namespace-completion-require-global",
    ));
    for row in rows {
        let id = row.get("id").str();
        let root = manifest(row.get("source_root").str());
        let entry = row.get("entry").str();
        let file = root.join(format!(
            "{}.cljs",
            entry.replace('.', "/").replace('-', "_")
        ));
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            row.get("source").str(),
            "{id}: row source must match {}",
            file.display()
        );
        let js = compile_namespace(entry, &[root]).unwrap_or_else(|e| panic!("{id}: {e}"));
        let export = row.get("export").str();
        assert_eq!(export, "run");
        let stdout = super::optimization::execute(&format!(
            "const run = {js};\nconst trace = [];\nconst value = run((x) => trace.push(x));\nconsole.log(JSON.stringify({{outcome: {{status: \"returned\", value}}, trace}}));"
        ));
        let (program_output, result) = stdout
            .trim_end()
            .rsplit_once('\n')
            .unwrap_or(("", stdout.trim_end()));
        let result = Json::parse(result);
        let expected = row.get("expected");
        assert_eq!(result.get("outcome"), expected.get("outcome"), "{id}");
        assert_eq!(result.get("trace"), expected.get("trace"), "{id}");
        assert_eq!(program_output, expected.get("stdout").str(), "{id}");
    }
}

#[test]
fn unbundled_output_reads_the_registry_at_each_use() {
    let root = manifest(ROOT);
    let js = compile_namespace("npm.alias", std::slice::from_ref(&root)).unwrap();
    assert!(
        js.starts_with("(() =>"),
        "plain output stays one expression"
    );
    assert!(!js.contains("export default"));
    assert!(js.contains(&format!("globalThis.{PACKAGE_REGISTRY};")));
    assert!(js.contains("pkg(\"react\")[\"createElement\"]"));
    assert!(js.contains("pkg(\"react\")[\"default\"][\"version\"]"));
    // The CLI writes the same bare expression without --esm.
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "compile",
            "--no-cache",
            "--entry",
            "npm.alias",
            "--source-paths",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert!(output.status.success());
    let script = String::from_utf8(output.stdout).unwrap();
    assert!(script.contains(&format!("globalThis.{PACKAGE_REGISTRY};")));
    assert!(!script.contains("export default"));
}

fn write_stub_packages(dir: &Project) {
    let package = |name: &str, extra: &str| {
        format!("{{\"name\": \"{name}\", \"type\": \"module\", \"main\": \"index.js\"{extra}}}")
    };
    dir.write("node_modules/react/package.json", &package("react", ""));
    dir.write(
        "node_modules/react/index.js",
        "export function createElement(tag) { return \"el:\" + tag; }\n\
         export function useState(value) { return \"state:\" + value; }\n\
         export function unusedExport() { return \"UNUSED_EXPORT_BODY\"; }\n",
    );
    dir.write(
        "node_modules/@scope/pkg/package.json",
        &package("@scope/pkg", ""),
    );
    dir.write(
        "node_modules/@scope/pkg/index.js",
        "export default function scoped(x) { return \"scoped:\" + x; }\n",
    );
    dir.write(
        "node_modules/lodash.debounce/package.json",
        &package("lodash.debounce", ""),
    );
    dir.write(
        "node_modules/lodash.debounce/index.js",
        "export const label = \"debounce-label\";\n",
    );
    dir.write(
        "node_modules/some-package/package.json",
        &package(
            "some-package",
            ", \"exports\": {\".\": \"./index.js\", \"./sub\": \"./sub.js\"}",
        ),
    );
    dir.write("node_modules/some-package/index.js", "export {};\n");
    dir.write(
        "node_modules/some-package/sub.js",
        "export function helper(x) { return 2 * x; }\n",
    );
}

/// The stub packages and only-in-removed-code, which npm.bundle imports at
/// `none`, where its unused definition stays.
fn write_bundle_packages(dir: &Project) {
    write_stub_packages(dir);
    dir.write(
        "node_modules/only-in-removed-code/package.json",
        "{\"name\": \"only-in-removed-code\", \"type\": \"module\", \"main\": \"index.js\"}",
    );
    dir.write(
        "node_modules/only-in-removed-code/index.js",
        "export function anything() { return 0; }\n",
    );
}

/// The packages the leading `import` lines of `module` name, in order.
fn imported_packages(module: &str) -> Vec<&str> {
    module
        .lines()
        .take_while(|line| line.starts_with("import"))
        .filter_map(|line| line.trim_end_matches(';').rsplit('"').nth(1))
        .filter(|specifier| !specifier.starts_with("./"))
        .collect()
}

#[test]
fn bundler_module_imports_only_surviving_package_references() {
    let root = manifest(ROOT);
    let plan = light_cljs::module::Module {
        exports: vec![("default".into(), "npm.bundle/line".into())],
        ..Default::default()
    };
    let program = analyze_module(
        &plan,
        std::slice::from_ref(&root),
        &mut MacroHost::new(),
        Default::default(),
        &mut Vec::new(),
    )
    .unwrap();
    let module = prepare_application(&program, ApplicationOptions::default()).emit_esm();
    let (imports, program) = module.split_once("export default ").unwrap();
    assert_eq!(
        imports,
        include_str!("../fixtures/compiler-namespaces/npm-packages/npm/bundle.imports.js"),
        "named imports, namespace fallback, default export and sanitized names"
    );
    assert!(program.starts_with("(() =>") && program.ends_with("})();\n"));
    for absent in [
        PACKAGE_REGISTRY,
        "pkg(",
        "host(\"react",
        "unusedExport",
        "only-in-removed-code",
        "anything",
    ] {
        assert!(
            !module.contains(absent),
            "unexpected {absent} in bundler output"
        );
    }
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "compile",
            "--no-cache",
            "--esm",
            "--export",
            "default=npm.bundle/line",
            "--source-paths",
        ])
        .arg(&root)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), module);

    // Module ordering loads every package before the program runs.
    let dir = Project::new();
    write_stub_packages(&dir);
    dir.write("bundle.mjs", &module);
    dir.write(
        "main.mjs",
        "import value from \"./bundle.mjs\";\nconsole.log(value);\n",
    );
    assert_eq!(
        run_node(node().arg(dir.0.join("main.mjs"))),
        "el:div state:1 scoped:2 debounce-label 42 false\n"
    );

    // Optional: a real bundler drops the unused export of a two-export package.
    let esbuild = std::env::var_os("ESBUILD").unwrap_or_else(|| "esbuild".into());
    let Ok(probe) = Command::new(&esbuild).arg("--version").output() else {
        eprintln!("esbuild unavailable; skipping export tree-shaking check");
        return;
    };
    if !probe.status.success() {
        eprintln!("esbuild unavailable; skipping export tree-shaking check");
        return;
    }
    let bundled = dir.0.join("out.js");
    let status = Command::new(&esbuild)
        .arg(dir.0.join("main.mjs"))
        .args(["--bundle", "--format=esm", "--log-level=warning"])
        .arg(format!("--outfile={}", bundled.display()))
        .current_dir(&dir.0)
        .status()
        .unwrap();
    assert!(status.success());
    let bundled = fs::read_to_string(bundled).unwrap();
    assert!(bundled.contains("\"el:\""));
    assert!(!bundled.contains("UNUSED_EXPORT_BODY"));
}

#[test]
fn bundler_modules_run_at_every_optimization_level() {
    let root = manifest(ROOT);
    let dir = Project::new();
    write_bundle_packages(&dir);
    for level in OptimizationLevel::ALL {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .args(["compile", "--no-cache", "--esm", "--optimize", level.name()])
            .args(["--export", "default=npm.bundle/line", "--source-paths"])
            .arg(&root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{level}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let module = String::from_utf8(output.stdout).unwrap();
        let program = analyze_module(
            &light_cljs::module::Module {
                exports: vec![("default".into(), "npm.bundle/line".into())],
                ..Default::default()
            },
            std::slice::from_ref(&root),
            &mut MacroHost::new(),
            AnalysisOptions::default(),
            &mut Vec::new(),
        )
        .unwrap();
        assert_eq!(
            module,
            prepare_application(&program, ApplicationOptions::new(level)).emit_esm(),
            "{level}: the CLI emits the library module"
        );
        // Only `none` keeps the unused definition and so imports its packages.
        assert_eq!(
            module.contains("from \"only-in-removed-code\""),
            level == OptimizationLevel::None,
            "{level}"
        );
        let name = format!("bundle-{level}.mjs");
        dir.write(&name, &module);
        dir.write(
            "main.mjs",
            &format!("import value from \"./{name}\";\nconsole.log(value);\n"),
        );
        assert_eq!(
            run_node(node().arg(dir.0.join("main.mjs"))),
            "el:div state:1 scoped:2 debounce-label 42 false\n",
            "{level}"
        );
    }
}

/// The chunked variant of the bundler module tests: npm.split loads
/// npm.bundle lazily, so with `--out-dir` npm.bundle's chunk imports the
/// packages its own `--esm` module imports at each level, and the startup
/// chunk imports none; the chunks run in Node to the module's line.
#[test]
fn bundler_chunks_import_packages_only_in_the_feature_chunk() {
    let root = manifest(ROOT);
    let dir = Project::new();
    write_bundle_packages(&dir);
    dir.write("package.json", "{\"type\": \"module\"}\n");
    let compile = |level: OptimizationLevel, entry: &str, output: &[&str]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
        if output.contains(&"--out-dir") {
            command.args(["release", "--no-elide-asserts", "--load-tests"]);
        } else {
            command.arg("compile");
        }
        let output = command
            .args([
                "--no-cache",
                "--optimize",
                level.name(),
                "--export",
                if entry == "npm.split" {
                    "default=npm.split/start"
                } else {
                    "default=npm.bundle/line"
                },
            ])
            .arg("--source-paths")
            .arg(&root)
            .args(output)
            .output()
            .unwrap();
        assert!(
            output.status.success() && output.stderr.is_empty(),
            "{level} {entry}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    };
    for level in OptimizationLevel::ALL {
        let module = compile(level, "npm.bundle", &["--esm"]);
        let out = dir.0.join(format!("split-{level}"));
        assert_eq!(
            compile(level, "npm.split", &["--out-dir", out.to_str().unwrap()]),
            ""
        );
        let mut files = fs::read_dir(&out)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        files.sort();
        assert_eq!(files, ["chunks.json", "npm.bundle.js", "npm.split.js"]);
        let feature = fs::read_to_string(out.join("npm.bundle.js")).unwrap();
        assert_eq!(
            imported_packages(&feature),
            imported_packages(&module),
            "{level}"
        );
        // Only `none` keeps the unused definition and so imports its packages.
        assert_eq!(
            imported_packages(&feature).contains(&"only-in-removed-code"),
            level == OptimizationLevel::None,
            "{level}"
        );
        let startup = fs::read_to_string(out.join("npm.split.js")).unwrap();
        assert_eq!(imported_packages(&startup), Vec::<&str>::new(), "{level}");
        assert!(
            startup.contains("import(\"./npm.bundle.js\")"),
            "{level}: the loadable imports the feature"
        );
        dir.write(
            "main.mjs",
            &format!(
                "import start from \"./split-{level}/npm.split.js\";\nconsole.log(await start());\n"
            ),
        );
        assert_eq!(
            run_node(node().arg(dir.0.join("main.mjs"))),
            "el:div state:1 scoped:2 debounce-label 42 false\n",
            "{level}"
        );
    }
}

#[test]
fn bundler_import_bindings_are_distinct_identifiers_for_similar_package_names() {
    let dir = Project::new();
    dir.write(
        "main.cljs",
        r#"(ns main (:require ["a-b" :refer [x] :rename {x one}] ["a_b" :refer [x] :rename {x two}]
                             ["a.b" :refer [x] :rename {x three}] ["a/b" :as four]
                             ["@a/b" :default five] ["ab$" :refer [x]]))
           [(one) (two) (three) (four/x) (five) (x)]"#,
    );
    let module = compile_namespace_esm("main", std::slice::from_ref(dir.0.path())).unwrap();
    let imports: Vec<_> = module
        .lines()
        .take_while(|l| l.starts_with("import"))
        .collect();
    assert_eq!(
        imports,
        [
            "import { x as $a_2db$x } from \"a-b\";",
            "import { x as $a_5fb$x } from \"a_b\";",
            "import { x as $a_2eb$x } from \"a.b\";",
            "import { x as $a_2fb$x } from \"a/b\";",
            "import { default as $_40a_2fb$default } from \"@a/b\";",
            "import { x as $ab_24$x } from \"ab$\";",
        ]
    );
}

#[test]
fn string_libspecs_without_bindings_warn_instead_of_failing() {
    let dir = Project::new();
    dir.write(
        "main.cljs",
        "(ns main (:require \"left-pad\" [\"@scope/side-effect\"]))\n(+ 1 2)",
    );
    let mut warnings = Vec::new();
    let js = compile_namespace_with_warnings(
        "main",
        std::slice::from_ref(dir.0.path()),
        AnalysisOptions::default(),
        &mut warnings,
    )
    .unwrap();
    assert!(!js.contains("pkg("));
    let kinds: Vec<_> = warnings.iter().map(|w| (w.kind, w.span.clone())).collect();
    assert_eq!(
        kinds,
        [
            ("package-require-no-effect", 19..29),
            ("package-require-no-effect", 31..51)
        ]
    );
    // The ESM host loads both packages for their effects.
    let module = compile_namespace_esm("main", std::slice::from_ref(dir.0.path())).unwrap();
    assert!(module.starts_with("import \"left-pad\";\nimport \"@scope/side-effect\";\n"));
    let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .args([
            "compile",
            "--warnings",
            "--no-cache",
            "--entry",
            "main",
            "--source-paths",
        ])
        .arg(dir.0.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("requiring JavaScript package \"left-pad\" without :as, :refer or :default has no effect; the host loads packages [package-require-no-effect]")
    );
}

#[test]
fn package_as_alias_is_reader_only() {
    let dir = Project::new();
    dir.write(
        "main.cljs",
        "(ns main (:require [\"@scope/pkg\" :as-alias p]))\n(str ::p/x)",
    );
    let mut warnings = Vec::new();
    let js = compile_namespace_with_warnings(
        "main",
        std::slice::from_ref(dir.0.path()),
        AnalysisOptions::default(),
        &mut warnings,
    )
    .unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(!js.contains("pkg("));
    dir.write("check.cjs", &format!("console.log({js});\n"));
    assert_eq!(
        run_node(node().arg(dir.0.join("check.cjs"))),
        ":@scope/pkg/x\n"
    );
    let module = compile_namespace_esm("main", std::slice::from_ref(dir.0.path())).unwrap();
    assert!(!module.contains("export default "));
}

#[test]
fn package_diagnostics_match_contract_probes() {
    let rows = contract_rows(
        include_str!("../fixtures/contracts/diagnostic-cases.jsonl"),
        "light-diagnostic-npm-package-specs",
    );
    let probes = rows[0].get("diagnostic").get("probes").items();
    assert!(probes.len() >= 10);
    for probe in probes {
        let id = probe.get("id").str();
        assert_eq!(probe.get("mode").str(), "ns");
        let entry = probe.get("entry").str();
        let dir = Project::new();
        dir.write(
            &format!("{}.cljs", entry.replace('.', "/")),
            probe.get("source").str(),
        );
        let local = probe.get("local");
        let detail = local.get("detail").str();
        let mut warnings = Vec::new();
        let result = compile_namespace_with_warnings(
            entry,
            std::slice::from_ref(dir.0.path()),
            AnalysisOptions::default(),
            &mut warnings,
        );
        match local.get("category").str() {
            "namespace-error" => {
                let error = result.expect_err(id);
                assert_eq!(error.message, detail, "{id}");
                assert!(error.path.unwrap().ends_with("bar.cljs"), "{id}");
            }
            "warning" => {
                result.unwrap_or_else(|e| panic!("{id}: {e}"));
                assert_eq!(warnings.len(), 1, "{id}: {warnings:?}");
                assert_eq!(warnings[0].kind, local.get("kind").str(), "{id}");
                assert_eq!(warnings[0].message, detail, "{id}");
            }
            other => panic!("{id}: unknown category {other}"),
        }
    }
}

#[cfg(light_native)]
fn printed(s: &mut EvalSession, source: &str) -> String {
    let value = s.eval_string(source).unwrap().value;
    let text = s.print(value).unwrap();
    s.release(value).unwrap();
    text
}

#[cfg(light_native)]
const PRELUDE: &str = r#"(set! js/lightCljsPackages
  (js-obj "react" (js-obj "createElement" (fn [tag] (str "el:" tag)) "default" :react-default)
          "@scope/pkg" (js-obj "default" (fn [x] (str "scoped:" x)))))"#;

#[cfg(light_native)]
#[test]
fn repl_requires_bind_packages_and_resolve_them_at_each_use() {
    let mut s = EvalSession::new(EvalOptions::default()).unwrap();
    printed(&mut s, PRELUDE);
    assert_eq!(
        printed(
            &mut s,
            r#"(require '["react" :as r :refer [createElement] :rename {createElement ce} :default React])"#
        ),
        "nil"
    );
    assert_eq!(printed(&mut s, "(r/createElement \"a\")"), "\"el:a\"");
    assert_eq!(printed(&mut s, "(ce \"b\")"), "\"el:b\"");
    assert_eq!(printed(&mut s, "React"), ":react-default");
    // Use sites read the registry, so a host replacement is visible to
    // functions compiled earlier.
    printed(&mut s, "(defn f [] (r/createElement \"c\"))");
    printed(
        &mut s,
        r#"(set! js/lightCljsPackages (js-obj "react" (js-obj "createElement" (fn [tag] (str "new:" tag)))))"#,
    );
    assert_eq!(printed(&mut s, "(f)"), "\"new:c\"");
    printed(&mut s, PRELUDE);
    assert_eq!(
        printed(
            &mut s,
            r#"(ns app.core (:require ["@scope/pkg" :default scoped])) (scoped 1)"#
        ),
        "\"scoped:1\""
    );
    assert_eq!(
        printed(
            &mut s,
            r#"(ns* (:require '["react" :as rx])) (rx/createElement "d")"#
        ),
        "\"el:d\""
    );
    printed(&mut s, r#"(require '["left-pad" :as left-pad])"#);
    let error = s.eval_string("(left-pad/default \"x\")").unwrap_err();
    assert!(
        error.message.contains(
            "JavaScript package \"left-pad\" is not provided by globalThis.lightCljsPackages"
        ),
        "{error}"
    );
    // A later interactive binding of the same name wins, as for namespace aliases.
    printed(&mut s, r#"(require '["@scope/pkg" :as r])"#);
    assert_eq!(printed(&mut s, "(r/default 2)"), "\"scoped:2\"");
    printed(&mut s, "(require '[clojure.string :as r])");
    assert_eq!(printed(&mut s, "(r/upper-case \"x\")"), "\"X\"");
}

#[cfg(light_native)]
#[test]
fn name_policy_checks_package_lookups_as_the_registry_global() {
    use light_cljs::compiler_data::Name;
    let mut s = EvalSession::new(EvalOptions {
        policy: light_cljs::eval_session::NamePolicy {
            deny: [Name::new(Some("js"), PACKAGE_REGISTRY)].into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .unwrap();
    printed(
        &mut s,
        r#"(require '["react" :as r :refer [createElement]])"#,
    );
    for source in ["(r/createElement \"a\")", "(createElement \"a\")", "r"] {
        let error = s.eval_string(source).unwrap_err();
        assert!(
            error
                .message
                .contains("name policy denies js/lightCljsPackages"),
            "{source}: {error}"
        );
    }
    // Other host globals keep their full-path policy names.
    assert_eq!(printed(&mut s, "(js/Math.abs -2)"), "2");
}

#[test]
fn side_effects_follow_libspec_order_and_stay_in_lazy_chunks() {
    let dir = Project::new();
    dir.write("package.json", r#"{"type":"module"}"#);
    for name in ["first", "middle", "last"] {
        dir.write(
            &format!("node_modules/{name}/package.json"),
            r#"{"type":"module","main":"index.js"}"#,
        );
        dir.write(
            &format!("node_modules/{name}/index.js"),
            &format!("console.log('{name}'); export const x = 42;"),
        );
    }
    dir.write(
        "demo/feature.cljs",
        r#"(ns demo.feature
      (:require "first" ["middle" :refer [x]] ["last"] ["first"] ["unused" :as unused]))
      (def value x) value"#,
    );
    dir.write(
        "demo/main.cljs",
        r#"(ns demo.main (:require [light.lazy :as lazy]))
      (def feature (lazy/loadable demo.feature/value))
      (defn load-feature [] (lazy/load feature))"#,
    );
    for level in OptimizationLevel::ALL {
        for (entry, args) in [
            ("demo.feature", ["--esm", "--warnings"]),
            ("demo.main", ["--out-dir", "out"]),
        ] {
            let result = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
                .current_dir(dir.0.path())
                .args([
                    "release",
                    "--export",
                    if entry == "demo.main" {
                        "default=demo.main/load-feature"
                    } else {
                        "default=demo.feature/value"
                    },
                    "--source-paths",
                    ".",
                    "--jobs",
                    "2",
                    "--optimize",
                    level.name(),
                ])
                .args(args)
                .output()
                .unwrap();
            assert!(
                result.status.success() && result.stderr.is_empty(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            if entry == "demo.feature" {
                dir.write("entry.mjs", &String::from_utf8(result.stdout).unwrap());
                assert_eq!(
                    run_node(node().arg(dir.0.join("entry.mjs"))),
                    "first\nmiddle\nlast\n"
                );
            } else {
                dir.write("run.mjs", "import load from './out/demo.main.js'; console.log('start'); console.log(await load());");
                assert_eq!(
                    run_node(node().arg(dir.0.join("run.mjs"))),
                    "start\nfirst\nmiddle\nlast\n42\n"
                );
            }
        }
    }
}

#[test]
fn package_bundling_in_dev_and_cached_releases() {
    let esbuild = std::env::var_os("ESBUILD").unwrap_or_else(|| "esbuild".into());
    if Command::new(&esbuild).arg("--version").output().is_err() {
        eprintln!("skipping optional esbuild integration");
        return;
    }
    let dir = Project::new();
    write_stub_packages(&dir);
    dir.write("package.json", r#"{"type":"module"}"#);
    dir.write(
        "demo/main.cljs",
        r#"(ns demo.main (:require ["react" :as r] "react/test.css"))
        (def element (r/createElement "div"))"#,
    );
    dir.write("node_modules/react/test.css", ".test { color: red }");
    dir.write("light-cljs.edn", r#"{:source-paths ["."] :builds
      {:app {:target :esm :bundler :esbuild :modules {:main {:exports {default demo.main/element}}} :output-dir "out"}}}"#);
    let printed = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(dir.0.path())
        .args(["compile", "app", "--print-config"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&printed.stdout).contains(":bundler :esbuild"));
    for mode in ["compile", "release", "release"] {
        let output = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
            .current_dir(dir.0.path())
            .env("ESBUILD", &esbuild)
            .args([mode, "app"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        if mode == "compile" {
            let index = fs::read_to_string(dir.0.join("out/index.js")).unwrap();
            assert!(index.contains("light-packages.mjs") && index.contains("light-packages.css"));
            assert!(dir.0.join("out/light-packages.css").is_file());
            dir.write("run.mjs", "import './out/light-packages.mjs'; console.log(lightCljsPackages.react.createElement('div'));");
        } else {
            assert!(dir.0.join("out/bundle/demo.main.css").is_file());
            dir.write(
                "run.mjs",
                "import value from './out/bundle/demo.main.js'; console.log(value);",
            );
        }
        assert_eq!(run_node(node().arg(dir.0.join("run.mjs"))), "el:div\n");
    }
}
