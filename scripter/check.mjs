// End-to-end Node check of a built scripter/dist:
// - Verifies the WASM module has no ambient `env` imports and remaps source maps.
// - Boots light-cljs-scripter.js against compiler-worker.js in a Node worker_threads
//   worker (same message protocol as a browser Web Worker).
// - Exercises incremental evalString, user defmacros (same-ns and cross-ns),
//   bundled stdlibs, virtual source registration (.lcljs/.cljs/.cljc precedence,
//   two-file namespaces, .clj rejection), JS package interop via registerPackage,
//   namespace override + restoreNamespace synchronization, directive return values,
//   strict vs warning mode (including a throwing onWarning callback), error recovery
//   (syntax error, throwing macro, single-form runtime throw), terminal failure
//   handling & reset() (bridge depth limit, mid-script runtime divergence, dead
//   worker, watchdog timeout on spinning macro), phase isolation, duplicate
//   explicit identity isolation, DOM-style evalScriptTags (retry after failure,
//   concurrent batch ordering, data-lazy + eager data-path non-duplication, reload
//   unbinding deleted vars), and the full bundled index.html demo (including its
//   initial re-entrant `(run!)` scratchpad evaluation).
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { Worker } from "node:worker_threads";

const here = path.dirname(fileURLToPath(import.meta.url));
const dist = path.join(here, "dist");
const pkg = path.join(dist, "pkg");

const wasmPath = path.join(pkg, "light_cljs_scripter_bg.wasm");
const wasmBytes = fs.readFileSync(wasmPath);
const wasmModule = await WebAssembly.compile(wasmBytes);

let failures = 0;
let passed = 0;
function check(condition, message) {
  if (!condition) {
    failures += 1;
    console.error("FAIL:", message);
  } else {
    passed += 1;
  }
}

function withTimeout(promise, ms, label) {
  let timer = null;
  return Promise.race([
    promise.finally(() => {
      if (timer !== null) clearTimeout(timer);
    }),
    new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`timed out after ${ms} ms: ${label}`)), ms);
    }),
  ]);
}

// 1. WASM module hygiene + direct source map sanity check
check(
  WebAssembly.Module.imports(wasmModule).every((entry) => entry.module !== "env"),
  "wasm module must not require ambient `env` imports",
);

{
  const { default: init, ScripterSession, serve_macro_host } = await import(
    pathToFileURL(path.join(pkg, "light_cljs_scripter.js")).href
  );
  const { createMacroHost } = await import(
    pathToFileURL(path.join(dist, "macro-host.js")).href
  );
  await init({ module_or_path: wasmModule });
  const prevHost = globalThis.lightCljsMacroHost;
  globalThis.lightCljsMacroHost = createMacroHost((...req) => serve_macro_host(...req));
  try {
    const direct = new ScripterSession("map-check", true);
    try {
      const compiled = JSON.parse(
        direct.compile_source("virtual/test.cljs", "(ns virtual.test)\n(def a 1)\n", "load"),
      );
      const loadAction = compiled.actions.find((a) => a.kind === "load");
      const unit = loadAction?.units?.[0];
      check(unit && !unit.js.includes("//# sourceURL="), "unit.js strips embedded sourceURL trailer");
      const map = unit?.sourceMap ? JSON.parse(unit.sourceMap) : null;
      check(
        Array.isArray(map?.sourcesContent) && map.sourcesContent[0]?.includes("(def a 1)"),
        "remapped sourceMap embeds sourcesContent",
      );
    } finally {
      direct.free();
    }
  } finally {
    if (prevHost === undefined) delete globalThis.lightCljsMacroHost;
    else globalThis.lightCljsMacroHost = prevHost;
  }
}

const { createSession, registerPackage, SCRIPT_TYPE } = await import(
  pathToFileURL(path.join(dist, "light-cljs-scripter.js")).href
);

const WORKER_ADAPTER = `
const { parentPort, workerData } = require("node:worker_threads");
globalThis.self = globalThis;
globalThis.postMessage = (message) => parentPort.postMessage(message);
import(workerData.script).then(() => {
  parentPort.on("message", (data) => self.onmessage({ data }));
});
`;

const workerScriptUrl = pathToFileURL(path.join(dist, "compiler-worker.js")).href;
const threads = [];
function createNodeWorker() {
  const thread = new Worker(WORKER_ADAPTER, {
    eval: true,
    workerData: { script: workerScriptUrl },
  });
  threads.push(thread);
  return thread;
}

