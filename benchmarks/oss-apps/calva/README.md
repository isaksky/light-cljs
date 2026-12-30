# Calva (`BetterThanTomorrow/calva`)

Pinned head-to-head comparison harness for `light-cljs` vs `shadow-cljs` `3.5.15` on Calva's `:calva-lib` library bundle and `:test` Node suite.

## Pinned Inputs

- **Upstream repo:** `BetterThanTomorrow/calva`
- **Commit:** `7f76c2358527cd30afc1516f4d8ad155e4b38da3` (tarball SHA-256 in [`inputs.edn`](inputs.edn))
- **`dartclojure` immutable pin:** Instead of floating `0.2.23-SNAPSHOT`, both compilers consume the exact timestamped Clojars artifact `dartclojure-0.2.23-20230930.231403-1.jar` (`c222658518fd62be52c4c9d34e05082b486851aad626c99a77b38b1d80c573fd`), extracted to `shadow/vendor/dartclojure` (`:local/root`) and `light/vendor/org.clojars.liverm0r--dartclojure`.
- **ClojureScript source extraction (light-cljs only):** `org.clojure/clojurescript` `1.12.145` supplies `cljs.spec.alpha`, `cljs.spec.gen.alpha`, and `cljs.tagged-literals` (required by `zprint.spec` and `edamame`).
- **Runtime npm packages (13 pinned versions matching `package-lock.json`):** `@codemirror/autocomplete` (`6.20.4`), `@codemirror/commands` (`6.11.1`), `@codemirror/language` (`6.13.1`), `@codemirror/search` (`6.7.2`), `@codemirror/state` (`6.7.6`), `@codemirror/view` (`6.43.15`), `acorn` (`8.15.0`), `jsonc-parser` (`3.3.1`), `parinfer` (`3.12.0`), `posthtml-parser` (`0.13.2`), `strip-ansi` (`7.2.0`), `vscode-oniguruma` (`2.0.1`), `vscode-textmate` (`9.3.2`). Installed into `CACHE/npm` during `--fetch` and symlinked as `node_modules` into both `DEST/light/` and `DEST/shadow/`.

## Fairness Matrix

| Dimension | `light-cljs` | `shadow-cljs` (`3.5.15`) |
| --- | --- | --- |
| Primary build | `:calva-lib` (`:target :esm`, `out/release/calva.repl.input.evaluate.js`) | `:calva-lib` (`:target :node-library`, `out/release/cljs-lib.js`) |
| Named exports | Exact 76 exports from upstream `shadow-cljs.edn` | Exact 76 exports from upstream `shadow-cljs.edn` |
| Bundle count | 1 JS file | 1 JS file |
| Source maps | `false` | `false` |
| External JS | External ESM `import` (`acorn`, `jsonc-parser`, `parinfer`, `posthtml-parser`, `vscode-oniguruma`, `vscode-textmate`, Node builtins) | External CJS `require` (same packages and Node builtins) |
| Asserts | Elided (release default) | Elided (release default) |
| Pseudo-names | `false` | `false` |
| Macro memory limit | Default 64 MiB for both targets | JVM `-Xmx4g` |
| Test build | `:test` (`:target :node-test`, `out/test/light-cljs.test-runner.js`, `:closure-defines {calva.trail/enabled? false}` under `:release`) | `:test` (`:target :node-test`, `out/test/cljs-lib-tests.js`, `:closure-defines {calva.trail/enabled? false}`) |
| Dev build | `compile calva-lib` (`out/dev/`, 482 files including source maps) | `compile calva-lib` (`out/dev/cljs-lib.js`, loader stub + `.shadow-cljs` build dir) |
| `sci` & `cljs.spec.alpha` | Faithfully ported (not stubbed) | Included from Maven deps |
| JVM-only deps omitted on light | `tools.cli`, `diffutils`, `text-diff`, `sci.impl.reflector`, `sci.impl.types`, `resources-optimizer-maven-plugin` | Resolved via Maven (unused at runtime) |

## Porting Summary (`stage.bb` + `shims/`)

- **`shadow/`:** Unmodified upstream `src/cljs-lib/`, vendored immutable `dartclojure` `:local/root`, `deps.edn` standardized on `thheller/shadow-cljs` `3.5.15` with `:aliases {:shadow {:extra-deps {tortue/spy ... nubank/matcher-combinators ... no.cjohansen/lookup ...} :jvm-opts ["-Xmx4g"] :main-opts ["-m" "shadow.cljs.devtools.cli"]}}`.
- **`light/overrides/` (`.lcljs` overrides; upstream `src/cljs-lib/` stays unmodified):**
  - `shims/calva_port/reader_buffer.lcljs`, `shims/calva_port/reader_format.lcljs`, `shims/resolver.inc` (adapted from `../logseq/port/validation/`).
  - `calva/repl/webview/copy_button.lcljs` (`:refer-macros` -> `:refer`).
  - Test files using `cljs.test` `:refer-macros` / `:include-macros` rewritten to plain `:refer`.
  - `calva/repl/webview/{core,sidebar}.lcljs` and `core_test.lcljs` (`(js/require "crypto")` -> `["crypto" :default node-crypto]` for ESM compatibility while keeping `randomUUID` monkey-patchable in tests).
  - Workarounds for remaining `light-cljs` gaps listed below: `calva/fmt/inferer.lcljs` & `calva/repl/input/highlighting.lcljs` (`:default` imports for CJS-only UMD packages).
