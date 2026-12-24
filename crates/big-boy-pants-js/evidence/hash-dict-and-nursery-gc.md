# Hash-Indexed Dictionary Objects and Generational Nursery GC in BBP

Investigation for `light-cljs-1316` (`bbp-10x-speedup` sequence P5) on Apple M3 Ultra (macOS arm64), base `51db8ff56` (`perf/improve-compiler-speed`), matched `LIGHT_CLJS_BBP_PGO=off` release builds.

## Executive Summary

1. **Per-dictionary hash indexes (landed in `4d82df228`):**
   - Penpot `app.main` has only **19 live dictionary-mode objects** (`max=721` keys, `6` with ≥64 keys), issuing `2,087,950` dictionary lookups (`97.28%` `dictionary_sites` hint hits, `52,794` scan hits taking `11,331,245` scan steps, `3,942` scan misses taking `46,036` steps). By contrast, `find_own` handles `55,386,581` **shape-mode** lookups (`86.68%` `shape_sites_cache` hits, `7,375,221` misses — 26.5× more calls than dictionary mode).
   - Adding disposable heap-local open-addressed hash indexes (`Heap.dict_dir` + `Heap.dict_buckets`, capped at 256 KiB, lazily built at ≥16 keys, zero `Node`/`Property`/snapshot/fork changes) gives **2.92×–6.08×** speedup on 1,000–2,000-key dictionary miss microbenchmarks, **−1.22% `trace.engine-ms` / −0.80% wall** on Penpot `app.render`, and **−0.84% `trace.engine-ms` / −1.14% wall** with **−3.0 MB child peak RSS** (`85.72 → 82.72 MB`) on Penpot `app.main`, with byte-identical emitted JS.
2. **Remembered-set generational nursery GC (prototyped, benchmarked, not landed ahead of Method JIT):**
   - Penpot `app.main` runs **214 stop-the-world collections** totaling **754.58 ms** (~4.5% of `trace.engine-ms`; `p50=2.92 ms`, `p99=19.41 ms`, `max=33.78 ms`) across ~2.0 GB of allocation churn (`21.97M` nodes, `102.67M` values, `5.62M` strings). The weak generational hypothesis holds strongly: **94.4% of young nodes and 94.9% of young values die** before their first GC, whereas **83.8%–98.3% of old rows survive**, and old→young remembered sets are tiny (avg **8.4 node cards** and **69.0 value cards** per GC). All 9 large `compare-eval.bb` expressions trigger **0 GCs** (staying below the 6 MiB initial `growth_interval`).
   - A full working remembered-set generational nursery prototype (`reclaim_minor` + 64-row card bitmaps + write barriers + `NurseryBump`) passed all layout/bitmap/cache/fork/snapshot-worker tests and produced byte-identical Penpot `app.render` and `app.main` outputs. It cut GC time by **−36.9%** on `app.render` (`54.23 → 34.24 ms`, engine **−4.9%** / wall **−4.7%**) and **−32.2%** on `app.main` (`754.58 → 511.87 ms`, max pause **−38.8%** `33.78 → 20.66 ms`, GC CPU samples down ~3×).
   - However, on `app.main`, end-to-end `trace.engine-ms` regressed slightly (**+0.40%**, `16026.9 → 16090.6 ms`) and child peak RSS rose **+4.6 MB** on `app.main` (`78.89 → 83.53 MB`) and **+15.2 MB** on `app.render` (`31.80 → 46.97 MB`), because inlined interpreter write barriers on non-pointer `node_mut` writes, `pack_arrays`/mid-slice major fallbacks (65 major GCs), and larger L2/L3 working sets between major GCs offset the 243 ms GC savings. Keeping the interpreter barrier-free today and adopting this design alongside P9 (ARM64 Method JIT, where inline bump allocation delivers the large mutator win) is the right engineering tradeoff.

---

## Part 1: Dictionary Lookup Profiling & Hash-Indexed Dictionary Objects

