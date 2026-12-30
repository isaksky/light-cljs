# Testing and benchmarking

## Prerequisites

- **Rust 1.91+**, **Babashka (`bb`)**, and **Git**. Native builds compile and embed `big-boy-pants-js` directly in Rust (`cargo build --locked --release`). A C/C++ toolchain is only needed for the optional V8 comparison build (`--no-default-features --features v8-macros`).
- **Node.js** on `PATH` (or via `$NODE`) for JS execution and runtime tests.
- **Optional upstream checkouts** in the gitignored `research/` directory (such as `research/clojurescript`; see [tests/reference/README.md](../tests/reference/README.md)). Tests resolve `research/` at run time rather than compile time, automatically reusing the main checkout's `research/` from linked git worktrees without a symlink; if absent everywhere, research-dependent tests print a `SKIPPED: ...` line and return early instead of failing to compile or run.
- **[cargo-nextest](https://nexte.st)** (`cargo install cargo-nextest --locked` or `brew install cargo-nextest`) is strongly recommended: it runs each test in its own process across all binaries in parallel (~1.5 minutes on a 24-vCPU machine vs. ~4 minutes with plain `cargo test`).

## Common commands

```sh
cargo nextest run                                  # full test suite
cargo nextest run --test compiler                  # one test binary
cargo nextest run --test compiler records::        # one suite (module)
cargo nextest run records::record_updates          # substring filter
cargo nextest run --no-fail-fast -j 8              # keep running; limit concurrency
cargo test --test compiler records::               # same via plain cargo test

cargo clippy --all-targets -- -D warnings          # strict lint
bb playground/build.bb lint                        # wasm32 playground lint
node tests/support/js_runtime.test.js              # JS runtime tests directly in Node
```

### Regenerating runtime tables

After editing `src/js_runtime.js` or moving runtime code between units:

```sh
# Rewrite unit `requires:` headers in src/js_runtime.js, then review the diff
LIGHT_CLJS_UPDATE_RUNTIME_MANIFEST=1 cargo test --test compiler runtime_manifest::

# Rewrite the core operation table's units column
LIGHT_CLJS_UPDATE_CORE_OPERATIONS=1 cargo test --test compiler core_operations::
```

## Integration test structure

Integration tests are grouped into a small number of binaries so they build and link once:

- `compiler` (`tests/compiler/`)
- `evaluation` (`tests/evaluation/` — evaluator, script/`repl` CLI, and SCI reference suites)
- `frontend` (`tests/frontend/` — tokenizer, parser, analyzer, namespaces)
- `execution`, `cli`, `provenance`, `benchmark_variants`

To add a suite, add a module file in the appropriate directory and register `mod <name>;` in that directory's `main.rs`.

### Test helpers and profiles

- **`row_tests!`** ([tests/support/row_tests.rs](../tests/support/row_tests.rs), loaded by `compiler` and `evaluation`): splits long fixture loops into per-row or range tests so nextest can run them in parallel.
- **`phase_oracles`** ([tests/support/phase_oracle.rs](../tests/support/phase_oracle.rs)): tests that verify a complete program produces identical results as an application and as a macro computation, across fresh and reused macro hosts in both V8 and Node. Run all of them with `cargo nextest run phase_oracles::`.
- **Nextest config** ([.config/nextest.toml](../.config/nextest.toml)): runs 16 tests concurrently by default, schedules slowest tests first, and configures slow-test timeouts. Use `--profile ci` to run across all CPUs and report every failure.
- **Temporary directories** ([tests/support/temp_dir.rs](../tests/support/temp_dir.rs)): creates `light-*` directories in `$TMPDIR` and cleans them up on pass, fail, or panic (unless nextest kills the process on timeout). Set `LIGHT_CLJS_KEEP_TMP=1` to keep them and print their paths. Suites taking an explicit artifact directory (such as `LIGHT_PHASE_ORACLE_ARTIFACTS`) never delete it.
- **Research checkouts** ([tests/support/research.rs](../tests/support/research.rs)): resolves optional files and directories under `research/` at run time. Lookup order: `LIGHT_CLJS_RESEARCH_DIR` (when set, must name an existing directory and disables fallback — pointing it at an existing empty directory exercises the skip path, while a non-existent path fails immediately), then `<checkout>/research` (only when the requested file or a non-empty requested directory exists there, so a stale empty folder in a worktree does not shadow the main checkout), then `<main-checkout>/research` discovered via git's common directory when running in a linked worktree. Reference comparison and corpus suites also honor `LIGHT_CLJS_REFERENCE_CHECKOUT` (failing if set to a missing or empty path). The helper rejects `.clj` files. For default tests, a missing path prints `SKIPPED: missing research/<path> ...` (surfaced in nextest's final summary) and returns early; set `LIGHT_CLJS_REQUIRE_RESEARCH=1` (as CI's `fast-tests` job does) to panic instead of skipping. Opt-in `#[ignore]`d research tests always fail rather than skip when their required checkout or file is missing.

### Optimization and size ratchets

- **`size_ratchet`** ([tests/compiler/size_ratchet.rs](../tests/compiler/size_ratchet.rs)) pins emitted sizes of small programs ([tests/support/ratchet_fixtures.rs](../tests/support/ratchet_fixtures.rs)) across `--optimize` levels and verifies them in Node. Print the size table with:
  ```sh
  cargo nextest run --test compiler size_ratchet:: --no-capture
  ```
- **`generated_optimization`** compiles seeded multi-namespace programs containing tagged dead code across optimization levels, runs them in Node, and checks dead-code survival against expected survivors (`--no-capture` prints per-seed tables). Its `lazy_seed_*` tests also convert namespaces into lazy roots and verify chunked builds match single-file output without leaking lazy-only definitions into startup ([docs/code-splitting.md](code-splitting.md)).
  - Re-run a specific seed: `LIGHT_CLJS_GENERATED_SEED=<seed>`
  - Run more seeds: `LIGHT_CLJS_GENERATED_COUNT=240`

### Deadlines and suite timing

Some tests enforce wall-clock deadlines on macro expansion and evaluation. Under heavy machine load, lower concurrency (`-j`) or rerun a timed-out test individually.

To inspect where suite time is spent, capture a run's output and summarize it:

```sh
bb benchmarks/nextest_times.bb run.log
bb benchmarks/nextest_times.bb before.log after.log   # compare two runs
```

## CI workflows

- [`.github/workflows/conformance.yml`](../.github/workflows/conformance.yml):
  - `fast-tests` runs the Rust suite, strict Clippy and Node runtime tests in separate BBP and V8 builds.
  - `playground`: builds and checks the WebAssembly compiler with the browser macro host.
- [`.github/workflows/pages.yml`](../.github/workflows/pages.yml): builds and publishes the project site and playground to GitHub Pages on pushes to `master`.

## Reference comparisons against ClojureScript

Optional `#[ignore]`d suites compare against standard ClojureScript and require Java, the Clojure CLI, and (for corpus tests) `research/clojurescript`, resolved automatically from linked worktrees or via `LIGHT_CLJS_REFERENCE_CHECKOUT` / `LIGHT_CLJS_RESEARCH_DIR` (see [tests/reference/README.md](../tests/reference/README.md)). Following the project rule against reading `.clj` files, the frontend corpus tests scan `.cljs` and `.cljc` only (208 files), skipping the 88 `.clj` files of the 296-file checkout (the JVM-flavoured reader syntax in them is no longer parsed):

```sh
cargo test --test execution -- --ignored --nocapture          # vs. ClojureScript 1.12.134
cargo test --release --test frontend corpus::clojurescript_checkout_has_no_lexical_errors -- --ignored --nocapture
cargo test --release --test frontend parser_corpus::parse_clojurescript_checkout -- --ignored --nocapture
```

## Benchmarks

The README and the site use the [50k and 200k comparison](../benchmarks/three-way-comparison.md).
Follow its [reproduction steps](../benchmarks/three-way-comparison.md#reproduction)
to build the PGO binary, run all three compilers and collect the samples.
The harness checks every timed Node run against a Babashka model and checks
the resulting bundles for tagged dead code.

To generate just the two input projects and check their reference results,
run these commands from the repository root.

```sh
work=$(mktemp -d)
for size in 50k 200k; do
  bb benchmarks/generated-project/generate.bb "$work/$size" --seed 42 --lines "$size"
  (cd "$work/$size" && bb oracle.bb 42 3)
done
# Expected checksums in order are 183853 and 484264.
```

See the [generator guide](../benchmarks/generated-project/README.md) for
workload options and the [benchmark index](../benchmarks/README.md) for
other suites and historical measurements.

The [Penpot comparison](../benchmarks/penpot-comparison.md) uses the local
light-cljs port and Penpot's own shadow-cljs build. Its
[reproduction steps](../benchmarks/penpot-comparison.md#reproduction)
cover the required checkouts, temporary copies and cache checks.
