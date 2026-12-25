# Blood Port Progress Dashboard (`light-cljs` + `crates/bbp-*`)

Branch: `feat/blood-lexer-parser` | Toolchain: `blood 0.0.22` | Scripts: Babashka (`bb v1.13.230`)

## Stage Status

| Stage | Scope | Status | Modules Ported | Blood LOC | Rust LOC | Oracle Cases | Diffs | Commit |
|---|---|---|---|---:|---:|---:|---:|---|
| 1 | Foundation, migration map, lexer & parser | Done | 4 core + cli/par/tests (7 files) | 3,135 | 1,579 | 204,162 | 0 | (pending) |
| 2 | Reader, CLJC selection & compiler data | Pending | 0 / 7 | 0 | ~7,300 | — | — | — |
| 3 | Core analyzer & macro/destructuring expansion | Pending | 0 / 8 | 0 | ~22,600 | — | — | — |
| 4 | Optimization & analysis passes | Pending | 0 / 10 | 0 | ~15,000+ | — | — | — |
| 5 | JS emitter & source maps | Pending | 0 / 9 | 0 | ~30,000+ | — | — | — |
| 6 | Compiler pipeline, scheduler, cache & CLI | Pending | 0 / 9+ | 0 | ~20,000+ | — | — | — |
| 7 | `crates/bbp-{tables,rt,host,vm}` JS runtime | Pending | 0 / 138 | 0 | 130,603 | — | — | — |

## Codebase Dependency Map Summary

Generated via `bb experiments/blood-cljs/scripts/migration_map.bb` (5 crates, 248 top-level modules, 260 `.rs` files, 366,820 LOC):

| Crate | Modules | `.rs` Files | Rust LOC | Acyclic | Cycle/SCC | `bbp-*` Deps |
|---|---:|---:|---:|---:|---:|---|
| `light-cljs` (`src/`) | 110 | 122 | 236,217 | 22 | 88 | `bbp_host`, `bbp_rt`, `bbp_vm` |
| `bbp-tables` (`crates/bbp-tables/src/`) | 6 | 6 | 10,344 | 6 | 0 | `bbp_rt` |
| `bbp-rt` (`crates/bbp-rt/src/`) | 9 | 9 | 2,279 | 9 | 0 | — |
| `bbp-host` (`crates/bbp-host/src/`) | 7 | 7 | 3,287 | 7 | 0 | `bbp_rt`, `bbp_vm` |
| `bbp-vm` (`crates/bbp-vm/src/`) | 116 | 116 | 114,693 | 15 | 101 | `bbp_rt`, `bbp_tables` |
| **Total** | **248** | **260** | **366,820** | **59** | **189** | — |

## Stage 1 Details & Verification

- **Files in `experiments/blood-cljs/src/`**:
  - `char_classes.blood` (78 LOC), `tokenizer.blood` (390 LOC), `literals.blood` (547 LOC), `parser.blood` (891 LOC), `parallel_pass.blood` (134 LOC), `cli.blood` (800 LOC), `lexer_parser_tests.blood` (295 LOC).
- **Checks**:
  - `blood check`: ok
  - `blood test`: 7/7 passed
  - `blood lint`: 0 findings
  - `blood build -o target/blood_cljs`: ok
  - `cargo check`: ok
- **Static profile (`blood profile --static`)**:
  - `Tokenizer.next`: 768 B, 192 insns, frame=96 B, spills=0, traps=0
  - `Parser.read_form`: 1,792 B, 448 insns, frame=304 B, spills=7, traps=0
- **Differential oracle (`bb experiments/blood-cljs/scripts/diff_oracle.bb`)**:
  - fixtures tokens (519 files): PASS (2,174,316 bytes)
  - fixtures AST/errors (519 files): PASS (2,798,353 bytes)
  - `parser_literals.tsv` tokens (99): PASS (2,676 bytes)
  - `parser_literals.tsv` AST (99): PASS (5,289 bytes)
  - `reader-sources.tsv` tokens (7): PASS (217,310 bytes)
  - `reader-sources.tsv` AST (7): PASS (279,338 bytes)
  - exhaustive BMP tokens (190,464): PASS (5,610,836 bytes)
  - truncations + 3-combos tokens (13,073): PASS (2,087,051 bytes)
  - truncations + 3-combos AST (13,073): PASS (934,940 bytes)
  - Total: **204,162 cases, 0 diffs**.

## Benchmarks (Blood vs Rust)

| Stage | Workload | Blood | Rust | Ratio |
|---|---|---:|---:|---:|
| 1 | Lexer/Parser (from prior branch commit `cf2a33c27`) | — | — | 1.2–1.4× faster on real `.cljs` files |
| 2 | Parse + Select + Lower | TBD | TBD | TBD |

## Blood `v0.0.22` Caveats Hit

- Flat `TokenKind` avoids nested-enum `Error(LexError)` tag-remap chains in `v0.0.22`.
- `Tokenizer.next` leaves cold paths (`scan_character`, `scan_dispatch`, `unicode_space`, `digit_at`) un-inlined at default threshold; `Parser.read_form` reports `NoDefinition` for cross-file inlining and 304 B frame / 7 spills (acceptable baseline, zero traps).
- `namespace`, `service`, `layer`, `needs`, `fails`, `provide`, `requires`, `ensures`, `region`, `recur` are reserved keywords.

## Remaining Work

- Stage 2: `compiler_names`, `core_tables` (generated via `gen_core_tables.bb`), `value_hash`, `reader_literals`, `compiler_data`, `compiler_reader`, `reader_registration`, Stage 2 oracle + benchmark.
- Stages 3–6: Analyzer, optimization passes, JS emitter & source maps, pipeline/scheduler/cache/CLI.
- Stage 7: Port `crates/bbp-{tables,rt,host,vm}` (130,603 LOC) to pure Blood (`MAP_JIT` + `@indirect` pattern from `experiments/blood-systems-eval/src/jit.blood`), replacing any temporary Stage 6 FFI bridge.
