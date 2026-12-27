// Thin JS loader for the Blood WebAssembly playground build, replacing
// wasm-bindgen's generated `pkg/light_cljs_playground.js` with the same API.

const encoder = new TextEncoder();
const decoder = new TextDecoder();

let wasm = null;
let scratchPtr = 0;

function memU8() {
  return new Uint8Array(wasm.memory.buffer);
}

function memDV() {
  return new DataView(wasm.memory.buffer);
}

function allocBytes(bytes) {
  const len = bytes.length;
  if (len === 0) return 0;
  const ptr = wasm.blood_alloc(len, 16) >>> 0;
  if (ptr === 0) throw new Error("wasm allocation failed");
  memU8().set(bytes, ptr);
  return ptr;
}

function freeBytes(ptr, len) {
  if (ptr !== 0 && len !== 0) wasm.blood_free(ptr, len);
}

function writeOut(bytes, ptrAddr, lenAddr) {
  const len = bytes.length;
  const ptr = allocBytes(bytes);
  const dv = memDV();
  dv.setUint32(ptrAddr >>> 0, ptr, true);
  dv.setUint32(lenAddr >>> 0, len, true);
}

function readStr(ptr, len) {
  const p = ptr >>> 0;
  const n = len >>> 0;
  if (n === 0 || p === 0) return "";
  return decoder.decode(memU8().subarray(p, p + n));
}

function takeOutStr() {
  const dv = memDV();
  const ptr = dv.getUint32(scratchPtr, true);
  const len = dv.getUint32(scratchPtr + 4, true);
  try {
    return readStr(ptr, len);
  } finally {
    freeBytes(ptr, len);
  }
}

function describeError(error) {
  try {
    return String(error);
  } catch {
    return Object.prototype.toString.call(error);
  }
}

function makeImports() {
  return {
    light_cljs_host: {
      now_ms: () => Date.now(),
      host_engine: (outPtr, outLen) => {
        const host = globalThis.lightCljsMacroHost;
        if (!host || typeof host.engine !== "function") {
          const dv = memDV();
          dv.setUint32(outPtr >>> 0, 0, true);
          dv.setUint32(outLen >>> 0, 0, true);
          return 0;
        }
        try {
          writeOut(encoder.encode(String(host.engine())), outPtr, outLen);
          return 1;
        } catch (err) {
          writeOut(encoder.encode(describeError(err)), outPtr, outLen);
          return -1;
        }
      },
      host_open: (session, servicesPtr, servicesLen, errPtr, errLen) => {
        const host = globalThis.lightCljsMacroHost;
        if (!host) {
          writeOut(encoder.encode("this build embeds no JavaScript engine. Use a native build or supply a ScriptHost for compiler macros"), errPtr, errLen);
          return 1;
        }
        try {
          const services = readStr(servicesPtr, servicesLen);
          host.open(session, services);
          return 0;
        } catch (err) {
          writeOut(encoder.encode(describeError(err)), errPtr, errLen);
          return 1;
        }
      },
      host_call: (session, namePtr, nameLen, argsPtr, argsLen, outPtr, outLen) => {
        const host = globalThis.lightCljsMacroHost;
        if (!host) {
          writeOut(encoder.encode("this build embeds no JavaScript engine. Use a native build or supply a ScriptHost for compiler macros"), outPtr, outLen);
          return 1;
        }
        try {
          const name = readStr(namePtr, nameLen);
          const args = readStr(argsPtr, argsLen);
          const result = host.call(session, name, args);
          writeOut(encoder.encode(String(result ?? "null")), outPtr, outLen);
          return 0;
        } catch (err) {
          writeOut(encoder.encode(describeError(err)), outPtr, outLen);
          return 1;
        }
      },
      host_install: (session, namePtr, nameLen, index, strings, errPtr, errLen) => {
        const host = globalThis.lightCljsMacroHost;
        if (!host) {
          writeOut(encoder.encode("this build embeds no JavaScript engine. Use a native build or supply a ScriptHost for compiler macros"), errPtr, errLen);
          return 1;
        }
        try {
          const name = readStr(namePtr, nameLen);
          host.install(session, name, Number(index), strings !== 0);
          return 0;
        } catch (err) {
          writeOut(encoder.encode(describeError(err)), errPtr, errLen);
          return 1;
        }
      },
      host_close: (session) => {
        try {
          globalThis.lightCljsMacroHost?.close(session);
        } catch {}
      },
    },
  };
}

