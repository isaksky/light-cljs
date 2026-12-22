# Third-party notices

light-cljs is licensed under the Eclipse Public License 2.0 (see [LICENSE](LICENSE)), except
for the material listed here, which keeps its upstream license. Each entry
names the upstream project, its license, the pinned revision, and the files in
this repository that derive from it. When adapting more upstream material, keep
the upstream notice in the file, name the pinned revision, and add the path
here.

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
  - `src/compiler_libraries/clojure/data.cljs` (from
    `src/main/cljs/clojure/data.cljs`, by Stuart Halloway)
  - `src/compiler_libraries/clojure/zip.cljs` (from
    `src/main/cljs/clojure/zip.cljs`)
  - `src/compiler_libraries/clojure/string.cljs`
  - `src/compiler_libraries/cljs/test.cljs` (from `src/main/cljs/cljs/test.cljs`
    and `src/main/cljs/cljs/test.cljc`, by Stuart Sierra with contributions
    by Chas Emerick, Allen Rohner, Stuart Halloway, David Nolen and Leon
    Grapenthin)
  - `src/compiler_libraries/cljs/pprint.cljs` (from
    `src/main/cljs/cljs/pprint.cljs` and `src/main/cljs/cljs/pprint.cljc`)
  - `src/compiler_libraries/clojure/core/protocols.cljs` (from
    `src/main/cljs/clojure/core/protocols.cljs`)
  - `src/compiler_libraries/clojure/datafy.cljs` (from
    `src/main/cljs/clojure/datafy.cljs`)
  - `src/compiler_libraries/cljs/math.cljs` (from
    `src/main/cljs/cljs/math.cljs`, by Paula Gearon; verbatim with the EPL-1.0
    header notice prepended)
  - `tests/fixtures/cljs-pprint/cljs/pprint_test.cljs` (adapted from
    `src/test/cljs/cljs/pprint_test.cljs` and `src/test/cljs/cljs/pprint_test.clj`,
    origin recorded in `tests/reference/fixture-origins.tsv`)
  - `tests/fixtures/clojure-data/clojure/data_test.cljs` (adapted from
    `src/test/cljs/clojure/data_test.cljs`, origin recorded in
    `tests/reference/fixture-origins.tsv`)
  - `tests/fixtures/clojure-datafy/clojure/datafy_test.cljs` (adapted from
    `src/test/cljs/clojure/datafy_test.cljs`, origin recorded in
    `tests/reference/fixture-origins.tsv`)
  - `tests/fixtures/cljs-math/clojure/math_test.cljs` (from
    `src/test/cljs/clojure/math_test.cljs`, origin recorded in
    `tests/reference/fixture-origins.tsv`)
  - Test fixtures under `tests/fixtures/` whose header carries the ClojureScript
    notice. These hold complete or adapted bodies from the upstream test suite
    (`src/test/cljs/...`), with per-body SHA-256 provenance recorded in the
    fixture files and checked by `tests/provenance.rs`.
  - `tests/reference/generate_core_var_metadata.clj` and the metadata it reads
    from the upstream checkout.
- Compiled programs that use `clojure.string`, `clojure.set`, `clojure.data`,
  `clojure.zip`, `cljs.test`, `cljs.pprint`, `clojure.core.protocols`,
  `clojure.datafy` or `cljs.math` embed JavaScript compiled from the EPL-1.0
  files above. The rest of the emitted runtime (`src/js_runtime.js`) is
  original EPL-2.0-licensed work.

Some tests additionally read the upstream checkout at run time from the
gitignored `research/clojurescript` directory. Nothing from that checkout is
committed beyond the adapted files listed above.

## Clojure

- Upstream: <https://github.com/clojure/clojure>, pinned at commit
  `4278bcea436709ed2869e31b38f1c8e1e3ca5ad7`.
- Copyright (c) Rich Hickey. All rights reserved.
- License: Eclipse Public License 1.0, reproduced in [epl-v10.html](epl-v10.html).
- Files in this repository adapted from Clojure are EPL-1.0 and say so in a
  header notice that must not be removed:
  - `src/compiler_libraries/clojure/template.cljs` (from
    `src/clj/clojure/template.clj`, by Stuart Sierra)
  - The `UPSTREAM_ASSERTIONS` and `UPSTREAM_FIXTURES` sources in
    `tests/compiler/cljs_test_conformance.rs` (from
    `test/clojure/test_clojure/test.clj` and `test_fixtures.clj`, by Stuart
    Sierra), whose origins are recorded in
    `tests/reference/fixture-origins.tsv`
- Compiled programs that use `clojure.template` may embed JavaScript compiled
  from that file.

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

## mimalloc

- Upstream: <https://github.com/purpleprotocol/mimalloc_rust>, version 0.1.52,
  with `libmimalloc-sys` 0.1.49 and its bundled allocator from
  <https://github.com/microsoft/mimalloc>.
- License: MIT. These are normal Cargo dependencies for the native CLI;
  the library and WebAssembly targets keep their allocator selection.

## Goose and BBP data tables

Native BBP builds include runtime code from
[Goose](https://github.com/aardappel/goose/tree/5c0acb398f50f6c10e6665bc02cfdd543540c493)
under the [Apache License 2.0](crates/big-boy-pants-js/licenses/GOOSE-LICENSE).

The Unicode 17.0.0 tables in [BBP](crates/big-boy-pants-js/src/unicode_data.goose)
derive from [QuickJS](https://github.com/bellard/quickjs/tree/7d1c13c5d8f8c6b32893786ed35cdcebd88194d2)
and the Unicode Character Database. See the [QuickJS license](crates/big-boy-pants-js/licenses/QUICKJS-LICENSE),
[Unicode license](crates/big-boy-pants-js/licenses/UNICODE-LICENSE) and
[source hashes](crates/big-boy-pants-js/licenses/string_provenance.txt).

## rusty_v8 and V8 (optional)

- Rust bindings: <https://github.com/denoland/rusty_v8>, the published `v8`
  crate 152.2.0, an unmodified Cargo dependency with its prebuilt engine.
  Copyright the Deno authors, MIT license.
- V8 15.2.124.1: <https://chromium.googlesource.com/v8/v8>. Copyright the V8
  project authors. BSD license in `vendor/v8-headers/LICENSE`.
- `vendor/v8-headers/include` is an unmodified copy of the crate's public C++
  headers, used by the small C++ shims in `src/v8_*.cc`.

## Other Cargo dependencies

Transitive crates are listed in `Cargo.lock` with their own licenses in their
package metadata. `cargo tree` or `cargo about` can produce a full report.
