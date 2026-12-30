# Logseq (`logseq/logseq`) — `light-cljs` vs `shadow-cljs`

Prepares the pinned Logseq browser frontend (`:app`) for single-bundle `light-cljs` vs `shadow-cljs` comparison using the self-contained port scripts under `port/`.

## Staging

```sh
bb benchmarks/oss-apps/logseq/stage.bb CACHE DEST [--fetch]
```

- Offline by default; `--fetch` downloads missing pinned archives into `CACHE` (verifying SHA-256) and warms `shadow-cljs` dependencies via `clojure -P -M:shadow` in `DEST/shadow`.
- Refuses to overwrite an existing `DEST` (stages into a sibling temp directory and atomically moves it into `DEST`).
- Locates `clojurescript-1.12.134.jar` (SHA-256 `d019b73177e4805748f4ee995c4cfcd14ebf28bff685a84059813fbe4e8c878f`) in `CACHE/`, falling back to `~/.m2/repository/org/clojure/clojurescript/1.12.134/clojurescript-1.12.134.jar` (copied and verified into `CACHE/`), or downloading from Maven Central when `--fetch` is set.
- Runs `port/stage.bb` for `DEST/light/` (`logseq/logseq` commit `fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988`, tarball SHA-256 `b4fde2082ebac6645373bf5a786bcd4d9538f60ebcaf809419fc9f1891fb97c0`, 51 pinned library archives).

## Commands

```sh
# light-cljs (in DEST/light)
/path/to/light-cljs release app --no-cache --stats   # clean uncached release -> out/release/frontend.extensions.code.js
/path/to/light-cljs release app --stats              # populate / warm / incremental release
/path/to/light-cljs compile app --no-cache --stats   # dev -> out/dev/

# shadow-cljs (in DEST/shadow)
clojure -M:shadow release app                        # release -> out/release/main.js (+ out/external.js)
clojure -M:shadow compile app                        # dev -> out/dev/main.js + cljs-runtime/ (+ out/external.js)
```

## Fairness Matrix

| Setting | `light-cljs` (`DEST/light`) | `shadow-cljs` (`DEST/shadow`) |
|---|---|---|
| Compiler / deps | Prebuilt `light-cljs`, 51 pinned archives via `port/stage.bb` | `thheller/shadow-cljs 3.5.15`, upstream `deps.edn` (ClojureScript `1.12.134`, Closure Compiler `v20261021`) |
| Module graph | Single `:main` bundle (`:init-fn frontend.core/init :entries [frontend.extensions.code]`) | Single `:main` bundle (`:init-fn frontend.core/init :entries [frontend.extensions.code]`) |
| Release output | 1 ESM file (`out/release/frontend.extensions.code.js`, plus `chunks.json`) | 1 script file (`out/release/main.js`, plus `manifest.edn` and `out/external.js`) |
| Local CLJS runtime namespaces | 394 | 394 (plus 3 inlined local JS files; see caveats) |
| Source maps (release) | None | None (`:source-map false`) |
| Source maps (dev) | Emitted (`.js.map` alongside unit `.js` files) | None (`:source-map false`) |
| Asserts (release) | Elided (release default `:elide-asserts true`) | Elided (release default) |
| Pseudo names | `false` | `false` |
| External JS | External (no npm install / bundling / CSS) | `:js-provider :external`, `:external-index "out/external.js"`, `:external-index-format :esm`, `:ignore-asset-requires true` |
| Memory limit | `:macro-memory-limit 536870912` (512 MiB) | JVM `-Xmx4g` |
| Leaf edit | `app/src/main/frontend/core.cljs` (`Welcome to Logseq!` -> `Welcome to Logseq! [%d]`) | `src/main/frontend/core.cljs` (`Welcome to Logseq!` -> `Welcome to Logseq! [%d]`) |

## Static Defines

Both builds pin identical static values for shared defines:

- `logseq.common.version/BUILD_TIME` `"2026-12-22T13:00:15Z"`
- `logseq.common.version/REVISION` `"fa4ec18f5647fafaa75709f6d9c6fc12eb1d5988"`
- `lambdaisland.glogi.console/colorize` `"false"`
- `lambdaisland.glogi.console/timestamp` `"true"`
- `frontend.config/ENABLE-PLUGINS` `true`
- `frontend.config/ENABLE-DB-SYNC-LOCAL` `false`

Mode-specific parity defines:

