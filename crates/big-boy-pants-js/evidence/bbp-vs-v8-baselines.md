# BBP vs V8 Baselines and Fragment/Call JIT Audit (light-cljs-1313)

Matched release baselines for the `bbp-10x-speedup` investigation, measured from
commit `54b14379c` (`perf/improve-compiler-speed`, immediately after
`light-cljs-1312`) on Apple M3 Ultra (macOS arm64, `goose v2026.6-246-g5c0acb39`,
Apple Clang 21, Babashka, Node).

All compiler outputs were verified byte-identical across V8, BBP `PGO=on`, BBP
`PGO=off`, all JIT modes, and all `--jobs` counts (plus `node --check` on
Penpot, Node execution against expected outputs on Malli/HoneySQL, `oracle.bb` +
`check-waste.bb --strict` on `generated-200k`, and exact value checks on all 27
`compare-eval.bb` expressions).

See [unmetered-execution-contract.md](../docs/unmetered-execution-contract.md)
for the formal unmetered application execution contract and validation checklist.

## Matched Release Binaries (`54b14379c`)

| Build | Command | Binary size | Build wall (user/sys) | SHA-256 prefix |
| --- | --- | ---: | ---: | --- |
| **V8** | `cargo build --locked --release --no-default-features --features v8-macros --bin light-cljs` | 80 MB | 158.73 s (216.2u / 25.1s) | `09fa09ead4fa` |
| **BBP `PGO=off`** | `LIGHT_CLJS_BBP_PGO=off cargo build --locked --release --bin light-cljs` | 39 MB | 199.42 s (241.3u / 21.8s) | `eaf2abe97e0b` |
| **BBP `PGO=on`** | `LIGHT_CLJS_BBP_PGO=on cargo build --locked --release --bin light-cljs` | 40 MB | 253.65 s (296.4u / 24.2s) | `6c1b17d52d9c` |

## Executive Summary