### 1.1 Measured `find_own` Profile (Baseline `51db8ff56`)

Instrumented release binary (`LIGHT_CLJS_BBP_PGO=off`, `BBP_JIT=stats`) on staged Penpot (`--esm --no-cache --optimize none --jobs 1`) and `compare-eval.bb`:
*(Note: No staged offline Logseq corpus exists in this checkout; `target/bbp-work/logseq-pin15` contains only `upstream.tar.gz`, consistent with [bbp-vs-v8-baselines.md](bbp-vs-v8-baselines.md).)*

| Workload | Dict lookups | Hint hits | Scan hits (steps, avg) | Scan misses (steps) | Live dict objs (≥64 / ≥256 / max) | Shape lookups (`shape_sites_cache` hits) |
| --- | ---: | ---: | ---: | ---: | --- | ---: |
| Penpot `app.main` (922 ns, 94,005 macro calls) | 2,087,950 | 2,031,214 (97.28%) | 52,794 (11,331,245; 214.6) | 3,942 (46,036) | 19 (6 / 4 / 721; top: 721, 695, 288, 275, 142, 94) | 55,386,581 (48,011,360; 86.68%) |
| Penpot `app.render` (268 ns, 27,068 macro calls) | 109,014 | 103,169 (94.64%) | 4,977 (1,057,410; 212.5) | 868 (9,857) | 19 (6 / 3 / 721; top: 721, 695, 288, 142, 113, 94) | — |
| `compare-eval.bb` (`large-map-lookup`) | 10,181 | 10,111 (99.31%) | 70 | 0 | small | — |
| `compare-eval.bb` (other 8 large cases) | 108–151 | — | — | — | small | — |

**Dictionary size distribution on Penpot `app.main`** (`appends=106,491`, `deletes=177`, `converts=11`, `regrows=53,040`, `map_hints_set=1,032,417`):

| Key-count bucket | Hits | Misses | Linear scan steps | Share of scan steps |
| --- | ---: | ---: | ---: | ---: |
| `<16` | 273 | 3,596 | 4,901 | 0.04% |
| `16..63` | 191 | 86 | 3,051 | 0.03% |
| `64..127` | 829,051 | 113 | 655,836 | 5.76% |
| `128..255` | 964,000 | 128 | 855,685 | 7.52% |
| `256..511` | 11,236 | 19 | 1,242,373 | 10.92% |
| `512..1023` | 279,257 | 0 | 8,615,435 | **75.73%** |
| `1024+` | 0 | 0 | 0 | 0.00% |

**Key diagnostic insight:** `source_find_own_g6` appeared #5/#6 in `sample` primarily because of **shape-mode lookups** (`55.39M` calls, `7.38M` `shape_sites_cache` misses), not dictionary scans (`2.09M` calls). Within dictionary mode, the shared 4,096-entry `dictionary_sites` table thrashed (`1.03M` overwrites), causing `11.38M` scan steps concentrated in the top 4 objects (sizes `721, 695, 288, 275`).

### 1.2 Implementation (`4d82df228`)

Added disposable heap-local open-addressed hash indexes in `source_vm.goose`, `reclaim.goose`, `session_common.goose`, and `cache_limits_tests.goose`:
- **Storage:** `Heap.dict_dir: DictIndex[>..]` (256 fixed slots, keyed by `(object, keys_start, revision, count, bucket_start, bucket_mask)`) and `Heap.dict_buckets: u32[>..]` (power-of-two linear-probing tables storing `offset + 1`, capped at `65,536` `u32` = 256 KiB total).
- **Gating & limits:** Lazily populated when `count >= 16` (`dict_hash_min`) and `heap.dictionary_sites.len == shape_sites && heap.fault == Fault.None`. Counted in `retained(heap)`. Cleared on `reclaim` and `clear_lookup_indexes`.
- **Incremental maintenance:** `dict_index_append` inserts newly appended keys in O(1) until 75% load; `dict_index_invalidate` bumps `heap.dictionary_revision` on delete/regrow. Both positive lookups and negative lookups (misses) resolve in O(1) without touching `Node`, `Property`, `snapshot.goose`, `application_fork.goose`, or metered execution.

