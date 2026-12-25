# Track 3 Progress — Parallel Compilation Engine (`feat/blood-parallel-compile`)

Branched from `feat/blood-lexer-parser` at `6ea36abda`.

## Baseline
- Commit: `6ea36abda`
- Blood tests: 259 passed

## Stage Summary

| Stage | Scope | Status | Blood Tests | Oracle / Determinism | Commit |
| --- | --- | --- | --- | --- | --- |
| 6PAR-1 | `program_fragment.blood` (`SharedPrefix`, `Publication`, `append_published`, `compact_resolution_snapshot`), `analyzer.blood` (`macro_version`, global lookup helpers), `namespace_publication.blood` (`WaveSnapshot`, `NamespaceJob`, `NamespacePublication`, `analyze_overlay`, `publish_overlay_namespace`) | Verified | 265 total (+4) | `stage6_par1_oracle.bb`: PASS (0 diffs, `diamond-advanced` 49,390 B, stdout `15,30,hi:L,yo:R,50`) | Stages 6PAR-1+2+3 |
| 6PAR-2 | `parallel_top_level.blood` (`ParallelTopLevel` DAG scheduler, `classify_top_level`, `extend_graph`, `select_dispatch_indices`, `reap_one`, `take_ready`, `note_published`, `run_top_level_worker`), `compiler.blood` (serial fast path + parallel `PoolTasks` channel pool) | Verified | 265 total (+4) | `stage6_par2_oracle.bb`: PASS (0 diffs, `wide-dag-48-advanced` 8,607 B `ck=9983470522215658236`, `r1=r4=b1=b2=b4=b8`; `wide-dag-48-warn` 984,864 B `j1=j4`) | Stages 6PAR-1+2+3 |
| 6PAR-3 | `compilation_session_types.blood` (664 LOC), `compilation_session_overlay.blood` (498 LOC), `compilation_session_pool.blood` (250 LOC, Track 1 BBPS v1 fork hook), `compilation_session.blood` (64 LOC coordinator facade), parallel deferred-unit snapshot/execution/merge in `namespace_publication.blood`, unified pool in `compiler.blood` | Verified | 271 total (+6) | `stage6_par3_oracle.bb`: PASS (0 diffs, `heavy-defn-24-advanced` 25 ns, 16,613 B, stdout `93630`, `ck=873727682766006339`, `r1=r4=b1=b2=b4=b8`; `heavy-defn-24-warn` 993,910 B `j1=j4`) | Stages 6PAR-1+2+3 |
| 6PAR-4 | Parallel `compile_cache` (sliding-window parallel manifest/decode, validated macro install fast path, batched parallel encode/publish, zero-pool warm fast path) | Pending | — | — | — |

## Stages 6PAR-1 + 6PAR-2 + 6PAR-3 Verification

### Blood Gate (`experiments/blood-cljs`)
- `blood check --all-errors`: `ok: check`
- `blood test`: `ok listed=0 picked=271 executed=41 passed=271 failed=0 skipped=0 refused=0 cached=230`
- `blood lint`: `ok: 0 lint findings`
- `blood build light_cljs.cli.main -o target/blood_cljs`: `ok: built light_cljs.cli.main -> target/blood_cljs`

### Static Profiles (`blood profile light_cljs.cli.main --static --fn <fn>`)
Zero nested-enum tag-remap traps (`brk #1: 0`) across all 11 profiled functions:
- `light_cljs.program_fragment.append_published`: `brk #1: 0`
- `light_cljs.program_fragment.compact_resolution_snapshot`: `brk #1: 0`, 16.4 KiB, 4208 insns, 6 LoopTrap bounds checks
- `light_cljs.analyzer.NamespaceJob.analyze_overlay`: `brk #1: 0`, 12.9 KiB, 3323 insns, 6 LoopTrap bounds checks
- `light_cljs.analyzer.NamespaceAnalysis.publish_overlay_namespace`: `brk #1: 0`, 5.7 KiB, 1456 insns, 16 LoopTrap bounds checks
- `light_cljs.parallel_top_level.classify_top_level`: `brk #1: 0`
- `light_cljs.parallel_top_level.ParallelTopLevel.select_dispatch_indices`: `brk #1: 0`, 1.5 KiB, 384 insns, 16 LoopTrap bounds checks
- `light_cljs.analyzer.analyze_deferred_unit_job`: `brk #1: 0`, 6.8 KiB, 1779 insns, 4 LoopTrap bounds checks
- `light_cljs.analyzer.NamespaceAnalysis.prepare_deferred_jobs`: `brk #1: 0`, 3.9 KiB, 1008 insns, 1 LoopTrap
- `light_cljs.analyzer.NamespaceAnalysis.drain_front_with_results`: `brk #1: 0`, 10.9 KiB, 2793 insns, 8 LoopTrap bounds checks
- `light_cljs.compilation_session.run_pool_worker`: `brk #1: 0`, 2.1 KiB, 538 insns, 2 LoopTrap bounds checks
- `light_cljs.compilation_session.is_deferred_unit_macro_free`: `brk #1: 0`, 3.1 KiB, 800 insns, 1 LoopTrap

