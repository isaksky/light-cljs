# Track B Progress — Analyzer O(N²) Elimination & Zero-Clone `Shared<T>` Parallel Compilation

- **Branch**: `feat/blood-trackb-analyzer-par` (base commit `32549baf7`)
- **Strict boundaries**: `src/` and `crates/` completely unmodified (`git diff --stat -- src/ crates/` empty); zero forbidden `.blood` files edited.

## Task Summary

1. **O(1) record constructor arity lookup (`analyzer_forms.blood`, `analyzer_state.blood`, `analyzer_protocols.blood`, `analyzer.blood`)**:
   - Replaced the O(E) `0..a.program.exprs.len()` scan in `an_record_constructor_args` with an O(1) `record_field_counts: Map<u64, u64>` lookup (`an_record_field_count` + `an_is_record_constructor`).
   - Populated on `.DefType` emission and across all 4 `install_cached_namespace*` entrypoints via `index_deftypes_range`, and carried through `CompactResolutionSnapshot`, `publish_overlay_namespace`, and `DeferredUnitJob`.
2. **Sparse deferred-unit snapshots & global indexes (`analyzer.blood`, `analyzer_state.blood`, `analyzer_protocols.blood`, `analyzer_forms.blood`, `analyzer_warnings.blood`, `namespace_publication.blood`)**:
   - Replaced full `Vec<Option<ExprId>>` / `Vec<bool>` clones (`meta_snapshot` / `declared_snapshot` over all `program.globals.len()`) with sparse `GlobalMutation` undo/restore logs + `hidden_globals` windows and O(delta) `na_sync_global_meta_flags` (`global_meta_flags`, `declared_arglists`, `dirty_meta_globals`).
   - Eliminated O(G) scans in `ns-interns`/`ns-publics` (`an_expand_namespace_reflection`) via `ns_globals: Map<str, Vec<u64>>`, plus `loaded_namespaces`, `js_globals_index`, and O(K) `has_any_global_key_since` / `has_any_key_since_idx`.
   - Switched `extend_arities` in `analyzer_warnings.blood` from `get_cloned(g)` to `arities.remove(g)`.
3. **Demand-driven deferred draining (`analyzer.blood`, `compiler.blood`)**:
   - Added `needs_macro_drain` / `inp_needs_macro_drain` so namespaces only drain pending deferred units when actually required by a macro or compile-half dependency rather than draining unconditionally whenever macros exist.
   - Added `submit_pending_deferred_batch` in `compiler.blood` to batch deferred-unit submission (avoiding per-namespace snapshot churn on wide DAGs while keeping narrow DAG workers fed) and cached `known_macros` by `macro_version` (invalidated on `analyze_one`, drain, and cached macro install).
4. **Zero-clone `Shared<CompactResolutionSnapshot>` parallel compilation (`analyzer_state.blood`, `program_fragment.blood`, `namespace_publication.blood`, `compiler.blood`)**:
   - Replaced per-job `clone_program(...)` in `namespace_publication.blood` with immutable `std.sync.Shared<CompactResolutionSnapshot>` (`SharedWaveSnapshot`, `NamespaceJob`, `DeferredUnitJob` sharing via O(1) `snap.base.share()`), `service ResolutionBase` (`Empty` and `SharedOverlay` layers), and delta-only `append_delta_published` (+304 lines in `program_fragment.blood`).
   - Removed the O(E) stub `.DefType` loop from `compact_resolution_snapshot` and made `PublishedIds.identity` `priv`.
   - Wrapped all public `NamespaceAnalysis` entrypoints in `provide { ResolutionBase.Empty }` to preserve backward-compatible signatures without adding `needs`.
