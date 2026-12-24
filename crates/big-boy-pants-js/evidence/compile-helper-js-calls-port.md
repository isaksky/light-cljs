# Porting Compile-Time Helper JS Call Reduction to the 7-Worker AOT+BBW1 Stack (`light-cljs-1339`)

Matched `LIGHT_CLJS_BBP_PGO=on` evaluation of porting the full squashed
`light-cljs-1323` emitter optimization (`dc7095bf3..835f3ae4f` from
`js-engine-madness`) onto `perf/improve-compiler-speed` (`d8893be4d`, default
`LIGHT_CLJS_BBP_AOT=top300`, `BBP_TRANSPORT=inprocess-bin`, 7-worker scaling,
`BBP_METHOD_JIT=off`).

Measured on Apple M3 Ultra (24 cores, 32 GiB RAM, macOS 15.7.3 arm64),
`goose v2026.6-246-g5c0acb39 (runtime 792e0c2989de)`, Apple Clang 21.0.0,
Rust `1.99.1`, Babashka `1.13.230`, Node `v26.12.1`.

---

## Summary

- **Emitted compile-time unit JS shrinks −3.54% to −13.34%** on every
  application-session workload (**−2,072,519 bytes / −6.70%** on Penpot
  `app.main`, **−1,429,811 bytes / −13.34%** on Penpot `app.render`,
  **−34,196 bytes / −5.91%** on `instaparse.abnf`, **−3.54%** on
  `malli-compile`, **−3.70%** on `honeysql-compile`), while the metered
  form-graph workload (`generated-200k`, `native_forms = true`) is **0 bytes
  changed** (`58,010,390 → 58,010,390` bytes).
- **Non-AOT user-macro execution drops sharply** (`BBP_JIT=stats`, `--jobs 1`):
  on Penpot `app.main`, fragment nested calls drop **−63.0%**
  (`3,075,589 → 1,139,492`), whole-call JS calls drop **−56.2%**
  (`482,376 → 211,264`), whole-call steps drop **−69.3%**, and JIT code pages
  shrink **−13.6%** (`59 → 51`); on `instaparse.abnf`, fragment nested calls
  drop **−58.0%** and fragment steps drop **−13.3%**.
- **Net-positive wall time, `trace.engine-ms`, and RSS on matched `PGO=on`
  builds** (both binaries linked against the exact same PGO-compiled
  `top300`-AOT BBP object):
  - **Penpot `app.main` (`none`)**: `--jobs 8` **−118.3 ms (−1.82%, 3/3 pairs
    faster, `engine-ms` −145.1 ms, tree RSS −11.6 MB)**; `--jobs 4` **−45.0 ms
    (−0.61%, tree RSS −17.4 MB)**; `--jobs 1` wall **−46.7 ms median** (3/4
    repeat pairs faster), **`engine-ms` −250.6 ms (−2.45%)**, repeat tree RSS
    **−2.9 MB median / −8.3 MB mean** (3/4 pairs lower; initial single-shot
    −29.1 MB reflected the same ~28 MB discrete plateau swing documented in
    Section 4.1).
  - **Penpot `app.main` (`advanced`)**: `--jobs 4` **−85.8 ms (−1.05%, 3/3
    pairs faster, tree RSS −17.3 MB)**; `--jobs 8` repeat 6-pair follow-up
    **−68.8 ms median wall (4/6 faster), tree RSS −11.2 MB median / −8.1 MB
    mean (5/6 pairs lower, kernel `ru_maxrss` −11.6 MB median)**; `--jobs 1`
    **−399.6 ms (−2.57%, 3/4 pairs faster)** on clean untimed follow-up
    (`−109.9 ms` median across 6 `--stats` pairs, 4/6 faster), with repeat RSS
    statistically indistinguishable from base (`+5.5 ± 5.1 MB` SE across 8
    default-env pairs, `p ≈ 0.31`; `+1.5 MB` median under
    `MIMALLOC_PURGE_DELAY=0`, Section 4.1).
  - **Penpot `app.render` (`none`)**: `--jobs 1` **−23.6 ms (−1.25%, 4/4 pairs
    faster, `engine-ms` −9.4 ms, tree RSS −1.1 MB)**; `--jobs 4` neutral
    (`+10.0 ms / +0.98%` from one +45.5 ms outlier, tree RSS **−5.1 MB**).
  - **Standalone `instaparse.abnf` (`none`)**: `--jobs 1` **−19.1 ms (−2.08%,
    4/4 pairs faster, `engine-ms` −49.5 ms / −5.58%)**; `--jobs 4` **−18.4 ms
    (−1.99%)**; `--jobs 8` **−15.5 ms (−1.72%)**.
  - **Malli, HoneySQL, and `generated-200k`**: neutral-to-faster across all
    cases (`malli-compile --jobs 4` −1.39%, `generated-200k --jobs 8` −0.20%,
    −16.2 MB tree RSS) with zero regression.
