# Open-Source Apps Comparison Suite (`light-cljs` vs `shadow-cljs`)

Reproducible head-to-head comparison harness for three real-world ClojureScript applications, standardized on `shadow-cljs 3.5.15` and Babashka (`bb`) scripts.

## Applications

| App | Upstream Repo | Pinned Commit | Primary Bundle | Dev | Leaf Edit (real code) | Runtime Verification |
| --- | --- | --- | --- | --- | --- | --- |
| [Athens Research](athens/README.md) | `athensresearch/athens` | `b463a97a0d28cbc0a29bec55feebcbe54c20de54` | Single browser bundle (`athens.core/init`) | Yes | `athens.views.app-toolbar` (`:home "Daily Notes"`) | Node parse + `:bench` steady-state (5 scenarios) |
| [Logseq](logseq/README.md) | `logseq/logseq` | `fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988` | Single browser bundle (`frontend.core/init` + `frontend.extensions.code`) | Yes | `frontend.core` (`"Welcome to Logseq!"`) | Node parse + `:bench` steady-state (5 scenarios) |
| [Calva](calva/README.md) | `BetterThanTomorrow/calva` | `7f76c2358527cd30afc1516f4d8ad155e4b38da3` | Single library bundle (exact 76 `:exports`) | Yes | `calva.repl.webview.greeting` (`:heading "This is the Calva REPL Output view."`) | Node parse + 509 `:node-test` + steady-state (5 scenarios) |

## Fairness Contract

Every staged app produces `manifest.edn`, `light/light-cljs.edn`, and `shadow/{shadow-cljs.edn,deps.edn}` under a gitignored work directory:

- **Single-bundle parity:** Both compilers emit 1 release `.js` file per app covering the same entrypoints and exports.
- **No asymmetric extras:** Release source maps (`:source-map false`) and `:pseudo-names false` are disabled on both compilers; dev preloads and git/timestamp `:build-hooks` are removed and replaced with identical static `:closure-defines`.
- **Release assertions & defines:** `:elide-asserts true` in release on both sides. In `light-cljs.edn`, `:closure-defines` sits strictly under `:release` (dev mode rejects `:closure-defines`).
- **External JS:** Both compilers avoid npm bundling and CSS processing; browser builds use `:js-provider :external` on `shadow-cljs`, and Calva uses `:node-library` (with the 13 pinned runtime npm packages symlinked identically into `light/node_modules` and `shadow/node_modules` so Node executes `:test`).
- **Standardized baseline:** All three apps pin `thheller/shadow-cljs 3.5.15` via `clojure -M:shadow`.
- **Warm & real-code incremental checks:** Unchanged rebuilds prime caches first, and leaf edits mutate reachable production code (never comment-only edits) and assert the emitted JS SHA-256 changes on both compilers; files are restored on exit or interrupt.
- **Verification outside timers:** Node syntax/module parsing and gzip-9 sizing run after `/usr/bin/time` finishes.
- **Offline reproducible staging:** Upstream tarballs, library JARs, and caches stay out of git. Each `stage.bb` verifies SHA-256 hashes before extraction, refuses to overwrite an existing destination, and works offline once `CACHE` is populated.

## Quickstart

```sh
# 1. Stage all three apps (downloads missing pinned archives + warms shadow-cljs deps)
bb benchmarks/oss-apps/compare.bb stage \
  --cache target/oss-apps-work/suite-cache \
  --work target/oss-apps-work/smoke \
  --fetch

# 2. Fast single-pass verification (clean, warm unchanged, real-code leaf edit, Node parse, Calva tests)
bb benchmarks/oss-apps/compare.bb check \
  --work target/oss-apps-work/smoke \
  --light target/light-cljs

# Optional: also check dev builds
bb benchmarks/oss-apps/compare.bb check calva \
  --work target/oss-apps-work/smoke \
  --light target/light-cljs \
  --mode both

# 3. Full alternating head-to-head comparison (load-gated; writes EDN + Markdown reports)
bb benchmarks/oss-apps/compare.bb run athens logseq calva \
  --work target/oss-apps-work/smoke \
  --light target/light-cljs \
  --out target/oss-apps-work/results \
  --runs 3 --jobs 1 --warm-jvm 2 --stats --verify-tests
```

Pass `--jobs N` to match concurrency across both compilers (`--jobs N` on `light-cljs`, `-J-XX:ActiveProcessorCount=N` on `shadow-cljs`, capping both `:build-executor` and Closure `:closure-threads`).

## Steady-State Runtime Workloads (`runtime.bb`)

Run real domain workloads from all three apps (15 scenarios total) in isolated alternating Node processes with exact cross-compiler checksum verification:

- **Athens Research (`:bench` `:advanced`, 0 npm/DOM deps):** `markdown-parse`, `graph-transactions`, `datalog-queries`, `ops-and-schema`, `event-sync-undo`.
- **Logseq (`:bench` `:advanced`, 0 npm/DOM deps):** `datascript-rules`, `malli-sync-mldoc`, `edn-rewrite-pprint`, `i18n-and-domain`, `calc-grammar`.
- **Calva (direct production `:calva-lib` release bundles):** `pretty-print`, `format-text`, `dart2clj`, `parse-forms`, `html2hiccup`.

```sh
# List apps and scenarios without building or launching Node
bb benchmarks/oss-apps/runtime.bb --list

# Fast checksum-parity check across all 3 apps (builds :bench targets + asserts zero external imports)
bb benchmarks/oss-apps/runtime.bb check \
  --work target/oss-apps-work/smoke \
  --light target/light-cljs \
  --scale 0.1

# Paired alternating steady-state run (writes EDN + Markdown reports)
bb benchmarks/oss-apps/runtime.bb run athens logseq calva \
  --work target/oss-apps-work/smoke \
  --light target/light-cljs \
  --out target/oss-apps-work/runtime-results \
  --runs 5 --rounds 5 --warmup 2

# Mock unit tests for the runner (no compiler or Node invoked)
bb benchmarks/oss-apps/runtime-test.bb
```

## Notes & Caveats

- Logseq's port scripts live self-contained under `benchmarks/oss-apps/logseq/port/`.
- Per-app porting adaptations, `shadow-cljs` version constraints, and minor remaining `light-cljs` gaps (e.g., `macroexpand`/`eval` unavailable inside `defmacro`, CJS-only `:default` imports, demand-driven macro-host initialization, explicit `:macro-memory-limit`) are documented in each app's README.
- Six small `light-cljs` fixes landed while bringing up this suite:
  1. `cljs.reader/read-string` now accepts `#=` dispatch when `:default` or `:readers {'= ...}` is supplied (still rejected without a handler and in `clojure.edn/read-string`), fixing Calva's `calva.parse-test/parse-edn-test`.
  2. `:as` / `:as-alias` now accepts valid Clojure symbol aliases containing characters like `>` (e.g., `dart->clj`).
  3. `cljs.test/file-and-line` is now provided in `runtime/libraries/cljs/test.cljs`.
  4. Leading metadata before `(ns ...)` (e.g., `^:cljstyle/ignore`) is now accepted by the compiler and analyzer.
  5. `cljs.reader/{register,deregister}-tag-parser!` now accept string tags (matching upstream CLJS, fixing `tailrecursion.priority-map` in Logseq).
  6. `clojure.set/{subset?,superset?}` now accept any counted/seqable `set1`/`set2` rather than rejecting non-sets (matching upstream CLJS, fixing `datascript.query/check-bound` in Athens and Logseq).
- For unreserved machines, pass `--max-load 1000` to `compare.bb run` and note the recorded 1-minute load range in the generated report.
