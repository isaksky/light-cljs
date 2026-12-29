# Command-line reference

```sh
# Builds (light-cljs.edn)
light-cljs init
light-cljs compile ID [ID ...] [FLAGS] [--print-config]
light-cljs watch ID [ID ...] [FLAGS] [--print-config]
light-cljs release ID [ID ...] [FLAGS] [--print-config]
light-cljs cljs-repl ID [--print-length N] [--print-level N]
light-cljs test [NAMESPACE ...] [--ns-regexp REGEX] [--source-paths DIR ...] [FLAGS]
light-cljs deps [ID] [--mode dev|release] [--source-paths DIR ...] [DEPS_FLAGS]

# Builds defined by flags (reads no light-cljs.edn)
light-cljs compile --entry NAMESPACE --source-paths DIR [...] [--out-dir DIR] [FLAGS]
light-cljs release --entry NAMESPACE --source-paths DIR [...] [--out-dir DIR] [FLAGS]
light-cljs watch --entry NAMESPACE --source-paths DIR [...] --out-dir DIR [WATCH_FLAGS]
light-cljs cljs-repl [ID] --connect HOST:PORT [--print-length N] [--print-level N]

# Running code (bundled JavaScript engine)
light-cljs [OPTIONS] -e EXPR [-e EXPR ...] [ARG ...]
light-cljs [OPTIONS] -m NAMESPACE[/FUNCTION] [ARG ...]
light-cljs [OPTIONS] FILE [ARG ...]
light-cljs [OPTIONS] - [ARG ...]
light-cljs repl [OPTIONS]

# Internal pipeline tools (tests, compiler debugging)
light-cljs debug lex|parse [FILE|-|-e EXPR]
light-cljs debug analyze|compile [FILE|-|-e EXPR] [FLAGS]
```

Run `light-cljs --help` (or `cargo run -- --help`) for the built-in option summary.

If you have not installed the binary (`cargo install --path .`), replace `light-cljs` in the commands below with `cargo run --quiet --` or `target/release/light-cljs`.

## Project builds (`light-cljs.edn`)

Run `light-cljs init` in the current directory to create `light-cljs.edn` and
`src/hello/core.cljs`. If the configuration already exists there, the command
leaves the project unchanged. It also preserves an existing source file.
Run `light-cljs watch app` to start the generated build.

`light-cljs.edn` defines a project's builds, modeled on `shadow-cljs.edn`: top-level `:source-paths`, optional `:deps` (`true`, `false`, or `{:aliases [...]}`), cache settings, dev server/nREPL config, and `:builds` (each with `:target :esm`, `:output-dir`, one module with `:entries`, `:init-fn` or `:exports`, and `:dev` / `:release` overrides, or a `:node-test` / `:browser-test` test target). See [docs/build-configuration.md](build-configuration.md) for the full schema.

The subcommands `compile`, `release`, `watch`, and `cljs-repl` walk up from the current directory to locate `light-cljs.edn`. Every relative path in the file and in CLI flags resolves against the file's directory, so running from a subdirectory produces the same output in the same location.

```sh
cd examples/features
light-cljs release features   # chunked release build in out/release (:advanced)
light-cljs compile features   # dev build in out/dev, once
light-cljs watch features     # dev build in out/dev, watched and served
```

Build IDs can be written with or without a leading colon (`features` or `:features`). Flag-defined builds (`compile|watch|release --entry`), `cljs-repl --connect`, and `debug` never read `light-cljs.edn`. To run a script literally named `compile`, `watch`, `release`, `cljs-repl`, `test`, `deps`, `repl`, or `debug`, pass `./compile`. `light-cljs test` and running code (`-e`, `-m`, `FILE`, `-`, `repl`) also find `light-cljs.edn` this way when given no `--source-paths`.

### `compile` and `release`

- **`compile ID [ID ...]`** writes each build's reloadable dev build (equivalent to `compile --entry NS --source-paths ... --out-dir DIR`), in the order named, stopping at the first failure.
- **`release ID [ID ...]`** writes each build's chunked release build at its configured `:optimizations` (`:advanced` by default, with assertions elided unless `:compiler-options {:elide-asserts false}` and `deftest` forms omitted unless `:compiler-options {:load-tests true}`), equivalent to `release --entry NS --source-paths ... --out-dir DIR`.

### Test builds (`:node-test`, `:browser-test`)

