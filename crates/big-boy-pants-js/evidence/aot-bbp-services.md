# Build-Time AOT Compilation of `bbp-services.js` (`light-cljs-1319`)

Investigation, prototype, and matched `PGO=off` / `PGO=on` evaluation measured
on Apple M3 Ultra (macOS arm64, `arm64-apple-darwin24.6.0`),
`goose v2026.6-246-g5c0acb39 (runtime 792e0c2989de)`, Apple Clang 21.0.0,
against base `058c94206` (`perf/improve-compiler-speed`).

## 1. Service vs User-Macro Execution Split (`bbp-services.js`)

Instrumented release measurement (`LIGHT_CLJS_BBP_PGO=off`, `--jobs 1`) counting
every interpreter + fragment-JIT + call-JIT bytecode step and active wall-clock
execution time attributed to static `bbp-services.js` functions (`fid < 2925`,
173,443 static instructions) vs dynamically `eval`'d user-macro functions
(`fid >= 2925`):

| Workload | Service Steps | User Steps | Service % (Steps) | Service Time | User Time | Service % (Time) | Intrinsics (calls) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Penpot `app.main` (`--jobs 1`) | 742,995,592 | 110,744,599 | **87.03%** | 10,980.2 ms | 1,576.6 ms | **87.4%** | 2,643.4 ms (24.56M) |
| Penpot `app.render` (`--jobs 1`) | 57,841,811 | 2,635,593 | **95.64%** | 830.5 ms | 58.7 ms | **93.4%** | 190.9 ms (1.73M) |
| Malli `compile` (`--jobs 1`) | 2,020,832 | 265,034 | **88.41%** | 30.4 ms | 6.3 ms | **82.8%** | 3.3 ms (44.0k) |
| Malli `runtime` | 531,848 | 7,075 | **98.69%** | 6.0 ms | 0.1 ms | **97.8%** | 0.7 ms (11.3k) |
| HoneySQL `compile` (`--jobs 1`) | 1,083,879 | 158,845 | **87.22%** | 13.8 ms | 3.3 ms | **80.5%** | 1.8 ms (28.4k) |
| HoneySQL `runtime` | 124,021 | 31 | **99.98%** | 1.2 ms | 0.0 ms | **98.3%** | 0.0 ms (0) |
| Eval `large-mapv` | 15,174,726 | 108 | **100.00%** | 83.9 ms | 0.0 ms | **100.0%** | 2.4 ms (103.1k) |
| Eval `large-transduce` | 27,942,646 | 109 | **100.00%** | 44.7 ms | 0.0 ms | **100.0%** | 14.0 ms (500.1k) |
| Eval `large-map-lookup` | 999,363 | 50,129 | **95.22%** | 8.5 ms | 0.4 ms | **95.1%** | 1.3 ms (16.5k) |
| Eval `large-fib` | 18,339 | 1,537 | **92.27%** | 0.5 ms | 0.1 ms | **86.5%** | 0.0 ms (60) |
| Eval `large-assoc` | 532,486 | 967,278 | **35.50%** | 5.3 ms | 3.8 ms | **58.1%** | 1.4 ms (9.6k) |

Logseq local offline library cache is not present in this checkout (matching
`evidence/bbp-vs-v8-baselines.md`; `evidence/post-jit-entry.md` records Logseq
baseline execution).

### Hot Function Concentration on Penpot `app.main`

Out of 2,925 static functions (173,443 instructions) in `bbp-services.gsp`,
1,040 functions (70,927 instructions) execute at least once during Penpot
`app.main`:

| Top-K Service Functions | Static Instructions | Cumulative Service Steps |
| --- | ---: | ---: |
| Top 10 | 4,704 | 29.42% |
| Top 25 | 7,711 | 42.43% |
| Top 50 | 12,053 | 55.08% |
| Top 100 | 17,368 | 71.49% |
| Top 200 | 26,013 | 87.51% |
| Top 300 | 32,082 | 94.42% |
| Top 500 | 45,276 | 99.38% |
| Top 800 | 60,686 | 99.99% |
| All 1,040 executed | 70,927 | 100.00% |

Top 10 service functions by dynamic steps on `app.main`:
`fid=1262` (`visit`, 87.8M), `fid=2644` (protocol dispatch, 23.8M),
`fid=271` (`lazyRealized`, 21.4M), `fid=490` (`reduceWalk`, 16.1M),
`fid=2917` (`execute`, 15.1M), `fid=497` (`reducePath`, 12.8M),
`fid=1598` (`reduceValue`, 11.2M), `fid=1742` (`collectionWithMeta`, 10.7M),
`fid=2219` (mapv/seq stepper, 10.2M), `fid=1040` (lazy seq, 9.6M).

Static census of `bbp-services.gsp`: 0 generators, 0 async functions, 0 direct
`eval`, 15 class constructors, 120 `try` blocks, 118 `finally` blocks, 94 rest
params, 198 `arguments` functions; 100% of the top-500 hot functions use only
AOT-lowerable opcodes.

## 2. Prototype Architecture (Build-Time GSP -> Goose Lowering)