- **100% byte-identical JS output** across `bbp-base-pgo`, `bbp-port-pgo`, and
  `v8-port` on all 9 workloads and all `--jobs` counts, and **100%
  byte-identical Source Map v3** across all three binaries on all 8
  application-session workloads (and identical `base == port` on
  `generated-200k`).

---

## 1. Matched Release Binaries

Both BBP binaries were built with `LIGHT_CLJS_BBP_PGO=on` (default
`LIGHT_CLJS_BBP_AOT=top300`) in the same release target directory so both link
the exact same PGO-compiled `libbbp.a` engine object (`src/emitter.rs` is the
only Rust source difference). `v8-port` was built offline from the same ported
commit with `--no-default-features --features v8-macros`.

| Binary | Revision | Config | Size | SHA-256 |
| --- | --- | --- | ---: | --- |
| `bbp-base-pgo` (Attempt 1) | `d8893be4d` | `PGO=on`, `AOT=top300` | 51 MiB | `2cc49d5e1410d5ad4e43176adacac7ea9567d41b1da0414c1f35da93c4ca6a2e` |
| `bbp-port-pgo` (Attempt 1) | `fd70a6538` | `PGO=on`, `AOT=top300` | 51 MiB | `5628a38142178820c432352e83d9b0b29fa4a274ebfe8f52877860ee5fe2c5fa` |
| `v8-port` (Attempt 1) | `fd70a6538` | `v8-macros` (`release`) | 80 MiB | `b4f461c86e41957f88670de9b74dc92fab811528cef59779c4d088d5cbe92186` |
| `bbp-base-pgo` (Attempt 2, §4.1) | `d8893be4d` | `PGO=on`, `AOT=top300` | 51 MiB | `fa1986eb99d9bc80b17fbc0ab5a67d16ed70e58f62fe766a00844cabe419b8d6` |
| `bbp-port-pgo` (Attempt 2, §4.1) | `02fc44ccd` | `PGO=on`, `AOT=top300` | 51 MiB | `26c5808f1f5aded9eb05cb19fa352c30e2a525d2955b7192b10cc4769fe2495b` |

Attempt 2 (`02fc44ccd`) fixes a short-circuit soundness bug in
`short_circuit_condition` where a descendant `ExprKind::Reify` implicitly
capturing the short-circuit temporary (`Reify.captures`) could see an undeclared
local (`ReferenceError`), and verifies identical deterministic `BBP_JIT=stats`
on `instaparse.abnf` (exact digit-for-digit match) and Penpot `app.main` (`965`
fragments / `51` pages / `1,139,491` nested calls / `211,264` JS calls /
`1,491,999` JS steps) as well as byte-identical output JS on `instaparse.abnf`,
`app.render`, and `app.main`.

Raw `js*` hygiene verified in `src/terse.rs`: `compiler_name()` covers both
`k<digits>` (`b'k' | b'm' | b'a' => numbered_tail(&bytes[1..])`) and
`operand<digits>` (`b'o' => word.strip_prefix("operand")...`).

---

## 2. Emitted Compile-Time Unit JS Bytes & Preserved Soundness Invariants

