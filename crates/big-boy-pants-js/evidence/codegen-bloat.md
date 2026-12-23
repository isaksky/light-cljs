# BBP C-codegen bloat and build-time speedup (light-cljs-1312)

Measured on Apple M3 Ultra (macOS arm64) from baseline `d87823b46` using
`goose v2026.6-246-g5c0acb39` and Apple Clang (`-O2 -ffp-contract=off -fno-strict-aliasing`).

## Baseline breakdown (`bbp.c` at `d87823b46`)

`goose --offline --standalone --header bbp.h -o bbp.c crates/big-boy-pants-js/src/compiler_session.goose`
emitted **1,138,592 lines / 63.10 MB** across 2,526 functions (6,975 specializations,
33,092 inlined calls at `-O2`; 812 functions with ≥20 C arguments totaling 337,502 lines).

### Largest generated functions and Clang `-ftime-trace` cost

| Function | C lines | C args | `.o` text | Clang `OptFunction` | Root cause |
| --- | ---: | ---: | ---: | ---: | --- |
| `gs_init_globals` | 59,357 | 1 | 175.1 KB | 10.571 s | `let` (not `const`) on `EMOJI_FORWARD` (22,798 lines) and `EMOJI_REVERSE` (19,415 lines), plus struct tables (`BUILTINS`, `PROPERTIES`, `REALM_FUNCTIONS`) and stdlib `float_text::MAX_EXACT` (4,289 lines) |
| `source_terminate_g6` | 48,154 | 67 | 130.7 KB | 1.890 s | `format(text, "in native frame ", frame.native)` in `boundary_detail` expands `Builtin` (467 variants) across 17 `Native` variants (7,939 cases) and inlines into `terminate`; unboxed `Job&` |
| `source_dispatch_g6_3626` | 36,698 | 17 | 108.0 KB | 0.930 s | `<jit::Cache, false>` (hot unmetered loop); `inline` expansion of `read_field`, `read_named`, `write_field`, `read_global`, `invoke_direct`, `invoke`, `construct_at`, `enter_closure`, `try_intrinsic`; `sub sp, sp, #0x530` (1,328 B) |
| `source_dispatch_g6_3713` | 36,698 | 17 | 96.6 KB | 0.808 s | `<jit::Cache, true>` — unreachable in `application.goose` (always unlimited), instantiated only by `execute<jit::Cache>`'s `if unlimited` fallback |
| `source_dispatch_g6_2942` | 36,558 | 17 | 94.0 KB | 0.795 s | `<Portable, true>` (metered worker loop) |
| `source_mark_roots_g6` | 31,442 | 103 | 33.5 KB | 0.338 s | `inline fn mark` → 3× `inline fn mark_link` → 6× auto-inlined `mark_string` + `v.parts()` (`bits_f64` called 98×); unboxed `Evacuation&` + `Job&` |
| `gs_verify_callable_Publication_g8` | 16,657 | 3 | — | 0.072 s | Same 17×467 `Native`×`Builtin` enum-tag checks in Goose transport verifier (7,990 empty cases; low Clang cost, left intact) |
| `gs_verify_source_Cont_g6` | 16,371 | 3 | — | 0.004 s | Same 17×467 `Native`×`Builtin` enum-tag checks in Goose transport verifier (7,990 empty cases) |

### Clang `-ftime-trace` phase breakdown (baseline vs final)

| Phase | Baseline | After reductions | Delta |
| --- | ---: | ---: | ---: |
| `Frontend` (lex/parse/sema) | 5.193 s | 3.925 s | −24.4% |
| `Optimizer` (IR passes) | 26.422 s | 18.174 s | −31.2% |
| `CodeGenPasses` (ISel/RA/MC) | 31.567 s | 15.424 s | **−51.1%** |
| Total `ExecuteCompiler` (with `-ftime-trace`) | 63.223 s | 37.658 s | **−40.4%** |

## Landed reductions and incremental attribution

