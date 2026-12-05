//! Bundled `clojure.core.protocols` and `clojure.datafy`:
//! standalone compilation without a source root, upstream `datafy_test.cljs`
//! conformance (3 tests, 6 assertions) under `light-cljs test` and at `none`,
//! `prepare`, and `advanced`, comprehensive protocol/default/built-in/metadata
//! coverage, and explicit `--source-paths` override (light-cljs-1193).
use crate::temp_dir::TempDir;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

fn light_cljs(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_light-cljs"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn stdout(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn write_file(root: &Path, path: &str, source: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, source).unwrap();
}

fn run_node(js: &str) -> String {
    crate::canonical_json::node_stdout(js)
}

fn datafy_fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/clojure-datafy")
}

fn run_upstream_datafy_suite_at_level(level: &str) {
    let dir = TempDir::new(&format!("clojure-datafy-upstream-{level}"));
    let runner_root = dir.join("runner");
    write_file(
        &runner_root,
        "clojure/datafy_conformance_runner.cljs",
        "(ns clojure.datafy-conformance-runner\n\
           (:require [cljs.test :as t]\n\
                     [clojure.datafy-test]))\n\
         (enable-console-print!)\n\
         (defmethod t/report [::t/default :end-run-tests] [m]\n\
           (prn :summary (dissoc m :type)))\n\
         (t/run-tests 'clojure.datafy-test)\n",
    );
    let fixture_root = datafy_fixture_root();
    let output = light_cljs(
        dir.path(),
        &[
            "compile",
            "--warnings",
            "--optimize",
            level,
            "--entry",
            "clojure.datafy-conformance-runner",
            "--source-paths",
            fixture_root.to_str().unwrap(),
            "--source-paths",
            runner_root.to_str().unwrap(),
            "--no-cache",
        ],
        "",
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.is_empty(),
        "--optimize {level} emitted unexpected stderr:\n{stderr}"
    );
    let js = stdout(output);
    let printed = run_node(&js);
    assert_eq!(
        printed,
        "\nTesting clojure.datafy-test\n\nRan 3 tests containing 6 assertions.\n\
         0 failures, 0 errors.\n:summary {:test 3, :pass 6, :fail 0, :error 0}\n",
        "--optimize {level} test output mismatch"
    );
}

#[test]
fn upstream_datafy_suite_passes_under_light_cljs_test() {
    let dir = TempDir::new("clojure-datafy-upstream-test-cmd");
    let fixture_root = datafy_fixture_root();
    let output = light_cljs(
        dir.path(),
        &[
            "test",
            "--source-paths",
            fixture_root.to_str().unwrap(),
            "--no-cache",
        ],
        "",
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.is_empty(),
        "light-cljs test emitted unexpected stderr:\n{stderr}"
    );
    let printed = stdout(output);
    assert_eq!(
        printed,
        "\nTesting clojure.datafy-test\n\nRan 3 tests containing 6 assertions.\n\
         0 failures, 0 errors.\n"
    );
}

#[test]
fn upstream_datafy_suite_passes_at_none() {
    run_upstream_datafy_suite_at_level("none");
}

#[test]
fn upstream_datafy_suite_passes_at_prepare() {
    run_upstream_datafy_suite_at_level("prepare");
}

#[test]
fn upstream_datafy_suite_passes_at_advanced() {
    run_upstream_datafy_suite_at_level("advanced");
}

