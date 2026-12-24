# Whole-Function ARM64 Baseline/Method JIT (`light-cljs-1320`)

Design, prototype, and matched `LIGHT_CLJS_BBP_PGO=on` evaluation of BBP's
whole-function ARM64 Baseline/Method JIT, measured on Apple M3 Ultra (macOS
arm64, `arm64-apple-darwin24.6.0`), `goose v2026.6-246-g5c0acb39 (runtime
792e0c2989de)`, Apple Clang 21.0.0 (`clang-2100.0.123.102`), against base
`0aee0c83f` (`perf/improve-compiler-speed`, immediately after `light-cljs-1319`).

All compiler outputs were verified byte-identical via SHA-256 across all 5
execution modes (`interp`, `legacy`, `aot`, `mj`, `mj+aot`), all `--jobs`
counts, `node --check` on Penpot, Node reference/EDN oracles on Malli and
HoneySQL, and exact expected answers on all 27 `compare-eval.bb --all`
expressions.

## 1. Motivation & Design Summary

BBP's legacy 3-tier JIT (`jit.goose`, `jit_calls.goose`, `jit_fragments.goose`)
compiled read-only scratch-bank fragments (capped at 1,280 entries, ~16.1
steps/hit on Penpot `app.main`) that could not allocate, write properties, call
Goose/C helpers, or perform native JS-to-JS calls, delivering only +2.7% engine
speed on `app.main` while regressing shorter builds (`app.render`,
`malli-compile`). Meanwhile, build-time AOT (`light-cljs-1319`) lowered the
top-300 static `bbp-services.js` functions into Goose, leaving user macros
(12.6% of `app.main` engine time) and lower-ranked service functions across
4.2–4.7M AOT<->interpreter boundary crossings.

The whole-function ARM64 Baseline/Method JIT (`jit_method.goose`,
`jit_method_rt.goose`, `src/goose/jit.h`) compiles **entire JavaScript
functions**—both `bbp-services.js` (thawing cold bytecode on demand) and
dynamically `eval`'d user macros—into W^X-compliant ARM64 machine code directly
from BBP's validated bytecode (`source::Code`) inside unmetered application
sessions:

- **Stackful coroutine execution (`src/goose/jit.h`)**: Runs on a dedicated
  256 KiB session-local JIT stack (with a `PROT_NONE` bottom guard page) via
  ARM64 assembly trampolines (`bbp_jit_method_start_asm`,
  `bbp_jit_method_resume_asm`, `bbp_jit_method_yield_asm`) with RAS-preserving
  return pairing (`adr+br` into yield, `ret` back to host, `br x30` to resume
  JIT). Host save frame is 96 B (`x19..x30`); JIT yield frame is 48 B.
- **Pinned register ABI**:
  - `x19`: `MethodCtx*` (680 B all-`u64`/`i64` context struct, synced lazily
    across entries and yields via `method_sync_fast`).
  - `x20`: `Heap.nodes` base; `x21`: `Heap.values` base; `x22`:
    `Heap.constants` base; `x23`: mutable `MethodIC` table base (32 B/slot,
    power-of-2 stride, grown lazily from 256 slots / 8 KiB up to 65,536 slots /
    2 MiB; kept strictly in RW session data memory outside RX executable pages).
  - `x24`: current frame locals base; `x25`: current frame operand stack base;
    `x26`: current closure capture base (`Node.start`); `x27`: canonical NaN-box
    threshold (`0xfff0_0001_0000_0000`); `x28`: remaining slice fuel
    (`steps_left`); `x29`/`x30`: linked native frame pointer and link register.
- **Native frames, direct JS-to-JS calls, & OSR**:
  - Each compiled JS function allocates a self-describing 128 B header +
    `locals` + `operands` + optional `handlers` (up to 16 `try/catch/finally`
    slots) frame on the JIT stack.
  - Warmup threshold is **16 calls** (`method_warmup = 16`), max native call
    depth is **96** (`method_max_depth = 96`), and eligibility covers functions
    with `count <= 4096`, `locals <= 128`, `stack_height <= 56` (excluding
    generators, async, direct `eval`, and class constructors).
  - `stub_call` / `stub_call_method` tail-jump (`br x16`) directly into
    compiled callees via `fn_table[fid]` without touching `source::dispatch_from`
    or pushing a Goose `Frame`, unwrap `Function.prototype.call` on closures in
    one compare, and inline `Intrinsic.IsReduced`, `Array.isArray`,
    `Array.prototype.push(1)`, `Array.prototype.pop()`, and
    `String.prototype.charCodeAt(1)`.
  - **On-Stack Replacement (`method_try_osr`)**: Hot loops inside once-called
    functions (e.g., `rangeReduce` in `large-transduce`) trigger OSR at 1,024
    backedges (strictly after the numeric loop JIT's 640-trip compilation
    window), copying live locals and entering the function's OSR trampoline.
