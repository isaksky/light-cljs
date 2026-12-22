// Checks a built playground/dist from Node: loads the wasm package, checks
// its imports, compiles every example in examples.js at every
// optimization level, runs the output and compares the program's value, and
// checks that `compile_chunks` writes each of them as one file, its `--esm`
// module. Then it compiles a program
// with two lazy features through `compile_chunks` at every level, checks the
// manifest against the files, and runs the modules through the compiler
// tests' Node driver against the single file. Then come a located error, a
// missing namespace and an unknown level, which leave every output empty,
// and programs that test macro semantics in this engine.
// Last, the page's compiler worker gives the direct results, drops a
// superseded one, ends a compile whose macros spin past the 10 s deadline
// with the located diagnostic of an engine that checks it, and compiles
// correctly after a stopped, replaced or failed worker.
// `bb playground/build.bb check` runs it; CI runs it after the build.
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { Worker } from "node:worker_threads";

const here = path.dirname(fileURLToPath(import.meta.url));
const dist = path.join(here, "dist");
const pkg = path.join(dist, "pkg");
// The one Node driver for single-file `--esm` and chunked builds.
const driver = path.join(here, "..", "tests", "support", "chunked_execution.mjs");
const { default: init, compile, compile_chunks, serve_macro_host, version } = await import(path.join(pkg, "light_cljs_playground.js"));
const { EXAMPLES } = await import(path.join(dist, "examples.js"));
const wasmBytes = fs.readFileSync(path.join(pkg, "light_cljs_playground_bg.wasm"));
const wasmModule = await WebAssembly.compile(wasmBytes);
await init({ module_or_path: wasmModule });
// The module runs every macro through the page's macro host, here in Node's
// engine as compiler-worker.js does in a browser's.
const { createMacroHost } = await import(path.join(dist, "macro-host.js"));
globalThis.lightCljsMacroHost = createMacroHost(serve_macro_host);

let failures = 0;
function check(condition, message) {
  if (!condition) {
    failures += 1;
    console.error("FAIL:", message);
  }
}

// The host clock is linked by the playground crate. The package needs no
// ambient `env` imports. Catch accidental interpreter linkage as well.
check(WebAssembly.Module.imports(wasmModule).every(entry => entry.module !== "env"),
  "the module needs an env import");
for (const text of ["InternalError", "out of memory in regexp execution"]) {
  check(!wasmBytes.includes(text), `the module contains an interpreter diagnostic "${text}"`);
}

// Runs a compiled program, returning its value and what it logged.
function run(js) {
  const printed = [];
  const log = console.log;
  console.log = (...args) => printed.push(args.map(String).join(" "));
  try {
    return { value: (0, eval)(js), printed };
  } finally {
    console.log = log;
  }
}

// Writes `files` with their parallel `sources` into a fresh directory, runs
// the driver on `startup` there and returns its one record, parsed; throws
// with the driver's output when it fails or prints anything else.
function runModules(files, sources, startup) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "light-cljs-playground-"));
  try {
    files.forEach((file, index) => fs.writeFileSync(path.join(directory, file), sources[index]));
    const driven = spawnSync(process.execPath, [driver, directory, startup], { encoding: "utf8", timeout: 60_000 });
    const record = driven.stdout.endsWith("\n") ? driven.stdout.slice(0, -1) : null;
    if (driven.status !== 0 || record == null || record.includes("\n")) {
      throw new Error(`driver exited with ${driven.status ?? driven.signal}\nstdout:\n${driven.stdout}\nstderr:\n${driven.stderr}`);
    }
    return JSON.parse(record);
  } finally {
    fs.rmSync(directory, { recursive: true, force: true });
  }
}

// Checks a chunked build's parallel `files` and `chunks` against its manifest
// (docs/compiler.md, "Chunked builds"): startup first, each file once, named
// by its chunk and kept in one directory, after every file it imports, with
// its size in bytes; the static imports each module spells are those the
// manifest lists, and every `import()` names a file holding a loadable's
// target. Returns the manifest, or null when it does not parse.
function checkManifest(label, result) {
  const { files, chunks } = result;
  check(files.length > 0 && files.length === chunks.length, `${label}: ${files.length} files but ${chunks.length} chunks`);
  check(new Set(files).size === files.length, `${label}: repeated files ${files}`);
  let manifest;
  try {
    manifest = JSON.parse(result.manifest);
  } catch (error) {
    check(false, `${label}: manifest ${result.manifest} does not parse: ${error}`);
    return null;
  }
  check(manifest.startup === files[0], `${label}: manifest startup ${manifest.startup}, files ${files}`);
  const listed = Array.isArray(manifest.chunks) ? manifest.chunks : [];
  const shaped = (chunk) =>
    typeof chunk.name === "string" && typeof chunk.file === "string" && Number.isInteger(chunk.bytes) &&
    ["imports", "namespaces", "roots", "loadables"].every((field) => Array.isArray(chunk[field]));
  if (!listed.every(shaped) || !isDeepStrictEqual(listed.map((chunk) => chunk.file), files)) {
    check(false, `${label}: manifest ${result.manifest} does not list the files ${files}`);
    return null;
  }
  const loading = new Set(listed.filter((chunk) => chunk.loadables.length > 0).map((chunk) => chunk.file));
  listed.forEach((chunk, index) => {
    const file = files[index];
    const source = chunks[index] ?? "";
    const at = `${label}: ${file}`;
    check(path.basename(file) === file && `${chunk.name}.js` === file, `${at}: chunk name ${chunk.name}`);
    check(chunk.bytes === Buffer.byteLength(source), `${at}: manifest says ${chunk.bytes} bytes, the module has ${Buffer.byteLength(source)}`);
    const earlier = files.slice(0, index);
    check(chunk.imports.every((imported) => earlier.includes(imported)), `${at}: imports ${chunk.imports}, not all of them before it`);
    const spelled = [...source.matchAll(/^import\b.*"\.\/([^"]+)";$/gm)].map((match) => match[1]);
    check(isDeepStrictEqual([...spelled].sort(), [...chunk.imports].sort()), `${at}: imports ${spelled} but the manifest lists ${chunk.imports}`);
    for (const [, loaded] of source.matchAll(/\bimport\("\.\/([^"]+)"\)/g)) {
      check(loading.has(loaded), `${at}: import("./${loaded}") names no file holding a loadable's target`);
    }
  });
  return manifest;
}

console.log(`playground ${version()}`);
check(EXAMPLES.length > 0, "no examples");
for (const example of EXAMPLES) {
  const paths = example.files.map((file) => file.path);
  const sources = example.files.map((file) => file.source);
  let printedAtNone = null;
  for (const level of ["none", "prepare", "advanced"]) {
    const label = `${example.id} @ ${level}`;
    const result = compile(paths, sources, example.entry, level, true, false, level === "advanced", false);
    check(result.error == null, `${label}: ${result.error}`);
    check(result.warnings === "", `${label}: unexpected warnings ${result.warnings}`);
    // Without a loadable, a chunked build is one file, byte for byte the
    // `--esm` module.
    const module = compile(paths, sources, example.entry, level, true, false, false, true);
    const chunked = compile_chunks(paths, sources, example.entry, level, true, false, false);
    check(chunked.error == null && chunked.js == null, `${label} chunked: ${chunked.error}`);
    checkManifest(`${label} chunked`, chunked);
    check(
      isDeepStrictEqual(chunked.files, [`${example.entry}.js`]) && chunked.chunks[0] === module.js,
      `${label} chunked: files ${chunked.files} are not the --esm module`,
    );
    if (result.js == null) continue;
    let value;
    let printed;
    try {
      ({ value, printed } = run(result.js));
    } catch (error) {
      check(false, `${label}: threw ${error && error.stack ? error.stack : error}`);
      continue;
    }
    const text = String(value);
    // A program that never prints has no printer at advanced, so a collection
    // value has no toString there; every level must log the same lines.
    const acceptable = text === example.expect || (level === "advanced" && text === "[object Object]");
    check(acceptable, `${label}: value ${text}, expected ${example.expect}`);
    if (level === "none") printedAtNone = printed.join("\n");
    else check(printed.join("\n") === printedAtNone, `${label}: logged\n${printed.join("\n")}\nbut none logged\n${printedAtNone}`);
    check(
      level !== "advanced" || result.size_report.includes("runtime slice") || result.size_report.includes("no runtime embedded"),
      `${label}: no size report`,
    );
    console.log(`${label}: ${result.millis.toFixed(0)} ms, ${result.js.length} bytes`);
  }
}