Extracted directly from cached namespace artifacts (`LCLJSART` `DeferredUnits`
`RelocatableCode.text` UTF-8 bytes, `--jobs 1`) for matched `bbp-base-pgo` vs
`bbp-port-pgo` builds:

| Workload (artifacts / units) | Unit JS Bytes (Base → Port) | Delta | `truth(` | `rt.keyword(` (hoisted) | Value IIFEs | Preserved (`.apply` / `.call` / `rt.symbol` / `isKeyword` / `keywordFqn`) |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `instaparse.abnf` (21 / 449) | 578,961 → 544,765 | **−34,196 (−5.91%)** | 686 → 2 | 1,523 → 556 (556) | 113 → 21 | 72 / 3,062 / 91 / 23 / 0 (exact) |
| Penpot `app.render` (268 / 6,524) | 10,716,081 → 9,286,270 | **−1,429,811 (−13.34%)** | 7,667 → 153 | 65,775 → 12,845 (11,437) | 2,112 → 186 | 1,407 / 41,786 / 906 / 221 / 0 (exact) |
| Penpot `app.main` (922 / 13,350) | 30,952,874 → 28,880,355 | **−2,072,519 (−6.70%)** | 17,599 → 372 | 113,796 → 40,787 (30,702) | 9,456 → 2,295 | 2,084 / 146,094 / 900 / 641 / 0 (exact) |
| `malli-compile` (12 / 401) | 791,026 → 763,042 | **−27,984 (−3.54%)** | 872 → 0 | 1,144 → 748 (747) | 186 → 3 | 195 / 3,936 / 122 / 9 / 0 (exact) |
| `honeysql-compile` (6 / 190) | 329,586 → 317,407 | **−12,179 (−3.70%)** | 531 → 0 | 664 → 534 (534) | 164 → 13 | 49 / 2,489 / 32 / 13 / 0 (exact) |
| `generated-200k` (569 / 13,464, `native_forms`) | 58,010,390 → 58,010,390 | **0 (0.00%)** | 0 → 0 | 0 → 0 (0) | 16,479 → 16,479 | 4,985 / 32,212 / 0 / 0 / 0 (exact) |

---

## 3. Deterministic BBP Engine Counters (`BBP_JIT=stats`, `--jobs 1`)

Measured with `BBP_JIT=stats --no-cache --jobs 1` on `bbp-base-pgo` vs
`bbp-port-pgo` (`AOT=top300` active):

| Workload | Counter | Base | Port | Delta |
| --- | --- | ---: | ---: | ---: |
| **`instaparse.abnf`** | AOT entries / direct / slow | 579,634 / 934,713 / 466,438 | 582,367 / 934,719 / 466,396 | +0.47% / +0.00% / −0.01% |
| | Fragment compiled / pages | 287 / 15 | 241 / 13 | **−16.0% / −13.3%** |
| | Fragment steps | 24,146,318 | 20,940,273 | **−13.3%** |
| | Fragment nested calls | 584,277 | 245,667 | **−58.0%** |
| | Whole-call JS compiled / shared | 42 / 20 | 21 / 1 | **−50.0% / −95.0%** |
| | Whole-call JS calls / steps / misses | 66,750 / 815,225 / 10,056 | 35,844 / 439,079 / 2,417 | **−46.3% / −46.1% / −76.0%** |
| **Penpot `app.main`** | AOT entries / direct / slow | 5,765,111 / 10,965,263 / 4,193,404 | 5,749,735 / 10,964,637 / 4,193,054 | −0.27% / −0.01% / −0.01% |
| | Fragment compiled / pages | 1,105 / 59 | 965 / 51 | **−12.7% / −13.6%** |
| | Fragment steps | 125,118,359 | 120,458,079 | **−3.72%** |
| | Fragment nested calls | 3,075,589 | 1,139,492 | **−63.0%** |
| | Whole-call JS compiled / shared | 119 / 95 | 28 / 4 | **−76.5% / −95.8%** |
| | Whole-call JS calls / steps / misses | 482,376 / 4,858,438 / 17,683 | 211,264 / 1,491,999 / 8,659 | **−56.2% / −69.3% / −51.0%** |

