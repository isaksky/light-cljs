# End-to-End BBP vs V8 Benchmark Synthesis and Architecture Decision Report (`light-cljs-1321`)

Final apples-to-apples synthesis of the `bbp-10x-speedup` investigation
(`light-cljs-1312` through `light-cljs-1320`), comparing matched
`LIGHT_CLJS_BBP_PGO=on` release binaries of the starting baseline
(`d87823b46`), the combined new BBP stack (`1c7674a1a`, default
`LIGHT_CLJS_BBP_AOT=top300`, `BBP_TRANSPORT=inprocess-bin`,
`BBP_METHOD_JIT=off`), and V8 (`1c7674a1a`, `--no-default-features --features
v8-macros`) on Apple M3 Ultra (24 P-cores, 32 GiB RAM, macOS arm64,
`goose v2026.6-246-g5c0acb39`, Apple Clang 21.0.0, Babashka 1.13.230,
Node v26.12.1).

All compiler outputs were verified **byte-identical via SHA-256** across all
three binaries (`v8`, `base-pgo`, `new-pgo`) and all `--jobs` counts (`1`, `4`,
`8`), validated with `node --check` on Penpot, Node reference/EDN oracles on
Malli and HoneySQL, `oracle.bb 42 3` + `check-waste.bb --strict` on
`generated-200k`, and exact expected answers on all 27 `compare-eval.bb --all`
expressions.

---

## Executive Summary

1. **BBP now beats V8 on every multi-core real-world build, every library
   build, `generated-200k`, and 26 of 27 `eval` workloads**—while using
   **4–33% less peak process-tree RSS** on almost every workload and shipping a
   **36% smaller binary** (`53.9 MB` vs `83.8 MB`; `18.0 MB` vs `41.0 MB`
   `__TEXT,__text`):
   - **Penpot `app.main` (`--optimize none`, 922 ns, 94,005 macro calls)**:
     - `--jobs 1`: **`18.80 s → 14.31 s`** (**−23.9% / 1.31× vs baseline**;
       `engine-ms` **`14.55 s → 10.47 s`**, **−28.0% / 1.39×**; `sys` CPU
       **`2.55 s → 0.35 s`**, **7.3× less kernel time**; narrows V8 gap from
       `2.01×` to **`1.53×`** at **24.2% less tree RSS**).
     - `--jobs 4`: **`11.84 s → 7.56 s`** (**−36.2% / 1.57× vs baseline**),
       **beating V8 (`9.01 s`) by −16.1% (1.19× faster)** with **4.2% less tree
       RSS** (`722.4 MB` vs `754.1 MB`).
     - `--jobs 8`: **`11.91 s → 6.67 s`** (**−44.0% / 1.79× vs baseline**),
       **beating V8 (`8.97 s`) by −25.7% (1.35× faster)**.
   - **Penpot `app.main` (`--optimize advanced --pseudo-names --elide-asserts`)**:
     - `--jobs 1`: **`19.99 s → 15.64 s`** (**−21.7% / 1.28×**; peak-sum RSS
       **−59.0 MB** vs baseline, **21.6% less than V8**).
     - `--jobs 4`: **`12.71 s → 8.43 s`** (**−33.7% / 1.51×**), **beating V8
       (`9.98 s`) by −15.5% (1.18× faster)** with **17.8% less tree RSS**
       (`783.6 MB` vs `953.7 MB`).
     - `--jobs 8`: **`12.57 s → 7.45 s`** (**−40.7% / 1.69×**), **beating V8
       (`9.80 s`) by −24.0% (1.32× faster)** while still using **6.3% less tree
       RSS** (`943.6 MB` vs `1,006.8 MB`).
   - **Penpot `app.render` (`--optimize none`, 268 ns, 27,068 macro calls)**:
     - `--jobs 1`: **`2.74 s → 1.93 s`** (**−29.6% / 1.42×**; `engine-ms`
       **−46.0% / 1.85×**), within **1.09× of V8 (`1.77 s`)** at **33.1% less
       tree RSS** (`271.4 MB` vs `405.9 MB`).
     - `--jobs 4`: **`1.58 s → 1.07 s`** (**−32.2% / 1.48×**), **beating V8
       (`1.48 s`) by −27.6% (1.38× faster)** at **17.6% less tree RSS**.
   - **Malli & HoneySQL libraries**: `new-pgo` beats **both** `base-pgo`
     (**−8.4% to −21.6%**) and **V8** (**−14.6% to −31.7% faster**) on **all 6
     of 6 cases**, with lower tree RSS than V8 on all 6.
   - **`generated-200k` (metered form-graph path)**: zero regression
     (`1.64 s` at `--jobs 8` vs `1.62 s` baseline and `2.03 s` V8 — **1.24×
     faster than V8**, **14–30% less tree RSS**).
   - **`compare-eval.bb --all` (27 expressions)**: `new-pgo` beats `base-pgo`
     on **27/27** cases and beats **V8 on 26/27** cases (15–21× faster on the 6
     numeric `jit-*` loops; 22–43% less RSS across all 27). Only `large-mapv`
     still trails V8 (`50.59 ms` vs `36.24 ms`, cut −24.5% from `66.97 ms`).
2. **Where the speedups actually came from**:
   - The two dominant wins were **system/architecture changes**, not
     interpreter dispatch tweaks: **in-process contained worker + BBW1 binary
     wire** (`light-cljs-1317`, −22.4% single-core / −29.6% `app.render` wall,
     −29 to −102 MB peak-sum RSS) and **7-worker default scaling + multi-worker
     coordinator assist** (`light-cljs-1318`, −20% at `j=4` / −32% at `j=8`).
   - Core VM execution improvements (`light-cljs-1312` codegen shrink,
     `light-cljs-1314` `source_dispatch` outlining/superinstructions,
     `light-cljs-1316` hash dictionaries, `light-cljs-1319` build-time
     `top300` AOT) combined for a modest ~10–15% additional engine speedup,
     leaving single-core `app.main` `trace.engine-ms` at **`10.47 s`** vs V8's
     **`4.00 s`** (**2.62×** gap — far short of the aspirational 5–10× single-core
     engine speedup).