const warnings = [];
let throwInWarning = false;
const session = createSession({
  identity: "check-main",
  createWorker: createNodeWorker,
  wasmModule,
  onWarning: (w) => {
    warnings.push(w);
    if (throwInWarning) throw new Error("logger failed");
  },
});

try {
  const info = await session.ready();
  check(typeof info.version === "string" && info.version.length > 0, `version present: ${info.version}`);
  check(info.runtimeGlobal.startsWith("__lightRuntime$"), `runtimeGlobal: ${info.runtimeGlobal}`);

  // 2. Basic evalString & persistent data + prStr
  const sum = await session.evalString("(+ 1 2 3)");
  check(sum === 6, `(+ 1 2 3) === 6, got ${sum}`);

  const data = await session.evalString("{:nums (mapv #(* % %) (range 1 5)) :ok true}");
  check(
    session.prStr(data) === "{:nums [1 4 9 16], :ok true}",
    `prStr mismatch: ${session.prStr(data)}`,
  );

  // 3. Incremental state across calls
  await session.evalString("(def counter (atom 10))");
  const bumped = await session.evalString("(swap! counter + 5)");
  check(bumped === 15, `atom swap! across calls === 15, got ${bumped}`);

  // 4. Bundled standard libraries + directive return values
  const dirOnly = await session.evalString("7 (ns check.dir-result)");
  check(dirOnly === null, `trailing ns directive should return null, got ${dirOnly}`);

  const joined = await session.evalString(`
    (ns check.stdlib
      (:require [clojure.string :as str]
                [clojure.set :as set]))
    (str (str/upper-case "light") "-" (count (set/union #{1 2} #{2 3})))
  `);
  check(joined === "LIGHT-3", `stdlib require returned ${joined}`);

  // 5. Namespace override & restoreNamespace synchronization
  await session.evalString("(ns check.base)");
  const nsOverride = await session.evalString("[::x (str *ns*)]", {
    namespace: "check.tmp",
    restoreNamespace: true,
  });
  check(
    session.prStr(nsOverride) === '[:check.tmp/x "check.tmp"]',
    `namespace override + *ns* synced, got ${session.prStr(nsOverride)}`,
  );
  check(
    session.namespace() === "check.base",
    `namespace() restored to check.base, got ${session.namespace()}`,
  );
  const runtimeNsAfterRestore = await session.evalString("(str *ns*)");
  check(
    runtimeNsAfterRestore === "check.base",
    `runtime *ns* restored to check.base, got ${runtimeNsAfterRestore}`,
  );
  await session.evalString("(ns check.ephemeral) 1", { restoreNamespace: true });
  check(
    session.namespace() === "check.base",
    `restoreNamespace without explicit namespace restores previous ns, got ${session.namespace()}`,
  );

  // 6. User defmacro with helper, gensym, recursion, and phase isolation
  const macroResult = await session.evalString(`
    (ns check.macros)
    (defn helper-double [x] (* 2 x))
    (defmacro doubled-sum [a b]
      (set! js/globalThis.__scripterMacroLeak "leaked")
      \`(let [x# ~(helper-double a)
             y# ~(helper-double b)]
         (+ x# y#)))
    (doubled-sum 3 4)
  `);
  check(macroResult === 14, `macro with helper returned ${macroResult}`);
  check(
    !("__scripterMacroLeak" in globalThis),
    "macro globals in worker must not leak onto the main thread",
  );

  // 7. Requiring an inline-defined namespace (both functions and macros)
  const crossNs = await session.evalString(`
    (ns check.consumer
      (:require [check.macros :as m :refer [doubled-sum]]))
    (+ (doubled-sum 5 6) (m/helper-double 1))
  `);
  check(crossNs === 24, `cross-ns macro + fn require returned ${crossNs}`);

  // 8. Single script containing multiple namespaces
  const multiNs = await session.evalString(
    `
    (ns check.part-a)
    (def seed 100)
    (ns check.part-b
      (:require [check.part-a :as a]))
    (+ a/seed 23)
    `,
    { file: "multi.cljs", mode: "load" },
  );
  check(multiNs === 123, `multi-ns single script returned ${multiNs}`);

  // 9. Virtual source registration: .lcljs shadows .cljs, two-file .cljc + .cljs, .clj rejected
  await session.registerSource("virt/shadowed.cljs", "(ns virt.shadowed) (def which :cljs)");
  await session.registerSource("virt/shadowed.lcljs", "(ns virt.shadowed) (def which :lcljs)");
  await session.registerSource(
    "virt/two_file.cljc",
    "(ns virt.two-file) (defmacro tag-it [x] `[:tagged ~x])",
  );
  await session.registerSource(
    "virt/two_file.cljs",
    "(ns virt.two-file) (defn wrap [x] (tag-it x))",
  );
  const virtOut = await session.evalString(`
    (ns check.virt
      (:require [virt.shadowed :as s]
                [virt.two-file :as tf]))
    (pr-str [s/which (tf/wrap 7)])
  `);
  check(virtOut === "[:lcljs [:tagged 7]]", `virtual sources returned ${virtOut}`);

  let cljErr = null;
  try {
    await session.registerSource("bad/file.clj", "(ns bad.file)");
  } catch (err) {
    cljErr = err;
  }
  check(cljErr !== null, "registerSource rejects .clj paths");

  // 10. Reload unbinds deleted vars from eagerly loaded inline namespace, and failed
  //     inline `ns` does not block subsequent require of a corrected file.
  await session.evalString("(ns check.reloadable) (def old 42) (def keep 1)", {
    file: "check/reloadable.cljs",
    mode: "load",
  });
  await session.registerSource("check/reloadable.cljs", "(ns check.reloadable) (def keep 3)");
  const afterReload = await session.evalString(`
    (ns check.reload-caller)
    (require '[check.reloadable :as r] :reload)
    (pr-str [r/old r/keep])
  `);
  check(afterReload === "[nil 3]", `reload unbound deleted var: ${afterReload}`);

  let brokenInlineErr = null;
  try {
    await session.evalString("(ns check.fixable) (def a", { file: "fixable.cljs", mode: "load" });
  } catch (err) {
    brokenInlineErr = err;
  }
  check(brokenInlineErr !== null, "broken inline ns fails");
  await session.registerSource("check/fixable.cljs", "(ns check.fixable) (def ok 88)");
  const fixedVal = await session.evalString(
    "(ns check.use-fixable (:require [check.fixable :as f])) f/ok",
  );
  check(fixedVal === 88, `failed inline ns did not block subsequent require: ${fixedVal}`);

  // 11. JS package registration (`registerPackage`)
  registerPackage("demo-math-pkg", {
    multiply: (a, b) => a * b,
    answer: 42,
  });
  const pkgOut = await session.evalString(`
    (ns check.pkg
      (:require ["demo-math-pkg" :as math]))
    (+ (math/multiply 3 4) math/answer)
  `);
  check(pkgOut === 54, `registerPackage interop returned ${pkgOut}`);

  // 12. Strict mode vs warning mode + throwing onWarning callback does not break sync
  await session.setWarningMode(false);
  let strictErr = null;
  try {
    await session.evalString("(ns check.strict) undeclared-var");
  } catch (err) {
    strictErr = err;
  }
  check(strictErr && strictErr.phase === "compile", "strict mode rejects undeclared var");
  await session.setWarningMode(true);
  throwInWarning = true;
  const warnedCountBefore = warnings.length;
  const warnedVal = await session.evalString("(ns check.warn-ok) (def z 9) [undeclared-var z]");
  throwInWarning = false;
  check(warnings.length > warnedCountBefore, "warning mode delivered warning");
  check(
    session.prStr(warnedVal) === "[nil 9]",
    `throwing onWarning did not abort execution: ${session.prStr(warnedVal)}`,
  );

  // 13. Recoverable errors: syntax error, throwing macro, and single-form runtime throw
  let syntaxErr = null;
  try {
    await session.evalString("(+ 1 2", { file: "broken.cljs" });
  } catch (err) {
    syntaxErr = err;
  }
  check(
    syntaxErr && syntaxErr.phase === "compile" && syntaxErr.file === "broken.cljs",
    `syntax error should be located compile error, got: ${syntaxErr}`,
  );

  let macroErr = null;
  try {
    await session.evalString(
      `
      (ns check.errors)
      (defmacro kaboom [] (throw (js/Error. "macro-exploded")))
      (kaboom)
      `,
      { file: "boom.cljs" },
    );
  } catch (err) {
    macroErr = err;
  }
  check(
    macroErr && String(macroErr.message).includes("macro-exploded"),
    `macro error should report thrown message, got: ${macroErr}`,
  );

  let runtimeErr = null;
  try {
    await session.evalString('(throw (js/Error. "single-form-throw"))');
  } catch (err) {
    runtimeErr = err;
  }
  check(
    runtimeErr && String(runtimeErr.message).includes("single-form-throw") && !session.isTerminal(),
    "single-form runtime throw leaves session non-terminal",
  );

  const recovered = await session.evalString(`
    (ns check.recovery
      (:require [check.macros :refer [doubled-sum]]))
    (doubled-sum 10 11)
  `);
  check(recovered === 42, `session recovery after recoverable errors returned ${recovered}`);

  // 14. DOM-like evalScriptTags: retry after failure, concurrent batch ordering,
  //     data-lazy + eager data-path non-duplication, and full index.html demo (including `(run!)`)
  const originalFetch = globalThis.fetch;
  let releaseSlowFetch = null;
  globalThis.fetch = async (url) => {
    const clean = String(url).replace(/^\//, "");
    if (clean === "virtual-slow.cljs") {
      await new Promise((resolve) => {
        releaseSlowFetch = resolve;
      });
      return {
        ok: true,
        status: 200,
        statusText: "OK",
        text: async () => "(ns slow.dep) (def ready-val 77)",
      };
    }
    const filePath = path.join(dist, clean);
    if (!fs.existsSync(filePath)) {
      return { ok: false, status: 404, statusText: "Not Found", text: async () => "" };
    }
    return {
      ok: true,
      status: 200,
      statusText: "OK",
      text: async () => fs.readFileSync(filePath, "utf8"),
    };
  };

  function makeTag({ src = null, text = "", lazy = false, dataPath = null, id = "" }) {
    const attrs = new Map();
    if (src !== null) attrs.set("src", src);
    if (lazy) attrs.set("data-lazy", "");
    if (dataPath !== null) attrs.set("data-path", dataPath);
    return {
      id,
      textContent: text,
      dataset: {},
      getAttribute: (name) => (attrs.has(name) ? attrs.get(name) : null),
      hasAttribute: (name) => attrs.has(name),
    };
  }

  try {
    // 14a. Failed tag does NOT consume itself or later tags; fixing it and retrying succeeds.
    const brokenTag = makeTag({ id: "retry-1", text: "(ns retry.a) (def x" });
    const laterTag = makeTag({ id: "retry-2", text: "(ns retry.b (:require [retry.a :as a])) (+ a/x 1)" });
    const retryDoc = {
      querySelectorAll: (s) => (s === `script[type="${SCRIPT_TYPE}"]` ? [brokenTag, laterTag] : []),
    };
    let retryErr = null;
    try {
      await session.evalScriptTags(retryDoc);
    } catch (err) {
      retryErr = err;
    }
    check(retryErr !== null, "malformed script tag rejects evalScriptTags");
    brokenTag.textContent = "(ns retry.a) (def x 99)";
    const retryOk = await session.evalScriptTags(retryDoc);
    check(
      retryOk.length === 2 && retryOk[1].value === 100,
      `retry after fixing script tag ran both tags -> 100, got ${JSON.stringify(retryOk)}`,
    );

    // 14b. Concurrent evalScriptTags calls preserve batch order (slow fetch finishes first).
    const orderTags = [makeTag({ src: "virtual-slow.cljs" })];
    const orderDoc = {
      querySelectorAll: (s) => (s === `script[type="${SCRIPT_TYPE}"]` ? [...orderTags] : []),
    };
    const firstBatch = session.evalScriptTags(orderDoc);
    // Wait a tick so batch 1 has started fetching, then append a dependent tag and call again.
    await new Promise((r) => setTimeout(r, 10));
    orderTags.push(
      makeTag({
        id: "depends-on-slow",
        text: "(ns slow.consumer (:require [slow.dep :as d])) (+ d/ready-val 3)",
      }),
    );
    const secondBatch = session.evalScriptTags(orderDoc);
    releaseSlowFetch();
    const [batch1Res, batch2Res] = await Promise.all([firstBatch, secondBatch]);
    check(
      batch1Res.length === 1 && batch2Res.length === 1 && batch2Res[0].value === 80,
      `concurrent evalScriptTags preserved order: ${JSON.stringify([batch1Res, batch2Res])}`,
    );

    // 14c. Duplicate data-path and invalid data-path extensions are rejected BEFORE executing any tag.
    const dupDoc = {
      querySelectorAll: (s) =>
        s === `script[type="${SCRIPT_TYPE}"]`
          ? [
              makeTag({ dataPath: "dup/a.cljs", lazy: true, text: "(ns dup.a)" }),
              makeTag({ dataPath: "./dup/a.cljs", lazy: true, text: "(ns dup.a)" }),
            ]
          : [],
    };
    let dupErr = null;
    try {
      await session.evalScriptTags(dupDoc);
    } catch (err) {
      dupErr = err;
    }
    check(dupErr && String(dupErr.message).includes("duplicate data-path"), "duplicate data-path rejected");

    globalThis.__badPathRuns = 0;
    const badPathDoc = {
      querySelectorAll: (s) =>
        s === `script[type="${SCRIPT_TYPE}"]`
          ? [
              makeTag({
                dataPath: "bad/file.txt",
                text: "(set! js/globalThis.__badPathRuns (inc js/globalThis.__badPathRuns))",
              }),
            ]
          : [],
    };
    let badPathErr = null;
    try {
      await session.evalScriptTags(badPathDoc);
    } catch (err) {
      badPathErr = err;
    }
    check(
      badPathErr !== null && globalThis.__badPathRuns === 0,
      `invalid eager data-path rejected before execution (runs=${globalThis.__badPathRuns})`,
    );
    delete globalThis.__badPathRuns;

    let emptyPathErr = null;
    try {
      await session.evalScriptTags({
        querySelectorAll: (s) =>
          s === `script[type="${SCRIPT_TYPE}"]`
            ? [makeTag({ dataPath: "", text: "(+ 1 2)" })]
            : [],
      });
    } catch (err) {
      emptyPathErr = err;
    }
    check(emptyPathErr !== null, "explicitly empty data-path=\"\" is rejected");

    // 14d. Eager data-path runs once (not doubled) and data-lazy loads on demand.
    const eagerCounterDoc = {
      querySelectorAll: (s) =>
        s === `script[type="${SCRIPT_TYPE}"]`
          ? [
              makeTag({
                dataPath: "lazy/helper.cljs",
                lazy: true,
                text: "(ns lazy.helper) (def loaded-count (atom 0)) (swap! loaded-count inc) (defn triple [n] (* 3 n))",
              }),
              makeTag({
                dataPath: "eager/once.cljs",
                text: "(ns eager.once) (defonce runs (atom 0)) (swap! runs inc) @runs",
              }),
              makeTag({
                id: "use-lazy-and-eager",
                text: "(ns dom.combo (:require [lazy.helper :as lh] [eager.once :as eo])) [+ (lh/triple 4) @lh/loaded-count @eo/runs]",
              }),
            ]
          : [],
    };
    const comboRes = await session.evalScriptTags(eagerCounterDoc);
    check(comboRes.length === 2 && comboRes[0].value === 1, `eager data-path ran once: ${JSON.stringify(comboRes[0])}`);
    const comboStr = session.prStr(comboRes[1].value);
    check(comboStr.endsWith(" 12 1 1]"), `lazy + eager counts are 1: ${comboStr}`);

    // 14e. Full index.html demo end-to-end (including its re-entrant `(run!)` call!).
    const indexHtml = fs.readFileSync(path.join(dist, "index.html"), "utf8");
    const textareaMatch = indexHtml.match(/<textarea[^>]*id="repl-input"[^>]*>([\s\S]*?)<\/textarea>/);
    const inlineMatch = indexHtml.match(
      /<script type="application\/x-light-cljs">([\s\S]*?)<\/script>/,
    );
    check(Boolean(textareaMatch && inlineMatch), "extracted demo inline script & textarea from index.html");

    const elements = new Map();
    const makeEl = (tag) => ({
      tag,
      attrs: {},
      children: [],
      listeners: {},
      textContent: "",
      className: "",
      value: "",
      set innerHTML(v) {
        this.children = [];
        this.textContent = v;
      },
      setAttribute(k, v) {
        this.attrs[k] = v;
      },
      addEventListener(type, fn) {
        this.listeners[type] = fn;
      },
      appendChild(child) {
        this.children.push(child);
        return child;
      },
    });
    const counterRoot = makeEl("div");
    const mountStatus = makeEl("p");
    const replInput = makeEl("textarea");
    replInput.value = textareaMatch[1];
    const replOutput = makeEl("pre");
    const replTiming = makeEl("span");
    const replRun = makeEl("button");
    elements.set("counter-root", counterRoot);
    elements.set("mount-status", mountStatus);
    elements.set("repl-input", replInput);
    elements.set("repl-output", replOutput);
    elements.set("repl-timing", replTiming);
    elements.set("repl-run", replRun);

    const demoSession = createSession({
      identity: "demo-page",
      createWorker: createNodeWorker,
      wasmModule,
    });
    const prevDocument = globalThis.document;
    const prevLightCljs = globalThis.lightCljs;
    globalThis.document = {
      getElementById: (id) => elements.get(id) ?? null,
      createElement: (tag) => makeEl(tag),
      createTextNode: (text) => ({ text }),
    };
    globalThis.lightCljs = demoSession;
    try {
      const demoDoc = {
        querySelectorAll: (s) =>
          s === `script[type="${SCRIPT_TYPE}"]`
            ? [
                makeTag({ src: "examples/macros.cljs" }),
                makeTag({ src: "examples/counter.cljs" }),
                makeTag({ id: "demo-inline", text: inlineMatch[1] }),
              ]
            : [],
      };
      // Must NOT deadlock on `(run!)` calling `lightCljs.evalString(...)` inside the script!
      await withTimeout(demoSession.evalScriptTags(demoDoc), 15_000, "full index.html demo startup");
      check(counterRoot.children.length === 1, "demo counter mounted into counter-root");
      check(
        mountStatus.textContent.includes("examples/counter.cljs"),
        `demo mount-status updated: ${mountStatus.textContent}`,
      );
      check(
        replOutput.textContent.includes("COMPILED IN THE BROWSER"),
        `demo initial scratchpad evaluated without deadlock: ${replOutput.textContent}`,
      );
      // Click '+' and re-evaluate scratchpad to verify live interaction.
      const plusBtn = counterRoot.children[0].children[0].children[2];
      plusBtn.listeners.click();
      await withTimeout(replRun.listeners.click(), 10_000, "demo scratchpad click");
      check(
        replOutput.textContent.includes(":count 1"),
        `scratchpad saw updated counter state: ${replOutput.textContent}`,
      );
    } finally {
      globalThis.document = prevDocument;
      if (prevLightCljs === undefined) delete globalThis.lightCljs;
      else globalThis.lightCljs = prevLightCljs;
      demoSession.destroy();
    }
  } finally {
    globalThis.fetch = originalFetch;
  }

  // 15. Duplicate explicit identities still get isolated runtimes
  const isoA = createSession({ identity: "same-id", createWorker: createNodeWorker, wasmModule });
  const isoB = createSession({ identity: "same-id", createWorker: createNodeWorker, wasmModule });
  try {
    const [infoA, infoB] = await Promise.all([isoA.ready(), isoB.ready()]);
    check(
      infoA.runtimeGlobal !== infoB.runtimeGlobal,
      "sessions with identical explicit identity get distinct runtime globals",
    );
    await isoA.evalString("(ns iso.ns) (def v 111)");
    await isoB.evalString("(ns iso.ns) (def v 222)");
    isoA.destroy();
    check((await isoB.evalString("iso.ns/v")) === 222, "destroying isoA does not affect isoB");
  } finally {
    isoA.destroy();
    isoB.destroy();
  }

  // 16. Terminal failure handling + reset():
  //     (a) Bridge depth limit, (b) Mid-script runtime divergence, (c) Watchdog timeout, (d) Dead worker
  const termSession = createSession({
    identity: "terminal-checks",
    createWorker: createNodeWorker,
    wasmModule,
    timeoutMs: 1_500,
  });
  try {
    // 16a. Bridge depth limit marks session terminal cleanly (not half-poisoned)
    let depthErr = null;
    try {
      await termSession.evalString(`
        (defmacro ok [] 42)
        (defmacro bad [] (nth (iterate vector 1) 200))
        (bad)
      `);
    } catch (err) {
      depthErr = err;
    }
    check(depthErr !== null && termSession.isTerminal(), "bridge depth limit marks session terminal");
    let afterDepthErr = null;
    try {
      await termSession.evalString("(+ 1 2)");
    } catch (err) {
      afterDepthErr = err;
    }
    check(afterDepthErr !== null, "terminal session rejects subsequent calls until reset()");
    await termSession.reset();
    check(!termSession.isTerminal() && (await termSession.evalString("(+ 20 22)")) === 42, "reset() recovers after bridge limit");

    // 16b. Mid-script runtime exception diverges and marks session terminal
    let midErr = null;
    try {
      await termSession.evalString(`
        (ns div.before)
        (throw (js/Error. "mid-oops"))
        (ns div.after)
        (def a 19)
      `);
    } catch (err) {
      midErr = err;
    }
    check(midErr !== null && termSession.isTerminal(), "mid-script runtime error marks session terminal");
    await termSession.reset();
    check((await termSession.evalString("(+ 1 1)")) === 2, "reset() recovers after runtime divergence");

    // 16c. Spinning macro triggers main-thread watchdog timeout
    let spinErr = null;
    try {
      await withTimeout(
        termSession.evalString("(defmacro spin [] (loop [] (recur))) (spin)"),
        8_000,
        "watchdog timeout on spinning macro",
      );
    } catch (err) {
      spinErr = err;
    }
    check(
      spinErr && spinErr.phase === "timeout" && termSession.isTerminal(),
      `watchdog terminated spinning macro: ${spinErr}`,
    );
    await termSession.reset();
    check((await termSession.evalString("(+ 3 4)")) === 7, "reset() recovers after watchdog timeout");

    // 16d. Unexpected worker death rejects future calls immediately instead of hanging
    let capturedWorker = null;
    const deadWorkerSession = createSession({
      identity: "dead-worker",
      createWorker: () => {
        capturedWorker = createNodeWorker();
        return capturedWorker;
      },
      wasmModule,
    });
    try {
      await deadWorkerSession.ready();
      await capturedWorker.terminate();
      // Give the Node 'exit' event a tick to fire.
      await new Promise((r) => setTimeout(r, 20));
      let deadErr = null;
      try {
        await withTimeout(deadWorkerSession.evalString("(+ 1 2)"), 2_000, "dead worker rejection");
      } catch (err) {
        deadErr = err;
      }
      check(deadErr !== null && deadWorkerSession.isTerminal(), "dead worker rejects instead of hanging");
    } finally {
      deadWorkerSession.destroy();
    }

    // 16e. Failed initialization rejects `ready()` promptly (must NOT hang)
    const badInitSession = createSession({
      identity: "bad-init",
      createWorker: createNodeWorker,
      wasmUrl: "http://127.0.0.1:1/nonexistent.wasm",
    });
    try {
      let initErr = null;
      try {
        await withTimeout(badInitSession.ready(), 3_000, "failed init rejection");
      } catch (err) {
        initErr = err;
      }
      check(
        initErr !== null &&
          !String(initErr.message).includes("timed out") &&
          badInitSession.isTerminal(),
        `failed init rejected ready() (without timing out) and marked terminal: ${initErr}`,
      );
    } finally {
      badInitSession.destroy();
    }

    // 16f. Final load-unit runtime exception (including null-prototype thrown objects)
    //      marks session terminal (doesn't leave broken ns loaded)
    let finalLoadErr = null;
    try {
      await termSession.evalString('(ns fail.final) (def ok 1) (throw (js/Object.create nil))', {
        file: "fail_final.cljs",
        mode: "load",
      });
    } catch (err) {
      finalLoadErr = err;
    }
    check(
      finalLoadErr !== null && termSession.isTerminal(),
      "final load-unit null-prototype throw marks session terminal",
    );
    await termSession.reset();

    // 16f2. A load unit that synchronously calls reset() and then throws must NOT
    //       kill the replacement session's worker.
    let resetPromiseFromUnit = null;
    globalThis.__triggerSyncReset = () => {
      resetPromiseFromUnit = termSession.reset();
    };
    try {
      let syncResetThrowErr = null;
      try {
        await termSession.evalString(
          '(ns sync.reset) (do (js/__triggerSyncReset) (throw (js/Error. "after-sync-reset")))',
          { file: "sync_reset.cljs", mode: "load" },
        );
      } catch (err) {
        syncResetThrowErr = err;
      }
      check(syncResetThrowErr !== null, "throwing after sync reset still rejects the old call");
      await resetPromiseFromUnit;
      check(
        !termSession.isTerminal() && (await termSession.evalString("(+ 40 2)")) === 42,
        "replacement session survives a throwing unit that called reset() synchronously",
      );
    } finally {
      delete globalThis.__triggerSyncReset;
    }

    // 16g. Runtime error does not mask a terminal compiler failure in the same batch
    let maskedErr = null;
    try {
      await termSession.evalString(`
        (defmacro bad-depth [] (nth (iterate vector 1) 200))
        (throw (js/Error. "first-runtime"))
        (bad-depth)
      `);
    } catch (err) {
      maskedErr = err;
    }
    check(
      maskedErr !== null && termSession.isTerminal(),
      "runtime throw cannot mask terminal compiler failure in same batch",
    );
    await termSession.reset();

    // 16h. Stale queued evalString and stale in-flight evalScriptTags fetch are dropped across reset()
    const resetSession = createSession({
      identity: "reset-stale",
      createWorker: createNodeWorker,
      wasmModule,
    });
    const prevFetchForReset = globalThis.fetch;
    let releaseStaleFetch = null;
    globalThis.fetch = async (url) => {
      if (String(url) === "stale-fetch.cljs") {
        await new Promise((r) => {
          releaseStaleFetch = r;
        });
        return {
          ok: true,
          status: 200,
          statusText: "OK",
          text: async () => "(ns stale.ns) (def leaked 999)",
        };
      }
      return prevFetchForReset(url);
    };
    try {
      await resetSession.ready();
      const staleEvalRejectedPromise = resetSession
        .evalString("(ns stale.q) (def old 33)")
        .then(
          () => false,
          () => true,
        );
      const staleTag = makeTag({ src: "stale-fetch.cljs" });
      const staleDoc = {
        querySelectorAll: (s) => (s === `script[type="${SCRIPT_TYPE}"]` ? [staleTag] : []),
      };
      const staleTagsRejectedPromise = resetSession.evalScriptTags(staleDoc).then(
        () => false,
        () => true,
      );
      await new Promise((r) => setTimeout(r, 10));
      const resetDone = resetSession.reset();
      releaseStaleFetch();
      await resetDone;
      const staleEvalRejected = await staleEvalRejectedPromise;
      const staleTagsRejected = await staleTagsRejectedPromise;
      check(
        staleEvalRejected || (await resetSession.evalString("(exists? stale.q/old)")) === false,
        "stale queued evalString did not execute in replacement session",
      );
      check(staleTagsRejected, "stale in-flight evalScriptTags rejected after reset()");
      const leakedCheck = await resetSession.evalString("(exists? stale.ns/leaked)");
      check(leakedCheck === false, "stale fetched script did not execute in replacement session");
    } finally {
      globalThis.fetch = prevFetchForReset;
      resetSession.destroy();
    }

    // 16i. Two separate ES module instances (different query strings) with identical
    //      explicit identities still get distinct runtime keys via Symbol.for counter.
    const modA = await import(
      `${pathToFileURL(path.join(dist, "light-cljs-scripter.js")).href}?inst=a`
    );
    const modB = await import(
      `${pathToFileURL(path.join(dist, "light-cljs-scripter.js")).href}?inst=b`
    );
    const crossA = modA.createSession({ identity: "dup-mod", createWorker: createNodeWorker, wasmModule });
    const crossB = modB.createSession({ identity: "dup-mod", createWorker: createNodeWorker, wasmModule });
    try {
      const [infoCrossA, infoCrossB] = await Promise.all([crossA.ready(), crossB.ready()]);
      check(
        infoCrossA.runtimeGlobal !== infoCrossB.runtimeGlobal,
        "distinct module instances with same identity still get distinct runtime globals",
      );
      await crossA.evalString("(ns cross.mod) (def x 10)");
      await crossB.evalString("(ns cross.mod) (def x 20)");
      check((await crossA.evalString("cross.mod/x")) === 10, "cross-module session A kept x=10");
      check((await crossB.evalString("cross.mod/x")) === 20, "cross-module session B kept x=20");
    } finally {
      crossA.destroy();
      crossB.destroy();
    }
  } finally {
    termSession.destroy();
  }
} finally {
  session.destroy();
  await Promise.all(threads.map((t) => t.terminate()));
}

if (failures > 0) {
  console.error(`light-cljs-scripter check failed: ${failures} failures, ${passed} passed`);
  process.exit(1);
}
console.log(`light-cljs-scripter check passed: ${passed} checks`);
