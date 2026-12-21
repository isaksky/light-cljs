// Web Worker hosting the light-cljs WebAssembly DevSession and macro host.
// Keeps WASM compilation and compile-time macro expansion isolated from the
// page's main thread and globals.
import init, {
  ScripterSession,
  serve_macro_host,
  version,
} from "./pkg/light_cljs_scripter.js";
import { createMacroHost } from "./macro-host.js";

globalThis.lightCljsMacroHost = createMacroHost((...request) => serve_macro_host(...request));

let session = null;
let readyPromise = null;

async function initialize(message) {
  const target =
    message.module ??
    message.wasmUrl ??
    new URL("./pkg/light_cljs_scripter_bg.wasm", import.meta.url);
  await init({ module_or_path: target });
  const warningMode =
    typeof message.warningMode === "boolean" ? message.warningMode : undefined;
  session = new ScripterSession(message.identity ?? "default", warningMode);
  return {
    version: version(),
    runtimeJs: session.runtime_js(),
    runtimeGlobal: session.runtime_global(),
    rootsGlobal: session.roots_global(),
    namespace: session.namespace(),
    warningMode: session.warning_mode(),
  };
}

let queue = Promise.resolve();

function handle(message) {
  queue = queue.then(async () => {
    if (message.type === "init") {
      readyPromise = initialize(message);
      try {
        const info = await readyPromise;
        postMessage({ type: "ready", id: message.id, ...info });
      } catch (error) {
        postMessage({
          type: "failed",
          id: message.id,
          error: `failed to initialize light-cljs compiler: ${error}`,
        });
      }
      return;
    }

    const { id } = message;
    try {
      await readyPromise;
    } catch (error) {
      postMessage({ type: "error", id, error: String(error) });
      return;
    }

    try {
      if (message.type === "register") {
        session.register_file(message.path, message.source);
        postMessage({ type: "registered", id });
        return;
      }
      if (message.type === "setNamespace") {
        session.set_namespace(message.namespace);
        postMessage({ type: "namespace", id, namespace: session.namespace() });
        return;
      }
      if (message.type === "setWarningMode") {
        session.set_warning_mode(Boolean(message.on));
        postMessage({ type: "warningMode", id, warningMode: session.warning_mode() });
        return;
      }
      if (message.type === "compile") {
        const previousNamespace = session.namespace();
        const explicitNs = typeof message.namespace === "string" && message.namespace.length > 0
          ? message.namespace
          : null;
        const shouldRestore = Boolean(message.restoreNamespace);
        if (explicitNs !== null) {
          session.set_namespace(explicitNs);
        }
        let result;
        try {
          const raw = session.compile_source(
            message.file ?? "<eval>",
            message.source ?? "",
            message.mode ?? "eval",
          );
          result = JSON.parse(raw);
        } finally {
          if (shouldRestore) {
            session.set_namespace(previousNamespace);
          }
        }
        if (explicitNs !== null) {
          result.actions.unshift({ kind: "namespace", name: explicitNs, override: true });
        }
        if (shouldRestore) {
          result.actions.push({ kind: "namespace", name: previousNamespace, restore: true });
          result.namespace = session.namespace();
          result.restoreNamespace = previousNamespace;
        } else {
          result.restoreNamespace = null;
        }
        postMessage({ type: "compiled", id, result });
        return;
      }
      postMessage({ type: "error", id, error: `unknown worker message type: ${message.type}` });
    } catch (error) {
      postMessage({ type: "error", id, error: String(error) });
    }
  });
}

self.onmessage = (event) => handle(event.data);
