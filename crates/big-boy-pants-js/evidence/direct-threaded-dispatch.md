# Direct-Threaded & `checkfree` Bytecode Dispatch Evaluation (`light-cljs-1315`)

Measured on Apple M3 Ultra (macOS arm64, `arm64-apple-darwin24.6.0`),
`goose v2026.6-246-g5c0acb39 (runtime 792e0c2989de)`, Apple Clang 21.0.0,
comparing matched `LIGHT_CLJS_BBP_PGO=on` release builds of base `714465b57`
(`perf/improve-compiler-speed`) vs prototype `02cb82e87`
(`perf/eval-direct-threaded-dispatch`, supporting `BBP_DISPATCH=off|goose|threaded|musttail`).

All compiler outputs were verified byte-identical via SHA-256 across base and
every prototype mode (plus `node --check`), and all 27 `compare-eval.bb`
expressions returned exact expected answers across every mode.

## Executive Summary & Recommendation

- **Recommendation**: **Keep the refactored pure-Goose `source::dispatch`
  (`714465b57`)** and retain only the 2-line pure-Goose `value.goose`
  `binary::bits_of_f64` / `binary::f64_of_bits` inline bitcast improvement.
  **Revert and do not adopt** either the pure-Goose `checkfree` sidecar
  (`dispatch_fast_goose`) or the C direct-threaded / Clang `musttail` sidecar
  (`src/goose/dispatch.h`).
- **Why**:
  1. **Bounds-check elimination and threaded codegen worked as designed**:
     `dispatch_fast_goose` achieved **244 elided / 0 kept** index checks
     (`0 GS_IDX` in `bbp.c`, vs **46 elided / 198 kept** in `source::dispatch`)
     and cut ARM64 code size by 54% (`4,818` vs `10,549` insns) and `[sp` ops by
     83%. `bbp_run_threaded` compiled to **42 distinct `br` indirect branches**
     (vs 1 shared switch `br`), **0 `bl` calls**, and a **240 B** stack frame
     (vs `1,344 B`).
  2. **On long-run pure-interpreter loops, C direct-threaded dispatch saves
     13.3% vs `base-pgo` (−28.0% vs `proto-off`)**: On `large-transduce`
     (`BBP_JIT=off`, 28.0M ops, **53.7 ops/entry**), `proto-threaded` improves
     execution from **3.47 → 3.01 ns/op** (~13.9 → ~12.0 cycles/op @ 4.0 GHz).
     However, BBP's existing fragment+call JIT (`BBP_JIT=on`) already runs
     `large-transduce` at **0.98 ns/op (~3.9 cycles/op)** — **3.1× faster** than
     the direct-threaded interpreter.
  3. **On real compiler workloads (Penpot), every sidecar mode regresses sharply
     under matched `PGO=on`**:
     - Penpot `app.render` (`--jobs 1`): **+16.7% to +18.0% wall**, **+31.1% to
       +34.3% `trace.engine-ms`** (`1,523.2 → 1,997.6–2,046.0 ms`), **+1.7 MB**
       child peak RSS (`33.4 → 35.1 MB`).
     - Penpot `app.main` (`--jobs 1`): **+23.7% to +27.9% wall**, **+37.3% to
       +44.6% `trace.engine-ms`** (`14,485.4 → 19,888.0–20,952.4 ms`), even when
       `proto-threaded` is PGO-trained on `bbp_run_threaded`.
  4. **Structural cause — 5.6–6.2 ops per sidecar exit**: Penpot `app.main`
     executes **1.052 billion** bytecode ops (`668.8M` non-JIT). A non-allocating
     sidecar exits back to `source::dispatch` **84.0M–90.9M times** (every
     **5.62 ops** in `goose`, **6.23 ops** in `threaded`/`musttail`) on
     allocations, `SetNamed`/`SetIndexed`, builtins, IC misses, frame exits, and
     fragment hits. At ~60–65 ns per bridge transition, 84–91M exits add
     **+5.4–5.6 s**, completely swamping inner-loop dispatch savings.
  5. **Even a 0 ns bridge ceiling cannot move the needle against V8**:
     `source::dispatch` self-time is **30.7% of active child CPU**
     (`evidence/source-dispatch-inlining.md`) ≈ `4.4 s` of `app.main`'s `14.5 s`
     `trace.engine-ms` (`20.2 s` total wall). Even eliminating 100% of bridge
     overhead and capturing a −13% to −28% dispatch speedup across all of
     `source::dispatch` yields **≤0.6–1.2 s (≤6–8% total wall)** — leaving
     **>90% of V8's 3.6× engine gap (`14.5 s` vs `4.0 s`)** untouched.
  6. **Instruction size surprise**: Goose already packs `source::Ins` into
     **5 bytes/op** (`1 B tag + 4 B union`). Adding a parallel 64-bit `u64`
     `code.packed` stream (`8 B/op`, +60% wider) bloated instruction storage to
     `13 B/op` and increased child RSS by `+1.7–1.9 MB` on Penpot.
  7. **Kept win (`value.goose`)**: Replacing the stack-array `binary::read_u64le`
     / `assert(ok)` wrappers in `f64_bits`/`bits_f64` with `inline`
     `binary::bits_of_f64` / `binary::f64_of_bits` (`gs_f64_to_bits` /
     `gs_f64_from_bits`) eliminated **1,165** C wrapper call sites and **219**
     `GS_E_ENDIAN` checks in `bbp.c`, and sped up `jit-bits` (`BBP_JIT=off`) by
     **−4.0%** (`519.83 → 498.78 ms`) with 2 lines of idiomatic Goose.