1. **Static lookup tables (`let` → `const`)**: Converted `EMOJI_FORWARD`, `EMOJI_REVERSE`,
   `EMOJI_POINTS`, `EMOJI_FOLD`, `EMOJI_NAMES` (and `scripts/regexp_emoji.bb`), plus static
   tables in `realm.goose`, `regexp_properties.goose`, `coerce.goose`, `proxy.goose`,
   `date.goose`, `regexp_object.goose`, and `string_methods.goose` from `let` to `const`.
   Goose emits primitive `const` arrays (`EMOJI_FORWARD`/`EMOJI_REVERSE`) as `static const`
   C data, dropping `gs_init_globals` from 59,357 to 17,092 lines (`OptFunction` 10.57 s → 2.63 s)
   and `__DATA` from 244.4 KB to 75.5 KB.
2. **Native frame formatting (`format_native`)**: Replaced `format(text, "in native frame ", frame.native)`
   in `boundary_detail` with `format_native` containing a single `format(out, which)` call
   for `Builtin` (preserving byte-identical formatting). `source_terminate_g6` shrank from
   48,154 lines / 130.7 KB (67 args) to 157 lines (4 args).
3. **GC marking (`reclaim.goose`)**: Replaced `inline fn mark` / `inline fn mark_link`
   (which expanded `v.parts()` and `mark_string` 6× per site) with a compact inline
   object/primitive filter delegating rare non-objects to non-inline `mark_other`/`mark_link`,
   and boxed `Evacuation&`/`Job&`/`Heap&` via `owner_ref`/`evac_view`/`job_const_view`.
   `source_mark_roots_g6` shrank from 31,442 lines (103 args) to 4,134 lines (3 args).
4. **Deduplicate `source_dispatch` (3 → 2 copies)**: Added `run_unlimited_application`
   using a compile-time mode tag (`UnlimitedOnly` vs `AnyLimit`) so `application.goose`
   only instantiates `<jit::Cache, false>` (falling back to `run_claimed` if metered),
   eliminating the dead `<jit::Cache, true>` copy (−36,698 lines / −96.6 KB) while keeping
   metered `jit::Cache` tests (`jit_tests`, `cache_limits_tests`, `conformance`, `execute`) intact.
5. **Root-struct `owner_ref` + redundant `inline` cleanup**: Added `owner_ref`/`heap_view`
   to core `Heap`/`Job`/`LoopCache`/`Graph` helpers (`node_mut`, `set_node`, `set_slot`,
   `property_row`, `property_mut`, `set_property_row`, `header`, `clear_indexes`,
   `clear_lookup_indexes`, `start`, `retire`, `reset`, `claim`, `invalidate_loops`,
   `type_error`, `range_error`, `dispatch_key`, `form_bridge` helpers), split `try_intrinsic`'s
   non-intrinsic fast check from `run_intrinsic`, and removed `inline` from `construct_at`,
   `invoke`, `read_global`, `read_field`, `read_named`, `write_field`, `invoke_direct`, and
   `enter_closure`.
6. **Exact depfile caching (`build.rs`)**: Passed `--depfile` to `goose` in `compile_bbp_object`
   and switched `build_bbp()`'s `link_bbp()` fingerprint and `cargo::rerun-if-changed` entries
   to the exact 117 imported dependencies in `bbp.d` instead of hashing all 151+ files in
   `crates/big-boy-pants-js/src/` (avoiding full BBP rebuilds when editing any of the 44
   test/standalone files such as `*_tests.goose`, `conformance.goose`, or `execute.goose`).

### Stage-by-stage build metrics (uncontended, no `-ftime-trace`)

| Stage | `bbp.c` lines | `bbp.c` size | `goose` wall | `clang -O2` wall (PGO=off) | Total (PGO=off) | `bbp.o` `__TEXT` | `bbp.o` `__DATA` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Baseline (`d87823b46`) | 1,138,592 | 63.10 MB | 16.00 s | 58.34 s | **74.34 s** | 4,410,781 B | 244,424 B |
| + `const` static tables | 1,095,913 | 62.18 MB | 15.96 s | 46.18 s | **62.14 s** | 4,345,993 B | 75,312 B |
| + `format_native`, `mark`, 2× `dispatch` | 967,314 | 53.24 MB | 13.34 s | 41.00 s | **54.34 s** | 4,066,241 B | 75,312 B |
| + `owner_ref`, cold `inline` removal | 956,549 | 47.28 MB | 11.35 s | 37.12 s | **48.47 s** | 3,914,625 B | 75,480 B |
| + hot dispatch `inline` & `LoopCache`/`Graph` | **940,776** | **46.24 MB** | **10.81 s** | **36.85 s** | **47.66 s** | **3,889,585 B** | **75,480 B** |