#[test]
fn bundled_namespaces_compile_without_source_root_alone_and_together() {
    let dir = TempDir::new("clojure-datafy-standalone");
    let empty_root = dir.join("empty");
    fs::create_dir_all(&empty_root).unwrap();
    let empty_root_text = empty_root.to_str().unwrap();

    // Standalone scripts run with embedded V8 and no --source-paths: alone and together.
    let single_protocols = dir.join("only_protocols.cljs");
    fs::write(
        &single_protocols,
        "(ns single.only-protocols (:require [clojure.core.protocols :as p]))\n\
         [(p/datafy nil) (p/datafy 7) (p/nav {:a 1} :a 1)]",
    )
    .unwrap();
    let single_datafy = dir.join("only_datafy.cljs");
    fs::write(
        &single_datafy,
        "(ns single.only-datafy (:require [clojure.datafy :as d]))\n\
         [(d/datafy (atom 42)) (d/nav [10 20] 1 20)]",
    )
    .unwrap();
    let single_both = dir.join("both.cljs");
    fs::write(
        &single_both,
        "(ns single.both\n\
           (:require [clojure.core.protocols :as p]\n\
                     [clojure.datafy :as d]))\n\
         (defrecord Item [x]\n\
           p/Datafiable (datafy [_] {:x x})\n\
           p/Navigable (nav [_ k v] [k v]))\n\
         (let [it (->Item 9)\n\
               df (d/datafy it)]\n\
           [df (identical? (:clojure.datafy/obj (meta df)) it) (d/nav it :x 9)])",
    )
    .unwrap();

    let single_cases = [
        (single_protocols.to_str().unwrap(), "[nil 7 1]\n"),
        (single_datafy.to_str().unwrap(), "[[42] 20]\n"),
        (single_both.to_str().unwrap(), "[{:x 9} true [:x 9]]\n"),
    ];
    // Each bundled namespace compiles directly as --entry against an empty source root
    // (no source root providing either namespace) at every --optimize level.
    for level in ["none", "prepare", "advanced"] {
        for entry in ["clojure.core.protocols", "clojure.datafy"] {
            let output = light_cljs(
                dir.path(),
                &[
                    "compile",
                    "--warnings",
                    "--optimize",
                    level,
                    "--entry",
                    entry,
                    "--source-paths",
                    empty_root_text,
                    "--no-cache",
                ],
                "",
            );
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                stderr.is_empty(),
                "{entry} at {level} emitted unexpected stderr:\n{stderr}"
            );
            let js = stdout(output);
            assert_eq!(run_node(&js), "", "{entry} at {level} produced output");
        }
    }

    // Running standalone scripts with embedded V8 and no --source-paths.
    for (file, expected) in single_cases {
        let output = light_cljs(dir.path(), &[file], "");
        assert!(
            output.stderr.is_empty(),
            "script {file} emitted unexpected stderr:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(stdout(output), expected, "script {file}");
    }

    // Apps requiring protocols alone, datafy alone, and both together, with no
    // source root providing either bundled namespace.
    let app_root = dir.join("app");
    write_file(
        &app_root,
        "app/only_protocols.cljs",
        "(ns app.only-protocols (:require [clojure.core.protocols :as p]))\n\
         (js/console.log (pr-str [(p/datafy nil) (p/datafy 7) (p/nav {:a 1} :a 1)]))",
    );
    write_file(
        &app_root,
        "app/only_datafy.cljs",
        "(ns app.only-datafy (:require [clojure.datafy :as d]))\n\
         (js/console.log (pr-str [(d/datafy (atom 42)) (d/nav [10 20] 1 20)]))",
    );
    write_file(
        &app_root,
        "app/both.cljs",
        "(ns app.both\n\
           (:require [clojure.core.protocols :as p]\n\
                     [clojure.datafy :as d]))\n\
         (defrecord Item [x]\n\
           p/Datafiable (datafy [_] {:x x})\n\
           p/Navigable (nav [_ k v] [k v]))\n\
         (let [it (->Item 9)\n\
               df (d/datafy it)]\n\
           (js/console.log (pr-str [df (identical? (:clojure.datafy/obj (meta df)) it) (d/nav it :x 9)])))",
    );
    let app_root_text = app_root.to_str().unwrap();
    let cases = [
        ("app.only-protocols", "[nil 7 1]\n"),
        ("app.only-datafy", "[[42] 20]\n"),
        ("app.both", "[{:x 9} true [:x 9]]\n"),
    ];
    for level in ["none", "prepare", "advanced"] {
        for (entry, expected) in cases {
            let output = light_cljs(
                dir.path(),
                &[
                    "compile",
                    "--warnings",
                    "--optimize",
                    level,
                    "--entry",
                    entry,
                    "--source-paths",
                    app_root_text,
                    "--no-cache",
                ],
                "",
            );
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                stderr.is_empty(),
                "{entry} at {level} emitted unexpected stderr:\n{stderr}"
            );
            let js = stdout(output);
            assert_eq!(run_node(&js), expected, "{entry} at {level}");
        }
    }

    // Direct -e evaluation with no --source-paths.
    let eval_out = light_cljs(
        dir.path(),
        &[
            "-e",
            "(require '[clojure.core.protocols :as p] '[clojure.datafy :as d])\n\
             [(p/datafy nil) (p/datafy 3) (d/datafy (atom :ok)) (d/nav {} :k :v)]",
        ],
        "",
    );
    assert!(
        eval_out.stderr.is_empty(),
        "unexpected -e stderr:\n{}",
        String::from_utf8_lossy(&eval_out.stderr)
    );
    assert_eq!(stdout(eval_out), "[nil 3 [:ok] :v]\n");
}