---

## 1. BCE Audit of `source::dispatch` (`714465b57`) vs `dispatch_fast_goose` (`02cb82e87`)

Measured with `goose check --stats --bce-lines crates/big-boy-pants-js/src/compiler_session.goose`:

| Scope | Elided index checks | Kept index checks | Generated `bbp.c` `GS_IDX` | Notes |
| --- | ---: | ---: | ---: | --- |
| Whole program (`714465b57`) | 7,832 / 14,172 | 6,340 | — | 491 / 1,308 slice checks elided |
| `source::dispatch` (`714465b57`, both instantiations) | **46** (23 each) | **198** (99 each) | **134** (hot copy) / 121 (metered) | `program[at]`, `locals[lb+slot]`, `constants[f.constants+k]`, `stack[...]`, `frames[top]` |
| `dispatch_fast_goose` alone (`02cb82e87`) | **195** | **0** | **0** | 100% bounds-check-free via power-of-2 `FastScratch` masks |
| `dispatch_fast_goose` + `checkfree` helpers (`fast_truthy`, `fast_strict_eq`, `fast_read_ic`) | **244** | **0** | **0** | Zero `GS_IDX` emitted anywhere in the fast loop or helpers |

### Per-opcode kept bounds checks in `source::dispatch` (`714465b57`)

Values below are per instantiation (`<jit::Cache, false>` and `<Portable, true>`
each pay these checks; `goose check --bce-lines` reports 2× across both):