5. **BBPS engine-worker session wiring (`parallel_top_level.blood`, `compilation_session.blood`, `compilation_session_overlay.blood`, `compilation_session_pool.blood`, `compiler.blood`)**:
   - Wired `CompilationSession.with_bbps_engine` (delegating `max_eng == 0` to `CompilationSession.new(slots)`), lazy `NamespaceAnalysis.capture_engine_snapshot`, `EngineSnapOpt`, `TopLevelWorkFlags` / `TopLevelWorkItem`, `PoolWorkItem` (`top_level` / `deferred_unit`), and `EngineWorkerSlot` fork/reuse/retire inside `run_pool_worker`.
   - Added `local_defs_dirty` bail guard and `entered_engine = true` tracking in `an_expand_macro` / `an_expand_quoted_source`, plus `an_protocol_metadata` / `an_defmacro_form` coordinator-bail guards.
   - Fixed pre-existing `catalog_claim` race in `compilation_session_overlay.blood` (`if st == .Running { return .None }`).
   - Added 5 Track B tests in `experiments/blood-cljs/src/stage8_an_par_tests.blood`.

## Modified & Added Files

- Modified (allowed Track B files only):
  - `experiments/blood-cljs/src/analyzer.blood`
  - `experiments/blood-cljs/src/analyzer_forms.blood`
  - `experiments/blood-cljs/src/analyzer_protocols.blood`
  - `experiments/blood-cljs/src/analyzer_state.blood`
  - `experiments/blood-cljs/src/analyzer_warnings.blood`
  - `experiments/blood-cljs/src/compilation_session.blood`
  - `experiments/blood-cljs/src/compilation_session_overlay.blood`
  - `experiments/blood-cljs/src/compilation_session_pool.blood`
  - `experiments/blood-cljs/src/compiler.blood`
  - `experiments/blood-cljs/src/namespace_publication.blood`
  - `experiments/blood-cljs/src/parallel_top_level.blood`
  - `experiments/blood-cljs/src/program_fragment.blood`
- Added:
  - `experiments/blood-cljs/src/stage8_an_par_tests.blood`
  - `experiments/blood-cljs/PROGRESS_TRACKB.md`

## Before (`32549baf7`) vs After Benchmarks

### `stage3b` (parse + analyze 119 standalone fixtures, 5 iters after 1 warmup)
| Run | Blood `avg_ms` | Rust `avg_ms` | Checksum |
| --- | ---: | ---: | ---: |
| Before (`32549baf7`) | 69.170 ms | 27.854 ms | 26905 |
| After (`feat/blood-trackb-analyzer-par`) | **55.860 ms** (1.24x faster) | 24.537 ms | 26905 |

### Multi-core Scaling (median of 5)
| Suite | Jobs | Blood Before | Blood After | Speedup vs Before | Rust After | Blood/Rust Ratio |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `wide-dag-48` (50 ns) | 1 | 37.2 ms | **30.1 ms** | 1.24x | 13.6 ms | 0.45x |
| `wide-dag-48` (50 ns) | 2 | 282.3 ms | **31.5 ms** | **8.96x** | 12.3 ms | 0.39x |
| `wide-dag-48` (50 ns) | 4 | 363.2 ms | **26.6 ms** | **13.65x** | 10.8 ms | 0.41x |
| `wide-dag-48` (50 ns) | 8 | 439.5 ms | **31.3 ms** | **14.04x** | 11.3 ms | 0.36x |
| `heavy-defn-24` (25 ns) | 1 | 31.6 ms | **24.9 ms** | 1.27x | 8.2 ms | 0.33x |
| `heavy-defn-24` (25 ns) | 2 | 52.7 ms | **23.9 ms** | **2.21x** | 7.9 ms | 0.33x |
| `heavy-defn-24` (25 ns) | 4 | 56.4 ms | **21.3 ms** | **2.65x** | 7.6 ms | 0.36x |
| `heavy-defn-24` (25 ns) | 8 | 67.6 ms | **22.0 ms** | **3.07x** | 7.9 ms | 0.36x |
| `cache-warm-42ns` | 1 | 8.6 ms | **7.3 ms** | 1.18x | 8.7 ms | **1.19x** (faster than Rust) |
| `cache-warm-42ns` | 2 | 9.4 ms | **8.1 ms** | 1.16x | 8.5 ms | **1.05x** (faster than Rust) |
| `cache-warm-42ns` | 4 | 10.0 ms | **8.5 ms** | 1.18x | 7.9 ms | 0.92x |
| `cache-warm-42ns` | 8 | 10.8 ms | **8.5 ms** | 1.27x | 8.0 ms | 0.94x |
| `cache-cold-42ns` | 1 | 199.4 ms | **196.8 ms** | 1.01x | 49.0 ms | 0.25x |
| `cache-cold-42ns` | 4 | 214.1 ms | **200.7 ms** | 1.07x | 46.3 ms | 0.23x |

