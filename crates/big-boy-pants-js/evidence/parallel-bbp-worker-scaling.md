# Parallel BBP Worker Scaling and Memory-Budget Policy (`light-cljs-1318`)

Investigation and implementation for `light-cljs-1318` (`bbp-10x-speedup`
sequence P7) on Apple M3 Ultra (macOS arm64, `goose v2026.6-246-g5c0acb39`,
Apple Clang, Babashka, Node `v26.12.1`), base `f7da6d39b`
(`perf/improve-compiler-speed`, immediately after `light-cljs-1317` in-process
BBP worker channel + BBW1 binary wire).

All compiler outputs were verified byte-identical via SHA-256 across every
`--jobs` count (`1`, `2`, `4`, `8`), before and after changes, and validated
with `node --check`, `check-waste.bb --strict`, and `oracle.bb` execution.

---

## Executive Summary

1. **Root causes of 25–32% worker utilization and high `pool.worker-initializations` on Penpot `app.main`:**
   - **Under-funded default BBP pool (`plan_default_bbp_worker`):** Default CLI
     `--jobs 4` and `--jobs 8` only funded **1** BBP worker engine (`128 MiB`),
     leaving 2 (`--jobs 4`) or 6 (`--jobs 8`) engine-less workers starved
     (`<2%` busy on macro-free units alone) while the sole engine worker ran
     `84–86%` busy. With only 1 worker engine, `max_in_flight_engine = 0` also
     disabled all speculative parallel top-level namespace execution.
   - **Hard V8 worker cap (`MAX_POOL_WORKER_ISOLATES = 3`):** Even with
     `--macro-memory-limit 536870912` (`512 MiB`), `--jobs 8` was capped at 3
     BBP engine workers, leaving 4 of 7 workers idle (`pool.utilization 0.207`).
   - **Disabled coordinator assist above 2 isolates:** `drain_assist` was gated
     to `isolates == 2` (unless `LIGHT_CLJS_BBP_PROJECT_FORK=1` late staging
     was active), leaving the coordinator idle in `trace.wait-ms` for
     **`3.56–4.04 s`** (`43–46%` of total wall time) at `--jobs 4` and
     `--jobs 8` under `512 MiB`.
   - **Undercounted utilization telemetry:** `execute_pool_job` omitted
     `UnitJob::Namespace` (`4.73–4.93 s` of worker top-level analysis) from
     `shared.counters.unit_ns`, under-reporting true `--jobs 4` `512 MiB`
     worker utilization as `0.458` instead of `~0.61`.
   - **Why `pool.worker-initializations` reaches `942` (`3` workers) / `2,005` (`7` workers):**
     Each persistent worker starts from `bbp-services.img` only and
     independently compiles and executes ~`314` demanded helper/macro units via
     `__lightCompileUnit` (`trace.executions` jumps `276 → 1,191`;
     `trace.registrations.full-namespaces` jumps 35× `1,169 → 40,705` due to
     `withMacroReaderContext` callback registrations in `src/reader_registration.rs`).
     `LIGHT_CLJS_BBP_PROJECT_FORK=1` only saved 1 of 942 initializations
     (`942 → 941`) because `Batch::select` captures only inert `project_function`
     definitions within `MAX_SOURCE = 128 KiB` (`18` roots + `37` macros at
     `published=160`).
2. **Concrete production changes landed:**
   - **Multi-slot default BBP budget (`src/compilation_session.rs`):** Raised
     BBP's `MAX_POOL_WORKER_ISOLATES` from `3` to `7` (keeping `3` on V8) and
     updated `plan_default_bbp_worker` to fund `slots.workers().min(7)` shares
     (`64 MiB + workers × 64 MiB`, up to `512 MiB` at `--jobs 8`) while keeping
     every session's `64 MiB` individual cap and cache keys identical to
     `--jobs 1`.
   - **Multi-worker coordinator drain & namespace-wait assist (`src/compiler.rs`,
     `src/compilation_session.rs`):** Enabled `drain_assist` and
     `assist_namespace_wait` for `isolates > 2` (when not observing a manifest),
     cutting coordinator `trace.wait-ms` substantially and letting the
     coordinator help drain queued macro units while waiting on speculative
     top-level namespaces.
   - **Streaming in-process service image load (`src/goose/channel.h`,
     `crates/big-boy-pants-js/src/application.goose`):** Replaced per-worker
     full-image buffer duplication (`bbp_chan_load_image`) with 64 KiB
     streaming reads directly from the process-shared read-only
     `EMBEDDED_IMAGE` (`bbp_chan_image_len` / `bbp_chan_image_read`), followed
     by `trim_memory()` immediately after `install_inprocess`.
   - **Accurate pool utilization accounting (`src/compilation_session.rs`):**
     Included `UnitJob::Namespace` execution duration in
     `shared.counters.unit_ns` so `pool.utilization` reflects all worker unit
     and namespace work.