const EXTENDED_DATAFY_TEST: &str = r#"(ns app.datafy-extended-test
  (:require [cljs.test :refer [deftest is testing]]
            [clojure.core.protocols :as p]
            [clojure.datafy :as d]))

;; 1. Protocol implementations: defrecord, deftype, extend-type, extend-protocol, metadata
(defrecord PersonRec [id name]
  p/Datafiable
  (datafy [_] {:id id :name name})
  p/Navigable
  (nav [_ k v] [:record k v]))

(deftype BoxType [val]
  p/Datafiable
  (datafy [_] {:box val})
  p/Navigable
  (nav [_ k v] [:deftype k v]))

(deftype ExtendTypeTarget [x])
(extend-type ExtendTypeTarget
  p/Datafiable
  (datafy [this] {:by-extend-type (.-x this)})
  p/Navigable
  (nav [_ k v] [:extend-type k v]))

(deftype ExtendProtoTarget [x])
(extend-protocol p/Datafiable
  ExtendProtoTarget
  (datafy [this] {:by-extend-protocol (.-x this)}))
(extend-protocol p/Navigable
  ExtendProtoTarget
  (nav [_ k v] [:extend-protocol k v]))

(deftest protocol-implementations-test
  (testing "defrecord implements Datafiable and Navigable"
    (let [r (->PersonRec 1 "Ada")
          df (d/datafy r)]
      (is (= {:id 1 :name "Ada"} (p/datafy r)))
      (is (= {:id 1 :name "Ada"} df))
      (is (= {:clojure.datafy/obj r} (meta df)))
      (is (identical? r (:clojure.datafy/obj (meta df))))
      (is (= [:record :name "Ada"] (p/nav r :name "Ada")))
      (is (= [:record :name "Ada"] (d/nav r :name "Ada")))))

  (testing "deftype implements Datafiable and Navigable"
    (let [b (BoxType. :secret)
          df (d/datafy b)]
      (is (= {:box :secret} (p/datafy b)))
      (is (= {:box :secret} df))
      (is (= {:clojure.datafy/obj b} (meta df)))
      (is (identical? b (:clojure.datafy/obj (meta df))))
      (is (= [:deftype :box :secret] (p/nav b :box :secret)))
      (is (= [:deftype :box :secret] (d/nav b :box :secret)))))

  (testing "extend-type on a user type"
    (let [t (ExtendTypeTarget. 10)
          df (d/datafy t)]
      (is (= {:by-extend-type 10} (p/datafy t)))
      (is (= {:by-extend-type 10} df))
      (is (= {:clojure.datafy/obj t} (meta df)))
      (is (identical? t (:clojure.datafy/obj (meta df))))
      (is (= [:extend-type :by-extend-type 10] (p/nav t :by-extend-type 10)))
      (is (= [:extend-type :by-extend-type 10] (d/nav t :by-extend-type 10)))))

  (testing "extend-protocol on a user type"
    (let [t (ExtendProtoTarget. 20)
          df (d/datafy t)]
      (is (= {:by-extend-protocol 20} (p/datafy t)))
      (is (= {:by-extend-protocol 20} df))
      (is (= {:clojure.datafy/obj t} (meta df)))
      (is (identical? t (:clojure.datafy/obj (meta df))))
      (is (= [:extend-protocol :by-extend-protocol 20] (p/nav t :by-extend-protocol 20)))
      (is (= [:extend-protocol :by-extend-protocol 20] (d/nav t :by-extend-protocol 20)))))

  (testing ":extend-via-metadata for both Datafiable and Navigable"
    (let [x (with-meta {:a 1}
              {`p/datafy (fn [m] (with-meta (assoc m :datafied true)
                                   {`p/nav (fn [coll k v] [:meta-nav (count coll) k v])}))
               `p/nav (fn [coll k v] [:orig-nav (count coll) k v])})
          df (d/datafy x)]
      (is (= {:a 1 :datafied true} (p/datafy x)))
      (is (= {:a 1 :datafied true} df))
      (is (identical? x (:clojure.datafy/obj (meta df))))
      (is (= [:orig-nav 1 :a 1] (p/nav x :a 1)))
      (is (= [:orig-nav 1 :a 1] (d/nav x :a 1)))
      (is (= [:meta-nav 2 :a 1] (p/nav df :a 1)))
      (is (= [:meta-nav 2 :a 1] (d/nav df :a 1))))))

;; 2. Defaults for Datafiable and Navigable
(deftest defaults-test
  (is (nil? (p/datafy nil)))
  (is (nil? (d/datafy nil)))
  (is (= 3 (p/datafy 3)))
  (is (= 3 (d/datafy 3)))
  (is (= "hello" (p/datafy "hello")))
  (is (= :kw (p/datafy :kw)))
  (let [v [1 2 3]]
    (is (identical? v (p/datafy v)))
    (is (identical? v (d/datafy v))))
  (is (= :val (p/nav {:k :val} :k :val)))
  (is (= :val (d/nav {:k :val} :k :val)))
  (is (= 99 (p/nav [99] 0 99)))
  (is (= 99 (d/nav [99] 0 99)))
  (is (= :v (p/nav nil nil :v)))
  (is (= :v (d/nav nil nil :v)))
  (is (nil? (p/nav {:k nil} :k nil)))
  (is (nil? (d/nav {:k nil} :k nil))))

;; 3. Built-in clojure.datafy/datafy extensions compared against upstream expressions
(def ^{:tag-key :var-meta} sample-var :var-value)

(defn- make-custom-error [msg]
  (let [ctor (js/Function. "return class CustomSubError extends Error { constructor(m) { super(m); this.name = 'CustomSubError'; } };")
        CustomSubError (ctor)]
    (CustomSubError. msg)))

(deftest builtin-datafy-extensions-test
  (testing "Var"
    (let [r #'sample-var
          expected (with-meta [(deref r)] (meta r))
          df (d/datafy r)]
      (is (= expected (p/datafy r)))
      (is (= (meta expected) (meta (p/datafy r))))
      (is (= expected df))
      (is (= (assoc (meta expected) :clojure.datafy/obj r) (meta df)))
      (is (= :var-meta (:tag-key (meta df))))
      (is (identical? r (:clojure.datafy/obj (meta df))))))

  (testing "Reduced"
    (let [r (reduced {:done true})
          expected (with-meta [(deref r)] (meta r))
          df (d/datafy r)]
      (is (= expected (p/datafy r)))
      (is (= (meta expected) (meta (p/datafy r))))
      (is (= expected df))
      (is (= (assoc (meta expected) :clojure.datafy/obj r) (meta df)))
      (is (identical? r (:clojure.datafy/obj (meta df))))))

  (testing "Atom (without and with metadata)"
    (let [r1 (atom {:count 1})
          e1 (with-meta [(deref r1)] (meta r1))
          d1 (d/datafy r1)]
      (is (= e1 (p/datafy r1)))
      (is (= (meta e1) (meta (p/datafy r1))))
      (is (= e1 d1))
      (is (= (assoc (meta e1) :clojure.datafy/obj r1) (meta d1)))
      (is (identical? r1 (:clojure.datafy/obj (meta d1)))))
    (let [r2 (atom :state :meta {:owner :test})
          e2 (with-meta [(deref r2)] (meta r2))
          d2 (d/datafy r2)]
      (is (= e2 (p/datafy r2)))
      (is (= (meta e2) (meta (p/datafy r2))))
      (is (= e2 d2))
      (is (= (assoc (meta e2) :clojure.datafy/obj r2) (meta d2)))
      (is (= :test (:owner (meta d2))))
      (is (identical? r2 (:clojure.datafy/obj (meta d2))))))

  (testing "Volatile"
    (let [r (volatile! [1 2])
          expected (with-meta [(deref r)] (meta r))
          df (d/datafy r)]
      (is (= expected (p/datafy r)))
      (is (= (meta expected) (meta (p/datafy r))))
      (is (= expected df))
      (is (= (assoc (meta expected) :clojure.datafy/obj r) (meta df)))
      (is (identical? r (:clojure.datafy/obj (meta df))))))

  (testing "Delay (unrealized and realized)"
    (let [calls (atom 0)
          r (delay (swap! calls inc) :computed)
          df1 (d/datafy r)
          expected (with-meta [(deref r)] (meta r))
          df2 (d/datafy r)]
      (is (= 1 @calls))
      (is (= expected (p/datafy r)))
      (is (= expected df1))
      (is (= expected df2))
      (is (= (assoc (meta expected) :clojure.datafy/obj r) (meta df1)))
      (is (identical? r (:clojure.datafy/obj (meta df1))))))

  (testing "js/Error"
    (let [e (js/Error. "boom")
          expected (Throwable->map e)
          df (d/datafy e)]
      (is (= expected (p/datafy e)))
      (is (= expected df))
      (is (= {:clojure.datafy/obj e} (meta df)))
      (is (identical? e (:clojure.datafy/obj (meta df))))))

  (testing "Subclasses of js/Error (built-in and custom ES6 class)"
    (doseq [e [(js/RangeError. "out of range")
               (js/TypeError. "bad type")
               (make-custom-error "custom failure")]]
      (let [expected (Throwable->map e)
            df (d/datafy e)]
        (is (= expected (p/datafy e)))
        (is (= expected df))
        (is (= {:clojure.datafy/obj e} (meta df)))
        (is (identical? e (:clojure.datafy/obj (meta df)))))))

  (testing "ExceptionInfo"
    (let [e (ex-info "outer" {:a 1} (ex-info "inner" {:b 2}))
          expected (Throwable->map e)
          df (d/datafy e)]
      (is (= expected (p/datafy e)))
      (is (= expected df))
      (is (= {:clojure.datafy/obj e} (meta df)))
      (is (identical? e (:clojure.datafy/obj (meta df)))))))

;; 4. :clojure.datafy/obj metadata contract
(defrecord SelfReturning [x]
  p/Datafiable
  (datafy [this] this))

(deftest obj-metadata-contract-test
  (testing "not set when default datafy returns identical object"
    (let [x (with-meta [1 2 3] {:keep true})
          df (d/datafy x)]
      (is (identical? x df))
      (is (= {:keep true} (meta df)))
      (is (not (contains? (meta df) :clojure.datafy/obj)))))

  (testing "not set when custom datafy returns identical object"
    (let [r (with-meta (->SelfReturning 5) {:keep :rec})
          df-r (d/datafy r)
          m (with-meta {:a 1} {`p/datafy identity :keep :meta})
          df-m (d/datafy m)]
      (is (identical? r df-r))
      (is (= {:keep :rec} (meta df-r)))
      (is (not (contains? (meta df-r) :clojure.datafy/obj)))
      (is (identical? m df-m))
      (is (not (contains? (meta df-m) :clojure.datafy/obj)))))

  (testing "set when result is a distinct object supporting metadata, preserving result metadata"
    (let [orig [1 2 3]
          x (with-meta orig {`p/datafy (fn [_] (with-meta [1 2 3] {:from-result :yes}))})
          df (d/datafy x)]
      (is (= orig df))
      (is (not (identical? x df)))
      (is (= {:from-result :yes :clojure.datafy/obj x} (meta df)))
      (is (identical? x (:clojure.datafy/obj (meta df))))))

  (testing "not set (and does not throw) when result differs and does not support metadata"
    (doseq [result [42 "text" :kw true false nil #js {:raw 1}]]
      (let [x (with-meta [1] {`p/datafy (fn [_] result)})
            df (d/datafy x)]
        (is (= result df))
        (is (nil? (meta df)))))))