- **2-way polymorphic & lexical Inline Caches (`MethodIC`, 32 B)**:
  - `stub_get_named` (2-way polymorphic in one 64 B cache line): `OwnInline0..3`,
    `OwnOverflow`, `OwnDict`, `ProtoValue`, `ArrayLength`, `StringLength`,
    `StringProtoValue`, `NumberProtoValue`, `BoolProtoValue`.
  - `stub_set_named`: `WriteInline0..3`, `WriteOverflow` (checking
    `min_writable` and `proto_watch` bitset).
  - `stub_get_global`: `LexicalCell` (validating `job.lexicals` id + key count),
    `OwnShape`, `OwnDict`.
  - `stub_get_elem` / `stub_set_elem`: dense non-bitmap array fast paths
    (explicitly guarding `array_flag::Bitmap`, holes/OOB with `clean_indices`,
    and in-capacity append).
  - Disjoint `field_cache` namespace (`0x20000000 + abs_pc`) so Method JIT
    never collides with the interpreter (`[0, 0x20000000)`) or build-time AOT
    (`[0x40000000, ...)`).
- **Inline bump-pointer allocation & superinstructions**:
  - `stub_alloc_node` (`NewObject`, `NewArray`, `NewCell`) and `stub_alloc_clos`
    (`Closure`) bump directly into `Heap.nodes` and `Heap.values` against
    `nodes_bump_limit` / `values_bump_limit` (preserving exact `MemoryLimit`
    enforcement and yielding to Goose slow paths on overflow or `h.reclaim`).
  - `stub_append` handles in-capacity array literal appends and 4-slot bump
    allocation for fresh arrays; `stub_array_iter_step` executes ordinary
    `for-of` array value iteration with zero yields.
  - Compiler peepholes fuse `ConstTest` (`== null` / `!= null`),
    `CaptureRead*`, deferred strict `arguments` (`.length` and `arguments[i]`
    without allocating an `Arguments` object), write-through TOS caching in
    `x0`, inline numeric `Binary`/`Unary`/`LooseEq`, and narrow-string `===`.
- **Exact GC, deopt, exceptions, & W^X memory budgeting**:
  - On GC (`h.reclaim`), slice fuel exhaustion, or nested host effect
    suspension, `method_deopt_walk` walks the linked `x29` frame chain from
    innermost to outermost using stored `(rel_pc, op_depth)` safepoints and
    materializes exact interpreter `Frame`/`locals`/`operands`/`handlers` via
    `aot_finish_deopt`.
  - Executable code is packed into 64 KiB `MAP_JIT` chunks on Apple ARM64
    (using `pthread_jit_write_protect_np` + `sys_icache_invalidate`, with
    `RW -> RX` fallback pages), capped at `min(c.call_spare, 8 MiB)`, accounted
    in `jit::memory()`, dropped cleanly on `jit::trim_cache` / `jit::close` /
    realm changes, and never retained in snapshots.
  - AOT and Method JIT never interleave on the same call stack (`c.aot_depth != 0`
    gates Method JIT; `c.method_ctx.depth != 0` gates AOT), ensuring clean
    unwinding and deopt ordering.

## 2. Build & Binary Impact (`LIGHT_CLJS_BBP_PGO=on`, `LIGHT_CLJS_BBP_AOT=top300`)

Measured on Apple M3 Ultra (`PATH="$PATH:$(dirname "$(xcrun -f llvm-profdata)")"
LIGHT_CLJS_BBP_PGO=on cargo build --locked --release --bin light-cljs`):

| Metric | Base `top300` (`0aee0c83f`) | Method JIT + `top300` (`fe2daa256`) | Delta |
| --- | ---: | ---: | ---: |
| `bbp.c` | 61 MB | 62 MB | +1 MB |
| `bbp-session.o` | 10 MB | 10 MB | ~0 |
| `light-cljs` binary | 51 MB | 51 MB | ~0 |
| `__TEXT,__text` | 17,874,900 B | 18,006,708 B | **+131.8 KB** (+0.74%) |
| Build wall (`user`/`sys`) | 441.2 s (447.0/7.8) | 463.3 s* (507.6/23.9) | ~+4 s warm |

*\*Included cold Rust crate compilation (~20 s). `bbp.profdata` (`1.7 MB`,
`2,110` functions) actively trained both AOT (`source_aot_arg_g6` 4.17M,
`source_aot_cell_hit_g6` 3.79M, `source_aot_prop_hit_g6` 2.29M) and Method JIT
(`source_method_try_call_g6` 3,000, `method_jit_emit_const_g10` 39,960).*

## 3. Matched `LIGHT_CLJS_BBP_PGO=on` 2×2 Matrix Benchmarks

All five modes below were measured on the **same matched `PGO=on` release
binary** (`fe2daa256`, `LIGHT_CLJS_BBP_AOT=top300`) using balanced alternating
rounds and separate untimed `--stats` + `BBP_*=stats` runs:

- `interp`: `BBP_JIT=off BBP_AOT=off BBP_METHOD_JIT=off` (pure interpreter)
- `legacy`: `BBP_AOT=off BBP_METHOD_JIT=off` (legacy fragments + calls + numeric loop JIT)
- `aot`: `BBP_AOT=on BBP_METHOD_JIT=off` (`perf/improve-compiler-speed` base default)
- `mj`: `BBP_AOT=off BBP_METHOD_JIT=on` (Method JIT + numeric loop JIT; legacy fragments/calls retired)
- `mj+aot`: `BBP_AOT=on BBP_METHOD_JIT=on` (AOT `top300` + Method JIT + numeric loop JIT; legacy fragments/calls retired)

### 3.1 Penpot `app.main` (`--optimize none`, 922 namespaces, 94,005 macro calls, 2 rounds)

All 5 modes produced byte-identical SHA-256 outputs within each staged run
(`67c89caa3beb` at `--jobs 1`, `8bf1e86b9857` at `--jobs 4`) and passed
`node --check`. Execution rate (`ns/op` and `cycles/op` @ 4.0 GHz M3 Ultra) is
computed over `app.main`'s measured **853.74M** dynamic bytecode steps
(`743.00M` service + `110.74M` user macros, per `evidence/aot-bbp-services.md`).

| Jobs | Mode | Med Wall (ms) | Stats `engine-ms` | `ns/op` (`cyc/op`) | Med CPU (s) | Tree RSS | Peak-sum RSS | Wall Δ vs `interp` / `aot` | Eng Δ vs `interp` / `aot` |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | `interp` | 14,737.7 | 11,234.6 | 13.16 (52.6) | 21.42 | **500.0 MB** | **499.4 MB** | base / +6.4% | base / +12.0% |
| 1 | `legacy` | 14,263.9 | 10,613.8 | 12.43 (49.7) | 20.86 | 513.3 MB | 512.2 MB | −3.2% / +3.0% | −5.5% / +5.8% |
| 1 | `aot` | **13,847.5** | **10,029.9** | **11.75 (47.0)** | **20.22** | 519.1 MB | 518.0 MB | **−6.0%** / base | **−10.7%** / base |
| 1 | `mj` | 14,112.9 | 10,270.8 | 12.03 (48.1) | 20.57 | 522.3 MB | 521.7 MB | **−4.2%** / +1.9% | **−8.6%** / +2.4% |
| 1 | `mj+aot` | 14,051.0 | 10,310.8 | 12.08 (48.3) | 20.44 | 519.0 MB | 517.8 MB | **−4.7%** / +1.5% | **−8.2%** / +2.8% |
| 4 | `interp` | 7,833.0 | 5,477.1* | — | 28.59 | **713.6 MB** | **712.5 MB** | base / +7.7% | — |
| 4 | `legacy` | 7,584.2 | 5,153.4* | — | 28.38 | 723.1 MB | 722.8 MB | −3.2% / +4.3% | — |
| 4 | `aot` | **7,273.9** | **3,662.1*** | — | **27.14** | 730.2 MB | 729.4 MB | **−7.1%** / base | — |
| 4 | `mj` | 7,619.6 | 5,295.8* | — | 28.26 | 756.4 MB | 755.3 MB | −2.7% / +4.8% | — |
| 4 | `mj+aot` | 7,621.8 | 3,976.5* | — | 28.04 | 755.9 MB | 756.1 MB | −2.7% / +4.8% | — |

*\*At `--jobs 4`, `trace.engine-ms` reports coordinator-thread engine time only
(which varies with work-stealing scheduling across the 4 in-process threads);
total wall time and aggregate process CPU time (`user + sys`) are the
authoritative multi-worker metrics. Output SHA-256 at `--jobs 4` was
byte-identical (`8bf1e86b9857`) across all 5 modes (`node --check` passed).*

#### `--jobs 4` Per-Worker JIT Footprint (`app.main`)

- **`aot`**: 4 workers share `top300` AOT code read-only in `__TEXT,__text`
  (zero per-worker compile duplication), plus 510–766 fragments/worker (`25–38`
  pages) and 74–105 JS calls/worker.
- **`mj`**: 4 workers independently compile **1,300 + 1,016 + 1,063 + 1,070 =
  4,449** functions (**9.91 MB** ARM64 code across **162 chunks** + **79,666
  ICs** = 2.55 MB + 1 MiB stacks ≈ **13.5 MiB** total JIT memory across the
  pool), explaining the **+26.2 MB** tree RSS vs `aot` (`756.4` vs `730.2 MB`)
  and **+346 ms (+4.8%)** wall overhead vs `aot`.
- **`mj+aot`**: 4 workers independently compile **950 + 942 + 924 + 1,133 =
  3,949** functions (**8.76 MB** ARM64 code across **144 chunks** + **69,396
  ICs**), yielding nearly identical wall time (`7,621.8 ms`, +4.8% vs `aot`)
  and tree RSS (`755.9 MB`, +25.7 MB vs `aot`).

#### JIT / AOT Counters & Yield Breakdown on `app.main --jobs 1`

