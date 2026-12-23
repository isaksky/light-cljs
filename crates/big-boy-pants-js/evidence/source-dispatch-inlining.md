# `source_dispatch` inlining, cold-opcode outlining, and static superinstructions (`light-cljs-1314`)

Measured on Apple M3 Ultra (Virtual, macOS arm64, `arm64-apple-darwin24.6.0`),
`goose v2026.6-246-g5c0acb39 (runtime 792e0c2989de)`, Apple clang 21.0.0
(`clang-2100.0.123.102`), comparing matched `LIGHT_CLJS_BBP_PGO=on` release
builds of base `da4742395` (`perf/improve-compiler-speed`) vs
`refactor/source-dispatch-inlining` (`b8a6a3838`).

All compiler outputs were verified byte-identical between base and head via
SHA-256 across every Penpot, Malli, HoneySQL, and `generated-200k` workload
(plus `node --check`, Node runtime assertions, `oracle.bb` +
`check-waste.bb --strict`, and exact value checks on all 27 `compare-eval.bb`
cases).

## Summary of changes

1. **Static superinstruction lowering (`fuse_function`)**: Moved runtime
   peephole lookahead (`LoadGetNamed`, `LoadGetNamedStore`, `LoadJumpUnless`,
   `LoadLoad`, `LoadConst`, `DupGetNamed`, `DupGetNamedLoad`, `DupStorePop`,
   `StrictEqJumpUnless`, `StrictEqNot`, `StrictEqNotBranch`, `CaptureRead`,
   `CaptureReadLoad`, `CaptureReadConst`, `CapturePair`, `ArgumentsStore`,
   `CallIterNext`) into a single decode-time pass in `load_bytes`,
   `append_validated_ops`, and `service_code::thaw` while preserving `Ins`
   compact layout, lossless `op_parts`, exact exception/deopt PCs, and exact
   `op_depth`/step accounting.
2. **In-loop fast-path JS closure `Call`/`CallMethod`/`Return`**: Kept
   ordinary JS closure `Call`, `CallMethod` (including
   `Function.prototype.call`), and `Return` inside `source::dispatch`'s inner
   loop (`fast_depth` tracking skips redundant `op_depth`/`heights`/`input`
   checks on consecutive in-loop frames).
3. **Cold-opcode outlining (`source::dispatch_cold`)**: Outlined ~70 cold
   opcode arms and slow paths into a single shared non-generic
   `source::dispatch_cold` behind one `ColdCursor` call site; kept hot bitwise
   `Binary` and `Unary` (`BitNot`) number ops in the hot loop via
   `arithmetic()`/`unary_number()` after profiling `c258b671b` caught a
   +33.0% `BBP_JIT=off` `large-assoc` regression and 4.6% active CPU in
   `source_dispatch_cold_g6`.
4. **Register-spill and ABI cleanup**: Passed `pc`/`ran`/`used`/`left` by value
   to `invoke_fragment`/`run_prepared_call`, replaced generic `invoke_direct`
   with shared non-generic `invoke` + single-return inline `fragment_ready`,
   and inlined deferred `arguments.length` / `arguments[i]` reads on the hot
   `Load*` superinstructions.

## ARM64 code size and stack frame (`LIGHT_CLJS_BBP_PGO=on`, `bbp-session.o`)

Measured via `nm -n`, `otool -tV -p`, and `size -m` on matched PGO release
builds (`target/bench-base` SHA-256 `7234e9d4d5a9...` vs `target/bench-new`
SHA-256 `9d2929ed7dd4...`, both 40 MB `light-cljs` binaries):

| Symbol / Artifact | Base (`da4742395`) | Head (`b8a6a3838`) | Delta |
| --- | ---: | ---: | ---: |
| Hot `_source_dispatch` (`<jit::Cache, false>`) | 116,292 B (`_3636`) | **42,196 B** (`_3649`) | **−63.7%** |
| — ARM64 instructions / `[sp` mem ops / `bl` calls | 29,183 / 4,852 / 852 | **10,549 / 1,865 / 315** | **−63.9% / −61.6% / −63.0%** |
| — Local stack frame (`sub sp`) / total frame | `0x530` (1,328 B) / 1,424 B | **`0x4d0` (1,232 B) / 1,344 B** | **−96 B / −80 B** |
| — Generated C lines (`bbp.c`) | 23,457 lines | **8,860 lines** | **−62.2%** |
| Metered `_source_dispatch` (`<Portable, true>`) | 81,228 B (`_2951`) | **25,292 B** (`_2956`) | **−68.9%** |
| — ARM64 instructions / `[sp` mem ops / `bl` calls | 20,417 / 3,598 / 624 | **6,323 / 902 / 200** | **−69.0% / −74.9% / −67.9%** |
| — Local stack frame (`sub sp`) / total frame | `0x470` (1,136 B) / 1,232 B | **`0x330` (816 B) / 928 B** | **−320 B (−28.2%) / −304 B** |
| — Generated C lines (`bbp.c`) | 23,277 lines | **8,469 lines** | **−63.6%** |
| **Combined `_source_dispatch` (both copies)** | **197,520 B** (46,734 C lines) | **67,488 B** (17,329 C lines) | **−65.8% (−130,032 B)** |
| Shared `_source_dispatch_cold_g6` | — | 86,708 B (16,523 C lines, `sub sp #0x200` / 608 B total) | shared once |
| `bbp.c` total | 940,775 lines / 46,239,897 B | 930,074 lines / 45,308,565 B | −10,701 lines (−931 KB) |
| `bbp-session.o` (`__TEXT,__text` / file size) | 3,102,076 B / 5,961,736 B | 3,045,596 B / 5,871,168 B | −56,480 B / −90,568 B |

