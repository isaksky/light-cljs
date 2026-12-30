Use babashka (bb) instead of python wherever possible, especially for scripts you check in to this repository. Some scripts are already in python, but that is because I wrote this message too late. Try to use babashka from now on.

See [Why light-cljs exists](docs/rationale.md) for the reasoning behind these goals, the tradeoffs we accept, and what the benchmarks can tell us.

Some of our goals:

  - Lower memory than shadow-cljs
  - Lower build times (both cached and uncached)
  - Compressed `:advanced` output as small as or smaller than shadow-cljs on projects with 50,000 or more lines of source. Small apps with 5,000 to 10,000 lines are not the size optimization target.
  - As fast or faster output load times and steady state performance
  - Fewer things for application developers to reason about. User macros and application code both run as JavaScript, at different times.

Some of our non-goals:

- Full compatibility with ClojureScript and shadow-cljs. We want to avoid emulating the JVM or including the Google Closure Library.

## Blood Workspace & Repository Layout

Run commands from this directory with **Blood `0.0.26`**.

- Standalone builds use `workspace.blood` and `katamari/`. In compiler-playground, use `../workspace.blood` and `../katamari/`. Run `make katamari-smoke` from the playground root after shared changes.
- The compiler library lives in `package.blood` and the native CLI in `cli/`. Both Wasm packages share the library.
- `src/` contains the compiler library, dialect-specific reader, analyzer, macro hosts, emitter, dev session and generated data modules.
- `src/bbp/` contains the embedded big-boy-pants-js (BBP) JavaScript VM, bytecode compiler/interpreter, ARM64 and x64 JIT, snapshots, and host shims.
- `c/`: minimal per-OS FFI shims (`host_macos.c`, `host_linux.c`, `host_windows.c`, `jsc_shim.c`).
- `runtime/`: canonical non-Blood runtime assets (`js_runtime.js`, `dev_client.js`, `libraries/`, `tables/`, `licenses/`).
- `scripts/`: Babashka generators (`gen_runtime_assets.bb`, `gen_compiler_libraries.bb`, `gen_core_fn_id.bb`, `gen_core_tables.bb`, `gen_core_ops_table.bb`, `gen_dev_client.bb`), PGO build (`build_pgo.bb`), and conformance runner (`conformance.bb`).
- `playground/wasm/` & `scripter/wasm/`: Blood `wasm32-unknown-unknown` builds using `ScriptHost` (no embedded BBP VM).

## Common Commands

```sh
blood pkg fetch
blood check src/ cli/src/
blood test src/ cli/src/ --all-reaching
blood lint src/ cli/src/
blood build light_cljs.cli.main -o target/light-cljs
bb scripts/build_pgo.bb                    # optional LLVM PGO build
```

On macOS, `--engine jsc` selects the `JavaScriptCore.framework` differential oracle (`c/jsc_shim.c`).
See [docs/verification.md](docs/verification.md) for exhaustive model checks and sampled property tests.