export default async function init(moduleOrPath) {
  let input = moduleOrPath;
  if (input && typeof input === "object" && "module_or_path" in input) {
    input = input.module_or_path;
  }
  if (input === undefined) {
    input = new URL("./light_cljs_playground_bg.wasm", import.meta.url);
  }
  const imports = makeImports();
  let instance;
  if (input instanceof WebAssembly.Module) {
    instance = await WebAssembly.instantiate(input, imports);
  } else if (input instanceof ArrayBuffer || ArrayBuffer.isView(input)) {
    ({ instance } = await WebAssembly.instantiate(input, imports));
  } else if (typeof Response !== "undefined" && input instanceof Response) {
    if (typeof WebAssembly.instantiateStreaming === "function") {
      try {
        ({ instance } = await WebAssembly.instantiateStreaming(input.clone(), imports));
      } catch {
        ({ instance } = await WebAssembly.instantiate(await input.arrayBuffer(), imports));
      }
    } else {
      ({ instance } = await WebAssembly.instantiate(await input.arrayBuffer(), imports));
    }
  } else {
    const resp = await fetch(input);
    if (typeof WebAssembly.instantiateStreaming === "function") {
      try {
        ({ instance } = await WebAssembly.instantiateStreaming(resp.clone(), imports));
      } catch {
        ({ instance } = await WebAssembly.instantiate(await resp.arrayBuffer(), imports));
      }
    } else {
      ({ instance } = await WebAssembly.instantiate(await resp.arrayBuffer(), imports));
    }
  }
  wasm = instance.exports;
  if (typeof wasm.__wasm_call_ctors === "function") wasm.__wasm_call_ctors();
  scratchPtr = wasm.blood_alloc(8, 16) >>> 0;
  if (scratchPtr === 0) throw new Error("wasm scratch allocation failed");
  return wasm;
}

export function version() {
  wasm.playground_version(scratchPtr, scratchPtr + 4);
  return takeOutStr();
}

export function serve_macro_host(session, index, strings, request) {
  const reqBytes = encoder.encode(String(request));
  const reqPtr = allocBytes(reqBytes);
  let status;
  let text;
  try {
    status = wasm.serve_macro_host(
      BigInt(session),
      BigInt(index),
      strings ? 1 : 0,
      reqPtr,
      reqBytes.length,
      scratchPtr,
      scratchPtr + 4,
    );
    text = takeOutStr();
  } finally {
    freeBytes(reqPtr, reqBytes.length);
  }
  if (status !== 0) throw new Error(text);
  return text;
}

function runCompile(payload) {
  const started = Date.now();
  const reqBytes = encoder.encode(JSON.stringify(payload));
  const reqPtr = allocBytes(reqBytes);
  let status;
  let raw;
  try {
    status = wasm.playground_compile(reqPtr, reqBytes.length, scratchPtr, scratchPtr + 4);
    raw = takeOutStr();
  } finally {
    freeBytes(reqPtr, reqBytes.length);
  }
  if (status !== 0 && !raw.startsWith("{")) {
    throw new Error(raw || "compiler trapped");
  }
  const parsed = JSON.parse(raw);
  parsed.millis = typeof parsed.millis === "number" ? parsed.millis : Date.now() - started;
  parsed.free = () => {};
  return parsed;
}

export function compile(paths, sources, entry, optimize, warnings, pseudo_names, size_report, esm) {
  return runCompile({
    paths,
    sources,
    entry,
    optimize,
    warnings: Boolean(warnings),
    pseudo_names: Boolean(pseudo_names),
    size_report: Boolean(size_report),
    esm: Boolean(esm),
    chunked: false,
  });
}

export function compile_chunks(paths, sources, entry, optimize, warnings, pseudo_names, size_report) {
  return runCompile({
    paths,
    sources,
    entry,
    optimize,
    warnings: Boolean(warnings),
    pseudo_names: Boolean(pseudo_names),
    size_report: Boolean(size_report),
    esm: true,
    chunked: true,
  });
}