### 1.3 Before / After Timings (`51db8ff56` vs `4d82df228`, `LIGHT_CLJS_BBP_PGO=off`)

| Benchmark | Base (`51db8ff56`) | Hash-dict (`4d82df228`) | Delta / Speedup | Output SHA-256 |
| --- | ---: | ---: | ---: | --- |
| Synthetic 1,000-key hits (50k lookups) | 29.59 ms | 28.86 ms | **1.03×** | exact |
| Synthetic 1,000-key misses (50k lookups) | 107.41 ms | 36.80 ms | **2.92×** | exact |
| Synthetic 2,000-key hits (100k lookups) | 45.17 ms | 39.68 ms | **1.14×** | exact |
| Synthetic 2,000-key misses (100k lookups) | 339.45 ms | 55.87 ms | **6.08×** | exact |
| Penpot `app.render` (3 interleaved pairs, `--jobs 1`) wall | 2,991.9 ms | 2,968.0 ms | **−0.80%** | `1bcfa3c4eb59` (identical) |
| Penpot `app.render` `trace.engine-ms` | 1,663.7 ms | 1,643.4 ms | **−1.22%** | `1bcfa3c4eb59` |
| Penpot `app.render` child peak RSS | 33.18 MB | 33.33 MB | +0.15 MB | — |
| Penpot `app.main` (2 interleaved pairs, `--jobs 1`) wall | 21,352.6 ms | 21,110.1 ms | **−1.14%** | `70e9838c6c18` (identical) |
| Penpot `app.main` `trace.engine-ms` | 16,066.6 ms | 15,932.0 ms | **−0.84%** | `70e9838c6c18` |
| Penpot `app.main` CPU / child peak RSS | 21.50 s / 85.72 MB | 21.31 s / 82.72 MB | **−0.88% / −3.00 MB** | — |
| Eval: 2,000-key map reduce (`20k` gets) | 172.8 ms | 171.2 ms | −0.9% | `19990000` (identical) |
| Eval: `(count (filter even? (map inc (range 50000))))` | 144.7 ms | 135.7 ms | −6.2% | `25000` (identical) |

---

## Part 2: GC Profiling & Generational Nursery Investigation

### 2.1 Baseline GC Profile (`reclaim.goose` on `51db8ff56`)

| Workload | GCs | Total GC time | Pause min / p50 / p90 / p99 / max | Phase breakdown (`roots / trace / num / slide / post`) | `rehashes` |
| --- | ---: | ---: | --- | --- | ---: |
| Penpot `app.main` (`--jobs 1`) | 214 | 754.58 ms (~4.5% engine) | 1.36 / 2.92 / 4.53 / 19.41 / 33.78 ms | 134.17 (17.8%) / 309.40 (41.0%) / 30.59 (4.1%) / 228.13 (30.2%) / 52.29 ms (6.9%) | 1,170 |
| Penpot `app.render` (`--jobs 1`) | 29 | 54.23 ms (~3.3% engine) | max 2.95 ms | — | — |
| `compare-eval.bb` (all 9 large cases) | **0** | 0.00 ms | — | Total allocations <1.1 MB < 6 MiB initial `growth_interval` | 0 |

**Per-table allocation churn and generational survival on Penpot `app.main` (GCs 2..214):**

| Table | Total allocated | Old-gen survival | Young-gen survival (mortality) | Old→young edges / GC (avg) | Dirty 64-row cards / GC (avg / max) |
| --- | ---: | ---: | ---: | ---: | --- |
| `nodes` (48 B/row) | 21.97M (~1.05 GB) | **83.82%** (6.10M / 7.27M) | **5.60%** (94.4% die young) | 16.0 rows | 8.4 / 253 |
| `values` (8 B/row) | 102.67M (~821 MB) | **93.81%** (70.47M / 75.12M) | **5.13%** (94.9% die young) | 2,046.6 rows | 69.0 / 266 |
| `properties` (24 B/row) | 433.9k (~10 MB) | **91.36%** | **2.59%** (97.4% die young) | 0.8 rows | 0.3 / 4 |
| `strings` + `latin1`/`units` | 5.62M hdrs, 54.26M L1, 23k U16 | **98.33%** (8.23M / 8.37M) | **3.75%** (96.3% die young) | — | — |