Both `wide-dag-48` (`30.1 ms` -> `26.6 ms` at `--jobs 4`) and `heavy-defn-24` (`24.9 ms` -> `23.9 ms` at `--jobs 2`, `21.3 ms` at `--jobs 4`, `22.0 ms` at `--jobs 8`) now achieve positive multi-core wall-clock speedup.

### `cache-cold-42ns` Macro Isolation Diagnostic
Replacing `(defmacro wrap2 ...)` with `(defn wrap2 ...)` on the same 42-namespace `par4` graph drops Blood runtime from ~`197 ms` to:
- `blood nomacro nocache j=1`: **15.9 ms** (`j=4`: **18.3 ms**)
- `blood nomacro cold j=1`: **68.2 ms** (`j=4`: **33.6 ms** vs Rust `44.5 ms` j=1 / `81.8 ms` j=4)

The remaining ~`180 ms` gap on `cache-cold-42ns` is caused by Track A's `macro_host.blood:queue_program_defs` re-emitting the entire program on macro expansion (out of Track B file boundaries), not analyzer/parallel publication overhead.

## Verification Gate

### Blood & Rust Checks
- `blood check --all-errors`: `ok: check` (exit 0)
- `blood test`: `ok listed=0 picked=312 executed=64 passed=312 failed=0 skipped=0 refused=0 cached=248` (exit 0)
- `blood lint`: **0 Track B findings** (`PublishedIds.identity` made `priv` and `submit_pending_deferred_batch` uses `for ... else`). Only 5 pre-existing legacy Stage 6PAR-1 `lint[unwired_export]` warnings remain because they are called exclusively by out-of-bounds `stage6_par1_tests.blood`:
  - `light_cljs.analyzer.NamespaceAnalysis.wave_snapshot`
  - `light_cljs.analyzer.WaveSnapshot.job`
  - `light_cljs.analyzer.NamespaceJob.analyze_overlay`
  - `light_cljs.program_fragment.compact_resolution_snapshot`
  - `light_cljs.program_fragment.append_published`
- `blood build light_cljs.cli.main -o target/blood_cljs`: `ok: built light_cljs.cli.main -> target/blood_cljs` (exit 0)
- `cargo check --quiet`: exit 0

### Static Profiles (`blood profile light_cljs.cli.main --static --fn <fn>`)
All 9 hot functions exited 0 with `brk #1: 0` and **0 nested-enum tag-remap traps**:
- `light_cljs.analyzer.an_record_constructor_args` (2 fns, 3.1 KiB, 832 insns, `brk #1: 0`)
- `light_cljs.analyzer.an_drain_deferred` (2 fns, 5.3 KiB, 1398 insns, `brk #1: 0`)
- `light_cljs.analyzer.an_expand_namespace_reflection` (4 fns, 13.3 KiB, 3418 insns, `brk #1: 0`)
- `light_cljs.analyzer.NamespaceJob.analyze_overlay_owned` (1 fn, 240 B, 60 insns, `brk #1: 0`)
- `light_cljs.analyzer.NamespaceAnalysis.publish_overlay_namespace` (1 fn, 3.2 KiB, 816 insns, `brk #1: 0`)
- `light_cljs.analyzer.analyze_deferred_unit_job` (2 fns, 7.6 KiB, 1963 insns, `brk #1: 0`)
- `light_cljs.analyzer.NamespaceAnalysis.drain_front_with_results` (1 fn, 12.2 KiB, 3113 insns, `brk #1: 0`)
- `light_cljs.program_fragment.append_delta_published` (8 fns, 12.8 KiB, 3387 insns, `brk #1: 0`)
- `light_cljs.compilation_session.run_pool_worker` (1 fn, 1.8 KiB, 464 insns, `brk #1: 0`)

