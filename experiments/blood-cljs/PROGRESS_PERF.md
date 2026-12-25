# Track 4: Hot-Path Parser, Emitter & Cache Perf Parity (`PROGRESS_PERF.md`)

Branch: `feat/blood-hotpath-perf` (branched from `feat/blood-lexer-parser` at `6ea36abda`) | Toolchain: `blood 0.0.22` | Scripts: Babashka (`bb`)

## Stage Status

| Stage | Scope | Status | Tests | Diffs | Commit |
|---|---|---|---|---:|---|
| 4A | Port PR #8 (`df20265dc`) hot/cold splits & lazy children into `literals.blood` & `parser.blood` | Done | 259/259 | 0 | `9869079e5` |
| 4B | Optimize `emitter*.blood` (`empty_inference`, `core_value_is_fn`, `NamespaceUnits`, zero-alloc strings/nums, frame splits, `runtime_read` fast path) | Done | 263/263 | 0 | pending |
| 4C | Optimize `cache_key.blood`, `artifact_codec.blood`, `artifact_codec_decode.blood` (`FastFp`, `StringTable`, flat frames) | Pending | — | — | — |

## Stage 4A: Parser & Literals (PR #8 Port)

- **Files**: `src/literals.blood`, `src/parser.blood`, `src/stage6_perf_tests.blood`.
- **Changes**:
  - `literals.blood`: slice-once `bytes_eq`/`contains_byte`/`symbol_slice`/`number_slice`/`digits_slice`/`integer_slice`/`decimal_slice` via `std.bytes.{eq,find_byte_opt,find_any2}`, hot/cold splits (`starts_with_digit`/`starts_with_unicode_digit`, `symbol_slice`/`qualified_symbol`/`symbol_long`, `number_slice`/`number_slow`, `string`/`string_decoded`), byte-dispatch `classify_atom` keeping flat `AtomKind`.
  - `parser.blood`: removed `lookahead` field (`Parser` 112 B → 80 B) and `peek`, simplified `position` to `lexer.cursor`, added `@cold` error/validation helpers (`make_error`, `eof_error`, `mismatched_delimiter_error`, `check_odd_map`), split `next_non_discard`/`skip_discarded_slow` and `read_token_hot`/`read_token`/`read_token_rare`, lazy `children.reserve(8)` in `read_collection`, marked `read_argument`/`read_conditional`/`read_conditional_branches` `@cold`.
- **Blood gate**: `check` ok, `test` 259/259 passed (0 failed/skipped/refused), `lint` 0 findings, `build` ok, `cargo check --quiet` ok.
- **Oracles**: `diff_oracle.bb` 9/9 PASS (204,162 cases, 0 diffs), `stage2_oracle.bb` 7/7 PASS (0 diffs).

### Static Profile Deltas (0 nested-enum tag-remap traps)

| Function | Before | After |
|---|---|---|
| `literals.symbol` | 416 B / 104 insns / frame=96 B / spills=1 / traps=3 | **192 B / frame=0 B / spills=0 / traps=1** (`symbol_slice`: 128 B / frame=0 / spills=0 / traps=0; `symbol_long`: 128 B / frame=32 / spills=0 / traps=0) |
| `literals.classify_atom` | — | 1,048 B / 262 insns / frame=80 B / spills=0 / traps=2 |
| `literals.number` | — | `number_slice`: 100 B / frame=0 B / spills=0 / traps=0; `number_slow`: 796 B / frame=64 B / spills=0 / traps=2 |
| `literals.string` | — | `string`: 204 B / frame=80 B / spills=0 / traps=1; `string_decoded`: 1,972 B / frame=192 B / spills=19 / traps=7 |
| `parser.Parser.read_form` | — | 2,864 B / 731 insns / frame=400 B / spills=14 / traps=4 |
| `parser.read_collection` | — | 3,448 B / 862 insns / frame=496 B / spills=42 / traps=4 |

### Benchmarks (`bench-parser --samples 5 --ms 50` & Stage 2)

