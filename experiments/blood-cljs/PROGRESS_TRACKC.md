# Track C Progress: Parallel `prepare_application` + Parallel & Tuned Emitter/Optimizer

- **Branch:** `feat/blood-trackc-emit-par`
- **Base commit:** `32549baf7`
- **Scope:** Strictly limited to Track C files in `experiments/blood-cljs/src/`. `src/` and `crates/` remain completely unmodified (`git diff --stat -- src/ crates/` empty).

## Summary

Track C eliminates redundant allocations/clones/O(N²) buffer insertions across `application*.blood`, `emitter_*.blood`, `chunks.blood`, `program_facts.blood`, `folding.blood`, `inlining.blood`, `call_shapes_scan.blood`, `inference.blood`, and `rta.blood`, implements a byte-level parallel `terse_program_slices_with_slots` inside `emitter_parallel.blood` (leaving read-only `terse.blood` and `js_syntax.blood` untouched), and adds deterministic `*_with_slots` entrypoints across `prepare_application`, Stage 4 passes, parallel single-chunk emission, and chunked emission.

All legacy public APIs remain intact and delegate to `*_with_slots(..., light_cljs.scheduler.SLOTS_ONE)` through `pub layer SerialTasks: std.tasks.Tasks` in `program_facts.blood` (avoiding `std.tasks.Tasks.Deterministic` VM-fiber test misclassification), with `0` `unwired_export` findings.

## 50k Benchmark Results (`/tmp/trackc-50k`, 50,073 nonblank lines, 144 ns, 1,076,557 B ESM)

**Byte identity vs Rust:** `cmp` exit `0` on both `workload.main.js` (`1,076,557` bytes) and `chunks.json` (**literal 0 byte diffs**).

### Real CLI `--stats` (unloaded, `--no-cache` 3× and cached cold + leaf-edit)

Note: CLI `config_cli.blood` / `compile_cli.blood` are outside Track C's file boundary, so `target/blood_cljs` currently runs single-threaded (`SLOTS_ONE` via `SerialTasks`) until Stage 8D wires the new `*_with_slots` entrypoints.

| Run | `prepare-application-ms` | `emission-ms` | `write-ms` | Notes |
| --- | ---: | ---: | ---: | --- |
| Original baseline (Blood, task brief) | `214.9` | `310.2` (leaf edit `588.9`) | `0.5` | vs Rust brief `148.3 / 105.2 / 0.5` |
| Checkpoint 1 (Blood `--no-cache`, med of 3) | `222.6` | `131.5` (leaf edit `128.3–130.9`) | `0.4` | Leaf-edit spike fixed |
| **Final Rust `--jobs 1` (unloaded, 3 runs)** | `156.5 / 130.8 / 142.4` (med **`142.4`**) | `103.0 / 104.0 / 103.0` (med **`103.0`**) | `0.6 / 0.3 / 0.4` (med **`0.4`**) | `wall` `1057.3–1126.8 ms` |
| **Final Rust `--jobs 4` (unloaded)** | **`92.6`** | **`43.6`** | `0.4` | `wall 484.9 ms` |
| **Final Rust `--jobs 8` (unloaded)** | **`88.7`** | **`33.1`** | `0.4` | `wall 344.2 ms` |
| **Final Blood `--no-cache` (single-threaded CLI, 3 runs)** | `159.6 / 166.4 / 163.3` (med **`163.3`**, −24.0% vs baseline) | `109.5 / 105.1 / 106.0` (med **`106.0`**, −65.8% vs baseline) | `0.3 / 0.4 / 0.4` (med **`0.4`**) | `1.15×` prepare, `1.03×` emission vs Rust `--jobs 1` |
| **Final Blood cached cold** | `161.5` | `104.2` | `0.4` | `wall 16379.4 ms` |
| **Final Blood leaf edit 1 (`baklestei.cljs`)** | `154.2` | **`103.9`** (**5.67× faster** than `588.9`) | `0.4` | `wall 16301.8 ms` |
| **Final Blood leaf edit 2 (`baklestei.cljs`)** | `159.6` | **`104.1`** (**5.66× faster** than `588.9`) | `0.4` | `wall 16393.3 ms` |

*(For reference, a run executed concurrently with `llvm-objdump` static profiling measured Rust `--jobs 1` at `144.9–155.3 / 104.8–106.9 ms` and Blood at `181.7–198.5 / 111.0–114.2 ms`, with `EXACT_CMP_OK bytes=1076557`.)*