A build with `:target :node-test` or `:target :browser-test` runs `cljs.test` suites in Node or a page, where timers, the DOM, Node APIs and npm packages exist ([build-configuration.md, "Test builds"](build-configuration.md#test-builds)). It takes no `:modules`: light-cljs discovers the namespaces under `:source-paths` whose name `:ns-regexp` matches (`"-test$"` by default) and generates the entry, a runner under `<:cache-root>/test-runner/ID/`.

```sh
cd examples/testing
light-cljs compile node-test    # dev build, then node out/node-test/index.js (:autorun true)
light-cljs release node-test    # release build (tests kept), then node out/node-test/light-cljs.test-runner.js
light-cljs watch node-test      # the tests run again in Node after each recompile
light-cljs watch browser-test   # the served page runs the tests again after each hot reload
```

- **`:node-test`:** the runner sets `process.exitCode = 1` when a test fails or throws, so `node FILE` exits nonzero. With `:autorun true`, `compile` and `release` run Node once the build is written and exit nonzero with `tests failed` when it does; `watch` runs it after the startup build and after each step that compiles, printing `[:ID] tests passed` or `[:ID] tests failed`.
- **`:browser-test`:** the runner runs the tests when the page loads and again from a `^:dev/after-load` function after every reload; the report goes to the console, which the built-in dev page shows, and the page title shows `PASS` or `FAIL` with the counts.
- In `watch`, adding or removing a matching namespace rewrites the runner, and the next poll recompiles it.

### `watch`

`watch ID [ID ...]` builds, watches, and serves one or more builds in a single process (like shadow-cljs's `watch app worker`):

- Runs each startup build in order, then starts one dev HTTP server and one shared `:source-paths` poller; subsequent edits recompile affected builds concurrently on per-build threads.
- **Dev server:** binds `:http`'s `:host` and `:port` (`127.0.0.1:9630` by default; `0` for any free port). If the port is in use, it tries the next free port upward unless `:http {:strict true}`. The first build is served at `/` and every build at `/ID/`. The bound port is written to `<:cache-root>/http.port` (`.light-cljs/http.port` by default) and removed on exit.
- **nREPL:** served on the HTTP port unless `:nrepl false`. Setting `:nrepl {:port N}` starts a dedicated nREPL listener and writes `.nrepl-port` in the project directory.
- **Polling & reload strategy:** `:fs-watch {:loop-wait N}` maps to `--poll-ms N`, and `:devtools {:reload-strategy :full}` maps to `--reload-dependents`.
- **Logging & overlay:** stderr lines and browser overlay messages are prefixed with the build ID (e.g. `[:features] recompiled app.shared in 41.2 ms`). Compile errors in one build do not stop other watched builds.
- **Live config & manifest reload:** saving `light-cljs.edn` reloads it automatically. Invalid EDN is reported to stderr and the browser overlay without stopping the running watch. Changes to a build's settings (such as `:config`) restart that build from cache and reconnect its pages; top-level changes (such as `:source-paths` or `:deps`) restart all builds. Comments or edits to unwatched builds are ignored. Changes to `:http`, `:nrepl`, or `:fs-watch` print a notice that a watch restart is required. When `:deps` (or `--deps*`) is active, `watch` also polls the root `deps.edn`, transitive `:local/root` manifests, absent default roots, and declared symlink targets, refreshing resolved source roots automatically and recovering once a transient manifest error is fixed.

### `cljs-repl`

`cljs-repl ID` connects a stdin REPL to a running `watch` for build `ID`:

```sh
light-cljs watch app worker    # terminal 1
light-cljs cljs-repl worker    # terminal 2, from the same project
# app.worker=> (jobs/run 2)
# 42
```

To connect directly by address—for a flag-defined `watch --entry ... --serve PORT` or a non-loopback watch—pass `--connect HOST:PORT` (bracket IPv6 addresses, e.g. `[::1]:9630`; reads no `light-cljs.edn`):

```sh
light-cljs cljs-repl --connect 127.0.0.1:9630
light-cljs cljs-repl worker --connect 127.0.0.1:9630   # required when the watch runs several builds
```

- Without `--connect`, discovers the watch via `<:cache-root>/http.port` on `127.0.0.1` and binds the session to `ID` in its entry namespace (as if starting with `(light.dev/repl :ID)`).
- With `--connect HOST:PORT` and no `ID`, binds to the watch's only build; if the server runs several builds, an `ID` is required and the error lists the active builds.
- Accepts `--print-length N` and `--print-level N`.
- Never auto-starts a watch; if none is running or `ID` is not watched, it exits with an error listing the active builds.

### Switching builds inside a watch REPL

An nREPL session connected to a `watch` starts bound to the first watched build in its entry namespace, and any connected REPL (`cljs-repl` or nREPL) can switch builds:

- `(light.dev/repl :worker)` switches the session to another watched build (returns `[:selected :worker]`).
- `(light.dev/runtimes)` lists connected runtimes across all builds, each tagged with `:build`.
- `(light.dev/select! ID)` selects a specific runtime within the currently bound build.

### Overriding config with flags and `--print-config`

Flags placed *after* the build IDs override `light-cljs.edn` for every named build:

- `compile` accepts dev-build flags; `watch` accepts watch flags (`--serve PORT` binds that exact port or fails; `--no-nrepl` acts like `:nrepl false`); `release` accepts release-build flags (plus `--warnings`, `--checked-arrays-warn`, `--checked-arrays-error`). All three also accept `--no-elide-asserts` and `--warnings`.
- `--source-paths DIR` replaces `:source-paths`; `--deps`, `--deps-file PATH`, `--deps-alias ALIAS` (repeatable), and `--no-deps` override `:deps` activation (see [Source dependencies](#source-dependencies-depsedn-and-light-cljs-deps)); `--config KEY=EDN` overrides one `:config` key; `--cache-dir DIR` enables and sets the cache store; `--no-cache` disables caching; `--cache-blocker NS` appends to blockers; `--cache-retention N` overrides top-level `:cache-retention`.
- `--config-merge DATA` (repeatable) deep-merges an EDN map (inline text starting with `{`, or a file path) over each build after its `:dev` / `:release` overrides.
- `--entry`, `--init-fn`, `--export` and `--out-dir` require a single build ID; `--esm` and source-map flags are rejected on `light-cljs.edn` builds; watch-only flags are accepted only by `watch`.
- **`--print-config`** prints the fully merged configuration EDN for each build—with `;` comments showing each value's origin—without compiling or writing files:

```sh
light-cljs release features --optimize none --print-config
# ;; build :features, release mode, from /work/light-cljs/examples/features/light-cljs.edn
# {:source-paths ["."]                                 ; light-cljs.edn:7:16
#  :cache-root ".light-cljs"                           ; default
#  ...
#    :compiler-options {:optimizations :none           ; --optimize none, over the release default :advanced
#    :build-options {:cache-level :all}}}}             ; default
```

---

## Flag-defined builds (`compile`, `release`, `watch`)

When `compile`, `release`, or `watch` is given `--entry`, `--init-fn` or `--export` with **no build ID**, it reads no `light-cljs.edn` (even if one exists in the current or a parent directory) and takes every setting from flags and defaults. Relative paths resolve against the current working directory.

```sh
light-cljs compile --entry app.main --source-paths src                 # whole program to stdout, dev defaults
light-cljs compile --entry app.main --source-paths src --out-dir out   # reloadable dev build
light-cljs release --entry app.main --source-paths src --out-dir out   # chunked release build
light-cljs release --entry app.main --source-paths src                 # single-file release program to stdout
light-cljs watch   --entry app.main --source-paths src --out-dir out --serve 8080
```

- **Defaults:**
  - `compile --entry ...` keeps dev defaults (`--optimize prepare` for stdout builds, asserts kept, `deftest` loaded). Adding `--out-dir DIR` writes a reloadable dev build into `DIR` (at `none` semantics with source maps and warning mode, refusing `--esm`, `--optimize`, `--size-report`, `--pseudo-names`, `--runtime-key`, `--define`, and `--source-map*`).
  - `release --entry ...` uses release defaults (`--optimize advanced`, `--elide-asserts`, `--no-load-tests`). Every default can be undone with `--optimize none|prepare`, `--no-elide-asserts`, or `--load-tests`. With `--out-dir DIR` it writes chunked ES modules + `chunks.json` (refusing source-map flags); without `--out-dir` it writes a single-file program (or ES module with `--esm`) to stdout.
  - `watch --entry ...` requires `--out-dir DIR` and at least one source root (`--source-paths DIR` and/or `--deps` / `--deps-file` / `--deps-alias`), accepts all watch flags plus `--no-elide-asserts` and `--warnings`, and starts the HTTP server only when `--serve PORT` is passed. Flag-defined `compile --entry` and `release --entry` likewise accept `--deps`, `--deps-file`, and `--deps-alias` alongside or instead of `--source-paths`.
- **Refused flags:** `--config-merge` and `--print-config` are rejected on flag-defined builds. Supply a build ID or at least one namespace, initializer or export.

---

## Script evaluation and REPL

```sh
light-cljs -e '(/ 1 2)'
# 0.5
light-cljs --source-paths examples/native examples/native/demo.cljs
# Hello from compiled JavaScript
# {:squares [1 4 9 16 25], :sum 15}
printf '(+ 20\n 22)\n(* *1 2)\n' | light-cljs repl
# 42
# 84
```

- **Scripts (`-e`, `FILE`, `-`)** accept `-e EXPR` (repeatable before any other input, evaluated in order as one program), a `.lcljs`/`.cljs`/`.cljc` file, or `-` (stdin). Standard output streams immediately; the printed final value is emitted only on success. A file literally named like a subcommand is run as `./compile` or `./repl`.
- **`-m NAMESPACE[/FUNCTION]`** takes the place of the input: it requires the namespace from the source paths and calls its `-main`, or the function named after the slash, with the arguments that follow, printing no result: `light-cljs --source-paths src -m app.main 42 3` (or `light-cljs -m app.main 42 3` when `light-cljs.edn` provides `:source-paths`).
- **Console:** `js/console.log` and `console.info` write a line to stdout, `console.error` and `console.warn` to stderr, in scripts and `repl`.
- **Script arguments:** all `light-cljs` options must come before the input (`-e`, `-m`, `FILE`, `-`). Once the input has been seen, every remaining argument becomes a string of `*command-line-args*` (dropping only the first `--`): `light-cljs run.cljs --verbose` passes `["--verbose"]`, `light-cljs -e '(vec *command-line-args*)' --print-length 3` passes `["--print-length" "3"]` without setting `--print-length`, and `light-cljs -e '(vec *command-line-args*)' a -- --b` passes `["a" "--b"]`.
- **`repl`** preserves definitions, namespaces, and `*1`/`*2`/`*3`/`*e`, supports multiline input, recovers from reader and language errors, and prints prompts to stderr.
- **Namespaces:** when `light-cljs.edn` is found walking up from the current directory and `--source-paths` is not given, its `:source-paths` (and `:deps`, if enabled) are used (resolved against the file's directory); an invalid `light-cljs.edn` fails with an error naming the file. Passing `--source-paths DIR` replaces `:source-paths` and skips reading `light-cljs.edn`. Passing `--deps`, `--deps-file PATH`, `--deps-alias ALIAS`, or `--no-deps` before the input controls `deps.edn` resolution (resolved against `light-cljs.edn`'s directory when configured, or the current directory otherwise). Lookup follows the standard source resolution rules (runtime half `.lcljs` preferred over `.cljs`, paired with `.cljc` loaded first as the compile-time half when present, or `.cljc` alone as the whole namespace; `.clj` files are rejected; `.lcljs` and `.cljc` files select the first matching `:lcljs`, `:cljs`, or `:default` reader-conditional branch in source order). The script's own directory is not added implicitly.
- **Resource & print limits:** `--memory-limit`, `--stack-limit`, `--source-limit`, `--output-limit`, `--print-length`, `--print-level`. In V8 builds, the heap requires at least 16 MiB (`16777216` bytes) at startup. Neither a script nor a `repl` form has a deadline, and nothing counts its macro expansions: it runs to its end, to its heap limit, or until you interrupt it. Scripts (`-e`, `-m`, `FILE`, `-`) have no output limit by default and a 4 GiB heap limit. `repl` keeps a 64 MiB heap and a 1 MiB output limit per form. The removed flags `--timeout-ms`, `--poll-budget`, `--macro-expansions` and `--macro-nodes` are errors that say the limit was removed.
- **`--warnings`** prints undeclared Vars and arity conflicts to stderr instead of rejecting the form, allowing `(require 'app.view :reload)` when a file references a Var defined later.
- **`--elide-asserts`** strips `assert` and `fn` `:pre`/`:post` checks in scripts and `repl` too.
- **`--engine`** checks the engine compiled into the executable. The default accepts `bbp` or `big-boy-pants-js`. A `--no-default-features --features v8-macros` build accepts `v8`. Use `light-cljs --stats -e '(+ 1 2)'` to report the active engine, elapsed time and peak memory on stderr.

See [docs/evaluation.md](evaluation.md#script-and-repl-commands) for details.

---

## Running `cljs.test` suites (`light-cljs test`)

`light-cljs test` discovers the test namespaces of the source roots, compiles a runner for them, and runs it with the bundled JavaScript engine. No runner namespace, Node, or JVM is needed:

```sh
light-cljs test --source-paths src --source-paths test  # every namespace ending in -test
light-cljs test                                         # :source-paths of light-cljs.edn
light-cljs test app.math-test app.util-test             # just these namespaces
light-cljs test --ns-regexp '^app\.(math|util)-test$'   # by pattern
```

- **Selection:** a `NAMESPACE` argument runs that namespace and must name a `.lcljs`/`.cljs`/`.cljc` file under a root. `--ns-regexp REGEX`, named after shadow-cljs's `:ns-regexp`, also runs every namespace whose name REGEX finds a match in. REGEX is a JavaScript regular expression, the dialect of `#"..."`. With neither, the pattern is `-test$`. A namespace's name comes from its path, as `require` resolves it: `app/math_test.cljs` is `app.math-test`. Hidden entries, entries whose name has a hyphen (which no `require` resolves), and directories reached through a symbolic link are skipped. If nothing matches, the command reports the pattern and the roots, and exits nonzero.
- **Source roots:** `--source-paths DIR` (repeatable, relative to the current directory) and/or `--deps`, `--deps-file PATH`, `--deps-alias ALIAS`, `--no-deps`. Without `--source-paths`, the command finds `light-cljs.edn` the way `compile` does and uses its top-level `:source-paths`, `:deps`, `:cache-root`, `:cache-retention` and `:cache-blockers`. It never reads a build.
- **Runner:** the command writes two namespaces under `.light-cljs/test-runner` in the current directory, or `<:cache-root>/test-runner` when the roots come from `light-cljs.edn`. It does so even with `--cache-dir` or `--no-cache`, and two runs in one project at once share these files. `light-cljs.test-console` turns on console printing before any test namespace loads. `light-cljs.test-runner` requires the selected namespaces, records the result through a `(defmethod cljs.test/report [:cljs.test/default :end-run-tests] ...)`, and calls `(cljs.test/run-tests ...)` on them. The entry is compiled like `compile --entry` at the default `prepare` level, with the persistent compiler cache (`.light-cljs/cache`, or `<:cache-root>/cache` from the file). On a warm rerun, unchanged namespaces are installed from the cache.
- **Run and exit status:** `cljs.test`'s report goes to stdout as the tests run. `console.error` and `console.warn` go to stderr. The command exits 0 only when `(cljs.test/successful? summary)` holds. Any of the following makes it exit nonzero: a failed assertion, an error in a test, an exception while a namespace loads, a promise rejection with no handler, or a compile error.
- **What runs:** synchronous tests, and promise-based tests (`^:async deftest` with `await`, or `async` with a `done` that a promise chain calls). The isolate's promise jobs are drained after the program runs. The isolate is ECMAScript only, with a `console` but no timers (`js/setTimeout`), DOM, or Node APIs. A test that calls one fails with that name's `ReferenceError`. If the run ends while a test still waits on something other than a promise, the command reports that the run did not finish. A promise rejection with no handler is reported in place of `tests failed`, with the same nonzero status. Tests that need timers, the DOM, Node, or npm packages belong in a Node or browser test build.
- **Flags:** `--cache-dir DIR` or `--no-cache`, `--cache-blocker NS`, `--cache-retention N`, `--macro-memory-limit N`, `--config KEY=EDN`, `--elide-asserts`, `--jobs N` and `--stats` work as they do for `compile --entry`. `--memory-limit N` (67108864 bytes by default) bounds the run's heap. The run has no deadline: a suite runs until it ends. Output flags such as `--optimize` are refused.

---

## Source dependencies (`deps.edn` and `light-cljs deps`)

The CLI resolves `deps.edn` source libraries into ordinary compiler source roots—with no JVM, external Clojure resolver, Maven executable, dependency build hooks, or npm installation. Existing projects never opt into dependency resolution implicitly just because a `deps.edn` sits nearby.

### Activation flags

Available on `compile`, `release`, `watch`, `test`, `deps`, and script/REPL commands (`-e`, `-m`, `FILE`, `-`, `repl`):

| Flag | Behavior |
| --- | --- |
| `--deps` | Resolve `deps.edn` (next to `light-cljs.edn` when configured, or in the current directory otherwise) and merge its roots after project `:source-paths` / `--source-paths`. |
| `--deps-file PATH` | Resolve `PATH` instead of `deps.edn` (mutually exclusive with `--deps` and `--no-deps`). |
| `--deps-alias ALIAS` | Repeatable, applied in order (accepts `dev` or `:dev`). Implies `--deps`, replaces configured `:deps {:aliases [...]}`, and applies `:extra-paths`, `:extra-deps`, and `:override-deps` from that root alias. |
| `--no-deps` | Disable `:deps` from `light-cljs.edn` (mutually exclusive with `--deps`, `--deps-file`, and `--deps-alias`). |

In `light-cljs.edn`, opt in permanently with `:deps true` or `:deps {:aliases [:dev]}` at the top level or per build (including `:dev`/`:release`, `LIGHT_CLJS`, and `--config-merge`).

### Supported `deps.edn` manifest subset

- **`:paths`** — vector of relative source directories; defaults to `["src"]` when omitted.
- **`:deps`** — map of qualified library symbols (`group/artifact`) to one coordinate map:
  - **Local:** `{:local/root "../my-lib"}` (resolved relative to the declaring `deps.edn` directory; source-only directories with `src/` need no `deps.edn`).
  - **Pinned Git:** `{:git/url "https://..." :git/sha "<7-40 or 64 hex chars>"}` with optional `:git/tag "v1.0.0"` (verified to resolve to the pinned commit) and optional `:deps/root "subdir"` (confined within the repository; no `..`). `git` is invoked only on Git cache misses or unverified tags, so non-Git users never need `git` installed.
  - **Exact Maven release:** `{:mvn/version "1.2.3"}` fetched over HTTPS from Maven Central (`https://repo1.maven.org/maven2`) and Clojars (`https://repo.clojars.org`). Dynamic versions (`RELEASE`, `LATEST`, `SNAPSHOT`, `*-SNAPSHOT`, version ranges) are rejected. Only `.lcljs`, `.cljs`, `.cljc` sources and supported UTF-8 text resources (for `light.build/resource`) are extracted from JARs; `.clj`, `.class`, `.java`, native libraries, `META-INF/**`, and `WEB-INF/**` are excluded. Remote HTTPS downloads invoke `curl` only on cache misses (after checking the isolated cache and `~/.m2/repository`).
  - **`:exclusions`** — optional vector of qualified library symbols (`:exclusions [vendor/unwanted]`) on any coordinate, scoped to that dependency path rather than global.
- **Root `:aliases`** — only explicitly selected root aliases are decoded, supporting `:extra-paths`, `:extra-deps`, and `:override-deps`. Inactive JVM aliases (including metadata like `^:replace` or tagged literals) and unrelated top-level keys (such as `:mvn/repos` or tool keys) are ignored. `:deps/prep-lib` is rejected because light-cljs runs no dependency build hooks.
- **Version selection & conflicts:** explicit root pins in `:deps` (and `:override-deps` in selected root aliases) win over transitive requests and omit transitive dependencies unique to displaced versions. Conflicting transitive coordinates fail with both dependency chains. In Maven POMs, `compile` and `runtime` scopes are followed (`test`, `provided`, and `<optional>true</optional>` are omitted), `org.clojure/clojure` and `org.clojure/clojurescript` are skipped automatically as platform infrastructure, and POM `<build>`/`<plugins>`/`<repositories>` are never executed or contacted.
- **JavaScript packages:** `deps.edn` never reads `package.json` or installs npm packages. If a source library requires a string package such as `["react" :as react]`, the consuming application supplies it via `:bundler :esbuild`, another bundler (`--esm`), Node, or `globalThis.lightCljsPackages`.

### Caches and offline use

External dependency caches live under `$LIGHT_CLJS_DEPS_CACHE` when set, or the platform user cache directory (`$XDG_CACHE_HOME/light-cljs/deps/` or `~/.cache/light-cljs/deps/` on Unix; `%LOCALAPPDATA%\light-cljs\deps\` on Windows):

- `git/v1/` — bare object cache, immutable checkouts, abbreviated-SHA pin mappings, and verified tags.
- `maven/v1/` — verified POMs and JARs (`repository/`) plus extracted compiler source/resource roots (`extracted/`).
- `resolution/v1/` — cached dependency graphs validated against root and local `deps.edn` digests.

For Maven artifacts, light-cljs checks its isolated cache first, then performs read-only reuse of structurally valid entries from `~/.m2/repository` without copying them into the isolated cache (override with `LIGHT_CLJS_M2_REPO=/path/to/repo`, or set `LIGHT_CLJS_M2_REPO=""` to disable `~/.m2` lookup and populate a self-contained cache), and only contacts HTTPS repositories on a cache miss. Warm builds are completely offline—no `git` or `curl` subprocesses and no network requests run once pins are cached. *(Technical note: coordinate validation, SHA-1/SHA-256 verification, POM XML parsing, and JAR extraction all run natively inside the compiler, while remote transport delegates to system `curl` and `git` on cache misses rather than an unaudited in-process TLS/Git stack in Blood.)*

### Inspecting dependencies (`light-cljs deps`)

`light-cljs deps` resolves the dependency graph and prints the deterministic dependency tree, selected coordinates, overrides, exclusions, skipped platform coordinates, repeated nodes, and effective source root origins without compiling:

```sh
light-cljs deps                                 # inspect deps.edn (or light-cljs.edn when present)
light-cljs deps app --mode release              # inspect build :app in release mode
light-cljs deps --deps-alias dev                # apply a root alias from deps.edn
light-cljs deps --deps-file alt/deps.edn        # inspect an explicit manifest file
```

- When `light-cljs.edn` is present and `:deps` is not enabled (nor activated with `--deps`, `--deps-file`, or `--deps-alias`), `deps.edn` is not read; the output prints project `:source-paths` and notes `Deps: inactive`.
- When no `light-cljs.edn` is found, `deps.edn` in the current directory (or `--deps-file PATH`) is inspected unless `--no-deps` is passed.
- With a build `ID`, `--mode dev|release` and `--config-merge DATA` inspect that build's merged `:deps` and `:source-paths`. `--source-paths DIR` replaces project roots (and skips `light-cljs.edn` when no `ID` is given).

Example output for an application using a compatibility library (`acme/widgets-compat`) over a Maven release (`vendor/widgets 1.2.3`) with an exclusion (`vendor/unwanted`) and a `:dev` alias override (`vendor/util 0.5.0`):

```sh
light-cljs deps app
# Config: /.../app/light-cljs.edn (build :app, dev mode)
# Manifest: /.../app/deps.edn
# Aliases: :dev
#
# Dependency tree:
# project
# └── acme/widgets-compat {:local/root "/.../widgets-compat"} [root]
#     └── vendor/widgets {:mvn/version "1.2.3"}
#         ├── org.clojure/clojure {:mvn/version "1.12.0"} [skipped platform (compile)]
#         ├── org.clojure/clojurescript {:mvn/version "1.12.134"} [skipped platform (compile)]
#         ├── vendor/unwanted {:mvn/version "1.0.0"} [excluded by acme/widgets-compat -> vendor/widgets]
#         └── vendor/util {:mvn/version "0.5.0"} [override; replaced {:mvn/version "0.4.0"}]
#
# Selected coordinates (3):
#   acme/widgets-compat {:local/root "/.../widgets-compat"} [root]
#   vendor/util {:mvn/version "0.5.0"} [override; replaced {:mvn/version "0.4.0"}]
#   vendor/widgets {:mvn/version "1.2.3"} [transitive]
#
# Source roots (5):
#   1. /.../app/src <- deps.edn :paths "src"
#   2. /.../app/dev <- deps.edn :aliases :dev :extra-paths "dev"
#   3. /.../widgets-compat/src <- acme/widgets-compat (local :paths "src")
#   4. /.../cache/maven/v1/extracted/<sha>/root <- vendor/widgets (maven jar 1.2.3)
#   5. /.../cache/maven/v1/extracted/<sha>/root <- vendor/util (maven jar 0.5.0)
```

---

## Direct compilation (`compile --entry` / `release --entry`)

Namespace lookup under `--source-paths` resolves `.lcljs` ahead of `.cljs` across all source roots, pairs a runtime half with a sibling `.cljc` compile-time half loaded first when present, or loads `.cljc` alone as the whole namespace (`.clj` files are never read; see [docs/compiler.md](compiler.md#source-resolution-and-two-file-namespaces) and [docs/porting.md](porting.md)).

```sh
# Entry namespace and its dependencies from explicit source roots
light-cljs compile --entry demo.main --source-paths examples/namespaces | node
# 4
light-cljs compile --entry demo.main --source-paths examples/macros | node
# 12
```

### Namespace loading, application startup and exports

Combine these flags or use any one by itself. Each implies a namespace build.

- Repeat `--entry NS` to load namespaces in order, respecting dependencies.
- `--init-fn NS/FN` calls the zero-argument initializer once after loading.
  Hot reload runs the reload hooks. A page refresh starts a new application.
- Repeat `--export NAME=NS/VAR` for named exports. Use `default` for the
  default export. Use `--esm` on stdout or specify an output directory.

Initializers and exports include their namespaces automatically. No form
in a namespace is implicitly called or exported. See [module startup](module-startup.md).

### JavaScript packages and `--esm`

String libspecs such as `["react" :as r]` read host-supplied packages from `globalThis.lightCljsPackages`. Passing `--esm` with `compile --entry` or `release --entry` emits a single ES module for a bundler (Vite, esbuild, Rollup) with static package imports and the requested exports. See [JavaScript packages](compiler.md#javascript-packages).

Dev builds with packages write `packages.mjs` in the output directory.
It imports each declared package once and fills the registry before any
namespace runs when loaded by the Node test runner or the esbuild integration.
To manage the registry yourself, bundle this entry with your own tools and
load it before `index.js`. The embedded evaluator still requires a host registry.

For browser builds, run `npm install -D esbuild` and set `:bundler :esbuild` on
the build or pass `--bundler esbuild` with an output directory. The CLI uses
`ESBUILD` if set, then the project's `node_modules/.bin/esbuild`, then
`esbuild` on PATH. It never installs tools. Keep the output directory
under the project so the module resolver can find its dependencies.

- `compile` and `watch` bundle the dev entry into `light-packages.mjs` and
  load it from `index.js`. The loader links `light-packages.css` when emitted.
  A change to the generated imports during watch rebuilds the bundle and
  reloads the page. Ordinary source edits retain state. Restart watch after
  changing installed packages without changing their imports.
- `release` keeps the compiler's ES modules and `chunks.json` and also writes
  minified modules to `bundle/` with code splitting enabled. Import
  `bundle/ENTRY.js` and link the generated CSS if your packages import styles.
  The compiler manifest describes the original modules. The bundler runs
  even on a compiler cache hit.
- `:node-test` uses Node's native module loader in both modes. Omit
  `:bundler` for this target.

See the [React example](../examples/react/README.md) for a complete project.

### Code splitting (`release --entry ... --out-dir DIR`)

Adding `--out-dir DIR` to `release --entry` splits a program at its `light.lazy/loadable` sites (`--out-dir` implies `--esm`):

- Writes the startup chunk `NS.js`, lazy chunks loaded on demand via `import()` when `light.lazy/load` requests them, and `chunks.json` describing each file's imports, namespaces, moved definitions, roots, loadable sites, and size.
- Chunks follow namespaces. At `--optimize advanced` (the default for `release`), side-effect-free definitions, constant-table entries (keywords, symbols, constant collections), and runtime units move into the chunk of the roots that demand them; empty chunks are omitted.
- Works at every `--optimize` level, leaves unrelated files in `DIR` untouched, rejects source-map flags, and writes a single `--esm` file when there are no loadables.
- With `--size-report`, prints per-chunk byte counts, definitions, constants, and runtime units with what first demanded each.

```sh
light-cljs release --export start=app.main/start \
  --source-paths examples/features --out-dir /tmp/light-features
node -e 'import("/tmp/light-features/app.main.js").then(m => m.start())'
```

See [Chunked builds](compiler.md#chunked-builds) and [docs/code-splitting.md](code-splitting.md).

### Reloadable dev builds (`compile --entry ... --out-dir DIR`)

Writes a reloadable build into `DIR`: `runtime.js`, `client.js`, one unit + source map per namespace in dependency order, `manifest.json`, and `index.js` (loads via `<script>` in browsers or `require` in Node). Definitions live in a registry read on each call, so re-evaluating a namespace unit updates definitions while preserving `defonce` state.

```sh
light-cljs compile --init-fn app.main/start --source-paths examples/dev \
  --out-dir /tmp/light-dev
node -e 'require("/tmp/light-dev/index.js")'
```

When exports are configured, import them from `index.mjs`. It loads `index.js` and waits for startup. The built-in page only loads `index.js`.

See [Dev builds](compiler.md#dev-builds) and [docs/dev-workflow.md](dev-workflow.md).

### Flag-defined `watch`, `--serve`, connected REPL, and nREPL

```sh
light-cljs watch --init-fn app.main/start --source-paths examples/dev --out-dir /tmp/light-dev --serve 9630 --nrepl 0
```

- **`watch [--poll-ms N]`** writes a reloadable dev build and polls sources (default `100` ms). Recompiles changed namespaces incrementally against the live program, adds newly required units, recompiles dependents of modified macro namespaces or `light.build`-read files, recompiles `^:dev/always` namespaces and their dependents on every step, and preserves the previous unit on compile errors. Prints one status line per step to stderr.
  - Starts from the persistent cache (`.light-cljs/cache` or `--cache-dir DIR`) in a single macro host; with `--no-cache`, writes the startup build before loading the watch session. Only startup reads or writes the cache; deleting the cache directory leaves a running watch intact.
  - Accepts `--cache-blocker NS` (repeatable) and `--macro-memory-limit N`. A step has no deadline: a macro that never returns holds the watch until you stop it. Macros see stub JS packages.
- **`--serve PORT [--serve-host HOST] [--reload-dependents]`** serves the build at `http://127.0.0.1:PORT/` (default fallback console page at `/` if no `index.html` exists), serves source-mapped files, and pushes reload events over SSE. `client.js` runs `^:dev/before-load` and `^:dev/after-load` hooks, preserves `defonce` state, skips `^:dev/once` namespaces on reload, displays an error/warning overlay with locations, catches up late connections, and reconnects across restarts. `--reload-dependents` reloads all downstream namespaces (shadow-cljs `:full` strategy). Note: connected pages execute pushed code, so bind non-loopback hosts only on trusted networks.
- **`cljs-repl [ID] --connect HOST:PORT`** connects a terminal REPL to a running dev server without reading `light-cljs.edn`: compiles forms in the watch's program, evaluates them in the most recently connected browser or Node runtime, maps runtime stack traces to source locations, preserves `*1`/`*2`/`*3`/`*e`, and returns non-finite values as numbered references (`;; ref 1` on stderr) inspectable with `(light.dev/ref 1)` and `(light.dev/inspect 1)`. With no `ID`, binds to the watch's only build (requiring an `ID` if the watch runs several builds).
- **nREPL (`--nrepl PORT`, `--no-nrepl`):** editors can connect over nREPL on the HTTP port (unless `--no-nrepl`) or on `--nrepl PORT` (`0` picks a free port and writes `.nrepl-port`). Supports `clone`, `close`, `describe`, `eval` (with `ns`), `load-file`, `interrupt`, `completions`, `lookup`, and `ls-sessions`; completions and lookups are answered directly from the watch's compiler metadata.

See [docs/evaluation.md](evaluation.md#watch) for full watch, serve, connected REPL, and nREPL details.

---

## Optimization, defines, assertions, and source maps

### `--optimize none|prepare|advanced`

Applies to `compile --entry` (without `--out-dir`), `release`, and `debug compile`:

- **`none`** — emits every definition as analyzed.
- **`prepare`** *(default)* — removes unused inert definitions and specializes top-level calls.
- **`advanced`** — release mode (tracked in [docs/advanced-optimization.md](advanced-optimization.md)):
  - Removes unused definitions whose initializers only call pure core ops (without letting retained `js*` block optimization).
  - Embeds only reachable runtime units, drops namespace reflection metadata unless used (`*ns*`, `find-ns`, `read-string`), and drops the printer unless the program prints.
  - Deduplicates keywords, symbols, and constant collections with compile-time hashes and precomputed map key shapes.
  - Infers types across closed functions, core HOFs (`map`, `reduce`, `swap!`), closed atoms, and closed protocol methods to emit plain JS truth tests, arithmetic, comparisons, and typed ops.
  - Prunes unused protocol methods, types, and collection/seq runtime variants.
  - Calls closed functions directly without arity dispatchers and hoists capture-free local closures.
  - Folds constants, dead branches, `goog-define` values, and constant lookups; inlines single-use and small pure functions.
  - Minifies names, strips comments and whitespace.

See [Application preparation](compiler.md#application-preparation).

### Additional emission and analysis flags

| Flag | Behavior |
| --- | --- |
| `--pseudo-names` | Keeps `advanced` output human-readable (compiler names, intact runtime comments, indented layout). |
| `--size-report` | Prints embedded runtime units (with sizes and first-demanding expressions) and constant-table size to stderr. |
| `--define ns/NAME=VALUE` | Repeatable. Overrides a `(goog-define NAME default)` Var at every optimization level; dead branches are eliminated at `advanced`. |
| `--elide-asserts`, `--no-elide-asserts` | Whether `assert` and `fn` `:pre`/`:post` checks are omitted at every level (and `*assert*` bound to `false`/`true` during macro expansion). Asserts are kept by default; `release` elides them unless `--no-elide-asserts` or `:compiler-options {:elide-asserts false}`. The last of the two flags wins. `--define cljs.core/*assert*=false` is rejected. |
| `--load-tests`, `--no-load-tests` | Whether `cljs.test/deftest` defines its test: `--no-load-tests` makes every `deftest` expand to `nil`, as upstream's `:load-tests false` does. Tests load by default; `release` omits them unless `--load-tests` or `:compiler-options {:load-tests true}`. With `compile`, `watch`, `release`, and `debug compile`; the last of the two flags wins. |
| `--config KEY=EDN` | Repeatable (with `compile`, `release`, `watch`, and `debug compile`). Exposes build config values to macros via `(light.build/config :KEY)`. Keys are written without a leading colon; values are finite EDN literals (no symbols or tagged literals; duplicate keys are an error). See [Compile-time services](compiler.md#compile-time-services-lightbuild). |
| `--runtime-key KEY` | Derives the build's runtime isolation key from `KEY` so two builds of the same program can coexist on one page. Rejected on dev builds. |
| `--source-map PATH` | Writes a Source Map v3 to `PATH` (at any `--optimize` level, including `--esm`) and appends `//# sourceMappingURL=`. Maps expressions, macro expansions (to the call site), renamed `advanced` symbols, and runtime frames (`light-cljs/js_runtime.js`). Paths are relative to `PATH`'s directory. |
| `--source-map-inline` | Embeds the source map as a data URL comment (paths relative to cwd). |
| `--source-map-include-sources` | Embeds source text inside the source map. |
| `--warnings` | Report undeclared Vars, arity conflicts, and unreachable `:lcljs` reader-conditional branches (written after an earlier selected branch) as warnings rather than errors or silent drops. Pass as an ordinary flag on `compile`, `release`, `watch`, `debug analyze`, `debug compile`, `-e`/`-m`/`FILE`/`-`, and `repl`. |
| `--checked-arrays-warn` / `--checked-arrays-error` | Warn or error on unchecked array operands. Pass as an ordinary flag on `release`, flag-defined `compile`, `debug analyze`, and `debug compile`. |

Source map example:

```sh
light-cljs debug compile --optimize advanced app.cljs --source-map app.js.map > app.js
node --enable-source-maps app.js
```

### Macro limits

The one macro limit you can set is `--macro-memory-limit N` in bytes (see [parallel compilation](#parallel-compilation) for defaults), on `compile`, `release`, `watch`, `test` or `debug compile`. A build has no deadline, and nothing caps how many macro expansions it runs or how many forms they generate: a build runs until it ends, and a runaway macro ends at the memory limit or when you interrupt the build. Two fixed limits remain: macro expansions nest at most 64 deep, and the forms they generate at most 128 deep. `--stats` still counts every executed expansion and the forms generated (`macro-nodes.peak`).

The flags `--macro-expansions`, `--macro-nodes`, `--macro-timeout-ms` and `--macro-poll-budget` were removed. Passing one is an error that says to drop it.

---

## Persistent compiler cache

`compile`, `release`, and `watch` use a persistent cache enabled by default in `.light-cljs/cache` (override with `--cache-dir DIR`; disable with `--no-cache`). Combining `--no-cache` with `--cache-dir` is an error.

- **Namespace caching:** a namespace whose source, resolution, dependencies, `light.build` inputs, compiler options, `--config` map, and compiler version are unchanged is installed from its cached artifact without re-running its macros.
- **Output caching:** when every namespace has a cached artifact and emission options match (chunked builds, or single-file builds without source maps or `--size-report`), the cached JS output is written directly without re-running preparation or emission.
- **Output identity.** A full output hit reuses the previously emitted bytes. A separate build with `--no-cache` can assign different names to generated variables, as in the [Penpot output checks](../benchmarks/penpot-comparison.md#javascript-output).
- **Opting out.** Macros with cross-namespace compile-time side effects do not re-run on a hit. See the [cache contract](compiler-cache.md#cache-contract). Use `--cache-blocker NS` (repeatable) to bypass caching for `NS` and its compilation dependents. Namespace metadata `^:dev/always` bypasses caching for the namespace and its consumers. `^:light-cljs/no-cache` bypasses only that namespace.
- **Retention:** the cache directory is disposable derived data (add `.light-cljs/` to `.gitignore`), bounded by default to 3 artifacts per namespace, 3 cached outputs, and 1 GiB total. Pass `--cache-retention N` (positive integer) when sharing one cache across more than 3 build configurations.
- **Interactive vs. clean isolation:** cache keys distinguish interactive (`watch`) from clean (`compile`/`release`) builds so both can safely share one cache directory.

In the [Penpot port benchmark](../benchmarks/penpot-comparison.md), a release took 11.29 s with `--no-cache`, 13.89 s to populate an empty cache and 0.37 s to rebuild with no changes.

Embedders can use [`light_cljs.compiler.analyze_module_from_roots_cached`](../src/compiler.blood).

---

## Build statistics and tracing (`--stats`, `--stats-file`)

Passing `--stats` to `compile`, `release`, or `watch` prints structured diagnostics to stderr without changing build output (`light-cljs-stats 1`, followed by `key value` lines and tables). `light_cljs::compiler::analyze_namespace_entry_with_stats` exposes the same data as `CompileStats`.

- **Phase & macro counters:** wall times (source resolution/parsing, analysis + macro expansion, deferred units, application preparation, emission, writing, plus session loading in `watch`), namespace/macro/form-node/deferred-unit counts, and a `[macro-calls-by-namespace]` table of the top 20 namespaces.
- **`trace.*` counters:** exclusive stage times (nested work counted once) covering loading, top-level passes, deferred units, drain bookkeeping, JavaScript engine time, macro-host units, and per-namespace drain ready width.
- **`memory.*` counters:**
  - `memory.peak-rss-bytes` — process peak memory (`getrusage`, macOS/Linux; whole session for `watch`).
  - `memory.child-peak-rss-bytes` and `memory.peak-children` report child-process engine peaks (`0` on the default in-process BBP engine). [Measuring engine memory](evaluator.md#native-engines)
  - `memory.parsed-trees.peak-bytes` / `-files` — estimated peak parsed trees held simultaneously before release after analysis.
  - `memory.queued-ir.peak-bytes` / `-units` — estimated peak analyzed deferred-unit IR queued waiting to merge.
  - `memory.live.artifacts`, `memory.live.engines`, `memory.live.engine-handles`, `memory.live.bridge-payloads` — live counts at report time (all `0` after `compile`/`release` drops its macro host; also readable via `light_cljs::compile_stats::live_counts`). In `watch --stats`, each step prints a `live ... value-roots=N` line after a full GC of session engines.
- **`cache.*` counters:** `cache.hits`, `cache.misses` (broken down by `cache.miss.KIND`), `cache.bypasses` (by `cache.bypass.REASON`), bytes read/written, validation/decode/write timings, `cache.output.reused` / `cache.output.stored`, and a `[cache-misses-and-bypasses]` table (up to 20 rows).
- **`pool.*` counters (with `--jobs`):** worker count, workers with JavaScript engines, engine-less units analyzed, pool time/utilization, jobs, claims, steals, parks, peak queue depth, and lock contention.
- **`--stats-file PATH`** (implies `--stats`) writes the exclusive trace as TSV (`stage`, `namespace`, `unit`, `execute`, `read` rows) for `benchmarks/concurrency/dag.bb` ([docs/compiler-concurrency.md](compiler-concurrency.md)).

---

## Parallel compilation

`--jobs N` (experimental) with `compile`, `release`, or `debug compile` grants `N` CPU work slots including the calling thread (at most `N - 1` worker threads). The default is `1`. See the [parallel build measurements](../benchmarks/three-way-comparison.md#parallel-builds) for the generated projects. The [December Penpot release](../benchmarks/penpot-comparison.md#compiler-compatibility) built with one job and hit an analyzer bounds check with `--jobs 8`. The [October Penpot results](../benchmarks/compiler-concurrency.md#stage-a-gate-light-cljs-343-october-19-2026) used an earlier compiler.

- **Parallel work** includes reading and parsing sources, analyzing deferred definition bodies and, when eligible, analyzing later namespaces speculatively. The coordinator merges results in source order.
- **Determinism & stateful macros:** warnings and errors (first failing unit in source order; remaining work cancelled) match `--jobs 1`. Because each worker isolate has its own compile-time state, cross-namespace macro side effects are invisible across isolates unless the provider is declared with `--cache-blocker NS` (which pins `NS` and all namespaces referencing it to the coordinator isolate in source order; `^:light-cljs/no-cache` does not provide this affinity).
- **Macro memory** defaults to 64 MiB. For namespace builds with multiple jobs and separate persistent BBP sessions, [balanced scheduling](compiler-concurrency.md#parallel-compilation) adds one 64 MiB worker share per additional slot, up to seven worker engines (512 MiB total at `--jobs 8`). Cache misses qualify. Warning mode, cache blockers and compiler data readers disable the extra shares. An explicit `--macro-memory-limit` sets the entire budget. Use `67108864` to keep these macros on the coordinator. For explicit limits or V8 isolates, the coordinator reserves the first 64 MiB or the full limit if smaller, and each extra 64 MiB allows another worker engine, up to seven for BBP (three for V8). Workers without an engine can still analyze macro-free units.
- **Compiler data readers** start on the first custom tag. Each reader session has its own allowance outside the macro budget, 64 MiB by default or the explicit `--macro-memory-limit`.
- **Memory failures:** a memory-limit message may depend on scheduling order.

See [docs/compiler-concurrency.md](compiler-concurrency.md#the-scheduler).

---

## Developer tools (`debug`, internal)

Internal compiler pipeline tools for tests and compiler debugging. Each subcommand reads UTF-8 from `FILE`, `-` (or stdin when omitted), or `-e EXPR` (pass a file whose name starts with `-` as `./-x`):

```sh
light-cljs debug lex     -e '(+ 1 2)'                  # raw tokens with byte spans
light-cljs debug parse   -e '(+ 1 2)'                  # syntax arena
light-cljs debug analyze -e '(let* [x 10] x)'          # resolved Program IR
# Single JS expression returning the last form
light-cljs debug compile examples/closure.cljs \
  | node --print 'eval(require("fs").readFileSync(0, "utf8"))'
light-cljs debug compile -e '(+ 1 2)'
```

`debug analyze` and `debug compile` accept `--warnings`, `--checked-arrays-warn`, and `--checked-arrays-error` as ordinary flags. `debug compile` also accepts single-file compile flags (`--optimize`, `--define`, `--elide-asserts`, `--load-tests`/`--no-load-tests`, `--size-report`, `--pseudo-names`, `--runtime-key`, `--source-map`, `--source-map-inline`, `--source-map-include-sources`, `--config`, `--jobs`, and `--macro-*`).
