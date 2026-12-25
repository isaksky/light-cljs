# Blood Port Progress Dashboard — `crates/bbp-vm` Systems Layers (Stage 7U+)

Branch: `feat/blood-bbp-systems` (branched from `feat/blood-lexer-parser` at `536947a10`)
Toolchain: `blood 0.0.22` | Scripts: Babashka (`bb`) | CLI: `experiments/blood-cljs/target/blood_bbp_systems`

## Stage Status

| Stage | Scope | Status | Modules Ported | Blood LOC | Rust LOC | Oracle Cases | Diffs | Commit |
|---|---|---|---|---:|---:|---:|---:|---|
| 7U | Heap snapshot, BBPS v1 binary service image & sub-ms fast fork (`snapshot.rs`, `service_image.rs`) | Done | 2 core + tests + systems CLI (4 new files) | 3,865 | 6,845 | 10 lines / 538 B + 4 unit tests | 0 | `28aadc8b1` |
| 7V | GC, ephemerons, cell handles & memory reclamation (`reclaim.rs`, `ephemerons.rs`, `cells.rs`) | Done | 2 core + tests + CLI ext (3 new Blood files) | 1,833 (+484 wire/CLI) | 3,251 | 10 lines / 317 B + 4 unit tests | 0 | (this commit) |
| 7W | Wire numeric-loop JIT (`jit_plan` + `jit_arm64` + `host_jit`) into `vm_eval_core` + hot-loop tuning | Pending | — | — | — | — | — | — |
| 7X | Method JIT (`jit_calls_plan.rs`, `jit_method.rs`, `jit_method_rt.rs`) | Pending | — | — | 9,838 | — | — | — |
| 7Y | Direct session & compiler intrinsics (`compiler_intrinsics.rs`, `form_ops.rs`, `direct_session.rs`, `aot_runtime.rs`) | Pending | — | — | 6,745 | — | — | — |

## Stage 7U Details & Verification

- **Files added** (4,512 total lines across Blood + Rust oracle + Babashka runner):
  - `experiments/blood-cljs/src/bbp/vm_snapshot.blood` (1,480): flat scalar enums (`SnapError`), 56 B `@derive(Copy, Eq)` `SnapObj`, `SnapHeader`, `SnapControl`, `SnapOptions`, `SnapStats`, `VmSnapshot`, full structural/link/value validation (`validate`), `capture`/`capture_with_options`, `fork`/`fork_timed`, and capacity-reusing in-place `restore_into`/`restore_heap_into`.
  - `experiments/blood-cljs/src/bbp/vm_service_image.blood` (1,667): checksummed `"BBPS"` v1 binary format (FNV-1a 64-bit over payload), compact 1-byte-tagged codec covering all 127 `bbp.vm.code.Ins` variants, `encode`, `decode` (validating magic/version/checksum/length + full `snapshot.validate`), `freeze_js`, `install_image`.
  - `experiments/blood-cljs/src/bbp/stage7u_tests.blood` (290): 4 unit tests covering all 25 JS value/object kinds (incl. suspended `Generator`/`AsyncGenerator`, `Proxy`/revocable, `#private`, `Map`/`Set`, `ArrayBuffer`/`DataView`/`TypedArray`, `BigInt`, `Symbol.for`, tagged templates, `eval`/`new Function`), binary round-trip + corruption rejection, `restore_into` + boundary rejection, and full 929 KB `dev_runtime_source()` snapshot/fork/image isolation.
  - `experiments/blood-cljs/src/bbp/stage7_systems_cli.blood` (428): dedicated CLI driver (`stage7u-parity`, `stage7u-bench`, `stage7u-smoke`), built via `blood build light_cljs.bbp.stage7_systems_cli.main -o target/blood_bbp_systems`.
  - `examples/blood_stage7u_oracle.rs` (570): Rust differential oracle against `bbp_vm::{snapshot,service_image}` (zero edits to `src/` or `crates/`).
  - `experiments/blood-cljs/scripts/stage7u_oracle.bb` (77): Babashka runner building/comparing parity, smoke, and benchmarks.
- **Note on Rust oracle fixture**: Rust `bbp-vm`'s `service_image::install` lazy-thaws bytecode via `code.cold` and rejects pre-suspended `Cont::Activation` frames (`application_fork.rs:195`), so `js_fixture_boot` stores `globalThis.genFn` and instantiates/steps it in `js_fixture_check` for the cross-language oracle. Blood's `stage7u_tests.blood` additionally verifies suspended `Generator` and `AsyncGenerator` snapshot/fork directly.
- **Verification Gate**:
  - `blood check --all-errors`: `ok: check` (0 errors)
  - `blood test`: `222/222 passed` (218 executed, 4 cached, 0 failed/skipped/refused)
  - `blood lint`: `0 lint findings`
  - `stage7u_oracle.bb`: `PASS snapshot-parity 10 lines, 538 bytes, 0 diffs`
  - `stage7u-smoke`: `ok objs=358 bytes=52273 img=39994`
  - `stage7o_oracle.bb` regression: `PASS boot 2/131 B, cli-repl 3/382 B, 0 diffs` (`repl-20forms` 12.816 ms vs 7.090 ms, 0.55×)
  - `stage7t_oracle.bb` regression: `PASS js-eval-fn 28/764 B, 0 diffs` (`vm-eval-compile` **0.889 ms** vs 7.838 ms / **8.82× faster**; `vm-new-function` **1.081 ms** vs 7.711 ms / **7.13× faster**)
  - `cargo check --quiet`: ok
  - Merge boundaries clean: `git diff --stat src/ crates/ experiments/blood-cljs/PROGRESS.md experiments/blood-cljs/src/cli.blood` empty.