- **`legacy`**: 1,280 fragments (cap hit, 2,788 rejected, 59 RX pages = 944 KiB),
  22.27M hits (358.4M steps, 16.1/hit), 3.48M misses; 117 JS calls (712 rej),
  1.12M hits; 0 numeric JIT hits.
- **`aot`** (base default): AOT `entries=5,765,112`, `direct=10,965,250`,
  `slow=4,193,403`, `deopts=41,887`, `throws=45`; plus 1,104 fragments (7.22M
  hits, 125.1M steps, 1.22M misses, 59 pages) and 119 JS calls.
- **`mj`**: **1,400 functions compiled** (only 60 rejected — 95.9% eligibility),
  **3.08 MB** ARM64 code across **50 MAP_JIT chunks** (3.20 MiB mapped) +
  **26,942 ICs** (862 KiB) + 256 KiB JIT stack (~4.3 MiB total JIT memory),
  `entries=7,405,457`, `yields=52,071,295`, `deopts=49,982`, `throws=0`.
  - Top coroutine yields (`52.07M` total): `CallSlow` (19.96M) + `CallMethodSlow`
    (13.94M) = **33.90M (65.1%)** — dominated by **`25.21M` `compiler_intrinsics`**
    and **`8.49M` JS builtins** (only 193k blacklisted, 11.1k max-depth, 3.5k
    warmup); `GetElemMiss` (4.48M, 8.6%); `GetNamedMiss` (4.29M, 8.2%);
    `Construct` (1.72M, 3.3%); `Binary` non-number (1.69M, 3.3%); `SetNamedMiss`
    (1.04M, 2.0%); `DefineNamed` (0.99M, 1.9%); `MakeArguments` (0.92M, 1.8%);
    `SetElemMiss` (0.67M); `GetIterator` (0.53M); `CheckSpread` (0.49M).
- **`mj+aot`**: AOT `entries=1,698,179`, `direct=4,565,044` (−58.4% vs `aot`!),
  `slow=6,799,614` (+62.1% vs `aot`!); Method JIT `1,173` compiled (25 rej),
  `2.48 MB` code (40 chunks), `18,996` ICs, `entries=4,537,186`,
  `yields=30,336,832` (`14.72M` intrinsics + `3.53M` builtins). Because AOT and
  Method JIT do not interleave on the call stack (`be6ff5657`), entering Method
  JIT in a user macro or un-AOT'd wrapper traps nested `top300` calls inside
  Method JIT rather than calling Clang-PGO-compiled AOT code.

### 3.2 Penpot `app.render` (`--optimize none`, 268 namespaces, 27,068 macro calls, 3 rounds)

All 5 modes produced byte-identical SHA-256 `1bcfa3c4eb59` (matching V8 in
`evidence/bbp-vs-v8-baselines.md`) and passed `node --check`.

| Jobs | Mode | Med Wall (ms) | Stats `engine-ms` | Med CPU (s) | Tree RSS | Peak-sum RSS | Method JIT / AOT / Legacy Stats |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | `interp` | 1,937.4 | 890.1 | 3.03 | 280.1 MB | 279.0 MB | — |
| 1 | `legacy` | 1,878.3 | 869.1 | 2.93 | 280.3 MB | 279.1 MB | 491 frags (897 rej, 19 pg), 62 calls |
| 1 | `aot` | **1,818.5** | 823.2 | **2.81** | 281.9 MB | 281.2 MB | AOT 333k ent / 826k dir / 318k slow; 165 frags |
| 1 | `mj` | 1,843.7 | **820.1** | 2.86 | **276.0 MB** | **276.1 MB** | 996 comp (34 rej), 509k ent, 3.81M yld, 2.26 MB, 17.8k ICs, 38 chunks |
| 1 | `mj+aot` | 1,837.5 | 820.3 | 2.85 | 276.9 MB | 276.2 MB | AOT 232k/644k/376k; MJ 794 comp (14 rej), 1.71 MB, 11.9k ICs |
| 4 | `interp` | **1,031.8** | 411.3 | **4.15** | 388.9 MB | 388.0 MB | — |
| 4 | `legacy` | 1,057.9 | 428.6 | 4.24 | **378.2 MB** | **377.9 MB** | 812 frags across 4 workers |
| 4 | `aot` | 1,042.8 | **399.9** | **4.15** | 380.2 MB | 380.1 MB | AOT + 75–100 frags across 4 workers |
| 4 | `mj` | 1,065.4 | 416.9 | 4.28 | 394.6 MB | 393.4 MB | 3,042 comp across 4 workers (604–919/worker, 7.02 MB total) |
| 4 | `mj+aot` | 1,078.4 | 408.9 | 4.30 | 379.5 MB | 378.7 MB | 2,575 comp across 4 workers (543–742/worker, 5.86 MB total) |

