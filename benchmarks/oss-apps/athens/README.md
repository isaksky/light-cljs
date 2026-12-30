# Athens Research (`light-cljs` vs `shadow-cljs`)

Pinned browser `:app` staging for fair comparison between `light-cljs` and `shadow-cljs 3.5.15`.

## Pinned Target

- Repository: `athensresearch/athens`
- Commit: `b463a97a0d28cbc0a29bec55feebcbe54c20de54`
- Tarball SHA-256: `47676bd2d5aebafa648dd35d45f42bf7211c3bd1c430bcd7e8a2d73779ec79fb`
- License: Eclipse Public License 1.0 (`LICENSE`)
- Build scope: single browser bundle matching upstream `:app` (`:init-fn athens.core/init`). Excluded: `:renderer`, `:main` (Electron), `:karma-test`, and JVM backend code (`src/clj/`, Fluree, Clerk, Ring, Logback).
- Unit tests: Athens's pure `.cljc` tests use `clojure.test`/`cljs.test` alongside packages requiring npm installation (`transit-js`, `@js-joda/core`), so no `:test-build` is configured.

## Commands

```sh
# 1. Fetch pinned archives (SHA-256 verified) and warm shadow-cljs deps
bb benchmarks/oss-apps/athens/stage.bb \
  target/oss-apps-work/athens/cache \
  target/oss-apps-work/athens/stage \
  --fetch

# Offline restage (fresh DEST; refuses to overwrite)
bb benchmarks/oss-apps/athens/stage.bb \
  target/oss-apps-work/athens/cache \
  target/oss-apps-work/athens/stage-2

# 2. Release & dev builds (light-cljs)
(cd target/oss-apps-work/athens/stage/light && "$PWD/../../../../light-cljs" release app --no-cache --stats)
(cd target/oss-apps-work/athens/stage/light && "$PWD/../../../../light-cljs" release app --stats)
(cd target/oss-apps-work/athens/stage/light && "$PWD/../../../../light-cljs" compile app --stats)

# 3. Release & dev builds (shadow-cljs 3.5.15)
(cd target/oss-apps-work/athens/stage/shadow && clojure -M:shadow release app)
(cd target/oss-apps-work/athens/stage/shadow && clojure -M:shadow compile app)
```

## Fairness Matrix

| Dimension | `light-cljs` | `shadow-cljs 3.5.15` |
| --- | --- | --- |
| Target / module | `:esm`, single module `athens.core.js` (`athens.core/init`) | `:browser`, single module `app.js` (`athens.core/init`) |
| Release source maps | `false` | `false` |
| `:pseudo-names` | `false` | `false` |
| `:elide-asserts` (release) | `true` (default) | `true` (default) |
| Tracing stub (release) | `shims/day8/re_frame/tracing.lcljs` (`fn-traced` -> `fn`) | `:ns-aliases {day8.re-frame.tracing day8.re-frame.tracing-stubs}` |
| Tracing define (release) | `re-frame.trace/trace-enabled? false` (under `:release`) | `re-frame.trace.trace-enabled? false` (under `:release`) |
| Dev preloads / hooks | none | none (`devtools.preload`, `re-frame-10x`, hooks stripped) |
| `/components/*` TS/TSX (37) | external ESM imports | empty ES module stubs in `shadow/src/gen/components/` |
| Local JS (`theme.js`, `spacing.js`, `timeAgo.js`, ~25 KB) | external ESM imports (`/theme/theme`, `/timeAgo.js`) | compiled from `shadow/src/js/` |
| `transit-js` | external ESM import via `athens_port.transit-host` | bundled from `com.cognitect/transit-js` JAR |
| JS verification | Node `vm.SourceTextModule` (`:verify-js :esm`) | `node --check` (`:verify-js :script`) |

`shadow/deps.edn` omits upstream `org.clojure/clojure 1.11.1` and `org.clojure/clojurescript 1.11.60` pins because `shadow-cljs 3.5.15` requires `cljs.analyzer/elide-to-string?` from ClojureScript 1.12.x (`1.12.145`) and Clojure `1.12.7`.