1. **Where BBP stands vs V8 (`PGO=on`, default `BBP_JIT=on`)**:
   - **BBP already beats V8** on **25 of 27 `compare-eval.bb` workloads**
     (14–22× faster on the 6 numeric `--jit` loops), **all HoneySQL builds**
     (`0.78–0.86×` wall), **Malli runtime & `malli-compile --jobs 4`**
     (`0.92–0.96×`), and **`generated-200k`** (`0.96–0.97×`, form-graph path),
     while using **14–35% less peak process-tree RSS across every workload**.
   - **Where BBP trails V8** is sustained JavaScript macro execution on large
     application builds: on Penpot `app.main` (`--jobs 1`), BBP `trace.engine-ms`
     is **3.55–3.85× slower** than V8 (`14.3–15.5 s` vs `4.0 s`), making total
     wall time **2.03–2.13× slower** (`19.2–20.9 s` vs `9.5–10.2 s`). At
     `--jobs 4`, BBP scales much better than V8 (`1.63×` vs `1.05×`, spawning
     `pool.engine-workers 1` vs V8's `0`), narrowing the wall gap to **1.35–1.38×**.
2. **PGO impact (`LIGHT_CLJS_BBP_PGO=on` vs `off`)**:
   - On Penpot `app.main` (`--jobs 1`, tightly paired 4-round median), `PGO=on`
     cuts `trace.engine-ms` by **−9.6%** (`15.83 s → 14.32 s`, −1.51 s) and wall
     time by **−7.4%** (`20.75 s → 19.22 s`), and by **~5–11%** at `--jobs 4`
     and under `--optimize advanced`.
   - On Penpot `app.render`, `PGO=on` cuts `trace.engine-ms` by **−4.7% to −6.4%**.
   - On interpreter-bound eval (`jit=off`), `PGO=on` speeds up `large-transduce`
     by **14.5%** (`159.8 → 136.6 ms`) and `large-mapv` by **9.4%** (`89.3 → 80.9 ms`),
     while leaving the untrained portable `numeric_loop.goose` path slightly slower
     under `BBP_JIT=off`.
3. **Fragment & Call JIT audit verdict (do NOT disable globally)**:
   - On **large compiler builds** (`Penpot app.main`), both `BBP_JIT_FRAGMENTS`
     and `BBP_JIT_CALLS` are **modestly net-positive under BOTH `PGO=on` and
     `PGO=off`** once measured in tightly paired rounds on `54b14379c`:
     - Under `PGO=on`: turning fragments off slows `trace.engine-ms` by **+2.67%**
       (`14.32 → 14.70 s`), turning calls off slows it by **+3.68%**
       (`14.85 s`), and `BBP_JIT=off` slows it by **+3.74%** (`14.85 s`), while
       saving **2.7 MB** child RSS (`86.0 → 83.3 MB`).
     - Under `PGO=off`: turning fragments off slows `trace.engine-ms` by **+4.38%**
       (`15.83 → 16.53 s`), and `BBP_JIT=off` slows it by **+4.07%** (`16.48 s`).
     - Earlier unpaired observations on `d87823b46` (`23.21 s` vs `22.28 s`)
       reflected a combination of pre-P1 codegen bloat and ~3–5% single-run
       system variance on `app.main`.
   - On **short/medium compiler builds** (`Penpot app.render`, `malli-compile`),
     fragments are **net-negative** (**−4.8% engine time** on `app.render`
     `PGO=on` when disabled, **−3.0%** `PGO=off`; **−7.6%** on `malli-compile`)
     because compiling 509 fragments (919 rejected, 19 RX pages) only amortizes
     over 1.29M hits (2,538 hits/fragment, 18.2% miss rate), compared to 22.8M
     hits (17,827 hits/fragment, 13.7% miss rate) on `app.main`.
   - On **eval workloads** (`compare-eval.bb`), all three tiers are **large wins**:
     - Numeric loop JIT (`BBP_JIT`): **8–14×** speedup on `jit-*` loops (0 hits
       on every compiler build).
     - Whole-call JIT (`BBP_JIT_CALLS`): **1.87×** speedup on `large-transduce`
       (`137.2 → 73.4 ms`).
     - Fragment JIT (`BBP_JIT_FRAGMENTS`): additional **1.74×** on
       `large-transduce` (`73.4 → 42.3 ms`, 54.9 steps/hit, 2 misses), **1.49×**
       on `range` (`38.1 → 25.5 ms`, 34.0 steps/hit, 2 misses), and **1.21×** on
       `large-mapv` (`81.3 → 67.2 ms`).
   - **Conclusion**: Disabling or gating fragments/calls is **not** an immediate
     win on large compiler builds (`app.main`) and would severely regress
     `compare-eval.bb`. However, on real compiler workloads their ceiling is tiny
     (**+2.7–4.4%** engine speed, capped at 1,280 read-only fragments averaging
     16.1 steps/hit with 3.6M misses). Keep them intact for now and retire/replace
     them once the faster interpreter and whole-function ARM64 Method JIT
     supersede them.

## Verified Output SHA-256s

Every configuration (`v8`, `pgo-on/*`, `pgo-off/*`) and every `--jobs` count
produced byte-identical output for each workload:

| Workload | Namespaces | Macro calls | Output SHA-256 |
| --- | ---: | ---: | --- |
| Penpot `app.render` (`--optimize none`) | 268 | 27,068 | `1bcfa3c4eb591412b89ef544f36f66ea043fd55cd6a8d912606c514f8fb01a5e` |
| Penpot `app.main` (`--optimize none`) | 922 | 94,005 | `8ca0f1830aea1a88a3fa586a6ec305d2559a5611e700e57e3aa38770c267a0f1` |
| Penpot `app.main` (`--optimize advanced`) | 922 | 93,540 | `adf50f720b0a684977ee0a390aa57a3a2be06695a6e25fe8d266637ae846dc07` |
| `malli-compile` (`--optimize advanced`) | 12 | 2,840 | `3f0cf33335ea05d275f92e3bcdcdb8a8117c53349f4f3a73ea9f9c72f42c0a52` |
| `malli-runtime` (`--optimize advanced`) | 12 | 2,834 | `e0f104531cccff4be21fbfe5a2b5df650b493911a347e8baae08895e88fe4636` |
| `honeysql-compile` (`release`) | 6 | 1,026 | `78eff5b20156d9229d5d7e2adb5fe3306abb04b78853926e00593f82d066e36f` |
| `honeysql-runtime` (`release`) | 5 | 1,026 | `7c7c2b26a80d08c3059afca490993832f79493292543427e8a37448e1967b3a9` |
| `generated-200k` (`--optimize advanced`) | 569 | 94,590 | `f0d2e37e686e5d461a276f38db463d2a8a199302f3d0e496942ae525da167c3a` |

Note on Logseq: no staged Logseq corpus (`roots.edn`/`workload.edn` plus offline
library archive cache) is present locally (only `upstream.tar.gz` exists in
`target/bbp-work/logseq-pin15`, and network fetches are out of scope for this
offline run). Logseq baselines can be appended with `benchmarks/logseq/compare.bb`
once staged.

---

## 1. Penpot Baselines

Staged from `/Users/admin/src/light-cljs/research/penpot-light` using the exact
shadowing rules in `benchmarks/compare-bbp-apps.bb` (3 shadowed vendor files
removed: `malli/generator.cljc`, `malli/sci.cljc`, `me/flowthing/pp.cljc`).
Timed rounds ran serially in balanced forward/reverse order with `/usr/bin/time -p`
(capturing aggregate parent + reaped child `user + sys` CPU time); a separate
`--stats` pass captured `trace.engine-ms`, `memory.peak-rss-bytes`,
`memory.child-peak-rss-bytes`, `peak-sum` (`compiler + child × peak-children`),
and 25 ms sampled concurrent process-tree RSS (`tree`).

### Penpot `app.render` (`--optimize none`)

#### `--jobs 1` (3 balanced timed rounds + 1 stats/RSS run)

| Config | Med Wall (ms) | Med CPU (s) | Stats `engine-ms` | Peak-sum RSS (comp + child) | Tree RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `v8` | **1,837.9** | 2.34 | 449.4 | 401.8 MB (401.8 + 0) | 401.3 MB |
| `pgo-on / jit=on` | 2,791.7 | 2.80 | 1,667.8 | 277.2 MB (243.9 + 33.4) | 271.8 MB |
| `pgo-on / frag=off` | 2,792.3 | 2.79 | 1,436.2 | 266.9 MB (233.9 + 33.0) | 261.3 MB |
| `pgo-on / calls=off` | 3,080.3 | 3.10 | 1,488.5 | 275.9 MB (242.7 + 33.2) | 263.6 MB |
| `pgo-on / jit=off` | 2,960.8 | 2.98 | 1,588.3 | 275.2 MB (242.0 + 33.2) | 264.9 MB |
| `pgo-off / jit=on` | 2,943.1 | 2.95 | 1,746.7 | 265.6 MB (232.4 + 33.2) | 261.0 MB |
| `pgo-off / frag=off` | 2,747.7 | 2.75 | 1,642.4 | 268.2 MB (235.3 + 32.9) | 261.4 MB |
| `pgo-off / calls=off` | 2,821.0 | 2.82 | 1,624.5 | 275.5 MB (242.4 + 33.1) | 264.8 MB |
| `pgo-off / jit=off` | 2,738.2 | 2.73 | 1,665.5 | 275.2 MB (242.1 + 33.1) | 265.3 MB |

#### `--jobs 4` (3 balanced timed rounds + 1 stats/RSS run; V8 `workers=0`, BBP `workers=1`)

| Config | Med Wall (ms) | Med CPU (s) | Stats `engine-ms` | Peak-sum RSS (comp + child × 2) | Tree RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `v8` | **1,482.2** | 2.69 | 523.7 | 463.7 MB (463.7 + 0) | 464.7 MB |
| `pgo-on / jit=on` | 1,641.6 | 3.54 | 927.7 | 362.2 MB (293.3 + 34.5×2) | 341.9 MB |
| `pgo-on / frag=off` | **1,601.0** | 3.47 | 894.0 | 363.4 MB (295.2 + 34.1×2) | 340.0 MB |
| `pgo-on / calls=off` | 1,617.6 | 3.47 | 926.2 | 356.4 MB (288.1 + 34.1×2) | 345.9 MB |
| `pgo-on / jit=off` | 1,675.2 | 3.60 | 872.3 | 363.0 MB (294.7 + 34.1×2) | 347.0 MB |
| `pgo-off / jit=on` | 1,711.4 | 3.63 | 995.5 | 350.3 MB (281.5 + 34.4×2) | 334.6 MB |
| `pgo-off / frag=off` | 1,679.2 | 3.59 | 974.0 | 365.0 MB (297.2 + 33.9×2) | 341.9 MB |
| `pgo-off / calls=off` | 1,668.1 | 3.56 | 977.9 | 354.2 MB (286.2 + 34.0×2) | 339.7 MB |
| `pgo-off / jit=off` | 1,690.3 | 3.60 | 1,010.4 | 354.0 MB (286.2 + 33.9×2) | 339.7 MB |

### Penpot `app.main` (`--optimize none`)

#### `--jobs 1` (2 balanced timed rounds + 1 stats/RSS run)

| Config | Med Wall (ms) | Med CPU (s) | Stats `engine-ms` | Peak-sum RSS (comp + child) | Tree RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `v8` | **9,465.8** | 12.06 | 4,035.1 | 695.2 MB (695.2 + 0) | 696.7 MB |
| `pgo-on / jit=on` | **20,195.8** | 20.31 | 15,541.4 | 563.9 MB (477.9 + 86.0) | 519.4 MB |
| `pgo-on / frag=off` | 20,364.4 | 20.49 | 15,627.2 | 546.6 MB (460.8 + 85.8) | 520.4 MB |
| `pgo-on / calls=off` | 20,750.2 | 20.88 | 15,521.1 | 544.7 MB (461.7 + 83.1) | 518.7 MB |
| `pgo-on / jit=off` | 20,722.4 | 20.85 | 15,841.3 | 545.3 MB (462.3 + 83.1) | 516.4 MB |
| `pgo-off / jit=on` | 21,271.6 | 21.42 | 16,694.1 | 543.9 MB (458.0 + 86.0) | 518.2 MB |
| `pgo-off / frag=off` | 21,791.6 | 21.92 | 17,442.8 | 546.9 MB (461.3 + 85.6) | 517.6 MB |
| `pgo-off / calls=off` | 21,859.6 | 22.04 | 17,510.5 | 543.1 MB (460.2 + 82.9) | 516.8 MB |
| `pgo-off / jit=off` | 22,561.3 | 22.73 | 17,498.0 | 545.2 MB (462.3 + 82.9) | 518.8 MB |

#### `--jobs 4` (2 balanced timed rounds + 1 stats/RSS run; V8 `workers=0`, BBP `workers=1`)

| Config | Med Wall (ms) | Med CPU (s) | Stats `engine-ms` | Peak-sum RSS (comp + child × 2) | Tree RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `v8` | **9,018.8** | 13.58 | 4,476.1 | 777.9 MB (777.9 + 0) | 751.6 MB |
| `pgo-on / jit=on` | **12,412.2** | 24.05 | 8,449.5 | 734.1 MB (562.4 + 85.9×2) | 643.5 MB |
| `pgo-on / frag=off` | 12,849.1 | 25.02 | 8,530.5 | 724.2 MB (563.7 + 80.3×2) | 641.7 MB |
| `pgo-on / calls=off` | 13,360.5 | 26.21 | 8,728.3 | 684.2 MB (528.7 + 77.7×2) | 622.2 MB |
| `pgo-on / jit=off` | 13,482.0 | 26.48 | 8,527.4 | 701.1 MB (545.3 + 77.9×2) | 627.8 MB |
| `pgo-off / jit=on` | 13,995.8 | 27.28 | 9,355.5 | 711.5 MB (552.3 + 79.6×2) | 637.9 MB |
| `pgo-off / frag=off` | 14,396.7 | 27.93 | 9,477.4 | 739.4 MB (567.4 + 86.0×2) | 656.0 MB |
| `pgo-off / calls=off` | 14,285.8 | 27.49 | 9,445.5 | 701.5 MB (535.3 + 83.1×2) | 634.9 MB |
| `pgo-off / jit=off` | 13,751.6 | 26.06 | 9,453.5 | 720.8 MB (549.9 + 85.4×2) | 637.1 MB |

### Penpot `app.main` (`--optimize advanced --pseudo-names --elide-asserts`)

#### `--jobs 1` (2 balanced timed rounds + 1 stats/RSS run)

| Config | Med Wall (ms) | Med CPU (s) | Stats `engine-ms` | Peak-sum RSS (comp + child) | Tree RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `v8` | **10,242.0** | 12.88 | 4,023.1 | 845.4 MB (845.4 + 0) | 828.8 MB |
| `pgo-on / jit=on` | 20,876.5 | 21.07 | 15,134.6 | 720.3 MB (634.3 + 86.0) | 626.2 MB |
| `pgo-on / frag=off` | 20,843.9 | 20.97 | 14,916.3 | 708.6 MB (625.0 + 83.5) | 618.7 MB |
| `pgo-on / calls=off` | 20,609.0 | 20.80 | 14,884.9 | 713.5 MB (631.3 + 82.2) | 623.1 MB |
| `pgo-on / jit=off` | 21,576.6 | 21.90 | 14,917.1 | 703.3 MB (621.1 + 82.2) | 610.3 MB |
| `pgo-off / jit=on` | 21,625.1 | 21.75 | 15,770.7 | 735.4 MB (649.6 + 85.8) | 651.0 MB |
| `pgo-off / frag=off` | 22,329.6 | 22.44 | 16,276.0 | 729.3 MB (645.9 + 83.4) | 647.2 MB |
| `pgo-off / calls=off` | 22,461.3 | 22.58 | 16,453.8 | 714.1 MB (632.0 + 82.1) | 633.5 MB |
| `pgo-off / jit=off` | 22,673.7 | 22.74 | 16,651.5 | 713.6 MB (631.6 + 82.1) | 633.0 MB |

#### `--jobs 4` (2 balanced timed rounds + 1 stats/RSS run; V8 `workers=0`, BBP `workers=1`)

| Config | Med Wall (ms) | Med CPU (s) | Stats `engine-ms` | Peak-sum RSS (comp + child × 2) | Tree RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `v8` | **9,730.4** | 14.68 | 4,354.4 | 934.3 MB (934.3 + 0) | 935.7 MB |
| `pgo-on / jit=on` | 13,169.9 | 25.23 | 8,224.9 | 929.5 MB (757.5 + 86.0×2) | 758.8 MB |
| `pgo-on / frag=off` | **12,937.7** | 24.54 | 8,516.4 | 903.9 MB (744.4 + 79.7×2) | 745.8 MB |
| `pgo-on / calls=off` | 13,117.9 | 24.88 | 8,269.8 | 920.7 MB (766.3 + 77.2×2) | 767.7 MB |
| `pgo-on / jit=off` | 13,148.1 | 24.84 | 8,543.0 | 902.8 MB (742.5 + 80.2×2) | 743.8 MB |
| `pgo-off / jit=on` | 13,811.3 | 26.11 | 8,938.6 | 894.7 MB (728.0 + 83.3×2) | 729.4 MB |
| `pgo-off / frag=off` | 14,205.3 | 26.67 | 9,634.6 | 902.7 MB (737.0 + 82.9×2) | 738.4 MB |
| `pgo-off / calls=off` | 14,132.4 | 26.44 | 9,097.0 | 935.6 MB (764.7 + 85.5×2) | 764.0 MB |
| `pgo-off / jit=off` | 14,182.4 | 26.53 | 9,124.9 | 904.2 MB (738.3 + 83.0×2) | 739.6 MB |

---

## 2. Tightly Paired JIT-Tier Audit on Penpot (`--jobs 1`)

To separate the true JIT-tier delta from run-to-run host jitter, we ran 4
tightly interleaved balanced rounds (`jit-on`, `frag-off`, `calls-off`,
`jit-off`, alternating order each round after a warmup) with `--stats` on every
sample so `trace.engine-ms` is paired on every run.

| Workload | Build | Mode | Med Wall (ms) | Wall Δ vs `jit-on` | Med `engine-ms` | Engine Δ vs `jit-on` | Child Peak RSS |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| `app.render` | `PGO=on` | `jit-on` | 2,959.0 | 0.00% | 1,600.3 | 0.00% | 33.4 MB |
| `app.render` | `PGO=on` | `frag-off` | 2,802.5 | **−5.29%** | 1,523.9 | **−4.78%** | 33.0 MB |
| `app.render` | `PGO=on` | `calls-off` | **2,780.5** | **−6.03%** | **1,513.8** | **−5.41%** | 33.2 MB |
| `app.render` | `PGO=on` | `jit-off` | 2,781.1 | **−6.01%** | 1,515.8 | **−5.28%** | 33.2 MB |
| `app.render` | `PGO=off` | `jit-on` | 2,943.6 | 0.00% | 1,679.3 | 0.00% | 33.2 MB |
| `app.render` | `PGO=off` | `frag-off` | **2,865.0** | **−2.67%** | 1,628.2 | **−3.04%** | 32.9 MB |
| `app.render` | `PGO=off` | `calls-off` | 2,907.3 | −1.23% | 1,646.9 | −1.93% | 33.1 MB |
| `app.render` | `PGO=off` | `jit-off` | 2,866.2 | **−2.63%** | **1,623.0** | **−3.35%** | 33.1 MB |
| `app.main` | `PGO=on` | `jit-on` | **19,223.2** | 0.00% | **14,319.1** | 0.00% | 86.0 MB |
| `app.main` | `PGO=on` | `frag-off` | 19,586.8 | +1.89% | 14,701.5 | **+2.67%** | 85.8 MB |
| `app.main` | `PGO=on` | `calls-off` | 19,753.8 | +2.76% | 14,845.8 | **+3.68%** | 83.3 MB |
| `app.main` | `PGO=on` | `jit-off` | 19,759.3 | +2.79% | 14,854.3 | **+3.74%** | 83.3 MB |
| `app.main` | `PGO=off` | `jit-on` | **20,751.7** | 0.00% | **15,832.6** | 0.00% | 85.9 MB |
| `app.main` | `PGO=off` | `frag-off` | 21,567.3 | +3.93% | 16,526.1 | **+4.38%** | 85.6 MB |
| `app.main` | `PGO=off` | `calls-off` | 21,616.9 | +4.17% | 16,631.6 | **+5.05%** | 83.1 MB |
| `app.main` | `PGO=off` | `jit-off` | 21,394.7 | +3.10% | 16,476.9 | **+4.07%** | 83.1 MB |

### `BBP_JIT=stats` Breakdown Explaining the Crossover

| Workload | Mode | Fragments compiled (rejected, pages) | Frag hits (steps, steps/hit) | Frag misses (rate) | Whole-call compiled (shared, rejected) | Call hits (steps, misses) | Numeric loops |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Penpot `app.render` | all on | 509 (919 rej, 19 pg) | 1.29M (19.1M, 14.8/hit) | 234.8k (15.4%) | 61 (37 sh, 310 rej) | 98.4k (1.33M, 7.8k) | 0 |
| Penpot `app.render` | `frag=off` | — | — | — | 62 (38 sh, 311 rej) | 191.7k (2.34M, 17.0k) | 0 |
| Penpot `app.main` (`none`) | all on | **1,280 cap** (2,792 rej, 60 pg) | 22.82M (367.1M, 16.1/hit) | 3.62M (13.7%) | 116 (92 sh, 714 rej) | 1.09M (15.5M, 82.4k) | 0 |
| Penpot `app.main` (`none`) | `frag=off` | — | — | — | 118 (94 sh, 717 rej) | 4.23M (49.7M, 234.0k) | 0 |
| Penpot `app.main` (`adv`) | all on | **1,280 cap** (2,779 rej, 59 pg) | 22.34M (365.3M, 16.4/hit) | 3.71M (14.2%) | 120 (96 sh, 709 rej) | 1.03M (15.0M, 81.6k) | 0 |
| `malli-compile` | all on | 26 (43 rej, 1 pg) | 5,878 (85.4k, 14.5/hit) | 323 (5.2%) | 7 (2 sh, 21 rej) | 2,720 (31.1k, 450) | 0 |
| `honeysql-compile` | all on | 11 (20 rej, 1 pg) | 1,401 (20.5k, 14.6/hit) | 300 (17.6%) | 7 (2 sh, 8 rej) | 748 (7.1k, 142) | 0 |
| `eval: large-transduce` | all on | 9 (3 rej, 1 pg) | 496.4k (27.2M, **54.9/hit**) | **2 (0.0004%)** | 3 (0 sh, 0 rej) | 5,717 (53.2k, 0) | 0 |
| `eval: range` | all on | 2 (1 rej, 1 pg) | 198.1k (6.73M, **34.0/hit**) | **2 (0.001%)** | 1 (0 sh, 0 rej) | 1,143 (4.6k, 0) | 0 |
| `eval: large-mapv` | all on | 7 (8 rej, 1 pg) | 684.3k (9.68M, 14.2/hit) | 3,102 (0.45%) | 1 (0 sh, 5 rej) | 367 (1.5k, 0) | 0 |
| `eval: jit-sum` | all on | 0 | 0 | 0 | 0 | 0 | 1 (10M iters, int) |

**Why the crossover happens**:
- In `eval` tight loops (`large-transduce`, `range`), fragments run **34–55
  bytecodes per hit** with **<0.01% misses**, compiling only 2–9 leaves → huge
  win (**1.5–3.2×**).
- In `app.render`, the compiler compiles 509 leaves (rejecting 919) across 19 RX
  pages and only averages **2,538 hits/fragment** at 14.8 steps/hit with 15.4%
  misses → compile + guard/miss + `hot_fragment` probe overhead **loses −4.8%
  engine time**.
- In `app.main`, once the 1,280-entry cap saturates, the hot leaves amortize
  over **17,827 hits/fragment** (7× `app.render`), flipping fragments to a small
  **+2.7% (`PGO=on`) / +4.4% (`PGO=off`)** net win — far too small to close the
  3.6× V8 engine gap because read-only fragments cannot allocate, write
  properties, or perform native JS-to-JS calls.

---

## 3. Malli & HoneySQL Library Baselines

Staged using `benchmarks/compare-bbp-libraries.bb` from `~/.m2/repository`
(`malli 0.20.2`, `honeysql 2.8.85`), 3 balanced timed rounds + 1 stats/RSS run,
output executed in Node and verified against reference outputs.

| Case | Jobs | Config | Med Wall (ms) | Med CPU (s) | Stats `engine-ms` | Peak-sum RSS | Tree RSS |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| `malli-compile` | 1 | `v8` | **182.4** | 0.19 | 53.8 | 106.7 MB | 104.2 MB |
| `malli-compile` | 1 | `pgo-on / jit=on` | 195.8 | 0.18 | 93.4 | 86.1 MB | 68.2 MB |
| `malli-compile` | 1 | `pgo-on / frag=off` | 195.0 | 0.18 | 88.8 | 85.6 MB | 73.5 MB |
| `malli-compile` | 1 | `pgo-on / calls=off` | 195.5 | 0.18 | 87.0 | 85.7 MB | 74.0 MB |
| `malli-compile` | 1 | `pgo-on / jit=off` | 196.2 | 0.18 | 86.3 | 85.3 MB | 73.7 MB |
| `malli-compile` | 1 | `pgo-off / jit=on` | 200.4 | 0.19 | 94.0 | 86.1 MB | 74.0 MB |
| `malli-compile` | 1 | `pgo-off / jit=off` | 199.1 | 0.19 | 93.2 | 85.5 MB | 73.7 MB |
| `malli-compile` | 4 | `v8` | 166.6 | 0.22 | 55.7 | 118.1 MB | 119.1 MB |
| `malli-compile` | 4 | `pgo-on / jit=on` | 153.8 | 0.20 | 6.9* | 121.5 MB | 102.7 MB |
| `malli-compile` | 4 | `pgo-on / frag=off` | **151.0** | 0.20 | 74.1* | 122.2 MB | 99.8 MB |
| `malli-compile` | 4 | `pgo-on / jit=off` | 151.5 | 0.20 | 7.7* | 115.0 MB | 98.3 MB |
| `malli-compile` | 4 | `pgo-off / jit=on` | 155.9 | 0.21 | 8.1* | 120.0 MB | 101.3 MB |
| `malli-runtime` | 1 | `v8` | 137.9 | 0.13 | 10.9 | 92.7 MB | 80.8 MB |
| `malli-runtime` | 1 | `pgo-on / jit=on` | **132.5** | 0.12 | 23.0 | 76.7 MB | 66.0 MB |
| `malli-runtime` | 1 | `pgo-on / jit=off` | 133.5 | 0.12 | 23.4 | 78.2 MB | 66.2 MB |
| `malli-runtime` | 1 | `pgo-off / jit=on` | 136.3 | 0.12 | 24.1 | 77.2 MB | 55.1 MB |
| `honeysql-compile` | 1 | `v8` | 113.6 | 0.12 | 38.4 | 78.6 MB | 74.6 MB |
| `honeysql-compile` | 1 | `pgo-on / jit=on` | **97.4** | 0.08 | 41.5 | 59.7 MB | 51.6 MB |
| `honeysql-compile` | 1 | `pgo-on / frag=off` | 98.8 | 0.08 | 45.8 | 59.7 MB | 51.2 MB |
| `honeysql-compile` | 1 | `pgo-on / jit=off` | 97.9 | 0.08 | 47.8 | 59.6 MB | 56.7 MB |
| `honeysql-compile` | 1 | `pgo-off / jit=on` | 100.1 | 0.08 | 47.8 | 59.9 MB | 51.1 MB |
| `honeysql-compile` | 4 | `v8` | 106.6 | 0.14 | 39.6 | 89.0 MB | 90.5 MB |
| `honeysql-compile` | 4 | `pgo-on / jit=on` | 85.5 | 0.10 | 38.8 | 89.6 MB | 76.8 MB |
| `honeysql-compile` | 4 | `pgo-on / calls=off` | **83.8** | 0.10 | 36.9 | 88.3 MB | 77.2 MB |
| `honeysql-compile` | 4 | `pgo-off / jit=on` | 87.2 | 0.10 | 49.4 | 87.5 MB | 75.4 MB |
| `honeysql-runtime` | 1 | `v8` | 107.6 | 0.11 | 14.7 | 76.8 MB | 58.2 MB |
| `honeysql-runtime` | 1 | `pgo-on / jit=on` | 83.6 | 0.07 | 9.3 | 57.3 MB | 51.5 MB |
| `honeysql-runtime` | 1 | `pgo-on / jit=off` | 83.8 | 0.07 | 8.9 | 57.0 MB | 51.4 MB |
| `honeysql-runtime` | 1 | `pgo-off / jit=on` | **82.6** | 0.07 | 9.3 | 57.3 MB | 52.2 MB |

*\*Note on `malli-compile --jobs 4`: `trace.engine-ms` measures coordinator-thread
engine time only. Depending on scheduling, the single worker isolate
(`pool.engine-workers 1`) or the coordinator runs `orders.check`'s ~67 ms macro
unit, while total wall time stays constant at 151–156 ms.*

---

## 4. `generated-200k` Baselines (Form-Graph Path)

Compiled `/Users/admin/src/light-cljs/target/bbp-work/200k` (`{:seed 42, :lines
200000, :namespace-lines 400}`, 569 namespaces, 94,590 macro calls) using the
exact `benchmarks/generated-project/compare-bbp.bb` flags (`--optimize advanced
--elide-asserts --macro-memory-limit 4000000000`), verified with `oracle.bb 42 3`
and `check-waste.bb --strict`.

BBP executes `generated-200k` via the **metered form-graph path**
(`compiler_session.goose`, `trace.engine-ms = 0.0` for application sessions,
unaffected by `BBP_JIT`). BBP beats V8 in both wall time and memory at `--jobs 1`
and `--jobs 4`:

| Jobs | Config | Med Wall (ms) | Med CPU (s) | Stats `engine-ms` | Peak-sum RSS (comp + child) | Tree RSS |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | `v8` | 5,449.6 | 5.82 | 627.0 | 744.4 MB (744.4 + 0) | 744.1 MB |
| 1 | `pgo-on / jit=on` | 5,247.8 | 5.18 | 0.0 (form-graph) | 659.0 MB (629.6 + 29.4) | 630.6 MB |
| 1 | `pgo-on / jit=off` | 5,203.7 | 5.19 | 0.0 (form-graph) | 661.2 MB (631.1 + 30.1) | 632.2 MB |
| 1 | `pgo-off / jit=on` | **5,182.7** | 5.15 | 0.0 (form-graph) | 652.3 MB (621.3 + 31.0) | 622.7 MB |
| 1 | `pgo-off / jit=off` | 5,215.9 | 5.19 | 0.0 (form-graph) | 647.5 MB (617.9 + 29.6) | 617.7 MB |
| 4 | `v8` | 2,462.9 | 7.92 | 126.4 | 1,076.6 MB (1,076.6 + 0) | 1,077.9 MB |
| 4 | `pgo-on / jit=on` | 2,391.7 | 6.72 | 0.0 (form-graph) | 819.2 MB (777.8 + 41.5) | 778.9 MB |
| 4 | `pgo-on / jit=off` | 2,452.3 | 6.97 | 0.0 (form-graph) | 809.4 MB (772.0 + 37.4) | 773.1 MB |
| 4 | `pgo-off / jit=on` | **2,384.0** | 6.73 | 0.0 (form-graph) | 806.7 MB (765.6 + 41.1) | 767.0 MB |
| 4 | `pgo-off / jit=off` | 2,399.6 | 6.72 | 0.0 (form-graph) | 795.2 MB (757.0 + 38.2) | 758.2 MB |

---

## 5. `compare-eval.bb --all` Baselines (27 Expressions)

5 balanced interleaved rounds per case (fresh CLI process per invocation:
startup + compile + evaluate + print + shutdown) plus 1 `--stats` / `/usr/bin/time -p`
run for RSS and CPU time. All 27 cases returned exact expected answers across all
9 configurations. Values below are median wall time in milliseconds (with peak-sum
RSS in parentheses for V8 and BBP `PGO=on`).

### Standard (11 cases)

| Case | V8 ms (RSS) | PGO+ `on` (RSS) | PGO+ `frag0` | PGO+ `call0` | PGO+ `jit0` | PGO− `on` | PGO− `frag0` | PGO− `call0` | PGO− `jit0` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `cold` | 25.4 (30.4 MB) | 17.2 (25.7 MB) | 16.9 | 16.7 | 16.6 | 16.7 | 16.1 | 16.3 | 15.9 |
| `sum` | 25.9 (32.8 MB) | 17.5 (25.9 MB) | 16.7 | 16.7 | 16.8 | 16.8 | 16.7 | 16.7 | 16.4 |
| `map` | 27.4 (34.7 MB) | 18.5 (26.8 MB) | 18.6 | 18.5 | 18.6 | 18.3 | 17.5 | 17.8 | 17.5 |
| `numeric` | 33.0 (41.7 MB) | 17.6 (26.2 MB) | 17.6 | 17.1 | 19.9 | 17.6 | 17.5 | 17.8 | 19.4 |
| `range` | 31.8 (34.0 MB) | **25.5** (25.9 MB) | 38.1 | 41.5 | 41.7 | **24.8** | 41.7 | 46.4 | 46.3 |
| `mapv` | 27.7 (35.1 MB) | 23.1 (26.1 MB) | 23.7 | 24.0 | 23.8 | 23.0 | 24.0 | 24.5 | 24.2 |
| `filter` | 27.2 (34.7 MB) | 17.5 (25.9 MB) | 17.0 | 16.8 | 17.1 | 16.9 | 16.7 | 16.8 | 16.6 |
| `pipeline` | 26.5 (34.6 MB) | 15.2 (25.9 MB) | 15.3 | 15.3 | 15.0 | 15.4 | 15.1 | 15.0 | 15.1 |
| `transduce` | 24.8 (33.6 MB) | 16.1 (26.0 MB) | 16.7 | 17.9 | 17.8 | 15.4 | 16.7 | 18.1 | 18.1 |
| `assoc` | 25.4 (35.7 MB) | 17.2 (26.7 MB) | 16.7 | 17.1 | 17.1 | 17.1 | 16.6 | 16.6 | 16.6 |
| `atom` | 50.0 (51.0 MB) | 16.0 (26.6 MB) | 15.8 | 15.8 | 15.6 | 15.7 | 15.5 | 15.1 | 15.5 |

### `--large` (10 cases)

| Case | V8 ms (RSS) | PGO+ `on` (RSS) | PGO+ `frag0` | PGO+ `call0` | PGO+ `jit0` | PGO− `on` | PGO− `frag0` | PGO− `call0` | PGO− `jit0` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `large-map` | 32.8 (40.1 MB) | 25.5 (27.8 MB) | 25.2 | 25.2 | 24.8 | 24.4 | 24.7 | 24.7 | 25.7 |
| `large-filter` | 32.3 (38.7 MB) | 18.3 (25.9 MB) | 17.6 | 17.2 | 17.8 | 17.4 | 17.3 | 17.6 | 17.3 |
| `large-pipeline` | 34.8 (40.6 MB) | 18.3 (26.0 MB) | 17.7 | 17.5 | 17.4 | 17.2 | 16.9 | 17.0 | 17.0 |
| `large-mapv` | **34.1** (42.9 MB) | **67.2** (27.0 MB) | 81.3 | 81.6 | 80.9 | 70.4 | 89.3 | 89.2 | 89.3 |
| `large-assoc` | 27.6 (38.5 MB) | **22.6** (27.4 MB) | 23.6 | 25.2 | 24.6 | 22.6 | 23.7 | 25.7 | 25.5 |
| `large-numeric` | 67.1 (43.1 MB) | **18.3** (26.2 MB) | 17.5 | 17.1 | 33.6 | 18.1 | 17.4 | 17.1 | 30.6 |
| `large-transduce` | **41.7** (42.2 MB) | **42.3** (26.0 MB) | 73.4 | 137.2 | 136.6 | 41.9 | 83.9 | 160.1 | 159.8 |
| `large-atom` | 53.3 (53.5 MB) | **20.9** (26.6 MB) | 21.2 | 23.4 | 23.3 | 20.4 | 21.5 | 23.7 | 23.7 |
| `large-map-lookup` | 29.8 (39.5 MB) | 23.9 (27.1 MB) | 24.7 | 24.4 | 24.0 | 24.3 | 25.0 | 25.2 | 25.1 |
| `large-fib` | 28.9 (42.8 MB) | 18.0 (26.6 MB) | 17.6 | 17.7 | 17.0 | 16.9 | 16.7 | 16.8 | 16.4 |

### `--jit` (6 cases, 10,000,000 iterations each)

| Case | V8 ms (CPU, RSS) | PGO+ `on` (CPU, RSS) | PGO+ `frag0` | PGO+ `call0` | PGO+ `jit0` | PGO− `on` | PGO− `frag0` | PGO− `call0` | PGO− `jit0` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `jit-sum` | 422.1 (0.41s, 42.7 MB) | **22.6** (0.01s, 26.2 MB) | 21.9 | 21.6 | 179.6 | 21.7 | 21.3 | 21.0 | 150.5 |
| `jit-indexed` | 464.1 (0.46s, 42.3 MB) | **24.9** (0.01s, 26.3 MB) | 23.9 | 24.1 | 293.4 | 23.4 | 23.1 | 23.4 | 236.5 |
| `jit-typed` | 470.5 (0.47s, 42.8 MB) | **24.5** (0.01s, 26.5 MB) | 24.1 | 24.1 | 340.7 | 23.8 | 23.1 | 23.2 | 272.9 |
| `jit-bits` | 800.2 (0.80s, 43.5 MB) | **36.2** (0.02s, 26.3 MB) | 36.3 | 36.7 | 401.3 | 35.1 | 34.7 | 34.7 | 340.4 |
| `jit-fraction` | 518.1 (0.53s, 43.2 MB) | **33.0** (0.02s, 26.2 MB) | 32.5 | 32.3 | 210.8 | 32.1 | 31.4 | 31.9 | 180.5 |
| `jit-descending` | 458.9 (0.48s, 42.3 MB) | **24.1** (0.01s, 26.3 MB) | 24.1 | 24.1 | 300.6 | 23.1 | 23.5 | 22.6 | 243.5 |

## Reproduction

```sh
# 1. Build matched binaries from 54b14379c
cargo build --locked --release --no-default-features --features v8-macros --bin light-cljs --target-dir target/bench-v8
LIGHT_CLJS_BBP_PGO=off cargo build --locked --release --bin light-cljs --target-dir target/bench-bbp-pgo-off
LIGHT_CLJS_BBP_PGO=on  cargo build --locked --release --bin light-cljs --target-dir target/bench-bbp-pgo-on

# 2. Run repository comparison harnesses with env toggles
#    (BBP_JIT=on|off, BBP_JIT_CALLS=on|off, BBP_JIT_FRAGMENTS=on|off)
PENPOT_PORT=/Users/admin/src/light-cljs/research/penpot-light \
  bb benchmarks/compare-bbp-apps.bb target/bench-v8/release/light-cljs \
     target/bench-bbp-pgo-on/release/light-cljs target/out-apps 1,4 2 render main

bb benchmarks/compare-bbp-libraries.bb target/bench-v8/release/light-cljs \
   target/bench-bbp-pgo-on/release/light-cljs target/out-libs 1,4 3 \
   malli-compile malli-runtime honeysql-compile honeysql-runtime

bb benchmarks/compare-eval.bb target/bench-v8/release/light-cljs \
   target/bench-bbp-pgo-on/release/light-cljs target/out-eval.edn 5 --all

bb benchmarks/generated-project/compare-bbp.bb /Users/admin/src/light-cljs/target/bbp-work/200k \
   target/bench-v8/release/light-cljs target/bench-bbp-pgo-on/release/light-cljs \
   target/out-200k.edn 1,4 3
```