3. **Key ceilings identified (documented honestly, left intact to preserve V8
   byte-identity):**
   - **Tighter `WORKER_SHARE` (< 64 MiB):** Tested `32`, `36`, `40`, `48`, and
     `64 MiB`. `32–36 MiB` OOM on `instaparse.abnf/abnf-parser` without
     headroom; `32 MiB` with `256 MiB` headroom regressed wall time **+52%**
     (`8.48 s → 12.89 s`) due to GC thrash before `GROW`; `40 MiB` added
     **+7.8%** GC drag; `48 MiB` matched `64 MiB` wall time with identical RSS
     at `--jobs 8` (`890 MB`). Kept `WORKER_SHARE = 64 MiB`.
   - **DFS postorder `idx - 1` serialization:** In Penpot `app.main`, **368 of
     922 namespaces (`3,400.8 ms`, 53% of top-level work)** directly `:require`
     `idx - 1` under `loader.ordered`, while the true require-DAG critical path
     of top-level work is only **`501.1 ms`**. Because `ParallelTopLevel`
     publishes canonically in `loader.ordered` order, those 368 parents still
     run serially on the coordinator (`~3.88 s` floor even at `--jobs 8`).
   - **`DRAIN_LAG = 6` pipeline stall:** Raising `DRAIN_LAG` from `6` to `24`
     or `64` further cut `--jobs 8` wall time from `7.48 s → 6.85 s → 6.38 s`
     by overlapping `instaparse.abnf/abnf-parser` (`ns=726`, `1.54 s`), but
     altered emitted local variable numbering (`__light0_l0` vs `__light0_l11`)
     and runtime key hash. Kept `DRAIN_LAG = 6` to preserve exact byte-identity
     with V8.

---

## 1. Root-Cause Diagnosis on Baseline `f7da6d39b` (`PGO=off`)

### 1.1 Coordinator Stage & Wait Breakdown (`--trace` on Penpot `app.main --optimize none`)

| Baseline config | Wall (ms) | `top-level` (ms) | `unit` (ms) | `wait` (ms) | `engine-outer` (ms) | `eng` | `util` (reported) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `j=1` default | 16,303.1 | 6,430.2 | 8,843.3 | 0.0 | 11,975.4 | 0 | 0.000 |
| `j=4` default (`128 MiB`) | 10,597.7 | 6,290.6 | 1,968.5 | **1,530.1** | 6,824.7 | 1 | 0.278 |
| `j=4` `512 MiB` | 8,787.3 | 3,955.4 | **0.1** | **4,039.6** | 3,181.2 | 3 | 0.458 |
| `j=8` `512 MiB` | 8,333.3 | 3,939.4 | **0.0** | **3,564.0** | 3,160.5 | 3 | 0.207 |

Key observations from the traces and scheduler counters:

1. **Not lock contention:** `pool.lock-contended` (`795–2,619`) and
   `catalog.lock-contended` (`770–2,704`) over ~`13,865` jobs are negligible.
2. **Pool-size starvation under default settings:** At `--jobs 4` default,
   `pool.workers = 3` but `pool.engine-workers = 1`. The sole engine worker
   executed `8,398 ms` over `10,067 ms` (`83.4%` busy), while the 2 engine-less
   workers shared only `~519 ms` of macro-free units (`<2%` busy each), pulling
   aggregate `pool.utilization` (`busy / (pool_time × pool_workers)`) down to
   `0.278` at `--jobs 4` and `0.122` at `--jobs 8`.
3. **Coordinator idle stall at `isolates > 2`:** At `--jobs 4` `512 MiB`,
   enabling 3 worker engines cut `top-level` from `6,291 ms → 3,955 ms` via
   speculative top-level execution, but disabling `drain_assist` above
   `isolates == 2` dropped coordinator `unit` work from `1,968.5 ms → 0.1 ms`
   and inflated coordinator `wait` to **`4,039.6 ms` (46.0% of wall time)**.