// Two lazy features sharing a namespace that startup does not require, so a
// chunked build is startup, the shared chunk and one chunk per feature. The
// shared namespace is a .cljc file, which the in-memory provider finds after
// .cljs. The module loads both features and logs the result.
const LAZY = [
  {
    path: "app/main.cljs",
    source: `(ns app.main
  (:require [app.shared :as shared]
            [light.lazy :as lazy]))

(js/console.log "menu:" (shared/label :editor) "|" (shared/label :reports))

(def editor (lazy/loadable app.editor/start))

(def reports (lazy/loadable app.reports/start))

(defn start []
  (-> (lazy/load editor)
      (.then (fn [start-editor] (start-editor) (lazy/load reports)))
      (.then (fn [start-reports]
               (str "loaded " (lazy/loaded? editor) ": " (start-reports))))))

(.then (start) (fn [result] (js/console.log result)))
`,
  },
  {
    path: "app/shared.cljs",
    source: `(ns app.shared)

(defn label [k]
  (let [text (name k)]
    (str (.toUpperCase (subs text 0 1)) (subs text 1))))
`,
  },
  {
    path: "app/text.cljc",
    source: `(ns app.text
  (:require [clojure.string :as string]))

(defn words [text] (string/split text #" "))

(defn shout [text] (string/upper-case text))
`,
  },
  {
    path: "app/editor.cljs",
    source: `(ns app.editor
  (:require [app.text :as text]))

(defn start []
  (js/console.log "editor:" (count (text/words "one two three")) "words"))
`,
  },
  {
    path: "app/reports.cljs",
    source: `(ns app.reports
  (:require [app.text :as text]))

(defn start []
  (text/shout (pr-str (into (sorted-set) (text/words "b a c")))))
`,
  },
];
const LAZY_RECORD = {
  id: "app.main.js",
  outcome: { status: "returned", value: { $value: "undefined" } },
  trace: [],
  stdout: 'menu: Editor | Reports\neditor: 3 words\nloaded true: #{"A" "B" "C"}\n',
};
const lazyPaths = LAZY.map((file) => file.path);
const lazySources = LAZY.map((file) => file.source);
for (const level of ["none", "prepare", "advanced"]) {
  const label = `lazy features @ ${level}`;
  const single = compile(lazyPaths, lazySources, "app.main", level, true, false, false, true);
  check(single.error == null, `${label} single file: ${single.error}`);
  const result = compile_chunks(lazyPaths, lazySources, "app.main", level, true, false, level === "advanced");
  check(result.error == null && result.js == null, `${label}: ${result.error}`);
  check(result.warnings === "", `${label}: unexpected warnings ${result.warnings}`);
  check(
    level !== "advanced" || result.size_report.includes("runtime slice"),
    `${label}: no size report`,
  );
  const manifest = checkManifest(label, result);
  if (single.js == null || manifest == null) continue;
  // Each feature is a chunk of its own, which the loadable of its target in
  // app.main names.
  check(result.files.length > 2, `${label}: ${result.files.length} files`);
  check(manifest.chunks[0].roots.includes("app.main"), `${label}: startup roots ${manifest.chunks[0].roots}`);
  for (const feature of ["app.editor", "app.reports"]) {
    const holders = manifest.chunks.filter((chunk) =>
      chunk.loadables.some((site) => site.namespace === "app.main" && site.target === `${feature}/start`));
    check(
      holders.length === 1 && holders[0].file === `${feature}.js` && holders[0].namespaces.includes(feature) && holders[0].roots.includes(feature),
      `${label}: the loadable of ${feature}/start resolves to ${holders.map((chunk) => chunk.file)}`,
    );
  }
  // The modules print what the single file prints.
  try {
    const oracle = runModules(["app.main.js"], [single.js], "app.main.js");
    check(isDeepStrictEqual(oracle, LAZY_RECORD), `${label} single file: ${JSON.stringify(oracle)}`);
    const chunked = runModules(result.files, result.chunks, manifest.startup);
    check(isDeepStrictEqual(chunked, oracle), `${label}: ${JSON.stringify(chunked)}\nbut the single file gave ${JSON.stringify(oracle)}`);
  } catch (error) {
    check(false, `${label}: ${error && error.stack ? error.stack : error}`);
    continue;
  }
  const sizes = result.chunks.map((chunk, index) => `${result.files[index]} ${chunk.length}`).join(", ");
  console.log(`${label}: ${result.millis.toFixed(0)} ms, ${sizes} bytes`);
}

// A failed compilation sets the error and no output, from either export.
function checkNoOutput(label, result) {
  check(
    result.js == null && result.manifest == null && result.files.length === 0 && result.chunks.length === 0,
    `${label}: output beside the error: js ${JSON.stringify(result.js)}, manifest ${JSON.stringify(result.manifest)}, files ${JSON.stringify(result.files)}, ${result.chunks.length} chunks`,
  );
}
for (const [name, build] of [
  ["compile", (paths, sources, entry, level) => compile(paths, sources, entry, level, false, false, false, false)],
  ["compile_chunks", (paths, sources, entry, level) => compile_chunks(paths, sources, entry, level, false, false, false)],
]) {
  const broken = build(["demo/main.cljs"], ["(ns demo.main)\n(defn f [x] (g x)"], "demo.main", "prepare");
  check(broken.error != null && broken.error_file === "demo/main.cljs" && broken.error_line === 2, `${name} located error: ${broken.error}`);
  checkNoOutput(`${name} located error`, broken);

  const missing = build(["demo/main.cljs"], ["(ns demo.main (:require [demo.nope :as n]))\n(n/x)"], "demo.main", "prepare");
  check(missing.error != null && missing.error.includes("demo.nope not found"), `${name} missing namespace: ${missing.error}`);
  checkNoOutput(`${name} missing namespace`, missing);

  const lazyMissing = build(
    ["demo/main.cljs"],
    ["(ns demo.main (:require [light.lazy :as lazy]))\n(def later (lazy/loadable demo.nope/start))"],
    "demo.main",
    "advanced",
  );
  check(
    lazyMissing.error != null && lazyMissing.error.includes("demo.nope not found") && lazyMissing.error_line === 2,
    `${name} missing lazy target: ${lazyMissing.error}`,
  );
  checkNoOutput(`${name} missing lazy target`, lazyMissing);

  const level = build(lazyPaths, lazySources, "app.main", "fast");
  check(level.error != null && level.error.includes("unknown optimization level"), `${name} unknown level: ${level.error}`);
  checkNoOutput(`${name} unknown level`, level);
}

// Macros run in this engine through macro-host.js (light-cljs-307; the module
// embeds no engine of its own since light-cljs-357, docs/browser-macros.md),
// so every compile above already expanded its macros here. Programs that
// lean on macro semantics (a helper the compiler emits on demand, recursion,
// gensyms, &form and &env, a form returned unchanged keeping its location,
// special numbers, unpaired surrogates) and a macro's failures give, at
// every level, the values and diagnostics asserted below.
const SEMANTICS = `(ns demo.main)
(defn helper [x] (list 'inc x))
(defmacro via-helper [x] (helper x))
(defmacro line-of [] (:line (meta &form)))
(defmacro local-names [] (vec (sort (map str (keys (:locals &env))))))
(defmacro ident [x] x)
(defmacro my-and ([] true) ([x] x) ([x & more] \`(let [v# ~x] (if v# (my-and ~@more) v#))))
(defmacro traced [label & body] (let [start (gensym "start")] \`(let [~start ~label r# (do ~@body)] [~start r#])))
(defmacro nums [] [##NaN ##Inf ##-Inf -0.0 0.1 1e300 9007199254740993])
(defmacro text [s] (str s "\\u00e9 \\ud83d\\ude00 \\ud800"))
(defmacro same? [a] (identical? a (second &form)))
(let [a 1 b 2] (js/console.log (local-names)))
(js/console.log (via-helper 41) (line-of) (pr-str (nums)) (text "x") (same? (+ 1 2)) (my-and 1 2 3) (traced :t (+ 1 2)))
(ident (undeclared-thing 1))
`;
// The macro's failure, at the call on line 3, with the definition on line 2.
const macroFailure = (name, message, definition) =>
  [null, `demo/main.cljs:3:1: macro expansion: while expanding ${name}: demo/main.cljs:3:1: macro demo.main/${name}: ${message}; definition demo/main.cljs:2:1 (bytes ${definition})`, "demo/main.cljs", 3, 1, "", ""];
