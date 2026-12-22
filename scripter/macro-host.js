// Browser-side ScriptHost for light-cljs's interactive macro evaluator
// (src/host_evaluator.rs). Runs inside the light-cljs-scripter Web Worker so
// compile-time macro expansion stays off the main thread and isolated from
// the page's globals.
export function createMacroHost(serve) {
  const sessions = new Map();
  const ownedGlobals = new Map();

  const special = (value) =>
    value !== value || value === Infinity || value === -Infinity || Object.is(value, -0);
  const replace = (_key, value) =>
    typeof value === "number" && special(value)
      ? { $n: Object.is(value, -0) ? "-0" : String(value) }
      : value;
  const revive = (_key, value) =>
    value !== null && typeof value === "object" && !Array.isArray(value) && "$n" in value
      ? Number(value.$n)
      : value;
  const parse = (text) => (text.includes('"$n"') ? JSON.parse(text, revive) : JSON.parse(text));

  const describe = (error) => {
    try {
      return String(error);
    } catch {
      return Object.prototype.toString.call(error);
    }
  };
  const guard = (f) => {
    try {
      return f();
    } catch (error) {
      throw describe(error);
    }
  };

  function restoreOwnedGlobals(session) {
    const saved = ownedGlobals.get(session);
    ownedGlobals.delete(session);
    if (!saved) return;
    for (const [name, prior] of saved.entries()) {
      try {
        if (prior.existed) {
          Object.defineProperty(globalThis, name, prior.descriptor);
        } else {
          Reflect.deleteProperty(globalThis, name);
        }
      } catch {}
    }
  }

  return {
    engine: () =>
      (typeof navigator === "object" && navigator.userAgent) ||
      (typeof process === "object" ? `node ${process.version}` : "unknown"),
    open: (session, services) =>
      guard(() => {
        ownedGlobals.set(session, new Map());
        sessions.set(session, (0, eval)(services));
      }),
    call: (session, name, args) =>
      guard(() => {
        const services = sessions.get(session);
        const result = services[name](...parse(args));
        services.checkBridge();
        return JSON.stringify(result ?? null, replace);
      }),
    install: (session, name, index, strings) =>
      guard(() => {
        const saved = ownedGlobals.get(session);
        if (saved && !saved.has(name)) {
          const descriptor = Object.getOwnPropertyDescriptor(globalThis, name);
          saved.set(name, { existed: descriptor !== undefined, descriptor });
        }
        globalThis[name] = strings
          ? (request) => {
              if (typeof request !== "string") {
                throw new TypeError("compiler service expects a string");
              }
              return serve(session, index, true, request);
            }
          : (id) => {
              if (typeof id !== "number" || !Number.isSafeInteger(id) || id < 0) {
                throw new Error("invalid compiler unit service ID");
              }
              return serve(session, index, false, String(id));
            };
      }),
    close: (session) => {
      const services = sessions.get(session);
      sessions.delete(session);
      restoreOwnedGlobals(session);
      try {
        services?.clear();
      } catch {}
    },
  };
}