| Opcode arm / region | Elided | Kept | Primary checked accesses + stack indirections |
| --- | ---: | ---: | --- |
| `CallMethod` | 1 | **13** | `stack[base+1]`, `stack[base]`, `stack[base+2]`, `frames[top]`, `stack[first]`, `code.cold`/`functions`/`heights[callee_fid]`, `locals.push`/`append`, `stack.resize`, `frames.push` |
| `Call` | 1 | **11** | `stack[base]`, `frames[top]`, `stack[first]`, `code.cold`/`functions`/`heights[callee_fid]`, `locals.push`/`append`, `stack.resize`, `frames.push` |
| `LoadLoad` / `LoadConst` | 0 | **6** each | `locals[lb+a]`, `locals[lb+b]` / `constants[f.constants+k]`, `program[pc+1]`, `frames[top]`, `locals[lb+f.locals+idx]` |
| `LoadGetNamedStore` | 2 | **5** | `locals[lb+slot]`, `constants[f.constants+k]`, `locals[lb+dst]`, `frames[top]` |
| `GetIndexed` / `SetNamed` | 0 | **4** each | `stack[last]`, `stack[last-1]`, `constants[f.constants+k]`, `stack.pop` |
| Loop header / prologue | 8 | **3** | `program[at]`, `code.functions[init_fid]`, `code.heights[init_fid]` |
| `LoadGetNamed`, `GetNamed`, `DupGetNamedLoad`, `ConstTest` | 0 | **3** each | `locals`/`stack`, `constants[f.constants+k]`, `program[pc-1]` |
| `Store`, `Return`, `DupGetNamed`, `DupStorePop`, `Numeric2`, `Dup{And,Or,Present,Nullish}` | 0–1 | **2** each | `locals[lb+slot]`, `frames[top-1]`, `code.functions[caller_fid]`, `stack[len-1]`, `program[pc]` |
| `Load`, `Const`, `Binary`, `Unary`, `Jump`, `Not`, `Dup*`, `LoadJumpUnless`, `CaptureRead*`, `ReadCell`, `Callee`, `ArgumentsStore`, `This`, `GetGlobal` | 0–3 | **1** each | 1 kept `GS_IDX` + `stack.push`/`pop` double indirection (`stack_g.stk->top += 8; stack_g.hdr->len++` + `GS_MEMCPY`) |

Every `stack.push` in `source::dispatch` compiles to double pointer indirection
with two `GS_MEMCPY`s and two separate counter updates (`stack_g.stk->top += 8;
stack_g.hdr->len++`), and `Load` executes checked `gs_add_i64` + `GS_IDX` before
the push.

---

## 2. Prototype Designs & ARM64 Codegen (`PGO=on`, `bbp-session.o`)

Three inner-loop prototypes were evaluated on top of 47 packed 64-bit
instructions (`code.packed: u64[>..]`):

1. **Pure-Goose `checkfree` (`BBP_DISPATCH=goose`, `dispatch_fast_goose`)**:
   Uses a `checkfree` Goose function over validated slices with power-of-2
   `FastScratch` arrays (`operands[1024]`, `locals[1024]`, `frames[64]`) and
   masked indices (`stack[sp & stack_mask]`, `locals[(lb + slot) & local_mask]`).
   Goose's growable `Value[>..<]` / `Frame[>..<]` stack types cannot be passed
   directly as `checkfree` unmasked slices without copying into fixed scratch
   buffers on entry and back out on exit.
2. **C Computed-Goto Direct-Threaded (`BBP_DISPATCH=threaded`, `bbp_run_threaded`)**:
   Zero-copy leaf C kernel in `src/goose/dispatch.h` operating directly on
   pre-sized `job.locals`, `job.operands`, and `job.frames` raw pointers
   (`*sp++`, `locals[slot]`, `consts[k]`), using `&&L_op` computed-goto dispatch
   (with `BBP_NO_IDIOM` preventing LLVM from collapsing handlers back into a
   single switch).
3. **C Clang `musttail` Handler Table (`BBP_DISPATCH=musttail`, `bbp_run_musttail`)**:
   Zero-copy C kernel passing `(pc, sp, locals, consts, prog, rem, w, ctx)` in
   ARM64 registers across 48 `[[clang::musttail]]` per-opcode handlers.

### Compiled ARM64 codegen (`bbp-session.o`, `LIGHT_CLJS_BBP_PGO=on`)