const FAILURES = [
  ["throws", '(ns demo.main)\n(defmacro boom [] (throw (ex-info "macro failed" {})))\n(boom)\n', macroFailure("boom", "Error: macro failed", "70..76")],
  ["bad result", "(ns demo.main)\n(defmacro bad [] (atom 1))\n(bad)\n", macroFailure("bad", "Error: Unsupported macro result atom at $", "42..47")],
];
// Programs checked by their value: a helper keeps the macro generation and
// values it was defined against (22, not 112); a compiler service that fails
// under a JavaScript catch still fails the compile with its own diagnostic. A
// literal a macro mutates is not restored from the compiler's original.
const SNAPSHOTS = `(ns demo.main)
(def factor 2)
(defmacro old [] 10)
(defn helper [x] (+ (old) (* factor x)))
(defmacro old [] 100)
(def factor 3)
(defmacro run [] (helper 4))
(pr-str [(run) (helper 4)])
`;
const CAUGHT = "(ns demo.main)\n(declare helper)\n(defmacro m [] (try (helper) (catch :default e :caught)))\n(defn helper [] (m))\n(m)\n";
const MUTATED = '(ns demo.main)\n(defmacro bump [o] (aset o "x" 2) o)\n(.-x (bump #js {:x 1}))\n';
function hosted(js) {
  return js == null ? js : String(run(js).value);
}
let macroCompiles = 0;
for (const level of ["none", "prepare", "advanced"]) {
  const semantics = compile(["demo/main.cljs"], [SEMANTICS], "demo.main", level, true, false, false, false);
  check(
    semantics.error == null && semantics.warnings === "WARNING: demo/main.cljs:14:9: Use of undeclared Var demo.main/undeclared-thing [undeclared-var] (bytes 782..798)",
    `macro semantics @ ${level}: ${semantics.error ?? semantics.warnings}`,
  );
  check(typeof semantics.js === "string" && semantics.js.length > 0, `macro semantics @ ${level}: no output`);
  if (semantics.js != null) {
    const printed = [];
    const log = console.log;
    console.log = (...args) => printed.push(args.map(String).join(" "));
    let thrown = null;
    try {
      (0, eval)(semantics.js);
    } catch (error) {
      thrown = error;
    } finally {
      console.log = log;
    }
    // The last form calls the undeclared Var, which is undefined.
    check(thrown instanceof TypeError, `macro semantics @ ${level}: the undeclared call gave ${thrown}`);
    const expected = ['["a" "b"]', "42 null [##NaN ##Inf ##-Inf -0.0 0.1 1e+300 9007199254740992] xé \u{1f600} \ud800 true 3 [:t 3]"];
    check(isDeepStrictEqual(printed, expected), `macro semantics @ ${level}: printed ${JSON.stringify(printed)}`);
  }
  for (const [name, source, expected] of FAILURES) {
    const failed = fields(compile(["demo/main.cljs"], [source], "demo.main", level, true, false, false, false));
    check(isDeepStrictEqual(failed, expected), `macro ${name} @ ${level}: ${JSON.stringify(failed)}`);
  }
  const snapshots = compile(["demo/main.cljs"], [SNAPSHOTS], "demo.main", level, true, false, false, false);
  check(hosted(snapshots.js) === "[22 22]", `macros, definition snapshots @ ${level}: ${snapshots.error ?? hosted(snapshots.js)}`);
  const caught = compile(["demo/main.cljs"], [CAUGHT], "demo.main", level, true, false, false, false);
  check(caught.js == null && String(caught.error).includes("compile dependency cycle"), `macros, caught service failure @ ${level}: ${caught.error ?? caught.js?.slice(0, 100)}`);
  const mutated = compile(["demo/main.cljs"], [MUTATED], "demo.main", level, true, false, false, false);
  check(hosted(mutated.js) === "2", `macros, mutated literal @ ${level}: ${mutated.error ?? hosted(mutated.js)}`);
  macroCompiles += 3 + FAILURES.length;
}
// A macro sees the engine it runs in, which has `process` or `navigator`.
const ENGINE = ["(ns demo.main)\n(defmacro hosted? [] (boolean (or (exists? js/process) (exists? js/navigator))))\n(hosted?)\n"];
check(hosted(compile(["demo/main.cljs"], ENGINE, "demo.main", "none", true, false, false, false).js) === "true", "macros did not run in this engine");
// `.cljc` sources select `:lcljs` ahead of `:cljs` when written first, and warn
// when `:lcljs` is written after `:cljs` or `:default`.
const LCLJS_OK = "(ns demo.portable)\n(defmacro picked [] #?(:clj :jvm :lcljs :light :cljs :upstream))\n(pr-str [(picked) #?(:clj :jvm :lcljs :light :cljs :upstream)])\n";
const lcljsOk = compile(["demo/portable.cljc"], [LCLJS_OK], "demo.portable", "prepare", true, false, false, false);
check(
  lcljsOk.error == null && lcljsOk.warnings === "" && hosted(lcljsOk.js) === "[:light :light]",
  `cljc :lcljs selection: error=${lcljsOk.error} warnings=${lcljsOk.warnings} value=${hosted(lcljsOk.js)}`,
);
const LCLJS_WARN = "(ns demo.portable)\n(pr-str #?(:cljs :upstream :lcljs :light))\n";
const lcljsWarn = compile(["demo/portable.cljc"], [LCLJS_WARN], "demo.portable", "prepare", true, false, false, false);
check(
  lcljsWarn.error == null
    && lcljsWarn.warnings === "WARNING: demo/portable.cljc:2:28: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 46..52)"
    && hosted(lcljsWarn.js) === ":upstream",
  `cljc unreachable :lcljs warning: error=${lcljsWarn.error} warnings=${lcljsWarn.warnings} value=${hosted(lcljsWarn.js)}`,
);