3. **Architecture verdict on tiers & defaults**:
   - **Ship default**: `inprocess-bin` + 7-worker default scaling + `top300`
     AOT (release only) + legacy numeric/call/fragment JIT.
   - **Keep opt-in (`BBP_METHOD_JIT=on`, off by default)**: whole-function
     ARM64 Baseline/Method JIT (`light-cljs-1320`). It beats pure interpreter
     (−8.6% engine), legacy fragments (−3.2% engine on `app.main`, −5.6% on
     `app.render`), and every compute-heavy `eval` workload (`large-transduce`
     `36.59 ms` = 17% faster than V8; `range` `21.98 ms` = 1.52× faster than
     V8), and retires legacy fragments/calls when active—but trails PGO
     `top300` AOT on compiler builds (`+1.9%` at `j=1`, `+4.8%` / `+26 MB` RSS
     at `j=4`) due to 33.9M coroutine yields into intrinsics/builtins and 4×
     redundant per-worker compilation.
   - **Confirmed rejected & reverted**: C direct-threaded / `musttail` and
     pure-Goose `checkfree` dispatch sidecars (`light-cljs-1315`), interpreter
     generational nursery GC (`light-cljs-1316`), `<64 MiB` worker shares and
     `DRAIN_LAG > 6` (`light-cljs-1318`), and `top500`/`all` AOT
     (`light-cljs-1319`).

---

## 1. Matched Release Binaries & BBP Build-Time Comparison

All three binaries were built cleanly in uncontended sequential runs on the
same host (`PATH="$PATH:$(dirname "$(xcrun -f llvm-profdata)")"` for PGO):

| Build | Revision / Config | `cargo build --release` Wall (`user` / `sys`) | Binary Size | `__TEXT,__text` | `__DATA` | `bbp.c` (lines / size) | `bbp-session.o` | SHA-256 prefix |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| **`v8`** | `1c7674a1a` (`--no-default-features --features v8-macros`) | **158.65 s** (235.95 / 37.80 s) | 83.82 MB | 41.03 MB | 360 KB | — | — | `c43142cc9ba6` |
| **`base-pgo`** | `d87823b46` (`LIGHT_CLJS_BBP_PGO=on`) | **317.80 s** (358.40 / 31.76 s) | **42.78 MB** | 15.27 MB | 311 KB | 1,138,592 / 63.10 MB | 7.24 MB | `17bccb284144` |
| **`new-pgo`** | `1c7674a1a` (`LIGHT_CLJS_BBP_PGO=on`, default `AOT=top300`) | **468.43 s** (512.90 / 31.13 s) | **53.90 MB** | **18.00 MB** | **147 KB** | 1,399,345 / 65.02 MB | 10.85 MB | `23df3fd9ae8a` |

### Standalone BBP Codegen & Clang Phase Breakdown (`goose --standalone` + `clang -O2`)

To separate `light-cljs-1312`'s codegen reductions from `light-cljs-1319`'s
`top300` AOT build-time tradeoff, standalone `goose` and `clang -O2` phases
were timed directly on the same host:

| BBP Source Configuration | `bbp.c` Lines | `bbp.c` Size | `goose --standalone` | `clang -O2` (`PGO=off`) | `clang -O2 -fprofile-use` (`PGO=on`) | `.o` (`PGO=off` / `on`) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Baseline (`d87823b46`)** | 1,138,592 | 63.10 MB | 16.15 s | 58.36 s | 70.95 s | 5.98 / 6.53 MB |
| **HEAD (`1c7674a1a`, `AOT=off`)** | **966,900 (−15.1%)** | **46.85 MB (−25.8%)** | **10.57 s (−34.6%)** | **38.70 s (−33.7%)** | *~46 s* | **5.04 MB** / *~5.6 MB* |
| **HEAD (`1c7674a1a`, `AOT=top300` default)** | 1,399,345 (+22.9%) | 65.02 MB (+3.0%) | 93.59 s (+5.8×) | 63.20 s (+8.3%) | 90.68 s (+27.8%) | 7.92 / 9.18 MB |

**Build-time takeaway**: Without AOT (`LIGHT_CLJS_BBP_AOT=off`, default for
`debug` builds and fast inner-loop release iteration), `goose` is **−34.6%**
and `clang -O2` is **−33.7%** faster than `d87823b46` despite adding BBW1,
in-process channels, hash dictionaries, AOT runtime, and the ARM64 Method JIT.
Enabling default release `AOT=top300` trades **+150.6 s** total clean release
PGO build time (`317.8 → 468.4 s`, driven by `goose`'s +83 s SCC lowering of
the 3.9 MB generated `aot_services.goose` and +20 s per PGO `clang` pass) and
**+11.1 MB** binary size (`+2.73 MB` `__TEXT,__text`, while `__DATA` dropped
−52.6% from `311 → 147 KB`) for ~3–5% additional compiler speed on release
builds.

---

## 2. Paired End-to-End Compiler Benchmarks (`PGO=on`)

All runs used balanced alternating order (`[:v8 :base-pgo :new-pgo]` /
`[:new-pgo :base-pgo :v8]`), `/usr/bin/time -p` for aggregate parent + child
CPU (`user + sys`), separate untimed `--stats` runs with 10 ms concurrent
process-tree RSS sampling (`Tree RSS`), and exact output SHA-256 verification
on every invocation.

### 2.1 Verified Output SHA-256s (100% Byte-Identical Across `v8`, `base-pgo`, `new-pgo`, All `--jobs`)