| Function / Artifact | Text size | ARM64 insns | `[sp` mem ops | `bl` calls | Indirect `br` | Stack frame | `bbp.c` lines / `GS_IDX` / `GS_MEMCPY` |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| Base `_source_dispatch_g6_3649` (`714465b57`) | 42,196 B | 10,549 | 1,865 | 315 | 1 | `sub sp #0x4d0` (1,344 B total) | 8,860 / 134 / 156 |
| Proto `_source_dispatch_fast_goose_g6` (`goose`) | **19,272 B** | **4,818** (−54.3%) | **322** (−82.7%) | 27 (−91.4%) | 1 | `sub sp #0x1d0` (464 B local) | 10,364 / **0** / 94 |
| Proto `_bbp_run_threaded` (`threaded`) | 24,236 B | 6,131 (−41.9%) | 407 (−78.2%) | **0** (leaf) | **42** | `sub sp #0xf0` (**240 B total**) | C header / **0** / 0 |
| Proto `_bbp_mt_*` (48 handlers + entry) | 18,552 B | — | — | — | 48 tail calls | minimal | C header / **0** / 0 |
| `bbp.c` / `bbp-session.o` (`714465b57` → `02cb82e87`) | 5,871,168 → 5,810,400 B | — | — | — | — | — | 930,075 → 949,067 lines |

*Note on PGO training*: In `02cb82e87`, `BBP_DISPATCH` defaults to `threaded`,
so `LIGHT_CLJS_BBP_PGO=on` trained `bbp_run_threaded` and the residual exit
paths in `source::dispatch`, leaving `dispatch_fast_goose` and `bbp_mt_*` with
0 training samples (Clang emitted cold-outlined prologues for both, verified
with `otool -tV`). Crucially, **the hot-PGO-trained `proto-threaded` mode still
regressed Penpot by +31.1% (`app.render`) and +38.9% (`app.main`) engine time**,
proving the bottleneck is architectural (bridge exits every ~5.6–6.2 ops), not
PGO bias.

---

## 3. Matched `LIGHT_CLJS_BBP_PGO=on` Release Benchmarks

Binaries (`40 MB` each):
- `base-pgo` (`714465b57`): SHA-256 `f367791f1bf2...`
- `proto-threaded-pgo` (`02cb82e87`, PGO-trained on `BBP_DISPATCH=threaded`):
  SHA-256 `32e8eaa673dc...`

### 3.1 Penpot Compiler Workloads (`--esm --no-cache --optimize none --jobs 1`, 3 balanced interleaved rounds + `--stats`)

#### Penpot `app.render` (268 namespaces, 27,068 macro calls; SHA-256 `1bcfa3c4eb59`, `node --check` OK)

| Config | Med Wall (ms) | Wall Δ vs base | Med CPU (s) | Stats `engine-ms` | Engine Δ vs base | Peak-sum RSS | Child RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **`base-pgo` (`714465b57`)** | **2,755.7** | 0.0% | **2.77** | **1,523.2** | 0.0% | 276.2 MB | **33.4 MB** |
| `proto-off` (`BBP_DISPATCH=off`) | 2,808.9 | +1.9% | 2.83 | 1,597.2 | +4.9% | 282.5 MB | 35.1 MB (+1.7) |
| `proto-goose` (`checkfree`) | 3,252.2 | **+18.0%** | 3.27 | 2,046.0 | **+34.3%** | 267.2 MB | 35.1 MB (+1.7) |
| `proto-threaded` (PGO-trained) | 3,245.1 | **+17.8%** | 3.26 | 1,997.6 | **+31.1%** | 277.4 MB | 35.1 MB (+1.7) |
| `proto-musttail` | 3,215.8 | **+16.7%** | 3.23 | 2,003.2 | **+31.5%** | 278.3 MB | 35.1 MB (+1.7) |

#### Penpot `app.main` (922 namespaces, 94,005 macro calls; SHA-256 `916467a248ad`, `node --check` OK)

