# light-cljs

A fast Clojure compiler for JavaScript—one executable, no JVM, no Google Closure Compiler.

[Playground](https://isaksky.github.io/light-cljs/playground/) ·
[Documentation](https://isaksky.github.io/light-cljs/) ·
[Getting started](https://isaksky.github.io/light-cljs/getting-started/) ·
[Benchmarks](https://isaksky.github.io/light-cljs/benchmarks/) ·
[Why light-cljs exists](docs/rationale.md)

light-cljs compiles `.cljs`, `.lcljs`, and `.cljc` source into self-contained ES modules. The same binary powers a `shadow-cljs`-style build tool (`compile`, `watch`, `release`, connected `cljs-repl`), a script runner, a REPL, and a `cljs.test` runner—embedding [big-boy-pants-js](https://isaksky.github.io/light-cljs/runtime/#bbp) so no JDK, Node.js, or Closure toolchain is required to compile or run code. A WebAssembly build powers the [browser playground](https://isaksky.github.io/light-cljs/playground/) and [`light-cljs-scripter`](https://isaksky.github.io/light-cljs/script-tags/) for `<script>` tags.

> **Status:** Pre-1.0, under active development. Core language features—macros, namespaces, persistent and sorted collections, lazy sequences, transducers, protocols, types, records, multimethods, atoms, `^:async`/`await`, and JS interop—are continuously tested against ClojureScript. By design, light-cljs omits the JVM and `goog.*`; see [Trade-offs and differences](#trade-offs-and-differences) before porting an existing project.

## Why light-cljs?

### No JVM or Closure toolchain to maintain

Compiling a frontend shouldn't mean installing and patching a JDK, Clojure tooling, Closure Compiler, and Node on every developer laptop and CI runner. Even when a JDK security advisory hits a component your build never touches, someone still has to audit it or roll out an update.

light-cljs runs as a single native executable with its own embedded JavaScript engine and Clojure-level optimizer.

### One language for macros and application code

With the standard ClojureScript compiler, macros live in `.clj` files and run on the JVM, where `(/ 1 2)` evaluates to the exact ratio `1/2` while the compiled app gets JavaScript's `0.5`.

In light-cljs, a macro and its caller can live in the same `.cljs` file—both run as JavaScript, at different times, with the same rules for numbers and collections:

```clojure
(defmacro half [] (/ 1 2))

(js/console.log (half) (/ 1 2))
;; => 0.5 0.5
```

In a release build, the compiler expands `half` and folds the second division at build time. The app logs two constants—shipping neither the macro nor the compiler.

### Fewer release-only surprises

Under Closure Compiler `:advanced`, a missing `^js` type hint can silently mangle a host method name in production:

```clojure
(defn open-page [browser]
  (.newPage browser))
;; shadow-cljs release without ^js => TypeError: browser.Sb is not a function
;; light-cljs release              => browser.newPage()
```

light-cljs optimizes while the code is still Clojure—whole-program dead-code elimination, protocol specialization, collection edit fusing, constant folding (including `^:const` map lookups), and runtime slicing—and leaves JavaScript property names alone. Skipping Closure does not mean shipping larger or slower bundles on real codebases: on 50k–200k-line benchmarks, gzipped output is 7–15% smaller and steady-state runtime is 14–16% faster than shadow-cljs.

### Fast release builds, not just fast watch reloads

Watch mode can reload a leaf edit in milliseconds, yet CI release builds still wait on the JVM and Closure Compiler. light-cljs starts as a native binary, expands common core macros (`when`, `cond`, `->`, `case`, `for`, …) natively without entering JavaScript, and caches compact binary IR and finished release outputs across runs.

Read [Why light-cljs exists](docs/rationale.md) for the full design rationale.

## Benchmarks

On a generated 200,000-line ClojureScript codebase (`:advanced` release, default single job `--jobs 1`, Apple M3 Ultra VM, December 2026):

- **22.6× faster** clean release builds (`1.76 s` vs. `39.72 s` in shadow-cljs; **`0.50 s`** with `--jobs 16`)
- **5.8× less RAM** peak build memory (`0.70 GB` vs. `4.07 GB`)
- **15.4% smaller** gzipped output (`848 KB` vs. `1,003 KB`)
- **16% faster** steady-state runtime (`17.85` vs. `21.25 ms/iter` on Node 26)

| Measure | Size | light-cljs (BBP) | shadow-cljs 3.5.3 | clojurific (Vite 8) | light vs. shadow |
| --- | --- | ---: | ---: | ---: | ---: |
| Clean release build | 50k | **0.47 s** (0.27 GB) | 16.08 s (2.52 GB) | 5.12 s (1.86 GB) | **33.9× faster, 9.5× less RAM** |
| Cached (no changes) | 50k | **0.07 s** (0.09 GB) | 13.25 s (5.98 s warm JVM) | 2.87 s (1.16 GB) | **190× faster** (86× warm) |
| Cached (one-file edit) | 50k | **0.27 s** (0.15 GB) | 13.48 s (1.75 GB) | 3.06 s (1.16 GB) | **49× faster** |
| Clean release build | 200k | **1.76 s** (0.70 GB) | 39.72 s (4.07 GB) | 9.67 s (3.24 GB) | **22.6× faster, 5.8× less RAM** |
| Cached (no changes) | 200k | **0.23 s** (0.28 GB) | 32.90 s (23.54 s warm JVM) | 6.24 s (3.25 GB) | **140× faster** (100× warm) |
| Cached (one-file edit) | 200k | **0.99 s** (0.48 GB) | 32.53 s (3.64 GB) | 6.40 s (3.30 GB) | **33× faster** |
| Gzipped bundle (`gzip -9`) | 50k / 200k | **260 KB / 848 KB** | 281 KB / 1,003 KB | 372 KB / 1,295 KB | **-7.4% / -15.4%** |
| Steady state (Node 26) | 50k / 200k | **3.98 / 17.85 ms/iter** | 4.65 / 21.25 ms/iter | 4.22 / 19.44 ms/iter | **14% / 16% faster** |

*Parallel `--jobs 8` / `--jobs 16` drops clean builds to **0.16 s** (50k) and **0.50 s** (200k), unchanged cached rebuilds to **0.02 s** / **0.06 s**, and one-file edits to **0.18 s** / **0.40 s**. Full tables, ranges, and reproduction steps are in the [benchmarks page](https://isaksky.github.io/light-cljs/benchmarks/) and [benchmarks/three-way-comparison.md](benchmarks/three-way-comparison.md).*

**Where light-cljs still loses:** cold 1-iteration startup on Node is 1–8% slower than shadow-cljs (overtaken within 10 iterations). We [target bundle size on 50k+ line projects](docs/rationale.md#which-projects-do-we-optimize-for-size), so small apps under 10k lines can be larger after gzip—for example, in our [Chromium browser benchmarks](benchmarks/runtime-vs-shadow.md), TodoMVC was 13% larger gzipped and took 1.23× longer to become interactive, while adding 1,000 todos faster (`753 ms` vs. `935 ms`). Some lazy-seq pipelines also remain slower than upstream ClojureScript.

## What's included

- **Project builds & hot reload** — `light-cljs.edn` modeled on `shadow-cljs.edn` with `compile`, `watch`, `release`, built-in dev server, `^:dev/before-load` / `^:dev/after-load` hooks, connected `cljs-repl`, nREPL, and definition-level code splitting via [`light.lazy/loadable`](https://isaksky.github.io/light-cljs/libraries/#lazy).
- **Scripts, REPL, and `cljs.test`** — run expressions (`-e`), files, `-m` entrypoints, an interactive `repl`, and `light-cljs test` in the bundled engine, plus `:node-test` and `:browser-test` targets for timer/DOM/npm tests.
- **npm packages & `deps.edn` source libraries** — import npm packages by string (`["react" :as react]`) with optional `:bundler :esbuild`, and opt in to `deps.edn` source dependencies (local paths, pinned Git commits, exact Clojars/Maven releases) without a JVM.
- **In-browser compiler** — the [WebAssembly playground](https://isaksky.github.io/light-cljs/playground/) and [`light-cljs-scripter`](https://isaksky.github.io/light-cljs/script-tags/) for running `<script type="application/x-light-cljs">` tags directly in static HTML pages (inspired by Scittle, compiled in a Web Worker with `defmacro` support and inline source maps).

## Quick start

### Build

light-cljs is written in [Blood](https://github.com/anomalyco/blood) (`0.0.22`) and embeds big-boy-pants-js directly. With Blood `0.0.22` and Clang 16+ installed:

```sh
git clone https://github.com/isaksky/light-cljs.git
cd light-cljs
blood pkg fetch
blood build -o target/light-cljs
./target/light-cljs -e '(mapv inc [1 2 3])'
# [2 3 4]
```

Copy `target/light-cljs` onto your `PATH` (for example `~/.local/bin`). For an LLVM profile-guided build (`--opt 3 --lto thin --pgo`), run `bb scripts/build_pgo.bb`. On macOS, `--engine jsc` selects the built-in `JavaScriptCore.framework` differential oracle.

### Create and run a project

```sh
mkdir hello && cd hello
light-cljs init
light-cljs watch app      # dev build + file watcher + dev server + nREPL
```

Open the URL printed by `watch`. In another terminal, attach a live browser REPL with `light-cljs cljs-repl app`. Build an optimized release when ready:

```sh
light-cljs release app
node out/release/hello.core.js
```

### Scripts, REPL, and tests

```sh
light-cljs -e '(/ 1 2)'                                   # evaluate an expression -> 0.5
light-cljs --source-paths src -m app.main 42 3            # call app.main/-main with args
light-cljs repl                                           # interactive REPL
light-cljs test --source-paths src --source-paths test    # run cljs.test suites
```

For full walkthroughs, see the online guides:
[Getting started](https://isaksky.github.io/light-cljs/getting-started/) ·
[Watch & reload](https://isaksky.github.io/light-cljs/development/) ·
[Use npm packages](https://isaksky.github.io/light-cljs/packages/) ·
[Add `deps.edn` libraries](https://isaksky.github.io/light-cljs/dependencies/) ·
[Run tests](https://isaksky.github.io/light-cljs/testing/) ·
[Run in `<script>` tags](https://isaksky.github.io/light-cljs/script-tags/) ·
[CLI reference](docs/cli.md)

## Trade-offs and differences

- **No JVM or `.clj` files:** Macros live in `.cljs`, `.lcljs`, or `.cljc` files and are required with `:require` (`:require-macros` is rejected; `.clj` files are never read). Macros that call Java APIs need a [port](https://isaksky.github.io/light-cljs/porting/).
- **No Google Closure Library (`goog.*`):** Bundled namespaces cover `cljs.core` (supported subset), `clojure.string`, `clojure.set`, `clojure.data`, `clojure.walk`, `clojure.zip`, `clojure.template`, `clojure.edn`, `cljs.reader`, `cljs.test`, `cljs.pprint`, `clojure.core.protocols`, `clojure.datafy`, `cljs.math`, `light.build`, and `light.lazy`. `goog.*`, `core.async`, and `test.check` are not bundled.
- **JavaScript numbers everywhere:** Macro expansion uses JS Numbers too—`N`/`M` literals and integral ratios (`4/2`) become Numbers, while non-integral ratios (`1/3`) are rejected.
- **Porting without forking:** Reader conditionals recognize `:lcljs`, `:cljs`, and `:default` (first matching branch wins). Putting a `.lcljs` file on `:source-paths` cleanly overrides a library's `.cljs` namespace while keeping the original namespace name.
- **Embedded runtime scope:** Scripts, `repl`, `light-cljs test`, and macro isolates expose ECMAScript intrinsics and `console` only—no timers, DOM, filesystem, network, or Node APIs. Use `:node-test` or `:browser-test` for tests that need them, and [`light.build/resource`](https://isaksky.github.io/light-cljs/libraries/#build) for tracked compile-time file reads.

See [Differences from ClojureScript](https://isaksky.github.io/light-cljs/differences/), [Porting a library](https://isaksky.github.io/light-cljs/porting/), and [docs/compiler.md](docs/compiler.md) for the complete semantics and edge cases.

## How it works

```mermaid
flowchart LR
    Src[".lcljs / .cljs / .cljc"] --> Frontend["Tokenizer → Parser → Reader → Analyzer"]
    Frontend <--> Native["Native Core Macros (Blood)"]
    Frontend <--> UserMacros["User Macros (BBP / JSC / Browser JS)"]
    Frontend --> Opt["Clojure Optimizer & Runtime Slicer"]
    Opt --> JS["ES Modules / Chunks"]
    Opt --> Run["BBP (-e / -m / repl / test)"]
```

A zero-copy tokenizer and flat-arena parser feed the analyzer, which expands hot core macros natively and runs `defmacro`s in big-boy-pants-js (or the browser's JS engine in WebAssembly builds). At `:advanced`, the optimizer runs whole-program Rapid Type Analysis, collection edit fusing, constant folding and pooling, budgeted inlining, and unit-based runtime slicing before emitting ES modules.

Dive deeper in [Compiler optimizations](https://isaksky.github.io/light-cljs/optimizations/), [Runtime & data structures](https://isaksky.github.io/light-cljs/runtime/), and [Speed & caching](https://isaksky.github.io/light-cljs/performance/).

## Examples

| Path | Demonstrates |
| --- | --- |
| [examples/react](examples/react/README.md) | React + npm packages, browser hot reload, Node tests, and esbuild release |
| [examples/features](examples/features) | `light-cljs.edn` project with code splitting (`light.lazy/loadable`) |
| [examples/testing](examples/testing/light-cljs.edn) | `light-cljs test`, `:node-test`, and `:browser-test` |
| [examples/portable](examples/portable) | Two-file `.cljc` + `.lcljs` namespace, `:lcljs` branch, and `.lcljs` override |
| [examples/dev](examples/dev) & [examples/dev-two-file](examples/dev-two-file) | Dev workflow: `defonce`, macros, records, and reload hooks |
| [examples/macros](examples/macros) & [examples/namespaces](examples/namespaces) | Multi-namespace compilation and `.cljs` macros |
| [examples/native](examples/native) & [examples/closure.cljs](examples/closure.cljs) | Standalone scripts and single-file compilation |

## Development and testing

The test suite requires Node.js (optional upstream checkouts under `research/` are detected automatically and skip cleanly when absent):

```sh
blood check
blood test --all-reaching
blood lint
node tests/support/js_runtime.test.js
bb scripts/conformance.bb --suite namespaces,boundaries,sci
```

Build and verify the documentation site or WebAssembly bundles locally:

```sh
bb site/build.bb build --reuse-playground   # rebuild site & check links (drop flag for full wasm build)
bb site/build.bb serve                      # preview docs + playground locally
bb site/check.bb target/light-cljs          # run docs examples against the built binary
bb scripter/build.bb build                  # build light-cljs-scripter wasm bundle
```

## Documentation

- **User guides (web):** [Overview](https://isaksky.github.io/light-cljs/) · [Getting started](https://isaksky.github.io/light-cljs/getting-started/) · [Differences](https://isaksky.github.io/light-cljs/differences/) · [FAQ](https://isaksky.github.io/light-cljs/faq/) · [Bundled libraries](https://isaksky.github.io/light-cljs/libraries/) · [Configuration](https://isaksky.github.io/light-cljs/configuration/)
- **CLI & workflow reference:** [CLI](docs/cli.md) · [Build configuration](docs/build-configuration.md) · [Dev workflow](docs/dev-workflow.md) · [Porting & `deps.edn`](docs/porting.md) · [Code splitting](docs/code-splitting.md) · [Module startup](docs/module-startup.md) · [Evaluation & scripting](docs/evaluation.md)
- **Compiler internals:** [Compiler architecture](docs/compiler.md) · [Advanced optimization](docs/advanced-optimization.md) · [Value layout](docs/value-layout.md) · [Cache contract](docs/compiler-cache.md) · [Concurrency (`--jobs`)](docs/compiler-concurrency.md) · [Evaluator & engines](docs/evaluator.md) · [Browser macros](docs/browser-macros.md) · [Lexer](docs/lexer.md) & [Parser](docs/parser.md)
- **Verification & performance:** [Testing & benchmarks](docs/testing.md) · [Model checks & property tests](docs/verification.md) · [Compiler performance dos & don'ts](docs/dos-and-donts.md)

## Acknowledgements

light-cljs stands on the work of the Clojure community:

- [Rich Hickey](https://github.com/richhickey) for Clojure and ClojureScript, whose language design, core library, and test suite this compiler follows and is checked against.
- [David Nolen](https://github.com/swannodette) for leading ClojureScript, whose analyzer and compiler shaped how light-cljs resolves and emits code.
- [Thomas Heller](https://github.com/thheller) for [shadow-cljs](https://github.com/thheller/shadow-cljs), which inspired our build configuration, watch workflow, hot reload hooks, npm support, and lazy-loading API.
- [Michiel Borkent](https://github.com/borkdude) for ClojureScript `async`/`await`, [SCI](https://github.com/babashka/sci) (evaluator conformance fixtures), [Scittle](https://github.com/babashka/scittle) (inspiration for `light-cljs-scripter`), and [Babashka](https://babashka.org/) (project scripts and site build).

See [Acknowledgements](https://isaksky.github.io/light-cljs/acknowledgements/) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for full source credits (including QuickJS Unicode tables, Goose runtime work, and the optional V8 comparison oracle).

## License

light-cljs is released under the [Eclipse Public License 2.0](LICENSE). Files adapted from ClojureScript and SCI remain under the Eclipse Public License 1.0, retain their upstream copyright notices, and are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) (full text in [epl-v10.html](epl-v10.html)). Compiled programs that use `clojure.string` or `clojure.set` embed JavaScript compiled from those EPL-1.0 files. The notices also cover the BBP runtime, Unicode tables, and optional V8 comparison build.