4. **Missing `UnitJob::Namespace` accounting:** At `--jobs 4` `512 MiB`,
   workers ran `11,234 ms` of `UnitJob::Analyze` plus `~4,735 ms` of uncounted
   `UnitJob::Namespace`. Adding `UnitJob::Namespace` to `counters.unit_ns`
   raises reported `pool.utilization` from `0.458 → ~0.60` (matching actual
   worker busy time).
5. **Why `pool.worker-initializations` is `942` (`3` workers) / `2,005` (`7` workers):**
   - Each worker boots an independent BBP realm from `bbp-services.img` and
     compiles/executes `~314` demanded helper/macro units on first use via
     `__lightCompileUnit` (`3 × 314 ≈ 942`, `7 × 286 ≈ 2,002`).
   - Because `__lightCompileUnit` runs inside `withMacroReaderContext`,
     `src/reader_registration.rs` forces full-namespace re-registration on
     callback boundaries, inflating `trace.registrations.full-namespaces` 35×
     (`1,169 → 40,705` at `--jobs 4` `512 MiB`).
   - Testing `LIGHT_CLJS_BBP_PROJECT_FORK=1` (`LIGHT_CLJS_BBP_PROJECT_FORK_STATS=1`)
     at `--jobs 4` / `--jobs 8` `512 MiB` showed:
     - `FORK` capture took `4.87 ms` (`2.03 MB` image) and `RESTORE` took
       `2.68 ms` (`55` functions: `18` roots + `37` macros out of `4,341`
       prepared / `132` demanded / `1,617` inert, gated by `MAX_SOURCE = 128 KiB`
       and `published=160` late admission at `512 ms`).
     - Actual reuse was `donor_hits=17`, `branch_hits=17`, `macro_donor_hits=18`,
       `macro_branch_hits=19`, eliminating only 1 initialization (`942 → 941`)
       and regressing `--jobs 8` wall time (`8.33 s → 8.86 s`) due to staged
       `1 → 3` admission delay. Leaving `LIGHT_CLJS_BBP_PROJECT_FORK` off by
       default is the right decision.

---

## 2. Memory Footprint & Ablation Study (Penpot `app.main --optimize none`, `PGO=off`)

### 2.1 Per-Session BBP Table Footprint

Probing `table_bytes(code, heap)` inside in-process BBP sessions on Penpot
`app.main`:
- **Initial post-install footprint:** `5.35 MB` per session (`bbp-services.img`
  unpacked into per-session Goose `Code`/`Heap` tables).
- **Steady-state post-GC peak per session (workers):** `24.0–29.2 MB` across
  all 7 workers (`grows = 0`), vs `61.49 MB` pre-GC peak on `--jobs 1`.
- **Incremental OS RSS per additional in-process BBP worker:** `~45–52 MB`
  (down from `~80 MB` in subprocess mode).
- **Temporary startup copy eliminated:** Before our change, each in-process
  worker copied the entire `4.45 MB` embedded image into an `8 MB` Goose
  builder buffer via `bbp_chan_load_image` before decoding. Streaming directly
  from `ch->image_ptr` in `64 KiB` chunks and calling `trim_memory()` after
  `install_inprocess` removes that transient spike.

### 2.2 `WORKER_SHARE` Sweep (Fixed `DRAIN_LAG = 6`, Multi-Worker Assist On)