| Config | Med Wall (ms) | Wall Δ vs base | Med CPU (s) | Stats `engine-ms` | Engine Δ vs base | Peak-sum RSS | Child RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **`base-pgo` (`714465b57`)** | **20,233.1** | 0.0% | **20.37** | **14,485.4** | 0.0% | 567.4 MB | 86.1 MB |
| `proto-off` (`BBP_DISPATCH=off`) | 20,156.4 | −0.4% | 20.35 | 14,666.8 | +1.3% | 563.3 MB | 88.0 MB (+1.9) |
| `proto-goose` (`checkfree`) | 25,024.9 | **+23.7%** | 25.25 | 19,888.0 | **+37.3%** | 566.2 MB | 85.6 MB |
| `proto-threaded` (PGO-trained) | 25,882.9 | **+27.9%** | 26.08 | 20,126.6 | **+38.9%** | 564.2 MB | 85.6 MB |
| `proto-musttail` | 25,690.4 | **+27.0%** | 25.87 | 20,952.4 | **+44.6%** | 544.1 MB | 85.6 MB |

### 3.2 `compare-eval.bb --all` (5 balanced interleaved rounds, exact answers, peak-sum RSS 26.0–27.7 MB)

#### Default `BBP_JIT=on` (selected non-trivial cases; all 27 cases verified)

| Case | `base-pgo` | `proto-off` | `proto-goose` | `proto-threaded` | `proto-musttail` | `threaded` vs `base-pgo` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `cold` (startup baseline) | 15.82 ms | 16.89 ms | 16.92 ms | 16.30 ms | 16.58 ms | +3.0% |
| `range` | **24.66 ms** | 25.32 ms | 25.93 ms | 26.16 ms | 25.73 ms | +6.1% |
| `mapv` | **21.73 ms** | 22.33 ms | 26.26 ms | 25.79 ms | 25.67 ms | **+18.7%** |
| `large-map` | **27.71 ms** | 27.99 ms | 28.32 ms | 28.86 ms | 29.05 ms | +4.1% |
| `large-mapv` | **60.83 ms** | 67.29 ms | 103.52 ms | 98.59 ms | 101.24 ms | **+62.1%** |
| `large-assoc` | **22.85 ms** | 24.07 ms | 27.02 ms | 25.89 ms | 26.41 ms | **+13.3%** |
| `large-transduce` | **43.41 ms** | 44.28 ms | 44.94 ms | 45.55 ms | 46.29 ms | +4.9% |
| `large-atom` | **21.48 ms** | 21.88 ms | 22.96 ms | 22.81 ms | 22.75 ms | +6.2% |
| `large-map-lookup` | **23.75 ms** | 25.15 ms | 29.03 ms | 30.06 ms | 30.32 ms | **+26.6%** |
| `large-fib` | **18.14 ms** | 18.17 ms | 19.68 ms | 18.95 ms | 18.98 ms | +4.5% |
| `jit-sum` / `jit-bits` | 22.14 / 37.53 ms | 23.03 / 37.20 ms | 22.60 / 37.55 ms | 22.88 / 37.34 ms | 22.83 / 37.35 ms | +3.3% / −0.5% |

#### Pure Interpreter `BBP_JIT=off` (isolating dispatch speed from fragment/call JIT)

| Case | `base-pgo` | `proto-off` | `proto-goose` | `proto-threaded` | `proto-musttail` | `threaded` vs `base-pgo` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `range` | **38.31 ms** | 43.65 ms | 45.25 ms | 41.65 ms | 46.97 ms | +8.7% |
| `mapv` | **22.53 ms** | 24.65 ms | 27.25 ms | 24.89 ms | 25.58 ms | +10.5% |
| `large-mapv` | **68.13 ms** | 80.40 ms | 107.14 ms | 88.00 ms | 94.70 ms | **+29.2%** |
| `large-assoc` | **25.28 ms** | 26.71 ms | 27.49 ms | 26.62 ms | 26.40 ms | +5.3% |
| `large-transduce` | 113.07 ms | 133.93 ms | 120.08 ms | **100.62 ms** | 117.15 ms | **−11.0%** (−24.9% vs `proto-off`) |
| `large-map-lookup` | **24.10 ms** | 25.70 ms | 30.69 ms | 32.08 ms | 31.20 ms | **+33.1%** |
| `large-fib` | **17.84 ms** | 18.38 ms | 18.62 ms | 18.64 ms | 18.31 ms | +4.5% |
| `jit-sum` (portable trace) | 199.29 ms | 201.68 ms | 201.84 ms | 201.39 ms | 201.38 ms | +1.1% |
| `jit-bits` (portable trace) | 519.83 ms | **498.78 ms** | **497.83 ms** | **498.36 ms** | **496.99 ms** | **−4.1%** (from `value.goose`) |