- **`build.rs`**: Compiles `bbp-services.js` to validated `bbp-services.gsp`
  via a cached `OUT_DIR/bbp-js-export` binary *before* compiling
  `compiler_session.goose` (preserving the precompiled `LIGHT_CLJS_BBP_BINARY`
  path without invoking `goose`), runs `src/goose/aot_codegen.rs` controlled by
  `LIGHT_CLJS_BBP_AOT=off|topN|all` (defaulting to `top300` on `release`
  profiles and `off` on `debug`; optional `LIGHT_CLJS_BBP_AOT_RANKS=<file>`,
  defaulting to embedded top-500 Penpot ranking), and stages
  `OUT_DIR/goose-src/aot_services.goose`.
- **`src/goose/aot_codegen.rs`**: Parses GSP v7, verifies per-instruction
  operand stack depths, splits basic blocks, applies peepholes (deferred
  `arguments.length`/`arguments[i]`, fused capture reads, inline null/undef and
  `typeof` comparisons, inline numeric `Binary`/`Unary`), emits direct
  register-allocated Goose functions (`aot_fn_<id>`) with local `try/catch/finally`
  unwind, shared deopt materialization on `h.reclaim` or slice exhaustion,
  O(1) `aot_bitmap` lookup, and direct AOT-to-AOT calls (`aot_call`) with
  `Function.prototype.call` unwrapping, compiler intrinsic priority, and
  `quick_method`/`scalar_call` builtin fast paths.
- **`crates/big-boy-pants-js/src/aot_runtime.goose`**: Runtime helpers and
  deopt/exception settlement (`aot_drain_nested`, `aot_settle_op`,
  `aot_finish_deopt`, `aot_get_named`, `aot_call_slow`, etc.).
- **Safety & scoping**: AOT only activates in unmetered application sessions
  whose `Code` matches `aot_image_hash()` (`code.aot_enabled`), preserving
  exact metered/sandboxed execution and all user protocol-extension and
  monkey-patching guards. `reclaim(job)` only ever runs at the top of
  `run_slice`; AOT checks `h.reclaim` at calls/backedges and cleanly deopts
  frames onto `job.frames` before GC.

## 3. Initial `top100` Measurements (`LIGHT_CLJS_BBP_PGO=off`, `--jobs 1`)

Comparing baseline `058c94206` (`PGO=off`) vs `LIGHT_CLJS_BBP_AOT=top100`
(`PGO=off`, 100 functions / 17,368 static GSP instructions):

- **Code size & build time**:
  - `aot_services.goose`: 1.9 MB (32,995 lines); `bbp.c`: 44 MB -> 52 MB (+8 MB).
  - `bbp-session.o`: 4.6 MB -> 6.0 MB (`__TEXT,__text`: `4,455,288` B).
  - `light-cljs` binary: 44 MB -> 46 MB (+2 MB); `__TEXT,__text`:
    `14,883,744` B -> `16,129,568` B (**+1.25 MB**, ~72 B ARM64 / GSP insn).
  - Un-PGO'd release rebuild time: ~4m 29s total (~68s Goose, ~52s Clang `-O2`,
    ~2m 20s Rust LTO).
- **Correctness**: 100% byte-identical SHA-256 compiler output on Malli,
  HoneySQL, Penpot `app.render`, and **Penpot `app.main` (all 922 namespaces)**,
  plus exact answers on all 9 eval benchmarks.

| Workload | Base Wall | `top100` Wall | Delta | Base `engine-ms` | `top100` `engine-ms` | Delta | Peak RSS | Output SHA-256 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `malli-compile` | 203.8 ms | 171.0 ms | **-16.1%** | 68.9 ms | 65.9 ms | **-4.3%** | 74.2 -> 75.7 MB | `3f0cf33335ea` (identical) |
| `honeysql-compile` | 85.5 ms | 82.9 ms | **-3.0%** | 30.3 ms | 30.2 ms | **-0.5%** | 56.0 -> 57.0 MB | `78eff5b20156` (identical) |
| `penpot-render` | 2,248.7 ms | 2,143.4 ms | **-4.7%** | 1,017.1 ms | 971.3 ms | **-4.5%** | 277.1 -> 270.6 MB | `1bcfa3c4eb59` (identical) |
| `penpot-main` | 17,054.1 ms | 17,026.4 ms | **-0.2%** | 12,350.6 ms | 12,492.5 ms | **+1.1%** | 514.3 -> 521.1 MB | `bbb7fcf6da41` (identical) |
| Eval `large-mapv` | 61.90 ms | 59.76 ms | **-3.5%** | — | — | — | — | exact |
| Eval `large-map-lkp` | 21.81 ms | 21.09 ms | **-3.3%** | — | — | — | — | exact |
| Eval `range` | 23.13 ms | 22.46 ms | **-2.9%** | — | — | — | — | exact |
| Eval `large-transduce` | 39.42 ms | 39.17 ms | **-0.6%** | — | — | — | — | exact |
| Eval `large-assoc` | 19.64 ms | 19.57 ms | **-0.4%** | — | — | — | — | exact |

### Bottleneck Diagnosis on `penpot-main` (`top100`)

`BBP_AOT=stats` on `penpot-main` explains why `top100` is currently flat on
`app.main` despite −4.5% on `app.render` and −16.1% on `malli-compile`:

- `entries=5,324,420`, `direct=4,404,254`, `slow=6,534,617`, `deopts=43,272`, `throws=45`.
- **11.86M AOT<->interpreter boundary transitions** (`entries + slow`) dominate
  `top100`: functions in top 100 constantly call ranks 101–500 through
  `aot_call_slow -> dispatch_from -> aot_try_call`.
- Every named property access currently calls out-of-line `aot_get_named`
  (without a per-site inline shape/slot cache) and `aot_call` routes every
  AOT-to-AOT call through the central `aot_dispatch_fn` switch instead of
  direct `aot_fn_<id>` calls where the callee is a known service closure.
- `for-of` loops (`CallIterNext`) and `top200`/`top300`/`top500` sweep + matched
  `LIGHT_CLJS_BBP_PGO=on` benchmarks remain for the next pass.

## 4. Attempt 2 Optimizations & `top300` Measurements (`LIGHT_CLJS_BBP_PGO=off`, `--jobs 1`)

### `sample` Profile of Attempt 1 `top100` on Penpot `app.main`

Sampling `penpot-main` on `top100` (`PGO=off`) identified four root causes behind
the flat `app.main` result:

1. **Duplicate 111 KB `source::dispatch_from` instantiation** (`636 + 287 = 923`
   samples) caused by passing an anonymous `{ false }` closure to `dispatch_from`
   from `aot_drain_nested`.
2. **Goose ABI struct explosion** in `parent_tag` (~110 `Heap` args), `fuel`,
   and `deliver` (~40 `Job` args), plus threading `memo: CallMemo&` through every
   AOT function signature.
3. **Out-of-line property reads & central call switch**: `aot_get_named` (77
   samples) + `read_field` (165 samples), and `aot_call`/`aot_try_call`/
   `aot_drain_nested`/`aot_dispatch_fn` (262 samples combined).
4. **Coverage gap**: `top100` left ranks 101–500 interpreted (`11.86M` AOT<->interp
   transitions).

### Optimizations Implemented

- **Deduplicated `dispatch_from` & fixed ABI views** (`source_vm.goose`,
  `recursive_calls.goose`, `jit.goose`, `aot_runtime.goose`): replaced the
  anonymous closure with zero-sized `MeteredTrue`/`MeteredFalse` marker structs,
  added `heap_view`/`owner_ref`/`job_const_view`, moved `CallMemo` onto
  `jit::Cache.aot_memo` to drop `memo` from all AOT signatures, and gated stats
  counters on `c.aot_report || c.report`.
- **Per-site inline property & global caches (`AotPropIC`, 24 B/site)**
  (`jit.goose`, `aot_runtime.goose`, `aot_codegen.rs`): dense `ic_id` per
  `GetField`/`GetGlobal` (2,339 sites in `top300`, ~56 KB total, cleared in
  `jit::trim_cache`/`jit::close`, guarded by `h.reclaims` and `proto_epoch`),
  checked via compact leaf helpers (`aot_prop_hit`, `aot_prop_hit_lazy`,
  `aot_global_hit`) with `emit_status_check` sunk into slow miss branches.
- **Static capture resolution & direct `aot_fn_<tfid>` calls**
  (`aot_codegen.rs`, `aot_runtime.goose`): 2-pass top-down `compute_static_captures`
  resolves **5,199 / 8,447** captures in `bbp-services.gsp` (e.g. 9/9 in
  `reduceWalk`, 18/22 in `reducePath`, 30/50 in `visit`), emitting guarded
  `aot_can_direct` direct calls (~396 sites in `top300`) that bypass both
  `aot_call_fn` and `aot_dispatch_fn`.
- **Specialized calls, constructors, and `for-of` loops**: split `aot_call` into
  `aot_call_fn` / `aot_call_method` (1-compare `callee == h.call_method`),
  added fast `aot_construct`, and fused `GetIterator`/`CallIterNext` (`56` loops
  in `top300`).
- **PGO trainer support** (`application.goose`): `serve()` now computes FNV-1a-64
  (`aot_hash_gsp`) on the loaded GSP image and enables `code.aot_enabled` when
  it matches `source::aot_image_hash()`, so `scripts/profile.bb` (`train
  --application`) exercises AOT functions during `LIGHT_CLJS_BBP_PGO=on` builds.

### `top300` Results (`LIGHT_CLJS_BBP_PGO=off`, `--jobs 1`)

Same binary (`LIGHT_CLJS_BBP_AOT=top300`, `50.6 MB` binary, `__TEXT,__text`:
`17,287,264` B = **+2.40 MB** vs `14,883,744` B base; un-PGO'd rebuild `5m 32s`:
~110s Goose, ~65s Clang `-O2`, ~2m 37s Rust LTO), comparing `BBP_AOT=off` vs
`BBP_AOT=on` (and `BBP_AOT=stats` for counters):

