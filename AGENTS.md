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

The compiler is implemented in **Blood `0.0.22`** at the repository root:

- `workspace.blood` / `package.blood` (`name: "light_cljs"`, `entry: "light_cljs.cli.main"`): root workspace containing `.`, `playground/wasm`, and `scripter/wasm`.
- `blood-lint.json`: lint configuration (allows `unwired_export` for hybrid library + CLI binary exports exercised by tests and workspace WASM members).
- `src/`: Blood compiler sources (`tokenizer.blood`, `parser.blood`, `compiler_reader.blood`, `analyzer.blood`, `native_core_macros.blood`, `macro_host.blood`, `host_evaluator.blood`, `jsc_host.blood`, `application.blood`, `emitter.blood`, `dev_session.blood`, `cli.blood`, etc.) and embedded generated data modules (`*_data.blood`, `core_fn_id.blood`, `core_tables.blood`).
- `src/bbp/`: pure-Blood embedded big-boy-pants-js (BBP) JavaScript VM (`rt_*` runtime primitives, `tables_*` Unicode 17.0.0 and RegExp tables, `vm_*` bytecode compiler/interpreter/ARM64 & x64 JIT/snapshot engine, `host_*` arena/JIT/OS shims).
- `c/`: minimal per-OS FFI shims (`host_macos.c`, `host_linux.c`, `host_windows.c`, `jsc_shim.c`).
- `runtime/`: canonical non-Blood runtime assets (`js_runtime.js`, `dev_client.js`, `libraries/`, `tables/`, `licenses/`).
- `scripts/`: Babashka generators (`gen_runtime_assets.bb`, `gen_compiler_libraries.bb`, `gen_core_fn_id.bb`, `gen_core_tables.bb`, `gen_core_ops_table.bb`, `gen_dev_client.bb`), PGO build (`build_pgo.bb`), and conformance runner (`conformance.bb`).
- `playground/wasm/` & `scripter/wasm/`: Blood `wasm32-unknown-unknown` builds using `ScriptHost` (no embedded BBP VM).

## Common Commands

```sh
blood pkg fetch
blood check
blood test --all-reaching
blood lint
blood build -o target/light-cljs
bb scripts/build_pgo.bb                    # optional LLVM PGO build
```

On macOS, `--engine jsc` selects the `JavaScriptCore.framework` differential oracle (`c/jsc_shim.c`).
See [docs/verification.md](docs/verification.md) for exhaustive model checks and sampled property tests.