Notice `jit-bits` (`BBP_JIT=off`): every `proto-*` mode—including `proto-off`—is
**~21 ms (−4.0%) faster** than `base-pgo` because `jit-bits` executes 10M
float/bitwise conversions using `value.goose`'s inlined `binary::bits_of_f64` /
`binary::f64_of_bits`.

---

## 4. Ops-per-Exit & Cycle-per-Bytecode-Op Analysis

Measured via `BBP_JIT=stats` (and `BBP_JIT_CALLS=off BBP_JIT_FRAGMENTS=off` for
pure-interpreter eval step counts). Cycles/op assume Apple M3 Ultra's ~4.0 GHz
P-core clock (`1 ns ≈ 4.0 cycles`).

| Workload | Total steps | Non-JIT steps | Fast-loop steps (`goose` / `threaded`) | Sidecar entries (`goose` / `threaded`) | **Ops / entry** (`goose` / `threaded`) | `threaded` net vs `base-pgo` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `eval: large-transduce` (interp) | 28,022,035 | 28,022,035 | 27.51M / 27.51M (98.2%) | 514k / 512k | **53.5 / 53.7** | **−11.0% wall (−13.3% exec)** |
| `eval: range` (interp) | 7,021,858 | 7,021,858 | 6.82M / 6.82M (97.1%) | 205k / 205k | **33.2 / 33.3** | +8.7% wall |
| `eval: large-mapv` (interp) | 15,036,318 | 15,036,318 | 13.62M / 14.01M (93.2%) | 1.01M / 620k | **13.5 / 22.6** | +29.2% wall |
| `eval: large-mapv` (`JIT=on`) | 15,036,318 | 5,351,747 | 4.13M / 4.63M (86.4%) | 1.01M / 717k | **4.09 / 6.45** | **+62.1% wall** |
| **Penpot `app.render` (`JIT=on`)** | **78,980,678** | **58,490,125** | 45.50M / 46.41M (79.3%) | 8.00M / 7.46M | **5.69 / 6.22** | **+31.1% engine** |
| **Penpot `app.main` (`JIT=on`)** | **1,051,511,873** | **668,398,400** | 510.58M / 523.07M (78.3%) | **90.86M / 84.01M** | **5.62 / 6.23** | **+38.9% engine** |

### Pure-interpreter cycle-per-op improvement (`large-transduce`, `BBP_JIT=off`, 28.02M steps)

Subtracting `cold` startup (`15.82–16.92 ms`) to isolate execution time:

| Mode | Total wall | Exec time | ns / op | Est. cycles / op (@ 4.0 GHz) | Δ vs `base-pgo` | Δ vs `proto-off` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `base-pgo` (`source::dispatch`, PGO-trained) | 113.07 ms | 97.25 ms | 3.47 ns | **~13.9 cyc/op** | 0.0% | −16.9% |
| `proto-off` (`source::dispatch`, under-trained PGO) | 133.93 ms | 117.04 ms | 4.18 ns | ~16.7 cyc/op | +20.4% | 0.0% |
| `proto-goose` (pure-Goose `checkfree`, cold PGO) | 120.08 ms | 103.16 ms | 3.68 ns | ~14.7 cyc/op | +6.1% | **−11.9%** |
| `proto-threaded` (C `&&label`, PGO-trained) | **100.62 ms** | **84.32 ms** | **3.01 ns** | **~12.0 cyc/op** | **−13.3%** | **−28.0%** |
| `proto-musttail` (C `musttail`, cold PGO) | 117.15 ms | 100.57 ms | 3.59 ns | ~14.4 cyc/op | +3.4% | **−14.1%** |
| *Reference: `base-pgo` with `BBP_JIT=on`* | *43.41 ms* | *27.59 ms* | *0.98 ns* | ***~3.9 cyc/op*** | ***−71.6%*** | — |

