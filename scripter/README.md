# light-cljs-scripter

A zero-build browser script runner for `light-cljs`, inspired by [Scittle](https://github.com/babashka/scittle): drop `<script type="application/x-light-cljs">` tags into a static HTML page, compile them to JavaScript in the browser with `light-cljs` (WebAssembly), and execute them directly against the page DOM.

Unlike an interpreter, code compiles to real JavaScript via `light-cljs`'s incremental `DevSession`—so user `defmacro`s work out of the box (expanded in a Web Worker) and compiled code runs at browser JIT speed with inline source maps.

## Quick start

Requires the same `wasm32-unknown-unknown` toolchain, `wasm-bindgen`, and `bb` setup as [playground/README.md](../playground/README.md).

```sh
bb scripter/build.bb build   # compile scripter/crate -> scripter/dist
bb scripter/build.bb check   # run Node integration checks against scripter/dist
bb scripter/build.bb lint    # cargo check scripter/crate for wasm32 with -D warnings
bb scripter/build.bb serve   # serve scripter/dist at http://localhost:8788
```

## HTML usage

Include `light-cljs-scripter.js` as a module script, then write inline or external `<script type="application/x-light-cljs">` tags:

```html
<script type="module" src="light-cljs-scripter.js"></script>

<script type="application/x-light-cljs" src="examples/macros.cljs"></script>
<script type="application/x-light-cljs" src="examples/counter.cljs"></script>
<script type="application/x-light-cljs">
  (ns demo.page
    (:require [demo.counter :as counter]))

  (counter/mount! "counter-root")
</script>
```

### Lazy virtual files (`data-path` / `data-lazy`)

Register a `.cljs`, `.lcljs`, or `.cljc` file without evaluating it eagerly so `(:require [...])` loads it on demand:

```html
<script type="application/x-light-cljs"
        src="app/math.cljs"
        data-path="app/math.cljs"
        data-lazy></script>
```

Eager `<script>` tags run in document order (if an eager tag also sets `data-path`, its source is registered after execution so `:reload` can reload it without causing duplicate execution).

### JavaScript / ESM packages & manual evaluation

To load async ES modules before script tags run, disable auto-evaluation, register packages, and call `evalScriptTags()`:

```html
<script>window.LIGHT_CLJS_DISABLE_AUTO_EVAL = true;</script>
<script type="module">
  import * as scripter from "./light-cljs-scripter.js";
  import * as myLib from "https://esm.sh/some-lib";

  scripter.registerPackage("some-lib", myLib);
  await scripter.evalScriptTags();
</script>
```

Inside ClojureScript, require the package normally: `(:require ["some-lib" :as lib])`. Note that `registerPackage` populates the page-wide `globalThis.lightCljsPackages` registry shared by light-cljs dev runtimes on the page.

### Analysis mode & recovery

- **Dev warning mode is enabled by default** (matching `light-cljs watch` / `DevSession`): undeclared Vars emit located warnings rather than hard errors. Pass `{ warningMode: false }` to `createSession()` or call `await setWarningMode(false)` for strict analysis.
- **Session recovery:** Syntax errors, analysis errors, throwing macros, and single-form runtime exceptions leave the session usable. Terminal failures (worker crash, watchdog timeout, bridge conversion limits, or a runtime error aborting mid-script after later forms compiled) mark the session terminal (`isTerminal() === true`); call `await reset()` to start a clean worker and runtime.

### JavaScript API (`window.lightCljs` / ESM exports)

- `ready()` — resolves when the compiler worker and shared runtime are booted.
- `evalString(code, { file, namespace, mode, restoreNamespace })` — incrementally compile and run ClojureScript, returning the last form's value.
- `loadFile(url, { path, file, namespace })` — fetch a `.cljs`/`.lcljs`/`.cljc` URL and load it.
- `evalScriptTags(root = document)` — evaluate any unevaluated `script[type="application/x-light-cljs"]` tags in document order.
- `registerSource(path, code)` — register or replace a virtual `.lcljs`/`.cljs`/`.cljc` file for `(:require [...])`.
- `registerPackage(name, mod)` — bind a JS module into page-wide `globalThis.lightCljsPackages` for string `(:require ["name" :as alias])`.
- `setWarningMode(on)` / `warningMode()` — toggle dev warning mode vs strict analysis.
- `disableAutoEval()` — opt out of automatic `DOMContentLoaded` evaluation.
- `prStr(value)` — format a ClojureScript value using the page's runtime printer.
- `isTerminal()` / `reset()` — inspect terminal failure state and reboot the worker and runtime cleanly.
- `createSession(options)` — create an isolated session (`{ identity, warningMode, timeoutMs, sourceMaps, onWarning }`) without touching `document`.
- `destroy()` — terminate the compiler worker and release this session's runtime globals.

## Architecture

- **`scripter/crate`** compiles `light-cljs` (`default-features = false`) to WebAssembly and exposes `ScripterSession` over `DevSession`, `DynamicSourceProvider`, and `dev_build::runtime_file`.
- **`compiler-worker.js` + `macro-host.js`** run the WASM compiler and compile-time macro expansion inside a Web Worker, keeping macro state phase-isolated from the page's globals and keeping compilation off the UI thread.
- **`light-cljs-scripter.js`** evaluates the shared runtime once on the main thread and executes each compiled unit (with remapped inline source maps containing `sourcesContent`) against it.

## Boundaries

- Requires `eval` (`unsafe-eval` under CSP) to run emitted JavaScript units.
- Same language boundary as `light-cljs`: no `.clj` JVM macros and no Google Closure Library (`goog.*`).
- Ships the WebAssembly compiler plus the unsliced runtime, so it is intended for docs, prototypes, and internal tools rather than size-sensitive production bundles.
- The synchronous browser macro bridge retains imported form provenance for the lifetime of a session; for long-lived macro-heavy scratchpads, call `reset()` to reclaim worker state.