### Warmed `PoolTasks` `*_with_slots` Scaling (50k `/tmp/trackc-prof-cache`, exact `1,076,557` B across all slots)

Measured via release-mode `tmp_profile_50k` (removed before committing) after warming `std.tasks.PoolTasks` and raising `Scan.new_with_slots`'s parallel DFS threshold from `4096` to `1048576` (eliminating an `+8.3 ms` per-worker `BitSet` alloc/merge regression on `cs_inl`/`closed`/`shapes`):

| Slots | `prepare_ms` | `emit_ms` | `fold0` | `inl0` | `inf` | `rta` | `entry` | `bytes` |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **1** | **`134.5`** | **`104.9`** | `25.2 ms` | `6.1 ms` | `21.2 ms` | `6.5 ms` | `2.7 ms` | `1,076,557` |
| **2** | **`133.9`** | **`62.2`** (`1.69×`) | — | — | — | — | — | `1,076,557` |
| **4** | **`128.4`** | **`42.1`** (`2.49×`, beats Rust `--jobs 4` `43.6 ms`) | `16.5 ms` | `3.9 ms` | `19.1 ms` | `6.0 ms` | `2.1 ms` | `1,076,557` |
| **8** | **`134.8`** | **`33.0`** (`3.18×`, beats Rust `--jobs 8` `33.1 ms`) | `16.3 ms` | `3.4 ms` | `17.8 ms` | `5.9 ms` | `2.2 ms` | `1,076,557` |

Single-threaded emission breakdown (337 slices): `plan=1.7 ms`, `shared=6.4 ms`, `stage1=13.2 ms`, `meta=0.7 ms`, `const=1.4 ms`, `hdr=0.1 ms`, `prep_terse=0.1 ms`, `terse=75.9 ms` (down from `87.7 ms` via byte-level `ft_*` helpers in `emitter_parallel.blood`), `rkey=4.3 ms`, `short=0.1 ms`, `apply=1.7 ms`.

## Key Optimizations Made

- **Leaf-edit emission spike (`588.9 ms` → `103.9 ms`):** In-place `bytes_insert_at`, `bytes_replace_range`, and `replace_byte_with_u0024` in `emitter_types.blood`; `write_runtime_read` and hoisted `kids` in `emitter_ops.blood`/`emitter_exprs.blood`/`emitter_stmts.blood`/`emitter_runtime.blood`; zero-clone `ChunkedOutput.from_owned` in `chunks.blood`.
- **Byte-level parallel `terse_program_slices_with_slots` (`emitter_parallel.blood`):** Zero per-token `str` allocations using `[u8]` slice matching (`ft_compiler_name_bytes` with `ft_numbered_tail_range`, `ft_reserved_bytes`, `ft_is_before_expr_punct_bytes`, `ft_write_token_bytes`, `ft_rewrite_one_slice`), immediate empty-`raw` fast path, zero-clone slice ownership, parallel `for_n_bounded` lex/resolve (Loop 1) and rewrite/`StemCounts.of` (Loop 2), and direct fallback to `light_cljs.terse.terse_program_slices` on error/hygienic cases.
- **Stage 4 & `prepare` single-threaded tuning:**
  - `program_facts.blood`: `SerialTasks` layer, inline `.Global(g)` instead of `push_globals`, `impls_map: Map<str, u64>` + `impls_list: Vec<ImplAccum>`.
  - `application.blood`: inline `mark_retained_global` in `retain` (removed `globals_buf` / `push_globals`), moved `ta.take_*()` fields instead of `clone_unit_sites`.
  - `application_inert.blood`: merged `core_call_summary` with stack `[Type; 8]`.
  - `emitter_types.blood`: direct match in `constant_nodes_fn` (eliminated `composite_of` `Vec<ExprId>` cloning).
  - `folding.blood`: reused `Folder` across `FLUSH_BATCH` batches via `apply_fold_delta_reuse`, reused `sweep` buffers, parallel `scan_fold_arena_with_slots`, `fold_with_facts_with_slots`, and `entry_lookups_with_slots`.
  - `inlining.blood`: reusable `children_buf` and parallel `scan_inline_with_slots` / `inline_with_facts_checked_with_slots`.
  - `inference.blood`: stack `[Type; 8]` / `[LatticeValue; 8]` fast paths, non-narrowable `if` test fast path, and sparse `record_pairs` / `value_pairs` collection in parallel `FinalDirect` (avoiding per-worker `e_len`-sized `local_values` allocations and scans).
  - `rta.blood`: flat `kept_slots`/`kept_vecs` replacing `Map<ExprId, Vec<bool>>`, `take_*()` accessors, and parallel `rta_post_scan_range` in `analyze_with_slots`.
  - `call_shapes_scan.blood`: removed `push_globals` on `_ =>`, `Map<str, u64>` + `Vec<Vec<GlobalId>>` for `prefixes`, `Scan.new_with_slots` threshold tuned to `1048576` to avoid small/50k BitSet merge overhead.