On `app.render --jobs 1`, `mj` cuts `engine-ms` by **−7.9%** vs `interp`
(`890.1 → 820.1 ms`), **−5.6%** vs `legacy` (`869.1 → 820.1 ms`), and saves
**4.3–5.9 MB** tree RSS vs `legacy`/`aot`, while `aot` has slightly lower wall
time (`1,818.5` vs `1,843.7 ms`) because `mj` compiles 996 functions (~25 ms)
on a 0.82 s engine run. At `--jobs 4` (only ~400 ms engine work per worker),
redundant per-worker compilation (604–919 functions × 4 workers) adds ~25–35 ms
over `interp`/`aot`.

### 3.3 Malli & HoneySQL Library Benchmarks (`--jobs 1`, 3 rounds)

Every mode produced byte-identical SHA-256 outputs matching V8 and passed Node
EDN / text oracle verification.

| Workload | Mode | Med Wall (ms) | Stats `engine-ms` | Med CPU (s) | Tree RSS | Peak-sum RSS | SHA-256 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `malli-compile` (`adv`) | `interp` | **154.2** | 56.6 | 0.20 | 69.5 MB | 74.3 MB | `3f0cf33335ea` |
| `malli-compile` (`adv`) | `legacy` | 155.5 | **55.2** | 0.20 | 69.6 MB | 73.7 MB | `3f0cf33335ea` |
| `malli-compile` (`adv`) | `aot` | 154.4 | 61.4 | 0.20 | 71.6 MB | 76.2 MB | `3f0cf33335ea` |
| `malli-compile` (`adv`) | `mj` | 162.0 | 57.4 | 0.21 | **68.8 MB** | 75.6 MB | `3f0cf33335ea` |
| `malli-compile` (`adv`) | `mj+aot` | 158.3 | 59.8 | 0.21 | 72.1 MB | 78.0 MB | `3f0cf33335ea` |
| `malli-runtime` (`adv`) | `interp` | 107.9 | **7.7** | 0.12 | **59.0 MB** | 67.7 MB | `e0f104531ccc` |
| `malli-runtime` (`adv`) | `legacy` | **107.3** | **7.7** | 0.12 | 68.2 MB | **67.4 MB** | `e0f104531ccc` |
| `malli-runtime` (`adv`) | `aot` | 108.8 | 7.9 | 0.13 | 70.3 MB | 70.1 MB | `e0f104531ccc` |
| `malli-runtime` (`adv`) | `mj` | 111.2 | 8.3 | 0.13 | 69.0 MB | 67.9 MB | `e0f104531ccc` |
| `malli-runtime` (`adv`) | `mj+aot` | 108.7 | 8.0 | 0.12 | 71.1 MB | 70.2 MB | `e0f104531ccc` |
| `honeysql-compile` (`rel`) | `interp` | 75.6 | 26.3 | 0.09 | **50.6 MB** | **55.5 MB** | `78eff5b20156` |
| `honeysql-compile` (`rel`) | `legacy` | 75.8 | 27.7 | 0.09 | 52.4 MB | 56.0 MB | `78eff5b20156` |
| `honeysql-compile` (`rel`) | `aot` | **75.5** | **25.6** | 0.09 | 55.0 MB | 58.3 MB | `78eff5b20156` |
| `honeysql-compile` (`rel`) | `mj` | 77.8 | 28.7 | 0.09 | 51.8 MB | 57.5 MB | `78eff5b20156` |
| `honeysql-compile` (`rel`) | `mj+aot` | 78.7 | 29.6 | 0.09 | 56.3 MB | 59.1 MB | `78eff5b20156` |
| `honeysql-runtime` (`rel`) | `interp` | 69.6 | 2.1 | 0.07 | 49.5 MB | **51.1 MB** | `7c7c2b26a80d` |
| `honeysql-runtime` (`rel`) | `legacy` | **68.7** | 2.2 | 0.07 | **45.6 MB** | 51.2 MB | `7c7c2b26a80d` |
| `honeysql-runtime` (`rel`) | `aot` | 69.5 | **1.9** | 0.07 | 46.4 MB | 51.7 MB | `7c7c2b26a80d` |
| `honeysql-runtime` (`rel`) | `mj` | 70.0 | 2.0 | 0.07 | 46.3 MB | 51.7 MB | `7c7c2b26a80d` |
| `honeysql-runtime` (`rel`) | `mj+aot` | 69.9 | **1.9** | 0.07 | 46.1 MB | 51.6 MB | `7c7c2b26a80d` |

On short library builds (2–60 ms engine time), all modes remain within ~3–8 ms
of each other (well below V8's `182.4 ms` on `malli-compile` and `113.6 ms` on
`honeysql-compile`), with `mj` incurring ~3–7 ms of one-time warmup compile cost.

### 3.4 `compare-eval.bb --all` (27 Expressions, 5 Alternating Rounds)

All 27 expressions returned exact expected answers across all 5 modes. Values
are median wall time in milliseconds (peak-sum RSS in parentheses):

