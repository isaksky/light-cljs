# Standard namespaces benchmarks: light-cljs vs. shadow-cljs

Reproducible programs and measurement script for the five bundled standard namespaces (`clojure.math` / `cljs.math`, `clojure.core.protocols`, `clojure.datafy`, `clojure.zip`, and `clojure.data`) live in [`benchmarks/standard-namespaces/`](standard-namespaces/).

## Programs and methodology

Measured with [`benchmarks/standard-namespaces/bench.bb`](standard-namespaces/bench.bb), which builds equivalent ClojureScript programs with both compilers at maximum optimization (`light-cljs release <id>`, using `--optimize advanced` and `:elide-asserts true` by default, vs. `clojure -M:shadow release <id>` with shadow-cljs `3.5.3` and ClojureScript `1.12.145`), verifies byte-for-byte identical standard output in Node.js for every program, and measures output size, clean build time, cached rebuild time (nothing changed), and Node.js load time:

- `prn` ([`prn.cljs`](standard-namespaces/src/std_bench/prn.cljs)): baseline without any of the five standard namespaces — prints `{:a 1 :b [1 2 3]}` with `prn`.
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
- **light-cljs after empty `extendType` elimination (`light-cljs-1199`):** release V8 build with `src/rta.rs` empty-extension elimination (`SHA-256 ea032dc04a6a93b3...`, 1-minute load `7.33` unreserved).
- **shadow-cljs:** `3.5.3` (ClojureScript `1.12.145`), run via `clojure -M:shadow release|compile <id>` and resident `shadow.cljs.devtools.api/compile`.
- **Other tools:** Node.js `v26.12.1`, Clojure Command Line Interface `1.12.7.1681`, OpenJDK `25.0.2`, Babashka `1.13.230`.
- **Machine:** macOS `15.7.3`, Apple M3 Ultra (Virtual, `VirtualMac2,1`), 24 processor cores, 32 GiB memory.
- **Unreserved:** peer workers ran builds and test suites on the same machine; no run waited for a quiet machine. The 1-minute load average before every build is recorded per table row (ranged from `6.53` to `15.58`).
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

## Build time and Node.js load time (`89d65bd4`, unreserved)

### Clean build (`advanced` / `release`, 5 alternated rounds, unreserved)

| Program | light-cljs wall | light-cljs peak memory | shadow-cljs wall (fresh Java Virtual Machine) | shadow-cljs peak memory | 1-minute load before |
|---|---:|---:|---:|---:|---:|
| `prn` | 20.0 ms (18.6-21.6) | 18.8 MB (18.6-18.9) | 8.940 s (8.721-10.396) | 1149.5 MB (1095.9-1241.6) | 7.95-14.11 |
| `math` | 53.3 ms (49.5-54.1) | 47.5 MB (46.4-48.3) | 9.186 s (8.894-11.246) | 1122.9 MB (1096.1-1292.8) | 7.60-14.22 |
| `core-protocols` | 47.5 ms (45.3-47.8) | 42.9 MB (42.9-44.0) | 9.080 s (8.888-9.989) | 1114.2 MB (1095.4-1143.4) | 7.95-14.90 |
| `datafy` | 48.2 ms (45.6-49.9) | 44.7 MB (44.3-45.0) | 9.115 s (8.955-10.113) | 1166.9 MB (1124.6-1237.9) | 7.95-15.06 |
| `zip` | 54.3 ms (50.4-56.4) | 54.0 MB (53.8-55.8) | 8.915 s (8.852-10.702) | 1116.0 MB (1057.5-1169.9) | 7.95-14.97 |
| `data` | 52.2 ms (50.8-55.6) | 43.8 MB (43.6-44.3) | 8.996 s (8.912-9.996) | 1115.8 MB (1017.1-1174.4) | 7.95-15.58 |
| `all-five` | 66.0 ms (65.2-71.5) | 59.9 MB (58.0-61.7) | 9.293 s (9.121-9.682) | 1146.7 MB (1097.8-1177.4) | 7.95-14.62 |

### Rebuild, nothing changed (cached, 5 alternated rounds, unreserved)