- **`light/vendor/` (in-place patches to `.cljc` files so two-file loading never re-reads unpatched `.cljc` clauses):**
  - `org.clojure/tools.reader` `1.6.0` (`.lcljs` overrides): drop `:require-macros`, `goog.string`/`goog.array` replacements, `reader_types.clj` macros merged.
  - `rewrite-clj` `1.3.59`: `StringBuffer` -> `reader-buffer`, `goog.string.format` -> `reader-format`, drop `:require-macros`/`:include-macros`, expose `node/whitespace` macros under `:lcljs`.
  - `dev.weavejester/cljfmt` `0.16.4`: drop `:require-macros` and inline 5 static EDN resource maps quoted (`'`).
  - `borkdude/edamame` `1.3.22`: drop `:require-macros`, `StringBuffer` -> `reader-buffer`, `deftime` `#?(:lcljs true ...)`.
  - `org.babashka/sci` `0.8.40`: drop `:require-macros`, `StringBuffer` -> `reader-buffer`, `gobj/set` -> `aset`, guard `cljs.analyzer.api/resolve` nil in `copy_vars.cljc` and `cljs.cljc`, replace unused `cljs.analyzer.api/ns-publics` in `core.cljc`'s `copy-ns` macro with `{}`.
  - `zprint` `1.2.9`: strip `:require-macros`, require `zprint.macros` / `zprint.smacros` under `:lcljs`.
  - `cljs.spec.alpha`, `cljs.spec.gen.alpha`, `cljs.tagged-literals`: extracted from pinned `clojurescript` `1.12.145`.
  - `better-cond` `2.1.4`: drop `clojure.core.specs.alpha` / `clojure.spec.alpha` macro-arg specs and expand `defnc`/`defnc-` directly.
  - `instaparse` `1.4.12`: normalize CRLF, convert `macros.clj` -> `macros.cljc`, merge `:require` clauses, expose `defparser`/`precompile-cljs-grammar`/`PRINT`/`success` under `:lcljs`, extract raw regexp patterns via `.-source` (stripping `add-beginning-constraint`'s leading `^`) in `defparser`/`precompile-cljs-grammar`, replace `goog.i18n.uChar` with `codePointAt`/`String.fromCodePoint`.
  - `dartclojure` (`0.2.23-20230930.231403-1`): drop `:require-macros`, provide the pinned `widget-parser.bnf` text through `dumch.util/inline-resource`.
  - `vvvvalvalval/supdate` `0.2.3`: drop `:require-macros`.
  - `camel-snake-kebab` `0.4.3`: drop `:require-macros`, add `:lcljs` 4-entry converter lookup table matching `../logseq/port/namespaces.bb`.
  - `no.cjohansen/replicant` `2026.07.1`: strip `:require-macros`, provide `with-dev-key` identity macro in `replicant/env.cljc`.
  - `com.lambdaisland/garden` `1.10.609`: replace `goog.string.format`, strip `:require-macros`, expose macros under `:lcljs`, remove redundant `macroexpand` calls in `garden.selectors`.
  - `tortue/spy` `2.15.0`: merge `spy/test/cljs.clj` `assert-expr` methods into `spy/core.cljc`, require `cljs.test` and expose `spy/test.cljc` macros under `:lcljs`.
  - `nubank/matcher-combinators` `3.9.1`: omit `goog.Uri` protocol branch under `:lcljs`, replace `:refer-macros` with `:refer`.

## Commands

```sh
# Fetch and stage (first run)
bb benchmarks/oss-apps/calva/stage.bb target/oss-apps-work/calva/cache target/oss-apps-work/calva/stage --fetch

# Offline restage
bb benchmarks/oss-apps/calva/stage.bb target/oss-apps-work/calva/cache target/oss-apps-work/calva/stage

# shadow-cljs
(cd target/oss-apps-work/calva/stage/shadow && clojure -M:shadow release calva-lib)
(cd target/oss-apps-work/calva/stage/shadow && clojure -M:shadow release test && node out/test/cljs-lib-tests.js)

# light-cljs
(cd target/oss-apps-work/calva/stage/light && /path/to/target/light-cljs release calva-lib --no-cache --stats)
(cd target/oss-apps-work/calva/stage/light && /path/to/target/light-cljs release test --stats && node out/test/light-cljs.test-runner.js)
```

## Parser initialization and timing

The order of macro expansion matters in `dumch.parse`. Instaparse’s `defparser` precompiles a literal grammar, but the upstream call passes `(inline-resource "widget-parser.bnf")`. Both compilers therefore expand `defparser` first and emit a call to `instaparse.core/parser` with the embedded text. Replacing the nested call with a string during staging would make only Light build the parser in its macro VM. Keep the macro boundary when updating this port.

Both libraries initialize the parser on module load. Build timings exclude this work, as do the steady-state workloads below. Measure the first ESM import or CommonJS require in fresh Node processes separately to compare startup. The test target runs 509 tests with 2,161 assertions on both compilers.

Restage an existing checkout before comparing builds. A directory staged by the older port still has a literal grammar even after rebuilding the compiler. With the shared suite cache populated, run the following from the light-cljs root.

```sh
work=target/oss-apps-work/calva-comparison
bb benchmarks/oss-apps/compare.bb stage calva --cache target/oss-apps-work/suite-cache --work "$work"
bb benchmarks/oss-apps/compare.bb run calva --work "$work" --light target/light-cljs \
  --mode both --jobs 12 --runs 3 --stats --verify-tests --warm-jvm 2 --out "$work/builds"
bb benchmarks/oss-apps/runtime.bb run calva --work "$work" --light target/light-cljs \
  --jobs 12 --runs 5 --rounds 5 --warmup 2 --scale 1 --gate --out "$work/runtime"
```

## Steady-State Runtime Workloads

[`bench.mjs`](bench.mjs) executes five deterministic, CLJS-heavy workloads against either the `light-cljs` ESM release bundle or the `shadow-cljs` CJS release bundle, validating SHA-256 output checksums across every iteration and round and emitting a single `__OSS_BENCH_JSON__ ` line:

| Scenario | Exported API | Base Iters (`scale=1.0`) | Libraries Exercised |
| --- | --- | --- | --- |
| `pretty-print` | `prettyPrint` (with `;!zprint` directives) | `3` | `zprint`, `rewrite-clj`, `cljs.spec.alpha`, `sci`, `edamame` |
| `format-text` | `formatText` + `jsify` | `4` | `cljfmt`, `rewrite-clj`, `cljs.tools.reader` |
| `dart2clj` | `dart2clj` | `2` | `instaparse` (GLL), `dartclojure`, `better-cond`, `rewrite-clj`, `zprint` |
| `parse-forms` | `parseForms` | `100` | `cljs.tools.reader`, `clj->js` |
| `html2hiccup` | `html2hiccup` | `6` | `posthtml-parser`, `cljify`, `camel-snake-kebab`, `zprint` |

```sh
# Fast smoke / parity check (override warmup, rounds, scale, or scenarios via OSS_BENCH_OPTS or CLI flags)
OSS_BENCH_OPTS='{"warmup":1,"rounds":1,"scale":0.1}' \
  node benchmarks/oss-apps/calva/bench.mjs \
  --target light \
  --bundle target/oss-apps-work/smoke/calva/light/out/release/calva.repl.input.evaluate.js

OSS_BENCH_OPTS='{"warmup":1,"rounds":1,"scale":0.1}' \
  node benchmarks/oss-apps/calva/bench.mjs \
  --target shadow \
  --bundle target/oss-apps-work/smoke/calva/shadow/out/release/cljs-lib.js
```

## Leaf Edit (`:leaf-file` / `:leaf-edit`)

Both compilers edit `src/cljs-lib/src/calva/repl/webview/greeting.cljs`. The edit appends ` [%d]` to the heading in a nested data literal. It reaches the webview panel and sidebar exports and survives advanced dead-code elimination. Check that the edited heading is present in the bundle and that unrelated macro users stay cached.

## Known `light-cljs` Gaps (Remaining)

Fixed during suite bring-up: `cljs.reader/read-string` `#=` dispatch with `:default`/`:readers`, `:as` aliases containing `>` (e.g. `dart->clj`), and `cljs.test/file-and-line`.

Remaining workarounds / config requirements:

1. **`macroexpand` inside `defmacro` unavailable (worked around in `garden/selectors.cljc`):**
   ```sh
   target/light-cljs -e '(defmacro foo [x] `(inc ~x)) (defmacro bar [x] (macroexpand `(foo ~x))) (println (bar 1))'
   # Error: macroexpand service is not installed
   ```
2. **`eval` inside `defmacro` unavailable (worked around in `camel_snake_kebab/internals/macros.cljc`, matching `../logseq/port/namespaces.bb`):**
   ```sh
   target/light-cljs -e '(defmacro m [] (eval (list (quote +) 1 2))) (println (m))'
   # Error: compiler eval service is not installed
   ```
3. **ESM named imports emitted for CJS-only UMD packages (`parinfer`, `vscode-oniguruma`, `vscode-textmate`):** Using `["parinfer" :as parinfer]` + `(parinfer/indentMode ...)` emits `import { indentMode as ... } from "parinfer"`, which Node ESM rejects with `SyntaxError: The requested module 'parinfer' does not provide an export named 'indentMode'`. Worked around via `["..." :default ...]` in `calva/fmt/inferer.lcljs` and `calva/repl/input/highlighting.lcljs`.