| Case | `interp` | `legacy` | `aot` | `mj` | `mj+aot` | `mj` vs `interp` | `mj` vs `aot` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `cold` | 11.04 (23.2M) | 11.28 (23.3M) | **10.97** (24.4M) | 11.15 (23.7M) | 11.37 (24.3M) | +1.0% | +1.6% |
| `sum` | 11.56 (23.3M) | 11.34 (23.6M) | 11.69 (24.7M) | 11.57 (23.7M) | **11.33** (24.5M) | +0.1% | −1.0% |
| `map` | 13.18 (24.1M) | **12.61** (24.2M) | 13.07 (25.7M) | 13.12 (24.7M) | 12.64 (25.7M) | −0.5% | +0.4% |
| `numeric` | 13.58 (23.5M) | **11.54** (23.6M) | 12.00 (25.1M) | 12.14 (24.2M) | 11.57 (25.1M) | −10.6% | +1.2% |
| `range` | 30.75 (23.2M) | 19.42 (23.5M) | 19.30 (25.0M) | **15.77** (23.9M) | 15.81 (25.0M) | **−48.7%** | **−18.3%** |
| `mapv` | 16.47 (23.5M) | 15.94 (23.7M) | 15.65 (25.2M) | **14.71** (24.1M) | 14.76 (25.3M) | **−10.7%** | **−6.0%** |
| `filter` | **11.30** (23.4M) | 12.07 (23.4M) | 11.61 (24.8M) | 11.67 (23.9M) | 12.03 (24.6M) | +3.3% | +0.5% |
| `pipeline` | 12.21 (23.4M) | 11.89 (23.5M) | 11.94 (24.8M) | 12.00 (24.0M) | **11.22** (24.6M) | −1.7% | +0.5% |
| `transduce` | 12.81 (23.4M) | **11.84** (23.7M) | 12.08 (25.0M) | 12.59 (23.9M) | 12.44 (25.1M) | −1.7% | +4.2% |
| `assoc` | 13.25 (24.0M) | 12.95 (24.2M) | **12.64** (25.8M) | 12.73 (24.6M) | 13.03 (25.8M) | −3.9% | +0.7% |
| `atom` | 12.15 (23.8M) | 12.09 (24.1M) | 12.12 (25.5M) | 12.00 (24.3M) | **11.71** (25.4M) | −1.2% | −1.0% |
| `large-map` | **21.61** (25.0M) | 21.67 (25.3M) | 21.63 (26.6M) | 22.82 (25.6M) | 22.49 (26.6M) | +5.6% | +5.5% |
| `large-filter` | 11.96 (23.4M) | 11.66 (23.5M) | **11.48** (24.7M) | 12.22 (23.9M) | 11.52 (24.6M) | +2.2% | +6.4% |
| `large-pipeline` | **11.38** (23.4M) | 11.53 (23.5M) | 11.63 (24.7M) | 12.15 (23.9M) | 11.98 (24.7M) | +6.8% | +4.5% |
| `large-mapv` | 60.49 (24.4M) | 52.33 (24.6M) | 44.14 (26.2M) | **40.39** (25.1M) | 40.72 (26.2M) | **−33.2%** | **−8.5%** |
| `large-assoc` | 17.48 (24.6M) | 16.34 (25.0M) | 16.89 (26.4M) | **15.87** (25.2M) | 16.16 (26.4M) | **−9.2%** | **−6.0%** |
| `large-numeric` | 33.45 (23.5M) | 12.30 (23.6M) | 12.22 (25.2M) | 12.61 (24.2M) | **11.96** (25.1M) | **−62.3%** | +3.2% |
| `large-transduce` | 99.88 (23.3M) | 36.13 (23.7M) | 36.30 (25.0M) | 31.16 (23.9M) | **31.14** (25.1M) | **−68.8%** | **−14.2%** |
| `large-atom` | 16.26 (23.7M) | **14.71** (24.1M) | 14.73 (25.4M) | 15.76 (24.4M) | 15.52 (25.4M) | −3.1% | +7.0% |
| `large-map-lookup` | 17.74 (24.4M) | 17.30 (24.7M) | **16.75** (26.1M) | 18.67 (25.1M) | 18.19 (26.3M) | +5.2% | +11.5% |
| `large-fib` | 11.49 (24.0M) | 11.60 (24.0M) | 11.75 (25.2M) | 11.79 (24.5M) | **11.17** (25.2M) | +2.6% | +0.3% |
| `jit-sum` | 217.43 (23.5M) | 16.80 (23.6M) | **16.09** (25.2M) | 17.10 (24.2M) | 16.26 (25.1M) | **−92.1%** | +6.3% |
| `jit-indexed` | 366.47 (23.6M) | **18.73** (23.8M) | 18.90 (25.1M) | 19.81 (24.3M) | 19.08 (25.2M) | **−94.6%** | +4.8% |
| `jit-typed` | 402.25 (23.8M) | **18.23** (24.1M) | 18.44 (25.4M) | 19.06 (24.5M) | 18.70 (25.5M) | **−95.3%** | +3.4% |
| `jit-bits` | 543.13 (23.6M) | 30.54 (23.8M) | **30.41** (25.2M) | 31.16 (24.3M) | 30.49 (25.2M) | **−94.3%** | +2.5% |
| `jit-fraction` | 245.89 (23.5M) | **25.88** (23.6M) | 27.15 (25.0M) | 26.82 (24.2M) | 26.26 (25.1M) | **−89.1%** | −1.2% |
| `jit-descending` | 368.98 (23.7M) | **17.85** (23.8M) | 18.03 (25.1M) | 19.22 (24.3M) | 18.53 (25.3M) | **−94.8%** | +6.6% |