| Policy | `--jobs` | Budget | Wall (ms) | Peak RSS (MB) | `eng` | `init` | `wait` (ms) | Session peak tables / grows | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `share=32M` (no headroom) | 4 | `160 MiB` | **OOM** | 686.1 | 3 | — | — | OOM in `instaparse.abnf/abnf-parser` | Rejected |
| `share=36M` (no headroom) | 4 | `172 MiB` | **OOM** | 686.7 | 3 | — | — | OOM in `instaparse.abnf/abnf-parser` | Rejected |
| `share=32M` (`256M` total) | 4 | `256 MiB` | 12,886.2 | 682.3 | 3 | 943 | 6,589.5 | `26.4–36.0 MB` (`grows=2`) | **+52% slower** (GC thrash) |
| `share=40M` (no headroom) | 4 | `184 MiB` | 9,139.1 | 684.9 | 3 | 934 | 2,873.9 | `24.7–30.5 MB` (`grows=0`) | +7.8% GC drag |
| `share=48M` (no headroom) | 4 | `208 MiB` | 8,479.1 | 683.1 | 3 | 942 | 2,155.9 | `26.4–28.8 MB` (`grows=0`) | Neutral wall, −24 MB RSS |
| `share=64M` (kept) | 4 | `256 MiB` | **8,485.4** | 707.3 | 3 | 816 | **850.1** | `26.0–31.6 MB` (`grows=0`) | Clean margin, no V8/test churn |
| `share=48M` (`5` workers) | 8 | `304 MiB` | 7,730.3 | 830.5 | 5 | 1,476 | 2,093.2 | `24.8–28.7 MB` (`grows=0`) | −59 MB RSS, +250 ms vs 7w |
| `share=48M` (`7` workers) | 8 | `400 MiB` | 7,568.0 | 889.9 | 7 | 2,006 | 1,973.5 | `22.7–27.4 MB` (`grows=0`) | Same RSS as `64M` (884–905 MB) |
| `share=64M` (`7` workers, kept) | 8 | `512 MiB` | **7,478.9** | 883.5 | 7 | 2,005 | 2,052.8 | `24.0–26.8 MB` (`grows=0`) | **Selected policy** |

### 2.3 Scheduling Levers & Remaining Ceilings (`PGO=off`, `512 MiB`)

| Configuration | `--jobs` | Wall (ms) | CPU (s) | Tree RSS (MB) | `eng` | `wait` (ms) | `top` (ms) | `unit` (ms) | SHA-256 prefix |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Baseline (`max=3`, no assist, `lag=6`) | 4 | 8,697.1 | 30.71 | 686.7 | 3 | 3,877.3 | 3,921.1 | 0.2 | `5f9530f57ed0` |
| + Multi-worker assist (`lag=6`) | 4 | 8,629.9 | 31.14 | 678.4 | 3 | **787.3** | 3,879.5 | 3,099.5 | `5f9530f57ed0` |
| Baseline (`max=3`, no assist, `lag=6`) | 8 | 8,263.9 | 31.23 | 761.3 | 3 | 3,501.2 | 3,889.5 | 0.0 | `5f9530f57ed0` |
| + `MAX_POOL_WORKER_ISOLATES = 7` | 8 | 8,003.0 | 35.84 | 907.3 | 7 | 3,257.0 | 3,877.3 | 0.0 | `5f9530f57ed0` |
| + Multi-worker assist (`lag=6`, **shipped**) | 8 | **7,478.9** | 35.45 | 883.5 | 7 | **2,052.8** | 3,873.1 | 685.1 | `5f9530f57ed0` |
| + `DRAIN_LAG = 24` *(not shipped)* | 8 | 6,848.0 | 35.42 | 914.7 | 7 | 1,700.9 | 3,864.5 | 405.6 | `9b1b9b434be8` *(differs)* |
| + `DRAIN_LAG = 64` *(not shipped)* | 8 | 6,378.1 | 35.35 | 917.8 | 7 | 1,118.8 | 3,901.8 | 507.7 | `71e35aae0d76` *(differs)* |

**Why the two remaining ceilings were not changed in this pellet:**
1. **`DRAIN_LAG = 24/64`:** Overlaps the `1.54 s` `instaparse.abnf/abnf-parser`
   unit (`ns=726`), saving another `0.6–1.1 s`, but changes drain-order local
   variable numbering (`__light0_l0` vs `__light0_l11`) and runtime key hash,
   breaking exact byte-identity against V8 unless changed globally across both
   engines.
2. **DFS postorder `idx - 1` serialization (`top = 3,873 ms` floor):**
   Analyzing Penpot's 922-namespace require DAG shows **368 namespaces
   (`3,400.8 ms` = 53% of top-level work)** directly `:require` `idx - 1`
   because `loader.ordered` is a DFS postorder traversal, whereas the true
   require-DAG critical path of top-level work is only **`501.1 ms`**.
   Speculative top-level execution cannot start `idx` until `idx - 1` is
   canonically published, leaving a `~3.87 s` coordinator top-level floor.
   Reordering `loader.ordered` (e.g. level/breadth-first topological order)
   would change canonical namespace emission order and therefore output bytes;
   it is a separate compiler architecture topic outside BBP worker policy.

