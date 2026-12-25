# Track D Progress: CLI Plumbing (`packages.blood` / esbuild, `peak_rss()` / `--stats`, cached dev/nREPL boot)

Branch: `feat/blood-trackd-cli-plumbing` (branched from `32549baf7`).
No files under `src/`, `crates/`, `package.blood`, `cli.blood`, `dev_build.blood`, `repl_session.blood`, or `PROGRESS.md` were modified.

## Summary of Changes

### 1. Wired `packages.blood` (`:bundler`, `--bundler`, `Packages.dev`, `Packages.release`)
- [`experiments/blood-cljs/src/packages.blood`](src/packages.blood):
  - Switched `std.sys.Fs.lstat` checks to `std.sys.Fs.stat` (symlink-safe).
  - Forwarded esbuild stderr via `std.sys.Stdio.write_err_bytes` (no extra trailing newline) and failed `PackageError` on stderr write failure.
  - Added `PackageLoader.to_dev_loader` and `Packages.is_browser`.
- [`experiments/blood-cljs/src/compile_cli.blood`](src/compile_cli.blood):
  - Added `bundler: Option<str>` to `CliCompileFlags`, `--bundler` flag parsing in `parse_common_flag`, and refusal in `run_debug_cmd` / without `--out-dir`.
  - Timed `resolve_parse_ns` around `resolve_and_merge_roots`.
  - Wired `Packages.dev` (+ `index.js` rewrite when `dev_loader != .Host`) and `Packages.release` on both fresh release chunk writes and `OutputCache` reuse hits.
  - Updated `report_compile_stats(mut stats, stats_file)` to populate `peak_rss()`, fill default `LiveCounts` zeroes when `.None`, and emit `wall` extra stage in `--stats-file` TSV.
- [`experiments/blood-cljs/src/config_cli.blood`](src/config_cli.blood):
  - Added `"--bundler"` flag recognition, parsing, validation, and `apply_flags` `:bundler` support for `--print-config`.
  - Refused `:bundler` / `--bundler` on `:node-test` matching Rust.
  - Wired `resolve_build_packages`, `resolve_parse_ns` timing, `Packages.dev` (+ `index.js` rewrite), `Packages.release` on both fresh writes and `OutputCache` reuse hits, and replaced hardcoded `bundler: .Host` in `watch_options_from_settings`.
- [`experiments/blood-cljs/src/dev_watch_cli.blood`](src/dev_watch_cli.blood):
  - Added `Node` variant to `WatchBundler` (`Host | Node | Esbuild`) and `WatchOptions.resolve_packages()`.
- [`experiments/blood-cljs/src/dev_watch.blood`](src/dev_watch.blood):
  - Extended `DevBuildOutput`, `StepResult` (`reload_page`), and `WatchBuildState` to track package entry, loader, manifest, and index.
  - Wired `Packages.dev` + `index.js` rewrite on startup, `opts.stats` reporting in `WatchBuildState.init`, incremental `packages.mjs` refresh + error rollback + `reload-page` SSE event in `step_with_session` (appending restore failures to `failed_msg`), incremental `manifest.json`/`index.js` write-if-changed, and `s.reload_page_on(bi)` in `run_watch_many`.

### 2. Fork-safe Cached Dev/nREPL Boot
- Blood's default `std.sys.Env` layer (`std.sys.SystemEnv`) is not `shareable` across `fork`, and `cli.blood`, `repl_session.blood`, `bbp/vm_runtime_cache.blood`, and `stage6q1/q2/r_tests.blood` are outside Track D boundaries.
- Because `std.sys.Fs` is shareable, `bbp.vm.runtime_cache.{cache_key_hex,image_filename}` and `ReplSession.{from_bbps_bytes,capture_base_snapshot,from_snapshot}` / `bbp.vm.service_image.encode` require zero `std.sys.Env`, and only `temp_cache_dir()` needs `std.sys.Env`, we resolved the cache directory outside `fork` and shared the exact same `rt-v2-<key>.bbps` file as `ReplSession.new_cached`:
  - [`experiments/blood-cljs/src/dev_server.blood`](src/dev_server.blood): added `DevServerState.runtime_cache_dir` (default `.None`), `DevServerState.set_runtime_cache_dir`, `DevServerState.reload_page_on`, and `load_or_boot_repl_cached` (falls back directly to `ReplSession.from_snapshot` if writing the cache file fails, or `ReplSession.new` when `runtime_cache_dir` is `.None`). Updated `handle_repl_http_on` to read `cache_dir` before releasing `shared` mutex and call `load_or_boot_repl_cached`.
  - [`experiments/blood-cljs/src/dev_nrepl.blood`](src/dev_nrepl.blood): updated `handle_eval` to read `cache_dir` before releasing `shared` mutex and call `light_cljs.dev_server.load_or_boot_repl_cached`.
  - [`experiments/blood-cljs/src/dev_watch.blood`](src/dev_watch.blood): called `st.set_runtime_cache_dir(bbp.vm.runtime_cache.temp_cache_dir())` right after `DevServerState.new(...)` outside `fork`.