// `.lcljs` resolution, `.lcljs` shadowing `.cljs`, `.clj` exclusion, and
// two-file namespaces (`.cljc` compile-time half paired with `.cljs`/`.lcljs`).
{
  // 1. `.lcljs` entry file with reader conditionals at all optimization levels.
  const lcljsOnlyPaths = ["demo/entry_lcljs.lcljs"];
  const lcljsOnlySources = [
    "(ns demo.entry-lcljs)\n" +
    "(defmacro tag [] #?(:clj :jvm :lcljs :from-lcljs :cljs :from-cljs))\n" +
    "(pr-str [(tag) #?(:lcljs 42 :cljs 0 :default -1)])\n",
  ];
  for (const level of ["none", "prepare", "advanced"]) {
    const res = compile(lcljsOnlyPaths, lcljsOnlySources, "demo.entry-lcljs", level, true, false, false, false);
    check(
      res.error == null && res.warnings === "" && hosted(res.js) === "[:from-lcljs 42]",
      `lcljs entry @ ${level}: error=${res.error} warnings=${res.warnings} value=${hosted(res.js)}`,
    );
    const esm = compile(lcljsOnlyPaths, lcljsOnlySources, "demo.entry-lcljs", level, true, false, false, true);
    const chunked = compile_chunks(lcljsOnlyPaths, lcljsOnlySources, "demo.entry-lcljs", level, true, false, false);
    check(
      chunked.error == null && isDeepStrictEqual(chunked.files, ["demo.entry-lcljs.js"]) && chunked.chunks[0] === esm.js,
      `lcljs entry chunked @ ${level}: ${chunked.error ?? chunked.files}`,
    );
  }

  // 2. `.lcljs` shadows `.cljs` (broken `.cljs` proves it is never read), both
  // standalone and when paired with a sibling `.cljc` compile-time half.
  const shadowPaths = ["demo/main.cljs", "demo/override.lcljs", "demo/override.cljs"];
  const shadowSources = [
    "(ns demo.main (:require [demo.override :as o]))\n(pr-str [o/who (o/val-of)])\n",
    "(ns demo.override)\n(def who #?(:lcljs :lcljs-won :cljs :cljs-won))\n(defn val-of [] 7)\n",
    "(((syntax error in shadowed cljs proves it is never read",
  ];
  const shadowRes = compile(shadowPaths, shadowSources, "demo.main", "prepare", true, false, false, false);
  check(
    shadowRes.error == null && shadowRes.warnings === "" && hosted(shadowRes.js) === "[:lcljs-won 7]",
    `lcljs shadows cljs: error=${shadowRes.error} warnings=${shadowRes.warnings} value=${hosted(shadowRes.js)}`,
  );

  // 3. `.clj` files are never read: neither as a sole namespace nor as a
  // compile-time half beside `.cljs` or `.lcljs`.
  const onlyClj = compile(["demo/only.clj"], ["(ns demo.only)\n(def x 1)\n"], "demo.only", "prepare", true, false, false, false);
  check(
    onlyClj.error === 'namespace demo.only not found: expected demo/only.lcljs, .cljs or .cljc in explicit source roots; if demo.only is a JavaScript package, require it as a string: ["demo.only" :as ...]'
      && (onlyClj.error_file ?? null) === null
      && onlyClj.error_line === 0
      && onlyClj.error_column === 0,
    `sole .clj ignored: ${JSON.stringify([onlyClj.error, onlyClj.error_file ?? null, onlyClj.error_line, onlyClj.error_column])}`,
  );
  checkNoOutput("sole .clj ignored", onlyClj);

  for (const ext of ["cljs", "lcljs"]) {
    const cljIgnored = compile(
      [`demo/with_clj.${ext}`, "demo/with_clj.clj"],
      [`(ns demo.with-clj)\n(pr-str :from-${ext})\n`, "(((broken clj must never be read"],
      "demo.with-clj",
      "prepare",
      true,
      false,
      false,
      false,
    );
    check(
      cljIgnored.error == null && cljIgnored.warnings === "" && hosted(cljIgnored.js) === `:from-${ext}`,
      `.clj ignored beside .${ext}: error=${cljIgnored.error} value=${hosted(cljIgnored.js)}`,
    );
  }

  // 4. Two-file namespaces: `.cljc` + `.cljs` and `.cljc` + `.lcljs` (with a
  // broken `.cljs` proving `.lcljs` wins and pairs with `.cljc`), whose macros
  // and runtime vars are used from another namespace, with Var `:file` metadata
  // naming each definition's half.
  const twoFilePaths = [
    "app/util.cljc",
    "app/util.cljs",
    "app/fast.cljc",
    "app/fast.lcljs",
    "app/fast.cljs",
    "app/main.cljs",
  ];
  const twoFileSources = [
    "(ns app.util)\n" +
    "(defn scale [x] (* x 2))\n" +
    "(defmacro twice [x] `(+ ~x ~x))\n",
    "(ns app.util)\n" +
    "(defn compute [n] (twice n))\n",
    "(ns app.fast)\n" +
    "(defmacro wrap [x] `[#?(:lcljs :wrapped :cljs :wrong) ~x])\n",
    "(ns app.fast)\n" +
    "(defn run [n] #?(:lcljs (wrap (inc n)) :cljs (never-reached)))\n",
    "(((broken shadowed cljs in two-file lcljs namespace",
    "(ns app.main (:require [app.util :as u :refer [twice compute]] [app.fast :as f :refer [wrap run]]))\n" +
    "(pr-str [(twice 3) (compute 4) (u/scale 5) (wrap :ok) (run 9)\n" +
    "         (:file (meta #'u/scale)) (:file (meta #'u/compute)) (:file (meta #'f/run))])\n",
  ];
  const twoFileExpected = '[6 8 10 [:wrapped :ok] [:wrapped 10] "app/util.cljc" "app/util.cljs" "app/fast.lcljs"]';
  for (const level of ["none", "prepare", "advanced"]) {
    const res = compile(twoFilePaths, twoFileSources, "app.main", level, true, false, false, false);
    check(
      res.error == null && res.warnings === "" && hosted(res.js) === twoFileExpected,
      `two-file namespaces @ ${level}: error=${res.error} warnings=${res.warnings} value=${hosted(res.js)}`,
    );
    const esm = compile(twoFilePaths, twoFileSources, "app.main", level, true, false, false, true);
    const chunked = compile_chunks(twoFilePaths, twoFileSources, "app.main", level, true, false, false);
    check(
      chunked.error == null && isDeepStrictEqual(chunked.files, ["app.main.js"]) && chunked.chunks[0] === esm.js,
      `two-file chunked @ ${level}: ${chunked.error ?? chunked.files}`,
    );
  }

  // 5. Lazy chunked build with a `.lcljs` entry and a lazy two-file `.cljc` +
  // `.lcljs` feature module.
  const lazyTwoPaths = [
    "app/lazy_main.lcljs",
    "app/lazy_feat.cljc",
    "app/lazy_feat.lcljs",
  ];
  const lazyTwoSources = [
    "(ns app.lazy-main (:require [light.lazy :as lazy]))\n" +
    "(def feat (lazy/loadable app.lazy-feat/run))\n" +
    "(defn start [] (.then (lazy/load feat) (fn [f] (str #?(:lcljs \"ok:\" :cljs \"no:\") (f 20)))))\n" +
    "(.then (start) (fn [result] (js/console.log result)))\n",
    "(ns app.lazy-feat)\n" +
    "(defmacro double-plus [x] `(+ ~x ~x 2))\n",
    "(ns app.lazy-feat)\n" +
    "(defn run [n] #?(:lcljs (double-plus n) :cljs 0))\n",
  ];
  const lazyTwoChunked = compile_chunks(lazyTwoPaths, lazyTwoSources, "app.lazy-main", "advanced", true, false, false);
  check(lazyTwoChunked.error == null && lazyTwoChunked.warnings === "", `lazy two-file chunked: ${lazyTwoChunked.error ?? lazyTwoChunked.warnings}`);
  const lazyTwoManifest = checkManifest("lazy two-file chunked", lazyTwoChunked);
  if (lazyTwoManifest != null) {
    const record = runModules(lazyTwoChunked.files, lazyTwoChunked.chunks, lazyTwoManifest.startup);
    check(
      isDeepStrictEqual(record, { id: "app.lazy-main.js", outcome: { status: "returned", value: { $value: "undefined" } }, trace: [], stdout: "ok:42\n" }),
      `lazy two-file chunked run: ${JSON.stringify(record)}`,
    );
  }

  // 6. Warnings from BOTH halves of a two-file namespace match CLI format with
  // each half's exact virtual path, 1-based line, 1-based column, and byte span.
  const twoWarnPaths = ["app/foo.cljc", "app/foo.lcljs", "app/main.cljs"];
  const twoWarnSources = [
    "(ns app.foo)\n" +
    "(def from-cljc #?(:cljs 1 :lcljs 2))\n" +
    "(defn warn-cljc [] missing-in-cljc)\n" +
    "(defmacro make-var [sym v] `(def ~sym ~v))\n",
    "(ns app.foo)\n" +
    "(def from-lcljs #?(:cljs 10 :lcljs 20))\n" +
    "(make-var from-macro 30)\n" +
    "(defn warn-lcljs [] missing-in-lcljs)\n",
    "(ns app.main (:require [app.foo :as foo]))\n" +
    "(pr-str [foo/from-cljc foo/from-lcljs foo/from-macro])\n",
  ];
  const expectedTwoWarnings = [
    "WARNING: app/foo.cljc:2:27: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 39..45)",
    "WARNING: app/foo.cljc:3:20: Use of undeclared Var app.foo/missing-in-cljc [undeclared-var] (bytes 69..84)",
    "WARNING: app/foo.lcljs:2:29: :lcljs reader conditional branch after :cljs is never read; place :lcljs before :cljs [unreachable-reader-branch] (bytes 41..47)",
    "WARNING: app/foo.lcljs:4:21: Use of undeclared Var app.foo/missing-in-lcljs [undeclared-var] (bytes 98..114)",
  ].join("\n");
  const twoWarnRes = compile(twoWarnPaths, twoWarnSources, "app.main", "prepare", true, false, false, false);
  check(
    twoWarnRes.error == null && twoWarnRes.warnings === expectedTwoWarnings && hosted(twoWarnRes.js) === "[1 10 30]",
    `two-file per-half warnings: error=${twoWarnRes.error}\nactual:\n${twoWarnRes.warnings}\nexpected:\n${expectedTwoWarnings}`,
  );

  // 7. Two-file conflict diagnostics, located errors in either half, and
  // duplicate virtual path ambiguity errors match the CLI's exact text.
  const conflictCases = [
    [
      "duplicate def across halves",
      ["app/foo.cljc", "app/foo.cljs", "app/main.cljs"],
      ["(ns app.foo)\n(def x 1)\n", "(ns app.foo)\n(def x 2)\n", "(ns app.main (:require [app.foo]))\n"],
      "app.main",
      "app/foo.cljs",
      2,
      6,
      "app/foo.cljs:2:6: app.foo/x is defined in both halves: at app/foo.cljc:2:6 and at app/foo.cljs:2:6 (bytes 18..19)",
    ],
    [
      "phase conflict macro vs var",
      ["app/foo.cljc", "app/foo.cljs", "app/main.cljs"],
      ["(ns app.foo)\n(defmacro clash [x] x)\n", "(ns app.foo)\n(defn clash [x] x)\n", "(ns app.main (:require [app.foo]))\n"],
      "app.main",
      "app/foo.cljs",
      2,
      1,
      "app/foo.cljs:2:1: macro expansion: binding app.foo/clash cannot change between an ordinary Var and a compile-time macro; use distinct names for the two phases (at app/foo.cljc:2:11 and at app/foo.cljs:2:1) (bytes 13..31)",
    ],
    [
      "conflicting alias across halves",
      ["app/a.cljs", "app/b.cljs", "app/foo.cljc", "app/foo.cljs", "app/main.cljs"],
      [
        "(ns app.a) (def x 1)",
        "(ns app.b) (def x 2)",
        "(ns app.foo\n  (:require [app.a :as dep]))\n",
        "(ns app.foo\n  (:require [app.b :as dep]))\n",
        "(ns app.main (:require [app.foo]))\n",
      ],
      "app.main",
      "app/foo.cljs",
      2,
      24,
      "app/foo.cljs:2:24: conflicting namespace alias dep: bound to app.a at app/foo.cljc:2:24 and to app.b at app/foo.cljs:2:24 (bytes 35..38)",
    ],
    [
      "conflicting refer across halves",
      ["app/a.cljs", "app/b.cljs", "app/foo.cljc", "app/foo.cljs", "app/main.cljs"],
      [
        "(ns app.a) (def x 1)",
        "(ns app.b) (def x 2)",
        "(ns app.foo\n  (:require [app.a :refer [x]]))\n",
        "(ns app.foo\n  (:require [app.b :refer [x]]))\n",
        "(ns app.main (:require [app.foo]))\n",
      ],
      "app.main",
      "app/foo.cljs",
      2,
      14,
      "app/foo.cljs:2:14: conflicting refer x: refers to app.a/x at app/foo.cljc:2:14 and to app.b/x at app/foo.cljs:2:14 (bytes 25..30)",
    ],
    [
      "namespace mismatch in cljc half",
      ["app/bad.cljc", "app/bad.lcljs", "app/main.cljs"],
      ["(ns app.wrong)\n", "(ns app.bad)\n", "(ns app.main (:require [app.bad]))\n"],
      "app.main",
      "app/bad.cljc",
      1,
      5,
      "app/bad.cljc:1:5: declared namespace app.wrong does not match requested namespace app.bad (bytes 4..13)",
    ],
    [
      "namespace mismatch in lcljs half",
      ["app/bad.cljc", "app/bad.lcljs", "app/main.cljs"],
      ["(ns app.bad)\n", "(ns app.wrong)\n", "(ns app.main (:require [app.bad]))\n"],
      "app.main",
      "app/bad.lcljs",
      1,
      5,
      "app/bad.lcljs:1:5: declared namespace app.wrong does not match requested namespace app.bad (bytes 4..13)",
    ],
    [
      "compile error in cljc half",
      ["app/err.cljc", "app/err.lcljs", "app/main.cljs"],
      ["(ns app.err)\n(def x (let [a]))\n", "(ns app.err)\n(def y 1)\n", "(ns app.main (:require [app.err]))\n"],
      "app.main",
      "app/err.cljc",
      2,
      8,
      "app/err.cljc:2:8: macro expansion: while expanding let: binding vector requires binding/initializer pairs (bytes 20..29)",
    ],
    [
      "compile error in lcljs half",
      ["app/err.cljc", "app/err.lcljs", "app/main.cljs"],
      ["(ns app.err)\n(def x 1)\n", "(ns app.err)\n(def y (let [a]))\n", "(ns app.main (:require [app.err]))\n"],
      "app.main",
      "app/err.lcljs",
      2,
      8,
      "app/err.lcljs:2:8: macro expansion: while expanding let: binding vector requires binding/initializer pairs (bytes 20..29)",
    ],
    [
      "ambiguous duplicate lcljs path",
      ["app/dup.lcljs", "app/dup.lcljs"],
      ["(ns app.dup)\n1\n", "(ns app.dup)\n2\n"],
      "app.dup",
      null,
      0,
      0,
      "ambiguous namespace app.dup: app/dup.lcljs, app/dup.lcljs",
    ],
    [
      "ambiguous duplicate cljc compile half",
      ["app/dup.cljs", "app/dup.cljc", "app/dup.cljc"],
      ["(ns app.dup)\n1\n", "(ns app.dup)\n", "(ns app.dup)\n"],
      "app.dup",
      null,
      0,
      0,
      "ambiguous namespace app.dup: app/dup.cljc, app/dup.cljc",
    ],
  ];
  for (const [label, paths, sources, entry, expectedFile, expectedLine, expectedColumn, expectedError] of conflictCases) {
    const res = compile(paths, sources, entry, "prepare", true, false, false, false);
    check(
      res.error === expectedError
        && (res.error_file ?? null) === expectedFile
        && res.error_line === expectedLine
        && res.error_column === expectedColumn,
      `${label}:\n  got:      ${JSON.stringify([res.error, res.error_file ?? null, res.error_line, res.error_column])}\n  expected: ${JSON.stringify([expectedError, expectedFile, expectedLine, expectedColumn])}`,
    );
    checkNoOutput(label, res);
  }
  console.log("lcljs and two-file namespaces: checked");
}
// Compiles share this realm, but a global one compile's macros define is gone
// when the next one starts, even beside one they made non-configurable.
const LEAK = ['(ns demo.main)\n(defmacro leak [] (.defineProperty js/Object js/globalThis "leakedFixed" #js {:value 1}) (set! js/globalThis.leaked 42) nil)\n(leak)\n'];
const PEEK = ["(ns demo.main)\n(defmacro peek [] (js/String (.-leaked js/globalThis)))\n(peek)\n"];
check(compile(["demo/main.cljs"], LEAK, "demo.main", "none", true, false, false, false).error == null, "macros: the leaking compile failed");
const peeked = compile(["demo/main.cljs"], PEEK, "demo.main", "none", true, false, false, false);
check(hosted(peeked.js) === "undefined", `macros: a global leaked into the next compile: ${peeked.error ?? hosted(peeked.js)}`);
// Without the page's macro host the module has no engine for the macros a
// program defines itself (core macros such as `when` expand natively): the
// compile fails with the build's diagnostic and leaves the module usable.
{
  const pageHost = globalThis.lightCljsMacroHost;
  delete globalThis.lightCljsMacroHost;
  let hostless;
  try {
    hostless = compile(["demo/main.cljs"], ["(ns demo.main)\n(defmacro one [] 1)\n(one)\n"], "demo.main", "none", true, false, false, false);
  } finally {
    globalThis.lightCljsMacroHost = pageHost;
  }
  check(
    hostless.js == null && String(hostless.error).includes("this light-cljs build embeds no JavaScript engine; use a V8 build or supply a ScriptHost for compiler macros"),
    `macros without a macro host: ${hostless.error ?? hostless.js?.slice(0, 100)}`,
  );
  const again = compile(["demo/main.cljs"], ["(ns demo.main)\n(defmacro one [] 1)\n(one)\n"], "demo.main", "none", true, false, false, false);
  check(hosted(again.js) === "1", `macros after a compile without a macro host: ${again.error ?? hosted(again.js)}`);
}
console.log(`macros in this engine: ${macroCompiles} compiles checked`);