Note: restoring full `arithmetic()` (which includes `opcode::Pow` → `pow()`)
added `stp d9, d8` (+16 B callee-save prologue, `0x60 → 0x70`) once per
`dispatch` entry compared to `c258b671b` (`39,484 B` / `sub sp #0x4d0`), while
keeping total frame 80 B smaller than base and cutting `[sp` accesses by 61.6%.

## Synchronous `sample` profile (`Penpot app.main --optimize none --jobs 1`, `PGO=on`)

10 s `sample` of the BBP worker child after 4 s warmup, excluding idle
`__read_nocancel` waits on the Rust parent pipe:

| Function (self samples / % active BBP CPU) | Base `da4742395` (4,124 active) | `c258b671b` (4,058 active) | Head `b8a6a3838` (4,094 active) |
| --- | ---: | ---: | ---: |
| `source_dispatch` | 1,298 (31.5%) | 1,232 (30.4%) | **1,255 (30.7%)** |
| `source_enter_closure` | 141 (3.4%) | 44 (1.1%) | **30 (0.7%, −78.7%)** |
| `source_invoke_direct` / `source_invoke` | 131 (3.2%) | 95 (2.3%) | **91 (2.2%, −30.5%)** |
| `source_dispatch_cold` | — | 186 (4.6%) | **163 (4.0%)** |
| `source_invoke_fragment` | 145 (3.5%) | 190 (4.7%) | 179 (4.4%) |

## Matched `PGO=on` release benchmarks (`da4742395` vs `b8a6a3838`)

### Compiler workloads (balanced interleaved pairs, `BBP_JIT=on`, byte-identical SHA-256)

| Workload | Jobs | Base wall (CPU / `engine-ms`) | Head wall (CPU / `engine-ms`) | Wall delta | Tree RSS (base → head) | SHA-256 prefix |
| --- | ---: | --- | --- | ---: | --- | --- |
| Penpot `app.render` (`none`, 3 pairs) | 1 | 2,909.2 ms (2.92 s / 1,671.4 ms) | **2,836.8 ms** (2.85 s / **1,619.3 ms**) | **−2.49%** (`eng −3.1%`) | 270.2 → 266.8 MB | `1bcfa3c4eb59` |
| Penpot `app.render` (`none`, 3 pairs) | 4 | 1,583.2 ms (3.43 s / 880.8 ms) | **1,575.5 ms** (3.41 s / 908.5 ms) | **−0.49%** | 343.7 → 341.3 MB | `1bcfa3c4eb59` |
| Penpot `app.main` (`none`, 3 pairs timed) | 1 | 19,931.0 ms (20.15 s / 14,642.4 ms) | 19,986.3 ms (20.21 s / 14,727.8 ms) | +0.28% | 521.9 → 512.9 MB | `957807f61715`* |
| Penpot `app.main` (`none`, 3 pairs `--stats`) | 1 | 22,074.0 ms (— / 16,101.3 ms) | **21,408.7 ms** (— / **15,788.1 ms**) | **−3.01%** (`eng −1.95%`, 3/3 faster) | — | `957807f61715`* |
| Penpot `app.main` (`none`, 2 pairs) | 4 | 12,650.8 ms (24.58 s / 8,491.0 ms) | **12,410.6 ms** (23.88 s / **8,322.7 ms**) | **−1.90%** (`eng −2.0%`) | 631.0 → 647.8 MB | `957807f61715`* |
| Penpot `app.main` (`adv`, 2 pairs) | 1 | 22,524.4 ms (22.70 s / 15,839.6 ms) | **21,173.8 ms** (21.37 s / **15,157.3 ms**) | **−6.00%** (`eng −4.3%`) | 625.3 → 619.7 MB | `80c5ce161225`* |
| Malli `compile` (3 pairs) | 1 | 196.4 ms (0.18 s / 97.6 ms) | **193.7 ms** (0.18 s / **95.9 ms**) | **−1.38%** | 72.0 → 72.2 MB | `3f0cf33335ea` |
| Malli `compile` (3 pairs) | 4 | 152.1 ms (0.21 s / 7.3 ms) | **147.8 ms** (0.20 s / 7.9 ms) | **−2.79%** | 99.7 → 100.6 MB | `3f0cf33335ea` |
| Malli `runtime` (3 pairs) | 1 | 129.8 ms (0.12 s / 24.5 ms) | **129.4 ms** (0.12 s / **22.6 ms**) | **−0.35%** (`eng −7.8%`) | 65.1 → 64.8 MB | `e0f104531ccc` |
| HoneySQL `compile` (3 pairs) | 1 | 95.0 ms (0.08 s / 41.8 ms) | **94.2 ms** (0.08 s / **39.2 ms**) | **−0.75%** (`eng −6.2%`) | 50.3 → 49.8 MB | `78eff5b20156` |
| HoneySQL `compile` (3 pairs) | 4 | 83.5 ms (0.10 s / 37.4 ms) | **82.3 ms** (0.10 s / 38.4 ms) | **−1.43%** | 75.2 → 77.0 MB | `78eff5b20156` |
| HoneySQL `runtime` (3 pairs) | 1 | 83.9 ms (0.07 s / 11.6 ms) | 84.0 ms (0.07 s / **11.2 ms**) | +0.11% | 49.6 → 49.5 MB | `7c7c2b26a80d` |
| `generated-200k` (3 pairs) | 1 | 5,442.5 ms (5.42 s) | **5,283.0 ms** (5.22 s) | **−2.93%** | 618.6 → 634.9 MB | `f0d2e37e686e` |
| `generated-200k` (3 pairs) | 4 | 2,662.8 ms (7.47 s) | **2,604.7 ms** (7.32 s) | **−2.18%** | 759.7 → 760.6 MB | `f0d2e37e686e` |