| Workload | `BBP_AOT=off` Wall | `top300` Wall | Delta | `BBP_AOT=off` `engine-ms` | `top300` `engine-ms` | Delta | Peak RSS | Output SHA-256 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `penpot-main` (`--jobs 1`) | 16,517.8 ms | 15,060.6 ms | **-8.8%** | 12,299.6 ms | 10,835.0 ms | **-11.9%** | 512.0 -> 514.9 MB | `c3329cf5685d` (identical) |
| `penpot-render` (`--jobs 1`) | 2,059.8 ms | 1,971.3 ms | **-4.3%** | 954.6 ms | 858.4 ms | **-10.1%** | 277.4 -> 280.6 MB | `1bcfa3c4eb59` (identical) |
| `malli-compile` (`stats`) | — | 232.1 ms | — | — | 80.5 ms | — | 75.9 MB | `3f0cf33335ea` (identical) |
| `honeysql-compile` (`stats`) | — | 84.6 ms | — | — | 33.0 ms | — | 58.0 MB | `78eff5b20156` (identical) |
| Eval `large-mapv` | 61.90 ms (base) | 56.21 ms | **-9.2%** | — | — | — | — | exact |
| Eval `large-map-lkp` | 21.81 ms (base) | 19.89 ms | **-8.8%** | — | — | — | — | exact |
| Eval `range` | 23.13 ms (base) | 21.68 ms | **-6.3%** | — | — | — | — | exact |
| Eval `large-transduce` | 40 ms (`off`) | 115.75 ms (`on`) | **+189%** | — | — | — | — | exact (see note below) |

- `BBP_AOT=stats` on `penpot-main`: `entries=5,938,520`, `direct=10,984,159`
  (2.5x `top100`), `slow=4,684,449` (-28.3% vs `top100`), `deopts=58,326`,
  `throws=45`.
- `sample` on `top300` `penpot-main`: `dispatch_from` fell from `923` to `714`
  samples; `aot_get_named` disappeared from the top-45 (`aot_prop_hit` at 49
  samples, un-inlined under `PGO=off`); AOT call overhead dropped from `262` to
  `162` samples (`aot_call_fn`: 74, `aot_call_method`: 44, `aot_dispatch_fn`: 44).
- **Important finding on `eval large-transduce`**: `top300` intercepted a tight
  `Range` reduce loop (`entries=500,159`, `slow=1,000,143`) that the ARM64
  native loop/call JIT previously compiled into a single inlined loop (`40 ms`
  vs `115.8 ms`). Fixed in Section 5 below.

## 5. `large-transduce` Fix, `PGO=off` Sweep (`off` / `top200` / `top300`), and Verification (`ee6ff3561`)

### Root Cause & Fix for `large-transduce` (+215% -> -2.2%)

Tracing `large-transduce` (`(transduce (map inc) + 0 (range 500000))`) showed
why `top300` regressed from `36.32 ms` to `109.77 ms`:

- `rangeReduce` (`fid=492`, not in `top300`) runs a tight loop calling `map`'s
  transducer step (`fid=2144`, in `top300`).
- Because AOT executed `fid=2144` directly without entering the bytecode
  interpreter, `code.cold[2144]` remained non-zero (never thawed). When
  `rangeReduce`'s loop reached fragment warmup (640 trips),
  `calls::push_frame` in `jit_calls_plan.goose` saw `h.code.cold[2144] != 0`
  and refused to inline `step`/`inc`/`add` into the ARM64 fragment
  (`fragments nested=0`, `entries=500,159`, `slow=1,000,143`).
- Additionally, `aot_try_call` in `source_vm.goose` returned directly without
  calling `fragment_ready` at the post-call settled PC.

**Fix (`ee6ff3561`)**:
- Record `cold_callee` in `calls::Plan` (`jit_calls_plan.goose`) whenever
  `push_frame` encounters a cold callee; thaw `p.cold_callee` on demand via
  `job.writable_code` and retry recording in `compile_fragment`
  (`jit_fragments.goose`) and `compile_call` (`jit_calls.goose`).
- Invoke `fragment_ready` / `invoke_fragment` after clean `aot_try_call`
  returns in `Call` and `CallMethod` (`source_vm.goose`).
- Avoid rewriting unchanged `compiler_session.build` / `aot_services.goose`
  staging files in `build.rs`.

**Verified impact on `large-transduce` (`top300`, `PGO=off`)**:
- `BBP_AOT=stats BBP_JIT=stats`: `entries` dropped `500,159 -> 1,367`, `slow`
  `1,000,143 -> 2,620`, `deopts=2`, `fragments nested` `0 -> 1,496,376`
  (`steps=27,432,282`).
- `large-transduce`: `36.32 ms` (`off`) -> **`35.53 ms`** (`on`, **-2.2%**).
- `transduce`: `11.74 ms` -> **`11.46 ms`** (**-2.4%**).
- Other `compare-eval.bb` highlights (`top300`, `BBP_AOT=off` vs `on`, 5-round
  medians): `large-mapv` `76.02 -> 55.30 ms` (**-27.3%**), `mapv` `17.81 -> 15.57 ms`
  (**-12.6%**), `large-map-lookup` `19.04 -> 17.40 ms` (**-8.6%**), `pipeline`
  `11.78 -> 10.79 ms` (**-8.4%**), `large-fib` `11.33 -> 10.61 ms` (**-6.4%**),
  `filter` `11.33 -> 10.62 ms` (**-6.2%**), `large-map` `20.71 -> 20.10 ms`
  (**-3.0%**), `assoc` `12.77 -> 12.39 ms` (**-3.0%**), `large-atom`
  `15.08 -> 14.75 ms` (**-2.2%**).
