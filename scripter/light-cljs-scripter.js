// Drop-in zero-build browser script runner for light-cljs (light-cljs-scripter).
//
// Include via `<script type="module" src="light-cljs-scripter.js"></script>` and add
// `<script type="application/x-light-cljs">` tags (inline or with `src="..."`).
// The WASM compiler and compile-time macros run inside a Web Worker; emitted
// JavaScript units execute on the main thread against one shared light-cljs
// runtime so code has full DOM access.

export const SCRIPT_TYPE = "application/x-light-cljs";

const DEFAULT_WORKER_URL = new URL("./compiler-worker.js", import.meta.url).href;
const DEFAULT_WASM_URL = new URL("./pkg/light_cljs_scripter_bg.wasm", import.meta.url).href;
const DEFAULT_TIMEOUT_MS = 35_000;
const SESSION_NONCE_KEY = Symbol.for("light-cljs.scripter.session-nonce");
const UNIT_SEQ_KEY = Symbol.for("light-cljs.scripter.unit-seq");

function nextGlobalCounter(symbol) {
  const next = (globalThis[symbol] || 0) + 1;
  globalThis[symbol] = next;
  return next;
}

function toBase64(text) {
  if (typeof Buffer === "function") {
    return Buffer.from(text, "utf8").toString("base64");
  }
  const bytes = new TextEncoder().encode(text);
  let binary = "";
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

function sanitizeSourceUrl(label) {
  return String(label || "<eval>").replace(/[\r\n\u2028\u2029]/g, "_");
}

function normalizeVirtualPath(path) {
  return String(path).replace(/^(?:\.\/)+/, "").replace(/^\/+/, "");
}

function validateVirtualPath(path) {
  const normalized = normalizeVirtualPath(path);
  if (
    !(
      normalized.endsWith(".lcljs") ||
      normalized.endsWith(".cljs") ||
      normalized.endsWith(".cljc")
    )
  ) {
    throw new Error(
      `unsupported virtual source path "${path}": expected .lcljs, .cljs, or .cljc`,
    );
  }
  return normalized;
}

function describeError(error) {
  try {
    return String(error);
  } catch {
    return Object.prototype.toString.call(error);
  }
}

function createBrowserWorker(workerUrl) {
  const crossOrigin =
    typeof location === "object" &&
    location &&
    typeof location.origin === "string" &&
    location.origin !== "null" &&
    new URL(workerUrl).origin !== location.origin;
  if (!crossOrigin) {
    try {
      return { worker: new Worker(workerUrl, { type: "module" }), blobUrl: null };
    } catch (error) {
      if (error?.name !== "SecurityError") throw error;
    }
  }
  // Cross-origin CDN fallback: bootstrap a same-origin module worker that imports the remote module.
  const blob = new Blob([`import ${JSON.stringify(workerUrl)};`], {
    type: "text/javascript",
  });
  const blobUrl = URL.createObjectURL(blob);
  return { worker: new Worker(blobUrl, { type: "module" }), blobUrl };
}

function compileError(diag) {
  const error = new Error(diag.message || "light-cljs compilation error");
  error.phase = "compile";
  error.file = diag.file ?? null;
  error.line = diag.line ?? 0;
  error.column = diag.column ?? 0;
  return error;
}

function evaluateUnit(unit, runtime, sourceMaps) {
  const label = sanitizeSourceUrl(unit.file || `${unit.namespace}.cljs`);
  const unitUrl = `${label}#unit-${nextGlobalCounter(UNIT_SEQ_KEY)}`;
  let code = `(${unit.js})\n//# sourceURL=${unitUrl}`;
  if (sourceMaps && unit.sourceMap) {
    code += `\n//# sourceMappingURL=data:application/json;base64,${toBase64(unit.sourceMap)}`;
  }
  const fn = (0, eval)(code);
  return fn(runtime);
}

/**
 * Register a page-wide JavaScript module for string `(:require ["name" :as alias])`
 * lookups in light-cljs dev and browser runtimes (`globalThis.lightCljsPackages`).
 */
export function registerPackage(name, mod) {
  globalThis.lightCljsPackages = {
    ...globalThis.lightCljsPackages,
    [name]: mod,
  };
}

/**
 * Create an isolated light-cljs-scripter session backed by a compiler worker
 * and a shared runtime on the current thread.
 */
export function createSession(options = {}) {
  const baseIdentity = options.identity ?? `page-${Date.now().toString(36)}`;
  const workerUrl = options.workerUrl ?? DEFAULT_WORKER_URL;
  const wasmUrl = options.wasmUrl ?? DEFAULT_WASM_URL;
  const sourceMaps = options.sourceMaps ?? true;
  const timeoutMs = options.timeoutMs ?? DEFAULT_TIMEOUT_MS;
  let warningMode = typeof options.warningMode === "boolean" ? options.warningMode : true;
  const onWarning =
    options.onWarning ??
    ((warning) => {
      if (typeof console !== "undefined" && console.warn) {
        console.warn("[light-cljs]", warning.message);
      }
    });

  let worker = null;
  let blobUrl = null;
  let runtime = null;
  let runtimeGlobal = null;
  let rootsGlobal = null;
  let compilerVersion = null;
  let currentNamespace = "cljs.user";
  let nextRequestId = 1;
  let generation = 0;
  let destroyed = false;
  let terminalError = null;
  const pending = new Map();
  let evaluatedTags = new WeakSet();

  let bootPromise = null;
  let evalQueue = Promise.resolve();
  let tagQueue = Promise.resolve();

  function assertGeneration(expectedGen) {
    if (destroyed) {
      throw new Error("light-cljs session has been destroyed");
    }
    if (generation !== expectedGen) {
      throw new Error("light-cljs session was reset");
    }
  }

  function clearPending(error) {
    for (const entry of pending.values()) {
      if (entry.timer !== null) clearTimeout(entry.timer);
      entry.reject(error);
    }
    pending.clear();
  }

  function releaseRuntimeGlobals() {
    if (runtimeGlobal && runtime !== null && globalThis[runtimeGlobal] === runtime) {
      try {
        delete globalThis[runtimeGlobal];
      } catch {}
      if (rootsGlobal && rootsGlobal in globalThis) {
        try {
          delete globalThis[rootsGlobal];
        } catch {}
      }
    }
    runtime = null;
    runtimeGlobal = null;
    rootsGlobal = null;
  }

  function terminateWorker() {
    if (blobUrl) {
      URL.revokeObjectURL(blobUrl);
      blobUrl = null;
    }
    if (worker) {
      try {
        worker.terminate();
      } catch {}
      worker = null;
    }
  }

  function failSession(error, { keepRuntime = false } = {}) {
    const err = error instanceof Error ? error : new Error(describeError(error));
    if (!terminalError) {
      terminalError = err;
    }
    clearPending(terminalError);
    terminateWorker();
    if (!keepRuntime) {
      releaseRuntimeGlobals();
    }
    return terminalError;
  }

  function send(payload, expectedGen, requestTimeoutMs = timeoutMs) {
    return new Promise((resolve, reject) => {
      if (destroyed) {
        reject(new Error("light-cljs session has been destroyed"));
        return;
      }
      if (generation !== expectedGen) {
        reject(new Error("light-cljs session was reset"));
        return;
      }
      if (terminalError) {
        reject(terminalError);
        return;
      }
      if (!worker) {
        reject(new Error("light-cljs compiler worker is not running"));
        return;
      }
      const id = nextRequestId++;
      let timer = null;
      if (
        typeof requestTimeoutMs === "number" &&
        requestTimeoutMs > 0 &&
        Number.isFinite(requestTimeoutMs)
      ) {
        timer = setTimeout(() => {
          const timeoutErr = new Error(
            `light-cljs compiler timed out after ${requestTimeoutMs} ms; call reset() to start a fresh session`,
          );
          timeoutErr.phase = "timeout";
          failSession(timeoutErr);
        }, requestTimeoutMs);
      }
      pending.set(id, { resolve, reject, timer });
      try {
        worker.postMessage({ ...payload, id });
      } catch (postErr) {
        failSession(postErr);
      }
    });
  }

  function boot(expectedGen = generation) {
    if (destroyed) {
      return Promise.reject(new Error("light-cljs session has been destroyed"));
    }
    if (generation !== expectedGen) {
      return Promise.reject(new Error("light-cljs session was reset"));
    }
    if (terminalError) {
      return Promise.reject(terminalError);
    }
    if (bootPromise) return bootPromise;
    const bootGen = generation;
    const identity = `${baseIdentity}#${nextGlobalCounter(SESSION_NONCE_KEY)}`;
    bootPromise = (async () => {
      if (typeof options.createWorker === "function") {
        worker = options.createWorker(workerUrl);
      } else {
        const created = createBrowserWorker(workerUrl);
        worker = created.worker;
        blobUrl = created.blobUrl;
      }

      const activeWorker = worker;

      const handleMessage = (data) => {
        if (worker !== activeWorker) return;
        const entry = pending.get(data.id);
        if (!entry) return;
        pending.delete(data.id);
        if (entry.timer !== null) clearTimeout(entry.timer);
        if (data.type === "failed" || data.type === "error") {
          const err = new Error(data.error || "light-cljs compiler worker error");
          if (data.type === "failed") {
            failSession(err);
          }
          entry.reject(err);
        } else {
          entry.resolve(data);
        }
      };

      const handleWorkerFailure = (event) => {
        if (worker !== activeWorker) return;
        const message = event?.message || String(event);
        failSession(new Error(`light-cljs compiler worker failed: ${message}`));
      };

      if (typeof worker.addEventListener === "function") {
        worker.addEventListener("message", (event) => handleMessage(event.data));
        worker.addEventListener("error", handleWorkerFailure);
        worker.addEventListener("messageerror", () =>
          handleWorkerFailure("failed to deserialize worker message"),
        );
      } else if (typeof worker.on === "function") {
        // Node worker_threads compatibility
        worker.on("message", handleMessage);
        worker.on("error", handleWorkerFailure);
        worker.on("messageerror", () =>
          handleWorkerFailure("failed to deserialize worker message"),
        );
        worker.on("exit", (code) => {
          if (worker !== activeWorker || destroyed || terminalError) return;
          failSession(new Error(`light-cljs compiler worker exited unexpectedly (code ${code})`));
        });
      } else {
        worker.onmessage = (event) => handleMessage(event.data);
        worker.onerror = handleWorkerFailure;
      }

      const initMsg = options.wasmModule
        ? { type: "init", module: options.wasmModule, identity, warningMode }
        : { type: "init", wasmUrl, identity, warningMode };
      const info = await send(initMsg, bootGen);
      assertGeneration(bootGen);
      if (blobUrl) {
        URL.revokeObjectURL(blobUrl);
        blobUrl = null;
      }
      (0, eval)(`${info.runtimeJs}\n//# sourceURL=light-cljs-runtime.js`);
      runtimeGlobal = info.runtimeGlobal;
      rootsGlobal = info.rootsGlobal;
      runtime = globalThis[runtimeGlobal];
      compilerVersion = info.version;
      currentNamespace = info.namespace;
      warningMode = info.warningMode;
      return {
        version: compilerVersion,
        runtimeGlobal,
        rootsGlobal,
        namespace: currentNamespace,
        warningMode,
      };
    })();
    bootPromise.catch(() => {
      if (generation === bootGen && !terminalError) {
        bootPromise = null;
      }
    });
    return bootPromise;
  }

  function setRuntimeNs(name) {
    runtime.core.currentNs = runtime.core.createNs(runtime.symbol(null, name));
    currentNamespace = name;
  }

  function emitWarnings(list) {
    for (const warning of list) {
      try {
        onWarning(warning);
      } catch (callbackErr) {
        if (typeof console !== "undefined" && console.error) {
          console.error("[light-cljs] onWarning callback threw:", callbackErr);
        }
      }
    }
  }

  function hasExecutableActionsAfter(actions, index) {
    for (let i = index + 1; i < actions.length; i++) {
      const a = actions[i];
      if (a.kind === "load" || a.kind === "invoke") return true;
      if (a.kind === "namespace" && !a.restore) return true;
    }
    return false;
  }

  function applyActions(compiled, mode, opGen) {
    const actions = compiled.actions || [];
    const activeRuntime = runtime;
    let lastValue = null;
    try {
      for (let i = 0; i < actions.length; i++) {
        assertGeneration(opGen);
        const action = actions[i];
        if (action.kind === "warnings") {
          emitWarnings(action.warnings || []);
        } else if (action.kind === "namespace") {
          setRuntimeNs(action.name);
          if (!action.override && !action.restore) {
            lastValue = null;
          }
        } else if (action.kind === "load") {
          const units = action.units || [];
          for (let j = 0; j < units.length; j++) {
            assertGeneration(opGen);
            const unit = units[j];
            try {
              const value = evaluateUnit(unit, activeRuntime, sourceMaps);
              if (mode === "load") {
                lastValue = value;
              } else {
                // In eval mode, `load` actions come from a `require` directive,
                // not the user's expression value.
                lastValue = null;
              }
            } catch (runtimeErr) {
              // Any runtime exception in a `load` unit means the compiler already
              // marked the script/required namespace loaded while runtime init failed.
              // Only invalidate if this session generation is still active (a unit
              // that called `reset()` before throwing must not kill the replacement).
              if (generation === opGen && !destroyed) {
                failSession(
                  new Error(
                    `light-cljs session diverged after runtime error (${describeError(runtimeErr)}); call reset() to recover`,
                    { cause: runtimeErr },
                  ),
                );
              }
              throw runtimeErr;
            }
          }
        } else if (action.kind === "invoke") {
          try {
            lastValue = evaluateUnit(action.unit, activeRuntime, sourceMaps);
          } catch (runtimeErr) {
            if (generation === opGen && !destroyed && hasExecutableActionsAfter(actions, i)) {
              failSession(
                new Error(
                  `light-cljs session diverged after runtime error (${describeError(runtimeErr)}); call reset() to recover`,
                  { cause: runtimeErr },
                ),
              );
            }
            throw runtimeErr;
          }
        }
      }
    } finally {
      if (generation === opGen && !destroyed) {
        if (compiled.terminal && !terminalError) {
          const termErr = compiled.error
            ? compileError(compiled.error)
            : new Error(
                "light-cljs compiler session entered a terminal state; call reset() to recover",
              );
          failSession(termErr);
        } else if (runtime && runtime === activeRuntime && compiled.restoreNamespace) {
          setRuntimeNs(compiled.restoreNamespace);
        }
      }
    }
    assertGeneration(opGen);
    if (compiled.terminal) {
      throw terminalError;
    }
    if (!compiled.ok && compiled.error) {
      throw compileError(compiled.error);
    }
    currentNamespace = compiled.namespace ?? currentNamespace;
    return lastValue;
  }

  // Queue operations returning `{ value }` boxes so `evalQueue` advances as
  // soon as compilation + synchronous unit execution finishes, without
  // assimilating a Promise returned by user ClojureScript code (avoiding
  // re-entrant deadlocks). Captures `opGen` at enqueue time so work queued
  // before `reset()` cannot run in the replacement session.
  function enqueueBoxed(fn, opGen = generation) {
    const run = async () => {
      assertGeneration(opGen);
      return fn(opGen);
    };
    const boxed = evalQueue.then(run, run);
    evalQueue = boxed.then(
      () => {},
      () => {},
    );
    return boxed.then((box) => box.value);
  }

  function enqueue(fn, opGen = generation) {
    return enqueueBoxed(async (g) => ({ value: await fn(g) }), opGen);
  }

  function enqueueTags(fn, opGen = generation) {
    const run = async () => {
      assertGeneration(opGen);
      return fn(opGen);
    };
    const p = tagQueue.then(run, run);
    tagQueue = p.then(
      () => {},
      () => {},
    );
    return p;
  }

  const sessionApi = {
    ready: () => boot(),

    version: () => compilerVersion,

    namespace: () => currentNamespace,

    runtime: () => runtime,

    isTerminal: () => terminalError !== null,

    warningMode: () => warningMode,

    setWarningMode(on) {
      return enqueue(async (opGen) => {
        await boot(opGen);
        assertGeneration(opGen);
        const res = await send({ type: "setWarningMode", on: Boolean(on) }, opGen);
        assertGeneration(opGen);
        warningMode = res.warningMode;
        return warningMode;
      });
    },

    prStr: (value) => {
      if (!runtime) throw new Error("light-cljs runtime is not initialized; await ready() first");
      return runtime.core.prStr(value);
    },

    registerPackage,

    registerSource(path, source) {
      validateVirtualPath(path);
      return enqueue(async (opGen) => {
        await boot(opGen);
        assertGeneration(opGen);
        await send({ type: "register", path, source }, opGen);
      });
    },

    evalString(source, opts = {}) {
      const mode = opts.mode ?? "eval";
      return enqueueBoxed(async (opGen) => {
        await boot(opGen);
        assertGeneration(opGen);
        const { result } = await send(
          {
            type: "compile",
            file: opts.file ?? "<eval>",
            source,
            mode,
            namespace: opts.namespace ?? null,
            restoreNamespace: Boolean(opts.restoreNamespace),
          },
          opGen,
        );
        assertGeneration(opGen);
        return { value: applyActions(result, mode, opGen) };
      });
    },

    async loadFile(url, opts = {}) {
      const opGen = generation;
      if (opts.path) {
        validateVirtualPath(opts.path);
      }
      const response = await fetch(url);
      assertGeneration(opGen);
      if (!response.ok) {
        throw new Error(`failed to fetch ${url}: ${response.status} ${response.statusText}`);
      }
      const source = await response.text();
      assertGeneration(opGen);
      return enqueueBoxed(async (queuedGen) => {
        await boot(queuedGen);
        assertGeneration(queuedGen);
        const { result } = await send(
          {
            type: "compile",
            file: opts.file ?? url,
            source,
            mode: "load",
            namespace: opts.namespace ?? null,
            restoreNamespace: false,
          },
          queuedGen,
        );
        assertGeneration(queuedGen);
        const value = applyActions(result, "load", queuedGen);
        if (opts.path) {
          await send({ type: "register", path: opts.path, source }, queuedGen);
          assertGeneration(queuedGen);
        }
        return { value };
      }, opGen);
    },

    evalScriptTags(root = globalThis.document) {
      return enqueueTags(async (opGen) => {
        if (!root || typeof root.querySelectorAll !== "function") {
          return [];
        }
        const tags = [...root.querySelectorAll(`script[type="${SCRIPT_TYPE}"]`)].filter(
          (tag) => !evaluatedTags.has(tag),
        );
        if (tags.length === 0) return [];

        // Validate every declared `data-path` (including an explicit empty value,
        // extension, and uniqueness within the batch) before fetching or executing any tag.
        const seenPaths = new Set();
        for (const tag of tags) {
          if (!tag.hasAttribute("data-path")) continue;
          const dataPath = tag.getAttribute("data-path");
          const normalized = validateVirtualPath(dataPath ?? "");
          if (seenPaths.has(normalized)) {
            throw new Error(`duplicate data-path "${dataPath}" in script tag batch`);
          }
          seenPaths.add(normalized);
        }

        // Fetch all external scripts in parallel while preserving document order.
        // Tags are only marked evaluated individually once they actually succeed,
        // so a failed fetch or compile error never consumes unexecuted tags.
        const loaded = await Promise.all(
          tags.map(async (tag, index) => {
            const src = tag.getAttribute("src");
            const lazy = tag.hasAttribute("data-lazy");
            const dataPath = tag.getAttribute("data-path");
            if (src) {
              const response = await fetch(src);
              if (!response.ok) {
                throw new Error(
                  `failed to fetch ${src}: ${response.status} ${response.statusText}`,
                );
              }
              const source = await response.text();
              return { tag, file: dataPath || src, path: dataPath, source, lazy };
            }
            const id = tag.id ? `#${tag.id}` : `inline-${index + 1}`;
            return {
              tag,
              file: dataPath || `<script:${id}>`,
              path: dataPath,
              source: tag.textContent || "",
              lazy,
            };
          }),
        );
        assertGeneration(opGen);

        await boot(opGen);
        assertGeneration(opGen);

        // Register explicitly lazy (`data-lazy`) virtual files before eager tags
        // so `(:require [...])` can resolve them on demand. Eager tags with
        // `data-path` register after executing so forward requires never run
        // them twice while `:reload` still finds their source.
        for (const item of loaded) {
          if (item.lazy && item.path) {
            await enqueue(async (queuedGen) => {
              await boot(queuedGen);
              assertGeneration(queuedGen);
              await send({ type: "register", path: item.path, source: item.source }, queuedGen);
            }, opGen);
            assertGeneration(opGen);
            evaluatedTags.add(item.tag);
          }
        }

        const results = [];
        for (const item of loaded) {
          if (item.lazy) continue;
          const value = await enqueueBoxed(async (queuedGen) => {
            await boot(queuedGen);
            assertGeneration(queuedGen);
            const { result } = await send(
              {
                type: "compile",
                file: item.file,
                source: item.source,
                mode: "load",
                namespace: null,
                restoreNamespace: false,
              },
              queuedGen,
            );
            assertGeneration(queuedGen);
            const val = applyActions(result, "load", queuedGen);
            if (item.path) {
              await send({ type: "register", path: item.path, source: item.source }, queuedGen);
              assertGeneration(queuedGen);
            }
            return { value: val };
          }, opGen);
          assertGeneration(opGen);
          evaluatedTags.add(item.tag);
          results.push({ file: item.file, value });
        }
        return results;
      });
    },

    reset() {
      if (destroyed) {
        return Promise.reject(new Error("light-cljs session has been destroyed"));
      }
      generation += 1;
      clearPending(new Error("light-cljs session was reset"));
      terminateWorker();
      releaseRuntimeGlobals();
      terminalError = null;
      bootPromise = null;
      currentNamespace = "cljs.user";
      evaluatedTags = new WeakSet();
      evalQueue = Promise.resolve();
      tagQueue = Promise.resolve();
      return boot(generation);
    },

    destroy() {
      if (destroyed) return;
      destroyed = true;
      generation += 1;
      clearPending(new Error("light-cljs session destroyed"));
      terminateWorker();
      releaseRuntimeGlobals();
    },
  };

  return sessionApi;
}

// Default page-level singleton and auto-evaluation hook.
let autoEvalDisabled = Boolean(globalThis.LIGHT_CLJS_DISABLE_AUTO_EVAL);
let defaultSession = null;

function ensureDefault() {
  if (!defaultSession) {
    defaultSession = createSession({ identity: "default" });
  }
  return defaultSession;
}

export function disableAutoEval() {
  autoEvalDisabled = true;
}

export const ready = () => ensureDefault().ready();
export const evalString = (code, opts) => ensureDefault().evalString(code, opts);
export const loadFile = (url, opts) => ensureDefault().loadFile(url, opts);
export const evalScriptTags = (root) => ensureDefault().evalScriptTags(root);
export const registerSource = (path, code) => ensureDefault().registerSource(path, code);
export const setWarningMode = (on) => ensureDefault().setWarningMode(on);
export const warningMode = () => ensureDefault().warningMode();
export const prStr = (value) => ensureDefault().prStr(value);
export const namespace = () => ensureDefault().namespace();
export const runtime = () => ensureDefault().runtime();
export const isTerminal = () => (defaultSession ? defaultSession.isTerminal() : false);
export const reset = () => ensureDefault().reset();
export const destroy = () => {
  if (defaultSession) {
    defaultSession.destroy();
    defaultSession = null;
  }
};

const api = {
  SCRIPT_TYPE,
  createSession,
  disableAutoEval,
  ready,
  evalString,
  loadFile,
  evalScriptTags,
  registerSource,
  registerPackage,
  setWarningMode,
  warningMode,
  prStr,
  namespace,
  runtime,
  isTerminal,
  reset,
  destroy,
};

if (typeof globalThis.document === "object" && globalThis.document !== null) {
  globalThis.lightCljs = api;

  const scheduleAutoEval = () => {
    // Yield a microtask so an inline module importing light-cljs-scripter.js can call
    // `disableAutoEval()` before DOM tags run.
    queueMicrotask(() => {
      if (autoEvalDisabled || globalThis.LIGHT_CLJS_DISABLE_AUTO_EVAL) return;
      const hasTags = Boolean(
        globalThis.document.querySelector(`script[type="${SCRIPT_TYPE}"]`),
      );
      if (!hasTags) return;
      evalScriptTags().catch((error) => {
        console.error("[light-cljs]", error);
      });
    });
  };

  if (globalThis.document.readyState === "loading") {
    globalThis.document.addEventListener("DOMContentLoaded", scheduleAutoEval, { once: true });
  } else {
    scheduleAutoEval();
  }
}

export default api;
