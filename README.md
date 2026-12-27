# light-cljs

light-cljs compiles Clojure to JavaScript. It reads `.lcljs`, `.cljs`, and
`.cljc` files and emits self-contained JavaScript with its own runtime
for persistent collections. The same compiler powers a project build tool
(`light-cljs.edn` with `compile`,
`watch`, `release`, and `cljs-repl`), a script runner, a `cljs.test` runner
(`light-cljs test`), and a REPL. The native build runs JavaScript with big-boy-pants-js.
No Node, JVM, or installed `cljs.core` is required to run code.

Try the [browser playground](https://isaksky.github.io/light-cljs/playground/)
or [build your first app](https://isaksky.github.io/light-cljs/getting-started/).
Read [why light-cljs exists](docs/rationale.md). The
[documentation](https://isaksky.github.io/light-cljs/) explains
[how it differs from ClojureScript](https://isaksky.github.io/light-cljs/differences/)
and [what makes builds fast](https://isaksky.github.io/light-cljs/performance/).

**Status:** Pre-1.0, under active development. Core language features—special
forms, macros, namespaces, persistent and sorted collections, lazy sequences,
transducers, protocols, types, records, multimethods, atoms, exceptions, and
JavaScript interop—work and are regularly tested against standard ClojureScript.
By design, light-cljs is not a drop-in replacement for shadow-cljs: it omits the
JVM, the Google Closure Library, and a built-in npm resolver in favor of a single JS
runtime, lower memory, and faster builds. Opt-in `deps.edn` source libraries
(local paths, pinned Git commits, and exact Clojars/Maven Central releases)
resolve in the CLI without a JVM. Work continues on runtime
performance, additional pure-Clojure libraries, and prebuilt releases.
See [Known boundaries](#known-boundaries).

## Quick start

### Build

Native light-cljs is written in [Blood](https://github.com/anomalyco/blood) (`0.0.22`)
and embeds big-boy-pants-js (BBP), a pure-Blood JavaScript engine (`src/bbp/`).
With Blood `0.0.22` and Clang 16+ installed, run from the repository root:

```sh
blood pkg fetch
blood build -o target/light-cljs
./target/light-cljs -e '(reduce + (map inc (range 80)))'
# 3240
```

For an LLVM profile-guided build (`--opt 3 --lto thin --pgo`), run
`bb scripts/build_pgo.bb`. Node.js is used by parts of the test suite.

On macOS, the `JavaScriptCore.framework` differential oracle is built in and
can be selected with `--engine jsc`:

```sh
./target/light-cljs --engine jsc -e '(reduce + (map inc (range 80)))'
# 3240
```

`--engine` checks your selection and never switches engines on an error.

WebAssembly builds (`playground/wasm/`, `scripter/wasm/`) run macros through
the embedder's `ScriptHost` (the browser's own JavaScript engine) with no
embedded BBP VM.

### Run scripts or a REPL

```sh
light-cljs -e '(/ 1 2)'
# 0.5

light-cljs --source-paths examples/native examples/native/demo.cljs
# Hello from compiled JavaScript
# {:squares [1 4 9 16 25], :sum 15}

# Call a namespace's -main (or NAMESPACE/FUNCTION) with arguments
light-cljs --source-paths src -m app.main 42 3

light-cljs repl
```

### Run `cljs.test` suites

```sh
light-cljs test --source-paths src --source-paths test   # every namespace ending in -test
light-cljs test app.math-test                            # one namespace; :source-paths from light-cljs.edn
```

`light-cljs test` discovers the test namespaces, compiles a runner with the
persistent compiler cache, runs synchronous and promise-based (`^:async`) tests
in the bundled engine, and exits nonzero on any failure or error. The
engine has no timers, DOM, or Node APIs, so tests that need them belong in a
Node or browser test build: a `light-cljs.edn` build with `:target :node-test`
or `:target :browser-test` generates the runner, runs it in Node (`:autorun`) or
in the dev page, and reruns it on every change in `light-cljs watch`
([examples/testing](examples/testing/light-cljs.edn),
[docs/cli.md](docs/cli.md#test-builds-node-test-browser-test)).

### Build and watch a project (`light-cljs.edn`)

Create a project in a new directory and open the URL printed by the watcher.

```sh
mkdir hello && cd hello
light-cljs init
light-cljs watch app
```

`light-cljs.edn` defines builds modeled on `shadow-cljs.edn` (`:source-paths`,
`:builds`, `:dev`/`:release` overrides, dev HTTP server, hot reload, and nREPL):

```sh
cd examples/features           # from the compiler checkout
light-cljs watch features      # dev build + file watcher + dev server + nREPL
light-cljs cljs-repl features  # attach a REPL to the running watch (another terminal)
light-cljs compile features    # one-shot reloadable dev build
light-cljs release features    # optimized code-split release build (:advanced)
```

### Source libraries (`deps.edn`)

Library authors need only a `deps.edn` (no `light-cljs.edn` and no JVM):

```clojure
;; Compatibility or source library deps.edn
{:paths ["src"]
 :deps {vendor/widgets {:mvn/version "1.2.3"}}}
```

Applications opt in explicitly so an unrelated JVM `deps.edn` never triggers
downloads: set `:deps true` (or `:deps {:aliases [:dev]}`) in `light-cljs.edn`,
or pass `--deps` / `--deps-file` / `--deps-alias` on the CLI. Inspect the
resolved graph, overrides, exclusions, and source root origins with:

```sh
light-cljs deps                  # dependency tree and source root origins
light-cljs deps app --mode release
```

A small compatibility library can depend on an exact Clojars or Maven Central
release and supply only the `.lcljs` namespaces needed to patch it—callers keep
requiring the original namespace names without copying the upstream tree. See
[docs/porting.md](docs/porting.md#8-publishing-consuming-and-patching-source-libraries),
[docs/build-configuration.md](docs/build-configuration.md#source-dependencies-deps-and-depsedn),
and [docs/cli.md](docs/cli.md#source-dependencies-depsedn-and-light-cljs-deps).

### Use npm packages in a browser

Install your dependencies and esbuild locally. Put `:bundler :esbuild` in your
browser build, then require packages by string, e.g. `["react" :as react]`.
The [React example](examples/react/README.md) includes a counter with hot reload,
a Node test, and a minified browser release.

```sh
cd examples/react
npm ci
light-cljs watch app
```

### Application startup and exports

A namespace loads for its top-level effects. Choose an initializer with
`:modules {:main {:init-fn demo.main/init}}`. It runs once on startup.
Use `^:dev/after-load` for work that should repeat on reload. Libraries
can declare `:exports {add demo.math/add default demo.math/calculate}`.
See [module startup](docs/module-startup.md) for the evaluation and build contracts.

### Compile directly to JavaScript

```sh
# Single file -> JS expression evaluating to the last form
light-cljs debug compile examples/closure.cljs | node --print 'eval(require("fs").readFileSync(0, "utf8"))'

# Namespace entry -> ES module for a bundler (--esm) or code-split chunks (--out-dir)
light-cljs release --export start=app.main/start \
  --source-paths examples/features --out-dir /tmp/light-features
node -e 'import("/tmp/light-features/app.main.js").then(m => m.start())'
```

See [docs/cli.md](docs/cli.md) for the complete CLI reference (source maps,
`--define`, `--elide-asserts`, `--config`, caching, `--stats`, `--jobs`, nREPL,
and `--print-config`).

## Performance vs. shadow-cljs and clojurific

December 26, 2026 measurements using the default **big-boy-pants-js (BBP)**
release build of `light-cljs` (default `--jobs 1`), **shadow-cljs 3.5.3**, and
**clojurific 0.12.17** (Vite 8 / Rolldown) on seeded 50k- and 200k-line projects
(Apple M3 Ultra Virtual, 24 CPUs, 32 GiB RAM, rotated rounds in fresh processes).
Full tables, ranges, parallel `--jobs` timings, output sizes, and reproduction
steps live in
[benchmarks/three-way-comparison.md](benchmarks/three-way-comparison.md), with
additional Chromium TodoMVC and 800k-line comparisons in
[benchmarks/runtime-vs-shadow.md](benchmarks/runtime-vs-shadow.md).

**Build time and peak memory (command-line `:advanced` release builds):**

| Build | Lines | light-cljs (BBP) | shadow-cljs | clojurific (Vite 8) | light vs. shadow |
| --- | --- | ---: | ---: | ---: | ---: |
| Clean | 50k | **0.47 s** (0.27 GB) | 16.08 s (2.52 GB) | 5.12 s (1.86 GB) | **33.9× faster, 9.5× less RAM** |
| Nothing changed | 50k | **0.07 s** (0.09 GB) | 13.25 s (5.98 s warm JVM) | 2.87 s (1.16 GB) | **190× faster** (86× warm) |
| One file edited | 50k | **0.27 s** (0.15 GB) | 13.48 s (1.75 GB) | 3.06 s (1.16 GB) | **49× faster** |
| Clean | 200k | **1.76 s** (0.70 GB) | 39.72 s (4.07 GB) | 9.67 s (3.24 GB) | **22.6× faster, 5.8× less RAM** |
| Nothing changed | 200k | **0.23 s** (0.28 GB) | 32.90 s (23.54 s warm JVM) | 6.24 s (3.25 GB) | **140× faster** (100× warm) |
| One file edited | 200k | **0.99 s** (0.48 GB) | 32.53 s (3.64 GB) | 6.40 s (3.30 GB) | **33× faster** |

*(With parallel `--jobs 16`, a clean 200k release finishes in **0.50 s**—**79×
faster** than shadow-cljs—with **0.06 s** unchanged cached rebuilds and
**0.40 s** one-file edits; 50k clean drops to **0.16 s** at `--jobs 8`.)*

**Compiled output speed and size (Node 26; ratios below `1.00` favor light-cljs):**

| Program | Measure | light-cljs vs. shadow-cljs |
| --- | --- | --- |
| Generated 50k / 200k lines, Node | steady state (ms / iter) | **0.86× / 0.84×** (14–16% faster) |
| Generated 50k / 200k lines, Node | gzipped bundle (`gzip -9`) | **-7.4% / -15.4%** (260 KB / 848 KB) |
| Generated 50k / 200k lines, Node | runtime peak RSS | **-33% / -10%** (129 MB / 240 MB) |
| Generated 50k / 200k lines, Node | first output (1 iter) | 1.08× / 1.01× (overtakes by 10 iters) |
| Generated re-frame-shaped 200k lines, Node (Nov 2026) | steady state | 1.10× |
| re-frame TodoMVC, Chromium (Nov 2026) | add 1,000 todos | **0.81×** (753 ms vs. 935 ms) |
| re-frame TodoMVC, Chromium (Nov 2026) | toggle all, edit, clear completed | 1.01–1.02× (parity) |
| re-frame TodoMVC, Chromium (Nov 2026) | page load to interactive | 1.23× |

We [optimize release size for projects with 50,000 or more lines](docs/rationale.md#which-projects-do-we-optimize-for-size).
After gzip, the generated 50k- and 200k-line programs measured **7.4%** and
**15.4% smaller** than shadow-cljs (and **30.1%–34.5% smaller** than
clojurific). On smaller re-frame apps with React included (Nov 2026), simple
was 22% larger, TodoMVC was 13% larger, and flow was 3% smaller.

**Where light-cljs still loses:** cold 1-iteration startup on Node (1–8% slower
than shadow-cljs before steady state overtakes it), steady state on the
re-frame-shaped benchmark, TodoMVC page load to interactive, dev-build
toggle-all in TodoMVC, and bundle size on some small apps.

## Architecture

```mermaid
flowchart LR
    Src[".lcljs / .cljs / .cljc"] --> Tok["Tokenizer"]

    subgraph Frontend["Frontend"]
        Tok --> Parse["Parser"]
        Parse --> Read["Reader"]
        Read --> Analyze["Analyzer"]
    end

    subgraph Macros["Macro Expansion"]
        Native["Native Core Macros (Blood)"]
        MacroHost["User Macros (BBP / JSC / Browser JS)"]
    end

    Analyze <--> Native
    Analyze <--> MacroHost

    subgraph Backend["Backend"]
        Prep["Optimizer & Prep"] --> Emit["JS Emitter"]
        RT["Sliced js_runtime.js"] --> Emit
    end

    Analyze --> Prep

    Emit --> JS["JavaScript Output"]
    Emit --> Run["BBP (-e / -m / FILE / repl)"]
```

| Stage | What it does | Entry points |
| --- | --- | --- |
| **Tokenizer & Parser** | Zero-copy byte-span tokenization into a flat syntax arena ([lexer](docs/lexer.md), [parser](docs/parser.md)). | `src/tokenizer.blood`, `src/parser.blood` |
| **Reader** | Reader conditionals, syntax quote, `#()`, namespaced maps, tagged literals; custom data readers run in a separate JavaScript session. | `src/compiler_reader.blood`, `src/compiler_data.blood` |
| **Analyzer** | Resolves bindings into a `Program` arena, expands binding/destructuring macros natively, and tracks core op types, purity, and runtime units. | `src/analyzer.blood`, `runtime/tables/core_operations.tsv` |
| **Macros** | Hot core macros (`cond`, `when`, `and`, `->`, `case`, `for`, `doseq`, …) expand natively in Blood; `defmacro`s compile through the same pipeline and run in BBP, macOS JSC (`--engine jsc`), or the browser host in WASM. | `src/native_core_macros.blood`, `src/macro_host.blood`, `src/host_evaluator.blood` |
| **Optimizer & Emitter** | Dead-code elimination, type inference, specialization/inlining, code splitting, and JS emission with only the reachable slice of `js_runtime.js`. | `src/application.blood`, `src/emitter.blood`, `runtime/js_runtime.js` |
| **Evaluation** | Incremental compilation and execution in a persistent JavaScript session for `-e`, `-m`, scripts, and `repl`. | `src/eval_session.blood`, `src/bbp/` |

## Known boundaries

- **Numbers** are JavaScript Numbers everywhere, including during macro expansion. `N`/`M` literals and integral ratios (`4/2`) become Numbers (large integers round); non-integral ratios (`1/3`) are rejected.
- **Bundled libraries:** only `cljs.core` (supported subset), `clojure.string`, `clojure.set`, `clojure.data`, `clojure.walk`, `clojure.zip`, `clojure.template`, `clojure.edn`, `cljs.reader`, `cljs.test` (also required as `clojure.test`), `cljs.pprint` (also required as `clojure.pprint`), `clojure.core.protocols`, `clojure.datafy`, `cljs.math` (also required as `clojure.math`), `light.build`, and `light.lazy` are bundled. There is no Google Closure Library (`goog.*`), `core.async`, or `test.check`. A custom `cljs.test/assert-expr` method runs while `is` expands, so it must be a top-level `defmethod` analyzed before the `is` calls that use it, in a required namespace or earlier in the same one (see [docs/compiler.md](docs/compiler.md#compiler-owned-standard-libraries-and-stream-reading)). Other namespaces are supplied as source via `--source-paths` / `:source-paths` or opt-in `deps.edn` source dependencies (`:local/root`, pinned `:git/url` + `:git/sha`, and exact `:mvn/version` releases from Maven Central and Clojars; `.clj` files and JVM bytecode are never loaded).
- **JavaScript packages** are resolved by Node, your host, or an external bundler. Dev builds generate `packages.mjs` for the registry. Browser builds can run esbuild with `:bundler :esbuild`. Single-module `--esm` and chunked release builds emit static imports. See [package loading](docs/cli.md#javascript-packages-and---esm).
- **Macros** must be in `.lcljs`/`.cljs`/`.cljc` files (`.clj` files are never read, in any role) and run in JavaScript. For a namespace, the runtime half is `.lcljs` (else `.cljs`); when a `.cljc` file also resolves, it loads first as the compile-time half of the same namespace, while a `.cljc` alone is the whole namespace. In `.lcljs`/`.cljc` files `#?(:lcljs ...)` branches are selected alongside `:cljs` and `:default` (first matching branch in source order) for light-cljs-specific code or macros. See [docs/porting.md](docs/porting.md).
- **Release optimizer (`--optimize advanced`)** is still being built ([docs/advanced-optimization.md](docs/advanced-optimization.md)). Typical sizes today: `(js/console.log (+ 1 2))` is ~150 B, a small record/protocol program ~6 KB, printing pulls in the printer (~21 KB), and generic sequence operations ~30–50 KB.
- **Collection performance:** vectors, hash maps, hash sets, and transients use persistent 32-way / HAMT tries matching upstream asymptotic complexity (except `rseq` on vectors copies); some lazy-seq and seq-probing paths are still slower than upstream (~1.8× on `map`/`filter`/`partition` pipelines in Node). See [benchmarks/compiler.md](benchmarks/compiler.md).
- **JavaScript environment** scripts (`-e`, `-m`, `FILE`, `-`), `repl`, and macro isolates provide ECMAScript intrinsics only (plus a `console` that writes to stdout and stderr in scripts and `repl`)—no DOM, Node APIs, filesystem, network, or timers unless supplied by the host (`NamePolicy` restricts resolution, not sandboxing). In scripts and `repl`, promise microtasks drain after each top-level form rather than at end of file; compiled output uses the host event loop (`^:async`/`await` supported).

Deliberate behavioral differences from upstream ClojureScript are documented in [docs/compiler.md](docs/compiler.md).

## Browser playground

[playground/](playground/) compiles light-cljs to `wasm32-unknown-unknown` and
runs both macros and compiled output in the browser's JS engine inside a worker
([live demo](https://isaksky.github.io/light-cljs/playground/),
[playground/README.md](playground/README.md)). Build and serve the site locally
with `bb site/build.bb build` and `bb site/build.bb serve`.
After a change to the [documentation pages](site/pages), run
`bb site/build.bb build --reuse-playground` to rebuild the site and check
internal links. Run `bb site/check.bb target/light-cljs` to test
the examples with the built binary and Node.js.

## Examples

| Path | Shows |
| --- | --- |
| [examples/closure.cljs](examples/closure.cljs) | Single-file compilation |
| [examples/namespaces](examples/namespaces) | Multi-namespace entry compilation (`--entry demo.main`) |
| [examples/macros](examples/macros) | `.cljs` macro namespace required alongside runtime code |
| [examples/portable](examples/portable) | Two-file namespace, `:lcljs` branch, and `.lcljs` override (running the output of `light-cljs compile portable` or `release portable` prints `[light-cljs] meeting: 09:05`) |
| [examples/collections](examples/collections) | Multi-namespace collection processing |
| [examples/features](examples/features) | `light-cljs.edn` project with code splitting (`light.lazy/loadable`) |
| [examples/react](examples/react/README.md) | npm packages, browser hot reload, Node tests, and an esbuild release |
| [examples/dev](examples/dev) | Dev workflow: `defonce`, macros, records, and reload hooks |
| [examples/dev-two-file](examples/dev-two-file) | Dev workflow with a two-file `.cljc` + `.lcljs` namespace |
| [examples/native](examples/native) | Standalone scripts for `light-cljs FILE` |

## Testing

The test suite requires Node.js. Optional upstream checkouts under `research/`
(such as `research/clojurescript`; see
[tests/reference/README.md](tests/reference/README.md)) are resolved at run time
— including automatically from the main checkout in linked git worktrees — and
their tests skip with a printed notice when absent.

```sh
blood pkg fetch
blood check
blood test --all-reaching
blood lint
blood build -o target/light-cljs
node tests/support/js_runtime.test.js
bb scripts/conformance.bb --suite namespaces,boundaries,sci
```

See [docs/verification.md](docs/verification.md) for Blood exhaustive model
checks and sampled property tests, and [docs/testing.md](docs/testing.md) for
reference ClojureScript comparisons and benchmarks.

## Documentation

- **Using light-cljs**
  - [docs/cli.md](docs/cli.md) — full CLI reference, `deps.edn` / `light-cljs deps`, flags, caching, `--stats`, and `--jobs`
  - [docs/build-configuration.md](docs/build-configuration.md) — `light-cljs.edn` schema, `:deps` activation, and `compile`/`watch`/`release`/`cljs-repl`
  - [docs/dev-workflow.md](docs/dev-workflow.md) — reloadable builds, watch server, overlays, and nREPL
  - [docs/porting.md](docs/porting.md) — porting, publishing, consuming, and patching ClojureScript libraries with `.lcljs`, `:lcljs`, two-file namespaces, and `deps.edn`
  - [docs/code-splitting.md](docs/code-splitting.md) — `light.lazy/loadable` and chunked ES module builds
  - [docs/evaluation.md](docs/evaluation.md) — `EvalSession` embedding API, scripts (`-e`/`-m`/`FILE`), and `repl`
- **Compiler internals**
  - [docs/compiler.md](docs/compiler.md) — pipeline, supported forms, runtime semantics, macros, interop, and differences
  - [docs/advanced-optimization.md](docs/advanced-optimization.md) — `--optimize advanced` passes and design
  - [docs/compiler-cache.md](docs/compiler-cache.md) — persistent cache keys, contract, and invalidation
  - [docs/compiler-concurrency.md](docs/compiler-concurrency.md) — `--jobs` scheduler and isolate memory budgets
  - [docs/evaluator.md](docs/evaluator.md) — Engine selection, compile-time phase contract, and form bridge
  - [docs/browser-macros.md](docs/browser-macros.md) — browser macro host for the WebAssembly build
  - [docs/lexer.md](docs/lexer.md) & [docs/parser.md](docs/parser.md) — syntax layers
- **Contributing & performance**
  - [docs/testing.md](docs/testing.md) — test suites, ratchets, CI, and benchmarks
  - [docs/dos-and-donts.md](docs/dos-and-donts.md) — compiler performance guidelines

## Acknowledgements

light-cljs stands on the work of the Clojure community:

- [Rich Hickey](https://github.com/richhickey) for Clojure and ClojureScript,
  whose language design, core library, and test suite this compiler follows and
  is checked against.
- [David Nolen](https://github.com/swannodette) for leading ClojureScript; its
  analyzer and compiler shaped how this project resolves and emits code.
- [Thomas Heller](https://github.com/thheller) for shadow-cljs, which served as
  the reference for the npm dependency and build model.
- [Michiel Borkent](https://github.com/borkdude) for SCI and babashka; SCI's
  test suite provides the evaluator conformance fixtures, and babashka runs the
  scripts in this repository.

## License

light-cljs is released under the [Eclipse Public License 2.0](LICENSE). Files adapted from
ClojureScript and SCI stay under the Eclipse Public License 1.0, keep their
upstream copyright notices, and are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); the EPL text is in
[epl-v10.html](epl-v10.html). Compiled programs that use `clojure.string` or
`clojure.set` embed JavaScript compiled from those EPL-1.0 files. The notices also
cover the BBP runtime and Unicode tables, plus the optional V8 comparison build.