## New `*_with_slots` API Signatures (for Stage 8D wiring into `config_cli.blood` / `compile_cli.blood`)

All require `needs { std.tasks.Tasks }` (call inside `provide { std.tasks.PoolTasks }` and pass `slots: light_cljs.scheduler.Slots`):

```blood
// experiments/blood-cljs/src/application.blood
pub fn prepare_owned_application_with_slots(
    move prog: light_cljs.ir.Program
    options: ApplicationOptions
    ctx: PrepareContext
    slots: light_cljs.scheduler.Slots
) -> PreparedApplication needs { std.tasks.Tasks }

pub fn PreparedApplication.short_names_with_slots(
    p: PreparedApplication
    ctx: PrepareContext
    slots: light_cljs.scheduler.Slots
) -> Vec<light_cljs.runtime_key.ShortNamePair> needs { std.tasks.Tasks }

pub fn PreparedApplication.emit_js_with_slots(
    p: PreparedApplication
    ctx: PrepareContext
    slots: light_cljs.scheduler.Slots
) -> str needs { std.tasks.Tasks }

pub fn PreparedApplication.emit_esm_with_slots(
    p: PreparedApplication
    ctx: PrepareContext
    slots: light_cljs.scheduler.Slots
) -> str needs { std.tasks.Tasks }

pub fn PreparedApplication.emit_js_mapped_with_slots(
    p: PreparedApplication
    ctx: PrepareContext
    slots: light_cljs.scheduler.Slots
) -> (str, light_cljs.source_map.SourceMapping) needs { std.tasks.Tasks }

pub fn PreparedApplication.emit_esm_mapped_with_slots(
    p: PreparedApplication
    ctx: PrepareContext
    slots: light_cljs.scheduler.Slots
) -> (str, light_cljs.source_map.SourceMapping) needs { std.tasks.Tasks }

pub fn PreparedApplication.retention_with_slots(
    p: PreparedApplication
    ctx: PrepareContext
    slots: light_cljs.scheduler.Slots
) -> light_cljs.runtime_slice.RetentionReport needs { std.tasks.Tasks }

pub fn PreparedApplication.emit_chunks_reported_with_slots(
    p: PreparedApplication
    ctx: PrepareContext
    slots: light_cljs.scheduler.Slots
) -> (light_cljs.chunks.ChunkedOutput, Option<light_cljs.runtime_slice.ChunkedRetention>) needs { std.tasks.Tasks }

// experiments/blood-cljs/src/emitter_parallel.blood
pub fn SharedTables.new_with_slots(
    prog: light_cljs.ir.Program,
    app: Application,
    has_direct: bool,
    slots: light_cljs.scheduler.Slots
) -> SharedTables needs { std.tasks.Tasks }

pub fn emit_application_parallel_with_slots(
    prog: light_cljs.ir.Program
    manifest: light_cljs.runtime_manifest.RuntimeManifest
    tr: light_cljs.terse.TerseRuntime
    app: Application
    opts: EmitOptions
    slots: light_cljs.scheduler.Slots
) -> (EmittedCode, light_cljs.runtime_slice.EmittedRuntime, Option<light_cljs.source_map.SourceMapping>) needs { std.tasks.Tasks }

// experiments/blood-cljs/src/emitter_chunked.blood
pub fn emit_chunked_in_slots(
    prog: light_cljs.ir.Program
    manifest: light_cljs.runtime_manifest.RuntimeManifest
    tr: light_cljs.terse.TerseRuntime
    app: Application
    plan_in: light_cljs.chunks.ChunkPlan
    reflective: bool
    slots: light_cljs.scheduler.Slots
) -> Option<(light_cljs.chunks.ChunkPlan, Vec<EmittedChunk>)> needs { std.tasks.Tasks }

// Stage 4 entrypoints
pub fn light_cljs.folding.fold_with_facts_with_slots(
    mut prog: light_cljs.ir.Program,
    mut built: Vec<bool>,
    facts: light_cljs.program_facts.ProgramFacts,
    ops: [light_cljs.core_operations.Operation],
    slots: light_cljs.scheduler.Slots
) -> u64 needs { std.tasks.Tasks }

pub fn light_cljs.folding.entry_lookups_with_slots(
    prog: light_cljs.ir.Program,
    facts: light_cljs.program_facts.ProgramFacts,
    slots: light_cljs.scheduler.Slots
) -> Map<light_cljs.ir.ExprId, u64> needs { std.tasks.Tasks }

pub fn light_cljs.inlining.inline_with_facts_checked_with_slots(
    mut prog: light_cljs.ir.Program,
    shapes: light_cljs.call_shapes.CallShapes,
    mut growth: u64,
    mut built: Vec<bool>,
    facts: light_cljs.program_facts.ProgramFacts,
    ops: [light_cljs.core_operations.Operation],
    slots: light_cljs.scheduler.Slots
) -> InlineResult needs { std.tasks.Tasks }

pub fn light_cljs.call_shapes_scan.Scan.new_with_slots(
    prog: light_cljs.ir.Program,
    ops: [light_cljs.core_operations.Operation],
    exports: [light_cljs.ir.GlobalId],
    mode: ScanMode,
    slots: light_cljs.scheduler.Slots
) -> Scan needs { std.tasks.Tasks }

pub fn light_cljs.call_shapes_scan.closed_functions_with_slots(
    prog: light_cljs.ir.Program,
    ops: [light_cljs.core_operations.Operation],
    exports: [light_cljs.ir.GlobalId],
    slots: light_cljs.scheduler.Slots
) -> ClosedFunctions needs { std.tasks.Tasks }

pub fn light_cljs.call_shapes.analyze_for_inlining_with_slots(
    prog: light_cljs.ir.Program,
    ops: [light_cljs.core_operations.Operation],
    exports: [light_cljs.ir.GlobalId],
    slots: light_cljs.scheduler.Slots
) -> CallShapes needs { std.tasks.Tasks }

pub fn light_cljs.call_shapes.analyze_with_inference_with_slots(
    prog: light_cljs.ir.Program,
    ops: [light_cljs.core_operations.Operation],
    inf: light_cljs.inference.Inference,
    exports: [light_cljs.ir.GlobalId],
    slots: light_cljs.scheduler.Slots
) -> CallShapes needs { std.tasks.Tasks }

pub fn light_cljs.inference.Inference.new_with_slots(
    prog: light_cljs.ir.Program,
    ops: [light_cljs.core_operations.Operation],
    move facts: light_cljs.program_facts.ProgramFacts,
    closed: light_cljs.call_shapes_scan.ClosedFunctions,
    slots: light_cljs.scheduler.Slots
) -> Inference needs { std.tasks.Tasks }

pub fn light_cljs.rta.analyze_with_slots(
    prog: light_cljs.ir.Program,
    inf: light_cljs.inference.Inference,
    candidates: [bool],
    exports: [light_cljs.ir.GlobalId],
    slots: light_cljs.scheduler.Slots
) -> TypeAnalysis needs { std.tasks.Tasks }
```