"#;

#[test]
fn extended_datafy_and_protocols_suite_passes_under_test_and_all_opt_levels() {
    let dir = TempDir::new("clojure-datafy-extended");
    let root = dir.join("src");
    write_file(&root, "app/datafy_extended_test.cljs", EXTENDED_DATAFY_TEST);
    let root_text = root.to_str().unwrap();

    // Run under `light-cljs test`.
    let test_out = light_cljs(
        dir.path(),
        &["test", "--source-paths", root_text, "--no-cache"],
        "",
    );
    let stderr = String::from_utf8_lossy(&test_out.stderr);
    assert!(
        stderr.is_empty(),
        "light-cljs test emitted unexpected stderr:\n{stderr}"
    );
    let printed = stdout(test_out);
    assert!(
        printed.contains("Testing app.datafy-extended-test")
            && printed.contains("Ran 4 tests containing ")
            && printed.contains("0 failures, 0 errors."),
        "unexpected light-cljs test output:\n{printed}"
    );

    // Run under `compile` at none, prepare, and advanced.
    let runner_root = dir.join("runner");
    write_file(
        &runner_root,
        "app/datafy_extended_runner.cljs",
        "(ns app.datafy-extended-runner\n\
           (:require [cljs.test :as t]\n\
                     [app.datafy-extended-test]))\n\
         (enable-console-print!)\n\
         (defmethod t/report [::t/default :end-run-tests] [m]\n\
           (prn :summary (dissoc m :type)))\n\
         (t/run-tests 'app.datafy-extended-test)\n",
    );
    let runner_text = runner_root.to_str().unwrap();
    for level in ["none", "prepare", "advanced"] {
        let output = light_cljs(
            dir.path(),
            &[
                "compile",
                "--warnings",
                "--optimize",
                level,
                "--entry",
                "app.datafy-extended-runner",
                "--source-paths",
                root_text,
                "--source-paths",
                runner_text,
                "--no-cache",
            ],
            "",
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.is_empty(),
            "--optimize {level} emitted unexpected stderr:\n{stderr}"
        );
        let js = stdout(output);
        let out = run_node(&js);
        assert!(
            out.contains("0 failures, 0 errors.")
                && out.contains(":test 4,")
                && out.contains(":fail 0, :error 0"),
            "--optimize {level} failed:\n{out}"
        );
    }
}

