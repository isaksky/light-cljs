# Standard namespaces benchmarks: light-cljs vs. shadow-cljs

Reproducible programs and measurement script for the five bundled standard namespaces (`clojure.math` / `cljs.math`, `clojure.core.protocols`, `clojure.datafy`, `clojure.zip`, and `clojure.data`) live in [`benchmarks/standard-namespaces/`](standard-namespaces/).

## Programs and methodology

Measured with [`benchmarks/standard-namespaces/bench.bb`](standard-namespaces/bench.bb), which builds equivalent ClojureScript programs with both compilers at maximum optimization (`light-cljs release <id>`, using `--optimize advanced` and `:elide-asserts true` by default, vs. `clojure -M:shadow release <id>` with shadow-cljs `3.5.3` and ClojureScript `1.12.145`), verifies byte-for-byte identical standard output in Node.js for every program, and measures output size, clean build time, cached rebuild time (nothing changed), and Node.js load time:

- `prn` ([`prn_baseline.cljs`](standard-namespaces/src/std_bench/prn_baseline.cljs)): baseline without any of the five standard namespaces — prints `{:a 1 :b [1 2 3]}` with `prn`.
- `math` ([`math.cljs`](standard-namespaces/src/std_bench/math.cljs)): requires `clojure.math` (resolved via the general `clojure.*` to `cljs.*` fallback to `cljs.math`) and prints `(m/sqrt 9)` and `(m/floor-div 7 2)`.
- `core-protocols` ([`core_protocols.cljs`](standard-namespaces/src/std_bench/core_protocols.cljs)): requires `clojure.core.protocols`, defines a `defrecord Point` implementing `Datafiable`, and prints `(p/datafy (->Point 3 4))` and `(p/nav {:x 3 :y 4} :x 3)`.
- `datafy` ([`datafy.cljs`](standard-namespaces/src/std_bench/datafy.cljs)): requires `clojure.datafy`, calls `d/datafy` on `(atom {:k 1})`, and prints the result and `d/nav`.
- `zip` ([`zip.cljs`](standard-namespaces/src/std_bench/zip.cljs)): requires `clojure.zip`, walks a nested vector with `vector-zip`, `down`, `right`, `replace`, and prints `root`.
- `data` ([`data.cljs`](standard-namespaces/src/std_bench/data.cljs)): requires `clojure.data` and prints `(data/diff {:a 1 :b 2 :c [1 2]} {:a 1 :b 3 :c [1 4]})`.
- `all-five` ([`all_five.cljs`](standard-namespaces/src/std_bench/all_five.cljs)): requires all five namespaces together (`clojure.core.protocols`, `clojure.data`, `clojure.datafy`, `clojure.math`, `clojure.zip`) and exercises `floor-div`, `Datafiable`, `datafy`, `nav`, `vector-zip`, `sqrt`, and `diff`.
- `baseline-log` ([`baseline_log.cljs`](standard-namespaces/src/std_bench/baseline_log.cljs)) and `unused-datafy` ([`unused_datafy.cljs`](standard-namespaces/src/std_bench/unused_datafy.cljs)): `(js/console.log "ok")` with and without an unused `(:require [clojure.datafy])`, measuring dead-code elimination of unused requires.

**Target difference:** `light-cljs.edn` builds `:target :esm` (an ECMAScript module exporting `main`, invoked by a one-line Node.js runner `run.mjs`), whereas `shadow-cljs.edn` builds `:target :node-script` (a CommonJS Node.js script invoking `main` directly). Both absolute bytes and the delta over each compiler's own `prn` baseline are reported so fixed target/printer overhead and library-added cost are both visible.

**Java Virtual Machine startup note:** Command-line shadow-cljs builds (`clojure -M:shadow release <id>` and `clojure -M:shadow compile <id>`) start a fresh Java Virtual Machine per run (`~4-5 s` boot overhead). Because interactive development usually runs shadow-cljs in a resident server, `bench.bb` also measures cached no-change `shadow.cljs.devtools.api/compile` inside a single resident Java Virtual Machine (after two warm-up builds of every target).

Reproduce (build an immutable release V8 binary first, then run the script):

```sh
cargo build --locked --release
mkdir -p target/bench
cp target/release/light-cljs "target/bench/light-cljs-$(git rev-parse --short=8 HEAD)"
bb benchmarks/standard-namespaces/bench.bb --light "target/bench/light-cljs-$(git rev-parse --short=8 HEAD)" --runs 5 --size-report
```

## Setup (2026-12-05, unreserved)

- **light-cljs baseline:** release V8 build at commit `89d65bd4` (`target/bench/light-cljs-89d65bd4`, SHA-256 `f7ea63e82e0cd892...`).
- **light-cljs after empty `extendType` elimination (`light-cljs-1199`):** release V8 build built from `89d65bd4` plus the `src/rta.rs` change in commit `d49c857cb` (SHA-256 `ea032dc04a6a93b3...`; 1-minute load `7.33` unreserved for the size re-check, and recorded per row below for the like-for-like cached rebuilds).
- **light-cljs after user-only `extendType` split (`light-cljs-1201`):** release
  V8 build reproducing commit `be05e2f56` (`src/js_runtime.js` and
  `src/emitter.rs` identical; SHA-256 `76b6a850a913867a...`; 1-minute load
  `3.89` unreserved for the size re-check).
- **light-cljs after non-function `with-meta` routing (`light-cljs-1202`):**
  release V8 build at commit `89b8aa09f` (`src/js_runtime.js`,
  `src/inference.rs`, and `src/emitter.rs` identical; SHA-256
  `3f8136e7d045ea23...`; 1-minute load `6.12` unreserved for the size re-check).
- **light-cljs after direct `vecDirect` routing (`light-cljs-1203`):** release
  V8 build at commit `1383a1ba` (`src/js_runtime.js`, `src/inference.rs`, and
  `src/emitter.rs` identical; SHA-256 `b8a477fbf261d6a5...`; 1-minute load
  `2.59` unreserved for the size check and `2.31` unreserved for the timing
  checks, compared against `master` `588e19a5` / `ca10c663` with identical
  compiler/runtime sources, SHA-256 `c6da5d0e4959ede9...`).
- **light-cljs after decoupling `seqToMap` from `into` (`light-cljs-1210`):**
  release V8 build at commit `0a183294` (`target/bench/light-cljs-0a183294`,
  SHA-256 `34ac3f3927672b0b...`; 1-minute load `2.77` unreserved for the size
  check and `2.79-2.93` unreserved for the 7-round timing checks, compared
  against `master` `5ab9d3e8`, `target/bench/light-cljs-master-5ab9d3e8`,
  SHA-256 `288b4e5af3650a9e...`, load `2.42` unreserved).
- **light-cljs after respecting `ArrayChunk.end` in `chunkReduce` and handling `ArrayChunk` directly in `vecDirect` (`light-cljs-1213`):**
  release V8 build at commit `481bccc4` (`target/bench/light-cljs-481bccc4`,
  SHA-256 `b03d6a0cafde9766...`; 1-minute load `9.71` unreserved for the size
  check and `5.66 -> 5.26` unreserved for the 7-round timing checks, compared
  against `master` `6a6ff77a`, `target/bench/light-cljs-master-6a6ff77a`,
  SHA-256 `3ac00cc34c183ee7...`, load `3.57` unreserved).
- **light-cljs after constructing a fresh `ArrayMapCell` in `seqToMap.direct` `fin` (`light-cljs-1215`):**
  release V8 build at commit `b2f154ca` (`target/bench/light-cljs-b2f154ca`,
  SHA-256 `f901cdeba564d15a...`; 1-minute load `4.77` unreserved for the size
  check and `3.13-5.42` unreserved for the 7-round timing checks, compared
  against pre-`1210` `5ab9d3e8`, `target/bench/light-cljs-5ab9d3e8`, SHA-256
  `62e01b0f9143bc6f...`, and `master` `404b20ce`,
  `target/bench/light-cljs-master-404b20ce`, SHA-256 `a243884b29f3469c...`).
- **light-cljs after decoupling `recordMethods.dissoc` from `into` (`light-cljs-1214`):**
  release V8 build rebased onto `master` `2afeffc7` at commit `66664f7d`
  (`target/bench/light-cljs-66664f7d`, SHA-256 `0482bc323fbed802...`; 1-minute
  load `26.24` unreserved for the rebased size check); pre-rebase timing and
  differential checks ran on commit `b85c9bcc` (`target/bench/light-cljs-b85c9bcc`,
  SHA-256 `17aeff4cf44b8db1...`; loads `3.48` differential, `3.65 -> 5.46`
  7-round 6-record microbenchmark, `10.23 -> 6.65` 7-round 24-case matrix, all
  unreserved, compared against `master` `404b20ce`,
  `target/bench/light-cljs-master-404b20ce`, SHA-256 `d9dce5649511e258...`).
- **light-cljs after decoupling `Var` prototype from `makeVar` and `apply` (`light-cljs-1206`):**
  release V8 build at commit `f344b5a6` (`target/bench/light-cljs-f344b5a6`,
  SHA-256 `67f8fca7be8e317b...`; 1-minute load `13.31` unreserved for the size
  check and `13.25 -> 10.72` unreserved for the differential and 7-round
  timing checks, compared against `master` `04cc966c`,
  `target/bench/light-cljs-master-04cc966c`, SHA-256 `166586b2c25fd413...`,
  load `4.50` unreserved).
- **light-cljs after lowering fixed-arity `vary-meta` calls (`light-cljs-1204`):**
  release V8 build rebased onto `master` `029bea11` at commit `50e71da4`
  (clean export, SHA-256 `0ce24a51d12745f0...`; 1-minute load `10.26`
  unreserved for the size, 55-program sweep, reviewer probe, lazy-chunk
  `--out-dir`, and eval-order/redefinition checks, compared against `master`
  `029bea11` clean export, SHA-256 `352277841cd95c3a...`, load `11.36`
  unreserved; compile-cost and 7-round timing checks ran on `b518f679`, SHA-256
  `0727b24d7b672735...`, vs. `029bea11`, SHA-256 `5e155c4d4163a362...`, loads
  `3.22` and `3.05 -> 3.19` unreserved).
- **light-cljs after splitting 2-arity `filter` and `remove` (`light-cljs-1205`):**
  release V8 build rebased onto `master` `bcb51ec7` at commit `61d02481`
  (`target/bench/light-cljs-61d02481`, SHA-256 `c43d12d43e24ccfc...`; 1-minute
  load `2.99` unreserved for the size check and `3.33 -> 2.87` unreserved for
  the 7-round 68-case timing checks, compared against clean-export `master`
  `bcb51ec7`, `target/bench/light-cljs-master-bcb51ec7`, SHA-256
  `fbb3426dae8e7939...`).
- **light-cljs after conditioning `disj` set-disjoin and `collectionWithMeta` type-copy hooks (`light-cljs-1207`):**
  release V8 build from a clean `git archive` export rebased onto `master`
  `27f49d9d` at commit `e62555dd` (`target/bench/light-cljs-e62555dd`, SHA-256
  `4d94d438bc4295ff...`, distinct from `master` `27f49d9d` clean export
  `target/bench/light-cljs-master-27f49d9d`, SHA-256 `2e64238195e22420...`,
  commit `265520e7`, SHA-256 `885678247542c2ea...`, and prior Phase A commit
  `dc727884`, SHA-256 `5ae1ac47af8d3817...`; 1-minute load `12.12` unreserved
  for `benchmarks/standard-namespaces` and `--size-report` on `e62555dd`, `5.83`
  on `265520e7`, and `7.60` unreserved for the `master` `27f49d9d` baseline
  re-check).
- **light-cljs after prototype-shared `MetaFnCell` arities (`light-cljs-1217`):**
  release V8 build from a clean `git archive` export at commit `8af5ea28`
  (SHA-256 `6504a99697f1347b...`, distinct from `master` `494b0a5e` clean
  export, SHA-256 `a3b274456664ebe2...`; 1-minute load `4.04` unreserved for
  the size check vs. `4.67` on `master`, and `4.02 -> 4.02` unreserved for
  the 11-round alternated timing checks).
- **shadow-cljs:** `3.5.3` (ClojureScript `1.12.145`), run via `clojure -M:shadow release|compile <id>` and resident `shadow.cljs.devtools.api/compile`. Note on ClojureScript version: `thheller/shadow-cljs` `3.5.3` declares `org.clojure/clojurescript` `1.12.145` as its transitive dependency (which `bench.bb` reads directly from the classpath, matching `benchmarks/cljs-pprint/deps.edn`), whereas the differential conformance corpus and group specification pin upstream ClojureScript `1.12.134` directly.
- **Other tools:** Node.js `v26.12.1`, Clojure Command Line Interface `1.12.7.1681`, OpenJDK `25.0.2`, Babashka `1.13.230`.
- **Machine:** macOS `15.7.3`, Apple M3 Ultra (Virtual, `VirtualMac2,1`), 24 processor cores, 32 GiB memory.
- **Unreserved:** peer workers ran builds and test suites on the same machine; no run waited for a quiet machine. The 1-minute load average before every build is recorded per table row.
- **Repetitions:** 5 alternated rounds per timed scenario (reversing compiler and program order on odd rounds). Tables show median with `(min-max)` range in parentheses.

## Output size (`advanced` / `release`)

### Baseline (`89d65bd4`) vs. shadow-cljs `3.5.3`

| Program | light-cljs raw | Delta vs. `prn` | shadow-cljs raw | Delta vs. `prn` | light-cljs `gzip -9` | Delta vs. `prn` | shadow-cljs `gzip -9` | Delta vs. `prn` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `prn` | 28,747 | 0 | 90,085 | 0 | 8,606 | 0 | 19,295 | 0 |
| `math` | 28,480 | -267 | 90,363 | +278 | 8,675 | +69 | 19,455 | +160 |
| `core-protocols` | 84,267 | +55,520 | 96,991 | +6,906 | 24,435 | +15,829 | 20,628 | +1,333 |
| `datafy` | 109,883 | +81,136 | 100,196 | +10,111 | 30,972 | +22,366 | 21,718 | +2,423 |
| `zip` | 124,863 | +96,116 | 97,037 | +6,952 | 32,531 | +23,925 | 20,782 | +1,487 |
| `data` | 172,334 | +143,587 | 113,587 | +23,502 | 46,298 | +37,692 | 23,969 | +4,674 |
| `all-five` | 185,924 | +157,177 | 121,229 | +31,144 | 50,432 | +41,826 | 26,295 | +7,000 |

### Unused `clojure.datafy` require (`advanced` / `release`): before vs. after `light-cljs-1199`

| Program | light-cljs baseline (`89d65bd4`) raw | light-cljs after (`light-cljs-1199`) raw | shadow-cljs raw | light-cljs baseline `gzip -9` | light-cljs after `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `baseline-log` | 197 | 197 | 89,379 | 192 | 192 | 19,022 |
| `unused-datafy` | 49,324 | 197 | 89,379 | 14,507 | 193 | 19,023 |

With `light-cljs-1199`'s general empty-`extend-type` elimination in `src/rta.rs`, an unused `(:require [clojure.datafy])` drops `-49,127` raw bytes (`-14,314` `gzip -9` bytes, `385 -> 0` runtime units), matching `baseline-log` (`197` ECMAScript module bytes; `159` single-file bytes in `tests/compiler/size_ratchet.rs`). All five bundled standard namespaces (`clojure.core.protocols`, `clojure.datafy`, `clojure.data`, `clojure.zip`, `clojure.math`) now add `0` raw bytes at `advanced` when required but unused. The seven active benchmark programs (`prn`, `math`, `core-protocols`, `datafy`, `zip`, `data`, `all-five`) remain at the exact same output sizes after this change because every `extend-protocol` they include has at least one called method.

### After splitting user-only `extendType` (`light-cljs-1201`)

Re-measured with `bench.bb --only size --light-only` on the `light-cljs-1201`
release V8 build reproducing commit `be05e2f56` (SHA-256 `76b6a850a913867a...`,
1-minute load `3.89` unreserved); shadow-cljs `3.5.3` numbers are from the
baseline table above. `prn` (`28,747` raw / `8,606` `gzip -9`), `math` (`28,480`
/ `8,675`), `baseline-log` (`197` / `192`), and `unused-datafy` (`197` / `193`)
are unchanged; `zip` drops `18` raw bytes (`124,863 -> 124,845`, `32,531 ->
32,526` `gzip -9`) from dropping `protocolHooks.programMethod` from
`ChunkedCons.first`.

| Program | light-cljs baseline raw | light-cljs after (`light-cljs-1201`) raw | shadow-cljs raw | light-cljs baseline `gzip -9` | light-cljs after `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `core-protocols` | 84,267 | 69,692 | 96,991 | 24,435 | 20,201 | 20,628 |
| `datafy` | 109,883 | 95,652 | 100,196 | 30,972 | 26,878 | 21,718 |
| `zip` | 124,863 | 124,845 | 97,037 | 32,531 | 32,526 | 20,782 |
| `data` | 172,334 | 160,686 | 113,587 | 46,298 | 42,721 | 23,969 |
| `all-five` | 185,924 | 181,395 | 121,229 | 50,432 | 49,073 | 26,295 |

### After routing non-function `with-meta` to `collectionWithMeta` (`light-cljs-1202`)

Re-measured with `bench.bb --only size --light-only` on the `light-cljs-1202`
release V8 build at commit `89b8aa09f` (SHA-256 `3f8136e7d045ea23...`,
1-minute load `6.12` unreserved); shadow-cljs `3.5.3` numbers are from the
baseline table above. `prn` (`28,747` raw / `8,606` `gzip -9`), `math`
(`28,480` / `8,675`), `core-protocols` (`69,692` / `20,201`), `baseline-log`
(`197` / `192`), and `unused-datafy` (`197` / `193`) are unchanged. `zip`
drops `7,284` raw bytes (`1,981` `gzip -9`), `data` drops `1,349` raw bytes
(`388` `gzip -9`), and `datafy` drops `2` raw bytes (`5` `gzip -9`);
`all-five` grows by `38` raw bytes (`181,395 -> 181,433`) while shrinking `10`
`gzip -9` bytes (`49,073 -> 49,063`), because `vec` and `set` add the
non-function branch in `src/js_runtime.js` while `rt$varyMeta(...)` (left to
`light-cljs-1204`) still keeps `withMeta` and `fnWithMeta`.

| Program | light-cljs after `1201` raw | light-cljs after (`light-cljs-1202`) raw | shadow-cljs raw | light-cljs after `1201` `gzip -9` | light-cljs after `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `datafy` | 95,652 | 95,650 | 100,196 | 26,878 | 26,873 | 21,718 |
| `zip` | 124,845 | 117,561 | 97,037 | 32,526 | 30,545 | 20,782 |
| `data` | 160,686 | 159,337 | 113,587 | 42,721 | 42,333 | 23,969 |
| `all-five` | 181,395 | 181,433 | 121,229 | 49,073 | 49,063 | 26,295 |

### After routing `vec` calls to `vecDirect` (`light-cljs-1203`)

Re-measured with `bench.bb --only size --light-only` on the `light-cljs-1203`
release V8 build at commit `1383a1ba` (SHA-256 `b8a477fbf261d6a5...`,
1-minute load `2.59` unreserved, verified against `master` `588e19a5` /
`ca10c663` SHA-256 `c6da5d0e4959ede9...`); shadow-cljs `3.5.3` numbers are from
the baseline table above. `prn` (`28,747` raw / `8,606` `gzip -9`), `math`
(`28,480` / `8,675`), `core-protocols` (`69,692` / `20,201`), `datafy`
(`95,650` / `26,873`), `baseline-log` (`197` / `192`), and `unused-datafy`
(`197` / `193`) are unchanged (`0` bytes difference). `data` drops `16,573`
raw bytes (`3,804` `gzip -9`, `1,042 -> 943` runtime units) by eliminating
`vec`, `into`, `transduce`, `transient`, `persistentBang`, `conjBangOwn`,
`TransientVectorCell`, and map/set transient helpers. `zip` grows by `675` raw
bytes (`+264` `gzip -9`, single-file `117,995 / 118,000`) and `all-five` grows
by `811` raw bytes (`+277` `gzip -9`, single-file `181,840 / 182,000`) because
`vecDirect` carries its own direct walk and unfrozen packed 32-way trie builder
(`688-689` bytes) plus conditional `makeMap.vec` (`119` bytes) and
`makeSet.vec` (`134` bytes) kind hooks while `clojure.zip/up` still retains
`into` and map transients through `rt$seqToMap` until `light-cljs-1210` lands.

| Program | light-cljs after `1202` raw | light-cljs after (`light-cljs-1203`) raw | shadow-cljs raw | light-cljs after `1202` `gzip -9` | light-cljs after `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `zip` | 117,561 | 118,236 | 97,037 | 30,545 | 30,809 | 20,782 |
| `data` | 159,337 | 142,764 | 113,587 | 42,333 | 38,529 | 23,969 |
| `all-five` | 181,433 | 182,244 | 121,229 | 49,063 | 49,340 | 26,295 |

#### `vec` isolated, mixed-program, and consumer timings (`1383a1ba` vs. `ca10c663`, 7 alternated rounds, load `2.31` unreserved)

Two subtle V8 performance traps were caught and fixed during review:

1. **Shared-`reduce` callback polymorphism:** an earlier `vecDirect` passed a
   private `push` callback to shared `reduce`, which looked faster in isolated
   processes but made `reduce` polymorphic across `push` and `conjBangOwn` in
   programs calling both `vec` and `into` (slowing `(into [] (range 1000))` by
   `+60-75%`). Giving `vecDirect` its own walk eliminates the shared-`reduce`
   polymorphism.
2. **Downstream consumer slowdown (frozen/holey leaves vs. unfrozen packed
   leaves):** `master`'s `vec` (`into` -> `transient` -> `conjVectorBang` ->
   `persistVector`) leaves `>32`-element trie leaves unfrozen and packed
   (`Object.isFrozen(leaf0) === false`, `%HasHoleyElements(leaf0) === false`).
   An earlier `vecDirect` delegated to `makeVector`/`vectorTrie`, which calls
   `Object.freeze` on every leaf (`PACKED_FROZEN_ELEMENTS`) and used
   `new Array(n)` (`HOLEY_SMI_ELEMENTS`), slowing downstream
   `reduce`/`mapv`/`transduce` on `vec`-built vectors by `1.20x-1.65x`.
   Building an unfrozen packed 32-way trie directly inside `vecDirect`
   (leaving shared `vectorTrie` untouched so vector literals and
   `apply vector` keep frozen leaves) matches `master`'s trie shape at every
   size and brings downstream consumers to `0.92-1.05x` of `master`. Note that
   after `vecDirect` builds a multi-leaf vector, V8 transitions later leaves
   and tails — and `into`-built vectors in the same program — to plain
   `PACKED_ELEMENTS`, whereas `master` keeps `PACKED_SMI_ELEMENTS`; the one
   known consumer regression from that transition is `pop` on a `32769`-element
   vector in a mixed-size program (`1.13-1.25x`, about `30 ns`, vs. `1.01x`
   when run alone).

Measured with Node.js `v26.12.1` across 7 alternated rounds comparing release
V8 binaries `ca10c663` (SHA-256 `c6da5d0e4959ede9...`, compiler/runtime
identical to `master` `588e19a5`) and `1383a1ba` (SHA-256
`b8a477fbf261d6a5...`), verifying identical checksums on every row:

- **Isolated `vec` (20-case suite + solo `list-large`):** `vec-3elem-30m`
  `235.24 -> 165.12 ms` (`0.70x`), `nil` `36.15 -> 13.85 ms` (`0.38x`),
  `array-small` `11.51 -> 4.26 ms` (`0.37x`), `array-large`
  `23.62 -> 7.37 ms` (`0.31x`), `str-small` `13.76 -> 8.51 ms` (`0.62x`),
  `str-large` `33.11 -> 21.62 ms` (`0.65x`, via `seq`/`first`/`next` without a
  dedicated `String` branch), `range-small` `8.20 -> 4.72 ms` (`0.58x`),
  `range-large` `5.11 -> 3.02 ms` (`0.59x`), `map-small` `5.10 -> 3.28 ms`
  (`0.64x`), `map-large` `0.58 -> 0.38 ms` (`0.66x`), `set-small`
  `4.99 -> 2.63 ms` (`0.53x`), `set-large` `2.27 -> 1.55 ms` (`0.68x`),
  `lazy-real-small` `19.81 -> 10.24 ms` (`0.52x`), `lazy-real-large`
  `10.12 -> 2.14 ms` (`0.21x`), `lazy-fresh-small` `21.13 -> 15.66 ms`
  (`0.74x`), `lazy-fresh-large` `6.07 -> 2.74 ms` (`0.45x`), `list-small`
  `13.86 -> 10.75 ms` (`0.78x`), `list-large-solo` (truly isolated process)
  `16.07 -> 10.35 ms` (`0.64x`; in the combined 20-case process where
  `first`/`next` sees four seq types, `list-large` is `6.58 -> 6.97 ms`,
  `1.06x`), `vec-meta-small` `251.69 -> 251.97 ms` (`1.00x`), and
  `vec-meta-large` `243.71 -> 244.22 ms` (`1.00x`).
- **Mixed programs (`vec`, `into`, `set`, `reduce`, `mapv`, `transduce` in one
  process, three execution orders):**

| Suite / case | `ca10c663` median (range) | `1383a1ba` median (range) | Ratio |
|---|---:|---:|---:|
| Order A (`vec` warmed first): `into-range1000` | 15.91 ms (15.6-16.4) | 16.26 ms (15.9-17.0) | 1.02x |
| Order A: `vec-range1000` | 15.93 ms (15.7-16.5) | 9.71 ms (9.5-9.9) | 0.61x |
| Order A: `vec-list1000` | 8.37 ms (8.2-10.1) | 6.06 ms (5.9-6.3) | 0.72x |
| Order A: `vec-lazy1000` | 17.86 ms (17.4-18.4) | 3.99 ms (3.9-4.3) | 0.22x |
| Order A: `vec-set1000` | 2.27 ms (2.0-2.4) | 1.47 ms (1.4-1.5) | 0.65x |
| Order A: `vec-map200` | 0.88 ms (0.9-1.1) | 0.60 ms (0.5-0.6) | 0.68x |
| Order A: `vec-array1000` | 35.78 ms (35.4-37.7) | 13.36 ms (12.8-13.9) | 0.37x |
| Order A: `reduce-range1000` | 14.14 ms (13.8-15.0) | 14.27 ms (13.9-15.0) | 1.01x |
| Order A: `mapv-range1000` | 11.90 ms (11.4-12.7) | 12.29 ms (11.8-13.4) | 1.03x |
| Order A: `transduce-r1000` | 16.95 ms (16.6-18.5) | 17.01 ms (16.8-18.1) | 1.00x |
| Order A: `set-range200` | 2.61 ms (2.5-2.8) | 2.58 ms (2.3-2.9) | 0.99x |
| Order B (`into`/`reduce` warmed first): `into-range1000` | 23.30 ms (22.5-24.3) | 23.12 ms (22.7-24.1) | 0.99x |
| Order B: `into-after-vec` | 23.06 ms (21.8-24.7) | 22.63 ms (22.4-23.8) | 0.98x |
| Order B: `vec-range1000` | 23.99 ms (22.6-25.1) | 9.97 ms (9.9-10.8) | 0.42x |
| Order B: `vec-list1000` | 7.65 ms (7.3-7.9) | 6.21 ms (5.9-6.2) | 0.81x |
| Order B: `vec-set1000` | 2.15 ms (2.1-2.3) | 1.41 ms (1.4-1.5) | 0.66x |
| Order B: `vec-map200` | 0.89 ms (0.8-1.0) | 0.56 ms (0.5-0.6) | 0.63x |
| Interleaved loop (`vec`/`into`/`reduce`/`mapv`/`transduce`/`set`) | 26.43 ms (25.8-27.2) | 24.88 ms (24.4-26.5) | 0.94x |

- **Downstream consumers of `vec`-built vectors (isolated no-`into` program
  across `3`/`32`/`33`/`1000`/`32769` elements + mixed `vec`/`into`/`array`/
  `set` consumer process):**

| Consumer / size | `ca10c663` median (range) | `1383a1ba` median (range) | Ratio |
|---|---:|---:|---:|
| Isolated `reduce`: 3 / 32 / 33 | 3.79 / 8.09 / 2.44 ms | 3.82 / 8.25 / 2.41 ms | 1.01x / 1.02x / 0.99x |
| Isolated `reduce`: 1000 / 32769 | 49.47 (47.9-52.6) / 45.94 (42.7-48.1) ms | 48.55 (47.5-50.2) / 46.41 (45.3-49.9) ms | 0.98x / 1.01x |
| Isolated `mapv`: 3 / 32 / 33 | 7.29 / 4.39 / 5.25 ms | 7.32 / 4.08 / 5.37 ms | 1.00x / 0.93x / 1.02x |
| Isolated `mapv`: 1000 / 32769 | 23.64 (23.4-25.4) / 23.39 (22.7-24.1) ms | 23.41 (23.2-24.5) / 23.19 (22.8-23.5) ms | 0.99x / 0.99x |
| Isolated `transduce`: 3 / 32 / 33 | 13.79 / 7.23 / 7.45 ms | 13.57 / 7.35 / 7.19 ms | 0.98x / 1.02x / 0.97x |
| Isolated `transduce`: 1000 / 32769 | 42.83 (42.5-46.2) / 42.00 (40.9-44.4) ms | 42.85 (42.0-43.9) / 40.99 (40.3-43.6) ms | 1.00x / 0.98x |
| Isolated `nth` loop: 3 / 32 / 33 | 1.56 / 2.80 / 6.86 ms | 1.52 / 2.89 / 6.79 ms | 0.98x / 1.03x / 0.99x |
| Isolated `nth` loop: 1000 / 32769 | 12.31 (11.6-12.5) / 15.47 (15.1-16.3) ms | 12.26 (12.1-12.7) / 15.37 (15.2-15.6) ms | 1.00x / 0.99x |
| Isolated `seq` walk: 3 / 32 / 33 | 2.88 / 3.71 / 6.45 ms | 2.97 / 3.74 / 6.44 ms | 1.03x / 1.01x / 1.00x |
| Isolated `seq` walk: 1000 / 32769 | 13.15 (12.9-13.9) / 10.92 (10.8-11.5) ms | 13.30 (12.8-13.4) / 10.92 (10.6-11.5) ms | 1.01x / 1.00x |
| Isolated `conj`/`assoc`/`pop`: 3 / 32 / 33 | 9.16 / 92.40 / 8.72 ms | 9.03 / 93.13 / 8.36 ms | 0.99x / 1.01x / 0.96x |
| Isolated `conj`/`assoc`/`pop`: 1000 / 32769 | 8.79 (8.6-9.0) / 3.63 (3.6-3.8) ms | 8.62 (8.4-9.0) / 3.47 (3.4-3.7) ms | 0.98x / 0.96x |
| Mixed `reduce` (1000): `vec` / `into` | 5.80 (5.4-6.1) / 6.13 (5.5-6.2) ms | 5.74 (5.3-5.9) / 5.95 (5.7-6.0) ms | 0.99x / 0.97x |
| Mixed `reduce` (1000): `array` / `set` | 6.00 (5.7-6.1) / 5.62 (5.4-6.0) ms | 5.75 (5.3-6.1) / 5.63 (5.4-6.9) ms | 0.96x / 1.00x |
| Mixed `mapv` (1000): `vec` / `into` | 23.59 (23.1-25.7) / 23.52 (23.2-24.5) ms | 23.63 (23.3-24.4) / 23.63 (23.2-24.2) ms | 1.00x / 1.00x |
| Mixed `transduce` (1000): `vec` / `into` | 43.19 (42.1-44.0) / 43.71 (42.1-45.6) ms | 43.79 (42.7-45.1) / 43.77 (43.1-45.9) ms | 1.01x / 1.00x |
| Mixed-size `pop` (32769 elements; `1.01x` alone) | baseline | +~30 ns | 1.13-1.25x |

### After decoupling `seqToMap` from `into` (`light-cljs-1210`)

Re-measured with `bench.bb --only size --light-only --size-report` on the
`light-cljs-1210` release V8 build at commit `0a183294` (SHA-256
`34ac3f3927672b0b...`, 1-minute load `2.77` unreserved, verified against
`master` `5ab9d3e8` SHA-256 `288b4e5af3650a9e...`, load `2.42` unreserved);
shadow-cljs `3.5.3` numbers are from the baseline table above. `prn` (`28,747`
raw / `8,606` `gzip -9`), `math` (`28,480` / `8,675`), `core-protocols`
(`69,692` / `20,201`), `datafy` (`95,650` / `26,873`), `data` (`142,764` /
`38,529`), `baseline-log` (`197` / `192`), and `unused-datafy` (`197` / `193`)
are unchanged (`0` bytes difference raw and `gzip -9`).

- **`zip`** drops **`13,312` raw bytes** (`118,236 -> 104,924`, `-12,637` raw
  bytes below pre-`1203` `117,561`) and **`2,855` `gzip -9` bytes**
  (`30,809 -> 27,954`, `-2,591` `gzip -9` bytes below pre-`1203` `30,545`),
  cutting the runtime slice from `810` to `709` units (`116,311 -> 103,027`
  runtime bytes; single-file `117,995 -> 104,711 B`, ceiling `118,000 -> 105,000`).
  `rt$seqToMap(...)` drops from `154` units / `26,220 B` to `53` units /
  `13,320 B` (`seqToMap` `7 B`, `seqToMap.direct` `2,461 B`) and omits `into`,
  `transduce`, `transient`, `persistentBang`, `conjBangOwn`, `makeMap.intoMap`,
  `makeMap.transient`, `makeMap.assocTransient`, `makeMap.persist`,
  `makeMap.conjTransient`, `hashNodeAssocTransient`, and `makeSet.conjTransient`.
- **`all-five`** shrinks **`28` raw bytes** (`182,244 -> 182,216`) and **`3`
  `gzip -9` bytes** (`49,340 -> 49,337`; `1,214` of `2,352` units / `173,512`
  runtime bytes), but is still larger than before `light-cljs-1203` (`181,433`
  raw / `49,063` `gzip -9`) because it keeps `into` through
  `recordMethods.dissoc`. `--size-report` shows `all-five` retains `into`
  (`933 B`) solely through `(rt$recordMethods)` — specifically
  `recordMethods.dissoc` (`src/js_runtime.js:14437-14443`, activated because
  `all-five` defines `(defrecord Item [v] ...)` and `clojure.data` reaches
  `dissoc`) — which in turn triggers `seqToMap.into` (`114 B`) rather than
  `seqToMap.direct` (follow-up: **`light-cljs-1214`**).
- **Standalone `seq-to-map-destructuring`** (single-file `release` fixture)
  drops **`33,772` raw bytes** (`91,510 -> 57,738`) and **`8,156` `gzip -9`
  bytes** (`23,785 -> 15,629`), from `626` to `385` runtime units (`-241` units).
- **Two manifest-selected whole bodies vs. one:** keeping `seqToMap.into`
  (`when: into`, `114 B`) alongside `seqToMap.direct` (`unless: into`, `2,461 B`)
  avoids adding `~2.3 KB` to programs that already keep `into` (`cljs-test-one`,
  `cljs-pprint-only`, `cljs-pprint-format`, and `std-all-five`, whose advanced
  ratchet ceilings have `186-825 B` of headroom), so zero benchmark rows or
  advanced ceilings grow.

| Program | light-cljs `5ab9d3e8` (`1203`) raw | light-cljs `0a183294` (`1210`) raw | shadow-cljs raw | light-cljs `5ab9d3e8` `gzip -9` | light-cljs `0a183294` `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `zip` | 118,236 | 104,924 | 97,037 | 30,809 | 27,954 | 20,782 |
| `all-five` | 182,244 | 182,216 | 121,229 | 49,340 | 49,337 | 26,295 |
| `seq-to-map-destructuring` (single-file) | 91,510 | 57,738 | — | 23,785 | 15,629 | — |

#### `seqToMap` caller, isolated consumer, and mixed-program timings (`0a183294` vs. `5ab9d3e8`, 7 alternated rounds, load `2.79-2.93` unreserved)

Three V8 micro-architecture pitfalls were diagnosed and fixed while tuning
`seqToMap.direct`:

1. **`hashNodeAssoc` feedback pollution:** delegating normal inserts from
   `putH` to `hashNodeAssoc(..., s.e, res)` polluted `hashNodeAssoc`'s
   persistent `edit = null` feedback with a non-null edit object (and passing
   `s` instead of `{}` polluted its `result` shape), slowing downstream `assoc`
   on promoted maps by `+6-13%`. Building `bitmap` and `array` nodes
   iteratively in `putH` (falling back to `hashNodeAssoc` only on 32-bit hash
   collisions) keeps `hashNodeAssoc` monomorphic on persistent `edit = null`.
2. **Shared `KeyedLoadIC` `PACKED -> HOLEY` transition on `array` nodes:**
   hoisting `const o = sl[i]` above `if (n.kind === "array")` ran one
   `KeyedLoadIC` across both `HOLEY_ELEMENTS` bitmap `slots` and
   `PACKED_ELEMENTS` array `slots`, causing V8 to transition `array`-node
   `slots` to `HOLEY_ELEMENTS` on read (slowing isolated 33-key `assoc` to
   `1.07x` non-overlapping). Keeping separate `sl[i]` load sites inside the
   `array` and `bitmap` branches preserves `PACKED_ELEMENTS` on `array` nodes
   matching `master`.
3. **Outer-arrow inlining:** factoring `merge(b, t)` out of the returned
   `seqToMap` arrow keeps the outer function identical in shape to `master`'s
   4-line body for V8 inlining on even-pair and singleton callers.

Measured with Node.js `v26.12.1` across 7 alternated rounds comparing release
V8 binaries `5ab9d3e8` (SHA-256 `288b4e5af3650a9e...`) and `0a183294` (SHA-256
`34ac3f3927672b0b...`), verifying identical checksums on every row (all programs
omit `into` so `seqToMap.direct` runs):

- **Callers (13-case suite + solo `iso-atom-opts`):** `even-4` `58.03 -> 58.02 ms`
  (`1.00x`), `singleton` `25.21 -> 24.86 ms` (`0.99x`), `odd-array-map`
  `29.23 -> 20.49 ms` (`0.70x`), `odd-array-dupe` `23.18 -> 19.51 ms` (`0.84x`),
  `odd-promote` `39.22 -> 28.69 ms` (`0.73x`), `odd-promote-hm`
  `54.87 -> 30.25 ms` (`0.55x`), `odd-promote-10` `42.02 -> 22.91 ms` (`0.55x`),
  `odd-promote-big` `27.96 -> 15.48 ms` (`0.55x`), `odd-promote-33`
  `36.17 -> 23.23 ms` (`0.64x`), `odd-vec-pairs` `32.61 -> 25.21 ms` (`0.77x`),
  `odd-hash-map` `22.37 -> 13.55 ms` (`0.61x`), `apply-trailing`
  `19.09 -> 17.84 ms` (`0.93x`), `atom-opts` (`8.31 -> 8.80 ms`, `1.06x` in the
  13-caller process; `16.89 (16.71-17.19) -> 16.77 (16.12-21.93) ms`, `0.99x`,
  when run alone).

| Consumer / size | `5ab9d3e8` median (range) | `0a183294` median (range) | Ratio |
|---|---:|---:|---:|
| Isolated `get`: 1 / 8 / 9 | 9.78 / 14.93 / 12.05 ms | 9.86 / 15.21 / 12.21 ms | 1.01x / 1.02x / 1.01x |
| Isolated `get`: 16 / 33 | 12.86 (12.6-14.0) / 14.47 (14.2-15.3) ms | 13.13 (12.7-14.0) / 14.44 (14.0-16.3) ms | 1.02x / 1.00x |
| Isolated `assoc`: 1 / 8 / 9 | 17.82 / 35.48 / 19.89 ms | 17.68 / 35.44 / 20.22 ms | 0.99x / 1.00x / 1.02x |
| Isolated `assoc`: 16 / 33 | 19.55 (19.2-20.6) / 23.77 (22.8-24.6) ms | 19.33 (18.9-21.7) / 24.59 (23.8-28.6) ms | 0.99x / 1.03x |
| Isolated `reduce-kv`: 1 / 8 / 9 | 5.54 / 3.93 / 6.15 ms | 5.54 / 3.88 / 6.20 ms | 1.00x / 0.99x / 1.01x |
| Isolated `reduce-kv`: 16 / 33 | 5.49 (5.5-5.6) / 5.56 (5.2-6.0) ms | 5.59 (5.5-5.8) / 5.68 (5.5-6.7) ms | 1.02x / 1.02x |
| Isolated `seq`: 1 / 8 / 9 | 7.66 / 7.64 / 7.27 ms | 7.63 / 7.51 / 7.36 ms | 1.00x / 0.98x / 1.01x |
| Isolated `seq`: 16 / 33 | 6.56 (6.3-8.9) / 7.74 (7.4-8.3) ms | 8.29 (7.0-8.7) / 7.74 (7.6-8.5) ms | 1.26x (bimodal GC; mixed 1.00x) / 1.00x |
| Mixed `get`: 1 / 8 / 9 / 16 / 33 | 4.87 / 12.08 / 8.85 / 8.56 / 9.17 ms | 4.92 / 12.16 / 8.95 / 8.54 / 9.21 ms | 1.01x / 1.01x / 1.01x / 1.00x / 1.01x |
| Mixed `assoc`: 1 / 8 / 9 / 16 / 33 | 6.61 / 27.79 (27.6-29.5) / 10.22 / 8.52 / 11.35 ms | 6.41 / 29.60 (28.8-30.2) / 10.39 / 8.50 / 11.21 ms | 0.97x / 1.06x / 1.02x / 1.00x / 0.99x |
| Mixed `reduce-kv`: 1 / 8 / 9 / 16 / 33 | 1.21 / 1.42 / 3.92 / 5.31 / 7.45 ms | 1.23 / 1.45 / 3.98 / 5.25 / 7.39 ms | 1.01x / 1.02x / 1.02x / 0.99x / 0.99x |
| Mixed `seq`: 1 / 8 / 9 / 16 / 33 | 1.01 / 2.99 / 4.60 / 5.43 / 12.22 ms | 1.02 / 3.08 / 4.52 / 5.42 / 12.34 ms | 1.00x / 1.03x / 0.98x / 1.00x / 1.01x |
| Mixed `reduce-vec` / `odd-promote` / `odd-vp` | 6.83 / 30.40 / 33.98 ms | 6.77 / 22.14 / 24.43 ms | 0.99x / 0.73x / 0.72x |

- **Order-dependent mixed-program consumer slowdown — diagnosed and FIXED in
  `light-cljs-1215`:** the independent review of `light-cljs-1210` observed
  non-overlapping slowdowns in forward shape order (`b.main`, where `even-4`
  runs before `odd-1`): `seq` `1.98-2.07x`, `dissoc` `1.29-1.37x`, and `assoc`
  `1.21-1.24x` on `odd-1` (2-key map, 1 base pair + 1 trailing map), plus
  `seq` `1.17-1.18x` on `odd-16` (while reverse order `b.rev` and isolated
  consumers stayed at parity). V8 diagnostics (`node --allow-natives-syntax`
  `%DebugPrint` and `--trace-deopt`) established the exact mechanism: every
  other `ArrayMapCell` path assigns `cnt$LKEY` only in the constructor, so V8
  marks `cnt$LKEY` as `const data field 0` on `ArrayMapCell`'s hidden class.
  During `even-4`, TurboFan compiled `ArrayMapCell`, `count`, `assoc`,
  `arrayMapAssoc`, `dissoc`, `arrayMapDissoc`, and the `assoc`/`dissoc`/`seq`
  loop closures (the `seq` loop inlining `count`, whose feedback included
  `ArrayMapCell`) with a `FieldConst` dependency on `ArrayMapCell.cnt$LKEY`.
  When `odd-1` ran `seqToMap.direct`'s `fin`, the in-place write
  `s.b.cnt$LKEY = s.a.length >> 1` downgraded `cnt$LKEY` from `const data
  field 0` to mutable `data field 0` and triggered **15 `dependent field type
  constness changed` deoptimizations**, forcing `assoc`, `dissoc`, and `seq`
  to re-warm and OSR-recompile during `odd-1` and shifting `seq`'s tier-up
  schedule on `odd-16`. Constructing a fresh `new ArrayMapCell(s.a.length >> 1,
  s.a)` in `fin` (and dropping `b` from `s`) keeps `cnt$LKEY` as `const data
  field 0`, eliminates all 15 constness deoptimizations (`15 -> 0`), and
  shrinks `zip` (`104,941 -> 104,940` raw, `27,981 -> 27,977` `gzip -9`) and
  `seq-to-map-destructuring` (`57,738 -> 57,737` raw, `15,629 -> 15,624`
  `gzip -9`) with `0 B` change on every other row.

#### Two-order mixed-program, builder, and size `1/2/8/9/16/33` timings (`light-cljs-1215`, `b2f154ca` vs. `5ab9d3e8` and `master 404b20ce`, 7 alternated rounds, load `3.13-5.42` unreserved)

Measured with Node.js `v26.12.1` on fresh release V8 binaries `5ab9d3e8`
(SHA-256 `62e01b0f9143bc6f...`), `master` `404b20ce` (SHA-256
`a243884b29f3469c...`), and `b2f154ca` (SHA-256 `f901cdeba564d15a...` — all
three binary SHA-256 hashes verified distinct; note that `cargo` can trust
`git archive` timestamps and reuse a prior binary unless sources are touched),
verifying identical checksums on every row (all figures unreserved). The
acceptance reference for consumer speed in `light-cljs-1215` is the pre-`1210`
commit `5ab9d3e8` (with builder speed checked against `master 404b20ce`):

| Repro (`b.main` forward / `b.rev` reverse) | Baseline median (range) | `b2f154ca` median (range) | Ratio vs. baseline |
|---|---:|---:|---:|
| Forward `consume` vs. `5ab9d3e8`: `get` (`even-4` / `odd-1` / `odd-8` / `odd-9` / `odd-10` / `odd-16` / `odd-33`) | 43.29 / 33.50 / 52.14 / 30.72 / 35.49 / 29.57 / 30.95 ms | 42.53 / 33.52 / 52.27 / 30.56 / 35.14 / 29.68 / 30.81 ms | 0.98x-1.00x (all overlap) |
| Forward `consume` vs. `5ab9d3e8`: `assoc` (`odd-1` / `odd-10-7+3` / all 7 shapes) | 17.40 (15.18-17.72) / 21.68 (18.13-22.07) / 16.67-137.21 ms | 15.09 (14.93-15.15) / 21.46 (18.30-22.05) / 16.32-138.53 ms | 0.87x / 0.99x / 0.98x-1.01x |
| Forward `consume` vs. `5ab9d3e8`: `dissoc` (`odd-1` / `odd-10-7+3` / `odd-16` / all 7 shapes) | 15.19 (15.04-15.65) / 25.72 / 27.85 / 21.66-36.76 ms | 15.41 (15.12-20.43) / 25.54 / 28.11 / 21.52-36.79 ms | 1.01x / 0.99x / 1.01x / 0.95x-1.00x |
| Forward `consume` vs. `5ab9d3e8`: `reduce-kv` (all 7 shapes) | 1.04-37.20 ms | 1.03-36.82 ms | 0.99x-1.01x (all overlap) |
| Forward `consume` vs. `5ab9d3e8`: `seq` (`odd-1` / `odd-16` / `odd-33`) | 1.28 (1.20-1.42) / 2.64 (2.59-2.70) / 4.45 (4.34-4.53) ms | 1.30 (1.27-1.32) / 2.64 (2.60-2.66) / 4.43 (4.41-4.59) ms | 1.02x / 1.00x / 1.00x (all 7: 0.88x-1.03x) |
| Forward `consume` vs. `master 404b20ce` (load `4.44`): `odd-1` `assoc` / `dissoc` / `seq`, `odd-16` `seq` | 18.48 / 20.14 / 2.65 / 3.11 ms | 15.18 / 15.33 / 1.31 / 2.67 ms | 0.82x / 0.76x / 0.49x (all no-overlap) / 0.86x |
| Forward `consume` vs. `master 404b20ce` (load `4.44`): post-deopt hash-map rows (`assoc odd-10-7+3` / `dissoc odd-10-7+3` / `dissoc odd-16` / `dissoc odd-33`) | 18.66 (17.96-19.79) / 21.49 (20.59-21.92) / 25.10 (24.80-25.88) / 31.97 (29.85-34.31) ms | 21.52 (18.80-22.35) / 25.41 (25.08-25.78) / 28.10 (27.71-29.19) / 32.00 (31.67-36.48) ms | 1.15x / 1.18x (no-overlap) / 1.12x (no-overlap) / 1.00x (bimodal; see note below) |
| Reverse `consume` vs. `5ab9d3e8` (`b.rev`, all 35 rows: `get`, `assoc`, `dissoc`, `rkv`, `seq`) | `odd-1` `seq` 3.12 (3.06-3.43), `dissoc` 17.41, `assoc` 14.70 ms | `odd-1` `seq` 3.09 (3.04-3.20), `dissoc` 16.89, `assoc` 14.81 ms | 0.95x-1.03x (all 35 overlap) |
| Reverse `consume` vs. `master 404b20ce` (`b.rev`, all 35 rows, load `3.59`) | `assoc odd-10-7+3` 17.42, `dissoc odd-10-7+3` 21.54, `dissoc odd-16` 26.09, `dissoc odd-33` 32.30 ms | `assoc odd-10-7+3` 17.46, `dissoc odd-10-7+3` 21.38, `dissoc odd-16` 25.92, `dissoc odd-33` 34.05 ms | 0.96x-1.05x across all 35 rows (all overlap) |
| Forward `all` (`b.main`, all 35 consumer rows vs. `5ab9d3e8`; `master` `odd-1` `assoc` 1.21x, `dissoc` 1.37x, `seq` 1.98x, `odd-16` `seq` 1.17x) | `odd-1` `assoc` 15.08 / `dissoc` 15.32 / `seq` 1.29; `odd-16` `seq` 2.49 ms | `odd-1` `assoc` 15.05 / `dissoc` 15.47 / `seq` 1.28; `odd-16` `seq` 2.53 ms | 0.98x-1.02x (all 35 overlap) |
| Reverse `all` (`b.rev`, all 35 consumer rows vs. `5ab9d3e8`) | `odd-1` `assoc` 14.26 / `dissoc` 16.67 / `seq` 3.10 ms | `odd-1` `assoc` 14.23 / `dissoc` 16.68 / `seq` 3.06 ms | 0.94x-1.01x (all 35 overlap or faster) |
| Builders (`b.main all` / `b.rev all` vs. `5ab9d3e8`) | `even-4` 61.71 / 55.90; odd 42.14-433.13 / 40.42-443.61 ms | `even-4` 61.81 / 56.32; odd 32.97-373.93 / 31.31-373.51 ms | `even-4` 1.00x-1.01x; odd 0.77x-0.94x |
| Builders (`b.main all` / `b.rev all` vs. `master 404b20ce`, load `3.13-3.67`) | `master` `odd-1` 33.32 / 31.40; `odd-8` 113.07 / 115.33; `odd-33` 372.35 / 373.02 ms | `b2f154ca` `odd-1` 33.00 / 31.45; `odd-8` 110.92 / 116.38; `odd-33` 371.07 / 371.76 ms | 0.97x-1.01x across all 14 rows (all overlap) |
| Extended sizes `1 / 2 / 8 / 9 / 16 / 33` + `even-4`, all 6 consumers incl. `count` (`full-fwd` / `full-rev` vs. `5ab9d3e8`, load `3.52-3.85`) | `count` fwd 7.48-14.26 / rev 7.52-25.84; `s01-1` `seq` 1.45 / 3.11 ms | `count` fwd 7.53-14.37 / rev 7.45-25.74; `s01-1` `seq` 1.34 / 3.09 ms | fwd 0.87x-1.03x / rev 0.96x-1.09x (all 84 overlap or faster; `1.09x` upper end was noise on re-measurement, no row > `1.04x`) |
| Extended builders (`1 / even-4 / 2 / 8 / 9 / 16 / 33` vs. `master 404b20ce`, load `5.42`) | `master` 30.56 / 57.82 / 31.88 / 111.09 / 158.45 / 245.29 / 363.83 ms | `b2f154ca` 30.57 / 57.91 / 32.48 / 111.39 / 152.66 / 236.07 / 366.64 ms | 0.96x-1.02x across all 7 sizes (all overlap) |
| Isolated per-shape consumers (`1 / 2 / 8 / 9 / 16 / 33`, all 6 consumers vs. `5ab9d3e8`, 5 rounds, load `3.18-4.00`) | `s01-1` `seq` 1.46, `s03-2` `assoc`/`dissoc`/`seq` 18.42 / 16.79 / 1.47 ms | `s01-1` `seq` 1.30, `s03-2` `assoc`/`dissoc`/`seq` 15.98 / 15.55 / 1.31 ms | 0.87x-1.11x across all 36 rows (all overlap or faster; `1.11x` upper end was noise on re-measurement, no row > `1.04x`) |

**Comparison against `master 404b20ce` on forward-order hash-map rows:** in
forward order (`b.main consume`) over 7 alternated rounds, `b2f154ca` is
faster than `master` with no overlap on `odd-1` (`assoc` `0.82x`, `dissoc`
`0.76x`, `seq` `0.49x`) and faster on `seq odd-16` (`0.86x`), while four
subsequent hash-map rows measured slower than `master` with no overlap in the
independent review's 7-round measurement (`assoc odd-10-7+3` `21.91 vs. 18.81 ms`,
`1.16x`; `dissoc odd-10-7+3` `25.76 vs. 21.46 ms`, `1.20x`; `dissoc odd-16`
`29.06 vs. 25.43 ms`, `1.14x`; `dissoc odd-33` `34.71 vs. 30.56 ms`, `1.14x`),
confirmed by our re-measurement above (`1.15x` / `1.18x` no-overlap / `1.12x`
no-overlap / `1.00x` bimodal, plus `dissoc odd-9-8+1` `21.32 vs. 19.74 ms`,
`1.08x` no-overlap; all other forward rows overlap at `0.96x-1.02x`). On every
one of those rows, `b2f154ca` equals pre-`1210` `5ab9d3e8` (`0.99-1.04x` on
review; `0.99x-1.04x` and bimodal `32-36 ms` above), and both reverse-order
(`b.rev`, `0.96x-1.05x`, all 35 rows overlapping) and isolated runs are at
parity with `master`. Those four rows were incidental speedups that existed
only on `master` after its `odd-1` `FieldConst` deoptimize-and-recompile in
that one forward order, not regressions introduced by `light-cljs-1215`; the
acceptance reference for this pellet is pre-`1210` `5ab9d3e8`. Independent
re-measurement also confirmed that the initial worker-reported `1.09x` reverse
and `1.11x` isolated upper ends were run-to-run noise (no row above `1.04x`).

### After decoupling `recordMethods.dissoc` from `into` (`light-cljs-1214`)

Re-measured with `bench.bb --only size --light-only --size-report` on the
rebased `light-cljs-1214` release V8 build at commit `66664f7d` (SHA-256
`0482bc323fbed802...`, 1-minute load `26.24` unreserved, over `master`
`2afeffc7`); shadow-cljs `3.5.3` numbers are from the baseline table above.
`prn` (`28,747` raw / `8,606` `gzip -9`), `math` (`28,480` / `8,675`),
`core-protocols` (`69,692` / `20,201`), `datafy` (`95,650` / `26,873`), `zip`
(`104,940` / `27,977`), `data` (`142,781` / `38,549`), `baseline-log` (`197` /
`192`), and `unused-datafy` (`197` / `193`) are unchanged (`0` bytes difference
raw and `gzip -9` vs. `master` `2afeffc7`).

- **`all-five`** drops **`12,618` raw bytes** (`182,233 -> 169,615`, `-11,818`
  raw bytes below pre-`1203` `181,433`) and **`2,435` `gzip -9` bytes**
  (`49,359 -> 46,924`, `-2,139` `gzip -9` bytes below pre-`1203` `49,063`),
  cutting the runtime slice from `1,214` of `2,352` units (`173,528` runtime
  bytes) to `1,116` of `2,355` units (`160,951` runtime bytes; single-file
  `169,252 B`, ceiling `182,000 -> 170,000`). Both `recordDissoc.direct`
  (`555 B`) and `seqToMap.direct` (`2,458 B`) are selected, omitting `into`,
  `transduce`, `transient`, `persistentBang`, `conjBangOwn`, and map/vector/set
  transient machinery.
- **`record-dissoc-with-into`** (a program that keeps `into` for other reasons
  alongside record `dissoc`, pinned as a ratchet fixture) selects
  `recordDissoc.into` (`19 B`) and drops `recordDissoc.direct` completely,
  growing by **`+21` raw bytes** (`129,651 -> 129,672` `release`, `+23` `gzip -9`
  bytes `35,593 -> 35,616`; `129,392 -> 129,413` single-file, `+12` `gzip -9`
  bytes `35,603 -> 35,615`; `826 -> 828` runtime units for the `recordDissoc`
  slot and `recordDissoc.into` binding). Programs that retain `into` and record
  `dissoc` therefore pay this small `+21 B` raw wrapper cost rather than zero.
- **Minimal record `dissoc` (`(defrecord R [a]) (pr-str (dissoc (->R 1) :a))`)**
  drops **`20,445` raw bytes** (`122,840 -> 102,395`) and **`4,837` `gzip -9`
  bytes** (`33,562 -> 28,725`).

| Program | light-cljs `2afeffc7` (`1213`/`1215`) raw | light-cljs `66664f7d` (`1214`) raw | shadow-cljs raw | light-cljs `2afeffc7` `gzip -9` | light-cljs `66664f7d` `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `all-five` | 182,233 | 169,615 | 121,229 | 49,359 | 46,924 | 26,295 |
| `record-dissoc-with-into` (`release`) | 129,651 | 129,672 | — | 35,593 | 35,616 | — |
| `record-dissoc-with-into` (single-file) | 129,392 | 129,413 | — | 35,603 | 35,615 | — |
| Minimal record `dissoc` (`release`) | 122,840 | 102,395 | — | 33,562 | 28,725 | — |

#### `recordDissoc.direct` isolated and mixed-program timings (`b85c9bcc` vs. `404b20ce`, 7 alternated rounds, unreserved)

Measured with Node.js `v26.12.1` across 7 alternated rounds comparing release V8
binaries `404b20ce` (SHA-256 `d9dce5649511e258...`) and `b85c9bcc` (SHA-256
`17aeff4cf44b8db1...`) on no-`into` programs (so `recordDissoc.direct` runs,
shrinking the 6-record benchmark `-14,482 B` and the 24-case matrix `-14,621 B`):

- **6-record microbenchmark (`r1`, `r4`, `r4e`, `r8`, `r8e`, `r20`, modes `d` /
  `c` / `dc` / `cd`, load `3.65 -> 5.46` unreserved):**
  - `dissoc` (declared field): **`0.26x-0.55x`** in `d`, **`0.27x-0.57x`** in
    `dc`, and **`0.21x-0.47x`** in `cd` (2x-4.8x faster at every record size).
  - Isolated consumers (`mode c`): `get` `0.97x-1.04x`, `assoc` `0.97x-1.05x`,
    `dissoc-map` `0.97x-1.02x`, `seq` `0.95x-1.02x`, `reduce-kv` `0.98x-1.03x`
    (`0/30` non-overlapping slower).
  - Mixed consumers-then-dissoc (`mode cd`): `get` `0.96x-1.02x`, `assoc`
    `0.97x-1.02x`, `dissoc-map` `0.99x-1.01x`, `seq` `0.95x-1.01x`, `reduce-kv`
    `1.00x-1.04x` (`reduce-kv r8e` bimodal in both binaries: `40.4 (33.1-64.0)`
    vs. `63.4 (36.2-64.7) ns`, overlapping; `0/30` non-overlapping slower).
  - Mixed dissoc-then-consumers (`mode dc`): `get` `0.88x-0.99x`, `dissoc-map`
    `1.00x-1.05x`, `seq` `0.89x-1.05x`, `reduce-kv` overlapping (`r4`/`r4e`/`r8`
    bimodal in both binaries: `18.3-77.0` vs. `18.5-72.4 ns`), `assoc`
    `0.99x-1.05x` except `assoc r20` at `289.8 (284.9-294.9)` vs.
    `320.6 (304.0-329.6) ns` (`1.11x`, `+30.8 ns`; about `1.08x` in independent
    review, vs. `0.99x`/`1.00x` consumers-only and `1.00x` dissoc-after-consumers).
    The cause of that one mixed-order gap is unconfirmed: independent review
    established that the trie's node shapes and hidden classes are identical in
    both builds, the new code writes no cell field after construction, and
    `master` in that one `dc` mode runs faster than its own consumers-only time
    (`332.5 ns` here; `337.7 ns` in independent review) while `recordDissoc.direct`
    equals it.
- **24-case record-size matrix (`0`/`1`/`7`/`8`/`9`/`20` fields x `0`/`1`/`3`/`12`
  extmap entries, identical checksums, modes `d` / `c` / `dc` / `cd`, load
  `10.23 -> 6.65` unreserved):**
  - `dissoc`: **`0.21x-0.91x`** on every declared-field case (`r1`/`r7`/`r8`/
    `r9`/`r20` x `e0`/`e1`/`e3`/`e12`) and `0.98x-1.05x` on `r0-*` across `d`,
    `dc`, and `cd` (`0/72` non-overlapping slower).
  - Consumers in `mode c` (`get` `0.95x-1.02x`, `assoc` `0.96x-1.09x`,
    `dissoc-map` `0.95x-1.02x`, `seq` `0.79x-1.03x`, `reduce-kv` `0.98x-1.02x`)
    and `mode cd` (`get` `0.96x-1.03x`, `assoc` `0.95x-1.08x`, `dissoc-map`
    `0.97x-1.06x`, `seq` `0.74x-1.02x`, `reduce-kv` `0.96x-1.04x`): `0/240`
    non-overlapping slower.
  - Consumers in `mode dc`: `get` `0.89x-1.05x`, `dissoc-map` `0.97x-1.03x`,
    `seq` `0.85x-1.04x`, `reduce-kv` `0.80x-1.11x` (`0/96` non-overlapping
    slower), and `assoc` `0.86x-1.10x` with `1/24` non-overlapping (`assoc r0-e1`
    `33.5 (32.4-34.7)` vs. `36.7 (35.6-37.1) ns`, `+3.2 ns`, `1.10x`, while all
    `r1`/`r7`/`r8`/`r9`/`r20` `assoc` rows are `0.86x-1.04x`).

| Suite / representative case | `404b20ce` median (range) | `b85c9bcc` median (range) | Ratio |
|---|---:|---:|---:|
| 6-record `d`: `dissoc r1` / `r4` / `r8` | 197.5 / 364.0 / 598.2 ns | 58.7 / 99.3 / 154.1 ns | 0.30x / 0.27x / 0.26x |
| 6-record `d`: `dissoc r4e` / `r8e` / `r20` | 587.6 / 941.5 / 1486.3 ns | 299.3 / 517.5 / 496.8 ns | 0.51x / 0.55x / 0.33x |
| 6-record `c`: `assoc r20` / `seq r20` / `reduce-kv r20` | 332.5 / 1483.2 / 122.5 ns | 332.1 / 1517.4 / 122.2 ns | 1.00x / 1.02x / 1.00x |
| 6-record `dc`: `assoc r20` | 289.8 (284.9-294.9) ns | 320.6 (304.0-329.6) ns | 1.11x |
| 6-record `cd`: `assoc r20` / `dissoc r20` | 333.1 / 1959.3 ns | 332.0 / 497.6 ns | 1.00x / 0.25x |
| Matrix `d`: `dissoc r1-e0` / `r1-e12` | 275.2 / 1997.7 ns | 85.1 / 1508.3 ns | 0.31x / 0.76x |
| Matrix `d`: `dissoc r7-e0` / `r8-e0` / `r9-e0` | 813.9 / 899.0 / 1192.4 ns | 181.6 / 192.2 / 328.3 ns | 0.22x / 0.21x / 0.28x |
| Matrix `d`: `dissoc r8-e12` / `r9-e12` | 2533.4 / 2609.2 ns | 1505.8 / 1367.4 ns | 0.59x / 0.52x |
| Matrix `d`: `dissoc r20-e0` / `r20-e12` | 2209.1 / 3953.3 ns | 583.8 / 1927.4 ns | 0.26x / 0.49x |

### After decoupling `Var` prototype from `makeVar` and `apply` (`light-cljs-1206`)

Re-measured with `bench.bb --only size --light-only --size-report` on the
`light-cljs-1206` release V8 build at commit `f344b5a6` (SHA-256
`67f8fca7be8e317b...`, 1-minute load `13.31` unreserved, verified against
`master` `04cc966c` SHA-256 `166586b2c25fd413...`, load `4.50` unreserved);
shadow-cljs `3.5.3` numbers are from the baseline table above. `prn` (`28,747`
raw / `8,606` `gzip -9`), `math` (`28,480` / `8,675`), `core-protocols`
(`69,692` / `20,201`), `zip` (`104,940` / `27,977`), `data` (`142,781` /
`38,549`), `baseline-log` (`197` / `192`), and `unused-datafy` (`197` / `193`)
are unchanged (`0` bytes difference raw and `gzip -9`); no `advanced` row grew
(unoptimized `none`/`prepare` output grows `+32` bytes for
`let Var = function () {};` and the `Var =` reassignment, `+82` readable bytes
in `src/js_runtime.js`).

- **Minimal `extend-type Var` reproduction (`(defprotocol P (m [x])) (extend-type Var P (m [_] 1)) (js/console.log (m (js/Object.)))`):**
  drops **`27,334` raw bytes** (`32,582 -> 5,248`) and **`7,029` `gzip -9`
  bytes** (`9,405 -> 2,376`), cutting the runtime slice from `182` of `2,355`
  units (`32,191` runtime bytes) to `20` of `2,356` units (`4,857` runtime
  bytes) by omitting `Var.ctor`, `Var.prototype`, `varPrototype`, `VarCell`,
  `VarCell.type`, `makeVar`, `apply`, `applyDirect`, `applyFixed`,
  `ifnPrototype`, `ifnApply`, and `makeIFn`. The runnable ratchet fixture
  `var-extend-only` (adding `default (m [_] 2)`) drops **`27,335` raw bytes**
  (`32,638 -> 5,303`, single-file `5,305 B`, ceiling `5,400`) and **`7,024`
  `gzip -9` bytes** (`9,416 -> 2,392`).
- **`datafy`** drops **`767` raw bytes** (`95,650 -> 94,883`, single-file
  `94,796 B`, ceiling `96,000 -> 95,000`) and **`201` `gzip -9` bytes**
  (`26,873 -> 26,672`), cutting `rt$Var (extended)` from `6` units (`781 B`) to
  `1` unit (`20 B`: `Var` alone; total slice `706 -> 701` units, `94,180 ->
  93,410` runtime bytes). `datafy` still retains `apply` through
  `rt$varyMeta(...)` until `light-cljs-1204` lands.
- **`all-five`** drops **`786` raw bytes** (`169,615 -> 168,829`, single-file
  `168,472 B`, ceiling `170,000 -> 169,000`) and **`165` `gzip -9` bytes**
  (`46,924 -> 46,759`), cutting `rt$Var (extended)` from `6` units (`790 B`) to
  `1` unit (`20 B`; total slice `1,116 -> 1,111` units, `160,951 -> 160,171`
  runtime bytes).

| Program | light-cljs `04cc966c` (`1214`) raw | light-cljs `f344b5a6` (`1206`) raw | shadow-cljs raw | light-cljs `04cc966c` `gzip -9` | light-cljs `f344b5a6` `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `datafy` | 95,650 | 94,883 | 100,196 | 26,873 | 26,672 | 21,718 |
| `all-five` | 169,615 | 168,829 | 121,229 | 46,924 | 46,759 | 26,295 |
| Minimal `extend-type Var` (`debug compile`) | 32,582 | 5,248 | — | 9,405 | 2,376 | — |
| `var-extend-only` (`debug compile`) | 32,638 | 5,303 | — | 9,416 | 2,392 | — |

#### `Var` call, `deref`, `apply`, constructor, and protocol timings (`f344b5a6` vs. `04cc966c`, 7 alternated rounds, load `13.25 -> 10.72` unreserved)

Measured with Node.js `v26.12.1` on fresh release V8 binaries `04cc966c`
(SHA-256 `166586b2c25fd413...`) and `f344b5a6` (SHA-256 `67f8fca7be8e317b...`),
verifying identical checksums across isolated (`iso-call`, `iso-deref`,
`iso-apply`, `iso-ctor`) and two-order mixed programs (`Order A`:
`call -> deref -> apply -> ctor -> proto -> call2`; `Order B`:
`proto -> ctor -> apply -> deref -> call`) at both `none` and `advanced`, with
`0` `Var`/constness `--trace-deopt` lines in all four mixed runs:

- **`none` (15 rows):** `iso-call` `205.16 -> 204.52 ms` (`1.00x`), `iso-deref`
  `54.94 -> 55.03 ms` (`1.00x`), `iso-apply` `7.27 -> 7.40 ms` (`1.02x`),
  `iso-ctor` `55.22 -> 55.17 ms` (`1.00x`), `Order A` `0.97x-1.05x`, `Order B`
  `0.99x-1.02x` (`0/15` non-overlapping slower).
- **`advanced` (15 rows):** `iso-call` `191.76 -> 193.84 ms` (`1.01x`),
  `iso-deref` `7.52 -> 7.47 ms` (`0.99x`), `iso-apply` `2.36 -> 2.39 ms`
  (`1.01x`), `iso-ctor` `52.09 -> 52.24 ms` (`1.00x`), `Order A` `0.99x-1.01x`,
  `Order B` `1.00x-1.06x` (`0/15` non-overlapping slower).

### After lowering fixed-arity `vary-meta` calls (`light-cljs-1204`)

Re-measured with `bench.bb --only size --light-only --size-report` on the
rebased `light-cljs-1204` release V8 build at commit `50e71da4` (clean export,
SHA-256 `0ce24a51d12745f0...`, 1-minute load `10.26` unreserved) against
`master` `029bea11` (clean export, SHA-256 `352277841cd95c3a...`); shadow-cljs
`3.5.3` numbers are from the baseline table above. `prn` (`28,747` raw /
`8,606` `gzip -9`), `math` (`28,480` / `8,675`), `core-protocols` (`69,692` /
`20,201`), `zip` (`104,940` / `27,977`), `data` (`142,781` / `38,549`),
`baseline-log` (`197` / `192`), and `unused-datafy` (`197` / `193`) are
unchanged (`0` bytes difference raw and `gzip -9`), and `0` of `83` checked
programs (`55` sweep/repro programs, `16` `implements? IWithMeta` value-kind
probes including `fn`/`multimethod`/`js/Math.max`, `11` eval-order and
redefinition differentials, and `1` lazy-chunk `--out-dir` program with guarded
`vary-meta` sites in the lazy chunk, `96,583 -> 87,892 B`, `-8,691 B`) grew
(`cljs-test-one` `161,727 -> 161,727` raw / `43,838 -> 43,838` `gzip -9`,
single-file `161,316 B`, `+0 B`).

- **`datafy`** drops **`9,479` raw bytes** (`94,883 -> 85,404`, beating
  shadow-cljs `100,196` by `-14,792 B`) and **`2,526` `gzip -9` bytes**
  (`26,672 -> 24,146`), cutting the runtime slice by **`48` units / `9,467`
  runtime bytes** (`701 -> 653` of `2,356` units, `93,410 -> 83,943` runtime
  bytes; single-file `94,796 -> 85,333 B`, ceiling `95,000 -> 85,500`). With
  both `light-cljs-1206` (`Var` prototype split) and `light-cljs-1204`
  (lowering `(vary-meta v assoc ::obj x)` inside `(if (implements? IWithMeta v)
  ...)` to `rt$collectionWithMeta(v, rt$assocSite(rt$meta(v), k0, x))`),
  `datafy` drops `rt$varyMeta`, `rt$withMeta`, `fnWithMeta`, `MetaFnCell`,
  `MetaFnCell.type`, `fnWithMeta.meta`, the escaped `rt$assoc` value root, and
  `apply`/`applyDirect`/`applyFixed` entirely.
- **`all-five`** drops **`622` raw bytes** (`168,829 -> 168,207`) and **`220`
  `gzip -9` bytes** (`46,759 -> 46,539`), cutting the runtime slice by **`7`
  units / `646` runtime bytes** (`1,111 -> 1,104` of `2,356` units, `160,171 ->
  159,525` runtime bytes; single-file `168,472 -> 167,828 B`, ceiling
  `169,000 -> 168,000`).
- **Standalone `(vary-meta [1 2] assoc :a 1)`** drops **`9,569` raw bytes**
  (`69,566 -> 59,997`) and **`2,508` `gzip -9` bytes** (`18,286 -> 15,778`),
  and bare-collection `(vary-meta [(t :x 1)] assoc (t :a1 :a) (t :a2 1))`
  drops **`1,464` raw bytes** (`84,383 -> 82,919`, `22,765 -> 22,362`
  `gzip -9`) with zero temporaries.
- **Unprofitable / escaping / no-growth fixtures** are byte-identical (`+0 B`
  raw and `gzip -9`): `vary-meta-as-value` (`69,655` raw / `18,327` `gzip -9`),
  `vary-meta-many-sites` (`75,635` / `19,923`, ceiling `76,000`),
  `vary-meta-dead-assoc-fn` (`79,786` single-file, ceiling `80,000`),
  `implements-with-meta-both-branches` (`67,074` single-file, ceiling `68,000`),
  `cljs-test-one` (`161,727` / `43,838`), and the 3,000-fn / 6,000-site
  generated `vary-meta` program (`518,097 -> 518,097` raw). The guarded
  parameter fixture `implements-with-meta-fn-param` (`fn`, multimethod,
  `js/Math.max`, and `[1]`) drops `withMeta`/`fnWithMeta`/`MetaFnCell`/`apply`
  to `79,484` single-file bytes (ceiling `80,000`).

| Program | light-cljs `029bea11` (`1206`) raw | light-cljs `50e71da4` (`1204`) raw | shadow-cljs raw | light-cljs `029bea11` `gzip -9` | light-cljs `50e71da4` `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `datafy` | 94,883 | 85,404 | 100,196 | 26,672 | 24,146 | 21,718 |
| `all-five` | 168,829 | 168,207 | 121,229 | 46,759 | 46,539 | 26,295 |
| Standalone `(vary-meta [1 2] assoc :a 1)` | 69,566 | 59,997 | — | 18,286 | 15,778 | — |
| `vary-meta-as-value` | 69,655 | 69,655 | — | 18,327 | 18,327 | — |
| `vary-meta-many-sites` | 75,635 | 75,635 | — | 19,923 | 19,923 | — |
| `cljs-test-one` | 161,727 | 161,727 | — | 43,838 | 43,838 | — |

#### Compile cost and runtime timings (`b518f679` vs. `029bea11`, unreserved)

Measured on fresh release V8 binaries `029bea11` (SHA-256 `5e155c4d4163a362...`)
and `b518f679` (SHA-256 `0727b24d7b672735...`):

- **Compile cost (5 alternated rounds, load `3.22` unreserved):**
  - 3,000-fn / 6,000-site generated `vary-meta` program: output `518,097 ->
    518,097 B` (`+0 B`), wall `0.320 (0.310-0.320)` vs. `0.320 (0.310-0.320) s`,
    peak memory `220.3 (219.8-223.5)` vs. `221.7 (211.4-227.4) MB`.
  - 200k generated project (clean `release bench`, `0` `vary-meta` references):
    output `3,601,076 -> 3,601,076 B` (`+0 B`), wall `4.950 (4.930-5.000)` vs.
    `5.000 (4.950-5.040) s`, peak memory `640.6 (629.4-647.9)` vs. `636.7
    (633.8-652.0) MB` (all ranges overlapping).
- **Runtime timings (Node.js `v26.12.1`, 7 alternated rounds, load `3.05 ->
  3.19` unreserved, identical checksums on all 12 rows, `0/12` slower):**
  - Callers (`9/9` non-overlapping faster): `vm-deftype` `32.45 -> 16.13 ms`
    (`0.50x`), `vm-record` `56.10 -> 40.02 ms` (`0.71x`), `vm-bare-vec`
    `121.67 -> 102.13 ms` (`0.84x`), `vm-hash-map` `91.04 -> 77.21 ms`
    (`0.85x`), `vm-f-merge` `67.33 -> 57.46 ms` (`0.85x`), `vm-array-map`
    `120.43 -> 104.27 ms` (`0.87x`), `vm-vector` `122.44 -> 106.96 ms`
    (`0.87x`), `vm-f-keyword` `112.07 -> 97.45 ms` (`0.87x`), `vm-datafy-atom`
    `71.56 -> 64.11 ms` (`0.90x`).
  - Consumers and two-order mixed programs: `iso-consumers` `57.32 -> 57.54 ms`
    (`1.00x`, overlapping), `mixed-order-A` `161.54 -> 144.13 ms` (`0.89x`,
    non-overlapping faster), `mixed-order-B` `213.26 -> 191.81 ms` (`0.90x`,
    non-overlapping faster).

### After splitting 2-arity `filter` and `remove` (`light-cljs-1205`)

Re-measured with `bench.bb --only size --light-only --size-report` on the
rebased `light-cljs-1205` clean-export release V8 build at commit `f2ed7442`
(SHA-256 `e93b1ff9ed1fb85a...`, 1-minute load `7.37` unreserved) against
clean-export `master` `bcb51ec7` (SHA-256 `fbb3426dae8e7939...`); shadow-cljs
`3.5.3` numbers are from the baseline table above. `prn` (`28,747` raw / `8,606`
`gzip -9`), `math` (`28,480` / `8,675`), `core-protocols` (`69,692` /
`20,201`), `datafy` (`85,404` / `24,146`), `zip` (`104,940` / `27,977`),
`baseline-log` (`197` / `192`), and `unused-datafy` (`197` / `193`) are
unchanged (`0` bytes difference raw and `gzip -9`); zero `advanced` benchmark
rows or existing ratchet fixtures grew. Unoptimized `none`/`prepare` output
grows by **`+1,512` shipped bytes** (`+2,242` annotated bytes in
`src/js_runtime.js`) because `none`/`prepare` embed `OUT_DIR/js_runtime.js`
whole (`build.rs` strips only `//@` lines and `src/source_map.rs::whole_runtime`
maps non-header lines 1:1; manifest `when:`/`unless:` selection runs only at
`advanced`).

- **Standalone 2-arity `remove` (`(first (remove odd? '(1 2 3 4)))`):** drops
  **`17,164` raw bytes** (`40,579 -> 23,415`, single-file fixture `23,420 B`,
  ceiling `23,600`) and **`4,255` `gzip -9` bytes** (`10,305 -> 6,050`), cutting
  the runtime slice from `266` of `2,356` units (`40,380` runtime bytes) to
  `174` of `2,361` units (`23,216` runtime bytes) by selecting `removeSeq` ->
  `filterSeq.unchunked` and omitting `complement`/`apply`, transducer units
  (`transform`, `reducingFunction`, `fixedFn1`, `fixedFn2`, `collectionArity`),
  and chunk/range units (`RangeCell`, `IntegerRangeCell`, `forceRangeChunk`,
  `ChunkedCons`, `ArrayChunkCell`, `isChunkedSeq`, `chunkFirst`, `chunkRest`,
  `chunkCons`, `ownedChunkFirst`, `ownedChunkRest`).
- **Standalone 2-arity `filter` (`(first (filter odd? '(1 2 3 4)))`):** drops
  **`10,413` raw bytes** (`33,703 -> 23,290`, single-file fixture `23,295 B`,
  ceiling `23,400`) and **`2,448` `gzip -9` bytes** (`8,464 -> 6,016`), cutting
  the runtime slice from `253` to `173` units (`33,504 -> 23,091` runtime
  bytes).
- **Both-arity, 1-arity-only, and value-use `filter` programs (`+0 B` growth):**
  because `post_walk_scan` tracks `keeps_full_filter`/`keeps_full_remove` and
  `filter` keeps its inline lazy body as on `master`, `filter-both-arities`
  (`69,463 -> 69,463` raw / `18,318 -> 18,318` `gzip -9`, single-file
  `69,468 B`, ceiling `70,000`), `filter-1arity-only` (`68,661 -> 68,661` raw /
  `18,009 -> 18,009` `gzip -9`, single-file `68,666 B`, ceiling `69,000`), and
  `filter-as-value` (`77,207 -> 77,207` raw / `20,340 -> 20,340` `gzip -9`,
  single-file `77,212 B`, ceiling `78,000`) are all byte-identical to `master`
  (`+0 B` raw and `gzip -9`, omitting `filterSeq`). `remove-both-arities` drops
  **`6,395` raw bytes** (`76,049 -> 69,654`, `-1,686` `gzip -9`, `494 -> 483`
  units) and `both-filter-and-remove` drops **`6,395` raw bytes**
  (`76,082 -> 69,687`, `-1,686` `gzip -9`). Follow-up **`light-cljs-1216`**
  tracks folding single-alternative `let x; x = ...` manifest bindings in
  `src/runtime_slice.rs`.
- **`data`** drops **`614` raw bytes** (`142,781 -> 142,167`, single-file
  `141,744 B`, ceiling `143,000 -> 141,900`) and **`123` `gzip -9` bytes**
  (`38,549 -> 38,426`), `943 -> 941` runtime units (`138,140 -> 137,531`
  runtime bytes), dropping `remove`, `filter`, `complement`, `reducingFunction`,
  and `collectionArity`. (`transform`, `fixedFn1`, `fixedFn2`, and chunk/range
  units remain independently rooted by `rt$mapSeq(...)`, `rt$reduce(...)`,
  `rt$range(...)`, `rt$partial(...)`, and `rt$vectorOfTail(...)`.)
- **`all-five`** drops **`610` raw bytes** (`168,207 -> 167,597`, single-file
  `167,219 B`, ceiling `168,000 -> 167,400`) and **`128` `gzip -9` bytes**
  (`46,539 -> 46,411`), `1,104 -> 1,102` runtime units (`159,525 -> 158,916`
  runtime bytes).

| Program | light-cljs `bcb51ec7` (`1204`) raw | light-cljs `f2ed7442` (`1205`) raw | shadow-cljs raw | light-cljs `bcb51ec7` `gzip -9` | light-cljs `f2ed7442` `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `data` | 142,781 | 142,167 | 113,587 | 38,549 | 38,426 | 23,969 |
| `all-five` | 168,207 | 167,597 | 121,229 | 46,539 | 46,411 | 26,295 |
| `remove-2arity-list` (`debug compile`) | 40,579 | 23,415 | — | 10,305 | 6,050 | — |
| `filter-2arity-list` (`debug compile`) | 33,703 | 23,290 | — | 8,464 | 6,016 | — |
| `filter-both-arities` (`debug compile`) | 69,463 | 69,463 | — | 18,318 | 18,318 | — |
| `filter-1arity-only` (`debug compile`) | 68,661 | 68,661 | — | 18,009 | 18,009 | — |
| `filter-as-value` (`debug compile`) | 77,207 | 77,207 | — | 20,340 | 20,340 | — |
| `remove-both-arities` (`debug compile`) | 76,049 | 69,654 | — | 20,062 | 18,376 | — |

#### V8 diagnosis and 11-round mixed-order timings (`f2ed7442` vs. `bcb51ec7`, load `6.41 -> 4.32` unreserved)

V8 diagnostics (`--trace-deopt`, `--log-ic`, `--trace-turbo-inlining`, and
`--print-bytecode`) identified three mechanisms behind the mixed-order
slowdowns observed on the earlier `61d02481` revision:

1. **`filterSeq.chunked` (`filter :a` over vector `1.15-1.19x` after function
   predicates):** reassigning `p1` (`if (p1 === undefined) p1 = ...`) made `p1`
   a mutable context slot (`LdaCurrentContextSlotNoCell`) reloaded and branched
   on every chunk element; sharing `pred.call` across the chunked and unchunked
   branches inside the same thunk merged their `GetNamedProperty "call"`
   feedback vector slot (`FBV[15]`); and even splitting `if (f)` outside the
   chunk loop prevented TurboFan from inlining `Keyword.prototype.call` when
   `else` had lower call weight after function predicates. Matching `master`'s
   exact single chunk loop (`pred.call(null, v)`) and unchunked `call1(pred,
   value)` inside a named function expression `function filterSeqChunked`
   restores TurboFan inlining of `Keyword.prototype.call`, eliminates `let` TDZ
   checks on recursive calls, and resolves `arity$1` on realization (matching
   `master`).
2. **`removeSeq` (`remove :a` over list `1.10x`, `remove odd?` over unchunked
   lazy seq `1.11x`):** allocating two distinct arrow closures in `removeSeq`
   plus dispatching all functions through `p1(value)` made the predicate call
   site megamorphic across single-arity fns, multi-arity fns, and both negating
   arrows. Using a single `m1 = x => !truth(fn.call(null, x))` wrapped in
   `neg = function (x) { return m1(x); }` with `neg.cljs$core$IFn$_invoke$arity$1
   = m1` keeps one monomorphic negator shape.
3. **`remove` in full programs (`remove :a` over list `1.06x`, and `filter
   odd-map` over list `1.05-1.08x` when `.arity$1` was attached directly onto
   `neg`):** omitting `.arity$1` on 2-arity `remove` bypassed `call1`'s fast
   path, while attaching `.arity$1 = neg` directly onto `neg` introduced a 5th
   hidden-class map into `call1`'s shared `"call"` `LoadIC` (pushing `PersistentHashMap`
   from 4-way polymorphic `P->P` to megamorphic `P->N`). Keeping `m1` a plain
   property-free arrow (exact same hidden class as `master`'s `complement`
   `m1`) and attaching `neg.cljs$core$IFn$_invoke$arity$1 = m1` keeps `call1`
   polymorphic at 4 maps and matches `master`'s `"fn.call is not a function"`
   error text at `none`/`prepare`.

Measured with Node.js `v26.12.1` across **11 alternated rounds** comparing fresh
clean `git archive` release V8 binaries `bcb51ec7` (SHA-256 `fbb3426dae8e7939...`)
and `f2ed7442` (SHA-256 `e93b1ff9ed1fb85a...`, distinct from both `bcb51ec7` and
prior `61d02481` `c43d12d43e24ccfc...`) across **94 cases** covering all 9
predicate kinds (single-arity `odd?`, multi-arity `mp`, JS `Function`, keyword
`:a`, set, map, `Var`, `deftype IFn`, multimethod) over all 5 collection kinds
(list, vector, range, chunked lazy seq, unchunked lazy seq), isolated and in
both mixed orders (`0/94` non-overlapping slower; exact checksum match on `94/94`):

| Suite / case (`11` alternated rounds, load `6.41 -> 4.32` unreserved) | `bcb51ec7` median (range) | `f2ed7442` median (range) | Ratio |
|---|---:|---:|---:|
| Solo unchunked (`filterSeq.unchunked` / `removeSeq`): `f-mp-list` / `r-mp-list` / `f-odd-list` / `r-odd-lazy` | 30.17 / 42.13 / 28.25 / 36.03 ms | 24.71 / 35.30 / 23.36 / 29.56 ms | **0.82x / 0.84x / 0.83x / 0.82x** |
| Solo chunked: `f-kw-vec` / `r-kw-list` | 12.99 (12.57-13.24) / 25.33 (24.51-25.98) ms | 12.87 (12.63-13.78) / 24.37 (23.21-32.17) ms | 0.99x / 0.96x |
| Mixed 2-arity Order B (fn-first, 9 rows): `f-kw-vec` / `r-kw-list` / `r-odd-lazy` / `r-odd-vec` | 9.88 (9.76-11.50) / 34.82 (34.10-37.09) / 35.68 (35.04-37.97) / 36.97 ms | 9.88 (9.67-12.55) / 36.17 (33.76-38.55) / 35.60 (35.15-39.86) / 30.10 ms | 1.00x / 1.04x (overlap) / 1.00x / **0.81x** (all 9: 0.81x-1.04x) |
| Mixed 2-arity Order A (kw-first, 9 rows): `f-kw-vec` / `r-kw-list` / `r-odd-lazy` / `r-odd-vec` | 11.46 / 31.67 / 40.71 / 37.57 ms | 11.28 / 31.22 / 40.55 / 32.28 ms | 0.98x / 0.99x / 1.00x / **0.86x** (all 9: 0.86x-1.02x) |
| Full program Order B (1-arity + 2-arity, 13 rows): `r-kw-list` / `f-kw-vec` / `r-odd-lazy` / `f-map-list` / `r-odd-vec` | 40.49 (40.10-41.31) / 9.37 / 41.28 / 25.40 / 36.14 ms | 40.57 (40.02-41.56) / 9.47 / 41.52 / 25.76 / 30.44 ms | 1.00x / 1.01x / 1.01x / 1.01x / **0.84x** (all 13: 0.84x-1.02x) |
| Full program Order A (1-arity + 2-arity, 13 rows): `r-kw-list` / `f-kw-vec` / `r-odd-lazy` / `f-map-list` / `r-odd-vec` | 34.29 / 9.84 / 43.79 / 20.60 / 36.72 ms | 34.22 / 9.84 / 43.12 / 20.58 / 31.06 ms | 1.00x / 1.00x / 0.98x / 1.00x / **0.85x** (all 13: 0.85x-1.01x) |
| Mixed 2-arity all-9-predicates Order B (22 rows: `odd?`, `mp`, JS fn, `:a`, set, map, `Var`, `deftype IFn`, `defmulti` x vec/rng/ch/list/lazy) | `f-kw-vec` 13.12, `r-kw-list` 32.77, `r-odd-lazy` 33.35, `f-var-list` 64.93, `f-dt-list` 50.04, `f-mm-list` 11.83 ms | `f-kw-vec` 13.07, `r-kw-list` 32.55, `r-odd-lazy` 33.05, `f-var-list` 65.56, `f-dt-list` 50.00, `f-mm-list` 11.86 ms | **0.84x-1.02x** across all 22 rows (`0/22` slower) |
| Mixed 2-arity all-9-predicates Order A (22 rows, non-fn first) | `f-kw-vec` 12.80, `r-kw-list` 27.57, `r-odd-lazy` 34.87, `f-var-list` 64.63, `f-dt-list` 48.45, `f-mm-list` 11.09 ms | `f-kw-vec` 12.50, `r-kw-list` 27.09, `r-odd-lazy` 34.84, `f-var-list` 64.28, `f-dt-list` 48.26, `f-mm-list` 10.90 ms | **0.85x-1.00x** across all 22 rows (`0/22` slower) |

### After conditioning `disj` set-disjoin and `collectionWithMeta` type-copy hooks (`light-cljs-1207`, `e62555dd` vs. `27f49d9d`)

Multi-key `disjOf` now dispatches through the existing `ISet/-disjoin` prototype
slots (`PersistentHashSetValue.disjoinSlot` and `treeSetConstructor.disjoinSlot`,
`when: disj, disjOf`, sharing `hashSetDisjoin` and `treeSetDisjoin` with
`disjPath`'s conditional `PersistentHashSetValue.disjPath` /
`treeSetConstructor.disjPath` `kindHooks` so `slotWrites` still works when a
program clears the prototype slot), so `disjOf` no longer unconditionally
requires `setDisjoin` or `dissoc`.
Likewise, `collectionWithMeta` and `clone` share `copyCollection` and dispatch
vector, map, set/queue, `Var`, `MetaFnCell`, and `ReifyCell` copies through
conditional `kindHooks` (`vectorCellCopy` with `VectorCellCopy`/`VectorViewCopy`
next to `VectorCell`, `mapCellCopy`, `setQueueCopy`, `makeVar.copy`,
`fnWithMeta.meta` installing `kindHooks.isMetaFn = metaFunctions.has`, and
`makeReify.meta`), restoring `master`'s `extraFields`-before-`Object.defineProperties`
order with a single `Object.defineProperties` call even for callable `reify`
values.

Measured on clean `git archive` release V8 binaries `e62555dd` (SHA-256
`4d94d438bc4295ff...`, load `12.12` unreserved; all 9 standard-namespaces ESM
bundles are byte-identical to `265520e7`) vs. `master` `27f49d9d` (SHA-256
`2e64238195e22420...`, load `7.60` unreserved):

- **Benchmark ESM bundles (`benchmarks/standard-namespaces/src/std_bench/`):**
  - **`data`** drops **`9,037` raw bytes** (`142,167 -> 133,130`) and
    **`2,223` `gzip -9` bytes** (`38,426 -> 36,203`), cutting the runtime slice
    by **`50` units / `9,012` runtime bytes** (`941 -> 891` of `2,368` units,
    `137,531 -> 128,519` runtime bytes; `rt$disj` drops to `2` units / `779 B`),
    dropping `setDisjoin`, `PersistentHashSetValue`, `setPrototype`, `makeSet`,
    `HashSetCell`, `dissoc`, `dissocOf`, `arrayMapDissoc`, `hashMapDissoc`,
    `hashNodeRemove`, `setQueueCopy`, `metaFunctions`, `ReifyCell`, `reifyCells`,
    and `prototypeCopy`.
  - **`all-five`** drops **`11,567` raw bytes** (`167,597 -> 156,030`) and
    **`2,995` `gzip -9` bytes** (`46,411 -> 43,416`), cutting the runtime slice
    by **`57` units / `11,539` runtime bytes** (`1,102 -> 1,045` of `2,368`
    units, `158,916 -> 147,377` runtime bytes; `rt$disj` drops to `2` units /
    `779 B`), also dropping `recordMethods.dissoc`, `recordDissoc`, and
    `recordDissoc.direct` (`reifyCells`, `54 B`, stays via `ownDeclared` for
    `defrecord Item`).
  - **`datafy`** drops **`701` raw bytes** (`85,404 -> 84,703`) and **`111`
    `gzip -9` bytes** (`24,146 -> 24,035`; `649` of `2,368` units, `83,244`
    runtime bytes; `rt$collectionWithMeta(...)` drops to `7` units / `2,079 B`).
  - **`zip`** drops **`701` raw bytes** (`104,940 -> 104,239`) and **`115`
    `gzip -9` bytes** (`27,977 -> 27,862`; `705` of `2,368` units, `102,341`
    runtime bytes; `rt$collectionWithMeta(...)` drops to `39` units / `4,779 B`).
  - **`prn`**, **`math`**, **`core-protocols`**, **`baseline-log`**, and
    **`unused-datafy`** are byte-identical (`+0 B` raw and `gzip -9`).
- **Ratchet fixtures (`tests/support/ratchet_fixtures.rs` — distinct programs
  from the `:target :esm` benchmark rows above, compiled via
  `prepare_application` without the ESM `export` wrapper):**
  - `0/62` fixtures grow in raw or `gzip -9` (`41/62` byte-identical at `+0 B`
    raw and `gzip -9`; `21/62` shrink in both raw and `gzip -9`).
  - `clojure-data` (`NamespaceFixture`): `141,744 -> 132,732` raw (`-9,012 B`,
    ceiling `141,900 -> 133,000`), `38,461 -> 36,274` `gzip -9` (`-2,187 B`).
  - `std-all-five` (`NamespaceFixture`): `167,219 -> 155,680` raw (`-11,539 B`,
    ceiling `167,400 -> 156,000`), `46,507 -> 43,544` `gzip -9` (`-2,963 B`).
  - `clojure-datafy`: `85,333 -> 84,634` raw (`-699 B`, ceiling `85,000`),
    `24,147 -> 24,019` `gzip -9` (`-128 B`); `clojure-zip`: `104,726 -> 104,025`
    raw (`-701 B`, ceiling `104,500`), `27,975 -> 27,860` `gzip -9` (`-115 B`).
  - New all-types no-growth fixture **`disj-with-meta-all-types`** (constructs
    every collection kind, `defrecord`, `reify`, `Var`, and metadata-bearing
    `fn` and exercises `disj`, `dissoc`, `with-meta`, `vary-meta`, and `clone`):
    `189,518 -> 189,330` raw (`-188 B`, ceiling `189,300` for
    `prepare_application`), `50,862 -> 50,841` `gzip -9` (`-21 B`) — **strictly
    smaller than `master` in both raw and `gzip -9` even when every type is
    live**.
  - Other shrunk ratchet fixtures with tightened advanced ceilings include
    `mapv-count` (`69,637 -> 68,437`, `-1,200 B` raw / `-257 B` `gzip -9`,
    ceiling `68,600`), `features` (`150,581 -> 150,276`, `-305 B` / `-61 B`,
    ceiling `151,000`), `features-direct` (`150,191 -> 149,886`, `-305 B` /
    `-73 B`, ceiling `150,000`), `cljs-test-one` (`161,455 -> 161,295`, `-160 B`
    / `-9 B`, `prepare_application` `160,883 B`, ceiling `161,000`),
    `cljs-pprint-only` (`198,001 -> 197,876`, `-125 B` / `-38 B`, ceiling
    `198,000`), `cljs-pprint-format` (`255,341 -> 255,216`, `-125 B` / `-43 B`,
    ceiling `255,500`), `vary-meta-dead-assoc-fn` (`79,786 -> 79,212`, `-574 B`
    / `-82 B`, ceiling `79,500`), and `filter-both-arities` /
    `filter-1arity-only` / `filter-as-value` (`-1,199` to `-1,200 B` raw /
    `-230` to `-251 B` `gzip -9`, ceilings `69,000` / `68,000` / `77,000`).
- **Standalone probes (`debug compile --optimize advanced`):**
  - `disj-nil-bare` (`(js/console.log (disj) (disj nil) (disj nil :a :b))`):
    `20,510 -> 5,784` raw (`-14,726 B`), `6,357 -> 2,070` `gzip -9` (`-4,287 B`).
  - `wm-sym-bare` (`with-meta` on a symbol with JS metadata): `11,471 -> 9,520`
    raw (`-1,951 B`), `3,421 -> 3,058` `gzip -9` (`-363 B`) — omits
    `vectorCellCopy`, `VectorCellCopy`, `VectorViewCopy`, `mapCellCopy`,
    `setQueueCopy`, `vars`, `metaFunctions`, `ReifyCell`, `reifyCells`.
  - `wm-vec-bare` (`with-meta` on a vector with JS metadata): `13,945 -> 12,633`
    raw (`-1,312 B`), `4,364 -> 4,093` `gzip -9` (`-271 B`).

| Program | light-cljs `27f49d9d` (`1205`) raw | light-cljs `e62555dd` (`1207`) raw | shadow-cljs raw | light-cljs `27f49d9d` `gzip -9` | light-cljs `e62555dd` `gzip -9` | shadow-cljs `gzip -9` |
|---|---:|---:|---:|---:|---:|---:|
| `datafy` (ESM bench) | 85,404 | 84,703 | 100,196 | 24,146 | 24,035 | 21,718 |
| `zip` (ESM bench) | 104,940 | 104,239 | 97,037 | 27,977 | 27,862 | 20,782 |
| `data` (ESM bench) | 142,167 | 133,130 | 113,587 | 38,426 | 36,203 | 23,969 |
| `all-five` (ESM bench) | 167,597 | 156,030 | 121,229 | 46,411 | 43,416 | 26,295 |
| `disj-with-meta-all-types` (`compile`) | 189,518 | 189,330 | — | 50,862 | 50,841 | — |
| `disj-nil-bare` (`debug compile`) | 20,510 | 5,784 | — | 6,357 | 2,070 | — |
| `wm-sym-bare` (`debug compile`) | 11,471 | 9,520 | — | 3,421 | 3,058 | — |
| `wm-vec-bare` (`debug compile`) | 13,945 | 12,633 | — | 4,364 | 4,093 | — |

#### 21-round alternated runtime timings (`265520e7` vs. `27f49d9d`, unreserved)

Measured in Node.js `v26.12.1` across **21 alternated rounds** on clean `git
archive` release V8 binaries `27f49d9d` (SHA-256 `2e64238195e22420...`) and
`265520e7` (SHA-256 `885678247542c2ea...`, load `5.23 -> 3.69` unreserved)
across **58 rows** (24 mixed forward, 24 mixed reverse, 10 isolated; identical
checksums on `58/58`, **`0/58` non-overlapping slower**):

| Case (`21` alternated rounds, load `5.23 -> 3.69` unreserved) | `27f49d9d` median (min-max) | `265520e7` median (min-max) | Ratio |
|---|---:|---:|---:|
| Isolated `disj` arity-2 sorted set (`iso-disj2-sorted`) | 7.68 (7.45-10.13) ms | 8.14 (7.49-8.58) ms | 1.059x (overlap) |
| Isolated `disj` 3-arg sorted set (`iso-disj3-sorted`) | 11.61 (11.14-14.46) ms | 10.07 (9.44-11.21) ms | **0.867x** |
| Isolated `disj` 4-arg sorted set (`iso-disj4-sorted`) | 12.58 (12.25-14.18) ms | 11.24 (10.64-11.96) ms | **0.894x** (no overlap) |
| Isolated `disj` arity-2 hash set (`iso-disj2-hash`) | 7.62 (7.41-7.93) ms | 7.62 (7.33-8.82) ms | 1.001x (overlap) |
| Isolated `disj` arity-2 array set (`iso-disj2-arrset`) | 5.93 (5.76-6.23) ms | 5.90 (5.77-6.13) ms | 0.995x (overlap) |
| Isolated `disj` 4-arg hash set (`iso-disj4-hash`) | 10.66 (10.51-13.23) ms | 10.18 (10.01-16.74) ms | 0.954x (overlap) |
| Isolated `disj` 3-arg `nil` (`iso-disj3-nil`) | 2.71 (2.44-3.00) ms | 1.85 (1.68-2.08) ms | **0.681x** (no overlap) |
| Isolated `with-meta` vec / map / set | 15.72 / 15.88 / 15.78 ms | 15.42 / 15.88 / 15.86 ms | 0.981x / 1.000x / 1.005x (overlap) |
| Mixed forward (24 rows): `disj2-sorted` / `disj3-sorted` / `disj4-sorted` / `disj2-hash` / `disj4-hash` | 8.44 / 10.08 / 7.43 / 6.10 / 7.29 ms | 8.56 / 9.32 / 6.57 / 6.12 / 6.44 ms | 1.014x / 0.925x / 0.884x / 1.004x / **0.882x** (all 24: 0.479x-1.037x, `0/24` slower) |
| Mixed reverse (24 rows): `disj2-sorted` / `disj3-sorted` / `disj4-sorted` / `disj2-hash` / `disj4-hash` | 4.05 / 6.80 / 9.10 / 4.35 / 6.82 ms | 3.98 / 5.56 / 8.10 / 3.91 / 6.61 ms | 0.982x / **0.817x** / **0.890x** / 0.899x / 0.970x (all 24: 0.495x-1.019x, `0/24` slower) |

### After prototype-shared `MetaFnCell` arities and `fnWithMeta.print` (`light-cljs-1217`, `2ad03730` vs. `494b0a5e`)

`MetaFnCell.type` installs `makeIFn`'s 22-entry
`cljs$core$IFn$_invoke$arity$0..21` table and `ifnValues` registration once on
`MetaFnCell.prototype` instead of per `fnWithMeta` call (using
`Object.create(ifnPrototype, {"cljs$lang$kind$$LKEY": {value: 46}})`),
`metaFunctions` drops its unused `.get`, `compilerFormBridge` checks
`metaFunctions.has(v)` to keep `MetaFnCell` rejected in macro forms,
`ifnPrototype.call` checks `methods[args.length]` before `Object.keys` and
`ifnVariadics`, and `fnWithMeta.print` (`effect: fnWithMeta when:
printWriterImpl`) registers kind `46` with `printKind` so printing delegates
to the wrapped function's `#object[...]` path (with `^{...}` when
`*print-meta*` is on).

Measured on clean `git archive` release V8 binaries `2ad03730` (SHA-256
`77a3e2c06c1598f4...`) vs. `master` `494b0a5e` (SHA-256
`54c7dad2618f637c...`), Node.js `v26.12.1`:

- **Sizes (load `2.65` vs. `15.18` unreserved):**
  - `OUT_DIR/js_runtime.js` (`none`/`prepare`): `898,504 -> 897,894` raw
    (`-610 B`), `214,953 -> 214,950` `gzip -9` (`-3 B`).
  - Standard-namespaces ESM bundles: `core-protocols` `69,692 -> 69,678` raw
    (`-14 B`), `20,201 -> 20,198` `gzip -9` (`-3 B`); `all-five`
    `156,030 -> 156,016` raw (`-14 B`), `43,416 -> 43,413` `gzip -9` (`-3 B`);
    the other 7 bundles (`prn`, `math`, `datafy`, `zip`, `data`, `baseline-log`,
    `unused-datafy`) are byte-identical (`+0 B` raw and `gzip -9`).
  - Ratchet fixtures (62 fixtures across `none`, `prepare`, and `advanced`,
    CLI `--load-tests --no-elide-asserts --no-cache`): **`0/62` grow raw at any
    level** (`none` and `prepare`: all `62/62` shrink `-598 B` raw; `advanced`:
    `18/62` shrink `-8` to `-78 B` raw, `44/62` unchanged `+0 B`). Under
    `gzip -9` (which also includes per-build random 8-char runtime-key jitter
    when comparing independent compilations):
    - On the earlier pre-`fnWithMeta.print` commit (`8af5ea28`), 6 fixtures
      grew `1-6 B` under `gzip -9` while shrinking `14-405 B` raw (`advanced`:
      `cljs-test-one` `+2`, `disj-with-meta-all-types` `+5`, `std-all-five`
      `+1`, `vary-meta-many-sites` `+3`; `none`: `clojure-core-protocols` `+4`,
      `pure-defs` `+6`), accepted as compression noise.
    - With `fnWithMeta.print` (`2ad03730`), `8/62` `advanced` fixtures grow
      `+1` to `+30 B` under `gzip -9` (`+1` to `+31 B`, largest `cljs-test-one`
      `+31 B`, in independent review; about `10-30 B` is the real `gzip -9`
      cost of the conditional `fnWithMeta.print` unit, accepted in exchange for
      `#object[...]` printing) while shrinking `-8` to `-78 B` raw
      (`std-all-five` `+1`, `vary-meta-many-sites` `+10`,
      `implements-with-meta-both-branches` `+10`, `cljs-pprint-format` `+11`,
      `record-dissoc-with-into` `+18`, `disj-with-meta-all-types` `+19`,
      `vary-meta-dead-assoc-fn` `+21`, `cljs-test-one` `+30`; `8/18` other
      changed rows shrink `-2` to `-10 B` and `2/18` are `+0 B`), while
      `none`/`prepare` show `27/62` and `25/62` small `+1` to `+55 B`
      random-key `gzip -9` deltas despite `OUT_DIR/js_runtime.js` shrinking
      `-3 B` `gzip -9`.
    - Fourteen changed `advanced` ceilings tighten to the next 100 bytes
      (`disj-with-meta-all-types` `189,111 -> 189,103 B`, ceiling
      `189,300 -> 189,200`; `vary-meta-as-value` `68,966 -> 68,888 B`, ceiling
      `69,000 -> 68,900`).
- **11-round alternated runtime timings (load `2.26 -> 1.99` unreserved,
  `0/16` non-overlapping slower):**

| Case (`11` alternated rounds, unreserved) | `494b0a5e` median (min-max) | `2ad03730` median (min-max) | Ratio |
|---|---:|---:|---:|
| Repro `wm-fn` (`20 x 40,000` `(with-meta mf {:i i})` calls) | 1748.0 (1720.5-1845.8) ms | 149.8 (145.9-154.0) ms | **0.086x (11.67x faster)** |
| Isolated `MetaFnCell` calls `iso-0` / `iso-1` / `iso-2` / `iso-3` / `iso-v` | 86.68 / 88.11 / 87.58 / 89.11 / 22.45 ms | 11.05 / 12.10 / 12.45 / 13.82 / 7.19 ms | **0.13x / 0.14x / 0.14x / 0.16x / 0.32x** |
| Mixed arity-1 plain->meta (`mix1-a-plain` / `mix1-a-meta`) | 2.47 (2.44-2.53) / 88.25 (86.27-89.40) ms | 2.43 (2.39-2.95) / 12.02 (11.77-13.87) ms | 0.98x (overlap) / **0.14x** |
| Mixed arity-1 meta->plain (`mix1-b-meta` / `mix1-b-plain`) | 88.34 (87.54-89.64) / 2.09 (1.99-2.30) ms | 13.63 (12.92-13.83) / 2.04 (1.96-2.16) ms | **0.15x** / 0.98x (overlap) |
| Mixed arity-2 plain->meta (`mix2-a-plain` / `mix2-a-meta`) | 2.17 (2.10-2.27) / 87.62 (86.94-89.32) ms | 2.18 (2.01-2.33) / 12.45 (12.09-12.94) ms | 1.01x (overlap) / **0.14x** |
| Mixed arity-2 meta->plain (`mix2-b-meta` / `mix2-b-plain`) | 87.91 (86.11-89.82) / 2.19 (2.13-2.51) ms | 12.29 (12.03-12.78) / 2.21 (2.15-2.40) ms | **0.14x** / 1.01x (overlap) |
| Slot consumers `filter-m` / `reduce-m` | 18.43 (18.02-19.23) / 16.84 (16.60-17.16) ms | 3.26 (3.22-3.55) / 2.35 (2.25-2.44) ms | **0.18x / 0.14x** |

## Build time and Node.js load time (unreserved)

### Clean build (`advanced` / `release`, `89d65bd4`, 5 alternated rounds, unreserved)

| Program | light-cljs wall | light-cljs peak memory | shadow-cljs wall (fresh Java Virtual Machine) | shadow-cljs peak memory | 1-minute load before |
|---|---:|---:|---:|---:|---:|
| `prn` | 20.0 ms (18.6-21.6) | 18.8 MB (18.6-18.9) | 8.940 s (8.721-10.396) | 1149.5 MB (1095.9-1241.6) | 7.95-14.11 |
| `math` | 53.3 ms (49.5-54.1) | 47.5 MB (46.4-48.3) | 9.186 s (8.894-11.246) | 1122.9 MB (1096.1-1292.8) | 7.60-14.22 |
| `core-protocols` | 47.5 ms (45.3-47.8) | 42.9 MB (42.9-44.0) | 9.080 s (8.888-9.989) | 1114.2 MB (1095.4-1143.4) | 7.95-14.90 |
| `datafy` | 48.2 ms (45.6-49.9) | 44.7 MB (44.3-45.0) | 9.115 s (8.955-10.113) | 1166.9 MB (1124.6-1237.9) | 7.95-15.06 |
| `zip` | 54.3 ms (50.4-56.4) | 54.0 MB (53.8-55.8) | 8.915 s (8.852-10.702) | 1116.0 MB (1057.5-1169.9) | 7.95-14.97 |
| `data` | 52.2 ms (50.8-55.6) | 43.8 MB (43.6-44.3) | 8.996 s (8.912-9.996) | 1115.8 MB (1017.1-1174.4) | 7.95-15.58 |
| `all-five` | 66.0 ms (65.2-71.5) | 59.9 MB (58.0-61.7) | 9.293 s (9.121-9.682) | 1146.7 MB (1097.8-1177.4) | 7.95-14.62 |

### Rebuild, nothing changed: `compile` (cached, `89d65bd4` + `d49c857cb`, 5 alternated rounds, unreserved)

Both compilers use the same `light-cljs.edn` (`:target :esm`) and `shadow-cljs.edn` (`:target :node-script`) build definitions as the other scenarios, with a warm per-build cache (`light-cljs compile <id> --cache-dir ...` vs. `clojure -M:shadow compile <id>`):

| Program | light-cljs `compile` wall | light-cljs `compile` peak memory | shadow-cljs `compile` wall (fresh Java Virtual Machine) | shadow-cljs `compile` peak memory | 1-minute load before |
|---|---:|---:|---:|---:|---:|
| `prn` | 22.2 ms (21.9-24.5) | 19.6 MB (19.5-19.9) | 5.552 s (4.576-8.117) | 657.2 MB (581.6-756.9) | 12.59-18.73 |
| `math` | 25.3 ms (24.1-28.8) | 22.8 MB (22.7-23.1) | 5.268 s (4.421-6.528) | 649.3 MB (576.6-752.4) | 12.59-18.73 |
| `core-protocols` | 23.2 ms (22.7-25.3) | 19.4 MB (19.3-19.5) | 6.153 s (4.379-6.706) | 612.7 MB (606.8-675.7) | 12.22-18.73 |
| `datafy` | 26.2 ms (21.8-35.9) | 20.2 MB (20.1-20.5) | 5.852 s (4.356-6.006) | 598.0 MB (585.9-746.7) | 11.65-18.73 |
| `zip` | 25.4 ms (22.8-38.5) | 21.0 MB (20.9-21.2) | 5.032 s (4.491-5.677) | 635.1 MB (589.6-760.2) | 11.67-18.82 |
| `data` | 26.3 ms (24.4-29.7) | 20.8 MB (20.8-21.0) | 5.548 s (5.020-7.204) | 617.4 MB (580.7-757.4) | 11.06-18.77 |
| `all-five` | 31.6 ms (29.4-113.7) | 25.6 MB (25.3-26.4) | 5.634 s (4.350-7.137) | 648.3 MB (610.9-754.9) | 10.65-18.75 |

### Rebuild, nothing changed: `release` (cached, `89d65bd4` + `d49c857cb`, 5 alternated rounds, unreserved)

Like-for-like cached `release` rebuilds (`light-cljs release <id> --cache-dir ...`, which reuses its cached final output, vs. `clojure -M:shadow release <id>`, which reuses cached namespace compilation (`0 compiled`) and still runs Closure Compiler):

| Program | light-cljs `release` wall | light-cljs `release` peak memory | shadow-cljs `release` wall (fresh Java Virtual Machine) | shadow-cljs `release` peak memory | 1-minute load before |
|---|---:|---:|---:|---:|---:|
| `prn` | 9.8 ms (7.8-69.2) | 10.2 MB (10.2-11.1) | 7.905 s (6.398-8.778) | 746.8 MB (657.5-964.1) | 10.04-18.77 |
| `math` | 12.1 ms (9.5-16.8) | 12.7 MB (12.5-13.0) | 7.646 s (6.888-11.162) | 762.5 MB (673.3-996.9) | 9.40-18.75 |
| `core-protocols` | 10.7 ms (8.4-14.0) | 10.7 MB (10.6-10.8) | 8.257 s (7.089-8.813) | 747.5 MB (704.1-967.0) | 10.04-18.75 |
| `datafy` | 11.8 ms (8.3-13.1) | 10.8 MB (10.6-11.1) | 7.841 s (7.175-11.056) | 815.4 MB (628.3-959.1) | 10.04-18.75 |
| `zip` | 12.1 ms (8.6-12.9) | 11.5 MB (11.3-11.6) | 7.951 s (7.095-10.544) | 904.3 MB (622.4-934.7) | 10.04-19.40 |
| `data` | 13.2 ms (9.7-13.8) | 12.3 MB (12.1-12.3) | 8.167 s (6.931-9.865) | 744.2 MB (639.4-886.2) | 10.04-19.70 |
| `all-five` | 20.9 ms (12.8-71.6) | 15.0 MB (14.7-15.5) | 8.122 s (7.714-9.865) | 849.8 MB (649.6-1003.3) | 10.04-20.72 |

### shadow-cljs `compile` in one resident Java Virtual Machine (nothing changed, 5 rounds, unreserved)

Measured in one resident Java Virtual Machine (`975.7 MB` process peak memory) after two warm-up builds of every target:

| Program | Wall time | Java Virtual Machine processor time | 1-minute load before |
|---|---:|---:|---:|
| `prn` | 234.5 ms (218.5-280.1) | 378.0 ms (361.6-424.2) | 7.87-8.12 |
| `math` | 234.4 ms (207.5-267.5) | 429.1 ms (340.9-509.8) | 7.87-8.12 |
| `core-protocols` | 231.9 ms (209.8-258.6) | 365.8 ms (343.5-384.2) | 7.56-8.12 |
| `datafy` | 246.8 ms (211.6-273.9) | 406.6 ms (301.9-473.1) | 7.56-8.12 |
| `zip` | 227.9 ms (203.1-245.8) | 391.2 ms (372.8-511.4) | 7.56-8.12 |
| `data` | 243.3 ms (210.8-251.5) | 349.9 ms (322.4-400.1) | 7.56-8.12 |
| `all-five` | 225.8 ms (209.2-271.7) | 368.4 ms (334.3-390.2) | 7.56-8.12 |

### Node.js load time (`advanced` / `release`, `89d65bd4`, 5 alternated rounds, unreserved)

| Program | light-cljs first output | light-cljs wall | light-cljs peak memory | shadow-cljs first output | shadow-cljs wall | shadow-cljs peak memory | 1-minute load before |
|---|---:|---:|---:|---:|---:|---:|---:|
| `prn` | 57.3 ms (53.7-59.8) | 59.7 ms (55.9-62.9) | 43.1 MB (42.5-43.5) | 56.4 ms (55.0-60.7) | 58.9 ms (57.2-64.3) | 43.0 MB (42.5-44.4) | 7.51-7.56 |
| `math` | 54.9 ms (52.4-67.8) | 57.1 ms (54.8-71.1) | 42.7 MB (42.5-44.0) | 57.8 ms (54.9-66.6) | 60.0 ms (57.1-69.0) | 43.2 MB (42.7-44.7) | 7.51-7.56 |
| `core-protocols` | 57.7 ms (55.9-62.1) | 60.1 ms (58.1-64.9) | 44.5 MB (44.2-46.1) | 58.5 ms (56.3-64.2) | 60.9 ms (58.8-67.4) | 44.1 MB (43.5-44.8) | 7.51-7.56 |
| `datafy` | 57.8 ms (57.0-61.6) | 60.5 ms (59.5-64.8) | 45.2 MB (45.0-45.7) | 60.6 ms (56.0-65.0) | 63.0 ms (58.2-69.0) | 43.1 MB (43.0-45.5) | 7.51-7.56 |
| `zip` | 58.4 ms (57.1-63.7) | 60.8 ms (59.7-66.8) | 44.2 MB (43.7-45.3) | 58.6 ms (56.5-65.1) | 61.3 ms (59.2-68.1) | 43.6 MB (43.1-45.2) | 7.51-7.56 |
| `data` | 62.0 ms (60.9-64.1) | 64.5 ms (63.2-67.5) | 46.5 MB (46.0-47.2) | 59.5 ms (58.7-69.7) | 61.8 ms (61.0-74.4) | 44.0 MB (43.6-45.8) | 7.51-7.56 |
| `all-five` | 63.0 ms (60.9-68.5) | 65.9 ms (63.4-72.1) | 47.1 MB (46.7-49.0) | 59.3 ms (58.0-69.1) | 61.5 ms (60.5-72.7) | 44.6 MB (44.1-46.4) | 7.51-7.56 |

## Wins and losses summary (`light-cljs-1199`)

### Where light-cljs wins

- **Clean build time and peak memory (every program):** `20.0-66.0 ms` wall at `18.8-59.9 MB` peak memory vs. shadow-cljs `8.915-9.293 s` (fresh Java Virtual Machine) at `1,114.2-1,166.9 MB` peak memory (**141x-447x faster**, **19x-61x lower peak memory**). Requiring a bundled standard namespace adds `+27.5` to `+46.0 ms` to a clean build (mostly fixed V8 macro-host startup for JavaScript-expanded macros such as `defprotocol`/`extend-protocol`/`defrecord`/`assert`).
- **Cached rebuild, nothing changed (every program, like-for-like `compile` and `release`, including vs. resident Java Virtual Machine `compile`):**
  - `compile`: `22.2-31.6 ms` at `19.4-25.6 MB` peak memory vs. shadow-cljs command-line `compile` `5.032-6.153 s` (`598.0-657.2 MB`, **178x-265x faster**, **25x-34x lower peak memory**) and resident-Java-Virtual-Machine shadow-cljs `compile` `225.8-246.8 ms` (`975.7 MB` resident process, **7.1x-10.6x faster** at **38x-50x lower peak memory**).
  - `release`: `9.8-20.9 ms` at `10.2-15.0 MB` peak memory (reusing cached output) vs. shadow-cljs command-line `release` `7.646-8.257 s` (`744.2-904.3 MB`, **389x-807x faster**, **57x-79x lower peak memory**).
- **Output size on `prn`, `math`, and unused requires:** `prn` is `28,747` vs. `90,085` raw (`3.1x` smaller) and `8,606` vs. `19,295` `gzip -9` (`2.2x` smaller); `math` is `28,480` vs. `90,363` raw (`3.2x` smaller, `-267` vs. `+278` delta) and `8,675` vs. `19,455` `gzip -9` (`+69` vs. `+160` delta); `unused-datafy` (after `light-cljs-1199`) is `197` vs. `89,379` raw (`+0` delta, `454x` smaller) and `193` vs. `19,023` `gzip -9`.
- **Output size on `core-protocols` (after `light-cljs-1201`):** `69,692` vs.
  `96,991` raw (`27,299` bytes smaller) and `20,201` vs. `20,628` `gzip -9`
  (`427` bytes smaller), though delta vs. `prn` still loses (below). `datafy`
  also now beats shadow-cljs on raw size (`95,652` vs. `100,196`, `4,544` bytes
  smaller) while still losing on `gzip -9` (below).

### Within unreserved noise (overlapping min-max ranges)

- **Node.js load time (first output and total wall time, all seven programs):** every program's min-max range overlaps between light-cljs and shadow-cljs under unreserved load (`math` `-2.9 ms` median, `datafy` `-2.8 ms`, `core-protocols` `-0.8 ms`, `zip` `-0.2 ms`, `prn` `+0.9 ms`, `data` `+2.5 ms`, `all-five` `+3.7 ms` on first output). Differences in both directions fall within unreserved noise, so none are claimed as wins; the largest slower medians (`data` `+2.5 ms` first output / `+2.7 ms` wall and `all-five` `+3.7 ms` first output / `+4.4 ms` wall) track those programs' larger emitted bundles.

### Where light-cljs loses (and `--size-report` causes)

1. **Unused `clojure.datafy` require (`unused-datafy`: baseline `+49,127` raw / `+14,315` `gzip -9` vs. shadow-cljs `+0` / `+1`) — FIXED in `light-cljs-1199`:**
   - Baseline `--size-report`: `385` of `2,342` runtime units (`49,062` runtime bytes) kept by `rt$extendType` (`97` units, `11,016 B`), `rt$Var (extended)` (`274` units, `36,386 B`), `rt$ExceptionInfo` (`830 B`), `rt$Reduced` (`294 B`), `rt$Delay` (`231 B`), `rt$Atom` (`148 B`), and `rt$Volatile` (`78 B`).
   - Cause & fix: rapid type analysis (`src/rta.rs`) stripped all method bodies from the seven top-level `extend-protocol` calls, but previously only dropped empty `extend-type` forms targeting earlier program types or string host type names. Extending `Walker::quiet_target` in `src/rta.rs` to also drop discarded empty `extend-type` forms on unreplaced runtime constructors (`CoreFn` with uppercase runtime names) and unmodified standard ECMAScript built-in constructors (`js/Error`, `js/Map`, `js/Array`, etc.) reduced `unused-datafy` from `49,324` raw (`14,507` `gzip -9`) to **`197` raw (`193` `gzip -9`, 0 runtime units)**, matching `baseline-log`.
2. **`core-protocols` (baseline `gzip -9` `24,435` vs. `20,628`, `+3,807 B`; raw delta `+55,520` vs. `+6,906`) — `extendType` root FIXED in `light-cljs-1201`:**
   - Baseline `--size-report`: `645` of `2,342` runtime units (`82,720` runtime
     bytes); `rt$extendType` kept `308` units (`34,863 B`) including
     core-protocol patching (`coreProtocolNames`, `coreProtocolsByName`,
     `extendedMethod`, `externalMethod`, `protocolHooks.satisfies`,
     `protocolHooks.implements`, `builtinCoreImplementation`, `isCoreExtension`,
     `markSeqSlot`, and `extendType`-triggered `cons.equiv`/`count.seqs`
     sequence hooks) even though only program-defined protocols (`Datafiable`,
     `Navigable`) are extended.
   - Fix (`light-cljs-1201`): at `advanced`, `extend-type`, `extend-protocol`,
     and `specify!` forms that touch only program-defined protocols route
     through `extendUserHost`, `extendUserType`, or `installUserMethods` instead
     of `extendType` or `extendInstance`. `core-protocols` drops from `84,267`
     to **`69,692` raw** (`-14,575 B`, delta `+40,945` vs. `prn`) and from
     `24,435` to **`20,201` `gzip -9`** (`-4,234 B`, beating shadow-cljs's
     `20,628 B`), `645 -> 477` runtime units (`82,720 -> 68,170` runtime bytes),
     with `rt$extendUserHost` keeping `1` unit (`1,071 B`). The remaining
     `+40,945 B` delta over `prn` comes from `defrecord` (`rt$defineType` /
     `rt$recordMethods`) plus `rt$arrayMapOfLiteral(...)`.
3. **`zip` (after `light-cljs-1210`: raw `104,924` vs. `97,037`, `+7,887 B`; `gzip -9` `27,954` vs. `20,782`, `+7,172 B`; baseline `124,863` / `32,531`) — `withMeta` root FIXED in `light-cljs-1202`, `vec` root FIXED in `light-cljs-1203`, `seqToMap` root FIXED in `light-cljs-1210`:**
   - Baseline `--size-report`: `828` of `2,342` runtime units (`122,930` runtime bytes) driven by two independent roots:
     - `rt$withMeta` kept `202` units (`31,910 B`, including shared collection/seq units also reached by `rt$seq` and `rt$vec(...)`), pulling `fnWithMeta` -> `apply` (`2,538 B`), `applyDirect` (`1,376 B`), `applyFixed` (`816 B`), `ifnInvokeEntry` (`368 B`), `ifnPrototype` (`305 B`), `makeIFn`, `MetaFnCell`, and `applyTo`.
     - Fix (`light-cljs-1202`): at `advanced`, when `with-meta` is not replaced, `with-meta` calls, reader metadata (`ExprKind::WithMeta`), and constant-pool `Composite::WithMeta` entries whose target's inferred type contains neither `fn` nor `host` route through `collectionWithMeta`, `inference.rs` preserves non-function return types for `vec`/`set`/`with-meta` when core slots are runtime-only and no custom `IVector`/`ITransientCollection`/`ISet`/`IWithMeta` exists, and `vec`/`set` strip metadata through `collectionWithMeta` (deferring extended function targets to `protocolHooks.clearMeta`). `zip` drops from `124,845` to **`117,561` raw** (`-7,284 B`, `-7,302 B` vs. baseline) and from `32,526` to **`30,545` `gzip -9`** (`-1,981 B`), `828 -> 809` runtime units (`122,912 -> 115,639` runtime bytes), with `rt$collectionWithMeta(...)` keeping `51` units (`6,731 B`) and omitting `withMeta`, `fnWithMeta`, `apply`, `applyDirect`, `applyFixed`, `applyTo`, `makeIFn`, `MetaFnCell`, `ifnPrototype`, and `ifnInvokeEntry`.
     - Fix (`light-cljs-1203`): at `advanced`, direct 1-arity `(vec x)` calls route through `vecDirect` when `vec` is not replaced, core slots are runtime-only, and emitted program code defines no `IVector`, `IMapEntry`, `IReduce`, or `IIterable` implementation and references no `eduction`, `array-chunk`, `-chunked-first`, or escaping `chunk-first`/`chunk`. In `zip`, `rt$vecDirect(...)` now keeps `2` units (`807 B`: `vecDirect` `688 B` and `makeMap.vec` `119 B`) and demands none of `vec`, `into`, `transduce`, `transient`, `persistentBang`, `conjBangOwn`, or map/set transients.
     - Fix (`light-cljs-1210`): `seqToMap` splits into `seqToMap.into` (`when: into`) and `seqToMap.direct` (`unless: into`), so `clojure.zip/up` no longer pulls `into`, `transduce`, or map/set transients through `rt$seqToMap(...)` (`154 -> 53` units, `26,220 -> 13,320 B`). `zip` drops from `118,236` (`117,561` pre-`1203`) to **`104,924` raw** (`-13,312 B` vs. `1203`, `-19,939 B` vs. baseline) and from `30,809` (`30,545` pre-`1203`) to **`27,954` `gzip -9`** (`-2,855 B` vs. `1203`, `-4,577 B` vs. baseline), `810 -> 709` runtime units (`116,311 -> 103,027` runtime bytes).
     - Fix (`light-cljs-1213`): `chunkReduce` loops to `chunk.end` and returns `call0(rf)` on empty 2-arity chunks (using ternary `init = i < end ? arr[i++] : call0(rf)`), `vecDirect` guards `-drop-first`/`.chunk`/`.-chunk` and also handles kind `18` (`ArrayChunk`) directly so string-keyed chunk access (`aget`, `unchecked-get`, `js/Reflect.get`) works at `advanced` without disabling `vecDirect`. Re-measured on release V8 binaries `481bccc4` (SHA-256 `b03d6a0cafde9766...`, load `9.71` unreserved) vs. `master` `6a6ff77a` (SHA-256 `3ac00cc34c183ee7...`, load `3.57` unreserved): `prn` (`28,747` / `8,606`), `math` (`28,480` / `8,675`), `core-protocols` (`69,692` / `20,201`), `datafy` (`95,650` / `26,873`), `baseline-log` (`197` / `192`), and `unused-datafy` (`197` / `193`) are unchanged (`0 B`); `zip` (`104,924 -> 104,941` raw, `27,954 -> 27,981` `gzip -9`), `data` (`142,764 -> 142,781` raw, `38,529 -> 38,549` `gzip -9`), and `all-five` (`182,216 -> 182,233` raw, `49,337 -> 49,359` `gzip -9`) grow `+17 B` raw (`+20` to `+27 B` `gzip -9`; `chunkReduce` shrinks `-5 B` to `237-238 B`, `vecDirect` adds `+22 B` to `710-711 B`), with zero ratchet ceiling changes. Across 7 alternated rounds (load `5.66 -> 5.26` unreserved), isolated (`0.98x-1.02x`), 2-order mixed `vecDirect` (`0.97x-1.06x`), and 2-order mixed chunked walks (`1.00x-1.01x`) stay at parity with `master` with overlapping min-max ranges across every case.
     - Fix (`light-cljs-1215`): `seqToMap.direct`'s `fin` constructs a fresh `new ArrayMapCell(s.a.length >> 1, s.a)` instead of mutating `s.b.cnt$LKEY` in place (and drops `b` from `s`), keeping `ArrayMapCell.cnt$LKEY` as V8 `const data field 0` and eliminating all 15 `dependent field type constness changed` deoptimizations in forward-order mixed-shape programs. Re-measured on release V8 binary `b2f154ca` (SHA-256 `f901cdeba564d15a...`, load `4.77` unreserved): `zip` drops `104,941 -> 104,940` raw (`-1 B`) and `27,981 -> 27,977` `gzip -9` (`-4 B`), `seq-to-map-destructuring` drops `57,738 -> 57,737` raw (`-1 B`) and `15,629 -> 15,624` `gzip -9` (`-5 B`), every other program is unchanged (`0 B` raw and `gzip -9`), zero ratchet ceilings change, and every consumer row across both shape orders and isolated runs measures within noise of pre-`1210` `5ab9d3e8` while all builder rows stay at parity with `master` `404b20ce`.
4. **`datafy` (after `light-cljs-1207`: raw `84,703` vs. `100,196`, `-15,493 B`; `gzip -9` `24,035` vs. `21,718`, `+2,317 B`; baseline `109,883` / `30,972`):**
   - After `light-cljs-1201` (`-14,231 B` raw, `-4,094 B` `gzip -9`,
     `809 -> 706` runtime units, `108,392 -> 94,180` runtime bytes;
     `rt$extendUserHost` `1` unit / `1,071 B`, `rt$extendUserType` `2` units /
     `543 B`), `light-cljs-1202` (which routes `with-meta` on `[(deref r)]`
     to `rt$collectionWithMeta(...)`), `light-cljs-1206` (which splits `Var`
     into a prototype carrier plus `values` effects `Var.ctor` and
     `Var.prototype`, cutting `rt$Var (extended)` from `6` units / `781 B` to
     `1` unit / `20 B`, `-767 B` raw / `-201 B` `gzip -9`, `706 -> 701` units),
     `light-cljs-1204` (`-9,479 B` raw, `-2,526 B` `gzip -9`, `701 -> 653`
     runtime units, `93,410 -> 83,943` runtime bytes; lowering
     `(vary-meta v assoc ::obj x)` inside `(if (implements? IWithMeta v) ...)`
     to `rt$collectionWithMeta(v, rt$assocSite(rt$meta(v), k0, x))` and
     dropping `varyMeta`, `withMeta`, `fnWithMeta`, `MetaFnCell`,
     `MetaFnCell.type`, `fnWithMeta.meta`, the escaped `rt$assoc` value root,
     and `apply`/`applyDirect`/`applyFixed` entirely), and `light-cljs-1207`
     (`-701 B` raw, `-111 B` `gzip -9`, `649` of `2,364` units, `83,244`
     runtime bytes; dropping `setQueueCopy`, `setCellOf`, `treeSetOf`,
     `metaFunctions`, `ReifyCell`, `reifyCells`, and `prototypeCopy` from
     `rt$collectionWithMeta(...)`), the remaining size comes from
     `rt$implementsProtocol(...)` (`241` units, `22,295 B`),
     `rt$assocSite(...)` (`258` units, `35,423 B`), and
     `rt$collectionWithMeta(...)` (`7` units, `2,079 B`).
5. **`data` (after `light-cljs-1207`: raw `133,130` vs. `113,587`, `+19,543 B`; `gzip -9` `36,203` vs. `23,969`, `+12,234 B`; baseline `172,334` / `46,298`) and `all-five` (after `light-cljs-1207`: raw `156,030` vs. `121,229`, `+34,801 B`; `gzip -9` `43,416` vs. `26,295`, `+17,121 B`; baseline `185,924` / `50,432`):**
   - After `light-cljs-1201`, `light-cljs-1202`, `light-cljs-1203`, `light-cljs-1210`, `light-cljs-1213`, `light-cljs-1215`, `light-cljs-1214`, `light-cljs-1206`, `light-cljs-1204`, `light-cljs-1205`, and `light-cljs-1207` (`data`:
     `1,149 -> 1,052 -> 1,042 -> 943 -> 941 -> 891` runtime units, `167,619 -> 156,006 ->
     154,656 -> 138,124 -> 138,140 -> 137,531 -> 128,519` runtime bytes; `all-five`:
     `1,231 -> 1,211 -> 1,213 -> 1,214 -> 1,116 -> 1,111 -> 1,104 -> 1,102 -> 1,045` units,
     `177,209 -> 172,689 -> 172,731 -> 173,538 -> 173,528 -> 160,951 ->
     160,171 -> 159,525 -> 158,916 -> 147,377` runtime bytes, `-12,618 B` raw / `-2,435 B`
     `gzip -9` in `1214`, `-786 B` raw / `-165 B` `gzip -9` in `1206`, `-622 B`
     raw / `-220 B` `gzip -9` in `1204`, `-614 B` / `-610 B` raw in `1205`, then
     `-9,037 B` raw / `-2,223 B` `gzip -9` on `data` and `-11,567 B` raw /
     `-2,995 B` `gzip -9` on `all-five` in `1207`), the remaining size comes from:
     - `rt$remove(...)` — **FIXED in `light-cljs-1205`**: standalone 2-arity `remove` (`-17,164 B` raw / `-4,255 B` `gzip -9`, `266 -> 174` units) and `filter` (`-10,413 B` raw / `-2,448 B` `gzip -9`, `253 -> 173` units) select `filterSeq.unchunked` and drop `complement`/`apply`, transducers, and chunk/range units; `data` (`-614 B` raw / `-123 B` `gzip -9`) and `all-five` (`-610 B` raw / `-128 B` `gzip -9`) drop `remove`, `filter`, `complement`, `reducingFunction`, and `collectionArity` (the earlier 99-unit attribution in `data`/`all-five` was a first-root ordering artifact; `transform`/`fixedFn1`/`fixedFn2` and chunk/range units remain independently rooted by `rt$mapSeq(...)`, `rt$reduce(...)`, `rt$range(...)`, `rt$partial(...)`, and `rt$vectorOfTail(...)`). Follow-up for folding single-alternative `let x; x = ...` manifest bindings: **`light-cljs-1216`**.
     - `rt$disj` (`2` units, `779 B` after `light-cljs-1207`, down from `100` units / `14,826 B` in `data` and `92` units / `13,952 B` in `all-five`) — **FIXED in `light-cljs-1207`**: multi-key `disjOf` and `disjPath` dispatch through the existing `ISet/-disjoin` prototype slots (`PersistentHashSetValue.disjoinSlot` and `treeSetConstructor.disjoinSlot`), dropping `setDisjoin`, `PersistentHashSetValue`, `setPrototype`, `makeSet`, `HashSetCell`, `dissoc`, `dissocOf`, `arrayMapDissoc`, `hashMapDissoc`, `hashNodeRemove` (plus `recordMethods.dissoc`/`recordDissoc`/`recordDissoc.direct` in `all-five`), and `collectionWithMeta`/`copyCollection`/`clone` drop `setQueueCopy`, `metaFunctions`, `ReifyCell`, `prototypeCopy` (plus `reifyCells` in `data`/`datafy`/`zip`). Remaining `rt$assocSite(...)` (`244` units, `34,742 B` in `data` / `233` units, `34,316 B` in `all-five`) carries only live vector/map machinery. Follow-up for fast `with-meta` on functions: **FIXED in `light-cljs-1217`** (`1748.0 -> 149.8 ms`, `11.67x` faster on the `wm-fn` repro; `0.13x-0.32x` on isolated, mixed-order, and `filter`/`reduce` `MetaFnCell` calls with `0/16` non-overlapping regressions; `core-protocols` and `all-five` each `-14 B` raw / `-3 B` `gzip -9`).
     - `rt$apply(...)` (`155` units, `25,108 B` in `data`, where `clojure.data` calls `(apply max (keys m))` and `(apply max-key ...)`; `36` units, `7,731 B` in `all-five` where shared units are attributed earlier to `rt$extendType`).
     - Note on property names: keyed runtime property names are already given short per-build names at `advanced` (`light-cljs-1048`); in `data`, only `120` unkeyed host-facing `cljs$*` names (`cljs$lang$maxFixedArity`, `cljs$core$IFn$_invoke$arity$N`, `cljs$lang$applyTo`, and protocol lookup keys) appear, totalling `3,446` raw bytes.
6. **Node.js load peak memory:** light-cljs uses higher peak memory than shadow-cljs with non-overlapping min-max ranges on `data` (`46.5` vs. `44.0 MB`, `+2.5 MB`, ranges `46.0-47.2` vs. `43.6-45.8 MB`) and `all-five` (`47.1` vs. `44.6 MB`, `+2.5 MB`, ranges `46.7-49.0` vs. `44.1-46.4 MB`), a `+2.1 MB` higher median on `datafy` (`45.2` vs. `43.1 MB`, ranges `45.0-45.7` vs. `43.0-45.5 MB`), and smaller higher medians within overlapping ranges on `zip` (`44.2` vs. `43.6 MB`, `+0.6 MB`), `core-protocols` (`44.5` vs. `44.1 MB`, `+0.4 MB`), and `prn` (`43.1` vs. `43.0 MB`, `+0.1 MB`). Only `math` has a lower median (`42.7` vs. `43.2 MB`, `-0.5 MB`, overlapping ranges). The larger peak memory on `datafy`, `data`, and `all-five` tracks their larger emitted bundles (`109.9-185.9 KB` vs. `100.2-121.2 KB`).

## After multi-key `disjPath` per-key fallback (`light-cljs-1218`, `7c1d5764` vs. `513d978a`)

Multi-key `disj` inside macros and demand-driven runtime sessions threw on
customised sets; it now behaves like repeated single-key `disj`.

Specifically, `disjPath` (`operationPaths.disj`, active under
`setDeclarationDemand` in the demand-driven compiler/macro runtime and runtime
test oracle) now reuses its initial
`protocolHooks.builtin(value, methodKeys[54], 2)` lookup for the first key and
falls back to `disj(r, k)` on subsequent keys whenever the per-key lookup
returns falsy (matching `dissocPath` and repeated single-key `disj`), fixing
the `TypeError: Cannot read properties of undefined (reading 'call')` thrown
when a `specify!`-customised or `extend-type`-extended set's `-disjoin`
returned a plain set, `nil`, or a non-set on 2-4 key `disj`. Slot-first
multi-key `disjOf` on `master` (`513d978a`) already skips its single-call
shortcut whenever `protocolHooks.builtin` returns a custom `-disjoin` (both
`specify!` and `extend-type` on `PersistentHashSet` and `PersistentTreeSet`)
and loops `disj` per key.

Measured on fresh release V8 binaries `7c1d5764` (SHA-256 `9614072de2a8c43a...`)
vs. clean `git archive` `master` `513d978a` (SHA-256 `1f4ff7d2ed4950b2...`),
Node.js `v26.12.1`, Babashka `v1.13.230`:

- **Sizes (load `66.71` / `46.65` unreserved):**
  - Full runtime file `OUT_DIR/js_runtime.js` (`none`/`prepare`):
    `897,894 -> 897,883` raw (`-11 B`), `214,950 -> 215,002` `gzip -9`
    (`+52 B`; accepted as the compression cost of the per-key fallback in
    `disjPath`, analogous to `1217`'s accepted `gzip -9` cost for
    `fnWithMeta.print`).
  - Standard-namespaces ESM bundles (`prn`, `math`, `core-protocols`, `datafy`,
    `zip`, `data`, `all-five`, `baseline-log`, `unused-datafy`): all `9/9`
    byte-identical (`+0 B` raw and `gzip -9`).
  - Ratchet fixtures (`size_ratchet::emitted_sizes_stay_under_their_ceilings`):
    `0` fixtures grow raw at any level (`none` and `prepare`: all shrink `-11 B`
    raw; `advanced`: all unchanged `+0 B` raw; zero ceilings changed).
  - Plain multi-key `disj` `advanced` output (both
    `(disj (into #{} (range 32)) 1 2 3 4)` at `103,781 B` and
    `(disj (apply sorted-set (range 32)) 1 2 3 4)` at `97,399 B`):
    byte-identical apart from the per-build runtime key (`disjPath` is never
    referenced without `slotWrites` or `setDeclarationDemand` hooks).
- **11-round alternated runtime timings on plain hash and sorted sets
  (1-4 keys; 12 isolated + 12 mixed forward + 12 mixed reverse = `36` rows;
  load `76.26 -> 118.17` unreserved; `36/36` identical checksums):**
  - The no-slowdown conclusion rests on the fact that plain `advanced` output
    is byte-identical apart from the per-build runtime key (`disjPath` is never
    referenced without hooks). The unreserved timings below were collected
    under heavy machine load (`76.26 -> 118.17`) and are too noisy to carry a
    strong timing claim on their own (spreads up to ~7x within a single cell,
    with some higher branch medians such as `fwd-disj3-sorted` at `1.233x` and
    `iso-disj4-hash` at `1.140x`); they only show no clear slowdown (all `36`
    min-max ranges overlap).

| Case (`11` alternated rounds, load `76.26 -> 118.17`, unreserved) | `513d978a` median (min-max) ms | `7c1d5764` median (min-max) ms | Ratio |
|---|---:|---:|---:|
| Isolated array set `iso-disj2` / `disj3` / `disj4` / `disj5` (`200k` ops) | 29.86 (13.91-151.66) / 25.07 (19.44-84.31) / 37.08 (26.63-174.27) / 44.43 (34.12-239.09) | 23.26 (13.63-79.32) / 26.00 (20.06-47.32) / 29.95 (26.91-64.23) / 35.70 (34.09-77.35) | 0.779x / 1.037x / 0.808x / 0.804x (all overlap) |
| Isolated trie hash set `iso-disj2` / `disj3` / `disj4` / `disj5` (`100k` ops) | 25.29 (9.57-38.17) / 35.98 (17.33-213.06) / 47.35 (24.76-118.64) / 58.80 (30.75-155.70) | 25.27 (9.86-42.67) / 40.39 (17.18-64.62) / 53.96 (24.55-103.78) / 56.25 (31.00-187.55) | 0.999x / 1.123x / 1.140x / 0.957x (all overlap) |
| Isolated sorted set `iso-disj2` / `disj3` / `disj4` / `disj5` (`100k` ops) | 37.22 (14.21-48.22) / 61.78 (25.37-273.97) / 98.33 (35.90-225.15) / 113.10 (45.32-145.04) | 35.98 (12.61-61.71) / 55.05 (23.73-88.06) / 71.66 (34.22-148.74) / 91.88 (43.96-243.58) | 0.967x / 0.891x / 0.729x / 0.812x (all overlap) |
| Mixed forward (array -> hash -> sorted) `fwd-disj2..5-arrset` | 35.19 / 21.70 / 30.93 / 41.74 (mins 14.26 / 19.14 / 26.66 / 32.91) | 23.00 / 23.45 / 32.22 / 44.12 (mins 13.42 / 19.08 / 25.78 / 33.69) | 0.654x / 1.081x / 1.042x / 1.057x (all overlap) |
| Mixed forward `fwd-disj2..5-hash` | 29.83 / 41.81 / 36.44 / 42.50 (mins 11.23 / 15.88 / 21.76 / 26.47) | 13.86 / 33.42 / 37.58 / 44.07 (mins 10.79 / 15.30 / 21.55 / 26.02) | 0.465x / 0.799x / 1.031x / 1.037x (all overlap) |
| Mixed forward `fwd-disj2..5-sorted` | 26.15 / 41.38 / 54.23 / 73.00 (mins 11.36 / 22.36 / 28.84 / 37.10) | 27.61 / 51.03 / 61.97 / 73.64 (mins 11.22 / 20.95 / 27.70 / 36.02) | 1.056x / 1.233x / 1.143x / 1.009x (all overlap) |
| Mixed reverse (sorted -> hash -> array) `rev-disj2..5-arrset` | 18.02 / 28.47 / 32.50 / 44.90 (mins 11.87 / 18.75 / 26.82 / 35.50) | 17.99 / 23.69 / 32.09 / 46.75 (mins 11.73 / 20.70 / 28.60 / 34.86) | 0.998x / 0.832x / 0.987x / 1.041x (all overlap) |
| Mixed reverse `rev-disj2..5-hash` | 13.62 / 27.52 / 27.09 / 42.05 (mins 8.27 / 14.25 / 20.53 / 28.39) | 12.10 / 17.47 / 25.23 / 38.15 (mins 7.89 / 14.07 / 20.34 / 27.81) | 0.888x / 0.635x / 0.931x / 0.907x (all overlap) |
| Mixed reverse `rev-disj2..5-sorted` | 21.46 / 39.56 / 49.68 / 106.31 (mins 9.83 / 18.75 / 28.49 / 45.21) | 14.28 / 23.49 / 52.37 / 78.29 (mins 9.72 / 18.60 / 27.59 / 45.10) | 0.666x / 0.594x / 1.054x / 0.736x (all overlap) |

## Cost of calling a function through its Var (`light-cljs-1219`)

Calling a function through a Var held in data took 11x-39x a direct call at `advanced` on `master` (`ea4291fb`), and calling `(#'f ...)` took ~2.8-3.7 microseconds per call (~2,800x-6,100x a direct fixed-arity call, not the unverified "about 2 ms each" from the `1217` review; 100,000 calls take ~280-370 ms). Moving Var's 22 arity dispatchers once onto `varPrototype`, dispatching `varPrototype.call` directly without `makeIFn` or `ifnPrototype.call`, constructing `VarCell` with `meta$LKEY` upfront, and reusing local bindings in `definitionVar` (while preserving `:ns`/`:name`-first metadata key order) cuts held-Var fixed-arity calls 2.0x-2.7x (`19.1-23.9 -> 8.78-10.39 ns/call`) and literal `(#'f ...)` calls 3.0x-3.4x (`2,771-3,740 -> 825-1,224 ns/call`) at `advanced`, while shrinking `OUT_DIR/js_runtime.js` and every Var-using ratchet fixture.

Measured with [`benchmarks/var-call-cost.bb`](https://github.com/isaksky/light-cljs/blob/7a729fefb1f609020e36c598264a8da059a60ed2/benchmarks/var-call-cost.bb) on fresh release V8 binaries (`branch` SHA-256 `439165aacd6f8438...` vs. `master` `ea4291fb` SHA-256 `d48993efa764c7eb...`), Node.js `v26.12.1`, Babashka `v1.13.230`, 11 alternated rounds at `none` and `advanced`, isolated and mixed in two orders (`fwd` direct->var-held->deref->var-lit->apply, `rev` reverse), `23/23` identical checksums across all modes and rounds, 1-minute load average `4.71` (compile) and `7.14 -> 8.13` (run, unreserved):

- **Sizes:**
  - Full runtime `OUT_DIR/js_runtime.js` (`none`/`prepare`): `897,883 -> 897,426` raw (`-457 B`), `215,002 -> 215,012` `gzip -9` (`+10 B`, small compression noise vs. `-457 B` raw).
  - Standard-namespaces ESM bundles (`prn`, `math`, `core-protocols`, `datafy`, `zip`, `data`, `all-five`, `baseline-log`, `unused-datafy`): all `9/9` byte-identical (`+0 B` raw and `gzip -9`).
  - Ratchet fixtures (`size_ratchet::emitted_sizes_stay_under_their_ceilings`): `0/62` grow raw at any level (`none`/`prepare`: all `62/62` shrink `-457 B` raw; `advanced`: `cljs-test-one` `160,873 -> 160,852` `-21 B`, `disj-with-meta-all-types` `189,103 -> 189,080` `-23 B`, ceiling tightened `189,200 -> 189,100`; other `60/62` unchanged `+0 B`).
  - Standalone Var-only probe (`(defn f [x] (+ x 1)) (js/console.log (#'f 41))`, `advanced`): `101,325 -> 100,399` raw (`-926 B`), `26,436 -> 26,257` `gzip -9` (`-179 B`; omits `makeIFn`, `ifnInvokeEntry`, `ifnPrototype`, `ifnMethods`, `ifnValues`, `ifnVariadics`).
- **Per-call timings (11 alternated rounds, load `7.14 -> 8.13`, unreserved; `ns/call` medians, with isolated `min-max` and `branch/base` ratio):**
  - Across all `138` rows (`23` cases x `3` modes x `2` levels), every Var row and every `none` row (`0/69` slower at `none`) improves or overlaps; `2/138` non-Var rows — both in `advanced` `mix-rev` (`apply-direct-variadic` `23.91 -> 31.92 ns` and `apply-direct-3` `17.43 -> 19.16 ns`) — show non-overlapping slower medians solely from V8 young-generation semi-space sizing: on `master`, the immediately preceding `apply-var-lit-variadic` and `apply-var-lit-3` loops allocated 44 closures + a `WeakMap` entry per call, expanding V8's young-generation heap to `17.6 MB` before the direct `apply` loops ran, whereas on the branch those loops allocate far less and keep the default `8.4 MB` heap (matching isolated `apply-direct-variadic` `31.61` vs. `31.03 ns/call` `0.982x` and isolated `apply-direct-3` `19.02` vs. `19.34 ns/call` `1.017x`). Pinning `--min-semi-space-size=8` (5 alternated rounds on the `apply` reverse-order sequence) restores parity on both rows: `apply-direct-variadic` moves from `33.09 (33.00-34.21) -> 42.43 (41.10-45.03)` (`1.282x`) to `32.22 (31.80-33.13) -> 32.77 (32.60-34.17) ns/call` (`1.017x`, overlapping), and `apply-direct-3` moves from `21.01 (20.86-22.49) -> 24.07 (23.12-24.73)` (`1.146x`) to `19.96 (19.58-20.28) -> 19.99 (19.32-20.13) ns/call` (`1.001x`, overlapping).

| Case (unreserved, 11 alternated rounds, load `7.14 -> 8.13`) | `none` iso base -> branch (`ns/call`, ratio) | `none` mix fwd / rev branch (`ns/call`, vs base) | `advanced` iso base -> branch (`ns/call`, min-max, ratio) | `advanced` mix fwd base -> branch (`ns/call`, ratio) | `advanced` mix rev base -> branch (`ns/call`, ratio) | `advanced` iso branch vs ref |
|---|---:|---:|---:|---:|---:|---:|
| `direct-0` (`2M`) | `41.17 -> 39.94` (0.97x) | `40.36` (0.99x) / `41.63` (1.04x) | `1.24 (1.19-1.26) -> 1.24 (1.19-1.31)` (1.00x) | `0.61 -> 0.60` (0.99x) | `0.64 -> 0.67` (1.05x) | 1.00x |
| `direct-1` (`2M`) | `40.48 -> 41.11` (1.02x) | `40.46` (0.99x) / `42.10` (1.04x) | `1.26 (1.22-1.30) -> 1.27 (1.21-1.49)` (1.01x) | `0.71 -> 0.72` (1.01x) | `0.66 -> 0.67` (1.02x) | 1.00x |
| `direct-2` (`2M`) | `40.66 -> 41.11` (1.01x) | `40.31` (0.99x) / `42.07` (1.04x) | `0.60 (0.56-0.62) -> 0.60 (0.58-1.33)` (1.00x) | `0.67 -> 0.68` (1.02x) | `0.64 -> 0.64` (0.99x) | 1.00x |
| `direct-3` (`2M`) | `42.06 -> 42.73` (1.02x) | `42.16` (1.01x) / `42.76` (1.03x) | `0.61 (0.58-0.63) -> 0.61 (0.58-0.66)` (1.00x) | `0.65 -> 0.66` (1.01x) | `0.66 -> 0.65` (0.99x) | 1.00x |
| `direct-variadic` (`500k`) | `84.02 -> 82.84` (0.99x) | `83.42` (1.00x) / `84.52` (1.07x) | `5.74 (5.68-6.07) -> 5.62 (5.34-6.06)` (0.98x) | `6.45 -> 6.52` (1.01x) | `4.47 -> 5.28` (1.18x, overlap) | 1.00x |
| `var-held-0` (`200k`, data) | `57.82 -> 45.33` (**0.78x**) | `45.06` (**0.76x**) / `45.76` (**0.80x**) | `19.73 (18.73-20.67) -> 8.90 (8.69-10.77)` (**0.45x**) | `19.97 -> 9.78` (**0.49x**) | `19.14 -> 9.48` (**0.50x**) | 7.19x |
| `var-held-1` (`200k`, data) | `60.05 -> 44.76` (**0.75x**) | `44.70` (**0.74x**) / `46.00` (**0.78x**) | `22.64 (20.95-23.49) -> 8.98 (8.38-9.57)` (**0.40x**) | `22.24 -> 9.85` (**0.44x**) | `21.83 -> 9.64` (**0.44x**) | 7.08x |
| `var-held-2` (`200k`, data) | `61.53 -> 44.26` (**0.72x**) | `45.11` (**0.73x**) / `44.98` (**0.73x**) | `23.32 (22.29-23.80) -> 9.07 (8.74-9.36)` (**0.39x**) | `23.09 -> 10.32` (**0.45x**) | `23.17 -> 10.07` (**0.43x**) | 15.04x |
| `var-held-3` (`200k`, data) | `62.81 -> 47.49` (**0.76x**) | `46.51` (**0.73x**) / `47.77` (**0.76x**) | `23.94 (22.78-26.12) -> 8.78 (8.32-9.16)` (**0.37x**) | `23.71 -> 10.39` (**0.44x**) | `23.08 -> 10.14` (**0.44x**) | 14.49x |
| `var-held-variadic` (`100k`, data) | `115.6 -> 92.65` (**0.80x**) | `89.27` (**0.80x**) / `90.49` (**0.84x**) | `71.33 (67.93-75.48) -> 50.76 (48.21-53.53)` (**0.71x**) | `71.51 -> 51.70` (0.72x) | `61.03 -> 42.74` (**0.70x**) | 9.03x |
| `deref-held-1` (`500k`, `@v1`) | `71.91 -> 66.56` (0.93x) | `67.79` (0.93x) / `70.49` (0.98x) | `9.86 (9.71-10.10) -> 9.88 (9.72-10.29)` (1.00x) | `10.21 -> 10.20` (1.00x) | `10.16 -> 10.17` (1.00x) | 7.79x |
| `deref-lit-1` (`10k`, `@#'f1`) | `4204 -> 1568` (**0.37x**) | `1575` (**0.37x**) / `1221` (**0.38x**) | `3611 (3516-4176) -> 1168 (1117-1230)` (**0.32x**) | `3575 -> 1173` (**0.33x**) | `2837 -> 834.2` (**0.29x**) | 920.83x |
| `var-lit-0` (`10k`, `(#'f0)`) | `4147 -> 1510` (**0.36x**) | `1338` (**0.37x**) / `1138` (**0.37x**) | `3553 (3472-3858) -> 1145 (1108-1226)` (**0.32x**) | `3116 -> 1041` (**0.33x**) | `2829 -> 826.9` (**0.29x**) | 925.19x |
| `var-lit-1` (`10k`, `(#'f1 i)`) | `4208 -> 1529` (**0.36x**) | `1189` (**0.35x**) / `1166` (**0.36x**) | `3624 (3524-3958) -> 1161 (1120-1292)` (**0.32x**) | `2897 -> 898.4` (**0.31x**) | `2837 -> 825.6` (**0.29x**) | 914.91x |
| `var-lit-2` (`10k`, `(#'f2 ...)`) | `4246 -> 1537` (**0.36x**) | `1203` (**0.37x**) / `1181` (**0.36x**) | `3669 (3524-3969) -> 1154 (1126-1252)` (**0.31x**) | `2813 -> 853.3` (**0.30x**) | `2827 -> 824.8` (**0.29x**) | 1912.50x |
| `var-lit-3` (`10k`, `(#'f3 ...)`) | `4236 -> 1589` (**0.38x**) | `1216` (**0.37x**) / `1184` (**0.37x**) | `3601 (3429-4005) -> 1167 (1146-1292)` (**0.32x**) | `2771 -> 833.0` (**0.30x**) | `2908 -> 846.2` (**0.29x**) | 1926.17x |
| `var-lit-variadic` (`10k`, `(#'fv ...)`) | `4348 -> 1602` (**0.37x**) | `1297` (**0.38x**) / `1315` (**0.40x**) | `3740 (3610-4418) -> 1224 (1192-1280)` (**0.33x**) | `2974 -> 927.0` (**0.31x**) | `2928 -> 948.0` (**0.32x**) | 217.82x |
| `apply-direct-3` (`500k`) | `169.0 -> 170.3` (1.01x) | `172.3` (1.04x) / `176.3` (1.04x) | `19.02 (18.38-21.95) -> 19.34 (18.40-19.76)` (1.02x) | `16.26 -> 17.10` (1.05x) | `17.43 -> 19.16` (1.10x, GC note) | 31.92x (`direct-3`) |
| `apply-var-held-3` (`200k`, data) | `201.8 -> 200.3` (0.99x) | `195.4` (1.00x) / `201.6` (0.95x) | `46.08 (43.78-49.80) -> 30.53 (29.13-31.85)` (**0.66x**) | `40.26 -> 39.29` (0.98x) | `47.40 -> 26.49` (**0.56x**) | 1.58x (`apply-direct-3`) |
| `apply-var-lit-3` (`10k`, `apply #'f3`) | `4470 -> 1786` (**0.40x**) | `1452` (**0.42x**) / `1608` (**0.43x**) | `3665 (3554-3951) -> 1218 (1191-1325)` (**0.33x**) | `2921 -> 925.4` (**0.32x**) | `3032 -> 1096` (**0.36x**) | 62.95x (`apply-direct-3`) |
| `apply-direct-variadic` (`300k`) | `136.9 -> 138.9` (1.01x) | `144.9` (1.06x) / `146.8` (1.07x) | `31.61 (29.65-33.19) -> 31.03 (30.05-35.76)` (0.98x) | `27.02 -> 28.03` (1.04x) | `23.91 -> 31.92` (1.34x, GC note) | 5.52x (`direct-variadic`) |
| `apply-var-held-variadic` (`100k`, data) | `273.9 -> 266.6` (0.97x) | `263.7` (1.04x) / `255.1` (1.01x) | `99.65 (92.69-122.4) -> 82.50 (75.63-100.8)` (0.83x) | `77.48 -> 67.32` (**0.87x**) | `85.18 -> 73.61` (0.86x) | 2.66x (`apply-direct-variadic`) |
| `apply-var-lit-variadic` (`10k`, `apply #'fv`) | `4525 -> 1934` (**0.43x**) | `1468` (**0.41x**) / `1854` (**0.40x**) | `3818 (3620-3990) -> 1300 (1259-1546)` (**0.34x**) | `2883 -> 895.0` (**0.31x**) | `3675 -> 1278` (**0.35x**) | 41.89x (`apply-direct-variadic`) |

- **Profile note (`node --cpu-prof`, `advanced --pseudo-names`):**
  - On `master` (`ea4291fb`), `var-lit-1` (`(#'f1 i)`, `~2,837-3,624 ns/call`) spent 44.6% in `makeIFn`, 15.0% in GC, 11.8% in `VarCell` (`Object.defineProperties`), 8.5% in `makeVar` (allocating 22 closures per call), and ~11% in `definitionVar` metadata map construction (`arrayIndex`, `setMeta`, `arrayMapAssoc`, `symbolCore`, `namespace`, `keyword`); `var-held-1` (`(v1 i)`, `~21.8-22.6 ns/call`) spent 48.0% in `varPrototype.call`/`ifnPrototype.call`, 15.0% in `ifnMethods` (`WeakMap` lookup), 10.9% in the per-instance arity closure, 9.5% in `f1` + loop, and 3.5% in the getter.
  - After moving arity 0..21 slots onto `varPrototype` and dispatching `varPrototype.call` directly, `var-lit-1` (`~826-1,161 ns/call`) spends 48.7% in `VarCell` (`Object.defineProperties`), ~32% in `definitionVar` metadata map construction (`arrayIndex` 10.2%, `assoc`/`arrayMapAssoc` 10.3%, `keyword`/`keywordOf` 5.7%, `definitionVar` 5.1%, `symbolCore` 1.1%), and 8.3% in GC because every `#'f` evaluation still allocates a fresh `VarCell` and metadata map; `var-held-1` (`~8.98-9.85 ns/call`) spends 45.1% in V8's `Function.prototype.call` trampoline (from `val.call(null)` and `target.call(null, ...a)` preserving strict `this === null`), 13.3% in `varPrototype.call`, 12.9% in `f1`, 12.6% in the getter, and 11.2% in the loop. `deref-held-1` (`~9.88-10.20 ns/call`) stays unchanged because `Var.prototype` has no inline `IDeref/-deref` slot and falls through `derefProtocol`.
- **Verdict:** Even after this fix, calling a function through a literal Var (`(#'f ...)`) still takes about 915-1,930 times a direct call (about 0.8-1.2 microseconds each), and calling a Var held in data still takes about 7-16 times a direct call (about 9-10 nanoseconds each); follow-ups `light-cljs-1222` and `light-cljs-1223` cover that remaining overhead. Technically, moving Var's 22 arity slots once onto `varPrototype` and dispatching `varPrototype.call` directly removes per-instance `makeIFn` and `ifnValues` WeakMap overhead (cutting held-Var fixed-arity calls 2.0x-2.7x, `apply` on held Vars up to 1.79x, and literal `(#'f ...)` calls 3.0x-3.4x at `advanced`, with `-457 B` unoptimized and `0/62` ratchet growth); `light-cljs-1222` tracks per-evaluation `definitionVar` metadata and `VarCell` allocation on `#'f` (including avoiding duplicate `:ns`/`:name` insertion in `definitionVar`), `light-cljs-1223` tracks `Var` inline `IDeref/-deref` and held-Var `.call(null)` overhead, and `light-cljs-1225` tracks pre-existing 21-literal-argument dispatch on Vars and MetaFns.

## Post-construction metadata and hash field writes (`light-cljs-1220`)

Two runtime sites were measured to test whether writing metadata or cached-hash fields after constructing a collection triggers V8's `dependent field type constness changed` deoptimization (the same mechanism `light-cljs-1215` fixed for array maps) and slows readers:

- **Site (a):** the shared metadata/hash helpers (`metaFields` and `setMeta` in `src/js_runtime.js`).
- **Site (b):** the public `Subvec` constructor (`SubvecValue`), which built a subvector view with `null` metadata and hash and then overwrote both fields immediately after construction.

Measured with [`benchmarks/post-construction-writes.bb`](https://github.com/isaksky/light-cljs/blob/7a729fefb1f609020e36c598264a8da059a60ed2/benchmarks/post-construction-writes.bb) on fresh release `light-cljs` binaries built from the merge base `master` `55f8184a` (SHA-256 `0f8aff6333da4696...`) vs. this branch (SHA-256 `c239d75792e05403...`), Node.js `v26.12.1`, Babashka `v1.13.230`. Every probe and timing row is unreserved (1-minute load average recorded for each phase).

### Field-constness deoptimizations (`node --trace-deopt`, `advanced` and `advanced --pseudo-names`)

Each probe warms up readers (`meta`, `with-meta`, `hash`, `=`, and vector/subvector operations) on dynamically constructed plain values, executes the site under test, and runs the readers again. Identical field-constness deoptimization counts appear in both `advanced --pseudo-names` (used below for readable reader names) and terse `advanced`:

| Site | Probe | Trigger exercised | `master` (`55f8184a`) constness deopts (reader functions) | Branch constness deopts (reader functions) |
|---|---|---|---|---|
| (a) | `a1-vec-setmeta` | `conj`/`assoc`/`pop` on a metadata-bearing vector (`setMeta` overwriting `VectorCell.meta$LKEY`) | **12**: `meta` (TurboFan, Maglev), `vectorConj` (TurboFan, Maglev), `vectorAssoc` (TurboFan, Maglev), `VectorCell` (Maglev), reader loop `l13` (TurboFan), 4 slot closures (`metaSlot`/vector slots: 1 TurboFan, 3 Maglev) | **0** (none) |
| (a) | `a2-vec-withmeta-only` | `(with-meta v m)` only (`VectorCellCopy` + `setMeta`, no `conj`/`assoc` on `mv`) | **0** (none) | **0** (none) |
| (a) | `a3-vecview-setmeta` | `assoc`/`pop` on a metadata-bearing subvector (`setMeta` overwriting `VectorViewCell.meta$LKEY`) | **8**: `VectorViewCell` (TurboFan, Maglev), `vectorPop` (Maglev), `meta` (Maglev), reader loop `l15` (TurboFan), 3 slot closures (1 TurboFan, 2 Maglev) | **0** (none) |
| (a) | `a4-sym-setmeta` | `(with-meta sym m)` (`symbolCopy` + `setMeta`) | **0** (none) | **0** (none) |
| (a) | `a5-var-setmeta` | `(with-meta #'f m)` (`makeVar.copy` + `setMeta` overwriting `VarCell.meta$LKEY`) | **3**: `metaOf` (TurboFan, Maglev), `ownMeta` (Maglev) | **3**: `metaOf` (TurboFan, Maglev), `ownMeta` (Maglev) (unmodified; see verdict) |
| (a) | `a6-metafields-maps-seqs` | `metaFields`/`setMeta` on maps, lists, conses, empty lists, repeats, chunked seqs (no prior hash) | **0** (none — these cells do not initialize `meta$LKEY` or `hash$LKEY` in their constructors) | **0** (none) |
| (a) | `a7-metafields-with-hash` | Same as `a6` with `hash` warmed up | **0** (none) | **0** (none) |
| (b) | `b1-subvec-meta` | `(Subvec. m v 1 9 nil)` (non-nil meta, nil hash) | **4**: `meta` (TurboFan, Maglev), `metaSlot` (Maglev), reader loop `l14` (TurboFan) | **0** (none) |
| (b) | `b2-subvec-hash-no-prior` | `(Subvec. nil v 1 9 12345)` (nil meta, integer hash; no prior hash) | **4**: `meta` (TurboFan, Maglev), `metaSlot` (Maglev), reader loop `l14` (TurboFan) | **0** (none) |
| (b) | `b3-subvec-both-with-hash` | `(Subvec. m v 1 9 12345)` (both non-nil; `hash` warmed) | **4**: `meta` (TurboFan, Maglev), `metaSlot` (Maglev), reader loop `l15` (TurboFan) | **0** (none) |
| (b) | `b4-subvec-nil-writes` | `(Subvec. nil v 1 9 nil)` (even writing `null` over `null`) | **4**: `meta` (TurboFan, Maglev), `metaSlot` (Maglev), reader loop `l14` (TurboFan) | **0** (none) |

The automated Rust and Node tests assert unchanged behaviour (they pass on `master`), and the only `master`-failing checks are on runtime source text; nothing in the Cargo/Node test suite detects a V8 deoptimization. A deterministic script-level zero-deoptimization check for the 6 fixed-site probes (`a1-vec-setmeta`, `a3-vecview-setmeta`, `b1`..`b4`) can be run with:

```sh
bb benchmarks/post-construction-writes.bb --check-deopts --light target/release/light-cljs
```

On `master` `55f8184a` it exits `1` (`6/6` probes deopt: `12, 8, 4, 4, 4, 4`); on this branch it exits `0` (`0` field-constness deoptimizations across all 6 fixed-site probes).

### Runtime changes and output sizes

Only the two sites with proven deoptimizations and forward-order reader slowdowns were changed:

- **Site (a) (`VectorCell` / `VectorViewCell` updates):** replaced the redundant `conjMeta` wrapper with a shared `preservedMeta` helper, passed `preservedMeta` directly into `vectorConj`, `vectorAssoc`, `vectorPop`, `empty`, `conjPath`, `makeVector.assoc`, and `popPath` so updated vectors and vector views initialize `meta$LKEY` in their constructors instead of mutating it afterwards via `setMeta`, and kept `preserveMeta`'s hot fast path inline (`slotFirst.on && !hostExt.imeta.on ? original.meta$LKEY ?? null : preservedMeta(original)`) with only the cold `IMeta`/explicit-`undefined` fallback shared. `metaFields`, `setMeta`, and `makeVar.copy` were left unchanged (see verdicts).
  - **Why `conjMeta` was not restored:** restoring `conjMeta` plus the old `preserveMeta` alongside a vector-only helper grew `OUT_DIR/js_runtime.js` to `897,867` raw (`+441 B` over `master`'s `897,426`, `215,217` `gzip -9 -n`, `+205 B`) and exceeded `9/62` size ratchet ceilings (`features-direct`, `cljs-test-one`, `cljs-pprint-only`, `cljs-pprint-format`, `std-all-five`, `record-dissoc-with-into`, `vary-meta-as-value`, `vary-meta-many-sites`, `disj-with-meta-all-types`); restoring only the old `preserveMeta` without `conjMeta` (`897,352` raw) still exceeded `6/62` ceilings. Conversely, having `preserveMeta` unconditionally call `preservedMeta` shrank `OUT_DIR/js_runtime.js` to `897,088` raw (`-338 B`, `214,978` `gzip -9 -n`, `-34 B`) with `0/62` ratchet growth, but slowed `a-sset-disj-meta` `mix-rev` by `7.9%` (`148.7 -> 160.5 ns/op`, non-overlapping) due to the extra call and shared megamorphic load. Inlining `preserveMeta`'s fast path eliminates that slowdown (`149.8 -> 149.1 ns/op`, `0.995x`, overlap) while keeping `0/62` raw ratchet growth.
- **Site (b) (`SubvecValue`):** passed `metadata` and `cachedHash` directly into `vectorView` and `subvecOfTrie` so `SubvecCell` is constructed with its final `meta$LKEY` and `hash$LKEY` upfront instead of overwriting them afterwards.

Size impact (`master` `55f8184a` vs. branch, fixed `--runtime-key TESTKEY0`, `gzip -9 -n`):
- Full runtime `OUT_DIR/js_runtime.js` (`none`/`prepare`): `897,426 -> 897,360` raw (**`-66 B`**), `215,012 -> 215,077` `gzip -9 -n` (`+65 B`).
- Standard-namespaces ESM bundles (`advanced`): `prn` (`28,759` / `8,598` gz), `math` (`28,486` / `8,675` gz), `core-protocols` (`69,637` / `20,180` gz), `baseline-log` (`181` / `157` gz), and `unused-datafy` (`181` / `157` gz) are byte-identical (`+0 B` raw and `gzip -9 -n`); `datafy` `84,656 -> 84,650` (`-6 B` raw, `24,024 -> 24,040` `+16 B` gz), `zip` `104,047 -> 104,031` (`-16 B` raw, `27,865 -> 27,866` `+1 B` gz), `data` `132,756 -> 132,740` (`-16 B` raw, `36,282 -> 36,296` `+14 B` gz), `all-five` `155,695 -> 155,679` (`-16 B` raw, `43,558 -> 43,566` `+8 B` gz).
- Ratchet fixtures (`size_ratchet::emitted_sizes_stay_under_their_ceilings` compared directly against `master` `55f8184a`): **`0/62` grow raw at any level** (`none`/`prepare`: all `62/62` shrink `-78 B` raw; `advanced`: `mapv-count` `68,437 -> 68,385` `-52 B`, `disj-with-meta-all-types` `189,080 -> 189,055` `-25 B`, `cljs-test-one` `160,852 -> 160,837` `-15 B`, `clojure-zip` `104,025 -> 104,009` `-16 B`, `clojure-data` `132,732 -> 132,716` `-16 B`, `std-all-five` `155,666 -> 155,650` `-16 B`, `record-dissoc-with-into` `128,891 -> 128,875` `-16 B`, `clojure-datafy` `84,634 -> 84,628` `-6 B`, `vary-meta-as-value` `68,888 -> 68,884` `-4 B`; zero ceilings raised).

The full runtime saving is `-66 B` raw on the same `897,426 B` baseline file because inlining `preserveMeta`'s hot fast path and using the longer, descriptive helper name `preservedMeta` gave back most of the larger raw reduction seen with an unconditional delegation and a shorter name. Emitted `none` and `prepare` bundles shrink `-78 B` rather than `-66 B` because the change removes 3 keyed-field placeholders (`2,755 -> 2,752`), and each 5-byte placeholder expands to a 9-byte runtime key (`+4 B` each) during emission (`-66 - 3 * 4 = -78 B`).

### Consumer timings (unreserved, 11 alternated rounds, `advanced`)

Head-to-head comparison of `master` `55f8184a` (`0f8aff6333da4696`) vs. branch (`c239d75792e05403`) across **90 rows** (`30` cases x `3` modes: isolated `iso`, forward mixed `mix-fwd` = warmup -> trigger -> timed fwd, reverse mixed `mix-rev` = trigger -> warmup -> timed rev; including 6 metadata-preserving update cases covering `conj`/`disj` on hash sets and sorted sets, `conj` on lists, and `assoc` on maps; 11 alternated rounds, 1-minute load `3.80` compile, `3.82 -> 2.95` run, unreserved, `30/30` identical checksums, **`0/90` rows non-overlapping slower**):

| Site | Case (`advanced`, 11 alternated rounds, load `3.82 -> 2.95`, unreserved) | N | Isolated base -> branch `ns/op` (min-max, ratio) | Mixed fwd base -> branch `ns/op` (min-max, ratio) | Mixed rev base -> branch `ns/op` (min-max, ratio) |
|---|---|---:|---:|---:|---:|
| (a) | `a-vec-meta` (`(meta v)`) | 2,000,000 | `2.35 (2.23-2.46) -> 2.33 (2.25-2.48)` (0.991x) | `2.62 (2.43-2.83) -> 2.28 (2.16-2.35)` (**0.868x**, no overlap) | `2.30 (2.19-2.38) -> 2.31 (2.26-2.39)` (1.003x) |
| (a) | `a-vec-with-meta-nil` (`(with-meta v nil)`) | 1,000,000 | `7.40 (7.14-7.74) -> 7.37 (7.08-7.77)` (0.997x) | `7.86 (7.72-8.23) -> 7.90 (7.69-8.14)` (1.005x) | `6.80 (6.22-7.09) -> 6.84 (6.15-7.40)` (1.006x) |
| (a) | `a-vec-conj` (`(conj v i)`) | 500,000 | `17.72 (16.68-20.13) -> 16.87 (16.37-18.90)` (0.952x) | `20.36 (19.15-34.43) -> 19.27 (18.16-20.24)` (0.946x) | `18.07 (15.52-18.75) -> 17.29 (16.92-18.16)` (0.957x) |
| (a) | `a-vec-assoc` (`(assoc v 0 i)`) | 500,000 | `14.57 (14.17-15.97) -> 14.97 (14.18-16.07)` (1.027x) | `16.66 (16.30-45.80) -> 16.98 (16.55-17.61)` (1.019x) | `14.76 (14.38-15.00) -> 14.36 (14.04-15.11)` (0.973x) |
| (a) | `a-vec-hash` (`(hash v)`) | 1,000,000 | `2.07 (1.93-2.22) -> 2.05 (1.99-2.24)` (0.991x) | `1.91 (1.86-1.99) -> 1.90 (1.87-1.98)` (0.996x) | `1.91 (1.83-2.07) -> 1.85 (1.73-1.91)` (0.971x) |
| (a) | `a-vec-eq` (`(= v1 v2)`) | 500,000 | `32.01 (30.55-62.65) -> 31.30 (30.61-32.72)` (0.978x) | `31.07 (30.40-33.01) -> 30.66 (30.55-32.24)` (0.987x) | `31.51 (30.07-32.05) -> 31.28 (30.44-32.62)` (0.993x) |
| (a) | `a-vec-with-meta` (`(with-meta v m)`) | 300,000 | `244.3 (235.3-254.1) -> 243.9 (233.9-264.8)` (0.998x) | `244.9 (237.6-252.4) -> 242.7 (237.0-252.7)` (0.991x) | `241.7 (235.4-250.3) -> 243.9 (234.1-269.5)` (1.009x) |
| (a) | `a-map-meta` (`(meta am)`) | 2,000,000 | `1.96 (1.88-2.16) -> 1.90 (1.78-2.01)` (0.970x) | `1.86 (1.78-2.05) -> 1.88 (1.74-1.95)` (1.009x) | `2.53 (2.32-2.59) -> 2.55 (2.46-2.60)` (1.007x) |
| (a) | `a-map-with-meta-nil` (`(with-meta am nil)`) | 1,000,000 | `6.60 (6.41-6.78) -> 6.48 (6.42-7.36)` (0.981x) | `6.12 (5.78-6.43) -> 6.14 (5.85-6.48)` (1.003x) | `6.05 (5.90-7.08) -> 6.11 (5.89-6.46)` (1.009x) |
| (a) | `a-map-with-meta` (`(with-meta am m)`) | 300,000 | `220.0 (209.4-256.5) -> 219.1 (207.5-234.4)` (0.996x) | `239.5 (227.5-273.2) -> 241.8 (229.3-268.7)` (1.010x) | `237.4 (229.6-249.0) -> 234.5 (228.9-240.8)` (0.988x) |
| (a) | `a-map-hash` (`(hash am)`) | 1,000,000 | `1.76 (1.55-1.93) -> 1.73 (1.56-1.90)` (0.986x) | `1.68 (1.61-7.20) -> 1.63 (1.55-2.06)` (0.967x) | `1.60 (1.54-1.73) -> 1.64 (1.49-1.69)` (1.021x) |
| (a) | `a-map-eq` (`(= am1 am2)`) | 300,000 | `42.22 (41.27-48.49) -> 42.21 (41.05-43.36)` (1.000x) | `42.30 (40.98-49.50) -> 41.81 (40.97-43.16)` (0.988x) | `42.07 (41.15-42.91) -> 41.97 (40.93-42.35)` (0.998x) |
| (a) | `a-list-meta` (`(meta ls)`) | 2,000,000 | `1.91 (1.74-2.14) -> 1.95 (1.84-2.03)` (1.023x) | `1.81 (1.75-2.01) -> 1.87 (1.79-1.95)` (1.032x) | `1.91 (1.81-1.94) -> 1.90 (1.85-1.94)` (0.997x) |
| (a) | `a-list-hash` (`(hash ls)`) | 1,000,000 | `1.71 (1.49-1.76) -> 1.66 (1.63-1.74)` (0.974x) | `1.61 (1.54-1.75) -> 1.60 (1.50-1.65)` (0.991x) | `1.64 (1.53-1.68) -> 1.61 (1.54-1.69)` (0.984x) |
| (a) | `a-list-eq` (`(= ls1 ls2)`) | 300,000 | `33.94 (33.25-35.40) -> 33.65 (32.99-35.39)` (0.991x) | `33.73 (31.89-35.57) -> 33.40 (32.11-35.08)` (0.990x) | `32.77 (32.11-35.42) -> 32.48 (31.70-33.39)` (0.991x) |
| (a) | `a-var-meta` (`(meta #'f)`) | 2,000,000 | `5.92 (5.79-6.09) -> 5.94 (5.88-6.05)` (1.004x) | `6.22 (6.07-6.35) -> 6.24 (6.07-6.35)` (1.002x) | `5.89 (5.79-6.02) -> 5.93 (5.83-6.10)` (1.007x) |
| (a) | `a-hset-conj-meta` (`(conj hs-meta x)`) | 300,000 | `125.3 (123.1-131.2) -> 125.8 (122.7-146.7)` (1.003x) | `127.4 (122.8-143.6) -> 127.5 (123.8-133.9)` (1.001x) | `147.5 (144.3-169.9) -> 147.5 (141.5-166.6)` (1.000x) |
| (a) | `a-hset-disj-meta` (`(disj hs-meta x)`) | 300,000 | `150.8 (146.7-155.2) -> 150.3 (144.3-160.2)` (0.997x) | `149.0 (144.9-167.1) -> 144.9 (139.1-163.2)` (0.973x) | `168.1 (163.1-174.1) -> 170.8 (162.7-198.3)` (1.016x) |
| (a) | `a-sset-conj-meta` (`(conj ss-meta x)`) | 200,000 | `158.5 (152.1-163.9) -> 156.7 (152.2-162.3)` (0.988x) | `160.2 (154.2-225.0) -> 158.8 (152.4-169.8)` (0.992x) | `160.1 (153.5-162.7) -> 158.5 (155.0-182.2)` (0.990x) |
| (a) | `a-sset-disj-meta` (`(disj ss-meta x)`) | 200,000 | `150.5 (145.8-153.5) -> 151.6 (146.1-155.0)` (1.008x) | `168.3 (154.2-202.7) -> 162.2 (158.3-176.1)` (0.964x) | `149.8 (145.6-157.6) -> 149.1 (144.7-167.3)` (0.995x) |
| (a) | `a-list-conj-meta` (`(conj ls-meta x)`) | 500,000 | `86.68 (85.88-89.55) -> 87.30 (85.15-92.00)` (1.007x) | `88.09 (85.76-90.55) -> 87.41 (84.69-98.40)` (0.992x) | `100.3 (96.33-101.4) -> 99.07 (96.92-101.5)` (0.988x) |
| (a) | `a-map-assoc-meta` (`(assoc am-meta :e x)`) | 300,000 | `123.3 (120.0-128.9) -> 124.7 (121.0-127.9)` (1.011x) | `135.1 (129.3-143.5) -> 136.2 (132.1-198.4)` (1.008x) | `134.1 (131.5-139.1) -> 133.5 (130.0-147.6)` (0.996x) |
| (b) | `b-sv-meta` (`(meta sv)`) | 2,000,000 | `2.35 (2.28-2.41) -> 2.36 (2.20-2.43)` (1.004x) | `2.47 (2.34-2.53) -> 2.25 (2.11-2.31)` (**0.914x**, no overlap) | `2.31 (2.21-2.80) -> 2.32 (2.26-2.40)` (1.004x) |
| (b) | `b-sv-with-meta-nil` (`(with-meta sv nil)`) | 1,000,000 | `7.80 (7.72-8.06) -> 7.80 (7.72-8.84)` (1.000x) | `7.99 (7.81-8.23) -> 8.03 (7.87-8.20)` (1.006x) | `7.97 (7.74-9.34) -> 8.02 (7.80-8.20)` (1.006x) |
| (b) | `b-sv-hash` (`(hash sv)`) | 1,000,000 | `2.04 (1.95-2.14) -> 2.03 (1.91-2.15)` (0.996x) | `1.94 (1.89-2.06) -> 1.94 (1.89-2.00)` (0.997x) | `1.90 (1.84-2.22) -> 1.90 (1.86-1.95)` (1.001x) |
| (b) | `b-sv-eq` (`(= sv1 sv2)`) | 300,000 | `199.9 (191.8-209.2) -> 198.0 (192.6-204.2)` (0.991x) | `192.6 (184.6-209.1) -> 192.0 (185.3-194.9)` (0.997x) | `194.9 (186.1-212.8) -> 191.7 (184.5-203.7)` (0.984x) |
| (b) | `b-sv-nth` (`(nth sv i)`) | 2,000,000 | `4.75 (4.62-4.83) -> 4.72 (4.62-4.84)` (0.994x) | `4.68 (4.63-4.82) -> 4.75 (4.59-4.82)` (1.016x) | `4.76 (4.68-5.05) -> 4.74 (4.63-4.87)` (0.996x) |
| (b) | `b-sv-count` (`(count sv)`) | 2,000,000 | `1.61 (1.54-1.66) -> 1.61 (1.57-1.64)` (1.000x) | `1.65 (1.53-1.70) -> 1.63 (1.59-1.70)` (0.989x) | `1.65 (1.56-1.80) -> 1.62 (1.49-1.66)` (0.984x) |
| (b) | `b-sv-reduce` (`(reduce + 0 sv)`) | 300,000 | `16.23 (14.89-19.98) -> 15.69 (15.12-18.42)` (0.967x) | `16.48 (16.05-16.75) -> 16.57 (16.02-16.80)` (1.005x) | `15.54 (15.13-16.22) -> 15.16 (14.12-17.74)` (0.975x) |
| (b) | `b-sv-with-meta` (`(with-meta sv m)`) | 300,000 | `250.1 (239.4-278.0) -> 250.2 (240.8-265.9)` (1.001x) | `252.3 (241.2-266.2) -> 258.8 (243.4-271.1)` (1.026x) | `248.8 (240.1-271.7) -> 252.2 (241.4-264.7)` (1.014x) |

Every row whose point estimate is `>= 1.02x` slower overlaps across its 11-round min-max ranges (`a-list-meta` `mix-fwd` `1.032x`, `a-vec-assoc` `iso` `1.027x`, `b-sv-with-meta` `mix-fwd` `1.026x`, `a-list-meta` `iso` `1.023x`, `a-map-hash` `mix-rev` `1.021x`), and all 18 rows covering metadata-preserving updates on hash sets, sorted sets, lists, and maps stay within `0.964x-1.016x` with overlapping ranges.

### Verdicts

- **Site (a) — `metaFields` / `setMeta`:** **Split verdict.**
  - Writing metadata onto newly updated vectors and subvector views via `setMeta` **did** cause V8 field-constness deoptimizations (**12** on vectors, **8** on subvector views) and slowed forward-order `(meta v)` reads by ~13-15% (`2.62` vs. `2.28 ns/op`). Constructing updated vectors and subvector views with their final metadata upfront eliminates all 20 deoptimizations (`12 -> 0` and `8 -> 0`), restores `(meta v)` to isolated speed (`0.868x`, non-overlapping faster), and keeps `0/62` raw ratchet growth (`-66 B` raw on `OUT_DIR/js_runtime.js`, `-4` to `-52 B` raw across vector-using `advanced` bundles; gzipped sizes grow slightly — `+65 B` on `OUT_DIR/js_runtime.js`, `+16 B` on `datafy`, `+1 B` on `zip`, `+14 B` on `data`, `+8 B` on `all-five` — which is accepted because the size ratchet is on raw size). Keeping `preserveMeta`'s hot path inline avoids the `7.9%` `a-sset-disj-meta` reverse-mixed slowdown seen when `preserveMeta` delegated unconditionally, leaving all 18 metadata-update rows for sets, lists, and maps at parity (`0.964x-1.016x`, all overlapping).
  - By contrast, `metaFields` (used by public constructors for maps, lists, conses, repeats, queues, and chunked seqs) causes **0** field-constness deoptimizations and **no** measurable slowdown across all map and list rows, because those collection types do not create metadata or hash fields in their constructors — so `metaFields` adds properties on a new object shape rather than mutating an existing constant field. No change was made to `metaFields`.
  - Calling `with-meta` on a `Var` (`a5-var-setmeta`) triggers 3 constness deoptimizations in `metaOf`/`ownMeta`, with negligible timing delta (`5.92` isolated vs. `6.22 ns/op` forward mixed) and would grow non-Var `with-meta` ratchet fixtures if special-cased in `copyWithMeta`; it is left unchanged and tracked alongside the remaining unmeasured late-write candidates (`hashed`, deferred Var `:test` metadata, public field setters, and `subvec`'s `v` field) in `light-cljs-1227`.
- **Site (b) — `SubvecValue`:** **Cost confirmed and fixed.** Writing metadata and hash onto a freshly built subvector caused **4** V8 field-constness deoptimizations in every case — even when both values were `nil` (`(Subvec. nil v 1 9 nil)`) — and slowed forward-order `(meta sv)` reads by ~9% (`2.47` vs. `2.25 ns/op`). Passing metadata and hash directly into subvector construction eliminates all 4 deoptimizations (`4 -> 0`), restores `(meta sv)` to isolated speed (`0.914x`, non-overlapping faster), and shrinks raw emitted code (`0/62` raw ratchet growth; small gzip increases above accepted because the ratchet is on raw size) with `0/90` rows non-overlapping slower across isolated, forward-mixed, and reverse-mixed runs.

## Support 21+ literal arguments on Vars and MetaFns (`light-cljs-1225`)

Measured with [`benchmarks/var-call-cost.bb`](https://github.com/isaksky/light-cljs/blob/7a729fefb1f609020e36c598264a8da059a60ed2/benchmarks/var-call-cost.bb) on fresh release `light-cljs` binaries built from the merge base `master` `5f7276a1` (SHA-256 `e42948585b457d3a`) vs. this branch `8b51af99` (SHA-256 `a412d120c3caa347`), Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded for every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders (`23/23` identical checksums).

### Runtime changes and output sizes

- `varPrototype.call` forwards arbitrary literal argument counts directly to the dereferenced root (`call(_s, ...a) { return d(this).call(null, ...a); }`) instead of routing 21 literal arguments through the rest-seq `arity$21` slot. An earlier identical-arm ternary (`a.length < 21 ? d(this).call(null, ...a) : d(this).call(null, ...a)`) was tested head-to-head against the unguarded call in two fresh 11-round `advanced` A/B runs (`28c39546c47482ba` vs. `a412d120c3caa347`, loads `5.21 -> 9.28` and `9.92 -> 9.33`, unreserved): although `var-held-0..3` medians leaned slower without the guard (`1.006x-1.217x` and `1.018x-1.088x`), **`0/69` rows separated outside the 11-round min-max spread** in either run, so the identical-arm guard was removed.
- `MetaFnCell.type` creates `MetaFnCell.prototype` on frozen `ifnPrototype` (`Object.create(ifnPrototype, {cljs$lang$kind$$LKEY: {value: 46}, call: {value(_s, ...a) { return d(this).call(null, ...a); }}})`) so the prototype chain and non-enumerable kind key match `master`, while inheriting `ifnPrototype.apply`. Both `varPrototype` and `MetaFnCell.prototype` keep shared `cljs$core$IFn$_invoke$arity$0..21` dispatchers where direct arity-21 slot calls preserve the 20-arg + rest-seq `IFn` ABI (`apply(d(this), ...a)`).
- `ifnApply` routes `> 20`-arg non-variadic calls through `cljs$core$IFn$_invoke$arity$21` via `v.push(v.splice(20)); f.apply(value, v)` only when the value has no own `IFn` table or defines its own `21` entry (`(!m || m[21])`, where `m = ifnValues.get(value)`). That keeps large argument lists (e.g. `150,000` elements) off the JS call stack and produces proper seqs for `arguments` (`CLJS-3382`) on `Var`, `MetaFn`, and fixed-21 `IFn` types, keeps variadic `reify`/`deftype`/`defrecord` `IFn` implementations (`ifnVariadics.has(m ?? ifnMethods(value))`) unbundled, and preserves `specify!` `IFn` overrides on `Var`/`MetaFn` values whose own `IFn` table omits arity 21. `ifnMethods`, `ifnPrototype.call`, and `ifnInvokeEntry` are tightened without semantic changes so non-`MetaFn` fixtures stay below `master`.
- Full runtime `OUT_DIR/js_runtime.js` (`none`/`prepare`): `897,360 -> 897,075` raw (**`-285 B`**), `215,077 -> 215,045` `gzip -9 -n` (**`-32 B`**), keyed-field placeholders `2,752 -> 2,750` (`-2`, so expanded `none`/`prepare` bundles shrink `-293 B` raw).
- Size ratchet (`size_ratchet::emitted_sizes_stay_under_their_ceilings` compared directly against `master` `5f7276a1`): **`0/62` fixtures grow raw at any level** and zero ceilings were raised (`cljs-test-one` `160,837 -> 160,410` `-427 B`, `vary-meta-many-sites` `74,862 -> 74,475` `-387 B`, `vary-meta-as-value` `68,884 -> 68,510` `-374 B`, `implements-with-meta-both-branches` `66,490 -> 66,117` `-373 B`, `vary-meta-dead-assoc-fn` `79,198 -> 78,825` `-373 B`, `disj-with-meta-all-types` `189,055 -> 188,960` `-95 B`, `record-dissoc-with-into` `128,875 -> 128,819` `-56 B`, `cljs-pprint-only` `197,852 -> 197,797` `-55 B`, `cljs-pprint-format` `255,192 -> 255,137` `-55 B`, `record-protocol` `7,022 -> 7,009` `-13 B`, `std-all-five` `155,650 -> 155,640` `-10 B`).

### `var-call-cost.bb` timings (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/var-call-cost.bb --base target/base-light-cljs --branch target/release/light-cljs --rounds 11` (1-minute load average: compile `14.82`, run `14.76 -> 10.72`, unreserved). Summary: **`0/138` rows non-overlapping slower** across `none` and `advanced`.

All 12 `advanced` `var-held-0..3` rows (**0 faster, 12 slower `1.016x-1.206x`**, all overlapping across their 11-round min-max ranges):

| Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---:|---:|---:|---:|---|---|
| `iso` | `var-held-0` | 200,000 | 8.85 (8.65-10.64) | 10.67 (9.04-12.32) | 1.206x | slower | overlap |
| `iso` | `var-held-1` | 200,000 | 9.15 (8.63-9.51) | 9.56 (9.09-20.35) | 1.045x | slower | overlap |
| `iso` | `var-held-2` | 200,000 | 9.32 (6.60-18.48) | 9.85 (9.40-11.44) | 1.057x | slower | overlap |
| `iso` | `var-held-3` | 200,000 | 9.22 (8.62-18.12) | 9.47 (9.25-9.85) | 1.026x | slower | overlap |
| `mix-fwd` | `var-held-0` | 200,000 | 10.43 (9.40-11.16) | 10.60 (10.16-11.02) | 1.016x | slower | overlap |
| `mix-fwd` | `var-held-1` | 200,000 | 9.97 (9.48-10.47) | 10.22 (9.87-10.61) | 1.026x | slower | overlap |
| `mix-fwd` | `var-held-2` | 200,000 | 10.31 (9.61-10.70) | 10.91 (10.21-11.21) | 1.058x | slower | overlap |
| `mix-fwd` | `var-held-3` | 200,000 | 10.29 (9.85-10.83) | 10.72 (10.35-11.09) | 1.042x | slower | overlap |
| `mix-rev` | `var-held-0` | 200,000 | 9.70 (9.22-10.25) | 9.88 (9.57-10.75) | 1.019x | slower | overlap |
| `mix-rev` | `var-held-1` | 200,000 | 10.12 (9.60-10.57) | 10.35 (10.04-10.89) | 1.022x | slower | overlap |
| `mix-rev` | `var-held-2` | 200,000 | 10.25 (9.79-11.51) | 10.83 (10.39-12.88) | 1.057x | slower | overlap |
| `mix-rev` | `var-held-3` | 200,000 | 10.29 (9.91-10.67) | 10.88 (10.17-14.33) | 1.057x | slower | overlap |

All rows across `none` and `advanced` with a point estimate of `1.02x` or higher (every row overlaps across its 11-round min-max ranges):

| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Overlap? |
|---|---|---|---:|---:|---:|---:|---|
| `none` | `iso` | `direct-0` | 2,000,000 | 40.50 (39.41-43.15) | 41.38 (40.02-45.07) | 1.022x | overlap |
| `none` | `iso` | `var-held-0` | 200,000 | 45.65 (44.54-51.83) | 46.67 (45.28-48.60) | 1.022x | overlap |
| `none` | `iso` | `var-held-1` | 200,000 | 45.20 (42.71-47.00) | 46.21 (43.48-50.53) | 1.022x | overlap |
| `none` | `iso` | `var-held-2` | 200,000 | 44.42 (43.90-46.03) | 46.74 (44.11-48.73) | 1.052x | overlap |
| `none` | `mix-fwd` | `var-lit-1` | 10,000 | 1185 (1157-1275) | 1222 (1156-1284) | 1.031x | overlap |
| `none` | `mix-rev` | `direct-3` | 2,000,000 | 41.73 (40.04-48.64) | 42.66 (40.99-84.18) | 1.022x | overlap |
| `none` | `mix-rev` | `var-held-1` | 200,000 | 44.59 (43.44-60.19) | 45.68 (43.53-71.14) | 1.024x | overlap |
| `advanced` | `iso` | `var-held-0` | 200,000 | 8.85 (8.65-10.64) | 10.67 (9.04-12.32) | 1.206x | overlap |
| `advanced` | `iso` | `var-held-1` | 200,000 | 9.15 (8.63-9.51) | 9.56 (9.09-20.35) | 1.045x | overlap |
| `advanced` | `iso` | `var-held-2` | 200,000 | 9.32 (6.60-18.48) | 9.85 (9.40-11.44) | 1.057x | overlap |
| `advanced` | `iso` | `var-held-3` | 200,000 | 9.22 (8.62-18.12) | 9.47 (9.25-9.85) | 1.026x | overlap |
| `advanced` | `iso` | `deref-lit-1` | 10,000 | 1217 (1148-1316) | 1253 (1174-1361) | 1.029x | overlap |
| `advanced` | `iso` | `apply-direct-variadic` | 300,000 | 31.66 (30.45-51.78) | 33.12 (29.41-60.30) | 1.046x | overlap |
| `advanced` | `mix-fwd` | `var-held-1` | 200,000 | 9.97 (9.48-10.47) | 10.22 (9.87-10.61) | 1.026x | overlap |
| `advanced` | `mix-fwd` | `var-held-2` | 200,000 | 10.31 (9.61-10.70) | 10.91 (10.21-11.21) | 1.058x | overlap |
| `advanced` | `mix-fwd` | `var-held-3` | 200,000 | 10.29 (9.85-10.83) | 10.72 (10.35-11.09) | 1.042x | overlap |
| `advanced` | `mix-fwd` | `var-lit-0` | 10,000 | 1065 (1040-1120) | 1098 (1006-1119) | 1.031x | overlap |
| `advanced` | `mix-fwd` | `var-lit-variadic` | 10,000 | 921.1 (887.0-1090) | 952.4 (909.8-1114) | 1.034x | overlap |
| `advanced` | `mix-rev` | `direct-0` | 2,000,000 | 0.67 (0.65-0.72) | 0.70 (0.62-0.88) | 1.038x | overlap |
| `advanced` | `mix-rev` | `direct-1` | 2,000,000 | 0.68 (0.66-0.73) | 0.71 (0.66-0.78) | 1.046x | overlap |
| `advanced` | `mix-rev` | `var-held-1` | 200,000 | 10.12 (9.60-10.57) | 10.35 (10.04-10.89) | 1.022x | overlap |
| `advanced` | `mix-rev` | `var-held-2` | 200,000 | 10.25 (9.79-11.51) | 10.83 (10.39-12.88) | 1.057x | overlap |
| `advanced` | `mix-rev` | `var-held-3` | 200,000 | 10.29 (9.91-10.67) | 10.88 (10.17-14.33) | 1.057x | overlap |
| `advanced` | `mix-rev` | `var-lit-variadic` | 10,000 | 956.6 (945.2-1013) | 1001 (935.5-1069) | 1.046x | overlap |

### Shared call helpers (`MetaFn`, `reify IFn`, `deftype IFn`, keyword; unreserved, 11 alternated rounds)

Head-to-head comparison of `master` `5f7276a1` (`e42948585b457d3a`) vs. branch `8b51af99` (`a412d120c3caa347`) at `advanced` across the callers affected by trimming `ifnMethods`, `ifnPrototype.call`, and `MetaFnCell.prototype.call` (`N = 500,000`, 11 alternated rounds, 1-minute load `18.02 -> 17.24`, unreserved, identical checksums on every row):

| Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Overlap? |
|---|---|---:|---:|---:|---:|---|
| `iso` | `metafn-1` | 500,000 | 23.13 (22.73-27.36) | 4.74 (4.55-5.53) | **0.205x** | no-overlap (faster) |
| `iso` | `reify-ifn-1` | 500,000 | 13.37 (13.19-13.67) | 13.28 (12.94-13.70) | 0.993x | overlap |
| `iso` | `deftype-ifn-1` | 500,000 | 13.36 (12.34-13.63) | 13.25 (12.77-14.15) | 0.992x | overlap |
| `iso` | `keyword-1` | 500,000 | 2.10 (1.61-2.21) | 2.11 (1.75-2.19) | 1.007x | overlap |
| `mix-fwd` | `metafn-1` | 500,000 | 23.18 (22.72-24.19) | 4.67 (4.50-5.29) | **0.202x** | no-overlap (faster) |
| `mix-fwd` | `reify-ifn-1` | 500,000 | 13.83 (13.67-14.38) | 13.69 (13.46-15.53) | 0.990x | overlap |
| `mix-fwd` | `deftype-ifn-1` | 500,000 | 13.86 (13.28-14.07) | 13.73 (13.55-15.15) | 0.990x | overlap |
| `mix-fwd` | `keyword-1` | 500,000 | 2.15 (2.11-2.18) | 2.15 (2.11-2.38) | 1.001x | overlap |
| `mix-rev` | `metafn-1` | 500,000 | 23.55 (22.61-24.80) | 5.40 (5.29-8.39) | **0.229x** | no-overlap (faster) |
| `mix-rev` | `reify-ifn-1` | 500,000 | 13.86 (13.37-14.53) | 13.97 (13.26-15.49) | 1.008x | overlap |
| `mix-rev` | `deftype-ifn-1` | 500,000 | 13.64 (13.06-15.13) | 13.58 (13.29-15.46) | 0.996x | overlap |
| `mix-rev` | `keyword-1` | 500,000 | 2.04 (1.65-2.14) | 1.67 (1.58-2.07) | 0.819x | overlap |

Direct `MetaFnCell.prototype.call` speeds `metafn-1` calls up by `4.4x-5.0x` (non-overlapping faster in all three modes), while `reify-ifn-1`, `deftype-ifn-1`, and `keyword-1` remain at parity (`0.819x-1.008x`, all overlapping).

## Avoiding per-evaluation `VarCell` descriptor and `definitionVar` metadata rebuilds (`light-cljs-1222`)

After `light-cljs-1219` and `light-cljs-1225`, every literal `#'f` evaluation still spent ~840-1,355 ns/call at `advanced` (and ~1,185-2,070 ns/call at `none`) because `VarCell` called `Object.defineProperties` on every instance and `definitionVar` eagerly built and merged the full 8-key metadata map even when `(meta v)` was never read. This change replaces `Object.defineProperties` in `VarCell` with four own enumerable, writable `$LKEY` `Symbol.for`-keyed fields (`varVal`, `varSym`, `varMeta`, `varTest`), defers `definitionVar`'s metadata map construction until `(meta v)` is first read (snapshotting `root.cljs$lang$test` when `#'f` is evaluated and caching the built map in `deferredVarMetadata` via a direct `kindHooks.varMeta` hook, omitting `VarCell.meta` when `definitionVar` is live), constructs `with-meta` Var copies with their final metadata upfront (preserving `specify! IFn` string slots via `extendInstance.varCopy`), and removes the redundant `vars.get` wrapper. The runtime never writes any `VarCell` field after construction.

**Field visibility and writability trade-off (accepted):** Because `VarCell`'s four fields are enumerable, writable symbol-keyed properties rather than non-enumerable string properties, `Object.keys`, `for..in`, `JSON.stringify`, and `pr-str` still do not see them (unchanged from `master`), whereas `Object.getOwnPropertyNames` now returns `[]` instead of listing the three internal string-keyed field names (`val`, `sym`, `meta`) that `master` returned. Meanwhile, `Object.getOwnPropertySymbols`, `Reflect.ownKeys`, Node's `console.log`/`util.inspect`, object spread `{...v}`, and `Object.assign({}, v)` do see or copy them, and the underlying `val` and `sym` symbol-keyed fields are writable rather than read-only. Re-hiding them via `Object.defineProperties` would bring back the per-construction cost this change removes. Separate Var identity (`(identical? #'f #'f)` remains `false`, matching `master` and upstream ClojureScript) and exact `(meta #'f)` key order (`[:ns :name :doc :file :line :column :arglists :test]`) are unchanged.

Measured on fresh release V8 binaries (`branch` SHA-256 `0b5f5d618f5df1b0...` vs. `master` `133bf7e0` SHA-256 `9cbe08b4e86cb734...`), Node.js `v26.12.1`, Babashka `v1.13.230`:

- **Sizes (raw and `gzip -9`, vs. `master` `133bf7e0`):**
  - `OUT_DIR/js_runtime.js` (before `$LKEY` expansion): `897,075 -> 896,955` raw (`-120 B`), `215,045 -> 215,057` `gzip -9` (`+12 B`). Because each `$LKEY` placeholder expands by `+4 B` and this change removes 14 `$LKEY` property references (`2,750 -> 2,736`, `-56 B` after expansion), emitted `none`/`prepare` bundles shrink `-176 B` raw (`-120 - 56 = -176 B`): e.g. minimal `none` bundle `908,567 -> 908,391` raw (`-176 B`), `215,678 -> 215,709` `gzip -9` (`+31 B`).
  - Ratchet fixtures (`size_ratchet::emitted_sizes_stay_under_their_ceilings` compared directly against `master` `133bf7e0`): `0/62` grow raw at any level and `0` ceilings are raised (`none`/`prepare`: all `62/62` shrink `-176 B` raw; `advanced`: `30/62` shrink `-2` to `-62 B`, `32/62` unchanged `+0 B`), including `cljs-test-one` `160,410 -> 160,405` raw (`-5 B`; CLI bundle `170,873 -> 170,868` raw, `46,305 -> 46,442` `gzip -9` `+137 B`), `disj-with-meta-all-types` `188,960 -> 188,957` raw (`-3 B`), `clojure-core-protocols` `69,591 -> 69,529` raw (`-62 B`, ceiling tightened `69,700 -> 69,600`), `clojure-datafy` `84,619 -> 84,596` (`-23 B`), `clojure-zip` `104,009 -> 103,988` (`-21 B`), `clojure-data` `132,707 -> 132,686` (`-21 B`), `std-all-five` `155,640 -> 155,616` (`-24 B`), `cljs-pprint-only` `197,797 -> 197,773` (`-24 B`), and `cljs-pprint-format` `255,137 -> 255,113` (`-24 B`).
  - Standard-namespaces `advanced` CLI probes (raw and `gzip -9`): `core-protocols` `23,705 -> 23,644` raw (`-61 B`) / `7,208 -> 7,200` `gzip -9` (`-8 B`), `datafy` `76,597 -> 76,574` (`-23 B`) / `21,318 -> 21,334` (`+16 B`), `zip` `65,990 -> 65,988` (`-2 B`) / `17,554 -> 17,550` (`-4 B`), `data` `124,225 -> 124,204` (`-21 B`) / `33,471 -> 33,492` (`+21 B`).
  - Standalone Var-only probe (`(defn f [x] (+ x 1)) (js/console.log (#'f 41))`, `advanced`, not a ratchet fixture): `100,594 -> 100,608` raw (`+14 B`), `26,371 -> 26,442` `gzip -9` (`+71 B`).
- **Var call, deref, and `apply` timings ([`benchmarks/var-call-cost.bb`](https://github.com/isaksky/light-cljs/blob/7a729fefb1f609020e36c598264a8da059a60ed2/benchmarks/var-call-cost.bb), 11 alternated rounds vs. `master` `133bf7e0`, load `7.96` compile / `7.96 -> 48.58` run, unreserved; `23/23` identical checksums; `ns/call` medians with `min-max` and `branch/base` ratio):**
  - Across all `138` rows (`23` cases x `3` modes x `2` levels), **`0/138` rows are slower outside the 11-round min-max spread**. All `48/48` literal Var rows (`deref-lit-1`, `var-lit-0..3`, `var-lit-variadic`, `apply-var-lit-3`, `apply-var-lit-variadic` across both levels and all three modes) are faster (**5.8x-14.3x** faster at `advanced`, all `24/24` non-overlapping; **2.8x-6.1x** faster at `none`, `22/24` non-overlapping and `2/24` overlapping due to a round-11 load spike), and `deref-held-1` medians drop **8-18%** (`0.824x` `none iso`, `0.916x` `advanced iso`, `0.902x` `advanced mix-fwd`, `0.923x` `advanced mix-rev`, overlapping) from dropping `vars.get`'s duplicate `vars.has` check.
  - Every row across all `138` with a point estimate of `1.02x` or more (`29` rows total — **all `29` slower, all `29` overlapping** across their 11-round min-max ranges):
    - `none iso` (`3` rows, slower, overlap): `var-held-0` (`1.023x`), `var-held-variadic` (`1.024x`), `apply-direct-variadic` (`1.020x`).
    - `none mix-fwd` (`1` row, slower, overlap): `var-held-variadic` (`1.029x`).
    - `none mix-rev` (`8` rows, slower, overlap): `direct-2` (`1.026x`), `direct-3` (`1.029x`), `var-held-0` (`1.022x`), `var-held-1` (`1.029x`), `var-held-2` (`1.022x`), `var-held-3` (`1.023x`), `var-held-variadic` (`1.032x`), `apply-direct-variadic` (`1.041x`).
    - `advanced iso` (`4` rows, slower, overlap): `direct-2` (`1.027x`), `direct-variadic` (`1.044x`), `var-held-variadic` (`1.023x`), `apply-var-held-3` (`1.034x`).
    - `advanced mix-fwd` (`5` rows, slower, overlap): `direct-2` (`1.030x`), `apply-direct-3` (`1.109x`), `apply-var-held-3` (`1.048x`), `apply-direct-variadic` (`1.158x`), `apply-var-held-variadic` (`1.127x`).
    - `advanced mix-rev` (`8` rows, slower, overlap): `direct-0` (`1.034x`), `direct-1` (`1.046x`), `direct-variadic` (`1.215x`), `var-held-1` (`1.023x`), `var-held-variadic` (`1.139x`), `apply-direct-3` (`1.105x`), `apply-var-held-3` (`1.065x`), `apply-var-held-variadic` (`1.035x`).
  - **Semi-space and `apply-var-held-variadic` warm-up note:** Just as in `light-cljs-1219`, the `advanced` mixed medians on `apply-*` and `*-variadic` can lean ~5-22% slower on default V8 flags because the branch allocates far less during the preceding `var-lit-*` / `apply-var-lit-*` loops (keeping V8's smaller default semi-space; in earlier pre-rebase checks against `5f7276a1` under `node --min-semi-space-size=8` at load `4.51 -> 4.66`, `0/46` mixed rows separated outside spread and `apply-direct-3` `fwd` moved from `1.119x` to `0.987x`, `apply-var-held-variadic` `fwd` from `1.150x` to `0.977x`, `direct-variadic` `rev` from `1.265x` to `1.046x` overlapping). On `apply-var-held-variadic` `mix-rev`, default flags overlapped (`1.035x` here vs. `133bf7e0`; `1.014x` and `0.983x` vs. `5f7276a1`), while under `--min-semi-space-size=8` at the benchmark's 5,000-call warm-up it measured `1.025x` (overlapping, load `4.51 -> 4.66`), `1.094x` (non-overlapping, load `11.84`), and `1.116x` (overlapping, load `14.13`), and `50.57 (48.79-63.78) -> 50.50 (48.22-51.51)` (`0.999x`, 11 rounds) when its warm-up was raised to 100,000 calls.

### Level `none` (unreserved, 11 alternated rounds vs. `133bf7e0`, load `7.96 -> 48.58`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) | Iso branch vs ref |
|---|---:|---:|---:|---:|---:|
| `direct-0` | 2000000 | `42.16 (39.23-45.18) -> 41.91 (39.93-59.61)` (0.994x) | `41.13 (39.99-56.55) -> 41.37 (39.49-68.94)` (1.006x) | `40.91 (39.63-48.57) -> 41.60 (40.02-47.77)` (1.017x) | 1.00x |
| `direct-1` | 2000000 | `40.71 (39.99-55.33) -> 40.79 (40.00-59.65)` (1.002x) | `41.77 (40.26-62.87) -> 41.68 (40.24-49.76)` (0.998x) | `41.31 (39.78-67.47) -> 41.51 (40.30-43.52)` (1.005x) | 1.00x |
| `direct-2` | 2000000 | `41.98 (39.95-55.45) -> 41.57 (40.33-54.73)` (0.990x) | `41.47 (40.44-59.85) -> 41.55 (40.13-135.9)` (1.002x) | `40.80 (40.24-51.53) -> 41.88 (40.26-65.45)` (1.026x) | 1.00x |
| `direct-3` | 2000000 | `43.48 (40.72-50.09) -> 42.49 (40.46-76.71)` (0.977x) | `42.78 (40.82-51.57) -> 43.18 (40.71-59.34)` (1.009x) | `41.55 (40.80-53.30) -> 42.73 (41.72-60.83)` (1.029x) | 1.00x |
| `direct-variadic` | 500000 | `85.28 (82.54-96.54) -> 84.97 (82.91-103.6)` (0.996x) | `85.46 (80.65-143.1) -> 86.01 (81.37-116.7)` (1.006x) | `84.14 (81.37-151.5) -> 85.69 (80.45-121.2)` (1.018x) | 1.00x |
| `var-held-0` | 200000 | `47.66 (45.01-163.0) -> 48.77 (45.06-100.3)` (1.023x) | `46.44 (44.66-61.67) -> 45.17 (43.74-73.86)` (0.973x) | `44.99 (44.03-46.94) -> 46.00 (43.73-47.60)` (1.022x) | 1.16x |
| `var-held-1` | 200000 | `47.59 (44.01-54.64) -> 46.25 (44.37-57.22)` (0.972x) | `46.21 (44.88-53.53) -> 46.82 (44.48-138.7)` (1.013x) | `45.58 (42.66-47.00) -> 46.88 (45.02-75.01)` (1.029x) | 1.13x |
| `var-held-2` | 200000 | `46.73 (44.54-122.6) -> 46.30 (43.63-53.57)` (0.991x) | `46.12 (45.57-51.25) -> 46.31 (44.47-58.69)` (1.004x) | `45.49 (43.90-48.06) -> 46.48 (44.76-90.47)` (1.022x) | 1.11x |
| `var-held-3` | 200000 | `47.49 (44.61-55.47) -> 47.34 (44.64-57.07)` (0.997x) | `47.07 (45.66-55.42) -> 47.65 (44.57-51.84)` (1.012x) | `46.64 (45.55-72.00) -> 47.69 (45.94-48.99)` (1.023x) | 1.11x |
| `var-held-variadic` | 100000 | `96.88 (92.09-157.0) -> 99.17 (94.01-182.9)` (1.024x) | `91.79 (87.01-139.7) -> 94.47 (88.69-218.1)` (1.029x) | `91.24 (86.18-176.0) -> 94.21 (85.35-97.26)` (1.032x) | 1.17x |
| `deref-held-1` | 500000 | `67.38 (66.31-116.2) -> 55.51 (52.92-69.50)` (0.824x) | `68.75 (65.78-107.8) -> 66.84 (64.12-156.0)` (0.972x) | `69.20 (67.68-132.8) -> 68.08 (65.75-102.7)` (0.984x) | 1.36x |
| `deref-lit-1` | 10000 | `1692 (1550-3788) -> 366.6 (323.2-1403)` (**0.217x**) | `1772 (1549-4096) -> 323.3 (291.4-878.1)` (**0.182x**) | `1246 (1188-1675) -> 265.1 (237.1-298.5)` (**0.213x**) | 8.99x |
| `var-lit-0` | 10000 | `1641 (1501-3319) -> 343.5 (301.7-1022)` (**0.209x**) | `1378 (1320-4412) -> 225.4 (192.7-922.6)` (**0.164x**) | `1187 (1149-3227) -> 200.7 (185.4-267.7)` (**0.169x**) | 8.20x |
| `var-lit-1` | 10000 | `1618 (1523-3347) -> 351.2 (312.5-1460)` (**0.217x**) | `1216 (1175-2710) -> 233.7 (220.5-1462)` (0.192x) | `1230 (1156-3332) -> 233.6 (218.9-384.1)` (**0.190x**) | 8.61x |
| `var-lit-2` | 10000 | `1629 (1546-3587) -> 355.4 (317.4-1043)` (**0.218x**) | `1246 (1192-2210) -> 254.5 (229.8-1076)` (**0.204x**) | `1207 (1157-1618) -> 242.5 (217.8-257.3)` (**0.201x**) | 8.55x |
| `var-lit-3` | 10000 | `1641 (1564-3848) -> 371.2 (333.1-920.6)` (**0.226x**) | `1260 (1183-2048) -> 250.8 (221.8-826.0)` (**0.199x**) | `1242 (1180-1853) -> 262.7 (219.6-393.7)` (**0.211x**) | 8.74x |
| `var-lit-variadic` | 10000 | `1668 (1593-4138) -> 430.0 (407.0-1262)` (**0.258x**) | `1340 (1302-2136) -> 331.3 (294.2-1109)` (**0.247x**) | `1389 (1277-2508) -> 352.1 (320.4-471.6)` (**0.254x**) | 5.06x |
| `apply-direct-3` | 500000 | `170.5 (166.0-307.0) -> 168.6 (164.5-238.6)` (0.989x) | `177.0 (168.6-473.0) -> 175.3 (162.3-404.3)` (0.991x) | `179.6 (174.3-259.8) -> 182.0 (170.1-271.6)` (1.013x) | 3.97x |
| `apply-var-held-3` | 200000 | `198.1 (193.0-396.7) -> 198.5 (189.3-288.8)` (1.002x) | `200.4 (194.9-541.4) -> 197.2 (190.6-243.2)` (0.984x) | `203.8 (198.9-357.9) -> 207.6 (198.5-486.5)` (1.019x) | 1.18x |
| `apply-var-lit-3` | 10000 | `1899 (1812-5625) -> 587.1 (553.0-1809)` (**0.309x**) | `1522 (1434-7619) -> 433.8 (406.1-1023)` (**0.285x**) | `1647 (1523-3547) -> 465.6 (414.4-678.2)` (**0.283x**) | 3.48x |
| `apply-direct-variadic` | 300000 | `141.9 (137.6-280.9) -> 144.7 (137.6-263.7)` (1.020x) | `151.8 (141.3-276.0) -> 151.4 (145.3-270.6)` (0.997x) | `149.7 (142.2-240.5) -> 155.8 (147.2-272.4)` (1.041x) | 1.70x |
| `apply-var-held-variadic` | 100000 | `274.5 (262.4-456.0) -> 272.1 (263.0-720.3)` (0.991x) | `269.5 (258.3-372.3) -> 263.8 (254.9-392.3)` (0.979x) | `263.1 (250.7-591.6) -> 261.1 (254.1-432.4)` (0.993x) | 1.88x |
| `apply-var-lit-variadic` | 10000 | `2071 (1909-4252) -> 693.1 (632.5-1395)` (**0.335x**) | `1551 (1447-2779) -> 479.8 (453.5-918.4)` (**0.309x**) | `1987 (1871-4480) -> 702.4 (633.7-2014)` (0.353x) | 4.79x |

### Level `advanced` (unreserved, 11 alternated rounds vs. `133bf7e0`, load `7.96 -> 48.58`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) | Iso branch vs ref |
|---|---:|---:|---:|---:|---:|
| `direct-0` | 2000000 | `1.28 (1.20-1.42) -> 1.25 (1.21-1.77)` (0.979x) | `0.62 (0.56-0.78) -> 0.61 (0.57-0.87)` (0.982x) | `0.67 (0.62-0.81) -> 0.70 (0.62-0.74)` (1.034x) | 1.00x |
| `direct-1` | 2000000 | `1.29 (1.25-2.63) -> 1.27 (1.23-1.49)` (0.990x) | `0.74 (0.71-1.00) -> 0.72 (0.69-0.92)` (0.970x) | `0.69 (0.62-1.46) -> 0.72 (0.65-0.82)` (1.046x) | 1.00x |
| `direct-2` | 2000000 | `0.60 (0.56-1.91) -> 0.61 (0.55-0.89)` (1.027x) | `0.68 (0.66-0.98) -> 0.70 (0.64-0.89)` (1.030x) | `0.67 (0.59-0.75) -> 0.67 (0.62-0.78)` (0.992x) | 1.00x |
| `direct-3` | 2000000 | `0.63 (0.58-1.06) -> 0.62 (0.56-0.88)` (0.993x) | `0.70 (0.62-1.14) -> 0.70 (0.63-0.81)` (0.990x) | `0.69 (0.63-0.83) -> 0.67 (0.63-0.76)` (0.984x) | 1.00x |
| `direct-variadic` | 500000 | `5.88 (5.55-7.29) -> 6.14 (5.61-25.63)` (1.044x) | `7.32 (6.35-27.40) -> 6.53 (6.08-10.16)` (0.892x) | `5.48 (5.19-7.44) -> 6.66 (6.07-8.80)` (1.215x) | 1.00x |
| `var-held-0` | 200000 | `10.72 (9.00-11.83) -> 10.90 (9.20-11.96)` (1.017x) | `10.89 (9.92-43.55) -> 10.80 (10.45-13.47)` (0.992x) | `9.91 (9.31-10.20) -> 9.85 (9.16-10.41)` (0.994x) | 8.68x |
| `var-held-1` | 200000 | `9.62 (8.54-39.62) -> 9.49 (8.99-13.30)` (0.987x) | `10.91 (9.88-19.08) -> 10.40 (9.86-14.71)` (0.953x) | `10.19 (9.68-13.22) -> 10.42 (9.69-11.50)` (1.023x) | 7.46x |
| `var-held-2` | 200000 | `9.97 (9.37-10.48) -> 10.09 (9.07-51.94)` (1.013x) | `11.00 (10.37-22.87) -> 10.94 (10.42-13.33)` (0.995x) | `10.88 (10.02-12.13) -> 10.85 (10.23-12.79)` (0.997x) | 16.48x |
| `var-held-3` | 200000 | `9.61 (8.91-21.55) -> 9.41 (8.66-16.67)` (0.980x) | `10.75 (9.90-14.28) -> 10.73 (10.38-12.19)` (0.998x) | `10.71 (10.11-13.31) -> 10.86 (10.34-15.23)` (1.014x) | 15.16x |
| `var-held-variadic` | 100000 | `52.57 (51.04-359.9) -> 53.77 (52.00-74.49)` (1.023x) | `55.06 (51.23-167.4) -> 54.09 (48.44-100.5)` (0.982x) | `42.64 (40.23-54.61) -> 48.59 (44.65-118.5)` (1.139x) | 8.76x |
| `deref-held-1` | 500000 | `10.08 (9.58-14.18) -> 9.23 (8.68-9.67)` (0.916x) | `10.53 (9.73-13.01) -> 9.50 (9.03-14.68)` (0.902x) | `10.37 (9.90-10.65) -> 9.57 (9.32-10.56)` (0.923x) | 7.25x |
| `deref-lit-1` | 10000 | `1228 (1136-1576) -> 122.2 (113.4-184.4)` (**0.100x**) | `1230 (1161-2460) -> 92.95 (65.80-230.0)` (**0.076x**) | `852.4 (810.7-1042) -> 87.25 (65.84-237.1)` (**0.102x**) | 96.01x |
| `var-lit-0` | 10000 | `1208 (1135-1725) -> 116.6 (106.0-429.4)` (**0.097x**) | `1118 (1028-1348) -> 81.60 (72.79-179.3)` (**0.073x**) | `842.4 (815.9-1086) -> 59.84 (50.53-133.4)` (**0.071x**) | 92.94x |
| `var-lit-1` | 10000 | `1236 (1149-1780) -> 124.0 (99.27-166.6)` (**0.100x**) | `937.0 (870.0-1178) -> 85.48 (69.97-182.6)` (**0.091x**) | `872.1 (782.3-1077) -> 66.41 (55.05-258.4)` (**0.076x**) | 97.42x |
| `var-lit-2` | 10000 | `1198 (1166-2813) -> 136.6 (116.6-639.8)` (**0.114x**) | `865.0 (821.4-938.0) -> 78.48 (59.10-154.4)` (**0.091x**) | `854.1 (813.0-1129) -> 71.50 (58.45-293.1)` (**0.084x**) | 222.90x |
| `var-lit-3` | 10000 | `1243 (1151-2730) -> 132.3 (109.4-900.6)` (**0.106x**) | `863.4 (795.8-1093) -> 60.54 (55.17-172.0)` (**0.070x**) | `875.6 (832.4-1081) -> 66.80 (60.09-121.1)` (**0.076x**) | 213.07x |
| `var-lit-variadic` | 10000 | `1325 (1190-2840) -> 166.5 (147.9-511.8)` (**0.126x**) | `935.1 (906.4-1028) -> 142.1 (131.5-313.6)` (**0.152x**) | `985.4 (941.1-1371) -> 168.5 (146.0-590.4)` (**0.171x**) | 27.11x |
| `apply-direct-3` | 500000 | `19.77 (19.10-58.79) -> 19.68 (18.67-83.95)` (0.995x) | `17.63 (16.24-20.81) -> 19.55 (18.78-88.93)` (1.109x) | `19.67 (18.92-33.29) -> 21.74 (20.51-52.87)` (1.105x) | 31.68x |
| `apply-var-held-3` | 200000 | `32.97 (30.77-82.75) -> 34.09 (29.80-61.64)` (1.034x) | `40.51 (37.31-47.30) -> 42.46 (40.99-73.97)` (1.048x) | `27.94 (25.95-40.16) -> 29.76 (28.10-69.54)` (1.065x) | 1.73x |
| `apply-var-lit-3` | 10000 | `1286 (1216-3099) -> 154.3 (137.9-569.2)` (**0.120x**) | `957.3 (896.0-2054) -> 124.7 (106.5-238.5)` (**0.130x**) | `1151 (1073-1678) -> 176.1 (156.4-447.2)` (**0.153x**) | 7.84x |
| `apply-direct-variadic` | 300000 | `35.03 (30.34-102.2) -> 33.39 (29.36-135.5)` (0.953x) | `29.57 (27.60-87.33) -> 34.25 (32.61-103.6)` (1.158x) | `33.64 (31.77-97.04) -> 33.54 (29.68-64.39)` (0.997x) | 5.44x |
| `apply-var-held-variadic` | 100000 | `86.00 (80.67-347.7) -> 86.56 (80.85-412.5)` (1.007x) | `71.26 (67.03-106.8) -> 80.28 (76.24-302.2)` (1.127x) | `76.53 (73.65-129.6) -> 79.24 (73.65-160.8)` (1.035x) | 2.59x |
| `apply-var-lit-variadic` | 10000 | `1346 (1239-4460) -> 208.1 (192.2-894.9)` (**0.155x**) | `926.6 (882.5-1338) -> 126.2 (109.1-218.7)` (**0.136x**) | `1356 (1267-2374) -> 206.8 (193.7-367.8)` (**0.152x**) | 6.23x |

### Shared `metaOf` and `copyWithMeta` timings (`advanced`, unreserved, 11 alternated rounds)

In Phase A, checking `value?.cljs$lang$kind$$LKEY === 45 && kindHooks.varMeta` in `metaOf` prevented V8 TurboFan loop peeling on `(meta atom)` (slowing isolated `(meta atom)` from `1.30` to `3.40 ns/op`, `2.62x`). Reordering the check to `kindHooks.varMeta && value != null && value.cljs$lang$kind$$LKEY === 45` (so `kindHooks.varMeta` constant-folds to `undefined` in non-Var programs and avoids optional-chaining overhead in Var programs) and installing `definitionVar.meta` directly onto `kindHooks.varMeta` (dropping `kindHooks.metaDeferred`) restores full parity on every non-Var `meta` and `with-meta` path (measured against `5f7276a1`; `light-cljs-1225` did not touch `metaOf`, `copyWithMeta`, `VarCell`, or `definitionVar`):

- **Non-Var workload (`9` cases x `3` modes = `27` rows, load `4.86 -> 4.06`, unreserved):** `0/27` slower, `0/27` rows with a point estimate `>= 1.02x` (every row `0.979x-1.019x`, overlapping).

| Case | N | Isolated base -> branch `ns/op` (min-max, ratio) | Mixed fwd base -> branch `ns/op` (min-max, ratio) | Mixed rev base -> branch `ns/op` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `meta-vec` | 2000000 | `2.19 (2.13-4.19) -> 2.19 (2.09-2.22)` (1.001x) | `2.16 (2.14-2.24) -> 2.20 (2.10-2.24)` (1.015x) | `13.17 (12.76-15.93) -> 13.07 (12.85-13.74)` (0.992x) |
| `meta-amap` | 2000000 | `1.73 (1.66-1.78) -> 1.76 (1.68-1.81)` (1.019x) | `2.24 (2.15-2.28) -> 2.26 (2.17-2.36)` (1.013x) | `13.03 (12.69-15.24) -> 13.09 (12.82-13.43)` (1.005x) |
| `meta-hmap` | 2000000 | `1.77 (1.69-1.83) -> 1.73 (1.67-1.81)` (0.979x) | `2.87 (2.73-2.99) -> 2.90 (2.87-3.05)` (1.010x) | `13.10 (12.83-16.03) -> 13.01 (12.80-13.35)` (0.994x) |
| `meta-atom` | 2000000 | `1.26 (1.20-1.29) -> 1.25 (1.17-1.32)` (0.991x) | `3.37 (3.30-3.48) -> 3.36 (3.30-3.50)` (1.000x) | `9.45 (9.26-9.66) -> 9.28 (9.25-9.53)` (0.982x) |
| `meta-fn` | 2000000 | `1.78 (1.73-1.84) -> 1.79 (1.69-1.93)` (1.006x) | `8.57 (8.44-8.92) -> 8.49 (8.39-9.10)` (0.990x) | `8.13 (7.94-8.27) -> 8.06 (7.87-8.57)` (0.991x) |
| `with-meta-vec` | 500000 | `254.7 (249.8-266.3) -> 253.8 (245.8-257.9)` (0.996x) | `266.2 (261.5-276.5) -> 264.6 (257.3-275.5)` (0.994x) | `266.0 (260.8-306.6) -> 264.0 (259.5-291.8)` (0.992x) |
| `with-meta-amap` | 500000 | `224.8 (214.7-233.4) -> 227.0 (215.6-233.5)` (1.010x) | `249.5 (239.6-258.9) -> 244.6 (241.2-256.6)` (0.980x) | `247.5 (240.5-297.4) -> 246.9 (238.2-262.2)` (0.998x) |
| `with-meta-hmap` | 500000 | `223.6 (216.8-230.2) -> 225.2 (218.0-236.5)` (1.007x) | `254.2 (247.5-264.0) -> 258.8 (249.7-263.9)` (1.018x) | `243.4 (233.9-256.5) -> 245.4 (240.0-265.4)` (1.008x) |
| `with-meta-set` | 500000 | `218.9 (213.4-229.0) -> 218.4 (211.7-234.6)` (0.998x) | `246.9 (236.6-251.8) -> 246.6 (241.0-256.7)` (0.999x) | `219.6 (214.7-225.6) -> 221.7 (215.1-225.3)` (1.009x) |

- **With-Vars workload (`11` cases x `3` modes = `33` rows, adding `meta-var` and `with-meta-var` so `kindHooks.varMeta` and `kindHooks.varCopy` are live, load `4.06 -> 4.59`, unreserved):** `0/27` non-Var rows are slower outside the rounds' spread (`meta-atom` `mix-fwd` is `0.837x` non-overlapping faster and `meta-fn` `mix-rev` is `0.942x` non-overlapping faster; overlapping non-Var rows `>= 1.02x`, all slower/overlap: `meta-hmap` `iso` `1.022x`, `meta-hmap` `mix-rev` `1.021x`, `meta-atom` `mix-rev` `1.054x`, `with-meta-vec` `iso` `1.020x`, `with-meta-set` `mix-rev` `1.029x`). `with-meta-var` is **3.2x-4.0x faster** (`0.247x`-`0.312x`, non-overlapping). Repeated `(meta held-var)` on a single `definitionVar` (`meta-var`) is slower (`5.46 -> 8.28 ns/op`, `1.516x` iso; `12.70 -> 15.26`, `1.201x` mix-fwd; `5.49 -> 8.32`, `1.516x` mix-rev; review also measured `6.5 -> 10.3 ns` on one Var and `11 -> 17.6 ns` over 1,000 Vars, while evaluating `#'f` and reading its metadata once dropped from `780 -> 500 ns`): both `master` and this branch query `deferredVarMetadata` on Var metadata reads, and here realized `definitionVar` metadata is read through `kindHooks.varMeta` and `deferredVarMetadata` rather than mutating `VarCell` after construction. This repeated `(meta held-var)` slowdown is an accepted exception to "nothing measured gets slower" because avoiding it would require allocating a mutable holder on every `#'f`, taxing the hot path this change speeds up.

| Case | N | Isolated base -> branch `ns/op` (min-max, ratio) | Mixed fwd base -> branch `ns/op` (min-max, ratio) | Mixed rev base -> branch `ns/op` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `meta-vec` | 2000000 | `2.17 (2.05-2.31) -> 2.16 (2.10-2.31)` (0.996x) | `2.15 (2.10-2.20) -> 2.17 (2.10-2.21)` (1.009x) | `13.13 (12.77-14.58) -> 13.14 (12.86-13.54)` (1.001x) |
| `meta-amap` | 2000000 | `1.77 (1.62-1.83) -> 1.76 (1.73-1.88)` (0.994x) | `2.25 (2.20-2.31) -> 2.25 (2.16-2.43)` (0.998x) | `13.18 (12.93-14.50) -> 13.19 (12.77-13.49)` (1.000x) |
| `meta-hmap` | 2000000 | `1.74 (1.70-1.81) -> 1.77 (1.69-1.86)` (1.022x) | `2.91 (2.87-3.01) -> 2.93 (2.80-8.22)` (1.006x) | `13.06 (12.85-14.25) -> 13.33 (12.85-14.03)` (1.021x) |
| `meta-atom` | 2000000 | `1.26 (1.20-1.32) -> 1.25 (1.21-1.30)` (0.989x) | `3.39 (3.31-3.44) -> 2.83 (2.66-2.89)` (**0.837x**) | `9.49 (9.23-9.96) -> 10.01 (9.86-11.61)` (1.054x) |
| `meta-fn` | 2000000 | `1.81 (1.77-2.00) -> 1.80 (1.74-1.90)` (0.996x) | `8.61 (8.46-9.46) -> 8.62 (8.31-10.41)` (1.001x) | `9.05 (8.97-9.41) -> 8.53 (8.30-8.80)` (**0.942x**) |
| `with-meta-vec` | 500000 | `253.3 (245.7-261.0) -> 258.4 (244.9-280.2)` (1.020x) | `259.6 (253.0-265.6) -> 261.7 (256.6-275.7)` (1.008x) | `311.0 (300.4-326.0) -> 305.3 (296.8-321.9)` (0.982x) |
| `with-meta-amap` | 500000 | `227.6 (217.9-232.6) -> 228.4 (218.1-236.6)` (1.004x) | `248.8 (235.4-258.8) -> 246.9 (237.3-258.6)` (0.993x) | `251.7 (245.0-263.6) -> 255.0 (247.8-331.6)` (1.013x) |
| `with-meta-hmap` | 500000 | `225.0 (215.9-238.9) -> 224.3 (213.4-233.7)` (0.997x) | `257.5 (245.7-272.2) -> 258.7 (242.8-276.0)` (1.005x) | `247.9 (240.7-260.0) -> 249.1 (241.5-474.3)` (1.005x) |
| `with-meta-set` | 500000 | `221.9 (210.0-228.3) -> 218.5 (210.6-228.0)` (0.985x) | `247.5 (240.3-261.6) -> 249.3 (242.0-297.3)` (1.007x) | `226.5 (222.0-247.1) -> 233.0 (222.9-274.3)` (1.029x) |
| `meta-var` | 2000000 | `5.46 (5.40-5.56) -> 8.28 (8.04-8.47)` (**1.516x**, no overlap; accepted exception) | `12.70 (12.41-13.58) -> 15.26 (15.10-15.60)` (**1.201x**, no overlap; accepted exception) | `5.49 (5.42-5.61) -> 8.32 (7.99-8.58)` (**1.516x**, no overlap; accepted exception) |
| `with-meta-var` | 300000 | `587.0 (563.6-636.2) -> 145.1 (141.3-147.8)` (**0.247x**) | `630.4 (612.5-653.0) -> 196.6 (190.3-199.4)` (**0.312x**) | `582.5 (569.1-660.2) -> 149.1 (142.5-163.1)` (**0.256x**) |

- **Profile & deoptimization note (`node --trace-deopt` & `--cpu-prof`, `advanced`):**
  - `node --trace-deopt` on `var-lit-1` (`(#'f1 i)` at `N=2,000,000`) reports **0** deoptimizations (and **0** `dependent field type constness changed` deoptimizations on repeated `(meta v)` and `(with-meta v m)` on a `Var`, also closing the Var late-write candidates noted in `light-cljs-1220`/`light-cljs-1227`).
  - Because `benchmarks/var-call-cost.bb` runs `var-lit-*` with `warmup = 1,000` and `N = 10,000` (now only `~0.6-1.4 ms` total, too brief for full TurboFan tier-up), the 10k benchmark shows `60-137 ns/call`; at steady state (`N = 2,000,000`), `var-lit-1` runs at **16.1 ns/call** (a ~70x speedup over `master`), spending its remaining time in allocating the fresh `SymbolCell` and 4-field `VarCell`, the getter closure `() => f`, `varPrototype.call`, and minor GC.
- **Verdict:** Calling a function through a literal Var (`(#'f ...)`) now takes about 16 nanoseconds once warmed up (or about 60-137 nanoseconds in the short 10,000-call benchmark, down from about 842-1,243 nanoseconds on `master` `133bf7e0`), which is still about 13-27 times a direct call once warmed up (or 86-223 times in the short benchmark); dereferencing a literal Var (`(@#'f ...)`) and applying a literal Var (`(apply #'f ...)`) dropped by 5.8x-14.3x at `advanced` as well (`0/138` rows slower outside spread), `with-meta` on a Var is 3.2x-4.0x faster, every non-Var `meta` and `with-meta` path stays at parity, and `0/62` ratchet fixtures grow raw (`-176 B` unoptimized). **Accepted exception to "nothing measured gets slower":** repeated `(meta held-var)` on an already-created `definitionVar` is slower (`5.46 -> 8.28 ns/op`, `1.516x` in our 11-round table; review measured `6.5 -> 10.3 ns` on one Var and `11 -> 17.6 ns` over 1,000 Vars), while evaluating `#'f` and reading its metadata once sped up from `780 -> 500 ns`; this is accepted because avoiding the slower repeated read without mutating `VarCell` would mean allocating a holder on every `#'f`, taxing the path this change speeds up. On reflection, the four symbol-keyed `VarCell` fields are enumerable and writable to symbol reflection (`Object.getOwnPropertySymbols`, `Reflect.ownKeys`, `{...v}`, `Object.assign`, Node's `console.log`/`util.inspect`), `Object.getOwnPropertyNames` now returns `[]` instead of `master`'s three internal string field names (`val`, `sym`, `meta`), and `Object.keys`, `for..in`, `JSON.stringify`, and `pr-str` stay unchanged. Because each `#'f` evaluation must still construct a distinct `Var` object (`(identical? #'f #'f)` stays `false` as on `master`), the remaining per-call gap comes from allocating a fresh `SymbolCell`, `VarCell`, and getter closure and dispatching through `varPrototype.call`; the compiler-side lever (emitting direct live-binding calls for non-escaping `(#'f ...)` / `(@#'f ...)` / `(apply #'f ...)` when `Var` is not extended on `IFn`/`IDeref`, plus pooling literal Var symbols) is tracked in follow-up `light-cljs-1228`.

## Preserve receiver and arity errors for overloaded variadic IFn types (`light-cljs-1229`)

Measured on fresh release `light-cljs` V8 binaries built from the baseline commit `master` `c5558227` (`target/bench/light-cljs-master-c5558227`, SHA-256 `819b308c9744cc26`) and branch commit `4fe3bdbb` (`target/bench/light-cljs-branch-4fe3bdbb`, SHA-256 `45ae921f1670505a`), Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded for every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Runtime, compiler changes, and output sizes

- `installMethods` stores `[variadic, max - 1]` in `ifnVariadics` (reusing `variadic.cljs$lang$maxFixedArity`, removing redundant `Object.keys(calls)` and `ifnVariadics` lookups) and keeps `call = fixed ? function (_s, ...a) { return ifnPrototype.call.call(this, _s, ...a); } : variadic;` so variadic-only `IFn` calls incur zero wrapper overhead and overloaded `IFn` keeps a monomorphic wrapper. (An earlier Phase A revision wrapped variadic-only `.call` in `function (_s, ...a)` to supply the explicit receiver parameter for `specify!`/`extend-type`, which slowed variadic-only `IFn` by `18-37%` at `advanced` and up to `12.7%` non-overlapping at `none`; setting `receiver_from_this = kind != MethodKind::IFn || parsed.rest.is_some()` in `src/analyzer.rs` lets compiled `specify!` and `extend-type` variadic `IFn` methods rebind their receiver directly from `this` with no runtime wrapper.)
- `ifnPrototype.call` checks `ifnVariadics.get(m)` before `Object.keys(m)`, gates variadic dispatch on `n >= v[1]`, passes `this` as both receiver and explicit self argument (`f.call(this, this, ...args)`), and throws `Invalid arity: N` via `invalidArity(n)` on under-arity calls while leaving implementations without a variadic arm unchanged.
- Full runtime `OUT_DIR/js_runtime.js` (`none`/`prepare`): `896,955 -> 896,926` raw (**`-29 B`**), `215,057 -> 215,074` `gzip -9 -n` (`+17 B`).
- Size ratchet (`size_ratchet::emitted_sizes_stay_under_their_ceilings` compared directly against `master` `c5558227`): **`0/62` fixtures grow raw at any level** and zero ceilings were raised (`none`/`prepare`: all `62/62` shrink `-29 B` raw; `advanced`: 18 fixtures shrink `-5 B` to `-47 B` raw — `callbacks` `71,333 -> 71,286`, `cljs-pprint-format` `255,113 -> 255,066`, `cljs-pprint-only` `197,773 -> 197,726`, `clojure-core-protocols` `69,529 -> 69,482`, `disj-with-meta-all-types` `188,957 -> 188,910`, `protocol-params` `80,727 -> 80,680`, `record-dissoc-with-into` `128,811 -> 128,764`, `std-all-five` `155,616 -> 155,569` `-47 B`; `closed-params` `19,194 -> 19,150`, `eight-records` `49,953 -> 49,909`, `pure-defs` `6,940 -> 6,896`, `record-protocol` `7,009 -> 6,965`, `three-records` `7,002 -> 6,958` `-44 B`; `cljs-test-one` `160,405 -> 160,400`, `implements-with-meta-both-branches` `66,096 -> 66,091`, `vary-meta-as-value` `68,508 -> 68,503`, `vary-meta-dead-assoc-fn` `78,817 -> 78,812`, `vary-meta-many-sites` `74,473 -> 74,468` `-5 B`; remaining `44/62` unchanged at `0 B`).

### Shared and changed IFn call paths (18 cases; unreserved, 11 alternated rounds)

Head-to-head comparison of `master` `c5558227` (`819b308c9744cc26`) vs. branch `4fe3bdbb` (`45ae921f1670505a`) across the six shared IFn callers (`deftype`, `reify`, `defrecord`, `MetaFn`, keyword, `Var`), variadic-only `IFn` (`deftype` and `reify`, 1 and 3 args), and both the fixed and variadic arms of overloaded `IFn` (`deftype` and `reify`, 1 and 3 args). 11 alternated rounds, 1-minute load average: compile `16.45`, run `16.25 -> 14.37`, unreserved, `18/18` identical checksums. Summary: **`0/108` rows non-overlapping slower**, **`23/108` rows non-overlapping faster** (23 of 24 overloaded-variadic rows are `1.46x-2.35x` faster outside spread because `ifnPrototype.call` checks `ifnVariadics.get(m)` before `Object.keys(m)`), and every shared, variadic-only, and overloaded-fixed row stays at parity within spread.

#### Level `advanced`

| Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---:|---:|---:|---:|---|---|
| `iso` | `deftype-ifn-1` | 500,000 | 13.36 (12.70-23.26) | 13.32 (12.49-13.77) | 0.997x | faster | overlap |
| `iso` | `reify-ifn-1` | 500,000 | 13.25 (12.12-13.95) | 13.23 (12.66-13.32) | 0.998x | faster | overlap |
| `iso` | `record-ifn-1` | 500,000 | 13.27 (12.62-13.54) | 13.36 (12.85-13.69) | 1.006x | slower | overlap |
| `iso` | `metafn-1` | 500,000 | 4.75 (4.70-5.00) | 4.76 (3.97-5.62) | 1.003x | slower | overlap |
| `iso` | `keyword-1` | 500,000 | 4.18 (3.95-5.56) | 4.27 (4.02-5.66) | 1.021x | slower | overlap |
| `iso` | `var-held-1` | 500,000 | 8.95 (8.75-9.19) | 8.97 (8.77-9.29) | 1.003x | slower | overlap |
| `iso` | `deftype-var-only-1` | 300,000 | 15.99 (15.67-17.16) | 16.45 (15.58-17.87) | 1.029x | slower | overlap |
| `iso` | `deftype-var-only-3` | 200,000 | 39.62 (37.11-47.16) | 38.85 (36.18-40.91) | 0.981x | faster | overlap |
| `iso` | `reify-var-only-1` | 300,000 | 16.72 (15.82-19.67) | 16.41 (15.65-17.97) | 0.982x | faster | overlap |
| `iso` | `reify-var-only-3` | 200,000 | 38.11 (36.05-41.82) | 38.61 (36.94-42.15) | 1.013x | slower | overlap |
| `iso` | `deftype-over-fixed-1` | 300,000 | 13.85 (13.29-14.29) | 13.79 (13.28-14.05) | 0.995x | faster | overlap |
| `iso` | `deftype-over-fixed-3` | 300,000 | 13.88 (13.04-15.38) | 13.78 (13.31-14.40) | 0.993x | faster | overlap |
| `iso` | `deftype-over-var-1` | 200,000 | 90.51 (87.64-94.63) | 38.65 (37.52-41.87) | **0.427x** | faster | faster (no overlap) |
| `iso` | `deftype-over-var-3` | 200,000 | 112.18 (105.54-244.09) | 60.98 (59.81-66.02) | **0.544x** | faster | faster (no overlap) |
| `iso` | `reify-over-fixed-1` | 300,000 | 13.76 (13.50-14.53) | 13.81 (13.54-15.12) | 1.004x | slower | overlap |
| `iso` | `reify-over-fixed-3` | 300,000 | 14.07 (13.43-15.11) | 13.81 (13.14-13.98) | 0.982x | faster | overlap |
| `iso` | `reify-over-var-1` | 200,000 | 91.58 (88.48-93.65) | 39.03 (38.55-43.86) | **0.426x** | faster | faster (no overlap) |
| `iso` | `reify-over-var-3` | 200,000 | 111.73 (106.31-140.50) | 61.81 (57.14-110.10) | **0.553x** | faster | overlap |
| `mix-fwd` | `deftype-ifn-1` | 500,000 | 13.49 (12.98-25.88) | 13.34 (13.01-15.81) | 0.989x | faster | overlap |
| `mix-fwd` | `reify-ifn-1` | 500,000 | 13.89 (13.46-20.79) | 13.83 (13.48-24.82) | 0.995x | faster | overlap |
| `mix-fwd` | `record-ifn-1` | 500,000 | 13.77 (12.85-17.47) | 13.85 (13.10-18.30) | 1.006x | slower | overlap |
| `mix-fwd` | `metafn-1` | 500,000 | 5.54 (5.33-7.33) | 5.64 (5.17-7.13) | 1.018x | slower | overlap |
| `mix-fwd` | `keyword-1` | 500,000 | 6.94 (6.64-14.83) | 7.47 (6.65-9.93) | 1.075x | slower | overlap |
| `mix-fwd` | `var-held-1` | 500,000 | 9.63 (9.15-10.06) | 9.66 (9.40-13.66) | 1.004x | slower | overlap |
| `mix-fwd` | `deftype-var-only-1` | 300,000 | 17.04 (16.20-35.25) | 16.92 (16.06-19.97) | 0.993x | faster | overlap |
| `mix-fwd` | `deftype-var-only-3` | 200,000 | 39.15 (37.00-71.80) | 39.24 (36.74-45.29) | 1.002x | slower | overlap |
| `mix-fwd` | `reify-var-only-1` | 300,000 | 17.87 (16.53-55.65) | 18.66 (16.62-22.14) | 1.044x | slower | overlap |
| `mix-fwd` | `reify-var-only-3` | 200,000 | 39.52 (36.15-61.54) | 38.88 (37.17-40.58) | 0.984x | faster | overlap |
| `mix-fwd` | `deftype-over-fixed-1` | 300,000 | 14.90 (14.02-18.74) | 14.68 (14.34-27.64) | 0.985x | faster | overlap |
| `mix-fwd` | `deftype-over-fixed-3` | 300,000 | 14.93 (14.16-30.52) | 15.47 (14.14-18.70) | 1.036x | slower | overlap |
| `mix-fwd` | `deftype-over-var-1` | 200,000 | 92.13 (87.77-117.65) | 41.79 (39.63-45.69) | **0.454x** | faster | faster (no overlap) |
| `mix-fwd` | `deftype-over-var-3` | 200,000 | 112.92 (108.20-250.20) | 62.48 (58.78-94.38) | **0.553x** | faster | faster (no overlap) |
| `mix-fwd` | `reify-over-fixed-1` | 300,000 | 16.58 (15.04-21.29) | 16.45 (15.26-39.47) | 0.992x | faster | overlap |
| `mix-fwd` | `reify-over-fixed-3` | 300,000 | 16.76 (15.43-21.82) | 16.66 (16.05-20.54) | 0.994x | faster | overlap |
| `mix-fwd` | `reify-over-var-1` | 200,000 | 93.72 (90.04-179.48) | 41.66 (38.32-67.94) | **0.444x** | faster | faster (no overlap) |
| `mix-fwd` | `reify-over-var-3` | 200,000 | 114.98 (110.01-142.01) | 61.57 (58.43-72.58) | **0.535x** | faster | faster (no overlap) |
| `mix-rev` | `deftype-ifn-1` | 500,000 | 15.05 (13.99-16.08) | 14.99 (14.20-17.63) | 0.996x | faster | overlap |
| `mix-rev` | `reify-ifn-1` | 500,000 | 14.71 (14.15-18.77) | 14.71 (14.33-17.18) | 1.000x | faster | overlap |
| `mix-rev` | `record-ifn-1` | 500,000 | 14.59 (13.87-15.97) | 14.85 (14.36-21.38) | 1.018x | slower | overlap |
| `mix-rev` | `metafn-1` | 500,000 | 5.24 (5.02-5.84) | 5.37 (5.01-5.94) | 1.025x | slower | overlap |
| `mix-rev` | `keyword-1` | 500,000 | 6.89 (6.34-10.75) | 6.83 (6.41-7.44) | 0.991x | faster | overlap |
| `mix-rev` | `var-held-1` | 500,000 | 9.56 (9.36-9.98) | 9.50 (9.00-10.01) | 0.994x | faster | overlap |
| `mix-rev` | `deftype-var-only-1` | 300,000 | 18.01 (16.89-40.53) | 17.48 (16.56-20.37) | 0.971x | faster | overlap |
| `mix-rev` | `deftype-var-only-3` | 200,000 | 37.63 (36.82-43.37) | 37.59 (36.07-70.11) | 0.999x | faster | overlap |
| `mix-rev` | `reify-var-only-1` | 300,000 | 18.57 (16.88-20.97) | 17.17 (16.01-19.07) | 0.925x | faster | overlap |
| `mix-rev` | `reify-var-only-3` | 200,000 | 38.23 (35.75-41.44) | 37.72 (36.26-40.93) | 0.987x | faster | overlap |
| `mix-rev` | `deftype-over-fixed-1` | 300,000 | 16.32 (15.64-18.45) | 16.52 (15.31-30.63) | 1.012x | slower | overlap |
| `mix-rev` | `deftype-over-fixed-3` | 300,000 | 16.86 (15.81-20.25) | 16.91 (15.82-18.86) | 1.003x | slower | overlap |
| `mix-rev` | `deftype-over-var-1` | 200,000 | 91.11 (88.77-139.92) | 41.26 (39.14-67.03) | **0.453x** | faster | faster (no overlap) |
| `mix-rev` | `deftype-over-var-3` | 200,000 | 113.15 (110.37-139.70) | 64.32 (59.88-103.22) | **0.568x** | faster | faster (no overlap) |
| `mix-rev` | `reify-over-fixed-1` | 300,000 | 16.16 (15.03-18.98) | 16.52 (15.44-17.94) | 1.022x | slower | overlap |
| `mix-rev` | `reify-over-fixed-3` | 300,000 | 17.16 (15.58-17.89) | 17.78 (16.09-19.78) | 1.036x | slower | overlap |
| `mix-rev` | `reify-over-var-1` | 200,000 | 93.41 (88.18-122.50) | 41.38 (39.30-67.08) | **0.443x** | faster | faster (no overlap) |
| `mix-rev` | `reify-over-var-3` | 200,000 | 113.62 (107.10-128.41) | 64.58 (59.96-68.57) | **0.568x** | faster | faster (no overlap) |

#### Level `none`

| Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---:|---:|---:|---:|---|---|
| `iso` | `deftype-ifn-1` | 500,000 | 51.56 (48.04-54.44) | 49.18 (48.37-55.34) | 0.954x | faster | overlap |
| `iso` | `reify-ifn-1` | 500,000 | 50.22 (47.42-54.43) | 50.12 (48.65-55.76) | 0.998x | faster | overlap |
| `iso` | `record-ifn-1` | 500,000 | 50.20 (47.14-53.78) | 50.67 (48.48-55.12) | 1.009x | slower | overlap |
| `iso` | `metafn-1` | 500,000 | 41.35 (38.54-47.89) | 43.19 (39.40-49.80) | 1.045x | slower | overlap |
| `iso` | `keyword-1` | 500,000 | 39.82 (38.28-65.48) | 40.61 (39.31-43.03) | 1.020x | slower | overlap |
| `iso` | `var-held-1` | 500,000 | 45.09 (43.27-49.48) | 45.31 (41.78-47.29) | 1.005x | slower | overlap |
| `iso` | `deftype-var-only-1` | 300,000 | 51.64 (47.88-53.49) | 51.63 (49.71-55.04) | 1.000x | faster | overlap |
| `iso` | `deftype-var-only-3` | 200,000 | 80.75 (75.93-84.92) | 80.07 (77.04-151.43) | 0.992x | faster | overlap |
| `iso` | `reify-var-only-1` | 300,000 | 51.34 (49.85-52.82) | 51.31 (50.10-55.91) | 0.999x | faster | overlap |
| `iso` | `reify-var-only-3` | 200,000 | 79.33 (77.11-87.73) | 80.42 (76.25-85.67) | 1.014x | slower | overlap |
| `iso` | `deftype-over-fixed-1` | 300,000 | 50.69 (48.47-52.91) | 49.95 (48.67-53.30) | 0.985x | faster | overlap |
| `iso` | `deftype-over-fixed-3` | 300,000 | 52.65 (50.52-70.68) | 52.39 (50.17-54.82) | 0.995x | faster | overlap |
| `iso` | `deftype-over-var-1` | 200,000 | 124.42 (120.31-131.80) | 75.49 (73.11-78.94) | **0.607x** | faster | faster (no overlap) |
| `iso` | `deftype-over-var-3` | 200,000 | 151.58 (149.02-158.60) | 103.91 (97.04-109.18) | **0.686x** | faster | faster (no overlap) |
| `iso` | `reify-over-fixed-1` | 300,000 | 51.10 (49.70-55.69) | 50.06 (49.29-52.13) | 0.980x | faster | overlap |
| `iso` | `reify-over-fixed-3` | 300,000 | 53.66 (49.06-56.32) | 52.68 (49.60-56.38) | 0.982x | faster | overlap |
| `iso` | `reify-over-var-1` | 200,000 | 124.68 (120.36-138.30) | 75.06 (71.87-94.40) | **0.602x** | faster | faster (no overlap) |
| `iso` | `reify-over-var-3` | 200,000 | 153.32 (144.74-188.34) | 104.54 (98.17-108.68) | **0.682x** | faster | faster (no overlap) |
| `mix-fwd` | `deftype-ifn-1` | 500,000 | 50.14 (47.58-52.78) | 51.17 (48.39-62.49) | 1.020x | slower | overlap |
| `mix-fwd` | `reify-ifn-1` | 500,000 | 50.46 (48.96-53.26) | 51.10 (48.61-56.60) | 1.013x | slower | overlap |
| `mix-fwd` | `record-ifn-1` | 500,000 | 50.43 (47.21-54.70) | 50.79 (48.61-53.69) | 1.007x | slower | overlap |
| `mix-fwd` | `metafn-1` | 500,000 | 42.08 (39.86-44.14) | 42.50 (40.87-45.99) | 1.010x | slower | overlap |
| `mix-fwd` | `keyword-1` | 500,000 | 42.34 (39.34-44.48) | 42.42 (41.15-45.22) | 1.002x | slower | overlap |
| `mix-fwd` | `var-held-1` | 500,000 | 44.92 (41.72-46.84) | 45.76 (43.73-50.24) | 1.019x | slower | overlap |
| `mix-fwd` | `deftype-var-only-1` | 300,000 | 50.85 (47.24-53.49) | 51.46 (50.37-56.90) | 1.012x | slower | overlap |
| `mix-fwd` | `deftype-var-only-3` | 200,000 | 80.95 (75.04-82.10) | 80.22 (77.49-117.21) | 0.991x | faster | overlap |
| `mix-fwd` | `reify-var-only-1` | 300,000 | 50.99 (48.61-52.35) | 52.05 (50.07-56.04) | 1.021x | slower | overlap |
| `mix-fwd` | `reify-var-only-3` | 200,000 | 78.80 (76.06-81.75) | 81.00 (78.11-89.63) | 1.028x | slower | overlap |
| `mix-fwd` | `deftype-over-fixed-1` | 300,000 | 50.97 (47.31-53.65) | 52.18 (49.04-57.49) | 1.024x | slower | overlap |
| `mix-fwd` | `deftype-over-fixed-3` | 300,000 | 52.76 (48.34-54.74) | 53.62 (51.03-56.70) | 1.016x | slower | overlap |
| `mix-fwd` | `deftype-over-var-1` | 200,000 | 126.50 (124.46-130.35) | 78.48 (73.12-95.81) | **0.620x** | faster | faster (no overlap) |
| `mix-fwd` | `deftype-over-var-3` | 200,000 | 151.18 (146.81-158.27) | 103.86 (99.73-111.48) | **0.687x** | faster | faster (no overlap) |
| `mix-fwd` | `reify-over-fixed-1` | 300,000 | 52.36 (49.32-55.16) | 53.25 (50.37-57.03) | 1.017x | slower | overlap |
| `mix-fwd` | `reify-over-fixed-3` | 300,000 | 54.17 (52.11-55.53) | 54.40 (52.88-58.59) | 1.004x | slower | overlap |
| `mix-fwd` | `reify-over-var-1` | 200,000 | 126.43 (124.33-133.73) | 76.94 (71.70-88.34) | **0.609x** | faster | faster (no overlap) |
| `mix-fwd` | `reify-over-var-3` | 200,000 | 153.29 (147.50-160.74) | 102.93 (99.32-113.91) | **0.671x** | faster | faster (no overlap) |
| `mix-rev` | `deftype-ifn-1` | 500,000 | 52.14 (48.80-57.79) | 51.35 (49.94-55.10) | 0.985x | faster | overlap |
| `mix-rev` | `reify-ifn-1` | 500,000 | 52.51 (49.00-55.01) | 51.32 (49.95-54.74) | 0.977x | faster | overlap |
| `mix-rev` | `record-ifn-1` | 500,000 | 51.87 (49.08-68.38) | 51.63 (47.67-57.19) | 0.995x | faster | overlap |
| `mix-rev` | `metafn-1` | 500,000 | 42.40 (40.45-55.20) | 42.30 (39.38-45.94) | 0.998x | faster | overlap |
| `mix-rev` | `keyword-1` | 500,000 | 42.66 (39.98-52.04) | 42.39 (40.88-44.93) | 0.994x | faster | overlap |
| `mix-rev` | `var-held-1` | 500,000 | 44.98 (44.28-48.38) | 45.81 (43.77-48.80) | 1.018x | slower | overlap |
| `mix-rev` | `deftype-var-only-1` | 300,000 | 52.28 (49.76-93.73) | 51.52 (48.48-66.37) | 0.985x | faster | overlap |
| `mix-rev` | `deftype-var-only-3` | 200,000 | 79.59 (76.69-88.26) | 78.87 (76.44-85.70) | 0.991x | faster | overlap |
| `mix-rev` | `reify-var-only-1` | 300,000 | 51.32 (49.98-84.19) | 51.95 (49.99-55.52) | 1.012x | slower | overlap |
| `mix-rev` | `reify-var-only-3` | 200,000 | 78.64 (76.20-112.92) | 79.82 (75.78-92.75) | 1.015x | slower | overlap |
| `mix-rev` | `deftype-over-fixed-1` | 300,000 | 53.57 (50.22-83.49) | 51.99 (49.71-55.84) | 0.971x | faster | overlap |
| `mix-rev` | `deftype-over-fixed-3` | 300,000 | 54.39 (51.15-67.31) | 54.24 (51.91-57.45) | 0.997x | faster | overlap |
| `mix-rev` | `deftype-over-var-1` | 200,000 | 125.98 (122.55-146.67) | 76.66 (73.12-80.00) | **0.609x** | faster | faster (no overlap) |
| `mix-rev` | `deftype-over-var-3` | 200,000 | 153.40 (145.78-222.14) | 102.80 (98.46-109.91) | **0.670x** | faster | faster (no overlap) |
| `mix-rev` | `reify-over-fixed-1` | 300,000 | 53.04 (49.51-75.55) | 51.66 (48.80-55.43) | 0.974x | faster | overlap |
| `mix-rev` | `reify-over-fixed-3` | 300,000 | 54.95 (53.30-59.79) | 54.48 (50.75-58.17) | 0.992x | faster | overlap |
| `mix-rev` | `reify-over-var-1` | 200,000 | 125.80 (124.08-163.72) | 76.46 (72.20-79.32) | **0.608x** | faster | faster (no overlap) |
| `mix-rev` | `reify-over-var-3` | 200,000 | 154.60 (146.79-206.07) | 103.17 (97.71-111.10) | **0.667x** | faster | faster (no overlap) |

Every IFn row across all 108 with a point estimate `>= 1.02x` (`14/108` total — **all 14 slower, all 14 overlapping** across their 11-round min-max ranges): `none` `iso` `metafn-1` (`1.045x`, slower), `keyword-1` (`1.020x`, slower); `none` `mix-fwd` `deftype-ifn-1` (`1.020x`, slower), `reify-var-only-1` (`1.021x`, slower), `reify-var-only-3` (`1.028x`, slower), `deftype-over-fixed-1` (`1.024x`, slower); `advanced` `iso` `keyword-1` (`1.021x`, slower), `deftype-var-only-1` (`1.029x`, slower); `advanced` `mix-fwd` `keyword-1` (`1.075x`, slower), `reify-var-only-1` (`1.044x`, slower), `deftype-over-fixed-3` (`1.036x`, slower); `advanced` `mix-rev` `metafn-1` (`1.025x`, slower), `reify-over-fixed-1` (`1.022x`, slower), `reify-over-fixed-3` (`1.036x`, slower).

### `var-call-cost.bb` timings (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/var-call-cost.bb --base target/bench/light-cljs-master-c5558227 --branch target/bench/light-cljs-branch-4fe3bdbb --rounds 11` (1-minute load average: compile `36.08`, run `36.08 -> 16.94`, unreserved, `23/23` identical checksums). Summary: **`0/138` rows non-overlapping slower** across `none` and `advanced`.

All `var-call-cost.bb` rows across `none` and `advanced` with a point estimate of `1.02x` or higher (`33/138` total — **all 33 slower, every row overlapping** across its 11-round min-max ranges):

| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `iso` | `direct-0` | 2,000,000 | 40.30 (39.83-45.28) | 41.74 (39.66-43.04) | 1.036x | slower | overlap |
| `none` | `iso` | `direct-1` | 2,000,000 | 41.08 (39.57-44.95) | 42.07 (40.51-45.95) | 1.024x | slower | overlap |
| `none` | `iso` | `var-held-0` | 200,000 | 47.02 (44.53-51.19) | 48.52 (44.40-53.65) | 1.032x | slower | overlap |
| `none` | `iso` | `var-held-1` | 200,000 | 46.55 (45.19-53.85) | 47.67 (43.79-51.31) | 1.024x | slower | overlap |
| `none` | `iso` | `var-lit-0` | 10,000 | 332.1 (288.5-383.5) | 339.7 (304.9-404.9) | 1.023x | slower | overlap |
| `none` | `iso` | `var-lit-3` | 10,000 | 377.3 (349.0-514.4) | 392.6 (337.9-621.7) | 1.041x | slower | overlap |
| `none` | `mix-fwd` | `var-held-variadic` | 100,000 | 92.86 (84.96-102.8) | 95.14 (88.04-101.8) | 1.025x | slower | overlap |
| `none` | `mix-fwd` | `deref-held-1` | 500,000 | 66.88 (62.72-68.82) | 68.20 (64.82-79.61) | 1.020x | slower | overlap |
| `none` | `mix-fwd` | `deref-lit-1` | 10,000 | 309.5 (284.2-482.6) | 318.8 (294.9-597.9) | 1.030x | slower | overlap |
| `none` | `mix-fwd` | `var-lit-2` | 10,000 | 257.0 (229.5-438.8) | 263.8 (227.4-280.9) | 1.027x | slower | overlap |
| `none` | `mix-fwd` | `apply-var-lit-3` | 10,000 | 431.6 (409.2-536.8) | 443.4 (397.7-530.0) | 1.027x | slower | overlap |
| `none` | `mix-rev` | `var-held-0` | 200,000 | 45.95 (42.41-50.55) | 46.92 (44.67-49.79) | 1.021x | slower | overlap |
| `none` | `mix-rev` | `var-held-1` | 200,000 | 45.91 (43.38-51.65) | 47.01 (44.12-51.23) | 1.024x | slower | overlap |
| `none` | `mix-rev` | `var-lit-1` | 10,000 | 228.1 (207.6-528.4) | 232.7 (214.1-309.2) | 1.020x | slower | overlap |
| `advanced` | `iso` | `direct-variadic` | 500,000 | 5.94 (5.62-6.42) | 6.08 (5.77-7.25) | 1.024x | slower | overlap |
| `advanced` | `iso` | `var-held-1` | 200,000 | 9.15 (8.58-9.63) | 9.48 (8.46-11.40) | 1.035x | slower | overlap |
| `advanced` | `iso` | `var-lit-1` | 10,000 | 122.3 (109.6-525.1) | 131.5 (99.27-225.6) | 1.075x | slower | overlap |
| `advanced` | `iso` | `var-lit-3` | 10,000 | 121.5 (114.0-321.2) | 138.7 (120.3-184.4) | 1.142x | slower | overlap |
| `advanced` | `iso` | `apply-var-held-variadic` | 100,000 | 85.73 (75.55-149.6) | 95.46 (79.29-143.7) | 1.113x | slower | overlap |
| `advanced` | `iso` | `apply-var-lit-variadic` | 10,000 | 211.3 (198.5-784.8) | 218.0 (191.6-409.5) | 1.032x | slower | overlap |
| `advanced` | `mix-fwd` | `var-held-1` | 200,000 | 10.50 (10.13-11.70) | 10.76 (9.92-12.02) | 1.025x | slower | overlap |
| `advanced` | `mix-fwd` | `var-lit-1` | 10,000 | 96.54 (66.61-109.3) | 102.4 (78.21-174.1) | 1.061x | slower | overlap |
| `advanced` | `mix-fwd` | `var-lit-2` | 10,000 | 66.19 (50.91-119.9) | 67.80 (55.92-128.5) | 1.024x | slower | overlap |
| `advanced` | `mix-fwd` | `var-lit-variadic` | 10,000 | 142.9 (132.1-249.0) | 154.6 (131.7-396.3) | 1.082x | slower | overlap |
| `advanced` | `mix-fwd` | `apply-direct-variadic` | 300,000 | 34.29 (33.22-43.66) | 37.00 (32.17-81.94) | 1.079x | slower | overlap |
| `advanced` | `mix-fwd` | `apply-var-lit-variadic` | 10,000 | 126.4 (109.5-186.6) | 142.7 (107.7-180.3) | 1.129x | slower | overlap |
| `advanced` | `mix-rev` | `direct-2` | 2,000,000 | 0.64 (0.63-0.81) | 0.68 (0.62-0.71) | 1.053x | slower | overlap |
| `advanced` | `mix-rev` | `var-held-0` | 200,000 | 9.66 (9.38-11.41) | 9.94 (9.47-10.36) | 1.029x | slower | overlap |
| `advanced` | `mix-rev` | `var-held-1` | 200,000 | 10.11 (9.81-10.68) | 10.32 (9.84-12.76) | 1.020x | slower | overlap |
| `advanced` | `mix-rev` | `var-held-variadic` | 100,000 | 46.89 (44.33-53.80) | 48.34 (45.91-51.39) | 1.031x | slower | overlap |
| `advanced` | `mix-rev` | `deref-lit-1` | 10,000 | 71.61 (61.07-131.8) | 73.43 (61.07-146.0) | 1.025x | slower | overlap |
| `advanced` | `mix-rev` | `var-lit-2` | 10,000 | 69.57 (53.93-125.4) | 71.54 (56.45-118.5) | 1.028x | slower | overlap |
| `advanced` | `mix-rev` | `apply-direct-variadic` | 300,000 | 33.36 (30.80-44.20) | 35.17 (31.78-39.76) | 1.054x | slower | overlap |

## Calling protocol `-invoke` directly passes each argument once (`light-cljs-1233`)

Measured on fresh release `light-cljs` V8 binaries built from the baseline commit `master` `9ae7a7d6` (`target/bench/light-cljs-master-9ae7a7d6`, SHA-256 `f943158476c26299`) and branch commit `b3f723db` (`target/bench/light-cljs-branch-b3f723db`, SHA-256 `4cd3aa8cc7b79bca`), Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded for every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Root cause, runtime changes, and output sizes

- **Root cause:** `cljs$core$IFn$_invoke$arity$N` slots carry the callable ABI (keyed by user-argument count, implicit JS `this`) rather than the protocol slot ABI (receiver-inclusive arity and explicit `self`). On `master`, `invokeProtocol` used `coreMethod("IFn/-invoke", [1..22], ...)`, so `builtin` looked up `value["cljs$core$IFn$_invoke$arity$" + arguments.length]` (shifted by one from user-argument count) and `coreMethod` called `method.call(value, value, ...args)` — passing `value` as the first user argument to fixed/variadic `IFn` slots, keywords, `Var`s, `MetaFn`s, and multi-arity plain functions — and rejected 22+ user arguments with `Invalid arity: N`. In addition, `extendUserHost` ignored the variadic rest entry (`entry[4]`) on host-type `extend-type` `IFn` definitions and reported receiver-inclusive `n` on arity errors.
- **Changes (`src/js_runtime.js` only; no post-construction field writes):**
  - `invokeProtocol` passes `arities = null` to `coreMethod("IFn/-invoke", null, (value, ...args) => value.call(null, ...args), ifnValue)`.
  - `coreMethod` passes `-arguments.length` to `protocolHooks.builtin` when `arities == null` (throwing `Invalid arity: 0` when called with zero total arguments), and `builtin` demands the protocol while skipping the callable-ABI slot read for negative arity and delegating directly to `protocolHooks.externalMethod(value, key, -arity)` for host-type `extend-type` dispatchers; callable values (`ifnValue`) then run `value.call(null, ...args)` across arbitrary argument counts (0..25+), preserving `light-cljs-1225`'s literal 21-argument `-invoke` rule for `Var` and `MetaFn`, while non-callable values and plain functions without `IFn` keep `master`'s `"No protocol method IFn/-invoke defined for this value"` error.
  - `extendUserHost` records variadic `entry[4]` entries under key `-1`, dispatches overloaded host-type `IFn` variadic calls once `arguments.length >= restArity`, and reports user-argument counts (`n - 1`) on `IFn/-invoke` host arity mismatches without altering non-IFn protocol arity errors or single-arity host dispatch.
  - Fixed-site zero-deopt check (`bb benchmarks/post-construction-writes.bb --check-deopts`): `PASS: 0 field-constness deoptimizations across 6 fixed-site probes`.
- Full runtime `OUT_DIR/js_runtime.js` (`none`/`prepare`): `896,926 -> 896,455` raw (**`-471 B`**), `215,074 -> 215,048` `gzip -9 -n` (**`-26 B`**).
- Size ratchet (`size_ratchet::emitted_sizes_stay_under_their_ceilings` compared directly against `master` `9ae7a7d6`): **`0/62` fixtures grow raw at any level** and zero ceilings were raised (`none`/`prepare`: all `62/62` shrink `-471 B` raw; `advanced`: `35/62` fixtures shrink `-4 B` to `-43 B` raw — `clojure-core-protocols` `69,482 -> 69,439`, `disj-with-meta-all-types` `188,910 -> 188,867`, `std-all-five` `155,569 -> 155,526` `-43 B`; `clojure-data` `132,686 -> 132,657`, `clojure-datafy` `84,596 -> 84,567`, `extended-classes` `69,936 -> 69,907` `-29 B`; `var-extend-only` `5,305 -> 5,280` `-25 B`; `callbacks`, `cljs-pprint-format`, `cljs-pprint-only`, `eight-records`, `protocol-params`, `record-dissoc-with-into` `-18 B`; `closed-params` `-14 B`; 21 fixtures `-4 B`; remaining `27/62` unchanged at `0 B`).

### Ordinary IFn and shared non-IFn protocol dispatch (9 cases; unreserved, 11 alternated rounds)

Head-to-head comparison of `master` `9ae7a7d6` (`f943158476c26299`) vs. branch `b3f723db` (`4cd3aa8cc7b79bca`) across ordinary IFn calls (`deftype-ifn-2`, `reify-ifn-2`, `record-ifn-2`, `keyword-1`, `keyword-2`, `metafn-2`) and shared non-IFn protocol dispatch (`proto-record-2` polymorphic `defprotocol` on records, `proto-host-2` host `extend-type number` via `extendUserHost`, and `proto-core-lookup` core `-lookup` via `coreMethod`/`builtin`). 11 alternated rounds, 1-minute load average: compile `5.10`, run `5.01 -> 4.17`, unreserved, `9/9` identical checksums. Summary: **`0/54` rows non-overlapping slower**, all `54/54` rows overlapping at parity.

#### Level `advanced`

| Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---:|---:|---:|---:|---|---|
| `iso` | `deftype-ifn-2` | 500,000 | 13.09 (12.74-13.40) | 13.15 (12.78-13.79) | 1.005x | slower | overlap |
| `iso` | `reify-ifn-2` | 500,000 | 13.21 (12.75-15.38) | 12.97 (12.55-13.39) | 0.982x | faster | overlap |
| `iso` | `record-ifn-2` | 500,000 | 13.04 (12.67-13.38) | 13.11 (12.75-14.15) | 1.005x | slower | overlap |
| `iso` | `keyword-1` | 500,000 | 4.22 (3.96-4.38) | 4.18 (4.07-4.29) | 0.990x | faster | overlap |
| `iso` | `keyword-2` | 500,000 | 5.40 (5.31-5.47) | 5.39 (5.27-5.51) | 0.997x | faster | overlap |
| `iso` | `metafn-2` | 500,000 | 5.03 (4.81-5.23) | 5.06 (4.95-5.23) | 1.007x | slower | overlap |
| `iso` | `proto-record-2` | 500,000 | 2.37 (2.22-2.41) | 2.35 (2.25-2.52) | 0.992x | faster | overlap |
| `iso` | `proto-host-2` | 300,000 | 10.42 (9.70-11.21) | 10.30 (9.85-11.10) | 0.988x | faster | overlap |
| `iso` | `proto-core-lookup` | 300,000 | 18.82 (18.38-19.04) | 18.88 (17.95-19.65) | 1.003x | slower | overlap |
| `mix-fwd` | `deftype-ifn-2` | 500,000 | 12.99 (12.66-13.23) | 12.96 (12.55-13.29) | 0.998x | faster | overlap |
| `mix-fwd` | `reify-ifn-2` | 500,000 | 13.21 (13.00-13.49) | 13.50 (12.96-16.07) | 1.022x | slower | overlap |
| `mix-fwd` | `record-ifn-2` | 500,000 | 13.11 (12.84-13.49) | 13.22 (12.75-15.64) | 1.008x | slower | overlap |
| `mix-fwd` | `keyword-1` | 500,000 | 4.48 (4.25-4.72) | 4.58 (4.44-5.41) | 1.023x | slower | overlap |
| `mix-fwd` | `keyword-2` | 500,000 | 5.79 (5.67-6.15) | 5.85 (5.81-6.04) | 1.009x | slower | overlap |
| `mix-fwd` | `metafn-2` | 500,000 | 5.62 (5.38-5.75) | 5.67 (5.44-5.86) | 1.008x | slower | overlap |
| `mix-fwd` | `proto-record-2` | 500,000 | 2.69 (2.51-2.79) | 2.65 (2.49-2.84) | 0.984x | faster | overlap |
| `mix-fwd` | `proto-host-2` | 300,000 | 10.44 (9.95-11.04) | 10.37 (9.77-10.83) | 0.993x | faster | overlap |
| `mix-fwd` | `proto-core-lookup` | 300,000 | 18.83 (18.31-19.24) | 18.91 (18.07-20.89) | 1.005x | slower | overlap |
| `mix-rev` | `deftype-ifn-2` | 500,000 | 13.13 (12.61-13.85) | 13.13 (12.93-13.68) | 1.000x | slower | overlap |
| `mix-rev` | `reify-ifn-2` | 500,000 | 13.17 (12.71-15.25) | 13.29 (12.92-15.41) | 1.009x | slower | overlap |
| `mix-rev` | `record-ifn-2` | 500,000 | 13.00 (12.55-13.48) | 13.08 (12.65-14.34) | 1.006x | slower | overlap |
| `mix-rev` | `keyword-1` | 500,000 | 4.75 (4.68-4.89) | 4.77 (4.71-4.86) | 1.003x | slower | overlap |
| `mix-rev` | `keyword-2` | 500,000 | 5.84 (5.69-6.39) | 5.83 (5.76-6.28) | 0.998x | faster | overlap |
| `mix-rev` | `metafn-2` | 500,000 | 5.41 (5.25-5.71) | 5.37 (5.21-5.56) | 0.994x | faster | overlap |
| `mix-rev` | `proto-record-2` | 500,000 | 2.63 (2.53-2.80) | 2.64 (2.49-2.73) | 1.002x | slower | overlap |
| `mix-rev` | `proto-host-2` | 300,000 | 10.64 (10.43-11.24) | 10.42 (9.96-10.93) | 0.979x | faster | overlap |
| `mix-rev` | `proto-core-lookup` | 300,000 | 18.35 (17.58-20.22) | 18.22 (17.64-19.60) | 0.993x | faster | overlap |

#### Level `none`

| Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---:|---:|---:|---:|---|---|
| `iso` | `deftype-ifn-2` | 500,000 | 50.22 (48.95-52.54) | 50.54 (48.33-52.12) | 1.006x | slower | overlap |
| `iso` | `reify-ifn-2` | 500,000 | 50.97 (48.19-55.61) | 50.12 (47.97-54.18) | 0.983x | faster | overlap |
| `iso` | `record-ifn-2` | 500,000 | 50.04 (48.88-54.88) | 50.61 (48.23-56.69) | 1.011x | slower | overlap |
| `iso` | `keyword-1` | 500,000 | 35.51 (33.77-37.35) | 35.10 (33.94-36.80) | 0.989x | faster | overlap |
| `iso` | `keyword-2` | 500,000 | 36.64 (35.44-38.07) | 36.42 (35.56-38.97) | 0.994x | faster | overlap |
| `iso` | `metafn-2` | 500,000 | 40.78 (39.60-43.67) | 40.61 (39.65-41.68) | 0.996x | faster | overlap |
| `iso` | `proto-record-2` | 500,000 | 85.66 (82.84-88.11) | 83.92 (82.12-88.90) | 0.980x | faster | overlap |
| `iso` | `proto-host-2` | 300,000 | 59.69 (58.80-64.17) | 61.17 (58.83-68.51) | 1.025x | slower | overlap |
| `iso` | `proto-core-lookup` | 300,000 | 58.61 (57.64-63.09) | 59.63 (58.39-61.98) | 1.017x | slower | overlap |
| `mix-fwd` | `deftype-ifn-2` | 500,000 | 50.24 (48.19-53.11) | 49.71 (48.09-51.56) | 0.990x | faster | overlap |
| `mix-fwd` | `reify-ifn-2` | 500,000 | 50.08 (48.07-52.70) | 50.98 (48.94-54.50) | 1.018x | slower | overlap |
| `mix-fwd` | `record-ifn-2` | 500,000 | 50.11 (49.21-53.08) | 50.84 (49.06-51.95) | 1.015x | slower | overlap |
| `mix-fwd` | `keyword-1` | 500,000 | 35.56 (34.40-36.82) | 35.84 (34.36-38.01) | 1.008x | slower | overlap |
| `mix-fwd` | `keyword-2` | 500,000 | 38.90 (37.62-40.96) | 39.08 (38.04-41.30) | 1.005x | slower | overlap |
| `mix-fwd` | `metafn-2` | 500,000 | 40.73 (40.17-43.91) | 41.47 (39.60-42.38) | 1.018x | slower | overlap |
| `mix-fwd` | `proto-record-2` | 500,000 | 85.21 (80.85-89.43) | 85.19 (82.46-90.06) | 1.000x | faster | overlap |
| `mix-fwd` | `proto-host-2` | 300,000 | 90.05 (88.54-94.11) | 90.74 (89.04-121.09) | 1.008x | slower | overlap |
| `mix-fwd` | `proto-core-lookup` | 300,000 | 65.94 (64.47-68.20) | 67.68 (66.05-69.99) | 1.026x | slower | overlap |
| `mix-rev` | `deftype-ifn-2` | 500,000 | 49.32 (48.36-55.24) | 49.76 (48.14-53.55) | 1.009x | slower | overlap |
| `mix-rev` | `reify-ifn-2` | 500,000 | 49.92 (48.19-54.65) | 49.98 (49.25-54.01) | 1.001x | slower | overlap |
| `mix-rev` | `record-ifn-2` | 500,000 | 49.36 (48.23-55.52) | 50.10 (48.11-53.84) | 1.015x | slower | overlap |
| `mix-rev` | `keyword-1` | 500,000 | 35.99 (34.70-40.58) | 35.77 (33.84-37.46) | 0.994x | faster | overlap |
| `mix-rev` | `keyword-2` | 500,000 | 38.53 (37.27-42.83) | 39.24 (37.55-40.87) | 1.018x | slower | overlap |
| `mix-rev` | `metafn-2` | 500,000 | 40.85 (39.52-45.32) | 40.51 (39.93-44.15) | 0.992x | faster | overlap |
| `mix-rev` | `proto-record-2` | 500,000 | 103.87 (101.75-108.75) | 105.37 (102.62-108.71) | 1.014x | slower | overlap |
| `mix-rev` | `proto-host-2` | 300,000 | 60.43 (59.77-66.48) | 61.29 (59.61-65.11) | 1.014x | slower | overlap |
| `mix-rev` | `proto-core-lookup` | 300,000 | 59.06 (55.18-64.05) | 60.05 (58.15-62.93) | 1.017x | slower | overlap |

Every row across all 54 with a point estimate `>= 1.02x` (`4/54` total — **all 4 slower, all 4 overlapping** across their 11-round min-max ranges): `none` `iso` `proto-host-2` (`1.025x`, slower), `none` `mix-fwd` `proto-core-lookup` (`1.026x`, slower), `advanced` `mix-fwd` `reify-ifn-2` (`1.022x`, slower), `advanced` `mix-fwd` `keyword-1` (`1.023x`, slower).

### `var-call-cost.bb` timings (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/var-call-cost.bb --base target/bench/light-cljs-master-9ae7a7d6 --branch target/bench/light-cljs-branch-b3f723db --rounds 11` (1-minute load average: compile `4.32`, run `4.32 -> 4.20`, unreserved, `23/23` identical checksums). Summary: **`0/138` rows non-overlapping slower** across `none` and `advanced`.

All `var-call-cost.bb` rows across `none` and `advanced` with a point estimate of `1.02x` or higher (`13/138` total — **all 13 slower, every row overlapping** across its 11-round min-max ranges):

| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `iso` | `direct-variadic` | 500,000 | 80.66 (78.90-88.97) | 82.58 (78.80-87.74) | 1.024x | slower | overlap |
| `none` | `iso` | `var-held-0` | 200,000 | 44.38 (43.22-46.76) | 45.40 (43.75-47.75) | 1.023x | slower | overlap |
| `none` | `iso` | `var-lit-2` | 10,000 | 316.2 (308.9-336.0) | 329.5 (314.6-349.5) | 1.042x | slower | overlap |
| `none` | `mix-fwd` | `var-held-3` | 200,000 | 45.54 (44.39-47.54) | 46.90 (44.98-48.94) | 1.030x | slower | overlap |
| `advanced` | `iso` | `apply-var-held-3` | 200,000 | 29.47 (28.94-31.49) | 30.11 (29.40-30.83) | 1.022x | slower | overlap |
| `advanced` | `iso` | `apply-var-lit-3` | 10,000 | 134.0 (128.2-160.6) | 137.4 (132.1-162.3) | 1.025x | slower | overlap |
| `advanced` | `mix-fwd` | `direct-2` | 2,000,000 | 0.64 (0.61-0.68) | 0.66 (0.61-0.69) | 1.025x | slower | overlap |
| `advanced` | `mix-fwd` | `deref-lit-1` | 10,000 | 69.02 (63.69-78.86) | 73.67 (64.83-88.30) | 1.067x | slower | overlap |
| `advanced` | `mix-fwd` | `var-lit-2` | 10,000 | 59.88 (51.47-70.70) | 61.31 (50.46-65.30) | 1.024x | slower | overlap |
| `advanced` | `mix-fwd` | `var-lit-3` | 10,000 | 57.12 (51.53-61.26) | 62.07 (52.39-68.76) | 1.087x | slower | overlap |
| `advanced` | `mix-rev` | `deref-lit-1` | 10,000 | 65.75 (54.94-72.52) | 68.00 (56.37-83.92) | 1.034x | slower | overlap |
| `advanced` | `mix-rev` | `var-lit-0` | 10,000 | 54.89 (48.19-68.33) | 56.22 (48.35-62.07) | 1.024x | slower | overlap |
| `advanced` | `mix-rev` | `var-lit-1` | 10,000 | 56.75 (52.18-65.80) | 58.88 (52.04-68.34) | 1.038x | slower | overlap |

## Direct live-binding calls for non-escaping literal Var invocations (`light-cljs-1228`)

At `advanced` only (never dev builds, watch, REPL, `none`, or `prepare`), `ProgramFacts` scans the whole emitted program (including every code-split and `light.lazy` chunk) and turns the lowering off if anything extends `Var`, `Object`, `object`, or `default` on `IFn` (`IDeref` for `deref`), writes IFn/IDeref/call/apply slots, uses spelled `Object`/`Reflect` prototype or property-definition methods (`Object.prototype`, `Object.getPrototypeOf`, `Object.defineProperty`, `Object.defineProperties`, `Object.setPrototypeOf`, `Reflect.getPrototypeOf`, `Reflect.defineProperty`, `Reflect.setPrototypeOf`, `Reflect.set`, `Reflect.deleteProperty`), reads `.__proto__` or `.prototype` from `(type x)` / `(.-constructor x)` where `x` may be a `Var`, or loads dynamic code (`eval`, `load-file`, `js/eval`, `.eval`, `js/Function`, or `js*` with those names). When no emitted form is a `Var`, the pass is skipped at zero cost. Otherwise, before inference, rapid type analysis, and call shapes, `lower_literal_var_invocations` rewrites non-escaping `(deref #'f)` / `@#'f`, `(#'f args...)`, and `(apply #'f a0 ... tail)` into direct live-binding reads and calls while preserving `set!`, `with-redefs`, `binding`, argument evaluation order, 0..25+ argument counts, callable non-function roots (keywords, maps, sets, `reify`, `deftype`, `defmulti`), and unbound/nullish error text (`Cannot read properties of undefined/null (reading 'call')`). `src/js_runtime.js` is untouched. Pooling the constant symbol for escaping `#'f` sites is tracked separately in `light-cljs-1232`.

Measured on fresh release V8 binaries built from baseline `master` `9ae7a7d6` (SHA-256 `6965113ab5e067bf`) and branch `4ecd8abd` (SHA-256 `b18106371684b8d3`), Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded for every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Output sizes (`4ecd8abd` vs. `master` `9ae7a7d6`)

- **`none` and `prepare` output:** byte-identical to `master` `9ae7a7d6` even on programs with `(#'f 41)`, `(@#'f 41)`, and `(apply #'f [41])` (`909,659 B`, `+0 B` with fixed `--runtime-key`).
- **Standard-namespaces `advanced` bundles (`std-bench.*`):** all `9/9` bundles (`prn` `28,713 B`, `math` `28,440 B`, `core-protocols` `69,517 B`, `datafy` `84,618 B`, `zip` `104,010 B`, `data` `132,710 B`, `all-five` `155,598 B`, `baseline-log` `181 B`, `unused-datafy` `181 B`) are byte-identical to `master` `9ae7a7d6` (`+0 B`).
- **Size ratchet (`tests/support/ratchet_fixtures.rs`):** **`0/62` existing fixtures grow raw at any level** (`62/62` byte-identical to `master` `9ae7a7d6`) and `0` ceilings are raised. Added new fixture `literal-var-direct` (`(defn f [x] (+ x 1)) (js/console.log (#'f 41) (@#'f 41))`): `909,122 B` at `none`/`prepare`, **`196 B`** at `advanced` (ceiling `200 B`, dropping all `Var` runtime units).
- **Standalone Var-only probe (`(defn f [x] (+ x 1)) (js/console.log (#'f 41))`, `advanced`):** `100,589 -> 185 B` raw (**`-100,404 B`**, **544x smaller**), `26,433 -> 162 B` `gzip -9 -n` (**`-26,271 B`**, **163x smaller**).

### `var-call-cost.bb` timings (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/var-call-cost.bb --base /tmp/light-cljs-base-1228/target/release/light-cljs --branch target/release/light-cljs --rounds 11 --levels none,advanced` (1-minute load average: compile `4.26`, run `4.24 -> 3.90`, unreserved; `23/23` identical checksums).

- **All `24/24` `advanced` literal Var rows (`deref-lit-1`, `var-lit-0..3`, `var-lit-variadic`, `apply-var-lit-3`, `apply-var-lit-variadic` across `iso`, `mix-fwd`, and `mix-rev`) are non-overlapping faster**: **12.1x-14.1x** faster on isolated `var-lit-0..3` / `deref-lit-1` (`96.31-107.8 -> 7.61-7.98 ns/call` in the 10,000-call benchmark), **3.4x-8.7x** faster in mixed modes (`53.57-85.59 -> 9.48-16.89 ns/call`), **3.4x-3.8x** faster on `var-lit-variadic` (`131.8-146.4 -> 35.49-43.57 ns/call`), and **1.9x-3.4x** faster on `apply-var-lit-3` / `apply-var-lit-variadic` (`97.48-189.9 -> 28.48-96.11 ns/call`).
- **Steady state (`N = 2,000,000`, `warmup = 50,000`, 11 alternated rounds, `advanced`):** Because `var-call-cost.bb` runs `var-lit-*` for only `10,000` calls (`~0.08 ms` total on the branch, too short for full V8 TurboFan tier-up), the 10k benchmark reports `7.6-16.9 ns/call`. At steady state (`N = 2,000,000`), `var-lit-0..3` and `deref-lit-1` match direct calls (**23.6x-26.0x** faster than `master` `9ae7a7d6`):
  - `var-lit-0`: `16.25 (15.74-16.43) -> 0.69 (0.63-0.72) ns/call` (**`0.042x`**, vs. `direct-0` `0.62 ns/call`)
  - `var-lit-1`: `16.59 (16.11-17.00) -> 0.66 (0.60-0.73) ns/call` (**`0.040x`**, vs. `direct-1` `0.68 ns/call`)
  - `deref-lit-1`: `16.29 (16.02-16.75) -> 0.65 (0.59-0.70) ns/call` (**`0.040x`**, vs. `direct-1` `0.68 ns/call`)
  - `var-lit-2`: `16.66 (16.19-16.91) -> 0.64 (0.60-0.77) ns/call` (**`0.038x`**, vs. `direct-2` `0.61 ns/call`)
  - `var-lit-3`: `16.44 (16.10-16.91) -> 0.64 (0.59-0.68) ns/call` (**`0.039x`**, vs. `direct-3` `0.60 ns/call`)
- **All rows across all `138` with a point estimate of `1.02x` or higher (`12` rows total — all `12` slower; `10` overlapping and `2` non-overlapping in `advanced mix-rev`):**

| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `iso` | `direct-2` | 2,000,000 | 40.40 (39.18-43.47) | 41.26 (39.80-42.23) | 1.021x | slower | overlap |
| `none` | `iso` | `var-lit-3` | 10,000 | 334.9 (318.9-364.5) | 342.9 (330.7-369.4) | 1.024x | slower | overlap |
| `none` | `mix-fwd` | `direct-1` | 2,000,000 | 39.95 (39.29-44.49) | 41.01 (39.62-43.08) | 1.026x | slower | overlap |
| `none` | `mix-fwd` | `var-held-3` | 200,000 | 45.97 (44.23-50.15) | 46.94 (44.60-50.34) | 1.021x | slower | overlap |
| `none` | `mix-rev` | `var-lit-1` | 10,000 | 206.6 (200.0-220.4) | 213.1 (198.9-222.1) | 1.032x | slower | overlap |
| `none` | `mix-rev` | `var-lit-3` | 10,000 | 225.8 (215.6-284.1) | 231.8 (220.3-312.5) | 1.027x | slower | overlap |
| `none` | `mix-rev` | `apply-var-lit-3` | 10,000 | 407.5 (396.0-428.8) | 416.9 (406.7-535.7) | 1.023x | slower | overlap |
| `advanced` | `iso` | `var-held-2` | 200,000 | 9.55 (8.86-10.12) | 9.84 (9.11-10.22) | 1.030x | slower | overlap |
| `advanced` | `iso` | `apply-direct-variadic` | 300,000 | 30.09 (28.31-31.48) | 31.03 (28.87-31.98) | 1.031x | slower | overlap |
| `advanced` | `mix-fwd` | `direct-2` | 2,000,000 | 0.63 (0.59-0.70) | 0.65 (0.59-0.71) | 1.022x | slower | overlap |
| `advanced` | `mix-rev` | `apply-var-held-3` | 200,000 | 28.33 (27.87-29.89) | 41.77 (41.23-44.93) | **1.474x** | slower | SLOWER (no overlap; see V8 inline-cache order note) |
| `advanced` | `mix-rev` | `apply-var-held-variadic` | 100,000 | 75.23 (70.53-78.26) | 79.35 (78.29-98.13) | **1.055x** | slower | SLOWER (no overlap; see V8 inline-cache order note) |

- **V8 inline-cache order note for `advanced mix-rev` `apply-var-held-3` (`1.474x`) and `apply-var-held-variadic` (`1.055x`):** Diffing the emitted `mixed.js` confirms that `apply`, `applyFixed`, `run-apply-var-held-3`, and `run-apply-var-held-variadic` are byte-identical between `master` `9ae7a7d6` and branch `4ecd8abd`; only the 8 literal Var call lines change. Both `apply-var-held-3` and `apply-var-held-variadic` stay at exact parity in `iso` (`0.999x` and `0.996x`, overlapping) and in `mix-fwd` (`0.995x` and `0.997x`, overlapping; `0.993x` and `0.982x` under `--min-semi-space-size=8`). In `mix-rev`, `apply-var-lit-variadic` runs directly before `apply-var-held-variadic` and `apply-var-lit-3` runs directly before `apply-var-held-3`, followed by `apply-direct-3`. On `master`, `apply-var-lit-*` passed `VarCell` to `apply` and `applyFixed` first, so V8 kept both helpers monomorphic on `VarCell` through `apply-var-held-*` (`28.33` and `75.23 ns/call`) and only deoptimized (`wrong map` in `applyFixed` at bytecode offset 294 under `node --trace-deopt`) when `apply-direct-3` passed plain function `f3` (`20.31 ns/call`). On this branch, lowering `(apply #'f3 i t2)` -> `(apply f3 i t2)` (`151.7 -> 64.15 ns/call`) and `(apply #'fv i t3)` -> `(apply fv i t3)` (`189.4 -> 96.11 ns/call`) means `apply` and `applyFixed` see plain functions first in `mix-rev` just as they already do in `mix-fwd`, moving the `wrong map` transition from `apply-direct-3` to `apply-var-held-*`. As a result, `apply-var-held-3` moves from the monomorphic time (`28.33 ns/call`) to the same polymorphic time as `mix-fwd` (`41.77` vs. `40.03`/`39.84 ns/call`), `apply-var-held-variadic` moves from `75.23` to `79.35 ns/call` (`0.03 ns` past base's max), and `apply-direct-3` speeds up (`20.31 -> 18.17 ns/call`, **`0.895x`**, non-overlapping faster).

### Level `none` (unreserved, 11 alternated rounds vs. `9ae7a7d6`, load `4.24 -> 3.90`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) | Iso branch vs ref |
|---|---:|---:|---:|---:|---:|
| `direct-0` | 2000000 | `40.08 (39.05-42.82) -> 39.81 (38.82-42.39)` (0.993x) | `40.03 (38.94-43.90) -> 40.67 (39.12-42.87)` (1.016x) | `41.52 (39.61-43.92) -> 41.25 (39.72-45.65)` (0.994x) | 1.00x |
| `direct-1` | 2000000 | `40.40 (39.08-44.25) -> 40.12 (39.35-43.27)` (0.993x) | `39.95 (39.29-44.49) -> 41.01 (39.62-43.08)` (1.026x) | `41.90 (39.96-44.11) -> 40.97 (39.98-45.51)` (0.978x) | 1.00x |
| `direct-2` | 2000000 | `40.40 (39.18-43.47) -> 41.26 (39.80-42.23)` (1.021x) | `40.14 (39.41-44.03) -> 40.52 (39.21-43.21)` (1.010x) | `41.51 (40.00-43.98) -> 40.92 (40.13-44.43)` (0.986x) | 1.00x |
| `direct-3` | 2000000 | `42.21 (40.59-45.26) -> 41.99 (40.44-43.29)` (0.995x) | `41.68 (40.73-45.20) -> 42.19 (40.19-43.90)` (1.012x) | `43.09 (40.73-45.53) -> 42.18 (41.30-46.35)` (0.979x) | 1.00x |
| `direct-variadic` | 500000 | `82.32 (79.76-85.99) -> 82.16 (78.81-87.08)` (0.998x) | `84.13 (80.64-89.41) -> 81.29 (78.91-85.20)` (0.966x) | `83.83 (81.81-94.04) -> 83.31 (81.40-87.34)` (0.994x) | 1.00x |
| `var-held-0` | 200000 | `45.14 (43.18-54.65) -> 45.25 (43.53-48.43)` (1.002x) | `45.46 (41.56-47.63) -> 44.19 (43.49-50.70)` (0.972x) | `45.47 (43.54-48.73) -> 45.89 (43.74-49.14)` (1.009x) | 1.14x |
| `var-held-1` | 200000 | `45.74 (43.48-49.77) -> 45.64 (43.39-47.14)` (0.998x) | `44.54 (43.12-48.08) -> 44.47 (43.95-47.49)` (0.998x) | `47.05 (43.44-55.63) -> 45.77 (43.82-49.26)` (0.973x) | 1.14x |
| `var-held-2` | 200000 | `45.15 (42.04-51.58) -> 45.32 (42.75-46.43)` (1.004x) | `45.18 (43.97-47.36) -> 45.10 (43.80-51.32)` (0.998x) | `46.65 (44.30-55.28) -> 46.58 (44.10-48.36)` (0.998x) | 1.10x |
| `var-held-3` | 200000 | `45.71 (43.72-47.10) -> 46.42 (44.50-49.65)` (1.015x) | `45.97 (44.23-50.15) -> 46.94 (44.60-50.34)` (1.021x) | `47.54 (45.43-50.48) -> 47.14 (45.92-50.27)` (0.992x) | 1.11x |
| `var-held-variadic` | 100000 | `92.32 (89.69-95.42) -> 91.24 (88.77-95.34)` (0.988x) | `89.31 (85.45-94.29) -> 88.23 (86.21-94.89)` (0.988x) | `88.43 (87.11-96.69) -> 89.82 (88.12-92.91)` (1.016x) | 1.11x |
| `deref-held-1` | 500000 | `53.94 (52.48-57.45) -> 54.40 (53.11-56.35)` (1.009x) | `65.18 (63.35-68.35) -> 65.33 (64.03-70.92)` (1.002x) | `66.68 (64.18-68.93) -> 65.93 (65.04-68.65)` (0.989x) | 1.36x |
| `deref-lit-1` | 10000 | `323.1 (310.1-414.4) -> 322.5 (305.0-331.4)` (0.998x) | `283.8 (269.2-354.1) -> 278.9 (273.2-295.9)` (0.983x) | `228.3 (223.2-239.7) -> 231.0 (218.2-250.9)` (1.012x) | 8.04x |
| `var-lit-0` | 10000 | `300.0 (288.7-315.5) -> 298.2 (289.8-327.9)` (0.994x) | `194.6 (188.0-218.3) -> 194.8 (190.2-208.5)` (1.001x) | `178.9 (168.8-193.7) -> 173.3 (168.9-194.3)` (0.969x) | 7.49x |
| `var-lit-1` | 10000 | `314.0 (306.0-355.4) -> 313.1 (304.4-374.2)` (0.997x) | `214.3 (206.3-232.8) -> 211.2 (204.2-221.2)` (0.985x) | `206.6 (200.0-220.4) -> 213.1 (198.9-222.1)` (1.032x) | 7.81x |
| `var-lit-2` | 10000 | `319.0 (309.7-427.9) -> 320.4 (311.2-342.8)` (1.004x) | `224.1 (217.9-250.0) -> 223.6 (220.1-248.9)` (0.998x) | `214.9 (210.8-259.7) -> 214.4 (196.4-231.3)` (0.998x) | 7.77x |
| `var-lit-3` | 10000 | `334.9 (318.9-364.5) -> 342.9 (330.7-369.4)` (1.024x) | `222.7 (214.5-369.3) -> 224.6 (210.5-248.3)` (1.008x) | `225.8 (215.6-284.1) -> 231.8 (220.3-312.5)` (1.027x) | 8.16x |
| `var-lit-variadic` | 10000 | `394.5 (388.2-405.9) -> 393.3 (382.6-429.5)` (0.997x) | `291.0 (283.0-488.4) -> 290.1 (281.5-318.0)` (0.997x) | `299.4 (290.9-321.8) -> 303.6 (289.3-324.4)` (1.014x) | 4.79x |
| `apply-direct-3` | 500000 | `164.9 (161.6-167.7) -> 164.6 (162.7-172.0)` (0.998x) | `166.9 (162.4-177.2) -> 168.8 (166.1-175.8)` (1.012x) | `175.2 (168.4-182.8) -> 174.8 (167.8-182.4)` (0.998x) | 3.92x |
| `apply-var-held-3` | 200000 | `189.0 (183.7-199.7) -> 191.2 (183.9-192.4)` (1.012x) | `192.4 (185.2-200.3) -> 191.1 (184.5-229.8)` (0.994x) | `197.4 (192.5-201.6) -> 198.2 (192.7-223.4)` (1.004x) | 1.16x |
| `apply-var-lit-3` | 10000 | `526.2 (518.5-591.2) -> 535.2 (517.8-565.6)` (1.017x) | `392.2 (383.6-427.5) -> 392.7 (387.3-415.4)` (1.001x) | `407.5 (396.0-428.8) -> 416.9 (406.7-535.7)` (1.023x) | 3.25x |
| `apply-direct-variadic` | 300000 | `134.7 (130.8-138.6) -> 133.5 (131.2-142.0)` (0.991x) | `146.1 (141.8-152.7) -> 145.0 (142.2-149.8)` (0.992x) | `146.0 (141.9-153.5) -> 146.5 (143.7-158.6)` (1.003x) | 1.62x |
| `apply-var-held-variadic` | 100000 | `259.8 (255.4-266.2) -> 259.0 (253.7-276.5)` (0.997x) | `257.8 (252.5-264.8) -> 254.4 (252.0-264.1)` (0.987x) | `250.3 (240.9-256.5) -> 251.0 (244.9-261.3)` (1.003x) | 1.94x |
| `apply-var-lit-variadic` | 10000 | `617.9 (598.8-630.5) -> 610.8 (594.3-663.5)` (0.988x) | `460.7 (441.2-486.9) -> 447.9 (442.1-460.7)` (0.972x) | `616.4 (604.7-643.1) -> 625.2 (607.2-690.7)` (1.014x) | 4.58x |

### Level `advanced` (unreserved, 11 alternated rounds vs. `9ae7a7d6`, load `4.24 -> 3.90`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) | Iso branch vs ref |
|---|---:|---:|---:|---:|---:|
| `direct-0` | 2000000 | `1.22 (1.18-1.29) -> 1.21 (1.15-1.25)` (0.989x) | `0.59 (0.51-0.62) -> 0.59 (0.55-0.61)` (0.997x) | `0.62 (0.58-0.71) -> 0.62 (0.60-0.68)` (0.994x) | 1.00x |
| `direct-1` | 2000000 | `1.23 (1.16-1.27) -> 1.23 (1.18-1.35)` (1.007x) | `0.69 (0.64-0.74) -> 0.69 (0.64-0.75)` (1.007x) | `0.64 (0.60-0.74) -> 0.64 (0.62-0.68)` (1.003x) | 1.00x |
| `direct-2` | 2000000 | `0.60 (0.54-0.63) -> 0.60 (0.56-0.62)` (1.005x) | `0.63 (0.59-0.70) -> 0.65 (0.59-0.71)` (1.022x) | `0.62 (0.59-0.69) -> 0.62 (0.59-0.69)` (0.998x) | 1.00x |
| `direct-3` | 2000000 | `0.59 (0.57-0.72) -> 0.60 (0.55-0.65)` (1.004x) | `0.64 (0.58-0.69) -> 0.62 (0.56-0.71)` (0.970x) | `0.64 (0.60-0.67) -> 0.63 (0.61-0.68)` (0.990x) | 1.00x |
| `direct-variadic` | 500000 | `5.49 (5.20-5.81) -> 5.40 (5.22-6.15)` (0.983x) | `6.10 (5.83-6.79) -> 6.13 (5.69-6.38)` (1.005x) | `6.13 (5.94-6.38) -> 6.07 (5.85-6.87)` (0.990x) | 1.00x |
| `var-held-0` | 200000 | `10.20 (9.57-10.65) -> 10.19 (9.79-10.65)` (0.999x) | `10.08 (9.76-10.78) -> 10.24 (9.82-10.85)` (1.015x) | `9.33 (8.90-9.85) -> 9.41 (9.32-10.12)` (1.009x) | 8.41x |
| `var-held-1` | 200000 | `9.34 (8.28-9.58) -> 9.42 (8.54-9.83)` (1.009x) | `9.97 (9.47-11.63) -> 9.77 (9.42-10.07)` (0.980x) | `9.78 (9.59-10.18) -> 9.89 (9.56-10.35)` (1.012x) | 7.63x |
| `var-held-2` | 200000 | `9.55 (8.86-10.12) -> 9.84 (9.11-10.22)` (1.030x) | `10.36 (10.00-11.68) -> 10.39 (9.87-10.98)` (1.003x) | `10.14 (9.87-10.58) -> 10.18 (9.95-11.27)` (1.004x) | 16.42x |
| `var-held-3` | 200000 | `9.46 (8.57-9.68) -> 9.33 (8.84-10.90)` (0.987x) | `10.05 (9.65-10.71) -> 10.09 (9.79-10.75)` (1.004x) | `10.27 (9.55-10.62) -> 10.27 (9.98-10.72)` (1.000x) | 15.62x |
| `var-held-variadic` | 100000 | `49.06 (47.53-59.52) -> 49.30 (48.59-52.54)` (1.005x) | `48.26 (46.86-51.65) -> 48.72 (47.15-61.83)` (1.010x) | `46.21 (44.23-64.25) -> 45.43 (44.40-47.65)` (0.983x) | 9.13x |
| `deref-held-1` | 500000 | `8.95 (8.52-9.61) -> 8.99 (8.89-9.15)` (1.005x) | `9.26 (9.08-9.74) -> 9.23 (9.09-9.73)` (0.996x) | `9.19 (8.81-9.69) -> 9.14 (8.87-10.13)` (0.995x) | 7.28x |
| `deref-lit-1` | 10000 | `98.67 (93.77-127.9) -> 7.72 (7.25-9.14)` (**0.078x**) | `71.30 (67.29-79.82) -> 11.77 (10.41-19.00)` (**0.165x**) | `65.93 (53.54-83.83) -> 10.66 (8.77-12.72)` (**0.162x**) | 6.25x |
| `var-lit-0` | 10000 | `96.31 (91.05-114.3) -> 7.98 (7.53-11.62)` (**0.083x**) | `72.82 (65.74-97.84) -> 9.48 (7.38-11.85)` (**0.130x**) | `56.62 (50.98-63.35) -> 9.70 (8.90-15.95)` (**0.171x**) | 6.59x |
| `var-lit-1` | 10000 | `106.0 (100.5-141.4) -> 7.77 (7.38-8.53)` (**0.073x**) | `85.59 (72.28-98.05) -> 9.80 (6.66-13.40)` (**0.115x**) | `56.91 (52.13-63.73) -> 16.89 (9.00-21.85)` (**0.297x**) | 6.29x |
| `var-lit-2` | 10000 | `104.0 (98.90-110.3) -> 7.61 (7.32-8.80)` (**0.073x**) | `53.57 (50.00-64.94) -> 10.51 (6.44-11.56)` (**0.196x**) | `57.72 (52.13-66.49) -> 10.07 (4.88-13.84)` (**0.174x**) | 12.70x |
| `var-lit-3` | 10000 | `107.8 (103.1-120.1) -> 7.65 (7.01-7.91)` (**0.071x**) | `60.77 (53.60-65.84) -> 10.36 (7.54-12.90)` (**0.171x**) | `60.90 (53.50-67.70) -> 10.07 (9.27-11.80)` (**0.165x**) | 12.82x |
| `var-lit-variadic` | 10000 | `146.4 (139.8-176.5) -> 43.57 (41.43-51.70)` (**0.298x**) | `131.8 (128.4-151.0) -> 35.49 (31.73-42.53)` (**0.269x**) | `140.3 (130.0-152.5) -> 36.98 (33.98-60.38)` (**0.263x**) | 8.07x |
| `apply-direct-3` | 500000 | `18.69 (18.48-19.51) -> 18.72 (18.27-19.32)` (1.002x) | `18.44 (18.26-19.20) -> 18.45 (17.85-18.67)` (1.000x) | `20.31 (20.09-20.95) -> 18.17 (17.83-19.15)` (**0.895x**) | 31.36x |
| `apply-var-held-3` | 200000 | `29.52 (28.78-31.81) -> 29.49 (29.18-30.43)` (0.999x) | `40.03 (39.04-41.32) -> 39.84 (39.10-40.59)` (0.995x) | `28.33 (27.87-29.89) -> 41.77 (41.23-44.93)` (**1.474x**) | 1.57x |
| `apply-var-lit-3` | 10000 | `133.9 (129.5-165.2) -> 71.04 (67.37-91.20)` (**0.531x**) | `97.48 (89.52-121.4) -> 28.48 (26.63-53.22)` (**0.292x**) | `151.7 (140.1-202.8) -> 64.15 (60.25-77.69)` (**0.423x**) | 3.79x |
| `apply-direct-variadic` | 300000 | `30.09 (28.31-31.48) -> 31.03 (28.87-31.98)` (1.031x) | `32.57 (31.95-33.61) -> 31.90 (31.03-32.53)` (0.979x) | `32.03 (30.25-32.90) -> 31.97 (29.90-39.35)` (0.998x) | 5.75x |
| `apply-var-held-variadic` | 100000 | `79.63 (78.81-81.58) -> 79.30 (76.84-86.72)` (0.996x) | `74.61 (73.64-77.87) -> 74.35 (73.66-77.10)` (0.997x) | `75.23 (70.53-78.26) -> 79.35 (78.29-98.13)` (**1.055x**) | 2.56x |
| `apply-var-lit-variadic` | 10000 | `189.9 (181.4-197.6) -> 92.80 (86.41-121.7)` (**0.489x**) | `113.5 (102.3-128.4) -> 42.78 (36.78-48.53)` (**0.377x**) | `189.4 (174.7-213.3) -> 96.11 (90.37-143.9)` (**0.508x**) | 2.99x |

- **Verdict:** At `advanced`, non-escaping literal Var calls (`(#'f ...)` and `(@#'f ...)`) reach direct-call speed once warmed up (`0.64-0.69 ns/call` vs. `0.60-0.68 ns/call` for direct calls, **23.6x-26.0x faster** than `master` `9ae7a7d6`), and all `24/24` literal Var rows in the 10,000-call benchmark are faster outside spread (`1.9x-14.1x`), while a standalone `(#'f 41)` program drops from `100,589` to `185 B` raw (`-100,404 B`, `544x` smaller). Output at `none` and `prepare`, all 9 standard-namespaces `advanced` bundles, and all 62 existing size-ratchet fixtures are byte-identical to `master` `9ae7a7d6`. **Accepted row-order effect on `advanced mix-rev` `apply-var-held-3` (`1.474x`) and `apply-var-held-variadic` (`1.055x`):** both rows emit the exact same code on `master` and this branch, stay at parity in isolated (`0.999x` and `0.996x`) and forward-mixed (`0.995x` and `0.997x`) runs, and the slower reverse-mixed time on the branch (`41.77 ns/call` on `apply-var-held-3`) equals `master`'s own forward-mixed time (`40.03 ns/call`) because lowering the preceding `apply-var-lit-*` rows changes which value shape V8 sees first in `applyFixed` and `apply`. A program that applies only held Vars has no literal `apply #'f` preceding it and behaves like the isolated run (`29.52 -> 29.49 ns/call` and `79.63 -> 79.30 ns/call`).



## Multi-arity variadic under-prefix arity check (`light-cljs-1231`)

In `src/emitter.rs` (`named_dispatcher`), a multi-arity variadic function whose fixed arities leave at least one argument count uncovered below the variadic arm's fixed prefix now throws `Error("Invalid arity: " + arguments.length)` (or `arguments.length - 2` for macro functions) instead of entering the variadic arm with `undefined` for the missing fixed parameters. In particular, `(fn ([a] ...) ([a & xs] ...))` has a gap at 0, so calling `(f)` with no arguments now throws `Invalid arity: 0` where it previously bound `undefined` for `a` and `nil` (`null`) for `xs`. When every count below the variadic prefix is already covered by a fixed `case`, or when the function is single-arity variadic, no check is emitted and the output is byte-identical. For every uncovered count below the prefix, the dispatcher emits switch `case` labels (`case 0: case 1: throw ...`) in `switch (arguments.length)` so V8 keeps a single Smi dispatch with no extra bytecode in `default:`. `src/call_shapes.rs` (`dispatched_method`) returns `None` for multi-arity variadic calls below the variadic prefix. `src/js_runtime.js` is untouched.

Measured on fresh release V8 binaries built from baseline `master` `4551ceed` (SHA-256 `98405c108efa5941`) and branch `3def9b20` (SHA-256 `3fed8a78afd012b2`), Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded for every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Output sizes (`3def9b20` vs. `master` `4551ceed`)

- **Standard-namespaces `advanced` bundles (`std-bench.*`):** all `9/9` bundles (`prn` `28,694 B` raw / `8,614 B` `gzip -9`, `math` `28,427 B` / `8,687 B`, `core-protocols` `69,512 B` / `20,322 B`, `datafy` `84,634 B` / `24,112 B`, `zip` `104,198 B` / `27,903 B`, `data` `133,055 B` / `36,288 B`, `all-five` `155,875 B` / `43,556 B`, `baseline-log` `197 B` / `192 B`, `unused-datafy` `197 B` / `193 B`) are byte-identical to `master` `4551ceed` (`+0 B` raw, `+0 B` `gzip -9`).
- **Size ratchet (`tests/support/ratchet_fixtures.rs`):** **`0/63` fixtures grow raw at any level** (`63/63` byte-identical to `master` `4551ceed` at `none`, `prepare`, and `advanced`) and `0` ceilings are raised.

### Guard variant vs. switch `case` labels (unreserved, 11 alternated rounds)

An earlier prototype (`dc818b8a`, SHA-256 `7c80ba4cd28a2e5d`, load `4.17 -> 3.73` unreserved) emitted `default: if (arguments.length < prefix) throw new Error("Invalid arity: " + arguments.length);` instead of switch `case` labels. Although every row still overlapped within spread, V8 fixed-arity dispatch through the modified dispatcher slowed down on the guard variant compared to emitting switch `case` labels (`3def9b20`):

| Level | Mode | Case | `default:` guard (`dc818b8a` vs. `4551ceed`) | Switch `case` labels (`3def9b20` vs. `4551ceed`) |
|---|---|---|---|---|
| `advanced` | `iso` | `gap-disp-fixed-2` | `9.27 (9.07-12.05) -> 10.05 (9.93-10.65)` (`1.084x`) | `9.32 (9.12-9.62) -> 9.36 (9.09-9.89)` (`1.004x`) |
| `advanced` | `mix-fwd` | `gap-disp-fixed-2` | `9.39 (9.02-10.47) -> 10.31 (9.97-11.07)` (`1.098x`) | `9.28 (9.04-9.63) -> 9.55 (9.02-10.15)` (`1.029x`) |
| `advanced` | `iso` | `apply-gap-fixed-2` | `31.61 (31.25-36.16) -> 33.93 (33.34-34.85)` (`1.073x`) | `31.50 (30.68-32.68) -> 31.82 (31.48-39.67)` (`1.010x`) |
| `none` | `iso` | `apply-gap-fixed-2` | `120.9 (115.7-125.0) -> 126.4 (118.6-132.7)` (`1.046x`) | `122.9 (118.7-125.5) -> 123.3 (117.6-132.9)` (`1.004x`) |

### `multi-arity-variadic-cost.bb` timings (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/multi-arity-variadic-cost.bb --base target/light-cljs-base-4551ceed --branch target/light-cljs-branch-3def9b20 --rounds 11 --levels none,advanced` (1-minute load average: compile `3.00`, run `3.08 -> 3.82`, unreserved; `22/22` identical checksums, including the 6-uncovered-count large-gap function `f-wide` `([a] ...)` / `([a b c d e f g & xs] ...)`).

- **All `132/132` rows overlap or are faster (`0/132` non-overlapping slower).**
- **All rows across all `132` with a point estimate of `1.02x` or higher (`13` rows total — all `13` slower, all `13` overlapping within spread):**

| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `iso` | `wide-disp-fixed-1` | 1,000,000 | 48.79 (47.88-55.11) | 50.25 (48.28-51.08) | 1.030x | slower | overlap |
| `advanced` | `iso` | `wide-disp-fixed-1` | 1,000,000 | 11.18 (11.03-11.78) | 11.66 (11.23-11.95) | 1.043x | slower | overlap |
| `advanced` | `mix-fwd` | `gap-disp-fixed-2` | 1,000,000 | 9.28 (9.04-9.63) | 9.55 (9.02-10.15) | 1.029x | slower | overlap |
| `advanced` | `mix-fwd` | `gap-direct-fixed-2` | 1,500,000 | 0.77 (0.74-0.84) | 0.79 (0.75-0.89) | 1.029x | slower | overlap |
| `advanced` | `mix-fwd` | `gap-direct-var-3` | 500,000 | 1.36 (1.24-1.52) | 1.39 (1.22-1.65) | 1.026x | slower | overlap |
| `advanced` | `mix-fwd` | `wide-disp-fixed-1` | 1,000,000 | 11.40 (11.16-11.53) | 11.64 (11.14-12.23) | 1.022x | slower | overlap |
| `advanced` | `mix-rev` | `gap-disp-fixed-2` | 1,000,000 | 66.07 (64.32-71.49) | 68.24 (63.61-71.77) | 1.033x | slower | overlap |
| `advanced` | `mix-rev` | `gap-direct-fixed-2` | 1,500,000 | 0.71 (0.68-0.76) | 0.74 (0.71-0.77) | 1.038x | slower | overlap |
| `advanced` | `mix-rev` | `gap-direct-var-5` | 300,000 | 9.00 (8.40-9.24) | 9.22 (8.53-9.81) | 1.024x | slower | overlap |
| `advanced` | `mix-rev` | `nogap-disp-fixed-1` | 1,000,000 | 51.43 (49.94-58.74) | 53.12 (50.48-60.25) | 1.033x | slower | overlap |
| `advanced` | `mix-rev` | `apply-gap-fixed-2` | 400,000 | 81.55 (78.84-87.75) | 84.69 (80.77-90.52) | 1.038x | slower | overlap |
| `advanced` | `mix-rev` | `str-1` | 400,000 | 10.19 (9.49-11.39) | 10.45 (9.95-10.85) | 1.025x | slower | overlap |
| `advanced` | `mix-rev` | `conj-2` | 400,000 | 13.03 (12.62-13.54) | 13.30 (12.51-13.89) | 1.021x | slower | overlap |

(Five rows were `<= 0.980x` faster, all overlapping: `none mix-fwd gap-disp-fixed-2` `0.978x`, `none mix-rev gap-disp-fixed-2` `0.974x`, `none mix-fwd gap-disp-var-5` `0.970x`, `none mix-fwd gap-direct-var-5` `0.980x`, `none mix-fwd nogap-disp-fixed-1` `0.971x`.)

### Level `none` (unreserved, 11 alternated rounds vs. `4551ceed`, load `3.08 -> 3.82`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `gap-disp-fixed-2` | 1000000 | `48.53 (46.81-51.51) -> 48.15 (47.26-51.97)` (0.992x) | `49.73 (46.99-51.49) -> 48.66 (47.18-50.45)` (0.978x) | `107.5 (103.5-111.6) -> 104.7 (103.2-110.5)` (0.974x) |
| `gap-disp-var-3` | 500000 | `64.07 (60.93-67.08) -> 64.00 (61.46-66.52)` (0.999x) | `63.66 (61.57-70.48) -> 63.74 (60.53-65.72)` (1.001x) | `62.76 (60.23-65.93) -> 62.08 (58.72-63.86)` (0.989x) |
| `gap-disp-var-5` | 300000 | `86.46 (85.01-96.83) -> 87.01 (84.59-93.26)` (1.006x) | `89.27 (85.37-91.75) -> 86.61 (85.41-97.88)` (0.970x) | `84.43 (82.75-92.16) -> 84.43 (82.14-89.41)` (1.000x) |
| `gap-direct-fixed-2` | 1500000 | `48.27 (47.11-50.88) -> 48.46 (47.47-50.62)` (1.004x) | `107.9 (104.2-115.0) -> 107.1 (105.8-112.2)` (0.993x) | `106.2 (102.7-112.4) -> 105.3 (103.9-107.7)` (0.991x) |
| `gap-direct-var-3` | 500000 | `63.06 (62.05-66.85) -> 62.85 (61.91-68.29)` (0.997x) | `63.24 (61.69-66.93) -> 64.17 (61.72-66.46)` (1.015x) | `62.41 (61.69-64.17) -> 62.42 (60.47-75.51)` (1.000x) |
| `gap-direct-var-5` | 300000 | `86.92 (84.65-98.25) -> 88.05 (84.62-89.23)` (1.013x) | `87.20 (85.30-92.13) -> 85.46 (84.39-90.32)` (0.980x) | `84.75 (83.37-94.39) -> 84.76 (83.36-92.42)` (1.000x) |
| `nogap-disp-fixed-1` | 1000000 | `46.32 (45.26-49.32) -> 46.95 (45.28-48.02)` (1.014x) | `47.75 (45.64-50.52) -> 46.37 (45.32-48.90)` (0.971x) | `91.55 (87.27-95.19) -> 89.93 (88.51-95.65)` (0.982x) |
| `nogap-disp-var-5` | 300000 | `85.85 (83.18-90.12) -> 85.51 (85.01-89.17)` (0.996x) | `87.19 (83.55-99.22) -> 85.88 (83.62-95.15)` (0.985x) | `83.22 (81.12-88.40) -> 83.14 (80.67-86.80)` (0.999x) |
| `wide-disp-fixed-1` | 1000000 | `48.79 (47.88-55.11) -> 50.25 (48.28-51.08)` (1.030x) | `49.85 (48.63-53.67) -> 49.08 (47.89-50.99)` (0.984x) | `95.36 (93.87-105.6) -> 94.13 (93.29-115.9)` (0.987x) |
| `wide-disp-var-7` | 500000 | `82.50 (80.82-86.59) -> 82.63 (80.08-86.07)` (1.002x) | `82.06 (80.97-85.93) -> 83.43 (81.98-85.71)` (1.017x) | `80.52 (78.19-86.71) -> 80.55 (77.81-81.38)` (1.000x) |
| `wide-disp-var-9` | 300000 | `107.5 (104.7-110.9) -> 107.7 (105.5-110.7)` (1.002x) | `106.8 (104.3-111.4) -> 106.9 (104.6-114.5)` (1.001x) | `103.2 (101.1-111.1) -> 102.4 (101.0-103.7)` (0.992x) |
| `apply-gap-fixed-2` | 400000 | `122.9 (118.7-125.5) -> 123.3 (117.6-132.9)` (1.004x) | `184.6 (183.0-193.2) -> 186.6 (179.8-204.6)` (1.011x) | `174.1 (170.6-178.2) -> 173.3 (169.5-179.2)` (0.996x) |
| `apply-gap-var-3` | 300000 | `142.7 (140.0-144.9) -> 142.5 (138.9-146.7)` (0.999x) | `142.1 (136.6-151.2) -> 139.6 (137.5-192.5)` (0.982x) | `136.3 (134.9-141.4) -> 135.7 (131.5-137.6)` (0.996x) |
| `apply-gap-var-5` | 200000 | `151.5 (146.8-167.6) -> 149.7 (144.4-154.8)` (0.988x) | `152.6 (148.0-158.0) -> 150.0 (148.0-169.0)` (0.983x) | `144.0 (140.3-147.7) -> 141.7 (140.0-152.3)` (0.984x) |
| `str-1` | 400000 | `50.14 (47.98-52.73) -> 50.29 (48.78-54.01)` (1.003x) | `50.75 (48.32-54.96) -> 50.58 (49.21-53.78)` (0.997x) | `49.23 (47.86-51.47) -> 49.09 (47.75-49.99)` (0.997x) |
| `str-2` | 300000 | `59.90 (58.19-62.98) -> 59.48 (58.58-61.25)` (0.993x) | `58.05 (55.93-64.23) -> 58.40 (55.27-65.57)` (1.006x) | `57.20 (54.98-62.58) -> 56.34 (54.65-57.45)` (0.985x) |
| `str-5` | 200000 | `82.27 (76.81-85.46) -> 81.27 (77.56-86.65)` (0.988x) | `77.55 (74.99-81.07) -> 76.97 (74.77-79.53)` (0.993x) | `81.20 (77.03-90.38) -> 80.14 (75.56-84.77)` (0.987x) |
| `conj-1` | 1000000 | `70.82 (68.96-72.30) -> 70.18 (68.56-73.15)` (0.991x) | `69.87 (68.46-71.82) -> 70.70 (68.45-72.36)` (1.012x) | `69.63 (68.83-72.06) -> 69.40 (66.77-71.51)` (0.997x) |
| `conj-2` | 400000 | `53.28 (51.50-56.16) -> 52.50 (51.68-54.79)` (0.985x) | `52.61 (50.89-56.09) -> 52.96 (51.91-55.42)` (1.007x) | `53.09 (51.88-54.86) -> 52.83 (51.51-56.00)` (0.995x) |
| `conj-5` | 200000 | `122.4 (121.0-133.7) -> 123.2 (120.1-124.5)` (1.006x) | `113.8 (109.0-117.0) -> 113.3 (110.1-120.9)` (0.995x) | `120.9 (120.0-124.1) -> 122.6 (119.5-124.7)` (1.014x) |
| `assoc-3` | 300000 | `79.57 (77.43-83.74) -> 79.20 (77.39-81.05)` (0.995x) | `75.73 (73.78-82.54) -> 76.72 (74.58-80.96)` (1.013x) | `74.89 (73.24-77.51) -> 74.46 (72.83-77.60)` (0.994x) |
| `assoc-5` | 200000 | `141.6 (136.8-148.5) -> 142.5 (139.8-143.3)` (1.006x) | `130.8 (129.2-134.2) -> 131.6 (129.0-133.3)` (1.006x) | `142.5 (135.0-146.0) -> 143.5 (134.1-146.2)` (1.007x) |

### Level `advanced` (unreserved, 11 alternated rounds vs. `4551ceed`, load `3.08 -> 3.82`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `gap-disp-fixed-2` | 1000000 | `9.32 (9.12-9.62) -> 9.36 (9.09-9.89)` (1.004x) | `9.28 (9.04-9.63) -> 9.55 (9.02-10.15)` (1.029x) | `66.07 (64.32-71.49) -> 68.24 (63.61-71.77)` (1.033x) |
| `gap-disp-var-3` | 500000 | `26.46 (25.33-28.39) -> 26.02 (25.58-27.58)` (0.983x) | `26.71 (26.12-28.59) -> 27.18 (26.25-28.71)` (1.018x) | `24.31 (23.26-28.31) -> 23.92 (23.05-28.18)` (0.984x) |
| `gap-disp-var-5` | 300000 | `46.77 (45.99-48.33) -> 46.66 (45.17-49.03)` (0.998x) | `46.69 (46.17-47.85) -> 47.46 (46.47-48.94)` (1.017x) | `39.67 (39.12-41.10) -> 39.90 (39.30-40.71)` (1.006x) |
| `gap-direct-fixed-2` | 1500000 | `1.43 (1.33-1.50) -> 1.43 (1.35-1.48)` (1.000x) | `0.77 (0.74-0.84) -> 0.79 (0.75-0.89)` (1.029x) | `0.71 (0.68-0.76) -> 0.74 (0.71-0.77)` (1.038x) |
| `gap-direct-var-3` | 500000 | `1.05 (0.89-1.15) -> 1.05 (0.98-1.20)` (1.003x) | `1.36 (1.24-1.52) -> 1.39 (1.22-1.65)` (1.026x) | `1.34 (1.23-1.41) -> 1.33 (1.27-1.49)` (0.994x) |
| `gap-direct-var-5` | 300000 | `6.99 (6.58-7.86) -> 7.00 (6.74-7.72)` (1.002x) | `7.50 (7.03-8.62) -> 7.53 (7.37-8.23)` (1.004x) | `9.00 (8.40-9.24) -> 9.22 (8.53-9.81)` (1.024x) |
| `nogap-disp-fixed-1` | 1000000 | `8.76 (8.66-8.99) -> 8.77 (8.67-9.34)` (1.001x) | `8.76 (8.57-9.16) -> 8.84 (8.69-9.37)` (1.009x) | `51.43 (49.94-58.74) -> 53.12 (50.48-60.25)` (1.033x) |
| `nogap-disp-var-5` | 300000 | `44.20 (43.44-45.99) -> 43.75 (42.79-44.68)` (0.990x) | `44.62 (42.71-46.69) -> 44.73 (43.20-47.99)` (1.002x) | `37.69 (36.68-39.02) -> 37.81 (37.21-38.81)` (1.003x) |
| `wide-disp-fixed-1` | 1000000 | `11.18 (11.03-11.78) -> 11.66 (11.23-11.95)` (1.043x) | `11.40 (11.16-11.53) -> 11.64 (11.14-12.23)` (1.022x) | `57.95 (55.42-62.16) -> 57.61 (56.75-73.22)` (0.994x) |
| `wide-disp-var-7` | 500000 | `46.15 (45.89-48.66) -> 45.76 (44.63-46.31)` (0.992x) | `46.41 (45.79-48.16) -> 46.67 (45.51-47.52)` (1.006x) | `40.86 (39.77-41.36) -> 40.74 (40.34-42.58)` (0.997x) |
| `wide-disp-var-9` | 300000 | `69.42 (68.61-70.26) -> 69.91 (68.44-70.95)` (1.007x) | `69.46 (68.06-71.07) -> 69.51 (68.71-70.96)` (1.001x) | `58.66 (58.11-59.06) -> 58.07 (56.92-58.54)` (0.990x) |
| `apply-gap-fixed-2` | 400000 | `31.50 (30.68-32.68) -> 31.82 (31.48-39.67)` (1.010x) | `93.40 (88.74-97.85) -> 92.57 (88.73-95.41)` (0.991x) | `81.55 (78.84-87.75) -> 84.69 (80.77-90.52)` (1.038x) |
| `apply-gap-var-3` | 300000 | `48.24 (47.47-51.47) -> 48.78 (48.23-50.55)` (1.011x) | `47.09 (46.45-49.06) -> 47.02 (46.48-49.01)` (0.998x) | `40.79 (38.48-44.95) -> 40.82 (40.02-42.78)` (1.001x) |
| `apply-gap-var-5` | 200000 | `33.61 (31.68-34.06) -> 33.88 (32.05-36.15)` (1.008x) | `33.15 (31.70-34.23) -> 33.35 (32.46-38.00)` (1.006x) | `27.39 (26.31-31.44) -> 27.06 (26.66-27.77)` (0.988x) |
| `str-1` | 400000 | `12.21 (11.99-12.86) -> 12.38 (11.87-14.75)` (1.014x) | `10.77 (10.60-11.09) -> 10.88 (10.33-11.28)` (1.010x) | `10.19 (9.49-11.39) -> 10.45 (9.95-10.85)` (1.025x) |
| `str-2` | 300000 | `12.97 (12.39-15.07) -> 12.99 (12.41-13.65)` (1.002x) | `10.78 (10.38-11.05) -> 10.71 (10.27-11.33)` (0.993x) | `10.51 (9.91-10.99) -> 10.70 (10.23-11.05)` (1.019x) |
| `str-5` | 200000 | `13.42 (12.87-14.02) -> 13.23 (12.75-13.90)` (0.986x) | `10.69 (9.99-11.44) -> 10.60 (9.96-11.53)` (0.992x) | `11.95 (11.20-12.95) -> 11.81 (11.31-12.97)` (0.988x) |
| `conj-1` | 1000000 | `1.93 (1.75-1.95) -> 1.90 (1.73-1.97)` (0.984x) | `1.94 (1.86-2.01) -> 1.92 (1.80-1.99)` (0.989x) | `4.18 (4.01-4.36) -> 4.27 (4.11-4.49)` (1.019x) |
| `conj-2` | 400000 | `12.42 (11.79-12.97) -> 12.66 (11.93-13.58)` (1.019x) | `8.98 (8.69-9.47) -> 9.06 (8.70-9.65)` (1.009x) | `13.03 (12.62-13.54) -> 13.30 (12.51-13.89)` (1.021x) |
| `conj-5` | 200000 | `66.28 (64.33-69.14) -> 66.71 (63.88-70.00)` (1.007x) | `52.87 (49.42-58.44) -> 52.38 (50.03-60.84)` (0.991x) | `66.92 (64.35-70.97) -> 66.58 (65.63-70.32)` (0.995x) |
| `assoc-3` | 300000 | `31.59 (30.76-32.65) -> 31.51 (30.89-35.54)` (0.998x) | `25.32 (24.09-25.58) -> 25.41 (24.23-27.40)` (1.003x) | `30.98 (30.41-32.09) -> 31.06 (30.38-32.44)` (1.002x) |
| `assoc-5` | 200000 | `78.62 (77.07-86.08) -> 78.31 (76.75-79.40)` (0.996x) | `59.83 (58.57-63.92) -> 59.77 (57.84-61.49)` (0.999x) | `78.60 (77.43-81.10) -> 80.03 (78.07-113.6)` (1.018x) |

- **Verdict:** Zero size growth (`0/63` ratchet fixtures and `0/9` standard-namespaces `advanced` bundles change at all) and zero non-overlapping timing regressions (`0/132` rows non-overlapping slower, including all `9` rows of the 6-uncovered-count large-gap function `f-wide`). Emitting switch `case` labels for every uncovered count below the variadic prefix keeps fixed-arity and variadic dispatch at parity while avoiding the `+4.6%` to `+9.8%` slowdown observed with the `default:` guard variant (`dc818b8a`).

## Single-arity fixed host `extend-type` `IFn` argument-count check (`light-cljs-1234`)

Measured on fresh release `light-cljs` V8 binaries built from baseline `master` `ccf11cc3` (`target/bench/light-cljs-master-ccf11cc3`, SHA-256 `c933831152510f8f`) and branch `315cd9c2` (`target/bench/light-cljs-branch-315cd9c2` and `target/release/light-cljs`, SHA-256 `261b8a26afe2e9a4`; matching debug binary `target/debug/light-cljs`, SHA-256 `4cb4d589b7a1fc59`), after `touch src/js_runtime.js build.rs` before each build. Embedded-runtime probe (`(-invoke #js [1] 1 2)` and `((B. 1) 1 2)` at both `none` and `advanced`): `target/bench/light-cljs-master-ccf11cc3` produces `[[1 1] [1 1]]`, while `target/debug/light-cljs`, `target/release/light-cljs`, and `target/bench/light-cljs-branch-315cd9c2` all produce `["Invalid arity: 2" "Invalid arity: 2"]`. Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded before and after every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Changes, non-IFn verification, and output sizes

- **Changes (`src/js_runtime.js` only; no post-construction field writes):**
  - `extendUserHost` accepts an optional `onSingle` hook passed by `extendType` so single fixed-arity `IFn/-invoke` host extensions (`array`, `string`, `number`, `boolean`, `nil`, `object`, `default`, `function`, `symbol`, `bigint`) get their own dedicated arity-checking closure (checking `n !== k` and reporting `invalidArity(n - 1)`, with the direct 1..4-arg fast call path) rather than routing through the overloaded dispatcher. Single variadic `IFn` arities and single-arity implementations of every other protocol stay on the unchanged `if (only)` fast path.
  - `extendType` passes `strict = p.cljs$lang$kind$$LKEY == null` to `installMethods` for JavaScript class prototypes (`js/Date`, `js/Array`, `js/Object`, user JS classes); for a single fixed `IFn` arity on such a prototype, `installMethods` installs a strict single-arity `call` wrapper closing directly over the target arity and method so `(x ...)`, `(-invoke x ...)`, `apply`, `partial`, and `map` throw `Invalid arity: N` on any other argument count. Single variadic `IFn` arities and CLJS types (`deftype`, `defrecord`, `reify`, `specify!`, `extend-type` on a `deftype`, and JS subclasses of a `deftype`) keep their existing behavior.
  - Fixed-site zero-deopt check (`bb benchmarks/post-construction-writes.bb --check-deopts --light target/release/light-cljs`): `PASS: 0 field-constness deoptimizations across 6 fixed-site probes`.
- **Non-IFn single-arity host protocol emitted/runtime verification:** Comparing `advanced` output for `(defprotocol P (-m [this a])) (extend-type array P (-m [this a] [(alength this) a]))` between `master` `ccf11cc3` and `315cd9c2` confirms the emitted user protocol code and `extendUserHost`'s unchecked `if (only)` fast-path closure are structurally identical (only local parameter alpha-renaming `k -> l` from the added parameter; bundle shrinks `-3 B`, `18,380 -> 18,377 B`).
- **Output sizes:**
  - Full runtime `OUT_DIR/js_runtime.js`: `896,455 -> 896,429` raw (**`-26 B`**), `215,043 -> 215,254` `gzip -9 -n`.
  - Size ratchet (`size_ratchet::emitted_sizes_stay_under_their_ceilings` compared directly against `master` `ccf11cc3`): **`0/63` fixtures grow raw at any level** and zero ceilings were raised (`none` and `prepare`: all `63/63` shrink `-22 B` raw; `advanced`: `17/63` shrink `-3 B` to `-257 B` raw — `std-all-five` `155,523 -> 155,266` `-257 B`, `cljs-pprint-format` `-254 B`, `cljs-pprint-only` `-254 B`, `clojure-core-protocols` `69,436 -> 69,183` `-253 B`, `record-dissoc-with-into` `-252 B`, `callbacks` `-251 B`, `protocol-params` `-251 B`, `closed-params`/`eight-records`/`pure-defs`/`record-protocol`/`three-records` `-250 B`, `disj-with-meta-all-types` `188,864 -> 188,860` `-4 B`, `clojure-data`/`clojure-datafy`/`extended-classes`/`var-extend-only` `-3 B`; remaining `46/63` unchanged `0 B`).

### `host-ifn-arity-cost.bb` timings (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/host-ifn-arity-cost.bb --base target/bench/light-cljs-master-ccf11cc3 --branch target/bench/light-cljs-branch-315cd9c2 --rounds 11` (1-minute load average, unreserved: compile `3.87`, run `4.20 -> 3.22`, `11/11` identical checksums across base, branch, levels, modes, and rounds).

#### Level `none` (unreserved, 11 alternated rounds vs. `ccf11cc3`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `host-ifn-single-array` | 300000 | `99.79 (96.36-103.9) -> 99.69 (96.97-106.3)` (0.999x) | `99.04 (95.09-107.9) -> 101.2 (97.93-104.5)` (1.022x) | `126.8 (124.8-134.1) -> 127.5 (125.5-130.8)` (1.006x) |
| `host-ifn-single-default` | 300000 | `96.98 (94.28-107.7) -> 96.67 (93.62-103.4)` (0.997x) | `107.0 (105.6-109.5) -> 107.6 (104.0-112.8)` (1.006x) | `109.5 (105.6-113.0) -> 109.4 (106.1-114.4)` (0.999x) |
| `host-ifn-single-jsclass-call` | 400000 | `50.06 (47.74-52.10) -> 40.12 (37.89-42.13)` (0.801x) | `49.44 (47.75-53.42) -> 38.89 (37.79-40.89)` (0.787x) | `48.73 (47.26-52.69) -> 39.42 (38.10-40.75)` (0.809x) |
| `host-ifn-single-jsclass-invoke` | 300000 | `125.9 (121.4-130.5) -> 109.1 (107.1-112.7)` (0.866x) | `136.8 (132.7-144.9) -> 120.4 (118.2-123.1)` (0.880x) | `140.0 (134.1-144.1) -> 123.2 (121.1-127.0)` (0.880x) |
| `host-ifn-over-string` | 300000 | `99.44 (96.00-106.4) -> 98.91 (95.20-105.6)` (0.995x) | `118.2 (113.8-121.3) -> 119.3 (114.9-125.3)` (1.009x) | `108.8 (106.1-112.8) -> 107.2 (104.6-111.4)` (0.986x) |
| `host-ifn-over-number-var` | 200000 | `150.8 (146.6-153.9) -> 150.9 (143.4-158.4)` (1.001x) | `172.3 (168.6-178.8) -> 175.6 (169.8-181.3)` (1.019x) | `147.3 (146.3-150.9) -> 149.3 (145.3-159.3)` (1.013x) |
| `host-ifn-over-jsclass` | 400000 | `49.72 (48.11-53.97) -> 48.95 (47.98-53.14)` (0.984x) | `49.12 (47.70-52.51) -> 49.24 (48.40-49.91)` (1.002x) | `49.84 (48.54-52.92) -> 50.22 (47.74-51.10)` (1.008x) |
| `host-proto-single-array` | 400000 | `62.43 (61.21-66.47) -> 62.55 (59.94-64.79)` (1.002x) | `72.06 (69.58-76.01) -> 62.63 (60.55-70.66)` (0.869x) | `72.70 (71.35-79.11) -> 63.14 (60.49-65.61)` (0.868x) |
| `host-proto-single-jsclass` | 400000 | `52.26 (50.86-57.17) -> 51.95 (50.12-55.59)` (0.994x) | `53.86 (50.75-55.68) -> 52.70 (51.12-57.08)` (0.979x) | `52.43 (51.31-55.83) -> 53.02 (50.77-55.32)` (1.011x) |
| `deftype-proto-call` | 500000 | `52.46 (49.98-58.23) -> 52.31 (50.65-54.34)` (0.997x) | `52.54 (50.78-55.64) -> 52.75 (50.92-54.59)` (1.004x) | `53.30 (51.78-54.40) -> 53.34 (51.43-57.40)` (1.001x) |
| `deftype-ifn-call` | 500000 | `48.71 (47.18-49.39) -> 49.46 (47.80-52.94)` (1.015x) | `49.66 (47.15-53.18) -> 49.63 (47.74-55.42)` (0.999x) | `49.21 (47.67-52.38) -> 50.22 (48.11-55.33)` (1.021x) |

#### Level `advanced` (unreserved, 11 alternated rounds vs. `ccf11cc3`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `host-ifn-single-array` | 300000 | `39.99 (38.84-47.64) -> 39.36 (38.28-42.25)` (0.984x) | `40.15 (38.38-42.79) -> 40.93 (39.40-43.48)` (1.019x) | `65.37 (63.03-73.27) -> 66.31 (64.75-72.77)` (1.014x) |
| `host-ifn-single-default` | 300000 | `40.30 (39.61-42.49) -> 40.29 (38.95-44.01)` (1.000x) | `48.47 (46.13-49.86) -> 48.44 (47.26-51.96)` (0.999x) | `53.22 (51.03-55.69) -> 57.41 (54.64-59.62)` (1.079x) |
| `host-ifn-single-jsclass-call` | 400000 | `12.73 (12.47-13.42) -> 4.60 (4.48-4.84)` (0.361x) | `13.20 (13.01-13.76) -> 5.45 (5.21-5.86)` (0.413x) | `13.34 (13.04-13.68) -> 5.50 (5.33-5.97)` (0.412x) |
| `host-ifn-single-jsclass-invoke` | 300000 | `56.28 (54.84-59.87) -> 46.00 (44.98-53.78)` (0.817x) | `65.85 (63.99-67.42) -> 59.50 (58.49-61.50)` (0.904x) | `69.40 (65.54-71.87) -> 58.86 (57.89-61.98)` (0.848x) |
| `host-ifn-over-string` | 300000 | `40.87 (39.83-44.24) -> 41.30 (40.05-46.79)` (1.010x) | `51.40 (49.23-61.18) -> 47.81 (45.73-49.36)` (0.930x) | `50.47 (48.44-51.74) -> 50.88 (48.58-53.11)` (1.008x) |
| `host-ifn-over-number-var` | 200000 | `84.01 (82.10-86.95) -> 83.84 (82.11-88.78)` (0.998x) | `121.6 (118.4-152.3) -> 107.7 (105.3-111.9)` (0.885x) | `84.63 (83.09-88.26) -> 87.44 (84.16-88.54)` (1.033x) |
| `host-ifn-over-jsclass` | 400000 | `12.84 (12.55-13.30) -> 12.94 (12.57-13.70)` (1.008x) | `13.42 (12.97-16.83) -> 13.32 (12.85-14.61)` (0.993x) | `13.45 (13.13-13.93) -> 13.45 (12.95-13.89)` (1.000x) |
| `host-proto-single-array` | 400000 | `10.73 (10.53-11.44) -> 10.96 (10.56-11.70)` (1.021x) | `17.20 (16.48-21.56) -> 11.84 (11.58-13.14)` (0.688x) | `17.34 (16.90-18.99) -> 12.61 (12.12-14.37)` (0.727x) |
| `host-proto-single-jsclass` | 400000 | `2.16 (2.06-2.46) -> 2.09 (1.88-2.21)` (0.970x) | `4.39 (4.19-4.88) -> 4.41 (4.18-4.59)` (1.006x) | `2.83 (2.72-2.94) -> 2.84 (2.77-2.98)` (1.006x) |
| `deftype-proto-call` | 500000 | `0.97 (0.91-1.10) -> 1.00 (0.91-1.18)` (1.037x) | `1.28 (1.22-1.49) -> 1.25 (1.19-1.46)` (0.975x) | `1.44 (1.30-1.57) -> 1.39 (1.31-1.55)` (0.971x) |
| `deftype-ifn-call` | 500000 | `12.63 (12.53-13.38) -> 12.91 (12.52-13.82)` (1.022x) | `13.15 (12.80-15.92) -> 13.05 (12.80-13.68)` (0.992x) | `12.98 (12.54-13.36) -> 12.90 (12.75-14.43)` (0.994x) |

#### Sign of all 3 orders for every `host-ifn-*` row

| Level | Case | `iso` | `mix-fwd` | `mix-rev` |
|---|---|---|---|---|
| `none` | `host-ifn-single-array` | `0.999x` (faster) | `1.022x` (slower) | `1.006x` (slower) |
| `none` | `host-ifn-single-default` | `0.997x` (faster) | `1.006x` (slower) | `0.999x` (faster) |
| `none` | `host-ifn-single-jsclass-call` | `0.801x` (faster) | `0.787x` (faster) | `0.809x` (faster) |
| `none` | `host-ifn-single-jsclass-invoke` | `0.866x` (faster) | `0.880x` (faster) | `0.880x` (faster) |
| `none` | `host-ifn-over-string` | `0.995x` (faster) | `1.009x` (slower) | `0.986x` (faster) |
| `none` | `host-ifn-over-number-var` | `1.001x` (slower) | `1.019x` (slower) | `1.013x` (slower) |
| `none` | `host-ifn-over-jsclass` | `0.984x` (faster) | `1.002x` (slower) | `1.008x` (slower) |
| `advanced` | `host-ifn-single-array` | `0.984x` (faster) | `1.019x` (slower) | `1.014x` (slower) |
| `advanced` | `host-ifn-single-default` | `1.000x` (faster) | `0.999x` (faster) | `1.079x` (slower) |
| `advanced` | `host-ifn-single-jsclass-call` | `0.361x` (faster) | `0.413x` (faster) | `0.412x` (faster) |
| `advanced` | `host-ifn-single-jsclass-invoke` | `0.817x` (faster) | `0.904x` (faster) | `0.848x` (faster) |
| `advanced` | `host-ifn-over-string` | `1.010x` (slower) | `0.930x` (faster) | `1.008x` (slower) |
| `advanced` | `host-ifn-over-number-var` | `0.998x` (faster) | `0.885x` (faster) | `1.033x` (slower) |
| `advanced` | `host-ifn-over-jsclass` | `1.008x` (slower) | `0.993x` (faster) | `1.000x` (slower) |

#### Every row at `1.02x` or higher (`7/66` rows — all `7` slower, every row overlapping)

| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `mix-fwd` | `host-ifn-single-array` | 300000 | 99.04 (95.09-107.9) | 101.2 (97.93-104.5) | 1.022x | slower | overlap |
| `none` | `mix-rev` | `deftype-ifn-call` | 500000 | 49.21 (47.67-52.38) | 50.22 (48.11-55.33) | 1.021x | slower | overlap |
| `advanced` | `mix-rev` | `host-ifn-single-default` | 300000 | 53.22 (51.03-55.69) | 57.41 (54.64-59.62) | 1.079x | slower | overlap |
| `advanced` | `mix-rev` | `host-ifn-over-number-var` | 200000 | 84.63 (83.09-88.26) | 87.44 (84.16-88.54) | 1.033x | slower | overlap |
| `advanced` | `iso` | `host-proto-single-array` | 400000 | 10.73 (10.53-11.44) | 10.96 (10.56-11.70) | 1.021x | slower | overlap |
| `advanced` | `iso` | `deftype-proto-call` | 500000 | 0.97 (0.91-1.10) | 1.00 (0.91-1.18) | 1.037x | slower | overlap |
| `advanced` | `iso` | `deftype-ifn-call` | 500000 | 12.63 (12.53-13.38) | 12.91 (12.52-13.82) | 1.022x | slower | overlap |

- **Verdict:** Zero raw size growth (`0/63` ratchet fixtures grow raw; `63/63` shrink `-22 B` at `none`/`prepare`, `17/63` shrink `-3 B` to `-257 B` at `advanced`) and **`0/66` rows non-overlapping slower** (`16/66` rows non-overlapping faster). Giving single fixed `IFn` host extensions their own dedicated closure removed the 3–4% `advanced` slowdown on `host-ifn-single-array` (`0.984x`/`1.019x`/`1.014x`) and brought `host-ifn-single-default` to parity on `iso` (`1.000x`) and `mix-fwd` (`0.999x`), while preserving the non-overlapping speedups on single-arity JS class `IFn` (`0.361x`–`0.413x` direct call at `advanced`, `0.787x`–`0.809x` at `none`; `0.817x`–`0.904x` `-invoke`) and mixed non-IFn array protocol calls (`0.688x`–`0.727x` at `advanced`, `0.868x`–`0.869x` at `none`). Note that `host-ifn-over-number-var` at `none` is slower in all three orders (`1.001x`, `1.019x`, `1.013x`), each under `1.02x` with overlapping min-max ranges, and the overloaded dispatcher was only reformatted.

## Support lazy sequence tails in `apply` through Vars and MetaFns (`light-cljs-1230`)

Measured on fresh release `light-cljs` V8 binaries built after `touch src/js_runtime.js build.rs`: baseline `master` `98b7e8585` (`src/`, `build.rs`, and `Cargo.toml` byte-identical to `631a4ee94`; `target/bench/light-cljs-master-631a4ee94`, SHA-256 `cd5e3b2766d8b90390f62dbd33ba0ed3677dbb191aeff3fb7f35f1b44957b536`) and branch code commit `ab097c5a9` (`target/bench/light-cljs-branch-ab097c5a9`, SHA-256 `ed24392a1842d7bb9527633f5f72651219cccaabe55fca557b7936d107a12c22`; the follow-up commits recording these numbers edit only `benchmarks/standard-namespaces.md`, so `src/` at `HEAD` is byte-identical to `ab097c5a9`). Both release binaries are kept in `target/bench/` until the pellet is closed. Embedded-runtime probe (`(apply v 1 2 (bounded))` and `(apply mf 1 2 (bounded))`, where `v` is a held `#'f`, `mf` is `(with-meta f {:k 1})`, and `bounded` throws `"over-realized"` at element 5, across `none`, `prepare`, and `advanced`): `target/bench/light-cljs-master-631a4ee94` prints `["over-realized" "over-realized"]` at all three levels, while `target/bench/light-cljs-branch-ab097c5a9` prints `[[1 2 0] [1 2 0]]` at all three levels. Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded before and after every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Changes, zero-deopt check, and output sizes

- **Changes (`src/js_runtime.js` only; no post-construction field writes):**
  - `varPrototype` and `MetaFnCell.prototype` keep their `master` prototype shape and `ifnApply`-backed `apply` (no prototype unwrap field, no `wrapSlots`/`wrapApply`/`wrapArity`). Instead, lazy-apply unwrapping is gated through the runtime manifest via two `when: apply` kind-hook effect units: `VarCell.apply` (`effect: VarCell when: apply`, installing `kindHooks.unwrapVar` for kind 45, supporting both same-load and cross-load Vars while honoring `extend-type`/`specify!` `IFn` overrides) and `MetaFnCell.apply` (`effect: MetaFnCell when: apply`, installing `kindHooks.unwrapMeta` for kind 46 while honoring own `specify!` `call` overrides). Programs that keep `Var` without `apply` (e.g., `extend-type Var`) or keep `apply` without `Var`/`MetaFnCell` omit both hooks.
  - `applySlow` unwraps `Var` and `MetaFn` targets via `unwrapFn` (with a 1,000-hop cycle guard, honoring custom `cljs$lang$applyTo` / `extend-type` / `specify!` overrides and host-function `this` receivers: `null` for `<= 20` args and `fn` for `> 20` args) before entering `boundedCount` / `cljs$lang$applyTo`, so lazy sequence tails stop realizing once `maxFixedArity + 1` elements are inspected. Unbound and nil-rooted Vars still realize the tail before failing with `TypeError` (tests for 20+ arg unbound/nil Var `apply` pin `js/TypeError` rather than exact message text).
  - In `apply`, the fast path for `0..3`-element lists/conses (`tail == null` after the `while` loop, which covers `kw-list-2`, `map-list-2`, `rec-list-2`, and `mm-list-2`) and `<= 20`-arg vectors/arrays/indexed-seqs does not call `unwrapFn` or inspect `fn.cljs$lang$kind$$LKEY`. Unwrapping runs only on (a) non-empty `>= 4`-arg list/cons tails (`kind === 14 || kind === 12`) when `!applyToFn`, (b) `21..32`-element vectors when `!applyToFn`, and (c) `applySlow` (4+ leading args or non-fast-path tails such as lazy seqs); on those three paths, object callables with `!applyToFn` (including keywords, maps, records, and multimethods) read `fn.cljs$lang$kind$$LKEY` in `unwrapFn` and return immediately when kind is neither `45` nor `46`. A plain function given a list tail with more than three elements now loads the tail's `rest` field and runs the list-continuation / unwrap check once (about `1.4`–`2.7 ns` on a 25-element list in `advanced` `plain-list-25`, `1.085x`/`1.038x`/`1.035x`, all overlapping).
  - Cold paths in `applyTo`, `applyDirect`, `applyFixed`, `applyFixedLiveArray`, and `applySlow` are compacted without altering hot `0..4`-arg dispatch so the full runtime and every ratchet fixture shrink or stay flat. `varPrototype.toString` reads `this.sym`.
  - Fixed-site zero-deopt check (`bb benchmarks/post-construction-writes.bb --check-deopts --light target/bench/light-cljs-branch-ab097c5a9`): `PASS: 0 field-constness deoptimizations across 6 fixed-site probes`.
- **Output sizes:**
  - Full runtime `OUT_DIR/js_runtime.js`: `896,429 -> 896,326` raw (`-103 B`), `215,254 -> 215,563` `gzip -9 -n` (`+309 B`).
  - Size ratchet (`size_ratchet::emitted_sizes_stay_under_their_ceilings`, all 63 fixtures compared directly against `master` `98b7e8585`): **all `63/63` fixtures pass with zero ceilings raised and `0/63` fixtures grow raw at `none`, `prepare`, or `advanced`**.
    - At `none` and `prepare`: **`0/63` growing**, `63/63` shrink **`-131 B`** raw.
    - At `advanced`: **`0/63` growing**, `40/63` unchanged (`0 B`, including `var-extend-only` `5,277 -> 5,277`), and `23/63` shrink **`-17 B` to `-207 B`** raw — covering programs with `apply` + `Var` + `MetaFnCell` (`cljs-test-one` `160,393 -> 160,376` `-17 B`, `disj-with-meta-all-types` `188,860 -> 188,843` `-17 B`), programs with `apply` + `MetaFnCell` (`record-dissoc-with-into` `128,491 -> 128,352` `-139 B`, `vary-meta-as-value` `68,503 -> 68,363` `-140 B`, `cljs-pprint-only` `197,451 -> 197,310` `-141 B`, `cljs-pprint-format` `254,791 -> 254,649` `-142 B`), and programs with `apply` without `Var`/`MetaFnCell` (`constant-literals` `47,073 -> 46,870` `-203 B`, `seq-pipeline` `52,272 -> 52,068` `-204 B`, `features` `150,232 -> 150,028` `-204 B`, `std-all-five` `155,266 -> 155,061` `-205 B`, `clojure-data` `132,651 -> 132,446` `-205 B`, `filter-as-value` `75,950 -> 75,743` `-207 B`).

### `apply-bench.bb` timings — 22 cases including non-function callables (unreserved, 11 alternated rounds)

Run command: `bb target/bench/apply-bench.bb --base target/bench/light-cljs-master-631a4ee94 --branch target/bench/light-cljs-branch-ab097c5a9 --rounds 11` (1-minute load average, unreserved: compile `3.34`, run `3.31 -> 3.40`, `22/22` identical checksums across base, branch, levels, modes, and rounds). Summary: **`0/132` rows non-overlapping slower**, **`27/132` rows non-overlapping faster**, and `1/22` cases slower across all three orders at `>= 1.02x` (`advanced` `plain-list-25`: `1.085x` `iso`, `1.038x` `mix-fwd`, `1.035x` `mix-rev`, all three overlapping).

#### Level `none` (unreserved, 11 alternated rounds vs. `98b7e8585`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `113.8 (110.7-123.3) -> 112.8 (111.2-121.9)` (0.992x) | `116.3 (109.1-148.1) -> 115.6 (110.5-119.4)` (0.994x) | `165.6 (160.7-181.3) -> 166.4 (162.3-183.6)` (1.005x) |
| `plain-vec-25` | 100000 | `259.0 (244.4-276.3) -> 260.2 (249.7-286.2)` (1.005x) | `255.3 (247.7-292.6) -> 254.4 (245.7-280.6)` (0.996x) | `338.7 (329.2-372.4) -> 319.4 (308.8-351.4)` (0.943x) |
| `plain-list-2` | 500000 | `105.0 (101.5-116.4) -> 105.8 (102.9-118.4)` (1.008x) | `130.6 (123.8-139.4) -> 132.7 (127.1-140.6)` (1.017x) | `152.5 (147.9-163.7) -> 155.3 (149.2-164.9)` (1.019x) |
| `plain-list-25` | 100000 | `139.7 (135.4-149.7) -> 143.8 (138.3-166.9)` (1.029x) | `150.7 (145.1-172.4) -> 151.5 (149.9-183.4)` (1.005x) | `186.9 (177.4-209.6) -> 164.2 (159.3-179.5)` (0.878x) |
| `plain-lazy-2` | 100000 | `133.3 (126.0-147.6) -> 134.4 (128.2-150.5)` (1.009x) | `156.6 (151.7-172.2) -> 157.5 (153.4-162.7)` (1.006x) | `178.6 (157.7-188.2) -> 165.0 (161.0-182.0)` (0.924x) |
| `plain-lazy-25` | 100000 | `213.7 (207.7-241.4) -> 217.7 (208.6-245.6)` (1.019x) | `285.7 (277.6-328.2) -> 285.1 (278.4-328.7)` (0.998x) | `271.6 (262.4-289.6) -> 256.2 (252.0-280.7)` (0.943x) |
| `plain-var-lazy` | 100000 | `175.7 (174.1-188.1) -> 183.9 (175.7-206.6)` (1.047x) | `220.0 (215.6-239.7) -> 225.7 (218.0-252.8)` (1.026x) | `219.0 (212.3-254.9) -> 214.8 (202.9-233.3)` (0.981x) |
| `var-vec-2` | 300000 | `137.2 (131.6-151.2) -> 124.9 (119.0-135.0)` (0.911x) | `175.1 (169.3-202.9) -> 163.9 (158.4-188.9)` (0.936x) | `187.7 (182.4-200.9) -> 179.1 (172.9-190.8)` (0.954x) |
| `var-vec-25` | 80000 | `613.0 (596.5-659.8) -> 272.1 (263.5-468.1)` (0.444x) | `1007 (986.4-1163) -> 287.4 (275.8-308.4)` (0.285x) | `988.3 (963.2-1200) -> 343.0 (333.8-385.9)` (0.347x) |
| `var-list-2` | 200000 | `131.1 (125.2-158.3) -> 115.9 (112.9-142.1)` (0.884x) | `166.5 (158.8-186.3) -> 151.4 (147.9-166.8)` (0.909x) | `171.9 (169.8-193.7) -> 165.7 (160.5-178.3)` (0.964x) |
| `var-list-25` | 80000 | `525.0 (511.7-553.7) -> 161.1 (154.5-173.7)` (0.307x) | `884.6 (836.0-941.2) -> 172.3 (165.2-211.9)` (0.195x) | `861.1 (833.4-902.4) -> 191.8 (186.0-218.4)` (0.223x) |
| `var-lazy-2` | 100000 | `156.1 (151.8-162.2) -> 140.5 (134.7-152.9)` (0.900x) | `178.8 (171.8-206.6) -> 166.3 (158.9-178.6)` (0.930x) | `187.9 (183.1-220.5) -> 184.8 (179.7-205.7)` (0.983x) |
| `var-lazy-25` | 80000 | `797.9 (770.5-896.8) -> 234.3 (228.6-263.6)` (0.294x) | `1185 (1143-1245) -> 266.6 (258.8-283.5)` (0.225x) | `1154 (1118-1186) -> 276.2 (270.5-290.9)` (0.239x) |
| `var-variadic-lazy` | 80000 | `853.1 (804.6-933.8) -> 196.3 (190.8-229.3)` (0.230x) | `1261 (1214-1363) -> 216.3 (208.2-273.4)` (0.171x) | `1286 (1232-1387) -> 240.8 (235.6-268.7)` (0.187x) |
| `kw-vec-2` | 300000 | `112.3 (110.0-120.3) -> 116.0 (111.3-130.9)` (1.033x) | `158.2 (155.7-174.1) -> 160.5 (154.5-176.7)` (1.015x) | `112.7 (110.2-128.3) -> 113.2 (112.6-127.4)` (1.004x) |
| `kw-list-2` | 300000 | `103.2 (98.70-112.7) -> 106.1 (102.9-114.1)` (1.029x) | `145.8 (140.8-151.7) -> 143.6 (140.4-148.5)` (0.985x) | `107.1 (106.2-113.9) -> 109.8 (108.2-120.2)` (1.025x) |
| `map-vec-2` | 300000 | `114.8 (112.8-131.0) -> 116.4 (112.1-123.2)` (1.013x) | `158.8 (155.1-165.6) -> 161.1 (152.5-173.8)` (1.015x) | `110.3 (106.4-119.6) -> 112.7 (109.2-123.0)` (1.022x) |
| `map-list-2` | 300000 | `104.8 (102.9-111.1) -> 107.0 (104.0-116.0)` (1.021x) | `147.0 (141.6-152.7) -> 146.7 (139.4-157.9)` (0.998x) | `105.9 (104.3-110.1) -> 112.1 (107.8-126.9)` (1.059x) |
| `rec-vec-2` | 300000 | `126.2 (123.4-139.9) -> 130.0 (125.5-151.2)` (1.030x) | `189.7 (182.8-206.1) -> 180.1 (175.4-195.0)` (0.950x) | `128.6 (123.8-143.5) -> 130.4 (124.9-140.0)` (1.014x) |
| `rec-list-2` | 300000 | `116.1 (112.9-126.1) -> 119.0 (115.5-132.0)` (1.025x) | `174.3 (166.6-199.2) -> 165.8 (159.0-183.0)` (0.951x) | `123.5 (116.6-132.3) -> 122.7 (120.3-128.3)` (0.994x) |
| `mm-vec-2` | 200000 | `197.9 (193.5-235.4) -> 199.2 (196.2-223.4)` (1.006x) | `275.1 (266.1-294.6) -> 283.5 (267.2-315.2)` (1.031x) | `194.4 (186.2-212.3) -> 194.5 (189.2-209.9)` (1.001x) |
| `mm-list-2` | 200000 | `187.0 (181.8-204.9) -> 187.9 (182.9-205.3)` (1.005x) | `253.3 (243.6-282.2) -> 261.1 (251.7-276.2)` (1.031x) | `185.9 (180.6-203.7) -> 186.2 (183.4-201.5)` (1.002x) |

#### Level `advanced` (unreserved, 11 alternated rounds vs. `98b7e8585`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `18.05 (17.63-19.78) -> 17.40 (17.03-17.87)` (0.964x) | `18.23 (17.63-19.76) -> 17.47 (16.90-19.11)` (0.958x) | `27.11 (26.44-28.62) -> 26.71 (26.11-28.71)` (0.985x) |
| `plain-vec-25` | 100000 | `37.57 (35.96-41.80) -> 35.95 (34.72-37.25)` (0.957x) | `40.04 (37.92-50.80) -> 38.38 (37.03-46.98)` (0.958x) | `53.51 (51.10-58.93) -> 40.38 (38.95-45.19)` (0.755x) |
| `plain-list-2` | 500000 | `13.19 (12.78-15.10) -> 13.50 (12.83-15.16)` (1.023x) | `17.08 (16.42-19.31) -> 17.75 (17.15-19.27)` (1.039x) | `25.28 (24.81-27.07) -> 25.23 (24.43-29.14)` (0.998x) |
| `plain-list-25` | 100000 | `31.58 (30.47-37.45) -> 34.25 (32.57-39.52)` (1.085x) | `41.13 (39.78-49.04) -> 42.70 (41.55-50.16)` (1.038x) | `38.62 (37.25-43.01) -> 39.97 (38.95-43.09)` (1.035x) |
| `plain-lazy-2` | 100000 | `90.60 (87.49-104.3) -> 92.10 (89.84-104.2)` (1.017x) | `95.61 (91.27-111.5) -> 96.01 (92.88-110.5)` (1.004x) | `103.4 (99.67-110.2) -> 104.2 (101.5-119.6)` (1.008x) |
| `plain-lazy-25` | 100000 | `165.0 (160.0-189.5) -> 165.7 (162.3-171.4)` (1.004x) | `179.2 (174.5-212.1) -> 181.3 (179.0-207.9)` (1.012x) | `187.1 (179.2-207.4) -> 148.4 (131.9-174.5)` (0.793x) |
| `plain-var-lazy` | 100000 | `129.0 (122.2-159.1) -> 132.3 (126.8-147.3)` (1.026x) | `141.8 (139.4-176.4) -> 142.9 (138.4-155.5)` (1.008x) | `133.3 (126.9-140.3) -> 127.2 (114.2-135.9)` (0.954x) |
| `var-vec-2` | 300000 | `26.43 (25.35-31.17) -> 24.73 (24.30-28.14)` (0.936x) | `37.86 (36.57-42.01) -> 36.62 (35.69-38.99)` (0.967x) | `45.13 (43.08-48.05) -> 43.95 (43.34-45.39)` (0.974x) |
| `var-vec-25` | 80000 | `398.8 (382.9-424.1) -> 51.99 (50.15-57.28)` (0.130x) | `381.8 (365.0-425.1) -> 54.48 (53.09-68.60)` (0.143x) | `359.5 (347.7-384.2) -> 58.04 (56.22-67.88)` (0.161x) |
| `var-list-2` | 200000 | `23.91 (23.40-25.43) -> 23.68 (23.14-27.43)` (0.990x) | `37.42 (35.30-42.10) -> 37.05 (34.63-40.53)` (0.990x) | `45.06 (43.00-51.04) -> 44.60 (44.13-52.98)` (0.990x) |
| `var-list-25` | 80000 | `495.0 (480.6-546.1) -> 55.02 (51.87-63.06)` (0.111x) | `799.7 (763.2-838.8) -> 61.40 (58.48-71.75)` (0.077x) | `592.0 (578.0-651.9) -> 55.04 (52.43-65.79)` (0.093x) |
| `var-lazy-2` | 100000 | `111.1 (107.3-128.5) -> 99.33 (95.53-102.2)` (0.894x) | `132.0 (126.5-157.1) -> 108.1 (105.4-129.6)` (0.819x) | `116.6 (113.0-135.6) -> 113.6 (110.5-139.9)` (0.975x) |
| `var-lazy-25` | 80000 | `722.0 (704.0-802.4) -> 182.0 (178.2-209.7)` (0.252x) | `1022 (1007-1193) -> 163.1 (152.8-178.3)` (0.160x) | `652.8 (634.5-833.8) -> 154.9 (151.1-200.5)` (0.237x) |
| `var-variadic-lazy` | 80000 | `800.8 (784.5-876.3) -> 148.5 (139.7-163.3)` (0.185x) | `1110 (1097-1187) -> 134.3 (125.9-138.2)` (0.121x) | `707.4 (693.4-799.6) -> 143.8 (141.3-160.2)` (0.203x) |
| `kw-vec-2` | 300000 | `24.69 (23.66-30.89) -> 23.77 (22.57-26.68)` (0.963x) | `26.69 (25.85-31.27) -> 26.83 (26.35-30.95)` (1.005x) | `22.70 (21.52-25.56) -> 20.86 (19.92-23.82)` (0.919x) |
| `kw-list-2` | 300000 | `19.24 (18.13-20.31) -> 19.45 (18.17-20.43)` (1.011x) | `19.62 (18.32-20.84) -> 19.59 (18.85-23.53)` (0.998x) | `22.46 (21.70-25.78) -> 22.94 (22.34-34.79)` (1.021x) |
| `map-vec-2` | 300000 | `25.99 (25.33-29.75) -> 25.15 (24.11-29.68)` (0.968x) | `32.32 (30.83-36.86) -> 31.52 (31.07-36.45)` (0.975x) | `26.37 (24.93-29.33) -> 24.34 (22.69-27.04)` (0.923x) |
| `map-list-2` | 300000 | `20.80 (20.13-23.74) -> 21.08 (20.31-24.84)` (1.013x) | `25.60 (25.23-27.89) -> 26.22 (25.01-30.78)` (1.025x) | `25.18 (24.40-30.05) -> 25.76 (25.30-57.51)` (1.023x) |
| `rec-vec-2` | 300000 | `20.58 (19.81-26.18) -> 19.49 (18.92-22.79)` (0.947x) | `39.95 (38.26-45.01) -> 39.63 (38.31-42.35)` (0.992x) | `32.32 (31.65-37.25) -> 30.83 (30.12-34.77)` (0.954x) |
| `rec-list-2` | 300000 | `15.12 (14.30-17.82) -> 14.74 (14.37-16.56)` (0.975x) | `38.70 (35.92-45.02) -> 37.60 (37.07-40.96)` (0.972x) | `27.47 (26.66-30.91) -> 28.09 (27.26-31.44)` (1.022x) |
| `mm-vec-2` | 200000 | `34.36 (33.53-36.45) -> 33.66 (32.77-37.57)` (0.979x) | `44.31 (42.08-104.5) -> 42.39 (40.25-44.46)` (0.957x) | `36.87 (35.62-58.62) -> 36.27 (34.56-40.68)` (0.984x) |
| `mm-list-2` | 200000 | `29.43 (28.20-33.65) -> 29.55 (27.92-32.02)` (1.004x) | `39.43 (38.51-45.85) -> 40.31 (39.11-45.78)` (1.022x) | `29.14 (28.28-34.72) -> 29.82 (28.34-34.86)` (1.023x) |

#### Sign of all 3 orders for the 8 non-function callable rows (`kw`, `map`, `rec`, `mm`)

| Level | Case | `iso` | `mix-fwd` | `mix-rev` |
|---|---|---|---|---|
| `none` | `kw-vec-2` | `1.033x` (slower) | `1.015x` (slower) | `1.004x` (slower) |
| `none` | `kw-list-2` | `1.029x` (slower) | `0.985x` (faster) | `1.025x` (slower) |
| `none` | `map-vec-2` | `1.013x` (slower) | `1.015x` (slower) | `1.022x` (slower) |
| `none` | `map-list-2` | `1.021x` (slower) | `0.998x` (faster) | `1.059x` (slower) |
| `none` | `rec-vec-2` | `1.030x` (slower) | `0.950x` (faster) | `1.014x` (slower) |
| `none` | `rec-list-2` | `1.025x` (slower) | `0.951x` (faster) | `0.994x` (faster) |
| `none` | `mm-vec-2` | `1.006x` (slower) | `1.031x` (slower) | `1.001x` (slower) |
| `none` | `mm-list-2` | `1.005x` (slower) | `1.031x` (slower) | `1.002x` (slower) |
| `advanced` | `kw-vec-2` | `0.963x` (faster) | `1.005x` (slower) | `0.919x` (faster) |
| `advanced` | `kw-list-2` | `1.011x` (slower) | `0.998x` (faster) | `1.021x` (slower) |
| `advanced` | `map-vec-2` | `0.968x` (faster) | `0.975x` (faster) | `0.923x` (faster) |
| `advanced` | `map-list-2` | `1.013x` (slower) | `1.025x` (slower) | `1.023x` (slower) |
| `advanced` | `rec-vec-2` | `0.947x` (faster) | `0.992x` (faster) | `0.954x` (faster) |
| `advanced` | `rec-list-2` | `0.975x` (faster) | `0.972x` (faster) | `1.022x` (slower) |
| `advanced` | `mm-vec-2` | `0.979x` (faster) | `0.957x` (faster) | `0.984x` (faster) |
| `advanced` | `mm-list-2` | `1.004x` (slower) | `1.022x` (slower) | `1.023x` (slower) |

#### Every `apply-bench` row at `1.02x` or higher (`25/132` rows — all overlapping)

| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Sign | Overlap? |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `iso` | `plain-list-25` | 100000 | 139.7 (135.4-149.7) | 143.8 (138.3-166.9) | 1.029x | slower | overlap |
| `none` | `iso` | `plain-var-lazy` | 100000 | 175.7 (174.1-188.1) | 183.9 (175.7-206.6) | 1.047x | slower | overlap |
| `none` | `iso` | `kw-vec-2` | 300000 | 112.3 (110.0-120.3) | 116.0 (111.3-130.9) | 1.033x | slower | overlap |
| `none` | `iso` | `kw-list-2` | 300000 | 103.2 (98.70-112.7) | 106.1 (102.9-114.1) | 1.029x | slower | overlap |
| `none` | `iso` | `map-list-2` | 300000 | 104.8 (102.9-111.1) | 107.0 (104.0-116.0) | 1.021x | slower | overlap |
| `none` | `iso` | `rec-vec-2` | 300000 | 126.2 (123.4-139.9) | 130.0 (125.5-151.2) | 1.030x | slower | overlap |
| `none` | `iso` | `rec-list-2` | 300000 | 116.1 (112.9-126.1) | 119.0 (115.5-132.0) | 1.025x | slower | overlap |
| `none` | `mix-fwd` | `plain-var-lazy` | 100000 | 220.0 (215.6-239.7) | 225.7 (218.0-252.8) | 1.026x | slower | overlap |
| `none` | `mix-fwd` | `mm-vec-2` | 200000 | 275.1 (266.1-294.6) | 283.5 (267.2-315.2) | 1.031x | slower | overlap |
| `none` | `mix-fwd` | `mm-list-2` | 200000 | 253.3 (243.6-282.2) | 261.1 (251.7-276.2) | 1.031x | slower | overlap |
| `none` | `mix-rev` | `kw-list-2` | 300000 | 107.1 (106.2-113.9) | 109.8 (108.2-120.2) | 1.025x | slower | overlap |
| `none` | `mix-rev` | `map-vec-2` | 300000 | 110.3 (106.4-119.6) | 112.7 (109.2-123.0) | 1.022x | slower | overlap |
| `none` | `mix-rev` | `map-list-2` | 300000 | 105.9 (104.3-110.1) | 112.1 (107.8-126.9) | 1.059x | slower | overlap |
| `advanced` | `iso` | `plain-list-2` | 500000 | 13.19 (12.78-15.10) | 13.50 (12.83-15.16) | 1.023x | slower | overlap |
| `advanced` | `iso` | `plain-list-25` | 100000 | 31.58 (30.47-37.45) | 34.25 (32.57-39.52) | 1.085x | slower | overlap |
| `advanced` | `iso` | `plain-var-lazy` | 100000 | 129.0 (122.2-159.1) | 132.3 (126.8-147.3) | 1.026x | slower | overlap |
| `advanced` | `mix-fwd` | `plain-list-2` | 500000 | 17.08 (16.42-19.31) | 17.75 (17.15-19.27) | 1.039x | slower | overlap |
| `advanced` | `mix-fwd` | `plain-list-25` | 100000 | 41.13 (39.78-49.04) | 42.70 (41.55-50.16) | 1.038x | slower | overlap |
| `advanced` | `mix-fwd` | `map-list-2` | 300000 | 25.60 (25.23-27.89) | 26.22 (25.01-30.78) | 1.025x | slower | overlap |
| `advanced` | `mix-fwd` | `mm-list-2` | 200000 | 39.43 (38.51-45.85) | 40.31 (39.11-45.78) | 1.022x | slower | overlap |
| `advanced` | `mix-rev` | `plain-list-25` | 100000 | 38.62 (37.25-43.01) | 39.97 (38.95-43.09) | 1.035x | slower | overlap |
| `advanced` | `mix-rev` | `kw-list-2` | 300000 | 22.46 (21.70-25.78) | 22.94 (22.34-34.79) | 1.021x | slower | overlap |
| `advanced` | `mix-rev` | `map-list-2` | 300000 | 25.18 (24.40-30.05) | 25.76 (25.30-57.51) | 1.023x | slower | overlap |
| `advanced` | `mix-rev` | `rec-list-2` | 300000 | 27.47 (26.66-30.91) | 28.09 (27.26-31.44) | 1.022x | slower | overlap |
| `advanced` | `mix-rev` | `mm-list-2` | 200000 | 29.14 (28.28-34.72) | 29.82 (28.34-34.86) | 1.023x | slower | overlap |

### `var-call-cost.bb` timings (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/var-call-cost.bb --base target/bench/light-cljs-master-631a4ee94 --branch target/bench/light-cljs-branch-ab097c5a9 --rounds 11` (1-minute load average, unreserved: compile `3.40`, run `3.40 -> 4.31`, `23/23` identical checksums across base, branch, levels, modes, and rounds). Summary: **`0/138` rows non-overlapping slower**, **`5/138` rows non-overlapping faster**, and `1/23` cases slower across all three orders at `>= 1.02x` (`none` `direct-1`: `1.029x` `iso`, `1.024x` `mix-fwd`, `1.029x` `mix-rev`, all overlapping; `direct-1` does not call `apply` or touch `Var`).

#### Every `var-call-cost` row at `1.02x` or higher (`31/138` rows — all overlapping)

| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? |
|---|---|---|---:|---:|---:|---:|---|
| `none` | `iso` | `direct-0` | 2000000 | 39.39 (38.29-47.31) | 41.33 (38.32-44.21) | 1.049x | overlap |
| `none` | `iso` | `direct-1` | 2000000 | 40.15 (39.07-46.81) | 41.33 (38.52-42.95) | 1.029x | overlap |
| `none` | `iso` | `var-held-1` | 200000 | 43.81 (42.50-45.88) | 44.87 (42.26-48.94) | 1.024x | overlap |
| `none` | `iso` | `deref-held-1` | 500000 | 53.17 (52.33-57.47) | 54.41 (52.36-60.62) | 1.023x | overlap |
| `none` | `iso` | `var-lit-0` | 10000 | 303.0 (287.6-376.1) | 326.6 (293.6-384.8) | 1.078x | overlap |
| `none` | `iso` | `apply-direct-variadic` | 300000 | 134.7 (131.4-140.8) | 142.5 (137.8-155.7) | 1.058x | overlap |
| `none` | `mix-fwd` | `direct-1` | 2000000 | 40.21 (39.03-43.96) | 41.18 (39.11-47.20) | 1.024x | overlap |
| `none` | `mix-fwd` | `var-lit-3` | 10000 | 224.2 (220.6-253.6) | 230.4 (219.3-267.6) | 1.028x | overlap |
| `none` | `mix-rev` | `direct-1` | 2000000 | 40.14 (39.21-44.63) | 41.29 (39.24-42.99) | 1.029x | overlap |
| `none` | `mix-rev` | `deref-lit-1` | 10000 | 227.5 (221.4-269.1) | 238.5 (223.8-247.0) | 1.048x | overlap |
| `none` | `mix-rev` | `var-lit-2` | 10000 | 222.4 (208.4-251.8) | 228.8 (218.3-261.2) | 1.029x | overlap |
| `none` | `mix-rev` | `var-lit-3` | 10000 | 228.8 (215.9-270.2) | 240.1 (233.2-267.8) | 1.049x | overlap |
| `none` | `mix-rev` | `var-lit-variadic` | 10000 | 303.8 (289.8-374.0) | 320.2 (301.7-357.3) | 1.054x | overlap |
| `none` | `mix-rev` | `apply-direct-3` | 500000 | 167.4 (165.9-192.6) | 170.8 (166.0-186.3) | 1.020x | overlap |
| `none` | `mix-rev` | `apply-var-lit-3` | 10000 | 399.6 (390.4-428.4) | 408.1 (391.6-475.8) | 1.021x | overlap |
| `advanced` | `iso` | `direct-3` | 2000000 | 0.57 (0.54-0.64) | 0.58 (0.54-0.67) | 1.021x | overlap |
| `advanced` | `iso` | `direct-variadic` | 500000 | 5.25 (5.00-6.34) | 5.43 (5.21-5.87) | 1.036x | overlap |
| `advanced` | `iso` | `var-held-0` | 200000 | 9.81 (9.30-11.35) | 10.04 (8.07-10.76) | 1.023x | overlap |
| `advanced` | `iso` | `var-held-1` | 200000 | 8.96 (8.28-10.70) | 9.20 (8.26-11.13) | 1.027x | overlap |
| `advanced` | `iso` | `var-held-2` | 200000 | 9.39 (8.74-9.63) | 9.70 (8.79-10.75) | 1.033x | overlap |
| `advanced` | `iso` | `deref-lit-1` | 10000 | 7.75 (6.81-10.22) | 8.24 (6.87-9.02) | 1.062x | overlap |
| `advanced` | `iso` | `apply-var-lit-3` | 10000 | 70.98 (65.42-83.05) | 85.35 (76.66-112.5) | 1.203x | overlap |
| `advanced` | `mix-fwd` | `direct-2` | 2000000 | 0.62 (0.58-0.76) | 0.63 (0.57-0.74) | 1.024x | overlap |
| `advanced` | `mix-fwd` | `deref-lit-1` | 10000 | 10.95 (9.99-12.15) | 11.29 (10.16-21.32) | 1.031x | overlap |
| `advanced` | `mix-fwd` | `var-lit-1` | 10000 | 10.56 (8.82-12.72) | 11.19 (9.59-16.50) | 1.060x | overlap |
| `advanced` | `mix-fwd` | `var-lit-2` | 10000 | 9.82 (8.53-13.36) | 11.03 (8.17-12.85) | 1.124x | overlap |
| `advanced` | `mix-fwd` | `var-lit-variadic` | 10000 | 35.51 (32.42-42.77) | 37.40 (32.06-47.01) | 1.053x | overlap |
| `advanced` | `mix-fwd` | `apply-var-lit-3` | 10000 | 29.57 (26.12-46.50) | 30.79 (27.10-39.63) | 1.041x | overlap |
| `advanced` | `mix-rev` | `direct-0` | 2000000 | 0.59 (0.58-0.70) | 0.62 (0.57-2.26) | 1.043x | overlap |
| `advanced` | `mix-rev` | `direct-1` | 2000000 | 0.62 (0.58-0.74) | 0.64 (0.57-0.76) | 1.028x | overlap |
| `advanced` | `mix-rev` | `var-lit-1` | 10000 | 13.75 (9.27-17.77) | 18.04 (9.75-21.17) | 1.312x | overlap |

#### First-round `mix-rev` follow-up and remaining `mix-rev` rows at `>= 1.03x`

- **First-round reverse-mixed regressions (all three resolved):**
  - `none` `plain-var-lazy` (`apply-bench.bb`): `iso` `1.047x`, `mix-fwd` `1.026x`, `mix-rev` `0.981x` (`219.0 (212.3-254.9) -> 214.8 (202.9-233.3)`).
  - `advanced` `var-list-2` (`apply-bench.bb`): `iso` `0.990x`, `mix-fwd` `0.990x`, `mix-rev` `0.990x` (`45.06 (43.00-51.04) -> 44.60 (44.13-52.98)`).
  - `advanced` `var-held-variadic` (`var-call-cost.bb`): `iso` `0.978x`, `mix-fwd` `1.014x`, `mix-rev` `0.968x` (`45.36 (42.42-52.91) -> 43.91 (42.38-51.94)`).
- **Every `mix-rev` row at `1.03x` or higher across both suites (all overlapping):**
  - `apply-bench.bb` (`2` rows): `none` `map-list-2` `105.9 (104.3-110.1) -> 112.1 (107.8-126.9)` (`1.059x`), `advanced` `plain-list-25` `38.62 (37.25-43.01) -> 39.97 (38.95-43.09)` (`1.035x`).
  - `var-call-cost.bb` (`5` rows): `none` `deref-lit-1` `227.5 (221.4-269.1) -> 238.5 (223.8-247.0)` (`1.048x`), `none` `var-lit-3` `228.8 (215.9-270.2) -> 240.1 (233.2-267.8)` (`1.049x`), `none` `var-lit-variadic` `303.8 (289.8-374.0) -> 320.2 (301.7-357.3)` (`1.054x`), `advanced` `direct-0` `0.59 (0.58-0.70) -> 0.62 (0.57-2.26)` (`1.043x`), `advanced` `var-lit-1` `13.75 (9.27-17.77) -> 18.04 (9.75-21.17)` (`1.312x`).
- **Verdict:** Zero raw size growth (`0/63` ratchet fixtures grow raw at `none`, `prepare`, or `advanced`; `63/63` shrink `-131 B` at `none`/`prepare`, `23/63` shrink `-17 B` to `-207 B` at `advanced`, `40/63` unchanged), zero field-constness deoptimizations across 6 fixed-site probes, **`0/132` `apply-bench` rows** and **`0/138` `var-call-cost` rows** non-overlapping slower (`0/270` total), and **`32/270` rows non-overlapping faster** (`27/132` in `apply-bench`, `5/138` in `var-call-cost`). Non-function callable rows with slower medians across all three orders are all overlapping with at least one order under `1.02x`: `none` `kw-vec-2` (`1.033x`/`1.015x`/`1.004x`), `none` `map-vec-2` (`1.013x`/`1.015x`/`1.022x`), `none` `mm-vec-2` (`1.006x`/`1.031x`/`1.001x`), `none` `mm-list-2` (`1.005x`/`1.031x`/`1.002x`), `advanced` `map-list-2` (`1.013x`/`1.025x`/`1.023x`), and `advanced` `mm-list-2` (`1.004x`/`1.022x`/`1.023x`); `advanced` `kw-list-2` is `1.011x`/`0.998x`/`1.021x`. `apply` through held Vars on 25-argument vectors/lists and lazy seq tails speeds up by `4.0x`–`13.0x` at `advanced` (`0.077x`–`0.252x`) and `2.3x`–`5.8x` at `none` (`0.171x`–`0.444x`).

## Pool constant symbols for escaping `#'f` sites (`light-cljs-1232`)

At `advanced` only (never dev builds, `none`, or `prepare`), after all IR rewrites (including non-escaping literal Var lowering from `light-cljs-1228`, RTA, and constant entry lookups), `collect_pooled_var_symbols` in `src/application.rs` scans `PreparedApplication` when `facts.has_var()` is set and hoists `ExprKind::Var` (`definitionVar` / `makeVar`) symbol literals into the constant table whenever (a) the `Var` sits inside a repeatable scope (`fn`, type/protocol method or constructor body, `loop` body, `Var` getter thunk, `def` test, or `js*` template argument) or (b) its `(namespace, name)` spelling appears more than once across emitted `ExprKind::Var` and `ExprKind::Symbol` expressions. Single once-evaluated top-level `#'f` sites whose symbol appears nowhere else stay inline to avoid constant-table overhead (`+6 B` on `disj-with-meta-all-types` under unconditional pooling) with zero runtime allocation savings or observable difference. `src/js_runtime.js` is untouched (zero post-construction field writes). `(identical? #'f #'f)` stays `false` at every level; `(identical? (.-sym #'f) (.-sym #'f))` and `(identical? (.-sym #'f) 'ns/f)` become `true` at `advanced` while sharing one `SymbolCell` and its cached hash.

Measured on fresh release V8 binaries built after `touch src/js_runtime.js build.rs`: baseline `master` `42fac574` (`target/base-light-cljs`, SHA-256 `55d54b213b595805`) and branch `4648df0d` (`target/release/light-cljs`, SHA-256 `923c89e9dbc69f8f`), using `benchmarks/var-call-cost.bb` from commit `dcf7fbc9` (the script change between `4648df0d` and `dcf7fbc9` only normalizes `var-escape-sym-hash`'s return value to `(if (== (hash (.-sym v)) 0) 0 1)` so isolated and mixed namespaces share one checksum; `src/` at `dcf7fbc9` and subsequent doc/test close-out commits is byte-identical to `4648df0d`). Differential binary proof on `(pr-str [(identical? #'f #'f) (identical? (.-sym #'f) (.-sym #'f)) (identical? (.-sym #'f) 'app.main/f)])`: `base` prints `[false false false]` at `none`/`prepare`/`advanced`; `branch` prints `[false false false]` at `none`/`prepare` and `[false true true]` at `advanced`. Fixed-site zero-deopt check (`bb benchmarks/post-construction-writes.bb --check-deopts --light target/release/light-cljs`): `PASS: 0 field-constness deoptimizations across 6 fixed-site probes`. Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Output sizes — all 63 ratchet fixtures (`4648df0d` vs. `master` `42fac574`)

- **0 of 63 ratchet fixtures grow raw** at `none`, `prepare`, or `advanced`, and **0 ceilings are raised** (`size_ratchet::emitted_sizes_stay_under_their_ceilings` passes `63/63`).
  - At `none` and `prepare`: **`0/63` growing**, `63/63` byte-identical (`+0 B`).
  - At `advanced`: **`0/63` growing**, **`1/63` shrinks** (`cljs-test-one` `160,376 -> 160,371 B`, **`-5 B`**), and `62/63` are byte-identical (`+0 B`, including `disj-with-meta-all-types` `188,843 B` and `literal-var-direct` `196 B`).
- **Standalone probes (fixed `--runtime-key`):**
  - Multi-site escaping Var + quoted symbol (`[(identical? #'f1 #'f1) (identical? (.-sym #'f1) (.-sym #'f1)) (identical? (.-sym #'f1) 'app.multi/f1)]`): `none`/`prepare` byte-identical (`909,896 B`, `+0 B`); `advanced` `107,037 -> 106,947 B` (**`-90 B`**).
  - Single escaping `#'f1` in a loop (`(sink #'f1 i)`): `none`/`prepare` byte-identical (`909,080 B`, `+0 B`); `advanced` `100,754 -> 100,758 B` (`+4 B` for one hoisted constant entry eliminating per-iteration `SymbolCell` allocations).

| Fixture | `none` bytes (delta) | `prepare` bytes (delta) | `advanced` bytes (delta) | Ceilings (`none`/`prep`/`adv`) |
|---|---:|---:|---:|---:|
| `console-log-sum` | 907,724 (0) | 907,724 (0) | 151 (0) | 912,000 / 912,000 / 200 |
| `println-hi` | 907,611 (0) | 907,611 (0) | 6,100 (0) | 912,000 / 912,000 / 6,200 |
| `vector-printed` | 907,636 (0) | 907,636 (0) | 14,794 (0) | 912,000 / 912,000 / 14,900 |
| `map-printed` | 907,639 (0) | 907,639 (0) | 23,539 (0) | 912,000 / 912,000 / 23,700 |
| `seq-pipeline` | 907,955 (0) | 907,955 (0) | 52,068 (0) | 912,000 / 912,000 / 52,300 |
| `add` | 907,564 (0) | 907,564 (0) | 19 (0) | 912,000 / 912,000 / 100 |
| `rest-fn` | 907,892 (0) | 907,892 (0) | 18,488 (0) | 912,000 / 912,000 / 18,600 |
| `keyword-case` | 908,176 (0) | 908,176 (0) | 4,886 (0) | 912,000 / 912,000 / 5,000 |
| `record-protocol` | 908,473 (0) | 908,473 (0) | 6,715 (0) | 912,000 / 912,000 / 7,100 |
| `pure-defs` | 908,964 (0) | 908,886 (0) | 6,646 (0) | 913,000 / 913,000 / 7,000 |
| `keyword-lookups` | 908,638 (0) | 908,638 (0) | 68,231 (0) | 913,000 / 913,000 / 68,600 |
| `constant-literals` | 908,445 (0) | 908,445 (0) | 46,870 (0) | 912,000 / 912,000 / 47,200 |
| `constant-lookups` | 908,808 (0) | 908,808 (0) | 5,337 (0) | 913,000 / 913,000 / 5,400 |
| `three-records` | 910,482 (0) | 910,482 (0) | 6,708 (0) | 914,000 / 914,000 / 7,100 |
| `eight-records` | 918,599 (0) | 918,599 (0) | 49,638 (0) | 923,000 / 923,000 / 50,000 |
| `constant-keys` | 908,656 (0) | 908,656 (0) | 88,923 (0) | 913,000 / 913,000 / 89,300 |
| `event-maps` | 908,178 (0) | 908,178 (0) | 66,165 (0) | 912,000 / 912,000 / 66,500 |
| `vector-only` | 907,763 (0) | 907,763 (0) | 7,568 (0) | 912,000 / 912,000 / 7,600 |
| `keyword-only` | 907,731 (0) | 907,731 (0) | 4,819 (0) | 912,000 / 912,000 / 4,900 |
| `map-only` | 907,769 (0) | 907,769 (0) | 16,571 (0) | 912,000 / 912,000 / 16,700 |
| `atom-str` | 907,779 (0) | 907,779 (0) | 5,726 (0) | 912,000 / 912,000 / 5,800 |
| `set-only` | 907,800 (0) | 907,800 (0) | 9,638 (0) | 912,000 / 912,000 / 9,700 |
| `mapv-count` | 907,791 (0) | 907,791 (0) | 68,170 (0) | 912,000 / 912,000 / 68,600 |
| `raw-js` | 908,518 (0) | 908,518 (0) | 26 (0) | 912,000 / 912,000 / 100 |
| `multi-arity` | 910,332 (0) | 910,332 (0) | 312 (0) | 914,000 / 914,000 / 400 |
| `closed-params` | 910,018 (0) | 910,018 (0) | 18,886 (0) | 914,000 / 914,000 / 19,300 |
| `debug-logging` | 908,777 (0) | 908,777 (0) | 31 (0) | 913,000 / 913,000 / 100 |
| `local-arities` | 910,790 (0) | 910,790 (0) | 486 (0) | 915,000 / 915,000 / 500 |
| `callbacks` | 909,464 (0) | 909,464 (0) | 70,809 (0) | 913,000 / 913,000 / 71,400 |
| `protocol-params` | 910,741 (0) | 910,741 (0) | 80,202 (0) | 915,000 / 915,000 / 80,800 |
| `defmulti` | 908,289 (0) | 908,289 (0) | 20,473 (0) | 912,000 / 912,000 / 20,600 |
| `extended-classes` | 908,890 (0) | 908,890 (0) | 69,695 (0) | 913,000 / 913,000 / 71,000 |
| `features` | 926,532 (0) | 926,532 (0) | 150,028 (0) | 930,000 / 930,000 / 151,000 |
| `features-direct` | 925,723 (0) | 925,723 (0) | 149,638 (0) | 930,000 / 930,000 / 150,000 |
| `loadable-site` | 908,834 (0) | 908,704 (0) | 923 (0) | 913,000 / 913,000 / 1,000 |
| `direct-site` | 908,266 (0) | 908,266 (0) | 272 (0) | 912,000 / 912,000 / 300 |
| `cljs-test-require` | 999,291 (0) | 941,068 (0) | 165 (0) | 1,003,000 / 945,000 / 200 |
| `cljs-test-one` | 1,002,783 (0) | 959,819 (0) | 160,376 -> 160,371 (-5) | 1,007,000 / 964,000 / 160,900 |
| `cljs-pprint-only` | 1,383,277 (0) | 1,383,277 (0) | 197,310 (0) | 1,394,000 / 1,394,000 / 197,900 |
| `cljs-pprint-format` | 1,382,882 (0) | 1,382,882 (0) | 254,649 (0) | 1,394,000 / 1,394,000 / 255,300 |
| `cljs-math-basic` | 952,630 (0) | 914,785 (0) | 28,411 (0) | 957,000 / 919,000 / 29,000 |
| `cljs-math-require` | 952,486 (0) | 912,591 (0) | 156 (0) | 956,000 / 917,000 / 200 |
| `clojure-core-protocols` | 909,935 (0) | 909,935 (0) | 69,183 (0) | 914,000 / 914,000 / 69,600 |
| `clojure-datafy` | 912,105 (0) | 912,105 (0) | 84,561 (0) | 916,000 / 916,000 / 85,000 |
| `clojure-datafy-require` | 911,823 (0) | 911,223 (0) | 159 (0) | 916,000 / 915,000 / 200 |
| `clojure-zip` | 927,790 (0) | 914,847 (0) | 103,981 (0) | 932,000 / 919,000 / 104,500 |
| `clojure-data` | 948,538 (0) | 930,473 (0) | 132,446 (0) | 952,000 / 934,000 / 133,000 |
| `std-all-five` | 1,019,375 (0) | 949,796 (0) | 155,061 (0) | 1,023,000 / 954,000 / 155,700 |
| `seq-to-map-destructuring` | 908,890 (0) | 908,890 (0) | 57,730 (0) | 913,000 / 913,000 / 58,000 |
| `record-dissoc-with-into` | 910,275 (0) | 910,275 (0) | 128,352 (0) | 914,000 / 914,000 / 128,900 |
| `var-extend-only` | 908,278 (0) | 908,278 (0) | 5,277 (0) | 912,000 / 912,000 / 5,400 |
| `vary-meta-as-value` | 908,147 (0) | 908,147 (0) | 68,363 (0) | 912,000 / 912,000 / 68,900 |
| `vary-meta-many-sites` | 909,953 (0) | 909,953 (0) | 74,328 (0) | 914,000 / 914,000 / 74,900 |
| `vary-meta-dead-assoc-fn` | 909,372 (0) | 909,372 (0) | 78,665 (0) | 913,000 / 913,000 / 79,300 |
| `implements-with-meta-both-branches` | 908,404 (0) | 908,404 (0) | 65,944 (0) | 912,000 / 912,000 / 66,500 |
| `implements-with-meta-fn-param` | 908,716 (0) | 908,716 (0) | 78,742 (0) | 913,000 / 913,000 / 79,000 |
| `remove-2arity-list` | 907,868 (0) | 907,868 (0) | 23,420 (0) | 912,000 / 912,000 / 23,600 |
| `filter-2arity-list` | 907,868 (0) | 907,868 (0) | 23,295 (0) | 912,000 / 912,000 / 23,400 |
| `filter-both-arities` | 908,056 (0) | 908,056 (0) | 68,208 (0) | 912,000 / 912,000 / 69,000 |
| `filter-1arity-only` | 907,929 (0) | 907,929 (0) | 67,406 (0) | 912,000 / 912,000 / 68,000 |
| `filter-as-value` | 908,020 (0) | 908,020 (0) | 75,743 (0) | 912,000 / 912,000 / 77,000 |
| `disj-with-meta-all-types` | 910,873 (0) | 910,873 (0) | 188,843 (0) | 914,000 / 914,000 / 189,100 |
| `literal-var-direct` | 908,498 (0) | 908,498 (0) | 196 (0) | 912,000 / 912,000 / 200 |

### `var-call-cost.bb` timings including escaping `#'f` in a loop (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/var-call-cost.bb --base target/base-light-cljs --branch target/release/light-cljs --rounds 11 --levels none,advanced` (1-minute load average, unreserved: compile `3.33`, run `3.46 -> 3.41`, `25/25` identical checksums across base, branch, levels, modes, and rounds). Summary: **`0/150` rows non-overlapping slower**, **`6/150` rows non-overlapping faster** (all `6/6` `advanced` rows of the two escaping-Var loop cases `var-escape-call-1` and `var-escape-sym-hash`), and **`0/25` cases slower at `>= 1.02x` across all three orders**.

- **Escaping `#'f1` in a loop (`advanced`, all 6 rows non-overlapping faster):**
  - `var-escape-call-1` (`(escape-call #'f1 i)`, `N = 100,000`): `iso` `30.65 (28.89-34.70) -> 24.80 (23.07-28.84)` (**`0.809x`**, 1.24x faster), `mix-fwd` `31.32 (29.03-37.28) -> 24.60 (23.46-28.53)` (**`0.785x`**, 1.27x faster), `mix-rev` `30.37 (29.47-37.99) -> 23.54 (21.82-27.21)` (**`0.775x`**, 1.29x faster).
  - `var-escape-sym-hash` (`(escape-hash #'f1)`, `N = 100,000`): `iso` `78.01 (76.18-83.04) -> 21.07 (19.68-25.30)` (**`0.270x`**, 3.70x faster), `mix-fwd` `55.07 (53.52-58.37) -> 19.32 (18.76-22.32)` (**`0.351x`**, 2.85x faster), `mix-rev` `55.65 (54.13-62.90) -> 21.59 (20.14-24.86)` (**`0.388x`**, 2.58x faster).
- **Note on `none` `var-escape-sym-hash` (`1.026x` `iso`, `1.048x` `mix-fwd`, `1.017x` `mix-rev`):** all three orders overlap and are unreserved measurement noise, because `none` output is byte-identical between `master` `42fac574` and `4648df0d` (`+0 B`).

#### Every row at `1.02x` or more slower (`28/150` rows, all overlapping) with sign in all three orders

| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Overlap? | `iso` | `mix-fwd` | `mix-rev` |
|---|---|---|---:|---:|---:|---:|---|---|---|---|
| `none` | `iso` | `direct-variadic` | 500000 | 80.73 (77.47-87.26) | 83.54 (80.01-88.55) | 1.035x | overlap | 1.035x (slower) | 1.002x (slower) | 0.985x (faster) |
| `none` | `iso` | `deref-lit-1` | 10000 | 318.7 (308.5-382.6) | 330.1 (315.7-377.6) | 1.036x | overlap | 1.036x (slower) | 0.990x (faster) | 0.996x (faster) |
| `none` | `iso` | `var-lit-0` | 10000 | 294.2 (278.2-353.9) | 310.2 (284.7-352.8) | 1.054x | overlap | 1.054x (slower) | 0.982x (faster) | 1.016x (slower) |
| `none` | `iso` | `apply-var-held-3` | 200000 | 175.2 (165.9-194.2) | 184.2 (168.0-215.1) | 1.052x | overlap | 1.052x (slower) | 0.993x (faster) | 0.998x (faster) |
| `none` | `iso` | `var-escape-sym-hash` | 100000 | 217.3 (209.6-239.7) | 222.9 (214.6-257.8) | 1.026x | overlap | 1.026x (slower) | 1.048x (slower) | 1.017x (slower) |
| `none` | `mix-fwd` | `direct-2` | 2000000 | 39.19 (38.39-41.29) | 40.01 (38.50-42.72) | 1.021x | overlap | 1.001x (slower) | 1.021x (slower) | 1.019x (slower) |
| `none` | `mix-fwd` | `var-held-1` | 200000 | 43.23 (42.19-50.54) | 44.41 (42.54-46.85) | 1.027x | overlap | 0.981x (faster) | 1.027x (slower) | 1.015x (slower) |
| `none` | `mix-fwd` | `apply-var-lit-variadic` | 10000 | 331.5 (312.0-450.1) | 360.5 (320.8-402.0) | 1.087x | overlap | 1.009x (slower) | 1.087x (slower) | 1.016x (slower) |
| `none` | `mix-fwd` | `var-escape-sym-hash` | 100000 | 215.3 (206.3-232.5) | 225.8 (213.3-240.9) | 1.048x | overlap | 1.026x (slower) | 1.048x (slower) | 1.017x (slower) |
| `none` | `mix-rev` | `direct-1` | 2000000 | 40.58 (39.19-44.16) | 41.42 (38.50-43.42) | 1.021x | overlap | 1.001x (slower) | 0.996x (faster) | 1.021x (slower) |
| `none` | `mix-rev` | `direct-3` | 2000000 | 40.80 (39.87-44.62) | 41.95 (39.53-47.38) | 1.028x | overlap | 1.002x (slower) | 1.009x (slower) | 1.028x (slower) |
| `advanced` | `iso` | `direct-1` | 2000000 | 1.19 (1.14-1.35) | 1.26 (1.13-1.39) | 1.063x | overlap | 1.063x (slower) | 0.975x (faster) | 0.947x (faster) |
| `advanced` | `iso` | `var-held-2` | 200000 | 9.49 (8.89-10.63) | 10.03 (9.03-10.73) | 1.057x | overlap | 1.057x (slower) | 1.021x (slower) | 0.976x (faster) |
| `advanced` | `iso` | `var-lit-0` | 10000 | 7.64 (6.51-11.30) | 8.13 (6.17-10.96) | 1.064x | overlap | 1.064x (slower) | 0.942x (faster) | 0.988x (faster) |
| `advanced` | `iso` | `var-lit-variadic` | 10000 | 40.90 (38.00-46.98) | 43.41 (40.78-56.90) | 1.062x | overlap | 1.062x (slower) | 0.983x (faster) | 1.020x (slower) |
| `advanced` | `iso` | `apply-var-lit-3` | 10000 | 75.96 (72.12-105.3) | 77.95 (72.98-106.0) | 1.026x | overlap | 1.026x (slower) | 0.979x (faster) | 0.954x (faster) |
| `advanced` | `iso` | `apply-var-held-variadic` | 100000 | 74.09 (73.02-84.81) | 78.07 (71.55-89.87) | 1.054x | overlap | 1.054x (slower) | 1.017x (slower) | 1.004x (slower) |
| `advanced` | `iso` | `apply-var-lit-variadic` | 10000 | 81.45 (75.62-109.5) | 84.69 (75.14-101.5) | 1.040x | overlap | 1.040x (slower) | 0.959x (faster) | 0.991x (faster) |
| `advanced` | `mix-fwd` | `direct-0` | 2000000 | 0.55 (0.52-0.69) | 0.60 (0.52-0.66) | 1.099x | overlap | 0.963x (faster) | 1.099x (slower) | 0.946x (faster) |
| `advanced` | `mix-fwd` | `direct-variadic` | 500000 | 6.04 (5.65-7.71) | 6.20 (5.81-7.03) | 1.028x | overlap | 0.986x (faster) | 1.028x (slower) | 0.981x (faster) |
| `advanced` | `mix-fwd` | `var-held-2` | 200000 | 10.15 (9.76-12.43) | 10.36 (10.02-12.01) | 1.021x | overlap | 1.057x (slower) | 1.021x (slower) | 0.976x (faster) |
| `advanced` | `mix-fwd` | `deref-lit-1` | 10000 | 10.81 (9.94-13.92) | 11.47 (9.77-13.64) | 1.061x | overlap | 0.988x (faster) | 1.061x (slower) | 1.021x (slower) |
| `advanced` | `mix-fwd` | `var-lit-2` | 10000 | 10.03 (7.55-12.76) | 10.52 (8.32-15.66) | 1.049x | overlap | 0.952x (faster) | 1.049x (slower) | 1.050x (slower) |
| `advanced` | `mix-rev` | `deref-lit-1` | 10000 | 10.29 (8.75-11.65) | 10.51 (8.46-13.73) | 1.021x | overlap | 0.988x (faster) | 1.061x (slower) | 1.021x (slower) |
| `advanced` | `mix-rev` | `var-lit-2` | 10000 | 9.97 (9.26-11.09) | 10.47 (8.98-13.30) | 1.050x | overlap | 0.952x (faster) | 1.049x (slower) | 1.050x (slower) |
| `advanced` | `mix-rev` | `var-lit-3` | 10000 | 10.97 (8.89-13.83) | 11.32 (9.91-17.00) | 1.032x | overlap | 0.962x (faster) | 0.958x (faster) | 1.032x (slower) |
| `advanced` | `mix-rev` | `var-lit-variadic` | 10000 | 34.28 (31.98-42.74) | 34.98 (29.05-47.79) | 1.020x | overlap | 1.062x (slower) | 0.983x (faster) | 1.020x (slower) |
| `advanced` | `mix-rev` | `apply-direct-3` | 500000 | 16.96 (16.80-18.73) | 17.68 (16.66-20.13) | 1.042x | overlap | 1.009x (slower) | 0.997x (faster) | 1.042x (slower) |

#### Level `none` (unreserved, 11 alternated rounds vs. `42fac574`, load `3.46 -> 3.41`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) | Iso branch vs ref |
|---|---:|---:|---:|---:|---:|
| `direct-0` | 2000000 | `40.96 (38.55-44.17) -> 40.05 (38.28-44.21)` (0.978x) | `39.90 (38.22-42.91) -> 39.05 (38.25-41.47)` (0.979x) | `39.41 (38.29-42.87) -> 40.00 (38.18-43.15)` (1.015x) | 1.00x |
| `direct-1` | 2000000 | `39.51 (38.41-44.68) -> 39.53 (38.79-45.15)` (1.001x) | `40.27 (38.70-42.38) -> 40.09 (38.53-43.35)` (0.996x) | `40.58 (39.19-44.16) -> 41.42 (38.50-43.42)` (1.021x) | 1.00x |
| `direct-2` | 2000000 | `40.15 (38.63-43.43) -> 40.19 (38.51-42.98)` (1.001x) | `39.19 (38.39-41.29) -> 40.01 (38.50-42.72)` (1.021x) | `39.75 (38.59-43.78) -> 40.51 (38.30-44.23)` (1.019x) | 1.00x |
| `direct-3` | 2000000 | `40.69 (39.69-43.87) -> 40.78 (39.51-47.29)` (1.002x) | `40.94 (39.52-44.53) -> 41.29 (39.80-43.68)` (1.009x) | `40.80 (39.87-44.62) -> 41.95 (39.53-47.38)` (1.028x) | 1.00x |
| `direct-variadic` | 500000 | `80.73 (77.47-87.26) -> 83.54 (80.01-88.55)` (1.035x) | `79.91 (77.23-81.59) -> 80.10 (78.33-84.50)` (1.002x) | `82.96 (78.12-88.57) -> 81.72 (78.33-93.63)` (0.985x) | 1.00x |
| `var-held-0` | 200000 | `45.57 (42.96-52.29) -> 44.81 (43.20-56.70)` (0.983x) | `43.79 (41.96-48.75) -> 43.75 (42.60-44.59)` (0.999x) | `44.21 (41.98-48.52) -> 44.11 (41.97-48.26)` (0.998x) | 1.12x |
| `var-held-1` | 200000 | `45.11 (42.90-49.65) -> 44.24 (43.02-51.30)` (0.981x) | `43.23 (42.19-50.54) -> 44.41 (42.54-46.85)` (1.027x) | `43.79 (43.50-45.03) -> 44.43 (42.87-47.46)` (1.015x) | 1.12x |
| `var-held-2` | 200000 | `44.74 (43.77-51.13) -> 45.03 (43.27-46.92)` (1.007x) | `43.54 (42.71-49.45) -> 43.60 (43.07-45.77)` (1.001x) | `44.63 (41.98-51.65) -> 44.40 (42.80-51.09)` (0.995x) | 1.12x |
| `var-held-3` | 200000 | `45.29 (43.44-51.72) -> 45.57 (43.35-50.45)` (1.006x) | `45.44 (43.66-51.74) -> 45.03 (43.94-49.29)` (0.991x) | `44.86 (43.68-47.50) -> 45.45 (44.19-51.18)` (1.013x) | 1.12x |
| `var-held-variadic` | 100000 | `93.38 (86.67-104.1) -> 92.45 (87.21-122.9)` (0.990x) | `86.98 (84.01-101.5) -> 87.76 (83.09-89.31)` (1.009x) | `87.87 (84.03-100.3) -> 87.56 (85.69-105.3)` (0.996x) | 1.11x |
| `deref-held-1` | 500000 | `53.18 (51.34-58.70) -> 53.20 (51.24-56.75)` (1.000x) | `64.36 (62.46-72.80) -> 63.99 (61.93-72.46)` (0.994x) | `66.18 (62.84-71.90) -> 66.25 (62.62-73.61)` (1.001x) | 1.35x |
| `deref-lit-1` | 10000 | `318.7 (308.5-382.6) -> 330.1 (315.7-377.6)` (1.036x) | `288.8 (273.2-401.1) -> 285.9 (262.6-422.8)` (0.990x) | `230.1 (218.9-263.7) -> 229.2 (215.2-267.7)` (0.996x) | 8.35x |
| `var-lit-0` | 10000 | `294.2 (278.2-353.9) -> 310.2 (284.7-352.8)` (1.054x) | `197.0 (190.8-285.9) -> 193.5 (188.0-268.3)` (0.982x) | `173.3 (168.3-205.2) -> 176.0 (169.5-203.5)` (1.016x) | 7.74x |
| `var-lit-1` | 10000 | `312.2 (301.6-387.0) -> 309.4 (301.6-395.3)` (0.991x) | `223.4 (206.0-484.5) -> 212.7 (204.9-307.5)` (0.952x) | `212.6 (199.6-241.9) -> 213.9 (199.1-248.0)` (1.006x) | 7.83x |
| `var-lit-2` | 10000 | `317.6 (306.9-389.8) -> 319.1 (312.0-376.1)` (1.005x) | `229.9 (211.6-497.1) -> 229.3 (218.0-333.5)` (0.998x) | `229.6 (216.2-258.3) -> 222.7 (216.9-294.1)` (0.970x) | 7.94x |
| `var-lit-3` | 10000 | `330.9 (316.9-387.0) -> 335.6 (311.5-406.2)` (1.014x) | `256.9 (221.4-472.5) -> 230.9 (221.4-312.3)` (0.899x) | `235.3 (218.8-273.7) -> 229.7 (223.0-252.7)` (0.976x) | 8.23x |
| `var-lit-variadic` | 10000 | `394.6 (382.7-468.5) -> 390.9 (374.6-471.8)` (0.991x) | `320.4 (277.0-709.7) -> 290.5 (281.9-387.4)` (0.907x) | `286.6 (278.2-340.7) -> 282.9 (275.9-297.0)` (0.987x) | 4.68x |
| `apply-direct-3` | 500000 | `165.4 (152.2-181.3) -> 167.3 (158.5-185.7)` (1.011x) | `174.5 (158.8-186.8) -> 165.9 (160.4-179.4)` (0.951x) | `169.3 (164.9-173.7) -> 169.5 (160.4-184.0)` (1.001x) | 4.10x |
| `apply-var-held-3` | 200000 | `175.2 (165.9-194.2) -> 184.2 (168.0-215.1)` (1.052x) | `170.6 (166.1-187.0) -> 169.5 (163.9-183.8)` (0.993x) | `172.8 (164.7-188.7) -> 172.5 (165.2-188.3)` (0.998x) | 1.10x |
| `apply-var-lit-3` | 10000 | `498.6 (492.7-606.6) -> 500.7 (487.9-547.0)` (1.004x) | `374.8 (358.7-436.3) -> 376.1 (362.0-445.7)` (1.003x) | `401.0 (387.5-470.4) -> 404.9 (383.3-492.5)` (1.010x) | 2.99x |
| `apply-direct-variadic` | 300000 | `139.9 (133.8-148.7) -> 138.0 (134.5-149.5)` (0.987x) | `144.3 (139.9-153.4) -> 144.9 (140.0-155.3)` (1.005x) | `135.7 (130.9-150.9) -> 138.2 (131.8-161.1)` (1.019x) | 1.65x |
| `apply-var-held-variadic` | 100000 | `164.7 (159.2-186.5) -> 166.6 (159.3-186.6)` (1.011x) | `144.8 (141.0-162.6) -> 146.9 (141.9-161.7)` (1.015x) | `153.2 (148.3-171.9) -> 151.2 (147.2-161.2)` (0.987x) | 1.21x |
| `apply-var-lit-variadic` | 10000 | `523.1 (502.1-618.2) -> 527.8 (514.2-655.1)` (1.009x) | `331.5 (312.0-450.1) -> 360.5 (320.8-402.0)` (1.087x) | `447.8 (439.8-551.8) -> 455.0 (435.3-518.1)` (1.016x) | 3.82x |
| `var-escape-call-1` | 100000 | `144.7 (141.3-163.0) -> 144.4 (139.6-165.6)` (0.998x) | `142.7 (137.7-157.8) -> 144.7 (137.8-154.8)` (1.015x) | `142.8 (135.6-157.4) -> 142.4 (135.5-157.0)` (0.997x) | 3.65x |
| `var-escape-sym-hash` | 100000 | `217.3 (209.6-239.7) -> 222.9 (214.6-257.8)` (1.026x) | `215.3 (206.3-232.5) -> 225.8 (213.3-240.9)` (1.048x) | `191.6 (186.1-215.4) -> 194.8 (188.6-214.5)` (1.017x) | 5.64x |

#### Level `advanced` (unreserved, 11 alternated rounds vs. `42fac574`, load `3.46 -> 3.41`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) | Iso branch vs ref |
|---|---:|---:|---:|---:|---:|
| `direct-0` | 2000000 | `1.22 (1.12-1.37) -> 1.17 (1.13-1.25)` (0.963x) | `0.55 (0.52-0.69) -> 0.60 (0.52-0.66)` (1.099x) | `0.61 (0.57-0.70) -> 0.58 (0.56-0.72)` (0.946x) | 1.00x |
| `direct-1` | 2000000 | `1.19 (1.14-1.35) -> 1.26 (1.13-1.39)` (1.063x) | `0.71 (0.60-0.80) -> 0.69 (0.63-0.78)` (0.975x) | `0.64 (0.57-0.73) -> 0.60 (0.58-0.75)` (0.947x) | 1.00x |
| `direct-2` | 2000000 | `0.60 (0.56-0.69) -> 0.57 (0.54-0.68)` (0.949x) | `0.64 (0.56-0.83) -> 0.65 (0.59-0.74)` (1.017x) | `0.60 (0.56-0.74) -> 0.59 (0.54-0.72)` (0.988x) | 1.00x |
| `direct-3` | 2000000 | `0.58 (0.54-0.68) -> 0.58 (0.50-0.69)` (0.995x) | `0.62 (0.54-0.79) -> 0.61 (0.54-0.86)` (0.981x) | `0.62 (0.56-0.70) -> 0.63 (0.58-0.71)` (1.017x) | 1.00x |
| `direct-variadic` | 500000 | `5.47 (5.04-6.04) -> 5.39 (5.08-6.38)` (0.986x) | `6.04 (5.65-7.71) -> 6.20 (5.81-7.03)` (1.028x) | `5.96 (5.50-6.88) -> 5.85 (5.55-6.33)` (0.981x) | 1.00x |
| `var-held-0` | 200000 | `10.07 (8.27-12.05) -> 9.79 (8.47-11.98)` (0.972x) | `10.18 (9.21-12.39) -> 10.07 (9.47-10.93)` (0.989x) | `9.59 (9.15-10.56) -> 9.52 (9.12-10.73)` (0.992x) | 8.35x |
| `var-held-1` | 200000 | `9.47 (8.61-10.43) -> 8.99 (8.44-10.05)` (0.950x) | `9.84 (9.33-11.67) -> 9.91 (9.69-11.00)` (1.007x) | `9.77 (9.33-11.30) -> 9.81 (9.42-11.07)` (1.004x) | 7.13x |
| `var-held-2` | 200000 | `9.49 (8.89-10.63) -> 10.03 (9.03-10.73)` (1.057x) | `10.15 (9.76-12.43) -> 10.36 (10.02-12.01)` (1.021x) | `10.37 (9.95-11.97) -> 10.12 (9.82-11.73)` (0.976x) | 17.54x |
| `var-held-3` | 200000 | `9.22 (8.66-10.30) -> 9.25 (8.82-10.61)` (1.003x) | `9.98 (9.30-12.39) -> 10.04 (9.72-11.93)` (1.005x) | `9.99 (9.42-10.39) -> 10.09 (8.20-10.37)` (1.010x) | 16.02x |
| `var-held-variadic` | 100000 | `49.32 (46.30-54.44) -> 48.02 (46.01-51.01)` (0.974x) | `49.24 (45.80-59.82) -> 47.43 (44.98-53.47)` (0.963x) | `44.12 (42.85-47.97) -> 44.45 (41.07-50.22)` (1.008x) | 8.91x |
| `deref-held-1` | 500000 | `8.92 (8.54-9.46) -> 8.98 (8.57-9.90)` (1.006x) | `9.18 (8.84-11.40) -> 9.22 (8.75-10.65)` (1.004x) | `9.03 (8.72-9.43) -> 9.11 (8.81-10.03)` (1.010x) | 7.12x |
| `deref-lit-1` | 10000 | `7.52 (5.78-9.85) -> 7.43 (6.75-8.27)` (0.988x) | `10.81 (9.94-13.92) -> 11.47 (9.77-13.64)` (1.061x) | `10.29 (8.75-11.65) -> 10.51 (8.46-13.73)` (1.021x) | 5.90x |
| `var-lit-0` | 10000 | `7.64 (6.51-11.30) -> 8.13 (6.17-10.96)` (1.064x) | `9.90 (8.68-13.20) -> 9.33 (7.27-12.51)` (0.942x) | `10.66 (8.05-16.30) -> 10.54 (7.23-11.91)` (0.988x) | 6.93x |
| `var-lit-1` | 10000 | `7.57 (6.70-8.36) -> 7.32 (6.26-8.49)` (0.968x) | `10.29 (7.74-14.04) -> 10.11 (8.09-13.83)` (0.983x) | `10.46 (9.45-12.74) -> 10.59 (9.07-13.92)` (1.012x) | 5.81x |
| `var-lit-2` | 10000 | `7.35 (6.70-8.96) -> 7.00 (5.58-8.85)` (0.952x) | `10.03 (7.55-12.76) -> 10.52 (8.32-15.66)` (1.049x) | `9.97 (9.26-11.09) -> 10.47 (8.98-13.30)` (1.050x) | 12.24x |
| `var-lit-3` | 10000 | `7.31 (6.35-8.81) -> 7.03 (5.93-9.82)` (0.962x) | `9.91 (7.89-18.25) -> 9.50 (8.55-11.56)` (0.958x) | `10.97 (8.89-13.83) -> 11.32 (9.91-17.00)` (1.032x) | 12.18x |
| `var-lit-variadic` | 10000 | `40.90 (38.00-46.98) -> 43.41 (40.78-56.90)` (1.062x) | `36.48 (32.90-48.36) -> 35.84 (33.10-42.77)` (0.983x) | `34.28 (31.98-42.74) -> 34.98 (29.05-47.79)` (1.020x) | 8.05x |
| `apply-direct-3` | 500000 | `17.81 (17.25-19.53) -> 17.98 (17.54-20.50)` (1.009x) | `17.66 (17.15-18.44) -> 17.62 (17.10-17.91)` (0.997x) | `16.96 (16.80-18.73) -> 17.68 (16.66-20.13)` (1.042x) | 31.14x |
| `apply-var-held-3` | 200000 | `28.12 (27.16-31.99) -> 27.84 (27.40-31.40)` (0.990x) | `38.28 (37.34-41.07) -> 38.62 (36.42-40.15)` (1.009x) | `39.58 (38.00-43.91) -> 40.22 (37.88-43.67)` (1.016x) | 1.55x |
| `apply-var-lit-3` | 10000 | `75.96 (72.12-105.3) -> 77.95 (72.98-106.0)` (1.026x) | `29.18 (25.55-34.38) -> 28.56 (26.89-33.36)` (0.979x) | `63.05 (53.80-71.11) -> 60.13 (53.95-82.28)` (0.954x) | 4.34x |
| `apply-direct-variadic` | 300000 | `28.07 (27.81-31.48) -> 28.25 (27.56-32.66)` (1.006x) | `29.05 (28.34-29.83) -> 28.88 (28.38-33.31)` (0.994x) | `29.25 (28.31-33.91) -> 29.02 (28.15-32.44)` (0.992x) | 5.24x |
| `apply-var-held-variadic` | 100000 | `74.09 (73.02-84.81) -> 78.07 (71.55-89.87)` (1.054x) | `71.29 (68.53-77.51) -> 72.52 (69.20-83.28)` (1.017x) | `76.12 (74.57-94.49) -> 76.42 (74.44-86.62)` (1.004x) | 2.76x |
| `apply-var-lit-variadic` | 10000 | `81.45 (75.62-109.5) -> 84.69 (75.14-101.5)` (1.040x) | `39.57 (36.25-49.72) -> 37.94 (34.45-45.21)` (0.959x) | `78.64 (68.55-108.6) -> 77.96 (72.05-95.18)` (0.991x) | 3.00x |
| `var-escape-call-1` | 100000 | `30.65 (28.89-34.70) -> 24.80 (23.07-28.84)` (**0.809x**) | `31.32 (29.03-37.28) -> 24.60 (23.46-28.53)` (**0.785x**) | `30.37 (29.47-37.99) -> 23.54 (21.82-27.21)` (**0.775x**) | 19.68x |
| `var-escape-sym-hash` | 100000 | `78.01 (76.18-83.04) -> 21.07 (19.68-25.30)` (**0.270x**) | `55.07 (53.52-58.37) -> 19.32 (18.76-22.32)` (**0.351x**) | `55.65 (54.13-62.90) -> 21.59 (20.14-24.86)` (**0.388x**) | 16.72x |

- **Verdict:** Zero raw size growth (`0/63` ratchet fixtures grow raw at `none`, `prepare`, or `advanced`; `cljs-test-one` shrinks `-5 B` at `advanced`, `62/63` unchanged; zero ceilings raised), zero field-constness deoptimizations across 6 fixed-site probes, **`0/150` rows non-overlapping slower**, and **`6/150` rows non-overlapping faster** (every `advanced` row of `var-escape-call-1` `1.24x`–`1.29x` faster and `var-escape-sym-hash` `2.58x`–`3.70x` faster). All `28` rows with a median at `>= 1.02x` are overlapping noise on byte-identical `none` or unchanged non-escaping `advanced` loops, with zero cases slower at `>= 1.02x` across all three orders.

## Fast-path immutable Var deref and invocation via `constVar` (`light-cljs-1223`)

At `advanced` only (never dev builds, `none`, `prepare`, or demand-root sessions), `collect_const_vars` in `src/application.rs` marks escaping `ExprKind::Var` (`definition: true`) sites whose target is guaranteed immutable and already initialized before the Var expression can execute: no `set!`, `binding`, `with-redefs`, `defonce`, redefinition, `js*` hole, `^:dynamic`, dynamic/mutable core cell (`coreCells` or `Type::ANY` in `src/core_operations.tsv`), or dynamic `eval`/`Function`/`load-file`, and for program globals a sole top-level `def`/`deftype`/`defrecord`/`defprotocol` strictly before the Var's enclosing top-level form (or inside a non-calling `def` body's nested `fn`). Eligible sites emit `constVar(root, sym, meta)` (`src/emitter.rs`, `src/js_runtime.js`), setting `VarCell[varRoot]` in the constructor (`Symbol()` private slot, zero post-construction field writes) alongside `this[varVal] = () => root` for `(.-val v)` and cross-runtime fallback. `varDeref = t => t[varRoot] ?? t[varVal].call(null)` serves `varPrototype.call`, `varPrototype.isMacro`, arity-21 `apply`, `kindHooks.unwrapVar`, and `kindHooks.varDeref` (`VarCell.deref`, `effect: VarCell when: derefProtocol`), preserving strict `this === null` for called roots and custom `new Var(getter, ...)` getters, allowing non-Var `deref` programs to slice away `varVal`/`varRoot`, and keeping `Var.prototype` free of an inline `IDeref/-deref` slot.

Measured on fresh release V8 binaries built after `touch src/js_runtime.js build.rs`: baseline `master` `c529c342` (`target/bench/light-cljs-base-c529c342`, SHA-256 `55bf121ea77e3003`) and branch `c9d075ea` (`target/bench/light-cljs-branch-c9d075ea`, SHA-256 `94174e72338b09f5`). Embedded-runtime proof on `(ns t.p) (defn f [x] (+ x 1)) (def v #'f) (pr-str [(v 1) @v])`: `base` emits `none` `908,220 B` (`constVar=false`, `varDeref=false`, `Symbol.for("val$")=true`, `varKey=false`) and `advanced --pseudo-names` `323,129 B` (`rt$constVar(=false`, `definitionVar=true`); `branch` emits `none` `907,830 B` (`constVar=true`, `varDeref=true`, `Symbol.for("val$")=false`, `varKey=true`) and `advanced --pseudo-names` `322,287 B` (`rt$constVar(=true`, `varDeref=true`, `definitionVar=false`). Fixed-site zero-deopt check (`bb benchmarks/post-construction-writes.bb --check-deopts --light target/bench/light-cljs-branch-c9d075ea`): `PASS: 0 field-constness deoptimizations across 6 fixed-site probes`, plus a mixed `VarCell` (`constVar` + `definitionVar` + `new Var` + `with-meta`) `--trace-deopt` probe showing `0` field-constness deoptimizations at both `advanced --pseudo-names` and `advanced`. Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Rejected experiment: inline `IDeref/-deref` slot on `Var.prototype`

Installing an inline `cljs$core$IDeref$_deref$arity$1$LKEY` method directly on `Var.prototype` (checking `Object.prototype` override before calling `varDeref`) was tested and rejected: in a mixed `deref` workload (`atom`, `delay`, `volatile`, `reduced`, `constVar`, mutable `Var`), adding the slot makes `deref()`'s `slotFirst` property load polymorphic between present (on `Var.prototype`) and absent (on `Atom`/`Delay`/`Volatile`/`Reduced`). Earlier prototype testing saw 16–23% slowdowns on non-Var `deref` with no overall win; verified directly in an 11-round head-to-head ablation on `c9d075ea` (`advanced`, unreserved, 1-minute load `3.85 -> 3.86`), adding the inline slot caused non-overlapping regressions on `deref-atom` in `mix-rev` (`+16.0%`, `1.160x`) and `deref-var-mut` in `mix-fwd` (`+15.1%`, `1.151x`) as well as `deref-var-const` in `mix-fwd` (`+10.5%`, `1.105x`), while also growing raw code size:

| Case | Mixed fwd (`no-slot -> inline-slot`, ratio) | Mixed rev (`no-slot -> inline-slot`, ratio) |
|---|---:|---:|
| `deref-atom` | `1.43 (1.37-1.55) -> 1.45 (1.37-1.63)` (1.018x) | `8.78 (8.55-9.83) -> 10.19 (10.00-11.13)` (**1.160x**, non-overlap slower) |
| `deref-delay` | `3.25 (3.08-3.78) -> 3.25 (3.13-3.69)` (0.998x) | `6.18 (5.74-6.93) -> 5.85 (5.78-6.71)` (0.947x) |
| `deref-volatile` | `4.70 (4.33-4.92) -> 4.52 (4.05-4.90)` (0.962x) | `6.77 (6.56-7.67) -> 5.77 (5.50-6.63)` (0.853x) |
| `deref-reduced` | `7.84 (7.67-8.16) -> 7.76 (7.57-8.82)` (0.989x) | `6.35 (6.06-7.28) -> 4.61 (4.43-4.99)` (0.726x) |
| `deref-var-const` | `9.41 (8.90-10.58) -> 10.39 (10.18-12.07)` (1.105x) | `2.66 (2.49-3.11) -> 1.97 (1.81-2.67)` (0.740x) |
| `deref-var-mut` | `10.49 (10.33-12.16) -> 12.07 (11.85-13.86)` (**1.151x**, non-overlap slower) | `4.88 (4.70-5.09) -> 4.43 (4.28-5.07)` (0.909x) |

Keeping `Var.prototype` free of an inline `IDeref/-deref` slot and routing `derefProtocol` through `kindHooks.varDeref` eliminates these regressions completely (below: `0/60` non-overlapping slower in `deref-meta`, `0/342` overall).

### Output sizes — all 63 ratchet fixtures (`c9d075ea` vs. `master` `c529c342`)

- **0 of 63 grow raw** at `none`, `prepare`, or `advanced`, and **0 ceilings are raised** (`size_ratchet::emitted_sizes_stay_under_their_ceilings` passes `63/63`). The `val$/sym$/meta$/test$LKEY` -> `v$/s$/m$/t$` renames via `varKey` (plus `emptyList` in `definitionVar.meta`) offset the added `varRoot`/`varDeref`/`constVar`/`VarCell.deref` units so no fixture grows raw.
  - At `none` and `prepare`: **0 of 63 grow raw**; `c9d075ea` shrunk all `63/63` by **`-390 B`** raw (shown in the table below), and restoring the three explanatory comments in `src/js_runtime.js` (`VarCell`, `derefProtocol`, `Var.prototype`) in the review close-out commit brings the final `none`/`prepare` delta to **`-66 B`** raw (`+324 B` comments, still `0 of 63` growing; `advanced` strips comments so all `63/63` `advanced` byte counts and all runtime timings are unchanged).
  - At `advanced`: **0 of 63 grow raw**, `17/63` shrink **`-1 B` to `-93 B`** raw (`disj-with-meta-all-types` `188,843 -> 188,750` `-93 B`, `protocol-params` `-33 B`, `cljs-pprint-only` `-33 B`, `cljs-pprint-format` `-33 B`, `std-all-five` `-33 B`, `callbacks` `-32 B`, `record-dissoc-with-into` `-32 B`, `eight-records` `-31 B`, `clojure-datafy` `-31 B`, `vary-meta-dead-assoc-fn` `-31 B`, `atom-str` `-29 B`, `cljs-test-one` `-5 B`, plus five `-1 B` fixtures), and `46/63` are byte-identical (`+0 B`, including `var-extend-only` `5,277 B` and `literal-var-direct` `196 B`).

| Fixture | `none` bytes (delta) | `prepare` bytes (delta) | `advanced` bytes (delta) | Ceilings (`none`/`prep`/`adv`) |
|---|---:|---:|---:|---:|
| `console-log-sum` | 907,724 -> 907,334 (-390) | 907,724 -> 907,334 (-390) | 151 (0) | 912,000 / 912,000 / 200 |
| `println-hi` | 907,611 -> 907,221 (-390) | 907,611 -> 907,221 (-390) | 6,100 (0) | 912,000 / 912,000 / 6,200 |
| `vector-printed` | 907,636 -> 907,246 (-390) | 907,636 -> 907,246 (-390) | 14,794 (0) | 912,000 / 912,000 / 14,900 |
| `map-printed` | 907,639 -> 907,249 (-390) | 907,639 -> 907,249 (-390) | 23,539 (0) | 912,000 / 912,000 / 23,700 |
| `seq-pipeline` | 907,955 -> 907,565 (-390) | 907,955 -> 907,565 (-390) | 52,068 (0) | 912,000 / 912,000 / 52,300 |
| `add` | 907,564 -> 907,174 (-390) | 907,564 -> 907,174 (-390) | 19 (0) | 912,000 / 912,000 / 100 |
| `rest-fn` | 907,892 -> 907,502 (-390) | 907,892 -> 907,502 (-390) | 18,488 (0) | 912,000 / 912,000 / 18,600 |
| `keyword-case` | 908,176 -> 907,786 (-390) | 908,176 -> 907,786 (-390) | 4,886 (0) | 912,000 / 912,000 / 5,000 |
| `record-protocol` | 908,473 -> 908,083 (-390) | 908,473 -> 908,083 (-390) | 6,715 (0) | 912,000 / 912,000 / 7,100 |
| `pure-defs` | 908,964 -> 908,574 (-390) | 908,886 -> 908,496 (-390) | 6,646 (0) | 913,000 / 913,000 / 7,000 |
| `keyword-lookups` | 908,638 -> 908,248 (-390) | 908,638 -> 908,248 (-390) | 68,231 (0) | 913,000 / 913,000 / 68,600 |
| `constant-literals` | 908,445 -> 908,055 (-390) | 908,445 -> 908,055 (-390) | 46,870 (0) | 912,000 / 912,000 / 47,200 |
| `constant-lookups` | 908,808 -> 908,418 (-390) | 908,808 -> 908,418 (-390) | 5,337 (0) | 913,000 / 913,000 / 5,400 |
| `three-records` | 910,482 -> 910,092 (-390) | 910,482 -> 910,092 (-390) | 6,708 (0) | 914,000 / 914,000 / 7,100 |
| `eight-records` | 918,599 -> 918,209 (-390) | 918,599 -> 918,209 (-390) | 49,638 -> 49,607 (-31) | 923,000 / 923,000 / 50,000 |
| `constant-keys` | 908,656 -> 908,266 (-390) | 908,656 -> 908,266 (-390) | 88,923 (0) | 913,000 / 913,000 / 89,300 |
| `event-maps` | 908,178 -> 907,788 (-390) | 908,178 -> 907,788 (-390) | 66,165 (0) | 912,000 / 912,000 / 66,500 |
| `vector-only` | 907,763 -> 907,373 (-390) | 907,763 -> 907,373 (-390) | 7,568 (0) | 912,000 / 912,000 / 7,600 |
| `keyword-only` | 907,731 -> 907,341 (-390) | 907,731 -> 907,341 (-390) | 4,819 (0) | 912,000 / 912,000 / 4,900 |
| `map-only` | 907,769 -> 907,379 (-390) | 907,769 -> 907,379 (-390) | 16,571 (0) | 912,000 / 912,000 / 16,700 |
| `atom-str` | 907,779 -> 907,389 (-390) | 907,779 -> 907,389 (-390) | 5,726 -> 5,697 (-29) | 912,000 / 912,000 / 5,800 |
| `set-only` | 907,800 -> 907,410 (-390) | 907,800 -> 907,410 (-390) | 9,638 (0) | 912,000 / 912,000 / 9,700 |
| `mapv-count` | 907,791 -> 907,401 (-390) | 907,791 -> 907,401 (-390) | 68,170 (0) | 912,000 / 912,000 / 68,600 |
| `raw-js` | 908,518 -> 908,128 (-390) | 908,518 -> 908,128 (-390) | 26 (0) | 912,000 / 912,000 / 100 |
| `multi-arity` | 910,332 -> 909,942 (-390) | 910,332 -> 909,942 (-390) | 312 (0) | 914,000 / 914,000 / 400 |
| `closed-params` | 910,018 -> 909,628 (-390) | 910,018 -> 909,628 (-390) | 18,886 (0) | 914,000 / 914,000 / 19,300 |
| `debug-logging` | 908,777 -> 908,387 (-390) | 908,777 -> 908,387 (-390) | 31 (0) | 913,000 / 913,000 / 100 |
| `local-arities` | 910,790 -> 910,400 (-390) | 910,790 -> 910,400 (-390) | 486 (0) | 915,000 / 915,000 / 500 |
| `callbacks` | 909,464 -> 909,074 (-390) | 909,464 -> 909,074 (-390) | 70,809 -> 70,777 (-32) | 913,000 / 913,000 / 71,400 |
| `protocol-params` | 910,741 -> 910,351 (-390) | 910,741 -> 910,351 (-390) | 80,202 -> 80,169 (-33) | 915,000 / 915,000 / 80,800 |
| `defmulti` | 908,289 -> 907,899 (-390) | 908,289 -> 907,899 (-390) | 20,473 (0) | 912,000 / 912,000 / 20,600 |
| `extended-classes` | 908,890 -> 908,500 (-390) | 908,890 -> 908,500 (-390) | 69,695 -> 69,694 (-1) | 913,000 / 913,000 / 71,000 |
| `features` | 926,532 -> 926,142 (-390) | 926,532 -> 926,142 (-390) | 150,028 -> 150,027 (-1) | 930,000 / 930,000 / 151,000 |
| `features-direct` | 925,723 -> 925,333 (-390) | 925,723 -> 925,333 (-390) | 149,638 -> 149,637 (-1) | 930,000 / 930,000 / 150,000 |
| `loadable-site` | 908,834 -> 908,444 (-390) | 908,704 -> 908,314 (-390) | 923 (0) | 913,000 / 913,000 / 1,000 |
| `direct-site` | 908,266 -> 907,876 (-390) | 908,266 -> 907,876 (-390) | 272 (0) | 912,000 / 912,000 / 300 |
| `cljs-test-require` | 999,291 -> 998,901 (-390) | 941,068 -> 940,678 (-390) | 165 (0) | 1,003,000 / 945,000 / 200 |
| `cljs-test-one` | 1,002,783 -> 1,002,393 (-390) | 959,819 -> 959,429 (-390) | 160,371 -> 160,366 (-5) | 1,007,000 / 964,000 / 160,900 |
| `cljs-pprint-only` | 1,383,277 -> 1,382,887 (-390) | 1,383,277 -> 1,382,887 (-390) | 197,310 -> 197,277 (-33) | 1,394,000 / 1,394,000 / 197,900 |
| `cljs-pprint-format` | 1,382,882 -> 1,382,492 (-390) | 1,382,882 -> 1,382,492 (-390) | 254,649 -> 254,616 (-33) | 1,394,000 / 1,394,000 / 255,300 |
| `cljs-math-basic` | 952,630 -> 952,240 (-390) | 914,785 -> 914,395 (-390) | 28,411 (0) | 957,000 / 919,000 / 29,000 |
| `cljs-math-require` | 952,486 -> 952,096 (-390) | 912,591 -> 912,201 (-390) | 156 (0) | 956,000 / 917,000 / 200 |
| `clojure-core-protocols` | 909,935 -> 909,545 (-390) | 909,935 -> 909,545 (-390) | 69,183 (0) | 914,000 / 914,000 / 69,600 |
| `clojure-datafy` | 912,105 -> 911,715 (-390) | 912,105 -> 911,715 (-390) | 84,561 -> 84,530 (-31) | 916,000 / 916,000 / 85,000 |
| `clojure-datafy-require` | 911,823 -> 911,433 (-390) | 911,223 -> 910,833 (-390) | 159 (0) | 916,000 / 915,000 / 200 |
| `clojure-zip` | 927,790 -> 927,400 (-390) | 914,847 -> 914,457 (-390) | 103,981 -> 103,980 (-1) | 932,000 / 919,000 / 104,500 |
| `clojure-data` | 948,538 -> 948,148 (-390) | 930,473 -> 930,083 (-390) | 132,446 -> 132,445 (-1) | 952,000 / 934,000 / 133,000 |
| `std-all-five` | 1,019,375 -> 1,018,985 (-390) | 949,796 -> 949,406 (-390) | 155,061 -> 155,028 (-33) | 1,023,000 / 954,000 / 155,700 |
| `seq-to-map-destructuring` | 908,890 -> 908,500 (-390) | 908,890 -> 908,500 (-390) | 57,730 (0) | 913,000 / 913,000 / 58,000 |
| `record-dissoc-with-into` | 910,275 -> 909,885 (-390) | 910,275 -> 909,885 (-390) | 128,352 -> 128,320 (-32) | 914,000 / 914,000 / 128,900 |
| `var-extend-only` | 908,278 -> 907,888 (-390) | 908,278 -> 907,888 (-390) | 5,277 (0) | 912,000 / 912,000 / 5,400 |
| `vary-meta-as-value` | 908,147 -> 907,757 (-390) | 908,147 -> 907,757 (-390) | 68,363 (0) | 912,000 / 912,000 / 68,900 |
| `vary-meta-many-sites` | 909,953 -> 909,563 (-390) | 909,953 -> 909,563 (-390) | 74,328 (0) | 914,000 / 914,000 / 74,900 |
| `vary-meta-dead-assoc-fn` | 909,372 -> 908,982 (-390) | 909,372 -> 908,982 (-390) | 78,665 -> 78,634 (-31) | 913,000 / 913,000 / 79,300 |
| `implements-with-meta-both-branches` | 908,404 -> 908,014 (-390) | 908,404 -> 908,014 (-390) | 65,944 (0) | 912,000 / 912,000 / 66,500 |
| `implements-with-meta-fn-param` | 908,716 -> 908,326 (-390) | 908,716 -> 908,326 (-390) | 78,742 (0) | 913,000 / 913,000 / 79,000 |
| `remove-2arity-list` | 907,868 -> 907,478 (-390) | 907,868 -> 907,478 (-390) | 23,420 (0) | 912,000 / 912,000 / 23,600 |
| `filter-2arity-list` | 907,868 -> 907,478 (-390) | 907,868 -> 907,478 (-390) | 23,295 (0) | 912,000 / 912,000 / 23,400 |
| `filter-both-arities` | 908,056 -> 907,666 (-390) | 908,056 -> 907,666 (-390) | 68,208 (0) | 912,000 / 912,000 / 69,000 |
| `filter-1arity-only` | 907,929 -> 907,539 (-390) | 907,929 -> 907,539 (-390) | 67,406 (0) | 912,000 / 912,000 / 68,000 |
| `filter-as-value` | 908,020 -> 907,630 (-390) | 908,020 -> 907,630 (-390) | 75,743 (0) | 912,000 / 912,000 / 77,000 |
| `disj-with-meta-all-types` | 910,873 -> 910,483 (-390) | 910,873 -> 910,483 (-390) | 188,843 -> 188,750 (-93) | 914,000 / 914,000 / 189,100 |
| `literal-var-direct` | 908,498 -> 908,108 (-390) | 908,498 -> 908,108 (-390) | 196 (0) | 912,000 / 912,000 / 200 |

### `var-call-cost.bb` timings (unreserved, 11 alternated rounds vs. `master` `c529c342`)

Run command: `bb benchmarks/var-call-cost.bb --base target/bench/light-cljs-base-c529c342 --branch target/bench/light-cljs-branch-c9d075ea --rounds 11` (1-minute load average, unreserved: compile `3.05`, run `2.88 -> 3.08`, `25/25` identical checksums across base, branch, levels, modes, and rounds). Summary: **`0/150` rows non-overlapping slower**, **`15/150` rows non-overlapping faster** (all `15/15` `advanced` rows of `var-held-0..3` and `deref-held-1`: `var-held-0..3` `1.63x`–`1.90x` faster, `0.527x`–`0.612x`; `deref-held-1` `1.70x`–`1.79x` faster, `0.560x`–`0.589x`), and **`0/25` cases slower at `>= 1.02x` across all three orders**. Note on `advanced` `apply-var-lit-variadic` (`1.088x` `iso`, `1.019x` `mix-fwd`, `1.061x` `mix-rev` — slower in every order, all overlapping, just under the three-order `>= 1.02x` threshold): at `advanced`, `light-cljs-1228` lowers `(apply #'fv i t3)` directly to `apply(fv, i, t3)` with no `VarCell`, `constVar`, or `varDeref` emitted on its path (so the isolated output executes no changed code).

#### Every `var-call-cost.bb` row at `1.02x` or more slower
| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Overlap? | `iso` | `mix-fwd` | `mix-rev` |
|---|---|---|---:|---:|---:|---:|---|---|---|---|
| `none` | `iso` | `direct-variadic` | 500000 | 79.20 (78.19-85.78) | 81.41 (78.12-85.13) | 1.028x | overlap | 1.028x (slower) | 1.010x (slower) | 1.005x (slower) |
| `none` | `iso` | `var-held-3` | 200000 | 43.67 (43.40-44.92) | 45.28 (43.06-51.10) | 1.037x | overlap | 1.037x (slower) | 1.013x (slower) | 0.997x (faster) |
| `none` | `mix-fwd` | `var-held-0` | 200000 | 43.97 (42.42-48.95) | 45.53 (43.45-46.67) | 1.036x | overlap | 0.992x (faster) | 1.036x (slower) | 1.001x (slower) |
| `none` | `mix-fwd` | `var-held-2` | 200000 | 43.24 (42.14-50.56) | 44.72 (42.58-48.30) | 1.034x | overlap | 1.012x (slower) | 1.034x (slower) | 0.990x (faster) |
| `none` | `mix-fwd` | `var-lit-1` | 10000 | 214.3 (205.7-249.7) | 220.8 (215.5-262.3) | 1.031x | overlap | 1.006x (slower) | 1.031x (slower) | 0.965x (faster) |
| `none` | `mix-fwd` | `var-lit-variadic` | 10000 | 289.6 (285.0-334.8) | 296.3 (283.0-362.8) | 1.023x | overlap | 1.009x (slower) | 1.023x (slower) | 1.020x (slower) |
| `none` | `mix-fwd` | `var-escape-sym-hash` | 100000 | 208.8 (206.1-237.8) | 214.7 (206.6-236.2) | 1.028x | overlap | 1.002x (slower) | 1.028x (slower) | 0.981x (faster) |
| `none` | `mix-rev` | `deref-held-1` | 500000 | 64.84 (63.28-71.57) | 66.34 (64.84-71.57) | 1.023x | overlap | 1.018x (slower) | 0.990x (faster) | 1.023x (slower) |
| `none` | `mix-rev` | `deref-lit-1` | 10000 | 225.0 (207.4-267.4) | 237.3 (219.7-271.0) | 1.055x | overlap | 0.990x (faster) | 0.997x (faster) | 1.055x (slower) |
| `none` | `mix-rev` | `var-lit-0` | 10000 | 172.1 (162.2-202.1) | 185.9 (171.1-221.3) | 1.081x | overlap | 1.018x (slower) | 0.994x (faster) | 1.081x (slower) |
| `none` | `mix-rev` | `var-lit-3` | 10000 | 231.4 (220.8-268.3) | 239.0 (211.3-265.9) | 1.033x | overlap | 1.012x (slower) | 0.977x (faster) | 1.033x (slower) |
| `none` | `mix-rev` | `var-lit-variadic` | 10000 | 285.4 (278.8-323.1) | 291.2 (276.9-337.0) | 1.020x | overlap | 1.009x (slower) | 1.023x (slower) | 1.020x (slower) |
| `none` | `mix-rev` | `apply-var-held-variadic` | 100000 | 150.4 (146.3-156.7) | 155.9 (148.0-171.4) | 1.037x | overlap | 1.005x (slower) | 0.984x (faster) | 1.037x (slower) |
| `advanced` | `iso` | `direct-0` | 2000000 | 1.15 (1.10-1.39) | 1.22 (1.10-1.39) | 1.058x | overlap | 1.058x (slower) | 0.971x (faster) | 0.998x (faster) |
| `advanced` | `iso` | `var-lit-0` | 10000 | 7.00 (6.69-8.06) | 7.31 (6.84-8.08) | 1.044x | overlap | 1.044x (slower) | 1.061x (slower) | 0.999x (faster) |
| `advanced` | `iso` | `var-lit-2` | 10000 | 6.90 (6.53-7.92) | 7.13 (6.72-12.83) | 1.033x | overlap | 1.033x (slower) | 0.926x (faster) | 0.926x (faster) |
| `advanced` | `iso` | `apply-var-lit-variadic` | 10000 | 79.27 (75.61-103.5) | 86.28 (77.48-112.9) | 1.088x | overlap | 1.088x (slower) | 1.019x (slower) | 1.061x (slower) |
| `advanced` | `mix-fwd` | `direct-3` | 2000000 | 0.57 (0.55-0.67) | 0.60 (0.56-0.69) | 1.049x | overlap | 1.001x (slower) | 1.049x (slower) | 0.998x (faster) |
| `advanced` | `mix-fwd` | `deref-lit-1` | 10000 | 10.44 (9.71-17.52) | 10.85 (9.65-14.11) | 1.039x | overlap | 0.990x (faster) | 1.039x (slower) | 0.959x (faster) |
| `advanced` | `mix-fwd` | `var-lit-0` | 10000 | 9.97 (8.05-17.05) | 10.58 (7.77-15.61) | 1.061x | overlap | 1.044x (slower) | 1.061x (slower) | 0.999x (faster) |
| `advanced` | `mix-fwd` | `var-lit-1` | 10000 | 9.82 (7.95-16.70) | 10.66 (8.95-27.15) | 1.086x | overlap | 0.960x (faster) | 1.086x (slower) | 0.826x (faster) |
| `advanced` | `mix-fwd` | `var-lit-3` | 10000 | 10.30 (9.26-14.25) | 10.97 (8.60-12.06) | 1.066x | overlap | 0.959x (faster) | 1.066x (slower) | 0.967x (faster) |
| `advanced` | `mix-fwd` | `var-lit-variadic` | 10000 | 34.70 (32.00-51.18) | 38.95 (32.14-44.61) | 1.122x | overlap | 0.911x (faster) | 1.122x (slower) | 0.919x (faster) |
| `advanced` | `mix-fwd` | `var-escape-sym-hash` | 100000 | 19.81 (18.57-24.05) | 20.21 (19.27-23.47) | 1.020x | overlap | 0.993x (faster) | 1.020x (slower) | 0.967x (faster) |
| `advanced` | `mix-rev` | `direct-1` | 2000000 | 0.59 (0.56-0.72) | 0.60 (0.56-0.65) | 1.027x | overlap | 1.001x (slower) | 0.989x (faster) | 1.027x (slower) |
| `advanced` | `mix-rev` | `apply-var-lit-variadic` | 10000 | 78.17 (69.97-106.0) | 82.92 (70.45-112.7) | 1.061x | overlap | 1.088x (slower) | 1.019x (slower) | 1.061x (slower) |

#### Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) | Iso branch vs ref |
|---|---:|---:|---:|---:|---:|
| `direct-0` | 2000000 | `39.02 (38.52-43.70) -> 39.41 (38.15-41.24)` (1.010x) | `39.68 (38.41-47.59) -> 40.06 (38.53-42.63)` (1.010x) | `38.76 (38.18-42.28) -> 38.57 (38.17-42.57)` (0.995x) | 1.00x |
| `direct-1` | 2000000 | `40.03 (38.50-45.08) -> 39.25 (38.35-42.49)` (0.981x) | `40.77 (38.56-43.77) -> 40.00 (38.44-41.65)` (0.981x) | `38.67 (38.46-42.06) -> 39.15 (38.53-42.03)` (1.012x) | 1.00x |
| `direct-2` | 2000000 | `40.40 (38.52-43.87) -> 39.80 (38.35-43.71)` (0.985x) | `40.09 (38.53-42.60) -> 39.85 (38.65-43.64)` (0.994x) | `38.83 (38.51-43.17) -> 39.00 (37.97-42.73)` (1.004x) | 1.00x |
| `direct-3` | 2000000 | `41.39 (39.86-44.55) -> 40.29 (39.92-43.94)` (0.973x) | `41.00 (39.62-43.48) -> 41.43 (39.59-44.60)` (1.011x) | `40.45 (39.44-44.06) -> 39.81 (39.54-44.95)` (0.984x) | 1.00x |
| `direct-variadic` | 500000 | `79.20 (78.19-85.78) -> 81.41 (78.12-85.13)` (1.028x) | `80.93 (77.07-91.85) -> 81.70 (78.59-90.48)` (1.010x) | `79.29 (77.54-88.53) -> 79.67 (76.84-82.86)` (1.005x) | 1.00x |
| `var-held-0` | 200000 | `44.42 (42.73-54.51) -> 44.06 (42.94-50.09)` (0.992x) | `43.97 (42.42-48.95) -> 45.53 (43.45-46.67)` (1.036x) | `42.91 (42.32-47.52) -> 42.95 (42.08-50.98)` (1.001x) | 1.12x |
| `var-held-1` | 200000 | `44.51 (42.19-48.99) -> 43.84 (42.80-50.83)` (0.985x) | `44.00 (41.84-50.21) -> 44.63 (43.40-47.12)` (1.014x) | `43.51 (42.59-49.89) -> 44.09 (42.56-49.43)` (1.013x) | 1.12x |
| `var-held-2` | 200000 | `43.87 (41.88-49.92) -> 44.39 (42.30-49.79)` (1.012x) | `43.24 (42.14-50.56) -> 44.72 (42.58-48.30)` (1.034x) | `44.12 (43.13-50.41) -> 43.70 (42.72-47.65)` (0.990x) | 1.12x |
| `var-held-3` | 200000 | `43.67 (43.40-44.92) -> 45.28 (43.06-51.10)` (1.037x) | `45.13 (44.87-52.04) -> 45.74 (42.73-46.90)` (1.013x) | `44.66 (43.43-50.89) -> 44.51 (43.85-47.86)` (0.997x) | 1.12x |
| `var-held-variadic` | 100000 | `90.13 (85.05-103.1) -> 89.60 (87.05-101.8)` (0.994x) | `87.28 (82.68-101.7) -> 87.11 (83.41-92.09)` (0.998x) | `86.51 (85.14-88.33) -> 86.46 (83.43-91.20)` (0.999x) | 1.10x |
| `deref-held-1` | 500000 | `53.24 (51.27-59.61) -> 54.22 (51.49-61.90)` (1.018x) | `64.08 (62.63-69.90) -> 63.43 (62.80-68.49)` (0.990x) | `64.84 (63.28-71.57) -> 66.34 (64.84-71.57)` (1.023x) | 1.38x |
| `deref-lit-1` | 10000 | `314.8 (306.2-417.6) -> 311.6 (305.2-379.1)` (0.990x) | `280.0 (273.5-344.1) -> 279.1 (265.4-347.0)` (0.997x) | `225.0 (207.4-267.4) -> 237.3 (219.7-271.0)` (1.055x) | 7.94x |
| `var-lit-0` | 10000 | `292.5 (281.4-321.9) -> 297.7 (283.6-346.6)` (1.018x) | `194.8 (186.6-233.6) -> 193.6 (175.2-224.4)` (0.994x) | `172.1 (162.2-202.1) -> 185.9 (171.1-221.3)` (1.081x) | 7.55x |
| `var-lit-1` | 10000 | `307.0 (299.4-367.1) -> 308.9 (302.5-356.0)` (1.006x) | `214.3 (205.7-249.7) -> 220.8 (215.5-262.3)` (1.031x) | `218.4 (205.5-236.5) -> 210.7 (202.3-239.4)` (0.965x) | 7.87x |
| `var-lit-2` | 10000 | `318.2 (304.5-375.5) -> 320.3 (309.5-387.3)` (1.007x) | `231.9 (212.0-260.3) -> 216.9 (208.2-269.2)` (0.935x) | `224.3 (214.7-266.8) -> 221.1 (211.8-272.7)` (0.986x) | 8.05x |
| `var-lit-3` | 10000 | `331.4 (320.9-385.9) -> 335.2 (323.8-452.7)` (1.012x) | `228.0 (216.8-268.3) -> 222.7 (212.3-269.5)` (0.977x) | `231.4 (220.8-268.3) -> 239.0 (211.3-265.9)` (1.033x) | 8.32x |
| `var-lit-variadic` | 10000 | `389.5 (375.4-472.4) -> 393.0 (376.6-476.1)` (1.009x) | `289.6 (285.0-334.8) -> 296.3 (283.0-362.8)` (1.023x) | `285.4 (278.8-323.1) -> 291.2 (276.9-337.0)` (1.020x) | 4.83x |
| `apply-direct-3` | 500000 | `161.6 (156.9-171.5) -> 163.7 (157.8-174.7)` (1.013x) | `165.2 (161.5-174.9) -> 164.5 (160.1-192.4)` (0.996x) | `165.7 (161.2-178.2) -> 167.4 (161.8-175.1)` (1.010x) | 4.06x |
| `apply-var-held-3` | 200000 | `171.6 (169.2-189.2) -> 170.4 (166.1-191.5)` (0.993x) | `170.0 (167.8-186.9) -> 165.6 (161.9-190.1)` (0.974x) | `169.9 (165.7-204.9) -> 170.2 (165.3-195.3)` (1.002x) | 1.04x |
| `apply-var-lit-3` | 10000 | `503.5 (491.2-579.4) -> 503.3 (484.5-621.6)` (1.000x) | `369.4 (357.9-463.8) -> 362.7 (356.7-450.8)` (0.982x) | `394.6 (389.1-548.5) -> 393.9 (375.2-461.3)` (0.998x) | 3.07x |
| `apply-direct-variadic` | 300000 | `137.1 (134.9-159.1) -> 137.2 (132.3-151.3)` (1.000x) | `142.7 (140.2-160.9) -> 142.5 (139.8-160.1)` (0.999x) | `134.5 (129.0-152.0) -> 135.9 (130.6-157.4)` (1.011x) | 1.68x |
| `apply-var-held-variadic` | 100000 | `163.6 (158.2-182.7) -> 164.3 (159.1-186.3)` (1.005x) | `145.4 (138.9-165.1) -> 143.1 (138.6-162.6)` (0.984x) | `150.4 (146.3-156.7) -> 155.9 (148.0-171.4)` (1.037x) | 1.20x |
| `apply-var-lit-variadic` | 10000 | `519.4 (507.8-843.7) -> 526.0 (511.4-681.6)` (1.013x) | `327.5 (312.8-392.1) -> 330.5 (325.1-398.3)` (1.009x) | `446.9 (422.0-517.2) -> 448.5 (421.9-529.0)` (1.004x) | 3.83x |
| `var-escape-call-1` | 100000 | `143.6 (137.9-164.9) -> 144.0 (139.8-152.2)` (1.002x) | `140.8 (134.9-166.4) -> 141.1 (136.3-163.0)` (1.002x) | `141.3 (135.3-160.0) -> 138.3 (135.2-152.5)` (0.979x) | 3.67x |
| `var-escape-sym-hash` | 100000 | `214.6 (210.3-251.5) -> 215.1 (208.9-235.2)` (1.002x) | `208.8 (206.1-237.8) -> 214.7 (206.6-236.2)` (1.028x) | `191.6 (188.7-217.8) -> 188.0 (181.7-220.9)` (0.981x) | 5.48x |

#### Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) | Iso branch vs ref |
|---|---:|---:|---:|---:|---:|
| `direct-0` | 2000000 | `1.15 (1.10-1.39) -> 1.22 (1.10-1.39)` (1.058x) | `0.56 (0.51-0.63) -> 0.54 (0.52-0.62)` (0.971x) | `0.58 (0.55-0.65) -> 0.58 (0.55-0.69)` (0.998x) | 1.00x |
| `direct-1` | 2000000 | `1.15 (1.09-1.35) -> 1.15 (1.09-1.40)` (1.001x) | `0.63 (0.59-0.72) -> 0.62 (0.60-0.75)` (0.989x) | `0.59 (0.56-0.72) -> 0.60 (0.56-0.65)` (1.027x) | 1.00x |
| `direct-2` | 2000000 | `0.55 (0.54-0.72) -> 0.56 (0.55-0.63)` (1.018x) | `0.59 (0.55-0.65) -> 0.59 (0.56-0.75)` (1.007x) | `0.57 (0.54-0.70) -> 0.57 (0.55-0.64)` (0.992x) | 1.00x |
| `direct-3` | 2000000 | `0.56 (0.50-0.74) -> 0.56 (0.51-0.68)` (1.001x) | `0.57 (0.55-0.67) -> 0.60 (0.56-0.69)` (1.049x) | `0.58 (0.56-0.69) -> 0.58 (0.56-0.64)` (0.998x) | 1.00x |
| `direct-variadic` | 500000 | `5.27 (5.06-5.62) -> 5.26 (5.07-6.53)` (0.999x) | `5.98 (5.79-6.89) -> 6.05 (5.75-7.38)` (1.012x) | `5.79 (5.55-6.48) -> 5.69 (5.54-6.43)` (0.983x) | 1.00x |
| `var-held-0` | 200000 | `9.73 (8.27-10.16) -> 5.56 (4.22-7.04)` (**0.572x**) | `9.63 (9.47-10.14) -> 5.89 (5.60-7.54)` (**0.612x**) | `9.28 (8.75-10.44) -> 5.44 (5.13-5.64)` (**0.587x**) | 4.56x |
| `var-held-1` | 200000 | `8.76 (8.02-10.25) -> 4.78 (4.35-5.66)` (**0.546x**) | `9.53 (9.08-9.97) -> 5.51 (5.08-6.43)` (**0.578x**) | `9.68 (9.19-11.19) -> 5.32 (5.18-5.78)` (**0.550x**) | 4.16x |
| `var-held-2` | 200000 | `9.24 (8.81-9.89) -> 4.87 (4.62-5.96)` (**0.527x**) | `10.06 (9.41-10.45) -> 5.78 (5.41-6.70)` (**0.574x**) | `9.95 (9.53-11.65) -> 5.86 (5.45-6.51)` (**0.589x**) | 8.71x |
| `var-held-3` | 200000 | `8.86 (8.60-11.02) -> 4.74 (4.33-5.64)` (**0.534x**) | `9.73 (9.24-11.48) -> 5.71 (5.28-6.98)` (**0.587x**) | `9.94 (8.01-10.91) -> 5.75 (5.49-6.40)` (**0.578x**) | 8.43x |
| `var-held-variadic` | 100000 | `47.34 (46.38-54.87) -> 45.34 (43.41-51.31)` (0.958x) | `47.12 (46.09-63.15) -> 44.50 (42.14-48.97)` (0.944x) | `42.87 (41.11-47.78) -> 40.09 (38.32-47.33)` (0.935x) | 8.61x |
| `deref-held-1` | 500000 | `8.68 (8.43-9.79) -> 4.86 (4.67-5.32)` (**0.560x**) | `8.95 (8.87-11.22) -> 5.27 (5.13-5.50)` (**0.589x**) | `9.05 (8.57-10.21) -> 5.31 (5.01-5.95)` (**0.587x**) | 4.23x |
| `deref-lit-1` | 10000 | `7.55 (6.49-9.74) -> 7.48 (6.98-8.22)` (0.990x) | `10.44 (9.71-17.52) -> 10.85 (9.65-14.11)` (1.039x) | `10.16 (8.31-15.66) -> 9.75 (9.05-14.01)` (0.959x) | 6.51x |
| `var-lit-0` | 10000 | `7.00 (6.69-8.06) -> 7.31 (6.84-8.08)` (1.044x) | `9.97 (8.05-17.05) -> 10.58 (7.77-15.61)` (1.061x) | `9.90 (7.63-15.17) -> 9.90 (7.80-15.42)` (0.999x) | 5.99x |
| `var-lit-1` | 10000 | `7.31 (6.62-7.90) -> 7.01 (6.74-8.50)` (0.960x) | `9.82 (7.95-16.70) -> 10.66 (8.95-27.15)` (1.086x) | `11.55 (9.32-14.19) -> 9.54 (7.70-15.55)` (0.826x) | 6.11x |
| `var-lit-2` | 10000 | `6.90 (6.53-7.92) -> 7.13 (6.72-12.83)` (1.033x) | `11.11 (7.03-13.61) -> 10.28 (7.90-12.39)` (0.926x) | `10.08 (9.05-14.73) -> 9.33 (8.73-12.56)` (0.926x) | 12.74x |
| `var-lit-3` | 10000 | `7.38 (6.57-9.01) -> 7.08 (6.59-8.00)` (0.959x) | `10.30 (9.26-14.25) -> 10.97 (8.60-12.06)` (1.066x) | `11.02 (9.49-16.07) -> 10.65 (9.60-15.31)` (0.967x) | 12.61x |
| `var-lit-variadic` | 10000 | `44.63 (39.02-53.31) -> 40.68 (37.62-53.97)` (0.911x) | `34.70 (32.00-51.18) -> 38.95 (32.14-44.61)` (1.122x) | `37.45 (32.58-54.36) -> 34.41 (30.69-41.39)` (0.919x) | 7.73x |
| `apply-direct-3` | 500000 | `17.67 (17.26-20.00) -> 17.60 (17.29-19.38)` (0.996x) | `17.26 (16.78-22.18) -> 17.46 (16.96-19.61)` (1.012x) | `16.99 (16.52-18.74) -> 16.82 (16.58-19.04)` (0.990x) | 31.32x |
| `apply-var-held-3` | 200000 | `27.55 (27.21-32.76) -> 25.02 (24.35-31.07)` (0.908x) | `37.60 (36.68-48.45) -> 35.45 (34.67-40.90)` (0.943x) | `39.14 (38.03-44.69) -> 36.65 (35.74-42.18)` (0.937x) | 1.42x |
| `apply-var-lit-3` | 10000 | `77.66 (73.42-102.1) -> 76.40 (71.14-104.3)` (0.984x) | `29.18 (26.07-36.89) -> 28.73 (26.96-33.64)` (0.984x) | `60.14 (50.97-79.22) -> 58.58 (51.55-67.71)` (0.974x) | 4.34x |
| `apply-direct-variadic` | 300000 | `27.71 (27.00-33.36) -> 28.21 (27.49-32.41)` (1.018x) | `28.72 (28.15-37.29) -> 28.72 (27.90-32.70)` (1.000x) | `28.70 (27.47-32.83) -> 28.70 (28.18-31.95)` (1.000x) | 5.36x |
| `apply-var-held-variadic` | 100000 | `73.96 (72.11-86.23) -> 71.44 (68.88-84.80)` (0.966x) | `70.64 (68.49-82.32) -> 68.38 (66.89-75.70)` (0.968x) | `76.64 (74.20-86.62) -> 72.87 (71.21-85.06)` (0.951x) | 2.53x |
| `apply-var-lit-variadic` | 10000 | `79.27 (75.61-103.5) -> 86.28 (77.48-112.9)` (1.088x) | `39.03 (36.02-46.95) -> 39.78 (35.03-50.96)` (1.019x) | `78.17 (69.97-106.0) -> 82.92 (70.45-112.7)` (1.061x) | 3.06x |
| `var-escape-call-1` | 100000 | `24.10 (22.66-28.41) -> 23.56 (22.37-28.37)` (0.978x) | `23.67 (23.02-30.57) -> 22.20 (21.44-25.50)` (0.938x) | `23.54 (22.49-26.45) -> 22.21 (21.72-25.09)` (0.944x) | 20.52x |
| `var-escape-sym-hash` | 100000 | `21.31 (19.88-24.77) -> 21.15 (19.75-28.01)` (0.993x) | `19.81 (18.57-24.05) -> 20.21 (19.27-23.47)` (1.020x) | `21.54 (20.24-24.77) -> 20.84 (20.25-26.32)` (0.967x) | 18.42x |

### `apply-bench` timings — 22 cases including non-function callables (unreserved, 11 alternated rounds vs. `master` `c529c342`)

Run command: `bb benchmarks/var-apply-deref-meta.bb --suite apply --base target/bench/light-cljs-base-c529c342 --branch target/bench/light-cljs-branch-c9d075ea --rounds 11` (1-minute load average, unreserved: compile `2.06`, run `2.06 -> 4.73`, `22/22` identical checksums across base, branch, levels, modes, and rounds). Summary: **`0/132` rows non-overlapping slower**, `0/132` non-overlapping faster (`var-vec-2` `0.854x` iso / `0.944x` fwd / `0.990x` rev, `var-list-2` `0.915x` iso / `0.869x` fwd / `0.993x` rev at `advanced`), and `1/22` cases slower at `>= 1.02x` across all three orders (`advanced` `plain-list-2`: `1.024x` iso, `1.027x` fwd, `1.038x` rev — all three overlapping and confirmed unreserved load noise: `plain-list-2` `advanced` output is byte-identical at `25,577 B` between `c529c342` and `c9d075ea`).

#### Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `111.5 (106.5-119.0) -> 109.4 (107.3-122.2)` (0.981x) | `113.0 (107.1-204.0) -> 110.8 (107.7-141.9)` (0.980x) | `152.9 (147.9-161.9) -> 160.7 (149.5-178.8)` (1.051x) |
| `plain-vec-25` | 100000 | `229.0 (222.4-305.0) -> 245.5 (224.6-271.3)` (1.072x) | `226.7 (215.1-641.0) -> 218.8 (214.3-373.9)` (0.965x) | `424.1 (412.8-461.4) -> 445.3 (410.9-502.0)` (1.050x) |
| `plain-list-2` | 500000 | `105.0 (100.1-114.3) -> 101.0 (98.27-114.3)` (0.962x) | `107.9 (103.4-185.1) -> 108.6 (104.8-231.9)` (1.006x) | `142.2 (134.8-153.6) -> 139.5 (132.4-155.6)` (0.981x) |
| `plain-list-25` | 100000 | `159.5 (156.0-215.5) -> 162.6 (155.4-179.3)` (1.019x) | `194.1 (191.0-430.1) -> 194.3 (190.1-374.8)` (1.001x) | `285.8 (273.1-306.8) -> 274.2 (267.1-334.5)` (0.959x) |
| `plain-lazy-2` | 100000 | `323.9 (313.8-364.1) -> 319.6 (310.0-369.8)` (0.987x) | `339.5 (333.6-834.0) -> 342.1 (338.0-842.4)` (1.007x) | `342.4 (327.5-386.2) -> 344.5 (328.3-394.4)` (1.006x) |
| `plain-lazy-25` | 100000 | `1754 (1734-2199) -> 1872 (1737-2180)` (1.067x) | `2083 (2029-4370) -> 2179 (2057-4190)` (1.046x) | `2253 (2132-2467) -> 2192 (2140-2459)` (0.973x) |
| `plain-var-lazy` | 100000 | `363.6 (352.9-399.9) -> 360.3 (348.7-574.0)` (0.991x) | `358.3 (352.6-673.7) -> 358.3 (354.9-777.2)` (1.000x) | `356.9 (342.5-375.4) -> 365.5 (344.8-389.3)` (1.024x) |
| `var-vec-2` | 300000 | `120.8 (115.5-133.7) -> 118.2 (114.4-129.9)` (0.978x) | `133.1 (126.5-205.4) -> 130.3 (126.0-223.4)` (0.979x) | `162.9 (157.7-185.9) -> 173.3 (155.1-188.0)` (1.064x) |
| `var-vec-25` | 80000 | `249.5 (235.7-282.3) -> 248.4 (235.0-287.4)` (0.996x) | `314.2 (297.6-466.3) -> 300.4 (296.7-620.1)` (0.956x) | `435.1 (419.3-678.8) -> 449.7 (420.4-501.5)` (1.034x) |
| `var-list-2` | 200000 | `111.8 (108.0-118.0) -> 111.6 (107.8-126.4)` (0.998x) | `125.2 (118.8-186.5) -> 120.9 (115.4-268.4)` (0.965x) | `147.9 (144.3-168.0) -> 152.1 (142.5-189.4)` (1.028x) |
| `var-list-25` | 80000 | `176.8 (169.2-193.5) -> 176.7 (169.3-218.3)` (0.999x) | `229.0 (223.3-293.2) -> 229.6 (219.0-654.5)` (1.003x) | `293.6 (275.9-322.7) -> 285.8 (276.1-318.0)` (0.973x) |
| `var-lazy-2` | 100000 | `320.6 (314.5-370.2) -> 325.2 (313.4-372.7)` (1.014x) | `316.0 (299.4-474.8) -> 311.1 (302.4-656.7)` (0.985x) | `376.2 (337.0-469.0) -> 351.3 (335.0-397.6)` (0.934x) |
| `var-lazy-25` | 80000 | `1776 (1751-2048) -> 1814 (1745-2106)` (1.021x) | `2001 (1964-3060) -> 2034 (1943-3739)` (1.017x) | `2363 (2291-2754) -> 2316 (2251-2920)` (0.980x) |
| `var-variadic-lazy` | 80000 | `378.3 (373.2-434.5) -> 382.3 (373.6-434.7)` (1.010x) | `348.1 (342.1-445.6) -> 349.6 (339.3-615.2)` (1.005x) | `426.8 (412.0-485.3) -> 416.5 (412.2-491.5)` (0.976x) |
| `kw-vec-2` | 300000 | `117.4 (112.4-126.6) -> 116.7 (113.0-125.7)` (0.994x) | `130.8 (125.4-240.8) -> 136.7 (126.2-260.2)` (1.046x) | `131.0 (126.8-144.1) -> 130.0 (125.8-142.6)` (0.992x) |
| `kw-list-2` | 300000 | `104.5 (103.1-121.5) -> 104.6 (100.8-121.7)` (1.001x) | `115.9 (112.2-137.3) -> 127.8 (115.9-204.7)` (1.102x) | `123.3 (119.6-129.4) -> 130.4 (118.4-135.2)` (1.057x) |
| `map-vec-2` | 300000 | `112.0 (107.4-129.2) -> 111.3 (109.5-125.0)` (0.994x) | `125.5 (122.4-145.8) -> 128.7 (122.3-246.5)` (1.026x) | `130.2 (125.0-144.8) -> 135.4 (130.3-146.2)` (1.040x) |
| `map-list-2` | 300000 | `103.4 (99.67-121.1) -> 102.9 (99.30-112.4)` (0.996x) | `117.5 (110.8-128.5) -> 117.5 (113.8-178.0)` (1.000x) | `119.5 (118.0-140.5) -> 125.4 (120.1-134.6)` (1.049x) |
| `rec-vec-2` | 300000 | `125.5 (122.1-139.4) -> 124.0 (120.2-137.7)` (0.988x) | `150.1 (141.2-164.7) -> 150.5 (142.6-224.1)` (1.003x) | `124.6 (120.8-139.7) -> 128.1 (120.5-146.4)` (1.028x) |
| `rec-list-2` | 300000 | `114.7 (112.3-122.2) -> 117.3 (111.1-133.5)` (1.022x) | `136.2 (128.2-149.5) -> 135.7 (129.7-190.8)` (0.996x) | `126.0 (116.6-135.4) -> 120.9 (115.5-141.3)` (0.959x) |
| `mm-vec-2` | 200000 | `204.6 (199.2-405.4) -> 203.5 (198.9-228.1)` (0.994x) | `254.6 (248.0-299.4) -> 252.6 (247.7-424.6)` (0.992x) | `201.3 (191.0-229.2) -> 199.2 (192.3-231.3)` (0.989x) |
| `mm-list-2` | 200000 | `191.1 (188.1-422.8) -> 194.1 (188.7-952.2)` (1.016x) | `241.8 (235.6-292.4) -> 239.2 (233.0-393.5)` (0.989x) | `195.4 (188.8-222.6) -> 191.6 (186.0-232.7)` (0.981x) |

#### Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `17.72 (16.99-20.16) -> 17.67 (17.04-19.87)` (0.997x) | `17.54 (17.05-22.45) -> 17.46 (17.18-20.88)` (0.995x) | `26.62 (25.93-28.41) -> 26.96 (25.92-32.05)` (1.013x) |
| `plain-vec-25` | 100000 | `102.5 (97.06-124.5) -> 100.9 (95.78-116.2)` (0.984x) | `99.69 (96.84-151.1) -> 100.7 (96.84-129.1)` (1.010x) | `108.2 (105.0-122.4) -> 112.8 (106.7-125.0)` (1.042x) |
| `plain-list-2` | 500000 | `13.77 (13.35-18.82) -> 14.10 (13.53-16.52)` (1.024x) | `17.89 (17.52-47.28) -> 18.38 (17.61-21.00)` (1.027x) | `25.59 (24.63-28.59) -> 26.58 (25.07-35.67)` (1.038x) |
| `plain-list-25` | 100000 | `154.8 (140.8-195.7) -> 143.6 (141.4-253.5)` (0.928x) | `152.2 (150.0-400.2) -> 154.2 (150.3-198.0)` (1.013x) | `207.6 (204.1-248.5) -> 207.6 (202.8-338.9)` (1.000x) |
| `plain-lazy-2` | 100000 | `296.5 (279.8-338.6) -> 295.0 (281.5-327.4)` (0.995x) | `302.5 (296.3-937.0) -> 314.1 (297.4-358.4)` (1.039x) | `276.0 (267.2-341.1) -> 275.0 (267.7-406.0)` (0.996x) |
| `plain-lazy-25` | 100000 | `1793 (1739-1953) -> 1775 (1726-1953)` (0.990x) | `2262 (2178-3884) -> 2241 (2184-2422)` (0.991x) | `2258 (2180-3032) -> 2187 (2134-2964)` (0.969x) |
| `plain-var-lazy` | 100000 | `328.7 (320.5-407.9) -> 330.1 (318.1-577.8)` (1.004x) | `325.4 (297.1-417.9) -> 318.6 (314.2-352.1)` (0.979x) | `336.7 (328.2-578.5) -> 331.1 (326.4-464.2)` (0.983x) |
| `var-vec-2` | 300000 | `27.72 (24.86-33.04) -> 23.67 (22.16-26.51)` (0.854x) | `38.95 (37.28-81.77) -> 36.76 (35.17-40.11)` (0.944x) | `44.96 (44.11-51.57) -> 44.52 (43.51-51.89)` (0.990x) |
| `var-vec-25` | 80000 | `396.2 (386.4-436.5) -> 378.2 (369.4-422.3)` (0.954x) | `417.0 (374.0-666.5) -> 393.8 (371.7-450.3)` (0.944x) | `431.7 (419.6-735.7) -> 426.9 (411.4-686.9)` (0.989x) |
| `var-list-2` | 200000 | `24.62 (23.01-28.23) -> 22.53 (21.49-27.28)` (0.915x) | `41.76 (36.54-62.30) -> 36.28 (34.71-43.55)` (0.869x) | `44.82 (43.54-57.35) -> 44.51 (41.85-74.08)` (0.993x) |
| `var-list-25` | 80000 | `164.9 (163.3-177.6) -> 160.7 (153.9-191.0)` (0.974x) | `191.6 (175.6-279.9) -> 180.2 (169.3-193.2)` (0.940x) | `226.5 (219.6-356.2) -> 227.8 (214.2-337.9)` (1.006x) |
| `var-lazy-2` | 100000 | `294.9 (285.4-307.3) -> 288.6 (281.9-336.3)` (0.979x) | `269.9 (261.0-379.8) -> 267.9 (259.2-305.2)` (0.992x) | `268.6 (263.5-414.8) -> 287.6 (262.8-343.1)` (1.071x) |
| `var-lazy-25` | 80000 | `1803 (1750-1905) -> 1841 (1751-2044)` (1.021x) | `2066 (2034-3061) -> 2096 (2060-2353)` (1.014x) | `2275 (2170-4673) -> 2258 (2157-2672)` (0.993x) |
| `var-variadic-lazy` | 80000 | `341.5 (334.8-397.4) -> 345.8 (337.7-401.9)` (1.013x) | `312.9 (296.4-702.4) -> 300.8 (293.2-357.6)` (0.961x) | `395.4 (352.6-1174) -> 356.0 (345.8-419.4)` (0.900x) |
| `kw-vec-2` | 300000 | `24.74 (23.20-26.98) -> 24.26 (23.17-27.73)` (0.981x) | `28.04 (26.55-102.1) -> 27.10 (26.22-33.56)` (0.966x) | `22.21 (20.16-26.86) -> 20.83 (20.02-21.86)` (0.938x) |
| `kw-list-2` | 300000 | `19.98 (19.17-23.13) -> 20.30 (18.85-23.04)` (1.016x) | `21.52 (20.28-31.34) -> 21.01 (20.07-24.20)` (0.977x) | `24.40 (23.17-59.57) -> 23.77 (23.24-60.85)` (0.974x) |
| `map-vec-2` | 300000 | `25.33 (24.69-27.04) -> 25.86 (24.77-29.01)` (1.021x) | `34.11 (30.98-74.79) -> 31.36 (30.98-35.35)` (0.919x) | `28.63 (27.57-74.31) -> 28.08 (27.45-34.73)` (0.981x) |
| `map-list-2` | 300000 | `22.45 (21.38-26.49) -> 21.63 (21.35-25.16)` (0.964x) | `28.10 (26.42-37.73) -> 27.02 (26.45-30.42)` (0.961x) | `26.48 (26.08-56.52) -> 26.70 (26.08-35.16)` (1.008x) |
| `rec-vec-2` | 300000 | `21.22 (19.60-22.76) -> 20.35 (19.63-33.92)` (0.959x) | `41.05 (37.85-55.07) -> 39.12 (37.96-49.46)` (0.953x) | `26.50 (25.64-34.07) -> 26.67 (25.42-33.21)` (1.007x) |
| `rec-list-2` | 300000 | `16.13 (15.28-19.80) -> 16.21 (15.28-18.34)` (1.005x) | `39.08 (37.12-59.22) -> 38.31 (36.37-44.84)` (0.980x) | `28.82 (27.63-50.48) -> 28.60 (26.85-29.78)` (0.992x) |
| `mm-vec-2` | 200000 | `35.07 (33.04-39.33) -> 35.50 (33.23-41.04)` (1.012x) | `46.06 (43.39-66.01) -> 44.70 (43.40-58.30)` (0.970x) | `35.57 (34.92-89.88) -> 36.17 (34.40-39.51)` (1.017x) |
| `mm-list-2` | 200000 | `30.92 (29.59-36.78) -> 30.35 (28.94-35.46)` (0.982x) | `43.23 (40.30-73.22) -> 41.66 (40.46-45.54)` (0.964x) | `30.12 (28.45-75.57) -> 29.86 (28.80-32.48)` (0.992x) |

Summary (apply-bench): 0/132 rows non-overlapping slower, 0/132 rows non-overlapping faster, 26/132 rows >= 1.02x.
| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Overlap? | `iso` | `mix-fwd` | `mix-rev` |
|---|---|---|---:|---:|---:|---:|---|---|---|---|
| `none` | `mix-rev` | `plain-vec-2` | 500000 | 152.9 (147.9-161.9) | 160.7 (149.5-178.8) | 1.051x | overlap | 0.981x (faster) | 0.980x (faster) | 1.051x (slower) |
| `none` | `iso` | `plain-vec-25` | 100000 | 229.0 (222.4-305.0) | 245.5 (224.6-271.3) | 1.072x | overlap | 1.072x (slower) | 0.965x (faster) | 1.050x (slower) |
| `none` | `mix-rev` | `plain-vec-25` | 100000 | 424.1 (412.8-461.4) | 445.3 (410.9-502.0) | 1.050x | overlap | 1.072x (slower) | 0.965x (faster) | 1.050x (slower) |
| `none` | `iso` | `plain-lazy-25` | 100000 | 1754 (1734-2199) | 1872 (1737-2180) | 1.067x | overlap | 1.067x (slower) | 1.046x (slower) | 0.973x (faster) |
| `none` | `mix-fwd` | `plain-lazy-25` | 100000 | 2083 (2029-4370) | 2179 (2057-4190) | 1.046x | overlap | 1.067x (slower) | 1.046x (slower) | 0.973x (faster) |
| `none` | `mix-rev` | `plain-var-lazy` | 100000 | 356.9 (342.5-375.4) | 365.5 (344.8-389.3) | 1.024x | overlap | 0.991x (faster) | 1.000x (faster) | 1.024x (slower) |
| `none` | `mix-rev` | `var-vec-2` | 300000 | 162.9 (157.7-185.9) | 173.3 (155.1-188.0) | 1.064x | overlap | 0.978x (faster) | 0.979x (faster) | 1.064x (slower) |
| `none` | `mix-rev` | `var-vec-25` | 80000 | 435.1 (419.3-678.8) | 449.7 (420.4-501.5) | 1.034x | overlap | 0.996x (faster) | 0.956x (faster) | 1.034x (slower) |
| `none` | `mix-rev` | `var-list-2` | 200000 | 147.9 (144.3-168.0) | 152.1 (142.5-189.4) | 1.028x | overlap | 0.998x (faster) | 0.965x (faster) | 1.028x (slower) |
| `none` | `iso` | `var-lazy-25` | 80000 | 1776 (1751-2048) | 1814 (1745-2106) | 1.021x | overlap | 1.021x (slower) | 1.017x (slower) | 0.980x (faster) |
| `none` | `mix-fwd` | `kw-vec-2` | 300000 | 130.8 (125.4-240.8) | 136.7 (126.2-260.2) | 1.046x | overlap | 0.994x (faster) | 1.046x (slower) | 0.992x (faster) |
| `none` | `mix-fwd` | `kw-list-2` | 300000 | 115.9 (112.2-137.3) | 127.8 (115.9-204.7) | 1.102x | overlap | 1.001x (slower) | 1.102x (slower) | 1.057x (slower) |
| `none` | `mix-rev` | `kw-list-2` | 300000 | 123.3 (119.6-129.4) | 130.4 (118.4-135.2) | 1.057x | overlap | 1.001x (slower) | 1.102x (slower) | 1.057x (slower) |
| `none` | `mix-fwd` | `map-vec-2` | 300000 | 125.5 (122.4-145.8) | 128.7 (122.3-246.5) | 1.026x | overlap | 0.994x (faster) | 1.026x (slower) | 1.040x (slower) |
| `none` | `mix-rev` | `map-vec-2` | 300000 | 130.2 (125.0-144.8) | 135.4 (130.3-146.2) | 1.040x | overlap | 0.994x (faster) | 1.026x (slower) | 1.040x (slower) |
| `none` | `mix-rev` | `map-list-2` | 300000 | 119.5 (118.0-140.5) | 125.4 (120.1-134.6) | 1.049x | overlap | 0.996x (faster) | 1.000x (slower) | 1.049x (slower) |
| `none` | `mix-rev` | `rec-vec-2` | 300000 | 124.6 (120.8-139.7) | 128.1 (120.5-146.4) | 1.028x | overlap | 0.988x (faster) | 1.003x (slower) | 1.028x (slower) |
| `none` | `iso` | `rec-list-2` | 300000 | 114.7 (112.3-122.2) | 117.3 (111.1-133.5) | 1.022x | overlap | 1.022x (slower) | 0.996x (faster) | 0.959x (faster) |
| `advanced` | `mix-rev` | `plain-vec-25` | 100000 | 108.2 (105.0-122.4) | 112.8 (106.7-125.0) | 1.042x | overlap | 0.984x (faster) | 1.010x (slower) | 1.042x (slower) |
| `advanced` | `iso` | `plain-list-2` | 500000 | 13.77 (13.35-18.82) | 14.10 (13.53-16.52) | 1.024x | overlap | 1.024x (slower) | 1.027x (slower) | 1.038x (slower) |
| `advanced` | `mix-fwd` | `plain-list-2` | 500000 | 17.89 (17.52-47.28) | 18.38 (17.61-21.00) | 1.027x | overlap | 1.024x (slower) | 1.027x (slower) | 1.038x (slower) |
| `advanced` | `mix-rev` | `plain-list-2` | 500000 | 25.59 (24.63-28.59) | 26.58 (25.07-35.67) | 1.038x | overlap | 1.024x (slower) | 1.027x (slower) | 1.038x (slower) |
| `advanced` | `mix-fwd` | `plain-lazy-2` | 100000 | 302.5 (296.3-937.0) | 314.1 (297.4-358.4) | 1.039x | overlap | 0.995x (faster) | 1.039x (slower) | 0.996x (faster) |
| `advanced` | `mix-rev` | `var-lazy-2` | 100000 | 268.6 (263.5-414.8) | 287.6 (262.8-343.1) | 1.071x | overlap | 0.979x (faster) | 0.992x (faster) | 1.071x (slower) |
| `advanced` | `iso` | `var-lazy-25` | 80000 | 1803 (1750-1905) | 1841 (1751-2044) | 1.021x | overlap | 1.021x (slower) | 1.014x (slower) | 0.993x (faster) |
| `advanced` | `iso` | `map-vec-2` | 300000 | 25.33 (24.69-27.04) | 25.86 (24.77-29.01) | 1.021x | overlap | 1.021x (slower) | 0.919x (faster) | 0.981x (faster) |

### Non-Var `deref` (`atom`, `delay`, `volatile`, `reduced`), Var `deref`, and `(meta v)` timings (unreserved, 11 alternated rounds vs. `master` `c529c342`)

Run command: `bb benchmarks/var-apply-deref-meta.bb --suite deref-meta --base target/bench/light-cljs-base-c529c342 --branch target/bench/light-cljs-branch-c9d075ea --rounds 11` (1-minute load average, unreserved: compile `4.73`, run `4.73 -> 4.27`, `10/10` identical checksums across base, branch, levels, modes, and rounds). Summary: **`0/60` rows non-overlapping slower**, **`3/60` rows non-overlapping faster** (all three `advanced` orders of `deref-var-const`: `4.54 -> 2.72 ns/call` `0.600x` `iso`, `10.60 -> 9.23` `0.870x` `mix-fwd`, `5.25 -> 3.76` `0.716x` `mix-rev`), **`0/24` non-Var `deref` rows (`atom`, `delay`, `volatile`, `reduced`) at `>= 1.02x`**, and **`0/10` cases slower at `>= 1.02x` across all three orders**.

#### Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `deref-atom` | 1000000 | `42.67 (39.87-46.90) -> 41.02 (39.56-43.78)` (0.961x) | `41.10 (39.13-43.86) -> 40.87 (39.33-44.53)` (0.995x) | `55.65 (52.68-57.45) -> 53.71 (52.51-58.89)` (0.965x) |
| `deref-delay` | 1000000 | `40.47 (39.04-42.44) -> 40.78 (39.11-44.20)` (1.008x) | `47.65 (45.81-49.70) -> 46.85 (45.64-50.78)` (0.983x) | `54.34 (50.52-58.72) -> 51.74 (50.30-56.51)` (0.952x) |
| `deref-volatile` | 1000000 | `41.00 (39.55-43.49) -> 39.72 (38.42-41.90)` (0.969x) | `50.76 (49.49-56.41) -> 51.37 (49.41-53.86)` (1.012x) | `58.66 (55.32-60.98) -> 56.16 (54.71-61.70)` (0.958x) |
| `deref-reduced` | 1000000 | `41.85 (39.92-43.06) -> 41.11 (39.51-48.44)` (0.982x) | `54.54 (52.22-61.70) -> 54.08 (52.50-59.26)` (0.991x) | `53.16 (50.80-61.22) -> 52.64 (51.06-55.71)` (0.990x) |
| `deref-var-const` | 1000000 | `42.21 (40.74-47.83) -> 43.12 (41.28-46.35)` (1.022x) | `58.49 (56.15-62.91) -> 58.54 (57.74-61.50)` (1.001x) | `54.11 (51.30-57.14) -> 53.63 (52.05-59.13)` (0.991x) |
| `deref-var-mut` | 1000000 | `41.98 (40.68-45.97) -> 43.36 (42.15-45.69)` (1.033x) | `58.29 (55.81-63.17) -> 58.36 (57.00-61.92)` (1.001x) | `53.75 (51.04-61.87) -> 53.62 (52.53-62.29)` (0.998x) |
| `meta-var-const` | 500000 | `61.91 (59.89-68.55) -> 62.06 (59.43-69.96)` (1.002x) | `62.94 (61.46-72.72) -> 64.20 (62.16-66.17)` (1.020x) | `64.04 (60.80-70.83) -> 63.71 (61.43-70.04)` (0.995x) |
| `meta-var-mut` | 500000 | `61.99 (59.59-68.07) -> 61.25 (60.11-68.73)` (0.988x) | `63.10 (61.47-72.23) -> 63.96 (61.67-67.47)` (1.014x) | `62.43 (60.90-70.40) -> 63.83 (62.34-73.77)` (1.022x) |
| `meta-var-with-meta` | 500000 | `55.19 (53.87-56.77) -> 55.66 (53.49-61.91)` (1.009x) | `60.70 (58.96-67.12) -> 59.60 (58.09-66.57)` (0.982x) | `54.84 (53.35-57.59) -> 55.53 (53.95-62.92)` (1.013x) |
| `meta-var-ctor` | 500000 | `56.84 (54.20-64.15) -> 55.25 (53.75-56.76)` (0.972x) | `58.56 (57.62-62.82) -> 58.34 (57.03-65.60)` (0.996x) | `55.69 (53.75-60.66) -> 55.74 (54.09-60.18)` (1.001x) |

#### Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `deref-atom` | 1000000 | `1.47 (1.37-1.67) -> 1.42 (1.37-1.85)` (0.967x) | `1.53 (1.38-1.68) -> 1.47 (1.42-1.69)` (0.961x) | `7.57 (7.52-8.83) -> 7.68 (7.54-8.30)` (1.015x) |
| `deref-delay` | 1000000 | `2.53 (2.31-2.64) -> 2.45 (2.32-2.97)` (0.967x) | `3.34 (3.15-3.62) -> 3.29 (3.08-3.50)` (0.985x) | `5.95 (5.83-6.83) -> 6.03 (5.81-6.51)` (1.013x) |
| `deref-volatile` | 1000000 | `2.54 (2.39-3.00) -> 2.52 (2.40-2.80)` (0.993x) | `4.98 (4.82-5.57) -> 4.85 (4.57-5.35)` (0.974x) | `7.39 (7.24-8.54) -> 7.30 (7.03-7.72)` (0.988x) |
| `deref-reduced` | 1000000 | `3.77 (3.60-4.08) -> 3.76 (3.68-4.18)` (0.997x) | `7.96 (7.83-8.49) -> 7.89 (7.53-8.92)` (0.991x) | `7.25 (7.08-8.51) -> 7.15 (6.90-7.28)` (0.986x) |
| `deref-var-const` | 1000000 | `4.54 (4.46-5.17) -> 2.72 (2.64-3.02)` (**0.600x**) | `10.60 (10.20-11.90) -> 9.23 (9.03-9.79)` (**0.870x**) | `5.25 (5.13-5.86) -> 3.76 (3.67-3.89)` (**0.716x**) |
| `deref-var-mut` | 1000000 | `4.58 (4.44-5.32) -> 4.51 (4.33-4.92)` (0.984x) | `10.53 (10.22-11.40) -> 10.77 (10.50-11.43)` (1.022x) | `5.25 (4.96-5.66) -> 5.23 (5.11-5.97)` (0.996x) |
| `meta-var-const` | 500000 | `9.14 (9.09-10.80) -> 9.05 (8.79-11.10)` (0.991x) | `9.57 (9.06-10.28) -> 9.22 (8.86-9.75)` (0.964x) | `11.60 (11.17-13.07) -> 11.42 (11.07-13.25)` (0.984x) |
| `meta-var-mut` | 500000 | `9.37 (8.85-11.01) -> 9.39 (8.97-11.33)` (1.002x) | `12.81 (12.25-14.53) -> 12.83 (12.31-14.44)` (1.001x) | `11.88 (11.31-13.44) -> 11.64 (11.38-12.94)` (0.980x) |
| `meta-var-with-meta` | 500000 | `3.08 (2.90-8.85) -> 3.17 (2.97-3.97)` (1.031x) | `9.18 (8.66-10.14) -> 9.04 (8.47-9.65)` (0.985x) | `3.29 (2.99-3.87) -> 3.30 (2.98-3.72)` (1.003x) |
| `meta-var-ctor` | 500000 | `3.10 (2.51-4.69) -> 3.36 (2.92-3.67)` (1.084x) | `8.91 (8.37-10.02) -> 8.64 (8.37-9.53)` (0.970x) | `3.04 (2.90-3.76) -> 3.11 (2.90-3.73)` (1.025x) |

Summary (deref-meta): 0/60 rows non-overlapping slower, 3/60 rows non-overlapping faster, 8/60 rows >= 1.02x.
| Level | Mode | Case | N | Base ns/call (min-max) | Branch ns/call (min-max) | Branch/Base | Overlap? | `iso` | `mix-fwd` | `mix-rev` |
|---|---|---|---:|---:|---:|---:|---|---|---|---|
| `none` | `iso` | `deref-var-const` | 1000000 | 42.21 (40.74-47.83) | 43.12 (41.28-46.35) | 1.022x | overlap | 1.022x (slower) | 1.001x (slower) | 0.991x (faster) |
| `none` | `iso` | `deref-var-mut` | 1000000 | 41.98 (40.68-45.97) | 43.36 (42.15-45.69) | 1.033x | overlap | 1.033x (slower) | 1.001x (slower) | 0.998x (faster) |
| `none` | `mix-fwd` | `meta-var-const` | 500000 | 62.94 (61.46-72.72) | 64.20 (62.16-66.17) | 1.020x | overlap | 1.002x (slower) | 1.020x (slower) | 0.995x (faster) |
| `none` | `mix-rev` | `meta-var-mut` | 500000 | 62.43 (60.90-70.40) | 63.83 (62.34-73.77) | 1.022x | overlap | 0.988x (faster) | 1.014x (slower) | 1.022x (slower) |
| `advanced` | `mix-fwd` | `deref-var-mut` | 1000000 | 10.53 (10.22-11.40) | 10.77 (10.50-11.43) | 1.022x | overlap | 0.984x (faster) | 1.022x (slower) | 0.996x (faster) |
| `advanced` | `iso` | `meta-var-with-meta` | 500000 | 3.08 (2.90-8.85) | 3.17 (2.97-3.97) | 1.031x | overlap | 1.031x (slower) | 0.985x (faster) | 1.003x (slower) |
| `advanced` | `iso` | `meta-var-ctor` | 500000 | 3.10 (2.51-4.69) | 3.36 (2.92-3.67) | 1.084x | overlap | 1.084x (slower) | 0.970x (faster) | 1.025x (slower) |
| `advanced` | `mix-rev` | `meta-var-ctor` | 500000 | 3.04 (2.90-3.76) | 3.11 (2.90-3.73) | 1.025x | overlap | 1.084x (slower) | 0.970x (faster) | 1.025x (slower) |

- **Verdict:** Zero raw size growth (**0 of 63 grow raw** at `none`, `prepare`, or `advanced`; `63/63` shrink `-66 B` at `none`/`prepare` after restoring comments (`-390 B` at `c9d075ea`), `17/63` shrink `-1 B` to `-93 B` at `advanced`, `46/63` unchanged; zero ceilings raised), zero field-constness deoptimizations across 6 fixed-site probes plus a mixed `VarCell` probe, **`0/342` rows non-overlapping slower** across `var-call-cost.bb` (`0/150`), `apply-bench` (`0/132`), and `deref-meta` (`0/60`), and **`18/342` rows non-overlapping faster** (all `advanced` orders of `var-held-0..3` `1.63x`–`1.90x` faster, `deref-held-1` `1.70x`–`1.79x` faster, and `deref-var-const` `1.15x`–`1.67x` faster). Non-Var `deref` (`atom`, `delay`, `volatile`, `reduced`) has zero rows `>= 1.02x`.


## Remaining post-construction cell field writes measurement & fixes (light-cljs-1227)

Measured on `master` `cb6d41eae` (Node `v26.12.1`, Babashka `v1.13.230`) using `benchmarks/post-construction-writes.bb`, then applied targeted fixes only where V8 `--trace-deopt` or timing proved a real cost and zero size-ratchet fixtures grew raw.

### Candidate audit on `master` `cb6d41eae`
- **Dropped (already eliminated by `1222`/`1223`):** Var `makeVar.copy` -> `setMeta` (`a5-var-setmeta`: `0` field-constness deopts) and `definitionVar.meta` / `kindHooks.metaDeferred` (`d1-var-deferred-meta`: `0` field-constness deopts). `VarCell` fields are now symbol-keyed, initialized in the constructor, and use a constructor-only `varRoot` slot.
- **Site `c` — `hashed(value, hash)` on constant literals:**
  - **Constant vectors (`c1-hashed-vec-no-hash`):** Real cost shown — `7` field-constness deopts on `master` (`VectorCell`, `vectorConj`, `vectorAssoc`, `<anon>` x2) and `1.10x` / `1.16x` slowdowns on `c-vec-conj` / `c-vec-assoc` (`mix-fwd`) when a lazy constant vector initializes `hash$LKEY` via `rt$hashed` after hot vector readers warm up. **Fixed in `28c02ef30`** by passing the precomputed constant hash directly to `rt$vectorFromArray([...], h)` -> `makeVector(items, store, hash)` -> `vectorTrie(items, hash, slice)`.
  - **Constant maps/lists/sets (`c3-hashed-map-list-set`):** `0` field-constness deopts from `hashed` in `[trigger]` (the `4` constness deopts reported are `KeywordCell` lazy hashing in `[init]`). **Measured, no change.**
- **Site `e` — Public field setters and `UUIDCell` accessors:**
  - **`UUIDCell` (`e1`/`e1b`):** Real cost shown — per-instance `Object.defineProperties(this, {uuid, __hash})` in `UUIDCell(uuid, hash)` made `uuid` creation ~`426`–`500 ns/op`, slowed `e-uuid-field` ~`20x` once `__hash` was mutated (`0.55` iso -> `10.72`/`11.73 ns/op` mixed), and slowed `e-uuid-eq` `1.21x` (`47.5 -> 57.3`/`57.5 ns/op`). **Fixed in `e9bfe3c47`** by moving `uuid` and `__hash` accessors onto `uuidPrototype`, and made non-enumerable via `Object.defineProperties` on `uuidPrototype` in review close-out so `for...in` and `(js-keys u)` match `master`.
  - **Other public setters (`e2` Symbol/Keyword `.-meta`/`.-_hash`, `e3` Cons/List/EmptyList, `e4` LazySeq/ChunkedCons, `e5` Vector/Subvec `.-__hash`):** `e3` has `0` constness deopts (`0.98x`–`1.01x`), `e4` has `3` constness deopts on `ChunkedConsCell` (`0.99x`–`1.01x`), `e2` has `3` constness deopts (`meta`; master `mix-rev` `1.19x` on `e-sym-eq`, `1.20x` on `e-kw-eq`; follow-up filed as `light-cljs-1239`), `e5` has `5` constness deopts (`VectorCell`/`vectorConj`/`vectorAssoc`). All are explicit user JS-interop `set!` mutations on already-constructed cells (and `__hash`/`_hash` mutates the same slot as lazy hash caching). **Measured, no change.**
- **Site `f` — `subvec` `v$LKEY` (`f1`) and `VectorCell` `callerTail$LKEY` (`f2`):** `0` field-constness deopts on both (`f1-subvec-v-field` and `f2-vec-callertail`). An ablation initializing `this.v$LKEY = v` in `SubvecCell` grew `OUT_DIR/js_runtime.js` by `+31 B` raw (`896,255 -> 896,286`) with no speedup (`f-subvec-create` `1.055x` iso/fwd, overlapping) and was reverted. **Measured, no change.**
- **Site `z` — Lazy-cache controls (stay by design):** `z1-lazy-hash-vec-control` (`7` field-constness deopts; `z-vec-conj` `1.15x`, `z-vec-assoc` `1.18x`) and `z2-lazy-viewtrie-control` (`0` field-constness deopts). Measured only as controls; untouched by design.

### Binaries and embedded-runtime proof
- All release binaries were built after `touch src/js_runtime.js build.rs`:
  - Base (`master` `cb6d41eae`): `target/bench/light-cljs-master-cb6d41ea`, SHA-256 `aa55bc39a1189a104630e18060a1ee06da5fd275e3782808b748436d220f9e54` (`OUT_DIR/js_runtime.js` `896,268 B` raw).
  - Measured 11-round branch binary (`e9bfe3c47`): `target/bench/light-cljs-branch-e9bfe3c4`, SHA-256 `36b52cbfd4586470d2efed8ca544512e437af994f2bc4b46c724950bd768a98c` (`OUT_DIR/js_runtime.js` `896,166 B` raw, `-102 B`, `215,543 B` `gzip -9 -n`).
  - Final `HEAD` binary (phase B close-out): `target/bench/light-cljs-branch-phaseb`, SHA-256 `f0c93a3798b361c2143b11ff027f57495896c76d8485b2c641e881f7936d711b` (`OUT_DIR/js_runtime.js` `896,192 B` raw, **`-76 B`** vs `master`, `215,552 B` `gzip -9 -n`). `src/` at `HEAD` differs from the 11-round measured commit `e9bfe3c47` in two narrow lines in `src/js_runtime.js`: (1) `535a52c09` changed `slice ??=` -> `slice ||=` in `vectorTrie` (same size, text differs; avoids matching chunk tests' `" ??= "` lazy-cell check), and (2) the phase B commit defined `uuid` and `__hash` via `Object.defineProperties` on `uuidPrototype` so they remain non-enumerable in `for...in`/`js-keys` (`+26 B` raw vs `e9bfe3c47`, still `-76 B` vs `master`, `0 of 63` grow raw). A 5-round alternating check against `e9bfe3c47` verified no slowdown on `e-uuid`/`e-uuid-h` (`0/12` non-overlapping slower; no new 11-round run needed for that one-line prototype definition).
- Probe snippet `(ns t.p) (def v [1 2]) (def u (uuid "550e8400-e29b-41d4-a716-446655440000")) (js/console.log (pr-str [(hash v) (.-uuid u) (js/Object.hasOwn u "uuid") (some #{"uuid" "__hash"} (js-keys u))]))`:
  - Base (`cb6d41eae`): `none` `908,119 B` (`Object.defineProperties(this, {uuid:` present, `Object.freeze(Object.defineProperties({` absent), `advanced --pseudo-names` `169,391 B` (`rt$vectorFromArray([1, 2], 1185709346)` absent), prints `[1185709346 "550e8400-e29b-41d4-a716-446655440000" true nil]`.
  - Final `HEAD` (`f0c93a3798b361c2`): `none` `908,043 B` (`-76 B`, `Object.defineProperties(this, {uuid:` absent, `Object.freeze(Object.defineProperties({` present), `advanced --pseudo-names` `169,298 B` (`-93 B`, `rt$vectorFromArray([1, 2], 1185709346)` present), prints `[1185709346 "550e8400-e29b-41d4-a716-446655440000" false nil]`.

### Part 1: V8 `--trace-deopt` probes (`master` `cb6d41eae` vs branch `e9bfe3c47` / `HEAD`)
`bb benchmarks/post-construction-writes.bb --check-deopts --light target/bench/light-cljs-branch-phaseb` (verified deterministic across two consecutive runs): **`PASS: 0 field-constness deoptimizations across 9 fixed-site probes`** (`a1`, `a3`, `b1`–`b4`, `c1`, `e1`, `e1b`; both `advanced --pseudo-names` and `advanced`).

| Probe | Site | Build | Base constness (other) | Branch constness (other) | Invalidated readers (constness) |
|---|---|---|---:|---:|---|
| `c1-hashed-vec-no-hash` | c | `advanced --pseudo-names` | **7** (0) | **0** (6) | Base: `<anon>` (TF) x2, `VectorCell` (M), `vectorAssoc` (M/TF), `vectorConj` (M/TF); Branch: **none** |
| `c1-hashed-vec-no-hash` | c | `advanced` | **7** (0) | **0** (6) | Base: `<anon>` (TF) x2, `VectorCell` (M), `aC` (M/TF), `aj` (M/TF); Branch: **none** |
| `c2-hashed-vec-with-hash` | c | `advanced --pseudo-names` | 0 (0) | 0 (0) | none |
| `c3-hashed-map-list-set` | c | `advanced --pseudo-names` | 4 (51) | 4 (51) | `KeywordCell`, `freshKeyword`, `keyword`, `makeKeyword` (M; `[init]` lazy kw hash) |
| `d1-var-deferred-meta` | d | `advanced --pseudo-names` | 0 (0) | 0 (0) | none |
| `e1-uuid-hash-setter` | e | `advanced --pseudo-names` | 0 (0) | 0 (0) | none |
| `e1b-uuid-hash-setter-hashed` | e | `advanced --pseudo-names` | 0 (0) | 0 (0) | none |
| `e2-sym-kw-setters` | e | `advanced --pseudo-names` | 3 (0) | 3 (0) | `<anon>` (M), `meta` (M/TF) |
| `e3-cons-list-emptylist-setters` | e | `advanced --pseudo-names` | 0 (24) | 0 (24) | none |
| `e4-lazyseq-chunkedcons-setters` | e | `advanced --pseudo-names` | 3 (25) | 3 (25) | `<anon>` (TF), `ChunkedConsCell` (M/TF) |
| `e5-vec-subvec-hash-setter` | e | `advanced --pseudo-names` | 5 (0) | 5 (0) | `VectorCell` (M), `vectorAssoc` (M/TF), `vectorConj` (M/TF) |
| `f1-subvec-v-field` | f | `advanced --pseudo-names` | 0 (42) | 0 (42) | none |
| `f2-vec-callertail` | f | `advanced --pseudo-names` | 0 (23) | 0 (23) | none |
| `z1-lazy-hash-vec-control` | z | `advanced --pseudo-names` | 7 (0) | 7 (0) | `<anon>` (TF) x2, `VectorCell` (M), `vectorAssoc` (M/TF), `vectorConj` (M/TF) |
| `z2-lazy-viewtrie-control` | z | `advanced --pseudo-names` | 0 (0) | 0 (0) | none |

### Part 2a: Master-alone baseline timings (`cb6d41eae`, `advanced`, unreserved, 11 rounds)
Run command: `bb benchmarks/post-construction-writes.bb --time-only --light target/bench/light-cljs-master-cb6d41ea --groups c-hashed,c-hashed-h,e-uuid,e-sym-kw,e-seq,f-subvec,f-callertail,z-ctrl --rounds 11` (1-min load `2.85 -> 3.21`, `36/36` checksums match).

| Site | Case | Iso ns/op | Mix-fwd ctrl -> mix (ratio) | Mix-rev ctrl -> mix (ratio) |
|---|---|---:|---:|---:|
| c | `c-vec-meta` | 2.39 | 2.32 -> 2.33 (1.00x) | 2.34 -> 2.34 (1.00x) |
| c | `c-vec-eq` | 32.11 | 31.19 -> 31.86 (1.02x) | 31.76 -> 31.80 (1.00x) |
| c | `c-vec-conj` | 17.85 | 17.78 -> 19.59 (**1.10x**) | 15.96 -> 16.30 (1.02x) |
| c | `c-vec-assoc` | 15.40 | 14.60 -> 16.91 (**1.16x**) | 14.89 -> 14.83 (1.00x) |
| c | `c-vec-nth` | 2.64 | 2.63 -> 2.65 (1.01x) | 2.64 -> 2.69 (1.02x) |
| c | `c-vec-hash` | 2.09 | 2.09 -> 1.99 (0.95x) | 2.07 -> 2.02 (0.97x) |
| e | `e-uuid-eq` | 46.89 | 47.49 -> 57.28 (**1.21x**) | 47.46 -> 57.54 (**1.21x**) |
| e | `e-uuid-field` | 0.55 | 10.72 -> 11.73 (**1.09x**) | 10.77 -> 11.51 (**1.07x**) |
| e | `e-sym-eq` | 5.48 | 5.44 -> 5.53 (1.02x) | 6.00 -> 7.16 (1.19x) |
| e | `e-sym-meta` | 2.45 | 2.33 -> 2.54 (1.09x) | 2.35 -> 2.32 (0.99x) |
| e | `e-sym-name` | 4.34 | 4.47 -> 4.43 (0.99x) | 5.21 -> 5.19 (1.00x) |
| e | `e-kw-eq` | 5.49 | 7.15 -> 7.13 (1.00x) | 5.51 -> 6.63 (1.20x) |
| e | `e-kw-name` | 4.11 | 4.93 -> 4.97 (1.01x) | 4.25 -> 4.24 (1.00x) |
| e | `e-cons-first` | 1.64 | 1.65 -> 1.66 (1.00x) | 2.65 -> 2.59 (0.98x) |
| e | `e-cons-meta` | 1.95 | 1.91 -> 1.93 (1.01x) | 2.21 -> 2.21 (1.00x) |
| e | `e-list-first` | 1.65 | 1.93 -> 1.94 (1.01x) | 2.36 -> 2.35 (1.00x) |
| e | `e-lazy-first` | 2.23 | 2.77 -> 2.76 (1.00x) | 2.35 -> 2.36 (1.01x) |
| e | `e-lazy-meta` | 1.96 | 2.20 -> 2.21 (1.01x) | 1.93 -> 1.94 (1.01x) |
| e | `e-ccons-first` | 2.65 | 3.47 -> 3.43 (0.99x) | 2.61 -> 2.64 (1.01x) |
| f | `f-subvec-create` | 12.24 | 10.45 -> 10.32 (0.99x) | 11.01 -> 11.77 (1.07x) |
| f | `f-subvec-nested` | 12.43 | 13.61 -> 13.57 (1.00x) | 10.24 -> 10.90 (1.07x) |
| f | `f-subvec-v` | 0.54 | 0.70 -> 0.69 (0.99x) | 0.55 -> 0.55 (1.00x) |
| f | `f-subvec-nth` | 4.87 | 4.82 -> 4.80 (1.00x) | 4.79 -> 4.80 (1.00x) |
| f | `f-subvec-meta` | 2.40 | 2.36 -> 2.36 (1.00x) | 2.32 -> 2.34 (1.01x) |
| f | `f-subvec-eq` | 201.5 | 198.0 -> 197.7 (1.00x) | 206.5 -> 204.7 (0.99x) |
| f | `f-ct-eq` | 32.43 | 31.39 -> 31.77 (1.01x) | 31.99 -> 32.15 (1.01x) |
| f | `f-ct-hash` | 2.06 | 1.90 -> 1.91 (1.00x) | 1.98 -> 1.93 (0.97x) |
| f | `f-ct-conj` | 16.90 | 17.70 -> 17.78 (1.00x) | 19.65 -> 21.01 (1.07x) |
| f | `f-ct-assoc` | 15.33 | 14.56 -> 14.79 (1.02x) | 17.00 -> 17.15 (1.01x) |
| f | `f-ct-nth` | 2.64 | 2.64 -> 2.62 (0.99x) | 2.66 -> 2.80 (1.05x) |
| f | `f-ct-apply` | 52.40 | 52.16 -> 53.65 (1.03x) | 52.70 -> 52.64 (1.00x) |
| f | `f-ct-vec` | 4.26 | 4.22 -> 4.27 (1.01x) | 4.27 -> 4.31 (1.01x) |
| z | `z-vec-meta` | 2.40 | 2.34 -> 2.37 (1.01x) | 2.36 -> 2.35 (0.99x) |
| z | `z-vec-eq` | 31.78 | 32.33 -> 31.65 (0.98x) | 31.69 -> 31.61 (1.00x) |
| z | `z-vec-conj` | 16.90 | 17.93 -> 20.58 (**1.15x**) | 17.27 -> 17.70 (1.03x) |
| z | `z-vec-assoc` | 15.27 | 14.63 -> 17.22 (**1.18x**) | 15.46 -> 15.24 (0.99x) |

### Size ratchet: all 63 fixtures (`master` `cb6d41eae` -> final `HEAD`)
**0 of 63 grow raw** at `none`, `prepare`, or `advanced` (zero ceilings raised). All `63/63` shrink **`-76 B`** raw at `none` and `prepare` (`-102 B` at `e9bfe3c47` before non-enumerable `Object.defineProperties` on `uuidPrototype`); at `advanced`, `30/63` shrink **`-14 B` to `-84 B`** raw and `33/63` are unchanged (`0 B`).

| Fixture | `none` bytes (delta) | `prepare` bytes (delta) | `advanced` bytes (delta) | Ceilings (`none`/`prep`/`adv`) |
|---|---:|---:|---:|---:|
| `console-log-sum` | 907,658 -> 907,582 (-76) | 907,658 -> 907,582 (-76) | 151 (0) | 912,000 / 912,000 / 200 |
| `println-hi` | 907,545 -> 907,469 (-76) | 907,545 -> 907,469 (-76) | 6,100 (0) | 912,000 / 912,000 / 6,200 |
| `vector-printed` | 907,570 -> 907,494 (-76) | 907,570 -> 907,494 (-76) | 14,794 -> 14,730 (-64) | 912,000 / 912,000 / 14,900 |
| `map-printed` | 907,573 -> 907,497 (-76) | 907,573 -> 907,497 (-76) | 23,539 (0) | 912,000 / 912,000 / 23,700 |
| `seq-pipeline` | 907,889 -> 907,813 (-76) | 907,889 -> 907,813 (-76) | 52,068 (0) | 912,000 / 912,000 / 52,300 |
| `add` | 907,498 -> 907,422 (-76) | 907,498 -> 907,422 (-76) | 19 (0) | 912,000 / 912,000 / 100 |
| `rest-fn` | 907,826 -> 907,750 (-76) | 907,826 -> 907,750 (-76) | 18,488 (0) | 912,000 / 912,000 / 18,600 |
| `keyword-case` | 908,110 -> 908,034 (-76) | 908,110 -> 908,034 (-76) | 4,886 (0) | 912,000 / 912,000 / 5,000 |
| `record-protocol` | 908,407 -> 908,331 (-76) | 908,407 -> 908,331 (-76) | 6,715 (0) | 912,000 / 912,000 / 7,100 |
| `pure-defs` | 908,898 -> 908,822 (-76) | 908,820 -> 908,744 (-76) | 6,646 (0) | 913,000 / 913,000 / 7,000 |
| `keyword-lookups` | 908,572 -> 908,496 (-76) | 908,572 -> 908,496 (-76) | 68,231 -> 68,208 (-23) | 913,000 / 913,000 / 68,600 |
| `constant-literals` | 908,379 -> 908,303 (-76) | 908,379 -> 908,303 (-76) | 46,870 (0) | 912,000 / 912,000 / 47,200 |
| `constant-lookups` | 908,742 -> 908,666 (-76) | 908,742 -> 908,666 (-76) | 5,337 (0) | 913,000 / 913,000 / 5,400 |
| `three-records` | 910,416 -> 910,340 (-76) | 910,416 -> 910,340 (-76) | 6,708 (0) | 914,000 / 914,000 / 7,100 |
| `eight-records` | 918,533 -> 918,457 (-76) | 918,533 -> 918,457 (-76) | 49,607 -> 49,593 (-14) | 923,000 / 923,000 / 50,000 |
| `constant-keys` | 908,590 -> 908,514 (-76) | 908,590 -> 908,514 (-76) | 88,923 -> 88,906 (-17) | 913,000 / 913,000 / 89,300 |
| `event-maps` | 908,112 -> 908,036 (-76) | 908,112 -> 908,036 (-76) | 66,165 (0) | 912,000 / 912,000 / 66,500 |
| `vector-only` | 907,697 -> 907,621 (-76) | 907,697 -> 907,621 (-76) | 7,568 -> 7,506 (-62) | 912,000 / 912,000 / 7,600 |
| `keyword-only` | 907,665 -> 907,589 (-76) | 907,665 -> 907,589 (-76) | 4,819 (0) | 912,000 / 912,000 / 4,900 |
| `map-only` | 907,703 -> 907,627 (-76) | 907,703 -> 907,627 (-76) | 16,571 (0) | 912,000 / 912,000 / 16,700 |
| `atom-str` | 907,713 -> 907,637 (-76) | 907,713 -> 907,637 (-76) | 5,697 (0) | 912,000 / 912,000 / 5,800 |
| `set-only` | 907,734 -> 907,658 (-76) | 907,734 -> 907,658 (-76) | 9,638 (0) | 912,000 / 912,000 / 9,700 |
| `mapv-count` | 907,725 -> 907,649 (-76) | 907,725 -> 907,649 (-76) | 68,170 -> 68,106 (-64) | 912,000 / 912,000 / 68,600 |
| `raw-js` | 908,452 -> 908,376 (-76) | 908,452 -> 908,376 (-76) | 26 (0) | 912,000 / 912,000 / 100 |
| `multi-arity` | 910,266 -> 910,190 (-76) | 910,266 -> 910,190 (-76) | 312 (0) | 914,000 / 914,000 / 400 |
| `closed-params` | 909,952 -> 909,876 (-76) | 909,952 -> 909,876 (-76) | 18,886 -> 18,822 (-64) | 914,000 / 914,000 / 19,300 |
| `debug-logging` | 908,711 -> 908,635 (-76) | 908,711 -> 908,635 (-76) | 31 (0) | 913,000 / 913,000 / 100 |
| `local-arities` | 910,724 -> 910,648 (-76) | 910,724 -> 910,648 (-76) | 486 (0) | 915,000 / 915,000 / 500 |
| `callbacks` | 909,398 -> 909,322 (-76) | 909,398 -> 909,322 (-76) | 70,777 -> 70,763 (-14) | 913,000 / 913,000 / 71,400 |
| `protocol-params` | 910,675 -> 910,599 (-76) | 910,675 -> 910,599 (-76) | 80,169 -> 80,155 (-14) | 915,000 / 915,000 / 80,800 |
| `defmulti` | 908,223 -> 908,147 (-76) | 908,223 -> 908,147 (-76) | 20,473 (0) | 912,000 / 912,000 / 20,600 |
| `extended-classes` | 908,824 -> 908,748 (-76) | 908,824 -> 908,748 (-76) | 69,694 -> 69,677 (-17) | 913,000 / 913,000 / 71,000 |
| `features` | 926,466 -> 926,390 (-76) | 926,466 -> 926,390 (-76) | 150,027 -> 150,010 (-17) | 930,000 / 930,000 / 151,000 |
| `features-direct` | 925,657 -> 925,581 (-76) | 925,657 -> 925,581 (-76) | 149,637 -> 149,620 (-17) | 930,000 / 930,000 / 150,000 |
| `loadable-site` | 908,768 -> 908,692 (-76) | 908,638 -> 908,562 (-76) | 923 (0) | 913,000 / 913,000 / 1,000 |
| `direct-site` | 908,200 -> 908,124 (-76) | 908,200 -> 908,124 (-76) | 272 (0) | 912,000 / 912,000 / 300 |
| `cljs-test-require` | 999,225 -> 999,149 (-76) | 941,002 -> 940,926 (-76) | 165 (0) | 1,003,000 / 945,000 / 200 |
| `cljs-test-one` | 1,002,717 -> 1,002,641 (-76) | 959,753 -> 959,677 (-76) | 160,366 -> 160,310 (-56) | 1,007,000 / 964,000 / 160,900 |
| `cljs-pprint-only` | 1,383,211 -> 1,383,135 (-76) | 1,383,211 -> 1,383,135 (-76) | 197,277 -> 197,263 (-14) | 1,394,000 / 1,394,000 / 197,900 |
| `cljs-pprint-format` | 1,382,816 -> 1,382,740 (-76) | 1,382,816 -> 1,382,740 (-76) | 254,616 -> 254,532 (-84) | 1,394,000 / 1,394,000 / 255,300 |
| `cljs-math-basic` | 952,564 -> 952,488 (-76) | 914,719 -> 914,643 (-76) | 28,411 (0) | 957,000 / 919,000 / 29,000 |
| `cljs-math-require` | 952,420 -> 952,344 (-76) | 912,525 -> 912,449 (-76) | 156 (0) | 956,000 / 917,000 / 200 |
| `clojure-core-protocols` | 909,869 -> 909,793 (-76) | 909,869 -> 909,793 (-76) | 69,183 -> 69,169 (-14) | 914,000 / 914,000 / 69,600 |
| `clojure-datafy` | 912,039 -> 911,963 (-76) | 912,039 -> 911,963 (-76) | 84,530 -> 84,516 (-14) | 916,000 / 916,000 / 85,000 |
| `clojure-datafy-require` | 911,757 -> 911,681 (-76) | 911,157 -> 911,081 (-76) | 159 (0) | 916,000 / 915,000 / 200 |
| `clojure-zip` | 927,724 -> 927,648 (-76) | 914,781 -> 914,705 (-76) | 103,980 -> 103,913 (-67) | 932,000 / 919,000 / 104,500 |
| `clojure-data` | 948,472 -> 948,396 (-76) | 930,407 -> 930,331 (-76) | 132,445 -> 132,422 (-23) | 952,000 / 934,000 / 133,000 |
| `std-all-five` | 1,019,309 -> 1,019,233 (-76) | 949,730 -> 949,654 (-76) | 155,028 -> 154,955 (-73) | 1,023,000 / 954,000 / 155,700 |
| `seq-to-map-destructuring` | 908,824 -> 908,748 (-76) | 908,824 -> 908,748 (-76) | 57,730 (0) | 913,000 / 913,000 / 58,000 |
| `record-dissoc-with-into` | 910,209 -> 910,133 (-76) | 910,209 -> 910,133 (-76) | 128,320 -> 128,303 (-17) | 914,000 / 914,000 / 128,900 |
| `var-extend-only` | 908,212 -> 908,136 (-76) | 908,212 -> 908,136 (-76) | 5,277 (0) | 912,000 / 912,000 / 5,400 |
| `vary-meta-as-value` | 908,081 -> 908,005 (-76) | 908,081 -> 908,005 (-76) | 68,363 -> 68,296 (-67) | 912,000 / 912,000 / 68,900 |
| `vary-meta-many-sites` | 909,887 -> 909,811 (-76) | 909,887 -> 909,811 (-76) | 74,328 -> 74,305 (-23) | 914,000 / 914,000 / 74,900 |
| `vary-meta-dead-assoc-fn` | 909,306 -> 909,230 (-76) | 909,306 -> 909,230 (-76) | 78,634 -> 78,611 (-23) | 913,000 / 913,000 / 79,300 |
| `implements-with-meta-both-branches` | 908,338 -> 908,262 (-76) | 908,338 -> 908,262 (-76) | 65,944 -> 65,927 (-17) | 912,000 / 912,000 / 66,500 |
| `implements-with-meta-fn-param` | 908,650 -> 908,574 (-76) | 908,650 -> 908,574 (-76) | 78,742 -> 78,678 (-64) | 913,000 / 913,000 / 79,000 |
| `remove-2arity-list` | 907,802 -> 907,726 (-76) | 907,802 -> 907,726 (-76) | 23,420 (0) | 912,000 / 912,000 / 23,600 |
| `filter-2arity-list` | 907,802 -> 907,726 (-76) | 907,802 -> 907,726 (-76) | 23,295 (0) | 912,000 / 912,000 / 23,400 |
| `filter-both-arities` | 907,990 -> 907,914 (-76) | 907,990 -> 907,914 (-76) | 68,208 -> 68,144 (-64) | 912,000 / 912,000 / 69,000 |
| `filter-1arity-only` | 907,863 -> 907,787 (-76) | 907,863 -> 907,787 (-76) | 67,406 -> 67,342 (-64) | 912,000 / 912,000 / 68,000 |
| `filter-as-value` | 907,954 -> 907,878 (-76) | 907,954 -> 907,878 (-76) | 75,743 -> 75,676 (-67) | 912,000 / 912,000 / 77,000 |
| `disj-with-meta-all-types` | 910,807 -> 910,731 (-76) | 910,807 -> 910,731 (-76) | 188,750 -> 188,729 (-21) | 914,000 / 914,000 / 189,100 |
| `literal-var-direct` | 908,432 -> 908,356 (-76) | 908,432 -> 908,356 (-76) | 196 (0) | 912,000 / 912,000 / 200 |

### Part 2b: Head-to-head timing comparison (`cb6d41eae` vs `e9bfe3c47`, unreserved, 11 alternated rounds)
Run command: `bb benchmarks/post-construction-writes.bb --time-only --base target/bench/light-cljs-master-cb6d41ea --branch target/bench/light-cljs-branch-e9bfe3c4 --groups c-hashed,c-hashed-h,e-uuid,e-uuid-h,b-sv --rounds 11` (1-min load average, unreserved: compile `3.39`, run `3.28 -> 3.34`; `19/19` checksums identical across base, branch, levels, modes, and rounds). Covers every value kind passing through the modified helpers (`makeVector`/`vectorTrie`/`vectorFromArray`: plain small & large vectors, constant vectors, `subvec`; `UUIDCell`: create, `=`, `.-uuid`, `hash`).

Summary: **`0/114` rows non-overlapping slower**, **`16/114` rows non-overlapping faster** (all `e-uuid-create` `9.4x`–`40.0x` faster, all `e-uuid-eq` `1.52x`–`5.26x` faster, and all mixed `e-uuid-field` `1.36x`–`20.7x` faster).

#### Level `none` — `iso` (unreserved, 11 alternated rounds)
| Site | Case | N | Base ns/op (min-max) | Branch ns/op (min-max) | Branch/Base | Overlap? |
|---|---|---:|---:|---:|---:|---|
| b | `b-sv-meta` | 2000000 | 38.92 (37.06-40.51) | 38.76 (36.76-42.39) | 0.996x | overlap |
| b | `b-sv-with-meta-nil` | 1000000 | 55.16 (53.00-58.22) | 54.92 (53.08-60.95) | 0.996x | overlap |
| b | `b-sv-hash` | 1000000 | 37.82 (36.79-41.50) | 38.85 (36.69-46.42) | 1.027x | overlap |
| b | `b-sv-eq` | 300000 | 241.6 (232.0-255.5) | 244.7 (232.6-261.6) | 1.013x | overlap |
| b | `b-sv-nth` | 2000000 | 49.03 (47.34-51.39) | 50.27 (46.57-51.69) | 1.025x | overlap |
| b | `b-sv-count` | 2000000 | 38.46 (36.15-42.57) | 37.52 (36.39-39.05) | 0.976x | overlap |
| b | `b-sv-reduce` | 300000 | 55.70 (55.02-62.25) | 55.69 (54.51-63.33) | 1.000x | overlap |
| c | `c-vec-meta` | 2000000 | 38.28 (36.72-42.17) | 38.42 (36.50-41.81) | 1.003x | overlap |
| c | `c-vec-eq` | 500000 | 68.82 (66.41-79.81) | 68.15 (65.74-76.12) | 0.990x | overlap |
| c | `c-vec-conj` | 500000 | 58.61 (55.93-65.32) | 59.08 (56.41-64.82) | 1.008x | overlap |
| c | `c-vec-assoc` | 500000 | 57.64 (55.22-63.19) | 56.36 (55.07-59.17) | 0.978x | overlap |
| c | `c-vec-nth` | 2000000 | 46.78 (44.76-49.23) | 46.71 (45.09-50.64) | 0.999x | overlap |
| c | `c-vec-hash` | 1000000 | 37.69 (36.53-43.13) | 37.88 (37.16-40.59) | 1.005x | overlap |
| c | `c-vec-build-small` | 500000 | 57.57 (55.03-63.56) | 58.02 (55.47-63.05) | 1.008x | overlap |
| c | `c-vec-build-large` | 100000 | 701.9 (657.2-769.9) | 677.3 (648.2-753.7) | 0.965x | overlap |
| e | `e-uuid-eq` | 1000000 | 109.6 (105.0-116.4) | 62.30 (61.39-66.21) | **0.569x** | faster (no overlap) |
| e | `e-uuid-field` | 1000000 | 30.92 (29.30-32.63) | 30.44 (29.54-33.39) | 0.985x | overlap |
| e | `e-uuid-create` | 200000 | 500.5 (457.3-543.7) | 49.82 (48.92-56.16) | **0.100x** | faster (no overlap) |
| e | `e-uuid-hash` | 1000000 | 58.35 (57.08-61.19) | 58.21 (56.60-61.24) | 0.998x | overlap |

#### Level `none` — `mix-fwd` (unreserved, 11 alternated rounds)
| Site | Case | N | Base ns/op (min-max) | Branch ns/op (min-max) | Branch/Base | Overlap? |
|---|---|---:|---:|---:|---:|---|
| b | `b-sv-meta` | 2000000 | 38.98 (36.85-40.66) | 39.50 (37.09-41.82) | 1.013x | overlap |
| b | `b-sv-with-meta-nil` | 1000000 | 56.39 (54.91-57.17) | 56.98 (55.45-60.56) | 1.010x | overlap |
| b | `b-sv-hash` | 1000000 | 38.22 (36.44-41.60) | 39.00 (36.89-40.90) | 1.021x | overlap |
| b | `b-sv-eq` | 300000 | 242.1 (235.3-282.1) | 252.2 (234.7-267.9) | 1.042x | overlap |
| b | `b-sv-nth` | 2000000 | 49.96 (47.52-55.43) | 50.45 (47.29-52.69) | 1.010x | overlap |
| b | `b-sv-count` | 2000000 | 38.81 (36.50-41.57) | 37.62 (36.50-41.44) | 0.969x | overlap |
| b | `b-sv-reduce` | 300000 | 57.83 (55.18-65.16) | 56.90 (55.55-63.36) | 0.984x | overlap |
| c | `c-vec-meta` | 2000000 | 39.02 (36.33-40.89) | 38.19 (36.96-41.06) | 0.979x | overlap |
| c | `c-vec-eq` | 500000 | 66.87 (65.04-71.90) | 68.11 (65.01-74.83) | 1.019x | overlap |
| c | `c-vec-conj` | 500000 | 58.27 (54.62-62.26) | 58.00 (55.72-66.52) | 0.995x | overlap |
| c | `c-vec-assoc` | 500000 | 57.65 (53.59-64.64) | 59.06 (54.13-62.08) | 1.025x | overlap |
| c | `c-vec-nth` | 2000000 | 48.37 (45.73-54.00) | 47.03 (45.66-50.90) | 0.972x | overlap |
| c | `c-vec-hash` | 1000000 | 37.96 (36.63-42.08) | 38.66 (36.92-42.88) | 1.018x | overlap |
| c | `c-vec-build-small` | 500000 | 55.74 (55.02-63.42) | 57.73 (55.38-61.86) | 1.036x | overlap |
| c | `c-vec-build-large` | 100000 | 677.1 (656.1-787.9) | 692.1 (650.8-742.5) | 1.022x | overlap |
| e | `e-uuid-eq` | 1000000 | 118.0 (113.3-125.4) | 77.53 (75.78-85.74) | **0.657x** | faster (no overlap) |
| e | `e-uuid-field` | 1000000 | 43.05 (41.46-45.78) | 30.83 (29.22-34.46) | **0.716x** | faster (no overlap) |
| e | `e-uuid-create` | 200000 | 489.2 (453.8-510.7) | 52.44 (50.66-58.91) | **0.107x** | faster (no overlap) |
| e | `e-uuid-hash` | 1000000 | 57.67 (56.60-61.18) | 58.40 (55.92-63.84) | 1.013x | overlap |

#### Level `none` — `mix-rev` (unreserved, 11 alternated rounds)
| Site | Case | N | Base ns/op (min-max) | Branch ns/op (min-max) | Branch/Base | Overlap? |
|---|---|---:|---:|---:|---:|---|
| b | `b-sv-meta` | 2000000 | 37.77 (36.67-40.45) | 37.99 (36.44-40.13) | 1.006x | overlap |
| b | `b-sv-with-meta-nil` | 1000000 | 55.95 (54.56-60.54) | 56.63 (54.56-60.26) | 1.012x | overlap |
| b | `b-sv-hash` | 1000000 | 37.97 (36.44-43.30) | 39.02 (36.62-41.79) | 1.028x | overlap |
| b | `b-sv-eq` | 300000 | 244.8 (233.6-264.4) | 248.3 (233.4-264.0) | 1.014x | overlap |
| b | `b-sv-nth` | 2000000 | 48.79 (46.77-50.42) | 48.94 (47.38-51.99) | 1.003x | overlap |
| b | `b-sv-count` | 2000000 | 38.35 (36.48-42.02) | 37.44 (36.67-41.04) | 0.976x | overlap |
| b | `b-sv-reduce` | 300000 | 55.20 (53.27-62.84) | 56.10 (53.79-65.03) | 1.016x | overlap |
| c | `c-vec-meta` | 2000000 | 37.86 (37.13-42.20) | 38.47 (37.13-39.10) | 1.016x | overlap |
| c | `c-vec-eq` | 500000 | 68.19 (66.43-75.19) | 68.22 (65.10-76.09) | 1.000x | overlap |
| c | `c-vec-conj` | 500000 | 56.71 (55.13-60.76) | 57.02 (55.56-64.87) | 1.005x | overlap |
| c | `c-vec-assoc` | 500000 | 57.13 (54.74-59.12) | 57.12 (56.01-63.05) | 1.000x | overlap |
| c | `c-vec-nth` | 2000000 | 48.75 (45.94-50.84) | 46.54 (45.42-48.15) | 0.955x | overlap |
| c | `c-vec-hash` | 1000000 | 37.67 (36.39-40.55) | 38.26 (36.61-42.60) | 1.015x | overlap |
| c | `c-vec-build-small` | 500000 | 56.56 (54.57-59.28) | 56.76 (54.61-58.36) | 1.004x | overlap |
| c | `c-vec-build-large` | 100000 | 680.6 (652.5-746.6) | 673.2 (653.8-718.8) | 0.989x | overlap |
| e | `e-uuid-eq` | 1000000 | 108.8 (105.8-115.4) | 64.10 (61.34-69.69) | **0.589x** | faster (no overlap) |
| e | `e-uuid-field` | 1000000 | 42.53 (41.11-49.93) | 31.17 (29.53-35.47) | **0.733x** | faster (no overlap) |
| e | `e-uuid-create` | 200000 | 481.5 (447.9-517.5) | 49.54 (46.93-54.10) | **0.103x** | faster (no overlap) |
| e | `e-uuid-hash` | 1000000 | 58.19 (55.98-61.61) | 58.93 (56.34-63.46) | 1.013x | overlap |

#### Level `advanced` — `iso` (unreserved, 11 alternated rounds)
| Site | Case | N | Base ns/op (min-max) | Branch ns/op (min-max) | Branch/Base | Overlap? |
|---|---|---:|---:|---:|---:|---|
| b | `b-sv-meta` | 2000000 | 2.30 (2.13-2.54) | 2.28 (2.13-2.40) | 0.994x | overlap |
| b | `b-sv-with-meta-nil` | 1000000 | 7.97 (7.63-9.20) | 7.88 (7.56-9.03) | 0.989x | overlap |
| b | `b-sv-hash` | 1000000 | 2.04 (1.90-2.13) | 2.04 (1.89-2.27) | 1.000x | overlap |
| b | `b-sv-eq` | 300000 | 203.1 (194.1-235.1) | 198.8 (192.2-216.1) | 0.979x | overlap |
| b | `b-sv-nth` | 2000000 | 4.77 (4.68-4.92) | 4.76 (4.56-4.90) | 0.999x | overlap |
| b | `b-sv-count` | 2000000 | 1.60 (1.51-1.87) | 1.57 (1.48-1.67) | 0.981x | overlap |
| b | `b-sv-reduce` | 300000 | 15.22 (14.21-16.46) | 15.92 (14.68-18.58) | 1.046x | overlap |
| c | `c-vec-meta` | 2000000 | 2.38 (2.20-2.62) | 2.36 (2.14-2.79) | 0.991x | overlap |
| c | `c-vec-eq` | 500000 | 30.71 (29.99-32.75) | 31.52 (29.08-34.93) | 1.027x | overlap |
| c | `c-vec-conj` | 500000 | 17.17 (15.96-21.27) | 17.32 (16.11-21.25) | 1.009x | overlap |
| c | `c-vec-assoc` | 500000 | 14.87 (14.46-15.47) | 14.92 (14.21-15.37) | 1.003x | overlap |
| c | `c-vec-nth` | 2000000 | 2.53 (2.36-2.93) | 2.53 (2.39-2.99) | 1.000x | overlap |
| c | `c-vec-hash` | 1000000 | 2.02 (1.90-2.31) | 1.98 (1.89-2.21) | 0.982x | overlap |
| c | `c-vec-build-small` | 500000 | 10.47 (9.93-12.35) | 10.56 (10.10-11.91) | 1.009x | overlap |
| c | `c-vec-build-large` | 100000 | 473.7 (453.8-500.3) | 480.5 (455.0-523.0) | 1.014x | overlap |
| e | `e-uuid-eq` | 1000000 | 45.49 (44.12-52.91) | 8.62 (8.35-12.32) | **0.190x** | faster (no overlap) |
| e | `e-uuid-field` | 1000000 | 0.53 (0.50-0.65) | 0.55 (0.50-0.63) | 1.039x | overlap |
| e | `e-uuid-create` | 200000 | 426.0 (418.5-469.4) | 12.16 (11.47-14.30) | **0.029x** | faster (no overlap) |
| e | `e-uuid-hash` | 1000000 | 6.30 (5.98-6.98) | 6.29 (5.94-7.17) | 0.999x | overlap |

#### Level `advanced` — `mix-fwd` (unreserved, 11 alternated rounds)
| Site | Case | N | Base ns/op (min-max) | Branch ns/op (min-max) | Branch/Base | Overlap? |
|---|---|---:|---:|---:|---:|---|
| b | `b-sv-meta` | 2000000 | 2.19 (2.10-2.40) | 2.24 (2.10-2.61) | 1.024x | overlap |
| b | `b-sv-with-meta-nil` | 1000000 | 7.94 (7.76-8.95) | 8.11 (7.80-9.09) | 1.022x | overlap |
| b | `b-sv-hash` | 1000000 | 1.91 (1.85-2.39) | 1.91 (1.89-2.43) | 0.998x | overlap |
| b | `b-sv-eq` | 300000 | 187.6 (183.3-210.6) | 194.6 (185.9-204.2) | 1.038x | overlap |
| b | `b-sv-nth` | 2000000 | 4.68 (4.60-4.90) | 4.72 (4.63-5.22) | 1.007x | overlap |
| b | `b-sv-count` | 2000000 | 1.62 (1.50-1.68) | 1.64 (1.59-1.80) | 1.013x | overlap |
| b | `b-sv-reduce` | 300000 | 16.25 (15.54-18.83) | 16.37 (15.96-18.08) | 1.007x | overlap |
| c | `c-vec-meta` | 2000000 | 2.28 (2.11-2.61) | 2.18 (2.10-2.39) | 0.953x | overlap |
| c | `c-vec-eq` | 500000 | 31.39 (30.38-36.16) | 31.03 (29.22-32.72) | 0.989x | overlap |
| c | `c-vec-conj` | 500000 | 20.47 (18.29-23.69) | 19.72 (18.31-24.25) | 0.964x | overlap |
| c | `c-vec-assoc` | 500000 | 16.39 (15.98-19.65) | 16.27 (15.74-18.33) | 0.993x | overlap |
| c | `c-vec-nth` | 2000000 | 2.56 (2.46-2.93) | 2.61 (2.55-2.91) | 1.017x | overlap |
| c | `c-vec-hash` | 1000000 | 1.78 (1.76-2.05) | 1.90 (1.76-2.18) | 1.065x | overlap |
| c | `c-vec-build-small` | 500000 | 9.51 (9.13-11.68) | 9.58 (9.03-11.28) | 1.007x | overlap |
| c | `c-vec-build-large` | 100000 | 465.2 (452.5-558.4) | 478.0 (458.9-552.5) | 1.027x | overlap |
| e | `e-uuid-eq` | 1000000 | 55.68 (52.98-58.96) | 16.43 (16.03-18.43) | **0.295x** | faster (no overlap) |
| e | `e-uuid-field` | 1000000 | 11.05 (10.36-11.84) | 0.54 (0.49-0.66) | **0.049x** | faster (no overlap) |
| e | `e-uuid-create` | 200000 | 425.2 (415.1-451.3) | 15.95 (14.12-20.49) | **0.038x** | faster (no overlap) |
| e | `e-uuid-hash` | 1000000 | 6.21 (5.97-6.91) | 6.25 (6.01-6.71) | 1.008x | overlap |

#### Level `advanced` — `mix-rev` (unreserved, 11 alternated rounds)
| Site | Case | N | Base ns/op (min-max) | Branch ns/op (min-max) | Branch/Base | Overlap? |
|---|---|---:|---:|---:|---:|---|
| b | `b-sv-meta` | 2000000 | 2.29 (2.16-2.64) | 2.31 (2.26-2.42) | 1.007x | overlap |
| b | `b-sv-with-meta-nil` | 1000000 | 7.82 (7.74-9.11) | 7.96 (7.75-8.21) | 1.018x | overlap |
| b | `b-sv-hash` | 1000000 | 1.89 (1.74-2.23) | 1.87 (1.76-1.95) | 0.994x | overlap |
| b | `b-sv-eq` | 300000 | 198.8 (188.9-216.8) | 195.8 (185.5-212.1) | 0.985x | overlap |
| b | `b-sv-nth` | 2000000 | 4.76 (4.61-5.22) | 4.82 (4.61-5.15) | 1.013x | overlap |
| b | `b-sv-count` | 2000000 | 1.57 (1.50-1.79) | 1.59 (1.49-1.67) | 1.012x | overlap |
| b | `b-sv-reduce` | 300000 | 15.64 (14.33-17.52) | 15.25 (14.21-15.89) | 0.975x | overlap |
| c | `c-vec-meta` | 2000000 | 2.30 (2.14-2.53) | 2.35 (2.26-2.54) | 1.023x | overlap |
| c | `c-vec-eq` | 500000 | 31.54 (30.62-35.68) | 31.34 (30.34-34.17) | 0.994x | overlap |
| c | `c-vec-conj` | 500000 | 15.97 (15.62-18.21) | 16.81 (15.38-19.46) | 1.053x | overlap |
| c | `c-vec-assoc` | 500000 | 14.36 (14.09-16.35) | 14.45 (13.94-16.88) | 1.006x | overlap |
| c | `c-vec-nth` | 2000000 | 2.62 (2.51-3.15) | 2.74 (2.59-3.04) | 1.047x | overlap |
| c | `c-vec-hash` | 1000000 | 1.86 (1.74-2.20) | 1.86 (1.79-2.10) | 1.002x | overlap |
| c | `c-vec-build-small` | 500000 | 9.49 (9.02-11.53) | 12.03 (9.17-13.87) | 1.267x | overlap |
| c | `c-vec-build-large` | 100000 | 474.1 (450.9-545.6) | 480.1 (456.0-530.1) | 1.013x | overlap |
| e | `e-uuid-eq` | 1000000 | 55.65 (53.40-60.50) | 17.36 (16.68-20.31) | **0.312x** | faster (no overlap) |
| e | `e-uuid-field` | 1000000 | 10.78 (10.28-13.05) | 0.52 (0.49-0.66) | **0.048x** | faster (no overlap) |
| e | `e-uuid-create` | 200000 | 439.1 (410.4-459.3) | 10.97 (10.50-12.74) | **0.025x** | faster (no overlap) |
| e | `e-uuid-hash` | 1000000 | 6.21 (5.91-7.12) | 6.32 (6.09-7.45) | 1.018x | overlap |

#### Rows `>= 1.02x` slower (`20/114`, all overlapping)
Note on `c-vec-build-small` (`advanced` `mix-rev` `1.267x`, `9.49` vs `12.03 ns/op`, overlapping `9.02-11.53` vs `9.17-13.87`): V8 `--trace-turbo-inlining` confirmed `base` and `branch` inline `makeVector`, `vectorTrie`, and `VectorCell` identically (`10.03` vs `10.04 ns/op` under isolated trace); the `mix-rev` spread comes from minor-GC Scavenge phase variance in the allocation loop (`iso` `1.009x`, `mix-fwd` `1.007x`).

| Level | Mode | Case | N | Base ns/op (min-max) | Branch ns/op (min-max) | Branch/Base | Overlap? | `iso` | `mix-fwd` | `mix-rev` |
|---|---|---|---:|---:|---:|---:|---|---|---|---|
| `none` | `iso` | `b-sv-hash` | 1000000 | 37.82 (36.79-41.50) | 38.85 (36.69-46.42) | 1.027x | overlap | 1.027x (slower) | 1.021x (slower) | 1.028x (slower) |
| `none` | `iso` | `b-sv-nth` | 2000000 | 49.03 (47.34-51.39) | 50.27 (46.57-51.69) | 1.025x | overlap | 1.025x (slower) | 1.010x (slower) | 1.003x (slower) |
| `none` | `mix-fwd` | `b-sv-hash` | 1000000 | 38.22 (36.44-41.60) | 39.00 (36.89-40.90) | 1.021x | overlap | 1.027x (slower) | 1.021x (slower) | 1.028x (slower) |
| `none` | `mix-fwd` | `b-sv-eq` | 300000 | 242.1 (235.3-282.1) | 252.2 (234.7-267.9) | 1.042x | overlap | 1.013x (slower) | 1.042x (slower) | 1.014x (slower) |
| `none` | `mix-fwd` | `c-vec-assoc` | 500000 | 57.65 (53.59-64.64) | 59.06 (54.13-62.08) | 1.025x | overlap | 0.978x (faster) | 1.025x (slower) | 1.000x (faster) |
| `none` | `mix-fwd` | `c-vec-build-small` | 500000 | 55.74 (55.02-63.42) | 57.73 (55.38-61.86) | 1.036x | overlap | 1.008x (slower) | 1.036x (slower) | 1.004x (slower) |
| `none` | `mix-fwd` | `c-vec-build-large` | 100000 | 677.1 (656.1-787.9) | 692.1 (650.8-742.5) | 1.022x | overlap | 0.965x (faster) | 1.022x (slower) | 0.989x (faster) |
| `none` | `mix-rev` | `b-sv-hash` | 1000000 | 37.97 (36.44-43.30) | 39.02 (36.62-41.79) | 1.028x | overlap | 1.027x (slower) | 1.021x (slower) | 1.028x (slower) |
| `advanced` | `iso` | `b-sv-reduce` | 300000 | 15.22 (14.21-16.46) | 15.92 (14.68-18.58) | 1.046x | overlap | 1.046x (slower) | 1.007x (slower) | 0.975x (faster) |
| `advanced` | `iso` | `c-vec-eq` | 500000 | 30.71 (29.99-32.75) | 31.52 (29.08-34.93) | 1.027x | overlap | 1.027x (slower) | 0.989x (faster) | 0.994x (faster) |
| `advanced` | `iso` | `e-uuid-field` | 1000000 | 0.53 (0.50-0.65) | 0.55 (0.50-0.63) | 1.039x | overlap | 1.039x (slower) | 0.049x (faster) | 0.048x (faster) |
| `advanced` | `mix-fwd` | `b-sv-meta` | 2000000 | 2.19 (2.10-2.40) | 2.24 (2.10-2.61) | 1.024x | overlap | 0.994x (faster) | 1.024x (slower) | 1.007x (slower) |
| `advanced` | `mix-fwd` | `b-sv-with-meta-nil` | 1000000 | 7.94 (7.76-8.95) | 8.11 (7.80-9.09) | 1.022x | overlap | 0.989x (faster) | 1.022x (slower) | 1.018x (slower) |
| `advanced` | `mix-fwd` | `b-sv-eq` | 300000 | 187.6 (183.3-210.6) | 194.6 (185.9-204.2) | 1.038x | overlap | 0.979x (faster) | 1.038x (slower) | 0.985x (faster) |
| `advanced` | `mix-fwd` | `c-vec-hash` | 1000000 | 1.78 (1.76-2.05) | 1.90 (1.76-2.18) | 1.065x | overlap | 0.982x (faster) | 1.065x (slower) | 1.002x (slower) |
| `advanced` | `mix-fwd` | `c-vec-build-large` | 100000 | 465.2 (452.5-558.4) | 478.0 (458.9-552.5) | 1.027x | overlap | 1.014x (slower) | 1.027x (slower) | 1.013x (slower) |
| `advanced` | `mix-rev` | `c-vec-meta` | 2000000 | 2.30 (2.14-2.53) | 2.35 (2.26-2.54) | 1.023x | overlap | 0.991x (faster) | 0.953x (faster) | 1.023x (slower) |
| `advanced` | `mix-rev` | `c-vec-conj` | 500000 | 15.97 (15.62-18.21) | 16.81 (15.38-19.46) | 1.053x | overlap | 1.009x (slower) | 0.964x (faster) | 1.053x (slower) |
| `advanced` | `mix-rev` | `c-vec-nth` | 2000000 | 2.62 (2.51-3.15) | 2.74 (2.59-3.04) | 1.047x | overlap | 1.000x (slower) | 1.017x (slower) | 1.047x (slower) |
| `advanced` | `mix-rev` | `c-vec-build-small` | 500000 | 9.49 (9.02-11.53) | 12.03 (9.17-13.87) | 1.267x | overlap | 1.009x (slower) | 1.007x (slower) | 1.267x (slower) |

#### Non-enumerable `uuidPrototype` spot-check (`e9bfe3c47` vs `f0c93a3798b361c2`, `advanced`, unreserved, 5 alternated rounds)
Run command: `bb benchmarks/post-construction-writes.bb --time-only --base target/bench/light-cljs-branch-e9bfe3c4 --branch target/bench/light-cljs-branch-phaseb --groups e-uuid,e-uuid-h --rounds 5` (1-min load `5.75 -> 5.61`, `4/4` checksums identical; no new 11-round run needed for moving `uuid`/`__hash` to `Object.defineProperties` on `uuidPrototype`). Summary: **`0/12` rows non-overlapping slower** (`e-uuid-create`: `0.924x` iso `13.23 -> 12.22`, `0.948x` fwd `14.90 -> 14.12`, `0.970x` rev `11.57 -> 11.22`; `e-uuid-eq`: `0.953x` iso `9.12 -> 8.69`, `1.045x` fwd `16.21 -> 16.94`, `1.015x` rev `16.94 -> 17.20`, all overlapping).

- **Verdict:** Zero raw size growth (**0 of 63 grow raw** at `none`, `prepare`, or `advanced`; `63/63` shrink `-76 B` at `none`/`prepare`, `30/63` shrink `-14 B` to `-84 B` at `advanced`, `33/63` unchanged; zero ceilings raised), constant-vector `c1-hashed-vec-no-hash` field-constness deopts reduced **`7 -> 0`** (all `9` fixed-site probes `a1`, `a3`, `b1`–`b4`, `c1`, `e1`, `e1b` pass deterministically with `0` field-constness deopts), **`0/114` rows non-overlapping slower** in the 11-round comparison on `e9bfe3c47`, **`16/114` rows non-overlapping faster** (`e-uuid-create` `9.4x`–`40.0x` faster, `e-uuid-eq` `1.52x`–`5.26x` faster, mixed `e-uuid-field` `1.36x`–`20.7x` faster), and `0/12` non-overlapping slower in the 5-round spot-check for non-enumerable `uuidPrototype`. All other surviving candidates (`e2`–`e5`, `f1`, `f2`, non-vector `hashed`; `e2` tracked in follow-up `light-cljs-1239`) and lazy-cache controls (`z1`, `z2`) were measured and left unchanged.


## Support lazy sequence tails in `apply` on variadic `IFn` and `MultiFn` (`light-cljs-1236`)

Measured on fresh release `light-cljs` V8 binaries built after `touch src/js_runtime.js build.rs`: baseline `master` `7c499237c` (`target/bench/light-cljs-master-7c499237`, SHA-256 `22ae9edfc5617b4cb238f405ba358c3e614eacfd8c2fff6662e7d686bfbd88b0`) and branch code commit `b0a9cee03` (`target/bench/light-cljs-branch-b0a9cee0`, SHA-256 `1a8ecaa43c9068c9ed29bd263cb23f1c282c74793ece99c5c89ebfb857c03683`; the follow-up commit recording these numbers edits only `benchmarks/standard-namespaces.md`, so `src/` at `HEAD` is byte-identical to `b0a9cee03`). Both release binaries are kept in `target/bench/` until the pellet is closed. Embedded-runtime probe (`(apply r 1 (bounded))` and `(apply m :k (bounded))`, where `r` is a variadic `reify IFn`, `m` is a variadic `defmulti`, and `bounded` throws `"over-realized"` at element 6, across `none`, `prepare`, and `advanced`): `target/bench/light-cljs-master-7c499237` prints `["over-realized" "over-realized"]` at all three levels, while `target/bench/light-cljs-branch-b0a9cee0` prints `[[1 0] [:k 0]]` at all three levels. Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded before and after every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders. Note: `benchmarks/ifn-subclass-cost.bb` is not present on `master` `7c499237c`.

### Changes, zero-deopt check, own keys, and output sizes

- **Changes (`src/js_runtime.js` only; no post-construction field writes, no runtime latch/flag, no per-value closure, no per-instance registry, no new own property on any cell, user object, or instance; `MultiFn.prototype.call` gains `lazy$LKEY = 1` once at definition time while `MultiFn` instances and `MultiFn.prototype` own keys are unchanged):**
  - Restored `master` verbatim on all hot `apply` and multimethod lookup paths (`apply`, `applyFixed`, `applyFixedLiveArray`, `unwrapFn`, `bestMethod`, `leanMethod`, `leanCode`, `multiState`, `MultiFn.tables` `addMethod`/`getMethod`, and every taken path of `applyDirect`, delegating only the cold `total > 20` arity-error throw to `applyTo(fn, total)`). Removed the earlier `applyCall`, `applyPrefix`, `applyVar`, and `applyLazy` helpers.
  - Added two `when: apply` kind-hook effect units in `src/js_runtime.js`:
    - `MultiFn.apply` (`effect: MultiFn when: apply`): selected in any program with `MultiFn` plus `apply` (omitted otherwise). Sets `MultiFn.prototype.call.lazy$LKEY = 1` once at definition time on the singleton `MultiFn.prototype.call` function object (the only place `lazy$LKEY` is ever set) and installs `kindHooks.applyMulti = (mf, a, t, d) => (typeof (d = mf.dispatch_fn) !== "function" || d.cljs$lang$applyTo) && [a1(multiTarget(mf, a1(d, a, t = seq(t))), a, t)]`, where local helper `a1` dispatches plain variadic JS targets directly via `cljs$lang$applyTo` and delegates non-plain/fixed targets to `apply`. Plain fixed-arity JS dispatch functions (`typeof d === "function" && !d.cljs$lang$applyTo`) return `false` to fall through to `applySlow` so finite tails are realized once rather than twice; variadic JS dispatch functions, `Var`/`MetaFn`/custom-`IFn` dispatch functions, and `MultiFn` dispatch functions realize the tail once via `seq(t)` and consume only the needed lazy prefix. `specify!` and `extend-type MultiFn` overrides replace `mf.call` and dispatch to the override automatically.
    - `installMethods.apply` (`effect: installMethods when: apply`): selected in any program with `apply` plus `installMethods` (omitted otherwise). Installs `kindHooks.applyIFn(fn, a, t, ...)` which reads `ifnMethods(fn)`, `ifnVariadics.get(h)` (`[variadic, minArity]`), and `d = v[0].cljs$lang$applyTo?.delegate$LKEY`, computes the highest overloaded arity `x = Math.max(f = v[1], ...Object.keys(h))`, probes at most `x + 1 - m` tail elements via `boundedCount`, and when `m + boundedCount(...) > x` invokes `typeHooks.applyTo(d, f, t, fn)` with `this === fn`; finite tails at or below `x` fall through so fixed arities win and under-prefix calls throw `Invalid arity: N`. Because `installMethods.apply` calls through `typeHooks.applyTo` and `fnApplyTo.install` waits on `ifnInvokeEntry, installMethods.apply`, programs with `installMethods` + `apply` that define no variadic functions do not pull `fnApplyTo` in (pinned by `runtime_manifest::install_methods_apply_relies_on_fn_apply_to_install`).
  - Updated `fnApplyTo(delegate, fixed, args, self)` to bind `self ?? null` as `this` and prepend `self` when non-null.
  - In `applySlow`, kept `master`'s inline plain-variadic (`if (a) ...`) and fallthrough (`const v = args.concat(toArray(tail))...`) branches untouched, and placed the lazy-tail hook right after the plain-variadic branch: `if (typeof fn === "object" && tail && (!fieldComparisons.on || ((m = tail.cljs$lang$kind$$LKEY) !== 1 && (m | 1) !== 13)) && (h = fn.call) && (h = h.lazy$LKEY ? kindHooks.applyMulti : h.cljs$lang$applyTo && kindHooks.applyIFn) && (h = h(fn, args, tail))) return h[0];`. Placing the eager `Vector`/`List`/`EmptyList` kind skip (`m !== 1 && (m | 1) !== 13` when `fieldComparisons.on`) directly in `applySlow` ahead of reading `fn.call` short-circuits eager vector/list tails before touching `fn.call` at both `none` and `advanced` (including 6-arg list tails that fall past `apply`'s 3-element peel loop). Variadic `IFn` types reuse `call.cljs$lang$applyTo` (which `installMethods` already sets on `master`), so `installMethods` adds zero new properties and introduces no hidden-class transition on `specify!`.
  - Cold/shared compactions kept to maintain 0 raw growth across all 63 fixtures at every optimization level without touching hot `apply`/`MultiFn` fast paths (all explanatory comments in `protocolSlot`, `fnApplyTo`, `installMethods`, `decorateType`, and `defineType` preserved):
    - Cold error-throw helpers (never executed on valid calls; all error types and messages are unchanged from `master`): `noMethod(name)` (`"No protocol method " + name + " defined for this value"`, called by `peek`, `pop`, `rseq`, `meta`, `withMeta`, `ownDeclared`, `conjOwn`, `clone`, `entryKey`, `entryVal`, `nameProtocol`), `transientDead()` (`"Transient used after persistent!"`, called in transient vector/map/set mutation paths), `emptyChunk()` (`"-drop-first of empty chunk"`, called in chunk drop-first paths), `expectedType(name)` (`"Expected " + name`, called in `keywordPrototype` and `symbolPrototype`), and reusing existing `unsupported` in cold error branches of `firstSeq`/`restSeq`/`conjPath`/`assocPath`/`dissocPath`/`programDisj`/`countPath`/`nthPath`.
    - Module-load / type-declaration compactions (run once at startup or type definition): `runtimeKey` (`||=`/`void 0`), `protocolSlot`, `installMethods`, `decorateType`, `defineType`.
    - `applySlow` / cold-arity compactions: `fnApplyTo`, `boundedCount`, `applyTo`, and `applyDirect`'s cold `total > 20` throw were rewritten. Note that `fnApplyTo`, `boundedCount`, and `applyTo` ARE reached from `applySlow`'s plain-variadic branch with an eager vector/list tail at four or more leading arguments or more than 20 arguments; independent fresh-process medians there (`ns/call`, `master` vs. branch): 6-argument list tail `92.5 -> 89.8`, 21-argument vector tail `159.8 -> 152.6`, 3-argument lazy tail `126.2 -> 127.8`, direct multimethod call `150.7 -> 146.1`, `get-method`/`methods` `152.9 -> 150.0`.
  - Bounded lazy-seq tests (`tests/compiler/lazy_variadic_ifn_apply.rs`, `tests/support/js_runtime.test.js`): use `concat` wrappers over a throwing tail for the `Range` and `Repeat` cases, and real `cycle` and `iterate` values (whose input tail or step throws past the bound) for `Cycle` and `Iterate`, so regressions fail fast instead of hanging or exhausting memory.
  - Fixed-site zero-deopt check (`bb benchmarks/post-construction-writes.bb --check-deopts --light target/bench/light-cljs-branch-b0a9cee0`): `PASS: 0 field-constness deoptimizations across 9 fixed-site probes.`
  - Own-keys check (`Object.keys` and `Object.getOwnPropertyNames` on variadic `defrecord`, variadic `reify`, and variadic `specify!` target): identical to `master` `7c499237c` (pinned in `tests/support/js_runtime.test.js` and `tests/compiler/lazy_variadic_ifn_apply.rs`).
- **Output sizes:**
  - Full runtime `OUT_DIR/js_runtime.js`: `896,192 -> 895,957` raw (**`-235 B`**; `-219 B` in `none`/`prepare` output after `$LKEY` expansion), `215,552 -> 216,071` `gzip -9 -n` (`+519 B`).
  - Size ratchet (`size_ratchet::emitted_sizes_stay_under_their_ceilings`, all 63 fixtures compared directly against `master` `7c499237c`, zero ceilings raised):
    - `none`: **0 of 63 grow raw**, `63/63` shrink **`-219 B`** raw.
    - `prepare`: **0 of 63 grow raw**, `63/63` shrink **`-219 B`** raw.
    - `advanced`: **0 of 63 grow raw**, `11/63` unchanged (`0 B`), `52/63` shrink **`-7 B` to `-734 B`** raw (top shrinks: `disj-with-meta-all-types` `188,729 -> 187,995` `-734 B`, `features` `150,010 -> 149,494` `-516 B`, `features-direct` `149,620 -> 149,104` `-516 B`, `record-dissoc-with-into` `128,303 -> 127,820` `-483 B`, `clojure-core-protocols` `69,169 -> 68,730` `-439 B`, `std-all-five` `154,955 -> 154,567` `-388 B`, `clojure-zip` `103,913 -> 103,545` `-368 B`, `eight-records` `49,593 -> 49,320` `-273 B`, `clojure-data` `132,422 -> 132,162` `-260 B`, `three-records` `6,708 -> 6,452` `-256 B`, `record-protocol` `6,715 -> 6,459` `-256 B`, `pure-defs` `6,646 -> 6,390` `-256 B`; tightest non-zero shrink: `implements-with-meta-both-branches` `65,927 -> 65,920` `-7 B`, `defmulti` `20,473 -> 20,464` `-9 B`).

### Order-effect controls for fixed-arity lazy-tail callers (`advanced`, unreserved, 11 alternated rounds)

In the full 71-case `apply-bench.bb` run, `dt-fix-lazy-3` (`1.208x`, non-overlapping in `mix-rev`; `1.026x` `iso`, `1.040x` `mix-fwd`) is slower in mixed-reverse order. That `mix-rev` slowdown on `dt-fix-lazy-3` (and smaller `mix-rev` shifts on `plain-fix-lazy-3`, `kw-lazy-2`, `map-lazy-2`, `vec-lazy-1`, `set-lazy-2`) is a **real mixed-workload cost in programs that also exercise the new variadic `IFn` and `MultiFn` lazy-apply paths**, because those callers warm `applySlow`'s receiver/`fn.call` inline cache polymorphically ahead of the fixed-arity lazy callers. (`mm-fix-lazy-3` at `advanced` is a separate direct cost of entering `applyMulti` before falling through.)

Two 11-round `advanced` controls separate that mixed-workload IC cost from programs that do not exercise variadic `IFn`/`MultiFn` lazy apply:
- **Control (a) — `master` `7c499237c` vs. `master` `7c499237c` on all 21 lazy rows** (`bb benchmarks/apply-bench.bb --base target/bench/light-cljs-master-7c499237 --branch target/bench/light-cljs-master-7c499237 --allow-same-probe --levels advanced --rounds 11 --only <21 lazy rows>`; 1-min load: compile `1.91`, run `1.91 -> 2.64`; `21/21` identical checksums; `0/63` non-overlapping slower):
  - `plain-fix-lazy-3`: `iso` `79.54 (78.37-87.02) -> 81.06 (77.45-95.03)` (`1.019x`), `mix-fwd` `101.5 (97.49-120.7) -> 102.6 (98.26-118.2)` (`1.011x`), `mix-rev` `103.1 (93.52-115.4) -> 112.8 (94.65-120.4)` (`1.094x`).
  - `dt-fix-lazy-3`: `iso` `92.87 (89.67-116.0) -> 94.74 (90.82-111.4)` (`1.020x`), `mix-fwd` `119.9 (115.8-149.2) -> 119.7 (115.2-129.6)` (`0.998x`), `mix-rev` `97.08 (89.91-115.6) -> 92.12 (90.40-108.0)` (`0.949x`).
- **Control (b) — `master` `7c499237c` vs. `b0a9cee03` with variadic-`IFn` and `MultiFn` rows removed from the mix** (`--only` with the 14 existing-root lazy rows; `common-header` keeps `MultiFn.apply` and `installMethods.apply` linked in the mixed bundle so `applySlow` has identical compiled code; 1-min load: compile `3.13`, run `3.12 -> 3.12`; `14/14` identical checksums; **`0/42` non-overlapping slower**, `0/42` non-overlapping faster):
  - `plain-fix-lazy-3`: `iso` `82.07 (79.43-86.77) -> 82.45 (78.93-100.6)` (`1.005x`, overlap), `mix-fwd` `100.4 (97.57-116.0) -> 100.2 (98.58-122.7)` (`0.999x`, faster), `mix-rev` `108.9 (105.9-128.2) -> 111.7 (106.5-126.2)` (`1.025x`, overlap).
  - `dt-fix-lazy-3`: `iso` `94.70 (90.60-107.8) -> 95.49 (92.35-109.3)` (`1.008x`, overlap), `mix-fwd` `126.8 (122.1-142.1) -> 133.6 (129.7-155.8)` (`1.054x`, overlap), `mix-rev` `114.8 (109.6-128.3) -> 115.7 (112.8-139.6)` (`1.008x`, overlap).
  - `kw-lazy-2`: `1.026x / 1.019x / 1.082x` (all overlap); `vec-lazy-1`: `1.026x / 1.018x / 1.010x` (all overlap); `plain-var-lazy-3`: `1.003x / 1.043x / 1.008x` (all overlap); `plain-var-lazy-25`: `1.012x / 1.019x / 1.012x` (all overlap).

### `apply-bench.bb` timings — all 71 cases including 2/3/6-arg variadic vector/list tails and lazy tails (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/apply-bench.bb --base target/bench/light-cljs-master-7c499237 --branch target/bench/light-cljs-branch-b0a9cee0 --rounds 11` (1-minute load average, unreserved: compile `3.75`, run `3.48 -> 3.13`; `71/71` identical checksums across base, branch, levels, modes, and rounds). Summary: **`6/426` rows non-overlapping slower**, **`20/426` rows non-overlapping faster** (`reify-var-lazy-25`, `deftype-var-lazy-25`, and `mm-var-lazy-25` are **`1.5x`–`3.9x` faster** across every level and order because they no longer realize all 25 lazy elements, and `advanced` `mix-fwd` `reify-var-lazy-3` / `deftype-var-lazy-3` are `0.959x` / `0.911x` non-overlapping faster).

Breakdown of the 6 non-overlapping slower rows, variadic vector/list rows, and consistent (`>= 1.02x` in all 3 orders) rows:
- **Restored eager vector/list hot paths (`0/18` variadic `reify`/`deftype`/`record` 2/3/6-arg vec/list rows regressed at `advanced`; `0` vector/list cases `>= 1.02x` in all 3 orders at `advanced`):**
  - `advanced` `plain-vec-25`: `0.968x / 1.012x / 0.958x`; `advanced` `plain-list-25`: `1.010x / 1.019x / 1.034x` (all overlapping, vs. `1.038x/1.045x/1.143x` before restoring `apply`/`applyFixed`/`applyDirect`).
  - `advanced` variadic `reify`/`deftype`/`record` with vector and list tails at 2, 3, and 6 total args (18 cases): isolated medians `0.965x–1.031x`, `mix-rev` `0.980x–1.029x`, `mix-fwd` `0.977x–1.055x`, every row overlapping and none `>= 1.02x` in all 3 orders (e.g. `reify-var-list-3` `0.988x/1.055x/1.013x`, `deftype-var-vec-2` `1.001x/1.027x/0.997x`, `deftype-var-vec-6` `0.996x/1.022x/1.000x`, `record-var-vec-6` `0.965x/0.977x/0.986x`).
  - At `none`, placing the eager-tail kind check ahead of `fn.call` in `applySlow` keeps variadic vector/list calls flat (only `reify-var-vec-2` is `>= 1.02x` across all 3 orders at `1.030x/1.020x/1.035x`, all overlapping).
- **Real cost of the new lazy multimethod path (`3/6` non-overlapping slower rows; accepted by orchestrator):** `mm-var-lazy-3` in every order (`none`: `1.070x` overlap `iso`, `1.306x` non-overlapping `mix-fwd`, `1.136x` overlap `mix-rev`; `advanced`: `1.100x` overlap `iso`, `1.208x` non-overlapping `mix-fwd`, `1.103x` overlap `mix-rev`; `seq` plus two-stage dispatch plus a cons rebuild vs. `toArray` on `master`, in exchange for bounded realization on infinite tails and `0.350x`–`0.661x` speedups on `mm-var-lazy-25`) and `mm-fix-lazy-3` at `advanced` (`1.055x` overlap `iso`, `1.096x` overlap `mix-fwd`, `1.207x` non-overlapping `mix-rev`; enters `applyMulti`, which returns `false` and falls through to `applySlow`; `none` is `0.997x/1.048x/1.112x` all overlap). The orchestrator accepted both multimethod lazy-tail costs: `master` hangs or over-realizes on those calls when the tail is infinite, and they occur only for `apply` on a multimethod with a lazy tail.
- **Mixed-workload polymorphic-IC effect (`1/6` non-overlapping slower rows):** `advanced` `dt-fix-lazy-3` (`1.026x/1.040x/1.208x`, `mix-rev` non-overlapping), plus overlapping all-3-order `>= 1.02x` lazy rows: `advanced` `kw-lazy-2` (`1.050x/1.050x/1.168x`), `vec-lazy-1` (`1.054x/1.023x/1.131x`), `plain-var-lazy-3` (`1.033x/1.029x/1.083x`), `plain-var-lazy-25` (`1.034x/1.032x/1.072x`), and `none` `kw-lazy-2` (`1.035x/1.040x/1.108x`), `map-lazy-2` (`1.021x/1.057x/1.089x`), `vec-lazy-1` (`1.021x/1.118x/1.083x`), `reify-var-lazy-3` (`1.022x/1.030x/1.064x`), `deftype-var-lazy-3` (`1.038x/1.035x/1.094x`). As Control (b) shows, the `dt-fix-lazy-3` `mix-rev` shift is a real cost in programs that also run the new variadic `IFn`/`MultiFn` lazy-apply paths and disappears when those paths are absent (`0/42` non-overlapping slower in Control (b)).
- **Order effects on `master`-identical code (`2/6` non-overlapping slower rows):** `none` `meta-fix-lazy-3` (`mix-rev` `1.078x` non-overlapping; `iso` `1.005x`, `mix-fwd` `1.014x`) and `none` `plain-vec-25` (`mix-rev` `1.094x` non-overlapping; `iso` `1.009x`, `mix-fwd` `1.003x`).

#### Level `none` (unreserved, 11 alternated rounds vs. `7c499237c`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `113.7 (110.9-127.8) -> 121.1 (113.4-130.0)` (1.065x) | `116.1 (113.4-136.7) -> 116.3 (112.8-127.0)` (1.001x) | `163.1 (158.8-172.5) -> 167.9 (159.4-174.1)` (1.030x) |
| `plain-vec-25` | 100000 | `255.0 (247.8-273.4) -> 257.2 (249.2-286.5)` (1.009x) | `253.9 (244.8-271.5) -> 254.7 (248.8-294.1)` (1.003x) | `309.0 (303.4-317.5) -> 338.1 (330.1-382.1)` (1.094x) |
| `plain-list-2` | 500000 | `107.7 (101.2-114.0) -> 105.1 (103.5-115.6)` (0.976x) | `135.8 (129.6-147.2) -> 132.5 (126.7-139.9)` (0.976x) | `150.8 (147.6-160.3) -> 152.9 (145.6-162.1)` (1.014x) |
| `plain-list-25` | 100000 | `141.2 (137.2-163.2) -> 141.7 (137.0-172.2)` (1.004x) | `156.6 (149.4-173.4) -> 154.9 (149.5-159.6)` (0.989x) | `159.7 (154.5-166.5) -> 163.4 (149.8-181.6)` (1.023x) |
| `plain-lazy-2` | 100000 | `132.1 (130.2-175.7) -> 133.0 (130.7-140.6)` (1.007x) | `157.2 (144.3-173.3) -> 153.7 (152.5-162.3)` (0.977x) | `171.7 (167.9-181.4) -> 181.1 (165.1-195.4)` (1.055x) |
| `plain-lazy-25` | 100000 | `214.5 (209.9-243.4) -> 215.1 (208.7-245.6)` (1.003x) | `286.1 (277.5-328.9) -> 286.8 (281.4-295.7)` (1.003x) | `248.0 (239.1-261.9) -> 266.1 (254.4-299.9)` (1.073x) |
| `plain-var-lazy` | 100000 | `179.0 (175.8-198.7) -> 180.1 (175.7-190.1)` (1.006x) | `224.0 (213.4-253.7) -> 228.9 (217.6-243.7)` (1.022x) | `212.1 (200.0-228.7) -> 220.9 (210.8-241.0)` (1.041x) |
| `var-vec-2` | 300000 | `122.0 (117.7-133.1) -> 124.7 (119.1-133.9)` (1.022x) | `153.3 (146.5-172.7) -> 157.6 (145.1-170.4)` (1.028x) | `177.9 (173.1-192.0) -> 176.7 (174.2-202.5)` (0.993x) |
| `var-vec-25` | 80000 | `269.4 (262.8-285.3) -> 290.0 (266.1-315.0)` (1.076x) | `280.0 (271.6-318.2) -> 282.7 (267.9-334.4)` (1.010x) | `337.3 (328.7-385.9) -> 374.4 (361.4-423.9)` (1.110x) |
| `var-list-2` | 200000 | `114.0 (111.7-127.4) -> 118.4 (111.5-131.6)` (1.039x) | `137.6 (133.3-168.6) -> 138.2 (130.6-152.6)` (1.004x) | `165.6 (162.9-177.7) -> 166.3 (159.5-189.3)` (1.004x) |
| `var-list-25` | 80000 | `153.6 (150.1-168.6) -> 155.7 (151.1-172.0)` (1.013x) | `169.4 (157.9-317.6) -> 170.4 (164.9-180.8)` (1.006x) | `183.4 (178.6-197.4) -> 180.8 (178.3-197.7)` (0.985x) |
| `var-lazy-2` | 100000 | `136.6 (135.1-141.3) -> 148.0 (135.2-161.5)` (1.084x) | `164.4 (155.3-248.4) -> 165.6 (158.5-187.3)` (1.007x) | `190.6 (183.6-213.5) -> 191.0 (187.0-221.3)` (1.002x) |
| `var-lazy-25` | 80000 | `229.9 (225.3-267.5) -> 229.8 (226.6-292.3)` (1.000x) | `264.1 (256.7-288.7) -> 284.6 (254.9-328.3)` (1.078x) | `263.2 (260.1-287.4) -> 272.9 (266.3-297.5)` (1.037x) |
| `var-variadic-lazy` | 80000 | `190.7 (187.1-214.6) -> 196.8 (193.1-239.1)` (1.032x) | `212.6 (204.0-220.9) -> 220.6 (207.2-252.4)` (1.038x) | `231.5 (223.0-242.1) -> 234.2 (229.4-263.7)` (1.012x) |
| `kw-vec-2` | 300000 | `108.2 (105.8-112.8) -> 115.7 (106.2-125.6)` (1.069x) | `160.2 (155.7-180.9) -> 163.7 (156.5-194.6)` (1.022x) | `171.1 (166.0-179.7) -> 172.0 (165.2-177.6)` (1.005x) |
| `kw-list-2` | 300000 | `99.97 (96.03-116.1) -> 102.1 (100.2-115.8)` (1.021x) | `148.8 (142.8-162.2) -> 147.5 (142.1-162.0)` (0.991x) | `160.8 (153.9-170.2) -> 160.7 (155.7-176.0)` (1.000x) |
| `map-vec-2` | 300000 | `107.9 (106.1-121.7) -> 109.0 (107.8-117.0)` (1.010x) | `158.2 (154.6-177.3) -> 160.7 (153.8-177.9)` (1.015x) | `164.7 (161.4-176.3) -> 168.0 (163.3-185.2)` (1.020x) |
| `map-list-2` | 300000 | `110.0 (98.05-115.1) -> 103.5 (100.6-116.8)` (0.941x) | `141.2 (137.9-146.9) -> 144.3 (140.1-162.7)` (1.022x) | `155.8 (151.1-170.4) -> 155.7 (151.8-174.7)` (0.999x) |
| `rec-vec-2` | 300000 | `121.9 (116.7-143.1) -> 123.9 (120.5-137.0)` (1.017x) | `177.3 (175.1-192.3) -> 183.0 (175.5-193.1)` (1.032x) | `180.3 (177.7-191.3) -> 191.3 (178.0-202.6)` (1.061x) |
| `rec-list-2` | 300000 | `113.6 (108.1-127.1) -> 119.7 (111.3-130.3)` (1.055x) | `162.5 (158.7-177.9) -> 167.7 (160.8-175.7)` (1.032x) | `169.2 (165.4-191.3) -> 170.7 (165.6-186.4)` (1.009x) |
| `dt-fix-vec-2` | 300000 | `123.7 (119.2-135.5) -> 125.4 (118.5-130.0)` (1.014x) | `185.9 (178.8-206.0) -> 189.0 (180.9-212.1)` (1.017x) | `180.5 (174.1-199.7) -> 183.5 (178.5-195.4)` (1.016x) |
| `dt-fix-list-2` | 300000 | `113.5 (110.3-122.9) -> 117.7 (112.8-130.8)` (1.036x) | `174.0 (168.9-197.9) -> 176.5 (163.8-183.0)` (1.015x) | `169.2 (165.7-186.1) -> 170.0 (163.9-202.2)` (1.005x) |
| `mm-vec-2` | 200000 | `210.2 (190.3-222.0) -> 194.4 (186.0-215.1)` (0.925x) | `280.3 (273.8-312.4) -> 285.7 (277.5-308.5)` (1.019x) | `249.9 (244.8-277.5) -> 253.0 (246.6-273.0)` (1.012x) |
| `mm-list-2` | 200000 | `181.8 (174.9-192.7) -> 185.9 (181.0-214.5)` (1.023x) | `260.2 (253.6-285.0) -> 263.6 (254.1-284.5)` (1.013x) | `238.4 (232.3-252.9) -> 242.4 (237.0-254.9)` (1.017x) |
| `reify-var-vec-2` | 200000 | `150.5 (148.1-159.4) -> 155.0 (149.3-174.6)` (1.030x) | `224.3 (216.1-238.4) -> 228.9 (220.3-261.4)` (1.020x) | `211.1 (204.2-237.7) -> 218.4 (209.4-240.6)` (1.035x) |
| `reify-var-list-2` | 200000 | `146.3 (143.6-173.1) -> 147.8 (141.8-163.9)` (1.010x) | `216.0 (204.4-222.3) -> 222.1 (211.1-240.3)` (1.028x) | `197.7 (194.1-209.9) -> 204.7 (194.9-220.6)` (1.036x) |
| `reify-var-vec-3` | 200000 | `180.3 (173.6-212.5) -> 179.6 (176.8-203.8)` (0.996x) | `269.5 (257.4-306.6) -> 267.9 (262.8-307.5)` (0.994x) | `250.6 (243.6-365.9) -> 254.3 (250.5-273.4)` (1.015x) |
| `reify-var-list-3` | 200000 | `182.8 (162.7-191.9) -> 169.7 (163.4-196.4)` (0.928x) | `254.1 (239.2-277.3) -> 249.2 (239.0-262.1)` (0.981x) | `234.7 (227.2-274.6) -> 241.2 (230.8-264.4)` (1.028x) |
| `reify-var-vec-6` | 200000 | `180.8 (178.9-198.2) -> 185.8 (181.3-207.5)` (1.028x) | `329.7 (314.3-346.7) -> 325.9 (318.1-336.8)` (0.988x) | `311.2 (298.7-345.9) -> 317.8 (306.1-352.6)` (1.021x) |
| `reify-var-list-6` | 200000 | `162.2 (157.2-193.0) -> 173.0 (161.2-197.0)` (1.067x) | `295.4 (275.0-322.0) -> 292.4 (285.2-318.7)` (0.990x) | `282.8 (271.5-300.4) -> 279.8 (271.1-307.0)` (0.989x) |
| `deftype-var-vec-2` | 200000 | `150.4 (146.5-171.5) -> 150.8 (147.5-162.1)` (1.002x) | `220.1 (213.8-233.3) -> 219.5 (211.7-240.8)` (0.997x) | `208.9 (201.5-230.6) -> 213.1 (203.8-234.2)` (1.020x) |
| `deftype-var-list-2` | 200000 | `145.9 (138.9-156.9) -> 151.3 (146.8-226.1)` (1.037x) | `214.5 (205.1-233.7) -> 212.9 (201.1-247.7)` (0.993x) | `200.2 (193.7-220.4) -> 199.4 (194.9-223.0)` (0.996x) |
| `deftype-var-vec-3` | 200000 | `195.1 (175.8-210.5) -> 180.4 (172.2-198.3)` (0.925x) | `266.0 (258.4-292.1) -> 274.0 (257.2-303.3)` (1.030x) | `253.1 (248.2-291.6) -> 249.9 (243.8-262.4)` (0.987x) |
| `deftype-var-list-3` | 200000 | `166.7 (160.7-186.9) -> 170.3 (165.3-191.4)` (1.022x) | `249.5 (238.9-278.7) -> 253.9 (237.1-302.9)` (1.018x) | `240.6 (231.5-254.7) -> 235.0 (228.6-248.3)` (0.977x) |
| `deftype-var-vec-6` | 200000 | `181.1 (177.5-201.0) -> 184.7 (180.6-209.0)` (1.020x) | `337.2 (318.7-377.3) -> 335.2 (318.9-421.7)` (0.994x) | `308.9 (303.8-369.1) -> 310.6 (304.4-338.9)` (1.005x) |
| `deftype-var-list-6` | 200000 | `163.5 (158.9-177.8) -> 165.8 (161.7-193.7)` (1.014x) | `289.6 (278.2-383.3) -> 292.8 (284.8-333.9)` (1.011x) | `281.2 (272.4-300.2) -> 275.7 (271.1-291.0)` (0.980x) |
| `record-var-vec-2` | 200000 | `150.7 (147.7-166.2) -> 150.9 (149.4-172.3)` (1.002x) | `225.6 (217.0-243.1) -> 222.7 (218.7-242.9)` (0.987x) | `209.2 (204.6-237.6) -> 216.9 (209.3-238.3)` (1.037x) |
| `record-var-list-2` | 200000 | `147.5 (141.5-168.3) -> 146.7 (143.3-157.9)` (0.994x) | `224.1 (205.0-241.0) -> 215.8 (201.1-238.5)` (0.963x) | `199.5 (196.6-233.9) -> 203.3 (196.6-237.9)` (1.019x) |
| `record-var-vec-3` | 200000 | `177.0 (174.1-200.0) -> 178.1 (172.6-204.9)` (1.006x) | `270.7 (257.6-287.8) -> 267.9 (263.8-293.7)` (0.990x) | `251.0 (246.7-274.4) -> 256.0 (246.9-272.0)` (1.020x) |
| `record-var-list-3` | 200000 | `167.4 (160.7-179.5) -> 170.9 (165.2-195.4)` (1.021x) | `248.8 (243.9-270.6) -> 254.5 (241.8-265.1)` (1.023x) | `236.2 (228.7-264.8) -> 236.9 (230.5-250.5)` (1.003x) |
| `record-var-vec-6` | 200000 | `192.0 (177.8-201.5) -> 186.6 (180.0-211.1)` (0.972x) | `327.2 (320.9-364.2) -> 339.5 (320.5-359.1)` (1.037x) | `311.0 (301.7-335.8) -> 314.4 (308.0-331.1)` (1.011x) |
| `record-var-list-6` | 200000 | `163.0 (158.0-178.1) -> 168.2 (160.7-193.9)` (1.032x) | `292.0 (281.3-312.6) -> 301.1 (284.2-325.5)` (1.031x) | `285.9 (269.8-323.4) -> 279.1 (274.9-292.6)` (0.976x) |
| `host-var-vec-2` | 200000 | `156.3 (147.4-175.3) -> 152.0 (148.6-162.4)` (0.973x) | `227.4 (221.5-244.0) -> 231.3 (220.4-250.8)` (1.017x) | `210.2 (204.8-228.9) -> 212.7 (207.7-233.1)` (1.012x) |
| `host-var-list-2` | 200000 | `145.6 (139.0-151.6) -> 145.8 (144.1-170.1)` (1.001x) | `216.2 (209.9-240.1) -> 216.3 (210.4-236.4)` (1.001x) | `201.1 (196.5-327.7) -> 204.8 (197.0-225.3)` (1.018x) |
| `specify-var-vec-2` | 200000 | `151.1 (147.4-168.4) -> 152.8 (149.1-175.9)` (1.011x) | `223.0 (217.6-262.1) -> 227.7 (220.1-246.0)` (1.021x) | `209.7 (206.2-242.4) -> 214.0 (209.8-247.8)` (1.021x) |
| `specify-var-list-2` | 200000 | `149.6 (140.6-160.1) -> 146.9 (141.0-154.2)` (0.982x) | `214.4 (207.4-238.6) -> 213.6 (209.6-227.9)` (0.997x) | `198.9 (195.0-239.3) -> 202.2 (197.7-280.9)` (1.016x) |
| `mm-var-vec-2` | 150000 | `261.3 (256.7-317.1) -> 263.3 (258.5-311.4)` (1.008x) | `347.4 (338.3-377.8) -> 355.0 (334.1-386.5)` (1.022x) | `315.4 (308.5-359.5) -> 326.2 (311.3-351.4)` (1.034x) |
| `mm-var-list-2` | 150000 | `263.7 (250.6-295.4) -> 256.3 (248.9-291.3)` (0.972x) | `330.2 (316.4-368.6) -> 336.0 (325.2-366.9)` (1.018x) | `303.1 (296.6-333.0) -> 305.9 (298.6-347.1)` (1.009x) |
| `reify-create` | 100000 | `435.5 (431.9-455.0) -> 445.7 (424.0-490.5)` (1.023x) | `432.3 (422.6-443.4) -> 446.2 (424.0-480.7)` (1.032x) | `450.1 (432.0-515.6) -> 437.5 (434.4-493.8)` (0.972x) |
| `specify-create` | 50000 | `1707 (1627-1948) -> 1800 (1596-2121)` (1.055x) | `1687 (1662-1947) -> 1842 (1654-1920)` (1.092x) | `1690 (1668-1925) -> 1687 (1647-1880)` (0.999x) |
| `plain-fix-lazy-3` | 100000 | `122.3 (119.6-142.5) -> 122.4 (116.1-146.9)` (1.001x) | `201.7 (197.0-227.0) -> 209.9 (198.8-234.7)` (1.040x) | `141.4 (138.5-164.3) -> 154.4 (148.3-178.1)` (1.092x) |
| `plain-var-lazy-3` | 100000 | `168.7 (164.2-171.8) -> 181.2 (167.1-206.9)` (1.074x) | `243.5 (238.0-277.5) -> 245.5 (240.5-283.8)` (1.008x) | `169.6 (161.7-190.4) -> 169.9 (164.6-195.0)` (1.002x) |
| `plain-var-lazy-25` | 100000 | `168.8 (164.4-197.7) -> 174.1 (168.1-201.1)` (1.032x) | `235.2 (229.1-267.4) -> 239.7 (232.0-267.8)` (1.019x) | `169.8 (165.2-210.5) -> 170.5 (156.4-187.5)` (1.004x) |
| `kw-lazy-2` | 100000 | `117.6 (115.3-123.0) -> 121.7 (116.6-153.3)` (1.035x) | `176.6 (171.7-196.5) -> 183.7 (170.7-205.8)` (1.040x) | `141.8 (139.8-161.5) -> 157.2 (152.3-163.8)` (1.108x) |
| `map-lazy-2` | 100000 | `122.4 (117.4-140.0) -> 125.0 (120.4-139.4)` (1.021x) | `166.3 (160.2-185.8) -> 175.7 (169.9-195.4)` (1.057x) | `145.1 (142.7-167.8) -> 157.9 (154.4-161.9)` (1.089x) |
| `vec-lazy-1` | 100000 | `105.5 (103.2-120.4) -> 107.8 (103.1-128.3)` (1.021x) | `142.7 (138.3-159.4) -> 159.6 (140.2-171.9)` (1.118x) | `128.7 (121.5-147.5) -> 139.3 (134.4-142.2)` (1.083x) |
| `set-lazy-2` | 100000 | `123.8 (116.9-184.1) -> 123.8 (120.3-141.9)` (1.000x) | `179.7 (174.6-199.7) -> 186.6 (173.2-202.7)` (1.038x) | `146.3 (140.0-169.5) -> 157.7 (151.8-180.6)` (1.078x) |
| `var-fix-lazy-3` | 100000 | `135.4 (129.8-145.1) -> 134.8 (129.9-153.0)` (0.995x) | `208.9 (200.2-237.9) -> 212.4 (204.5-220.5)` (1.017x) | `144.6 (140.3-171.9) -> 159.7 (153.2-180.5)` (1.104x) |
| `var-var-lazy-3` | 100000 | `184.8 (172.7-205.6) -> 182.6 (175.6-205.2)` (0.988x) | `257.7 (249.9-309.2) -> 263.5 (257.1-273.4)` (1.023x) | `180.9 (176.0-194.6) -> 185.1 (177.3-212.4)` (1.023x) |
| `var-var-lazy-25` | 80000 | `186.3 (181.1-214.6) -> 184.6 (182.5-353.7)` (0.991x) | `246.3 (239.0-267.3) -> 250.8 (233.4-271.2)` (1.018x) | `183.2 (179.5-197.2) -> 182.4 (181.2-209.5)` (0.995x) |
| `meta-fix-lazy-3` | 100000 | `132.1 (126.9-143.2) -> 132.7 (126.9-148.5)` (1.005x) | `211.5 (200.4-223.5) -> 214.5 (207.7-246.0)` (1.014x) | `147.1 (142.4-154.4) -> 158.5 (155.3-173.3)` (1.078x) |
| `meta-var-lazy-3` | 100000 | `183.1 (175.3-208.5) -> 184.1 (174.5-213.4)` (1.006x) | `251.1 (243.7-278.8) -> 254.0 (247.3-280.0)` (1.012x) | `180.9 (177.1-186.3) -> 178.5 (174.0-182.1)` (0.986x) |
| `meta-var-lazy-25` | 80000 | `187.1 (180.2-222.6) -> 187.9 (181.5-215.3)` (1.004x) | `249.8 (238.7-286.3) -> 254.7 (247.0-288.8)` (1.019x) | `205.6 (198.5-241.2) -> 194.1 (190.2-198.2)` (0.944x) |
| `dt-fix-lazy-3` | 100000 | `135.4 (130.0-157.4) -> 136.0 (132.3-144.4)` (1.004x) | `212.8 (201.7-244.0) -> 217.8 (211.4-241.4)` (1.023x) | `143.7 (141.7-161.0) -> 159.5 (152.4-181.1)` (1.110x) |
| `reify-var-lazy-3` | 100000 | `187.4 (179.0-219.2) -> 191.5 (189.6-217.3)` (1.022x) | `259.0 (251.0-290.4) -> 266.9 (257.3-296.3)` (1.030x) | `189.7 (182.4-215.8) -> 201.9 (195.3-228.2)` (1.064x) |
| `reify-var-lazy-25` | 80000 | `306.1 (292.8-353.5) -> 199.6 (192.9-236.0)` (0.652x) | `779.3 (764.8-862.0) -> 258.1 (250.8-274.4)` (0.331x) | `360.8 (345.4-425.1) -> 204.8 (198.7-216.7)` (0.568x) |
| `deftype-var-lazy-3` | 100000 | `184.2 (177.3-209.5) -> 191.2 (185.5-199.1)` (1.038x) | `255.6 (250.7-279.4) -> 264.5 (249.4-284.8)` (1.035x) | `188.0 (182.9-210.1) -> 205.6 (197.8-230.2)` (1.094x) |
| `deftype-var-lazy-25` | 80000 | `310.6 (295.5-355.4) -> 203.4 (194.5-213.1)` (0.655x) | `792.3 (760.1-835.5) -> 258.1 (253.4-302.2)` (0.326x) | `356.6 (347.5-398.8) -> 227.3 (222.1-264.4)` (0.637x) |
| `mm-fix-lazy-3` | 80000 | `216.2 (208.8-257.8) -> 215.5 (211.2-253.7)` (0.997x) | `292.5 (286.5-332.2) -> 306.5 (302.5-347.4)` (1.048x) | `204.9 (197.8-246.7) -> 227.7 (221.8-266.3)` (1.112x) |
| `mm-var-lazy-3` | 80000 | `287.2 (278.3-327.7) -> 307.4 (299.3-374.4)` (1.070x) | `361.9 (353.0-411.2) -> 472.6 (452.2-527.2)` (1.306x) | `280.8 (261.2-309.1) -> 318.9 (308.4-355.9)` (1.136x) |
| `mm-var-lazy-25` | 80000 | `465.9 (457.2-535.3) -> 305.7 (300.2-340.1)` (0.656x) | `924.0 (899.6-966.3) -> 452.5 (437.3-500.1)` (0.490x) | `538.1 (507.6-597.7) -> 355.8 (350.1-404.3)` (0.661x) |

#### Level `advanced` (unreserved, 11 alternated rounds vs. `7c499237c`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `17.28 (16.71-19.85) -> 17.27 (16.90-20.95)` (1.000x) | `17.23 (16.59-19.79) -> 17.27 (16.98-19.82)` (1.002x) | `31.42 (29.88-34.23) -> 31.50 (30.70-35.20)` (1.002x) |
| `plain-vec-25` | 100000 | `37.90 (34.06-43.70) -> 36.70 (35.03-45.26)` (0.968x) | `36.71 (35.93-43.94) -> 37.13 (35.78-43.53)` (1.012x) | `40.75 (37.65-44.35) -> 39.02 (35.77-44.37)` (0.958x) |
| `plain-list-2` | 500000 | `13.50 (13.05-15.28) -> 13.33 (13.05-14.79)` (0.987x) | `16.54 (16.33-19.06) -> 16.66 (16.18-18.64)` (1.008x) | `32.67 (31.33-34.48) -> 33.17 (31.39-36.83)` (1.015x) |
| `plain-list-25` | 100000 | `32.77 (32.04-41.91) -> 33.11 (31.96-45.37)` (1.010x) | `39.61 (38.73-47.34) -> 40.35 (37.86-44.24)` (1.019x) | `39.36 (35.18-45.26) -> 40.71 (39.58-47.53)` (1.034x) |
| `plain-lazy-2` | 100000 | `93.02 (90.52-124.1) -> 93.44 (91.03-108.9)` (1.004x) | `87.83 (85.49-101.6) -> 90.22 (87.15-99.66)` (1.027x) | `135.9 (131.5-155.6) -> 135.0 (131.8-149.8)` (0.993x) |
| `plain-lazy-25` | 100000 | `162.2 (159.1-187.3) -> 170.7 (160.4-197.2)` (1.052x) | `197.4 (193.9-234.8) -> 198.9 (195.0-227.5)` (1.007x) | `186.7 (179.4-208.4) -> 190.1 (185.1-206.4)` (1.018x) |
| `plain-var-lazy` | 100000 | `124.1 (122.2-143.8) -> 128.7 (121.1-144.7)` (1.037x) | `145.4 (143.6-168.3) -> 146.3 (143.6-161.1)` (1.006x) | `145.0 (141.4-161.5) -> 150.3 (145.6-159.2)` (1.037x) |
| `var-vec-2` | 300000 | `22.27 (21.60-28.38) -> 22.17 (21.54-25.22)` (0.995x) | `36.79 (35.88-42.14) -> 36.85 (35.28-42.68)` (1.002x) | `45.02 (43.21-49.43) -> 47.82 (46.29-53.22)` (1.062x) |
| `var-vec-25` | 80000 | `48.34 (44.55-55.78) -> 48.41 (45.70-57.57)` (1.002x) | `58.29 (56.37-70.27) -> 58.16 (55.87-68.30)` (0.998x) | `62.47 (59.60-72.20) -> 63.62 (61.03-71.67)` (1.019x) |
| `var-list-2` | 200000 | `22.30 (21.52-26.86) -> 22.71 (21.51-25.64)` (1.018x) | `36.07 (33.99-41.79) -> 37.52 (35.18-41.27)` (1.040x) | `46.32 (43.10-51.21) -> 45.94 (43.41-53.00)` (0.992x) |
| `var-list-25` | 80000 | `50.11 (48.62-55.90) -> 50.68 (49.42-59.30)` (1.011x) | `58.78 (56.59-68.63) -> 59.00 (55.51-67.83)` (1.004x) | `63.80 (58.82-66.45) -> 64.11 (60.56-74.03)` (1.005x) |
| `var-lazy-2` | 100000 | `98.25 (95.60-108.3) -> 96.59 (94.53-125.2)` (0.983x) | `84.33 (80.60-96.40) -> 86.18 (83.57-97.98)` (1.022x) | `151.4 (148.4-166.5) -> 153.2 (147.6-166.1)` (1.012x) |
| `var-lazy-25` | 80000 | `177.7 (173.2-200.3) -> 179.6 (176.5-207.1)` (1.010x) | `177.8 (171.6-196.1) -> 181.8 (177.6-205.5)` (1.022x) | `209.2 (200.0-239.6) -> 216.5 (211.8-230.3)` (1.035x) |
| `var-variadic-lazy` | 80000 | `136.8 (134.2-159.0) -> 140.4 (136.6-158.1)` (1.027x) | `129.4 (125.9-152.7) -> 132.2 (126.7-153.9)` (1.021x) | `178.4 (171.4-199.3) -> 179.6 (176.5-202.2)` (1.007x) |
| `kw-vec-2` | 300000 | `20.65 (20.27-25.51) -> 20.63 (20.16-24.56)` (0.999x) | `26.65 (26.32-29.38) -> 27.01 (25.72-32.48)` (1.014x) | `29.52 (26.48-31.78) -> 29.34 (26.78-33.29)` (0.994x) |
| `kw-list-2` | 300000 | `16.88 (16.61-20.74) -> 16.97 (16.50-20.00)` (1.005x) | `19.51 (18.78-19.75) -> 20.28 (18.97-24.56)` (1.039x) | `29.15 (27.65-33.52) -> 29.49 (27.78-33.56)` (1.012x) |
| `map-vec-2` | 300000 | `21.14 (20.53-24.44) -> 21.32 (20.53-24.44)` (1.009x) | `31.05 (30.03-35.22) -> 31.93 (30.23-38.19)` (1.029x) | `36.70 (35.91-41.50) -> 36.52 (35.23-39.96)` (0.995x) |
| `map-list-2` | 300000 | `18.16 (17.58-21.24) -> 18.39 (17.66-21.69)` (1.013x) | `25.59 (24.64-26.33) -> 26.13 (25.17-32.18)` (1.021x) | `38.17 (37.45-45.23) -> 37.59 (35.70-43.62)` (0.985x) |
| `rec-vec-2` | 300000 | `19.39 (19.21-22.68) -> 19.38 (18.89-22.68)` (1.000x) | `38.35 (37.74-41.23) -> 39.21 (37.40-41.15)` (1.023x) | `35.41 (34.65-42.94) -> 35.65 (34.02-40.35)` (1.007x) |
| `rec-list-2` | 300000 | `15.11 (14.82-17.19) -> 15.50 (14.76-18.46)` (1.026x) | `36.28 (35.78-40.41) -> 36.79 (35.84-38.65)` (1.014x) | `36.49 (35.36-39.92) -> 37.29 (35.35-42.43)` (1.022x) |
| `dt-fix-vec-2` | 300000 | `19.41 (18.60-23.41) -> 19.45 (18.47-23.80)` (1.002x) | `36.18 (35.01-39.20) -> 35.88 (34.61-38.31)` (0.992x) | `35.11 (33.81-40.16) -> 35.05 (33.98-39.92)` (0.998x) |
| `dt-fix-list-2` | 300000 | `15.34 (14.86-17.98) -> 15.28 (14.93-16.17)` (0.996x) | `36.34 (34.50-42.02) -> 37.33 (36.05-40.90)` (1.027x) | `36.95 (34.60-41.14) -> 36.38 (34.94-42.61)` (0.985x) |
| `mm-vec-2` | 200000 | `33.08 (31.84-40.34) -> 32.94 (32.63-34.72)` (0.996x) | `56.52 (54.93-64.74) -> 56.30 (55.17-65.74)` (0.996x) | `54.16 (51.37-57.05) -> 53.24 (50.85-56.95)` (0.983x) |
| `mm-list-2` | 200000 | `29.59 (28.23-34.30) -> 29.09 (27.15-34.16)` (0.983x) | `49.31 (48.48-52.46) -> 49.42 (47.83-57.52)` (1.002x) | `53.92 (52.29-61.42) -> 53.78 (52.67-55.23)` (0.997x) |
| `reify-var-vec-2` | 200000 | `50.07 (48.70-60.02) -> 50.61 (48.82-56.82)` (1.011x) | `63.40 (61.75-73.72) -> 64.66 (61.70-73.88)` (1.020x) | `63.70 (60.98-67.19) -> 63.24 (61.79-71.76)` (0.993x) |
| `reify-var-list-2` | 200000 | `49.30 (47.71-54.78) -> 48.43 (47.38-63.00)` (0.982x) | `63.34 (61.22-72.92) -> 64.78 (59.71-71.10)` (1.023x) | `65.69 (63.04-75.49) -> 65.68 (61.85-80.97)` (1.000x) |
| `reify-var-vec-3` | 200000 | `58.90 (56.12-69.43) -> 58.01 (56.47-66.84)` (0.985x) | `63.42 (61.47-72.94) -> 66.02 (61.56-73.58)` (1.041x) | `51.76 (50.38-55.60) -> 52.34 (50.62-58.96)` (1.011x) |
| `reify-var-list-3` | 200000 | `53.79 (52.24-60.90) -> 53.13 (51.63-62.37)` (0.988x) | `59.71 (57.70-68.16) -> 63.01 (58.35-73.94)` (1.055x) | `64.91 (61.95-66.59) -> 65.75 (62.61-77.31)` (1.013x) |
| `reify-var-vec-6` | 200000 | `100.5 (96.54-116.7) -> 101.4 (95.19-121.3)` (1.009x) | `103.5 (100.8-116.7) -> 107.9 (103.0-122.9)` (1.043x) | `96.79 (94.85-114.8) -> 98.17 (94.32-111.4)` (1.014x) |
| `reify-var-list-6` | 200000 | `125.5 (121.1-143.7) -> 129.4 (122.7-140.9)` (1.031x) | `244.2 (238.7-267.6) -> 251.1 (237.9-283.0)` (1.028x) | `251.1 (243.3-270.4) -> 249.6 (239.9-280.0)` (0.994x) |
| `deftype-var-vec-2` | 200000 | `50.85 (48.65-54.58) -> 50.92 (48.84-75.48)` (1.001x) | `70.51 (66.96-80.47) -> 72.44 (67.55-81.82)` (1.027x) | `64.20 (61.50-73.13) -> 63.97 (60.88-72.27)` (0.997x) |
| `deftype-var-list-2` | 200000 | `48.25 (47.59-57.00) -> 48.44 (47.24-56.76)` (1.004x) | `69.43 (67.38-79.57) -> 70.80 (66.78-79.10)` (1.020x) | `65.34 (63.09-74.52) -> 64.42 (62.32-74.93)` (0.986x) |
| `deftype-var-vec-3` | 200000 | `57.45 (56.08-75.26) -> 58.71 (55.69-67.53)` (1.022x) | `67.31 (64.02-69.88) -> 69.55 (64.04-85.73)` (1.033x) | `52.92 (51.36-62.47) -> 51.87 (50.29-59.87)` (0.980x) |
| `deftype-var-list-3` | 200000 | `52.63 (51.36-63.13) -> 52.63 (51.65-61.26)` (1.000x) | `61.42 (57.59-66.81) -> 61.85 (58.77-75.31)` (1.007x) | `64.16 (62.53-72.53) -> 65.89 (61.83-74.71)` (1.027x) |
| `deftype-var-vec-6` | 200000 | `99.08 (95.83-115.1) -> 98.65 (94.75-110.7)` (0.996x) | `105.2 (103.0-116.0) -> 107.5 (103.3-118.6)` (1.022x) | `93.86 (92.68-106.9) -> 93.89 (93.17-114.5)` (1.000x) |
| `deftype-var-list-6` | 200000 | `124.6 (119.9-152.2) -> 126.5 (123.5-142.1)` (1.016x) | `245.2 (237.3-268.2) -> 250.4 (240.1-275.9)` (1.021x) | `250.2 (243.0-279.2) -> 248.5 (241.3-262.1)` (0.993x) |
| `record-var-vec-2` | 200000 | `51.26 (48.85-57.87) -> 49.66 (48.75-56.91)` (0.969x) | `66.95 (64.89-75.76) -> 68.45 (64.62-77.57)` (1.022x) | `56.10 (53.27-62.07) -> 56.07 (54.43-69.29)` (1.000x) |
| `record-var-list-2` | 200000 | `49.87 (47.24-61.57) -> 49.18 (47.52-55.53)` (0.986x) | `68.39 (66.38-76.83) -> 69.04 (66.77-75.74)` (1.010x) | `56.88 (53.70-61.72) -> 58.51 (54.72-66.57)` (1.029x) |
| `record-var-vec-3` | 200000 | `57.47 (56.32-67.56) -> 58.32 (55.91-68.15)` (1.015x) | `67.62 (65.58-78.49) -> 68.72 (65.10-78.44)` (1.016x) | `59.81 (56.95-65.48) -> 61.02 (58.22-67.52)` (1.020x) |
| `record-var-list-3` | 200000 | `52.99 (52.19-54.69) -> 53.25 (51.20-64.45)` (1.005x) | `61.37 (57.80-66.50) -> 62.28 (58.37-72.95)` (1.015x) | `62.20 (58.95-70.42) -> 63.65 (59.78-74.58)` (1.023x) |
| `record-var-vec-6` | 200000 | `101.4 (96.21-117.2) -> 97.81 (95.43-109.9)` (0.965x) | `112.2 (103.8-124.3) -> 109.6 (103.0-119.0)` (0.977x) | `96.39 (91.85-106.5) -> 95.06 (93.59-102.1)` (0.986x) |
| `record-var-list-6` | 200000 | `126.6 (119.8-148.6) -> 127.0 (124.0-151.6)` (1.003x) | `253.0 (241.5-276.5) -> 261.4 (248.3-279.4)` (1.033x) | `253.9 (241.7-276.9) -> 249.3 (243.8-276.8)` (0.982x) |
| `host-var-vec-2` | 200000 | `50.59 (49.89-60.73) -> 50.81 (49.34-54.20)` (1.005x) | `67.15 (65.25-70.61) -> 69.08 (66.14-78.07)` (1.029x) | `47.93 (45.94-53.01) -> 48.18 (46.76-53.62)` (1.005x) |
| `host-var-list-2` | 200000 | `50.30 (47.62-64.29) -> 48.44 (47.60-55.59)` (0.963x) | `67.99 (67.68-77.99) -> 67.08 (65.55-79.90)` (0.987x) | `49.74 (48.19-55.82) -> 49.79 (48.56-57.44)` (1.001x) |
| `specify-var-vec-2` | 200000 | `51.39 (49.26-60.53) -> 52.11 (49.92-61.55)` (1.014x) | `66.18 (63.07-75.43) -> 65.97 (63.15-71.85)` (0.997x) | `51.25 (49.40-56.52) -> 51.41 (50.02-61.32)` (1.003x) |
| `specify-var-list-2` | 200000 | `49.76 (47.36-55.93) -> 48.75 (47.36-56.85)` (0.980x) | `66.69 (64.84-70.53) -> 67.44 (64.69-76.45)` (1.011x) | `48.62 (46.99-57.91) -> 50.90 (47.87-55.55)` (1.047x) |
| `mm-var-vec-2` | 150000 | `97.07 (94.56-117.6) -> 96.53 (94.78-117.0)` (0.994x) | `122.1 (118.3-140.5) -> 121.7 (120.3-141.7)` (0.997x) | `88.55 (84.64-103.1) -> 90.19 (87.21-102.9)` (1.018x) |
| `mm-var-list-2` | 150000 | `93.38 (89.56-122.2) -> 92.35 (90.33-112.3)` (0.989x) | `118.4 (111.5-132.0) -> 117.9 (114.7-134.5)` (0.995x) | `88.91 (85.94-104.0) -> 93.51 (87.97-104.8)` (1.052x) |
| `reify-create` | 100000 | `402.9 (396.8-446.0) -> 402.1 (392.6-448.7)` (0.998x) | `398.9 (383.0-421.0) -> 398.3 (382.9-425.2)` (0.999x) | `397.6 (386.7-461.3) -> 402.1 (393.8-457.3)` (1.011x) |
| `specify-create` | 50000 | `1862 (1708-1984) -> 1848 (1762-2136)` (0.993x) | `1705 (1653-1811) -> 1736 (1636-1910)` (1.018x) | `1715 (1624-1905) -> 1683 (1609-1901)` (0.981x) |
| `plain-fix-lazy-3` | 100000 | `84.26 (79.34-97.26) -> 82.23 (80.04-95.45)` (0.976x) | `178.8 (161.2-198.9) -> 188.4 (155.9-215.4)` (1.054x) | `102.9 (95.03-118.6) -> 116.4 (107.9-138.3)` (1.131x) |
| `plain-var-lazy-3` | 100000 | `117.7 (115.7-138.4) -> 121.6 (119.6-147.4)` (1.033x) | `168.1 (161.6-175.5) -> 172.9 (159.9-183.5)` (1.029x) | `103.3 (97.61-121.7) -> 111.9 (102.9-127.3)` (1.083x) |
| `plain-var-lazy-25` | 100000 | `116.9 (115.6-128.3) -> 120.8 (117.9-129.9)` (1.034x) | `158.2 (153.4-176.4) -> 163.3 (158.2-182.9)` (1.032x) | `104.8 (103.1-124.6) -> 112.3 (107.2-126.1)` (1.072x) |
| `kw-lazy-2` | 100000 | `81.02 (79.25-94.89) -> 85.05 (80.81-91.77)` (1.050x) | `134.8 (129.1-155.7) -> 141.4 (135.2-150.9)` (1.050x) | `104.7 (100.7-121.6) -> 122.2 (116.1-135.2)` (1.168x) |
| `map-lazy-2` | 100000 | `80.20 (76.80-92.95) -> 80.50 (77.66-96.58)` (1.004x) | `134.9 (130.8-154.7) -> 137.5 (128.7-150.0)` (1.019x) | `108.1 (103.8-135.0) -> 123.6 (117.4-141.6)` (1.143x) |
| `vec-lazy-1` | 100000 | `68.09 (65.74-81.75) -> 71.76 (68.65-85.84)` (1.054x) | `107.6 (100.2-121.0) -> 110.1 (106.8-126.9)` (1.023x) | `92.15 (87.49-115.7) -> 104.2 (100.5-115.0)` (1.131x) |
| `set-lazy-2` | 100000 | `83.23 (82.07-97.61) -> 85.47 (83.24-98.30)` (1.027x) | `140.7 (133.7-155.4) -> 141.7 (135.9-163.4)` (1.007x) | `106.7 (104.4-140.2) -> 117.8 (114.6-127.0)` (1.105x) |
| `var-fix-lazy-3` | 100000 | `86.32 (84.74-101.3) -> 86.78 (84.78-97.98)` (1.005x) | `160.1 (156.2-168.0) -> 162.9 (153.1-173.8)` (1.017x) | `106.1 (100.6-116.6) -> 114.3 (110.9-132.3)` (1.077x) |
| `var-var-lazy-3` | 100000 | `121.9 (117.0-144.3) -> 123.4 (122.3-141.1)` (1.012x) | `181.4 (174.7-187.0) -> 182.3 (176.2-192.6)` (1.005x) | `118.2 (113.1-133.2) -> 122.2 (115.4-136.9)` (1.034x) |
| `var-var-lazy-25` | 80000 | `129.2 (125.5-151.3) -> 134.8 (130.7-157.9)` (1.043x) | `174.7 (164.5-183.8) -> 173.5 (170.0-193.3)` (0.993x) | `121.1 (116.2-140.0) -> 130.2 (118.7-143.9)` (1.075x) |
| `meta-fix-lazy-3` | 100000 | `89.06 (85.53-92.50) -> 91.54 (86.99-108.1)` (1.028x) | `165.0 (158.5-180.9) -> 164.6 (161.5-185.0)` (0.997x) | `107.2 (104.4-119.0) -> 120.9 (114.0-137.2)` (1.128x) |
| `meta-var-lazy-3` | 100000 | `125.4 (120.4-150.3) -> 126.8 (124.8-150.8)` (1.012x) | `177.7 (172.6-206.1) -> 177.4 (173.9-206.0)` (0.998x) | `116.0 (113.2-131.8) -> 126.4 (115.6-131.3)` (1.090x) |
| `meta-var-lazy-25` | 80000 | `135.4 (127.5-150.5) -> 136.4 (134.0-146.2)` (1.008x) | `175.8 (174.1-201.0) -> 180.3 (173.3-200.3)` (1.026x) | `142.1 (140.2-170.5) -> 145.2 (138.5-168.2)` (1.022x) |
| `dt-fix-lazy-3` | 100000 | `92.61 (91.45-114.4) -> 95.04 (91.93-112.1)` (1.026x) | `167.3 (158.6-189.8) -> 173.9 (165.9-195.4)` (1.040x) | `95.67 (91.15-101.5) -> 115.5 (109.1-124.0)` (1.208x) |
| `reify-var-lazy-3` | 100000 | `135.6 (132.3-157.8) -> 144.3 (139.8-170.6)` (1.064x) | `207.6 (199.3-225.6) -> 199.1 (188.6-206.2)` (0.959x) | `131.4 (123.8-154.6) -> 139.7 (136.6-152.9)` (1.063x) |
| `reify-var-lazy-25` | 80000 | `279.9 (270.5-305.2) -> 155.7 (151.9-176.2)` (0.556x) | `715.2 (685.3-763.6) -> 187.9 (177.1-203.9)` (0.263x) | `318.1 (300.9-384.8) -> 146.1 (141.9-169.3)` (0.459x) |
| `deftype-var-lazy-3` | 100000 | `136.8 (132.5-151.1) -> 142.3 (139.7-167.9)` (1.040x) | `205.6 (199.7-233.2) -> 187.4 (176.3-193.2)` (0.911x) | `136.4 (131.3-159.8) -> 137.7 (133.2-144.4)` (1.009x) |
| `deftype-var-lazy-25` | 80000 | `277.9 (270.3-325.9) -> 152.5 (148.0-157.0)` (0.549x) | `717.6 (697.0-788.9) -> 185.3 (176.3-198.0)` (0.258x) | `309.7 (296.0-341.1) -> 160.4 (156.0-181.6)` (0.518x) |
| `mm-fix-lazy-3` | 80000 | `100.9 (98.82-119.5) -> 106.4 (104.0-124.2)` (1.055x) | `175.6 (172.4-201.3) -> 192.5 (183.2-218.1)` (1.096x) | `103.0 (94.77-122.0) -> 124.4 (122.2-148.8)` (1.207x) |
| `mm-var-lazy-3` | 80000 | `173.7 (168.1-210.2) -> 191.0 (187.8-218.9)` (1.100x) | `237.9 (229.5-269.3) -> 287.4 (271.2-319.8)` (1.208x) | `166.4 (158.8-185.2) -> 183.5 (180.0-212.8)` (1.103x) |
| `mm-var-lazy-25` | 80000 | `370.4 (362.4-458.2) -> 188.1 (181.8-222.6)` (0.508x) | `786.5 (765.2-840.8) -> 275.0 (258.8-302.1)` (0.350x) | `467.5 (445.7-524.5) -> 255.7 (245.9-287.3)` (0.547x) |

#### Every `apply-bench` row at >= 1.02x slower (164/426 rows)

| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? | All 3 orders |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `iso` | `plain-vec-2` | 500000 | 113.7 (110.9-127.8) | 121.1 (113.4-130.0) | 1.065x | overlap | iso=1.065x (slower), mix-fwd=1.001x (slower), mix-rev=1.030x (slower) |
| `none` | `mix-rev` | `plain-vec-2` | 500000 | 163.1 (158.8-172.5) | 167.9 (159.4-174.1) | 1.030x | overlap | iso=1.065x (slower), mix-fwd=1.001x (slower), mix-rev=1.030x (slower) |
| `none` | `mix-rev` | `plain-vec-25` | 100000 | 309.0 (303.4-317.5) | 338.1 (330.1-382.1) | 1.094x | SLOWER (no overlap) | iso=1.009x (slower), mix-fwd=1.003x (slower), mix-rev=1.094x (slower) |
| `none` | `mix-rev` | `plain-list-25` | 100000 | 159.7 (154.5-166.5) | 163.4 (149.8-181.6) | 1.023x | overlap | iso=1.004x (slower), mix-fwd=0.989x (faster), mix-rev=1.023x (slower) |
| `none` | `mix-rev` | `plain-lazy-2` | 100000 | 171.7 (167.9-181.4) | 181.1 (165.1-195.4) | 1.055x | overlap | iso=1.007x (slower), mix-fwd=0.977x (faster), mix-rev=1.055x (slower) |
| `none` | `mix-rev` | `plain-lazy-25` | 100000 | 248.0 (239.1-261.9) | 266.1 (254.4-299.9) | 1.073x | overlap | iso=1.003x (slower), mix-fwd=1.003x (slower), mix-rev=1.073x (slower) |
| `none` | `mix-fwd` | `plain-var-lazy` | 100000 | 224.0 (213.4-253.7) | 228.9 (217.6-243.7) | 1.022x | overlap | iso=1.006x (slower), mix-fwd=1.022x (slower), mix-rev=1.041x (slower) |
| `none` | `mix-rev` | `plain-var-lazy` | 100000 | 212.1 (200.0-228.7) | 220.9 (210.8-241.0) | 1.041x | overlap | iso=1.006x (slower), mix-fwd=1.022x (slower), mix-rev=1.041x (slower) |
| `none` | `iso` | `var-vec-2` | 300000 | 122.0 (117.7-133.1) | 124.7 (119.1-133.9) | 1.022x | overlap | iso=1.022x (slower), mix-fwd=1.028x (slower), mix-rev=0.993x (faster) |
| `none` | `mix-fwd` | `var-vec-2` | 300000 | 153.3 (146.5-172.7) | 157.6 (145.1-170.4) | 1.028x | overlap | iso=1.022x (slower), mix-fwd=1.028x (slower), mix-rev=0.993x (faster) |
| `none` | `iso` | `var-vec-25` | 80000 | 269.4 (262.8-285.3) | 290.0 (266.1-315.0) | 1.076x | overlap | iso=1.076x (slower), mix-fwd=1.010x (slower), mix-rev=1.110x (slower) |
| `none` | `mix-rev` | `var-vec-25` | 80000 | 337.3 (328.7-385.9) | 374.4 (361.4-423.9) | 1.110x | overlap | iso=1.076x (slower), mix-fwd=1.010x (slower), mix-rev=1.110x (slower) |
| `none` | `iso` | `var-list-2` | 200000 | 114.0 (111.7-127.4) | 118.4 (111.5-131.6) | 1.039x | overlap | iso=1.039x (slower), mix-fwd=1.004x (slower), mix-rev=1.004x (slower) |
| `none` | `iso` | `var-lazy-2` | 100000 | 136.6 (135.1-141.3) | 148.0 (135.2-161.5) | 1.084x | overlap | iso=1.084x (slower), mix-fwd=1.007x (slower), mix-rev=1.002x (slower) |
| `none` | `mix-fwd` | `var-lazy-25` | 80000 | 264.1 (256.7-288.7) | 284.6 (254.9-328.3) | 1.078x | overlap | iso=1.000x (faster), mix-fwd=1.078x (slower), mix-rev=1.037x (slower) |
| `none` | `mix-rev` | `var-lazy-25` | 80000 | 263.2 (260.1-287.4) | 272.9 (266.3-297.5) | 1.037x | overlap | iso=1.000x (faster), mix-fwd=1.078x (slower), mix-rev=1.037x (slower) |
| `none` | `iso` | `var-variadic-lazy` | 80000 | 190.7 (187.1-214.6) | 196.8 (193.1-239.1) | 1.032x | overlap | iso=1.032x (slower), mix-fwd=1.038x (slower), mix-rev=1.012x (slower) |
| `none` | `mix-fwd` | `var-variadic-lazy` | 80000 | 212.6 (204.0-220.9) | 220.6 (207.2-252.4) | 1.038x | overlap | iso=1.032x (slower), mix-fwd=1.038x (slower), mix-rev=1.012x (slower) |
| `none` | `iso` | `kw-vec-2` | 300000 | 108.2 (105.8-112.8) | 115.7 (106.2-125.6) | 1.069x | overlap | iso=1.069x (slower), mix-fwd=1.022x (slower), mix-rev=1.005x (slower) |
| `none` | `mix-fwd` | `kw-vec-2` | 300000 | 160.2 (155.7-180.9) | 163.7 (156.5-194.6) | 1.022x | overlap | iso=1.069x (slower), mix-fwd=1.022x (slower), mix-rev=1.005x (slower) |
| `none` | `iso` | `kw-list-2` | 300000 | 99.97 (96.03-116.1) | 102.1 (100.2-115.8) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=0.991x (faster), mix-rev=1.000x (faster) |
| `none` | `mix-fwd` | `map-list-2` | 300000 | 141.2 (137.9-146.9) | 144.3 (140.1-162.7) | 1.022x | overlap | iso=0.941x (faster), mix-fwd=1.022x (slower), mix-rev=0.999x (faster) |
| `none` | `mix-fwd` | `rec-vec-2` | 300000 | 177.3 (175.1-192.3) | 183.0 (175.5-193.1) | 1.032x | overlap | iso=1.017x (slower), mix-fwd=1.032x (slower), mix-rev=1.061x (slower) |
| `none` | `mix-rev` | `rec-vec-2` | 300000 | 180.3 (177.7-191.3) | 191.3 (178.0-202.6) | 1.061x | overlap | iso=1.017x (slower), mix-fwd=1.032x (slower), mix-rev=1.061x (slower) |
| `none` | `iso` | `rec-list-2` | 300000 | 113.6 (108.1-127.1) | 119.7 (111.3-130.3) | 1.055x | overlap | iso=1.055x (slower), mix-fwd=1.032x (slower), mix-rev=1.009x (slower) |
| `none` | `mix-fwd` | `rec-list-2` | 300000 | 162.5 (158.7-177.9) | 167.7 (160.8-175.7) | 1.032x | overlap | iso=1.055x (slower), mix-fwd=1.032x (slower), mix-rev=1.009x (slower) |
| `none` | `iso` | `dt-fix-list-2` | 300000 | 113.5 (110.3-122.9) | 117.7 (112.8-130.8) | 1.036x | overlap | iso=1.036x (slower), mix-fwd=1.015x (slower), mix-rev=1.005x (slower) |
| `none` | `iso` | `mm-list-2` | 200000 | 181.8 (174.9-192.7) | 185.9 (181.0-214.5) | 1.023x | overlap | iso=1.023x (slower), mix-fwd=1.013x (slower), mix-rev=1.017x (slower) |
| `none` | `iso` | `reify-var-vec-2` | 200000 | 150.5 (148.1-159.4) | 155.0 (149.3-174.6) | 1.030x | overlap | iso=1.030x (slower), mix-fwd=1.020x (slower), mix-rev=1.035x (slower) |
| `none` | `mix-fwd` | `reify-var-vec-2` | 200000 | 224.3 (216.1-238.4) | 228.9 (220.3-261.4) | 1.020x | overlap | iso=1.030x (slower), mix-fwd=1.020x (slower), mix-rev=1.035x (slower) |
| `none` | `mix-rev` | `reify-var-vec-2` | 200000 | 211.1 (204.2-237.7) | 218.4 (209.4-240.6) | 1.035x | overlap | iso=1.030x (slower), mix-fwd=1.020x (slower), mix-rev=1.035x (slower) |
| `none` | `mix-fwd` | `reify-var-list-2` | 200000 | 216.0 (204.4-222.3) | 222.1 (211.1-240.3) | 1.028x | overlap | iso=1.010x (slower), mix-fwd=1.028x (slower), mix-rev=1.036x (slower) |
| `none` | `mix-rev` | `reify-var-list-2` | 200000 | 197.7 (194.1-209.9) | 204.7 (194.9-220.6) | 1.036x | overlap | iso=1.010x (slower), mix-fwd=1.028x (slower), mix-rev=1.036x (slower) |
| `none` | `mix-rev` | `reify-var-list-3` | 200000 | 234.7 (227.2-274.6) | 241.2 (230.8-264.4) | 1.028x | overlap | iso=0.928x (faster), mix-fwd=0.981x (faster), mix-rev=1.028x (slower) |
| `none` | `iso` | `reify-var-vec-6` | 200000 | 180.8 (178.9-198.2) | 185.8 (181.3-207.5) | 1.028x | overlap | iso=1.028x (slower), mix-fwd=0.988x (faster), mix-rev=1.021x (slower) |
| `none` | `mix-rev` | `reify-var-vec-6` | 200000 | 311.2 (298.7-345.9) | 317.8 (306.1-352.6) | 1.021x | overlap | iso=1.028x (slower), mix-fwd=0.988x (faster), mix-rev=1.021x (slower) |
| `none` | `iso` | `reify-var-list-6` | 200000 | 162.2 (157.2-193.0) | 173.0 (161.2-197.0) | 1.067x | overlap | iso=1.067x (slower), mix-fwd=0.990x (faster), mix-rev=0.989x (faster) |
| `none` | `mix-rev` | `deftype-var-vec-2` | 200000 | 208.9 (201.5-230.6) | 213.1 (203.8-234.2) | 1.020x | overlap | iso=1.002x (slower), mix-fwd=0.997x (faster), mix-rev=1.020x (slower) |
| `none` | `iso` | `deftype-var-list-2` | 200000 | 145.9 (138.9-156.9) | 151.3 (146.8-226.1) | 1.037x | overlap | iso=1.037x (slower), mix-fwd=0.993x (faster), mix-rev=0.996x (faster) |
| `none` | `mix-fwd` | `deftype-var-vec-3` | 200000 | 266.0 (258.4-292.1) | 274.0 (257.2-303.3) | 1.030x | overlap | iso=0.925x (faster), mix-fwd=1.030x (slower), mix-rev=0.987x (faster) |
| `none` | `iso` | `deftype-var-list-3` | 200000 | 166.7 (160.7-186.9) | 170.3 (165.3-191.4) | 1.022x | overlap | iso=1.022x (slower), mix-fwd=1.018x (slower), mix-rev=0.977x (faster) |
| `none` | `mix-rev` | `record-var-vec-2` | 200000 | 209.2 (204.6-237.6) | 216.9 (209.3-238.3) | 1.037x | overlap | iso=1.002x (slower), mix-fwd=0.987x (faster), mix-rev=1.037x (slower) |
| `none` | `iso` | `record-var-list-3` | 200000 | 167.4 (160.7-179.5) | 170.9 (165.2-195.4) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=1.023x (slower), mix-rev=1.003x (slower) |
| `none` | `mix-fwd` | `record-var-list-3` | 200000 | 248.8 (243.9-270.6) | 254.5 (241.8-265.1) | 1.023x | overlap | iso=1.021x (slower), mix-fwd=1.023x (slower), mix-rev=1.003x (slower) |
| `none` | `mix-fwd` | `record-var-vec-6` | 200000 | 327.2 (320.9-364.2) | 339.5 (320.5-359.1) | 1.037x | overlap | iso=0.972x (faster), mix-fwd=1.037x (slower), mix-rev=1.011x (slower) |
| `none` | `iso` | `record-var-list-6` | 200000 | 163.0 (158.0-178.1) | 168.2 (160.7-193.9) | 1.032x | overlap | iso=1.032x (slower), mix-fwd=1.031x (slower), mix-rev=0.976x (faster) |
| `none` | `mix-fwd` | `record-var-list-6` | 200000 | 292.0 (281.3-312.6) | 301.1 (284.2-325.5) | 1.031x | overlap | iso=1.032x (slower), mix-fwd=1.031x (slower), mix-rev=0.976x (faster) |
| `none` | `mix-fwd` | `specify-var-vec-2` | 200000 | 223.0 (217.6-262.1) | 227.7 (220.1-246.0) | 1.021x | overlap | iso=1.011x (slower), mix-fwd=1.021x (slower), mix-rev=1.021x (slower) |
| `none` | `mix-rev` | `specify-var-vec-2` | 200000 | 209.7 (206.2-242.4) | 214.0 (209.8-247.8) | 1.021x | overlap | iso=1.011x (slower), mix-fwd=1.021x (slower), mix-rev=1.021x (slower) |
| `none` | `mix-fwd` | `mm-var-vec-2` | 150000 | 347.4 (338.3-377.8) | 355.0 (334.1-386.5) | 1.022x | overlap | iso=1.008x (slower), mix-fwd=1.022x (slower), mix-rev=1.034x (slower) |
| `none` | `mix-rev` | `mm-var-vec-2` | 150000 | 315.4 (308.5-359.5) | 326.2 (311.3-351.4) | 1.034x | overlap | iso=1.008x (slower), mix-fwd=1.022x (slower), mix-rev=1.034x (slower) |
| `none` | `iso` | `reify-create` | 100000 | 435.5 (431.9-455.0) | 445.7 (424.0-490.5) | 1.023x | overlap | iso=1.023x (slower), mix-fwd=1.032x (slower), mix-rev=0.972x (faster) |
| `none` | `mix-fwd` | `reify-create` | 100000 | 432.3 (422.6-443.4) | 446.2 (424.0-480.7) | 1.032x | overlap | iso=1.023x (slower), mix-fwd=1.032x (slower), mix-rev=0.972x (faster) |
| `none` | `iso` | `specify-create` | 50000 | 1707 (1627-1948) | 1800 (1596-2121) | 1.055x | overlap | iso=1.055x (slower), mix-fwd=1.092x (slower), mix-rev=0.999x (faster) |
| `none` | `mix-fwd` | `specify-create` | 50000 | 1687 (1662-1947) | 1842 (1654-1920) | 1.092x | overlap | iso=1.055x (slower), mix-fwd=1.092x (slower), mix-rev=0.999x (faster) |
| `none` | `mix-fwd` | `plain-fix-lazy-3` | 100000 | 201.7 (197.0-227.0) | 209.9 (198.8-234.7) | 1.040x | overlap | iso=1.001x (slower), mix-fwd=1.040x (slower), mix-rev=1.092x (slower) |
| `none` | `mix-rev` | `plain-fix-lazy-3` | 100000 | 141.4 (138.5-164.3) | 154.4 (148.3-178.1) | 1.092x | overlap | iso=1.001x (slower), mix-fwd=1.040x (slower), mix-rev=1.092x (slower) |
| `none` | `iso` | `plain-var-lazy-3` | 100000 | 168.7 (164.2-171.8) | 181.2 (167.1-206.9) | 1.074x | overlap | iso=1.074x (slower), mix-fwd=1.008x (slower), mix-rev=1.002x (slower) |
| `none` | `iso` | `plain-var-lazy-25` | 100000 | 168.8 (164.4-197.7) | 174.1 (168.1-201.1) | 1.032x | overlap | iso=1.032x (slower), mix-fwd=1.019x (slower), mix-rev=1.004x (slower) |
| `none` | `iso` | `kw-lazy-2` | 100000 | 117.6 (115.3-123.0) | 121.7 (116.6-153.3) | 1.035x | overlap | iso=1.035x (slower), mix-fwd=1.040x (slower), mix-rev=1.108x (slower) |
| `none` | `mix-fwd` | `kw-lazy-2` | 100000 | 176.6 (171.7-196.5) | 183.7 (170.7-205.8) | 1.040x | overlap | iso=1.035x (slower), mix-fwd=1.040x (slower), mix-rev=1.108x (slower) |
| `none` | `mix-rev` | `kw-lazy-2` | 100000 | 141.8 (139.8-161.5) | 157.2 (152.3-163.8) | 1.108x | overlap | iso=1.035x (slower), mix-fwd=1.040x (slower), mix-rev=1.108x (slower) |
| `none` | `iso` | `map-lazy-2` | 100000 | 122.4 (117.4-140.0) | 125.0 (120.4-139.4) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=1.057x (slower), mix-rev=1.089x (slower) |
| `none` | `mix-fwd` | `map-lazy-2` | 100000 | 166.3 (160.2-185.8) | 175.7 (169.9-195.4) | 1.057x | overlap | iso=1.021x (slower), mix-fwd=1.057x (slower), mix-rev=1.089x (slower) |
| `none` | `mix-rev` | `map-lazy-2` | 100000 | 145.1 (142.7-167.8) | 157.9 (154.4-161.9) | 1.089x | overlap | iso=1.021x (slower), mix-fwd=1.057x (slower), mix-rev=1.089x (slower) |
| `none` | `iso` | `vec-lazy-1` | 100000 | 105.5 (103.2-120.4) | 107.8 (103.1-128.3) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=1.118x (slower), mix-rev=1.083x (slower) |
| `none` | `mix-fwd` | `vec-lazy-1` | 100000 | 142.7 (138.3-159.4) | 159.6 (140.2-171.9) | 1.118x | overlap | iso=1.021x (slower), mix-fwd=1.118x (slower), mix-rev=1.083x (slower) |
| `none` | `mix-rev` | `vec-lazy-1` | 100000 | 128.7 (121.5-147.5) | 139.3 (134.4-142.2) | 1.083x | overlap | iso=1.021x (slower), mix-fwd=1.118x (slower), mix-rev=1.083x (slower) |
| `none` | `mix-fwd` | `set-lazy-2` | 100000 | 179.7 (174.6-199.7) | 186.6 (173.2-202.7) | 1.038x | overlap | iso=1.000x (slower), mix-fwd=1.038x (slower), mix-rev=1.078x (slower) |
| `none` | `mix-rev` | `set-lazy-2` | 100000 | 146.3 (140.0-169.5) | 157.7 (151.8-180.6) | 1.078x | overlap | iso=1.000x (slower), mix-fwd=1.038x (slower), mix-rev=1.078x (slower) |
| `none` | `mix-rev` | `var-fix-lazy-3` | 100000 | 144.6 (140.3-171.9) | 159.7 (153.2-180.5) | 1.104x | overlap | iso=0.995x (faster), mix-fwd=1.017x (slower), mix-rev=1.104x (slower) |
| `none` | `mix-fwd` | `var-var-lazy-3` | 100000 | 257.7 (249.9-309.2) | 263.5 (257.1-273.4) | 1.023x | overlap | iso=0.988x (faster), mix-fwd=1.023x (slower), mix-rev=1.023x (slower) |
| `none` | `mix-rev` | `var-var-lazy-3` | 100000 | 180.9 (176.0-194.6) | 185.1 (177.3-212.4) | 1.023x | overlap | iso=0.988x (faster), mix-fwd=1.023x (slower), mix-rev=1.023x (slower) |
| `none` | `mix-rev` | `meta-fix-lazy-3` | 100000 | 147.1 (142.4-154.4) | 158.5 (155.3-173.3) | 1.078x | SLOWER (no overlap) | iso=1.005x (slower), mix-fwd=1.014x (slower), mix-rev=1.078x (slower) |
| `none` | `mix-fwd` | `dt-fix-lazy-3` | 100000 | 212.8 (201.7-244.0) | 217.8 (211.4-241.4) | 1.023x | overlap | iso=1.004x (slower), mix-fwd=1.023x (slower), mix-rev=1.110x (slower) |
| `none` | `mix-rev` | `dt-fix-lazy-3` | 100000 | 143.7 (141.7-161.0) | 159.5 (152.4-181.1) | 1.110x | overlap | iso=1.004x (slower), mix-fwd=1.023x (slower), mix-rev=1.110x (slower) |
| `none` | `iso` | `reify-var-lazy-3` | 100000 | 187.4 (179.0-219.2) | 191.5 (189.6-217.3) | 1.022x | overlap | iso=1.022x (slower), mix-fwd=1.030x (slower), mix-rev=1.064x (slower) |
| `none` | `mix-fwd` | `reify-var-lazy-3` | 100000 | 259.0 (251.0-290.4) | 266.9 (257.3-296.3) | 1.030x | overlap | iso=1.022x (slower), mix-fwd=1.030x (slower), mix-rev=1.064x (slower) |
| `none` | `mix-rev` | `reify-var-lazy-3` | 100000 | 189.7 (182.4-215.8) | 201.9 (195.3-228.2) | 1.064x | overlap | iso=1.022x (slower), mix-fwd=1.030x (slower), mix-rev=1.064x (slower) |
| `none` | `iso` | `deftype-var-lazy-3` | 100000 | 184.2 (177.3-209.5) | 191.2 (185.5-199.1) | 1.038x | overlap | iso=1.038x (slower), mix-fwd=1.035x (slower), mix-rev=1.094x (slower) |
| `none` | `mix-fwd` | `deftype-var-lazy-3` | 100000 | 255.6 (250.7-279.4) | 264.5 (249.4-284.8) | 1.035x | overlap | iso=1.038x (slower), mix-fwd=1.035x (slower), mix-rev=1.094x (slower) |
| `none` | `mix-rev` | `deftype-var-lazy-3` | 100000 | 188.0 (182.9-210.1) | 205.6 (197.8-230.2) | 1.094x | overlap | iso=1.038x (slower), mix-fwd=1.035x (slower), mix-rev=1.094x (slower) |
| `none` | `mix-fwd` | `mm-fix-lazy-3` | 80000 | 292.5 (286.5-332.2) | 306.5 (302.5-347.4) | 1.048x | overlap | iso=0.997x (faster), mix-fwd=1.048x (slower), mix-rev=1.112x (slower) |
| `none` | `mix-rev` | `mm-fix-lazy-3` | 80000 | 204.9 (197.8-246.7) | 227.7 (221.8-266.3) | 1.112x | overlap | iso=0.997x (faster), mix-fwd=1.048x (slower), mix-rev=1.112x (slower) |
| `none` | `iso` | `mm-var-lazy-3` | 80000 | 287.2 (278.3-327.7) | 307.4 (299.3-374.4) | 1.070x | overlap | iso=1.070x (slower), mix-fwd=1.306x (slower), mix-rev=1.136x (slower) |
| `none` | `mix-fwd` | `mm-var-lazy-3` | 80000 | 361.9 (353.0-411.2) | 472.6 (452.2-527.2) | 1.306x | SLOWER (no overlap) | iso=1.070x (slower), mix-fwd=1.306x (slower), mix-rev=1.136x (slower) |
| `none` | `mix-rev` | `mm-var-lazy-3` | 80000 | 280.8 (261.2-309.1) | 318.9 (308.4-355.9) | 1.136x | overlap | iso=1.070x (slower), mix-fwd=1.306x (slower), mix-rev=1.136x (slower) |
| `advanced` | `mix-rev` | `plain-list-25` | 100000 | 39.36 (35.18-45.26) | 40.71 (39.58-47.53) | 1.034x | overlap | iso=1.010x (slower), mix-fwd=1.019x (slower), mix-rev=1.034x (slower) |
| `advanced` | `mix-fwd` | `plain-lazy-2` | 100000 | 87.83 (85.49-101.6) | 90.22 (87.15-99.66) | 1.027x | overlap | iso=1.004x (slower), mix-fwd=1.027x (slower), mix-rev=0.993x (faster) |
| `advanced` | `iso` | `plain-lazy-25` | 100000 | 162.2 (159.1-187.3) | 170.7 (160.4-197.2) | 1.052x | overlap | iso=1.052x (slower), mix-fwd=1.007x (slower), mix-rev=1.018x (slower) |
| `advanced` | `iso` | `plain-var-lazy` | 100000 | 124.1 (122.2-143.8) | 128.7 (121.1-144.7) | 1.037x | overlap | iso=1.037x (slower), mix-fwd=1.006x (slower), mix-rev=1.037x (slower) |
| `advanced` | `mix-rev` | `plain-var-lazy` | 100000 | 145.0 (141.4-161.5) | 150.3 (145.6-159.2) | 1.037x | overlap | iso=1.037x (slower), mix-fwd=1.006x (slower), mix-rev=1.037x (slower) |
| `advanced` | `mix-rev` | `var-vec-2` | 300000 | 45.02 (43.21-49.43) | 47.82 (46.29-53.22) | 1.062x | overlap | iso=0.995x (faster), mix-fwd=1.002x (slower), mix-rev=1.062x (slower) |
| `advanced` | `mix-fwd` | `var-list-2` | 200000 | 36.07 (33.99-41.79) | 37.52 (35.18-41.27) | 1.040x | overlap | iso=1.018x (slower), mix-fwd=1.040x (slower), mix-rev=0.992x (faster) |
| `advanced` | `mix-fwd` | `var-lazy-2` | 100000 | 84.33 (80.60-96.40) | 86.18 (83.57-97.98) | 1.022x | overlap | iso=0.983x (faster), mix-fwd=1.022x (slower), mix-rev=1.012x (slower) |
| `advanced` | `mix-fwd` | `var-lazy-25` | 80000 | 177.8 (171.6-196.1) | 181.8 (177.6-205.5) | 1.022x | overlap | iso=1.010x (slower), mix-fwd=1.022x (slower), mix-rev=1.035x (slower) |
| `advanced` | `mix-rev` | `var-lazy-25` | 80000 | 209.2 (200.0-239.6) | 216.5 (211.8-230.3) | 1.035x | overlap | iso=1.010x (slower), mix-fwd=1.022x (slower), mix-rev=1.035x (slower) |
| `advanced` | `iso` | `var-variadic-lazy` | 80000 | 136.8 (134.2-159.0) | 140.4 (136.6-158.1) | 1.027x | overlap | iso=1.027x (slower), mix-fwd=1.021x (slower), mix-rev=1.007x (slower) |
| `advanced` | `mix-fwd` | `var-variadic-lazy` | 80000 | 129.4 (125.9-152.7) | 132.2 (126.7-153.9) | 1.021x | overlap | iso=1.027x (slower), mix-fwd=1.021x (slower), mix-rev=1.007x (slower) |
| `advanced` | `mix-fwd` | `kw-list-2` | 300000 | 19.51 (18.78-19.75) | 20.28 (18.97-24.56) | 1.039x | overlap | iso=1.005x (slower), mix-fwd=1.039x (slower), mix-rev=1.012x (slower) |
| `advanced` | `mix-fwd` | `map-vec-2` | 300000 | 31.05 (30.03-35.22) | 31.93 (30.23-38.19) | 1.029x | overlap | iso=1.009x (slower), mix-fwd=1.029x (slower), mix-rev=0.995x (faster) |
| `advanced` | `mix-fwd` | `map-list-2` | 300000 | 25.59 (24.64-26.33) | 26.13 (25.17-32.18) | 1.021x | overlap | iso=1.013x (slower), mix-fwd=1.021x (slower), mix-rev=0.985x (faster) |
| `advanced` | `mix-fwd` | `rec-vec-2` | 300000 | 38.35 (37.74-41.23) | 39.21 (37.40-41.15) | 1.023x | overlap | iso=1.000x (faster), mix-fwd=1.023x (slower), mix-rev=1.007x (slower) |
| `advanced` | `iso` | `rec-list-2` | 300000 | 15.11 (14.82-17.19) | 15.50 (14.76-18.46) | 1.026x | overlap | iso=1.026x (slower), mix-fwd=1.014x (slower), mix-rev=1.022x (slower) |
| `advanced` | `mix-rev` | `rec-list-2` | 300000 | 36.49 (35.36-39.92) | 37.29 (35.35-42.43) | 1.022x | overlap | iso=1.026x (slower), mix-fwd=1.014x (slower), mix-rev=1.022x (slower) |
| `advanced` | `mix-fwd` | `dt-fix-list-2` | 300000 | 36.34 (34.50-42.02) | 37.33 (36.05-40.90) | 1.027x | overlap | iso=0.996x (faster), mix-fwd=1.027x (slower), mix-rev=0.985x (faster) |
| `advanced` | `mix-fwd` | `reify-var-list-2` | 200000 | 63.34 (61.22-72.92) | 64.78 (59.71-71.10) | 1.023x | overlap | iso=0.982x (faster), mix-fwd=1.023x (slower), mix-rev=1.000x (faster) |
| `advanced` | `mix-fwd` | `reify-var-vec-3` | 200000 | 63.42 (61.47-72.94) | 66.02 (61.56-73.58) | 1.041x | overlap | iso=0.985x (faster), mix-fwd=1.041x (slower), mix-rev=1.011x (slower) |
| `advanced` | `mix-fwd` | `reify-var-list-3` | 200000 | 59.71 (57.70-68.16) | 63.01 (58.35-73.94) | 1.055x | overlap | iso=0.988x (faster), mix-fwd=1.055x (slower), mix-rev=1.013x (slower) |
| `advanced` | `mix-fwd` | `reify-var-vec-6` | 200000 | 103.5 (100.8-116.7) | 107.9 (103.0-122.9) | 1.043x | overlap | iso=1.009x (slower), mix-fwd=1.043x (slower), mix-rev=1.014x (slower) |
| `advanced` | `iso` | `reify-var-list-6` | 200000 | 125.5 (121.1-143.7) | 129.4 (122.7-140.9) | 1.031x | overlap | iso=1.031x (slower), mix-fwd=1.028x (slower), mix-rev=0.994x (faster) |
| `advanced` | `mix-fwd` | `reify-var-list-6` | 200000 | 244.2 (238.7-267.6) | 251.1 (237.9-283.0) | 1.028x | overlap | iso=1.031x (slower), mix-fwd=1.028x (slower), mix-rev=0.994x (faster) |
| `advanced` | `mix-fwd` | `deftype-var-vec-2` | 200000 | 70.51 (66.96-80.47) | 72.44 (67.55-81.82) | 1.027x | overlap | iso=1.001x (slower), mix-fwd=1.027x (slower), mix-rev=0.997x (faster) |
| `advanced` | `iso` | `deftype-var-vec-3` | 200000 | 57.45 (56.08-75.26) | 58.71 (55.69-67.53) | 1.022x | overlap | iso=1.022x (slower), mix-fwd=1.033x (slower), mix-rev=0.980x (faster) |
| `advanced` | `mix-fwd` | `deftype-var-vec-3` | 200000 | 67.31 (64.02-69.88) | 69.55 (64.04-85.73) | 1.033x | overlap | iso=1.022x (slower), mix-fwd=1.033x (slower), mix-rev=0.980x (faster) |
| `advanced` | `mix-rev` | `deftype-var-list-3` | 200000 | 64.16 (62.53-72.53) | 65.89 (61.83-74.71) | 1.027x | overlap | iso=1.000x (faster), mix-fwd=1.007x (slower), mix-rev=1.027x (slower) |
| `advanced` | `mix-fwd` | `deftype-var-vec-6` | 200000 | 105.2 (103.0-116.0) | 107.5 (103.3-118.6) | 1.022x | overlap | iso=0.996x (faster), mix-fwd=1.022x (slower), mix-rev=1.000x (slower) |
| `advanced` | `mix-fwd` | `deftype-var-list-6` | 200000 | 245.2 (237.3-268.2) | 250.4 (240.1-275.9) | 1.021x | overlap | iso=1.016x (slower), mix-fwd=1.021x (slower), mix-rev=0.993x (faster) |
| `advanced` | `mix-fwd` | `record-var-vec-2` | 200000 | 66.95 (64.89-75.76) | 68.45 (64.62-77.57) | 1.022x | overlap | iso=0.969x (faster), mix-fwd=1.022x (slower), mix-rev=1.000x (faster) |
| `advanced` | `mix-rev` | `record-var-list-2` | 200000 | 56.88 (53.70-61.72) | 58.51 (54.72-66.57) | 1.029x | overlap | iso=0.986x (faster), mix-fwd=1.010x (slower), mix-rev=1.029x (slower) |
| `advanced` | `mix-rev` | `record-var-vec-3` | 200000 | 59.81 (56.95-65.48) | 61.02 (58.22-67.52) | 1.020x | overlap | iso=1.015x (slower), mix-fwd=1.016x (slower), mix-rev=1.020x (slower) |
| `advanced` | `mix-rev` | `record-var-list-3` | 200000 | 62.20 (58.95-70.42) | 63.65 (59.78-74.58) | 1.023x | overlap | iso=1.005x (slower), mix-fwd=1.015x (slower), mix-rev=1.023x (slower) |
| `advanced` | `mix-fwd` | `record-var-list-6` | 200000 | 253.0 (241.5-276.5) | 261.4 (248.3-279.4) | 1.033x | overlap | iso=1.003x (slower), mix-fwd=1.033x (slower), mix-rev=0.982x (faster) |
| `advanced` | `mix-fwd` | `host-var-vec-2` | 200000 | 67.15 (65.25-70.61) | 69.08 (66.14-78.07) | 1.029x | overlap | iso=1.005x (slower), mix-fwd=1.029x (slower), mix-rev=1.005x (slower) |
| `advanced` | `mix-rev` | `specify-var-list-2` | 200000 | 48.62 (46.99-57.91) | 50.90 (47.87-55.55) | 1.047x | overlap | iso=0.980x (faster), mix-fwd=1.011x (slower), mix-rev=1.047x (slower) |
| `advanced` | `mix-rev` | `mm-var-list-2` | 150000 | 88.91 (85.94-104.0) | 93.51 (87.97-104.8) | 1.052x | overlap | iso=0.989x (faster), mix-fwd=0.995x (faster), mix-rev=1.052x (slower) |
| `advanced` | `mix-fwd` | `plain-fix-lazy-3` | 100000 | 178.8 (161.2-198.9) | 188.4 (155.9-215.4) | 1.054x | overlap | iso=0.976x (faster), mix-fwd=1.054x (slower), mix-rev=1.131x (slower) |
| `advanced` | `mix-rev` | `plain-fix-lazy-3` | 100000 | 102.9 (95.03-118.6) | 116.4 (107.9-138.3) | 1.131x | overlap | iso=0.976x (faster), mix-fwd=1.054x (slower), mix-rev=1.131x (slower) |
| `advanced` | `iso` | `plain-var-lazy-3` | 100000 | 117.7 (115.7-138.4) | 121.6 (119.6-147.4) | 1.033x | overlap | iso=1.033x (slower), mix-fwd=1.029x (slower), mix-rev=1.083x (slower) |
| `advanced` | `mix-fwd` | `plain-var-lazy-3` | 100000 | 168.1 (161.6-175.5) | 172.9 (159.9-183.5) | 1.029x | overlap | iso=1.033x (slower), mix-fwd=1.029x (slower), mix-rev=1.083x (slower) |
| `advanced` | `mix-rev` | `plain-var-lazy-3` | 100000 | 103.3 (97.61-121.7) | 111.9 (102.9-127.3) | 1.083x | overlap | iso=1.033x (slower), mix-fwd=1.029x (slower), mix-rev=1.083x (slower) |
| `advanced` | `iso` | `plain-var-lazy-25` | 100000 | 116.9 (115.6-128.3) | 120.8 (117.9-129.9) | 1.034x | overlap | iso=1.034x (slower), mix-fwd=1.032x (slower), mix-rev=1.072x (slower) |
| `advanced` | `mix-fwd` | `plain-var-lazy-25` | 100000 | 158.2 (153.4-176.4) | 163.3 (158.2-182.9) | 1.032x | overlap | iso=1.034x (slower), mix-fwd=1.032x (slower), mix-rev=1.072x (slower) |
| `advanced` | `mix-rev` | `plain-var-lazy-25` | 100000 | 104.8 (103.1-124.6) | 112.3 (107.2-126.1) | 1.072x | overlap | iso=1.034x (slower), mix-fwd=1.032x (slower), mix-rev=1.072x (slower) |
| `advanced` | `iso` | `kw-lazy-2` | 100000 | 81.02 (79.25-94.89) | 85.05 (80.81-91.77) | 1.050x | overlap | iso=1.050x (slower), mix-fwd=1.050x (slower), mix-rev=1.168x (slower) |
| `advanced` | `mix-fwd` | `kw-lazy-2` | 100000 | 134.8 (129.1-155.7) | 141.4 (135.2-150.9) | 1.050x | overlap | iso=1.050x (slower), mix-fwd=1.050x (slower), mix-rev=1.168x (slower) |
| `advanced` | `mix-rev` | `kw-lazy-2` | 100000 | 104.7 (100.7-121.6) | 122.2 (116.1-135.2) | 1.168x | overlap | iso=1.050x (slower), mix-fwd=1.050x (slower), mix-rev=1.168x (slower) |
| `advanced` | `mix-rev` | `map-lazy-2` | 100000 | 108.1 (103.8-135.0) | 123.6 (117.4-141.6) | 1.143x | overlap | iso=1.004x (slower), mix-fwd=1.019x (slower), mix-rev=1.143x (slower) |
| `advanced` | `iso` | `vec-lazy-1` | 100000 | 68.09 (65.74-81.75) | 71.76 (68.65-85.84) | 1.054x | overlap | iso=1.054x (slower), mix-fwd=1.023x (slower), mix-rev=1.131x (slower) |
| `advanced` | `mix-fwd` | `vec-lazy-1` | 100000 | 107.6 (100.2-121.0) | 110.1 (106.8-126.9) | 1.023x | overlap | iso=1.054x (slower), mix-fwd=1.023x (slower), mix-rev=1.131x (slower) |
| `advanced` | `mix-rev` | `vec-lazy-1` | 100000 | 92.15 (87.49-115.7) | 104.2 (100.5-115.0) | 1.131x | overlap | iso=1.054x (slower), mix-fwd=1.023x (slower), mix-rev=1.131x (slower) |
| `advanced` | `iso` | `set-lazy-2` | 100000 | 83.23 (82.07-97.61) | 85.47 (83.24-98.30) | 1.027x | overlap | iso=1.027x (slower), mix-fwd=1.007x (slower), mix-rev=1.105x (slower) |
| `advanced` | `mix-rev` | `set-lazy-2` | 100000 | 106.7 (104.4-140.2) | 117.8 (114.6-127.0) | 1.105x | overlap | iso=1.027x (slower), mix-fwd=1.007x (slower), mix-rev=1.105x (slower) |
| `advanced` | `mix-rev` | `var-fix-lazy-3` | 100000 | 106.1 (100.6-116.6) | 114.3 (110.9-132.3) | 1.077x | overlap | iso=1.005x (slower), mix-fwd=1.017x (slower), mix-rev=1.077x (slower) |
| `advanced` | `mix-rev` | `var-var-lazy-3` | 100000 | 118.2 (113.1-133.2) | 122.2 (115.4-136.9) | 1.034x | overlap | iso=1.012x (slower), mix-fwd=1.005x (slower), mix-rev=1.034x (slower) |
| `advanced` | `iso` | `var-var-lazy-25` | 80000 | 129.2 (125.5-151.3) | 134.8 (130.7-157.9) | 1.043x | overlap | iso=1.043x (slower), mix-fwd=0.993x (faster), mix-rev=1.075x (slower) |
| `advanced` | `mix-rev` | `var-var-lazy-25` | 80000 | 121.1 (116.2-140.0) | 130.2 (118.7-143.9) | 1.075x | overlap | iso=1.043x (slower), mix-fwd=0.993x (faster), mix-rev=1.075x (slower) |
| `advanced` | `iso` | `meta-fix-lazy-3` | 100000 | 89.06 (85.53-92.50) | 91.54 (86.99-108.1) | 1.028x | overlap | iso=1.028x (slower), mix-fwd=0.997x (faster), mix-rev=1.128x (slower) |
| `advanced` | `mix-rev` | `meta-fix-lazy-3` | 100000 | 107.2 (104.4-119.0) | 120.9 (114.0-137.2) | 1.128x | overlap | iso=1.028x (slower), mix-fwd=0.997x (faster), mix-rev=1.128x (slower) |
| `advanced` | `mix-rev` | `meta-var-lazy-3` | 100000 | 116.0 (113.2-131.8) | 126.4 (115.6-131.3) | 1.090x | overlap | iso=1.012x (slower), mix-fwd=0.998x (faster), mix-rev=1.090x (slower) |
| `advanced` | `mix-fwd` | `meta-var-lazy-25` | 80000 | 175.8 (174.1-201.0) | 180.3 (173.3-200.3) | 1.026x | overlap | iso=1.008x (slower), mix-fwd=1.026x (slower), mix-rev=1.022x (slower) |
| `advanced` | `mix-rev` | `meta-var-lazy-25` | 80000 | 142.1 (140.2-170.5) | 145.2 (138.5-168.2) | 1.022x | overlap | iso=1.008x (slower), mix-fwd=1.026x (slower), mix-rev=1.022x (slower) |
| `advanced` | `iso` | `dt-fix-lazy-3` | 100000 | 92.61 (91.45-114.4) | 95.04 (91.93-112.1) | 1.026x | overlap | iso=1.026x (slower), mix-fwd=1.040x (slower), mix-rev=1.208x (slower) |
| `advanced` | `mix-fwd` | `dt-fix-lazy-3` | 100000 | 167.3 (158.6-189.8) | 173.9 (165.9-195.4) | 1.040x | overlap | iso=1.026x (slower), mix-fwd=1.040x (slower), mix-rev=1.208x (slower) |
| `advanced` | `mix-rev` | `dt-fix-lazy-3` | 100000 | 95.67 (91.15-101.5) | 115.5 (109.1-124.0) | 1.208x | SLOWER (no overlap) | iso=1.026x (slower), mix-fwd=1.040x (slower), mix-rev=1.208x (slower) |
| `advanced` | `iso` | `reify-var-lazy-3` | 100000 | 135.6 (132.3-157.8) | 144.3 (139.8-170.6) | 1.064x | overlap | iso=1.064x (slower), mix-fwd=0.959x (faster), mix-rev=1.063x (slower) |
| `advanced` | `mix-rev` | `reify-var-lazy-3` | 100000 | 131.4 (123.8-154.6) | 139.7 (136.6-152.9) | 1.063x | overlap | iso=1.064x (slower), mix-fwd=0.959x (faster), mix-rev=1.063x (slower) |
| `advanced` | `iso` | `deftype-var-lazy-3` | 100000 | 136.8 (132.5-151.1) | 142.3 (139.7-167.9) | 1.040x | overlap | iso=1.040x (slower), mix-fwd=0.911x (faster), mix-rev=1.009x (slower) |
| `advanced` | `iso` | `mm-fix-lazy-3` | 80000 | 100.9 (98.82-119.5) | 106.4 (104.0-124.2) | 1.055x | overlap | iso=1.055x (slower), mix-fwd=1.096x (slower), mix-rev=1.207x (slower) |
| `advanced` | `mix-fwd` | `mm-fix-lazy-3` | 80000 | 175.6 (172.4-201.3) | 192.5 (183.2-218.1) | 1.096x | overlap | iso=1.055x (slower), mix-fwd=1.096x (slower), mix-rev=1.207x (slower) |
| `advanced` | `mix-rev` | `mm-fix-lazy-3` | 80000 | 103.0 (94.77-122.0) | 124.4 (122.2-148.8) | 1.207x | SLOWER (no overlap) | iso=1.055x (slower), mix-fwd=1.096x (slower), mix-rev=1.207x (slower) |
| `advanced` | `iso` | `mm-var-lazy-3` | 80000 | 173.7 (168.1-210.2) | 191.0 (187.8-218.9) | 1.100x | overlap | iso=1.100x (slower), mix-fwd=1.208x (slower), mix-rev=1.103x (slower) |
| `advanced` | `mix-fwd` | `mm-var-lazy-3` | 80000 | 237.9 (229.5-269.3) | 287.4 (271.2-319.8) | 1.208x | SLOWER (no overlap) | iso=1.100x (slower), mix-fwd=1.208x (slower), mix-rev=1.103x (slower) |
| `advanced` | `mix-rev` | `mm-var-lazy-3` | 80000 | 166.4 (158.8-185.2) | 183.5 (180.0-212.8) | 1.103x | overlap | iso=1.100x (slower), mix-fwd=1.208x (slower), mix-rev=1.103x (slower) |

## Pass `IFn` receiver as `self` in `ifnApply` and `Var`/`MetaFn` arity dispatchers (`light-cljs-1240`)

Measured on fresh release `light-cljs` V8 binaries built after `touch src/js_runtime.js build.rs`: baseline `master` `551178d80` (`target/bench/light-cljs-master-551178d8`, SHA-256 `579101e06c8d526fae9fc29256b669619a81c38ed56cf40666d11a93e9bc05ba`) and branch code commit `64809f457` (`target/bench/light-cljs-branch-64809f45`, SHA-256 `9a3083748be15e240fbb2159ef836039e9be5b2eae584d3a70dee373ef07345c`; subsequent commits edit only tests and `benchmarks/standard-namespaces.md`, so `src/` at `HEAD` is byte-identical to `64809f457`). Embedded-runtime probe (`(apply r 0 1 2 (vec (range 30)))` with a JS spy wrapping `r.call` on a variadic-only `reify IFn` to observe `(identical? self r)` and `(nil? self)` at `none`, `prepare`, and `advanced`): `target/bench/light-cljs-master-551178d8` prints `[false true]` at all three levels, while `target/bench/light-cljs-branch-64809f45` prints `[true false]` at all three levels. Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded before and after every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Changes, zero-deopt check, own keys, and output sizes

- **Changes (`src/js_runtime.js` only; no hot `apply` or multimethod path edited, no runtime latch/flag, no per-value closure, no per-instance registry, no new own property on any object, no field written on a cell after construction):**
  - `ifnApply(t, args)` (cold over-20-argument `IFn`/`Var`/`MetaFn` apply path): changed the fallthrough call from `value.call(null, ...v)` to `t.call(t, ...v)` (and shortened the local parameter name `value` -> `t` inside `ifnApply` alone so `none`/`prepare` shrink instead of growing by 1 byte). On variadic-only `IFn` values (`reify`, `deftype`, `defrecord`, host classes with `extend-type`, `specify!` targets), `t.call` is the variadic method itself, so passing `t` as the first argument delivers `t` as both JS `this` and `self`. On fixed-only and overloaded `IFn` values (`ifnPrototype.call`, its overloaded wrapper, single-fixed host wrapper), `Var` (`varPrototype.call`), and `MetaFnCell` (`MetaFnCell.prototype.call`), the first parameter `_self`/`_s` is ignored and behavior is unchanged (including strict `this === null` for plain functions and `Var`/`MetaFn` roots, `Invalid arity: N` throws, `.bind`-ed functions, `Math.max`, and detached object methods).
  - `varPrototype` and `MetaFnCell.prototype` shared `cljs$core$IFn$_invoke$arity$0..21` dispatchers: changed `this.call(null, ...a)` to `this.call(this, ...a)` (0 bytes raw at every level, zero extra branches or instructions). Normal `Var` and `MetaFnCell` instances ignore `_s` in `.call` and still forward `null` to their root; `specify!` on a `Var` or `MetaFnCell` and `extend-type Var IFn` with a variadic-only `-invoke` now also receive `self === this` for `<= 20` arguments when dispatched through inherited arity slots.
  - `apply`, `applyFixed`, `applyFixedLiveArray`, `applyDirect`, `unwrapFn`, `applySlow`, `fnApplyTo`, `installMethods`, and `MultiFn` are verbatim from `master` `551178d80`.
- **Zero-deopt check (`bb benchmarks/post-construction-writes.bb --check-deopts --light target/bench/light-cljs-branch-64809f45`):** `PASS: 0 field-constness deoptimizations across 9 fixed-site probes.`
- **Own keys:** `Object.keys` and `Object.getOwnPropertyNames` on variadic `reify`, `defrecord`, and `specify!` targets are unchanged from `master` `551178d80`.
- **Output sizes:**
  - Full runtime `OUT_DIR/js_runtime.js`: `895,957 -> 895,930` raw (**`-27 B`**), `216,071 -> 216,070` `gzip -9 -n` (**`-1 B`**).
  - Size ratchet (`size_ratchet::emitted_sizes_stay_under_their_ceilings`, all 63 fixtures compared directly against `master` `551178d80`, zero ceilings raised):
    - `none`: **0 of 63 grow raw**, `0/63` unchanged, `63/63` shrink **`-27 B`** raw.
    - `prepare`: **0 of 63 grow raw**, `0/63` unchanged, `63/63` shrink **`-27 B`** raw.
    - `advanced`: **0 of 63 grow raw**, `45/63` unchanged (`0 B`), `18/63` shrink **`-3 B`** raw.

### `apply-bench.bb` timings — all 81 cases including 21/25-arg plain and variadic `reify`/`deftype` vector and list tails (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/apply-bench.bb --base target/bench/light-cljs-master-551178d8 --branch target/bench/light-cljs-branch-64809f45 --rounds 11` (1-minute load average, unreserved: compile `2.94`, run `2.79 -> 3.33`; `81/81` identical checksums across base, branch, levels, modes, and rounds). Summary: **`0/486` rows non-overlapping slower**, **`0/486` rows non-overlapping faster**. Follow-up 11-round re-run on all 10 cases that were `>= 1.02x` with all-3-orders `> 1.0x` (`--only plain-list-2,reify-var-list-21,deftype-var-vec-2,deftype-var-list-21,record-var-vec-3,mm-var-list-2,plain-var-lazy-3,host-var-vec-2,plain-fix-lazy-3,var-fix-lazy-3`; 1-min load: compile `2.30`, run `2.27 -> 2.54`; `10/10` identical checksums): **`0/60` rows non-overlapping slower**, **`0` cases consistent all-3-slower >= 1.02x** (`advanced` `deftype-var-list-21` `0.995x/0.997x/0.995x`, `plain-fix-lazy-3` `1.005x/0.973x/0.991x`, `var-fix-lazy-3` `0.990x/1.011x/1.012x`, `host-var-vec-2` `1.028x/0.997x/1.000x`; `none` `reify-var-list-21` `1.015x/1.012x/1.004x`, `deftype-var-list-21` `1.004x/0.998x/1.013x`, `record-var-vec-3` `1.017x/0.994x/1.010x`, `plain-list-2` `1.006x/0.988x/0.979x`, `deftype-var-vec-2` `1.001x/0.983x/0.992x`, `mm-var-list-2` `0.992x/1.004x/1.008x`, `plain-var-lazy-3` `0.984x/1.001x/1.019x`), confirming the initial shifts were unreserved load noise.

#### Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `113.2 (108.4-122.8) -> 113.5 (110.9-127.6)` (1.003x) | `113.9 (109.5-119.2) -> 113.5 (110.3-127.1)` (0.997x) | `161.5 (155.5-175.2) -> 163.6 (156.2-173.0)` (1.013x) |
| `plain-vec-21` | 100000 | `255.9 (251.3-288.5) -> 253.0 (244.4-272.1)` (0.989x) | `251.2 (240.4-264.2) -> 250.6 (244.7-260.8)` (0.998x) | `343.6 (325.5-367.9) -> 337.6 (333.1-371.7)` (0.982x) |
| `plain-vec-25` | 100000 | `254.3 (249.4-306.7) -> 253.5 (247.5-288.9)` (0.997x) | `225.0 (218.7-242.0) -> 228.3 (216.3-238.3)` (1.015x) | `336.0 (322.7-373.8) -> 338.6 (327.6-375.7)` (1.008x) |
| `plain-list-2` | 500000 | `106.4 (103.0-109.6) -> 112.4 (105.2-121.7)` (1.056x) | `130.6 (127.9-141.3) -> 131.3 (126.4-159.9)` (1.005x) | `148.7 (142.8-154.8) -> 149.8 (145.4-163.2)` (1.007x) |
| `plain-list-21` | 100000 | `142.1 (136.8-165.1) -> 140.7 (135.9-155.9)` (0.991x) | `153.6 (148.9-184.6) -> 152.0 (148.6-179.3)` (0.990x) | `155.7 (147.9-162.0) -> 152.4 (149.6-160.4)` (0.979x) |
| `plain-list-25` | 100000 | `139.8 (133.0-163.6) -> 138.8 (137.8-167.5)` (0.992x) | `140.3 (129.9-157.5) -> 134.8 (126.1-166.1)` (0.961x) | `156.5 (149.5-159.6) -> 154.6 (151.2-160.3)` (0.988x) |
| `plain-lazy-2` | 100000 | `131.8 (127.3-150.6) -> 130.1 (127.5-138.7)` (0.987x) | `159.0 (153.8-176.4) -> 152.5 (147.7-176.3)` (0.959x) | `172.8 (165.3-179.9) -> 172.2 (169.9-190.3)` (0.996x) |
| `plain-lazy-25` | 100000 | `213.0 (210.3-244.0) -> 219.7 (209.1-249.7)` (1.032x) | `286.2 (272.0-327.4) -> 280.7 (277.1-486.7)` (0.981x) | `257.3 (249.0-269.8) -> 255.7 (249.3-298.6)` (0.994x) |
| `plain-var-lazy` | 100000 | `176.3 (170.7-210.4) -> 176.0 (169.5-205.2)` (0.998x) | `234.8 (211.9-256.0) -> 220.2 (212.4-249.0)` (0.938x) | `213.5 (206.0-240.6) -> 215.4 (209.2-245.8)` (1.009x) |
| `var-vec-2` | 300000 | `124.8 (118.7-129.4) -> 120.2 (115.7-137.7)` (0.963x) | `147.5 (144.0-169.0) -> 148.4 (139.8-175.5)` (1.006x) | `178.2 (169.1-193.9) -> 180.5 (173.0-208.5)` (1.013x) |
| `var-vec-25` | 80000 | `270.2 (266.2-304.3) -> 270.5 (267.3-289.3)` (1.001x) | `279.6 (267.0-323.2) -> 276.3 (265.7-305.5)` (0.988x) | `368.9 (351.0-416.0) -> 389.8 (350.9-416.9)` (1.057x) |
| `var-list-2` | 200000 | `114.9 (111.1-137.2) -> 114.8 (110.9-121.2)` (0.999x) | `137.6 (130.4-157.0) -> 137.6 (132.2-155.5)` (1.000x) | `166.9 (159.6-188.1) -> 167.6 (157.5-189.8)` (1.004x) |
| `var-list-25` | 80000 | `153.5 (150.6-182.8) -> 154.5 (150.1-179.1)` (1.007x) | `167.8 (158.5-190.5) -> 166.5 (160.4-178.3)` (0.993x) | `186.5 (177.8-208.0) -> 186.5 (175.1-200.9)` (1.000x) |
| `var-lazy-2` | 100000 | `138.2 (135.4-168.3) -> 139.3 (134.1-168.2)` (1.008x) | `158.0 (153.7-171.3) -> 159.2 (153.5-187.1)` (1.008x) | `192.7 (184.0-209.1) -> 188.1 (179.4-207.1)` (0.976x) |
| `var-lazy-25` | 80000 | `227.0 (223.7-234.6) -> 229.1 (219.5-264.0)` (1.009x) | `260.6 (253.2-296.2) -> 261.1 (252.4-282.0)` (1.002x) | `269.6 (263.1-311.8) -> 270.9 (261.6-308.4)` (1.005x) |
| `var-variadic-lazy` | 80000 | `194.1 (190.8-231.9) -> 194.4 (185.9-226.5)` (1.002x) | `212.0 (205.2-222.7) -> 210.0 (198.9-223.1)` (0.991x) | `234.8 (227.8-246.3) -> 231.1 (222.4-253.7)` (0.984x) |
| `kw-vec-2` | 300000 | `108.7 (104.0-125.4) -> 109.2 (105.8-120.4)` (1.004x) | `160.5 (157.6-166.1) -> 162.3 (156.2-180.8)` (1.011x) | `170.1 (165.6-186.7) -> 168.5 (164.2-190.0)` (0.991x) |
| `kw-list-2` | 300000 | `99.95 (98.03-107.0) -> 100.1 (97.24-116.7)` (1.002x) | `146.0 (138.9-157.1) -> 145.8 (139.5-166.9)` (0.999x) | `156.1 (153.3-171.4) -> 161.6 (154.4-170.4)` (1.035x) |
| `map-vec-2` | 300000 | `109.3 (104.4-125.3) -> 109.5 (106.6-120.0)` (1.002x) | `156.8 (151.4-168.6) -> 161.1 (152.4-169.2)` (1.028x) | `166.5 (163.1-184.4) -> 165.9 (162.7-191.0)` (0.996x) |
| `map-list-2` | 300000 | `102.1 (95.47-113.0) -> 100.7 (100.1-105.2)` (0.986x) | `143.2 (134.6-150.1) -> 146.2 (137.3-156.6)` (1.021x) | `153.4 (148.8-166.6) -> 153.8 (149.9-159.0)` (1.002x) |
| `rec-vec-2` | 300000 | `124.0 (117.4-137.8) -> 123.6 (117.5-138.3)` (0.997x) | `179.8 (172.3-192.7) -> 179.2 (172.1-195.7)` (0.997x) | `180.9 (175.6-194.9) -> 180.7 (175.0-185.5)` (0.999x) |
| `rec-list-2` | 300000 | `113.6 (110.4-128.6) -> 112.1 (110.5-121.7)` (0.987x) | `173.4 (159.4-189.5) -> 164.9 (159.1-171.1)` (0.951x) | `167.9 (164.3-182.2) -> 168.1 (163.2-185.7)` (1.002x) |
| `dt-fix-vec-2` | 300000 | `121.5 (117.5-142.7) -> 123.4 (119.4-141.5)` (1.016x) | `198.1 (179.3-231.4) -> 183.7 (178.0-195.0)` (0.927x) | `180.4 (173.9-202.0) -> 192.4 (171.9-204.6)` (1.066x) |
| `dt-fix-list-2` | 300000 | `115.1 (109.5-129.8) -> 114.5 (110.0-130.4)` (0.995x) | `171.5 (167.9-231.6) -> 169.3 (167.8-188.5)` (0.987x) | `177.4 (162.0-199.4) -> 169.5 (163.8-180.1)` (0.956x) |
| `mm-vec-2` | 200000 | `192.8 (184.2-210.8) -> 190.3 (186.6-194.3)` (0.987x) | `274.1 (269.3-299.1) -> 276.7 (269.2-302.8)` (1.010x) | `249.6 (242.9-263.7) -> 251.0 (244.4-272.5)` (1.005x) |
| `mm-list-2` | 200000 | `182.0 (177.9-222.4) -> 180.9 (178.0-204.4)` (0.993x) | `257.3 (244.8-268.6) -> 257.0 (249.7-288.5)` (0.999x) | `241.6 (233.2-260.7) -> 239.1 (231.7-258.2)` (0.989x) |
| `reify-var-vec-2` | 200000 | `159.1 (153.8-172.8) -> 161.4 (150.2-182.5)` (1.015x) | `216.6 (209.5-227.2) -> 218.4 (212.8-244.6)` (1.008x) | `209.1 (204.1-236.4) -> 212.1 (205.2-231.4)` (1.014x) |
| `reify-var-list-2` | 200000 | `153.2 (150.6-162.4) -> 154.1 (145.4-173.3)` (1.006x) | `208.3 (200.2-225.0) -> 207.9 (203.6-239.6)` (0.998x) | `195.6 (191.8-212.3) -> 198.1 (192.0-226.6)` (1.013x) |
| `reify-var-vec-3` | 200000 | `185.3 (179.7-225.5) -> 187.4 (181.5-207.4)` (1.011x) | `261.3 (253.8-302.0) -> 264.9 (257.6-299.6)` (1.014x) | `246.8 (242.9-262.2) -> 249.5 (244.9-257.4)` (1.011x) |
| `reify-var-list-3` | 200000 | `173.9 (170.8-200.4) -> 174.3 (169.2-193.0)` (1.002x) | `245.7 (237.5-274.0) -> 247.4 (236.4-275.0)` (1.007x) | `231.7 (223.8-244.5) -> 231.8 (225.9-237.9)` (1.000x) |
| `reify-var-vec-6` | 200000 | `193.6 (185.6-219.0) -> 197.3 (186.5-210.0)` (1.019x) | `338.9 (317.5-367.9) -> 318.3 (312.2-333.8)` (0.939x) | `308.7 (302.7-328.7) -> 308.5 (301.6-348.2)` (0.999x) |
| `reify-var-list-6` | 200000 | `180.1 (171.4-206.7) -> 174.8 (169.9-199.1)` (0.971x) | `292.2 (275.9-332.9) -> 287.9 (275.3-303.3)` (0.985x) | `276.9 (268.7-316.3) -> 282.9 (270.0-297.8)` (1.022x) |
| `reify-var-vec-21` | 100000 | `349.9 (339.4-375.7) -> 349.7 (335.9-411.0)` (0.999x) | `715.1 (688.1-769.5) -> 713.5 (690.3-780.2)` (0.998x) | `680.7 (663.7-767.5) -> 700.1 (656.4-756.9)` (1.029x) |
| `reify-var-list-21` | 100000 | `304.7 (296.0-341.7) -> 309.9 (290.4-373.0)` (1.017x) | `595.3 (563.8-608.7) -> 604.9 (568.6-682.7)` (1.016x) | `571.4 (559.5-606.3) -> 584.0 (548.3-622.5)` (1.022x) |
| `reify-var-vec-25` | 100000 | `383.5 (369.8-475.1) -> 377.0 (368.8-436.2)` (0.983x) | `789.4 (770.1-816.8) -> 803.9 (763.6-938.3)` (1.018x) | `771.2 (745.0-821.1) -> 760.1 (740.7-832.9)` (0.986x) |
| `reify-var-list-25` | 100000 | `325.5 (311.4-354.8) -> 321.4 (311.7-355.0)` (0.988x) | `649.9 (618.1-676.2) -> 654.4 (628.9-824.3)` (1.007x) | `634.5 (624.0-662.8) -> 628.9 (606.8-673.9)` (0.991x) |
| `deftype-var-vec-2` | 200000 | `157.3 (153.4-184.0) -> 158.0 (154.5-178.8)` (1.004x) | `219.2 (213.8-242.6) -> 219.8 (213.8-247.7)` (1.003x) | `208.6 (204.5-213.4) -> 212.9 (203.4-230.7)` (1.020x) |
| `deftype-var-list-2` | 200000 | `151.3 (148.8-168.1) -> 154.3 (144.5-173.3)` (1.020x) | `210.1 (206.0-241.3) -> 210.2 (202.1-235.2)` (1.000x) | `194.3 (189.0-217.2) -> 198.0 (191.5-217.8)` (1.019x) |
| `deftype-var-vec-3` | 200000 | `185.5 (177.8-208.2) -> 190.8 (177.6-216.1)` (1.029x) | `278.7 (256.0-290.8) -> 261.1 (255.8-276.6)` (0.937x) | `250.8 (242.7-313.1) -> 253.3 (245.0-266.3)` (1.010x) |
| `deftype-var-list-3` | 200000 | `177.2 (168.5-198.8) -> 180.0 (167.8-192.8)` (1.015x) | `245.4 (239.4-269.3) -> 245.0 (231.8-262.9)` (0.999x) | `233.2 (227.5-291.2) -> 237.4 (226.5-259.2)` (1.018x) |
| `deftype-var-vec-6` | 200000 | `194.6 (186.6-206.4) -> 195.4 (185.3-223.2)` (1.004x) | `320.9 (311.8-379.2) -> 319.9 (310.3-343.2)` (0.997x) | `310.5 (302.2-354.7) -> 326.5 (301.5-346.0)` (1.051x) |
| `deftype-var-list-6` | 200000 | `176.5 (170.9-193.9) -> 174.4 (169.9-196.9)` (0.988x) | `296.3 (278.8-316.0) -> 289.1 (276.4-319.8)` (0.976x) | `283.4 (266.9-303.3) -> 279.4 (269.1-312.8)` (0.986x) |
| `deftype-var-vec-21` | 100000 | `352.4 (338.2-409.5) -> 349.1 (335.7-399.6)` (0.991x) | `709.2 (692.2-755.1) -> 716.8 (700.6-785.2)` (1.011x) | `674.3 (657.7-728.7) -> 673.6 (655.1-707.4)` (0.999x) |
| `deftype-var-list-21` | 100000 | `298.7 (290.8-354.1) -> 305.7 (293.2-339.4)` (1.024x) | `581.4 (566.8-610.6) -> 596.0 (572.2-654.9)` (1.025x) | `564.8 (541.2-633.7) -> 568.1 (549.6-588.0)` (1.006x) |
| `deftype-var-vec-25` | 100000 | `383.1 (375.2-445.9) -> 378.0 (364.0-425.1)` (0.987x) | `790.7 (769.0-858.2) -> 801.7 (774.3-870.4)` (1.014x) | `754.3 (729.9-775.8) -> 758.6 (732.1-832.4)` (1.006x) |
| `deftype-var-list-25` | 100000 | `318.2 (311.5-368.5) -> 324.8 (311.4-381.9)` (1.021x) | `673.4 (644.1-765.7) -> 667.2 (644.8-705.9)` (0.991x) | `624.9 (603.2-660.9) -> 635.1 (624.0-644.7)` (1.016x) |
| `record-var-vec-2` | 200000 | `151.7 (146.0-165.2) -> 152.4 (143.3-167.9)` (1.005x) | `222.9 (217.7-262.8) -> 221.0 (214.6-258.2)` (0.991x) | `210.9 (205.4-233.9) -> 212.1 (205.6-234.2)` (1.006x) |
| `record-var-list-2` | 200000 | `144.4 (137.1-155.7) -> 147.8 (140.3-167.8)` (1.024x) | `210.4 (206.8-241.0) -> 209.5 (204.4-250.5)` (0.996x) | `197.9 (194.3-219.9) -> 198.3 (187.4-208.4)` (1.002x) |
| `record-var-vec-3` | 200000 | `177.1 (171.6-215.6) -> 184.2 (169.6-205.0)` (1.040x) | `266.0 (262.6-288.8) -> 269.9 (257.2-329.6)` (1.014x) | `252.2 (245.8-321.9) -> 260.5 (247.5-286.6)` (1.033x) |
| `record-var-list-3` | 200000 | `172.0 (162.3-177.1) -> 168.9 (160.6-185.1)` (0.982x) | `243.8 (240.6-262.7) -> 248.4 (236.6-279.5)` (1.019x) | `237.6 (229.6-264.9) -> 236.8 (231.9-255.5)` (0.996x) |
| `record-var-vec-6` | 200000 | `180.7 (175.0-190.4) -> 182.0 (175.0-207.5)` (1.007x) | `321.2 (314.3-344.5) -> 324.7 (312.9-365.4)` (1.011x) | `312.3 (305.0-341.7) -> 310.6 (303.6-337.0)` (0.995x) |
| `record-var-list-6` | 200000 | `164.5 (155.8-205.4) -> 162.8 (158.3-185.5)` (0.990x) | `286.2 (276.8-293.8) -> 288.9 (271.1-305.2)` (1.010x) | `280.4 (263.6-309.2) -> 277.1 (267.4-316.7)` (0.988x) |
| `host-var-vec-2` | 200000 | `151.1 (145.5-168.3) -> 148.7 (143.5-159.8)` (0.984x) | `218.5 (213.5-236.3) -> 219.3 (211.0-248.2)` (1.004x) | `209.7 (205.3-235.6) -> 211.6 (202.1-232.1)` (1.009x) |
| `host-var-list-2` | 200000 | `149.5 (140.0-167.1) -> 150.0 (139.8-167.2)` (1.003x) | `208.4 (203.8-230.5) -> 209.5 (203.4-229.2)` (1.005x) | `198.4 (192.6-241.8) -> 199.4 (191.6-216.4)` (1.005x) |
| `specify-var-vec-2` | 200000 | `154.2 (146.8-165.7) -> 150.0 (144.7-167.6)` (0.972x) | `223.1 (210.0-248.3) -> 222.7 (210.0-240.0)` (0.998x) | `212.1 (204.9-217.1) -> 212.8 (202.3-234.8)` (1.004x) |
| `specify-var-list-2` | 200000 | `144.9 (139.5-153.4) -> 147.9 (140.4-172.7)` (1.020x) | `221.3 (202.2-242.4) -> 210.7 (199.9-235.3)` (0.952x) | `199.1 (191.6-205.1) -> 200.3 (195.8-230.1)` (1.006x) |
| `mm-var-vec-2` | 150000 | `261.3 (250.3-317.4) -> 264.1 (254.1-331.1)` (1.011x) | `344.8 (320.4-381.2) -> 338.1 (328.9-368.2)` (0.980x) | `313.8 (300.8-340.8) -> 316.9 (305.7-346.6)` (1.010x) |
| `mm-var-list-2` | 150000 | `252.8 (243.2-289.2) -> 255.1 (242.9-267.5)` (1.009x) | `322.2 (304.3-370.4) -> 326.1 (315.1-364.8)` (1.012x) | `305.1 (293.3-343.8) -> 315.8 (301.4-348.3)` (1.035x) |
| `reify-create` | 100000 | `432.9 (419.3-492.3) -> 439.5 (418.4-496.1)` (1.015x) | `429.4 (411.8-478.2) -> 425.0 (408.7-474.8)` (0.990x) | `456.3 (424.2-489.2) -> 458.9 (429.0-485.9)` (1.006x) |
| `specify-create` | 50000 | `1687 (1599-1881) -> 1625 (1571-1846)` (0.963x) | `1680 (1641-1848) -> 1736 (1639-1910)` (1.033x) | `1773 (1629-1985) -> 1727 (1633-1814)` (0.974x) |
| `plain-fix-lazy-3` | 100000 | `124.7 (118.0-138.7) -> 119.2 (117.6-143.1)` (0.956x) | `202.3 (198.7-208.2) -> 200.6 (194.0-236.9)` (0.992x) | `156.3 (149.5-413.1) -> 156.6 (147.0-170.7)` (1.002x) |
| `plain-var-lazy-3` | 100000 | `170.5 (163.4-192.4) -> 171.6 (165.0-205.3)` (1.006x) | `240.4 (229.5-246.9) -> 243.4 (232.7-257.0)` (1.012x) | `166.4 (162.9-213.0) -> 169.9 (160.8-183.0)` (1.021x) |
| `plain-var-lazy-25` | 100000 | `169.6 (165.5-188.7) -> 167.8 (165.2-184.4)` (0.989x) | `236.0 (223.2-244.5) -> 237.7 (229.6-263.6)` (1.007x) | `171.0 (163.0-194.4) -> 169.9 (163.0-181.1)` (0.994x) |
| `kw-lazy-2` | 100000 | `119.1 (113.2-187.6) -> 118.2 (116.7-139.8)` (0.993x) | `177.1 (169.6-196.9) -> 178.0 (169.7-198.3)` (1.005x) | `159.3 (151.1-192.3) -> 156.4 (151.1-177.7)` (0.982x) |
| `map-lazy-2` | 100000 | `120.5 (118.2-146.2) -> 121.4 (119.2-137.7)` (1.008x) | `170.4 (159.9-212.6) -> 170.5 (165.1-176.5)` (1.001x) | `158.2 (150.4-198.0) -> 157.3 (150.2-177.2)` (0.994x) |
| `vec-lazy-1` | 100000 | `104.9 (103.2-115.2) -> 106.1 (103.7-120.4)` (1.012x) | `145.2 (136.5-158.8) -> 144.0 (138.9-146.8)` (0.991x) | `135.6 (129.6-177.0) -> 136.5 (132.7-159.1)` (1.006x) |
| `set-lazy-2` | 100000 | `121.4 (118.6-125.8) -> 123.9 (120.0-142.8)` (1.020x) | `179.9 (172.6-201.2) -> 178.8 (175.7-202.4)` (0.994x) | `155.0 (147.3-189.5) -> 154.6 (149.6-173.4)` (0.997x) |
| `var-fix-lazy-3` | 100000 | `130.4 (127.2-149.9) -> 130.3 (127.8-158.4)` (0.999x) | `204.1 (195.9-226.5) -> 203.5 (194.8-214.6)` (0.997x) | `157.7 (153.3-198.8) -> 156.3 (149.9-171.8)` (0.991x) |
| `var-var-lazy-3` | 100000 | `178.2 (170.3-204.1) -> 177.3 (171.4-201.0)` (0.995x) | `255.2 (242.6-283.1) -> 254.2 (246.7-284.6)` (0.996x) | `179.5 (172.5-189.8) -> 179.4 (173.7-194.9)` (0.999x) |
| `var-var-lazy-25` | 80000 | `184.3 (176.1-217.6) -> 182.7 (178.0-220.2)` (0.991x) | `246.5 (231.0-275.6) -> 250.1 (241.0-290.5)` (1.015x) | `179.9 (176.6-189.3) -> 183.3 (174.4-188.1)` (1.019x) |
| `meta-fix-lazy-3` | 100000 | `131.8 (127.6-153.3) -> 129.0 (126.9-143.0)` (0.979x) | `214.3 (199.1-248.6) -> 208.3 (203.0-238.6)` (0.972x) | `157.4 (151.9-166.8) -> 158.4 (149.7-173.0)` (1.007x) |
| `meta-var-lazy-3` | 100000 | `180.6 (172.5-189.5) -> 179.6 (174.1-212.0)` (0.994x) | `256.6 (241.3-287.5) -> 248.8 (247.6-272.5)` (0.969x) | `175.5 (171.1-185.4) -> 179.9 (171.6-192.0)` (1.025x) |
| `meta-var-lazy-25` | 80000 | `186.2 (182.2-218.6) -> 186.8 (184.3-219.7)` (1.003x) | `257.4 (246.5-287.1) -> 252.3 (243.3-278.4)` (0.980x) | `192.6 (185.9-203.8) -> 196.8 (188.8-225.4)` (1.022x) |
| `dt-fix-lazy-3` | 100000 | `139.3 (132.0-160.0) -> 138.4 (132.8-157.4)` (0.994x) | `212.7 (204.7-242.0) -> 214.7 (208.6-247.9)` (1.010x) | `155.8 (149.8-167.3) -> 157.9 (153.0-167.1)` (1.014x) |
| `reify-var-lazy-3` | 100000 | `190.4 (185.3-224.9) -> 190.1 (183.8-222.1)` (0.998x) | `261.7 (250.8-283.9) -> 264.2 (259.2-294.7)` (1.009x) | `197.2 (190.8-232.5) -> 201.8 (193.9-210.6)` (1.024x) |
| `reify-var-lazy-25` | 80000 | `198.8 (193.7-226.5) -> 200.9 (191.9-228.0)` (1.010x) | `252.6 (238.5-259.0) -> 253.4 (247.9-273.6)` (1.003x) | `203.0 (193.9-259.1) -> 205.0 (198.0-226.9)` (1.010x) |
| `deftype-var-lazy-3` | 100000 | `190.9 (182.7-216.0) -> 189.9 (184.0-230.1)` (0.995x) | `252.1 (248.0-293.7) -> 253.7 (245.8-290.0)` (1.007x) | `199.9 (192.2-250.1) -> 201.5 (195.3-232.1)` (1.008x) |
| `deftype-var-lazy-25` | 80000 | `198.4 (192.5-236.1) -> 204.9 (196.2-232.3)` (1.033x) | `252.2 (247.9-284.9) -> 256.4 (250.1-287.4)` (1.016x) | `229.7 (216.8-239.8) -> 222.5 (215.7-259.9)` (0.969x) |
| `mm-fix-lazy-3` | 80000 | `216.2 (210.8-252.5) -> 214.9 (210.6-242.3)` (0.994x) | `304.8 (296.4-321.6) -> 308.1 (293.5-346.8)` (1.011x) | `229.2 (218.6-265.0) -> 225.2 (218.3-259.7)` (0.983x) |
| `mm-var-lazy-3` | 80000 | `305.4 (298.9-333.1) -> 304.6 (298.0-346.3)` (0.997x) | `453.7 (433.9-578.6) -> 466.8 (439.1-487.0)` (1.029x) | `319.4 (305.1-352.9) -> 323.0 (308.4-342.3)` (1.012x) |
| `mm-var-lazy-25` | 80000 | `302.0 (296.0-357.7) -> 306.6 (296.2-350.8)` (1.015x) | `446.2 (423.7-499.2) -> 450.0 (412.6-502.8)` (1.009x) | `368.6 (345.8-411.0) -> 363.8 (350.6-411.5)` (0.987x) |

#### Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `17.06 (16.68-19.27) -> 17.07 (16.59-19.49)` (1.001x) | `17.00 (16.79-20.72) -> 17.31 (16.72-18.36)` (1.019x) | `31.41 (30.21-32.82) -> 31.60 (30.36-33.45)` (1.006x) |
| `plain-vec-21` | 100000 | `35.90 (34.51-44.58) -> 36.17 (35.00-42.89)` (1.007x) | `37.66 (36.59-46.29) -> 37.91 (35.67-41.92)` (1.007x) | `39.52 (37.69-41.24) -> 39.44 (37.65-40.73)` (0.998x) |
| `plain-vec-25` | 100000 | `36.17 (34.39-48.41) -> 36.17 (34.67-44.26)` (1.000x) | `23.75 (22.44-28.15) -> 23.21 (22.19-24.81)` (0.977x) | `38.82 (37.87-41.82) -> 39.53 (38.51-40.96)` (1.018x) |
| `plain-list-2` | 500000 | `13.40 (12.92-16.38) -> 13.44 (12.82-16.27)` (1.003x) | `16.49 (15.88-18.13) -> 16.75 (16.03-18.03)` (1.016x) | `33.52 (30.66-36.12) -> 32.16 (31.15-36.15)` (0.959x) |
| `plain-list-21` | 100000 | `32.73 (31.56-37.86) -> 33.36 (32.32-38.81)` (1.019x) | `39.06 (38.87-44.48) -> 39.48 (38.09-41.69)` (1.011x) | `37.95 (36.14-44.38) -> 38.51 (36.05-42.78)` (1.015x) |
| `plain-list-25` | 100000 | `33.85 (31.65-42.00) -> 32.85 (31.82-38.50)` (0.970x) | `25.17 (23.96-26.30) -> 25.26 (24.10-27.07)` (1.004x) | `38.93 (36.58-44.31) -> 39.02 (36.40-46.66)` (1.002x) |
| `plain-lazy-2` | 100000 | `92.26 (89.63-105.5) -> 92.66 (89.98-112.8)` (1.004x) | `87.27 (85.80-101.6) -> 87.12 (84.34-99.29)` (0.998x) | `135.2 (129.0-153.2) -> 137.3 (130.3-147.2)` (1.016x) |
| `plain-lazy-25` | 100000 | `164.7 (162.3-195.7) -> 164.4 (158.1-173.0)` (0.998x) | `198.2 (192.3-225.6) -> 198.3 (194.5-219.7)` (1.000x) | `187.4 (180.7-208.8) -> 186.3 (181.8-206.7)` (0.994x) |
| `plain-var-lazy` | 100000 | `124.4 (123.2-137.0) -> 125.0 (123.7-139.5)` (1.005x) | `147.4 (142.3-163.6) -> 146.1 (141.9-161.3)` (0.991x) | `146.3 (137.6-159.6) -> 146.8 (139.7-169.8)` (1.004x) |
| `var-vec-2` | 300000 | `22.93 (21.55-25.75) -> 21.87 (21.09-22.49)` (0.954x) | `37.14 (34.56-39.13) -> 36.45 (35.09-41.98)` (0.981x) | `48.10 (46.42-53.25) -> 47.66 (46.05-52.14)` (0.991x) |
| `var-vec-25` | 80000 | `47.47 (45.08-52.72) -> 47.86 (44.67-56.07)` (1.008x) | `58.16 (55.38-71.83) -> 57.89 (56.22-66.57)` (0.995x) | `61.93 (60.84-70.24) -> 61.53 (57.71-70.43)` (0.994x) |
| `var-list-2` | 200000 | `21.88 (21.57-25.33) -> 21.73 (21.26-27.33)` (0.993x) | `35.39 (34.36-37.73) -> 35.19 (34.29-41.78)` (0.994x) | `45.50 (42.77-53.52) -> 46.58 (43.39-53.00)` (1.024x) |
| `var-list-25` | 80000 | `50.19 (48.16-58.05) -> 49.55 (48.69-59.67)` (0.987x) | `58.12 (56.64-68.85) -> 57.92 (56.68-67.21)` (0.996x) | `63.31 (60.92-67.54) -> 63.69 (59.62-74.81)` (1.006x) |
| `var-lazy-2` | 100000 | `99.07 (95.64-122.8) -> 96.79 (94.56-116.0)` (0.977x) | `84.86 (80.78-99.62) -> 84.97 (81.07-95.69)` (1.001x) | `153.2 (145.3-170.4) -> 152.7 (146.2-164.7)` (0.997x) |
| `var-lazy-25` | 80000 | `178.4 (175.0-185.7) -> 178.2 (176.8-210.7)` (0.999x) | `179.2 (169.0-209.6) -> 178.1 (171.0-197.4)` (0.993x) | `214.7 (206.1-244.0) -> 212.8 (205.2-248.3)` (0.992x) |
| `var-variadic-lazy` | 80000 | `140.4 (136.8-181.1) -> 139.3 (134.0-162.7)` (0.992x) | `133.2 (125.7-152.9) -> 130.3 (124.2-152.9)` (0.978x) | `177.1 (175.6-207.4) -> 180.1 (166.8-203.7)` (1.017x) |
| `kw-vec-2` | 300000 | `20.51 (20.01-24.51) -> 21.03 (19.72-23.95)` (1.025x) | `27.06 (25.65-32.65) -> 26.78 (25.96-31.81)` (0.990x) | `29.58 (29.13-30.76) -> 29.68 (29.16-33.28)` (1.003x) |
| `kw-list-2` | 300000 | `17.59 (16.53-20.58) -> 16.96 (16.49-20.25)` (0.965x) | `19.94 (18.52-23.34) -> 19.40 (18.83-22.72)` (0.973x) | `28.97 (27.32-30.24) -> 29.55 (28.13-31.31)` (1.020x) |
| `map-vec-2` | 300000 | `20.79 (20.26-23.86) -> 20.86 (20.05-21.88)` (1.003x) | `30.37 (29.80-36.56) -> 30.68 (30.10-35.80)` (1.010x) | `36.82 (35.96-41.38) -> 37.04 (36.32-39.42)` (1.006x) |
| `map-list-2` | 300000 | `18.39 (17.75-23.93) -> 18.16 (17.65-22.12)` (0.988x) | `25.35 (23.97-30.11) -> 25.67 (24.53-31.80)` (1.012x) | `36.92 (34.44-42.30) -> 37.41 (35.68-41.61)` (1.013x) |
| `rec-vec-2` | 300000 | `19.09 (18.46-21.73) -> 19.36 (18.76-22.70)` (1.014x) | `39.18 (36.82-44.65) -> 40.34 (36.76-47.61)` (1.029x) | `35.95 (34.08-40.38) -> 35.30 (34.20-41.21)` (0.982x) |
| `rec-list-2` | 300000 | `15.32 (14.87-16.18) -> 15.36 (14.81-18.74)` (1.003x) | `36.17 (34.28-44.88) -> 36.36 (34.74-41.37)` (1.005x) | `36.61 (34.20-41.48) -> 37.02 (34.80-39.06)` (1.011x) |
| `dt-fix-vec-2` | 300000 | `19.77 (18.59-22.69) -> 19.08 (18.66-20.67)` (0.965x) | `35.78 (34.28-40.89) -> 35.40 (34.78-41.19)` (0.989x) | `36.47 (34.79-39.41) -> 35.86 (34.79-41.94)` (0.983x) |
| `dt-fix-list-2` | 300000 | `15.13 (14.83-17.41) -> 15.32 (15.03-17.80)` (1.013x) | `36.99 (35.33-42.70) -> 36.39 (35.01-42.28)` (0.984x) | `35.86 (33.57-41.99) -> 36.33 (34.30-37.07)` (1.013x) |
| `mm-vec-2` | 200000 | `33.17 (31.70-37.75) -> 32.40 (31.58-39.04)` (0.977x) | `55.74 (54.17-61.23) -> 56.53 (53.53-62.55)` (1.014x) | `52.72 (50.66-55.28) -> 53.61 (51.37-60.24)` (1.017x) |
| `mm-list-2` | 200000 | `28.80 (27.88-34.50) -> 28.98 (27.85-34.53)` (1.006x) | `48.81 (47.89-50.27) -> 49.36 (48.52-54.07)` (1.011x) | `53.47 (51.63-58.45) -> 54.29 (52.73-59.49)` (1.015x) |
| `reify-var-vec-2` | 200000 | `52.42 (50.37-59.54) -> 50.27 (49.04-64.00)` (0.959x) | `63.00 (59.89-73.87) -> 64.27 (60.08-72.42)` (1.020x) | `63.13 (61.26-66.42) -> 62.95 (61.45-72.57)` (0.997x) |
| `reify-var-list-2` | 200000 | `47.98 (47.50-50.63) -> 48.19 (47.23-55.84)` (1.004x) | `63.14 (58.30-70.95) -> 63.22 (60.91-73.21)` (1.001x) | `64.83 (61.25-72.45) -> 64.04 (61.19-71.39)` (0.988x) |
| `reify-var-vec-3` | 200000 | `56.66 (55.89-65.75) -> 56.98 (55.49-66.77)` (1.006x) | `63.86 (61.67-72.86) -> 63.76 (59.94-72.89)` (0.998x) | `52.62 (49.49-56.10) -> 52.81 (50.84-59.77)` (1.004x) |
| `reify-var-list-3` | 200000 | `53.83 (51.50-62.25) -> 52.72 (51.38-61.70)` (0.979x) | `58.56 (57.05-70.91) -> 59.69 (58.16-65.42)` (1.019x) | `63.22 (60.98-69.55) -> 64.15 (60.72-75.73)` (1.015x) |
| `reify-var-vec-6` | 200000 | `97.73 (94.15-117.1) -> 96.30 (94.49-114.2)` (0.985x) | `104.1 (99.83-109.3) -> 104.8 (102.6-120.8)` (1.007x) | `90.93 (87.60-101.7) -> 90.45 (88.08-92.84)` (0.995x) |
| `reify-var-list-6` | 200000 | `136.0 (133.5-160.1) -> 137.3 (133.6-167.8)` (1.010x) | `248.2 (237.4-276.5) -> 244.2 (235.4-288.4)` (0.984x) | `241.1 (232.7-280.3) -> 243.4 (229.2-270.8)` (1.010x) |
| `reify-var-vec-21` | 100000 | `198.6 (194.3-238.9) -> 199.7 (195.4-232.8)` (1.005x) | `223.5 (214.7-260.3) -> 221.5 (214.5-257.9)` (0.991x) | `184.5 (176.4-196.4) -> 185.1 (180.4-207.3)` (1.004x) |
| `reify-var-list-21` | 100000 | `260.0 (254.9-313.7) -> 258.8 (254.4-300.0)` (0.995x) | `553.0 (528.2-639.2) -> 548.6 (523.4-604.5)` (0.992x) | `529.7 (509.1-580.7) -> 532.6 (517.1-594.4)` (1.005x) |
| `reify-var-vec-25` | 100000 | `215.3 (211.5-222.7) -> 218.9 (211.7-250.9)` (1.017x) | `218.1 (212.8-241.6) -> 216.7 (207.5-257.7)` (0.993x) | `196.6 (189.5-227.6) -> 198.8 (189.2-228.6)` (1.011x) |
| `reify-var-list-25` | 100000 | `276.9 (271.0-298.7) -> 276.0 (270.0-294.9)` (0.997x) | `614.3 (588.3-682.1) -> 616.4 (586.7-695.6)` (1.003x) | `605.6 (576.4-668.2) -> 608.7 (585.1-650.5)` (1.005x) |
| `deftype-var-vec-2` | 200000 | `51.30 (49.10-58.94) -> 54.22 (48.77-62.09)` (1.057x) | `68.60 (65.78-80.97) -> 70.13 (66.50-80.43)` (1.022x) | `62.67 (60.28-71.58) -> 62.08 (59.88-70.72)` (0.991x) |
| `deftype-var-list-2` | 200000 | `47.71 (47.04-56.60) -> 48.34 (46.84-52.40)` (1.013x) | `66.73 (64.50-81.43) -> 67.42 (64.24-78.24)` (1.010x) | `63.01 (60.40-72.59) -> 63.11 (60.43-71.60)` (1.001x) |
| `deftype-var-vec-3` | 200000 | `56.83 (56.14-67.35) -> 57.19 (55.89-67.57)` (1.006x) | `66.72 (64.00-85.43) -> 66.01 (63.40-78.74)` (0.989x) | `51.10 (48.67-59.05) -> 51.36 (48.41-55.73)` (1.005x) |
| `deftype-var-list-3` | 200000 | `52.48 (52.02-65.86) -> 54.45 (52.20-70.52)` (1.037x) | `60.22 (57.28-78.40) -> 59.88 (58.19-69.37)` (0.994x) | `62.39 (61.29-76.67) -> 61.55 (60.10-71.79)` (0.987x) |
| `deftype-var-vec-6` | 200000 | `96.90 (94.64-117.5) -> 105.8 (94.01-115.6)` (1.092x) | `104.7 (100.4-119.1) -> 105.1 (101.4-122.4)` (1.004x) | `89.35 (87.70-101.0) -> 89.25 (86.81-101.0)` (0.999x) |
| `deftype-var-list-6` | 200000 | `137.5 (132.0-159.1) -> 136.8 (133.4-151.7)` (0.995x) | `243.3 (237.3-281.3) -> 247.2 (233.6-265.7)` (1.016x) | `238.8 (227.8-261.0) -> 239.5 (231.5-256.1)` (1.003x) |
| `deftype-var-vec-21` | 100000 | `199.1 (193.9-233.2) -> 197.6 (195.0-214.5)` (0.993x) | `205.2 (198.6-222.6) -> 209.7 (198.4-236.8)` (1.022x) | `182.6 (173.5-208.1) -> 183.5 (179.7-209.5)` (1.005x) |
| `deftype-var-list-21` | 100000 | `262.2 (253.8-307.8) -> 283.9 (254.9-312.7)` (1.083x) | `543.7 (530.7-619.2) -> 549.8 (534.0-619.9)` (1.011x) | `528.8 (516.2-591.3) -> 530.2 (512.0-575.8)` (1.003x) |
| `deftype-var-vec-25` | 100000 | `217.9 (210.8-255.6) -> 217.1 (213.2-231.8)` (0.996x) | `210.4 (205.5-229.1) -> 213.2 (206.2-253.4)` (1.014x) | `222.5 (215.8-241.4) -> 219.5 (213.4-241.5)` (0.987x) |
| `deftype-var-list-25` | 100000 | `281.2 (275.3-320.3) -> 276.5 (272.5-315.8)` (0.983x) | `599.5 (579.9-668.2) -> 608.9 (594.4-690.1)` (1.016x) | `613.4 (600.2-631.4) -> 607.1 (582.1-660.2)` (0.990x) |
| `record-var-vec-2` | 200000 | `49.55 (48.94-57.65) -> 49.72 (48.77-58.84)` (1.004x) | `67.76 (64.78-72.41) -> 67.28 (62.93-79.56)` (0.993x) | `55.11 (52.55-62.95) -> 54.97 (53.13-64.74)` (0.997x) |
| `record-var-list-2` | 200000 | `48.34 (47.30-62.31) -> 48.72 (47.47-55.91)` (1.008x) | `68.94 (63.83-77.07) -> 67.70 (63.57-78.61)` (0.982x) | `57.54 (53.48-62.27) -> 56.30 (52.06-65.84)` (0.979x) |
| `record-var-vec-3` | 200000 | `56.34 (55.27-61.47) -> 57.00 (55.83-67.31)` (1.012x) | `66.67 (64.84-77.79) -> 67.02 (65.20-79.19)` (1.005x) | `59.62 (58.05-69.96) -> 59.09 (56.59-64.88)` (0.991x) |
| `record-var-list-3` | 200000 | `53.10 (51.70-63.23) -> 52.17 (51.19-67.18)` (0.983x) | `60.27 (57.17-70.43) -> 59.98 (58.65-70.39)` (0.995x) | `63.06 (59.25-71.39) -> 61.92 (58.64-73.72)` (0.982x) |
| `record-var-vec-6` | 200000 | `96.82 (94.30-113.3) -> 96.10 (93.76-120.9)` (0.993x) | `98.93 (97.81-112.3) -> 99.92 (94.89-115.2)` (1.010x) | `93.24 (91.64-108.0) -> 93.27 (89.95-107.1)` (1.000x) |
| `record-var-list-6` | 200000 | `123.8 (121.5-154.1) -> 122.2 (120.3-127.4)` (0.987x) | `251.1 (242.4-281.0) -> 244.5 (238.9-277.6)` (0.974x) | `245.8 (238.3-262.6) -> 245.6 (237.7-269.4)` (0.999x) |
| `host-var-vec-2` | 200000 | `49.71 (49.07-58.10) -> 52.34 (49.69-63.85)` (1.053x) | `66.93 (64.49-80.51) -> 68.04 (64.59-79.95)` (1.017x) | `47.21 (45.78-49.15) -> 47.76 (46.96-53.10)` (1.012x) |
| `host-var-list-2` | 200000 | `47.98 (47.08-57.98) -> 48.39 (47.44-55.89)` (1.008x) | `67.32 (64.79-73.69) -> 68.31 (66.21-83.51)` (1.015x) | `48.22 (46.88-55.53) -> 48.85 (47.13-53.51)` (1.013x) |
| `specify-var-vec-2` | 200000 | `51.75 (49.36-59.60) -> 51.14 (49.71-60.35)` (0.988x) | `66.05 (64.18-75.94) -> 67.15 (62.87-79.41)` (1.017x) | `51.97 (48.61-58.88) -> 51.03 (49.06-56.96)` (0.982x) |
| `specify-var-list-2` | 200000 | `48.59 (47.75-57.78) -> 48.18 (47.03-52.08)` (0.992x) | `65.28 (62.63-68.50) -> 67.09 (63.14-77.68)` (1.028x) | `48.91 (46.02-55.19) -> 48.17 (46.96-57.03)` (0.985x) |
| `mm-var-vec-2` | 150000 | `95.33 (93.50-98.83) -> 95.42 (94.45-113.7)` (1.001x) | `119.5 (116.2-139.7) -> 118.3 (114.0-127.8)` (0.990x) | `88.59 (84.78-92.14) -> 87.99 (84.06-91.99)` (0.993x) |
| `mm-var-list-2` | 150000 | `94.06 (89.75-109.4) -> 91.33 (89.54-95.17)` (0.971x) | `116.9 (110.3-131.6) -> 115.8 (112.6-133.8)` (0.991x) | `89.50 (85.48-98.15) -> 88.30 (85.55-96.86)` (0.987x) |
| `reify-create` | 100000 | `396.1 (387.0-412.9) -> 409.5 (379.3-445.7)` (1.034x) | `387.4 (376.1-434.1) -> 391.5 (379.0-437.9)` (1.011x) | `401.0 (381.2-449.1) -> 399.8 (381.7-455.8)` (0.997x) |
| `specify-create` | 50000 | `1798 (1757-1922) -> 1785 (1752-2021)` (0.993x) | `1621 (1580-1868) -> 1663 (1594-1922)` (1.025x) | `1671 (1613-1856) -> 1625 (1597-1880)` (0.972x) |
| `plain-fix-lazy-3` | 100000 | `82.17 (79.61-97.21) -> 83.29 (79.26-98.87)` (1.014x) | `160.1 (152.9-189.3) -> 173.0 (157.6-240.4)` (1.081x) | `111.5 (107.3-120.9) -> 114.3 (105.8-128.7)` (1.025x) |
| `plain-var-lazy-3` | 100000 | `122.4 (117.2-150.5) -> 119.1 (117.5-123.7)` (0.973x) | `163.6 (157.0-176.9) -> 174.4 (153.3-194.1)` (1.066x) | `106.2 (101.3-110.1) -> 105.5 (100.6-119.0)` (0.993x) |
| `plain-var-lazy-25` | 100000 | `119.6 (117.3-121.1) -> 119.8 (118.2-142.3)` (1.001x) | `158.7 (151.2-163.8) -> 161.0 (156.2-184.3)` (1.015x) | `109.7 (103.3-122.7) -> 106.8 (103.6-119.8)` (0.973x) |
| `kw-lazy-2` | 100000 | `83.82 (80.97-100.8) -> 83.33 (81.99-85.21)` (0.994x) | `135.5 (129.1-138.1) -> 136.8 (129.4-153.2)` (1.010x) | `116.8 (110.8-131.8) -> 116.0 (113.9-138.4)` (0.993x) |
| `map-lazy-2` | 100000 | `79.94 (77.70-95.11) -> 82.22 (79.36-101.8)` (1.029x) | `134.5 (128.9-139.0) -> 135.2 (133.1-150.7)` (1.005x) | `120.9 (117.4-143.2) -> 119.3 (114.8-126.2)` (0.987x) |
| `vec-lazy-1` | 100000 | `70.44 (68.43-80.80) -> 70.35 (68.07-73.46)` (0.999x) | `109.3 (104.9-131.9) -> 109.0 (105.7-137.6)` (0.997x) | `100.8 (99.10-118.1) -> 101.2 (98.90-119.2)` (1.004x) |
| `set-lazy-2` | 100000 | `86.19 (84.07-104.6) -> 84.91 (81.96-103.2)` (0.985x) | `140.4 (137.0-163.7) -> 142.0 (136.3-179.2)` (1.011x) | `117.4 (111.9-129.2) -> 116.2 (111.2-129.8)` (0.989x) |
| `var-fix-lazy-3` | 100000 | `85.52 (83.81-100.5) -> 87.79 (82.87-102.5)` (1.027x) | `159.2 (151.3-169.9) -> 159.5 (152.3-205.5)` (1.002x) | `112.5 (108.6-125.7) -> 114.0 (108.0-143.2)` (1.013x) |
| `var-var-lazy-3` | 100000 | `122.5 (119.7-136.8) -> 122.8 (120.0-145.7)` (1.002x) | `181.5 (172.9-204.2) -> 182.1 (175.2-207.4)` (1.004x) | `115.9 (112.9-137.9) -> 116.8 (111.9-136.9)` (1.007x) |
| `var-var-lazy-25` | 80000 | `135.7 (128.9-160.5) -> 131.2 (128.1-149.6)` (0.967x) | `174.0 (164.5-204.0) -> 174.7 (166.0-193.7)` (1.004x) | `122.6 (117.1-146.5) -> 119.4 (117.4-136.5)` (0.974x) |
| `meta-fix-lazy-3` | 100000 | `89.74 (87.68-95.05) -> 89.20 (85.05-107.0)` (0.994x) | `165.3 (155.5-189.6) -> 162.6 (158.2-172.3)` (0.984x) | `114.3 (110.8-125.6) -> 114.6 (109.5-131.5)` (1.002x) |
| `meta-var-lazy-3` | 100000 | `128.2 (124.6-156.1) -> 127.5 (123.2-155.0)` (0.995x) | `174.8 (168.3-194.3) -> 174.7 (170.2-201.7)` (0.999x) | `117.7 (114.2-136.1) -> 117.6 (109.6-136.5)` (0.999x) |
| `meta-var-lazy-25` | 80000 | `136.1 (135.1-157.3) -> 137.7 (135.1-270.7)` (1.012x) | `176.5 (170.9-192.7) -> 177.3 (169.4-199.9)` (1.004x) | `140.6 (138.5-160.6) -> 140.5 (137.1-162.3)` (0.999x) |
| `dt-fix-lazy-3` | 100000 | `95.08 (92.08-115.4) -> 95.76 (91.84-98.19)` (1.007x) | `166.7 (164.1-186.2) -> 169.3 (163.1-189.0)` (1.015x) | `111.7 (108.1-126.9) -> 112.6 (107.0-121.7)` (1.008x) |
| `reify-var-lazy-3` | 100000 | `143.3 (141.4-163.0) -> 146.3 (140.0-160.8)` (1.021x) | `198.9 (189.2-226.0) -> 194.4 (189.2-204.6)` (0.977x) | `139.0 (134.6-156.4) -> 138.4 (130.7-155.0)` (0.996x) |
| `reify-var-lazy-25` | 80000 | `155.2 (146.7-172.2) -> 154.5 (145.3-173.1)` (0.996x) | `189.9 (177.1-215.2) -> 187.2 (177.2-195.8)` (0.986x) | `142.8 (138.4-168.2) -> 144.8 (139.9-162.8)` (1.014x) |
| `deftype-var-lazy-3` | 100000 | `143.0 (140.2-170.6) -> 145.0 (140.2-169.6)` (1.014x) | `190.4 (181.1-218.5) -> 186.9 (180.3-208.7)` (0.981x) | `136.2 (128.6-159.0) -> 136.0 (131.9-158.3)` (0.999x) |
| `deftype-var-lazy-25` | 80000 | `152.5 (150.2-168.9) -> 153.2 (148.7-156.6)` (1.004x) | `188.6 (179.0-199.8) -> 184.5 (176.5-192.1)` (0.978x) | `158.2 (155.4-195.9) -> 159.8 (155.0-185.4)` (1.010x) |
| `mm-fix-lazy-3` | 80000 | `107.2 (101.3-125.3) -> 109.5 (103.4-127.0)` (1.021x) | `190.8 (178.1-203.4) -> 189.8 (180.7-216.5)` (0.995x) | `119.5 (116.3-132.0) -> 124.2 (118.2-149.0)` (1.039x) |
| `mm-var-lazy-3` | 80000 | `187.9 (185.5-229.6) -> 187.5 (184.1-196.7)` (0.998x) | `285.9 (271.4-309.0) -> 282.7 (270.4-324.9)` (0.989x) | `177.8 (170.7-191.7) -> 190.6 (174.8-219.0)` (1.072x) |
| `mm-var-lazy-25` | 80000 | `188.4 (183.9-225.3) -> 191.3 (187.3-230.4)` (1.015x) | `272.4 (257.9-315.7) -> 272.4 (261.0-305.2)` (1.000x) | `245.2 (236.9-288.9) -> 250.6 (237.5-305.5)` (1.022x) |

#### Every row at >= 1.02x slower (53/486 rows)
| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? | All 3 orders |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `iso` | `plain-list-2` | 500000 | 106.4 (103.0-109.6) | 112.4 (105.2-121.7) | 1.056x | overlap | iso=1.056x (slower), mix-fwd=1.005x (slower), mix-rev=1.007x (slower) |
| `none` | `iso` | `plain-lazy-25` | 100000 | 213.0 (210.3-244.0) | 219.7 (209.1-249.7) | 1.032x | overlap | iso=1.032x (slower), mix-fwd=0.981x (faster), mix-rev=0.994x (faster) |
| `none` | `mix-rev` | `var-vec-25` | 80000 | 368.9 (351.0-416.0) | 389.8 (350.9-416.9) | 1.057x | overlap | iso=1.001x (slower), mix-fwd=0.988x (faster), mix-rev=1.057x (slower) |
| `none` | `mix-rev` | `kw-list-2` | 300000 | 156.1 (153.3-171.4) | 161.6 (154.4-170.4) | 1.035x | overlap | iso=1.002x (slower), mix-fwd=0.999x (faster), mix-rev=1.035x (slower) |
| `none` | `mix-fwd` | `map-vec-2` | 300000 | 156.8 (151.4-168.6) | 161.1 (152.4-169.2) | 1.028x | overlap | iso=1.002x (slower), mix-fwd=1.028x (slower), mix-rev=0.996x (faster) |
| `none` | `mix-fwd` | `map-list-2` | 300000 | 143.2 (134.6-150.1) | 146.2 (137.3-156.6) | 1.021x | overlap | iso=0.986x (faster), mix-fwd=1.021x (slower), mix-rev=1.002x (slower) |
| `none` | `mix-rev` | `dt-fix-vec-2` | 300000 | 180.4 (173.9-202.0) | 192.4 (171.9-204.6) | 1.066x | overlap | iso=1.016x (slower), mix-fwd=0.927x (faster), mix-rev=1.066x (slower) |
| `none` | `mix-rev` | `reify-var-list-6` | 200000 | 276.9 (268.7-316.3) | 282.9 (270.0-297.8) | 1.022x | overlap | iso=0.971x (faster), mix-fwd=0.985x (faster), mix-rev=1.022x (slower) |
| `none` | `mix-rev` | `reify-var-vec-21` | 100000 | 680.7 (663.7-767.5) | 700.1 (656.4-756.9) | 1.029x | overlap | iso=0.999x (faster), mix-fwd=0.998x (faster), mix-rev=1.029x (slower) |
| `none` | `mix-rev` | `reify-var-list-21` | 100000 | 571.4 (559.5-606.3) | 584.0 (548.3-622.5) | 1.022x | overlap | iso=1.017x (slower), mix-fwd=1.016x (slower), mix-rev=1.022x (slower) |
| `none` | `mix-rev` | `deftype-var-vec-2` | 200000 | 208.6 (204.5-213.4) | 212.9 (203.4-230.7) | 1.020x | overlap | iso=1.004x (slower), mix-fwd=1.003x (slower), mix-rev=1.020x (slower) |
| `none` | `iso` | `deftype-var-vec-3` | 200000 | 185.5 (177.8-208.2) | 190.8 (177.6-216.1) | 1.029x | overlap | iso=1.029x (slower), mix-fwd=0.937x (faster), mix-rev=1.010x (slower) |
| `none` | `mix-rev` | `deftype-var-vec-6` | 200000 | 310.5 (302.2-354.7) | 326.5 (301.5-346.0) | 1.051x | overlap | iso=1.004x (slower), mix-fwd=0.997x (faster), mix-rev=1.051x (slower) |
| `none` | `iso` | `deftype-var-list-21` | 100000 | 298.7 (290.8-354.1) | 305.7 (293.2-339.4) | 1.024x | overlap | iso=1.024x (slower), mix-fwd=1.025x (slower), mix-rev=1.006x (slower) |
| `none` | `mix-fwd` | `deftype-var-list-21` | 100000 | 581.4 (566.8-610.6) | 596.0 (572.2-654.9) | 1.025x | overlap | iso=1.024x (slower), mix-fwd=1.025x (slower), mix-rev=1.006x (slower) |
| `none` | `iso` | `deftype-var-list-25` | 100000 | 318.2 (311.5-368.5) | 324.8 (311.4-381.9) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=0.991x (faster), mix-rev=1.016x (slower) |
| `none` | `iso` | `record-var-list-2` | 200000 | 144.4 (137.1-155.7) | 147.8 (140.3-167.8) | 1.024x | overlap | iso=1.024x (slower), mix-fwd=0.996x (faster), mix-rev=1.002x (slower) |
| `none` | `iso` | `record-var-vec-3` | 200000 | 177.1 (171.6-215.6) | 184.2 (169.6-205.0) | 1.040x | overlap | iso=1.040x (slower), mix-fwd=1.014x (slower), mix-rev=1.033x (slower) |
| `none` | `mix-rev` | `record-var-vec-3` | 200000 | 252.2 (245.8-321.9) | 260.5 (247.5-286.6) | 1.033x | overlap | iso=1.040x (slower), mix-fwd=1.014x (slower), mix-rev=1.033x (slower) |
| `none` | `iso` | `specify-var-list-2` | 200000 | 144.9 (139.5-153.4) | 147.9 (140.4-172.7) | 1.020x | overlap | iso=1.020x (slower), mix-fwd=0.952x (faster), mix-rev=1.006x (slower) |
| `none` | `mix-rev` | `mm-var-list-2` | 150000 | 305.1 (293.3-343.8) | 315.8 (301.4-348.3) | 1.035x | overlap | iso=1.009x (slower), mix-fwd=1.012x (slower), mix-rev=1.035x (slower) |
| `none` | `mix-fwd` | `specify-create` | 50000 | 1680 (1641-1848) | 1736 (1639-1910) | 1.033x | overlap | iso=0.963x (faster), mix-fwd=1.033x (slower), mix-rev=0.974x (faster) |
| `none` | `mix-rev` | `plain-var-lazy-3` | 100000 | 166.4 (162.9-213.0) | 169.9 (160.8-183.0) | 1.021x | overlap | iso=1.006x (slower), mix-fwd=1.012x (slower), mix-rev=1.021x (slower) |
| `none` | `iso` | `set-lazy-2` | 100000 | 121.4 (118.6-125.8) | 123.9 (120.0-142.8) | 1.020x | overlap | iso=1.020x (slower), mix-fwd=0.994x (faster), mix-rev=0.997x (faster) |
| `none` | `mix-rev` | `meta-var-lazy-3` | 100000 | 175.5 (171.1-185.4) | 179.9 (171.6-192.0) | 1.025x | overlap | iso=0.994x (faster), mix-fwd=0.969x (faster), mix-rev=1.025x (slower) |
| `none` | `mix-rev` | `meta-var-lazy-25` | 80000 | 192.6 (185.9-203.8) | 196.8 (188.8-225.4) | 1.022x | overlap | iso=1.003x (slower), mix-fwd=0.980x (faster), mix-rev=1.022x (slower) |
| `none` | `mix-rev` | `reify-var-lazy-3` | 100000 | 197.2 (190.8-232.5) | 201.8 (193.9-210.6) | 1.024x | overlap | iso=0.998x (faster), mix-fwd=1.009x (slower), mix-rev=1.024x (slower) |
| `none` | `iso` | `deftype-var-lazy-25` | 80000 | 198.4 (192.5-236.1) | 204.9 (196.2-232.3) | 1.033x | overlap | iso=1.033x (slower), mix-fwd=1.016x (slower), mix-rev=0.969x (faster) |
| `none` | `mix-fwd` | `mm-var-lazy-3` | 80000 | 453.7 (433.9-578.6) | 466.8 (439.1-487.0) | 1.029x | overlap | iso=0.997x (faster), mix-fwd=1.029x (slower), mix-rev=1.012x (slower) |
| `advanced` | `mix-rev` | `var-list-2` | 200000 | 45.50 (42.77-53.52) | 46.58 (43.39-53.00) | 1.024x | overlap | iso=0.993x (faster), mix-fwd=0.994x (faster), mix-rev=1.024x (slower) |
| `advanced` | `iso` | `kw-vec-2` | 300000 | 20.51 (20.01-24.51) | 21.03 (19.72-23.95) | 1.025x | overlap | iso=1.025x (slower), mix-fwd=0.990x (faster), mix-rev=1.003x (slower) |
| `advanced` | `mix-fwd` | `rec-vec-2` | 300000 | 39.18 (36.82-44.65) | 40.34 (36.76-47.61) | 1.029x | overlap | iso=1.014x (slower), mix-fwd=1.029x (slower), mix-rev=0.982x (faster) |
| `advanced` | `mix-fwd` | `reify-var-vec-2` | 200000 | 63.00 (59.89-73.87) | 64.27 (60.08-72.42) | 1.020x | overlap | iso=0.959x (faster), mix-fwd=1.020x (slower), mix-rev=0.997x (faster) |
| `advanced` | `iso` | `deftype-var-vec-2` | 200000 | 51.30 (49.10-58.94) | 54.22 (48.77-62.09) | 1.057x | overlap | iso=1.057x (slower), mix-fwd=1.022x (slower), mix-rev=0.991x (faster) |
| `advanced` | `mix-fwd` | `deftype-var-vec-2` | 200000 | 68.60 (65.78-80.97) | 70.13 (66.50-80.43) | 1.022x | overlap | iso=1.057x (slower), mix-fwd=1.022x (slower), mix-rev=0.991x (faster) |
| `advanced` | `iso` | `deftype-var-list-3` | 200000 | 52.48 (52.02-65.86) | 54.45 (52.20-70.52) | 1.037x | overlap | iso=1.037x (slower), mix-fwd=0.994x (faster), mix-rev=0.987x (faster) |
| `advanced` | `iso` | `deftype-var-vec-6` | 200000 | 96.90 (94.64-117.5) | 105.8 (94.01-115.6) | 1.092x | overlap | iso=1.092x (slower), mix-fwd=1.004x (slower), mix-rev=0.999x (faster) |
| `advanced` | `mix-fwd` | `deftype-var-vec-21` | 100000 | 205.2 (198.6-222.6) | 209.7 (198.4-236.8) | 1.022x | overlap | iso=0.993x (faster), mix-fwd=1.022x (slower), mix-rev=1.005x (slower) |
| `advanced` | `iso` | `deftype-var-list-21` | 100000 | 262.2 (253.8-307.8) | 283.9 (254.9-312.7) | 1.083x | overlap | iso=1.083x (slower), mix-fwd=1.011x (slower), mix-rev=1.003x (slower) |
| `advanced` | `iso` | `host-var-vec-2` | 200000 | 49.71 (49.07-58.10) | 52.34 (49.69-63.85) | 1.053x | overlap | iso=1.053x (slower), mix-fwd=1.017x (slower), mix-rev=1.012x (slower) |
| `advanced` | `mix-fwd` | `specify-var-list-2` | 200000 | 65.28 (62.63-68.50) | 67.09 (63.14-77.68) | 1.028x | overlap | iso=0.992x (faster), mix-fwd=1.028x (slower), mix-rev=0.985x (faster) |
| `advanced` | `iso` | `reify-create` | 100000 | 396.1 (387.0-412.9) | 409.5 (379.3-445.7) | 1.034x | overlap | iso=1.034x (slower), mix-fwd=1.011x (slower), mix-rev=0.997x (faster) |
| `advanced` | `mix-fwd` | `specify-create` | 50000 | 1621 (1580-1868) | 1663 (1594-1922) | 1.025x | overlap | iso=0.993x (faster), mix-fwd=1.025x (slower), mix-rev=0.972x (faster) |
| `advanced` | `mix-fwd` | `plain-fix-lazy-3` | 100000 | 160.1 (152.9-189.3) | 173.0 (157.6-240.4) | 1.081x | overlap | iso=1.014x (slower), mix-fwd=1.081x (slower), mix-rev=1.025x (slower) |
| `advanced` | `mix-rev` | `plain-fix-lazy-3` | 100000 | 111.5 (107.3-120.9) | 114.3 (105.8-128.7) | 1.025x | overlap | iso=1.014x (slower), mix-fwd=1.081x (slower), mix-rev=1.025x (slower) |
| `advanced` | `mix-fwd` | `plain-var-lazy-3` | 100000 | 163.6 (157.0-176.9) | 174.4 (153.3-194.1) | 1.066x | overlap | iso=0.973x (faster), mix-fwd=1.066x (slower), mix-rev=0.993x (faster) |
| `advanced` | `iso` | `map-lazy-2` | 100000 | 79.94 (77.70-95.11) | 82.22 (79.36-101.8) | 1.029x | overlap | iso=1.029x (slower), mix-fwd=1.005x (slower), mix-rev=0.987x (faster) |
| `advanced` | `iso` | `var-fix-lazy-3` | 100000 | 85.52 (83.81-100.5) | 87.79 (82.87-102.5) | 1.027x | overlap | iso=1.027x (slower), mix-fwd=1.002x (slower), mix-rev=1.013x (slower) |
| `advanced` | `iso` | `reify-var-lazy-3` | 100000 | 143.3 (141.4-163.0) | 146.3 (140.0-160.8) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=0.977x (faster), mix-rev=0.996x (faster) |
| `advanced` | `iso` | `mm-fix-lazy-3` | 80000 | 107.2 (101.3-125.3) | 109.5 (103.4-127.0) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=0.995x (faster), mix-rev=1.039x (slower) |
| `advanced` | `mix-rev` | `mm-fix-lazy-3` | 80000 | 119.5 (116.3-132.0) | 124.2 (118.2-149.0) | 1.039x | overlap | iso=1.021x (slower), mix-fwd=0.995x (faster), mix-rev=1.039x (slower) |
| `advanced` | `mix-rev` | `mm-var-lazy-3` | 80000 | 177.8 (170.7-191.7) | 190.6 (174.8-219.0) | 1.072x | overlap | iso=0.998x (faster), mix-fwd=0.989x (faster), mix-rev=1.072x (slower) |
| `advanced` | `mix-rev` | `mm-var-lazy-25` | 80000 | 245.2 (236.9-288.9) | 250.6 (237.5-305.5) | 1.022x | overlap | iso=1.015x (slower), mix-fwd=1.000x (faster), mix-rev=1.022x (slower) |

Summary: 0/486 rows non-overlapping slower, 0/486 rows non-overlapping faster.

### `host-ifn-arity-cost.bb` timings — all 11 cases (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/host-ifn-arity-cost.bb --base target/bench/light-cljs-master-551178d8 --branch target/bench/light-cljs-branch-64809f45 --allow-same-probe --rounds 11` (1-minute load average, unreserved: compile `3.33`, run `3.47 -> 2.77`; `11/11` identical checksums; embedded-runtime probe `["Invalid arity: 2" "Invalid arity: 2"]` on both). Summary: **`0/66` rows non-overlapping slower**. Follow-up 11-round re-run on the 3 cases that were `>= 1.02x` with all-3-orders `> 1.0x` (`--only host-ifn-single-array,host-ifn-single-jsclass-invoke,host-ifn-over-number-var`; 1-min load: compile `2.55`, run `2.55 -> 2.60`; `3/3` identical checksums): **`0/18` rows non-overlapping slower**, **`0` consistent all-3-slower** (`advanced` `host-ifn-single-array` `0.978x/1.005x/0.986x`, `none` `host-ifn-single-jsclass-invoke` `0.991x/0.982x/1.013x`, `none` `host-ifn-over-number-var` `1.010x/0.995x/1.011x`).

#### Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `host-ifn-single-array` | 300000 | `98.28 (95.00-112.8) -> 98.37 (93.72-106.5)` (1.001x) | `99.12 (94.28-110.1) -> 99.47 (95.05-115.3)` (1.004x) | `126.6 (122.0-145.1) -> 127.2 (121.1-140.3)` (1.004x) |
| `host-ifn-single-default` | 300000 | `101.3 (93.04-109.8) -> 98.68 (93.86-106.6)` (0.974x) | `106.1 (103.5-130.4) -> 104.6 (102.9-107.3)` (0.985x) | `108.5 (103.5-119.4) -> 105.6 (103.8-120.3)` (0.973x) |
| `host-ifn-single-jsclass-call` | 400000 | `38.11 (36.71-40.17) -> 40.07 (37.26-42.41)` (1.052x) | `38.95 (37.50-42.69) -> 37.80 (36.58-40.46)` (0.971x) | `38.99 (37.32-40.57) -> 38.65 (37.21-41.99)` (0.991x) |
| `host-ifn-single-jsclass-invoke` | 300000 | `107.9 (105.8-121.9) -> 112.7 (105.8-120.5)` (1.045x) | `118.8 (116.1-144.1) -> 119.6 (117.4-130.3)` (1.007x) | `119.5 (117.1-136.5) -> 121.1 (116.8-132.7)` (1.013x) |
| `host-ifn-over-string` | 300000 | `97.67 (93.26-109.4) -> 97.11 (93.50-109.0)` (0.994x) | `115.9 (113.7-130.5) -> 116.7 (112.5-125.7)` (1.008x) | `104.8 (101.6-115.0) -> 105.7 (103.4-116.0)` (1.008x) |
| `host-ifn-over-number-var` | 200000 | `144.9 (142.4-167.3) -> 146.7 (143.5-155.1)` (1.012x) | `168.3 (164.9-188.9) -> 168.7 (163.1-185.6)` (1.002x) | `143.8 (140.5-151.3) -> 146.6 (139.1-174.1)` (1.020x) |
| `host-ifn-over-jsclass` | 400000 | `49.10 (46.75-54.89) -> 48.64 (45.49-54.85)` (0.991x) | `48.28 (46.03-53.10) -> 48.73 (46.84-54.08)` (1.009x) | `48.83 (47.32-54.63) -> 49.66 (47.34-58.74)` (1.017x) |
| `host-proto-single-array` | 400000 | `61.41 (58.97-63.42) -> 61.75 (58.28-68.93)` (1.006x) | `61.92 (59.97-68.12) -> 61.84 (59.07-65.98)` (0.999x) | `63.45 (60.65-66.97) -> 66.17 (61.18-73.18)` (1.043x) |
| `host-proto-single-jsclass` | 400000 | `51.87 (50.17-59.87) -> 50.82 (49.78-55.78)` (0.980x) | `52.44 (49.58-57.82) -> 51.33 (50.57-59.06)` (0.979x) | `51.90 (50.92-62.40) -> 54.77 (50.62-62.91)` (1.055x) |
| `deftype-proto-call` | 500000 | `51.64 (50.16-55.67) -> 53.40 (50.87-58.78)` (1.034x) | `52.65 (50.16-55.47) -> 51.55 (50.15-57.94)` (0.979x) | `51.33 (50.13-56.30) -> 52.11 (49.97-58.36)` (1.015x) |
| `deftype-ifn-call` | 500000 | `49.43 (46.52-50.78) -> 47.98 (46.52-51.94)` (0.971x) | `49.64 (47.17-52.97) -> 49.31 (47.46-52.72)` (0.993x) | `47.63 (46.34-56.33) -> 49.00 (46.02-51.67)` (1.029x) |

#### Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `host-ifn-single-array` | 300000 | `38.97 (38.12-46.90) -> 39.27 (37.22-46.25)` (1.008x) | `39.61 (37.96-46.43) -> 40.38 (37.35-46.67)` (1.020x) | `65.39 (63.96-74.33) -> 66.28 (64.35-74.69)` (1.014x) |
| `host-ifn-single-default` | 300000 | `38.83 (37.46-41.51) -> 39.00 (37.41-46.90)` (1.004x) | `47.91 (45.26-49.72) -> 47.28 (44.96-54.98)` (0.987x) | `54.12 (50.35-62.30) -> 55.12 (51.19-61.19)` (1.019x) |
| `host-ifn-single-jsclass-call` | 400000 | `4.38 (4.32-5.11) -> 4.34 (4.31-5.02)` (0.990x) | `5.24 (4.96-5.95) -> 5.14 (5.01-6.67)` (0.981x) | `5.42 (4.96-6.60) -> 5.33 (4.89-6.09)` (0.983x) |
| `host-ifn-single-jsclass-invoke` | 300000 | `44.92 (42.52-53.28) -> 44.51 (43.19-47.98)` (0.991x) | `58.67 (56.34-67.15) -> 59.46 (57.53-65.88)` (1.013x) | `56.54 (53.68-61.51) -> 56.96 (55.65-59.78)` (1.007x) |
| `host-ifn-over-string` | 300000 | `40.91 (39.32-44.70) -> 41.19 (39.16-42.85)` (1.007x) | `48.18 (43.79-53.05) -> 47.39 (44.58-54.16)` (0.984x) | `48.75 (46.56-55.33) -> 49.72 (46.83-53.74)` (1.020x) |
| `host-ifn-over-number-var` | 200000 | `82.25 (77.40-91.21) -> 83.13 (79.31-92.53)` (1.011x) | `105.0 (99.23-119.1) -> 105.8 (102.1-119.6)` (1.008x) | `84.10 (80.39-92.67) -> 82.73 (80.59-94.11)` (0.984x) |
| `host-ifn-over-jsclass` | 400000 | `12.34 (11.79-13.12) -> 12.13 (12.04-12.66)` (0.983x) | `12.88 (12.11-14.64) -> 12.93 (12.59-14.92)` (1.004x) | `13.10 (12.82-14.21) -> 13.11 (12.77-14.66)` (1.001x) |
| `host-proto-single-array` | 400000 | `10.43 (9.92-11.07) -> 10.50 (10.14-11.58)` (1.006x) | `11.72 (11.13-13.41) -> 11.37 (10.84-13.46)` (0.971x) | `12.24 (11.80-15.09) -> 12.37 (11.71-13.68)` (1.011x) |
| `host-proto-single-jsclass` | 400000 | `2.02 (1.88-2.52) -> 1.99 (1.90-2.22)` (0.987x) | `4.36 (4.12-5.11) -> 4.30 (4.10-5.22)` (0.986x) | `2.91 (2.62-3.23) -> 2.72 (2.58-3.05)` (0.935x) |
| `deftype-proto-call` | 500000 | `0.91 (0.88-1.15) -> 0.91 (0.85-1.02)` (1.004x) | `1.21 (1.17-1.46) -> 1.22 (1.19-1.42)` (1.007x) | `1.35 (1.22-1.78) -> 1.32 (1.21-1.65)` (0.977x) |
| `deftype-ifn-call` | 500000 | `12.37 (11.72-14.35) -> 12.27 (11.71-14.02)` (0.992x) | `12.90 (12.55-15.00) -> 12.85 (12.51-14.18)` (0.996x) | `12.79 (12.09-13.98) -> 13.18 (11.97-13.84)` (1.031x) |

#### Every row at >= 1.02x slower (10/66 rows)

| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? | All 3 orders |
|---|---|---|---:|---:|---:|---:|---|---|
| `advanced` | `mix-rev` | `deftype-ifn-call` | 500000 | 12.79 (12.09-13.98) | 13.18 (11.97-13.84) | 1.031x | overlap | iso=0.992x (faster), mix-fwd=0.996x (faster), mix-rev=1.031x (slower) |
| `advanced` | `mix-rev` | `host-ifn-over-string` | 300000 | 48.75 (46.56-55.33) | 49.72 (46.83-53.74) | 1.020x | overlap | iso=1.007x (slower), mix-fwd=0.984x (faster), mix-rev=1.020x (slower) |
| `advanced` | `mix-fwd` | `host-ifn-single-array` | 300000 | 39.61 (37.96-46.43) | 40.38 (37.35-46.67) | 1.020x | overlap | iso=1.008x (slower), mix-fwd=1.020x (slower), mix-rev=1.014x (slower) |
| `none` | `mix-rev` | `deftype-ifn-call` | 500000 | 47.63 (46.34-56.33) | 49.00 (46.02-51.67) | 1.029x | overlap | iso=0.971x (faster), mix-fwd=0.993x (faster), mix-rev=1.029x (slower) |
| `none` | `iso` | `deftype-proto-call` | 500000 | 51.64 (50.16-55.67) | 53.40 (50.87-58.78) | 1.034x | overlap | iso=1.034x (slower), mix-fwd=0.979x (faster), mix-rev=1.015x (slower) |
| `none` | `mix-rev` | `host-ifn-over-number-var` | 200000 | 143.8 (140.5-151.3) | 146.6 (139.1-174.1) | 1.020x | overlap | iso=1.012x (slower), mix-fwd=1.002x (slower), mix-rev=1.020x (slower) |
| `none` | `iso` | `host-ifn-single-jsclass-call` | 400000 | 38.11 (36.71-40.17) | 40.07 (37.26-42.41) | 1.052x | overlap | iso=1.052x (slower), mix-fwd=0.971x (faster), mix-rev=0.991x (faster) |
| `none` | `iso` | `host-ifn-single-jsclass-invoke` | 300000 | 107.9 (105.8-121.9) | 112.7 (105.8-120.5) | 1.045x | overlap | iso=1.045x (slower), mix-fwd=1.007x (slower), mix-rev=1.013x (slower) |
| `none` | `mix-rev` | `host-proto-single-array` | 400000 | 63.45 (60.65-66.97) | 66.17 (61.18-73.18) | 1.043x | overlap | iso=1.006x (slower), mix-fwd=0.999x (faster), mix-rev=1.043x (slower) |
| `none` | `mix-rev` | `host-proto-single-jsclass` | 400000 | 51.90 (50.92-62.40) | 54.77 (50.62-62.91) | 1.055x | overlap | iso=0.980x (faster), mix-fwd=0.979x (faster), mix-rev=1.055x (slower) |

### `var-call-cost.bb` timings — all 25 cases (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/var-call-cost.bb --base target/bench/light-cljs-master-551178d8 --branch target/bench/light-cljs-branch-64809f45 --rounds 11` (1-minute load average, unreserved: compile `2.77`, run `2.77 -> 2.60`; `25/25` identical checksums across base, branch, levels, modes, and rounds). Summary: **`0/150` rows non-overlapping slower**. Follow-up 11-round re-run on the 2 cases that were `>= 1.02x` with all-3-orders `> 1.0x` (`--only direct-1,direct-variadic,deref-held-1,var-lit-variadic`; 1-min load: compile `2.54`, run `2.54 -> 2.73`; `4/4` identical checksums): **`0/24` rows non-overlapping slower**, **`0` consistent all-3-slower** (`none` `deref-held-1` `0.992x/0.987x/1.010x`, `var-lit-variadic` `1.017x/0.993x/0.970x`).

#### Level `none` (unreserved, 11 alternated rounds vs. `551178d80`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `direct-0` | 2000000 | `38.66 (38.34-40.34) -> 38.76 (38.06-45.18)` (1.003x) | `39.88 (38.15-45.47) -> 38.61 (37.99-40.97)` (0.968x) | `39.89 (38.20-41.19) -> 39.84 (38.10-44.67)` (0.999x) |
| `direct-1` | 2000000 | `40.60 (38.45-42.50) -> 39.38 (38.74-43.38)` (0.970x) | `40.07 (38.25-45.57) -> 39.41 (38.58-42.81)` (0.983x) | `39.35 (38.46-42.09) -> 38.79 (38.10-41.92)` (0.986x) |
| `direct-2` | 2000000 | `38.83 (38.37-43.49) -> 38.96 (38.36-42.62)` (1.003x) | `39.64 (38.43-47.90) -> 39.77 (38.67-43.47)` (1.003x) | `39.43 (38.52-42.00) -> 39.71 (38.10-44.68)` (1.007x) |
| `direct-3` | 2000000 | `40.18 (39.50-44.26) -> 40.13 (39.72-43.92)` (0.999x) | `40.02 (38.98-47.50) -> 40.54 (39.42-43.57)` (1.013x) | `40.50 (39.41-43.21) -> 41.15 (39.57-47.74)` (1.016x) |
| `direct-variadic` | 500000 | `78.88 (77.17-86.50) -> 78.56 (76.29-83.08)` (0.996x) | `78.23 (76.59-88.07) -> 78.40 (75.66-84.58)` (1.002x) | `79.29 (76.63-82.25) -> 78.70 (76.15-86.92)` (0.992x) |
| `var-held-0` | 200000 | `43.82 (42.39-49.33) -> 44.27 (41.63-49.52)` (1.010x) | `44.22 (42.70-51.33) -> 43.41 (42.51-49.57)` (0.982x) | `42.52 (41.77-45.88) -> 43.02 (42.39-47.61)` (1.012x) |
| `var-held-1` | 200000 | `43.82 (41.54-49.10) -> 44.18 (41.94-45.92)` (1.008x) | `44.27 (42.01-50.22) -> 44.15 (43.12-49.43)` (0.997x) | `43.60 (42.22-49.18) -> 43.53 (42.16-48.30)` (0.998x) |
| `var-held-2` | 200000 | `43.88 (41.94-54.04) -> 43.81 (40.51-52.44)` (0.998x) | `43.45 (41.37-49.64) -> 43.77 (42.77-47.93)` (1.008x) | `43.84 (42.76-50.54) -> 44.17 (41.93-49.90)` (1.008x) |
| `var-held-3` | 200000 | `44.15 (42.89-45.70) -> 44.15 (42.61-55.25)` (1.000x) | `44.29 (42.06-50.57) -> 44.97 (43.34-51.94)` (1.016x) | `45.09 (43.24-51.41) -> 44.84 (43.48-47.70)` (0.994x) |
| `var-held-variadic` | 100000 | `92.22 (88.22-102.6) -> 88.53 (86.12-93.35)` (0.960x) | `84.68 (81.36-97.07) -> 84.92 (81.24-108.6)` (1.003x) | `85.69 (81.98-94.54) -> 83.22 (81.19-91.54)` (0.971x) |
| `deref-held-1` | 500000 | `52.91 (51.34-59.12) -> 54.33 (51.39-59.29)` (1.027x) | `64.50 (62.47-72.36) -> 64.99 (62.16-71.54)` (1.008x) | `64.29 (63.38-72.32) -> 64.63 (63.33-70.57)` (1.005x) |
| `deref-lit-1` | 10000 | `309.2 (297.9-356.5) -> 309.0 (303.2-375.7)` (0.999x) | `296.1 (273.9-338.7) -> 300.2 (276.0-348.9)` (1.014x) | `230.0 (222.9-266.2) -> 230.6 (223.1-266.4)` (1.003x) |
| `var-lit-0` | 10000 | `292.9 (283.4-332.3) -> 291.8 (281.6-349.6)` (0.996x) | `213.6 (188.3-236.4) -> 196.4 (184.2-233.5)` (0.919x) | `179.3 (168.1-227.4) -> 180.1 (167.1-207.7)` (1.004x) |
| `var-lit-1` | 10000 | `307.5 (296.6-320.1) -> 305.6 (296.6-347.5)` (0.994x) | `225.6 (209.1-251.0) -> 219.1 (210.4-280.1)` (0.971x) | `205.3 (198.7-237.9) -> 216.9 (200.6-244.4)` (1.057x) |
| `var-lit-2` | 10000 | `315.7 (311.8-330.8) -> 324.1 (306.9-380.8)` (1.027x) | `223.7 (206.7-260.2) -> 223.1 (209.1-273.8)` (0.997x) | `222.8 (213.3-262.3) -> 220.6 (216.9-268.8)` (0.990x) |
| `var-lit-3` | 10000 | `341.9 (319.9-445.0) -> 336.9 (316.0-389.6)` (0.985x) | `231.8 (212.5-262.8) -> 235.6 (220.7-280.7)` (1.016x) | `236.8 (222.5-265.5) -> 233.2 (224.3-271.9)` (0.984x) |
| `var-lit-variadic` | 10000 | `383.8 (372.9-499.7) -> 393.5 (379.1-507.6)` (1.025x) | `295.2 (281.1-338.6) -> 298.2 (276.9-350.1)` (1.010x) | `284.6 (271.8-347.4) -> 286.6 (273.0-343.0)` (1.007x) |
| `apply-direct-3` | 500000 | `161.6 (158.3-175.6) -> 162.9 (158.7-178.1)` (1.008x) | `166.6 (161.6-182.0) -> 164.5 (158.4-185.6)` (0.988x) | `165.5 (159.6-178.6) -> 163.1 (160.4-186.0)` (0.986x) |
| `apply-var-held-3` | 200000 | `169.3 (163.6-189.6) -> 171.6 (165.0-195.2)` (1.014x) | `167.9 (164.5-176.6) -> 165.6 (163.4-192.8)` (0.987x) | `169.5 (163.2-186.2) -> 167.5 (162.1-179.8)` (0.988x) |
| `apply-var-lit-3` | 10000 | `502.2 (492.3-517.5) -> 503.7 (486.2-584.0)` (1.003x) | `367.0 (351.7-447.4) -> 364.6 (355.2-454.7)` (0.994x) | `388.1 (373.5-451.1) -> 382.3 (365.1-436.6)` (0.985x) |
| `apply-direct-variadic` | 300000 | `136.7 (132.8-150.9) -> 138.5 (135.2-157.0)` (1.013x) | `144.7 (139.2-164.9) -> 140.6 (136.2-159.0)` (0.972x) | `134.3 (128.0-153.7) -> 132.6 (129.9-150.8)` (0.987x) |
| `apply-var-held-variadic` | 100000 | `163.7 (159.3-185.8) -> 166.2 (158.9-188.9)` (1.015x) | `139.4 (134.8-152.0) -> 141.4 (134.2-163.3)` (1.015x) | `151.2 (148.5-167.6) -> 151.0 (147.1-168.0)` (0.999x) |
| `apply-var-lit-variadic` | 10000 | `517.8 (500.7-624.4) -> 517.5 (497.3-606.4)` (0.999x) | `337.6 (321.3-393.6) -> 333.1 (312.9-378.6)` (0.987x) | `441.1 (435.5-551.3) -> 438.6 (431.3-520.4)` (0.994x) |
| `var-escape-call-1` | 100000 | `143.3 (138.8-156.7) -> 142.1 (139.2-164.0)` (0.992x) | `140.3 (136.0-164.9) -> 139.6 (134.8-156.1)` (0.995x) | `136.8 (133.4-162.7) -> 138.0 (134.9-160.1)` (1.008x) |
| `var-escape-sym-hash` | 100000 | `210.4 (207.0-229.3) -> 214.4 (208.6-264.5)` (1.019x) | `209.3 (203.3-257.2) -> 208.6 (195.5-240.3)` (0.996x) | `189.9 (181.3-212.8) -> 186.8 (182.2-216.0)` (0.984x) |

#### Level `advanced` (unreserved, 11 alternated rounds vs. `551178d80`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `direct-0` | 2000000 | `1.15 (1.10-1.27) -> 1.11 (1.08-1.41)` (0.967x) | `0.54 (0.51-0.59) -> 0.55 (0.52-0.61)` (1.007x) | `0.60 (0.55-0.64) -> 0.58 (0.56-0.66)` (0.962x) |
| `direct-1` | 2000000 | `1.19 (1.09-1.37) -> 1.14 (1.10-1.35)` (0.954x) | `0.64 (0.59-0.72) -> 0.63 (0.59-0.71)` (0.984x) | `0.60 (0.56-0.70) -> 0.59 (0.57-0.74)` (0.978x) |
| `direct-2` | 2000000 | `0.55 (0.53-0.67) -> 0.56 (0.53-0.66)` (1.021x) | `0.60 (0.57-0.69) -> 0.60 (0.56-0.76)` (1.000x) | `0.58 (0.54-0.64) -> 0.56 (0.54-0.72)` (0.975x) |
| `direct-3` | 2000000 | `0.57 (0.54-0.64) -> 0.59 (0.53-0.66)` (1.040x) | `0.59 (0.55-0.71) -> 0.57 (0.55-0.73)` (0.964x) | `0.60 (0.56-0.64) -> 0.58 (0.56-0.69)` (0.971x) |
| `direct-variadic` | 500000 | `5.36 (5.04-6.25) -> 5.47 (5.05-6.43)` (1.020x) | `6.16 (5.82-7.40) -> 5.94 (5.75-6.62)` (0.965x) | `5.98 (5.37-6.78) -> 5.57 (5.46-6.36)` (0.931x) |
| `var-held-0` | 200000 | `5.67 (4.36-6.97) -> 5.58 (4.33-5.89)` (0.984x) | `5.88 (5.48-7.43) -> 5.80 (5.60-6.58)` (0.985x) | `5.38 (5.11-6.38) -> 5.20 (4.88-6.19)` (0.967x) |
| `var-held-1` | 200000 | `4.54 (4.08-5.60) -> 4.51 (4.09-4.97)` (0.993x) | `5.53 (5.29-6.77) -> 5.26 (5.13-6.32)` (0.951x) | `5.32 (5.22-6.36) -> 5.21 (4.98-6.36)` (0.980x) |
| `var-held-2` | 200000 | `5.00 (4.47-5.62) -> 5.00 (4.42-5.80)` (1.000x) | `5.69 (5.53-6.59) -> 5.72 (5.26-6.15)` (1.004x) | `5.73 (5.59-7.03) -> 5.56 (5.27-7.09)` (0.969x) |
| `var-held-3` | 200000 | `4.71 (4.29-6.10) -> 4.74 (4.49-7.30)` (1.007x) | `5.61 (5.30-6.50) -> 5.55 (5.15-6.18)` (0.991x) | `5.95 (5.49-7.02) -> 5.56 (5.27-6.87)` (0.934x) |
| `var-held-variadic` | 100000 | `44.90 (42.64-53.36) -> 44.46 (43.52-47.08)` (0.990x) | `44.57 (42.46-55.24) -> 43.61 (42.50-48.52)` (0.979x) | `40.43 (38.17-48.82) -> 39.16 (37.83-47.90)` (0.969x) |
| `deref-held-1` | 500000 | `4.83 (4.62-5.79) -> 4.82 (4.47-5.64)` (0.998x) | `5.25 (5.15-5.62) -> 5.27 (5.10-5.99)` (1.004x) | `5.37 (5.02-6.31) -> 5.19 (4.96-5.58)` (0.966x) |
| `deref-lit-1` | 10000 | `6.94 (6.21-9.40) -> 6.93 (6.55-8.66)` (0.999x) | `10.86 (9.33-13.11) -> 10.43 (9.59-14.60)` (0.960x) | `10.42 (7.89-12.23) -> 9.24 (8.31-11.25)` (0.887x) |
| `var-lit-0` | 10000 | `6.80 (6.34-7.79) -> 7.29 (6.30-8.40)` (1.072x) | `11.45 (7.99-14.68) -> 9.65 (7.78-14.10)` (0.843x) | `10.92 (7.07-16.90) -> 9.83 (7.52-11.48)` (0.900x) |
| `var-lit-1` | 10000 | `7.02 (6.73-9.29) -> 7.46 (6.65-9.06)` (1.063x) | `10.50 (9.15-13.39) -> 9.57 (8.14-12.07)` (0.912x) | `11.08 (7.66-15.35) -> 10.29 (8.76-14.68)` (0.929x) |
| `var-lit-2` | 10000 | `6.79 (6.53-10.20) -> 6.92 (6.32-8.17)` (1.018x) | `10.47 (7.04-13.26) -> 9.02 (7.51-11.98)` (0.861x) | `9.89 (8.90-13.24) -> 9.38 (8.58-11.97)` (0.949x) |
| `var-lit-3` | 10000 | `6.96 (6.48-9.07) -> 6.68 (6.32-8.35)` (0.960x) | `10.40 (8.24-14.37) -> 9.90 (7.60-14.25)` (0.952x) | `11.23 (9.32-16.30) -> 10.28 (8.71-15.11)` (0.915x) |
| `var-lit-variadic` | 10000 | `42.62 (38.83-58.21) -> 41.22 (37.05-54.78)` (0.967x) | `34.78 (31.94-43.06) -> 34.72 (27.39-42.58)` (0.998x) | `36.17 (33.73-55.19) -> 33.17 (30.05-40.79)` (0.917x) |
| `apply-direct-3` | 500000 | `17.29 (16.77-19.56) -> 17.61 (16.89-20.20)` (1.019x) | `17.25 (16.48-19.72) -> 17.16 (16.66-18.45)` (0.995x) | `17.37 (16.38-20.68) -> 16.82 (15.95-17.57)` (0.968x) |
| `apply-var-held-3` | 200000 | `24.73 (23.91-29.28) -> 26.24 (24.15-30.11)` (1.061x) | `35.19 (34.48-40.59) -> 34.88 (33.42-42.12)` (0.991x) | `36.85 (34.85-43.58) -> 35.90 (35.11-40.26)` (0.974x) |
| `apply-var-lit-3` | 10000 | `77.89 (72.87-102.7) -> 76.79 (69.91-95.81)` (0.986x) | `28.73 (25.91-32.45) -> 27.47 (25.28-31.21)` (0.956x) | `59.65 (49.81-93.79) -> 57.80 (51.32-74.09)` (0.969x) |
| `apply-direct-variadic` | 300000 | `27.99 (27.05-33.08) -> 28.17 (26.60-31.77)` (1.007x) | `28.99 (27.61-33.21) -> 28.59 (27.73-29.75)` (0.986x) | `28.31 (27.14-32.22) -> 27.99 (27.19-29.93)` (0.989x) |
| `apply-var-held-variadic` | 100000 | `70.13 (67.50-83.69) -> 72.62 (68.41-87.21)` (1.035x) | `70.24 (65.74-76.93) -> 68.87 (66.62-73.50)` (0.980x) | `73.46 (71.72-88.28) -> 72.47 (71.00-83.35)` (0.987x) |
| `apply-var-lit-variadic` | 10000 | `77.06 (74.77-99.42) -> 79.85 (74.16-103.1)` (1.036x) | `38.82 (34.40-61.67) -> 38.86 (35.59-45.94)` (1.001x) | `79.38 (73.35-101.7) -> 79.04 (74.77-101.5)` (0.996x) |
| `var-escape-call-1` | 100000 | `24.89 (22.96-27.34) -> 23.26 (22.60-27.72)` (0.934x) | `23.38 (21.59-27.18) -> 22.68 (21.32-25.43)` (0.970x) | `22.63 (21.56-30.70) -> 22.32 (21.33-25.81)` (0.987x) |
| `var-escape-sym-hash` | 100000 | `21.05 (20.31-24.15) -> 21.13 (20.13-25.98)` (1.004x) | `20.65 (19.20-23.01) -> 19.83 (19.40-24.13)` (0.961x) | `21.48 (19.88-25.76) -> 21.29 (20.53-27.38)` (0.991x) |

#### Every row at >= 1.02x slower (12/150 rows)

| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? | All 3 orders |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `iso` | `deref-held-1` | 500000 | 52.91 (51.34-59.12) | 54.33 (51.39-59.29) | 1.027x | overlap | iso=1.027x (slower), mix-fwd=1.008x (slower), mix-rev=1.005x (slower) |
| `none` | `mix-rev` | `var-lit-1` | 10000 | 205.3 (198.7-237.9) | 216.9 (200.6-244.4) | 1.057x | overlap | iso=0.994x (faster), mix-fwd=0.971x (faster), mix-rev=1.057x (slower) |
| `none` | `iso` | `var-lit-2` | 10000 | 315.7 (311.8-330.8) | 324.1 (306.9-380.8) | 1.027x | overlap | iso=1.027x (slower), mix-fwd=0.997x (faster), mix-rev=0.990x (faster) |
| `none` | `iso` | `var-lit-variadic` | 10000 | 383.8 (372.9-499.7) | 393.5 (379.1-507.6) | 1.025x | overlap | iso=1.025x (slower), mix-fwd=1.010x (slower), mix-rev=1.007x (slower) |
| `advanced` | `iso` | `direct-2` | 2000000 | 0.55 (0.53-0.67) | 0.56 (0.53-0.66) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=1.000x (same), mix-rev=0.975x (faster) |
| `advanced` | `iso` | `direct-3` | 2000000 | 0.57 (0.54-0.64) | 0.59 (0.53-0.66) | 1.040x | overlap | iso=1.040x (slower), mix-fwd=0.964x (faster), mix-rev=0.971x (faster) |
| `advanced` | `iso` | `direct-variadic` | 500000 | 5.36 (5.04-6.25) | 5.47 (5.05-6.43) | 1.020x | overlap | iso=1.020x (slower), mix-fwd=0.965x (faster), mix-rev=0.931x (faster) |
| `advanced` | `iso` | `var-lit-0` | 10000 | 6.80 (6.34-7.79) | 7.29 (6.30-8.40) | 1.072x | overlap | iso=1.072x (slower), mix-fwd=0.843x (faster), mix-rev=0.900x (faster) |
| `advanced` | `iso` | `var-lit-1` | 10000 | 7.02 (6.73-9.29) | 7.46 (6.65-9.06) | 1.063x | overlap | iso=1.063x (slower), mix-fwd=0.912x (faster), mix-rev=0.929x (faster) |
| `advanced` | `iso` | `apply-var-held-3` | 200000 | 24.73 (23.91-29.28) | 26.24 (24.15-30.11) | 1.061x | overlap | iso=1.061x (slower), mix-fwd=0.991x (faster), mix-rev=0.974x (faster) |
| `advanced` | `iso` | `apply-var-held-variadic` | 100000 | 70.13 (67.50-83.69) | 72.62 (68.41-87.21) | 1.035x | overlap | iso=1.035x (slower), mix-fwd=0.980x (faster), mix-rev=0.987x (faster) |
| `advanced` | `iso` | `apply-var-lit-variadic` | 10000 | 77.06 (74.77-99.42) | 79.85 (74.16-103.1) | 1.036x | overlap | iso=1.036x (slower), mix-fwd=1.001x (slower), mix-rev=0.996x (faster) |

## Dispatch `IFn` methods across multi-level JS class prototype chains (`light-cljs-1237`)

Measured on fresh release `light-cljs` V8 binaries built after `touch src/js_runtime.js build.rs`: baseline `master` `a9ff9116f` (`target/bench/light-cljs-master-a9ff9116`, SHA-256 `07e8546108fb7f2c96a09bf003af43e5a54246ff87138f4bf40c6d3c0a07fa7f`) and branch code commit `4e5e87b0f` (`target/bench/light-cljs-branch-4e5e87b0`, SHA-256 `f39617bead31975f585e840bed4f9deabb4dcd6dcbae31896f7f7bdcb0632851`; subsequent commits edit only docs, tests, `benchmarks/standard-namespaces.md`, and a comment in `src/js_runtime.js` that trims 14 B raw / 7 B gzip from `OUT_DIR/js_runtime.js` to `895,557` raw / `216,165` gzip, so executable runtime JS at `HEAD` is byte-identical to `4e5e87b0f`). Embedded-runtime probe (3-level subclass `S2 extends S1 extends B` calling `(s 1)` and `(-invoke s 1 2)` after `(extend-type B IFn ...)` at `none` and `advanced`): `target/bench/light-cljs-master-a9ff9116` prints `[[:err "TypeError" "Cannot read properties of undefined (reading '1')"] [:err "Error" "No protocol method IFn/-invoke defined for this value"]]` at both levels, while `target/bench/light-cljs-branch-4e5e87b0` prints `[[:b1 7 1] [:b2 7 1 2]]` at both levels. Node.js `v26.12.1`, Babashka `v1.13.230`. Every timing row is unreserved (1-minute load average recorded before and after every phase), 11 alternated rounds across `none` and `advanced` in isolated (`iso`), forward-mixed (`mix-fwd`), and reverse-mixed (`mix-rev`) orders.

### Design, quoted runtime code, own keys, zero-deopt check, and output sizes

- **Mechanism (`src/js_runtime.js` only; no registry, no `WeakRef`s, no runtime flag, no edits to `apply`/`applyFixed`/`applyFixedLiveArray`/`applySlow`/`specify!`/`reify`/`makeReify`, no field written on any existing cell after construction; full-runtime `OUT_DIR/js_runtime.js` size is `-359 B` raw / `+102 B` `gzip -9 -n`, `216,070 -> 216,172 B`):**
  - **Hot-path changes (independent review verified parity in fresh processes, 0 differences across a 10,602-row receiver matrix, and only subclass rows differing across a 5,376-row dispatch matrix):**
    - `ifnMethods` (`src/js_runtime.js:14630`, called by `ifnPrototype.call`, `ifnValue`, `ifnApply`, and `kindHooks.applyIFn`) is an arrow function that adds a trailing `v?.ifn$LKEY` property read when both `ifnValues` lookups (`v` and `Object.getPrototypeOf(v)`) miss.
    - `ifnApply` (`src/js_runtime.js:14659`) looks up the nearest method table (`ifnMethods(t)`) instead of only the value's own `ifnValues.get(t)`.
    - `MetaFnCell.type` (`src/js_runtime.js:14645–14652`) dispatchers inline `this.afn$LKEY` (removing the `d(this)` helper) and `MetaFnCell.prototype`'s `ifnValues` entry changed from `p` to `{21: 1}`.
  - Prototype `IFn` dispatch tables are stored on a non-enumerable keyed property `ifn$LKEY` on the target prototype (journaled via `patchDeclaration` for exact `declarationTransaction` rollback), while `ifnValues` keeps its direct-value and direct-prototype entries (including `MetaFnCell.prototype` and `specify!` on prototypes such as `Var.prototype` or `Object.create(specified)`). `ifnMethods` resolves `ifnValues.get(v)`, then `ifnValues.get(p) ?? p?.ifn$LKEY` on `p = Object.getPrototypeOf(v)` across arbitrary prototype-chain depth without firing value-`Proxy` `get` traps or crashing on `null` prototypes:

```js
const ifnMethods = v => v != null && (ifnValues.get(v) ?? ifnValues.get(v = Object.getPrototypeOf(v)) ?? v?.ifn$LKEY);
```

  - `extendType` passes a prototype-only callback to `installMethods` that creates a per-prototype `call` function (`variadic` itself for variadic-only extensions so variadic host `apply`/calls stay wrapper-free like `master`, or a per-prototype closure closing directly over `calls`/`variadic` for fixed and overloaded extensions, eliminating `ifnMethods` lookups on direct overloaded calls) and a `this.call === call` guard factory `make` passed to `ifnInvokeEntry`:

```js
let p = target.prototype, owned = markCoreTarget(p, methods, pd), last = methods.at(-1), strict = p.cljs$lang$kind$$LKEY == null;
installMethods(p, methods, s => markSeqSlot(s, owned), (calls, variadic, ks) => {
  let one = !variadic && ks.length === 1, k = +ks[0], fn = calls[k], min = variadic && variadic.cljs$lang$maxFixedArity - 1,
    call = !ks.length ? variadic
      : one && !strict
        ? function (_s, ...a) { return fn.call(this, this, ...a); }
        : one
          ? function (_s, ...a) { return a.length === k ? fn.call(this, this, ...a) : invalidArity(a.length); }
          : function (_s, ...a) { let n = a.length, f = calls[n] || (variadic && n >= min && variadic); return f ? f.call(this, this, ...a) : invalidArity(n); };
  return [call, m => function (...a) { return this.call === call ? m.call(this, this, ...a) : this.call(this, ...a); }];
});
```

  - Inside `installMethods`, `ifn$LKEY` and the guarded arity slots are installed when `ext` is passed (`extendType` passes the callback; `decorateType` passes `1` so inline `deftype`, `defrecord`, and compiled `reify` site prototypes gain `ifn$LKEY` once per type/site while keeping `master`'s `call` and unguarded `arity$N` slots; `extendInstance`/`specify!` and `makeReify` pass no `ext`, updating `ifn$LKEY` only when `oldCalls && Object.hasOwn(value, "ifn$LKEY")` so fresh `specify!`/`makeReify` values skip `Object.hasOwn` completely and gain zero new own keys while `specify!` on a previously extended prototype updates `ifn$LKEY`). `markSeqSlot` keeps `master`'s zero-allocation `indexOf`/`slice` prefix extraction, and `installMethods` skips copying variadic metadata properties when `call === variadic` (so variadic `specify!` and variadic-only `extend-type` perform zero temporary object allocations). `Object.prototype` omits `cljs$core$IFn$_invoke$arity$N` slots (fixing `light-cljs-1238`), and `ifnApply` consults `ifnMethods(t)` (with `MetaFnCell.prototype` storing `{21: 1}` in `ifnValues` and `makeIFn` defining non-enumerable `ifn$LKEY`):

```js
function markSeqSlot(key, ownedRuntime) {
  let i = key.indexOf("/"), p = i < 0 ? key : key.slice(0, i);
  p === "ISeq" ? (hostExt.seq = !0, ownedRuntime && (ownSeqs.on = !0)) : p === "ISeqable" || p === "INext" ? hostExt.seq = !0 : p === "IMeta" && ownedRuntime && (hostExt.imeta.on = !0);
}

function ifnInvokeEntry(method, make) {
  let entry = make ? make(method) : function (...args) { return method.call(this, this, ...args); },
    delegate = method.cljs$core$IFn$_invoke$arity$variadic, v, m;
  ...
}
// installMethods (when (fixed = ks.length) || variadic):
if (ext || oldCalls && Object.hasOwn(value, "ifn$LKEY")) {
  patch("ifn$LKEY", calls);
  if (typeof ext === "function") [call, make] = ext(calls, variadic, ks);
}
if (variadic) {
  let max = variadic.cljs$lang$maxFixedArity;
  ifnVariadics.set(calls, [variadic, max - 1]);
  if (!make) call = fixed ? function (_s, ...a) { return ifnPrototype.call.call(this, _s, ...a); } : variadic;
  if (call !== variadic) {
    call.cljs$lang$maxFixedArity = max;
    call.cljs$lang$applyTo = variadic.cljs$lang$applyTo;
    call.cljs$core$IFn$_invoke$arity$variadic = variadic.cljs$core$IFn$_invoke$arity$variadic;
    for (let a of ks) call[pre + (+a + 1)] = calls[a];
  }
}
patch("call", call);
patch("apply", ifnPrototype.apply);
if (!ext || value !== Object.prototype) for (let a of Object.keys(invokes)) patch(pre + a, ifnInvokeEntry(invokes[a], make), 1);

function ifnApply(t, args) {
  let v = Array.from(args), m = ifnMethods(t),
    f = v.length > 20 && !ifnVariadics.has(m) && (!m || m[21]) && t.cljs$core$IFn$_invoke$arity$21;
  return f ? (v.push(v.splice(20)), f.apply(t, v)) : t.call(t, ...v);
}
```

  - Raw bytes were recovered in cold setup/extension/error/transaction helpers (`coreProtocolNames`, `nativeImplementations`, `storeNativeProtocols`, `coreProtocolImplementation`, `protocolMethodInfo`, `extendedDeclared`, `declarationTransaction`, `isCoreExtension`, `extendType` string branch, `installMethods` transaction undo/redo/snapshot, `MetaFnCell.type` startup), plus `markSeqSlot` (`src/js_runtime.js:13984`) and `markCoreTarget` (`src/js_runtime.js:14054`), which run on every `specify!` (creation probes below show no cost: `0.986`–`1.028x` across 20k/200k probes, `1.000x` kept heap).
- **Independent review cross-check (`1c4027e0`):** 5,376-row dispatch matrix (only subclass rows differ), 10,602-row receiver matrix (0 differences), creation/heap/scaling/rollback probes pass; `apply` on instances with six extended host classes measured `1.02`–`1.10x` (`+4`–`8 ns` on `~100 ns`); direct calls on host and subclass instances measured `0.55`–`0.72x` of `master`.
- **Own keys gained on extended prototypes (all `writable: true, configurable: true`, journaled via `patchDeclaration`):**
  - `extend-type Class IFn` with `k` defined invoke arities `a1..ak`: `4 + k` own properties — `cljs$core$IFn$$LKEY` (`enumerable: false`), `ifn$LKEY` (`enumerable: false`; only new own key versus `master`), `call` (`enumerable: false`, `variadic` itself for variadic-only or a unique per-prototype closure for fixed/overloaded), `apply` (`enumerable: false`, `ifnPrototype.apply`), and `cljs$core$IFn$_invoke$arity$N` (`enumerable: true`, guarded by `this.call === call`) for each defined arity `N`. No shadow properties are written to subclass prototypes or instances.
  - `extend-type js/Object IFn`: **4** non-enumerable own properties only (`cljs$core$IFn$$LKEY`, `ifn$LKEY`, `call`, `apply`) — no `cljs$core$IFn$_invoke$arity$N` keys on `Object.prototype` (`light-cljs-1238`).
  - Inline `deftype`/`defrecord` and compiled `reify` site prototypes (`decorateType`): gain non-enumerable `ifn$LKEY` once per type/site prototype; `call` and `arity$N` are unchanged from `master`.
  - `specify!` targets, compiled `reify` instances, and `makeReify` values: **0** new own keys, identical `Object.getOwnPropertyNames` and `Object.keys`, identical shared `ifnPrototype.call`, and `1.000x` kept-value heap versus `master` (verified across all 5 `specify!` target kinds and `makeReify`).
- **Four rejected designs:** (1) Walking the prototype chain in `ifnMethods` with a `while` loop over `ifnValues` adds per-level `WeakMap` lookups on every `ifn?`/dispatch miss and hit; (2) adding a runtime `ifnShadow` flag plus `o$LKEY` owner stamps checked in `applyFixed`/`applySlow` (`d92ad134`) touched hot `apply` paths and stamped every arity slot; (3) eliminating `ifnShadow` via extension-time `null` shadow writes and a `WeakMap`/`WeakRef` descendant registry (`49bd42c5`) scanned all 22 arity slots on every override and mutated existing instances after construction; (4) keeping the registry prototype-only (`9fab0818`/`400f07ec`, parked after five reviews) still left `specify!` on instances of extended classes `~3x` slower (scanning 22 arities and writing `null` shadow fields onto existing instances), gave every `reify`/`specify!` its own `call` closure (`+55%` heap per kept value), and made subclass extension `1.6`–`2.3x` slower. Guarding `extendType`'s own `arity$N` slots with `this.call === call` and storing `ifn$LKEY` on prototypes handles all extension orders, `specify!` in either order, re-extension on reload, and `Object.setPrototypeOf` with zero registry, zero `WeakRef`s, zero runtime flag, zero shadow writes, and zero per-instance cost on `specify!`/`reify`.
- **Documented limits (pinned in `tests/compiler/ifn_subclass_chain.rs` and `docs/compiler.md`):**
  1. Inline `deftype` and `defrecord` `IFn` definitions keep unguarded `arity$N` slots and shared `ifnPrototype.call`, so `specify!` dropping an arity on an instance of a multi-arity inline `deftype` still dispatches that dropped arity to the `deftype`'s slot under `apply` (same as `master`; classes/types extended via `extend-type` guard their slots and agree).
  2. `ifnMethods` checks `ifnValues.get(v)` and then reads `ifnValues.get(p) ?? p?.ifn$LKEY` on `p = Object.getPrototypeOf(v)`, so `specify!` on a prototype (such as `Var.prototype` or `Object.create(specified)`) continues to dispatch on direct instances, a value `Proxy`'s `get` trap is never invoked with `ifn$LKEY`, whereas an object whose *prototype* is a `Proxy` invokes that `Proxy`'s `get` trap without crashing (a wildcard `Proxy` prototype returning truthy values for arbitrary keys appears truthy to `ifn?`), and null-prototype objects (`Object.create(null)`) inherit no prototype `IFn` (including `Object.prototype`).
  3. Because `Object.prototype` omits `arity$N` (including `arity$21`), a 21-arity fixed `extend-type js/Object IFn` throws `Invalid arity: N` under `>20`-arg `apply` instead of packing arguments `21..N` into a 21st array argument (variadic `extend-type js/Object IFn` handles 21+ arguments normally), and direct JS `.apply` on a `Var` holding a non-variadic 21-arity `deftype` after a non-21-arity `extend-type js/Object IFn` falls through `varPrototype.call` rather than `arity$21` (ClojureScript `apply` unwraps the `Var` in `applySlow` and still packs).
  4. Re-extending a class with fewer `IFn` arities leaves the old guarded `arity$N` own property on the prototype, where it defers to the new `call` and throws `Invalid arity: N`.
- **Zero-deopt check (`bb benchmarks/post-construction-writes.bb --check-deopts --light target/bench/light-cljs-branch-4e5e87b0`):** `PASS: 0 field-constness deoptimizations across 9 fixed-site probes.`
- **Output sizes:**
  - Full runtime `OUT_DIR/js_runtime.js`: `895,930 -> 895,571` raw (**`-359 B`**), `216,070 -> 216,172` `gzip -9 -n` (`+102 B`).
  - Size ratchet (`size_ratchet::emitted_sizes_stay_under_their_ceilings`, all 63 fixtures compared directly against `master` `a9ff9116f`, zero ceilings raised, `23/23` `size_ratchet::` tests pass):
    - `none`: **0 of 63 grow raw**, `0/63` unchanged, `63/63` shrink **`-339 B`** raw.
    - `prepare`: **0 of 63 grow raw**, `0/63` unchanged, `63/63` shrink **`-339 B`** raw.
    - `advanced`: **0 of 63 grow raw**, `42/63` unchanged (`0 B`), `21/63` shrink **`-268 B` to `-6 B`** raw.

### Known costs

Targeted fixes in `5bee6f3cf` eliminated the earlier `host-var-vec-2` / `host-var-list-2` regression (`extendType` now installs `call = variadic` directly for variadic-only extensions, matching `master`: `apply-bench.bb` `host-var-vec-2` moved from `1.109x`/`1.146x` non-overlapping slower at `advanced` to `1.003x`/`1.012x`/`0.993x`, and `host-var-list-2` moved from `1.158x`/`1.191x` to `1.008x`/`1.015x`/`0.983x`, all overlapping) and removed per-`specify!` temporary array and object allocations in `markSeqSlot` (`indexOf`/`slice` restored) and `installMethods` (`if (call !== variadic)` guards variadic metadata writes). Commit `4e5e87b0f` preserved prototype `specify!` lookup (`(specify! (.-prototype Var) IFn ...)`, `(specify! (.-prototype Sub) IFn ...)`, and `(js/Object.create (specify! #js {} IFn ...))`) via pure nullish coalescing (`ifnValues.get(v) ?? ifnValues.get(v = Object.getPrototypeOf(v)) ?? v?.ifn$LKEY`) while guarding the own `ifn$LKEY` update with `oldCalls && Object.hasOwn(value, "ifn$LKEY")` so fresh `specify!` and `makeReify` creation pay zero `Object.hasOwn` cost (`0.986`–`1.028x` across all 20k/200k Node probes, `0.998`–`1.005x` on `makeReify`, `1.000x` kept heap). Across all four 11-round suites on `4e5e87b0f`, `ifn-subclass-cost.bb` has `0/510` non-overlapping slower (`6/510` non-overlapping faster), `apply-bench.bb` has `0/486` non-overlapping slower, `var-call-cost.bb` has `0/150` non-overlapping slower (`0` all-3-slower `>= 1.03x`), and `host-ifn-arity-cost.bb` has `1/66` non-overlapping slower (`6/66` non-overlapping faster). Every row that remains slower outside spread or consistently slower in all three orders at `>= 1.03x` across all four suites and probes is reported below:

1. **Five or more distinct `extend-type` host classes calling `apply` in one program (`Guard-cost Probe 3`, non-overlapping slower on `3/36` rows at `advanced` plus `1/36` overlapping at `1.121x`):**
   - **Numbers:** In `benchmarks/ifn-subclass-cost.bb --guard-probes` Probe 3 (`C1..C6` each extended with 1-arity `IFn` calling `(apply b [1])`, 11 alternated rounds): isolated `iso` is within spread (`0.992`–`1.028x` at `advanced`, `0.991`–`1.012x` at `none`); the first 1–4 classes in mixed order stay within spread (`0.964`–`1.079x` overlapping at `advanced`, `0.986`–`1.003x` at `none`); the 5th and 6th classes hitting `apply` in the same process are slower at `advanced` — `c5-apply` `mix-fwd` `31.83 (30.90-32.99) -> 36.24 (34.41-37.92)` (**`1.138x` non-overlapping**, `+4.4 ns`), `c6-apply` `mix-fwd` `30.86 (29.86-32.37) -> 34.52 (33.61-36.99)` (**`1.119x` non-overlapping**, `+3.7 ns`), `c1-apply` `mix-rev` `30.75 (29.30-33.24) -> 34.58 (33.25-35.82)` (**`1.124x` non-overlapping**, `+3.8 ns`), and `c2-apply` `mix-rev` `32.15 (30.76-38.50) -> 36.04 (34.56-36.52)` (**`1.121x`**, `+3.9 ns`, overlapping due to one `38.50 ns` baseline outlier) — and overlapping slower at `none` (`1.038`–`1.059x`, `+5.2` to `+7.9 ns`). In `ifn-subclass-cost.bb` (`reify-array` and `on` groups, where `OverBox`, `SingleBox`, `TrigSub`, `TrigBase` are extended in one program), `apply-jsclass-list` (`reify-array` `advanced`: `1.003x/1.019x/1.036x`) and `apply-jssub-list` (`on` `advanced`: `1.035x/1.007x/1.010x`, comparing `SubOverBox` on branch against `OverBox` on `master`) show the smaller polymorphic guard delta (all overlapping).
   - **What it executes:** `apply` -> `applyFixed` -> `fn.cljs$core$IFn$_invoke$arity$N.call(fn, ...)` -> `extendType`'s guarded slot closure `function (...a) { return this.call === call ? m.call(this, this, ...a) : this.call(this, ...a); }`. Each extended prototype gets its own closure capturing `call` and `m`, but all closures come from one function expression and therefore share one V8 `SharedFunctionInfo`; `node --trace-deopt` confirms eager `wrong map` deoptimization on bytecode offset 3 (`this.call`) as distinct host class maps accumulate, transitioning from polymorphic (1–4 classes) to megamorphic at 5+ classes (on top of `master`'s own `+10`–`+12 ns` megamorphic jump in `apply`/`applyFixed`). A prototype closure flag cannot replace reading `this.call` without breaking `specify!` overrides on individual instances or `Object.setPrototypeOf` reparenting after two unrelated `extend-type` calls.
   - **Who pays and trade-off:** Only programs that `extend-type` 5+ distinct JS host classes with `IFn` and dispatch through `apply` (at `0`–`20` arguments) across instances of 5+ of them in one process pay `+3.7`–`+4.4 ns/call` at `advanced`. Programs with `0`–`4` extended host classes calling `apply` stay within spread (Probe 1A/1B: `0/120` `apply` rows slower outside spread), while direct calls `(inst ...)` on extended host classes and their subclasses are **faster by `4.5`–`6.5 ns/call`** (`0.510`–`0.661x` at `advanced`, `30/30` non-overlapping faster across Probes 1A/1B; `0.821`–`0.877x` at `none`, `30/30` non-overlapping faster; `host-ifn-over-jsclass` `0.546`–`0.601x` at `advanced`, `6/6` non-overlapping faster), and direct calls on `deftype`/`defrecord`/`reify` `IFn` values stay at `master` parity (`0.970`–`1.052x` overlapping at `advanced`).
2. **Polymorphic `-invoke` dispatch across 5+ non-`ifn$LKEY` host prototypes (`host-ifn-arity-cost.bb` `host-ifn-over-number-var`, non-overlapping slower on `1/66` rows at `advanced`):**
   - **Numbers:** In `host-ifn-arity-cost.bb` at `advanced`, `host-ifn-over-number-var` is `0.979x` (`84.75 -> 82.96 ns`) in `iso` and `1.003x` (`84.62 -> 84.87 ns`, overlapping) in `mix-rev`, and non-overlapping slower in `mix-fwd` — `107.3 (105.9-108.4) -> 121.4 (117.5-144.3)` (**`1.131x`**, `+14.1 ns`) — while at `none` it is `0.997x / 0.985x / 0.998x`. The three overlapping all-3-orders-slower `>= 1.03x` rows in `host-ifn-arity-cost.bb` at `advanced` execute the same path: `host-ifn-single-array` (`1.066x/1.016x/1.021x`, `+0.67`–`+2.58 ns`), `host-ifn-single-default` (`1.021x/1.008x/1.052x`, `+0.39`–`+2.87 ns`), and `host-ifn-over-string` (`1.008x/1.082x/1.008x`, `+0.35`–`+3.89 ns`).
   - **What it executes:** `(-invoke x ...)` on native-extended host types (`array`, `default`, `string`, `number`) runs `extendedMethod` -> `satisfies(IFn, x)` -> `builtinCoreImplementation(IFn, x)` -> `ifnValue(x)` -> `ifnMethods(x)`. To preserve `specify!` on prototypes (`Var.prototype`, `Sub.prototype`, `Object.create(specified)`), `ifnMethods` executes `ifnValues.get(v) ?? ifnValues.get(v = Object.getPrototypeOf(v)) ?? v?.ifn$LKEY`, adding one trailing `v?.ifn$LKEY` load after `master`'s two `WeakMap.get` misses. On 1–4 distinct prototype maps this adds `+0.4`–`+3.9 ns` overlapping (and `ifn-miss-obj`/`ifn-miss-num`/`ifn-miss-cls` in `ifn-subclass-cost.bb` stay `0.988`–`1.026x` overlapping); when the 5th distinct prototype (`Number.prototype` after `Array`, `Object`, `SingleBox`, `String` prototypes in `mix-fwd`) reaches `v?.ifn$LKEY`, that property load transitions to megamorphic (`+14.1 ns`). (In `5bee6f3cf`, where `ifnMethods` omitted the second `WeakMap.get`, all four rows were `0.90`–`1.00x` faster, but `(specify! (.-prototype Var) IFn ...)` failed `direct_var_calls`.)
   - **Who pays:** Programs calling `(-invoke x ...)` on native host types (`number`, `string`, `array`, `default`) extended via `extend-type`, especially when 5+ distinct non-`ifn$LKEY` prototype shapes hit `ifnMethods` in one process (`+14.1 ns` on a `107 ns` native `-invoke` call).
3. **Hot-loop variadic `specify!` creation in a large mixed program (`apply-bench.bb` `specify-create`, overlapping slower in mixed orders, `0/486` non-overlapping):**
   - **Numbers:** In the full 81-case `apply-bench.bb` run (`0/486` non-overlapping slower), `specify-create` at `advanced` is faster in isolated mode (`1917 -> 1898 ns`, `0.990x`) and overlapping slower in mixed orders (`mix-fwd` `1749 (1648-1952) -> 1941 (1864-2101)`, `1.110x`, `+192 ns`; `mix-rev` `1705 (1689-1874) -> 1865 (1805-2066)`, `1.094x`, `+160 ns`); at `none` it is overlapping slower across orders (`iso` `1777 -> 1815 ns`, `1.021x`; `mix-fwd` `1781 -> 1963 ns`, `1.102x`; `mix-rev` `1867 -> 1985 ns`, `1.063x`). In the focused 3-case `--only specify-create,host-var-vec-2,host-var-list-2` run (no `decorateType` in the mixed program, load `2.88`, `2.88 -> 3.37`, `0/18` non-overlapping slower), `specify-create` is `1.003x / 1.024x / 0.968x` at `advanced` (`1.023x / 1.053x / 1.142x` overlapping at `none`), matching the `master`-vs-`master` control (`a9ff9116f` vs. `a9ff9116f`, load `2.85`, `2.86 -> 3.12`, `0/18` non-overlapping slower: `advanced` `1.021x / 1.010x / 1.019x`, `none` `1.043x / 1.059x / 1.025x`). In `ifn-subclass-cost.bb` `create` group, `specify-ext-class` is overlapping all-3-slower (`none`: `1.001x/1.030x/1.047x`; `advanced`: `1.012x/1.035x/1.014x`) while all other `specify-*` and `reify-ifn-create` rows are `0.924`–`1.034x` (mixed-sign), and all 12 full-runtime Node `specify-*` probes (20k and 200k) stay `0.986`–`1.028x` with `1.000x` kept heap.
   - **What it executes:** `extendInstance` -> `markCoreTarget` -> `installMethods(target, methods, onSlot)` (passing `ext = undefined`) -> `markSeqSlot` -> `ifnInvokeEntry(method, undefined)`. Because the 81-case mixed program calls `installMethods` with three shapes for `ext` (`1` from `decorateType`, a callback from `extendType`, `undefined` from `specify!`) and `ifnInvokeEntry` with two shapes for `make` (`function` vs. `undefined`), V8 compiles a less specialized `installMethods`/`ifnInvokeEntry` in that full mix (`+160`–`+192 ns` on a `~1,750 ns` creation).
   - **Who pays:** Only programs constructing variadic `specify!` objects in a tight loop inside the same process as both `deftype`/`defrecord`/`reify` and `extend-type` `IFn` (~`+0.16`–`0.19 µs` per `specify!` object).
4. **One-time prototype extension setup (`Full-runtime Node probes` `extend-subs` and `extend-parent-after`):**
   - **Numbers:** `extend-subs-2k` `7.67 -> 8.51 ms` (`1.108x`), `extend-subs-20k` `77.28 -> 87.56 ms` (`1.133x`, linear `10.29x` scaling); `extend-parent-after-2k` `0.13 -> 0.13 ms` (`1.001x`), `extend-parent-after-20k` `1.04 -> 1.29 ms` (`1.243x`).
   - **What it executes:** `extendType` -> `installMethods` defines one extra non-enumerable `ifn$LKEY` own property and builds the per-prototype `call` + guard factory once per `extend-type` call (and on `extend-parent-after-20k`, V8 invalidates prototype cells across 20,000 live subclasses).
   - **Who pays:** Paid strictly once per `extend-type` declaration (`+~0.5 µs` per extended class); never paid per instance or per call.
5. **Remaining overlapping all-3-orders-slower `>= 1.03x` rows (unreserved load variance, `0` non-overlapping):**
   - `ifn-subclass-cost.bb`: `off` `advanced` `metafn-call` (`1.004x/1.046x/1.048x`, `+0.02`–`+0.25 ns/call`; `none` is `1.016x/1.040x/0.966x` mixed-sign).
   - `apply-bench.bb`: `none` `var-fix-lazy-3` (`1.040x/1.003x/1.005x`, untouched `apply`/`Var` path; `advanced` is `1.014x/1.003x/0.995x`).
   - `var-call-cost.bb`: `0` rows all-3-slower `>= 1.03x` (`0/150` non-overlapping slower).

### Size ratchet — all 63 fixtures (`master` `a9ff9116f` vs. `4e5e87b0f`)

| Fixture | `none` bytes (delta) | `prepare` bytes (delta) | `advanced` bytes (delta) | Ceilings (`none`/`prep`/`adv`) |
|---|---:|---:|---:|---:|
| `console-log-sum` | 907,336 -> 906,997 (-339) | 907,336 -> 906,997 (-339) | 151 (0) | 912,000 / 912,000 / 200 |
| `println-hi` | 907,223 -> 906,884 (-339) | 907,223 -> 906,884 (-339) | 6,082 (0) | 912,000 / 912,000 / 6,200 |
| `vector-printed` | 907,248 -> 906,909 (-339) | 907,248 -> 906,909 (-339) | 14,712 (0) | 912,000 / 912,000 / 14,900 |
| `map-printed` | 907,251 -> 906,912 (-339) | 907,251 -> 906,912 (-339) | 23,521 (0) | 912,000 / 912,000 / 23,700 |
| `seq-pipeline` | 907,567 -> 907,228 (-339) | 907,567 -> 907,228 (-339) | 52,048 (0) | 912,000 / 912,000 / 52,300 |
| `add` | 907,176 -> 906,837 (-339) | 907,176 -> 906,837 (-339) | 19 (0) | 912,000 / 912,000 / 100 |
| `rest-fn` | 907,504 -> 907,165 (-339) | 907,504 -> 907,165 (-339) | 18,425 (0) | 912,000 / 912,000 / 18,600 |
| `keyword-case` | 907,788 -> 907,449 (-339) | 907,788 -> 907,449 (-339) | 4,874 (0) | 912,000 / 912,000 / 5,000 |
| `record-protocol` | 908,085 -> 907,746 (-339) | 908,085 -> 907,746 (-339) | 6,456 -> 6,436 (-20) | 912,000 / 912,000 / 7,100 |
| `pure-defs` | 908,576 -> 908,237 (-339) | 908,498 -> 908,159 (-339) | 6,387 -> 6,367 (-20) | 913,000 / 913,000 / 7,000 |
| `keyword-lookups` | 908,250 -> 907,911 (-339) | 908,250 -> 907,911 (-339) | 68,190 (0) | 913,000 / 913,000 / 68,600 |
| `constant-literals` | 908,057 -> 907,718 (-339) | 908,057 -> 907,718 (-339) | 46,848 (0) | 912,000 / 912,000 / 47,200 |
| `constant-lookups` | 908,420 -> 908,081 (-339) | 908,420 -> 908,081 (-339) | 5,325 (0) | 913,000 / 913,000 / 5,400 |
| `three-records` | 910,094 -> 909,755 (-339) | 910,094 -> 909,755 (-339) | 6,449 -> 6,429 (-20) | 914,000 / 914,000 / 7,100 |
| `eight-records` | 918,211 -> 917,872 (-339) | 918,211 -> 917,872 (-339) | 49,317 -> 49,299 (-18) | 923,000 / 923,000 / 50,000 |
| `constant-keys` | 908,268 -> 907,929 (-339) | 908,268 -> 907,929 (-339) | 88,767 (0) | 913,000 / 913,000 / 89,300 |
| `event-maps` | 907,790 -> 907,451 (-339) | 907,790 -> 907,451 (-339) | 66,147 (0) | 912,000 / 912,000 / 66,500 |
| `vector-only` | 907,375 -> 907,036 (-339) | 907,375 -> 907,036 (-339) | 7,488 (0) | 912,000 / 912,000 / 7,600 |
| `keyword-only` | 907,343 -> 907,004 (-339) | 907,343 -> 907,004 (-339) | 4,807 (0) | 912,000 / 912,000 / 4,900 |
| `map-only` | 907,381 -> 907,042 (-339) | 907,381 -> 907,042 (-339) | 16,561 (0) | 912,000 / 912,000 / 16,700 |
| `atom-str` | 907,391 -> 907,052 (-339) | 907,391 -> 907,052 (-339) | 5,679 (0) | 912,000 / 912,000 / 5,800 |
| `set-only` | 907,412 -> 907,073 (-339) | 907,412 -> 907,073 (-339) | 9,620 (0) | 912,000 / 912,000 / 9,700 |
| `mapv-count` | 907,403 -> 907,064 (-339) | 907,403 -> 907,064 (-339) | 68,059 (0) | 912,000 / 912,000 / 68,600 |
| `raw-js` | 908,130 -> 907,791 (-339) | 908,130 -> 907,791 (-339) | 26 (0) | 912,000 / 912,000 / 100 |
| `multi-arity` | 909,944 -> 909,605 (-339) | 909,944 -> 909,605 (-339) | 312 (0) | 914,000 / 914,000 / 400 |
| `closed-params` | 909,630 -> 909,291 (-339) | 909,630 -> 909,291 (-339) | 18,594 -> 18,574 (-20) | 914,000 / 914,000 / 19,300 |
| `debug-logging` | 908,389 -> 908,050 (-339) | 908,389 -> 908,050 (-339) | 31 (0) | 913,000 / 913,000 / 100 |
| `local-arities` | 910,402 -> 910,063 (-339) | 910,402 -> 910,063 (-339) | 486 (0) | 915,000 / 915,000 / 500 |
| `callbacks` | 909,076 -> 908,737 (-339) | 909,076 -> 908,737 (-339) | 70,742 -> 70,724 (-18) | 913,000 / 913,000 / 71,400 |
| `protocol-params` | 910,353 -> 910,014 (-339) | 910,353 -> 910,014 (-339) | 80,091 -> 80,072 (-19) | 915,000 / 915,000 / 80,800 |
| `defmulti` | 907,901 -> 907,562 (-339) | 907,901 -> 907,562 (-339) | 20,464 (0) | 912,000 / 912,000 / 20,600 |
| `extended-classes` | 908,502 -> 908,163 (-339) | 908,502 -> 908,163 (-339) | 69,605 (0) | 913,000 / 913,000 / 71,000 |
| `features` | 926,144 -> 925,805 (-339) | 926,144 -> 925,805 (-339) | 149,494 (0) | 930,000 / 930,000 / 151,000 |
| `features-direct` | 925,335 -> 924,996 (-339) | 925,335 -> 924,996 (-339) | 149,104 (0) | 930,000 / 930,000 / 150,000 |
| `loadable-site` | 908,446 -> 908,107 (-339) | 908,316 -> 907,977 (-339) | 905 (0) | 913,000 / 913,000 / 1,000 |
| `direct-site` | 907,878 -> 907,539 (-339) | 907,878 -> 907,539 (-339) | 272 (0) | 912,000 / 912,000 / 300 |
| `cljs-test-require` | 998,903 -> 998,564 (-339) | 940,680 -> 940,341 (-339) | 165 (0) | 1,003,000 / 945,000 / 200 |
| `cljs-test-one` | 1,002,395 -> 1,002,056 (-339) | 959,431 -> 959,092 (-339) | 160,191 -> 160,185 (-6) | 1,007,000 / 964,000 / 160,900 |
| `cljs-pprint-only` | 1,382,889 -> 1,382,550 (-339) | 1,382,889 -> 1,382,550 (-339) | 197,062 -> 196,798 (-264) | 1,394,000 / 1,394,000 / 197,900 |
| `cljs-pprint-format` | 1,382,494 -> 1,382,155 (-339) | 1,382,494 -> 1,382,155 (-339) | 254,329 -> 254,065 (-264) | 1,394,000 / 1,394,000 / 255,300 |
| `cljs-math-basic` | 952,242 -> 951,903 (-339) | 914,397 -> 914,058 (-339) | 28,356 (0) | 957,000 / 919,000 / 29,000 |
| `cljs-math-require` | 952,098 -> 951,759 (-339) | 912,203 -> 911,864 (-339) | 156 (0) | 956,000 / 917,000 / 200 |
| `clojure-core-protocols` | 909,547 -> 909,208 (-339) | 909,547 -> 909,208 (-339) | 68,727 -> 68,708 (-19) | 914,000 / 914,000 / 69,600 |
| `clojure-datafy` | 911,717 -> 911,378 (-339) | 911,717 -> 911,378 (-339) | 84,285 -> 84,044 (-241) | 916,000 / 916,000 / 85,000 |
| `clojure-datafy-require` | 911,435 -> 911,096 (-339) | 910,835 -> 910,496 (-339) | 159 (0) | 916,000 / 915,000 / 200 |
| `clojure-zip` | 927,402 -> 927,063 (-339) | 914,459 -> 914,120 (-339) | 103,545 (0) | 932,000 / 919,000 / 104,500 |
| `clojure-data` | 948,150 -> 947,811 (-339) | 930,085 -> 929,746 (-339) | 132,162 -> 131,921 (-241) | 952,000 / 934,000 / 133,000 |
| `std-all-five` | 1,018,987 -> 1,018,648 (-339) | 949,408 -> 949,069 (-339) | 154,564 -> 154,296 (-268) | 1,023,000 / 954,000 / 155,700 |
| `seq-to-map-destructuring` | 908,502 -> 908,163 (-339) | 908,502 -> 908,163 (-339) | 57,527 (0) | 913,000 / 913,000 / 58,000 |
| `record-dissoc-with-into` | 909,887 -> 909,548 (-339) | 909,887 -> 909,548 (-339) | 127,817 -> 127,801 (-16) | 914,000 / 914,000 / 128,900 |
| `var-extend-only` | 907,890 -> 907,551 (-339) | 907,890 -> 907,551 (-339) | 5,248 (0) | 912,000 / 912,000 / 5,400 |
| `vary-meta-as-value` | 907,759 -> 907,420 (-339) | 907,759 -> 907,420 (-339) | 68,219 -> 68,213 (-6) | 912,000 / 912,000 / 68,900 |
| `vary-meta-many-sites` | 909,565 -> 909,226 (-339) | 909,565 -> 909,226 (-339) | 74,198 -> 74,191 (-7) | 914,000 / 914,000 / 74,900 |
| `vary-meta-dead-assoc-fn` | 908,984 -> 908,645 (-339) | 908,984 -> 908,645 (-339) | 78,491 -> 78,484 (-7) | 913,000 / 913,000 / 79,300 |
| `implements-with-meta-both-branches` | 908,016 -> 907,677 (-339) | 908,016 -> 907,677 (-339) | 65,917 -> 65,662 (-255) | 912,000 / 912,000 / 66,500 |
| `implements-with-meta-fn-param` | 908,328 -> 907,989 (-339) | 908,328 -> 907,989 (-339) | 78,447 -> 78,206 (-241) | 913,000 / 913,000 / 79,000 |
| `remove-2arity-list` | 907,480 -> 907,141 (-339) | 907,480 -> 907,141 (-339) | 23,361 (0) | 912,000 / 912,000 / 23,600 |
| `filter-2arity-list` | 907,480 -> 907,141 (-339) | 907,480 -> 907,141 (-339) | 23,236 (0) | 912,000 / 912,000 / 23,400 |
| `filter-both-arities` | 907,668 -> 907,329 (-339) | 907,668 -> 907,329 (-339) | 67,993 (0) | 912,000 / 912,000 / 69,000 |
| `filter-1arity-only` | 907,541 -> 907,202 (-339) | 907,541 -> 907,202 (-339) | 67,191 (0) | 912,000 / 912,000 / 68,000 |
| `filter-as-value` | 907,632 -> 907,293 (-339) | 907,632 -> 907,293 (-339) | 75,519 (0) | 912,000 / 912,000 / 77,000 |
| `disj-with-meta-all-types` | 910,485 -> 910,146 (-339) | 910,485 -> 910,146 (-339) | 187,992 -> 187,979 (-13) | 914,000 / 914,000 / 189,100 |
| `literal-var-direct` | 908,110 -> 907,771 (-339) | 908,110 -> 907,771 (-339) | 196 (0) | 912,000 / 912,000 / 200 |

### Full-runtime Node creation, heap, and subclass probes (5 alternated rounds, unreserved load 6.59 -> 7.27)

| Probe | Base ms (min-max) | Branch ms (min-max) | Branch/Base |
|---|---:|---:|---:|
| `specify-no-ifn-20k` | `51.37 (49.59-52.32)` | `51.88 (48.23-52.69)` | 1.010x |
| `specify-no-ifn-200k` | `485.43 (478.84-501.12)` | `483.35 (476.68-495.00)` | 0.996x |
| `specify-ext-20k` | `51.16 (50.78-55.59)` | `51.39 (50.97-52.45)` | 1.005x |
| `specify-ext-200k` | `474.24 (473.09-485.29)` | `482.10 (473.23-495.62)` | 1.017x |
| `specify-sub-20k` | `52.29 (50.31-52.66)` | `51.54 (50.52-53.45)` | 0.986x |
| `specify-sub-200k` | `480.13 (478.50-486.81)` | `479.38 (473.76-494.42)` | 0.998x |
| `specify-deftype-20k` | `52.34 (50.47-52.66)` | `52.26 (50.78-53.22)` | 0.999x |
| `specify-deftype-200k` | `487.33 (483.48-525.24)` | `500.78 (493.56-506.47)` | 1.028x |
| `specify-record-20k` | `51.92 (51.09-52.45)` | `53.36 (51.85-53.44)` | 1.028x |
| `specify-record-200k` | `503.13 (494.02-509.25)` | `510.02 (500.25-517.53)` | 1.014x |
| `specify-plain-20k` | `51.44 (50.75-56.00)` | `52.04 (51.49-53.65)` | 1.012x |
| `specify-plain-200k` | `490.63 (477.29-501.49)` | `490.07 (488.36-518.09)` | 0.999x |
| `makeReify-50k` | `94.62 (92.43-97.65)` | `94.42 (93.01-98.18)` | 0.998x |
| `makeReify-200k` | `368.31 (363.01-376.76)` | `370.13 (366.25-380.97)` | 1.005x |
| `extend-subs-2k` | `7.67 (6.84-7.77)` | `8.51 (7.94-8.70)` | 1.108x |
| `extend-subs-20k` | `77.28 (74.54-78.25)` | `87.56 (85.53-89.34)` | 1.133x |
| `extend-parent-after-2k` | `0.13 (0.11-0.16)` | `0.13 (0.13-0.16)` | 1.001x |
| `extend-parent-after-20k` | `1.04 (1.01-1.16)` | `1.29 (1.27-1.31)` | 1.243x |

| Linearity check | Base scale | Branch scale | Expected |
|---|---:|---:|---:|
| specify-no-ifn 200k/20k | 9.45x | 9.32x | 10x |
| specify-ext 200k/20k | 9.27x | 9.38x | 10x |
| specify-sub 200k/20k | 9.18x | 9.30x | 10x |
| specify-deftype 200k/20k | 9.31x | 9.58x | 10x |
| specify-record 200k/20k | 9.69x | 9.56x | 10x |
| specify-plain 200k/20k | 9.54x | 9.42x | 10x |
| makeReify 200k/50k | 3.89x | 3.92x | 4x |
| extend-subs 20k/2k | 10.07x | 10.29x | 10x |

| Kept-value heap (100,000 values) | Base B/val (min-max) | Branch B/val (min-max) | Ratio | Own keys (base vs branch) | Shared `call` (base vs branch) |
|---|---:|---:|---:|---|---|
| `makeReify` | `740.0 (740.0-740.1)` | `740.0 (740.0-740.1)` | 1.000x | 4 vs 4 | true vs true |
| `specify-ext` | `748.2 (748.0-748.2)` | `748.0 (748.0-748.2)` | 1.000x | 5 vs 5 | true vs true |
| `specify-plain` | `780.2 (780.0-780.2)` | `780.0 (780.0-780.2)` | 1.000x | 5 vs 5 | true vs true |

### Guard-cost probes: direct call and `apply` at 0–4 arguments, and 6 extended host classes (`none` and `advanced`, 11 alternated rounds, unreserved)

Run command: `bb benchmarks/ifn-subclass-cost.bb --base target/bench/light-cljs-master-a9ff9116 --branch target/bench/light-cljs-branch-4e5e87b0 --guard-probes --rounds 11`.

#### Probe 1A: Single OverBox host instance (base OverBox vs branch OverBox) (11 rounds, unreserved load compile 7.27, run 6.93 -> 3.46; checksums 15/15)

##### Level `none`
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `call-0` | 400000 | `49.37 (46.63-52.13) -> 42.63 (39.48-45.38)` (0.863x faster) | `49.33 (46.98-51.27) -> 41.47 (39.85-46.31)` (0.841x faster) | `48.19 (47.24-53.46) -> 41.53 (40.18-45.38)` (0.862x faster) |
| `call-1` | 400000 | `50.35 (48.69-53.54) -> 42.13 (39.84-48.68)` (0.837x faster) | `50.68 (47.70-54.32) -> 44.18 (42.10-45.24)` (0.872x faster) | `49.51 (47.89-55.25) -> 41.93 (41.19-45.06)` (0.847x faster) |
| `call-2` | 400000 | `51.03 (49.37-57.20) -> 42.44 (41.30-43.82)` (0.832x faster) | `50.94 (48.33-55.45) -> 44.06 (41.71-45.82)` (0.865x faster) | `50.41 (48.47-54.93) -> 42.84 (40.82-47.05)` (0.850x faster) |
| `call-3` | 400000 | `51.19 (50.17-55.44) -> 43.56 (41.41-46.76)` (0.851x faster) | `50.56 (48.09-57.10) -> 44.32 (42.01-46.73)` (0.877x faster) | `50.15 (49.39-56.27) -> 43.69 (42.30-46.91)` (0.871x faster) |
| `call-4` | 400000 | `52.15 (49.61-55.75) -> 43.21 (42.00-44.24)` (0.828x faster) | `50.82 (49.03-55.75) -> 44.09 (41.25-46.25)` (0.867x faster) | `50.57 (48.65-54.72) -> 43.71 (42.68-47.83)` (0.864x faster) |
| `apply-vec-0` | 300000 | `99.33 (96.16-102.3) -> 99.70 (97.48-106.3)` (1.004x) | `97.78 (95.11-103.7) -> 99.33 (94.99-102.3)` (1.016x) | `106.7 (103.2-109.5) -> 107.4 (102.7-114.8)` (1.007x) |
| `apply-vec-1` | 300000 | `119.2 (113.6-125.9) -> 118.5 (117.0-125.1)` (0.994x) | `128.5 (121.3-133.6) -> 125.3 (123.0-128.6)` (0.975x) | `127.3 (122.0-131.4) -> 125.9 (122.9-133.3)` (0.989x) |
| `apply-vec-2` | 300000 | `126.5 (122.0-132.6) -> 129.2 (125.6-132.4)` (1.022x) | `134.4 (129.8-141.7) -> 135.0 (130.3-141.6)` (1.004x) | `136.7 (130.6-141.7) -> 137.4 (134.4-142.5)` (1.005x) |
| `apply-vec-3` | 300000 | `136.7 (133.6-142.7) -> 138.3 (135.2-142.9)` (1.012x) | `144.1 (134.6-146.7) -> 144.8 (139.4-148.8)` (1.005x) | `144.8 (142.5-152.9) -> 144.3 (143.0-153.6)` (0.997x) |
| `apply-vec-4` | 300000 | `142.0 (138.4-149.0) -> 143.0 (139.0-145.7)` (1.007x) | `147.0 (143.5-152.8) -> 148.1 (142.7-155.7)` (1.008x) | `154.5 (150.6-162.2) -> 156.7 (152.8-162.8)` (1.014x) |
| `apply-list-0` | 300000 | `98.60 (95.97-111.4) -> 101.5 (94.70-106.0)` (1.029x) | `108.0 (103.1-114.9) -> 107.7 (106.3-110.9)` (0.997x) | `105.0 (101.1-109.1) -> 106.4 (103.4-111.7)` (1.013x) |
| `apply-list-1` | 300000 | `116.3 (111.4-121.6) -> 116.2 (113.4-124.7)` (0.999x) | `127.2 (121.8-130.3) -> 125.9 (123.8-128.6)` (0.989x) | `120.4 (116.9-123.0) -> 120.6 (117.9-128.4)` (1.001x) |
| `apply-list-2` | 300000 | `118.6 (115.3-123.8) -> 119.7 (117.9-128.3)` (1.009x) | `133.2 (128.8-139.0) -> 135.5 (130.3-139.6)` (1.017x) | `124.8 (121.0-128.6) -> 124.4 (121.4-132.3)` (0.997x) |
| `apply-list-3` | 300000 | `123.9 (120.6-128.7) -> 125.2 (122.0-133.0)` (1.010x) | `138.3 (137.1-146.4) -> 140.1 (136.7-147.6)` (1.013x) | `131.7 (125.2-133.4) -> 131.3 (126.1-136.9)` (0.997x) |
| `apply-list-4` | 300000 | `128.6 (124.8-135.7) -> 127.7 (123.1-135.4)` (0.993x) | `145.1 (141.3-147.5) -> 148.3 (142.2-154.2)` (1.022x) | `127.9 (124.5-133.3) -> 130.1 (126.5-135.8)` (1.017x) |

##### Level `advanced`
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `call-0` | 400000 | `12.98 (12.17-13.67) -> 6.62 (6.27-6.69)` (0.510x faster) | `12.57 (12.25-13.94) -> 6.81 (6.65-7.23)` (0.542x faster) | `13.42 (12.66-13.86) -> 7.68 (7.62-9.03)` (0.572x faster) |
| `call-1` | 400000 | `13.01 (12.49-13.87) -> 7.22 (6.77-7.74)` (0.555x faster) | `13.94 (13.22-14.60) -> 8.32 (7.65-9.03)` (0.597x faster) | `13.82 (13.13-14.36) -> 8.07 (7.68-9.23)` (0.584x faster) |
| `call-2` | 400000 | `13.42 (12.63-14.43) -> 7.35 (6.67-7.62)` (0.547x faster) | `14.01 (13.19-14.69) -> 8.45 (8.17-8.96)` (0.603x faster) | `13.41 (12.77-14.43) -> 8.41 (8.11-9.23)` (0.627x faster) |
| `call-3` | 400000 | `13.36 (13.04-14.59) -> 7.54 (6.83-8.12)` (0.564x faster) | `14.02 (13.29-14.85) -> 8.66 (8.38-9.36)` (0.618x faster) | `13.80 (13.13-14.46) -> 8.51 (8.28-9.06)` (0.616x faster) |
| `call-4` | 400000 | `13.56 (12.73-14.57) -> 7.66 (7.28-8.21)` (0.565x faster) | `14.23 (13.21-14.98) -> 8.88 (8.47-9.54)` (0.624x faster) | `13.62 (12.70-14.05) -> 8.82 (8.60-9.56)` (0.648x faster) |
| `apply-vec-0` | 300000 | `21.03 (20.24-23.13) -> 21.61 (20.02-24.17)` (1.027x) | `21.38 (20.29-22.46) -> 20.61 (19.61-21.65)` (0.964x) | `20.04 (19.23-21.08) -> 20.37 (19.39-22.63)` (1.017x) |
| `apply-vec-1` | 300000 | `19.84 (18.72-20.84) -> 20.04 (18.89-20.65)` (1.010x) | `17.94 (17.01-19.03) -> 18.03 (17.42-18.99)` (1.005x) | `16.65 (15.88-17.74) -> 16.37 (15.61-17.00)` (0.984x) |
| `apply-vec-2` | 300000 | `20.43 (19.18-22.24) -> 21.18 (19.12-22.74)` (1.037x) | `19.54 (18.60-21.91) -> 19.21 (18.72-20.12)` (0.983x) | `21.14 (20.64-22.59) -> 21.96 (20.76-23.19)` (1.039x) |
| `apply-vec-3` | 300000 | `20.37 (19.69-22.26) -> 20.67 (19.73-21.57)` (1.015x) | `20.70 (19.34-21.92) -> 20.33 (19.47-21.53)` (0.982x) | `21.82 (21.04-22.57) -> 21.53 (20.92-22.42)` (0.987x) |
| `apply-vec-4` | 300000 | `21.40 (20.50-22.26) -> 21.23 (20.39-22.10)` (0.992x) | `22.45 (20.98-23.33) -> 21.99 (21.28-23.23)` (0.980x) | `24.57 (24.33-25.28) -> 24.90 (23.18-26.21)` (1.013x) |
| `apply-list-0` | 300000 | `52.75 (51.18-55.80) -> 53.29 (50.86-55.37)` (1.010x) | `55.75 (53.55-58.69) -> 55.16 (53.32-57.86)` (0.989x) | `62.08 (59.61-64.79) -> 63.36 (61.86-66.32)` (1.021x) |
| `apply-list-1` | 300000 | `13.92 (13.42-14.86) -> 14.26 (13.63-15.49)` (1.025x) | `14.57 (13.56-15.10) -> 14.29 (13.73-14.74)` (0.981x) | `11.71 (11.42-12.24) -> 12.15 (11.38-13.02)` (1.038x) |
| `apply-list-2` | 300000 | `15.81 (15.10-16.79) -> 15.80 (14.96-17.86)` (0.999x) | `18.24 (17.27-21.57) -> 17.67 (17.15-18.31)` (0.968x) | `13.03 (12.51-13.72) -> 13.00 (12.56-13.76)` (0.997x) |
| `apply-list-3` | 300000 | `17.58 (16.68-18.36) -> 17.41 (16.76-18.00)` (0.991x) | `17.77 (16.86-18.58) -> 17.04 (16.55-17.96)` (0.959x) | `18.09 (17.36-18.96) -> 18.25 (17.45-19.26)` (1.009x) |
| `apply-list-4` | 300000 | `95.00 (90.40-96.62) -> 92.30 (90.62-97.49)` (0.972x) | `109.2 (102.6-115.7) -> 106.0 (103.7-110.0)` (0.970x) | `93.33 (90.55-97.00) -> 92.35 (90.87-96.41)` (0.990x) |

#### Probe 1B: Subclass instance vs master host instance (base OverBox vs branch Sub) (11 rounds, unreserved load compile 3.46, run 3.46 -> 3.00; checksums 15/15)

##### Level `none`
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `call-0` | 400000 | `50.48 (47.24-53.58) -> 41.43 (39.65-44.28)` (0.821x faster) | `49.09 (47.17-51.94) -> 42.30 (40.74-42.94)` (0.862x faster) | `49.63 (46.95-52.44) -> 41.35 (39.74-44.31)` (0.833x faster) |
| `call-1` | 400000 | `50.04 (48.17-53.09) -> 42.03 (40.02-45.69)` (0.840x faster) | `50.33 (48.91-55.62) -> 42.31 (41.42-45.79)` (0.841x faster) | `51.13 (48.02-54.89) -> 42.99 (40.60-46.00)` (0.841x faster) |
| `call-2` | 400000 | `50.44 (48.22-54.22) -> 42.52 (40.19-45.99)` (0.843x faster) | `50.59 (49.52-55.92) -> 43.14 (41.56-46.40)` (0.853x faster) | `51.66 (48.31-55.22) -> 43.16 (41.48-45.06)` (0.836x faster) |
| `call-3` | 400000 | `50.67 (49.11-54.27) -> 43.12 (40.92-44.79)` (0.851x faster) | `51.06 (49.45-58.30) -> 43.43 (41.70-46.26)` (0.850x faster) | `51.62 (48.55-55.97) -> 44.04 (40.89-45.80)` (0.853x faster) |
| `call-4` | 400000 | `52.79 (48.41-54.15) -> 43.60 (42.86-45.20)` (0.826x faster) | `50.98 (49.43-57.73) -> 44.16 (42.55-46.98)` (0.866x faster) | `51.64 (49.12-54.86) -> 44.11 (42.45-47.25)` (0.854x faster) |
| `apply-vec-0` | 300000 | `99.05 (94.57-106.3) -> 100.6 (94.98-103.6)` (1.016x) | `100.1 (94.38-103.5) -> 98.75 (96.67-106.1)` (0.987x) | `107.8 (102.0-112.7) -> 107.3 (101.7-113.0)` (0.995x) |
| `apply-vec-1` | 300000 | `117.7 (114.9-127.2) -> 117.4 (112.5-124.9)` (0.997x) | `126.1 (117.8-134.4) -> 125.5 (119.4-131.9)` (0.995x) | `127.6 (122.0-134.1) -> 126.3 (119.8-130.2)` (0.990x) |
| `apply-vec-2` | 300000 | `129.0 (123.6-132.3) -> 127.8 (125.4-140.3)` (0.990x) | `133.4 (127.2-140.5) -> 131.5 (125.9-142.2)` (0.985x) | `137.5 (136.5-142.6) -> 137.6 (128.6-144.1)` (1.001x) |
| `apply-vec-3` | 300000 | `138.7 (129.5-143.0) -> 138.8 (132.7-146.0)` (1.001x) | `141.2 (134.2-152.1) -> 139.2 (136.3-148.1)` (0.986x) | `147.7 (142.4-152.5) -> 147.6 (143.0-154.1)` (0.999x) |
| `apply-vec-4` | 300000 | `142.3 (138.0-151.9) -> 141.6 (137.0-152.6)` (0.995x) | `147.1 (142.6-154.6) -> 147.6 (141.0-158.5)` (1.004x) | `154.8 (149.7-163.1) -> 152.5 (145.2-162.5)` (0.985x) |
| `apply-list-0` | 300000 | `96.81 (93.12-105.9) -> 99.23 (96.53-107.9)` (1.025x) | `107.8 (102.0-116.6) -> 110.1 (103.4-115.2)` (1.021x) | `108.4 (102.5-128.9) -> 105.0 (101.7-106.7)` (0.969x) |
| `apply-list-1` | 300000 | `116.0 (111.3-121.2) -> 119.4 (113.4-124.3)` (1.029x) | `126.1 (120.8-136.4) -> 127.6 (119.4-130.6)` (1.011x) | `121.6 (114.8-125.7) -> 119.6 (113.0-123.1)` (0.983x) |
| `apply-list-2` | 300000 | `121.8 (116.8-127.9) -> 123.5 (114.8-131.9)` (1.014x) | `134.8 (128.2-142.4) -> 133.6 (128.3-138.8)` (0.991x) | `126.3 (120.3-129.7) -> 125.2 (117.5-129.9)` (0.991x) |
| `apply-list-3` | 300000 | `124.1 (118.7-134.0) -> 124.9 (117.9-127.8)` (1.006x) | `142.4 (136.7-147.2) -> 143.5 (135.7-145.9)` (1.007x) | `129.8 (124.3-135.4) -> 132.1 (127.3-138.8)` (1.018x) |
| `apply-list-4` | 300000 | `126.1 (122.0-133.9) -> 127.0 (121.7-131.7)` (1.007x) | `149.4 (141.4-156.4) -> 149.0 (142.8-153.5)` (0.997x) | `127.2 (123.1-136.8) -> 127.6 (122.2-130.6)` (1.004x) |

##### Level `advanced`
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `call-0` | 400000 | `13.10 (12.28-13.89) -> 6.68 (5.86-7.16)` (0.510x faster) | `12.96 (12.24-14.02) -> 7.02 (6.67-7.23)` (0.542x faster) | `13.37 (12.68-13.80) -> 7.60 (7.50-8.04)` (0.569x faster) |
| `call-1` | 400000 | `13.26 (12.67-14.86) -> 7.28 (6.77-7.53)` (0.549x faster) | `13.82 (13.14-15.23) -> 8.19 (7.60-8.65)` (0.592x faster) | `13.59 (12.81-14.32) -> 8.14 (7.76-8.46)` (0.599x faster) |
| `call-2` | 400000 | `13.50 (12.81-13.91) -> 7.05 (6.59-7.87)` (0.522x faster) | `13.74 (13.07-14.60) -> 8.27 (7.94-8.77)` (0.602x faster) | `13.33 (13.06-14.45) -> 8.31 (7.89-8.90)` (0.623x faster) |
| `call-3` | 400000 | `13.67 (12.90-14.53) -> 7.39 (6.99-7.79)` (0.541x faster) | `14.14 (13.23-14.86) -> 8.79 (8.27-9.17)` (0.621x faster) | `13.63 (13.27-14.35) -> 8.55 (8.18-9.08)` (0.628x faster) |
| `call-4` | 400000 | `13.33 (12.81-13.50) -> 7.76 (7.26-8.15)` (0.582x faster) | `14.12 (13.32-14.50) -> 8.95 (8.28-9.42)` (0.634x faster) | `13.39 (12.87-14.13) -> 8.85 (8.44-9.77)` (0.661x faster) |
| `apply-vec-0` | 300000 | `21.01 (20.16-22.33) -> 21.15 (20.40-22.10)` (1.006x) | `21.32 (20.29-22.17) -> 21.10 (20.02-21.77)` (0.989x) | `19.97 (19.11-20.77) -> 20.90 (19.89-21.47)` (1.047x) |
| `apply-vec-1` | 300000 | `19.67 (18.47-21.85) -> 20.11 (19.36-23.01)` (1.022x) | `18.10 (17.12-18.78) -> 18.47 (17.20-18.84)` (1.020x) | `16.56 (15.81-17.47) -> 16.48 (15.86-18.32)` (0.995x) |
| `apply-vec-2` | 300000 | `20.12 (19.71-21.12) -> 20.58 (19.12-21.20)` (1.023x) | `19.38 (18.48-20.73) -> 19.48 (18.75-20.13)` (1.005x) | `21.71 (20.72-22.80) -> 22.17 (20.88-22.64)` (1.021x) |
| `apply-vec-3` | 300000 | `20.58 (19.81-21.35) -> 20.54 (19.38-21.61)` (0.998x) | `20.59 (19.60-22.32) -> 20.96 (19.53-21.91)` (1.018x) | `21.93 (20.83-22.93) -> 21.94 (20.76-22.76)` (1.000x) |
| `apply-vec-4` | 300000 | `21.34 (20.11-22.50) -> 20.84 (20.24-22.71)` (0.977x) | `22.48 (20.95-24.37) -> 22.63 (20.95-23.39)` (1.007x) | `24.45 (23.42-25.49) -> 24.47 (23.60-25.60)` (1.001x) |
| `apply-list-0` | 300000 | `52.61 (50.81-53.77) -> 53.30 (51.91-55.75)` (1.013x) | `55.92 (52.90-60.60) -> 56.33 (53.31-58.29)` (1.007x) | `61.72 (60.20-66.42) -> 63.19 (60.76-65.57)` (1.024x) |
| `apply-list-1` | 300000 | `14.24 (13.71-14.92) -> 14.16 (13.41-15.28)` (0.995x) | `14.31 (14.04-14.53) -> 14.45 (13.62-15.66)` (1.010x) | `11.71 (11.02-12.75) -> 12.08 (11.54-12.28)` (1.031x) |
| `apply-list-2` | 300000 | `15.97 (14.98-16.84) -> 15.92 (14.75-16.48)` (0.997x) | `17.98 (17.76-19.98) -> 17.99 (17.16-18.91)` (1.001x) | `13.03 (12.31-13.65) -> 13.14 (12.72-13.81)` (1.008x) |
| `apply-list-3` | 300000 | `17.59 (16.84-18.47) -> 17.64 (16.69-18.67)` (1.003x) | `17.50 (16.86-19.00) -> 17.52 (16.74-18.83)` (1.001x) | `18.22 (17.53-19.50) -> 18.26 (17.36-19.56)` (1.002x) |
| `apply-list-4` | 300000 | `90.86 (88.34-98.51) -> 93.07 (88.15-95.83)` (1.024x) | `106.4 (102.7-109.6) -> 106.9 (103.1-110.2)` (1.006x) | `92.78 (88.87-97.49) -> 92.44 (90.38-97.12)` (0.996x) |

#### Probe 3: Six extended host classes calling (apply b [1]) (all work on master) (11 rounds, unreserved load compile 3.00, run 3.00 -> 2.88; checksums 6/6)

##### Level `none`
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `c1-apply` | 300000 | `119.0 (112.2-123.7) -> 120.4 (114.5-123.0)` (1.012x) | `120.5 (115.5-130.2) -> 120.2 (114.1-136.6)` (0.997x) | `133.1 (126.5-141.8) -> 141.0 (134.9-143.9)` (1.059x) |
| `c2-apply` | 300000 | `118.9 (114.5-123.8) -> 119.3 (115.0-124.1)` (1.004x) | `120.0 (116.6-126.0) -> 118.6 (113.3-125.0)` (0.988x) | `134.2 (127.1-139.9) -> 139.8 (135.8-145.9)` (1.042x) |
| `c3-apply` | 300000 | `119.2 (114.9-162.9) -> 119.1 (112.8-126.3)` (0.999x) | `119.2 (115.8-128.4) -> 119.0 (116.3-124.9)` (0.999x) | `118.1 (112.9-126.9) -> 118.5 (116.7-123.5)` (1.003x) |
| `c4-apply` | 300000 | `120.0 (114.5-123.2) -> 119.0 (116.3-122.8)` (0.991x) | `119.6 (113.8-125.0) -> 118.0 (115.5-122.4)` (0.986x) | `119.2 (113.2-124.6) -> 118.7 (114.4-126.0)` (0.996x) |
| `c5-apply` | 300000 | `119.1 (114.8-123.0) -> 118.5 (114.4-126.8)` (0.995x) | `135.2 (128.8-179.8) -> 140.4 (134.1-145.6)` (1.038x) | `119.0 (114.6-123.6) -> 117.7 (114.6-120.6)` (0.989x) |
| `c6-apply` | 300000 | `117.7 (111.7-126.0) -> 117.2 (113.0-129.3)` (0.996x) | `133.7 (127.5-141.8) -> 139.5 (131.6-145.0)` (1.043x) | `119.0 (117.0-120.6) -> 118.8 (114.5-122.0)` (0.999x) |

##### Level `advanced`
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `c1-apply` | 300000 | `19.55 (18.73-20.54) -> 19.48 (18.50-26.57)` (0.997x) | `19.83 (18.62-20.34) -> 19.60 (18.88-21.30)` (0.988x) | `30.75 (29.30-33.24) -> 34.58 (33.25-35.82)` (1.124x SLOWER!) |
| `c2-apply` | 300000 | `19.64 (18.84-21.98) -> 19.87 (18.15-21.57)` (1.012x) | `19.45 (18.98-20.47) -> 20.57 (19.51-22.72)` (1.057x) | `32.15 (30.76-38.50) -> 36.04 (34.56-36.52)` (1.121x) |
| `c3-apply` | 300000 | `19.77 (18.67-44.75) -> 19.61 (18.54-21.24)` (0.992x) | `19.95 (19.34-20.78) -> 21.51 (20.37-23.04)` (1.078x) | `20.71 (19.88-22.42) -> 22.16 (21.26-22.73)` (1.070x) |
| `c4-apply` | 300000 | `19.31 (18.52-20.27) -> 19.69 (18.59-20.61)` (1.020x) | `20.67 (20.05-21.49) -> 22.31 (21.02-24.09)` (1.079x) | `20.25 (19.58-21.17) -> 21.31 (20.14-22.10)` (1.053x) |
| `c5-apply` | 300000 | `19.42 (19.00-20.45) -> 19.74 (18.96-20.02)` (1.017x) | `31.83 (30.90-32.99) -> 36.24 (34.41-37.92)` (1.138x SLOWER!) | `19.79 (19.01-20.57) -> 20.34 (19.88-21.10)` (1.028x) |
| `c6-apply` | 300000 | `19.66 (19.33-20.41) -> 20.21 (19.08-21.07)` (1.028x) | `30.86 (29.86-32.37) -> 34.52 (33.61-36.99)` (1.119x SLOWER!) | `20.14 (18.81-21.13) -> 19.41 (18.79-20.10)` (0.964x) |


### `ifn-subclass-cost.bb` timings — all 4 groups (`off`, `reify-array`, `on`, `create`) (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/ifn-subclass-cost.bb --base target/bench/light-cljs-master-a9ff9116 --branch target/bench/light-cljs-branch-4e5e87b0 --rounds 11 --probe-rounds 5` (1-min load average (unreserved): compile 6.80, run 6.54 -> 6.59; Checksums: 41/41 unique cases identical across base, branch, groups, levels, modes, and rounds). Summary: 0/510 rows non-overlapping slower (6/510 non-overlapping faster); 9 (group, level, case) entries slower in all 3 orders with >= 1.02x.
- Flag-state assertion (off, none): mixed=:fast-path iso=:fast-path (expected :fast-path)
- Flag-state assertion (off, advanced): mixed=:fast-path iso=:fast-path (expected :fast-path)
- Flag-state assertion (reify-array, none): mixed=:fast-path iso=:fast-path (expected :fast-path)
- Flag-state assertion (reify-array, advanced): mixed=:fast-path iso=:fast-path (expected :fast-path)
- Flag-state assertion (on, none): mixed=[:fast-path :reverse-shadow-ok] iso=[:fast-path :reverse-shadow-ok] (expected [:fast-path :reverse-shadow-ok])
- Flag-state assertion (on, advanced): mixed=[:fast-path :reverse-shadow-ok] iso=[:fast-path :reverse-shadow-ok] (expected [:fast-path :reverse-shadow-ok])
- Flag-state assertion (create, none): mixed=:fast-path iso=:fast-path (expected :fast-path)
- Flag-state assertion (create, advanced): mixed=:fast-path iso=:fast-path (expected :fast-path)
- Flag-state probe [off] (expected :fast-path): none: mixed=:fast-path iso=:fast-path | advanced: mixed=:fast-path iso=:fast-path
- Flag-state probe [reify-array] (expected :fast-path): none: mixed=:fast-path iso=:fast-path | advanced: mixed=:fast-path iso=:fast-path
- Flag-state probe [on] (expected [:fast-path :reverse-shadow-ok]): none: mixed=[:fast-path :reverse-shadow-ok] iso=[:fast-path :reverse-shadow-ok] | advanced: mixed=[:fast-path :reverse-shadow-ok] iso=[:fast-path :reverse-shadow-ok]
- Flag-state probe [create] (expected :fast-path): none: mixed=:fast-path iso=:fast-path | advanced: mixed=:fast-path iso=:fast-path

#### Group `off` — (i) flag-off (existing fixture)

##### Group `off` / Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `deftype-ifn-call` | 400000 | `51.41 (47.57-56.13) -> 50.62 (48.30-54.11)` (0.985x) | `50.60 (47.72-53.39) -> 51.66 (48.95-73.46)` (1.021x) | `51.14 (49.96-77.65) -> 50.37 (48.02-60.38)` (0.985x) |
| `reify-ifn-call` | 400000 | `50.71 (48.57-56.51) -> 50.36 (49.40-55.26)` (0.993x) | `50.91 (48.90-52.78) -> 52.07 (49.00-68.01)` (1.023x) | `51.07 (49.08-60.73) -> 50.09 (48.98-54.71)` (0.981x) |
| `record-ifn-call` | 400000 | `50.82 (48.68-144.4) -> 51.00 (48.25-81.95)` (1.004x) | `50.54 (48.40-52.44) -> 51.70 (49.27-57.12)` (1.023x) | `51.31 (48.79-53.91) -> 51.00 (48.54-68.23)` (0.994x) |
| `keyword-call` | 500000 | `35.36 (34.14-38.27) -> 36.40 (34.00-39.44)` (1.029x) | `35.53 (33.92-38.92) -> 36.68 (35.53-39.63)` (1.032x) | `39.29 (36.25-60.17) -> 38.61 (36.98-63.20)` (0.983x) |
| `map-call` | 500000 | `39.06 (37.80-40.26) -> 39.15 (37.97-41.16)` (1.002x) | `40.15 (39.18-42.50) -> 41.48 (39.98-48.68)` (1.033x) | `44.62 (42.39-49.17) -> 44.08 (42.63-63.80)` (0.988x) |
| `metafn-call` | 400000 | `41.41 (40.51-44.13) -> 42.08 (40.36-45.11)` (1.016x) | `41.66 (40.37-44.10) -> 43.32 (41.43-53.77)` (1.040x) | `43.49 (41.33-52.57) -> 42.03 (41.24-43.15)` (0.966x) |
| `jsclass-single-call` | 400000 | `40.37 (38.27-41.79) -> 40.30 (38.22-48.04)` (0.998x) | `39.32 (38.33-41.15) -> 40.78 (39.55-43.25)` (1.037x) | `40.13 (38.95-55.91) -> 39.67 (37.99-42.98)` (0.988x) |
| `jsclass-over-call` | 400000 | `50.11 (48.59-53.58) -> 42.85 (41.19-52.05)` (0.855x) | `50.25 (49.47-54.12) -> 43.11 (41.47-45.75)` (0.858x) | `51.02 (48.54-71.85) -> 42.10 (41.76-83.64)` (0.825x) |
| `jsclass-invoke` | 300000 | `107.6 (105.3-110.4) -> 93.24 (89.86-108.3)` (0.867x) | `113.0 (109.6-121.8) -> 97.52 (94.25-146.7)` (0.863x) | `129.6 (126.4-201.4) -> 114.7 (111.6-180.3)` (0.885x) |
| `var-held-call` | 300000 | `46.62 (44.42-50.87) -> 47.25 (44.86-51.21)` (1.013x) | `46.68 (45.82-49.72) -> 48.48 (46.66-70.99)` (1.039x) | `47.88 (45.94-54.03) -> 46.80 (44.76-123.9)` (0.978x) |
| `ifn-miss-obj` | 400000 | `110.1 (106.2-116.9) -> 108.6 (107.3-112.5)` (0.986x) | `121.5 (116.4-127.3) -> 121.3 (119.3-144.7)` (0.998x) | `141.4 (137.1-203.1) -> 139.6 (136.4-228.4)` (0.987x) |
| `ifn-miss-num` | 400000 | `135.8 (133.7-143.5) -> 136.2 (132.4-139.4)` (1.003x) | `170.7 (162.6-172.2) -> 172.2 (168.0-228.7)` (1.009x) | `171.8 (163.2-254.2) -> 171.6 (166.1-228.4)` (0.999x) |
| `ifn-miss-cls` | 400000 | `108.3 (106.2-114.1) -> 108.4 (106.2-112.7)` (1.000x) | `144.6 (140.8-152.2) -> 147.3 (144.0-158.0)` (1.018x) | `122.6 (117.1-138.4) -> 119.7 (116.6-146.0)` (0.976x) |
| `apply-fn-vec` | 250000 | `161.8 (159.1-165.9) -> 160.1 (157.3-166.4)` (0.990x) | `162.2 (155.0-183.0) -> 161.4 (156.0-280.4)` (0.995x) | `177.7 (170.8-209.3) -> 176.9 (170.8-187.4)` (0.995x) |
| `apply-fn-list` | 250000 | `157.9 (152.0-161.8) -> 156.3 (152.4-160.3)` (0.990x) | `157.3 (154.1-165.2) -> 155.8 (152.5-219.1)` (0.990x) | `172.1 (166.9-213.6) -> 171.0 (168.5-276.0)` (0.994x) |
| `apply-kw-vec` | 250000 | `155.7 (151.8-162.3) -> 156.3 (154.5-167.3)` (1.004x) | `160.9 (157.8-164.6) -> 161.1 (156.6-205.6)` (1.001x) | `180.2 (176.4-211.0) -> 177.1 (175.5-235.5)` (0.982x) |
| `apply-kw-list` | 250000 | `151.5 (147.7-159.9) -> 152.7 (148.6-160.8)` (1.008x) | `156.4 (150.6-161.2) -> 156.7 (153.1-189.6)` (1.002x) | `176.4 (169.8-239.4) -> 175.7 (172.9-262.0)` (0.996x) |
| `apply-map-vec` | 250000 | `162.1 (157.6-168.1) -> 163.2 (157.4-171.3)` (1.007x) | `166.5 (162.4-175.0) -> 166.9 (161.8-206.9)` (1.003x) | `183.5 (175.2-280.0) -> 182.5 (176.0-299.9)` (0.995x) |
| `apply-map-list` | 250000 | `158.0 (151.8-167.3) -> 159.3 (155.7-166.4)` (1.008x) | `160.5 (158.1-170.5) -> 163.5 (158.1-173.6)` (1.018x) | `180.5 (175.7-261.3) -> 182.2 (176.6-241.6)` (1.010x) |
| `apply-vec-vec` | 250000 | `103.0 (99.89-106.0) -> 102.4 (99.47-103.9)` (0.994x) | `109.8 (107.6-120.6) -> 111.5 (108.0-116.4)` (1.015x) | `120.6 (117.4-186.0) -> 120.2 (115.6-177.4)` (0.997x) |
| `apply-vec-list` | 250000 | `99.95 (98.30-102.7) -> 101.2 (98.82-106.2)` (1.012x) | `106.6 (104.4-110.2) -> 109.5 (105.8-118.0)` (1.027x) | `116.2 (113.6-191.2) -> 115.5 (112.8-154.7)` (0.994x) |
| `apply-var-vec` | 200000 | `171.6 (165.2-175.5) -> 167.3 (160.9-176.7)` (0.975x) | `176.1 (168.1-180.1) -> 177.5 (172.1-197.2)` (1.008x) | `182.1 (171.0-222.8) -> 182.3 (176.6-226.3)` (1.001x) |
| `apply-var-list` | 200000 | `160.4 (156.8-164.0) -> 160.0 (158.3-163.7)` (0.998x) | `170.8 (166.3-175.7) -> 171.0 (167.5-178.3)` (1.001x) | `180.1 (170.8-275.1) -> 180.3 (172.9-385.9)` (1.001x) |
| `apply-deftype-vec` | 200000 | `176.2 (171.8-181.5) -> 175.2 (169.8-183.7)` (0.994x) | `197.8 (188.8-203.1) -> 197.1 (192.8-212.7)` (0.996x) | `193.0 (185.4-273.0) -> 192.7 (185.6-390.3)` (0.999x) |
| `apply-deftype-list` | 200000 | `170.8 (167.7-176.6) -> 169.2 (163.4-185.7)` (0.991x) | `193.4 (186.7-195.8) -> 194.3 (190.9-206.6)` (1.005x) | `188.4 (176.1-269.1) -> 187.8 (179.9-273.6)` (0.997x) |
| `apply-record-vec` | 200000 | `175.5 (171.8-182.9) -> 174.6 (171.8-180.3)` (0.995x) | `195.2 (190.8-201.6) -> 198.0 (192.5-211.6)` (1.015x) | `195.5 (185.1-269.5) -> 195.3 (186.4-229.6)` (0.999x) |
| `apply-record-list` | 200000 | `169.2 (164.9-175.1) -> 171.6 (165.7-181.4)` (1.014x) | `194.2 (187.1-198.3) -> 195.5 (188.5-211.7)` (1.007x) | `188.3 (184.1-298.5) -> 190.7 (183.2-306.2)` (1.013x) |
| `apply-reify-vec` | 200000 | `176.9 (171.5-191.4) -> 174.2 (171.1-181.9)` (0.985x) | `196.0 (192.3-201.8) -> 197.5 (191.4-209.1)` (1.008x) | `178.0 (173.4-301.5) -> 179.7 (173.6-398.2)` (1.009x) |
| `apply-reify-list` | 200000 | `171.3 (167.5-177.2) -> 170.4 (165.7-215.3)` (0.995x) | `193.3 (188.8-198.8) -> 191.7 (188.5-212.1)` (0.992x) | `176.0 (170.4-240.4) -> 174.9 (172.5-323.8)` (0.994x) |
| `apply-reify-var-vec` | 150000 | `208.6 (200.6-217.5) -> 203.7 (197.1-212.1)` (0.976x) | `225.0 (221.0-234.4) -> 227.8 (222.2-244.2)` (1.012x) | `208.7 (203.0-263.5) -> 207.1 (202.3-289.7)` (0.992x) |
| `apply-reify-var-list` | 150000 | `203.6 (197.9-206.4) -> 201.5 (194.8-217.7)` (0.990x) | `217.8 (212.1-228.1) -> 221.0 (212.5-225.3)` (1.015x) | `202.0 (199.4-291.1) -> 204.2 (200.5-245.1)` (1.011x) |
| `apply-jsclass-vec` | 200000 | `175.9 (167.2-186.1) -> 176.8 (168.0-232.7)` (1.005x) | `201.1 (195.6-205.2) -> 200.2 (195.5-207.3)` (0.996x) | `175.5 (172.6-275.3) -> 177.0 (172.3-201.4)` (1.009x) |
| `apply-jsclass-list` | 200000 | `172.3 (161.8-178.3) -> 172.0 (162.6-179.7)` (0.998x) | `196.4 (189.2-204.3) -> 197.3 (191.0-202.9)` (1.005x) | `174.1 (166.6-428.5) -> 173.3 (168.5-190.0)` (0.996x) |
| `apply-jssub-vec` | 200000 | `175.6 (168.5-181.1) -> 176.1 (167.6-181.7)` (1.003x) | `199.5 (193.2-204.2) -> 200.2 (194.3-210.0)` (1.004x) | `177.0 (166.7-335.1) -> 177.7 (170.7-184.0)` (1.004x) |
| `apply-jssub-list` | 200000 | `171.3 (164.5-181.4) -> 173.0 (168.5-184.7)` (1.010x) | `194.8 (190.1-205.4) -> 195.8 (190.9-203.8)` (1.005x) | `174.0 (162.3-225.5) -> 174.2 (168.1-179.7)` (1.001x) |

##### Group `off` / Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `deftype-ifn-call` | 400000 | `13.20 (12.51-13.54) -> 12.99 (12.55-13.31)` (0.985x) | `13.28 (12.59-14.19) -> 13.23 (12.43-13.66)` (0.997x) | `13.68 (13.45-15.05) -> 13.63 (12.75-14.64)` (0.996x) |
| `reify-ifn-call` | 400000 | `13.17 (12.59-14.15) -> 13.23 (12.61-15.27)` (1.004x) | `13.92 (13.35-15.86) -> 14.64 (13.74-15.96)` (1.052x) | `14.16 (13.38-15.78) -> 13.74 (13.05-15.30)` (0.970x) |
| `record-ifn-call` | 400000 | `13.28 (12.92-13.71) -> 13.12 (12.39-14.10)` (0.988x) | `13.82 (13.61-14.47) -> 14.16 (13.59-14.50)` (1.025x) | `13.84 (13.11-15.09) -> 13.69 (13.45-14.20)` (0.989x) |
| `keyword-call` | 500000 | `4.21 (4.05-4.50) -> 4.15 (3.83-4.32)` (0.987x) | `5.70 (5.41-6.22) -> 5.64 (5.25-6.13)` (0.991x) | `7.42 (7.04-7.67) -> 7.29 (7.00-11.41)` (0.983x) |
| `map-call` | 500000 | `6.52 (6.34-13.35) -> 6.48 (6.29-6.74)` (0.994x) | `7.57 (7.21-8.56) -> 7.56 (6.97-8.08)` (0.998x) | `8.92 (8.56-9.21) -> 8.90 (8.62-10.78)` (0.998x) |
| `metafn-call` | 400000 | `4.69 (4.31-5.06) -> 4.71 (4.62-4.90)` (1.004x) | `5.26 (5.02-5.49) -> 5.50 (5.19-5.74)` (1.046x) | `5.21 (4.96-5.51) -> 5.46 (5.14-6.33)` (1.048x) |
| `jsclass-single-call` | 400000 | `4.85 (4.50-5.13) -> 4.84 (4.59-5.38)` (0.998x) | `5.59 (5.17-5.80) -> 5.47 (5.14-5.89)` (0.979x) | `5.51 (5.12-5.80) -> 5.53 (5.23-5.98)` (1.003x) |
| `jsclass-over-call` | 400000 | `13.22 (12.50-13.80) -> 7.34 (6.89-8.55)` (0.556x) | `13.88 (13.61-14.78) -> 8.08 (7.89-8.54)` (0.582x) | `13.73 (13.05-14.21) -> 8.34 (8.00-9.35)` (0.608x) |
| `jsclass-invoke` | 300000 | `43.54 (38.91-45.55) -> 32.48 (30.36-35.05)` (0.746x) | `43.97 (42.87-46.73) -> 37.28 (36.64-39.85)` (0.848x) | `53.05 (51.49-54.92) -> 48.15 (45.82-52.87)` (0.908x) |
| `var-held-call` | 300000 | `4.63 (4.33-4.82) -> 4.66 (4.42-4.88)` (1.007x) | `10.20 (9.76-10.90) -> 10.01 (9.78-10.59)` (0.982x) | `9.97 (9.67-10.50) -> 10.08 (9.49-11.20)` (1.011x) |
| `ifn-miss-obj` | 400000 | `22.41 (21.05-23.14) -> 22.93 (22.18-23.68)` (1.023x) | `47.73 (46.56-49.62) -> 47.60 (47.19-51.03)` (0.997x) | `59.87 (58.35-62.92) -> 61.45 (59.16-69.58)` (1.026x) |
| `ifn-miss-num` | 400000 | `23.79 (23.11-24.44) -> 24.28 (23.18-25.79)` (1.020x) | `54.43 (52.59-56.84) -> 54.12 (52.97-56.79)` (0.994x) | `56.22 (53.44-59.77) -> 55.66 (52.40-58.27)` (0.990x) |
| `ifn-miss-cls` | 400000 | `21.93 (19.54-23.10) -> 22.43 (21.60-22.83)` (1.022x) | `66.48 (65.49-67.42) -> 65.69 (64.32-70.64)` (0.988x) | `47.29 (45.82-50.08) -> 47.47 (46.28-49.66)` (1.004x) |
| `apply-fn-vec` | 250000 | `19.04 (17.96-21.20) -> 19.38 (17.94-21.72)` (1.018x) | `16.96 (16.35-17.86) -> 17.26 (16.13-22.25)` (1.018x) | `25.05 (23.65-26.80) -> 25.21 (24.01-26.17)` (1.007x) |
| `apply-fn-list` | 250000 | `13.31 (13.06-31.30) -> 13.36 (13.07-17.46)` (1.004x) | `15.51 (14.69-15.87) -> 15.32 (14.43-16.92)` (0.987x) | `20.91 (20.22-22.49) -> 21.28 (19.99-21.69)` (1.018x) |
| `apply-kw-vec` | 250000 | `22.73 (20.99-25.71) -> 23.09 (21.39-24.77)` (1.016x) | `24.71 (23.89-25.47) -> 24.59 (23.73-25.93)` (0.995x) | `26.36 (25.22-27.07) -> 26.23 (25.30-26.79)` (0.995x) |
| `apply-kw-list` | 250000 | `16.79 (15.99-23.93) -> 16.91 (16.16-19.16)` (1.007x) | `17.09 (16.70-19.79) -> 17.16 (16.46-17.65)` (1.004x) | `25.68 (24.91-26.49) -> 25.70 (24.28-27.47)` (1.001x) |
| `apply-map-vec` | 250000 | `23.15 (22.10-23.44) -> 22.78 (21.34-23.82)` (0.984x) | `23.65 (22.53-26.06) -> 23.47 (23.02-24.55)` (0.992x) | `29.06 (28.45-30.35) -> 28.99 (27.69-30.35)` (0.997x) |
| `apply-map-list` | 250000 | `17.31 (16.57-18.33) -> 17.52 (17.04-20.25)` (1.013x) | `16.87 (15.88-18.05) -> 17.22 (15.72-18.14)` (1.021x) | `28.03 (26.81-29.47) -> 28.16 (27.11-29.09)` (1.005x) |
| `apply-vec-vec` | 250000 | `19.81 (18.48-20.38) -> 20.08 (18.77-20.75)` (1.014x) | `20.23 (19.52-24.08) -> 20.32 (18.88-21.28)` (1.005x) | `20.02 (19.49-20.60) -> 20.20 (19.45-21.35)` (1.009x) |
| `apply-vec-list` | 250000 | `13.22 (12.68-16.14) -> 13.67 (13.13-16.33)` (1.034x) | `11.88 (11.54-12.27) -> 11.95 (11.60-12.37)` (1.006x) | `16.12 (15.49-17.32) -> 15.95 (15.34-16.75)` (0.989x) |
| `apply-var-vec` | 200000 | `27.27 (25.72-29.71) -> 27.17 (25.37-91.65)` (0.996x) | `41.72 (40.59-43.28) -> 41.94 (41.23-43.18)` (1.005x) | `43.95 (41.87-45.53) -> 43.34 (41.18-47.53)` (0.986x) |
| `apply-var-list` | 200000 | `20.60 (19.26-21.81) -> 20.52 (19.75-22.35)` (0.997x) | `36.38 (34.40-39.91) -> 36.00 (34.35-36.71)` (0.990x) | `42.37 (39.76-44.51) -> 42.51 (40.17-44.12)` (1.003x) |
| `apply-deftype-vec` | 200000 | `23.19 (21.92-25.68) -> 22.38 (21.02-24.72)` (0.965x) | `36.02 (34.47-36.90) -> 35.55 (34.85-37.70)` (0.987x) | `34.79 (34.04-46.82) -> 34.94 (33.78-36.22)` (1.004x) |
| `apply-deftype-list` | 200000 | `16.46 (16.15-17.50) -> 16.37 (15.87-18.40)` (0.995x) | `33.36 (31.40-35.06) -> 32.95 (32.34-34.68)` (0.988x) | `32.48 (31.79-37.12) -> 32.80 (31.41-35.39)` (1.010x) |
| `apply-record-vec` | 200000 | `22.92 (21.66-25.95) -> 22.68 (21.66-25.55)` (0.990x) | `34.28 (33.67-36.41) -> 34.77 (33.11-35.34)` (1.014x) | `34.92 (33.29-40.41) -> 34.59 (33.54-36.55)` (0.991x) |
| `apply-record-list` | 200000 | `17.18 (15.17-18.77) -> 16.63 (15.58-26.84)` (0.968x) | `32.95 (31.89-34.46) -> 33.35 (32.44-34.11)` (1.012x) | `35.09 (34.60-36.72) -> 35.69 (34.88-39.19)` (1.017x) |
| `apply-reify-vec` | 200000 | `22.66 (21.54-25.89) -> 22.81 (21.40-47.13)` (1.007x) | `34.40 (32.64-35.72) -> 34.50 (33.43-35.68)` (1.003x) | `26.48 (25.68-27.32) -> 26.12 (25.00-27.34)` (0.986x) |
| `apply-reify-list` | 200000 | `16.66 (15.94-18.60) -> 16.50 (16.29-18.72)` (0.991x) | `32.86 (32.36-35.01) -> 33.60 (31.62-34.24)` (1.023x) | `27.74 (26.68-28.94) -> 27.33 (26.76-29.47)` (0.985x) |
| `apply-reify-var-vec` | 150000 | `55.73 (53.89-60.17) -> 55.94 (52.10-58.22)` (1.004x) | `57.60 (54.81-59.11) -> 57.33 (55.90-60.26)` (0.995x) | `49.25 (47.64-51.43) -> 47.45 (45.32-49.55)` (0.964x) |
| `apply-reify-var-list` | 150000 | `49.65 (46.87-51.19) -> 50.26 (48.64-52.17)` (1.012x) | `52.76 (49.72-55.88) -> 51.80 (49.08-54.70)` (0.982x) | `54.25 (52.62-56.71) -> 54.25 (52.55-63.47)` (1.000x) |
| `apply-jsclass-vec` | 200000 | `22.69 (21.43-23.94) -> 22.51 (21.71-24.89)` (0.992x) | `34.29 (33.57-36.02) -> 35.86 (33.78-37.13)` (1.046x) | `15.92 (15.20-16.77) -> 16.17 (15.45-16.89)` (1.016x) |
| `apply-jsclass-list` | 200000 | `16.68 (15.81-17.42) -> 16.66 (16.49-18.15)` (0.999x) | `32.65 (30.76-34.43) -> 33.49 (32.60-36.86)` (1.026x) | `19.76 (19.14-21.58) -> 20.14 (18.97-22.25)` (1.019x) |
| `apply-jssub-vec` | 200000 | `22.55 (21.65-32.38) -> 22.63 (21.28-25.45)` (1.004x) | `34.21 (32.36-36.62) -> 35.94 (33.72-36.98)` (1.051x) | `24.24 (22.97-25.95) -> 24.09 (23.17-25.40)` (0.994x) |
| `apply-jssub-list` | 200000 | `16.78 (15.88-17.44) -> 16.97 (16.05-19.52)` (1.012x) | `33.34 (31.54-34.05) -> 33.41 (31.95-36.13)` (1.002x) | `16.61 (16.10-17.27) -> 16.99 (15.87-18.83)` (1.022x) |

#### Group `reify-array` — (ii) reify IFn before deftypes + extend-type js/Array IFn

##### Group `reify-array` / Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `apply-fn-vec` | 250000 | `160.6 (155.9-214.2) -> 160.9 (156.4-189.5)` (1.002x) | `161.8 (156.2-173.0) -> 159.8 (156.2-166.9)` (0.988x) | `178.2 (170.9-185.8) -> 178.3 (171.9-184.1)` (1.001x) |
| `apply-fn-list` | 250000 | `157.1 (151.5-165.8) -> 153.9 (149.3-374.4)` (0.980x) | `155.3 (151.2-162.2) -> 156.6 (151.2-162.1)` (1.009x) | `173.7 (166.1-180.6) -> 171.8 (168.9-177.4)` (0.989x) |
| `apply-kw-vec` | 250000 | `155.6 (152.0-177.5) -> 158.5 (152.9-202.2)` (1.018x) | `158.2 (154.9-165.1) -> 161.1 (154.7-168.4)` (1.018x) | `180.5 (173.2-195.6) -> 178.7 (174.8-188.3)` (0.990x) |
| `apply-kw-list` | 250000 | `150.3 (148.1-161.2) -> 151.7 (148.6-158.2)` (1.009x) | `153.2 (149.8-161.9) -> 154.3 (148.1-160.1)` (1.007x) | `177.1 (169.2-196.2) -> 177.3 (170.5-191.8)` (1.001x) |
| `apply-map-vec` | 250000 | `161.7 (158.4-170.5) -> 161.9 (154.0-171.3)` (1.001x) | `166.8 (157.9-169.2) -> 166.0 (160.6-172.3)` (0.995x) | `184.3 (171.5-192.9) -> 183.1 (177.5-186.7)` (0.993x) |
| `apply-map-list` | 250000 | `159.1 (153.8-161.9) -> 156.3 (153.3-162.0)` (0.983x) | `155.0 (152.3-160.8) -> 158.0 (153.3-167.1)` (1.019x) | `181.0 (177.7-190.5) -> 180.9 (177.0-188.5)` (1.000x) |
| `apply-vec-vec` | 250000 | `103.1 (99.45-108.7) -> 104.3 (100.5-113.9)` (1.011x) | `111.1 (106.9-115.2) -> 110.9 (107.4-114.5)` (0.998x) | `120.5 (116.0-125.2) -> 120.8 (116.1-129.7)` (1.003x) |
| `apply-vec-list` | 250000 | `99.83 (98.50-109.9) -> 100.8 (96.93-104.3)` (1.010x) | `109.5 (104.1-132.0) -> 108.6 (106.8-112.9)` (0.992x) | `116.0 (112.3-124.0) -> 114.5 (111.5-121.4)` (0.988x) |
| `apply-var-vec` | 200000 | `168.0 (164.8-172.5) -> 169.1 (158.1-176.0)` (1.007x) | `178.0 (170.1-197.0) -> 173.4 (171.8-188.6)` (0.974x) | `182.6 (178.0-198.1) -> 181.6 (176.0-204.8)` (0.995x) |
| `apply-var-list` | 200000 | `161.4 (156.5-171.6) -> 164.3 (157.9-170.1)` (1.018x) | `171.2 (166.2-182.8) -> 169.7 (166.4-175.1)` (0.991x) | `180.4 (176.6-185.2) -> 179.5 (173.6-189.3)` (0.995x) |
| `apply-deftype-vec` | 200000 | `176.0 (170.0-180.8) -> 176.9 (164.2-183.2)` (1.005x) | `198.5 (187.5-201.8) -> 195.6 (190.0-198.4)` (0.986x) | `192.1 (185.1-200.1) -> 192.8 (185.0-233.5)` (1.004x) |
| `apply-deftype-list` | 200000 | `171.6 (162.5-177.5) -> 168.0 (162.1-177.3)` (0.979x) | `193.4 (184.8-199.4) -> 193.3 (188.0-198.6)` (0.999x) | `187.8 (182.5-195.3) -> 188.0 (181.1-197.0)` (1.001x) |
| `apply-record-vec` | 200000 | `173.7 (167.3-183.3) -> 176.0 (167.0-181.1)` (1.013x) | `198.5 (189.7-203.3) -> 199.2 (189.0-205.6)` (1.004x) | `195.1 (189.7-203.6) -> 192.0 (189.5-220.1)` (0.984x) |
| `apply-record-list` | 200000 | `171.5 (164.8-175.9) -> 173.8 (160.9-181.6)` (1.014x) | `193.6 (186.7-198.3) -> 193.5 (182.4-208.7)` (1.000x) | `189.9 (180.3-203.0) -> 188.9 (181.7-248.7)` (0.995x) |
| `apply-reify-vec` | 200000 | `175.7 (171.7-185.5) -> 175.1 (170.8-183.7)` (0.997x) | `198.7 (192.9-204.9) -> 197.0 (191.4-209.5)` (0.992x) | `179.3 (174.0-184.4) -> 177.7 (171.2-234.3)` (0.991x) |
| `apply-reify-list` | 200000 | `172.6 (162.3-176.6) -> 171.1 (163.4-188.0)` (0.991x) | `194.7 (186.6-202.2) -> 193.6 (186.4-199.6)` (0.994x) | `173.4 (170.3-179.0) -> 174.4 (169.8-228.4)` (1.006x) |
| `apply-reify-var-vec` | 150000 | `208.3 (196.7-213.0) -> 206.3 (201.3-209.3)` (0.991x) | `226.3 (220.4-231.5) -> 225.3 (220.8-233.8)` (0.996x) | `206.3 (204.6-209.4) -> 207.2 (200.6-252.3)` (1.004x) |
| `apply-reify-var-list` | 150000 | `202.9 (200.6-220.5) -> 202.2 (194.1-209.3)` (0.996x) | `219.3 (213.8-232.5) -> 219.5 (212.6-238.1)` (1.001x) | `202.8 (199.5-206.9) -> 201.3 (198.2-210.9)` (0.993x) |
| `apply-jsclass-vec` | 200000 | `176.3 (166.4-183.0) -> 175.5 (166.2-184.3)` (0.995x) | `198.6 (193.1-310.5) -> 199.2 (191.1-204.9)` (1.003x) | `175.8 (169.9-180.4) -> 175.6 (169.6-183.8)` (0.999x) |
| `apply-jsclass-list` | 200000 | `171.3 (163.6-176.7) -> 171.5 (163.2-186.5)` (1.001x) | `193.5 (186.3-211.6) -> 197.5 (192.0-203.8)` (1.021x) | `171.8 (164.1-177.4) -> 172.2 (165.3-183.4)` (1.002x) |
| `apply-jssub-vec` | 200000 | `177.3 (168.2-183.5) -> 177.3 (168.7-217.1)` (1.000x) | `199.1 (194.4-248.3) -> 199.7 (194.0-205.0)` (1.003x) | `175.8 (171.7-178.9) -> 175.5 (171.5-215.1)` (0.998x) |
| `apply-jssub-list` | 200000 | `168.6 (163.5-175.1) -> 170.6 (165.0-176.9)` (1.012x) | `197.0 (189.5-203.7) -> 194.7 (192.3-199.7)` (0.988x) | `173.0 (163.8-182.5) -> 173.3 (167.1-238.0)` (1.002x) |

##### Group `reify-array` / Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `apply-fn-vec` | 250000 | `18.29 (17.72-21.14) -> 19.10 (17.81-39.42)` (1.044x) | `19.31 (18.34-20.83) -> 19.05 (18.44-21.66)` (0.987x) | `24.53 (23.89-24.97) -> 24.77 (23.67-25.92)` (1.009x) |
| `apply-fn-list` | 250000 | `13.42 (12.58-14.72) -> 13.67 (12.94-13.96)` (1.019x) | `16.65 (16.28-20.00) -> 16.71 (15.70-19.11)` (1.004x) | `20.67 (20.10-21.88) -> 20.71 (20.02-21.54)` (1.002x) |
| `apply-kw-vec` | 250000 | `23.14 (21.28-25.41) -> 23.60 (21.75-26.71)` (1.020x) | `26.26 (24.39-29.06) -> 26.34 (24.55-29.83)` (1.003x) | `26.20 (25.00-26.85) -> 26.17 (25.53-26.58)` (0.999x) |
| `apply-kw-list` | 250000 | `16.99 (15.69-37.14) -> 16.55 (15.95-35.83)` (0.974x) | `15.92 (15.59-17.61) -> 15.58 (14.86-17.65)` (0.978x) | `25.61 (24.75-27.25) -> 25.40 (24.59-26.81)` (0.992x) |
| `apply-map-vec` | 250000 | `22.99 (21.80-54.28) -> 23.31 (22.40-40.99)` (1.014x) | `27.99 (26.83-29.84) -> 28.01 (27.14-38.56)` (1.001x) | `28.89 (27.41-29.70) -> 28.57 (27.72-29.42)` (0.989x) |
| `apply-map-list` | 250000 | `17.40 (16.82-29.24) -> 17.49 (16.19-20.44)` (1.005x) | `19.62 (19.38-21.32) -> 19.71 (18.68-20.47)` (1.004x) | `27.71 (26.81-28.41) -> 27.62 (26.88-28.62)` (0.997x) |
| `apply-vec-vec` | 250000 | `19.67 (18.78-38.06) -> 19.99 (19.02-39.34)` (1.016x) | `22.46 (21.43-27.03) -> 22.57 (20.98-24.00)` (1.005x) | `20.11 (19.62-21.95) -> 20.11 (19.70-20.79)` (1.000x) |
| `apply-vec-list` | 250000 | `13.23 (12.87-31.63) -> 13.39 (12.96-18.54)` (1.012x) | `12.57 (12.02-14.11) -> 12.56 (11.91-13.49)` (1.000x) | `15.99 (15.30-16.68) -> 15.84 (15.32-16.37)` (0.991x) |
| `apply-var-vec` | 200000 | `27.19 (26.15-35.44) -> 27.08 (25.86-52.26)` (0.996x) | `44.63 (43.56-48.41) -> 44.09 (42.57-47.16)` (0.988x) | `43.25 (40.62-44.35) -> 42.87 (42.41-44.22)` (0.991x) |
| `apply-var-list` | 200000 | `20.87 (19.73-40.03) -> 21.10 (19.53-36.60)` (1.011x) | `37.03 (35.30-39.04) -> 37.53 (35.75-39.61)` (1.014x) | `42.08 (39.89-42.73) -> 41.77 (40.35-44.50)` (0.993x) |
| `apply-deftype-vec` | 200000 | `22.96 (20.96-39.22) -> 22.67 (21.67-43.49)` (0.987x) | `36.94 (35.21-39.51) -> 36.02 (34.23-38.07)` (0.975x) | `33.92 (32.81-35.09) -> 33.88 (33.22-37.14)` (0.999x) |
| `apply-deftype-list` | 200000 | `16.92 (15.99-54.36) -> 16.69 (15.80-25.75)` (0.986x) | `32.81 (31.30-35.81) -> 32.55 (31.80-35.28)` (0.992x) | `32.58 (31.77-34.94) -> 32.36 (30.50-33.96)` (0.993x) |
| `apply-record-vec` | 200000 | `22.26 (21.60-31.08) -> 22.24 (21.36-45.54)` (0.999x) | `34.59 (33.59-88.44) -> 34.47 (32.30-36.56)` (0.996x) | `34.99 (32.99-38.58) -> 34.90 (33.46-36.38)` (0.998x) |
| `apply-record-list` | 200000 | `16.71 (16.13-31.99) -> 16.84 (15.66-40.43)` (1.008x) | `33.16 (32.35-44.64) -> 32.85 (31.87-34.27)` (0.991x) | `35.21 (34.42-36.07) -> 35.72 (34.04-37.82)` (1.015x) |
| `apply-reify-vec` | 200000 | `22.98 (21.29-45.85) -> 22.69 (21.75-45.59)` (0.987x) | `34.13 (32.59-44.60) -> 34.50 (32.49-36.43)` (1.011x) | `26.11 (25.37-26.75) -> 26.20 (25.11-26.61)` (1.004x) |
| `apply-reify-list` | 200000 | `16.57 (15.86-35.84) -> 16.52 (15.51-31.39)` (0.997x) | `33.25 (31.28-49.67) -> 32.97 (31.11-35.76)` (0.992x) | `27.07 (26.51-28.00) -> 27.41 (26.39-29.28)` (1.012x) |
| `apply-reify-var-vec` | 150000 | `57.13 (54.18-84.37) -> 56.35 (52.88-70.11)` (0.986x) | `57.37 (56.16-65.01) -> 57.38 (55.85-58.47)` (1.000x) | `49.67 (46.66-51.26) -> 47.65 (45.63-51.46)` (0.959x) |
| `apply-reify-var-list` | 150000 | `51.46 (48.45-90.54) -> 50.84 (48.76-53.46)` (0.988x) | `51.64 (50.09-54.62) -> 51.40 (50.21-53.93)` (0.995x) | `53.82 (51.01-56.55) -> 54.30 (52.56-120.0)` (1.009x) |
| `apply-jsclass-vec` | 200000 | `22.88 (21.90-23.41) -> 22.70 (21.68-25.18)` (0.992x) | `34.67 (32.96-36.29) -> 35.60 (33.68-37.25)` (1.027x) | `16.26 (15.47-16.86) -> 16.21 (15.43-16.71)` (0.997x) |
| `apply-jsclass-list` | 200000 | `16.89 (16.52-20.65) -> 16.94 (16.13-19.77)` (1.003x) | `33.23 (31.08-36.25) -> 33.87 (32.37-35.03)` (1.019x) | `19.69 (19.06-21.09) -> 20.41 (18.75-22.81)` (1.036x) |
| `apply-jssub-vec` | 200000 | `22.94 (22.35-25.42) -> 22.63 (21.32-24.68)` (0.987x) | `34.79 (33.43-36.56) -> 35.40 (33.91-38.55)` (1.018x) | `24.17 (23.00-26.26) -> 24.09 (23.19-31.69)` (0.996x) |
| `apply-jssub-list` | 200000 | `16.83 (16.29-18.19) -> 16.77 (16.19-20.92)` (0.997x) | `33.33 (31.69-34.56) -> 33.57 (32.21-36.76)` (1.007x) | `16.73 (15.65-18.36) -> 16.68 (15.42-17.86)` (0.997x) |

#### Group `on` — (iii) reverse-order subclass before base class (no applyFixed flag flip)

##### Group `on` / Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `apply-fn-vec` | 250000 | `159.7 (156.3-164.2) -> 161.2 (153.7-169.7)` (1.009x) | `158.6 (155.6-167.7) -> 159.7 (154.4-164.4)` (1.007x) | `177.1 (173.1-188.2) -> 174.3 (171.1-181.4)` (0.984x) |
| `apply-fn-list` | 250000 | `154.8 (150.4-162.2) -> 156.6 (148.7-171.3)` (1.011x) | `155.9 (151.9-160.8) -> 159.8 (151.0-161.6)` (1.025x) | `174.3 (170.2-189.5) -> 171.0 (166.0-178.6)` (0.981x) |
| `apply-kw-vec` | 250000 | `157.0 (153.0-163.8) -> 155.0 (150.3-160.7)` (0.987x) | `158.5 (153.1-160.6) -> 160.2 (156.3-171.6)` (1.010x) | `178.2 (176.5-200.8) -> 179.1 (175.5-183.0)` (1.005x) |
| `apply-kw-list` | 250000 | `150.6 (146.2-161.9) -> 152.1 (147.7-155.8)` (1.010x) | `152.3 (148.0-158.8) -> 152.9 (149.5-160.9)` (1.004x) | `180.1 (172.2-186.4) -> 174.5 (166.4-181.3)` (0.969x) |
| `apply-map-vec` | 250000 | `162.8 (158.0-173.1) -> 161.2 (157.7-167.9)` (0.990x) | `164.4 (157.9-176.0) -> 164.6 (159.1-171.1)` (1.001x) | `183.1 (178.1-195.4) -> 181.4 (176.4-186.4)` (0.990x) |
| `apply-map-list` | 250000 | `157.0 (152.8-159.3) -> 157.9 (152.1-168.4)` (1.005x) | `156.5 (152.3-164.4) -> 156.4 (151.4-159.7)` (0.999x) | `181.3 (175.9-198.2) -> 180.7 (177.3-183.9)` (0.996x) |
| `apply-vec-vec` | 250000 | `103.7 (100.9-106.7) -> 103.4 (101.8-107.7)` (0.997x) | `111.5 (109.9-115.7) -> 111.2 (107.3-115.7)` (0.997x) | `120.5 (117.9-134.9) -> 120.0 (116.7-122.3)` (0.996x) |
| `apply-vec-list` | 250000 | `99.94 (98.79-104.6) -> 100.0 (98.04-110.2)` (1.001x) | `108.4 (103.7-114.3) -> 107.8 (102.5-114.3)` (0.994x) | `116.1 (112.7-123.7) -> 114.8 (112.7-117.8)` (0.989x) |
| `apply-var-vec` | 200000 | `167.3 (161.3-171.5) -> 167.2 (163.5-175.8)` (0.999x) | `174.1 (170.9-183.7) -> 174.8 (165.0-183.8)` (1.004x) | `185.2 (179.6-197.9) -> 183.4 (174.7-189.5)` (0.991x) |
| `apply-var-list` | 200000 | `162.1 (158.1-178.2) -> 162.6 (157.3-173.7)` (1.003x) | `170.1 (167.4-182.8) -> 168.3 (162.0-177.5)` (0.989x) | `180.9 (175.8-184.8) -> 176.5 (174.9-187.2)` (0.976x) |
| `apply-deftype-vec` | 200000 | `174.2 (168.2-180.7) -> 176.5 (168.4-184.7)` (1.014x) | `195.5 (192.2-200.6) -> 198.1 (192.2-203.7)` (1.013x) | `191.6 (188.3-197.1) -> 190.9 (188.7-198.7)` (0.997x) |
| `apply-deftype-list` | 200000 | `170.6 (165.6-183.6) -> 170.3 (167.1-189.0)` (0.998x) | `192.4 (187.6-199.4) -> 194.1 (185.8-207.8)` (1.009x) | `187.2 (181.0-203.5) -> 186.9 (182.2-196.7)` (0.998x) |
| `apply-record-vec` | 200000 | `176.3 (168.3-192.5) -> 175.3 (168.5-187.0)` (0.994x) | `196.4 (190.9-203.4) -> 201.1 (190.6-217.8)` (1.024x) | `194.6 (186.2-206.0) -> 192.4 (186.2-204.2)` (0.989x) |
| `apply-record-list` | 200000 | `171.7 (166.4-185.7) -> 169.1 (166.4-191.5)` (0.985x) | `194.9 (190.1-199.5) -> 195.9 (186.8-205.0)` (1.005x) | `188.6 (184.8-197.6) -> 185.9 (181.1-193.0)` (0.986x) |
| `apply-reify-vec` | 200000 | `174.8 (170.3-182.3) -> 173.7 (168.8-183.4)` (0.994x) | `196.6 (191.0-203.1) -> 197.7 (192.0-212.8)` (1.006x) | `177.9 (172.7-186.6) -> 178.7 (172.7-225.3)` (1.004x) |
| `apply-reify-list` | 200000 | `170.7 (166.0-180.7) -> 172.2 (166.7-178.4)` (1.009x) | `193.5 (186.2-203.3) -> 193.9 (187.4-197.5)` (1.002x) | `176.0 (169.8-181.7) -> 174.2 (170.4-225.0)` (0.990x) |
| `apply-reify-var-vec` | 150000 | `208.3 (202.2-217.2) -> 208.8 (203.5-218.4)` (1.002x) | `228.0 (214.8-236.8) -> 226.7 (215.2-240.4)` (0.995x) | `208.2 (200.7-211.5) -> 205.3 (201.7-236.4)` (0.986x) |
| `apply-reify-var-list` | 150000 | `207.8 (201.8-245.8) -> 204.1 (194.2-210.8)` (0.982x) | `219.3 (210.5-228.3) -> 217.2 (207.0-221.7)` (0.990x) | `203.3 (200.2-218.4) -> 199.9 (195.4-290.6)` (0.983x) |
| `apply-jsclass-vec` | 200000 | `174.2 (170.1-182.6) -> 180.0 (170.7-183.1)` (1.033x) | `200.2 (189.5-207.3) -> 198.4 (188.8-212.6)` (0.991x) | `174.3 (171.3-177.4) -> 174.6 (170.0-207.6)` (1.001x) |
| `apply-jsclass-list` | 200000 | `170.2 (166.2-174.5) -> 171.5 (165.8-174.4)` (1.008x) | `192.6 (189.2-199.6) -> 194.5 (189.7-205.4)` (1.010x) | `173.6 (165.4-179.3) -> 170.4 (165.8-180.4)` (0.982x) |
| `apply-jssub-vec` | 200000 | `174.9 (169.9-182.4) -> 176.9 (168.9-185.5)` (1.011x) | `200.4 (191.9-208.1) -> 198.6 (194.5-209.2)` (0.991x) | `175.3 (171.9-181.1) -> 176.3 (168.3-182.0)` (1.006x) |
| `apply-jssub-list` | 200000 | `173.3 (164.9-181.1) -> 170.3 (167.0-174.5)` (0.983x) | `197.1 (189.7-203.4) -> 195.0 (186.9-206.6)` (0.990x) | `170.8 (166.2-179.8) -> 173.0 (170.3-175.5)` (1.013x) |

##### Group `on` / Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `apply-fn-vec` | 250000 | `18.80 (18.04-19.26) -> 19.13 (17.99-20.31)` (1.018x) | `19.26 (18.75-19.90) -> 19.24 (18.55-21.31)` (0.999x) | `24.90 (23.61-25.26) -> 25.06 (23.68-26.55)` (1.006x) |
| `apply-fn-list` | 250000 | `13.40 (12.81-16.56) -> 13.27 (12.47-14.08)` (0.991x) | `16.81 (16.29-18.01) -> 16.91 (15.79-19.00)` (1.006x) | `21.06 (20.65-21.26) -> 20.73 (19.75-21.73)` (0.984x) |
| `apply-kw-vec` | 250000 | `22.53 (21.44-24.29) -> 22.95 (22.25-23.62)` (1.019x) | `26.48 (24.80-30.60) -> 26.30 (25.12-29.32)` (0.993x) | `26.22 (25.00-27.81) -> 26.38 (25.19-26.98)` (1.006x) |
| `apply-kw-list` | 250000 | `17.30 (16.26-19.36) -> 17.60 (16.34-18.21)` (1.018x) | `15.95 (14.80-16.80) -> 15.72 (15.53-16.44)` (0.985x) | `25.78 (24.71-28.19) -> 26.01 (24.94-27.45)` (1.009x) |
| `apply-map-vec` | 250000 | `22.91 (21.89-26.13) -> 22.72 (21.70-27.18)` (0.991x) | `27.65 (26.59-30.18) -> 28.21 (26.91-29.56)` (1.020x) | `29.49 (27.96-30.38) -> 29.10 (28.58-31.99)` (0.987x) |
| `apply-map-list` | 250000 | `17.95 (16.66-18.58) -> 17.56 (16.74-18.41)` (0.978x) | `19.69 (18.81-20.47) -> 19.90 (18.76-20.31)` (1.011x) | `27.75 (27.06-28.65) -> 27.93 (26.66-29.75)` (1.007x) |
| `apply-vec-vec` | 250000 | `19.72 (18.57-20.51) -> 19.86 (19.07-20.99)` (1.007x) | `22.29 (21.54-24.16) -> 22.51 (20.54-25.45)` (1.010x) | `20.34 (19.27-21.19) -> 20.17 (19.55-21.17)` (0.991x) |
| `apply-vec-list` | 250000 | `13.47 (12.79-14.58) -> 13.25 (12.85-14.14)` (0.983x) | `12.54 (12.35-13.77) -> 12.46 (12.23-12.76)` (0.994x) | `16.21 (15.49-17.11) -> 16.17 (15.72-16.66)` (0.997x) |
| `apply-var-vec` | 200000 | `29.92 (29.19-31.24) -> 30.01 (28.78-32.53)` (1.003x) | `44.95 (42.79-45.80) -> 44.28 (42.95-47.13)` (0.985x) | `43.35 (42.08-45.40) -> 43.81 (42.05-47.19)` (1.011x) |
| `apply-var-list` | 200000 | `23.40 (22.71-24.35) -> 23.44 (22.30-24.87)` (1.001x) | `37.11 (36.13-38.46) -> 36.69 (35.83-37.76)` (0.989x) | `42.07 (40.86-45.23) -> 41.48 (41.21-44.18)` (0.986x) |
| `apply-deftype-vec` | 200000 | `22.78 (21.55-23.34) -> 22.44 (21.10-25.51)` (0.985x) | `38.21 (36.51-39.21) -> 37.48 (35.99-40.25)` (0.981x) | `34.26 (33.35-36.77) -> 34.68 (34.06-35.54)` (1.012x) |
| `apply-deftype-list` | 200000 | `16.92 (16.08-17.51) -> 16.48 (15.79-22.08)` (0.974x) | `34.10 (32.80-35.15) -> 33.82 (32.80-34.90)` (0.992x) | `32.10 (30.95-33.74) -> 32.78 (31.58-34.50)` (1.021x) |
| `apply-record-vec` | 200000 | `22.67 (21.34-23.37) -> 22.74 (21.28-23.77)` (1.003x) | `36.47 (34.31-37.79) -> 35.56 (34.46-38.20)` (0.975x) | `34.93 (33.00-37.86) -> 34.99 (33.57-38.06)` (1.002x) |
| `apply-record-list` | 200000 | `16.36 (15.98-18.05) -> 16.29 (15.76-17.57)` (0.996x) | `33.36 (33.14-35.49) -> 33.04 (31.60-34.48)` (0.991x) | `35.25 (34.21-36.19) -> 35.30 (33.76-36.39)` (1.001x) |
| `apply-reify-vec` | 200000 | `23.42 (22.48-25.70) -> 22.48 (21.96-26.25)` (0.960x) | `35.91 (33.88-36.50) -> 35.48 (33.03-38.47)` (0.988x) | `25.92 (25.21-26.62) -> 25.89 (24.86-31.41)` (0.999x) |
| `apply-reify-list` | 200000 | `16.85 (16.20-21.13) -> 16.55 (15.79-17.79)` (0.982x) | `33.53 (31.98-34.71) -> 33.75 (32.15-34.57)` (1.007x) | `27.49 (25.66-29.06) -> 27.79 (27.08-28.81)` (1.011x) |
| `apply-reify-var-vec` | 150000 | `56.43 (54.46-59.26) -> 56.39 (54.71-64.33)` (0.999x) | `57.56 (56.87-59.90) -> 58.27 (56.94-60.49)` (1.012x) | `50.63 (48.06-51.26) -> 51.21 (48.76-60.00)` (1.011x) |
| `apply-reify-var-list` | 150000 | `50.62 (48.67-52.98) -> 50.85 (48.86-53.69)` (1.005x) | `52.06 (49.61-53.51) -> 52.30 (48.86-55.53)` (1.005x) | `54.51 (52.01-57.81) -> 53.61 (52.09-57.56)` (0.984x) |
| `apply-jsclass-vec` | 200000 | `23.21 (21.24-24.66) -> 22.71 (21.09-23.71)` (0.979x) | `34.43 (33.70-36.60) -> 35.52 (34.23-37.62)` (1.032x) | `16.24 (15.57-16.84) -> 16.19 (15.68-17.09)` (0.997x) |
| `apply-jsclass-list` | 200000 | `17.07 (15.81-20.36) -> 17.30 (16.48-20.48)` (1.014x) | `33.23 (31.47-34.91) -> 33.99 (31.96-34.97)` (1.023x) | `19.80 (19.06-20.93) -> 19.91 (18.71-21.62)` (1.006x) |
| `apply-jssub-vec` | 200000 | `22.81 (21.47-23.91) -> 22.55 (22.05-24.00)` (0.989x) | `34.11 (32.05-36.88) -> 36.16 (33.75-38.46)` (1.060x) | `23.88 (23.40-26.69) -> 24.29 (23.05-26.75)` (1.017x) |
| `apply-jssub-list` | 200000 | `16.56 (15.98-20.62) -> 17.13 (15.77-18.40)` (1.035x) | `33.83 (32.11-34.95) -> 34.08 (32.02-36.23)` (1.007x) | `16.38 (15.83-18.20) -> 16.55 (15.93-18.78)` (1.010x) |

#### Group `create` — (iv) specify! IFn and runtime reify IFn creation (extend-type live)

##### Group `create` / Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `specify-no-ifn-class` | 20000 | `1336 (1256-1438) -> 1340 (1281-1365)` (1.003x) | `1346 (1247-1465) -> 1372 (1289-1517)` (1.019x) | `1098 (1059-1204) -> 1089 (1075-1303)` (0.992x) |
| `specify-ext-class` | 20000 | `1356 (1276-1388) -> 1358 (1255-1393)` (1.001x) | `1188 (1144-1253) -> 1224 (1173-1257)` (1.030x) | `1282 (1228-1435) -> 1342 (1274-1530)` (1.047x) |
| `specify-ext-sub` | 20000 | `1346 (1284-1428) -> 1342 (1289-1386)` (0.997x) | `1085 (1050-1191) -> 1098 (1053-1198)` (1.012x) | `1113 (1048-1166) -> 1108 (1039-1344)` (0.995x) |
| `specify-deftype` | 20000 | `1348 (1264-1442) -> 1350 (1270-1385)` (1.001x) | `1347 (1270-1387) -> 1352 (1307-1423)` (1.004x) | `1252 (1179-1334) -> 1208 (1160-1363)` (0.965x) |
| `specify-plain-obj` | 20000 | `1489 (1411-1742) -> 1483 (1436-1603)` (0.996x) | `1263 (1214-1310) -> 1246 (1204-1337)` (0.986x) | `1468 (1398-1675) -> 1467 (1410-2067)` (0.999x) |
| `reify-ifn-create` | 50000 | `491.6 (483.9-539.4) -> 491.4 (469.4-508.8)` (1.000x) | `489.0 (474.8-515.0) -> 483.6 (474.4-510.9)` (0.989x) | `488.1 (475.2-511.7) -> 501.8 (478.9-612.6)` (1.028x) |

##### Group `create` / Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `specify-no-ifn-class` | 20000 | `1323 (1217-1409) -> 1290 (1197-1364)` (0.975x) | `1321 (1269-1361) -> 1325 (1235-1408)` (1.003x) | `1082 (1029-1156) -> 1077 (1026-1134)` (0.995x) |
| `specify-ext-class` | 20000 | `1303 (1229-1464) -> 1318 (1248-1409)` (1.012x) | `1168 (1091-1246) -> 1208 (1120-1247)` (1.035x) | `1273 (1216-1402) -> 1291 (1155-1412)` (1.014x) |
| `specify-ext-sub` | 20000 | `1301 (1221-1377) -> 1346 (1197-1403)` (1.034x) | `1047 (1014-1119) -> 1047 (1009-1080)` (1.000x) | `1050 (1002-1080) -> 1050 (1008-1112)` (1.000x) |
| `specify-deftype` | 20000 | `1294 (1198-1450) -> 1315 (1193-1397)` (1.016x) | `1319 (1241-1440) -> 1218 (1140-1298)` (0.924x) | `1158 (1115-1195) -> 1181 (1129-1259)` (1.020x) |
| `specify-plain-obj` | 20000 | `1476 (1344-1629) -> 1436 (1336-1562)` (0.972x) | `1247 (1171-1283) -> 1211 (1142-1248)` (0.971x) | `1473 (1368-1494) -> 1431 (1332-1513)` (0.972x) |
| `reify-ifn-create` | 50000 | `447.4 (428.6-485.9) -> 445.1 (427.7-464.0)` (0.995x) | `432.3 (417.1-442.2) -> 424.0 (415.7-442.2)` (0.981x) | `438.8 (418.0-457.3) -> 438.9 (429.2-466.4)` (1.000x) |


#### Every row at >= 1.02x slower (45/510 rows)

| Group | Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? | All 3 orders |
|---|---|---|---|---:|---:|---:|---:|---|---|
| `off` | `none` | `mix-fwd` | `deftype-ifn-call` | 400000 | 50.60 (47.72-53.39) | 51.66 (48.95-73.46) | 1.021x | overlap | iso=0.985x (faster), mix-fwd=1.021x (slower), mix-rev=0.985x (faster) |
| `off` | `none` | `mix-fwd` | `reify-ifn-call` | 400000 | 50.91 (48.90-52.78) | 52.07 (49.00-68.01) | 1.023x | overlap | iso=0.993x (faster), mix-fwd=1.023x (slower), mix-rev=0.981x (faster) |
| `off` | `none` | `mix-fwd` | `record-ifn-call` | 400000 | 50.54 (48.40-52.44) | 51.70 (49.27-57.12) | 1.023x | overlap | iso=1.004x (slower), mix-fwd=1.023x (slower), mix-rev=0.994x (faster) |
| `off` | `none` | `iso` | `keyword-call` | 500000 | 35.36 (34.14-38.27) | 36.40 (34.00-39.44) | 1.029x | overlap | iso=1.029x (slower), mix-fwd=1.032x (slower), mix-rev=0.983x (faster) |
| `off` | `none` | `mix-fwd` | `keyword-call` | 500000 | 35.53 (33.92-38.92) | 36.68 (35.53-39.63) | 1.032x | overlap | iso=1.029x (slower), mix-fwd=1.032x (slower), mix-rev=0.983x (faster) |
| `off` | `none` | `mix-fwd` | `map-call` | 500000 | 40.15 (39.18-42.50) | 41.48 (39.98-48.68) | 1.033x | overlap | iso=1.002x (slower), mix-fwd=1.033x (slower), mix-rev=0.988x (faster) |
| `off` | `none` | `mix-fwd` | `metafn-call` | 400000 | 41.66 (40.37-44.10) | 43.32 (41.43-53.77) | 1.040x | overlap | iso=1.016x (slower), mix-fwd=1.040x (slower), mix-rev=0.966x (faster) |
| `off` | `none` | `mix-fwd` | `jsclass-single-call` | 400000 | 39.32 (38.33-41.15) | 40.78 (39.55-43.25) | 1.037x | overlap | iso=0.998x (faster), mix-fwd=1.037x (slower), mix-rev=0.988x (faster) |
| `off` | `none` | `mix-fwd` | `var-held-call` | 300000 | 46.68 (45.82-49.72) | 48.48 (46.66-70.99) | 1.039x | overlap | iso=1.013x (slower), mix-fwd=1.039x (slower), mix-rev=0.978x (faster) |
| `off` | `none` | `mix-fwd` | `apply-vec-list` | 250000 | 106.6 (104.4-110.2) | 109.5 (105.8-118.0) | 1.027x | overlap | iso=1.012x (slower), mix-fwd=1.027x (slower), mix-rev=0.994x (faster) |
| `off` | `advanced` | `mix-fwd` | `reify-ifn-call` | 400000 | 13.92 (13.35-15.86) | 14.64 (13.74-15.96) | 1.052x | overlap | iso=1.004x (slower), mix-fwd=1.052x (slower), mix-rev=0.970x (faster) |
| `off` | `advanced` | `mix-fwd` | `record-ifn-call` | 400000 | 13.82 (13.61-14.47) | 14.16 (13.59-14.50) | 1.025x | overlap | iso=0.988x (faster), mix-fwd=1.025x (slower), mix-rev=0.989x (faster) |
| `off` | `advanced` | `mix-fwd` | `metafn-call` | 400000 | 5.26 (5.02-5.49) | 5.50 (5.19-5.74) | 1.046x | overlap | iso=1.004x (slower), mix-fwd=1.046x (slower), mix-rev=1.048x (slower) |
| `off` | `advanced` | `mix-rev` | `metafn-call` | 400000 | 5.21 (4.96-5.51) | 5.46 (5.14-6.33) | 1.048x | overlap | iso=1.004x (slower), mix-fwd=1.046x (slower), mix-rev=1.048x (slower) |
| `off` | `advanced` | `iso` | `ifn-miss-obj` | 400000 | 22.41 (21.05-23.14) | 22.93 (22.18-23.68) | 1.023x | overlap | iso=1.023x (slower), mix-fwd=0.997x (faster), mix-rev=1.026x (slower) |
| `off` | `advanced` | `mix-rev` | `ifn-miss-obj` | 400000 | 59.87 (58.35-62.92) | 61.45 (59.16-69.58) | 1.026x | overlap | iso=1.023x (slower), mix-fwd=0.997x (faster), mix-rev=1.026x (slower) |
| `off` | `advanced` | `iso` | `ifn-miss-num` | 400000 | 23.79 (23.11-24.44) | 24.28 (23.18-25.79) | 1.020x | overlap | iso=1.020x (slower), mix-fwd=0.994x (faster), mix-rev=0.990x (faster) |
| `off` | `advanced` | `iso` | `ifn-miss-cls` | 400000 | 21.93 (19.54-23.10) | 22.43 (21.60-22.83) | 1.022x | overlap | iso=1.022x (slower), mix-fwd=0.988x (faster), mix-rev=1.004x (slower) |
| `off` | `advanced` | `mix-fwd` | `apply-map-list` | 250000 | 16.87 (15.88-18.05) | 17.22 (15.72-18.14) | 1.021x | overlap | iso=1.013x (slower), mix-fwd=1.021x (slower), mix-rev=1.005x (slower) |
| `off` | `advanced` | `iso` | `apply-vec-list` | 250000 | 13.22 (12.68-16.14) | 13.67 (13.13-16.33) | 1.034x | overlap | iso=1.034x (slower), mix-fwd=1.006x (slower), mix-rev=0.989x (faster) |
| `off` | `advanced` | `mix-fwd` | `apply-reify-list` | 200000 | 32.86 (32.36-35.01) | 33.60 (31.62-34.24) | 1.023x | overlap | iso=0.991x (faster), mix-fwd=1.023x (slower), mix-rev=0.985x (faster) |
| `off` | `advanced` | `mix-fwd` | `apply-jsclass-vec` | 200000 | 34.29 (33.57-36.02) | 35.86 (33.78-37.13) | 1.046x | overlap | iso=0.992x (faster), mix-fwd=1.046x (slower), mix-rev=1.016x (slower) |
| `off` | `advanced` | `mix-fwd` | `apply-jsclass-list` | 200000 | 32.65 (30.76-34.43) | 33.49 (32.60-36.86) | 1.026x | overlap | iso=0.999x (faster), mix-fwd=1.026x (slower), mix-rev=1.019x (slower) |
| `off` | `advanced` | `mix-fwd` | `apply-jssub-vec` | 200000 | 34.21 (32.36-36.62) | 35.94 (33.72-36.98) | 1.051x | overlap | iso=1.004x (slower), mix-fwd=1.051x (slower), mix-rev=0.994x (faster) |
| `off` | `advanced` | `mix-rev` | `apply-jssub-list` | 200000 | 16.61 (16.10-17.27) | 16.99 (15.87-18.83) | 1.022x | overlap | iso=1.012x (slower), mix-fwd=1.002x (slower), mix-rev=1.022x (slower) |
| `reify-array` | `none` | `mix-fwd` | `apply-jsclass-list` | 200000 | 193.5 (186.3-211.6) | 197.5 (192.0-203.8) | 1.021x | overlap | iso=1.001x (slower), mix-fwd=1.021x (slower), mix-rev=1.002x (slower) |
| `reify-array` | `advanced` | `iso` | `apply-fn-vec` | 250000 | 18.29 (17.72-21.14) | 19.10 (17.81-39.42) | 1.044x | overlap | iso=1.044x (slower), mix-fwd=0.987x (faster), mix-rev=1.009x (slower) |
| `reify-array` | `advanced` | `iso` | `apply-kw-vec` | 250000 | 23.14 (21.28-25.41) | 23.60 (21.75-26.71) | 1.020x | overlap | iso=1.020x (slower), mix-fwd=1.003x (slower), mix-rev=0.999x (faster) |
| `reify-array` | `advanced` | `mix-fwd` | `apply-jsclass-vec` | 200000 | 34.67 (32.96-36.29) | 35.60 (33.68-37.25) | 1.027x | overlap | iso=0.992x (faster), mix-fwd=1.027x (slower), mix-rev=0.997x (faster) |
| `reify-array` | `advanced` | `mix-rev` | `apply-jsclass-list` | 200000 | 19.69 (19.06-21.09) | 20.41 (18.75-22.81) | 1.036x | overlap | iso=1.003x (slower), mix-fwd=1.019x (slower), mix-rev=1.036x (slower) |
| `on` | `none` | `mix-fwd` | `apply-fn-list` | 250000 | 155.9 (151.9-160.8) | 159.8 (151.0-161.6) | 1.025x | overlap | iso=1.011x (slower), mix-fwd=1.025x (slower), mix-rev=0.981x (faster) |
| `on` | `none` | `mix-fwd` | `apply-record-vec` | 200000 | 196.4 (190.9-203.4) | 201.1 (190.6-217.8) | 1.024x | overlap | iso=0.994x (faster), mix-fwd=1.024x (slower), mix-rev=0.989x (faster) |
| `on` | `none` | `iso` | `apply-jsclass-vec` | 200000 | 174.2 (170.1-182.6) | 180.0 (170.7-183.1) | 1.033x | overlap | iso=1.033x (slower), mix-fwd=0.991x (faster), mix-rev=1.001x (slower) |
| `on` | `advanced` | `mix-fwd` | `apply-map-vec` | 250000 | 27.65 (26.59-30.18) | 28.21 (26.91-29.56) | 1.020x | overlap | iso=0.991x (faster), mix-fwd=1.020x (slower), mix-rev=0.987x (faster) |
| `on` | `advanced` | `mix-rev` | `apply-deftype-list` | 200000 | 32.10 (30.95-33.74) | 32.78 (31.58-34.50) | 1.021x | overlap | iso=0.974x (faster), mix-fwd=0.992x (faster), mix-rev=1.021x (slower) |
| `on` | `advanced` | `mix-fwd` | `apply-jsclass-vec` | 200000 | 34.43 (33.70-36.60) | 35.52 (34.23-37.62) | 1.032x | overlap | iso=0.979x (faster), mix-fwd=1.032x (slower), mix-rev=0.997x (faster) |
| `on` | `advanced` | `mix-fwd` | `apply-jsclass-list` | 200000 | 33.23 (31.47-34.91) | 33.99 (31.96-34.97) | 1.023x | overlap | iso=1.014x (slower), mix-fwd=1.023x (slower), mix-rev=1.006x (slower) |
| `on` | `advanced` | `mix-fwd` | `apply-jssub-vec` | 200000 | 34.11 (32.05-36.88) | 36.16 (33.75-38.46) | 1.060x | overlap | iso=0.989x (faster), mix-fwd=1.060x (slower), mix-rev=1.017x (slower) |
| `on` | `advanced` | `iso` | `apply-jssub-list` | 200000 | 16.56 (15.98-20.62) | 17.13 (15.77-18.40) | 1.035x | overlap | iso=1.035x (slower), mix-fwd=1.007x (slower), mix-rev=1.010x (slower) |
| `create` | `none` | `mix-fwd` | `specify-ext-class` | 20000 | 1188 (1144-1253) | 1224 (1173-1257) | 1.030x | overlap | iso=1.001x (slower), mix-fwd=1.030x (slower), mix-rev=1.047x (slower) |
| `create` | `none` | `mix-rev` | `specify-ext-class` | 20000 | 1282 (1228-1435) | 1342 (1274-1530) | 1.047x | overlap | iso=1.001x (slower), mix-fwd=1.030x (slower), mix-rev=1.047x (slower) |
| `create` | `none` | `mix-rev` | `reify-ifn-create` | 50000 | 488.1 (475.2-511.7) | 501.8 (478.9-612.6) | 1.028x | overlap | iso=1.000x (same), mix-fwd=0.989x (faster), mix-rev=1.028x (slower) |
| `create` | `advanced` | `mix-fwd` | `specify-ext-class` | 20000 | 1168 (1091-1246) | 1208 (1120-1247) | 1.035x | overlap | iso=1.012x (slower), mix-fwd=1.035x (slower), mix-rev=1.014x (slower) |
| `create` | `advanced` | `iso` | `specify-ext-sub` | 20000 | 1301 (1221-1377) | 1346 (1197-1403) | 1.034x | overlap | iso=1.034x (slower), mix-fwd=1.000x (same), mix-rev=1.000x (same) |
| `create` | `advanced` | `mix-rev` | `specify-deftype` | 20000 | 1158 (1115-1195) | 1181 (1129-1259) | 1.020x | overlap | iso=1.016x (slower), mix-fwd=0.924x (faster), mix-rev=1.020x (slower) |

### `apply-bench.bb` timings — all 81 cases (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/apply-bench.bb --base target/bench/light-cljs-master-a9ff9116 --branch target/bench/light-cljs-branch-4e5e87b0 --allow-same-probe --rounds 11` (1-min load average (unreserved): compile 3.37, run 3.16 -> 2.48; Checksums: 81/81 identical across base, branch, levels, modes, and rounds). Summary: 0/486 rows non-overlapping slower, 0/486 rows non-overlapping faster.

Focused `--only specify-create,host-var-vec-2,host-var-list-2` verification (`4e5e87b0f` vs. `a9ff9116f`, 1-min load average (unreserved): compile 2.88, run 2.88 -> 3.37; Summary: 0/18 rows non-overlapping slower, 0/18 rows non-overlapping faster.) and `master`-vs-`master` control (`a9ff9116f` vs. `a9ff9116f`, 1-min load average (unreserved): compile 2.85, run 2.86 -> 3.12; Summary: 0/18 rows non-overlapping slower, 0/18 rows non-overlapping faster.) are summarized in **Known costs** above.

#### Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `116.1 (109.2-122.8) -> 116.4 (111.7-126.4)` (1.002x) | `117.9 (112.0-148.6) -> 118.8 (115.2-127.1)` (1.008x) | `166.7 (160.2-179.5) -> 166.6 (159.9-175.5)` (1.000x) |
| `plain-vec-21` | 100000 | `261.9 (254.5-284.2) -> 262.0 (254.7-280.5)` (1.000x) | `261.7 (250.1-278.1) -> 259.6 (254.5-272.2)` (0.992x) | `352.2 (332.3-364.1) -> 350.9 (335.7-367.4)` (0.996x) |
| `plain-vec-25` | 100000 | `259.4 (254.3-273.5) -> 259.7 (254.7-283.8)` (1.001x) | `239.0 (225.8-243.5) -> 238.1 (227.5-248.4)` (0.996x) | `348.5 (332.9-364.1) -> 347.2 (336.9-369.9)` (0.996x) |
| `plain-list-2` | 500000 | `110.7 (104.9-115.3) -> 110.6 (105.1-116.6)` (0.999x) | `133.7 (127.8-144.0) -> 135.7 (131.2-139.8)` (1.015x) | `155.5 (145.1-161.4) -> 156.1 (145.1-158.5)` (1.004x) |
| `plain-list-21` | 100000 | `144.9 (141.6-155.9) -> 147.3 (139.1-311.4)` (1.017x) | `160.5 (153.6-168.8) -> 160.8 (151.2-171.4)` (1.001x) | `160.7 (150.8-170.5) -> 156.6 (152.4-167.4)` (0.974x) |
| `plain-list-25` | 100000 | `148.8 (141.0-159.6) -> 144.6 (140.8-157.3)` (0.972x) | `142.4 (131.2-146.3) -> 139.2 (135.3-145.9)` (0.978x) | `163.3 (151.3-170.4) -> 161.2 (155.2-169.8)` (0.987x) |
| `plain-lazy-2` | 100000 | `134.2 (128.5-154.6) -> 138.6 (128.7-143.0)` (1.032x) | `156.3 (153.3-168.4) -> 159.2 (152.8-172.9)` (1.019x) | `178.2 (167.9-188.5) -> 176.9 (169.5-188.9)` (0.993x) |
| `plain-lazy-25` | 100000 | `217.9 (212.9-291.2) -> 222.5 (211.1-241.0)` (1.021x) | `293.7 (281.6-314.3) -> 296.3 (285.5-308.5)` (1.009x) | `260.9 (254.7-277.3) -> 262.5 (253.3-271.6)` (1.006x) |
| `plain-var-lazy` | 100000 | `183.3 (177.0-209.8) -> 185.0 (176.8-193.2)` (1.009x) | `228.1 (221.3-243.7) -> 232.7 (220.0-240.6)` (1.020x) | `220.5 (209.9-231.1) -> 220.7 (209.1-226.0)` (1.001x) |
| `var-vec-2` | 300000 | `122.9 (118.8-133.1) -> 124.2 (119.3-132.9)` (1.011x) | `151.2 (147.2-161.1) -> 156.3 (147.5-170.6)` (1.033x) | `179.0 (168.9-186.7) -> 178.9 (174.5-187.9)` (1.000x) |
| `var-vec-25` | 80000 | `280.1 (269.7-292.2) -> 275.3 (267.5-295.4)` (0.983x) | `284.3 (279.5-302.6) -> 287.4 (272.5-299.7)` (1.011x) | `379.0 (361.0-402.0) -> 378.6 (364.4-391.2)` (0.999x) |
| `var-list-2` | 200000 | `119.3 (116.5-125.3) -> 117.5 (112.7-126.3)` (0.985x) | `139.8 (133.4-144.0) -> 143.7 (134.1-146.6)` (1.028x) | `166.4 (159.9-185.0) -> 170.0 (161.2-177.5)` (1.022x) |
| `var-list-25` | 80000 | `160.9 (154.9-171.8) -> 162.0 (154.5-167.6)` (1.007x) | `170.6 (164.4-182.4) -> 173.3 (161.7-183.0)` (1.016x) | `188.6 (178.8-207.1) -> 185.7 (181.4-191.7)` (0.985x) |
| `var-lazy-2` | 100000 | `144.5 (137.9-150.5) -> 143.9 (137.9-153.9)` (0.996x) | `163.8 (160.5-168.9) -> 162.7 (158.9-173.3)` (0.993x) | `193.6 (184.7-204.3) -> 193.6 (186.7-204.3)` (0.999x) |
| `var-lazy-25` | 80000 | `239.3 (231.8-282.0) -> 236.7 (230.9-256.1)` (0.989x) | `267.8 (258.9-296.4) -> 270.2 (257.1-285.8)` (1.009x) | `282.0 (273.4-307.5) -> 282.1 (271.8-288.3)` (1.000x) |
| `var-variadic-lazy` | 80000 | `198.4 (193.1-209.0) -> 200.5 (195.8-209.4)` (1.011x) | `218.2 (207.6-241.2) -> 216.8 (212.4-230.9)` (0.994x) | `241.9 (232.4-250.7) -> 244.2 (230.6-257.0)` (1.010x) |
| `kw-vec-2` | 300000 | `112.2 (109.6-124.4) -> 112.4 (108.9-133.0)` (1.002x) | `166.3 (159.7-171.6) -> 165.9 (161.2-176.9)` (0.997x) | `172.3 (166.0-186.6) -> 172.3 (167.8-179.7)` (1.000x) |
| `kw-list-2` | 300000 | `105.1 (100.9-109.4) -> 105.9 (102.1-111.8)` (1.007x) | `149.8 (144.0-160.0) -> 149.8 (143.2-161.3)` (1.000x) | `160.1 (154.4-168.3) -> 160.3 (157.8-168.1)` (1.001x) |
| `map-vec-2` | 300000 | `112.5 (109.4-121.2) -> 113.6 (107.9-123.2)` (1.010x) | `163.7 (155.3-170.0) -> 159.7 (154.7-173.0)` (0.975x) | `171.3 (165.0-177.9) -> 169.9 (167.1-181.1)` (0.992x) |
| `map-list-2` | 300000 | `104.7 (100.4-113.1) -> 104.3 (99.93-109.0)` (0.996x) | `148.3 (141.7-154.5) -> 149.4 (141.5-158.7)` (1.007x) | `161.8 (154.5-168.6) -> 158.9 (153.2-166.8)` (0.982x) |
| `rec-vec-2` | 300000 | `125.9 (119.3-133.0) -> 129.3 (120.4-152.4)` (1.028x) | `186.5 (175.3-211.4) -> 184.8 (179.1-192.9)` (0.991x) | `187.8 (176.9-197.4) -> 188.4 (184.1-197.1)` (1.003x) |
| `rec-list-2` | 300000 | `120.1 (113.7-131.5) -> 117.6 (115.0-126.8)` (0.979x) | `171.6 (163.0-184.6) -> 169.1 (162.8-177.8)` (0.986x) | `173.4 (166.4-180.7) -> 175.9 (169.3-196.5)` (1.014x) |
| `dt-fix-vec-2` | 300000 | `128.0 (120.8-131.4) -> 128.1 (122.7-141.0)` (1.000x) | `191.9 (182.8-193.7) -> 192.4 (183.0-195.7)` (1.003x) | `184.6 (176.2-195.1) -> 187.2 (179.8-191.7)` (1.014x) |
| `dt-fix-list-2` | 300000 | `118.8 (114.5-133.0) -> 118.3 (114.9-126.0)` (0.996x) | `176.7 (168.0-184.7) -> 176.2 (168.5-188.0)` (0.997x) | `173.3 (165.7-182.0) -> 173.3 (166.4-177.5)` (0.999x) |
| `mm-vec-2` | 200000 | `194.2 (190.8-201.3) -> 199.0 (191.5-204.5)` (1.025x) | `287.0 (274.9-301.9) -> 283.3 (276.3-301.7)` (0.987x) | `252.2 (246.9-261.5) -> 258.3 (247.0-265.7)` (1.024x) |
| `mm-list-2` | 200000 | `192.9 (182.3-203.5) -> 188.8 (180.4-213.0)` (0.979x) | `264.2 (251.0-275.8) -> 262.2 (257.2-274.4)` (0.992x) | `244.9 (236.1-258.1) -> 245.6 (237.4-253.8)` (1.003x) |
| `reify-var-vec-2` | 200000 | `165.8 (160.3-176.1) -> 165.4 (157.5-176.1)` (0.998x) | `226.6 (215.9-241.4) -> 229.3 (217.4-241.9)` (1.012x) | `219.6 (209.2-228.1) -> 218.4 (206.9-232.6)` (0.995x) |
| `reify-var-list-2` | 200000 | `158.2 (154.7-164.9) -> 157.1 (152.4-169.1)` (0.993x) | `215.3 (207.9-230.7) -> 218.1 (207.8-237.0)` (1.013x) | `208.9 (196.8-251.3) -> 207.9 (197.8-219.7)` (0.995x) |
| `reify-var-vec-3` | 200000 | `192.4 (185.3-198.8) -> 192.6 (183.3-202.2)` (1.001x) | `274.5 (263.8-299.4) -> 273.9 (261.6-293.3)` (0.998x) | `259.0 (250.6-272.3) -> 260.2 (249.0-273.1)` (1.005x) |
| `reify-var-list-3` | 200000 | `182.2 (174.1-186.8) -> 182.4 (174.1-183.3)` (1.001x) | `253.8 (244.6-276.8) -> 252.0 (242.0-272.3)` (0.993x) | `242.9 (231.1-254.1) -> 247.0 (233.5-270.9)` (1.017x) |
| `reify-var-vec-6` | 200000 | `203.8 (191.8-209.0) -> 201.8 (192.4-210.8)` (0.990x) | `330.5 (315.7-350.0) -> 333.0 (317.3-348.2)` (1.008x) | `320.0 (306.4-330.2) -> 324.0 (306.4-329.2)` (1.013x) |
| `reify-var-list-6` | 200000 | `182.3 (175.3-187.7) -> 181.6 (175.5-190.5)` (0.996x) | `296.1 (284.3-315.6) -> 297.6 (284.4-310.4)` (1.005x) | `285.5 (274.9-303.8) -> 286.0 (271.4-299.3)` (1.002x) |
| `reify-var-vec-21` | 100000 | `363.7 (351.1-387.2) -> 360.4 (343.8-386.6)` (0.991x) | `726.6 (705.7-754.2) -> 732.7 (692.4-773.0)` (1.008x) | `702.9 (659.0-717.3) -> 689.5 (661.8-725.4)` (0.981x) |
| `reify-var-list-21` | 100000 | `316.5 (305.1-330.1) -> 310.0 (301.0-331.5)` (0.979x) | `612.6 (585.0-637.2) -> 598.9 (569.1-626.1)` (0.978x) | `592.6 (563.3-626.1) -> 571.4 (557.7-606.7)` (0.964x) |
| `reify-var-vec-25` | 100000 | `389.5 (378.4-421.4) -> 390.0 (372.0-410.4)` (1.001x) | `812.8 (780.5-836.6) -> 811.7 (769.8-846.5)` (0.999x) | `779.2 (750.0-867.9) -> 778.9 (739.9-815.9)` (1.000x) |
| `reify-var-list-25` | 100000 | `339.1 (322.9-357.4) -> 335.4 (319.8-350.9)` (0.989x) | `680.4 (648.7-731.1) -> 670.4 (643.0-710.2)` (0.985x) | `659.5 (634.6-708.2) -> 660.9 (632.8-675.9)` (1.002x) |
| `deftype-var-vec-2` | 200000 | `163.2 (159.7-178.8) -> 163.2 (158.3-173.2)` (1.000x) | `227.7 (215.1-243.4) -> 225.7 (216.8-239.0)` (0.991x) | `218.7 (206.4-228.6) -> 212.4 (208.9-224.3)` (0.971x) |
| `deftype-var-list-2` | 200000 | `158.8 (153.0-170.7) -> 159.5 (152.0-169.6)` (1.005x) | `216.7 (206.5-237.2) -> 213.3 (206.3-227.5)` (0.984x) | `203.8 (194.8-213.4) -> 205.7 (198.4-210.6)` (1.010x) |
| `deftype-var-vec-3` | 200000 | `192.2 (186.6-199.5) -> 190.2 (184.2-198.4)` (0.989x) | `274.1 (261.1-298.8) -> 272.6 (262.5-289.5)` (0.994x) | `254.3 (244.0-267.6) -> 257.0 (248.5-267.4)` (1.010x) |
| `deftype-var-list-3` | 200000 | `185.7 (173.8-197.0) -> 183.5 (174.7-190.0)` (0.988x) | `250.9 (243.0-268.3) -> 253.6 (239.3-268.4)` (1.011x) | `243.3 (228.5-251.2) -> 241.0 (232.8-248.7)` (0.991x) |
| `deftype-var-vec-6` | 200000 | `204.1 (192.1-212.0) -> 201.6 (196.2-209.6)` (0.988x) | `331.2 (316.1-356.1) -> 331.3 (316.4-353.5)` (1.000x) | `316.9 (305.8-334.2) -> 320.9 (308.5-331.4)` (1.013x) |
| `deftype-var-list-6` | 200000 | `183.9 (175.0-193.3) -> 181.1 (175.2-208.1)` (0.984x) | `302.9 (288.1-313.0) -> 297.1 (284.9-315.5)` (0.981x) | `283.0 (273.7-301.2) -> 285.6 (275.7-370.5)` (1.009x) |
| `deftype-var-vec-21` | 100000 | `362.4 (348.7-385.9) -> 361.7 (346.6-388.2)` (0.998x) | `737.3 (708.9-789.3) -> 726.1 (695.7-771.5)` (0.985x) | `692.2 (663.4-714.1) -> 691.7 (662.1-757.9)` (0.999x) |
| `deftype-var-list-21` | 100000 | `313.5 (301.2-337.0) -> 313.4 (301.0-332.6)` (1.000x) | `609.2 (593.7-669.1) -> 600.8 (584.1-643.0)` (0.986x) | `593.9 (566.4-624.9) -> 591.4 (563.4-669.6)` (0.996x) |
| `deftype-var-vec-25` | 100000 | `393.8 (378.5-407.4) -> 391.9 (373.6-460.3)` (0.995x) | `819.4 (795.9-852.3) -> 824.4 (790.7-841.2)` (1.006x) | `785.0 (755.4-820.4) -> 784.0 (746.4-887.8)` (0.999x) |
| `deftype-var-list-25` | 100000 | `337.3 (326.2-358.2) -> 331.5 (321.0-359.9)` (0.983x) | `687.0 (663.3-715.2) -> 679.1 (649.2-723.8)` (0.988x) | `655.5 (634.1-704.4) -> 654.5 (635.8-694.5)` (0.998x) |
| `record-var-vec-2` | 200000 | `156.3 (149.6-170.4) -> 155.8 (149.9-163.5)` (0.997x) | `223.8 (219.4-244.3) -> 226.8 (216.6-246.0)` (1.013x) | `218.7 (210.0-229.7) -> 222.1 (212.9-227.3)` (1.015x) |
| `record-var-list-2` | 200000 | `152.6 (145.1-156.6) -> 150.1 (144.5-185.5)` (0.984x) | `217.3 (209.6-232.1) -> 214.4 (210.7-230.5)` (0.986x) | `207.1 (198.8-221.8) -> 205.2 (197.3-214.1)` (0.991x) |
| `record-var-vec-3` | 200000 | `184.0 (177.8-204.5) -> 185.9 (179.8-194.4)` (1.010x) | `276.2 (264.8-288.6) -> 275.3 (264.0-283.7)` (0.997x) | `260.5 (251.2-265.8) -> 262.7 (247.7-276.4)` (1.008x) |
| `record-var-list-3` | 200000 | `174.4 (166.6-184.2) -> 175.0 (169.6-181.3)` (1.003x) | `254.6 (245.4-269.5) -> 255.4 (245.0-268.9)` (1.003x) | `244.3 (237.1-253.2) -> 241.9 (235.0-253.0)` (0.990x) |
| `record-var-vec-6` | 200000 | `187.2 (180.0-194.2) -> 185.4 (181.5-198.9)` (0.990x) | `327.7 (318.9-346.1) -> 331.4 (323.1-346.2)` (1.011x) | `322.0 (309.6-331.0) -> 319.4 (308.3-332.8)` (0.992x) |
| `record-var-list-6` | 200000 | `168.8 (162.2-186.0) -> 169.0 (164.3-181.9)` (1.001x) | `295.3 (284.4-315.6) -> 291.7 (289.5-312.5)` (0.988x) | `286.4 (274.8-297.6) -> 287.0 (277.4-300.7)` (1.002x) |
| `host-var-vec-2` | 200000 | `155.0 (149.0-164.3) -> 154.3 (150.1-168.3)` (0.995x) | `230.4 (215.3-242.2) -> 228.0 (219.6-252.5)` (0.990x) | `214.6 (209.3-222.5) -> 217.4 (209.7-226.9)` (1.013x) |
| `host-var-list-2` | 200000 | `147.9 (142.4-159.0) -> 154.2 (146.9-157.5)` (1.042x) | `215.8 (205.2-230.6) -> 216.0 (205.9-234.9)` (1.001x) | `208.3 (196.5-212.5) -> 205.8 (194.4-220.1)` (0.988x) |
| `specify-var-vec-2` | 200000 | `158.1 (149.6-169.4) -> 156.8 (148.7-177.6)` (0.992x) | `229.2 (211.8-242.9) -> 229.8 (218.4-246.5)` (1.002x) | `219.0 (213.4-279.7) -> 222.3 (209.9-229.6)` (1.015x) |
| `specify-var-list-2` | 200000 | `150.4 (144.6-155.8) -> 149.6 (147.2-157.5)` (0.995x) | `218.1 (209.0-225.6) -> 214.9 (204.7-239.2)` (0.985x) | `206.4 (199.3-220.3) -> 208.9 (198.0-220.8)` (1.012x) |
| `mm-var-vec-2` | 150000 | `268.0 (257.5-290.1) -> 263.4 (257.4-280.0)` (0.983x) | `346.7 (332.7-361.7) -> 350.0 (336.8-370.5)` (1.009x) | `319.2 (312.7-348.5) -> 325.5 (314.7-341.9)` (1.020x) |
| `mm-var-list-2` | 150000 | `260.8 (250.2-277.7) -> 256.5 (252.7-276.0)` (0.984x) | `331.9 (323.5-350.0) -> 334.7 (322.5-364.7)` (1.008x) | `314.0 (301.8-325.0) -> 314.1 (304.9-323.5)` (1.001x) |
| `reify-create` | 100000 | `445.7 (431.8-492.7) -> 454.2 (433.0-473.6)` (1.019x) | `437.0 (427.1-459.8) -> 442.0 (426.3-489.7)` (1.011x) | `461.7 (441.2-527.3) -> 451.4 (428.1-469.5)` (0.978x) |
| `specify-create` | 50000 | `1777 (1684-1952) -> 1815 (1663-1997)` (1.021x) | `1781 (1678-1901) -> 1963 (1867-2718)` (1.102x) | `1867 (1680-1904) -> 1985 (1831-2133)` (1.063x) |
| `plain-fix-lazy-3` | 100000 | `126.4 (120.3-134.7) -> 125.9 (120.4-134.7)` (0.996x) | `211.8 (203.5-224.0) -> 224.1 (211.5-256.5)` (1.058x) | `158.2 (150.8-166.0) -> 156.0 (153.4-171.7)` (0.987x) |
| `plain-var-lazy-3` | 100000 | `175.9 (170.8-184.6) -> 177.1 (172.1-186.0)` (1.007x) | `253.5 (238.1-270.8) -> 252.3 (239.2-298.1)` (0.995x) | `172.6 (168.2-186.1) -> 174.0 (168.2-180.5)` (1.008x) |
| `plain-var-lazy-25` | 100000 | `176.5 (167.5-186.8) -> 172.9 (169.2-189.3)` (0.979x) | `240.1 (231.2-261.5) -> 242.6 (233.5-258.8)` (1.010x) | `174.7 (168.7-187.1) -> 172.2 (169.2-181.3)` (0.986x) |
| `kw-lazy-2` | 100000 | `122.3 (118.5-124.4) -> 123.3 (117.7-129.0)` (1.008x) | `179.9 (174.5-190.9) -> 182.4 (174.7-211.4)` (1.014x) | `161.5 (156.8-173.1) -> 162.3 (156.8-168.3)` (1.006x) |
| `map-lazy-2` | 100000 | `127.4 (120.9-141.7) -> 126.8 (122.2-134.0)` (0.995x) | `173.2 (168.8-183.8) -> 176.3 (167.3-202.9)` (1.018x) | `162.4 (157.8-171.1) -> 161.9 (155.3-173.7)` (0.998x) |
| `vec-lazy-1` | 100000 | `109.1 (106.3-122.2) -> 108.1 (105.7-127.4)` (0.991x) | `147.8 (143.4-158.4) -> 147.3 (143.7-166.1)` (0.996x) | `143.2 (137.3-147.1) -> 141.6 (133.9-161.1)` (0.988x) |
| `set-lazy-2` | 100000 | `127.4 (123.7-142.4) -> 125.3 (122.5-133.0)` (0.984x) | `184.0 (176.5-192.9) -> 186.7 (178.6-196.1)` (1.015x) | `160.5 (153.5-167.2) -> 159.3 (153.5-176.5)` (0.993x) |
| `var-fix-lazy-3` | 100000 | `132.0 (129.3-140.4) -> 137.3 (132.0-143.6)` (1.040x) | `208.1 (200.2-243.9) -> 208.8 (200.6-216.7)` (1.003x) | `164.2 (153.7-175.8) -> 165.0 (155.2-197.6)` (1.005x) |
| `var-var-lazy-3` | 100000 | `181.5 (176.4-188.3) -> 181.3 (177.1-204.9)` (0.999x) | `260.4 (251.1-276.4) -> 262.8 (249.5-279.3)` (1.009x) | `187.7 (178.6-199.0) -> 182.9 (178.1-204.0)` (0.974x) |
| `var-var-lazy-25` | 80000 | `194.9 (184.3-231.2) -> 192.5 (182.9-208.3)` (0.988x) | `250.7 (240.7-262.4) -> 250.7 (242.9-263.1)` (1.000x) | `190.0 (182.6-203.3) -> 188.0 (180.9-202.5)` (0.989x) |
| `meta-fix-lazy-3` | 100000 | `136.1 (130.4-145.0) -> 134.3 (130.4-168.0)` (0.987x) | `214.6 (205.6-236.5) -> 214.7 (205.2-225.2)` (1.000x) | `166.5 (157.4-175.2) -> 162.1 (156.5-173.2)` (0.974x) |
| `meta-var-lazy-3` | 100000 | `186.8 (179.7-195.9) -> 186.4 (178.6-192.5)` (0.998x) | `256.3 (250.4-294.6) -> 261.5 (249.1-279.9)` (1.020x) | `187.1 (179.2-199.1) -> 185.0 (178.2-208.2)` (0.989x) |
| `meta-var-lazy-25` | 80000 | `192.5 (184.8-197.4) -> 190.9 (186.0-206.7)` (0.992x) | `258.8 (251.0-279.7) -> 258.9 (249.0-277.7)` (1.000x) | `203.0 (196.8-217.4) -> 204.9 (194.0-212.6)` (1.009x) |
| `dt-fix-lazy-3` | 100000 | `140.0 (134.7-148.0) -> 142.8 (138.1-157.0)` (1.020x) | `218.5 (212.0-228.3) -> 223.8 (210.9-244.9)` (1.024x) | `161.2 (157.4-167.5) -> 160.9 (156.3-170.9)` (0.998x) |
| `reify-var-lazy-3` | 100000 | `197.4 (192.1-211.4) -> 198.1 (189.9-209.7)` (1.003x) | `271.3 (260.8-290.2) -> 275.0 (261.9-290.9)` (1.014x) | `209.5 (203.4-221.1) -> 208.4 (201.3-229.8)` (0.994x) |
| `reify-var-lazy-25` | 80000 | `202.3 (196.7-216.5) -> 206.1 (199.8-262.4)` (1.019x) | `260.8 (248.9-272.9) -> 263.0 (252.2-274.0)` (1.008x) | `214.5 (211.0-220.3) -> 212.2 (204.1-224.7)` (0.989x) |
| `deftype-var-lazy-3` | 100000 | `197.7 (189.6-206.2) -> 196.6 (190.7-204.9)` (0.994x) | `262.3 (251.6-274.4) -> 264.1 (250.9-280.0)` (1.007x) | `210.8 (203.2-228.1) -> 209.4 (199.0-219.6)` (0.993x) |
| `deftype-var-lazy-25` | 80000 | `202.3 (194.9-220.1) -> 207.1 (197.0-223.8)` (1.024x) | `261.0 (252.3-280.6) -> 261.5 (251.9-272.7)` (1.002x) | `236.8 (223.2-242.5) -> 231.8 (223.5-248.1)` (0.979x) |
| `mm-fix-lazy-3` | 80000 | `221.3 (214.5-243.3) -> 227.3 (215.1-249.2)` (1.027x) | `308.6 (301.6-326.1) -> 310.0 (301.4-328.0)` (1.005x) | `235.2 (228.5-241.5) -> 234.9 (227.7-255.1)` (0.999x) |
| `mm-var-lazy-3` | 80000 | `315.3 (306.0-337.1) -> 314.2 (307.3-337.1)` (0.997x) | `468.2 (452.2-491.3) -> 461.2 (452.3-494.6)` (0.985x) | `327.4 (317.6-340.5) -> 324.3 (313.6-349.9)` (0.990x) |
| `mm-var-lazy-25` | 80000 | `317.2 (307.5-337.0) -> 316.6 (307.3-340.3)` (0.998x) | `458.0 (441.9-476.4) -> 453.0 (443.8-469.3)` (0.989x) | `367.8 (355.8-387.0) -> 365.1 (353.4-400.2)` (0.993x) |

#### Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `plain-vec-2` | 500000 | `17.72 (17.13-18.64) -> 17.74 (17.44-18.62)` (1.001x) | `17.69 (17.30-19.44) -> 17.67 (17.19-19.58)` (0.999x) | `31.46 (30.62-35.52) -> 31.33 (30.58-34.43)` (0.996x) |
| `plain-vec-21` | 100000 | `36.64 (34.66-49.13) -> 36.62 (34.85-42.96)` (1.000x) | `37.39 (35.59-40.14) -> 37.03 (36.32-41.61)` (0.990x) | `39.87 (38.80-45.80) -> 39.58 (38.51-41.88)` (0.993x) |
| `plain-vec-25` | 100000 | `36.20 (34.16-46.02) -> 36.18 (34.57-41.92)` (1.000x) | `24.26 (23.07-27.94) -> 23.92 (23.20-25.61)` (0.986x) | `40.31 (38.91-48.53) -> 39.44 (38.40-42.52)` (0.978x) |
| `plain-list-2` | 500000 | `13.65 (13.36-15.64) -> 13.73 (13.32-15.38)` (1.006x) | `17.01 (16.50-17.89) -> 16.86 (16.57-18.19)` (0.991x) | `32.94 (30.93-35.75) -> 32.44 (31.07-34.87)` (0.985x) |
| `plain-list-21` | 100000 | `33.00 (32.22-34.29) -> 33.15 (32.41-34.02)` (1.004x) | `40.19 (38.89-43.50) -> 40.07 (39.00-45.78)` (0.997x) | `39.36 (38.25-42.13) -> 39.41 (36.70-40.51)` (1.001x) |
| `plain-list-25` | 100000 | `32.70 (31.98-41.71) -> 33.16 (31.64-35.36)` (1.014x) | `25.69 (25.15-28.41) -> 25.66 (25.20-28.15)` (0.999x) | `40.25 (38.82-44.32) -> 40.30 (39.15-43.76)` (1.001x) |
| `plain-lazy-2` | 100000 | `94.37 (91.31-97.29) -> 93.94 (91.70-102.9)` (0.995x) | `90.19 (88.29-101.7) -> 89.72 (87.24-94.97)` (0.995x) | `137.4 (133.6-147.4) -> 136.8 (130.7-143.2)` (0.995x) |
| `plain-lazy-25` | 100000 | `167.2 (163.9-185.5) -> 165.7 (162.3-182.7)` (0.991x) | `205.4 (199.0-220.8) -> 198.8 (196.9-212.6)` (0.968x) | `190.7 (184.2-230.5) -> 191.8 (186.4-208.8)` (1.006x) |
| `plain-var-lazy` | 100000 | `127.6 (125.8-132.6) -> 129.7 (124.6-131.3)` (1.016x) | `154.1 (148.3-158.8) -> 149.6 (146.4-165.8)` (0.971x) | `149.3 (144.3-162.2) -> 153.7 (144.5-162.5)` (1.029x) |
| `var-vec-2` | 300000 | `23.04 (22.04-24.65) -> 23.10 (21.96-25.36)` (1.003x) | `38.07 (37.15-39.39) -> 37.04 (36.73-40.19)` (0.973x) | `48.64 (47.60-50.77) -> 48.08 (46.08-52.11)` (0.988x) |
| `var-vec-25` | 80000 | `48.37 (45.66-53.63) -> 49.27 (44.97-56.08)` (1.019x) | `59.58 (57.84-67.22) -> 58.35 (56.64-61.33)` (0.979x) | `62.10 (60.29-67.93) -> 63.35 (61.72-70.86)` (1.020x) |
| `var-list-2` | 200000 | `22.54 (21.92-23.63) -> 22.64 (21.67-24.80)` (1.004x) | `38.47 (35.96-42.94) -> 37.17 (36.12-40.24)` (0.966x) | `46.69 (44.55-52.51) -> 47.34 (45.72-50.79)` (1.014x) |
| `var-list-25` | 80000 | `51.23 (48.30-53.14) -> 51.24 (49.09-54.37)` (1.000x) | `60.67 (59.11-197.8) -> 60.18 (57.74-63.66)` (0.992x) | `63.77 (61.26-69.57) -> 65.72 (62.90-69.49)` (1.031x) |
| `var-lazy-2` | 100000 | `99.38 (95.01-107.0) -> 99.32 (97.19-122.7)` (0.999x) | `87.26 (84.97-224.0) -> 86.46 (83.57-91.62)` (0.991x) | `153.7 (148.7-173.7) -> 153.8 (148.2-162.3)` (1.001x) |
| `var-lazy-25` | 80000 | `184.6 (175.0-302.2) -> 186.3 (180.3-232.4)` (1.010x) | `185.5 (178.0-235.6) -> 182.7 (174.6-193.3)` (0.985x) | `218.7 (214.5-234.2) -> 218.7 (211.3-229.0)` (1.000x) |
| `var-variadic-lazy` | 80000 | `145.6 (139.4-263.2) -> 145.1 (136.6-173.7)` (0.996x) | `132.8 (128.8-143.9) -> 136.5 (130.9-144.3)` (1.028x) | `184.1 (178.1-195.2) -> 182.1 (175.9-188.7)` (0.989x) |
| `kw-vec-2` | 300000 | `21.36 (20.43-23.93) -> 21.47 (20.31-24.14)` (1.005x) | `27.04 (26.60-29.26) -> 27.14 (26.53-30.38)` (1.004x) | `29.88 (28.05-31.60) -> 29.63 (29.18-30.89)` (0.992x) |
| `kw-list-2` | 300000 | `17.72 (16.82-21.73) -> 17.60 (16.72-18.76)` (0.994x) | `20.30 (19.65-20.91) -> 20.07 (19.34-23.20)` (0.988x) | `29.86 (28.04-32.20) -> 29.74 (29.15-31.41)` (0.996x) |
| `map-vec-2` | 300000 | `21.73 (20.70-23.30) -> 21.71 (20.97-24.68)` (0.999x) | `31.65 (31.10-34.66) -> 31.36 (30.83-34.08)` (0.991x) | `37.44 (36.21-39.00) -> 36.80 (35.95-39.52)` (0.983x) |
| `map-list-2` | 300000 | `18.98 (18.12-21.20) -> 18.62 (17.93-20.08)` (0.981x) | `26.31 (25.33-30.51) -> 26.24 (25.59-27.67)` (0.997x) | `38.82 (36.78-40.37) -> 38.30 (36.92-39.06)` (0.987x) |
| `rec-vec-2` | 300000 | `20.08 (19.34-22.36) -> 20.14 (19.41-21.04)` (1.003x) | `40.14 (38.92-42.92) -> 39.70 (38.52-45.12)` (0.989x) | `36.26 (35.26-37.92) -> 36.51 (34.91-37.63)` (1.007x) |
| `rec-list-2` | 300000 | `15.90 (15.23-17.55) -> 15.65 (15.20-16.44)` (0.985x) | `37.35 (35.99-39.87) -> 37.24 (36.46-45.56)` (0.997x) | `37.57 (36.57-39.17) -> 37.38 (36.16-39.22)` (0.995x) |
| `dt-fix-vec-2` | 300000 | `19.97 (19.36-21.81) -> 19.99 (19.30-22.31)` (1.001x) | `36.95 (36.19-38.85) -> 36.95 (35.55-39.31)` (1.000x) | `36.35 (35.78-38.26) -> 36.37 (34.87-37.23)` (1.000x) |
| `dt-fix-list-2` | 300000 | `15.97 (15.12-17.24) -> 15.46 (14.94-16.70)` (0.968x) | `37.46 (36.83-38.61) -> 37.77 (36.49-39.36)` (1.008x) | `37.29 (36.35-38.41) -> 36.81 (34.93-38.91)` (0.987x) |
| `mm-vec-2` | 200000 | `33.96 (32.69-37.94) -> 34.27 (32.49-36.12)` (1.009x) | `57.97 (55.66-60.80) -> 56.78 (55.89-64.29)` (0.980x) | `54.04 (52.08-63.35) -> 53.24 (51.92-55.64)` (0.985x) |
| `mm-list-2` | 200000 | `29.61 (28.64-31.82) -> 29.66 (28.74-32.08)` (1.002x) | `49.59 (47.82-54.16) -> 49.35 (48.38-60.46)` (0.995x) | `54.59 (53.79-61.37) -> 54.00 (52.96-55.77)` (0.989x) |
| `reify-var-vec-2` | 200000 | `52.81 (51.08-60.17) -> 52.77 (50.15-57.29)` (0.999x) | `65.33 (62.79-68.80) -> 65.25 (63.53-71.48)` (0.999x) | `64.42 (61.95-68.38) -> 64.85 (62.75-69.98)` (1.007x) |
| `reify-var-list-2` | 200000 | `49.68 (48.95-52.93) -> 49.77 (47.97-51.25)` (1.002x) | `64.28 (62.70-69.27) -> 64.25 (62.64-71.93)` (1.000x) | `64.89 (63.45-69.28) -> 64.38 (63.36-69.50)` (0.992x) |
| `reify-var-vec-3` | 200000 | `59.61 (57.76-65.84) -> 59.47 (57.52-63.16)` (0.998x) | `65.21 (63.42-68.77) -> 64.10 (63.41-71.66)` (0.983x) | `53.80 (51.73-59.12) -> 52.68 (50.95-59.33)` (0.979x) |
| `reify-var-list-3` | 200000 | `54.80 (52.85-56.40) -> 55.90 (53.06-60.07)` (1.020x) | `62.43 (60.01-67.43) -> 61.26 (59.63-67.35)` (0.981x) | `66.54 (64.92-81.19) -> 66.06 (64.27-68.89)` (0.993x) |
| `reify-var-vec-6` | 200000 | `101.6 (96.94-128.0) -> 99.93 (97.30-107.6)` (0.983x) | `107.9 (103.7-112.5) -> 107.7 (103.3-110.0)` (0.998x) | `92.95 (89.87-104.3) -> 92.35 (90.05-95.48)` (0.994x) |
| `reify-var-list-6` | 200000 | `144.4 (137.6-145.7) -> 142.8 (137.5-149.0)` (0.989x) | `253.4 (243.9-265.8) -> 252.2 (242.6-266.8)` (0.995x) | `248.0 (241.4-280.1) -> 245.1 (238.5-255.3)` (0.988x) |
| `reify-var-vec-21` | 100000 | `211.2 (203.9-215.5) -> 204.2 (198.8-212.0)` (0.967x) | `232.4 (223.6-239.2) -> 225.8 (221.1-238.5)` (0.972x) | `187.6 (183.8-199.7) -> 184.3 (180.1-199.9)` (0.983x) |
| `reify-var-list-21` | 100000 | `271.3 (265.5-281.0) -> 269.1 (260.0-291.9)` (0.992x) | `562.2 (553.1-591.6) -> 560.1 (539.5-591.2)` (0.996x) | `552.9 (532.0-648.1) -> 543.7 (526.9-560.4)` (0.983x) |
| `reify-var-vec-25` | 100000 | `226.7 (219.0-238.1) -> 225.0 (216.1-237.7)` (0.993x) | `220.8 (214.8-248.3) -> 216.5 (211.8-231.6)` (0.981x) | `200.4 (197.0-224.8) -> 201.4 (193.7-208.8)` (1.005x) |
| `reify-var-list-25` | 100000 | `290.4 (284.3-299.7) -> 286.9 (277.9-298.7)` (0.988x) | `623.7 (610.4-676.0) -> 618.4 (604.6-662.2)` (0.991x) | `624.6 (606.1-714.7) -> 622.2 (604.5-642.5)` (0.996x) |
| `deftype-var-vec-2` | 200000 | `51.87 (50.85-54.83) -> 51.95 (50.62-67.92)` (1.002x) | `72.10 (69.12-80.03) -> 71.58 (69.90-77.78)` (0.993x) | `63.90 (61.59-66.01) -> 65.11 (62.77-67.64)` (1.019x) |
| `deftype-var-list-2` | 200000 | `49.87 (48.37-55.81) -> 50.06 (48.51-51.86)` (1.004x) | `70.11 (67.75-77.82) -> 68.29 (67.64-76.46)` (0.974x) | `64.66 (63.70-68.92) -> 66.65 (63.09-68.17)` (1.031x) |
| `deftype-var-vec-3` | 200000 | `58.89 (57.53-66.95) -> 59.36 (57.50-63.85)` (1.008x) | `67.86 (66.63-73.19) -> 67.61 (66.74-72.34)` (0.996x) | `52.44 (50.72-55.05) -> 53.15 (50.68-63.43)` (1.013x) |
| `deftype-var-list-3` | 200000 | `54.31 (53.05-56.94) -> 55.32 (53.37-59.62)` (1.018x) | `61.39 (59.98-68.39) -> 61.53 (60.02-166.1)` (1.002x) | `65.56 (62.84-71.92) -> 66.51 (63.78-86.30)` (1.014x) |
| `deftype-var-vec-6` | 200000 | `100.7 (98.60-109.7) -> 100.8 (96.58-109.0)` (1.001x) | `105.2 (103.7-112.8) -> 107.2 (102.4-127.9)` (1.019x) | `92.14 (89.94-101.2) -> 92.11 (89.95-143.0)` (1.000x) |
| `deftype-var-list-6` | 200000 | `141.3 (136.8-149.0) -> 141.6 (137.1-152.6)` (1.002x) | `246.3 (240.3-275.4) -> 247.8 (242.7-276.8)` (1.006x) | `246.4 (240.3-281.2) -> 250.5 (238.7-289.1)` (1.017x) |
| `deftype-var-vec-21` | 100000 | `205.4 (199.6-218.0) -> 202.5 (198.5-213.3)` (0.986x) | `211.2 (205.1-223.0) -> 205.8 (204.1-222.9)` (0.974x) | `188.7 (183.5-195.7) -> 185.9 (181.2-210.8)` (0.985x) |
| `deftype-var-list-21` | 100000 | `273.5 (263.2-287.0) -> 270.5 (258.9-281.0)` (0.989x) | `559.9 (543.9-595.5) -> 555.6 (535.2-591.6)` (0.992x) | `560.7 (538.5-637.2) -> 545.9 (534.1-635.7)` (0.974x) |
| `deftype-var-vec-25` | 100000 | `228.1 (218.9-248.7) -> 222.7 (216.2-234.8)` (0.976x) | `219.3 (215.9-228.6) -> 216.7 (211.8-239.6)` (0.988x) | `231.6 (220.7-240.9) -> 220.9 (217.8-242.3)` (0.954x) |
| `deftype-var-list-25` | 100000 | `290.6 (283.0-318.3) -> 286.5 (279.6-298.4)` (0.986x) | `623.5 (608.1-648.0) -> 624.0 (601.7-671.2)` (1.001x) | `617.1 (610.2-719.5) -> 620.5 (604.4-647.5)` (1.005x) |
| `record-var-vec-2` | 200000 | `52.50 (50.71-55.91) -> 52.75 (50.18-55.99)` (1.005x) | `69.56 (66.89-72.11) -> 68.34 (67.01-83.86)` (0.983x) | `56.25 (54.70-60.49) -> 56.18 (55.00-60.82)` (0.999x) |
| `record-var-list-2` | 200000 | `49.44 (48.32-51.09) -> 50.01 (48.56-55.69)` (1.012x) | `68.41 (66.30-77.04) -> 68.87 (66.15-84.74)` (1.007x) | `57.14 (55.22-59.29) -> 56.93 (55.48-60.67)` (0.996x) |
| `record-var-vec-3` | 200000 | `59.67 (57.85-61.57) -> 59.28 (57.36-61.16)` (0.993x) | `69.02 (67.19-74.01) -> 69.98 (66.98-80.93)` (1.014x) | `60.52 (59.42-65.01) -> 59.91 (58.45-63.52)` (0.990x) |
| `record-var-list-3` | 200000 | `55.39 (53.21-59.61) -> 55.82 (53.57-60.21)` (1.008x) | `61.41 (60.42-66.06) -> 62.14 (61.32-67.81)` (1.012x) | `63.93 (61.04-69.65) -> 62.11 (61.28-68.46)` (0.972x) |
| `record-var-vec-6` | 200000 | `101.3 (98.23-107.5) -> 100.3 (96.90-106.2)` (0.989x) | `101.9 (98.70-107.2) -> 101.8 (99.85-112.8)` (0.999x) | `95.36 (91.92-111.7) -> 94.71 (92.25-100.9)` (0.993x) |
| `record-var-list-6` | 200000 | `130.4 (124.7-133.6) -> 129.2 (125.3-142.6)` (0.991x) | `257.4 (249.3-266.8) -> 255.0 (245.5-292.6)` (0.991x) | `254.8 (244.5-289.4) -> 251.6 (244.4-281.0)` (0.987x) |
| `host-var-vec-2` | 200000 | `52.22 (50.48-59.10) -> 52.37 (50.31-68.84)` (1.003x) | `68.81 (66.44-72.95) -> 69.64 (67.94-82.02)` (1.012x) | `49.07 (47.20-59.91) -> 48.70 (47.20-54.60)` (0.993x) |
| `host-var-list-2` | 200000 | `49.58 (48.50-55.31) -> 49.99 (48.54-56.42)` (1.008x) | `69.62 (67.48-73.42) -> 70.68 (67.06-80.81)` (1.015x) | `50.76 (48.64-55.31) -> 49.90 (48.08-56.61)` (0.983x) |
| `specify-var-vec-2` | 200000 | `52.67 (50.25-61.14) -> 52.83 (51.29-57.93)` (1.003x) | `68.31 (65.58-69.43) -> 67.90 (65.71-125.4)` (0.994x) | `53.05 (51.03-66.71) -> 51.72 (50.25-55.21)` (0.975x) |
| `specify-var-list-2` | 200000 | `49.45 (48.53-50.14) -> 49.75 (48.41-50.77)` (1.006x) | `68.39 (65.74-70.65) -> 68.46 (65.28-80.16)` (1.001x) | `51.09 (48.18-59.10) -> 49.85 (48.40-51.80)` (0.976x) |
| `mm-var-vec-2` | 150000 | `100.3 (96.48-103.2) -> 98.38 (97.09-105.0)` (0.981x) | `122.7 (119.8-130.5) -> 122.0 (120.3-143.6)` (0.994x) | `89.88 (88.18-110.9) -> 89.07 (87.89-95.15)` (0.991x) |
| `mm-var-list-2` | 150000 | `93.55 (91.72-99.07) -> 95.51 (92.03-99.33)` (1.021x) | `120.2 (116.6-127.1) -> 118.3 (116.0-130.9)` (0.984x) | `92.17 (89.81-103.4) -> 90.51 (88.79-95.66)` (0.982x) |
| `reify-create` | 100000 | `410.6 (398.6-448.9) -> 416.1 (394.2-435.8)` (1.013x) | `406.3 (385.4-442.8) -> 396.7 (388.7-440.7)` (0.976x) | `408.3 (398.0-436.7) -> 396.3 (385.9-411.9)` (0.971x) |
| `specify-create` | 50000 | `1917 (1792-2163) -> 1898 (1806-2122)` (0.990x) | `1749 (1648-1952) -> 1941 (1864-2101)` (1.110x) | `1705 (1689-1874) -> 1865 (1805-2066)` (1.094x) |
| `plain-fix-lazy-3` | 100000 | `82.79 (80.40-97.35) -> 83.19 (81.22-92.36)` (1.005x) | `174.2 (162.0-194.4) -> 164.4 (159.2-180.9)` (0.944x) | `116.1 (112.1-127.2) -> 115.6 (111.5-119.6)` (0.995x) |
| `plain-var-lazy-3` | 100000 | `123.7 (120.2-139.3) -> 121.9 (119.9-143.1)` (0.986x) | `173.1 (160.6-188.4) -> 163.9 (161.3-173.6)` (0.947x) | `109.1 (104.4-113.2) -> 108.0 (105.6-114.9)` (0.990x) |
| `plain-var-lazy-25` | 100000 | `120.7 (117.4-127.9) -> 120.9 (118.9-130.6)` (1.002x) | `163.0 (157.2-185.7) -> 159.8 (155.5-174.8)` (0.980x) | `112.8 (108.2-117.8) -> 110.9 (108.1-118.1)` (0.983x) |
| `kw-lazy-2` | 100000 | `85.77 (83.81-89.38) -> 84.79 (83.52-89.44)` (0.989x) | `138.8 (135.6-159.0) -> 138.8 (135.2-147.4)` (1.000x) | `125.4 (115.7-141.4) -> 122.1 (116.7-131.9)` (0.974x) |
| `map-lazy-2` | 100000 | `83.65 (80.11-226.5) -> 82.98 (79.04-96.27)` (0.992x) | `136.8 (133.7-148.2) -> 135.7 (130.8-149.5)` (0.992x) | `127.3 (117.7-141.3) -> 123.6 (119.3-129.8)` (0.971x) |
| `vec-lazy-1` | 100000 | `72.77 (70.19-82.99) -> 72.71 (69.71-76.14)` (0.999x) | `112.2 (108.1-121.1) -> 111.3 (108.5-120.3)` (0.992x) | `108.9 (101.5-114.7) -> 105.9 (101.8-112.9)` (0.973x) |
| `set-lazy-2` | 100000 | `87.42 (84.88-96.15) -> 86.90 (85.50-91.71)` (0.994x) | `145.1 (142.6-159.6) -> 145.8 (141.0-166.4)` (1.005x) | `120.8 (116.3-130.1) -> 119.7 (115.4-131.3)` (0.991x) |
| `var-fix-lazy-3` | 100000 | `88.09 (85.98-95.37) -> 89.29 (86.43-105.2)` (1.014x) | `163.5 (158.5-170.2) -> 164.0 (156.3-187.7)` (1.003x) | `118.4 (112.2-133.3) -> 117.8 (112.8-121.9)` (0.995x) |
| `var-var-lazy-3` | 100000 | `125.6 (123.9-129.4) -> 125.2 (121.4-144.9)` (0.996x) | `185.0 (177.5-205.4) -> 180.5 (177.8-211.2)` (0.976x) | `124.1 (117.2-134.1) -> 121.3 (115.9-138.3)` (0.978x) |
| `var-var-lazy-25` | 80000 | `134.5 (131.8-140.3) -> 133.8 (130.1-146.6)` (0.995x) | `172.3 (169.7-184.8) -> 171.9 (168.7-196.3)` (0.998x) | `126.9 (120.2-134.5) -> 125.3 (121.4-129.3)` (0.987x) |
| `meta-fix-lazy-3` | 100000 | `92.70 (89.39-96.88) -> 92.09 (89.37-104.9)` (0.993x) | `167.8 (162.8-177.5) -> 166.5 (162.2-182.4)` (0.992x) | `118.5 (114.8-128.5) -> 117.8 (112.7-125.2)` (0.994x) |
| `meta-var-lazy-3` | 100000 | `129.9 (126.5-138.8) -> 130.4 (128.1-161.1)` (1.004x) | `176.8 (172.9-191.1) -> 178.6 (174.0-191.7)` (1.010x) | `122.0 (116.2-126.9) -> 120.7 (116.2-139.6)` (0.989x) |
| `meta-var-lazy-25` | 80000 | `140.4 (134.3-147.2) -> 138.4 (135.2-153.7)` (0.986x) | `179.2 (173.7-195.0) -> 176.3 (170.4-197.7)` (0.984x) | `145.7 (138.1-150.9) -> 142.5 (140.6-159.9)` (0.979x) |
| `dt-fix-lazy-3` | 100000 | `99.20 (93.83-106.9) -> 99.54 (94.43-103.4)` (1.003x) | `174.3 (167.9-184.1) -> 171.5 (165.8-199.8)` (0.984x) | `115.8 (110.2-125.4) -> 117.6 (109.0-121.0)` (1.016x) |
| `reify-var-lazy-3` | 100000 | `145.1 (140.6-160.4) -> 146.6 (140.6-151.0)` (1.011x) | `205.0 (196.0-215.1) -> 204.6 (200.9-215.7)` (0.998x) | `139.4 (135.0-148.1) -> 140.2 (135.6-153.9)` (1.006x) |
| `reify-var-lazy-25` | 80000 | `154.2 (149.1-163.3) -> 153.9 (150.3-163.2)` (0.998x) | `193.6 (184.7-204.6) -> 191.3 (186.6-200.6)` (0.988x) | `146.8 (141.9-154.9) -> 145.7 (141.8-164.6)` (0.992x) |
| `deftype-var-lazy-3` | 100000 | `146.4 (141.0-184.3) -> 147.5 (142.9-150.8)` (1.008x) | `193.6 (184.3-204.8) -> 190.7 (188.0-206.9)` (0.985x) | `142.8 (135.6-148.6) -> 139.0 (135.0-155.2)` (0.974x) |
| `deftype-var-lazy-25` | 80000 | `154.3 (150.3-164.8) -> 153.9 (148.5-158.7)` (0.998x) | `193.6 (185.6-202.5) -> 190.7 (187.0-210.7)` (0.985x) | `163.9 (159.8-178.6) -> 163.9 (160.2-179.8)` (1.000x) |
| `mm-fix-lazy-3` | 80000 | `107.6 (105.5-121.6) -> 108.0 (104.5-121.1)` (1.004x) | `194.8 (189.8-205.8) -> 194.4 (192.9-210.3)` (0.998x) | `125.1 (120.2-151.5) -> 124.6 (120.6-131.4)` (0.996x) |
| `mm-var-lazy-3` | 80000 | `195.9 (190.2-208.8) -> 191.5 (188.2-220.5)` (0.977x) | `293.5 (270.0-309.5) -> 290.5 (285.9-319.3)` (0.990x) | `185.3 (177.7-199.6) -> 183.5 (178.3-199.5)` (0.990x) |
| `mm-var-lazy-25` | 80000 | `191.3 (186.6-204.7) -> 193.9 (177.9-207.5)` (1.014x) | `280.6 (258.9-296.2) -> 276.9 (270.0-305.5)` (0.987x) | `252.0 (248.3-276.0) -> 249.8 (245.5-259.6)` (0.991x) |


#### Every row at >= 1.02x slower (30/486 rows)

| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? | All 3 orders |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `iso` | `plain-lazy-2` | 100000 | 134.2 (128.5-154.6) | 138.6 (128.7-143.0) | 1.032x | overlap | iso=1.032x (slower), mix-fwd=1.019x (slower), mix-rev=0.993x (faster) |
| `none` | `iso` | `plain-lazy-25` | 100000 | 217.9 (212.9-291.2) | 222.5 (211.1-241.0) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=1.009x (slower), mix-rev=1.006x (slower) |
| `none` | `mix-fwd` | `plain-var-lazy` | 100000 | 228.1 (221.3-243.7) | 232.7 (220.0-240.6) | 1.020x | overlap | iso=1.009x (slower), mix-fwd=1.020x (slower), mix-rev=1.001x (slower) |
| `none` | `mix-fwd` | `var-vec-2` | 300000 | 151.2 (147.2-161.1) | 156.3 (147.5-170.6) | 1.033x | overlap | iso=1.011x (slower), mix-fwd=1.033x (slower), mix-rev=1.000x (same) |
| `none` | `mix-fwd` | `var-list-2` | 200000 | 139.8 (133.4-144.0) | 143.7 (134.1-146.6) | 1.028x | overlap | iso=0.985x (faster), mix-fwd=1.028x (slower), mix-rev=1.022x (slower) |
| `none` | `mix-rev` | `var-list-2` | 200000 | 166.4 (159.9-185.0) | 170.0 (161.2-177.5) | 1.022x | overlap | iso=0.985x (faster), mix-fwd=1.028x (slower), mix-rev=1.022x (slower) |
| `none` | `iso` | `rec-vec-2` | 300000 | 125.9 (119.3-133.0) | 129.3 (120.4-152.4) | 1.028x | overlap | iso=1.028x (slower), mix-fwd=0.991x (faster), mix-rev=1.003x (slower) |
| `none` | `iso` | `mm-vec-2` | 200000 | 194.2 (190.8-201.3) | 199.0 (191.5-204.5) | 1.025x | overlap | iso=1.025x (slower), mix-fwd=0.987x (faster), mix-rev=1.024x (slower) |
| `none` | `mix-rev` | `mm-vec-2` | 200000 | 252.2 (246.9-261.5) | 258.3 (247.0-265.7) | 1.024x | overlap | iso=1.025x (slower), mix-fwd=0.987x (faster), mix-rev=1.024x (slower) |
| `none` | `iso` | `host-var-list-2` | 200000 | 147.9 (142.4-159.0) | 154.2 (146.9-157.5) | 1.042x | overlap | iso=1.042x (slower), mix-fwd=1.001x (slower), mix-rev=0.988x (faster) |
| `none` | `mix-rev` | `mm-var-vec-2` | 150000 | 319.2 (312.7-348.5) | 325.5 (314.7-341.9) | 1.020x | overlap | iso=0.983x (faster), mix-fwd=1.009x (slower), mix-rev=1.020x (slower) |
| `none` | `iso` | `specify-create` | 50000 | 1777 (1684-1952) | 1815 (1663-1997) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=1.102x (slower), mix-rev=1.063x (slower) |
| `none` | `mix-fwd` | `specify-create` | 50000 | 1781 (1678-1901) | 1963 (1867-2718) | 1.102x | overlap | iso=1.021x (slower), mix-fwd=1.102x (slower), mix-rev=1.063x (slower) |
| `none` | `mix-rev` | `specify-create` | 50000 | 1867 (1680-1904) | 1985 (1831-2133) | 1.063x | overlap | iso=1.021x (slower), mix-fwd=1.102x (slower), mix-rev=1.063x (slower) |
| `none` | `mix-fwd` | `plain-fix-lazy-3` | 100000 | 211.8 (203.5-224.0) | 224.1 (211.5-256.5) | 1.058x | overlap | iso=0.996x (faster), mix-fwd=1.058x (slower), mix-rev=0.987x (faster) |
| `none` | `iso` | `var-fix-lazy-3` | 100000 | 132.0 (129.3-140.4) | 137.3 (132.0-143.6) | 1.040x | overlap | iso=1.040x (slower), mix-fwd=1.003x (slower), mix-rev=1.005x (slower) |
| `none` | `mix-fwd` | `meta-var-lazy-3` | 100000 | 256.3 (250.4-294.6) | 261.5 (249.1-279.9) | 1.020x | overlap | iso=0.998x (faster), mix-fwd=1.020x (slower), mix-rev=0.989x (faster) |
| `none` | `iso` | `dt-fix-lazy-3` | 100000 | 140.0 (134.7-148.0) | 142.8 (138.1-157.0) | 1.020x | overlap | iso=1.020x (slower), mix-fwd=1.024x (slower), mix-rev=0.998x (faster) |
| `none` | `mix-fwd` | `dt-fix-lazy-3` | 100000 | 218.5 (212.0-228.3) | 223.8 (210.9-244.9) | 1.024x | overlap | iso=1.020x (slower), mix-fwd=1.024x (slower), mix-rev=0.998x (faster) |
| `none` | `iso` | `deftype-var-lazy-25` | 80000 | 202.3 (194.9-220.1) | 207.1 (197.0-223.8) | 1.024x | overlap | iso=1.024x (slower), mix-fwd=1.002x (slower), mix-rev=0.979x (faster) |
| `none` | `iso` | `mm-fix-lazy-3` | 80000 | 221.3 (214.5-243.3) | 227.3 (215.1-249.2) | 1.027x | overlap | iso=1.027x (slower), mix-fwd=1.005x (slower), mix-rev=0.999x (faster) |
| `advanced` | `mix-rev` | `plain-var-lazy` | 100000 | 149.3 (144.3-162.2) | 153.7 (144.5-162.5) | 1.029x | overlap | iso=1.016x (slower), mix-fwd=0.971x (faster), mix-rev=1.029x (slower) |
| `advanced` | `mix-rev` | `var-vec-25` | 80000 | 62.10 (60.29-67.93) | 63.35 (61.72-70.86) | 1.020x | overlap | iso=1.019x (slower), mix-fwd=0.979x (faster), mix-rev=1.020x (slower) |
| `advanced` | `mix-rev` | `var-list-25` | 80000 | 63.77 (61.26-69.57) | 65.72 (62.90-69.49) | 1.031x | overlap | iso=1.000x (same), mix-fwd=0.992x (faster), mix-rev=1.031x (slower) |
| `advanced` | `mix-fwd` | `var-variadic-lazy` | 80000 | 132.8 (128.8-143.9) | 136.5 (130.9-144.3) | 1.028x | overlap | iso=0.996x (faster), mix-fwd=1.028x (slower), mix-rev=0.989x (faster) |
| `advanced` | `iso` | `reify-var-list-3` | 200000 | 54.80 (52.85-56.40) | 55.90 (53.06-60.07) | 1.020x | overlap | iso=1.020x (slower), mix-fwd=0.981x (faster), mix-rev=0.993x (faster) |
| `advanced` | `mix-rev` | `deftype-var-list-2` | 200000 | 64.66 (63.70-68.92) | 66.65 (63.09-68.17) | 1.031x | overlap | iso=1.004x (slower), mix-fwd=0.974x (faster), mix-rev=1.031x (slower) |
| `advanced` | `iso` | `mm-var-list-2` | 150000 | 93.55 (91.72-99.07) | 95.51 (92.03-99.33) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=0.984x (faster), mix-rev=0.982x (faster) |
| `advanced` | `mix-fwd` | `specify-create` | 50000 | 1749 (1648-1952) | 1941 (1864-2101) | 1.110x | overlap | iso=0.990x (faster), mix-fwd=1.110x (slower), mix-rev=1.094x (slower) |
| `advanced` | `mix-rev` | `specify-create` | 50000 | 1705 (1689-1874) | 1865 (1805-2066) | 1.094x | overlap | iso=0.990x (faster), mix-fwd=1.110x (slower), mix-rev=1.094x (slower) |

### `host-ifn-arity-cost.bb` timings — all 11 cases (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/host-ifn-arity-cost.bb --base target/bench/light-cljs-master-a9ff9116 --branch target/bench/light-cljs-branch-4e5e87b0 --allow-same-probe --rounds 11` (1-min load average (unreserved): compile 2.44, run 2.44 -> 2.68; Checksums: 11/11 identical across base, branch, levels, modes, and rounds; Embedded-runtime probe: base=["Invalid arity: 2" "Invalid arity: 2"] | branch=["Invalid arity: 2" "Invalid arity: 2"]). Summary: 1/66 rows non-overlapping slower.

#### Level `none` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `host-ifn-single-array` | 300000 | `100.8 (96.88-104.5) -> 100.3 (98.04-105.3)` (0.996x) | `98.75 (95.53-109.1) -> 100.5 (96.42-104.6)` (1.018x) | `125.3 (122.0-128.6) -> 125.8 (123.1-132.2)` (1.003x) |
| `host-ifn-single-default` | 300000 | `96.71 (95.42-99.54) -> 96.22 (94.73-103.6)` (0.995x) | `105.8 (103.3-113.9) -> 107.1 (103.7-111.4)` (1.012x) | `105.6 (104.3-107.6) -> 107.0 (104.0-114.0)` (1.013x) |
| `host-ifn-single-jsclass-call` | 400000 | `38.11 (36.91-41.77) -> 37.82 (37.25-39.66)` (0.992x) | `38.12 (37.47-44.67) -> 38.46 (37.87-40.30)` (1.009x) | `38.20 (37.58-40.40) -> 38.08 (37.18-41.97)` (0.997x) |
| `host-ifn-single-jsclass-invoke` | 300000 | `109.0 (106.6-112.4) -> 108.8 (104.9-112.7)` (0.998x) | `119.2 (116.3-122.8) -> 119.6 (116.5-124.6)` (1.003x) | `120.6 (118.4-123.9) -> 121.7 (117.1-124.6)` (1.010x) |
| `host-ifn-over-string` | 300000 | `98.39 (92.20-112.7) -> 99.53 (96.55-103.9)` (1.012x) | `116.8 (115.4-126.6) -> 116.8 (114.9-119.4)` (1.000x) | `104.5 (101.5-109.6) -> 106.0 (103.3-111.2)` (1.014x) |
| `host-ifn-over-number-var` | 200000 | `148.1 (144.9-153.1) -> 147.7 (142.3-150.8)` (0.997x) | `174.1 (168.4-178.6) -> 171.5 (167.1-180.0)` (0.985x) | `144.8 (142.1-147.8) -> 144.5 (142.1-157.1)` (0.998x) |
| `host-ifn-over-jsclass` | 400000 | `48.71 (46.85-52.57) -> 41.03 (39.79-41.74)` (0.842x) | `50.09 (47.87-54.92) -> 40.55 (39.65-42.37)` (0.809x) | `48.81 (47.15-51.65) -> 40.95 (39.94-44.24)` (0.839x) |
| `host-proto-single-array` | 400000 | `61.79 (59.62-66.33) -> 62.52 (59.71-64.83)` (1.012x) | `63.64 (59.41-67.01) -> 61.15 (60.35-63.08)` (0.961x) | `61.36 (60.44-63.66) -> 62.27 (59.83-66.66)` (1.015x) |
| `host-proto-single-jsclass` | 400000 | `52.14 (50.29-56.32) -> 52.69 (50.55-54.46)` (1.011x) | `51.51 (50.34-58.46) -> 51.62 (50.51-52.94)` (1.002x) | `51.50 (50.46-54.01) -> 52.48 (50.95-58.44)` (1.019x) |
| `deftype-proto-call` | 500000 | `52.46 (50.54-55.36) -> 52.89 (50.00-54.79)` (1.008x) | `51.50 (50.54-59.25) -> 51.45 (50.25-53.51)` (0.999x) | `51.03 (50.48-53.05) -> 51.93 (50.05-61.58)` (1.018x) |
| `deftype-ifn-call` | 500000 | `48.39 (47.30-53.76) -> 48.55 (47.47-51.96)` (1.003x) | `48.69 (47.47-53.40) -> 48.84 (46.88-51.29)` (1.003x) | `48.76 (47.17-49.89) -> 48.73 (47.20-58.18)` (0.999x) |

#### Level `advanced` (unreserved, 11 alternated rounds)
| Case | N | Isolated base -> branch ns/call (min-max, ratio) | Mixed fwd base -> branch ns/call (min-max, ratio) | Mixed rev base -> branch ns/call (min-max, ratio) |
|---|---:|---:|---:|---:|
| `host-ifn-single-array` | 300000 | `39.11 (38.13-44.35) -> 41.69 (40.56-42.95)` (1.066x) | `40.92 (39.27-43.10) -> 41.59 (40.13-47.09)` (1.016x) | `65.57 (63.38-71.99) -> 66.95 (65.26-69.26)` (1.021x) |
| `host-ifn-single-default` | 300000 | `39.60 (38.26-42.73) -> 40.42 (38.43-44.39)` (1.021x) | `49.18 (46.57-51.22) -> 49.57 (47.83-52.51)` (1.008x) | `55.20 (51.02-57.26) -> 58.07 (50.62-61.36)` (1.052x) |
| `host-ifn-single-jsclass-call` | 400000 | `4.34 (4.31-5.87) -> 4.32 (4.32-4.78)` (0.996x) | `5.08 (4.95-5.50) -> 5.13 (4.88-5.93)` (1.010x) | `5.41 (4.92-5.70) -> 5.37 (5.09-6.01)` (0.994x) |
| `host-ifn-single-jsclass-invoke` | 300000 | `45.69 (44.26-49.60) -> 45.77 (44.05-48.24)` (1.002x) | `59.81 (57.31-60.98) -> 55.12 (54.17-58.06)` (0.922x) | `57.48 (54.89-61.07) -> 57.92 (55.51-61.16)` (1.008x) |
| `host-ifn-over-string` | 300000 | `40.92 (39.37-45.56) -> 41.27 (39.92-43.38)` (1.008x) | `47.64 (45.44-49.96) -> 51.53 (48.76-57.91)` (1.082x) | `50.08 (47.59-52.32) -> 50.48 (47.68-53.75)` (1.008x) |
| `host-ifn-over-number-var` | 200000 | `84.75 (80.92-87.49) -> 82.96 (81.94-85.96)` (0.979x) | `107.3 (105.9-108.4) -> 121.4 (117.5-144.3)` (1.131x) | `84.62 (80.41-86.68) -> 84.87 (81.70-107.1)` (1.003x) |
| `host-ifn-over-jsclass` | 400000 | `12.61 (12.17-13.67) -> 6.88 (6.62-7.09)` (0.546x) | `13.02 (12.26-13.42) -> 7.82 (7.51-8.89)` (0.601x) | `13.18 (12.88-13.83) -> 7.85 (7.60-8.21)` (0.596x) |
| `host-proto-single-array` | 400000 | `10.54 (10.35-11.93) -> 10.84 (10.33-11.83)` (1.028x) | `11.59 (11.31-12.49) -> 11.69 (11.30-12.68)` (1.009x) | `12.25 (11.94-13.27) -> 12.14 (11.88-12.77)` (0.991x) |
| `host-proto-single-jsclass` | 400000 | `2.01 (1.98-2.69) -> 1.99 (1.97-2.26)` (0.989x) | `4.40 (4.27-4.77) -> 4.36 (4.33-4.46)` (0.992x) | `2.85 (2.67-2.96) -> 2.80 (2.77-2.92)` (0.982x) |
| `deftype-proto-call` | 500000 | `0.92 (0.87-0.95) -> 0.92 (0.86-0.97)` (0.997x) | `1.22 (1.19-1.45) -> 1.23 (1.21-1.38)` (1.004x) | `1.35 (1.24-1.67) -> 1.31 (1.25-1.53)` (0.971x) |
| `deftype-ifn-call` | 500000 | `12.44 (11.83-13.02) -> 12.44 (12.08-13.04)` (1.000x) | `12.93 (12.69-13.69) -> 13.01 (12.66-15.24)` (1.006x) | `12.98 (12.31-13.87) -> 13.56 (12.59-16.01)` (1.045x) |


#### Every row at >= 1.02x slower (8/66 rows)

| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? | All 3 orders |
|---|---|---|---:|---:|---:|---:|---|---|
| `advanced` | `iso` | `host-ifn-single-array` | 300000 | 39.11 (38.13-44.35) | 41.69 (40.56-42.95) | 1.066x | overlap | iso=1.066x (slower), mix-fwd=1.016x (slower), mix-rev=1.021x (slower) |
| `advanced` | `mix-rev` | `host-ifn-single-array` | 300000 | 65.57 (63.38-71.99) | 66.95 (65.26-69.26) | 1.021x | overlap | iso=1.066x (slower), mix-fwd=1.016x (slower), mix-rev=1.021x (slower) |
| `advanced` | `iso` | `host-ifn-single-default` | 300000 | 39.60 (38.26-42.73) | 40.42 (38.43-44.39) | 1.021x | overlap | iso=1.021x (slower), mix-fwd=1.008x (slower), mix-rev=1.052x (slower) |
| `advanced` | `mix-rev` | `host-ifn-single-default` | 300000 | 55.20 (51.02-57.26) | 58.07 (50.62-61.36) | 1.052x | overlap | iso=1.021x (slower), mix-fwd=1.008x (slower), mix-rev=1.052x (slower) |
| `advanced` | `mix-fwd` | `host-ifn-over-string` | 300000 | 47.64 (45.44-49.96) | 51.53 (48.76-57.91) | 1.082x | overlap | iso=1.008x (slower), mix-fwd=1.082x (slower), mix-rev=1.008x (slower) |
| `advanced` | `mix-fwd` | `host-ifn-over-number-var` | 200000 | 107.3 (105.9-108.4) | 121.4 (117.5-144.3) | 1.131x | SLOWER (no overlap) | iso=0.979x (faster), mix-fwd=1.131x (slower), mix-rev=1.003x (slower) |
| `advanced` | `iso` | `host-proto-single-array` | 400000 | 10.54 (10.35-11.93) | 10.84 (10.33-11.83) | 1.028x | overlap | iso=1.028x (slower), mix-fwd=1.009x (slower), mix-rev=0.991x (faster) |
| `advanced` | `mix-rev` | `deftype-ifn-call` | 500000 | 12.98 (12.31-13.87) | 13.56 (12.59-16.01) | 1.045x | overlap | iso=1.000x (same), mix-fwd=1.006x (slower), mix-rev=1.045x (slower) |

### `var-call-cost.bb` timings — all 25 cases (unreserved, 11 alternated rounds)

Run command: `bb benchmarks/var-call-cost.bb --base target/bench/light-cljs-master-a9ff9116 --branch target/bench/light-cljs-branch-4e5e87b0 --rounds 11` (1-min load average (unreserved): compile 2.68, run 2.68 -> 2.13; Checksums: 25/25 identical across base, branch, levels, modes, and rounds). Summary: 0/150 rows non-overlapping slower.

#### Level `none` (unreserved, 11 alternated rounds vs. `a9ff9116f`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `direct-0` | 2000000 | `38.71 (38.13-40.89) -> 39.07 (38.25-44.25)` (1.009x) | `39.19 (38.25-42.90) -> 38.52 (38.10-41.01)` (0.983x) | `39.19 (38.17-42.07) -> 39.94 (38.35-41.89)` (1.019x) |
| `direct-1` | 2000000 | `39.25 (38.38-41.55) -> 39.48 (38.43-41.20)` (1.006x) | `39.36 (38.33-41.27) -> 38.87 (38.50-41.99)` (0.988x) | `39.25 (38.39-41.30) -> 40.49 (38.68-43.55)` (1.032x) |
| `direct-2` | 2000000 | `39.04 (38.58-43.10) -> 39.06 (38.41-42.05)` (1.001x) | `39.35 (38.59-43.05) -> 38.73 (38.36-41.87)` (0.984x) | `39.21 (38.16-42.37) -> 39.74 (38.71-42.37)` (1.014x) |
| `direct-3` | 2000000 | `39.68 (39.49-41.59) -> 41.18 (39.50-41.77)` (1.038x) | `40.60 (39.51-42.68) -> 39.94 (39.46-44.03)` (0.984x) | `40.30 (39.46-42.42) -> 41.18 (39.92-43.97)` (1.022x) |
| `direct-variadic` | 500000 | `79.02 (76.98-84.70) -> 81.18 (77.42-86.29)` (1.027x) | `79.37 (77.47-82.50) -> 78.92 (77.18-82.07)` (0.994x) | `80.85 (78.38-90.26) -> 81.03 (77.68-87.58)` (1.002x) |
| `var-held-0` | 200000 | `44.26 (42.90-46.21) -> 44.43 (42.39-46.86)` (1.004x) | `44.27 (42.93-45.57) -> 43.58 (42.39-46.28)` (0.984x) | `43.32 (41.23-46.25) -> 45.69 (42.16-47.46)` (1.055x) |
| `var-held-1` | 200000 | `44.01 (42.59-45.85) -> 45.67 (43.81-48.38)` (1.038x) | `43.82 (42.71-46.17) -> 43.49 (42.03-47.30)` (0.992x) | `44.39 (42.64-47.12) -> 45.20 (43.27-46.85)` (1.018x) |
| `var-held-2` | 200000 | `43.06 (41.86-46.08) -> 44.11 (42.56-45.92)` (1.024x) | `43.88 (42.30-45.45) -> 43.14 (42.77-45.89)` (0.983x) | `44.30 (42.96-48.45) -> 45.07 (43.27-48.20)` (1.017x) |
| `var-held-3` | 200000 | `45.26 (43.80-51.76) -> 45.72 (43.43-50.63)` (1.010x) | `45.17 (42.99-48.33) -> 44.49 (43.94-47.30)` (0.985x) | `45.25 (44.00-53.49) -> 46.47 (44.07-49.03)` (1.027x) |
| `var-held-variadic` | 100000 | `89.26 (87.29-93.73) -> 88.99 (87.97-92.99)` (0.997x) | `85.80 (83.90-89.16) -> 86.85 (82.44-89.73)` (1.012x) | `86.62 (83.47-89.82) -> 88.30 (85.21-91.20)` (1.019x) |
| `deref-held-1` | 500000 | `53.42 (51.81-56.91) -> 52.89 (51.23-57.38)` (0.990x) | `64.29 (62.32-66.50) -> 63.29 (62.12-66.10)` (0.985x) | `65.28 (63.15-69.39) -> 67.41 (64.16-79.76)` (1.033x) |
| `deref-lit-1` | 10000 | `308.5 (301.9-357.2) -> 308.1 (305.2-337.6)` (0.999x) | `277.8 (265.6-291.5) -> 288.2 (268.1-294.0)` (1.038x) | `228.7 (217.5-254.2) -> 235.5 (228.1-255.5)` (1.030x) |
| `var-lit-0` | 10000 | `286.0 (281.0-305.6) -> 294.0 (278.6-305.2)` (1.028x) | `193.4 (186.8-203.4) -> 191.0 (184.1-197.1)` (0.988x) | `180.0 (173.6-186.5) -> 177.8 (162.7-192.9)` (0.988x) |
| `var-lit-1` | 10000 | `306.6 (299.7-329.0) -> 304.8 (300.5-314.8)` (0.994x) | `217.0 (204.7-223.4) -> 217.1 (210.8-222.6)` (1.000x) | `207.1 (201.8-217.9) -> 212.2 (196.1-255.4)` (1.024x) |
| `var-lit-2` | 10000 | `317.4 (311.5-324.1) -> 320.6 (311.2-329.4)` (1.010x) | `220.8 (211.1-231.3) -> 221.8 (205.5-236.1)` (1.005x) | `225.8 (215.1-239.5) -> 223.5 (217.1-258.9)` (0.990x) |
| `var-lit-3` | 10000 | `328.1 (319.3-351.2) -> 330.6 (324.9-335.9)` (1.008x) | `227.8 (213.0-239.2) -> 231.7 (214.2-249.2)` (1.017x) | `231.5 (225.2-251.1) -> 233.9 (229.2-268.8)` (1.010x) |
| `var-lit-variadic` | 10000 | `389.0 (380.6-401.5) -> 386.7 (380.4-399.2)` (0.994x) | `294.9 (284.3-311.1) -> 292.5 (288.2-306.7)` (0.992x) | `290.2 (276.0-301.5) -> 294.7 (273.1-326.5)` (1.015x) |
| `apply-direct-3` | 500000 | `162.8 (158.0-183.3) -> 164.1 (161.1-170.7)` (1.008x) | `163.4 (159.7-166.6) -> 165.6 (158.3-173.0)` (1.013x) | `164.7 (160.2-169.7) -> 165.5 (157.3-168.8)` (1.005x) |
| `apply-var-held-3` | 200000 | `169.4 (165.1-175.6) -> 169.8 (165.9-181.7)` (1.003x) | `166.3 (163.8-177.6) -> 167.6 (163.3-170.0)` (1.008x) | `170.8 (166.8-173.3) -> 168.7 (164.3-178.7)` (0.988x) |
| `apply-var-lit-3` | 10000 | `497.0 (488.4-532.9) -> 496.8 (485.7-510.2)` (1.000x) | `367.1 (359.5-388.3) -> 370.2 (359.1-397.0)` (1.009x) | `385.9 (373.3-405.3) -> 385.6 (374.6-404.0)` (0.999x) |
| `apply-direct-variadic` | 300000 | `137.3 (133.1-142.7) -> 138.7 (134.6-140.6)` (1.010x) | `142.0 (138.3-144.0) -> 142.4 (138.4-148.7)` (1.003x) | `133.7 (132.4-138.1) -> 134.7 (131.8-139.7)` (1.008x) |
| `apply-var-held-variadic` | 100000 | `165.0 (159.1-172.0) -> 163.6 (159.6-204.4)` (0.991x) | `139.5 (136.9-142.8) -> 141.0 (135.3-144.1)` (1.011x) | `153.3 (148.3-165.2) -> 151.7 (148.0-160.6)` (0.989x) |
| `apply-var-lit-variadic` | 10000 | `513.5 (504.0-528.5) -> 509.9 (500.9-531.3)` (0.993x) | `328.1 (314.0-343.9) -> 328.0 (313.9-342.1)` (1.000x) | `445.4 (430.1-517.7) -> 441.2 (428.3-451.4)` (0.991x) |
| `var-escape-call-1` | 100000 | `144.3 (140.3-150.5) -> 144.0 (139.5-184.4)` (0.998x) | `139.3 (137.7-145.5) -> 139.0 (137.1-140.9)` (0.998x) | `138.9 (136.7-141.5) -> 139.4 (135.5-157.8)` (1.003x) |
| `var-escape-sym-hash` | 100000 | `210.8 (207.7-217.5) -> 211.2 (208.7-220.9)` (1.002x) | `208.7 (205.2-214.4) -> 211.2 (205.9-216.4)` (1.012x) | `188.7 (186.2-191.7) -> 187.4 (183.8-203.3)` (0.993x) |

#### Level `advanced` (unreserved, 11 alternated rounds vs. `a9ff9116f`)

| Case | N | Isolated base -> branch `ns/call` (min-max, ratio) | Mixed fwd base -> branch `ns/call` (min-max, ratio) | Mixed rev base -> branch `ns/call` (min-max, ratio) |
|---|---:|---:|---:|---:|
| `direct-0` | 2000000 | `1.13 (1.09-1.28) -> 1.13 (1.10-1.19)` (0.994x) | `0.53 (0.49-0.61) -> 0.54 (0.49-0.67)` (1.022x) | `0.59 (0.56-0.64) -> 0.57 (0.55-0.61)` (0.970x) |
| `direct-1` | 2000000 | `1.12 (1.08-1.22) -> 1.11 (1.10-1.18)` (0.991x) | `0.62 (0.60-0.71) -> 0.63 (0.60-0.82)` (1.010x) | `0.59 (0.56-0.69) -> 0.58 (0.57-0.64)` (0.988x) |
| `direct-2` | 2000000 | `0.54 (0.53-0.60) -> 0.55 (0.52-0.59)` (1.013x) | `0.60 (0.56-0.64) -> 0.60 (0.57-0.77)` (0.997x) | `0.57 (0.54-0.65) -> 0.57 (0.55-0.69)` (0.997x) |
| `direct-3` | 2000000 | `0.54 (0.53-0.60) -> 0.55 (0.53-0.61)` (1.016x) | `0.58 (0.54-0.73) -> 0.58 (0.54-0.68)` (1.003x) | `0.57 (0.56-0.63) -> 0.59 (0.56-0.63)` (1.024x) |
| `direct-variadic` | 500000 | `5.16 (5.00-5.65) -> 5.16 (5.04-5.58)` (0.999x) | `5.88 (5.76-6.35) -> 5.88 (5.76-7.25)` (1.000x) | `5.57 (5.44-5.95) -> 5.70 (5.48-6.38)` (1.024x) |
| `var-held-0` | 200000 | `5.51 (4.39-5.87) -> 5.49 (4.65-5.79)` (0.997x) | `5.67 (5.26-6.21) -> 5.76 (5.60-7.14)` (1.017x) | `5.38 (5.17-5.66) -> 5.37 (5.16-5.77)` (0.998x) |
| `var-held-1` | 200000 | `4.62 (4.24-5.24) -> 4.51 (4.12-4.86)` (0.975x) | `5.46 (5.18-5.86) -> 5.53 (5.25-6.61)` (1.012x) | `5.36 (5.17-5.56) -> 5.31 (5.17-5.74)` (0.990x) |
| `var-held-2` | 200000 | `4.69 (4.53-4.95) -> 4.74 (4.47-5.80)` (1.011x) | `5.83 (5.53-6.08) -> 5.82 (5.41-6.86)` (0.998x) | `5.81 (5.54-6.02) -> 5.80 (5.53-6.13)` (0.998x) |
| `var-held-3` | 200000 | `4.57 (4.35-4.90) -> 4.61 (4.38-4.92)` (1.008x) | `5.72 (5.51-6.15) -> 5.74 (5.17-7.19)` (1.002x) | `5.81 (5.50-5.98) -> 5.75 (5.43-6.77)` (0.991x) |
| `var-held-variadic` | 100000 | `44.47 (43.04-46.10) -> 44.45 (43.58-47.31)` (0.999x) | `43.85 (42.56-48.29) -> 43.75 (42.16-53.70)` (0.998x) | `40.11 (38.53-47.70) -> 39.68 (38.43-44.43)` (0.989x) |
| `deref-held-1` | 500000 | `4.95 (4.84-5.12) -> 4.86 (4.48-5.12)` (0.982x) | `5.28 (4.95-5.71) -> 5.33 (5.17-6.19)` (1.010x) | `5.23 (4.97-5.48) -> 5.33 (5.06-5.63)` (1.019x) |
| `deref-lit-1` | 10000 | `6.80 (6.35-7.30) -> 6.74 (6.35-7.64)` (0.991x) | `10.81 (9.18-12.38) -> 9.95 (8.87-12.89)` (0.920x) | `9.60 (7.85-18.01) -> 8.92 (8.13-12.97)` (0.930x) |
| `var-lit-0` | 10000 | `6.92 (6.49-8.21) -> 6.75 (6.37-7.95)` (0.977x) | `9.44 (7.20-12.96) -> 10.15 (7.49-11.65)` (1.076x) | `9.65 (7.62-19.31) -> 8.77 (7.16-16.23)` (0.910x) |
| `var-lit-1` | 10000 | `6.89 (6.16-8.43) -> 6.87 (6.42-13.46)` (0.997x) | `10.18 (9.42-13.82) -> 9.64 (8.73-12.07)` (0.947x) | `9.73 (8.14-14.51) -> 9.77 (8.16-14.20)` (1.003x) |
| `var-lit-2` | 10000 | `6.63 (6.32-7.37) -> 6.71 (6.28-10.10)` (1.013x) | `10.07 (8.18-11.75) -> 9.34 (7.18-11.00)` (0.927x) | `9.58 (8.84-18.72) -> 9.67 (8.83-11.68)` (1.010x) |
| `var-lit-3` | 10000 | `6.96 (6.44-8.05) -> 6.57 (6.43-6.77)` (0.943x) | `10.00 (8.40-13.51) -> 9.88 (7.79-11.92)` (0.988x) | `9.93 (9.00-11.91) -> 10.52 (9.60-14.70)` (1.059x) |
| `var-lit-variadic` | 10000 | `39.93 (38.33-47.35) -> 39.42 (36.90-45.75)` (0.987x) | `33.30 (28.45-37.10) -> 34.70 (27.13-39.44)` (1.042x) | `33.32 (29.18-37.45) -> 34.72 (31.18-46.60)` (1.042x) |
| `apply-direct-3` | 500000 | `17.37 (17.14-18.51) -> 17.27 (17.05-17.62)` (0.994x) | `17.15 (16.90-18.90) -> 17.17 (16.88-17.60)` (1.001x) | `16.90 (16.71-17.58) -> 16.94 (16.73-17.83)` (1.002x) |
| `apply-var-held-3` | 200000 | `24.54 (24.06-26.79) -> 24.88 (24.40-26.24)` (1.014x) | `35.06 (34.26-36.91) -> 35.30 (34.72-36.68)` (1.007x) | `36.06 (35.51-38.38) -> 36.66 (35.76-38.20)` (1.017x) |
| `apply-var-lit-3` | 10000 | `73.74 (72.51-83.15) -> 75.80 (72.46-82.39)` (1.028x) | `28.01 (26.45-30.64) -> 27.91 (26.32-28.86)` (0.996x) | `58.10 (50.56-62.56) -> 58.46 (49.62-61.25)` (1.006x) |
| `apply-direct-variadic` | 300000 | `27.70 (27.15-28.41) -> 27.67 (27.09-28.39)` (0.999x) | `28.68 (27.83-29.79) -> 28.63 (28.10-31.83)` (0.998x) | `28.62 (28.10-29.72) -> 28.46 (28.16-28.95)` (0.994x) |
| `apply-var-held-variadic` | 100000 | `70.20 (68.49-71.46) -> 70.45 (69.39-72.45)` (1.004x) | `67.92 (66.52-70.01) -> 67.88 (66.49-71.56)` (0.999x) | `72.84 (71.22-76.65) -> 72.53 (70.90-76.84)` (0.996x) |
| `apply-var-lit-variadic` | 10000 | `78.09 (75.64-90.16) -> 77.17 (73.88-94.55)` (0.988x) | `38.03 (35.91-41.65) -> 38.46 (35.08-48.78)` (1.011x) | `81.62 (77.78-98.41) -> 80.27 (76.38-83.80)` (0.984x) |
| `var-escape-call-1` | 100000 | `23.13 (22.69-24.48) -> 23.00 (22.10-23.71)` (0.994x) | `22.30 (21.55-24.73) -> 21.84 (21.16-23.56)` (0.979x) | `22.37 (21.58-23.48) -> 22.21 (21.48-23.05)` (0.993x) |
| `var-escape-sym-hash` | 100000 | `20.95 (19.85-21.26) -> 20.96 (19.44-22.03)` (1.001x) | `20.05 (19.29-22.21) -> 20.12 (19.36-21.12)` (1.003x) | `21.14 (20.56-22.38) -> 20.78 (19.97-22.35)` (0.983x) |

#### Every row at >= 1.02x slower (21/150 rows)

| Level | Mode | Case | N | Base `ns/call` (min-max) | Branch `ns/call` (min-max) | Branch/Base | Overlap? | All 3 orders |
|---|---|---|---:|---:|---:|---:|---|---|
| `none` | `mix-rev` | `direct-1` | 2000000 | 39.25 (38.39-41.30) | 40.49 (38.68-43.55) | 1.032x | overlap | iso=1.006x (slower), mix-fwd=0.988x (faster), mix-rev=1.032x (slower) |
| `none` | `iso` | `direct-3` | 2000000 | 39.68 (39.49-41.59) | 41.18 (39.50-41.77) | 1.038x | overlap | iso=1.038x (slower), mix-fwd=0.984x (faster), mix-rev=1.022x (slower) |
| `none` | `mix-rev` | `direct-3` | 2000000 | 40.30 (39.46-42.42) | 41.18 (39.92-43.97) | 1.022x | overlap | iso=1.038x (slower), mix-fwd=0.984x (faster), mix-rev=1.022x (slower) |
| `none` | `iso` | `direct-variadic` | 500000 | 79.02 (76.98-84.70) | 81.18 (77.42-86.29) | 1.027x | overlap | iso=1.027x (slower), mix-fwd=0.994x (faster), mix-rev=1.002x (slower) |
| `none` | `mix-rev` | `var-held-0` | 200000 | 43.32 (41.23-46.25) | 45.69 (42.16-47.46) | 1.055x | overlap | iso=1.004x (slower), mix-fwd=0.984x (faster), mix-rev=1.055x (slower) |
| `none` | `iso` | `var-held-1` | 200000 | 44.01 (42.59-45.85) | 45.67 (43.81-48.38) | 1.038x | overlap | iso=1.038x (slower), mix-fwd=0.992x (faster), mix-rev=1.018x (slower) |
| `none` | `iso` | `var-held-2` | 200000 | 43.06 (41.86-46.08) | 44.11 (42.56-45.92) | 1.024x | overlap | iso=1.024x (slower), mix-fwd=0.983x (faster), mix-rev=1.017x (slower) |
| `none` | `mix-rev` | `var-held-3` | 200000 | 45.25 (44.00-53.49) | 46.47 (44.07-49.03) | 1.027x | overlap | iso=1.010x (slower), mix-fwd=0.985x (faster), mix-rev=1.027x (slower) |
| `none` | `mix-rev` | `deref-held-1` | 500000 | 65.28 (63.15-69.39) | 67.41 (64.16-79.76) | 1.033x | overlap | iso=0.990x (faster), mix-fwd=0.985x (faster), mix-rev=1.033x (slower) |
| `none` | `mix-fwd` | `deref-lit-1` | 10000 | 277.8 (265.6-291.5) | 288.2 (268.1-294.0) | 1.038x | overlap | iso=0.999x (faster), mix-fwd=1.038x (slower), mix-rev=1.030x (slower) |
| `none` | `mix-rev` | `deref-lit-1` | 10000 | 228.7 (217.5-254.2) | 235.5 (228.1-255.5) | 1.030x | overlap | iso=0.999x (faster), mix-fwd=1.038x (slower), mix-rev=1.030x (slower) |
| `none` | `iso` | `var-lit-0` | 10000 | 286.0 (281.0-305.6) | 294.0 (278.6-305.2) | 1.028x | overlap | iso=1.028x (slower), mix-fwd=0.988x (faster), mix-rev=0.988x (faster) |
| `none` | `mix-rev` | `var-lit-1` | 10000 | 207.1 (201.8-217.9) | 212.2 (196.1-255.4) | 1.024x | overlap | iso=0.994x (faster), mix-fwd=1.000x (same), mix-rev=1.024x (slower) |
| `advanced` | `mix-fwd` | `direct-0` | 2000000 | 0.53 (0.49-0.61) | 0.54 (0.49-0.67) | 1.022x | overlap | iso=0.994x (faster), mix-fwd=1.022x (slower), mix-rev=0.970x (faster) |
| `advanced` | `mix-rev` | `direct-3` | 2000000 | 0.57 (0.56-0.63) | 0.59 (0.56-0.63) | 1.024x | overlap | iso=1.016x (slower), mix-fwd=1.003x (slower), mix-rev=1.024x (slower) |
| `advanced` | `mix-rev` | `direct-variadic` | 500000 | 5.57 (5.44-5.95) | 5.70 (5.48-6.38) | 1.024x | overlap | iso=0.999x (faster), mix-fwd=1.000x (same), mix-rev=1.024x (slower) |
| `advanced` | `mix-fwd` | `var-lit-0` | 10000 | 9.44 (7.20-12.96) | 10.15 (7.49-11.65) | 1.076x | overlap | iso=0.977x (faster), mix-fwd=1.076x (slower), mix-rev=0.910x (faster) |
| `advanced` | `mix-rev` | `var-lit-3` | 10000 | 9.93 (9.00-11.91) | 10.52 (9.60-14.70) | 1.059x | overlap | iso=0.943x (faster), mix-fwd=0.988x (faster), mix-rev=1.059x (slower) |
| `advanced` | `mix-fwd` | `var-lit-variadic` | 10000 | 33.30 (28.45-37.10) | 34.70 (27.13-39.44) | 1.042x | overlap | iso=0.987x (faster), mix-fwd=1.042x (slower), mix-rev=1.042x (slower) |
| `advanced` | `mix-rev` | `var-lit-variadic` | 10000 | 33.32 (29.18-37.45) | 34.72 (31.18-46.60) | 1.042x | overlap | iso=0.987x (faster), mix-fwd=1.042x (slower), mix-rev=1.042x (slower) |
| `advanced` | `iso` | `apply-var-lit-3` | 10000 | 73.74 (72.51-83.15) | 75.80 (72.46-82.39) | 1.028x | overlap | iso=1.028x (slower), mix-fwd=0.996x (faster), mix-rev=1.006x (slower) |