| Workload | Blood Before | Blood After | Rust | After/Rust |
|---|---:|---:|---:|---:|
| `short-atoms` | 150.5 MB/s | **176.9 MB/s** (+17.5%) | 133.8 MB/s | **1.32× faster** |
| `long-atoms` | 1,362.5 MB/s | **2,138.0 MB/s** (+56.9%) | 2,104.9 MB/s | **1.02× faster** |
| `dense-parens` | 51.1 MB/s | **57.8 MB/s** (+13.1%) | 44.3 MB/s | **1.30× faster** |
| `whitespace-heavy` | 2,507.2 MB/s | 2,073.1 MB/s | 2,170.8 MB/s | 0.95× |
| `unicode` | 94.0 MB/s | **139.7 MB/s** (+48.6%) | 156.1 MB/s | 0.89× |
| `wide-vector` | 59.7 MB/s | **119.5 MB/s** (+100.2%) | 106.1 MB/s | **1.13× faster** |
| `reader-syntax` | 126.8 MB/s (12,411 allocs) | **179.4 MB/s** (11,835 allocs) | 171.7 MB/s | **1.04× faster** |
| `large-reader` | 160.1 MB/s (395,121 allocs) | **160.5 MB/s** (376,745 allocs) | 175.3 MB/s | 0.92× |
| Stage 2 (534 files) | 22.067 ms | **20.455 ms** (-7.3%) | 26.525 ms | **1.30× faster** |

## Stage 4B: Emitter Hot Paths, Frames & `NamespaceUnits`

- **Files**: `src/emitter_types.blood`, `src/emitter_chunked.blood`, `src/emitter_runtime.blood`, `src/emitter_parallel.blood`, `src/emitter_exprs.blood`, `src/emitter_ops.blood`, `src/emitter_stmts.blood`, `src/stage6_perf_tests.blood`.
- **Changes**:
  - `CORE_FN_VALUE_BITS` (12 × `u64` exact bitset across all 721 rows) + `core_value_is_fn` replacing all `load_operations()` calls in `emitter*.blood`.
  - `empty_inference`: 1-node `.Nil` dummy `Program` + `ProgramFacts.new_light` + empty `closed_functions`/`Inference`.
  - `Setup.track_runtime` / `Emitter.track_runtime` gating runtime-root tracking off for unit/interactive/`NamespaceUnits`/ns-registration paths.
  - `NamespaceUnits`: caches `empty_app`/`empty_shared`, passes `js_exposed_locals` directly (removes duplicate `clone_bools`), replaces O(G²) `ns_globals` lookup+clone+reinsert with `ns_idx`+`groups` (also in `Emitter.registration`).
  - Zero-alloc/zero-extra-copy string & number emission: streaming `write_string_body` for `write_string_str`/`write_root_name`, integer fast path in `rust_f64_into`/`js_number_into`, ASCII-digit `original_name`, `INDENT_SPACES` bulk push, `DevKeywordPool.by_id` O(1) cache, `Bytes.into_str(move ...)` across `emitter_parallel`/`emitter_exprs`/`emitter_ops`/`emitter_runtime`/`emitter_types`, `find_factory_start_bytes` guarded with `!has_shared_param`, removed redundant `operand$op`/`r${...}_$i`/`next$i`/`let $nm` interpolations.
  - Hot/cold frame splits: `Emitter.emit_expr` split into `@cold` (`emit_with_out_str`, `emit_binding`, `emit_try`, `emit_case`, `emit_let_fn`) + `@inline(never)` (`emit_loop`, `emit_recur`, `emit_if`, `emit_let`); `Emitter.lowered_core_call` split into `@cold lowered_core_call_rare`; `Emitter.runtime_read` split into `@cold runtime_read_native` + `@cold runtime_read_replaced`; direct zero-alloc `write_runtime_name` fast path in `Emitter.write_runtime_read` for `!native_forms && has_direct`.