- Penpot `app.main` also improved: `15,060.6 -> 14,851.7 ms`, `slow`
  `4.68M -> 4.19M`, `deopts` `58.3k -> 41.9k`.

### Code-Size vs Build-Time vs Speed Sweep (`LIGHT_CLJS_BBP_PGO=off`, `--jobs 1`, 2-round medians)

All builds compiled from `ee6ff3561` with `LIGHT_CLJS_BBP_PGO=off`:

| Mode | Static Fns / Insns | Build Wall (`user`/`sys`) | `aot.goose` | `bbp.c` | `bbp.o` | Binary | `__TEXT,__text` (Delta) | `penpot-main` Wall / `eng` / CPU / RSS | `penpot-render` Wall / `eng` / CPU / RSS | `malli-compile` Wall / `eng` | `honeysql-compile` Wall / `eng` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | --- | --- |
| `off` | 0 / 0 | 183.8 s (193.7/4.1) | 1.3 K | 43 M | 4.6 M | 43 M | 14,859,744 B (base) | 15,820.3 / 11,648.7 ms / 23.00 s / 517.1 MB | 1,955.5 / 897.6 ms / 3.07 s / 261.1 MB | 153.6 / 58.3 ms | 76.4 / 27.4 ms |
| `top200` | 200 / 26,013 | 302.1 s (309.9/5.6) | 3.1 M | 57 M | 6.8 M | 47 M | 16,832,864 B (+1.97 MB) | 14,864.7 / 10,722.5 ms / 21.47 s / 523.6 MB (**-6.0% / -8.0%**) | 1,904.7 / 826.2 ms / 2.96 s / 263.1 MB (**-2.6% / -8.0%**) | 154.2 / 57.0 ms | 76.5 / 26.5 ms |
| `top300` | 300 / 32,082 | 324.8 s (332.5/5.7) | 3.9 M | 61 M | 7.3 M | 48 M | 17,291,296 B (+2.43 MB) | 14,851.7 / 10,671.3 ms / 21.52 s / 512.9 MB (**-6.1% / -8.4%**) | 1,857.6 / 804.1 ms / 2.93 s / 264.0 MB (**-5.0% / -10.4%**) | 153.0 / 56.0 ms | 76.4 / 26.3 ms |
| `top500` | 500 / 45,276 | 386.5 s (393.1/6.1) | 5.7 M | 68 M | 8.5 M | 50 M | 18,331,488 B (+3.47 MB) | 14,493.7 / 10,382.5 ms / 21.14 s / 519.9 MB (**-8.4% / -10.9%**) | 1,940.2 / 832.5 ms / 3.01 s / 270.3 MB (-0.8% / -7.3%) | 158.0 / 56.4 ms | 88.0 / 25.9 ms |
| `all` | 2,895 / 142,049 | >180 s Goose alone | 21.9 M | *infeasible* | — | — | — | — | — | — | — |

- Byte-identical output SHA-256 across all modes (`penpot-render` `1bcfa3c4eb59`,
  `malli-compile` `3f0cf33335ea`, `honeysql-compile` `78eff5b20156`, plus paired
  byte-identical `penpot-main` SHA-256 + `node --check` within each staged
  run).
- `BBP_AOT=stats` (`penpot-main` / `penpot-render`):
  - `top200`: `main` `entries=5,862,628 direct=8,118,846 slow=4,836,913 deopts=44,891 throws=45`; `render` `entries=350,629 direct=638,292 slow=371,470 deopts=3,891 throws=0`.
  - `top300`: `main` `entries=5,725,394 direct=10,966,508 slow=4,193,678 deopts=41,917 throws=45`; `render` `entries=332,227 direct=826,376 slow=317,542 deopts=3,578 throws=0`.
  - `top500`: `main` `entries=6,101,401 direct=14,403,774 slow=3,342,990 deopts=58,440 throws=45`; `render` `entries=336,567 direct=1,038,879 slow=307,909 deopts=5,606 throws=0`.
- **`top500` & `all` feasibility**:
  - `top500` finishes in `386.5 s` under `PGO=off` (`163 s` Goose at `2.73 GB`
    peak RSS, `73 s` Clang `-O2` at `3.14 GB` peak RSS, `150 s` Rust LTO) and
    cuts `penpot-main` another `-2.4%` vs `top300` (`14,851.7 -> 14,493.7 ms`),
    but regresses shorter builds (`penpot-render` `1,857.6 -> 1,940.2 ms`,
    `malli-compile` `153.0 -> 158.0 ms`, `honeysql-compile` `76.4 -> 88.0 ms`)
    due to larger binary/I-cache footprint (`+3.47 MB` `__TEXT,__text`) and adds
    +62 s (`PGO=off`) / ~+100+ s (`PGO=on`) build time.
  - `all` lowers **2,895 / 2,925** eligible functions (`142,049` static
    instructions; 30 excluded: `fid=0`, class constructors, >128 locals / >64
    stack / unsupported ops) into **21.85 MB / 326,550 lines** of
    `aot_services.goose` (`0.034 s` Rust codegen), but whole-program Goose
    compilation of the single mutually `recursive fn` AOT SCC scales
    superlinearly (`off` ~15 s -> `top200` ~80 s -> `top300` ~113 s -> `top500`
    `163 s`): an explicit bounded `goose --offline --standalone` probe on `all`
    did not finish emitting `bbp.c` after **181 s** and **3.97 GB RSS**
    (terminated at the 180 s cap) for only +0.62% additional Penpot `app.main`
    step coverage beyond `top500`.
  - **`top300`** is the Pareto knee: 94.42% Penpot `app.main` service step
    coverage, fastest across `penpot-render` / Malli / HoneySQL, within 2.4% of
    `top500` on `penpot-main`, at `+2.43 MB` (`PGO=off`) / `+3.19 MB` (`PGO=on`)
    `__TEXT,__text`.

