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

light-cljs optimizes while the code is still Clojure—whole-program dead-code elimination, protocol specialization, collection edit fusing, constant folding (including `^:const` map lookups), and runtime slicing—and leaves JavaScript property names alone. On the generated 50k and 200k projects, light-cljs produced gzipped bundles 22.1% and 30.3% smaller than shadow-cljs and used 14.5% and 17.1% less time per iteration in Node, respectively.

### Fast release builds, not just fast watch reloads

Watch mode can reload a leaf edit in milliseconds, yet CI release builds still wait on the JVM and Closure Compiler. light-cljs starts as a native binary, expands common core macros (`when`, `cond`, `->`, `case`, `for`, …) natively without entering JavaScript, and caches compact binary IR and finished release outputs across runs.

Read [Why light-cljs exists](docs/rationale.md) for the full design rationale.

## Benchmarks

### Real-world open-source applications (`light-cljs` vs. `shadow-cljs 3.5.15`)

Our primary comparison suite ([`benchmarks/oss-apps/`](benchmarks/oss-apps/README.md)) builds three real-world ClojureScript applications head-to-head against `shadow-cljs 3.5.15` with matched single-bundle release configs, no release source maps, external JS, and real production-code leaf edits. Parallelism is matched with `--jobs N` on `light-cljs` and `-J-XX:ActiveProcessorCount=N` on `shadow-cljs`.

Each build starts a fresh process on an Apple M3 Ultra VM. Athens and Logseq show one run without profile-guided optimization (PGO). Calva shows the median of three alternating rounds with PGO enabled for light-cljs on December 30, 2026.

| Application | Jobs | Clean release (`light` / `shadow`) | Peak RSS (`light` / `shadow`) | Real-code leaf edit (`light` / `shadow`) | `gzip -9` bundle | Verification |
| --- | ---: | --- | --- | --- | --- | --- |
| **Athens Research** (322 ns) | 1 / 12 | **3.16 s / 2.81 s** vs. 33.93 s / 20.25 s (**10.7× / 7.2×**) | **0.90 / 1.22 GB** vs. 1.40 / 2.27 GB | **0.48 s / 0.32 s** vs. 23.02 s / 17.12 s | **414 KB** vs. 470 KB (**-12.0%**) | Node ESM parse |
| **Logseq** (669 ns) | 1 / 12 | **4.51 s / 3.64 s** vs. 68.13 s / 42.79 s (**15.1× / 11.8×**) | **1.25 / 2.10 GB** vs. 3.25 / 3.11 GB | **1.43 s / 0.84 s** vs. 48.48 s / 33.34 s | **1,687 KB** vs. 1,931 KB (**-12.6%**) | Node ESM parse |
| **Calva** (238 ns) | 12 | **1.64 s** vs. 17.44 s (**10.6×**) | **0.83 GB** vs. 1.66 GB | **0.15 s** vs. 15.13 s | **384 KiB** vs. 420 KiB (**-8.5%**) | **509 / 509** Node tests (2,161 assertions) |