- **Blood gate**: `check --all-errors` ok, `test` 263/263 passed (0 failed/skipped/refused), `lint` 0 findings, `build` ok, `cargo check --quiet` ok.
- **Oracles (all 0 diffs, matching checksums)**:
  - `stage5b_oracle.bb`: corpus 1161/1161, fixtures 1603/1603 (0 diffs); median 545.098 ms (baseline 585.648 ms, Rust 384.010 ms).
  - `stage5c_oracle.bb`: 57/57 PASS (0 diffs); median 215.120 ms vs Rust 92.372 ms (measured pre-`runtime_read` polish).
  - `stage6a_oracle.bb`: suite 136/136, chunks 416/416, corpus 448/448 (0 diffs); blood incl. analyze 963.002 ms vs Rust 571.151 ms (pre-`runtime_read` polish).
  - `stage6b_oracle.bb`: suite 96/96, projects 99/99, cli 22/22 (0 diffs); `jobs=1` **468.835 ms** vs Rust 682.761 ms (**1.46× faster**), `jobs=4` **454.720 ms** vs Rust 756.313 ms (**1.66× faster**) (pre-`runtime_read` polish).
  - `stage6c_dev_oracle.bb`: suite 8/8, projects 23/23, cli 8/8 (0 diffs).
  - `stage6t_oracle.bb`: ALL PASS (0 diffs).

### Static Profile Deltas (0 nested-enum tag-remap traps)

| Function | Before | After |
|---|---|---|
| `Emitter.emit_expr` | 52,508 B / frame=4,192 B / spills=1,367 | **5,504 B / 1,376 insns / frame=576 B / spills=78 / traps=4** |
| `Emitter.lowered_core_call` | 12,032 B / frame=2,608 B / spills=318 | **4,792 B / 1,198 insns / frame=1,280 B / spills=113 / traps=3** (`lowered_core_call_rare`: 5,704 B / frame=1,120 B / spills=128 / traps=4) |
| `Emitter.runtime_read` | 5,696 B / frame=2,128 B / spills=142 | **2,648 B / 662 insns / frame=896 B / spills=38 / traps=2** (`native`: 2,136 B / 608 B / 25 spills; `replaced`: 1,232 B / 560 B / 0 spills) |
| `Emitter.write_runtime_read` | — | 6,784 B / 1,696 insns / frame=1,088 B / spills=66 / traps=2 |
| `NamespaceUnits.emit` | — | 816 B / 204 insns / frame=1,152 B / spills=0 / traps=1 |
| `empty_inference` | — | 260 B / 65 insns / frame=2,096 B / spills=5 / traps=0 |
| `write_string_str` | — | 436 B / 109 insns / frame=96 B / spills=4 / traps=1 |

### Benchmarks (Stage 4B Final vs Baseline & Rust)

| Workload | Blood Baseline (`6ea36abda`) | Blood After 4B | Rust | After/Rust |
|---|---:|---:|---:|---:|
| `stage6c-dev jobs=1` (23×5) | 405.272 ms | **199.285 ms** (2.03× faster) | 182.522 ms | 0.92× |
| `stage6c-dev jobs=4` (23×5) | 289.424 ms | **214.742 ms** (1.35× faster) | 198.480 ms | 0.92× |
| `stage5b` (112 fixtures) | 585.648 ms | **545.098 ms** (-6.9%) | 384.010 ms | 0.70× |
| `compile-app-warm-5x` | 7.5 ms | **5.8 ms** (-22.7%) | 7.6 ms | **1.31× faster** |
| `compile-unit-warm-5x` | 22.3 ms | **12.8 ms** (-42.6%) | 13.3 ms | **1.04× faster** |
| `release-adv-warm-5x` | 12.3 ms | **11.0 ms** (-10.6%) | 4.9 ms | 0.45× |
| `release-prep-warm-5x` | 12.1 ms | **12.5 ms** | 7.4 ms | 0.60× |
| `test-warm-5x` | 330.8 ms | **272.8 ms** (-17.5%) | 131.3 ms | 0.48× |
