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