## Verification Gate

- `blood check --all-errors`: `ok: check`
- `blood test`: `ok listed=0 picked=311 executed=98 passed=311 failed=0 skipped=0 refused=0 cached=213` (includes new self-contained `stage8_emit_perf_tests.blood` covering `bytes_insert_at`/`bytes_replace_range`/`u0024` escaping and `slots=1,2,4,8` determinism across `prepare`, terse & pseudo/raw parallel emit, multi-chunk `loadable` emit, and all Stage 4 `*_with_slots` passes)
- `blood lint`: `ok: 0 lint findings`
- `blood build light_cljs.cli.main -o target/blood_cljs`: `ok: built`
- `cargo check --quiet`: exit `0`
- **Static profiles (12/12 functions, `0` nested-enum tag-remap traps, `brk #1: 0` on all 12):**
  - `prepare_owned_application_with_slots`: 9884B, frame=0B, spills=298, traps=11
  - `emit_application_parallel_with_slots`: 8832B, frame=4192B, spills=331, traps=37
  - `terse_program_slices_with_slots`: 28076B, frame=4192B, spills=1199, traps=78
  - `emit_chunked_in_slots`: 5580B, frame=4192B, spills=209, traps=15
  - `bytes_insert_at`: 512B, frame=112B, spills=4, traps=5
  - `Emitter.value_expr`: 7424B, frame=784B, spills=83, traps=5
  - `Emitter.call_value`: 8512B, frame=1360B, spills=119, traps=7
  - `ProgramFacts.new`: 24B, frame=0B, spills=0, traps=0
  - `fold_with_facts_with_slots`: 6368B, frame=4192B, spills=194, traps=14
  - `inline_with_facts_checked_with_slots`: 5760B, frame=2080B, spills=258, traps=24
  - `Inference.new_with_slots`: 1344B, frame=0B, spills=13, traps=1
  - `rta.analyze_with_slots`: 15656B, frame=3664B, spills=582, traps=41