| Workload | Namespaces | Macro Calls | Verification | Verified Output SHA-256 |
| --- | ---: | ---: | --- | --- |
| Penpot `app.render` (`--optimize none`) | 268 | 27,068 | `node --check` | `1bcfa3c4eb591412b89ef544f36f66ea043fd55cd6a8d912606c514f8fb01a5e` |
| Penpot `app.main` (`--optimize none`) | 922 | 94,005 | `node --check` | `ef9dc45de2624c3ba2363a57fec5285f62929364d579b8d32f534263bd82afa1`* |
| Penpot `app.main` (`--optimize advanced`) | 922 | 93,540 | `node --check` | `37a5af3cfb39c7082df76a67680404502dca921cb95c597e1975439e9edaddad`* |
| `malli-compile` (`--optimize advanced`) | 12 | 2,840 | Node EDN oracle | `3f0cf33335ea05d275f92e3bcdcdb8a8117c53349f4f3a73ea9f9c72f42c0a52` |
| `malli-runtime` (`--optimize advanced`) | 12 | 2,834 | Node EDN oracle | `e0f104531cccff4be21fbfe5a2b5df650b493911a347e8baae08895e88fe4636` |
| `honeysql-compile` (`release`) | 6 | 1,026 | Node text oracle | `78eff5b20156d9229d5d7e2adb5fe3306abb04b78853926e00593f82d066e36f` |
| `honeysql-runtime` (`release`) | 5 | 1,026 | Node text oracle | `7c7c2b26a80d08c3059afca490993832f79493292543427e8a37448e1967b3a9` |
| `generated-200k` (`--optimize advanced`) | 569 | 94,590 | `oracle.bb 42 3` + `check-waste.bb --strict` | `f0d2e37e686e5d461a276f38db463d2a8a199302f3d0e496942ae525da167c3a` |

*\*Penpot `app.main` embeds its staged temp-dir path; all three binaries and
all `--jobs` counts compiled the exact same staged directory and produced
identical SHA-256s.*

*Note on Logseq (`main`, `editor`, `outliner`): No staged Logseq corpus or
offline library cache exists locally (`target/bbp-work/logseq-pin15` contains
only `upstream.tar.gz`, matching `evidence/bbp-vs-v8-baselines.md`,
`hash-dict-and-nursery-gc.md`, `parallel-bbp-worker-scaling.md`, and
`aot-bbp-services.md`; network fetches via `stage.bb --fetch` are out of scope
for offline runs). Logseq can be compared with `benchmarks/logseq/compare.bb`
once staged.*

### 2.2 Penpot (`app.render` 3 rounds; `app.main` 2 rounds)