## Porting Summary (`stage.bb` + `shims/`)

- **`shims/goog/`**: minimal JS/DOM shims for `goog.object`, `goog.dom`, `goog.dom.selection` (incl. `getEndPoints`), `goog.events`, `goog.events.KeyCodes` (incl. `isCharacterKey`), `goog.functions`, `goog.async.nextTick`, `goog.crypt.base64`, `goog.array`, `goog.string`, `goog.string.format`, `goog.i18n.uChar` (incl. `getCodePointAround`), `goog.userAgent` (incl. `getUserAgentString`), `goog.Uri`, `goog.Uri.QueryData`, `goog.date.Date`, `goog.date.UtcDateTime`, `goog.net.{ErrorCode,EventType,XhrIo,Jsonp}`.
- **`shims/day8/re_frame/tracing.lcljs`**: pass-through stub matching `day8.re-frame.tracing-stubs`; `vendor/day8.re-frame--tracing` is removed so `tracing.cljc` is not paired as a compile-time half pulling in `debux`.
- **`shims/cljs/core/match.lcljs`**: compact match expander adapted from `../logseq/port/ui/match.lcljs`, extended with multi-element vector inputs, quoted symbols, and scalar literals for `posh.lib.q-analyze`.
- **`shims/athens_port/`**: `db_interop.cljs` (`uid`, `export-symbol!`, `defaultCompare`), `transit_host.cljs` (external `"transit-js"` adapter), `reader_buffer.cljs`, `spec_resolver.inc`, and `async/` (`core.async` `go` expander extended with `condp` and `..`).
- **`shims/com/cognitect/transit/types.lcljs`**: exposes `UUID` and `TaggedValue` from `athens-port.transit-host`.
- **Automated transforms in `stage.bb`**:
  - Normalizes `:require-macros`, `:use-macros`, `:refer-macros`, and `:include-macros` across `app/` and `vendor/`, merging repeated `:refer` clauses (e.g., `datascript.pull-api`).
  - Copies `.clj` macro companions to `.cljc` (excluding JVM-only runtime files `re_frame/interop.clj`, `persistent_sorted_set.clj`, `datascript/transit.clj`).
  - Rewrites bare `react` / `react-dom` requires in `reagent` to string requires, replaces `goog/typeOf`, `goog/getUid`, `goog/DEBUG`, `goog/exportSymbol`.
  - Ports `core.async 1.9.865`, `cljs.spec.alpha` / `cljs.spec.gen.alpha` (from `clojurescript 1.12.145`), `datascript 1.3.10`, `persistent-sorted-set 0.1.4`, `specter 1.1.3` (breaking `navs -> specter` cycle and exposing `:lcljs` macros without JVM inline-cache helpers), `instaparse 1.4.10`, `re-frame` / `macrovich 0.2.1`, `tick 0.5.0-RC5`, `posh 0.5.8`, `spec-tools 0.10.5` / `reitit-spec 0.5.13`, `tools.reader 1.6.0`, `flatland/ordered 1.15.10`, `cljs.java-time 0.1.16`, `component 1.0.0` (`type->str`).
  - Ties `clojure.core.specs.alpha` top-level `s/def` calls to a `defonce initialized?` referenced from `athens.macros/defn-args-xform` and aligns `:fn-name` / `:fn-tail` / `:param-list` keys with `0.4.74` (workaround for demand-driven macro-host execution skipping unreferenced top-level side effects).

## Observed `light-cljs` Gap (Worked Around in Staging)