- `light-cljs` places `:closure-defines` **only** inside `:release` (dev mode rejects `:closure-defines`) and adds `frontend.util/DEBUG false` and `io.factorhouse.hsx.core/DEBUG false` to match Closure's release `goog.DEBUG = false`. In dev mode, both default to `true`, matching Closure's dev `goog.DEBUG = true`.
- `shadow-cljs` adds `goog.debug.LOGGING_ENABLED true` (matching upstream `shadow-cljs.edn` and `light-cljs`'s retention of `lambdaisland.glogi` runtime guards).
- Upstream `#shadow/env` defines `frontend.modules.instrumentation.sentry/SENTRY-DSN` and `frontend.modules.instrumentation.posthog/POSTHOG-TOKEN` are omitted so both default to `""`.

## Port Layout (`port/`)

- Pairs the self-contained `light-cljs` port (`port/stage.bb`, `port/namespaces.bb`, `port/ui/`, `port/validation/`) with a matched `shadow-cljs 3.5.15` checkout (`DEST/shadow`) and `manifest.edn`.
- Leaves `:elide-asserts` at the release default (`true`) instead of passing `--no-elide-asserts`.
- Uses `light-cljs.edn` (`release app` / `compile app`) with `:closure-defines` under `:release` (including `frontend.util/DEBUG false` and `io.factorhouse.hsx.core/DEBUG false`) and `:macro-memory-limit 536870912`.
- Keeps `light.lazy/loadable` in `lazy_editor.cljs` untouched — no patch is needed because `frontend.extensions.code` is in `:main :entries`, so `light-cljs release app` already folds everything into 1 chunk.

## Staging Edits & Caveats

- `DEST/shadow/src/main/frontend/extensions/calc.cljc`: rewrites `[bignumber.js :as bn]` to `["bignumber.js" :as bn]` so `shadow-cljs` resolves it under `:js-provider :external` without `node_modules`.
- Upstream `deps/db-sync/deps.edn` uses `../../resources`, producing a harmless Clojure CLI deprecation warning on `clojure -P` / `-M:shadow`.
- `shadow-cljs` inlines 3 local JS files required via leading `/` paths (`frontend/exif.js`, `frontend/selection.js`, `frontend/utils.js`), giving 1,060 manifest sources (397 matching `(frontend|logseq|electron).*`); `light-cljs` keeps those external (669 namespaces, 394 local CLJS runtime namespaces — identical set to `shadow-cljs`).
- Five `goog.DEBUG` sites not rewritten by `port/stage.bb` (`frontend.config/dev?`, `frontend.state`, `frontend.common.thread-api`, `frontend.db.transact`, `logseq.shui.util/dev?`) remain runtime `goog.DEBUG` lookups in `light-cljs`.
- `shadow-cljs` release emits 42 warnings (Closure `@nocollapse` and `:infer-warning`), and dev emits 27 `:infer-warning` warnings; both exit `0`.
- `shadow-cljs` unchanged warm `release app` produced a slightly different SHA-256 than clean `release app` in smoke testing (7,081,071 vs 7,082,265 bytes), while `light-cljs` produced identical SHA-256s across clean, populate, and warm unchanged runs.
- `frontend.core` carries `{:dev/always true}` metadata (relevant to watch/reload, not release DCE). `display-welcome-message` is reachable from `frontend.core/init` -> `start`, so the leaf edit (`Welcome to Logseq! [42]`) survives `:advanced` DCE in both compilers.

## Steady-State Runtime Workloads (`:bench`)

Both staged trees include a shared pure-Node `:bench` build (`logseq-bench.core/main` from `bench/logseq_bench/core.cljs`, zero external npm imports or DOM shims) compiled with full release optimizations (`:target :esm` on `light-cljs` -> `out/bench/logseq-bench.core.js`; `:target :node-script` with explicit `:optimizations :advanced` on `shadow-cljs` -> `out/bench/logseq-bench.js`):

```sh
# light-cljs (in DEST/light)
/path/to/light-cljs release bench --no-cache
OSS_BENCH_OPTS='{"warmup":2,"rounds":5,"scale":1.0}' node out/bench/logseq-bench.core.js

# shadow-cljs (in DEST/shadow)
clojure -M:shadow release bench
OSS_BENCH_OPTS='{"warmup":2,"rounds":5,"scale":1.0}' node out/bench/logseq-bench.js
```

Scenarios (verified with deterministic FNV-1a canonical checksums):

1. `datascript-rules` (`baseIters = 3`): builds a multi-page hierarchical DataScript DB using `logseq.db.frontend.schema`, `logseq.clj-fractional-indexing`, `logseq.common.uuid`, and `logseq.db.frontend.db-ident`, applies incremental updates/retractions, runs Logseq's `logseq.db.frontend.rules/db-query-dsl-rules` queries (`:task`, `:priority`, `:between`, `:has-ref`, `:block-content`, `:tags`, `:scalar-property-with-default`, `:alias`, `:page`), deep `d/pull-many`, and `:avet` `d/datoms` scans.
2. `malli-sync-mldoc` (`baseIters = 120`): exercises `logseq.db-sync.malli-schema` WS & HTTP coercers, `logseq.graph-parser.schema.mldoc/block-ast-with-pos-coll-schema`, `frontend.schema.handler.common-config/Config-edn`, `frontend.schema.handler.plugin-config/Plugins-edn`, and `malli.error/humanize` over valid and invalid payloads/ASTs.
3. `edn-rewrite-pprint` (`baseIters = 8`): parses a commented Logseq `config.edn` template via `borkdude.rewrite-edn`, applies comment-preserving edits (`assoc`, `assoc-in`, `update-in`, `dissoc`), validates `sexpr` against `Config-edn`, cross-parses with `edamame.core` and `cljs.tools.reader.edn`, and pretty-prints canonically via `fipp.edn/pprint`.
4. `i18n-and-domain` (`baseIters = 50`): builds `tongue.core/build-translate` across all 25 `frontend.dicts/dicts` locales and translates/interpolates keys, plus runs `logseq.common.plural`, `logseq.common.path`, `logseq.common.config`, `logseq.common.graph-registry`, `logseq.common.util.macro`, `frontend.common.reaction`, and `frontend.common.cache` (LRU eviction on `cljs.cache` + `tailrecursion.priority-map`).
5. `calc-grammar` (`baseIters = 6`): compiles Logseq's embedded `calc.bnf` grammar once with `instaparse.core/parser`, parses nested arithmetic, trig, factorial, mixed-number, hex/oct/bin, scientific, assignment, and directive expressions, and evaluates parse trees with `instaparse.transform/transform` on JS numbers.
