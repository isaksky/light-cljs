# Track 4: Hot-Path Parser, Emitter & Cache Perf Parity (`PROGRESS_PERF.md`)

Branch: `feat/blood-hotpath-perf` (branched from `feat/blood-lexer-parser` at `6ea36abda`) | Toolchain: `blood 0.0.22` | Scripts: Babashka (`bb`)

## Stage Status

| Stage | Scope | Status | Tests | Diffs | Commit |
|---|---|---|---|---:|---|
| 4A | Port PR #8 (`df20265dc`) hot/cold splits & lazy children into `literals.blood` & `parser.blood` | Done | 259/259 | 0 | pending |
| 4B | Optimize `emitter*.blood` (`empty_inference`, `core_value_is_fn`, `NamespaceUnits`, zero-alloc strings/nums, frame splits) | Pending | — | — | — |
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