**Key takeaway**: The breakeven run length for a sidecar dispatch kernel is
**~40–45 ops per entry**. Only synthetic tight loops without allocations or
builtins (`large-transduce` at 53.7 ops/entry) cross breakeven—and those exact
loops are already 3× faster under the existing JIT. Real ClojureScript macro
workloads (Penpot `app.main`, `app.render`) average **5.6–6.2 ops per exit**,
an order of magnitude below breakeven.

---

## 5. Maintainability & Safety Tradeoffs (`crates/big-boy-pants-js/AGENTS.md`)

Even if the C threaded prototype had broken even, it carries severe maintenance
and safety costs relative to `crates/big-boy-pants-js/AGENTS.md`:

- **Violates "Keep Goose execution and its VM heap in Goose"**: `src/goose/dispatch.h`
  added **2,085 lines of raw C** executing core JS bytecode semantics, plus
  **1,603 lines** in `fast_dispatch.goose` (**3,688 lines** total of duplicated
  interpreter semantics across 47 opcodes).
- **Violates "No raw opcode, descriptor or tag numbers"**: `dispatch.h`
  hardcoded ~50 raw numeric mirrors (`BBP_OP_*`, `BBP_NODE_*`, `BBP_FLAG_*`,
  `BBP_FM_*`, `BBP_NUM_LIMIT`, etc.) disconnected from `export_schema.goose` and
  `source_vm.goose`.
- **Fragile ABI coupling**: Six `#pragma pack(push, 1)` C structs (`BbpNode`
  48 B, `BbpFieldSite` 31 B, `BbpStr` 10 B, `BbpProperty` 17 B, `BbpFunction`
  62 B, `BbpFrame` 85 B) mirrored Goose internal layouts by raw byte casts; any
  field reorder or `Native` enum change silently induces UB.
- **Double instruction-stream memory**: `code.packed` added 8 B/ins on top of
  `source::Ins`'s existing 5 B/ins, costing `+1.7–1.9 MB` child RSS on Penpot.

---

## 6. Headroom Remaining for AOT (`light-cljs-1319`) & Whole-Function ARM64 Method JIT (`light-cljs-1320`)

This investigation closes the book on interpreter-dispatch micro-optimization as
a path to closing the V8 gap and quantifies the exact headroom for native
compilation:

- **Where Penpot `app.main` (`--jobs 1`, `PGO=on`) stands today (`714465b57`)**:
  - Total bytecode executed: **1,051.5M ops** (`367.2M` fragment JIT + `15.5M`
    whole-call JIT + `668.8M` interpreted).
  - BBP `trace.engine-ms`: **14.49 s** (**13.78 ns/op** overall, **~55 cycles/op**;
    **21.66 ns / ~87 cycles** per residual non-JIT op) vs V8 `trace.engine-ms`:
    **4.04 s** (**3.84 ns/op**, **3.59× faster**).
  - Total wall time: **20.23 s** vs V8 **9.47 s** (**2.14× slower**).
- **Why interpreter dispatch tops out at ≤6–8% wall**:
  - `source::dispatch` self-time is **30.7%** of active BBP child CPU (~4.4 s).
    Even a zero-bridge, in-place −13% to −28% dispatch speedup saves at most
    **0.6–1.2 s** (≤6–8% total wall), leaving ~13.3–13.9 s of engine time.
  - Worse, any transfer-based sidecar or read-only fragment tier hits the exact
    same **5–16 ops/exit wall** documented in `evidence/baseline-tier.md`
    (`light-cljs-1302`), `evidence/post-jit-entry.md`, and this report.