### PGO (`LIGHT_CLJS_BBP_PGO=on`) and `_source_dispatch` comparison

| Metric | Baseline | Final | Delta |
| --- | ---: | ---: | ---: |
| `goose --standalone` | 16.00 s (15.69u/0.27s, 1.46 GiB RSS) | 10.81 s (10.46u/0.27s, 1.37 GiB RSS) | **−32.4%** |
| `profile.bb` (inst-compile + train + merge) | 71.30 s (inst-cc 69.89 s, train+merge 1.41 s) | 45.67 s (inst-cc 44.17 s, train+merge 1.50 s) | **−35.9%** |
| `clang -O2 -fprofile-use` | 65.33 s (63.35u/1.92s, 3.19 GiB RSS) | 45.92 s (44.61u/1.29s, 2.64 GiB RSS) | **−29.7%** |
| **Total BBP compile (PGO=on)** | **152.63 s** | **102.40 s** | **−32.9% (−50.23 s)** |
| `bbp-pgo.o` `__TEXT` | 4,321,333 B | 3,779,333 B | −12.5% (−542 KB) |
| Hot `_source_dispatch` code size (PGO=off) | 110.6 KB (36,698 C lines, 17 args) | 81.9 KB (23,457 C lines, 5 args) | **−26.0% (−28.7 KB)** |
| Hot `_source_dispatch` ARM64 stack frame | `sub sp, sp, #0x530` (1,328 B) | `sub sp, sp, #0x4a0` (1,184 B) | **−144 B** |
| All `_source_dispatch` copies combined | 305.8 KB (3 copies, 109,954 C lines) | 159.4 KB (2 copies, 46,734 C lines) | **−47.9% (−146.4 KB)** |

## Runtime validation (Penpot, `PGO=off`, `--esm --no-cache --optimize none --jobs 1`)

All outputs are byte-identical (matching SHA-256 against baseline `d87823b46`):
- `app.render` SHA-256: `1bcfa3c4eb591412b89ef544f36f66ea043fd55cd6a8d912606c514f8fb01a5e`
- `app.main` SHA-256: `82b7e5b797f08d1d4642b117f5949a41ad6f348df189a0d523da8a63991fe1e0`

| Workload | Baseline wall / `trace.engine-ms` / child RSS | Final wall / `trace.engine-ms` / child RSS | Engine delta |
| --- | --- | --- | ---: |
| Penpot `app.render` | 3.04 s / 1716.5 ms / 33.8 MB | 2.96 s / 1601.2 ms / 33.2 MB | **−6.7%** |
| Penpot `app.main` (interleaved R1) | 22.56 s / 16928.7 ms / 86.5 MB | 21.93 s / 16681.6 ms / 85.9 MB | **−1.5%** |
| Penpot `app.main` (interleaved R2) | 20.90 s / 15986.6 ms / 86.5 MB | 20.79 s / 15792.8 ms / 85.9 MB | **−1.2%** |

## Remaining build-time bottlenecks (outside BBP source)

1. **Goose `static const` for struct arrays & stdlib**: `gs_init_globals` still takes 2.63 s
   in Clang (`17,092` lines / 70.7 KB) because Goose emits `static const` C initializers only
   for primitive `const` arrays, not `const` struct arrays (`BUILTINS`, `PROPERTIES`,
   `REALM_FUNCTIONS`) or stdlib `float_text::MAX_EXACT` (4,284 lines).
2. **Single-TU Clang**: `goose -o` does not support `--split`, and `goose build --split`
   rejects `c_headers` (`telemetry.h`, `jit.h`) and `--standalone`.
3. **Rust release re-link cost**: In `Cargo.toml`, `[profile.release]` sets `lto = "thin"`
   and `codegen-units = 1`, so rebuilding `light-cljs` after a BBP change spends ~148 s in
   `rustc` beyond the ~48 s BBP build (PGO=off). For BBP-only iteration, overriding
   `CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` avoids most of
   that Rust recompile cost while keeping `bbp-session.o` at full `-O2`.