### Oracles (11/11 PASS, 0 diffs)

- `stage4a_oracle.bb`: 92 corpus + 119 standalone, 0 diffs (`BLOOD 2.788 ms` vs `RUST 3.013 ms`)
- `stage4b_oracle.bb`: 721 ops + 88 corpus + 119 standalone, 0 diffs (`BLOOD 1.423 ms` vs `RUST 1.539 ms`)
- `stage4c_oracle.bb`: 35 nums + 104 corpus + 119 standalone, 0 diffs (`BLOOD 3.829 ms` vs `RUST 4.267 ms`)
- `stage4d_oracle.bb`: 115 corpus + 119 standalone, 0 diffs (`BLOOD 4.726 ms` vs `RUST 4.626 ms`)
- `stage5a_oracle.bb`: 7/7 suites (537 lines, 41,810 B), 0 diffs (`blood 0.780 ms` vs `rust 0.694 ms`)
- `stage5b_oracle.bb`: 131 corpus (1,161 checks) + 483 fixtures (1,603 checks), 0 diffs (`blood 542.380 ms` vs `rust 377.069 ms`)
- `stage5c_oracle.bb`: 57/57 cases, 0 diffs (`blood 201.718 ms` vs `rust 92.646 ms`)
- `stage6a_oracle.bb`: 136 suite + 416 chunks + 448 corpus, 0 diffs (`blood incl analyze 953.158 ms` vs `rust 557.374 ms`)
- `stage6b_oracle.bb`: 96/96 suite + 99/99 projects + 22/22 CLI, 0 diffs (`jobs=1`: `blood 405.238 ms` vs `rust 565.164 ms`, `jobs=4`: `blood 451.143 ms` vs `rust 612.165 ms`)
- `stage6c_dev_oracle.bb`: 8/8 suite + 23/23 projects + 8/8 CLI, 0 diffs (`jobs=1`: `blood 194.186 ms` vs `rust 176.051 ms`, `jobs=4`: `blood 243.363 ms` vs `rust 202.532 ms`)
- `stage6_perf_oracle.bb`: **ALL TRACK 4 ORACLES PASSED (0 diffs)**
  - `stage5b`: `blood 553.330 ms` vs `rust 380.799 ms`
  - `stage6c-dev`: `jobs=1` `203.474` vs `186.622 ms`; `jobs=4` `256.767` vs `219.252 ms`
  - `stage6g`: `policy-eval` `0.072` vs `0.106 ms` (`1.47×`); `cache-key-compute` `1.080` vs `5.017 ms` (`4.65×`)
  - `stage6h3`: `artifact-decode` `0.931` vs `1.627 ms` (`1.75×`); `artifact-encode` `1.476` vs `1.968 ms` (`1.33×`)
  - `stage6t`: `compile-app-warm-5x` `5.7` vs `8.0 ms` (`1.40×`); `compile-unit-warm-5x` `13.4` vs `13.6 ms` (`1.02×`); `release-adv-warm-5x` `4.5` vs `5.1 ms` (`1.15×`); `release-prep-warm-5x` `8.2` vs `7.7 ms` (`0.94×`); `test-warm-5x` `292.4` vs `122.1 ms` (`0.42×`)

## Remaining Read-Only Bottlenecks (Outside Track C File Boundary)

- `program_fragment.blood::compact_expressions`: `~17.3–28.1 ms` single-threaded inside `prepare`.
- `js_syntax.blood::{lex_section, resolve}`: dominant share of the remaining `75.9 ms` single-threaded `terse` step (already parallelized across slices by `emitter_parallel.blood::terse_program_slices_with_slots` → `33.0 ms` total emit at 8 slots).
- `terse.blood`: left untouched; `emitter_parallel.blood::terse_program_slices_with_slots` handles parallel release emission and falls back to `light_cljs.terse.terse_program_slices` only on error/hygienic cases.
- `config_cli.blood` / `compile_cli.blood`: still call legacy single-threaded wrappers; wiring them to the new `*_with_slots` APIs in Stage 8D unlocks the `slots=4/8` speedups in the CLI (`128.4 / 42.1 ms` at 4 slots, `134.8 / 33.0 ms` at 8 slots).