### 0-Diff Oracles (10/10 PASS)
- `stage3b_oracle.bb`: PASS (`expr` 156/156, `multi-ns` 6/6, `standalone` 119/119, 0 diffs; Blood `55.860 ms` vs Rust `24.537 ms`, ck=26905)
- `stage6a_oracle.bb`: PASS (`suite` 136/136, `chunks` 76/416, `corpus` 112/448, 0 diffs; Blood `924.682 ms` vs Rust `558.843 ms`, ck=112637080)
- `stage6b_oracle.bb`: PASS (`suite` 96/96, `projects` 99/99, `cli` 22/22, 0 diffs; 23-project bench `jobs=1` Blood `419.840 ms` / Rust `550.529 ms`, `jobs=4` Blood `451.112 ms` / Rust `626.906 ms`, ck=1418437)
- `stage6o1_oracle.bb`: PASS (roundtrip 50,520 B, `blood-art-in-rust` 2/2, `rust-art-in-blood`, 0 diffs; decode-install `2.788 / 0.618 ms`, ck=5700)
- `stage6o2_oracle.bb`: PASS (`cli-cache` 4 modes 50,178 B each, `cli-edit` 50,178 B, 0 diffs; 8-ns cold `4.740 ms` / warm `0.560 ms` vs Rust `13.214 / 5.119 ms`, ck=22)
- `stage6s_oracle.bb`: PASS (0 diffs; `node-test-warm-5x` Blood `429.510 ms` / Rust `447.227 ms` `1.04x`, `config-release-warm-5x` Blood `36.107 ms` / Rust `38.495 ms` `1.07x`)
- `stage6_par1_oracle.bb`: PASS (`stage6_par1_tests` 4/4, `diamond-advanced` 49,390 B, stdout `"15,30,hi:L,yo:R,50"`, 0 diffs)
- `stage6_par2_oracle.bb`: PASS (`wide-dag-48-advanced` 50 ns 8,607 B stdout=`134928` ck=`9983470522215658236`, `wide-dag-48-warn` 984,864 B, 0 diffs)
- `stage6_par3_oracle.bb`: PASS (`heavy-defn-24-advanced` 25 ns 16,613 B stdout=`93630` ck=`873727682766006339`, `heavy-defn-24-warn` 993,910 B, 0 diffs)
- `stage6_par4_oracle.bb`: PASS (`cache-cold-42ns` 14,644 B stdout=`154408` ck=`2574237523729694556`, `cache-warm-42ns` 14,644 B, `cache-mixed-42ns` 14,645 B, 0 diffs)

## Notes for Stage 8D Cross-Track Wiring

1. **Track A (`macro_host.blood` incremental `sync_definitions` + BBPS snapshot/fork)**:
   - `compiler.blood` already calls `CompilationSession.with_bbps_engine`, lazily captures `NamespaceAnalysis.capture_engine_snapshot()` only when `na.has_macros()` and an `Engine` namespace is ready, shares it via `EngineSnapOpt`, and forks/reuses/retires `EngineWorkerSlot` inside `run_pool_worker`.
   - When Track A finishes incremental `sync_definitions` (fixing `queue_program_defs` full-program re-emission) and BBPS fork parity:
     - Enable `bbps_fork_available = true` on `EngineWorkerCapabilities` once `EngineWorkerSlot.fork_from_snapshot` calls Track A's fork entrypoint.
     - Keep Track B's `local_defs_dirty` bail guard in `an_expand_macro` / `an_expand_quoted_source` and `entered_engine` flag so workers bail cleanly to the coordinator whenever a macro reads un-synced local definitions.
     - Demand-driven `needs_macro_drain` in `compiler.blood` and `analyzer.blood` already avoids full-program drains on unrelated namespaces when macros are loaded.
2. **Returning `blood lint` to `ok: 0 lint findings`**:
   - Migrate `experiments/blood-cljs/src/stage6_par1_tests.blood` (outside Track B's file allowlist) from the 5 legacy Stage 6PAR-1 exports (`wave_snapshot`, `WaveSnapshot.job`, `analyze_overlay`, `compact_resolution_snapshot`, `append_published`) to `shared_wave_snapshot` + `SharedWaveSnapshot.job` + `analyze_overlay_owned` + `append_delta_published`, then remove those 5 legacy exports from `namespace_publication.blood` and `program_fragment.blood`.