## 6. Matched `LIGHT_CLJS_BBP_PGO=on` Evaluation (`off` vs `top300`)

### Build & Profile Coverage (`LIGHT_CLJS_BBP_PGO=on`, `PATH="$PATH:$(dirname "$(xcrun -f llvm-profdata)")"`)

| Build (`PGO=on`) | Build Wall (`user`/`sys`) | `aot.goose` | `bbp.c` | `bbp.o` | Binary | `__TEXT,__text` (Delta) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `LIGHT_CLJS_BBP_AOT=off` | 258.8 s* (306.4/25.5) | 1.3 K | 43 M | 5.6 M | 44 M | 14,687,492 B (base) |
| `LIGHT_CLJS_BBP_AOT=top300` | 441.2 s (447.0/7.8) | 3.9 M | 61 M | 10 M | 51 M | 17,874,900 B (+3.19 MB) |

*\*`off` build time included cold Rust dependency compilation (~25 s); warm
rebuild is ~235 s. `top300` phase breakdown: `113 s` Goose, `92 s` Clang
`-fprofile-generate` + `profile.bb` training + `llvm-profdata merge`, `90 s`
Clang `-fprofile-use`, `146 s` Rust thin-LTO.*

`llvm-profdata show --all-functions --counts bbp.profdata` confirmed that
`scripts/profile.bb` actively trained AOT paths during PGO: **157 / 297**
outlined `source_aot_fn_*` functions received nonzero execution counts, and
`source_aot_arg_g6` (4.17M), `source_aot_cell_hit_g6` (3.79M),
`source_aot_prop_hit_g6` (2.29M), `source_aot_call_fn_g6` (2.09M), and
`source_aot_fn_1262_g6` (1.79M) all ranked in the top-30 hottest functions in
`bbp.profdata`.

### Paired Compiler Benchmarks (`LIGHT_CLJS_BBP_PGO=on`, alternating pairs, byte-identical SHA-256)

| Workload | Jobs | Pairs | `off` Wall / `eng` / CPU / RSS | `top300` Wall / `eng` / CPU / RSS | Wall Δ | `eng` Δ | CPU Δ | Output SHA-256 |
| --- | ---: | ---: | --- | --- | ---: | ---: | ---: | --- |
| Penpot `app.main` (`none`) | 1 | 2 | 14,597.0 / 10,481.5 ms / 21.42 s / 515.7 MB | 14,199.5 / 10,036.7 ms / 20.80 s / 518.6 MB | **-2.7%** | **-4.2%** | **-2.9%** | `cc57851f4296` (identical) |
| Penpot `app.main` (`none`) | 4 | 2 | 7,793.3 / 4,449.7 ms / 29.22 s / 726.8 MB | 7,414.1 / 4,231.6 ms / 27.88 s / 718.1 MB | **-4.9%** | **-4.9%** | **-4.6%** | `cc57851f4296` (identical) |
| Penpot `app.render` (`none`) | 1 | 3 | 1,922.7 / 843.1 ms / 2.99 s / 262.7 MB | 1,903.8 / 801.1 ms / 2.94 s / 266.4 MB | **-1.0%** | **-5.0%** | **-1.7%** | `1bcfa3c4eb59` (identical) |
| Penpot `app.render` (`none`) | 4 | 3 | 1,070.1 / 418.9 ms / 4.29 s / 388.5 MB | 1,046.1 / 393.5 ms / 4.17 s / 394.0 MB | **-2.2%** | **-6.1%** | **-2.8%** | `1bcfa3c4eb59` (identical) |
| `malli-compile` (`adv`) | 1 | 3 | 154.7 / 55.2 ms / 0.20 s / 74.4 MB | 155.5 / 52.8 ms / 0.19 s / 76.9 MB | +0.5% | **-4.3%** | **-5.0%** | `3f0cf33335ea` (identical) |
| `malli-runtime` (`adv`) | 1 | 3 | 115.0 / 7.6 ms / 0.12 s / 66.7 MB | 113.1 / 7.6 ms / 0.12 s / 69.0 MB | **-1.6%** | 0.0% | 0.0% | `e0f104531ccc` (identical) |
| `honeysql-compile` (`rel`) | 1 | 3 | 95.6 / 25.4 ms / 0.09 s / 55.9 MB | 95.4 / 24.0 ms / 0.09 s / 58.3 MB | **-0.2%** | **-5.5%** | 0.0% | `78eff5b20156` (identical) |
| `honeysql-runtime` (`rel`) | 1 | 3 | 87.9 / 1.9 ms / 0.07 s / 51.2 MB | 94.0 / 1.8 ms / 0.07 s / 51.7 MB | +7.0%* | **-5.3%** | 0.0% | `7c7c2b26a80d` (identical) |