// The page compiles in compiler-worker.js through compiler.js. Here both run
// in a worker_threads worker behind an adapter that gives it the web worker
// globals it uses: its results are the direct compile's, a superseded request
// resolves stale, and stopping a compile that spins in a macro leaves a fresh
// worker that compiles correctly, while this thread keeps running.
const { createCompiler, namespaceFromPath, DEADLINE_MS, ALLOWANCE_MS } = await import(path.join(dist, "compiler.js"));
for (const [virtualPath, expected] of [
  ["demo/my_util.lcljs", { ok: true, namespace: "demo.my-util" }],
  ["demo/my_util.cljs", { ok: true, namespace: "demo.my-util" }],
  ["demo/my_util.cljc", { ok: true, namespace: "demo.my-util" }],
  ["core.lcljs", { ok: true, namespace: "core" }],
  [
    "demo/my_util.clj",
    {
      ok: false,
      error: 'Unsupported file path "demo/my_util.clj": playground files must end in .lcljs, .cljs, or .cljc (.clj files are not read)',
    },
  ],
  [
    "demo/notes.txt",
    {
      ok: false,
      error: 'Unsupported file path "demo/notes.txt": playground files must end in .lcljs, .cljs, or .cljc (.clj files are not read)',
    },
  ],
  [
    ".cljs",
    {
      ok: false,
      error: 'Unsupported file path ".cljs": playground files must end in .lcljs, .cljs, or .cljc (.clj files are not read)',
    },
  ],
]) {
  const actual = namespaceFromPath(virtualPath);
  check(
    isDeepStrictEqual(actual, expected),
    `namespaceFromPath(${JSON.stringify(virtualPath)}) = ${JSON.stringify(actual)}, expected ${JSON.stringify(expected)}`,
  );
}
const ADAPTER = `
const { parentPort, workerData } = require("node:worker_threads");
globalThis.self = globalThis;
globalThis.postMessage = (message) => parentPort.postMessage(message);
import(workerData.script).then(() => parentPort.on("message", (data) => self.onmessage({ data })));
`;
const compilerScript = pathToFileURL(path.join(dist, "compiler-worker.js")).href;
// Every thread started, terminated when the check ends. `observe`, when
// given, sees each message the thread posts before the page's handler does.
const threads = [];
function spawnWorker(observe) {
  const thread = new Worker(ADAPTER, { eval: true, workerData: { script: compilerScript } });
  threads.push(thread);
  const handle = {
    onmessage: null,
    onerror: null,
    postMessage: (message) => thread.postMessage(message),
    terminate: () => void thread.terminate(),
  };
  thread.on("message", (data) => {
    observe?.(data);
    handle.onmessage?.({ data });
  });
  thread.on("error", (error) => handle.onerror?.({ message: String(error) }));
  return handle;
}
const compiler = createCompiler({ spawn: spawnWorker, module: wasmModule });
const workerVersion = await compiler.ready;
check(workerVersion === version(), `worker version ${workerVersion}, page ${version()}`);