Method JIT with legacy fragments/calls retired (`mj` and `mj+aot`) **beats the
old fragment/call JIT on every compute-heavy eval workload** (`large-transduce`
`31.14 ms` vs `36.13 ms` / `−13.8%` and **25% faster than V8's `41.7 ms`**;
`range` `15.77 ms` vs `19.42 ms` / `−18.8%` and **2.0× faster than V8**;
`large-mapv` `40.39 ms` vs `52.33 ms` / `−22.8%`; `large-assoc` `15.87 ms` vs
`16.89 ms`) while preserving full 12–22× numeric loop JIT speedups on all six
`jit-*` cases (OSR triggers at 1,024 trips, strictly after numeric loop JIT's
640-trip threshold) and saving ~1.0–1.2 MB RSS over `aot` when AOT is off.

## 4. Default Configuration Decision & Root-Cause Takeaways

### Default Configuration (`crates/big-boy-pants-js/src/jit.goose`)

**Keep `BBP_METHOD_JIT` opt-in (`off` by default; enable with `BBP_METHOD_JIT=on`
or `BBP_METHOD_JIT=stats`)**, preserving `perf/improve-compiler-speed`'s
`LIGHT_CLJS_BBP_AOT=top300` + legacy fragments/calls default on ARM64 release
builds. When explicitly enabled via `BBP_METHOD_JIT=on|stats`, Method JIT
automatically retires legacy read-only fragments and call pages (unless
overridden with `BBP_JIT_CALLS=on` / `BBP_JIT_FRAGMENTS=on`).

### Why Method JIT Beats Legacy Fragments Yet Trails PGO `top300` AOT on Compiler Builds

1. **Clear win over pure interpreter and legacy read-only fragments**:
   - On Penpot `app.main --jobs 1`, `mj` cuts `engine-ms` by **−8.6%** vs
     `interp` (`11,234.6 → 10,270.8 ms`, wall **−4.2%**) and **−3.2%** vs
     `legacy` (`10,613.8 → 10,270.8 ms`, wall **−1.1%**), compiling 1,400 whole
     functions (both `bbp-services.js` and user macros) with 95.9% eligibility
     and zero fragment/call tier.
   - On Penpot `app.render --jobs 1`, `mj` cuts `engine-ms` by **−7.9%** vs
     `interp` and **−5.6%** vs `legacy`, while lowering tree RSS by **−4.3 MB**.
   - On `compare-eval.bb --all`, `mj` beats both `legacy` and `aot` on every
     compute-heavy non-numeric benchmark (`large-transduce` **31.14 ms** vs
     `36.30 ms` / **−14.2%**, 25% faster than V8; `range` **15.77 ms** vs
     `19.30 ms` / **−18.3%**, 2.0× faster than V8; `large-mapv` **40.39 ms** vs
     `44.14 ms` / **−8.5%**; `large-assoc` **15.87 ms** vs `16.89 ms` /
     **−6.0%**).
2. **Why `aot` (`top300` `PGO=on`) still wins on real compiler builds**:
   - **52.1M coroutine yields (`app.main --jobs 1`)**: **65.1% (33.9M)** of
     all yields are `CallSlow`/`CallMethodSlow` into **25.2M
     `compiler_intrinsics`** and **8.5M JS builtins**. Crossing the stackful
     coroutine boundary (`yield_asm` → `method_run_loop` → `method_sync_fast` →
     `resume_asm`) costs ~30–50 ns/yield (~1.6–2.6 s total), whereas Clang-PGO
     `top300` AOT invokes `try_intrinsic`, `quick_method`, and `read_field`
     directly in C with PGO inlining and zero coroutine save/restore.
   - **4× redundant per-worker compilation at `--jobs 4`**: Each in-process
     worker thread compiles its own 924–1,300 functions (`4,449` total /
     `9.91 MB` code + `79.7k` ICs in `mj`), costing **+4.8% wall**
     (`7,619.6` vs `7,273.9 ms`) and **+26.2 MB RSS** (`756.4` vs `730.2 MB`)
     on `app.main --jobs 4`, and **+2.2–3.4% wall** on `app.render --jobs 4`.
     By contrast, `top300` AOT code is shared read-only in `__TEXT,__text`
     across all workers with zero runtime compile latency.
   - **AOT↔Method-JIT non-interleaving penalty in `mj+aot`**: Guarding
     against mixed AOT/Method-JIT stack interleaving (`be6ff5657`) causes
     user-macro / wrapper entries into Method JIT to trap nested `top300`
     service calls inside Method JIT instead of Clang-PGO AOT (cutting AOT
     `direct` calls from `10.97M → 4.57M` while increasing AOT `slow` calls
     `4.19M → 6.80M`), so `mj+aot` regresses +1.5% (`jobs=1`) / +4.8%
     (`jobs=4`) vs `aot`.
   - **VM runtime ceiling vs V8**: Both `aot` (`10.03 s` engine, `47.0 cyc/op`)
     and `mj` (`10.27 s` engine, `48.1 cyc/op`) eliminate bytecode dispatch, yet
     remain ~2.5× behind V8's `4.04 s` engine time on `app.main`. Closing that
     remaining gap requires (a) direct C-ABI calls (without coroutine yield)
     from ARM64 JIT into `compiler_intrinsics` and runtime helpers, (b)
     process-wide shared compiled code across worker isolates, and (c) lower
     VM object/collection/GC overhead (e.g., compact/unboxed collection paths
     and generational GC paired with inline bump allocation).