#[test]
fn explicit_source_root_overrides_bundled_clojure_datafy() {
    let dir = TempDir::new("clojure-datafy-override");
    let root = dir.join("src");
    write_file(
        &root,
        "clojure/datafy.cljs",
        "(ns clojure.datafy)\n\
         (defn datafy [x] [:user-datafy x])\n\
         (defn nav [coll k v] [:user-nav coll k v])\n",
    );
    let expr = "[(d/datafy :x) (d/nav {:a 1} :a 1)]";
    write_file(
        &root,
        "app/main.cljs",
        &format!(
            "(ns app.main (:require [clojure.datafy :as d]))\n\
             (js/console.log (pr-str {expr}))"
        ),
    );
    let root_text = root.to_str().unwrap();
    let expected = "[[:user-datafy :x] [:user-nav {:a 1} :a 1]]\n";
    for level in ["none", "prepare", "advanced"] {
        let js = stdout(light_cljs(
            dir.path(),
            &[
                "compile",
                "--optimize",
                level,
                "--entry",
                "app.main",
                "--source-paths",
                root_text,
                "--no-cache",
            ],
            "",
        ));
        assert_eq!(run_node(&js), expected, "at {level}");
    }

    for (args, expected_mode) in [
        (&["--source-paths", root_text, "-"][..], expected.to_owned()),
        (
            &["repl", "--source-paths", root_text][..],
            format!("nil\n{expected}"),
        ),
    ] {
        let input = format!("(require '[clojure.datafy :as d])\n{expr}\n");
        assert_eq!(
            stdout(light_cljs(dir.path(), args, &input)),
            expected_mode,
            "{args:?}"
        );
    }
}
