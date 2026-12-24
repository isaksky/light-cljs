# Build-Time AOT Compilation of `bbp-services.js` (`light-cljs-1319`)

Work-in-progress investigation and prototype checkpoint measured on Apple M3
Ultra (macOS arm64, `arm64-apple-darwin24.6.0`),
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
  `compiler_session.goose`, runs `src/goose/aot_codegen.rs` controlled by
  `LIGHT_CLJS_BBP_AOT=off|topN|all` (default `off` at this checkpoint; optional
  `LIGHT_CLJS_BBP_AOT_RANKS=<file>`, defaulting to embedded top-500 Penpot
  ranking), and stages `OUT_DIR/goose-src/aot_services.goose`.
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
| `top500` | 500 / 45,276 | *pending* (Goose ~160 s) | 5.7 M | 68 M | *pending* | *pending* | *pending* | *pending* | *pending* | *pending* | *pending* |

- Byte-identical output SHA-256 across all modes: `penpot-main` `e14ecda31932`,
  `penpot-render` `1bcfa3c4eb59`, `malli-compile` `3f0cf33335ea`,
  `honeysql-compile` `78eff5b20156`.
- `BBP_AOT=stats` (`penpot-main` / `penpot-render`):
  - `top200`: `main` `entries=5,862,628 direct=8,118,846 slow=4,836,913 deopts=44,891 throws=45`; `render` `entries=350,629 direct=638,292 slow=371,470 deopts=3,891 throws=0`.
  - `top300`: `main` `entries=5,725,394 direct=10,966,508 slow=4,193,678 deopts=41,917 throws=45`; `render` `entries=332,227 direct=826,376 slow=317,542 deopts=3,578 throws=0`.
- **Scaling note**: Whole-program Goose compilation of the mutually `recursive fn`
  AOT SCC scales superlinearly (`off` ~15 s -> `top200` ~80 s -> `top300` ~110 s
  -> `top500` ~160 s for Goose alone), and `all` covers 2,907 eligible functions
  (142,291 instructions). `top200`–`top300` already captures 87.5%–94.4% of
  Penpot `app.main` service steps at +1.97–2.43 MB `__TEXT,__text`.

### Verification (`ee6ff3561`)

- `goose format --check` on all 9 modified `.goose` files: **PASS**.
- `goose check --stacks crates/big-boy-pants-js/src/compiler_session.goose`:
  **PASS** (158 main stacks, 141 `inprocess_worker` stacks).
- `bb crates/big-boy-pants-js/scripts/regenerate.bb --check`: **PASS**.
- **22 Goose test suites passed**: `node_layout_tests`, `bitmap_array_tests`,
  `jit_tests`, `recursive_calls_tests`, `application_fork_tests`, `source_tests`,
  `macro_tests`, `snapshot_workers`, `artifact_tests`, `scheduler_tests`,
  `effects_tests`, `prototype_cache_tests`, `collection_direct_tests`,
  `cache_limits_tests`, `completed_demand_tests`, `readiness_tests`,
  `packed_code_tests`, `collection_probe_tests`, `snapshot_error_tests`,
  `dependency_tests`, `census_tests`, `slot_tests`. (Pre-existing base
  failures confirmed identical on `058c94206`: `bridge_tests.goose:220`,
  `snapshot_tests.goose:3204`, `serial_tests.goose:3297`.)
- `bb crates/big-boy-pants-js/scripts/jit.bb .../bbp-runner --fragments .../bbp-services.gsp --require-native`:
  **PASS** (under `top200` AOT).
- `bb crates/big-boy-pants-js/scripts/conformance.bb --check --jobs 8` vs base
  `058c94206`: **0 case diffs** (both report 467 cases, 298 pass, 76 fail, 25
  unsupported, 68 disagreement, 34 excluded; identical regression/new-pass lists).
- **Output & semantics parity (`top300`)**: byte-identical SHA-256 on Penpot
  `app.main` (`--jobs 1` and `--jobs 4` + `node --check`), Penpot `app.render`
  (`--jobs 1` and `LIGHT_CLJS_BBP_PROJECT_FORK=1 --jobs 4` + `node --check`),
  Malli (Node EDN oracle match + `BBP_TRANSPORT=subprocess-bin`), HoneySQL
  (Node output match), plus `BBP_AOT=off` vs `on` parity on `deftype` /
  `extend-type number`, `Object.defineProperty` getter monkey-patching, nested
  `try/catch/finally`, and `set! cljs.core/inc`.
- **PGO trainer activation**: verified `bbp-runner --application` activates AOT
  via `aot_hash_gsp` (`BBP AOT entries=207 direct=409 slow=208 deopts=0 throws=0`).

### Remaining for Next Pass

1. Finish `top500` and measure `all` (or document `all` build-time/size ceiling)
   to complete the code-size vs build-time vs speed curve.
2. Run matched `LIGHT_CLJS_BBP_PGO=on` paired benchmarks (`off` vs winning
   `topN` on Penpot `app.main`/`app.render` `--jobs 1,4`, Malli, HoneySQL,
   `compare-eval.bb`).
3. Decide and finalize the default `LIGHT_CLJS_BBP_AOT` setting in `build.rs`
   (e.g., `top300` on release, `off` on debug, if `PGO=on` confirms a net win).
4. Run `cargo test --locked`, `rustfmt --edition 2024`, and add defensive
   `job.aot_floor = 0; job.aot_exc = js_hole();` in `source::reset`
   (`source_vm.goose`).