function request(paths, sources, entry, optimize) {
  return { paths, sources, entry, optimize, warnings: true, pseudo: false, sizes: optimize === "advanced" };
}
// What the page reads of a result, without the time.
function fields(result) {
  return ["js", "error", "error_file", "error_line", "error_column", "warnings", "size_report"].map((field) => result[field] ?? null);
}
function direct({ paths, sources, entry, optimize, warnings, pseudo, sizes }) {
  const result = compile(paths, sources, entry, optimize, warnings, pseudo, sizes, false);
  return fields(result);
}
async function checkWorkerCompile(label, compiled) {
  const outcome = await compiler.compile(compiled);
  check(outcome.status === "done", `worker ${label}: ${JSON.stringify(outcome)}`);
  if (outcome.status === "done") {
    check(isDeepStrictEqual(fields(outcome.result), direct(compiled)), `worker ${label}: ${JSON.stringify(outcome.result)} is not the direct compile`);
    check(typeof outcome.result.millis === "number", `worker ${label}: millis ${outcome.result.millis}`);
  }
  return outcome;
}
const examplePaths = (example) => example.files.map((file) => file.path);
const exampleSources = (example) => example.files.map((file) => file.source);
for (const example of EXAMPLES) {
  await checkWorkerCompile(`${example.id} @ advanced`, request(examplePaths(example), exampleSources(example), example.entry, "advanced"));
}
for (const example of EXAMPLES) {
  await checkWorkerCompile(`${example.id} @ none`, request(examplePaths(example), exampleSources(example), example.entry, "none"));
}
const hostedOutcome = await compiler.compile(request(["demo/main.cljs"], ENGINE, "demo.main", "none"));
check(hostedOutcome.status === "done" && hosted(hostedOutcome.result.js) === "true", `worker: macros did not run in this engine: ${JSON.stringify(hostedOutcome).slice(0, 200)}`);
await checkWorkerCompile("located error", request(["demo/main.cljs"], ["(ns demo.main)\n(defn f [x] (g x)"], "demo.main", "prepare"));
await checkWorkerCompile(
  "two-file lcljs + cljc",
  request(
    ["app/two.cljc", "app/two.lcljs", "app/main.cljs"],
    [
      "(ns app.two)\n(defmacro inc2 [x] `(+ ~x 2))\n",
      "(ns app.two)\n(defn run [n] #?(:lcljs (inc2 n) :cljs 0))\n",
      "(ns app.main (:require [app.two :refer [inc2 run]]))\n(pr-str [(inc2 1) (run 10)])\n",
    ],
    "app.main",
    "prepare",
  ),
);
const warned = await checkWorkerCompile("warning", request(["demo/main.cljs"], ["(ns demo.main)\n(defn f [x] (g x))\n1"], "demo.main", "prepare"));
check(warned.result?.warnings.includes("undeclared"), `worker warning: ${JSON.stringify(warned.result?.warnings)}`);
check(!compiler.cancel(), "worker: cancel with nothing pending reports a cancelled compile");

// Two requests back to back: the first one's result is dropped.
const [first, second] = EXAMPLES;
const superseded = compiler.compile(request(examplePaths(first), exampleSources(first), first.entry, "none"));
const newest = checkWorkerCompile(`${second.id} after ${first.id}`, request(examplePaths(second), exampleSources(second), second.entry, "none"));
check((await superseded).status === "stale", `worker: the superseded compile resolved ${JSON.stringify(await superseded)}`);
await newest;