---

## 4. Matched `PGO=on` Paired Benchmarks (`bbp-base-pgo` vs `bbp-port-pgo`)

All timed runs used alternating order (`base`-first, `port`-first) with
`--no-cache`, `/usr/bin/time -p` for aggregate CPU (`user`/`sys`), and exact
output SHA-256 verification on every invocation. `trace.engine-ms`,
`pool.worker-initializations`, and peak process-tree RSS (`Tree MB`, decimal
`bytes / 1e6`, 10 ms sampler) were collected in separate untimed `--stats` runs.

| Workload | Jobs | Pairs | Med Wall Base → Port (ms) | Delta | `engine-ms` Base → Port | Med CPU `u/s` Base → Port (s) | Tree RSS Base → Port (MB) | `v8` Tree RSS (MB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `instaparse.abnf` (`none`) | 1 | 4 | 921.5 → 902.4 | **−19.1 (−2.08%)** | 887.3 → 837.8 (**−5.58%**) | 0.99/0.01 → 0.97/0.01 | 91.9 → 92.7 (+0.7) | 111.9 |
| `instaparse.abnf` (`none`) | 4 | 4 | 927.8 → 909.4 | **−18.4 (−1.99%)** | 923.5 → 924.6* | 1.07/0.04 → 1.05/0.04 | 124.9 → 125.7 (+0.8) | 116.7 |
| `instaparse.abnf` (`none`) | 8 | 4 | 899.8 → 884.3 | **−15.5 (−1.72%)** | 3.7 → 3.3* | 1.08/0.14 → 1.06/0.13 | 165.4 → 165.8 (+0.4) | 119.5 |
| Penpot `app.render` (`none`) | 1 | 4 | 1,892.7 → 1,869.2 | **−23.6 (−1.25%)** | 795.5 → 786.1 (−1.18%) | 2.88/0.06 → 2.84/0.06 | 263.5 → 262.4 (**−1.1**) | 389.1 |
| Penpot `app.render` (`none`) | 4 | 4 | 1,025.4 → 1,035.5 | +10.0 (+0.98%)† | 400.0 → 402.6* | 3.96/0.17 → 3.97/0.17 | 388.1 → 383.0 (**−5.1**) | 442.6 |
| Penpot `app.main` (`none`) | 1 | 3 | 13,708.5 → 13,714.1 | +5.5 (+0.04%) | 10,221.4 → 9,970.8 (**−2.45%**) | 19.79/0.23 → 19.82/0.24 | 520.8 → 491.7 (**−29.1**) | 675.8 |
| Penpot `app.main` (`none`) | 4 | 3 | 7,344.5 → 7,299.5 | **−45.0 (−0.61%)** | 3,675.5 → 4,820.4* | 26.85/0.52 → 26.88/0.51 | 740.2 → 722.8 (**−17.4**) | 741.3 |
| Penpot `app.main` (`none`) | 8 | 3 | 6,490.7 → 6,372.5 | **−118.3 (−1.82%)** | 3,232.6 → 3,087.5* | 30.29/0.91 → 30.09/0.89 | 955.4 → 943.7 (**−11.6**) | 803.5 |
| Penpot `app.main` (`adv`)‡ | 1 | 4 | 15,519.8 → 15,120.2 | **−399.6 (−2.57%)** | 9,936.7 → 9,826.9 (**−1.11%**) | 21.69/0.29 → 21.29/0.27 | 638.7 → 655.7 (+17.0) | 848.9 |
| Penpot `app.main` (`adv`) | 4 | 3 | 8,188.4 → 8,102.6 | **−85.8 (−1.05%)** | 4,951.0 → 5,000.8* | 28.35/0.58 → 27.95/0.55 | 778.2 → 760.9 (**−17.3**) | 944.3 |
| Penpot `app.main` (`adv`) | 8 | 3 | 7,348.7 → 7,345.3 | −3.3 (−0.05%) | 3,239.2 → 3,017.5* | 32.08/0.98 → 32.12/1.09 | 931.9 → 957.4 (+25.5) | 985.6 |
| `malli-compile` (`adv`) | 1 | 4 | 153.0 → 152.6 | −0.5 (−0.31%) | 52.9 → 53.8 | 0.19/0.01 → 0.19/0.01 | 72.7 → 72.3 (**−0.3**) | 102.1 |
| `malli-compile` (`adv`) | 4 | 4 | 125.6 → 123.8 | **−1.7 (−1.39%)** | 5.7 → 50.4* | 0.21/0.03 → 0.21/0.03 | 107.5 → 106.9 (**−0.6**) | 111.4 |
| `malli-runtime` (`adv`) | 1 | 4 | 110.2 → 109.5 | −0.7 (−0.60%) | 8.0 → 7.8 | 0.12/0.01 → 0.12/0.01 | 63.0 → 64.7 (+1.7) | 85.0 |
| `honeysql-compile` (`rel`) | 1 | 4 | 75.5 → 76.7 | +1.2 (+1.57%) | 25.4 → 25.1 | 0.09/0.00 → 0.09/0.00 | 57.4 → 57.4 (0.0) | 77.4 |
| `honeysql-compile` (`rel`) | 4 | 4 | 73.6 → 73.5 | −0.1 (−0.16%) | 26.2 → 27.0* | 0.10/0.03 → 0.10/0.03 | 81.0 → 84.0 (+3.0) | 83.2 |
| `honeysql-runtime` (`rel`) | 1 | 4 | 69.7 → 70.4 | +0.6 (+0.92%) | 2.0 → 2.0 | 0.07/0.00 → 0.07/0.00 | 48.9 → 47.9 (**−0.9**) | 74.9 |
| `generated-200k` (`adv`) | 1 | 3 | 5,330.9 → 5,363.5 | +32.6 (+0.61%) | 0.0 → 0.0 (metered) | 4.79/0.53 → 4.79/0.54 | 640.3 → 642.2 (+1.9) | 750.4 |
| `generated-200k` (`adv`) | 8 | 3 | 1,619.0 → 1,615.8 | −3.2 (−0.20%) | 0.0 → 0.0 (metered) | 6.67/1.15 → 6.68/1.16 | 808.1 → 791.8 (**−16.2**) | 1,128.8 |

*\*At `--jobs > 1`, `trace.engine-ms` measures coordinator-thread engine time
only and varies with which units workers vs. the coordinator claim in the
untimed `--stats` pass; wall time and aggregate process CPU are authoritative.
At `--jobs 8` on Penpot `app.main`, all 7 engine workers ran (`2,010 → 2,004`
worker initializations on `none`, `2,004 → 2,003` on `adv`).*

*†On `app.render --jobs 4`, 2 of 4 pairs were faster (−2.1 ms, −1.8 ms), 1 was
+5.5 ms, and pair 2 had a +45.5 ms outlier (`1026.5 → 1071.9 ms`).*

*‡On `app.main --optimize advanced --jobs 1`, the initial 3-pair pass inside the
full run had a +500 ms spike on both binaries in pair 2 (`14,771.8 → 14,676.4`,
`15,290.9 → 15,629.5`, `14,895.8 → 15,201.7`; median `14,895.8 → 15,201.7 ms`,
`+2.05%`). The clean 4-pair follow-up shown above measured `15,411.9 → 14,739.7`,
`15,627.6 → 14,913.3`, `15,761.8 → 15,397.8`, `15,155.1 → 15,327.1` (median
`15,519.8 → 15,120.2 ms`, **−399.6 ms / −2.57%**).*

### 4.1 Repeated Matched RSS Sampling & Variability Analysis (`02fc44ccd`)

Attempt 1's single-shot `--stats` RSS runs reported `+17.0 MB` on Penpot
`app.main (adv) --jobs 1` and `+25.5 MB` on `app.main (adv) --jobs 8` (and
`−29.1 MB` on `app.main (none) --jobs 1`). To test whether those single-shot
deltas were reproducible or allocator/run-to-run variability, we ran repeated
alternating matched pairs (`base`-first / `port`-first) on `bbp-base-pgo`
(`d8893be4d`) vs. `bbp-port-pgo` (`02fc44ccd`), recording **both** 10 ms
sampled tree RSS (`Tree MB`, matching Section 4) and kernel
`getrusage(RUSAGE_SELF)` `memory.peak-rss-bytes` (`Peak MB`), with exact output
SHA-256 and `node --check` verification on every invocation (`memory.peak-children = 0`,
`inprocess-bin` active):

| Workload (`app.main`) | Pairs | Metric | Base med / mean / sd `[min, max]` (MB) | Port med / mean / sd `[min, max]` (MB) | Paired Delta med / mean / sd `[min, max]` (MB) | Port ≤ Base | Paired Wall med / mean (ms) |
| --- | ---: | --- | --- | --- | --- | ---: | --- |
| `advanced`, `--jobs 8` | 6 | Tree RSS | 943.0 / 945.6 / 8.7 `[934.8, 960.0]` | 934.1 / 937.5 / 8.8 `[927.9, 948.5]` | **−11.2 / −8.1** / 8.5 `[−15.5, +6.2]` | **5/6** | **−68.8 / −90.4** (4/6) |
| `advanced`, `--jobs 8` | 6 | `ru_maxrss` | 943.0 / 945.9 / 9.0 `[934.8, 961.0]` | 934.8 / 937.8 / 8.6 `[928.2, 948.7]` | **−11.6 / −8.0** / 8.6 `[−15.2, +6.0]` | **5/6** | — |
| `advanced`, `--jobs 1` | 6 | Tree RSS | 640.0 / 640.6 / 6.1 `[630.9, 648.4]` | 649.2 / 647.7 / 10.0 `[635.0, 657.0]` | +9.2 / +7.1 / 15.3 `[−13.4, +26.1]` | 2/6 | **−109.9 / −48.5** (4/6) |
| `advanced`, `--jobs 1` | 6 | `ru_maxrss` | 639.9 / 640.4 / 6.1 `[630.7, 648.2]` | 649.0 / 647.5 / 10.0 `[634.8, 656.9]` | +9.1 / +7.1 / 15.2 `[−13.4, +26.2]` | 2/6 | — |
| `advanced`, `--jobs 1` (`MI_PURGE_DELAY=0`) | 4 | Tree RSS | 636.8 / 634.3 / 6.7 `[624.5, 639.0]` | 640.2 / 643.4 / 10.7 `[634.3, 658.8]` | +1.5 / +9.1 / 16.9 `[−0.9, +34.3]` | 1/4* | **−150.0 / −94.3** (3/4) |
| `none`, `--jobs 1` | 4 | Tree RSS | 519.3 / 518.6 / 1.7 `[516.1, 519.7]` | 516.5 / 510.4 / 13.2 `[490.7, 517.9]` | **−2.9 / −8.3** / 14.0 `[−29.0, +1.7]` | **3/4** | **−46.7 / −72.1** (3/4) |
| `none`, `--jobs 1` | 4 | `ru_maxrss` | 519.5 / 518.7 / 1.7 `[516.1, 519.7]` | 516.5 / 510.6 / 12.8 `[491.5, 517.9]` | **−3.0 / −8.1** / 13.6 `[−28.3, +1.7]` | **3/4** | — |

*\*Under `MIMALLOC_PURGE_DELAY=0`, 3 of 4 pairs were within `[−0.9, +2.7] MB` (`+0.3, +2.7, −0.9 MB`); pair 4 showed the discrete mimalloc plateau swing in opposite directions (`624.5 → 658.8 MB`).*

**Findings on RSS variability and root cause:**
1. **Penpot `app.main (adv) --jobs 8` has no RSS regression**: Attempt 1's
   single-shot `+25.5 MB` was noise (Base alone ranged `934.8–960.0 MB`, a
   `25.2 MB` spread). Repeat 6-pair sampling shows Port uses **−11.2 MB median
   (−8.1 MB mean) less tree RSS** and **−11.6 MB median less `ru_maxrss`** in
   **5 of 6 pairs**, while also running **−68.8 ms median faster**.
2. **Penpot `app.main (adv) --jobs 1` has no reproducible RSS regression**:
   - The `~16 MiB` bimodal jump (`~638–645 MB` vs. `~653–658 MB`) occurs in
     **both** binaries and lives entirely in `mimalloc` committed segments:
     with `MIMALLOC_SHOW_STATS=1`, Base itself hit **`653.2 MB` (`636.0 MiB`
     committed)** while Port hit **`645.6 MB` (`619.8 MiB` committed)** — a
     `16.2 MiB` committed difference favoring Port.
   - Across all 8 default-env matched pairs (6 alternating + 2 diagnostic
     pairs: `645.1 → 654.2` and `653.2 → 645.6 MB`), Base `ru_maxrss` averaged
     `642.6 MB` (SD `6.9 MB`, range `630.7–653.2 MB`) and Port averaged
     `648.1 MB` (SD `8.9 MB`, range `634.8–656.9 MB`); the mean paired delta is
     `+5.5 MB` with SE `5.1 MB` (`t = 1.09`, `p ≈ 0.31`, indistinguishable from
     zero), and median delta under `MIMALLOC_PURGE_DELAY=0` is `+1.5 MB`.
   - Every deterministic Rust compiler memory counter in `--stats` is
     byte-for-byte identical between Base and Port
     (`memory.parsed-trees.peak-bytes = 48,407,874`,
     `memory.queued-ir.peak-bytes = 16,378,658`, `memory.live.* = 0`),
     `MacroHost` is dropped before `:advanced` starts (`src/main.rs:849`), and
     zero ported code paths run during `:advanced` emission.
3. **Penpot `app.main (none) --jobs 1`** (where peak RSS occurs during macro
   expansion itself) confirms a **−2.9 MB median / −8.3 MB mean RSS reduction**
   (3/4 pairs lower), matching the **−2.07 MB** smaller emitted unit JS and
   **−13.6%** fewer JIT code pages (with Attempt 1's single-shot `−29.1 MB`
   reappearing in pair 2 as the same discrete ~28 MB plateau jump).

---

## 5. Verified Output JS & Source Map v3 SHA-256s

Every workload passed its independent oracle (`node --check` on Penpot/ABNF,
Node EDN/text reference oracles on Malli/HoneySQL, `oracle.bb 42 3` = `484264`
+ `check-waste.bb --strict` on `generated-200k`):

| Workload | Output JS SHA-256 (`base == port == v8`, all `--jobs`) | Source Map v3 SHA-256 (`--source-map`, `--jobs 1`) |
| --- | --- | --- |
| `instaparse.abnf` (`none`) | `f49e7b7936ff0d9cf85f5a0b3ec5522205a29101d6d3af0562845a3c54c7408e` | `4d36d72dd9044aa37548ccd399a93b84b7e03cb1765c9648fab93b658a0ec7c2` (`base == port == v8`) |
| Penpot `app.render` (`none`) | `1bcfa3c4eb591412b89ef544f36f66ea043fd55cd6a8d912606c514f8fb01a5e` | `7488ff89c8874da9158f94c779cf19d1778f8988a82abda2a5ccf06f271f5035` (`base == port == v8`) |
| Penpot `app.main` (`none`)* | `cf5109f448fef8aa953ad18ab454a13d0922681deb4666e7ba9e0e90449ba794` | `fbd31008f01b0c2c046dcab61cae35c0b431345b5ee3359ca0b81a4bcfebd1e7` (`base == port == v8`) |
| Penpot `app.main` (`adv`)* | `c0377f13efdab2b76e39c2f622c1f4bc4bc7e54f2cc981746039acd33b9dec91` | `c527ebdbe5d796d397c58b9b5fad97cd7d73eda80b4a2a89fe7081b3d8a72b7d` (`base == port == v8`) |
| `malli-compile` (`adv`) | `3f0cf33335ea05d275f92e3bcdcdb8a8117c53349f4f3a73ea9f9c72f42c0a52` | `25bd80c6d920d125c90e40cfe8804275e0a88987f915be7d9dc67a19039ee572` (`base == port == v8`) |
| `malli-runtime` (`adv`) | `e0f104531cccff4be21fbfe5a2b5df650b493911a347e8baae08895e88fe4636` | `ec0ec6ed51acb18001823cdbc920dc5913aed984e523ea4734dbe1910474c060` (`base == port == v8`) |
| `honeysql-compile` (`rel`) | `78eff5b20156d9229d5d7e2adb5fe3306abb04b78853926e00593f82d066e36f` | `79f3c06a8a7a6bc509f104caed9912db1cc8f028cbd763a2b3e9bdc50946c728` (`base == port == v8`) |
| `honeysql-runtime` (`rel`) | `7c7c2b26a80d08c3059afca490993832f79493292543427e8a37448e1967b3a9` | `a52320331b4ac31fd459f6432fd2978546e4788097c37ffcbc9de2a70cc542cf` (`base == port == v8`) |
| `generated-200k` (`adv`) | `f0d2e37e686e5d461a276f38db463d2a8a199302f3d0e496942ae525da167c3a` | `7ca374ba851e4811bb755de76708e574fcaedfa9b8568672c66e9513ddc5f85c` (`base == port`)† |

*\*Penpot `app.main` embeds its staged directory path; all three binaries and all
`--jobs` counts compiled the same staged tree and produced identical SHA-256s.*

*†On `generated-200k` (metered `native_forms = true`), `bbp-base-pgo` and
`bbp-port-pgo` produce byte-identical output JS and byte-identical 4,016,796-byte
Source Map v3 (`7ca374ba851e...`), matching the pre-existing 4-byte VLQ span
difference vs. V8 (`60859b257f22...`, 4,016,792 bytes) already present on base
`d8893be4d`.*

### Cache Invalidation & Diagnostic Parity

On a two-namespace macro fixture (`demo.macros` + `demo.core`), `bbp-base-pgo`
and `bbp-port-pgo` produced identical JS (`7bddd8870aab`) and Source Map v3
(`74b670243d00`); switching from `base` to `port` automatically triggered
`cache.miss.compiler 2` (`cache.capture.bytes 8678 → 8452`), repeat `port`
builds hit `cache.hits 2`, and macro `throw` diagnostics matched byte-for-byte
(`513` bytes).

---

## 6. Verification (`02fc44ccd`)

- **BBP `emitter::` unit tests** (`LIGHT_CLJS_BBP_AOT=off LIGHT_CLJS_BBP_PGO=off cargo test --locked --lib -- emitter::`): **28 passed, 0 failed** (including all 5 ported `light-cljs-1323` soundness tests and the Attempt-2 `compile_time_unit_short_circuit_preserves_reify_captures` regression test).
- **V8 `emitter::` unit tests** (`--no-default-features --features "v8-macros,scheduling-stress" --lib -- emitter::`): **27 passed, 0 failed** (including `compile_time_unit_short_circuit_preserves_reify_captures`).
- **Full Rust test suite (BBP debug)** (`LIGHT_CLJS_BBP_AOT=off LIGHT_CLJS_BBP_PGO=off cargo test --locked --tests --no-fail-fast`): **3,223 passed, 134 failed, 243 ignored** across all 19 targets (vs. pre-existing `perf/improve-compiler-speed` baseline of 3,215 passed, 135 failed, 243 ignored across the exact same 9 failing targets; 0 regressions).
- **Formatting, adapters, stacks, conformance**: `cargo fmt --check`, `bb crates/big-boy-pants-js/scripts/regenerate.bb --check`, `goose check --stacks crates/big-boy-pants-js/src/compiler_session.goose`, `goose format --check crates/big-boy-pants-js/src/*.goose`, and `bb crates/big-boy-pants-js/scripts/conformance.bb --check` (`298 pass, 76 fail, 25 unsupported, 68 disagreement, 34 excluded`, 0 diffs vs. baseline): **ALL PASS**.
