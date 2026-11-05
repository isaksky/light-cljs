# Third-party notices

light-cljs is licensed under the Eclipse Public License 2.0 (see [LICENSE](LICENSE)), except
for the material listed here, which keeps its upstream license. Each entry
names the upstream project, its license, the pinned revision, and the files in
this repository that derive from it. When adapting more upstream material, keep
the upstream notice in the file, name the pinned revision, and add the path
here.

## big-boy-pants-js

The engine under `crates/big-boy-pants-js/` was imported with its history from
commit `7a6e6478469ded185d0eb6bc633eaa7ea6f57033`. Its adapted QuickJS sources,
fixtures and generated Unicode/locale data retain their original notices.
The engine's [attribution inventory](crates/big-boy-pants-js/rust/docs/attribution.md)
records the upstream revisions, derived paths and retained license texts.

## ClojureScript

- Upstream: <https://github.com/clojure/clojurescript>, pinned at commit
  `a5e94c988fd0b50ffcff1ce6add12ffbb7839a3e`.
- Copyright (c) Rich Hickey. All rights reserved.
- License: Eclipse Public License 1.0, reproduced in [epl-v10.html](epl-v10.html).
- Files in this repository adapted from ClojureScript are EPL-1.0 and say so in
  a header notice that must not be removed:
  - `src/compiler_sequence_macros.cljs` (bootstrap macros adapted from
    `cljs/core.cljc`)
  - `src/compiler_libraries/clojure/set.cljs`
  - `src/compiler_libraries/clojure/string.cljs`
  - Test fixtures under `tests/fixtures/` whose header carries the ClojureScript
    notice. These hold complete or adapted bodies from the upstream test suite
    (`src/test/cljs/...`), with per-body SHA-256 provenance recorded in the
    fixture files and checked by `tests/provenance.rs`.
  - `tests/reference/generate_core_var_metadata.clj` and the metadata it reads
    from the upstream checkout.
- Compiled programs that use `clojure.string` or `clojure.set` embed JavaScript
  compiled from the EPL-1.0 files above. The rest of the emitted runtime
  (`src/js_runtime.js`) is original EPL-2.0-licensed work.

Some tests additionally read the upstream checkout at run time from the
gitignored `research/clojurescript` directory. Nothing from that checkout is
committed beyond the adapted files listed above.

## Cuerdas

- Upstream: <https://github.com/funcool/cuerdas>, pinned to the Clojars artifact
  `funcool/cuerdas` version `2026.415` used by the Penpot port.
- Copyright (c) Andrey Antukh. License: BSD-2-Clause, reproduced in
  `tests/fixtures/native-reader/cuerdas/core.cljc`.
- That fixture retains `concat`, `interpolate-ffmt` and `ffmt`, with a reduced
  string-repeat helper for the native reader integration test.

## SCI (Small Clojure Interpreter)

- Upstream: <https://github.com/babashka/sci>, pinned at commit
  `5fe89056384418be50d232b4278344cb3a1a526b`.
- Copyright © 2019-2022 Michiel Borkent.
- License: Eclipse Public License 1.0, reproduced in
  `tests/reference/sci/SCI-LICENSE.txt`.
- Files: `tests/fixtures/sci-outcomes.tsv` records assertions adapted from the
  SCI test suite and their observed results, with per-row origins in
  `tests/reference/fixture-origins.tsv`. The detailed attribution, including
  a few assertions that SCI itself took from Clojure's test suite (Copyright (c)
  Rich Hickey, EPL-1.0), is in
  [tests/reference/sci/NOTICE.md](tests/reference/sci/NOTICE.md).

## QuickJS-ng (via rquickjs-sys)

- Upstream: <https://github.com/quickjs-ng/quickjs>, version 0.16.2, as bundled
  by the `rquickjs-sys` 0.14.0 crate and vendored with one engine patch in
  `vendor/rquickjs-sys/` (see `vendor/rquickjs-sys/PATCHES.md`).
- Copyright (c) 2017-2026 Fabrice Bellard, (c) 2017-2024 Charlie Gordon,
  (c) 2023-2026 Ben Noordhuis, (c) 2023-2026 Saúl Ibarra Corretgé.
- License: MIT, reproduced in `vendor/rquickjs-sys/quickjs/LICENSE`.

## rquickjs and rquickjs-sys

- Upstream: <https://github.com/DelSkayn/rquickjs>, version 0.14.0. The
  `rquickjs-sys` crate is vendored in `vendor/rquickjs-sys/`; `rquickjs` is a
  normal Cargo dependency.
- License: MIT.

## mimalloc

- Upstream: <https://github.com/purpleprotocol/mimalloc_rust>, version 0.1.52,
  with `libmimalloc-sys` 0.1.49 and its bundled allocator from
  <https://github.com/microsoft/mimalloc>.
- License: MIT. These are normal Cargo dependencies for the native CLI;
  the library and WebAssembly targets keep their allocator selection.

## rusty_v8 and V8

- Rust bindings: <https://github.com/denoland/rusty_v8>, published crate 152.2.0,
  recorded commit `2768994f664e8a6e3aba27503606c58339136e2a`. Copyright the Deno
  authors. MIT license in `vendor/v8/LICENSE`.
- V8 15.2.124.1: <https://chromium.googlesource.com/v8/v8>. Copyright the V8
  project authors. BSD license and upstream notices in `vendor/v8/LICENSE.v8`.
- Vendored Rust bindings/build files are in `vendor/v8`; corresponding public
  C++ headers are in `vendor/v8-headers/include`. `vendor/v8/engine-budget.patch`
  extends allocator accounting. `vendor/v8/prepare.bb` verifies the published
  source crate and pinned ICU/Rust inputs; `vendor/v8/README.md` records the
  source-build recipe and build-script changes.

## Other Cargo dependencies

Transitive crates are listed in `Cargo.lock` with their own licenses in their
package metadata. `cargo tree` or `cargo about` can produce a full report.