// A macro that spins until the 10 s session deadline, stopped after 1 s.
// Macros have no deadline inside JavaScript: Stop ends such a compile at
// once, and the watchdog below ends it after the deadline.
let ticks = 0;
{
  const spin = compiler.compile(
    request(["demo/spin.cljs"], ["(ns demo.spin)\n(defmacro spin [] (loop [i 0] (if (< i 1e15) (recur (inc i)) i)))\n(spin)\n"], "demo.spin", "none"),
  );
  let spinOutcome = null;
  spin.then((outcome) => (spinOutcome = outcome));
  const ticker = setInterval(() => (ticks += 1), 20);
  await new Promise((resolve) => setTimeout(resolve, 1000));
  clearInterval(ticker);
  check(spinOutcome == null && compiler.busy, `worker: the spinning compile settled early: ${JSON.stringify(spinOutcome)}`);
  check(ticks >= 10, `worker: this thread ticked ${ticks} times in 1 s while the compile ran`);
  const workersBefore = threads.length;
  check(compiler.cancel(), "worker: cancel found no pending compile");
  check((await spin).status === "cancelled", `worker: the stopped compile resolved ${JSON.stringify(await spin)}`);
  check(threads.length === workersBefore + 1 && !compiler.busy, `worker: ${threads.length - workersBefore} workers started by cancel`);
  const after = await checkWorkerCompile(`${first.id} after cancel`, request(examplePaths(first), exampleSources(first), first.entry, "prepare"));
  if (after.status === "done") {
    const text = String(run(after.result.js).value);
    check(text === first.expect, `worker ${first.id} after cancel: value ${text}, expected ${first.expect}`);
  }
}

// compiler.js's watchdog ends a spinning compile on its own after the 10 s
// deadline (light-cljs-356), with the located diagnostic an engine that
// checks the deadline itself gives. The cases exercise a macro
// that spins, a macro whose helper (a unit the macro's call registers
// through the compiler) spins, and a newer compile queued behind a spinning
// one, which then runs. They run at once, each in its own worker, while this
// thread keeps ticking.
// The deadline at the call at `line`:`column` to `spin`, defined on line
// `definition` (bytes `bytes`).
const deadlineAt = (line, column, definition, bytes) => [
  null,
  `demo/spin.cljs:${line}:${column}: macro expansion: while expanding spin: demo/spin.cljs:${line}:${column}: macro demo.spin/spin: JavaScript session deadline exceeded; definition demo/spin.cljs:${definition}:1 (bytes ${bytes})`,
  "demo/spin.cljs",
  line,
  column,
  "",
  "",
];
const SPINS = [
  ["spinning macro", "(ns demo.spin)\n(defmacro spin [] (loop [i 0] (if (< i 1e15) (recur (inc i)) i)))\n(spin)\n", deadlineAt(3, 1, 2, "81..87")],
  [
    "spinning helper",
    "(ns demo.spin)\n(defn helper [] (loop [i 0] (if (< i 1e15) (recur (inc i)) i)))\n(defmacro spin [] (helper))\n(def x 1)\n  (spin)\n",
    deadlineAt(5, 3, 3, "119..125"),
  ],
  // Past the worker's first 500 ms, which it does not report.
  [
    "macro spinning after a slow one",
    "(ns demo.spin)\n(defmacro slow [] (let [t (js/Date.now)] (loop [] (when (< (- (js/Date.now) t) 700) (recur)))) nil)\n(defmacro spin [] (loop [i 0] (if (< i 1e15) (recur (inc i)) i)))\n(slow)\n(spin)\n",
    deadlineAt(5, 1, 3, "188..194"),
  ],
];
// The deadline without a location, and a result a double claims.
const UNLOCATED = [null, "JavaScript session deadline exceeded", null, 0, 0, "", ""];
const OK_RESULT = { js: "1", error: null, error_file: null, error_line: 0, error_column: 0, warnings: "", size_report: "", millis: 1 };
// A worker double that is ready, says "started" for each compile, keeps
// the compile messages and then does `script(message, reply)`.
function scriptedWorker(script) {
  const handle = {
    onmessage: null,
    onerror: null,
    compiles: [],
    postMessage(message) {
      const reply = (data) => queueMicrotask(() => handle.onmessage?.({ data }));
      if (message.type === "init") return reply({ type: "ready", version: version() });
      handle.compiles.push(message);
      reply({ type: "started", id: message.id });
      script(message, reply);
    },
    terminate() {},
  };
  return handle;
}
// A replay whose fingerprint is not the trace at its call says so.
{
  const thread = spawnWorker();
  const answer = new Promise((resolve) => (thread.onmessage = ({ data }) => data.type === "compiled" && resolve(data)));
  thread.postMessage({ type: "init", module: wasmModule });
  thread.postMessage({ type: "compile", id: 1, ...request(["demo/spin.cljs"], [SPINS[0][1]], "demo.spin", "none"), stopAt: 0, fingerprint: 1 });
  const replayed = await answer;
  check(replayed.stopped === false && String(replayed.result.error).includes("JavaScript session deadline exceeded"), `replay with another fingerprint: ${JSON.stringify(replayed).slice(0, 300)}`);
  thread.terminate();
}
const watchdogStart = performance.now();
let watchdogTicks = 0;
const watchdogTicker = setInterval(() => (watchdogTicks += 1), 20);
const watched = await Promise.all([
  ...SPINS.map(async ([name, source, expected]) => {
    const browser = createCompiler({ spawn: spawnWorker, module: wasmModule });
    const begun = performance.now();
    const outcome = await browser.compile(request(["demo/spin.cljs"], [source], "demo.spin", "none"));
    outcome.elapsed = performance.now() - begun;
    check(outcome.status === "done", `watchdog, ${name}: ${JSON.stringify(outcome).slice(0, 300)}`);
    if (outcome.status !== "done") return null;
    check(isDeepStrictEqual(fields(outcome.result), expected), `watchdog, ${name}: ${JSON.stringify(fields(outcome.result))} is not ${JSON.stringify(expected)}`);
    check(outcome.elapsed >= DEADLINE_MS && outcome.elapsed < DEADLINE_MS + 3000, `watchdog, ${name}: ended after ${outcome.elapsed.toFixed(0)} ms`);
    check(outcome.result.millis >= DEADLINE_MS && !browser.busy, `watchdog, ${name}: millis ${outcome.result.millis}, busy ${browser.busy}`);
    // The compiler that replayed it compiles correctly afterwards.
    const after = await browser.compile(request(examplePaths(first), exampleSources(first), first.entry, "none"));
    check(after.status === "done" && String(run(after.result.js).value) === first.expect, `watchdog, ${name}: then ${JSON.stringify(after).slice(0, 200)}`);
    return `${name} ${outcome.elapsed.toFixed(0)} ms`;
  }),
  (async () => {
    const queued = createCompiler({ spawn: spawnWorker, module: wasmModule });
    const spinning = queued.compile(request(["demo/spin.cljs"], [SPINS[0][1]], "demo.spin", "none"));
    const begun = performance.now();
    const newest = request(examplePaths(first), exampleSources(first), first.entry, "prepare");
    const outcome = await queued.compile(newest);
    const elapsed = performance.now() - begun;
    check((await spinning).status === "stale", `watchdog, queued: the spinning compile resolved ${JSON.stringify(await spinning).slice(0, 200)}`);
    check(outcome.status === "done" && isDeepStrictEqual(fields(outcome.result), direct(newest)), `watchdog, queued: ${JSON.stringify(outcome).slice(0, 200)}`);
    check(elapsed >= DEADLINE_MS && elapsed < DEADLINE_MS + 3000, `watchdog, queued: ran after ${elapsed.toFixed(0)} ms`);
    return `queued ${elapsed.toFixed(0)} ms`;
  })(),
  // A macro that leaves a spinning timer behind compiles, but its worker
  // never starts the next compile: that one is sent to a fresh worker.
  // The timer says when it starts spinning, and the next compile is sent
  // only then: a worker descheduled between posting "compiled" and going
  // back to its event loop (as on a loaded CI runner) takes a compile sent
  // sooner in the same batch of messages, before its timers run, and
  // compiles it at once.
  (async () => {
    let spinning;
    const leftBehind = new Promise((resolve) => (spinning = resolve));
    const observe = (data) => data?.type === "left behind" && spinning();
    const left = createCompiler({ spawn: () => spawnWorker(observe), module: wasmModule });
    const LATER = [
      '(ns demo.main)\n(defmacro later [] (js/setTimeout (fn [] (js/postMessage (js-obj "type" "left behind")) (loop [i 0] (if (< i 1e15) (recur (inc i)) i))) 0) 1)\n(later)\n',
    ];
    const leaving = await left.compile(request(["demo/main.cljs"], LATER, "demo.main", "none"));
    check(leaving.status === "done" && leaving.result.error == null, `watchdog, timer left behind: ${JSON.stringify(leaving).slice(0, 200)}`);
    let waiting;
    const spun = await Promise.race([leftBehind.then(() => true), new Promise((resolve) => (waiting = setTimeout(resolve, DEADLINE_MS, false)))]);
    clearTimeout(waiting);
    check(spun, "watchdog, timer left behind: the timer never started");
    const begun = performance.now();
    const next = request(examplePaths(first), exampleSources(first), first.entry, "none");
    const outcome = await left.compile(next);
    const elapsed = performance.now() - begun;
    check(outcome.status === "done" && isDeepStrictEqual(fields(outcome.result), direct(next)), `watchdog, after a timer left behind: ${JSON.stringify(outcome).slice(0, 200)}`);
    check(elapsed >= DEADLINE_MS && elapsed < DEADLINE_MS + 3000, `watchdog, after a timer left behind: ran after ${elapsed.toFixed(0)} ms`);
    return `timer left behind ${elapsed.toFixed(0)} ms`;
  })(),
  // A spin that starts 8 s in is not replayed, since the replay would redo
  // those 8 s: it ends at the deadline, without a location.
  (async () => {
    const late = createCompiler({ spawn: spawnWorker, module: wasmModule });
    const source = SPINS[2][1].replace(" 700)", " 8000)");
    const begun = performance.now();
    const outcome = await late.compile(request(["demo/spin.cljs"], [source], "demo.spin", "none"));
    const elapsed = performance.now() - begun;
    check(outcome.status === "done" && isDeepStrictEqual(fields(outcome.result), UNLOCATED), `watchdog, late spin: ${JSON.stringify(outcome).slice(0, 300)}`);
    check(elapsed >= DEADLINE_MS && elapsed < DEADLINE_MS + 1000 && !late.busy, `watchdog, late spin: ended after ${elapsed.toFixed(0)} ms, busy ${late.busy}`);
    return `late spin ${elapsed.toFixed(0)} ms`;
  })(),
  // Probes and replays that do not stop where they should, through worker
  // doubles: each gives the deadline without a location, within the
  // allowance, and the next compile runs in a real worker.
  ...[
    // Nothing reported, so a probe; it compiles after all.
    ["probe that completes", false, true, { quiet: 0 }],
    // Call 3 reported open, so a replay to it; that does not stop there.
    ["replay that takes another path", true, true, { stopAt: 3, fingerprint: 77 }],
    ["replay that never ends", true, false, { stopAt: 3, fingerprint: 77 }],
  ].map(async ([name, reported, completes, mode]) => {
    const rerun = scriptedWorker((message, reply) => completes && reply({ type: "compiled", id: message.id, result: OK_RESULT, stopped: false }));
    const doubles = [scriptedWorker((message, reply) => reported && reply([3, 77])), rerun];
    const scripted = createCompiler({ spawn: () => doubles.shift() ?? spawnWorker(), module: wasmModule });
    const begun = performance.now();
    const outcome = await scripted.compile(request(["demo/spin.cljs"], [SPINS[0][1]], "demo.spin", "none"));
    const elapsed = performance.now() - begun;
    check(outcome.status === "done" && isDeepStrictEqual(fields(outcome.result), UNLOCATED) && outcome.result.millis >= DEADLINE_MS, `watchdog, ${name}: ${JSON.stringify(outcome).slice(0, 300)}`);
    check(elapsed >= DEADLINE_MS && elapsed < DEADLINE_MS + ALLOWANCE_MS + 1000 && !scripted.busy && doubles.length === 0, `watchdog, ${name}: ended after ${elapsed.toFixed(0)} ms, busy ${scripted.busy}, ${doubles.length} doubles unused`);
    const rerunMode = { quiet: rerun.compiles[0]?.quiet, stopAt: rerun.compiles[0]?.stopAt, fingerprint: rerun.compiles[0]?.fingerprint };
    check(rerun.compiles.length === 1 && isDeepStrictEqual(rerunMode, { quiet: undefined, stopAt: undefined, fingerprint: undefined, ...mode }), `watchdog, ${name}: rerun as ${JSON.stringify(rerun.compiles)}`);
    // A double that answered is kept, as a healthy worker; one that never
    // did was replaced by a real worker.
    const after = await scripted.compile(request(examplePaths(first), exampleSources(first), first.entry, "none"));
    const kept = completes ? rerun.compiles.length === 2 && after.result?.js === OK_RESULT.js : String(run(after.result.js).value) === first.expect;
    check(after.status === "done" && kept, `watchdog, ${name}: then ${JSON.stringify(after).slice(0, 200)}`);
    return `${name} ${elapsed.toFixed(0)} ms`;
  }),
]);
clearInterval(watchdogTicker);
const watchdogMillis = performance.now() - watchdogStart;
check(watchdogTicks >= watchdogMillis / 20 / 4, `watchdog: this thread ticked ${watchdogTicks} times in ${watchdogMillis.toFixed(0)} ms`);
console.log(`watchdog: ${watched.join(", ")}, without Stop`);