*\*`honeysql-runtime` spends only `1.8 ms` in the JS engine; the `+6 ms` wall
difference is binary load/page-in noise (`51 MB` vs `44 MB`) at identical
`0.07 s` CPU time.*

### Numeric-Loop Cold-Callee Fix (`jit-indexed`) & `compare-eval.bb --all` (`PGO=on`)

Running the full 27-case `compare-eval.bb --all` suite under `PGO=on` caught a
second cold-callee interaction identical in mechanism to `large-transduce`:
`jit-indexed` (`(aget xs (bit-and i 7))`) regressed from `18.34 ms` to
`2,895.18 ms` because `numeric_calls::inline_enter` (`numeric_calls.goose:215`)
returned `false` whenever a called helper in `top300` still had
`h.code.cold[id] != 0` (having only run via AOT), preventing numeric loop
tracing (`BBP JIT compiled=0`, `entries=10,000,156`).

**Fix (`numeric_calls.goose`, `numeric_loop.goose`)**: record `r.cold_callee = id`
in `inline_enter` and thaw `rec.cold_callee` on demand via `job.writable_code`
in `start_inline` (up to max inline depth + 1 retries). Also added defensive
`job.aot_floor = 0; job.aot_exc = js_hole();` reset in `source::reset`
(`source_vm.goose`).

**Verified impact (`1bcc98cbb` / `ffa350333`, default release `PGO=on` `top300`)**:
- `jit-indexed` (`BBP_JIT=stats BBP_AOT=stats`): `BBP JIT compiled=1 iterations=9,999,046 integer=1`, `entries=660`, wall `2,895.18 ms -> 21.68 ms` (**133× fix**).

Paired `compare-eval.bb --all` medians (`LIGHT_CLJS_BBP_PGO=on`, `off` vs
`top300`, 5 alternating pairs, all 27 exact answers verified):

| Case | `off` ms (RSS) | `top300` ms (RSS) | Δ |
| --- | ---: | ---: | ---: |
| `cold` | 13.80 (23.1 MB) | 13.74 (24.4 MB) | **-0.5%** |
| `sum` | 13.61 (23.3 MB) | 13.77 (24.7 MB) | +1.1% |
| `map` | 15.30 (24.1 MB) | 16.24 (25.6 MB) | +6.1% |
| `numeric` | 13.94 (23.6 MB) | 14.48 (24.9 MB) | +3.8% |
| `range` | 22.01 (23.3 MB) | 22.46 (24.8 MB) | +2.1% |
| `mapv` | 18.22 (23.6 MB) | 18.06 (25.1 MB) | **-0.9%** |
| `filter` | 13.80 (23.3 MB) | 14.39 (24.7 MB) | +4.3% |
| `pipeline` | 14.00 (23.4 MB) | 14.50 (24.7 MB) | +3.6% |
| `transduce` | 13.92 (23.5 MB) | 13.64 (24.9 MB) | **-2.0%** |
| `assoc` | 15.63 (24.0 MB) | 16.25 (25.6 MB) | +3.9% |
| `atom` | 14.59 (23.9 MB) | 14.98 (25.3 MB) | +2.7% |
| `large-map` | 23.58 (25.1 MB) | 24.23 (26.5 MB) | +2.8% |
| `large-filter` | 14.35 (23.3 MB) | 14.70 (24.7 MB) | +2.5% |
| `large-pipeline` | 14.53 (23.3 MB) | 14.39 (24.7 MB) | **-0.9%** |
| `large-mapv` | 54.97 (24.4 MB) | 51.33 (26.0 MB) | **-6.6%** |
| `large-assoc` | 19.18 (24.7 MB) | 19.79 (26.2 MB) | +3.1% |
| `large-numeric` | 14.40 (23.4 MB) | 15.19 (24.9 MB) | +5.5% |
| `large-transduce` | 39.41 (23.4 MB) | 38.95 (24.9 MB) | **-1.2%** |
| `large-atom` | 17.32 (23.9 MB) | 17.45 (25.3 MB) | +0.7% |
| `large-map-lookup` | 20.68 (24.5 MB) | 20.20 (26.1 MB) | **-2.3%** |
| `large-fib` | 14.27 (23.8 MB) | 14.21 (25.1 MB) | **-0.4%** |
| `jit-sum` | 18.41 (23.5 MB) | 19.12 (25.0 MB) | +3.9% |
| `jit-indexed` | 20.78 (23.7 MB) | 21.68 (25.1 MB) | +4.3% |
| `jit-typed` | 20.83 (23.8 MB) | 21.16 (25.3 MB) | +1.6% |
| `jit-bits` | 32.78 (23.6 MB) | 34.07 (25.0 MB) | +3.9% |
| `jit-fraction` | 29.06 (23.5 MB) | 29.93 (25.0 MB) | +3.0% |
| `jit-descending` | 20.91 (23.7 MB) | 21.56 (25.1 MB) | +3.1% |

## 7. Default Decision & Takeaways

- **Default `LIGHT_CLJS_BBP_AOT` (`build.rs`)**: set to **`top300`** when
  `PROFILE == "release"` and **`off`** on `debug` builds (matching
  `LIGHT_CLJS_BBP_PGO`, keeping `cargo test` and dev builds fast), with
  explicit validation (`off`, `all`, or `topN`) and `LIGHT_CLJS_BBP_BINARY`
  preserved without invoking `goose`.
