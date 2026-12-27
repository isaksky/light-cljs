// Thin JS loader for the Blood WebAssembly scripter build, replacing
// wasm-bindgen's generated `pkg/light_cljs_scripter.js` with the same API.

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
          host.open(session, readStr(servicesPtr, servicesLen));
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
          const result = host.call(
            session,
            readStr(namePtr, nameLen),
            readStr(argsPtr, argsLen),
          );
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
          host.install(session, readStr(namePtr, nameLen), Number(index), strings !== 0);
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
    input = new URL("./light_cljs_scripter_bg.wasm", import.meta.url);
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
  wasm.scripter_version(scratchPtr, scratchPtr + 4);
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

function callStr1(fn, handle, a) {
  const ab = encoder.encode(String(a));
  const ap = allocBytes(ab);
  try {
    fn(handle, ap, ab.length, scratchPtr, scratchPtr + 4);
    return takeOutStr();
  } finally {
    freeBytes(ap, ab.length);
  }
}

export class ScripterSession {
  constructor(identity, warningMode) {
    const idBytes = encoder.encode(String(identity ?? "default"));
    const idPtr = allocBytes(idBytes);
    const hasWm = typeof warningMode === "boolean" ? 1 : 0;
    const wm = warningMode ? 1 : 0;
    try {
      const handle = wasm.scripter_session_new(idPtr, idBytes.length, hasWm, wm);
      this._handle = BigInt(handle);
    } finally {
      freeBytes(idPtr, idBytes.length);
    }
    if (this._handle === 0n) {
      throw new Error("failed to create scripter session");
    }
  }

  runtime_js() {
    wasm.scripter_runtime_js(this._handle, scratchPtr, scratchPtr + 4);
    return takeOutStr();
  }

  runtime_global() {
    wasm.scripter_runtime_global(this._handle, scratchPtr, scratchPtr + 4);
    return takeOutStr();
  }

  roots_global() {
    wasm.scripter_roots_global(this._handle, scratchPtr, scratchPtr + 4);
    return takeOutStr();
  }

  namespace() {
    wasm.scripter_namespace(this._handle, scratchPtr, scratchPtr + 4);
    return takeOutStr();
  }

  set_namespace(namespace) {
    const nb = encoder.encode(String(namespace));
    const np = allocBytes(nb);
    try {
      wasm.scripter_set_namespace(this._handle, np, nb.length);
    } finally {
      freeBytes(np, nb.length);
    }
  }

  loaded(namespace) {
    const nb = encoder.encode(String(namespace));
    const np = allocBytes(nb);
    try {
      return wasm.scripter_loaded(this._handle, np, nb.length) !== 0;
    } finally {
      freeBytes(np, nb.length);
    }
  }

  is_terminal() {
    return wasm.scripter_is_terminal(this._handle) !== 0;
  }

  warning_mode() {
    return wasm.scripter_warning_mode(this._handle) !== 0;
  }

  set_warning_mode(on) {
    wasm.scripter_set_warning_mode(this._handle, on ? 1 : 0);
  }

  register_file(path, source) {
    const pb = encoder.encode(String(path));
    const sb = encoder.encode(String(source));
    const pp = allocBytes(pb);
    const sp = allocBytes(sb);
    let status;
    let err;
    try {
      status = wasm.scripter_register_file(
        this._handle,
        pp,
        pb.length,
        sp,
        sb.length,
        scratchPtr,
        scratchPtr + 4,
      );
      err = takeOutStr();
    } finally {
      freeBytes(pp, pb.length);
      freeBytes(sp, sb.length);
    }
    if (status !== 0) throw new Error(err);
  }

  compile_source(file, source, mode) {
    const fb = encoder.encode(String(file));
    const sb = encoder.encode(String(source));
    const mb = encoder.encode(String(mode ?? "eval"));
    const fp = allocBytes(fb);
    const sp = allocBytes(sb);
    const mp = allocBytes(mb);
    try {
      wasm.scripter_compile_source(
        this._handle,
        fp,
        fb.length,
        sp,
        sb.length,
        mp,
        mb.length,
        scratchPtr,
        scratchPtr + 4,
      );
      return takeOutStr();
    } finally {
      freeBytes(fp, fb.length);
      freeBytes(sp, sb.length);
      freeBytes(mp, mb.length);
    }
  }

  free() {
    if (this._handle !== 0n) {
      const h = this._handle;
      this._handle = 0n;
      wasm.scripter_session_free(h);
    }
  }
}
