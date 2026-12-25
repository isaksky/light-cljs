# Track 3 Progress — Parallel Compilation Engine (`feat/blood-parallel-compile`)

Branched from `feat/blood-lexer-parser` at `6ea36abda`.

## Baseline vs Final
- **Base commit**: `6ea36abda` (259 Blood tests)
- **Final state**: **273 Blood tests** (+14 new Track 3 tests), 0 failed/skipped/refused, 0 lint findings, `ok: built light_cljs.cli.main -> target/blood_cljs`, `cargo check --quiet` exit 0.

## Stage Summary

| Stage | Scope | Status | Blood Tests | Oracle / Determinism | Commit |
| --- | --- | --- | --- | --- | --- |
| 6PAR-1 | `program_fragment.blood` (`SharedPrefix`, `Publication`, `append_published`, `compact_resolution_snapshot`), `analyzer.blood` (`macro_version`, global lookup helpers), `namespace_publication.blood` (`WaveSnapshot`, `NamespaceJob`, `NamespacePublication`, `analyze_overlay`, `publish_overlay_namespace`) | Verified | 265 (+4) | `stage6_par1_oracle.bb`: PASS (0 diffs, `diamond-advanced` 49,390 B, stdout `15,30,hi:L,yo:R,50`) | `8b964f8a4` |
| 6PAR-2 | `parallel_top_level.blood` (`ParallelTopLevel` DAG scheduler, `classify_top_level`, `extend_graph`, `select_dispatch_indices`, `reap_one`, `take_ready`, `note_published`, `run_top_level_worker`), `compiler.blood` (serial fast path + parallel `PoolTasks` channel pool) | Verified | 265 (+4) | `stage6_par2_oracle.bb`: PASS (0 diffs, `wide-dag-48-advanced` 8,607 B `ck=9983470522215658236`, `r1=r4=b1=b2=b4=b8`; `wide-dag-48-warn` 984,864 B `j1=j4`) | `8b964f8a4` |
| 6PAR-3 | `compilation_session_types.blood` (664 LOC), `compilation_session_overlay.blood` (498 LOC), `compilation_session_pool.blood` (250 LOC, Track 1 BBPS v1 fork hook), `compilation_session.blood` (64 LOC coordinator facade), parallel deferred-unit snapshot/execution/merge in `namespace_publication.blood` (`MIN_PARALLEL_UNIT_NODES = 24`), unified pool in `compiler.blood` | Verified | 271 (+6) | `stage6_par3_oracle.bb`: PASS (0 diffs, `heavy-defn-24-advanced` 25 ns, 16,613 B, stdout `93630`, `ck=873727682766006339`, `r1=r4=b1=b2=b4=b8`; `heavy-defn-24-warn` 993,910 B `j1=j4`) | `8b964f8a4` |
| 6PAR-4 | `artifact_install.blood` (`install_validated_with_macros`), `analyzer.blood` (`install_cached_namespace_validated_with_macros`), `compile_cache.blood` (sliding-window parallel `read_manifest`/`decode_verified` via `std.tasks.for_n_bounded`, `publish_namespace_deferred`, parallel `artifact_codec.encode` in `flush_publishes`, `finish_parallel`), `compiler.blood` (Phase 1 zero-pool warm fast path + Phase 2 lazy parallel mixed/cold loop) | Verified | 273 (+2) | `stage6_par4_oracle.bb`: PASS (0 diffs, `cache-cold-42ns` 14,644 B `ck=2574237523729694556` `r1=r4=b1=b2=b4=b8`; `cache-warm-42ns` 14,644 B `b1=b2=b4=b8`; `cache-mixed-42ns` 14,645 B `r1=b1=b4`) | Stage 6PAR-4 commit |

## Final Blood Gate (`experiments/blood-cljs`)
- `blood check --all-errors`: `ok: check`
- `blood test`: `ok listed=0 picked=273 executed=41 passed=273 failed=0 skipped=0 refused=0 cached=232`
- `blood lint`: `ok: 0 lint findings`
- `blood build light_cljs.cli.main -o target/blood_cljs`: `ok: built light_cljs.cli.main -> target/blood_cljs`

## Static Profiles (`blood profile light_cljs.cli.main --static --fn <fn>`)
14 Track 3 functions profiled — **0 nested-enum tag-remap traps** across all 14 functions:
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
- `light_cljs.compile_cache.CompileCache.lookup_batched`: `brk #1: 1` (confirmed via `--json`: `std.tasks.for_n_bounded` inlined precondition/unreachable check, 0 tag-remap findings), 11.6 KiB, 2980 insns, 26 LoopTrap bounds checks
- `light_cljs.compile_cache.CompileCache.flush_publishes`: `brk #1: 1` (confirmed via `--json`: `std.tasks.for_n_bounded` inlined precondition/unreachable check, 0 tag-remap findings), 3.3 KiB, 850 insns, 9 LoopTrap bounds checks
- `light_cljs.artifact_install.install_validated_with_macros`: `brk #1: 0`, 0 findings besides `inline/NoDefinition` on `install_inner`