### Differential Oracles, Regressions & Benchmarks
- `stage6_par1_oracle.bb`: PASS (4/4 tests, `diamond-advanced` 49,390 B, stdout `"15,30,hi:L,yo:R,50"`, 0 diffs)
- `stage6_par2_oracle.bb`: PASS (`wide-dag-48-advanced` 50 ns, 8,607 B, stdout `134928`, `ck=9983470522215658236`, `r1=r4=b1=b2=b4=b8`, 0 diffs; `wide-dag-48-warn` 984,864 B `j1=j4`, 0 diffs)
  - Stage 6PAR-2 only (`--jobs 1,2,4,8` median of 5): 34.2 ms / 47.4 ms / 36.8 ms / 34.4 ms (vs Rust 13.4 / 13.1 / 12.0 / 11.0 ms)
  - After Stage 6PAR-3 per-unit snapshot cloning (`wide-dag-48`): 35.0 ms / 312.4 ms / 350.9 ms / 438.1 ms (vs Rust 17.4 / 13.4 / 11.5 / 10.5 ms) — optimization opportunity noted for follow-up (share immutable resolution snapshot instead of cloning per deferred unit).
- `stage6_par3_oracle.bb`: PASS (`heavy-defn-24-advanced` 25 ns, 16,613 B, stdout `93630`, `ck=873727682766006339`, `r1=r4=b1=b2=b4=b8`, 0 diffs; `heavy-defn-24-warn` 993,910 B `j1=j4`, 0 diffs)
  - `heavy-defn-24` median of 5: `jobs=1` 26.7 ms (Rust 8.7 ms), `jobs=2` 50.2 ms (Rust 8.3 ms), `jobs=4` 53.1 ms (Rust 7.7 ms), `jobs=8` 65.9 ms (Rust 8.4 ms).
- Regression oracles (all PASS, 0 diffs):
  - `stage6b_oracle.bb`: suite 96/96, projects 99/99, cli 22/22 (0 diffs)
  - `stage6c_dev_oracle.bb`: suite 8/8, projects 23/23, cli 8/8 (0 diffs)
  - `stage6o1_oracle.bb`: roundtrip-e2e, blood-art-in-rust, rust-art-in-blood (0 diffs)
  - `stage6o2_oracle.bb`: cli-cache, cli-edit (0 diffs)
  - `stage6s_oracle.bb`: reader-macros-parity, advanced-macros-exact, build-config-load-tests, macro-cache-warm-edit (0 diffs)
  - `stage6t_oracle.bb`: ALL PASS (0 diffs)
- `cargo check --quiet`: exit 0

### Track 1 `MacroHost` Fork Hook Points
- `light_cljs.compilation_session.EngineSnapshot` (`bbps_image`, `macro_version`, `known_macros`, `config_entries`, `prefix_cursor`, `prefix_bundles`, `prefix_env_bundles`)
- `light_cljs.compilation_session.EngineWorkerCapabilities` (`bbps_fork_available = false`, `max_engine_workers`, `memory_limit_bytes`)
- `light_cljs.compilation_session.EngineWorkerSlot.fork_from_snapshot` (wired inside `run_pool_worker` behind `caps.bbps_fork_available`)
- `light_cljs.compilation_session.CompilationSession.engine_worker_count` -> `light_cljs.parallel_top_level.ParallelTopLevel.admit_engine_workers`
