//! Compiles and runs every snippet in `docs/porting.md`, asserting exact
//! stdout, warnings, and error messages so the porting guide stays true to the
//! compiler.

use crate::optimization::execute;
use crate::temp_dir::TempDir;
use std::fs;
use std::path::Path;
use std::process::Command;

fn write_files(prefix: &str, files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new(prefix);
    for (rel, content) in files {
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }
    dir
}

fn run_compile(roots: &[&Path], entry: &str, extra_args: &[&str]) -> (bool, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_light-cljs"));
    cmd.args(["compile", "--no-cache", "--entry", entry]);
    for root in roots {
        cmd.arg("--source-paths").arg(root);
    }
    cmd.args(extra_args);
    let output = cmd.output().unwrap();
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// Pattern 1: Macros moved from `foo.clj` to `foo.cljc` beside `foo.cljs`.
#[test]
fn pattern_1_macros_in_cljc_beside_cljs() {
    let root = write_files(
        "porting-p1",
        &[
            (
                "demo/greet.cljc",
                r#"(ns demo.greet)

#?(:clj
   (defmacro banner [who]
     `(demo.greet/shout ~(format "Hello, %s!" who)))
   :lcljs
   (defmacro banner [who]
     `(shout ~(str "Hello, " who "!"))))
"#,
            ),
            (
                "demo/greet.cljs",
                r#"(ns demo.greet)

(defn shout [s]
  (.toUpperCase s))
"#,
            ),
            (
                "demo/main.cljs",
                r#"(ns demo.main
  (:require [demo.greet :refer [banner]]))

(js/console.log (banner "world"))
"#,
            ),
        ],
    );
    let (ok, js, stderr) = run_compile(&[root.path()], "demo.main", &["--warnings"]);
    assert!(ok && stderr.is_empty(), "compile failed: {stderr}");
    assert_eq!(execute(&js).trim(), "HELLO, WORLD!");
}

/// Pattern 2: Macros in `#?(:clj (defmacro ...))` inside a single `.cljc` file,
/// plus the unreachable `:lcljs` branch warning when placed after `:cljs`.
#[test]
fn pattern_2_macros_in_cljc_and_unreachable_branch_warning() {
    let root = write_files(
        "porting-p2",
        &[
            (
                "demo/macros.cljc",
                r#"(ns demo.macros)

#?(:clj
   (defmacro twice [x]
     `(let [v# ~x] (+ v# v#)))
   :lcljs
   (defmacro twice [x]
     `(let [v# ~x] (+ v# v#))))

(defn scale [x]
  (twice x))
"#,
            ),
            (
                "demo/main.cljs",
                r#"(ns demo.main
  (:require [demo.macros :as m]))

(js/console.log (m/scale 21))
"#,
            ),
        ],
    );
    let (ok, js, stderr) = run_compile(&[root.path()], "demo.main", &["--warnings"]);
    assert!(ok && stderr.is_empty(), "compile failed: {stderr}");
    assert_eq!(execute(&js).trim(), "42");

    // Unreachable `:lcljs` branch after `:cljs` emits a located warning.
    let warn_root = write_files(
        "porting-p2-warn",
        &[(
            "demo/bad_order.cljc",
            "(ns demo.bad-order)\n(js/console.log #?(:cljs \"cljs\" :lcljs \"light-cljs\"))\n",
        )],
    );
    let (ok, js, stderr) = run_compile(&[warn_root.path()], "demo.bad-order", &["--warnings"]);
    assert!(ok, "compile failed: {stderr}");
    assert_eq!(execute(&js).trim(), "cljs");
    let canonical = fs::canonicalize(warn_root.join("demo/bad_order.cljc")).unwrap();
    assert_eq!(
        stderr.trim(),
        format!(
            "WARNING: {}:2:33: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 52..58)",
            canonical.display()
        )
    );
}

/// Pattern 3: Replacing `(:require-macros ...)` in a `.cljs` file using either
/// a sibling `.lcljs` file (Option A) or a `.cljc` file with `:lcljs` before
/// `:cljs` (Option B).
#[test]
fn pattern_3_require_macros_alternatives() {
    // Option A: `demo/use.lcljs` overrides `demo/use.cljs` (which keeps
    // `:require-macros` for upstream ClojureScript and is never read here).
    let root_a = write_files(
        "porting-p3-a",
        &[
            (
                "demo/m.cljc",
                "(ns demo.m)\n(defmacro wrap [x] `(str \"[\" ~x \"]\"))\n",
            ),
            (
                "demo/use.cljs",
                "(ns demo.use\n  (:require-macros [demo.m :refer [wrap]]))\n(js/console.log (wrap \"upstream\"))\n",
            ),
            (
                "demo/use.lcljs",
                "(ns demo.use\n  (:require [demo.m :refer [wrap]]))\n(js/console.log (wrap \"light-cljs\"))\n",
            ),
        ],
    );
    let (ok, js, stderr) = run_compile(&[root_a.path()], "demo.use", &["--warnings"]);
    assert!(ok && stderr.is_empty(), "Option A failed: {stderr}");
    assert_eq!(execute(&js).trim(), "[light-cljs]");

    // Option B: Convert to `.cljc` and put `:lcljs` before `:cljs`.
    let root_b = write_files(
        "porting-p3-b",
        &[
            (
                "demo/m.cljc",
                "(ns demo.m)\n(defmacro wrap [x] `(str \"[\" ~x \"]\"))\n",
            ),
            (
                "demo/use.cljc",
                r#"(ns demo.use
  #?(:lcljs (:require [demo.m :refer [wrap]])
     :cljs (:require-macros [demo.m :refer [wrap]])))

(js/console.log (wrap "portable"))
"#,
            ),
        ],
    );
    let (ok, js, stderr) = run_compile(&[root_b.path()], "demo.use", &["--warnings"]);
    assert!(ok && stderr.is_empty(), "Option B failed: {stderr}");
    assert_eq!(execute(&js).trim(), "[portable]");
}