| Program | light-cljs `compile` | light-cljs `release` | light-cljs `release` peak memory | shadow-cljs command-line `compile` (fresh Java Virtual Machine) | shadow-cljs peak memory | 1-minute load before |
|---|---:|---:|---:|---:|---:|---:|
| `prn` | 21.0 ms (19.4-22.7) | 19.6 ms (7.9-19.9) | 18.3 MB (9.8-18.5) | 4.423 s (4.206-4.467) | 746.6 MB (696.7-754.3) | 7.02-9.55 |
| `math` | 23.1 ms (21.8-24.7) | 20.9 ms (8.7-22.2) | 20.6 MB (12.3-20.7) | 4.362 s (4.301-4.454) | 739.3 MB (670.6-743.7) | 6.86-9.55 |
| `core-protocols` | 21.1 ms (20.4-23.0) | 22.0 ms (7.9-23.0) | 18.9 MB (10.2-19.0) | 4.443 s (4.342-4.742) | 734.7 MB (654.1-745.3) | 6.79-9.55 |
| `datafy` | 21.2 ms (20.7-23.9) | 23.5 ms (22.8-26.8) | 19.8 MB (19.6-20.0) | 4.507 s (4.344-4.753) | 691.9 MB (677.7-743.8) | 7.02-9.55 |
| `zip` | 21.7 ms (21.3-23.0) | 24.1 ms (8.0-25.7) | 20.0 MB (10.9-20.5) | 4.522 s (4.313-5.806) | 732.6 MB (650.2-764.2) | 7.02-9.55 |
| `data` | 23.4 ms (22.3-23.6) | 26.2 ms (9.0-30.6) | 20.4 MB (11.4-20.5) | 4.452 s (4.312-4.778) | 732.1 MB (653.6-747.6) | 6.93-9.55 |
| `all-five` | 27.2 ms (26.5-33.1) | 29.8 ms (11.9-31.1) | 23.0 MB (14.4-23.0) | 4.432 s (4.370-4.515) | 736.7 MB (695.9-747.5) | 6.53-9.55 |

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

### Node.js load time (`advanced` / `release`, 5 alternated rounds, unreserved)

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

- **Clean build time and peak memory (every program):** `20.0-66.0 ms` wall at `18.8-59.9 MB` peak memory vs. shadow-cljs `8.915-9.293 s` (fresh Java Virtual Machine) at `1,114.2-1,166.9 MB` peak memory (**141x-447x faster**, **19x-61x lower peak memory**). Requiring a bundled standard namespace adds `+27.5` to `+46.0 ms` to a clean build (mostly fixed V8 macro-host startup for non-native macros such as `defprotocol`/`extend-protocol`/`defrecord`/`assert`).
- **Cached rebuild, nothing changed (every program, including vs. resident Java Virtual Machine):** `19.6-29.8 ms` (`release`) and `21.0-27.2 ms` (`compile`) at `18.3-23.0 MB` peak memory vs. shadow-cljs command-line `4.362-4.522 s` (`691.9-746.6 MB`) and resident-Java-Virtual-Machine shadow-cljs `225.8-246.8 ms` (`975.7 MB` resident process) — **7.6x-12.0x faster than resident-Java-Virtual-Machine shadow-cljs** at **~42x-53x lower peak memory**.
- **Output size on `prn`, `math`, and unused requires:** `prn` is `28,747` vs. `90,085` raw (`3.1x` smaller) and `8,606` vs. `19,295` `gzip -9` (`2.2x` smaller); `math` is `28,480` vs. `90,363` raw (`3.2x` smaller, `-267` vs. `+278` delta) and `8,675` vs. `19,455` `gzip -9` (`+69` vs. `+160` delta); `unused-datafy` (after `light-cljs-1199`) is `197` vs. `89,379` raw (`+0` delta, `453x` smaller) and `193` vs. `19,023` `gzip -9`.
- **Raw output size on `core-protocols`:** `84,267` vs. `96,991` raw (`12,724` bytes smaller), though `gzip -9` and delta vs. `prn` lose (below).
- **Node.js load time on `math`, `core-protocols`, `datafy`, `zip`:** medians are `0.2-2.8 ms` faster than shadow-cljs on first output (`54.9-58.4 ms` vs. `57.8-60.6 ms`), with overlapping min-max ranges.

### Where light-cljs loses (and `--size-report` causes)

1. **Unused `clojure.datafy` require (`unused-datafy`: baseline `+49,127` raw / `+14,315` `gzip -9` vs. shadow-cljs `+0` / `+1`) — FIXED in `light-cljs-1199`:**
   - Baseline `--size-report`: `385` of `2,342` runtime units (`49,062` runtime bytes) kept by `rt$extendType` (`97` units, `11,016 B`), `rt$Var (extended)` (`274` units, `36,386 B`), `rt$ExceptionInfo` (`830 B`), `rt$Reduced` (`294 B`), `rt$Delay` (`231 B`), `rt$Atom` (`148 B`), and `rt$Volatile` (`78 B`).
   - Cause & fix: rapid type analysis (`src/rta.rs`) stripped all method bodies from the seven top-level `extend-protocol` calls, but previously only dropped empty `extend-type` forms targeting earlier program types or string host type names. Extending `Walker::quiet_target` in `src/rta.rs` to also drop discarded empty `extend-type` forms on unreplaced runtime constructors (`CoreFn` with uppercase runtime names) and unmodified standard ECMAScript built-in constructors (`js/Error`, `js/Map`, `js/Array`, etc.) reduced `unused-datafy` from `49,324` raw (`14,507` `gzip -9`) to **`197` raw (`193` `gzip -9`, 0 runtime units)**, matching `baseline-log`.