- `test_cli.blood` uses `test_runner.run_script`, not `ReplSession.new`.

### 3. Real `peak_rss()` and `--stats` Telemetry
- [`experiments/blood-cljs/src/compile_stats.blood`](src/compile_stats.blood):
  - Added `pub fn peak_rss() -> Option<u64>` delegating to zero-`needs` `std.perf.peak_rss_bytes()` (uses `getrusage(RUSAGE_SELF)` in bytes on macOS; `/proc/self/status` `VmHWM` with `getrusage * 1024` fallback on Linux; no `cli.blood` edit required).
  - Added `pub fn fmt_ms_3(ns: u64) -> str` (round-half-to-even).
- [`experiments/blood-cljs/src/eval_cli.blood`](src/eval_cli.blood):
  - Accepted `"big-boy-pants-js"` alongside `"bbp"` / `"big-boy-pants"` (normalized to `"bbp"`).
  - Added `print_eval_stats(engine, start_ns) -> bool` printing `light-cljs-stats 1`, `engine`, `time.wall-ms`, and `memory.peak-rss-bytes` to stderr when `--stats` is set (returning exit 1 if stderr write fails and `rc == 0`).
- [`experiments/blood-cljs/src/test_cli.blood`](src/test_cli.blood):
  - Timed `resolve_parse_ns`, `analysis_ns`, `prepare_ns`, `emission_ns`, and `wall_ns`, captured `cache_counts_opt`, and called `compile_cli.report_compile_stats(mut st, .None)` before `run_script` when `opts.stats` is true.

### 4. Tests and Parity Oracle
- [`experiments/blood-cljs/src/stage8_cli_plumbing_tests.blood`](src/stage8_cli_plumbing_tests.blood): 3 unit/integration tests covering `peak_rss()` + `fmt_ms_3`, `Packages` resolution/dev/css/release + `WatchOptions.resolve_packages`, and live `dev_server` + `dev_nrepl` disk-cached BBPS boot inside `fork` (verifying `.bbps` image creation on HTTP `/repl` eval and cache reuse on nREPL eval).
- [`experiments/blood-cljs/scripts/stage8_cli_plumbing_oracle.bb`](scripts/stage8_cli_plumbing_oracle.bb): 8-section Rust-vs-Blood Babashka oracle using a deterministic fake `ESBUILD` script (runs `bench-cached-boot` with `:dir tmp` so no `.nrepl-port` leaks into repo root).

## Before / After Measurements

| Metric | Baseline (pre-edit Blood) | After (Track D Blood) | Rust Reference |
|---|---:|---:|---:|
| `first-http-repl` (warm cache) | 108.9 ms (cold `ReplSession.new`) | **9.0 ms** (12.1x faster) | 1.1 ms (`ok=false`, no SSE client) |
| `first-nrepl` (warm cache) | 107.6 ms (cold `ReplSession.new`) | **9.3 ms** (11.6x faster) | 0.4 ms (`ok=false`, no SSE client) |
| `eval --stats` stderr | `""` (empty) | `light-cljs-stats 1`, `engine bbp`, `time.wall-ms`, `memory.peak-rss-bytes` | Same header + `memory.child-peak-rss-bytes 0`, `memory.peak-children 0` |
| `eval --stats` peak RSS | — | 21,020,672 B (~20.0 MiB) | 22,659,072 B (~21.6 MiB) |
| `release --stats` warm peak RSS | — | 7,995,392 B (~7.6 MiB) | 7,634,944 B (~7.3 MiB) |

## Verification Results

### Blood Verification Gate (`experiments/blood-cljs`)
- `blood check --all-errors`: `ok: check` (0 errors)
- `blood test`: `ok listed=0 picked=310 executed=60 passed=310 failed=0 skipped=0 refused=0 cached=250`
  - Note: an unrelated pre-existing concurrency test (`light_cljs.compilation_session.shared_catalog overlay publication and concurrent claim settle abandon`, `src/stage6_par3_tests.blood:192`) flaked once (`2 != 1`) on an earlier run, passed `1/1` on rerun, and passed `310/310` on both subsequent full suite runs.
- `blood lint`: `ok: 0 lint findings`
- `blood build light_cljs.cli.main -o target/blood_cljs`: `ok: built light_cljs.cli.main -> target/blood_cljs`

### Rust Check
- `cargo check --quiet`: exit 0 (pre-existing `crates/bbp-vm` warnings only).