/// Pattern 4: Replacing Google Closure Library calls per form (`:lcljs` branch)
/// or for a whole file (`.lcljs`).
#[test]
fn pattern_4_closure_library_replacements() {
    // Per form in `.cljc`: `:lcljs` before `:cljs`.
    let root_form = write_files(
        "porting-p4-form",
        &[(
            "demo/pad.cljc",
            r#"(ns demo.pad
  #?(:lcljs (:require)
     :cljs (:require [goog.string :as gstring]
                     [goog.string.format])))

(defn pad2 [n]
  #?(:clj (format "%02d" n)
     :lcljs (.padStart (str n) 2 "0")
     :cljs (gstring/format "%02d" n)))

(js/console.log (str (pad2 7) ":" (pad2 42)))
"#,
        )],
    );
    let (ok, js, stderr) = run_compile(&[root_form.path()], "demo.pad", &["--warnings"]);
    assert!(ok && stderr.is_empty(), "Per-form failed: {stderr}");
    assert_eq!(execute(&js).trim(), "07:42");

    // Whole file: `demo/encode.lcljs` beside `demo/encode.cljs`.
    let root_file = write_files(
        "porting-p4-file",
        &[
            (
                "demo/encode.cljs",
                r#"(ns demo.encode
  (:require [goog.crypt.base64 :as b64]))

(defn encode [s]
  (b64/encodeString s))
"#,
            ),
            (
                "demo/encode.lcljs",
                r#"(ns demo.encode)

(defn encode [s]
  (js/btoa s))
"#,
            ),
            (
                "demo/main.cljs",
                r#"(ns demo.main
  (:require [demo.encode :as enc]))

(js/console.log (enc/encode "hi"))
"#,
            ),
        ],
    );
    let (ok, js, stderr) = run_compile(&[root_file.path()], "demo.main", &["--warnings"]);
    assert!(ok && stderr.is_empty(), "Whole-file failed: {stderr}");
    assert_eq!(execute(&js).trim(), "aGk=");
}

/// Pattern 5 supplement: a `.lcljs` override in an `overrides` root still pairs
/// with a `.cljc` compile-time half in the `vendor` root.
#[test]
fn pattern_5_lcljs_override_pairs_with_vendor_cljc_compile_half() {
    let dir = TempDir::new("porting-p5-pair");
    let overrides = dir.join("overrides");
    let vendor = dir.join("vendor");
    let src = dir.join("src");
    fs::create_dir_all(overrides.join("vendor")).unwrap();
    fs::create_dir_all(vendor.join("vendor")).unwrap();
    fs::create_dir_all(src.join("app")).unwrap();

    fs::write(
        vendor.join("vendor/lib.cljc"),
        "(ns vendor.lib)\n(defmacro label [x] `(wrap ~x))\n",
    )
    .unwrap();
    fs::write(
        vendor.join("vendor/lib.cljs"),
        "(ns vendor.lib (:require-macros [vendor.lib]))\n(defn wrap [x] (str \"upstream:\" x))\n",
    )
    .unwrap();
    fs::write(
        overrides.join("vendor/lib.lcljs"),
        "(ns vendor.lib)\n(defn wrap [x] (str \"override:\" x))\n",
    )
    .unwrap();
    fs::write(
        src.join("app/main.cljs"),
        "(ns app.main (:require [vendor.lib :refer [label]]))\n(js/console.log (label \"ok\"))\n",
    )
    .unwrap();

    let (ok, js, stderr) = run_compile(
        &[src.as_path(), overrides.as_path(), vendor.as_path()],
        "app.main",
        &["--warnings"],
    );
    assert!(ok && stderr.is_empty(), "Override pair failed: {stderr}");
    assert_eq!(execute(&js).trim(), "override:ok");
}