| Workload | Jobs | Config | Med Wall (ms) | `engine-ms` | Med CPU (`u`/`s`) | Peak-sum RSS (`comp + child`) | Tree RSS | `eng-w` (`util`) | `new` vs `base` | `new` vs `v8` |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | :---: | ---: | ---: |
| `app.render` (`none`) | 1 | `v8` | **1,769.8** | 452.7 | 2.26 s (2.11/0.15) | 405.9 MB | 405.9 MB | — | — | 1.00× |
| `app.render` (`none`) | 1 | `base-pgo` | 2,741.2 | 1,545.3 | 2.75 s (2.23/0.52) | 287.7 MB (253.7+34.0×1) | 268.6 MB | — | 1.00× | 1.55× |
| `app.render` (`none`) | 1 | **`new-pgo`** | **1,930.0** | **834.5** | 2.97 s (2.89/**0.08**) | **271.5 MB** | **271.4 MB** | — | **−29.6% (1.42×)** | **1.09×** (−33% RSS) |
| `app.render` (`none`) | 4 | `v8` | 1,476.9 | 477.9 | 2.71 s (2.52/0.20) | 451.2 MB | 451.2 MB | 0 (0.140) | — | 1.00× |
| `app.render` (`none`) | 4 | `base-pgo` | 1,578.1 | 903.0 | 3.40 s (2.80/0.60) | 349.4 MB (279.0+35.2×2) | 334.7 MB | 1 (0.353) | 1.00× | 1.07× |
| `app.render` (`none`) | 4 | **`new-pgo`** | **1,069.2** | **405.2** | 4.21 s (4.00/**0.20**) | **372.0 MB** | **372.0 MB** | **3 (0.624)** | **−32.2% (1.48×)** | **0.72× (1.38× faster!)** |
| `app.main` (`none`) | 1 | `v8` | **9,352.3** | 3,998.1 | 12.11 s (11.52/0.58) | 698.7 MB | 698.8 MB | — | — | 1.00× |
| `app.main` (`none`) | 1 | `base-pgo` | 18,804.9 | 14,545.0 | 18.98 s (16.43/2.55) | 564.2 MB (477.6+86.6×1) | 523.2 MB | — | 1.00× | 2.01× |
| `app.main` (`none`) | 1 | **`new-pgo`** | **14,307.7** | **10,470.5** | 20.85 s (20.51/**0.35**) | **529.5 MB** | **528.7 MB** | — | **−23.9% (1.31×)** | **1.53×** (−24% RSS) |
| `app.main` (`none`) | 4 | `v8` | 9,007.4 | 4,320.1 | 13.52 s (12.78/0.74) | 754.0 MB | 754.1 MB | 0 (0.050) | — | 1.00× |
| `app.main` (`none`) | 4 | `base-pgo` | 11,844.9 | 8,103.2 | 22.79 s (19.60/3.19) | 731.3 MB (557.3+87.0×2) | 642.3 MB | 1 (0.326) | 1.00× | 1.32× |
| `app.main` (`none`) | 4 | **`new-pgo`** | **7,556.8** | **3,741.6*** | 28.01 s (27.35/**0.66**) | **722.8 MB** | **722.4 MB** | **3 (0.618)** | **−36.2% (1.57×)** | **0.84× (1.19× faster!)** |
| `app.main` (`none`) | 8 | `v8` | 8,966.6 | 4,361.6 | 13.85 s (12.93/0.92) | 817.5 MB | 817.8 MB | 0 (0.025) | — | 1.00× |
| `app.main` (`none`) | 8 | `base-pgo` | 11,911.4 | 8,036.0 | 23.71 s (20.06/3.64) | 805.0 MB (635.4+84.8×2) | 714.0 MB | 1 (0.142) | 1.00× | 1.33× |
| `app.main` (`none`) | 8 | **`new-pgo`** | **6,666.5** | **3,231.4*** | 31.97 s (30.90/**1.07**) | 956.7 MB | 956.0 MB | **7 (0.368)** | **−44.0% (1.79×)** | **0.74× (1.35× faster!)** |
| `app.main` (`adv`) | 1 | `v8` | **10,435.4** | 3,991.7 | 13.07 s (12.45/0.63) | 841.9 MB | 842.1 MB | — | — | 1.00× |
| `app.main` (`adv`) | 1 | `base-pgo` | 19,992.3 | 14,512.7 | 20.16 s (17.60/2.56) | 718.9 MB (632.2+86.7×1) | 632.3 MB | — | 1.00× | 1.92× |
| `app.main` (`adv`) | 1 | **`new-pgo`** | **15,644.6** | **10,474.0** | 22.25 s (21.88/**0.36**) | **659.9 MB** | **660.1 MB** | — | **−21.7% (1.28×)** | **1.50×** (−22% RSS) |
| `app.main` (`adv`) | 4 | `v8` | 9,975.6 | 4,269.1 | 15.11 s (14.29/0.82) | 953.6 MB | 953.7 MB | 0 (0.049) | — | 1.00× |
| `app.main` (`adv`) | 4 | `base-pgo` | 12,706.1 | 8,065.7 | 24.21 s (20.89/3.32) | 900.4 MB (732.1+84.2×2) | 732.3 MB | 1 (0.324) | 1.00× | 1.27× |
| `app.main` (`adv`) | 4 | **`new-pgo`** | **8,428.4** | **3,809.1*** | 29.37 s (28.62/**0.75**) | **783.4 MB** | **783.6 MB** | **3 (0.614)** | **−33.7% (1.51×)** | **0.84× (1.18× faster!)** |
| `app.main` (`adv`) | 8 | `v8` | 9,798.4 | 4,319.2 | 15.49 s (14.43/1.06) | 1,006.6 MB | 1,006.8 MB | 0 (0.025) | — | 1.00× |
| `app.main` (`adv`) | 8 | `base-pgo` | 12,567.9 | 8,037.1 | 24.97 s (21.22/3.75) | 971.8 MB (799.7+86.0×2) | 799.9 MB | 1 (0.142) | 1.00× | 1.28× |
| `app.main` (`adv`) | 8 | **`new-pgo`** | **7,450.6** | **3,227.1*** | 33.45 s (32.17/**1.28**) | **945.0 MB** | **943.6 MB** | **7 (0.370)** | **−40.7% (1.69×)** | **0.76× (1.32× faster!)** |

*\*At `--jobs > 1`, `trace.engine-ms` measures coordinator-thread engine time
only; wall time and aggregate process CPU are the authoritative multi-worker
metrics. Note that `new-pgo` `user` CPU includes the `200 µs` adaptive-spin
handoff trading idle core cycles for 5–7× lower `sys` CPU and 2.5–4.5 s lower
wall time (callers prioritizing CPU budget over latency can set
`BBP_SPIN_US=50` or `0`).*

### 2.3 Malli & HoneySQL Libraries (3 rounds)

| Workload | Jobs | Config | Med Wall (ms) | `engine-ms` | Med CPU (`u`/`s`) | Peak-sum RSS | Tree RSS | `new` vs `base` | `new` vs `v8` |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `malli-compile` | 1 | `v8` | 185.3 | 57.1 | 0.20 s (0.18/0.02) | 104.1 MB | 104.0 MB | — | 1.00× |
| `malli-compile` | 1 | `base-pgo` | 200.3 | 89.5 | 0.18 s (0.15/0.03) | 85.1 MB | 71.0 MB | 1.00× | 1.08× |
| `malli-compile` | 1 | **`new-pgo`** | **158.3** | **55.9** | 0.20 s (0.19/0.01) | **76.8 MB** | **72.9 MB** | **−21.0%** | **0.85× (−30% RSS)** |
| `malli-compile` | 4 | `v8` | 166.9 | 57.3 | 0.21 s (0.19/0.02) | 117.3 MB | 114.6 MB | — | 1.00× |
| `malli-compile` | 4 | `base-pgo` | 157.4 | 7.5* | 0.21 s (0.17/0.04) | 121.6 MB | 101.0 MB | 1.00× | 0.94× |
| `malli-compile` | 4 | **`new-pgo`** | **132.4** | **5.8*** | 0.25 s (0.21/0.04) | **110.0 MB** | **108.4 MB** | **−15.9%** | **0.79× (−5% RSS)** |
| `malli-runtime` | 1 | `v8` | 142.8 | 10.9 | 0.13 s (0.12/0.01) | 92.4 MB | 92.3 MB | — | 1.00× |
| `malli-runtime` | 1 | `base-pgo` | 141.2 | 23.3 | 0.12 s (0.10/0.02) | 79.7 MB | 61.2 MB | 1.00× | 0.99× |
| `malli-runtime` | 1 | **`new-pgo`** | **114.3** | **7.7** | 0.13 s (0.12/0.01) | **69.0 MB** | **69.2 MB** | **−19.1%** | **0.80× (−25% RSS)** |
| `honeysql-compile` | 1 | `v8` | 115.6 | 38.4 | 0.12 s (0.11/0.01) | 81.6 MB | 76.3 MB | — | 1.00× |
| `honeysql-compile` | 1 | `base-pgo` | 101.8 | 44.8 | 0.09 s (0.07/0.02) | 60.4 MB | 53.1 MB | 1.00× | 0.88× |
| `honeysql-compile` | 1 | **`new-pgo`** | **79.8** | **27.7** | 0.10 s (0.09/0.01) | **58.3 MB** | **57.3 MB** | **−21.6%** | **0.69× (−25% RSS)** |
| `honeysql-compile` | 4 | `v8` | 109.5 | 40.7 | 0.14 s (0.12/0.02) | 91.5 MB | 87.9 MB | — | 1.00× |
| `honeysql-compile` | 4 | `base-pgo` | 87.4 | 37.3 | 0.10 s (0.08/0.02) | 90.4 MB | 68.1 MB | 1.00× | 0.80× |
| `honeysql-compile` | 4 | **`new-pgo`** | **80.1** | **25.7** | 0.14 s (0.10/0.04) | **87.9 MB** | **85.2 MB** | **−8.4%** | **0.73× (−3% RSS)** |
| `honeysql-runtime` | 1 | `v8` | 108.6 | 15.4 | 0.11 s (0.10/0.01) | 77.4 MB | 75.2 MB | — | 1.00× |
| `honeysql-runtime` | 1 | `base-pgo` | 85.0 | 9.1 | 0.07 s (0.06/0.01) | 57.5 MB | 48.8 MB | 1.00× | 0.78× |
| `honeysql-runtime` | 1 | **`new-pgo`** | **74.2** | **1.9** | 0.07 s (0.07/0.00) | **52.3 MB** | **51.8 MB** | **−12.7%** | **0.68× (−31% RSS)** |

### 2.4 `generated-200k` (Metered Form-Graph Path Sanity Check, 2 rounds)

BBP runs `generated-200k` through the metered form-graph session (`compiler_session.goose`, `trace.engine-ms = 0.0`), verifying zero regression to metered execution:

| Jobs | Config | Med Wall (ms) | Med CPU (`u`/`s`) | Peak-sum RSS (`comp + child`) | Tree RSS | `eng-w` (`util`) | `new` vs `base` | `new` vs `v8` |
| ---: | --- | ---: | ---: | ---: | ---: | :---: | ---: | ---: |
| 1 | `v8` | 5,415.7 | 5.77 s (5.42/0.35) | 735.8 MB | 735.9 MB | — | — | 1.00× |
| 1 | `base-pgo` | 5,293.8 | 5.26 s (4.68/0.58) | 660.4 MB (628.4+32.0×1) | 627.0 MB | — | 1.00× | 0.98× |
| 1 | **`new-pgo`** | **5,396.8** | 5.38 s (4.80/0.58) | 663.6 MB (634.2+29.4×1) | **634.4 MB** | — | +1.9% (noise) | **1.00× (−14% RSS)** |
| 4 | `v8` | 2,442.8 | 7.73 s (7.15/0.58) | 1,080.7 MB | 1,080.9 MB | 3 (0.952) | — | 1.00× |
| 4 | `base-pgo` | 2,387.6 | 6.70 s (5.78/0.92) | 806.4 MB (763.4+43.0×1) | 763.5 MB | 3 (0.653) | 1.00× | 0.98× |
| 4 | **`new-pgo`** | **2,413.0** | 6.75 s (5.83/0.92) | **792.5 MB** (755.4+37.2×1) | **755.4 MB** | 3 (**0.967**) | +1.1% (noise) | **0.99× (−30% RSS)** |
| 8 | `v8` | 2,033.3 | 8.49 s (7.71/0.78) | 1,143.0 MB | 1,143.1 MB | 3 (0.544) | — | 1.00× |
| 8 | `base-pgo` | 1,623.0 | 7.81 s (6.60/1.22) | 853.4 MB (801.9+51.5×1) | 801.9 MB | 7 (0.596) | 1.00× | 0.80× |
| 8 | **`new-pgo`** | **1,638.0** | 7.80 s (6.59/1.21) | 859.4 MB (811.9+47.5×1) | **811.9 MB** | 7 (**0.906**) | +0.9% (noise) | **0.81× (1.24× faster, −29% RSS)** |

---

## 3. `compare-eval.bb --all` (27 Expressions, 5 Alternating Rounds)

Fresh CLI process per invocation (startup + compile + evaluate + print +
shutdown), exact expected answer verified on every run. Includes opt-in Method
JIT (`new-mj`: `BBP_AOT=off BBP_METHOD_JIT=on` on the same `new-pgo` binary).
Values are median wall time in ms (peak-sum RSS in MB).

| Case | `v8` ms (RSS) | `base-pgo` ms (RSS) | **`new-pgo`** ms (RSS) | `new-mj` ms (RSS) | `new` vs `base` | `new` vs `v8` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `cold` | 23.84 (30.1) | 15.34 (26.1) | **13.86** (24.4) | **13.61** (23.7) | −9.6% | 0.58× |
| `sum` | 24.15 (32.4) | 16.52 (26.4) | **13.85** (24.8) | 13.86 (23.8) | −16.2% | 0.57× |
| `map` | 25.94 (35.0) | 17.01 (27.2) | 15.52 (25.7) | **15.45** (24.8) | −8.8% | 0.60× |
| `numeric` | 34.45 (41.7) | 20.65 (26.7) | 18.47 (25.1) | **18.26** (24.2) | −10.6% | 0.54× |
| `range` | 33.35 (33.6) | 27.05 (26.4) | 25.78 (24.9) | **21.98** (24.0) | −4.7% | 0.77× (`mj` 0.66×) |
| `mapv` | 29.56 (34.9) | 25.51 (26.6) | 21.07 (25.3) | **21.01** (24.1) | −17.4% | 0.71× |
| `filter` | 29.29 (34.7) | 20.98 (26.3) | **18.08** (24.6) | 18.15 (23.9) | −13.8% | 0.62× |
| `pipeline` | 29.73 (34.6) | 20.62 (26.4) | **17.38** (24.8) | 18.05 (24.0) | −15.7% | 0.58× |
| `transduce` | 29.53 (33.8) | 21.30 (26.5) | **19.32** (25.1) | 19.61 (24.0) | −9.3% | 0.65× |
| `assoc` | 29.27 (35.6) | 22.15 (27.2) | **19.50** (25.7) | 19.85 (24.5) | −12.0% | 0.67× |
| `atom` | 54.49 (52.0) | 20.98 (27.0) | **18.19** (25.5) | 18.59 (24.3) | −13.3% | **0.33×** |
| `large-map` | 36.09 (40.4) | 28.25 (28.2) | **27.50** (26.6) | 28.69 (25.6) | −2.7% | 0.76× |
| `large-filter` | 34.03 (39.0) | 20.14 (26.4) | **17.73** (24.7) | 18.01 (23.9) | −12.0% | 0.52× |
| `large-pipeline` | 36.12 (39.9) | 20.15 (26.4) | **17.69** (24.8) | 18.23 (24.0) | −12.2% | 0.49× |
| `large-mapv` | **36.24** (42.1) | 66.97 (27.6) | 50.59 (26.2) | **46.54** (25.0) | **−24.5%** | 1.40× (`mj` 1.28×) |
| `large-assoc` | 30.19 (38.5) | 25.62 (27.9) | 22.61 (26.4) | **22.13** (25.2) | −11.7% | 0.75× |
| `large-numeric` | 68.81 (42.7) | 20.40 (26.7) | **18.46** (25.2) | 18.78 (24.2) | −9.5% | **0.27×** |
| `large-transduce` | 43.92 (42.0) | 43.22 (26.5) | 42.01 (25.1) | **36.59** (23.9) | −2.8% | 0.96× (`mj` **0.83×**) |
| `large-atom` | 55.39 (52.6) | 23.00 (27.0) | **21.16** (25.5) | 21.19 (24.4) | −8.0% | **0.38×** |
| `large-map-lookup` | 33.82 (39.7) | 26.80 (27.6) | **23.73** (26.2) | 25.16 (25.2) | −11.5% | 0.70× |
| `large-fib` | 31.09 (42.8) | 20.30 (27.0) | **17.58** (25.2) | 17.94 (24.5) | −13.4% | 0.57× |
| `jit-sum` | 417.43 (42.9) | 24.62 (26.7) | **23.03** (25.3) | 23.42 (24.2) | −6.5% | **0.055× (18.1×)** |
| `jit-indexed` | 464.27 (42.1) | 26.73 (26.8) | **24.92** (25.1) | 25.47 (24.3) | −6.8% | **0.054× (18.6×)** |
| `jit-typed` | 463.40 (42.4) | 27.55 (27.0) | **25.37** (25.5) | 25.59 (24.6) | −7.9% | **0.055× (18.3×)** |
| `jit-bits` | 792.05 (44.1) | 39.73 (26.8) | **36.97** (25.1) | 37.19 (24.3) | −6.9% | **0.047× (21.4×)** |
| `jit-fraction` | 513.05 (43.4) | 35.15 (26.7) | 33.73 (25.1) | **33.67** (24.3) | −4.0% | **0.066× (15.2×)** |
| `jit-descending` | 458.46 (42.3) | 27.24 (26.8) | **24.42** (25.1) | 25.18 (24.3) | −10.4% | **0.053× (18.8×)** |

---

## 4. Layer-by-Layer Attribution & Architecture / Complexity Audit

Every optimization explored across `light-cljs-1312`..`1320` is audited below
for measured contribution, complexity, and memory/build footprint:

| Layer / Pellet | Status | Footprint (Code / Binary / RSS) | Measured Contribution (Isolated, Paired) | ROI & Architecture Decision |
| --- | --- | --- | --- | --- |
| **P1: `bbp.c` codegen & build speedup** (`light-cljs-1312`) | **Kept** | **Net negative**: −198k `bbp.c` lines, −542 KB `.o` text, −169 KB `__DATA`, exact `bbp.d` depfile | −33% PGO build time (without AOT), −1.2% to −6.7% engine time, −0.6 MB child RSS | **Unambiguous keep.** Shrinks both code and build time while speeding up runtime. |
| **P2: Unmetered contract & JIT audit** (`light-cljs-1313`) | **Kept** | Docs/contract only (`unmetered-execution-contract.md`, 201 lines); 0 runtime cost | Proved legacy fragments are +2.7–4.4% net-positive on `app.main` and 1.5–3.2× on `eval`, but capped at 1,280 read-only leaves | **Unambiguous keep.** Unblocked P3–P9 while preserving exact metered/form-graph parity. |
| **P3: `source_dispatch` inlining, outlining & superinstructions** (`light-cljs-1314`) | **Kept** | Refactor inside `source_vm.goose`; shrank combined `_source_dispatch` **−65.8%** (197.5 → 67.5 KB), −61.6% `[sp` ops | −17.3% pure-interp `large-transduce`, −11.0% `large-mapv`, −2% to −6% compiler builds, neutral/lower RSS | **Clear keep.** Smaller hot code, fewer spills, faster interpreter across all workloads. |
| **P4: Direct-threaded / `musttail` / `checkfree` sidecar** (`light-cljs-1315`) | **Sidecars rejected & reverted**; 2-line `value.goose` **kept** | Reverted 3,688 lines (`dispatch.h` + `fast_dispatch.goose`, +1.9 MB RSS); kept 2-line `bits_of_f64` / `f64_of_bits` | Sidecars regressed Penpot `app.main` **+37% to +45% engine** (non-allocating exit every 5.6–6.2 ops); 2-line `value.goose` cut 1,165 C wrapper calls & −4.0% `jit-bits` interp | **Cleanly rejected.** Proved dispatch micro-opt ceiling is ≤6–8% wall on compiler workloads; kept only the 2-line win. |
| **P5: Hash-indexed dicts & generational nursery GC** (`light-cljs-1316`) | **Hash-dict kept**; **Nursery GC reverted** | Hash-dict: ephemeral ≤256 KiB cap, 0 snapshot/Node changes. Nursery GC: cleanly reverted (+4.6 to +15.2 MB RSS) | Hash-dict: 2.9–6.1× dict-miss speedup, −0.8 to −1.2% Penpot engine, **−3.0 MB child RSS**. Nursery GC cut GC time −32% but regressed `app.main` +0.4% engine from interpreter write barriers | **Right split.** Kept zero-downside hash-dict; deferred nursery GC until paired with JIT inline bump allocation. |
| **P6: In-process contained channel + BBW1 binary wire** (`light-cljs-1317`) | **Kept (default `inprocess-bin`)** | `channel.h` (524 L), `bbw1.rs` (544 L), `session_wire.goose` (265 L), `application.rs`; **−29 to −102 MB peak-sum RSS** | **#1 single-core win**: **−22.4% wall / −24.5% engine** on `app.main --jobs 1`, **−29.6% wall / −42.8% engine** on `app.render`, **−18% to −21%** `eval`, **8.9× less `sys` CPU** | **Unambiguous keep.** Largest single-core speedup and major RSS reduction; subprocess isolation remains selectable via `BBP_TRANSPORT=subprocess-bin`. |
| **P7: Parallel worker scaling & coordinator assist** (`light-cljs-1318`) | **Kept** | ~31 lines Rust + streaming 64 KiB `install_inprocess`; +110 to +230 MB RSS at `j=4`/`j=8` (still ≤V8 at `j=4` and `adv j=8`) | **#1 multi-core win**: **−20.2%** wall at `--jobs 4` (`10.38 → 8.28 s`), **−32.3%** at `--jobs 8` (`10.74 → 7.27 s`), pushing BBP **16–28% ahead of V8** | **Unambiguous keep.** Tiny code footprint, huge wall-time payoff; rejected `<64 MiB` shares (OOM/GC thrash) and `DRAIN_LAG > 6` (broke V8 byte-identity). |
| **P8: Build-time AOT `bbp-services.js` (`top300`)** (`light-cljs-1319`) | **Kept (release default `top300`; `off` on debug)** | `aot_codegen.rs` (2,345 L) + `aot_runtime.goose` (1,274 L); **+3.19 MB `__TEXT`**, **+151 s PGO=on build**; −8.7 MB RSS at `j=4` vs `off` | **−4.9% wall / −4.6% CPU** on `app.main --jobs 4`, **−2.7% wall / −4.2% engine** at `j=1`, **−5–6% engine** on `app.render`/Malli/HoneySQL, **−6.6%** `large-mapv` | **Kept with documented tradeoff.** Best current release performer (shared read-only across all workers), but high build-time/code-size cost (`top500`/`all` rejected). Target for replacement once Method JIT closes the intrinsic-yield and shared-code gaps. |
| **P9: Whole-function ARM64 Method JIT** (`light-cljs-1320`) | **Kept opt-in (`BBP_METHOD_JIT=on`, off by default)** | `jit_method.goose` (4,632 L) + `jit_method_rt.goose` (1,281 L) + `jit.h` (+190 L); **+131.8 KB `__TEXT`**, ~+4 s build, 0 runtime RSS when off | Beats `interp` (**−8.6% engine** `app.main`, **−7.9%** `app.render`), beats `legacy` (**−3.2%** `app.main`, **−5.6%** `app.render`), beats **both `legacy` and `aot`** on compute-heavy `eval` (`large-transduce` **36.59 ms** = −17% vs V8, `range` **21.98 ms** = 1.52× vs V8). Trails `top300` AOT on `app.main` (`+1.9%` `j=1`, `+4.8%` / +26 MB RSS `j=4`) | **Keep opt-in as Phase-2 foundation.** Retires legacy fragments/calls cleanly when enabled, costs negligible binary size/build time, and already proves the whole-function ABI—but should NOT be defaulted (nor should legacy fragments be deleted yet) until the two bottlenecks below are solved. |

### Status of Legacy JIT Tiers (`jit_fragments.goose`, `jit_calls.goose`, `numeric_loop.goose`)

- **`numeric_loop.goose` (448 L + `numeric_calls.goose` 627 L)**: **Permanent
  keep.** Delivers **15–21×** speedups over V8 on tight numeric loops
  (`jit-sum`..`jit-descending`) with negligible footprint and zero conflict
  with AOT or Method JIT (OSR triggers at 1,024 trips, strictly after numeric
  loop's 640-trip window).
- **`jit_fragments.goose` (239 L) & `jit_calls.goose` (154 L + planner/emitter
  1,086 L)**: **Not yet superseded on the default path**, because default
  release builds run `AOT=top300` + legacy fragments/calls (which remains
  1.5–4.8% faster than `BBP_METHOD_JIT=on` on `app.main`). When
  `BBP_METHOD_JIT=on` is active, legacy fragments and call pages are
  automatically disabled (`jit.goose:166-175`). Once Method JIT surpasses
  `top300` AOT on compiler builds (follow-ups 1 & 2 below), both legacy
  fragments/call pages (~1.5k lines) and build-time `top300` AOT (~3.6k lines,
  +151 s build time, +3.2 MB `__TEXT`) can be retired together.

---

## 5. Remaining Bottlenecks & Prioritized Follow-Ups

BBP already beats V8 on multi-core builds (`1.18–1.38×` faster on Penpot at
`--jobs 4`/`8`), all libraries (`1.17–1.47×` faster), `generated-200k`
(`1.24×` faster at `--jobs 8`), and 26/27 `eval` workloads. Two distinct gaps
remain:

1. **Single-core JS execution gap (`10.47 s` vs V8 `4.00 s` on Penpot
   `app.main`, `2.62×`, ~47 cyc/op)**:
   - **Follow-up 1 — Direct C-ABI intrinsic/builtin calls from ARM64 Method JIT
     (no coroutine yield)**: On `app.main --jobs 1`, `33.9M` of Method JIT's
     `52.1M` coroutine yields (`65.1%`) are `CallSlow`/`CallMethodSlow` into
     `25.2M` `compiler_intrinsics` and `8.5M` JS builtins (~1.6–2.6 s in
     coroutine save/restore + `method_sync_fast`). Calling leaf intrinsics and
     builtins directly via ARM64 `bl` from the JIT stack (or inlining the top
     10 ClojureScript intrinsics directly in ARM64) removes the primary reason
     Method JIT trails `top300` AOT.
   - **Follow-up 2 — Process-wide shared compiled code cache across worker
     isolates**: At `--jobs 4` (`app.main`), 4 in-process workers independently
     compile `4,449` functions (`9.91 MB` code + `79.7k` ICs, costing `+26 MB`
     RSS and `+4.8%` wall vs read-only shared `top300` AOT). Sharing immutable
     compiled ARM64 code for `bbp-services.js` across worker isolates (indexed
     by `(image_hash, fid)` with per-worker RW `MethodIC` tables in `x23`)
     eliminates per-worker compile duplication and unlocks retiring both legacy
     fragments and build-time `top300` AOT (reclaiming ~151 s of release build
     time and ~3.2 MB of binary `__TEXT`).
   - **Follow-up 3 — Pair generational nursery GC (`light-cljs-1316` Part 3)
     with Method JIT inline bump allocation**: `app.main` allocates ~2.0 GB
     with 94.4% young mortality; once Method JIT owns the hot mutator with
     2-instruction young-skip barriers and out-of-line card marking, minor GC
     reclaims ~300–500 ms without interpreter barrier drag.
   - **Follow-up 4 — Shape/object-model & `large-mapv` fast paths**:
     `55.4M` shape lookups (`7.4M` `shape_sites_cache` misses) and persistent
     vector/map allocation churn account for the remaining ~2× gap vs V8's
     TurboFan hidden-class/escape-analyzed code (and the sole remaining `eval`
     gap on `large-mapv`: `50.59 ms` vs V8 `36.24 ms`).
2. **Multi-core compiler-scheduler ceilings (outside BBP's JS engine)**:
   - **Follow-up 5 — Parallel top-level scheduling beyond DFS postorder**: On
     Penpot `app.main`, `368` of `922` namespaces (`3.40 s`, 53% of top-level
     work) directly `:require` `idx - 1` under DFS postorder `loader.ordered`,
     imposing a `~3.87 s` serial coordinator floor even though the true
     require-DAG critical path is `501 ms`. Separately, `DRAIN_LAG = 6` stalls
     behind `instaparse.abnf/abnf-parser` (`1.54 s`), and per-worker cold
     initialization re-executes `~2,000` helper/macro units across 7 workers
     (`evidence/parallel-bbp-worker-scaling.md`).

---

## 6. Final Verification Summary (`1c7674a1a`)

- **`bb crates/big-boy-pants-js/scripts/regenerate.bb --check`**: **PASS**
  ("Verified companion graphs, source tables and corpus hashes").
- **`goose format --check crates/big-boy-pants-js/src/*.goose`**: **PASS** (all
  Goose sources formatted).
- **`rustfmt --edition 2024 --check`** (all modified Rust files since
  `d87823b46`): **PASS**.
- **`goose check --stacks crates/big-boy-pants-js/src/compiler_session.goose`**:
  **PASS** (`158` main data stacks, `147` `inprocess_worker` data stacks,
  thread cap `110`).
- **`bb crates/big-boy-pants-js/scripts/conformance.bb --check --jobs 4`** vs
  baseline `d87823b46`: **0 functional diffs across all 501 cases** (`298 pass,
  76 fail, 25 unsupported, 68 disagreement, 34 excluded` — exact match to
  `d87823b46` on every `:result` and `:goose` entry).
- **`bb crates/big-boy-pants-js/scripts/smoke.bb` & standalone Goose suites**:
  - `layout_probe`, `node_layout_tests`, `bitmap_array_tests`,
    `dependency_tests`, `census_tests`, `snapshot_workers`, `macro_tests`,
    `artifact_tests`, `scheduler_tests`, `effects_tests`, `tests.goose`,
    `source_tests`, `inspect.goose` (all corpus `.gsp`), `conformance` outcome
    contract (`:steps` `52`/`4`/`1`/`66`), `jit_method_tests` (22/22),
    `BBP_JIT=verify jit_tests`, `cache_limits_tests`, `application_fork_tests`,
    `packed_code_tests`, `recursive_calls_tests`, `prototype_cache_tests`,
    `collection_direct_tests`, `collection_probe_tests`,
    `completed_demand_tests`, `snapshot_error_tests`, `readiness_tests`,
    `slot_tests`, `regexp_set_tests`: **ALL PASS**.
  - `bb crates/big-boy-pants-js/scripts/jit.bb <execute> --require-native`:
    **PASS** (`16 matched cases, 113,200 verified native iterations`).
  - `bb crates/big-boy-pants-js/scripts/jit.bb <bbp-runner> --fragments <bbp-services.gsp> --require-native`
    (both default and `BBP_METHOD_JIT=stats`): **PASS**.
  - *Pre-existing baseline failure*: `bridge_tests.goose:220` fails identically
    on baseline `d87823b46` (verified directly on archived `d87823b46`).
- **Rust unit & integration tests (`cargo test --locked --tests --no-fail-fast`)**:
  **3,215 passed, 135 failed, 243 ignored** across 19 targets (`execution`
  58/0, `frontend` 110/0, `source_deps` 124/0, `dev_nrepl` 11/0, `dev_repl`
  28/0, `dev_server` 30/0, `module_startup` 7/0, `benchmark_variants` 3/0,
  `provenance` 2/0, bin 4/0; `inprocess` 4/4 and `bbw1` 4/4 transport/containment
  unit tests pass; the 9 failing targets — `--lib`, `artifact_store`,
  `cache_matrix`, `cli`, `compiler`, `compiler_cache`, `config_file`,
  `dev_watch`, `evaluation` — match the pre-existing BBP debug baseline across
  `058c94206` / `0aee0c83f`, with 0 new regressions introduced by this report).