// A worker that fails is dropped: its pending compiles resolve failed (the
// older one stale) and the next compile starts a fresh worker. The doubles
// fail the way compiler-worker.js reports a panic, and the way a worker
// that throws does; one failing before it is ready rejects `ready`.
function failingWorker(how) {
  const handle = {
    onmessage: null,
    onerror: null,
    terminated: false,
    postMessage(message) {
      const reply = (data) => queueMicrotask(() => handle.onmessage?.({ data }));
      if (message.type === "init" && how !== "before ready") reply({ type: "ready", version: version() });
      else if (how === "error") queueMicrotask(() => handle.onerror?.({ message: "worker threw" }));
      else if (message.type === "compile" || how === "before ready") reply({ type: "failed", id: message.id, error: "the compiler crashed" });
    },
    terminate() {
      handle.terminated = true;
    },
  };
  return handle;
}
for (const how of ["failed", "error", "before ready"]) {
  const double = failingWorker(how);
  const doubles = [double];
  const recovering = createCompiler({ spawn: () => doubles.shift() ?? spawnWorker(), module: wasmModule });
  const failure = await recovering.ready.then((ready) => `ready ${ready}`, (error) => `rejected ${error.message}`);
  check(failure.startsWith(how === "before ready" ? "rejected" : "ready"), `worker ${how}: ${failure}`);
  const older = recovering.compile(request(examplePaths(first), exampleSources(first), first.entry, "none"));
  const newer = recovering.compile(request(examplePaths(first), exampleSources(first), first.entry, "none"));
  // A worker that failed before it was ready is gone before these start.
  const outcomes = [await older, await newer];
  const expected = how === "before ready" ? "done" : "failed";
  check(
    outcomes[0].status === "stale" && outcomes[1].status === expected && double.terminated && !recovering.busy && doubles.length === 0,
    `worker ${how}: ${JSON.stringify(outcomes).slice(0, 200)}, terminated ${double.terminated}, busy ${recovering.busy}`,
  );
  const recovered = how === "before ready" ? outcomes[1] : await recovering.compile(request(examplePaths(first), exampleSources(first), first.entry, "none"));
  check(
    recovered.status === "done" && isDeepStrictEqual(fields(recovered.result), direct(request(examplePaths(first), exampleSources(first), first.entry, "none"))),
    `worker ${how}: after the failure ${JSON.stringify(recovered).slice(0, 200)}`,
  );
}
console.log(`compiler worker: a compile stopped after ${ticks} ticks of this thread, three failures recovered`);
await Promise.all(threads.map((thread) => thread.terminate()));

if (failures) {
  console.error(`${failures} check(s) failed`);
  process.exit(1);
}
console.log("playground check passed");