2. **`core-protocols` (`gzip -9` `24,435` vs. `20,628`, `+3,807 B`; raw delta `+55,520` vs. `+6,906`):**
   - `--size-report`: `645` of `2,342` runtime units (`82,720` runtime bytes); `rt$extendType` alone keeps **`308` units (`34,863 B`)** (`installMethods` `2,584 B`, `extendType` `1,980 B`, `nthOf` `1,241 B`, `coreProtocolNames` `988 B`, `extendedMethod` `820 B`, `protocolHooks.satisfies` `585 B`, `protocolMaskNames` `539 B`, `builtinCoreImplementation` `477 B`, plus `seqOf`/`firstOf`/`restSeq`/`countOf` via `IFn` installation) even though only program-defined protocols (`Datafiable`, `Navigable`) are extended.
   - Follow-up: **`light-cljs-1201`** (split user-only `extendType` from core-protocol patching at `advanced`).
3. **`zip` (raw `124,863` vs. `97,037`, `+27,826 B`; `gzip -9` `32,531` vs. `20,782`, `+11,749 B`):**
   - `--size-report`: `828` of `2,342` runtime units (`122,930` runtime bytes) driven by two independent roots:
     - `rt$withMeta` keeps **`202` units (`31,910 B`)**, pulling `fnWithMeta` -> `apply` (`2,538 B`), `applyDirect` (`1,376 B`), `applyFixed` (`816 B`), `ifnInvokeEntry` (`368 B`), `ifnPrototype` (`305 B`), even though every `with-meta` site in the program operates on a vector and `src/js_runtime.js` already provides `collectionWithMeta` for non-function values (`vec` itself also calls `withMeta(value, null)` after `isVector(value)`). Follow-up: **`light-cljs-1202`**.
     - `rt$vec(...)` keeps **`297` units (`47,038 B`)** because `vec` delegates to generic `into(vector(), value)`, dragging in `into`, `transduce`, `transient`, `persistentBang`, `conjBangOwn`, and (because the program also uses small array maps) `makeMap.transient`, `makeMap.assocTransient`, `makeMap.intoMap`, `PersistentHashMapValue`, `hashNodeAssoc` (`1,660 B`), and `hashNodeAssocTransient` (`1,585 B`). Follow-up: **`light-cljs-1203`**.
4. **`datafy` (raw `109,883` vs. `100,196`, `+9,687 B`; `gzip -9` `30,972` vs. `21,718`, `+9,254 B`):**
   - `--size-report`: `809` of `2,342` runtime units (`108,392` runtime bytes): `rt$extendType` (`308` units, `34,895 B`; `light-cljs-1201`), `rt$varyMeta(...)` (`59` units, `12,013 B`, pulling `apply`/`applyDirect`/`applyFixed`/`fnWithMeta`), and `rt$assoc` escaped as a first-class value to `(vary-meta v assoc ::obj x)` (`290` units, `38,450 B`, pulling `assoc.variadic`, `PersistentHashMapValue`, `hashNodeAssoc`, `KeySeqCell`). Additionally, `Var` extended alone (`RootUse::Extend`) directly requires `makeVar` -> `apply` (`36.4 KB` when `apply` is not already kept).
   - Follow-up: **`light-cljs-1204`** (lower fixed-arity `vary-meta` and decouple `Var` prototype from `makeVar`), plus `light-cljs-1201`.
5. **`data` (raw `172,334` vs. `113,587`, `+58,747 B`; `gzip -9` `46,298` vs. `23,969`, `+22,329 B`) and `all-five` (raw `185,924` vs. `121,229`, `+64,695 B`; `gzip -9` `50,432` vs. `26,295`, `+24,137 B`), plus Node.js load time (`+2.5` to `+3.7 ms` first output and `+2.5 MB` peak memory):**
   - `--size-report`: `1,149` of `2,342` runtime units (`167,619` runtime bytes) for `data` and `1,231` units (`177,209` runtime bytes) for `all-five`, combining `light-cljs-1201`–`light-cljs-1204` with `rt$assocSite(...)` (`194-221` units, `28,884-34,725 B`), `rt$apply(...)` (`155` units, `25,108 B` in `data`), `rt$disj` (`92-100` units, `13,952-14,826 B`), `rt$remove(...)` (`99` units, `13,726-14,133 B`, pulling full transducer and chunked/lazy sequence machinery for 2-arity `(remove pred coll)`), and un-mangled keyed runtime property names (`cljs$core$...$<key>`) across ~1,200 retained units (whereas Closure Compiler's `RenameProperties` mangles internal property names to 1-2 characters).
   - Follow-up: **`light-cljs-1205`** (in addition to `light-cljs-1201`–`light-cljs-1204`).
6. **`prn` Node.js load median (`57.3 ms` vs. `56.4 ms` first output, `+0.9 ms`, overlapping ranges `53.7-59.8` vs. `55.0-60.7 ms`):** within unreserved noise (light-cljs's `prn` bundle is 3.1x smaller; the `:esm` dynamic/module runner adds a small module-resolution overhead vs. CommonJS `:node-script`).