Both Calva bundles build the Dart parser at module load. That work falls outside the build and steady-state timings. In nine fresh Node processes per compiler, median load time was 486 ms for light-cljs and 439 ms for shadow-cljs. See [Calva’s staging and timing notes](benchmarks/oss-apps/calva/README.md#parser-initialization-and-timing).

All three apps produce byte-identical JavaScript across `--jobs 1`, `--jobs 8`, and `--jobs 12`.

### Synthetic 50k & 200k projects (+ Clojurific & Node runtime)

On December 28, 2026, we also compared `:advanced` releases, dead-code elimination, startup, and steady-state Node throughput of generated 50,000- and 200,000-line ClojureScript projects on the same M3 Ultra VM (default single job for light-cljs, PGO build):

- **22.7× faster** clean release builds at 200k (`1.89 s` vs. `43.02 s`)
- **76% less peak build memory** (`0.96 GB` vs. `4.04 GB`)
- **30.3% smaller** gzipped output (`699 KB` vs. `1,003 KB`)
- **17.1% less time per iteration** in steady state (`20.04 ms/iter` vs. `24.17 ms/iter` on Node 26)

| Measure | Size | light-cljs (BBP) | shadow-cljs 3.5.3 | clojurific (Vite 8) | light vs. shadow |
| --- | --- | ---: | ---: | ---: | ---: |
| Clean release build | 50k | **0.47 s** (0.29 GB) | 16.43 s (2.71 GB) | 5.24 s (1.91 GB) | **35.0× faster, 89% less RAM** |
| Cached (no changes) | 50k | **0.071 s** (0.12 GB) | 13.96 s (6.09 s best warm JVM) | 2.95 s (1.18 GB) | **195× faster (85× warm)** |
| Cached (one-file edit) | 50k | **0.27 s** (0.18 GB) | 14.07 s (1.99 GB) | 3.19 s (1.22 GB) | **53.0× faster** |
| Clean release build | 200k | **1.89 s** (0.96 GB) | 43.02 s (4.04 GB) | 10.24 s (3.30 GB) | **22.7× faster, 76% less RAM** |
| Cached (no changes) | 200k | **0.26 s** (0.43 GB) | 35.07 s (26.35 s best warm JVM) | 6.66 s (3.31 GB) | **134× faster (100× warm)** |
| Cached (one-file edit) | 200k | **1.05 s** (0.54 GB) | 35.09 s (3.44 GB) | 6.88 s (3.24 GB) | **33.4× faster** |
| Gzipped bundle (`gzip -9`) | 50k / 200k | **219 KB / 699 KB** | 281 KB / 1,003 KB | 372 KB / 1,295 KB | **22.1% / 30.3% smaller** |
| Steady state (Node 26) | 50k / 200k | **4.60 / 20.04 ms/iter** | 5.38 / 24.17 ms/iter | 4.92 / 22.12 ms/iter | **14.5% / 17.1% less time** |

With `--jobs 8` at 50k and `--jobs 16` at 200k, clean builds took **0.19 s** and **0.60 s**. Unchanged rebuilds took 0.025 s and 0.075 s, and one-file edits took 0.12 s and 0.33 s.

Comparisons use unrounded medians. The warm-JVM time is the best of four shadow-cljs releases in one process. See the [benchmark tables](https://isaksky.github.io/light-cljs/benchmarks/) or the [full report, samples and reproduction steps](benchmarks/three-way-comparison.md).

**Startup.** In a fresh Node process, light-cljs produced its first output after 283 ms at 200k, compared with 311 ms for shadow-cljs. At 50k the medians were close (124 ms vs. 127 ms) and the ranges overlapped.

**Small apps.** We [optimize bundle size for projects with 50k+ lines](docs/rationale.md#which-projects-do-we-optimize-for-size). In the separate [November 2026 Chromium benchmarks](benchmarks/runtime-vs-shadow.md#2026-11-24-the-real-workloads-after-the-second-round-light-cljs-1126), TodoMVC was 13% larger gzipped and took 23% longer to become interactive, but added 1,000 todos in `753 ms` vs. `935 ms`. Some lazy-seq pipelines also remain slower than upstream ClojureScript.

## What's included

- **Project builds & hot reload** — `light-cljs.edn` modeled on `shadow-cljs.edn` with `compile`, `watch`, `release`, built-in dev server, `^:dev/before-load` / `^:dev/after-load` hooks, connected `cljs-repl`, nREPL, and definition-level code splitting via [`light.lazy/loadable`](https://isaksky.github.io/light-cljs/libraries/#lazy).
- **Scripts, REPL, and `cljs.test`** — run expressions (`-e`), files, `-m` entrypoints, an interactive `repl`, and `light-cljs test` in the bundled engine, plus `:node-test` and `:browser-test` targets for timer/DOM/npm tests.
- **npm packages & `deps.edn` source libraries** — import npm packages by string (`["react" :as react]`) with optional `:bundler :esbuild`, and opt in to `deps.edn` source dependencies (local paths, pinned Git commits, exact Clojars/Maven releases) without a JVM.
- **In-browser compiler** — the [WebAssembly playground](https://isaksky.github.io/light-cljs/playground/) and [`light-cljs-scripter`](https://isaksky.github.io/light-cljs/script-tags/) for running `<script type="application/x-light-cljs">` tags directly in static HTML pages (inspired by Scittle, compiled in a Web Worker with `defmacro` support and inline source maps).

## Quick start

### Build

light-cljs is written in [Blood](https://github.com/anomalyco/blood) (`0.0.26`) and embeds big-boy-pants-js directly.
Standalone builds use the local workspace and `katamari/`. In compiler-playground,
the workspace and Katamari are one directory up. With Blood `0.0.26` and Clang
16+ installed, run the following from this directory in either checkout.

```sh
blood pkg fetch
blood build light_cljs.cli.main -o target/light-cljs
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
blood check src/ cli/src/
blood test src/ cli/src/ --all-reaching
blood lint src/ cli/src/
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