\* Penpot `app.main` embeds its staged path; base and head compiled in the same
staged directory produced byte-identical SHA-256 on every run and passed
`node --check`.

### Eval benchmarks (`compare-eval.bb`, 5 balanced pairs, exact answers)

- **`BBP_JIT=on` (27 cases, peak-sum RSS 25.6–27.7 MB equal/lower)**:
  - `large-mapv`: **65.24 → 58.07 ms (−11.0%)**
  - `mapv`: **20.42 → 19.19 ms (−6.1%)**
  - `filter`: 15.13 → 14.72 ms (−2.7%), `large-fib`: 15.86 → 15.46 ms (−2.5%),
    `jit-sum`: 19.88 → 19.45 ms (−2.2%); all remaining short/JIT-dominated
    cases within ±3.7% (±0.4–0.9 ms).
- **`BBP_JIT=off` (pure interpreter, 9 loop/collection cases)**:
  - `large-transduce`: **134.00 → 110.86 ms (−17.3%)**
  - `large-mapv`: **78.70 → 65.22 ms (−17.1%)**
  - `range`: **39.20 → 35.57 ms (−9.3%)**
  - `large-assoc`: **22.72 → 21.36 ms (−6.0%)** (recovered from +33.0%
    regression in `c258b671b`)
  - `large-atom`: **20.85 → 19.71 ms (−5.5%)**, `mapv`: **21.52 → 20.51 ms
    (−4.7%)**, `large-map-lookup`: **21.90 → 21.38 ms (−2.4%)**, `large-fib`:
    15.07 → 15.25 ms (+1.2%), `large-map`: 24.18 → 25.14 ms (+4.0%).

## Verification

- `goose format --check` on all 10 changed `.goose` files: **pass**.
- `bb crates/big-boy-pants-js/scripts/regenerate.bb --check`: **pass**.
- `goose check --stacks crates/big-boy-pants-js/src/compiler_session.goose`:
  **pass** (156 main stacks, 136 `run_worker`, 44 `source::dispatch`).
- `bb crates/big-boy-pants-js/scripts/conformance.bb --jobs 8`: **501/501 cases,
  0 functional diffs vs `da4742395`** (`298 pass, 76 fail, 25 unsupported,
  68 disagreement, 34 excluded`).
- BBP suites (`source_tests`, `packed_code_tests`, `node_layout_tests`,
  `bitmap_array_tests`, `tests.goose`, `execute.goose` + `jit.bb` + corpus,
  `inspect.goose`, `macro_tests`, `artifact_tests`, `scheduler_tests`,
  `effects_tests`): **all pass**; `bridge_tests:220`, `serial_tests:3297`,
  `snapshot_tests:3204` fail identically on `da4742395`.
- `cargo test --locked --lib`: 614 passed, 6 failed, 128 ignored (all 6
  failures reproduce identically on `da4742395`).