## Final Differential Oracles, Determinism & Benchmarks

### Track 3 Oracles (all PASS, 0 diffs)
- `stage6_par1_oracle.bb`: PASS (`stage6_par1_tests` 4/4, `diamond-advanced` 49,390 B, stdout `"15,30,hi:L,yo:R,50"`, 0 diffs)
- `stage6_par2_oracle.bb`: PASS (`wide-dag-48-advanced` 50 ns, 8,607 B, stdout `134928`, `ck=9983470522215658236`, `r1=r4=b1=b2=b4=b8`; `wide-dag-48-warn` 984,864 B `j1=j4`, 0 diffs)
- `stage6_par3_oracle.bb`: PASS (`heavy-defn-24-advanced` 25 ns, 16,613 B, stdout `93630`, `ck=873727682766006339`, `r1=r4=b1=b2=b4=b8`; `heavy-defn-24-warn` 993,910 B `j1=j4`, 0 diffs)
- `stage6_par4_oracle.bb`: PASS (`cache-cold-42ns` 14,644 B, stdout `154408`, `ck=2574237523729694556`, `r1=r4=b1=b2=b4=b8`; `cache-warm-42ns` 14,644 B `b1=b2=b4=b8`; `cache-mixed-42ns` 14,645 B `r1=b1=b4`, 0 diffs)

### Median-of-5 Benchmarks (Final Run)
| Suite | `--jobs 1` (Blood / Rust) | `--jobs 2` (Blood / Rust) | `--jobs 4` (Blood / Rust) | `--jobs 8` (Blood / Rust) |
| --- | --- | --- | --- | --- |
| `wide-dag-48` | 31.8 ms / 12.4 ms (0.39x) | 224.8 ms / 12.1 ms (0.05x) | 260.3 ms / 11.7 ms (0.04x) | 354.1 ms / 9.5 ms (0.03x) |
| `heavy-defn-24` | 23.9 ms / 7.7 ms (0.32x) | 39.2 ms / 7.0 ms (0.18x) | 41.8 ms / 6.5 ms (0.16x) | 52.4 ms / 6.9 ms (0.13x) |
| `cache-warm-42ns` | 15.7 ms / 7.8 ms (0.50x) | 16.6 ms / 10.8 ms (0.65x) | 16.4 ms / 6.5 ms (0.40x) | 16.8 ms / 7.3 ms (0.43x) |
| `cache-cold-42ns` | 220.6 ms / 45.1 ms (0.20x) | — | 225.4 ms / 42.6 ms (0.19x) | — |

*(Note: follow-up perf work can share an immutable `compact_resolution_snapshot` via `Shared<T>` across workers instead of cloning `Program` per job to turn multi-core wall-clock scaling positive.)*

### Regression Oracles (all PASS, 0 diffs)
- `stage6b_oracle.bb`: suite 96/96, projects 99/99, cli 22/22 (0 diffs); 23-project bench `jobs=1` Blood 418.3 ms / Rust 506.2 ms, `jobs=4` Blood 438.1 ms / Rust 538.6 ms (`checksum=1418449`)
- `stage6c_dev_oracle.bb`: suite 8/8, projects 23/23, cli 8/8 (0 diffs); 23-project bench `jobs=1` Blood 367.3 ms / Rust 160.1 ms, `jobs=4` Blood 278.0 ms / Rust 174.6 ms (`checksum=22568225`)
- `stage6o1_oracle.bb`: roundtrip-e2e (50,520 B), blood-art-in-rust (2/2), rust-art-in-blood (0 diffs); decode-install 3.307 ms / 0.601 ms (`checksum=5700`)
- `stage6o2_oracle.bb`: cli-cache 4 modes (50,178 B each) + warm/blocker stats + cli-edit (0 diffs); 8-ns cache cold 3.202 ms / warm 0.661 ms (`checksum=22`)
- `stage6s_oracle.bb`: reader-macros-parity, advanced-macros-exact (173 B `"m1:42"`), build-config-load-tests, macro-cache-warm-edit (0 diffs)
- `stage6t_oracle.bb`: ALL PASS (0 diffs)
- `cargo check --quiet`: exit 0

## Track 1 `MacroHost` Fork Hook Points (Ready to Wire on Merge)
- `light_cljs.compilation_session.EngineSnapshot`: holds `bbps_image: Vec<u8>`, `macro_version`, `known_macros`, `config_entries`, `prefix_cursor`, `prefix_bundles`, `prefix_env_bundles`.
- `light_cljs.compilation_session.EngineWorkerCapabilities`: `bbps_fork_available` (currently `false`), `max_engine_workers`, `memory_limit_bytes`.
- `light_cljs.compilation_session.EngineWorkerSlot.fork_from_snapshot`: wired inside `run_pool_worker` behind `caps.bbps_fork_available` — plug Track 1's `MacroHost.fork_from_bbps(snap.bbps_image)` here.
- `light_cljs.compilation_session.CompilationSession.engine_worker_count` -> `light_cljs.parallel_top_level.ParallelTopLevel.admit_engine_workers`.
