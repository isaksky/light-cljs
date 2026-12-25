// light-cljs service adapter for the persistent BBP heap. The transport
// supplies data only. Hold the sole host function in this closure, so
// evaluated units can call only the services the compiler installed.
((api, host) => {
  delete globalThis.__lightSessionHost;
  const apply = Reflect.apply;
  // Define the private slot before user code can install prototype setters.
  Object.defineProperty(host.intrinsics, "projectRoots", {value: null, writable: true});
  const evaluateProject = host.intrinsics.evaluateProject;
  function noteProjectHit(unit) {
    // Bypass the public service wrapper. Its String conversion is replaceable.
    // This telemetry-only request cannot change the namespace queue.
    const saved = emptyNamespaces;
    try { request(["projectHit", unit]); }
    finally { emptyNamespaces = saved; }
  }
  const ready = Promise.resolve();
  const then = Promise.prototype.then;
  const failedJobs = [];
  Object.defineProperty(globalThis, "queueMicrotask", {configurable: true, writable: true, value: function queueMicrotask(callback) {
    if (typeof callback !== "function") throw new TypeError("queueMicrotask requires a function");
    apply(then, ready, [() => {
      try { apply(callback, undefined, []); }
      catch (error) { failedJobs.push(error); }
    }]);
  }});
  // The coordinator owns this queue on its calling thread. A callback
  // can publish new namespaces, even during conversion of a service
  // argument. Invalidate the hint before handing control to the host.
  let emptyNamespaces = -1;
  function request(message) {
    emptyNamespaces = -1;
    let reply = host(message);
    let unitException = null;
    // A callback can run more compiler units before returning. Process
    // these on the suspended call's own stack, preserving exception order.
    while (reply[0] === "call") {
      let response;
      try {
        const value = dispatch(reply);
        if (reply[1] === "evaluate") unitException = null;
        response = ["return", value];
      } catch (e) {
        if (reply[1] === "evaluate" || reply[1] === "call") {
          const err = api.errorValue();
          if (err !== null || e === null) unitException = { value: err };
        }
        response = ["throw", String(e)];
      }
      reply = host(response);
    }
    if (reply[0] === "error") {
      if (message[0] === "host" && unitException !== null) {
        api.rethrowError(unitException.value, reply[1]);
      }
      throw new Error(reply[1]);
    }
    return reply[1];
  }
  function dispatch(message, reason, handled) {
    if (arguments.length === 3) return api.trackRejection(message, reason, handled);
    const value = execute(message[1], message[2], message[3]);
    api.checkBridge(message[3]);
    return value;
  }
  // Compiled once into the image. Only the compiler service can supply
  // the private slot table. Each installation gets new lexical state.
  Object.defineProperty(host.intrinsics, "resetProjectCursor", {value: null, writable: true});
  let projectMacros = null;
  function installRegistry() {
    projectMacros = null;
    host.intrinsics.projectRoots = null;
    return (__LIGHT_COMPILER_REGISTRY__);
  }
  // This private dictionary is append-only. Publish all additions before
  // calling user code so a nested compiler entry can reference them too.
  const readerRows = Object.setPrototypeOf([], null);
  const readerCopy = host.intrinsics.bbpReaderCopy;
  function execute(name, args, frame) {
    if (name === "registerReaderRows" && args.length === 3) {
      const rows = args[0], start = args[1], fresh = args[2];
      if (readerRows.length !== start) throw new Error("BBP reader table mismatch");
      for (let i = 0; i < fresh.length; ++i) readerRows[start + i] = fresh[i];
      for (let i = 0; i < rows.length; ++i) {
        if (typeof rows[i] === "number") rows[i] = readerCopy(readerRows[rows[i]]);
      }
      return api.registerReaderRows(rows);
    }
    // Import and its canonical snapshot form one transaction. Retain
    // the bridge check between the two operations, including nested
    // compiler entries, before publishing the value ID to the host.
    if (name === "importSnapshot") {
      const id = args[1] ? api.importMacroForm(args[0]) : api.importForm(args[0]);
      try {
        api.checkBridge(frame);
        return [id, api.exportForm(id, args[2], args[3])];
      } catch (e) {
        try { api.release(id); } finally { throw e; }
      }
    }
    if (name === "call" && args.length >= 3) {
      emptyNamespaces = args[2];
      try { return api.call(args[0], args[1]); }
      finally { emptyNamespaces = -1; }
    }
    if (name === "installRegistry") return installRegistry();
    // Private, single-use closures. No API handle, registration, or
    // macroReaderFunction call until the ordinary host request arrives.
    if (name === "syncCatalog" && args[2].length && args[2][0] === "\u0000projectMacros") {
      const entries = args[2], table = Object.create(null);
      if (projectMacros !== null || entries.length < 4 || entries.length % 3 !== 1)
        throw new Error("invalid project macros");
      const runtime = globalThis.__lightRuntimeForCompiler;
      for (let i = 1; i < entries.length; i += 3) {
        const key = entries[i], source = entries[i + 1];
        // An ordinary parser rejection leaves this entry cold. Never
        // stringify the exception, create a value ID or run the body.
        let finish;
        try { finish = (0, eval)(entries[i + 2])(runtime); }
        catch (_) { continue; }
        if (typeof finish === "function") table[key] = {source, finish, runtime};
      }
      projectMacros = table;
      return null;
    }
    if (name === "syncCatalog" && args[2].length && args[2][0] === "\u0000projectReset") {
      host.intrinsics.resetProjectCursor();
      return null;
    }
    if (name === "evaluate" && args.length === 2) {
      const source = args[0], key = args[1];
      const entry = projectMacros && projectMacros[key];
      if (entry) delete projectMacros[key];
      if (!entry || entry.source !== source) return [api.evaluate(source), 0];
      return evaluateProject(source, entry);
    }
    // Host-only message on a pristine registry. Keep this out of the public
    // __lightSyncCatalog API. No reader registration, unit demand, visible
    // root, value handle or call into a function body at this point.
    if (name === "syncCatalog" && args[2].length && args[2][0] === "\u0000project") {
      const entries = args[2], table = Object.create(null);
      const runtime = globalThis.__lightRuntimeForCompiler;
      if (host.intrinsics.projectRoots !== null || entries.length < 4 ||
          entries.length % 2 || args[0] !== 0 || args[1] !== 0)
        throw new Error("invalid project seed");
      for (let i = 2; i < entries.length; i += 2) {
        const id = entries[i], source = entries[i + 1];
        const factory = (0, eval)(source);
        const value = factory(runtime);
        if (typeof value !== "function" || table[id] !== undefined)
          throw new Error("invalid project function");
        table[id] = {source, factory, value};
      }
      const hit = entries[1] === "1" ? noteProjectHit : null;
      host.intrinsics.projectRoots = {table, runtime, evaluate: eval, apply, hit};
      return null;
    }
    // A single host request retires the temporary handles in the same
    // order they would have been retired by individual release calls.
    if (name === "releaseExpansion") {
      for (let i = 0; i < args.length; ++i) api.release(args[i]);
      return null;
    }
    if (name === "coreBindings") {
      const snapshots = [], settings = args[2];
      for (let i = 0; i < settings.length; i++) {
        const id = api.importForm(settings[i][1]);
        try {
          snapshots.push(api.exportForm(id, args[0], args[1]));
          api.coreBinding(settings[i][0], id);
        } finally { api.release(id); }
      }
      return snapshots;
    }
    if (name === "collect" || name === "objectBytes") return host([name]);
    if (name === "installGC") {
      Object.defineProperty(globalThis, args[0], {value: () => { host(["collect"]); }, configurable: true, writable: true});
      return null;
    }
    if (name === "installExpansion") {
      api.formServices(form => request(["expand", 0, form]), form => request(["expand", 1, form]), args[0], args[1]);
      return null;
    }
    if (name === "installCallback") {
      const index = args[1];
      const callback = value => {
        if (typeof value !== "string") throw new TypeError("Expected a string");
        for (let i = 0; i < value.length; ++i) {
          const c = value.charCodeAt(i);
          if (c < 0xd800 || c > 0xdfff) continue;
          const next = value.charCodeAt(++i);
          if (c >= 0xdc00 || !(next >= 0xdc00 && next <= 0xdfff)) throw new TypeError("Invalid Unicode in callback argument");
        }
        return request(["callback", index, value]);
      };
      Object.defineProperty(globalThis, args[0], {value: callback, configurable: true, writable: true});
      return null;
    }
    if (name === "holdError") {
      api.holdError();
      return null;
    }
    if (name === "drainJobs") {
      return null;
    }
    if (name === "finishJobs") {
      for (const error of failedJobs) api.jobError(error);
      failedJobs.length = 0;
      api.releaseError(args[0]);
      return null;
    }
    if (name === "runJobs") {
      api.holdError();
      for (const error of failedJobs) api.jobError(error);
      failedJobs.length = 0;
      api.releaseError(args[0]);
      return null;
    }
    if (name === "install") {
      const key = args[0], index = args[1], strings = args[2];
      const fn = value => {
        if (strings ? typeof value !== "string" : !Number.isSafeInteger(value) || value < 0)
          throw new TypeError("Invalid light-cljs service argument");
        const text = String(value);
        if (strings && index === emptyNamespaces && typeof text === "string" &&
            text.length >= 2 && text.length <= 4096 && text[1] === "\0" &&
            (text[0] === "c" || text[0] === "r")) return "";
        return request([strings ? "string" : "unit", index, text]);
      };
      Object.defineProperty(globalThis, key, {value: fn, configurable: true, writable: true});
      return null;
    }
    if (name === "hostFunction") {
      const index = args[0];
      return api.save(api.hostFunction(ids => request(["host", index, ids])));
    }
    if (name === "inputProvider") {
      const index = args[1];
      return api.inputProvider(args[0], () => request(["input", index]));
    }
    return apply(api[name], api, args);
  }
  return [dispatch, host.intrinsics];
})(__lightEvaluator, globalThis.__lightSessionHost)