### Static Profiles (`blood profile light_cljs.cli.main --static --fn ...`)
All 7 touched functions have **0 nested-enum tag-remap traps**:
- `light_cljs.packages.Packages.dev`: 1216 B, 304 insns, frame=80 B, spills=14, traps=0
- `light_cljs.packages.Packages.release`: 512 B, 128 insns, frame=0 B, spills=2, traps=0
- `light_cljs.compile_stats.peak_rss`: 12 B, 3 insns, frame=0 B, spills=0, traps=0
- `light_cljs.dev_server.load_or_boot_repl_cached`: 1728 B, 432 insns, frame=96 B, spills=18, traps=0
- `light_cljs.dev_watch.WatchBuildState.step_with_session`: 25564 B, 6391 insns, frame=4192 B, spills=1083, traps=19 (`__blood_trap_bounds`)
- `light_cljs.dev_server.handle_repl_http_on`: 17664 B, 4416 insns, frame=96 B, spills=117, traps=19 (`__blood_trap_bounds`)
- `light_cljs.dev_nrepl.handle_eval`: 14976 B, 3744 insns, frame=96 B, spills=428, traps=10 (`__blood_trap_bounds`)

### Parity Oracles (13/13 PASS, 0 diffs)
1. `stage6c_config_oracle.bb`: build-config 30/30, config-file 54/54, cli 12/12, 0 diffs (bench: rust 27.807 ms, blood 29.576 ms)
2. `stage6p_oracle.bb`: 8 cases, 657 B, 0 diffs (cold: 315.183 ms vs 175.273 ms; warm: 133.111 ms vs 129.675 ms)
3. `stage6q1_oracle.bb`: 18 checks, 2,895,534 B, 0 diffs (http bench: 198.348 ms vs 187.232 ms)
4. `stage6q2_oracle.bb`: 0 diffs (nrepl-ops-100: 20.955 ms vs 23.851 ms, 1.14x)
5. `stage6r_oracle.bb`: 0 diffs (node-test-compile: 456.080 ms vs 501.343 ms, 1.10x)
6. `stage6t_oracle.bb`: all pass, 0 diffs (compile-app warm med: 6.9 ms vs 9.7 ms, 1.40x; release-adv warm med: 5.6 ms vs 6.2 ms, 1.11x)
7. `stage6u_oracle.bb`: 0 diffs (connected-repl-50x: 46.1 ms vs 48.1 ms, 1.04x)
8. `stage6v_oracle.bb`: 0 diffs (connected-repl-50x: 45.0 ms vs 51.3 ms, 1.14x)
9. `stage6_dev1_oracle.bb`: 10 lines matched, 0 diffs (rust 225.8 ms, blood 5.5 ms)
10. `stage6_dev2_oracle.bb`: 0 diffs (15ns 10x edits: rust 358.5 ms, blood 373.6 ms)
11. `stage6_dev3_oracle.bb`: 24 checks matched, 0 diffs (50x nREPL eval: 32.2 ms vs 30.4 ms, 0.94x)
12. `stage6_dev4_oracle.bb`: 21 lines matched, 0 diffs (iters=20: rust 13.1 ms, blood 15.5 ms)
13. `stage8_cli_plumbing_oracle.bb`: 8/8 sections pass, 0 diffs (bundler-validation 17 cases, compile-esbuild-dev, release-esbuild-hit, flag-release-esbuild, node-test-packages, watch-esbuild, stats-peak-rss, cached-dev-boot)

## Notes for Stage 8D Cross-Track Wiring
1. **Direct `ReplSession.new_cached` inside `fork`**: Switching `cli.blood` and `stage6q1/q2/r_tests.blood` from `std.sys.Host` default `SystemEnv` to `std.sys.Env.Snapshot` (or adding `ReplSession.new_cached_in(dir, ...)` in `repl_session.blood`) will let `dev_server` and `dev_nrepl` delegate directly without `DevServerState.runtime_cache_dir` / `load_or_boot_repl_cached`.
2. **Per-file `resolve_parse_ns` timing**: Track D times `resolve_and_merge_roots` at the CLI layer; per-file parse timing lives inside `compiler.blood`.
3. **Real atomic `LiveCounts` tracking**: `compile_cli.report_compile_stats` currently fills zero defaults when `LiveCounts` is `.None`; wire atomic counters across engines, artifacts, handles, and bridge payloads in Stage 8D.
4. **Known intentional divergences vs Rust**:
   - Headless REPL fallback: Rust returns `"no runtime is connected"` when no SSE client is connected; Blood falls back to an in-process `ReplSession`.
   - `eval --stats` lines: Rust emits `memory.child-peak-rss-bytes 0` and `memory.peak-children 0` under `#[cfg(light_bbp)]`; pure-Blood BBP runs in-process and omits those child-process lines.