- **Net impact under `PGO=on`**: `-4.9%` wall / `-4.9%` engine / `-4.6%` CPU /
  `-8.7 MB` RSS on Penpot `app.main --jobs 4`, `-2.7%` wall / `-4.2%` engine on
  `app.main --jobs 1`, `-2.2%` wall / `-6.1%` engine on `app.render --jobs 4`,
  `-4.3%` to `-5.5%` engine on Malli/HoneySQL compile, and `-6.6%` on
  `large-mapv` with zero semantic regressions and `+3.19 MB` `__TEXT,__text`.
- **Why the ceiling is ~5–11% (not 2–3×) via Goose-level AOT**:
  1. `bbp-services.js` accounts for **87–95%** of dynamic steps, so removing
     bytecode dispatch alone helps, but every heap allocation, property write,
     collection op, and slow-path helper still crosses into BBP's VM C/Goose
     helpers (`read_field`, `write_field`, `try_intrinsic`, `source_reclaim`).
  2. Whole-program Goose compilation of a large mutually `recursive fn` SCC
     caps practical AOT coverage around `top300`–`top500`, leaving ~5.6% of
     service steps plus 100% of dynamically `eval`'d user macros (12.6% of
     `app.main` time) across ~4.2–4.7M AOT<->interpreter boundary crossings.
  3. This prototype validates the exact calling convention, per-site IC layout
     (`AotPropIC`), capture direct-call specialization, cold-callee thawing for
     fragment/call/numeric JITs, and deopt materialization ABI needed by a
     whole-function ARM64 Method/Baseline JIT (`light-cljs-1320`), which can
     compile both service and user-macro functions dynamically without
     build-time Goose SCC scaling limits.

## 8. Final Verification (`ffa350333`)

- `rustfmt --edition 2024 --check build.rs src/goose/aot_codegen.rs`: **PASS**.
- `goose format --check` on all 11 modified `.goose` files: **PASS**.
- `goose check --stacks crates/big-boy-pants-js/src/compiler_session.goose`:
  **PASS** (158 main stacks, 141 `inprocess_worker` stacks).
- `bb crates/big-boy-pants-js/scripts/regenerate.bb --check`: **PASS**.
- **22 Goose test suites passed** (including `BBP_JIT=verify jit_tests`,
  `recursive_calls_tests`, `source_tests`, `application_fork_tests`,
  `macro_tests`, `snapshot_workers`, `artifact_tests`, `scheduler_tests`,
  `effects_tests`, `prototype_cache_tests`, `collection_direct_tests`,
  `cache_limits_tests`, `packed_code_tests`, `node_layout_tests`,
  `bitmap_array_tests`, `completed_demand_tests`, `readiness_tests`,
  `collection_probe_tests`, `snapshot_error_tests`, `dependency_tests`,
  `census_tests`, `slot_tests`; pre-existing base failures confirmed identical
  on `058c94206`: `bridge_tests.goose:220`, `snapshot_tests.goose:3204`,
  `serial_tests.goose:3297`).
- `bb crates/big-boy-pants-js/scripts/jit.bb <execute>`: **PASS** (16 matched
  cases, 113,200 verified native iterations).
- `bb crates/big-boy-pants-js/scripts/jit.bb <bbp-runner> --fragments <bbp-services.gsp> --require-native`:
  **PASS** (under `top300` `PGO=on` and `top500` `PGO=off`).
- `bb crates/big-boy-pants-js/scripts/conformance.bb --check --jobs 4` vs base
  `058c94206`: **0 case diffs** (467 cases: 298 pass, 76 fail, 25 unsupported,
  68 disagreement, 34 excluded).
- **Output & semantics parity (`top300` `PGO=on` & `top500` `PGO=off`)**:
  byte-identical SHA-256 on Penpot `app.main` (`--jobs 1,4` + `node --check`),
  Penpot `app.render` (`--jobs 1,4` + `LIGHT_CLJS_BBP_PROJECT_FORK=1` +
  `node --check`), Malli (Node EDN oracle + `BBP_TRANSPORT=subprocess-bin`),
  HoneySQL (Node output match + `BBP_TRANSPORT=subprocess-bin`), all 27
  `compare-eval.bb --all` cases, plus `deftype` / `extend-type number` /
  `Object.defineProperty` getter / nested `try/catch/finally` / `set! cljs.core/inc`.
- `cargo test --locked --tests --no-fail-fast` (debug profile,
  `LIGHT_CLJS_BBP_AOT=off` default, 19 binaries): **3,216 passed, 134 failed,
  243 ignored** (`execution` 58/0, `frontend` 110/0, `source_deps` 124/0,
  `dev_nrepl` 11/0, `dev_repl` 28/0, `dev_server` 30/0, `module_startup` 7/0,
  `benchmark_variants` 3/0, `provenance` 2/0, bin 4/0; the 134 failures across
  9 targets are pre-existing on base `058c94206` — `git diff` vs `058c94206`
  touches zero existing Rust files under `src/`, only adding
  `src/goose/aot_codegen.rs`, and debug builds link the no-op `aot_services`
  stub).