### Stage 7U Benchmarks (Blood vs Rust)

Full 929 KB `dev_runtime_source()` snapshot metrics:
- Blood: `objs=10920`, `props=15512`, `elems=4143`, `strings=14752`, `units=161411`, `consts=14214`, `captures=7718`, `fns=2731`, `ins=154607`, `footprint_bytes=4,199,082` (39% smaller than Rust's 6,874,060 B), `image_bytes=2,979,519` (30% smaller than Rust's 4,272,996 B).
- Blood `rt-snap-fork-pure` per-fork breakdown: `code_ms=0.045`, `objs_ms=0.427`, `heap_pod_ms=0.037`, **`pure_fork_ms=0.595 ms`** (**180× faster than cold boot**), `fork_plus_eval_ms=1.413 ms`, **`restore_ms=0.192 ms`** (**557× faster than cold boot**).

| Workload | Iterations | Blood | Rust | Ratio (Rust/Blood) | Note |
|---|---:|---:|---:|---:|---|
| `js-cold-boot` | 10 | **0.961 ms** | 2.041 ms | **2.12× faster** | `counts b=3940 r=5070` |
| `js-snap-fork` | 100 | **0.719 ms** (7.2 µs/fork) | 1.216 ms | **1.69× faster** | `counts b=39400 r=50700` |
| `rt-cold-boot` | 3 | 321.320 ms (107.1 ms/boot) | **307.448 ms** | **0.96×** (parity) | `checksum=21` |
| `rt-snap-capture` | 5 | **3.655 ms** (0.73 ms/cap) | 31.609 ms | **8.65× faster** | `counts b=54600 r=45030` |
| `rt-snap-fork` (+ eval) | 20 | **28.269 ms** (1.41 ms/iter) | — | Blood only | `checksum=140` |
| `rt-snap-fork-pure` | 20 | **11.901 ms** (0.595 ms/fork) | 18.751 ms | **1.58× faster** | `counts b=218400 r=180120` |
| `rt-snap-restore` | 20 | **3.846 ms** (0.192 ms/rst) | — | Blood only | `checksum=218400` |
| `rt-img-install` (+ eval) | 5 | 35.570 ms (7.11 ms/install) | **5.224 ms** | 0.15× | `checksum=35` (Blood decodes+validates+checksums all ins eagerly; Rust uses lazy cold thaw) |

### Stage 7U Static Profiles (`blood profile --static`, 0 nested-enum tag-remap traps)

| Function | Code Size | Insns | Frame | Spills | Traps |
|---|---:|---:|---:|---:|---:|
| `bbp.vm.snapshot.fork` | 256 B | 64 | 1,520 B | 0 | 0 |
| `bbp.vm.snapshot.fork_timed` | 308 B | — | 1,568 B | 0 | 3 |
| `bbp.vm.snapshot.rebuild_objs_from_snap` | 1,324 B | 331 | 448 B | 36 | 3 |
| `bbp.vm.snapshot.restore_heap_into` | 8,740 B | 2,185 | 0 B | 192 | 21 |
| `bbp.vm.snapshot.validate` | 2,688 B | 672 | 224 B | 89 | 1 |
| `bbp.vm.snapshot.capture_with_options` | 9,724 B | 2,431 | 3,888 B | 615 | 15 |
| `bbp.vm.service_image.encode` | 26,496 B | 6,624 | 448 B | 189 | 2 |
| `bbp.vm.service_image.decode` | 15,040 B | 3,760 | 0 B | 939 | 18 |

## Stage 7V Details & Verification