---

## 3. Matched Before / After Scaling Curves (`LIGHT_CLJS_BBP_PGO=off`)

Measured back-to-back on the same host with identical `LIGHT_CLJS_BBP_PGO=off`
release binaries (`f7da6d39b` baseline vs this branch), `/usr/bin/time -p`
for aggregate `user + sys` CPU time, `--stats`, and 25 ms sampled concurrent
process-tree RSS (`tree`). Default `BBP_TRANSPORT=inprocess-bin` unless noted.

### 3.1 Penpot `app.main` (`--optimize none`, default budget, SHA `5f9530f57ed0`)

| `--jobs` | Before Wall (ms) | After Wall (ms) | Wall Δ | Before CPU (s) | After CPU (s) | Before Tree RSS | After Tree RSS | `eng` (B→A) | `util` (B→A) | `init` (B→A) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: | :---: |
| 1 | 15,811.4 | 15,725.6 | −0.5% | 22.90 | 22.61 | 488.6 MB | 490.9 MB | 0 → 0 | 0.000 → 0.000 | 0 → 0 |
| 2 | 10,118.4 | 10,172.3 | +0.5% | 24.17 | 24.28 | 539.4 MB | 540.0 MB | 1 → 1 | 0.672 → 0.673 | 145 → 144 |
| 4 | 10,382.9 | **8,283.7** | **−20.2%** | 25.59 | 30.55 | 584.7 MB | 694.9 MB | 1 → 3 | 0.278 → **0.609** | 347 → 937 |
| 8 | 10,737.9 | **7,266.0** | **−32.3%** | 27.26 | 34.71 | 653.4 MB | 924.7 MB | 1 → 7 | 0.122 → **0.371** | 347 → 2,012 |

Explicit `--macro-memory-limit 536870912` (`512 MiB`) comparison on `app.main --optimize none`:

| `--jobs` | Before Wall (ms) | After Wall (ms) | Wall Δ | Before CPU (s) | After CPU (s) | Before Tree RSS | After Tree RSS | `eng` (B→A) | `util` (B→A) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: |
| 4 (`512M`) | 8,495.5 | 8,827.1 | +3.9%* | 30.56 | 31.20 | 710.8 MB | 707.5 MB | 3 → 3 | 0.458 → **0.591** |
| 8 (`512M`) | 8,226.0 | **7,347.3** | **−10.7%** | 31.12 | 34.87 | 738.5 MB | 902.5 MB | 3 → 7 | 0.207 → **0.369** |

*\*Single-run variance on Penpot `app.main` is ±3–4%; default `256 MiB` at `--jobs 4` ran in `8,283.7 ms`.*

Context vs V8 baseline (`bbp-vs-v8-baselines.md`, `--jobs 4` `9,018.8 ms` wall / `751.6 MB` tree RSS): even with `PGO=off`, BBP at default `--jobs 4` (`8,283.7 ms`, `694.9 MB`) and `--jobs 8` (`7,266.0 ms`, `924.7 MB`) is now **faster than V8 `--jobs 4`** on Penpot `app.main --optimize none`.

### 3.2 Penpot `app.main` (`--optimize advanced --pseudo-names --elide-asserts`, default budget, SHA `fa91667137f5`)

| `--jobs` | Before Wall (ms) | After Wall (ms) | Wall Δ | Before CPU (s) | After CPU (s) | Before Tree RSS | After Tree RSS | `eng` (B→A) | `util` (B→A) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: |
| 1 | 16,793.4 | 16,620.9 | −1.0% | 23.86 | 23.61 | 615.7 MB | **596.6 MB** | 0 → 0 | 0.000 → 0.000 |
| 2 | 11,001.8 | 11,016.0 | +0.1% | 25.27 | 25.32 | 682.5 MB | 705.7 MB | 1 → 1 | 0.774 → 0.777 |
| 4 | 11,359.8 | **9,285.8** | **−18.3%** | 27.36 | 32.25 | 712.5 MB | 743.0 MB | 1 → 3 | 0.279 → **0.540** |
| 8 | 11,202.4 | **8,094.8** | **−27.7%** | 28.04 | 36.27 | 795.0 MB | 887.9 MB | 1 → 7 | 0.123 → **0.362** |