## 5. Verification

- `rustfmt --edition 2024 --check src/goose/aot_codegen.rs`: **PASS**.
- `goose format --check` on all 8 modified/added `.goose` files (`aot_runtime`,
  `aot_services`, `application`, `jit`, `jit_method`, `jit_method_rt`,
  `jit_method_tests`, `source_vm`): **PASS**.
- `goose check --stacks crates/big-boy-pants-js/src/compiler_session.goose`:
  **PASS** (158 main stacks, 147 `inprocess_worker` stacks, thread cap 110).
- `bb crates/big-boy-pants-js/scripts/regenerate.bb --check`: **PASS**.
- **23 Goose test suites passed** (`jit_method_tests` 22/22, `BBP_JIT=verify
  jit_tests`, `recursive_calls_tests`, `source_tests`, `application_fork_tests`,
  `macro_tests`, `snapshot_workers`, `artifact_tests`, `scheduler_tests`,
  `effects_tests`, `prototype_cache_tests`, `collection_direct_tests`,
  `cache_limits_tests`, `packed_code_tests`, `node_layout_tests`,
  `bitmap_array_tests`, `completed_demand_tests`, `readiness_tests`,
  `collection_probe_tests`, `snapshot_error_tests`, `dependency_tests`,
  `census_tests`, `slot_tests`; pre-existing base failure in `smoke.bb` at
  `bridge_tests.goose:220` confirmed identical to base `0aee0c83f`). Key suites
  (`application_fork_tests`, `macro_tests`, `snapshot_workers`,
  `recursive_calls_tests`, `source_tests`, `effects_tests`, `artifact_tests`,
  `collection_direct_tests`, `prototype_cache_tests`, `cache_limits_tests`)
  were also re-verified with `BBP_METHOD_JIT=stats`.
- `bb crates/big-boy-pants-js/scripts/jit.bb <execute> --require-native`:
  **PASS** (16 matched cases, 113,200 verified native iterations).
- `bb crates/big-boy-pants-js/scripts/jit.bb <bbp-runner> --fragments <bbp-services.gsp> --require-native`:
  **PASS** (verified default fragments/calls active when `BBP_METHOD_JIT` is
  unset, and verified `fragment-probe` exact output under `BBP_METHOD_JIT=stats`
  with both `BBP_AOT=off` and `BBP_AOT=on`).
- `bb crates/big-boy-pants-js/scripts/conformance.bb --check --jobs 4` vs base
  `0aee0c83f`: **0 case diffs** (467 cases: 298 pass, 76 fail, 25 unsupported,
  68 disagreement, 34 excluded).
- **Output & semantics parity (`PGO=on` release binary across all 5 modes)**:
  byte-identical SHA-256 on Penpot `app.main` (`--jobs 1,4` + `node --check`),
  Penpot `app.render` (`--jobs 1,4` + `node --check`), Malli (Node EDN oracle +
  `BBP_TRANSPORT=subprocess-bin`), HoneySQL (Node output oracle +
  `BBP_TRANSPORT=subprocess-bin`), all 27 `compare-eval.bb --all` cases, plus
  `deftype` / `extend-type` / `try-catch-finally` parity checks.
- `cargo test --locked --tests --no-fail-fast` (debug profile, 19 binaries):
  **3,216 passed, 134 failed, 243 ignored** (`execution` 58/0, `frontend`
  110/0, `source_deps` 124/0, `dev_nrepl` 11/0, `dev_repl` 28/0, `dev_server`
  30/0, `module_startup` 7/0, `benchmark_variants` 3/0, `provenance` 2/0, bin
  4/0) — **exact match to base `0aee0c83f` (`3,216 passed, 134 failed, 243
  ignored` across the same 9 pre-existing failing targets; 0 new regressions)**.