/// Common pitfalls: exact error messages for duplicate definitions across
/// halves, cross-half alias conflicts, ambiguous roots, and retired
/// `:require-macros`.
#[test]
fn common_pitfalls_errors() {
    // 1. Definition in both halves.
    let dup = write_files(
        "porting-err-dup",
        &[
            ("demo/dup.cljc", "(ns demo.dup)\n(def x 1)\n"),
            ("demo/dup.cljs", "(ns demo.dup)\n(def x 2)\n"),
        ],
    );
    let (ok, _, stderr) = run_compile(&[dup.path()], "demo.dup", &[]);
    assert!(!ok);
    assert!(
        stderr.contains("demo.dup/x is defined in both halves:"),
        "{stderr}"
    );
    assert!(
        stderr.contains("demo/dup.cljc:2:6") && stderr.contains("demo/dup.cljs:2:6"),
        "{stderr}"
    );

    // 1b. Macro in compile-time half and ordinary Var of the same name in
    // runtime half.
    let kind_conflict = write_files(
        "porting-err-kind",
        &[
            ("demo/kind.cljc", "(ns demo.kind)\n(defmacro thing [x] x)\n"),
            ("demo/kind.cljs", "(ns demo.kind)\n(def thing 1)\n"),
        ],
    );
    let (ok, _, stderr) = run_compile(&[kind_conflict.path()], "demo.kind", &[]);
    assert!(!ok);
    assert!(
        stderr.contains("binding demo.kind/thing cannot change between an ordinary Var and a compile-time macro; use distinct names for the two phases"),
        "{stderr}"
    );

    // 2. Alias conflict across halves.
    let alias = write_files(
        "porting-err-alias",
        &[
            ("demo/a.cljs", "(ns demo.a)\n(def v 1)\n"),
            ("demo/b.cljs", "(ns demo.b)\n(def v 2)\n"),
            (
                "demo/conflict.cljc",
                "(ns demo.conflict (:require [demo.a :as dep]))\n",
            ),
            (
                "demo/conflict.cljs",
                "(ns demo.conflict (:require [demo.b :as dep]))\n",
            ),
        ],
    );
    let (ok, _, stderr) = run_compile(&[alias.path()], "demo.conflict", &[]);
    assert!(!ok);
    assert!(
        stderr.contains("conflicting namespace alias dep: bound to demo.a at")
            && stderr.contains("demo/conflict.cljc:1:41 and to demo.b at")
            && stderr.contains("demo/conflict.cljs:1:41"),
        "{stderr}"
    );

    // 3. Ambiguous namespace when two roots both hold `.cljs`.
    let ambig_a = write_files(
        "porting-err-ambig-a",
        &[("demo/dup.cljs", "(ns demo.dup)\n")],
    );
    let ambig_b = write_files(
        "porting-err-ambig-b",
        &[("demo/dup.cljs", "(ns demo.dup)\n")],
    );
    let (ok, _, stderr) = run_compile(&[ambig_a.path(), ambig_b.path()], "demo.dup", &[]);
    assert!(!ok);
    assert!(stderr.contains("ambiguous namespace demo.dup:"), "{stderr}");

    // 4. Retired `:require-macros`.
    let req_m = write_files(
        "porting-err-req-macros",
        &[(
            "demo/legacy.cljs",
            "(ns demo.legacy (:require-macros [demo.m]))\n",
        )],
    );
    let (ok, _, stderr) = run_compile(&[req_m.path()], "demo.legacy", &[]);
    assert!(!ok);
    assert!(
        stderr.contains(":require-macros is retired; import macros and functions with ordinary :require from .lcljs/.cljs/.cljc sources"),
        "{stderr}"
    );

    // 5. `.clj` files are never read (macros in a sibling `.clj` are unseen).
    let clj_only = write_files(
        "porting-err-clj",
        &[
            (
                "demo/only_clj.clj",
                "(ns demo.only-clj)\n(defmacro m [] 1)\n",
            ),
            (
                "demo/only_clj.cljs",
                "(ns demo.only-clj)\n(defn run [] (m))\n",
            ),
        ],
    );
    let (ok, _, stderr) = run_compile(&[clj_only.path()], "demo.only-clj", &[]);
    assert!(!ok);
    assert!(stderr.contains("unresolved symbol: m"), "{stderr}");
}