Context vs V8 baseline (`--jobs 4` `9,730.4 ms` wall / `935.7 MB` tree RSS): BBP `PGO=off` now beats V8 at both `--jobs 4` (`9,285.8 ms`, `193 MB` lower RSS) and `--jobs 8` (`8,094.8 ms`, `48 MB` lower RSS).

### 3.3 Penpot `app.render` (`--optimize none`, default budget, SHA `1bcfa3c4eb59`)

| `--jobs` | Before Wall (ms) | After Wall (ms) | Wall Δ | Before CPU (s) | After CPU (s) | Before Tree RSS | After Tree RSS | `eng` (B→A) | `util` (B→A) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: |
| 1 | 1,970.2 | 1,992.3 | +1.1% | 3.08 | 3.11 | 268.6 MB | **253.9 MB** | 0 → 0 | 0.000 → 0.000 |
| 2 | 1,296.4 | 1,338.6 | +3.3% | 3.35 | 3.46 | 286.8 MB | **272.1 MB** | 1 → 1 | 0.820 → 0.808 |
| 4 | 1,216.2 | **1,101.7** | **−9.4%** | 3.69 | 4.48 | 329.7 MB | 363.1 MB | 1 → 3 | 0.342 → **0.622** |
| 8 | 1,255.5 | **1,158.8** | **−7.7%** | 4.02 | 5.75 | 347.1 MB | 499.7 MB | 1 → 7 | 0.161 → **0.364** |

Note: `app.render` has only 268 namespaces and saturates at `--jobs 4` (`1.81×`
over `--jobs 1`); at `--jobs 8`, starting 7 engines (`184 ms` startup, `1,109`
inits) costs slightly more than the extra parallelism saves on a ~1.1 s build.
Streaming `install_inprocess` + `trim_memory()` cut `j=1`/`j=2` RSS by
**−14.7 MB** (`268.6 → 253.9 MB`, `286.8 → 272.1 MB`).

### 3.4 `generated-200k` (`cljs-200k`, form-graph path, default budget, SHA `f0d2e37e686e`)

| `--jobs` | Before Wall (ms) | After Wall (ms) | Wall Δ | Before CPU (s) | After CPU (s) | Before Tree RSS | After Tree RSS | `eng` (B→A) | `util` (B→A) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: |
| 1 | 5,109.1 | 5,149.6 | +0.8% | 5.07 | 4.99 | 618.5 MB | 615.5 MB | 0 → 0 | 0.000 → 0.000 |
| 2 | 3,543.4 | 3,580.0 | +1.0% | 5.50 | 5.54 | 701.4 MB | 697.1 MB | 1 → 1 | 0.618 → 0.618 |
| 4 | 2,344.2 | 2,343.6 | −0.0% | 6.64 | 6.67 | 730.4 MB | 744.2 MB | 3 → 3 | 0.659 → **0.967** |
| 8 | 1,602.8 | **1,586.5** | −1.0% | 7.75 | 7.72 | 795.8 MB | 783.3 MB | 7 → 7 | 0.598 → **0.909** |

On the immutable form-graph path, `generated-200k` already scaled `3.25×` at
`--jobs 8` (`5.15 s → 1.59 s`) under the shared 64 MiB default budget;
including `UnitJob::Namespace` in `counters.unit_ns` now accurately reports
its `0.967` (`j=4`) / `0.909` (`j=8`) worker utilization.

### 3.5 Logseq Status & Output Verification

- **Logseq:** No staged Logseq corpus (`roots.edn`/`workload.edn` plus offline
  library archive cache) is present locally (only `upstream.tar.gz` exists in
  `target/bbp-work/logseq-pin15`, matching `bbp-vs-v8-baselines.md`; network
  fetches are out of scope for offline verification).
- **Determinism & correctness verified:**
  - Exact byte-identical SHA-256 across `--jobs 1/2/4/8` and before/after:
    - Penpot `app.main --optimize none`: `5f9530f57ed0...` (`node --check` pass)
    - Penpot `app.main --optimize advanced`: `fa91667137f5...` (`node --check` pass)
    - Penpot `app.render --optimize none`: `1bcfa3c4eb59...` (`node --check` pass; `BBP_TRANSPORT=subprocess-bin --jobs 4` identical)
    - `generated-200k --optimize advanced`: `f0d2e37e686e...` (`node --check` pass, `check-waste.bb --strict` pass, Node execution `484264` == `oracle.bb 42 3`)