- **Files added/updated**:
  - `experiments/blood-cljs/src/bbp/vm_reclaim.blood` (1,320 LOC): sliding-compacting mark-sweep GC with dense flat `Vec<u32>` mark/remap tables (`UNMARKED`/`MARKED`), iterative worklists (zero recursion), full root & overloaded-ID coverage (`BigInt` in `strings`/`units`, `MappedCell`, `ArrayIter` when `cell_init`, `PromiseReaction` mode `0`/`1`/`2`/`3`, `PromiseClosure` tag `0`/`1`/`6..9`, `AsyncGenRequest.promise_oid` as `pid` vs `SuspendedAsync.promise_oid` as `oid`, `DataView` byte offsets, tagged `templates`, unhandled rejections), true ephemeron fixed-point loop for `WeakMap`/`WeakSet`, in-place `std.mem.replace` sliding compaction, and adaptive thresholds.
  - `experiments/blood-cljs/src/bbp/vm_cells.blood` (178 LOC): GC-safe `CellTable` (`Atom`, `Volatile`, `Delay`, free-list slot reuse, `collect_with_cells` root pinning & relocation across compaction).
  - `experiments/blood-cljs/src/bbp/stage7v_tests.blood` (335 LOC): 4 unit tests covering 40k-iter temp allocation stress across all object/buffer/BigInt/Map/Set/RegExp/Date kinds, unreachable & reachable cycles + `class`/`super`/`#private`/`arguments`/`Proxy`/revocable/tagged-template/`Generator`/`async`/`await`/`AsyncGenerator`/unhandled-rejection survival, multi-hop `WeakMap`/`WeakSet` ephemeron chain & dead-entry sweeping (`weak_swept == 80`, then `4` after dropping `k1`), and `CellTable` + 40-round 929 KB `dev_runtime_source()` bounded heap growth + snapshot-after-GC / GC-after-fork interop.
  - Wiring in `vm_eval_core.blood` (+95 LOC: GC fields, `gc_inhibit` wrappers on `call_sync_nt`/`gen_resume`/`async_gen_run_step`, periodic `maybe_collect` safepoint in `run_until_depth` at `stop_depth == 0 && (steps & 1023) == 0 && gc_inhibit == 0`, between-microtask check in `run_jobs`, `SessionVm.{collect_gc, set_gc_thresholds, heap_metrics}`), `vm_eval_builtins.blood` (+4 LOC: `cell_immutable` WeakMap/WeakSet tag, `gc_buf_bytes` tracking), `vm_snapshot.blood` (+31 LOC: GC field init/reset), and `stage7_systems_cli.blood` (+354 LOC: `stage7v-parity`, `stage7v-bench`, `stage7v-smoke`).
  - `examples/blood_stage7v_oracle.rs` (258 LOC) + `experiments/blood-cljs/scripts/stage7v_oracle.bb` (73 LOC).
- **Verification Gate**:
  - `blood check --all-errors`: `ok: check` (0 errors)
  - `blood test`: `226/226 passed` (81 executed, 145 cached, 0 failed/skipped/refused)
  - `blood lint`: `ok: 0 lint findings`
  - `stage7v_oracle.bb`: `stage7v-smoke ok reclaimed=504 after=357`, `PASS gc-parity 10 lines, 317 bytes, 0 diffs`
  - `stage7u_oracle.bb` regression: `PASS snapshot-parity 10 lines, 538 bytes, 0 diffs` (`rt-cold-boot` 309.871 vs 320.163 ms / **1.03×**; `rt-snap-fork-pure` 12.008 vs 22.256 ms / **1.85×**)
  - `stage7o_oracle.bb` regression: `PASS boot 2/131 B, cli-repl 3/382 B, 0 diffs` (`repl-20forms` 12.873 vs 6.966 ms / 0.54×)
  - `stage7t_oracle.bb` regression: `PASS js-eval-fn 28/764 B, 0 diffs` (`vm-eval-compile` **0.912** vs 8.089 ms / **8.87×**; `vm-new-function` **1.098** vs 7.706 ms / **7.02×**)
  - `cargo check --quiet`: ok; merge boundaries clean (`git diff --stat src/ crates/ experiments/blood-cljs/PROGRESS.md experiments/blood-cljs/src/cli.blood` empty).

### Stage 7V Benchmarks (Blood vs Rust)

| Workload | Blood | Rust | Ratio (Rust/Blood) | Reclamation / Checksum |
|---|---:|---:|---:|---|
| `gc-obj-closure-50k` | 37.622 ms | **8.531 ms** | 0.23× | `cols=5 final_objs=356 reclaimed_objs=150005 checksum=1250025000` |
| `gc-string-50k` | 50.716 ms | **28.722 ms** | 0.57× | `cols=7 final_strs=7 reclaimed_units=1829636 checksum=801850` |
| `gc-buffer-200x16k` | **1.272 ms** | 1.904 ms | **1.50× faster** | `cols=6 final_buf_bytes=0 reclaimed_objs=405 checksum=42992` |
| `gc-rt-50-rounds` | 84.159 ms | **14.429 ms** | 0.17× | `cols=5 final_objs=7378 reclaimed_objs=49755 checksum=28650` (Blood compiles 50 `eval_script` rounds; Rust runs 1 JS loop) |

Bounded heap proof: across 40 repeated CLJS `dev_runtime_source()` evaluation rounds (`stage7v_tests`), `objs_after` after round 40 stayed within `<= round_10 + 64` and `<= base + 512`.

### Stage 7V Static Profiles (`blood profile --static`, 0 nested-enum tag-remap traps)

| Function | Code Size | Insns | Frame | Spills | Traps |
|---|---:|---:|---:|---:|---:|
| `bbp.vm.reclaim.collect_with_roots` | 1,536 B | 384 | 656 B | 0 | 5 |
| `bbp.vm.reclaim.trace_obj` | 5,184 B | 1,296 | 160 B | 120 | 10 |
| `bbp.vm.eval_core.run_until_depth` | 11,008 B | 2,752 | 1,488 B | 245 | 46 |