1. **Unreferenced top-level side effects in macro-host dependencies**: A `.cljc` dependency whose top-level forms register into an atom (like `clojure.core.specs.alpha`'s `(s/def ...)`) is not evaluated when a macro calls into another namespace reading that atom, unless tied to a `def` transitively referenced by the macro.

*(Leading metadata before `(ns ...)` such as `^:cljstyle/ignore` is now supported directly by `light-cljs`.)*

## Leaf Edit (`:leaf-file` / `:leaf-edit`)

- `light/`: `app/src/cljs/athens/views/app_toolbar.cljs`
- `shadow/`: `src/cljs/athens/views/app_toolbar.cljs`
- Edit: `:home "Daily Notes"` -> `:home "Daily Notes [%d]"` (verified live in both release bundles after `:advanced` DCE).

## Steady-State Runtime Workloads (`:bench`)

Shared pure-Node runtime harness in `bench/athens/bench.cljs` (`athens.bench/main`), staged identically into both `light/` and `shadow/` with zero npm imports and zero DOM shims.

- **`light-cljs` build**: `:target :esm`, `:output-dir "out/bench"`, `:modules {:main {:init-fn athens.bench/main}}` -> `out/bench/athens.bench.js` (release defaults: `:elide-asserts true`, no source maps).
- **`shadow-cljs` build**: `:target :node-script`, `:main athens.bench/main`, `:output-to "out/bench/athens-bench.js"`, `:compiler-options {:optimizations :advanced :externs ["datascript/externs.js"] :source-map false :pseudo-names false :elide-asserts true}`.
- **Protocol**: Reads `OSS_BENCH_OPTS` JSON (`warmup`, `rounds`, `scale`, optional `scenarios`), times with `process.hrtime.bigint()`, verifies a deterministic 32-bit FNV-1a checksum across all rounds (throwing on divergence), and prints one `__OSS_BENCH_JSON__ {...}` line to stdout.
- **Scenarios** (5):
  1. `markdown-parse` (`baseIters = 2`): `athens.parser/{parse-to-ast,structure-parse-to-ast}`, `athens.common-db/string->lookup-refs`, and `athens.patterns/{contains-unlinked?,replace-roam-date,split-on}` over a 48-block Athens Flavoured Markdown corpus.
  2. `graph-transactions` (`baseIters = 1`): builds and mutates a ~324-block DataScript graph (`d/empty-db` + `v1/v2/v3-schema` via `d/with`), exercising `resolver.position/{add-child,add-property,move-child-within,remove-child}`, `resolver.order/reorder`, `common-db/{retract-uid-recursively-tx,linkmaker,orderkeeper}`.
  3. `datalog-queries` (`baseIters = 3`): queries a pre-built 456-block DataScript DB with `common-db/{get-all-pages,get-page-document,get-internal-representation,get-linked-refs-by-page-title,orphan-block-uids,same-parent?,get-parent-eids,get-block-document}`, case-insensitive `:aevt :block/string` search, unlinked-ref scan, and graph degree aggregation.
  4. `ops-and-schema` (`baseIters = 10`): constructs composite/atomic ops via `common-events.graph.ops/{build-page-new-op,build-block-new-op,build-block-save-op,build-block-split-op,build-block-remove-merge-op,build-page-rename-op,extract-atomics,structural-diff}` and validates valid/invalid ops and events via Malli (`graph.schema/{valid-atomic-op?,explain-atomic-op}`, `common-events.schema/valid-event?`).
  5. `event-sync-undo` (`baseIters = 75`): exercises `event-sync.core/{create-state,add,remove,log,stage-log}` across `[:in-memory :local-storage :server]` and `athens.undo/{reset,push-undo,pop-undo,push-redo,pop-redo,remove}` over `flatland.ordered.map`.

```sh
# Build and smoke-verify both :bench bundles
(cd DEST/light && /path/to/light-cljs release bench --no-cache)
(cd DEST/shadow && clojure -M:shadow release bench)
OSS_BENCH_OPTS='{"warmup":1,"rounds":1,"scale":0.1}' node DEST/light/out/bench/athens.bench.js
OSS_BENCH_OPTS='{"warmup":1,"rounds":1,"scale":0.1}' node DEST/shadow/out/bench/athens-bench.js
```