- **Why AOT (`light-cljs-1319`) + Whole-Function ARM64 Method JIT (`light-cljs-1320`) unlock the 3–4× engine speedup**:
  1. **Zero dispatch-loop exits on calls, writes, or allocations**: Compiled
     functions call each other directly via ARM64 `bl`, execute inline
     monomorphic/polymorphic property read/write ICs in RW data tables, and
     allocate objects/arrays/closures inline via bump-pointer nursery allocation
     (`light-cljs-1316`). Cold/complex ops (`Proxy`, iterators, `HOST` effects,
     nursery overflow GC) call C-ABI runtime helpers and **return directly to
     native code** instead of bailing to `source::dispatch`.
  2. **Static service coverage (`bbp-services.js`)**: `bbp-services.js` is
     completely static at `light-cljs` build time (**1.0 MB, 2,925 functions,
     173,443 instructions** — `js_runtime.js`, `services.js`, `bbp_reader.js`,
     `cljs.core`). AOT-compiling its hot/full body eliminates both interpreter
     dispatch and cold-start JIT warmup on every CLI invocation.
  3. **Quantified headroom**: Removing ~1.5–2.5 s of IPC/JSON and full-heap GC
     overhead (`light-cljs-1316`, `light-cljs-1317`) leaves **~11–12 s** of JS
     execution + property/helper overhead in `app.main`. Bringing those 1.05B
     ops from ~11 ns/op down to **2–3 ns/op** (8–12 cycles/op, matching
     Sparkplug/baseline native code) cuts `trace.engine-ms` by **~8–9 s**
     (`14.5 s → ~4–5 s`), bringing single-core `app.main` wall time from
     **20.2 s** down to **~10–11 s** (near parity with V8's `9.5 s`, and faster
     than V8 at `--jobs 4` given BBP's superior multi-worker scaling and lower
     RSS).

---

## 7. Changes Kept vs Reverted & Verification

- **Kept**: `crates/big-boy-pants-js/src/value.goose` (`inline fn f64_bits` /
  `inline fn bits_f64` using `binary::bits_of_f64` / `binary::f64_of_bits`).
  - Eliminates 1,165 C wrapper call sites and 219 `GS_E_ENDIAN` checks in
    `bbp.c`; −4.0% on `jit-bits` (`BBP_JIT=off`); exact IEEE-754 bit
    preservation including NaN payloads and `-0.0`.
- **Reverted**: `crates/big-boy-pants-js/src/fast_dispatch.goose`,
  `src/goose/dispatch.h`, and all sidecar hooks in `build.rs`, `*.build`,
  `application.goose`, `jit.goose`, `jit_fragments.goose`, `numeric_loop.goose`,
  `realm.goose`, `service_code.goose`, `snapshot.goose`, and `source_vm.goose`.

### Verification (after reverting prototype sidecar, keeping `value.goose`)

- `goose format --check` on `value.goose` and all reverted `.goose` modules: **pass**.
- `bb crates/big-boy-pants-js/scripts/regenerate.bb --check`: **pass**.
- `goose check --stacks crates/big-boy-pants-js/src/compiler_session.goose`: **pass** (156 main stacks, 136 `run_worker`, 44 `source::dispatch`).
- `bb crates/big-boy-pants-js/scripts/conformance.bb --jobs 8`: **501/501 cases, 0 functional diffs vs `714465b57` / `da4742395`** (`298 pass, 76 fail, 25 unsupported, 68 disagreement, 34 excluded`).
- BBP suites (`node_layout_tests`, `bitmap_array_tests`, `source_tests`, `tests.goose`, `jit_tests` with `BBP_JIT=verify`, `execute.goose` + `jit.bb --require-native` [16 cases / 113,200 verified native iterations] + corpus `.gsp`, `dependency_tests`, `census_tests`, `layout_probe`, `macro_tests`, `artifact_tests`, `scheduler_tests`, `effects_tests`): **all pass**.
- `cargo test --locked --lib`: **614 passed, 6 failed, 128 ignored** (same 6 pre-existing failures as `da4742395` / `714465b57`); `cargo test --locked --bin light-cljs`: **4/4 pass**; `module_startup`: **7/7 pass**; `provenance`: **2/2 pass**.