Total churn across the `app.main` build is **~2.0 GB (~120 MB/s)**. A transient compilation spike (GCs #156–#161) grew the live set to 410k nodes (`106.4 ms` across 6 GCs, peak pause `33.78 ms`) before collapsing to 52k nodes on GC #162.

### 2.2 Remembered-Set Generational Nursery Design

BBP's append-only parallel tables (`Heap.nodes`, `values`, `properties`, `strings`, `latin1`, `units`, `accessors`, `conts`) naturally support an **in-place generational split** without changing `Node`/`Property` layouts or snapshot/fork serialization:

1. **Generation boundary (`Heap.nursery.floor: Tops`):**
   - Rows `< floor` are **old** (stationary during minor GC); rows `>= floor` are **young** (compacted by `reclaim_minor` using the existing order-preserving sliding compactor).
   - `arm_nursery(heap, base_floor)` sets `floor = max(tops(heap), base_floor)` and zeros three compact bitmaps on `root struct Heap`: `nursery_{node,value,prop}_cards: u64[>..]` (1 bit per 64 rows = 1 u64 word per 4,096 rows; ~40 KiB total for a 10M-row heap).
   - `accessors` and `conts` are small enough to scan directly on minor GC; `shapes` and `constants` are append-only, so minor GC scans only `[nursery.floor.shapes..]` and `[nursery.constants..]`.
2. **Centralized write barriers:**
   - All VM heap mutations flow through `node_mut`/`set_node`, `set_slot`, `property_mut`/`set_property_row`, and `set_cont`.
   - Barrier check: `if row < heap.nursery.floor.<table_> { mark_card(cards, row); }` (further gated on `v.is_heap_ref()` for `set_slot` and `set_property_row`).
3. **Minor collection (`reclaim_minor`) & major promotion:**
   - Marks only dirty old-gen cards + job roots + young `shapes`/`constants`, traces only rows `>= nursery.floor`, slides only dirty old-gen cards (relinking old→young edges) and young rows `>= nursery.floor`, and rehashes only dirty old-gen + young `Collection` nodes.
   - Re-arms `nursery.floor` at the post-compaction tops (tenuring survivors in place with zero copy outside the normal slide).
   - Falls back to full major `reclaim` when `live > major_threshold`, `live + jit > grant`, `job.pack_arrays`, `heap.omitted != 0`, `heap.fills.len != 0`, or new `ArrayBuffer`s were allocated (`heap.buffer_end != nursery.buffer_end`).
4. **Snapshot, fork, and metered-execution compatibility:**
   - Card bitmaps and `Nursery` metadata are ephemeral heap-local state (never serialized). `snapshot::restore`, `application_fork`, and `clear_lookup_indexes` call `clear_nursery(heap)` before truncating or copying tables; `application.goose` re-arms the nursery after `RESTORE` and major GC.
   - Metered/sandboxed execution (`compiler_session` / form-graph workers) never arms the nursery (`nursery.floor` stays 0), leaving metered `work` and GC-boundary parity 100% untouched.

### 2.3 Prototype Measurements & Decision

We implemented and verified the full prototype above (passing `node_layout_tests`, `bitmap_array_tests`, `cache_limits_tests` + new `generational_nursery` unit test, `application_fork_tests`, `completed_demand_tests`, `collection_direct_tests`, `collection_probe_tests`, `jit_tests`, `prototype_cache_tests`, `snapshot_error_tests`, `snapshot_workers`, `artifact_tests`, `effects_tests`, `macro_tests`, `scheduler_tests`).

**Interleaved A/B comparison (`LIGHT_CLJS_BBP_PGO=off`, byte-identical outputs):**

| Workload | Variant | GCs (minor / major) | Total GC time (max pause) | Wall time | `trace.engine-ms` | Child peak RSS |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Penpot `app.render` (2 pairs) | `dict` (`4d82df228`) | 29 major | 54.23 ms (2.95 ms) | 3,044.8 ms | 1,651.7 ms | 31.80 MB |
| Penpot `app.render` (2 pairs) | prototype `BBP_NURSERY=off` | 29 major | — | 3,029.2 ms | 1,657.8 ms | 31.94 MB |
| Penpot `app.render` (2 pairs) | prototype `BBP_NURSERY=on` | **26 / 2** | **34.24 ms** (2.02 / 2.75 ms) | **2,902.8 ms (−4.7%)** | **1,571.5 ms (−4.9%)** | 46.97 MB (+15.2 MB) |
| Penpot `app.main` | `dict` (`4d82df228`) | 214 major | 754.58 ms (33.78 ms) | 21,275.1 ms | 16,026.9 ms | 78.89 MB |
| Penpot `app.main` | prototype `BBP_NURSERY=off` | 214 major | — | 21,257.4 ms | 15,967.5 ms | 79.00 MB |
| Penpot `app.main` | prototype `BBP_NURSERY=on` | **123 / 65** | **511.87 ms** (9.51 / 20.66 ms) | 21,528.8 ms (+1.2%) | 16,090.6 ms (+0.40%) | 83.53 MB (+4.6 MB) |

**Why the prototype was NOT landed ahead of P9 (Method JIT):**
1. While GC time fell **−32.2%** (`−242.7 ms`, max pause `−38.8%`, `sample` GC frames down ~3× from ~200 to ~66) on `app.main`, mutator time rose ~300 ms when active (`BBP_NURSERY=off` had 0.0% overhead, isolating the cost to active old-gen barrier hits + working-set expansion):
   - `node_mut` is used for non-pointer `Node` metadata updates (`length`, `count`, `flags`, `function`) as well as pointer writes, and inlining `mark_card` inside `inline fn node_mut`/`set_slot` bloated hot interpreter paths.
   - `app.main` hit `job.pack_arrays` (`heap.nodes.len >= 131072 && next_collection >= grant`) and mid-slice `run_slice` `reclaim(job)` calls, causing 65 major GCs instead of ~6–10.
   - Deferring major GC by 12–24 MiB grew child peak RSS by +4.6 MB on `app.main` and +15.2 MB (+47%) on `app.render`, reducing L2/L3 cache locality for the interpreter.
2. In the current interpreter (~4.5% GC time), the ceiling for generational GC alone is ~2–3% total engine time. Its primary strategic payoff is **enabling inline bump-pointer allocation in P9 (ARM64 Method JIT)**. We therefore reverted the prototype code cleanly so `perf/improve-compiler-speed` keeps only the proven hash-dictionary win (`4d82df228`, faster and lower RSS) with zero interpreter barrier tax.

---

## Part 3: Concrete ARM64 Method JIT Inline Bump-Allocation ABI (for P9)

Because Goose's `Heap.nodes: Node[>..]` and `Heap.values: Value[>..]` reside on **2 GiB non-relocating virtual-memory data stacks** (`gs_stack`), their base pointers (`nodes_base`, `values_base`) are **invariant across the entire lifetime of a realm**. A Method JIT can therefore bump-allocate directly into the young suffix `[nursery.floor .. limit)` with zero per-table `exhausted()` / `gs_stack_grow` calls on the fast path.

### 3.1 JIT-Visible Bump State

Pass a 48-byte `NurseryBump` struct (pinned in a callee-saved register, e.g. `x20`, or on the JIT frame header) into compiled JS functions:

```c
struct NurseryBump {
    Node*     nodes_base;    // +0:  fixed base of Heap.nodes data stack
    Value*    values_base;   // +8:  fixed base of Heap.values data stack
    u64*      node_cards;    // +16: base of Heap.nursery_node_cards (valid while active)
    u64*      value_cards;   // +24: base of Heap.nursery_value_cards
    u32       node_cur;      // +32: synchronized with Heap.nodes.len on JIT entry/exit
    u32       node_limit;    // +36: min(committed_cap, margin_limit, grant_row_cap)
    u32       value_cur;     // +40: synchronized with Heap.values.len on JIT entry/exit
    u32       value_limit;   // +44: min(committed_cap, margin_limit, grant_row_cap)
    u32       old_nodes;     // +48: Heap.nursery.floor.nodes (0 when nursery inactive)
    u32       old_values;    // +52: Heap.nursery.floor.values (0 when nursery inactive)
};
```

- **Pre-reservation on JIT entry:** Before entering JIT code, ensure `nodes.cap >= node_limit` and `values.cap >= value_limit` (using one `reserve` check for a bounded chunk, e.g. 4,096 nodes + 16,384 values ≈ 320 KiB, capped by `grant` and `limits`). Inside the JIT chunk, `node_cur < node_limit` guarantees both physical backing and memory-grant compliance without touching `table_bytes()`.
- **Synchronization:** On normal JIT return, C-helper slow call, or OSR/safepoint exit, write `node_cur` → `heap.nodes.len` and `value_cur` → `heap.values.len` (2 stores).

### 3.2 Inline ARM64 Allocation Sequence (6 Instructions)

Allocating an object with `K` inline/overflow value slots (e.g., a ClojureScript `PersistentVector`/`Keyword`/`List` node of fixed shape `S`):

```arm64
; 1. Bump node row (1 Node = 48 B)
ldr   w0, [x20, #32]        ; w0 = node_cur (new object row ID)
ldr   w1, [x20, #36]        ; w1 = node_limit
add   w2, w0, #1
cmp   w2, w1
b.hi  slow_alloc_node       ; cold out-of-line: sync cursors, run reclaim_minor / refill chunk
str   w2, [x20, #32]        ; commit node_cur

; 2. Bump K value slots (when K > 0)
ldr   w3, [x20, #40]        ; w3 = value_cur
ldr   w4, [x20, #44]        ; w4 = value_limit
add   w5, w3, #K
cmp   w5, w4
b.hi  slow_alloc_values     ; rolls back w0 or refills value chunk
str   w5, [x20, #40]        ; commit value_cur

; 3. Initialize Node (3x stp) and K Value slots directly at nodes_base + w0*48, values_base + w3*8
;    NO write barrier needed: w0 >= old_nodes and w3 >= old_values by construction!
```

### 3.3 Inline ARM64 Card-Marking Write Barrier (Young-Skip Fast Path)

For mutating an existing object's value slot `w_row` with value `x_val`:
- **Initializing stores** (freshly bump-allocated in the same basic block before any safepoint) require **zero barrier** because the JIT knows `w_row >= old_values`.
- **General stores** pay only **2 instructions** on the common young-object path (~95% of writes):

```arm64
ldr   w1, [x20, #52]        ; w1 = old_values (0 when nursery inactive)
cmp   w_row, w1
b.hs  .Lskip_barrier        ; young row (or nursery inactive): 95%+ taken
; Cold out-of-line (or inline 4-insn): test heap-ref tag on x_val, set bit (w_row >> 6) & 63
; in value_cards[w_row >> 12]
bl    bbp_mark_value_card_cold
.Lskip_barrier:
```

- **Key lesson from the interpreter prototype for P9:** Separate pointer-mutating `Node` writes from scalar-field updates (`length`, `count`, `flags`), keep card marking out-of-line (`bl cold`), and route mid-slice `heap.reclaim` + `pack_arrays` cleanly through `reclaim_minor` with an adaptive `major_threshold` (e.g. `major_live + max(6 MiB, (major_live - initial) / 3)`) so RSS stays tight while minor GC absorbs 90%+ of allocations.
