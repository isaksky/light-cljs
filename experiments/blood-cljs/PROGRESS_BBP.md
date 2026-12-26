# Blood Port Progress Dashboard — `crates/bbp-vm` Systems Layers (Stage 7U+)

Branch: `feat/blood-bbp-systems` (branched from `feat/blood-lexer-parser` at `536947a10`)
Toolchain: `blood 0.0.22` | Scripts: Babashka (`bb`) | CLI: `experiments/blood-cljs/target/blood_bbp_systems`

## Stage Status

| Stage | Scope | Status | Modules Ported | Blood LOC | Rust LOC | Oracle Cases | Diffs | Commit |
|---|---|---|---|---:|---:|---:|---:|---|
| 7U | Heap snapshot, BBPS v1 binary service image & sub-ms fast fork (`snapshot.rs`, `service_image.rs`) | Done | 2 core + tests + systems CLI (4 new files) | 3,865 | 6,845 | 10 lines / 538 B + 4 unit tests | 0 | `28aadc8b1` |
| 7V | GC, ephemerons, cell handles & memory reclamation (`reclaim.rs`, `ephemerons.rs`, `cells.rs`) | Done | 2 core + tests + CLI ext (3 new Blood files) | 1,833 (+484 wire/CLI) | 3,251 | 10 lines / 317 B + 4 unit tests | 0 | `b759aae27` |
| 7W | Wire numeric-loop JIT (`jit_plan` + `jit_arm64` + `host_jit`) into `vm_eval_core` + hot-loop tuning | Done | 2 core + tests + C host + CLI/cdylib | 1,315 (+511 core/CLI + 106 C) | 1,879 | 12 lines / 261 B + 2 unit tests | 0 | `53780ef72` |
| 7X | Method JIT (`jit_calls_plan.rs`, `jit_method.rs`, `jit_method_rt.rs`) | Done | 3 core + tests + C host + CLI/cdylib | 3,825 (+276 core/CLI/C) | 9,838 | 14 lines / 346 B + 4 unit tests | 0 | `3cdfac457` |
| 7Y | Direct session & compiler intrinsics (`compiler_intrinsics.rs`, `form_ops.rs`, `direct_session.rs`, `aot_runtime.rs`) | Done | 4 core + tests + CLI ext | 3,678 (+557 core/CLI) | 6,745 | 16 lines / 625 B + 5 unit tests | 0 | `42e0ac16c` |
| 7Z | Systems wiring: `SessionVm.call_fn`, zero-copy `into_session`, fast BBPS decode, `vm_runtime_cache`, GC-safe `MacroHost` & `ReplSession` caching | Done | 1 core + tests + oracle + 7 wired/opt | 326 (+1,494/-369 wire/opt/CLI) | — | 11 lines / 283 B + 5 unit tests | 0 | `bb1ce67f8` |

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

## Stage 7W Details & Verification

- **Files added/updated**:
  - `experiments/blood-cljs/src/bbp/vm_numeric_loop.blood` (750 LOC): pure-Blood (`0 needs`) numeric-loop recorder & unboxed `f64` trace runner mirroring `crates/bbp-vm/src/numeric_loop.rs`, extending `LoopMember` tracking to script-level numeric globals (`let`/`var`) plus `.Array`/`.JsTypedArray` `.length`, `ViewRead`, and `Index` table reads.
  - `experiments/blood-cljs/src/bbp/vm_numeric_jit.blood` (471 LOC): native `MAP_JIT` (`@indirect`) numeric-loop compiler, code cache with machine-code byte deduplication, table bank manager, integer->f64 overflow widening/retry, exact deopt to interpreter, and `evaluate_jit`/`run_code_jit`/`eval_js_jit`/`eval_script_jit`.
  - `experiments/blood-cljs/src/bbp/vm_eval_core.blood` (+512 / -126 LOC): `jit_enabled` flag, single-dispatch fused instruction execution (`.LoadLoad`, `.LoadConst`, `.LoadJumpUnless`, `.DupStorePop`, `.StrictEqJumpUnless`, `.StrictEqNot`, `.StrictEqNotBranch`, `.NotBranch`, `.CapturePair`, `.CaptureRead*`), zero-alloc `fast_call_closure_from_stack`, fast `.Return`, `fast_num_binary`, zero-string-alloc `.length`/`.GetIndexed`/`.SetIndexed` (inline `Int32Array` fast path), cold arms extracted to `exec_cold_ins`, backward-jump loop-JIT hook (`HOT_THRESHOLD = 16`), and `run_until_depth_jit_step`/`prepare_run_code`/`prepare_session_script`/`empty_heap_pub` — keeping `vm_eval_core` 100% pure (`0 needs`).
  - `experiments/blood-cljs/src/bbp/vm_snapshot.blood` (+2 LOC): `jit_enabled: true` in `build_heap_from_snap` / `restore_heap_into`.
  - `experiments/blood-cljs/src/bbp/stage7w_tests.blood` (94 LOC): 2 unit tests covering pure numeric-loop parity and live ARM64 `MAP_JIT` integer sum, overflow widening, break deopt, `Int32Array`/`Float64Array` `ViewRead`, and GC invalidation between JIT loops.
  - `experiments/blood-cljs/src/bbp/stage7_systems_cli.blood` + `experiments/blood-cljs/src/bbp/stage7_jit_host.c` (106 LOC) + `experiments/blood-cljs/package.blood` (+1 line `"blood_bbp_*"` in `ffi.symbols`): sanctioned local-FFI `@export` `cdylib` (`libblood_bbp_jit.dylib` + `blood_bbp_jit.h`) hosting live `MAP_JIT` parity/smoke/bench cleanly without modifying `src/cli.blood` or `PROGRESS.md`.
  - `examples/blood_stage7w_oracle.rs` (76 LOC) + `experiments/blood-cljs/scripts/stage7w_oracle.bb` (80 LOC).
- **Verification Gate**:
  - `blood check --all-errors`: `ok: check` (0 errors)
  - `blood test`: `228/228 passed` (83 executed, 145 cached, 0 failed/skipped/refused)
  - `blood lint`: `ok: 0 lint findings`
  - `stage7w_oracle.bb`: `stage7w-smoke ok compiled=1 iters=6968 int_plans=2`, `PASS jit-loop-parity 12 lines, 261 bytes, 0 diffs` (`interp == pure loop == live ARM64 MAP_JIT == Rust bbp-vm`)
  - `jit_stats` (`stage7w-bench`): `compiled=3 reused=49 int_plans=52 float_plans=0 iters=1253968 exits=52 retries=0 skipped=0`
  - All 6 regression oracles PASSED (0 diffs): `stage7j` (`40 lines / 2,369 B`), `stage7r` (`31 lines / 987 B` + `4 cases / 24 B`), `stage7u` (`10 lines / 538 B`), `stage7v` (`10 lines / 317 B`), `stage7o` (`2/131 B` + `3/382 B`), `stage7t` (`28 lines / 764 B`).
  - `cargo check --quiet`: ok; forbidden files clean (`git diff --stat src/ crates/ experiments/blood-cljs/PROGRESS.md experiments/blood-cljs/src/cli.blood` empty).

### Stage 7W Benchmarks (Blood Pure + Live ARM64 `MAP_JIT` vs Rust)

| Workload | Blood | Rust | Ratio (Rust/Blood) | Note |
|---|---:|---:|---:|---|
| `vm-loop-sum-pure` (50k) | **0.996 ms** | — | Blood only | pure `run_numeric_loop` (`checksum=1249975000`) |
| `vm-loop-sum` (50k, `MAP_JIT`) | **0.059 ms** | 1.499 ms | **25.41× faster** | **16.9× faster** than pure (`checksum=1249975000`) |
| `vm-loop-sum-1m` (1M, `MAP_JIT`) | **0.779 ms** | 2.210 ms | **2.84× faster** | `checksum=1783293664` |
| `vm-ta-read-sum` (`Int32Array(4096)` × 50, `MAP_JIT`) | **1.902 ms** | 5.613 ms | **2.95× faster** | `checksum=26316800` |
| `vm-fib-rec` (`fib(21)`) | 5.264 ms | **1.279 ms** | 0.24× | pure interp (`checksum=10946`; Method JIT in 7X) |
| `vm-typed-array` (prefix sum) | 8.983 ms | **7.052 ms** | 0.79× | `stage7w_oracle` (`checksum=112640`) |

Regression oracle speedups from Stage 7W hot-loop tuning:
- `stage7j` `vm-loop-sum` (pure!): `10.313 ms` (0.42×) -> **1.121 ms** (**3.86× faster than Rust**, **9.2× speedup**)
- `stage7r` `vm-typed-array` (pure!): `16.302 ms` (0.48×) -> **2.852 ms** (**2.49× faster than Rust**, **5.7× speedup**)
- `stage7r` `vm-gen-sum`: **2.017 ms** vs 3.934 ms (**1.95× faster**)
- `stage7u` `rt-snap-fork-pure`: **0.449 ms/fork** (`8.986 ms / 20` vs 14.474 ms, **1.61× faster**); `rt-snap-restore` **0.180 ms/restore**
- `stage7u` `rt-snap-capture`: **2.624 ms** vs 22.779 ms (**8.68× faster**)
- `stage7v` `gc-buffer-200x16k`: **1.164 ms** vs 1.710 ms (**1.47× faster**); `gc-obj-closure-50k` `32.995 ms`; `gc-string-50k` `43.686 ms`; `gc-rt-50-rounds` `72.304 ms`
- `stage7o` `repl-20forms`: `11.766 ms` vs 6.910 ms (0.59×)
- `stage7t` `vm-eval-compile`: **0.835 ms** vs 7.357 ms (**8.81× faster**); `vm-new-function`: **1.008 ms** vs 7.167 ms (**7.11× faster**)

### Stage 7W Static Profiles (`blood profile --static`, 0 nested-enum tag-remap traps)

| Function | Code Size | Insns | Frame | Spills | Traps |
|---|---:|---:|---:|---:|---:|
| `bbp.vm.eval_core.run_until_depth_inner` | 14,144 B (10.8% L1I) | 3,536 | **0 B** (down from 1,488 B) | **197** (down from 245) | 83 |
| `bbp.vm.numeric_loop.run_numeric_loop` | 1,600 B | 400 | 320 B | 22 | 18 |
| `bbp.vm.numeric_jit.advance` | 2,048 B | 512 | 240 B | 28 | 22 |

## Stage 7X Details & Verification

- **Files added / updated** (3,976 new lines across Blood + Rust oracle + Babashka runner):
  - `experiments/blood-cljs/src/bbp/vm_jit_calls_plan.blood` (894): pure-Blood (`0 needs`) call-shape planner porting `crates/bbp-vm/src/jit_calls_plan.rs` (`Type`, `Action`, `TraceMode`, `TypeWork`, `Row`, `Step`, `Activation`, `Plan`, `State`, `record`, `trace`, `binary_step`, `field`, `element`, `type_test`, `primitive_test`, `push_frame`, plus `execute_plan` specialized runner with guard checks).
  - `experiments/blood-cljs/src/bbp/vm_jit_method.blood` (2,100): pure-Blood (`0 needs`) ARM64 live `MAP_JIT` + x86-64 System V AMD64 Method JIT compiler and trampolines (`MethodCtxBuf` flat `u64` layout, `GlobalNameTable`, `eligible` with `f.kind < 2`, fused compare-branch, inline numeric/bitwise/remainder/equality/truthy/`typeof`, inline `GetGlobal`, inline `Capture`/`CaptureRead*`, direct `BLR` native calls with `CTX_WANT_COMPILE_FID` on-demand callee compilation, pre-frame depth guard, backedge step-budget guard, exact bail/deopt unwind).
  - `experiments/blood-cljs/src/bbp/vm_jit_method_rt.blood` (700): Method JIT runtime (`MethodStats`, `MethodCache`, mmap'd flat tables, `code_sig` FNV-1a identity reset for safe cache reuse across distinct scripts, `method_compile_fn`, `method_sync_context` with O(k) mutable captured-cell & global refresh, `method_try_enter` with up to 8 callee-compile retries, unified `evaluate_method_jit`/`run_code_method_jit`/`eval_js_method_jit`/`eval_script_method_jit` combining Stage 7W numeric-loop JIT + Stage 7X Method JIT).
  - `experiments/blood-cljs/src/bbp/stage7x_tests.blood` (131): 4 tests covering call-shape planner record/specialize/deopt, ARM64 + x64 encoders, live ARM64 `MAP_JIT` (`fib(21)`, mutual recursion `even(120)`/`odd`, `tak(14,10,6)`, mixed-type deopt, step-limit exhaustion), and `SessionVm` + GC coherence.
  - Pure hooks & host extensions: `vm_code.blood` (`op_depth`), `vm_numeric_loop.blood` (`method_enabled`/`method_ready`/`method_state`/`method_hot`/`enable_method_jit`), `vm_eval_core.blood` (`append_session_code` depths/heights/deep_depths rebase, `note_method_call`, `.Call`/`.CallMethod` hooks, `f.kind < 2` fix matching `vm_js_image.blood` & Rust `jit_method.rs`), `stage7_systems_cli.blood` (`@export("blood_bbp_stage7x_*")`), `stage7_jit_host.c` (`stage7x-smoke`/`parity`/`bench`).
  - `examples/blood_stage7x_oracle.rs` (79) + `experiments/blood-cljs/scripts/stage7x_oracle.bb` (72): 14-case parity oracle & 6 head-to-head benchmarks against Rust `bbp-vm`.
- **Key fix discovered in testing**: Ordinary JS `function` declarations have `Function.kind == 1` (`flags |= 256` in `vm_js_image.blood`), not `0` (`0` = arrow/script/method). Aligning `f.kind < 2` matched Rust `jit_method.rs`/`jit_calls_plan.rs` and enabled both live Method JIT and `fast_call_closure_from_stack`.
- **Verification Gate**:
  - `blood check --all-errors`: `ok: check` (0 errors)
  - `blood test`: **`232/232 passed`** (0 failed, 0 skipped, 0 refused)
  - `blood lint`: **`ok: 0 lint findings`**
  - `stage7x_oracle.bb`: `stage7x-smoke ok compiled=2 entries=21 native_steps=35411 x64_bytes=371` | **`PASS method-jit-parity 14 lines, 346 bytes, 0 diffs`** (`deopts=0 skipped=0`, `1,292,537` native steps across bench suite)
  - All 7 regression oracles PASSED (0 diffs): `stage7w` (`12/261 B`, `vm-loop-sum` `0.066 ms` = `24.55×`, `vm-ta-read-sum` `2.027 ms` = `3.25×`), `stage7u` (`10/538 B`), `stage7v` (`10/317 B`), `stage7j` (`40/2,369 B`), `stage7r` (`31/987 B` + `4 cases`, `vm-typed-array` `2.980 ms` = `2.60×`), `stage7o` (`2/131 B` + `3/382 B`), `stage7t` (`28/764 B`, `vm-eval-compile` `9.41×`, `vm-new-function` `7.75×`).
  - `cargo check --quiet`: exit 0; `git diff --stat src/ crates/` empty; zero forbidden files touched.

### Stage 7X Benchmarks (Blood Live ARM64 `MAP_JIT` Method JIT vs Rust)

| Workload | Blood | Rust | Ratio (Rust/Blood) | Note |
|---|---:|---:|---:|---|
| `vm-fib-rec` (`fib(21)`) | **0.192 ms** | 1.446 ms | **7.53× faster** | **26.2× faster** than Stage 7W pure (`5.026 ms`, `checksum=10946`) |
| `vm-tak` (`tak(18,12,6)`) | **0.276 ms** | 3.910 ms | **14.17× faster** | `checksum=7` |
| `vm-mutual-rec` (`even(400)` × 100) | **0.498 ms** | 2.877 ms | **5.78× faster** | `checksum=100` |
| `vm-loop-in-fn` (`sumLoop(1000)` × 100) | **1.350 ms** | 3.113 ms | **2.31× faster** | `checksum=49950000` |
| `vm-call-chain` (`f4` × 10k from script) | 4.489 ms | **1.909 ms** | 0.43× | 10k top-level script→method boundary entries (`checksum=115141976`) |
| `vm-fib-28` (`fib(28)`) | 4.614 ms | **1.382 ms** | 0.30× | 1,028,457 raw native ARM64 calls (~4.5 ns/call); Rust uses memoization (`checksum=317811`) |

### Stage 7X Static Profiles (`blood profile --static`, 0 nested-enum tag-remap traps)

| Function | Code Size | Insns | Frame | Spills | Traps |
|---|---:|---:|---:|---:|---:|
| `bbp.vm.eval_core.run_until_depth_inner` | 14,592 B (11.1% L1I) | 3,648 | **0 B** | 261 | 86 |
| `bbp.vm.jit_method.compile_method_arm64` | 21,260 B (16.2% L1I) | 5,315 | 480 B | 345 | 49 |
| `bbp.vm.jit_method_rt.method_try_enter` | 4,544 B (3.5% L1I) | 1,136 | 656 B | 82 | 16 |
| `bbp.vm.jit_calls_plan.trace` | 11,776 B (9.0% L1I) | 2,944 | 464 B | 189 | 53 |

## Stage 7Y Details & Verification (`42e0ac16c`)

- **Files added / updated** (4,329 new lines across Blood + Rust oracle + Babashka runner; +557/-1 hook/CLI lines):
  - `experiments/blood-cljs/src/bbp/vm_compiler_intrinsics.blood` (674): pure-Blood (`0 needs`) compiler intrinsics & exact Murmur3 / Java-style string hashing matching `crates/bbp-vm/src/source_vm.rs:9878-9954` (`Intrinsic`, 256-entry direct-mapped `RuntimeKindSite` cache, `IntrinsicTable`, `imul32`, `rotl32`, `mix_k1`, `mix_h1`, `fmix`, `hash_int`, `mix_collection_hash`, `hash_units`, `hash_str_chars`, `hash_chars`, `string_java_hash_units`, `string_java_hash_str`, `hash_named_raw`, `hash_named`, `hash_ordered_words`, `hash_unordered_words`, `dense_slot`, `data_slot`, `class_index`, `fast_class_index`, `runtime_value`, `test_predicate`, `direct_count`, `vector_nth`, `deref_atom`, `reset_atom`, `meta_of`, `is_reduced`, `not_structural`, `string_parts`, `copy_reader_row`, `kind_in`, `install_intrinsics`, `try_intrinsic`).
  - `experiments/blood-cljs/src/bbp/vm_form_ops.blood` (1,080): pure-Blood (`0 needs`) persistent form & struct runtime (`FormKind`, `Rejected`, `FormHandle`, `FormNode`, `StructTypeDef`, `FormStore`, `List`/`Vector`/`MapEntry`/`Map`/`Set`/`Symbol`/`Keyword`/`Queue`, records `flavor=1` & mutable structs `flavor=2`, `form_predicate` ops `47/58/59/62/64/83..88/103/122`, `form_equal`, `struct_equal`, `form_hash` incl. Keyword `+0x9e3779b9`, `struct_hash`, `hash_value`, `identity_hash`, `form_count`/`get`/`contains`/`assoc`/`record_as_map`/`remove`/`conj`/`empty`/`keys`/`meta`/`exported_meta`, `initializer_slot` ops `77/78/79`, `seal_value`, `seal_reachable`, `compare_values`).
  - `experiments/blood-cljs/src/bbp/vm_aot_runtime.blood` (613): pure-Blood (`0 needs`) AOT runtime (`AotPropIC`, `AotDeoptFrame`, `ThisMode`, `AotRuntime`, `aot_capture_fault`, `aot_get_named` IC hit/miss/populate, `aot_set_named`, `aot_get_global_miss`, `aot_get_elem`/`set_elem`, `aot_append`/`append_hole`, `aot_set_proto`, `aot_delete`, `aot_in`, `aot_instanceof`, `aot_to_string`, `aot_to_property_key`, `aot_this`, `aot_require_object`/`require_coercible`/`check_spread`, `aot_own_keys`, `aot_is_enumerable`, `aot_copy_data`, `aot_array_iter_step`, `aot_record_deopt_frame`, `aot_finish_deopt` mid-function bytecode resume).
  - `experiments/blood-cljs/src/bbp/vm_direct_session.blood` (938): pure-Blood (`0 needs`) synchronous `DirectSession` state machine (`TAG_*` matching `direct_session.rs:27-36`, JSON codec + compact binary codec aligned to `session_wire.rs:35-44` with `0=Null, 1=False, 2=True, 3=I32, 4=F64, 5=String, 6=Utf16, 8=Array, 9=Object`, `from_script`/`from_service_image`, `step` incl. `FORK <cap>` & `RESTORE<bytes>`, zero-wire `prepare_direct`/`run_direct`/`step_grow_direct`/`step_continue_direct`/`call_envelope`, re-entrant `TAG_HOST` callbacks + self-handled `["objectBytes"]`/`["collect"]`, GC-safe `collect_session_gc` relocating `cells`/`entry`/`last_result`/`effect_arg`, and `entry_name` refresh on `RESTORE`).
  - Cooperative preemption & host-effect hooks: `vm_eval_core.blood` (+63: `slice_limit`, `effect_pending`, `effect_arg`, `deliver_effect_reply`, `install_host_call_builtin` bid `900`, `start_call_frame`, `run_eval_slice`, `is_instanceof_pub`), `vm_eval_builtins.blood` (+5: bid `900` `__bbpHostCall`), `vm_snapshot.blood` (+6: field init/reset), `stage7_systems_cli.blood` (+484: `stage7y-smoke`, `stage7y-parity`, `stage7y-bench`).
  - `experiments/blood-cljs/src/bbp/stage7y_tests.blood` (373): 5 unit tests covering intrinsics/Murmur3, form ops/records/mutable structs/sealing, AOT ICs/object ops/deopt resume, `DirectSession` JSON+binary+host+`objectBytes`/`collect`+GC relocation+preemption+`FORK`/`RESTORE`, and booting full 929 KB `dev_runtime_source()` in `DirectSession`.
  - `examples/blood_stage7y_oracle.rs` (578) + `experiments/blood-cljs/scripts/stage7y_oracle.bb` (73): 16-line differential parity oracle (incl. exact 15-byte binary frame `08020000000307000000030e000000`, CLJS runtime hashes, `FORK`/`RESTORE` isolation, and 929 KB `dev_runtime_source()` in `DirectSession`) + 5 head-to-head benchmarks against Rust `bbp-vm`.
- **Key fix discovered in testing**: When `__bbpHostCall(['collect'])` compacted `VmHeap.objs`, `s.entry` / `s.last_result` / `s.vm.heap.effect_arg` needed to be included in `collect_with_roots` alongside `CellTable` (`collect_session_gc`); also `run_ticks` needed to handle `EvalResult.status == .Returned` directly (returned by `op_return`).
- **Verification Gate**:
  - `blood check --all-errors`: `ok: check` (0 errors)
  - `blood test`: **`237/237 passed`** (0 failed, 0 skipped, 0 refused)
  - `blood lint`: **`ok: 0 lint findings`**
  - `stage7y_oracle.bb`: `stage7y-smoke ok intrinsics=1 forms=19 aot_hits=0 direct_fork_bytes=41249` | **`PASS stage7y-parity 16 lines, 625 bytes, 0 diffs`**
  - All 8 regression oracles PASSED (**0 diffs**):
    - `stage7x` (`14/346 B`, `vm-fib-rec` `0.196 ms` = `7.02×`, `vm-tak` `0.288 ms` = `13.06×`, `vm-mutual-rec` `0.486 ms` = `5.57×`, `vm-loop-in-fn` `1.230 ms` = `2.37×`)
    - `stage7w` (`12/261 B`, `vm-loop-sum` `0.063 ms` = `24.38×`, `vm-loop-sum-1m` `0.833 ms` = `2.72×`, `vm-ta-read-sum` `1.931 ms` = `2.99×`)
    - `stage7v` (`10/317 B`, `gc-buffer-200x16k` `1.172 ms` = `1.45×`)
    - `stage7u` (`10/538 B`, `rt-snap-fork-pure` `0.479 ms/fork` = `1.56×`, `rt-snap-restore` `0.187 ms`, `rt-snap-capture` `2.831 ms` = `8.28×`)
    - `stage7j` (`40/2,369 B`, `vm-loop-sum` `1.123 ms` = `3.90×`)
    - `stage7r` (`31/987 B` + `4 cases / 24 B`, `vm-gen-sum` `2.131 ms` = `1.89×`, `vm-typed-array` `2.960 ms` = `2.49×`)
    - `stage7o` (`2/131 B` + `3/382 B`, `repl-20forms` `11.679 ms` = `0.61×`)
    - `stage7t` (`28/764 B`, `vm-eval-compile` `0.853 ms` = `8.95×`, `vm-new-function` `1.010 ms` = `7.33×`)
  - `cargo check --quiet`: exit 0; `git diff --stat src/ crates/ experiments/blood-cljs/PROGRESS.md experiments/blood-cljs/src/cli.blood experiments/blood-cljs/package.blood` empty.

### Stage 7Y Benchmarks (Blood vs Rust)

| Workload | Blood | Rust | Ratio (Rust/Blood) | Note |
|---|---:|---:|---:|---|
| `direct-1000-calls` (binary wire) | **0.075 ms** | 0.148 ms | **1.97× faster** | `checksum=1499500` |
| `direct-host-200-rt` (JSON wire) | 0.169 ms | **0.107 ms** | 0.63× | `checksum=59900` |
| `form-ops-10k` (Murmur3 + named) | **0.119 ms** | 0.124 ms | **1.04× faster** | `checksum=95324199` |
| `aot-ic-50k` (monomorphic IC) | **0.432 ms** | 5.928 ms | **13.72× faster** | Blood `AotRuntime` IC vs Rust JS loop (`checksum=350000`) |
| `direct-rt-fork-eval` (10× full decode+eval) | 57.631 ms | **8.538 ms** | 0.15× | `image_bytes`: Blood `2,980,429 B` (30% smaller) vs Rust `4,273,914 B`; Blood eagerly decodes+validates+checksums full image (`rt-snap-fork-pure` in-memory is `0.479 ms/fork`, `1.56×` faster) (`checksum=90`) |

### Stage 7Y Static Profiles (`blood profile --static`, 0 nested-enum tag-remap traps)

| Function | Code Size | Frame | Spills | Traps |
|---|---:|---:|---:|---:|
| `bbp.vm.eval_core.run_until_depth_inner` | 14,976 B | **0 B** | 282 | 86 |
| `bbp.vm.direct_session.DirectSession.step` | 3,364 B | 4,192 B | 11 | 4 |
| `bbp.vm.direct_session.DirectSession.step_grow_direct` | 256 B | 0 B | 0 | 0 |
| `bbp.vm.form_ops.form_hash` | 1,216 B | 128 B | 8 | 1 |
| `bbp.vm.compiler_intrinsics.runtime_value` | 1,024 B | 48 B | 0 | 0 |
| `bbp.vm.aot_runtime.aot_get_named` | 1,600 B | 144 B | 4 | 12 |

## Stage 7Z Details & Verification

- **Files added / updated** (399 new lines across Blood + Babashka oracle; +1,494/-369 across 7 existing Blood files):
  - `experiments/blood-cljs/src/bbp/vm_eval_core.blood` (+64): `SessionVm.call_fn(callee, recv, args, step_limit)` avoiding JS parse/compile on repeated calls; handles uninitialized, synchronous builtins (`frames.is_empty()`), returned, thrown, and non-callable `bbp.vm.code.Fault.TypeError` cleanup cleanly.
  - `experiments/blood-cljs/src/bbp/vm_snapshot.blood` (+245): `move_objs_from_snap` (moving `Prop`s via `std.mem.replace` with inline empty dummy `Prop`) and zero-copy `into_session(move snap, mut ctrl)` (moving 18 flat `Vec`s in O(1), `copied_bytes = 0`).
  - `experiments/blood-cljs/src/bbp/vm_service_image.blood` (+586/-313): preserved BBPS v1 wire format (`encode` untouched); replaced per-element `pod.read_*` `Option` boxing with `@overflow(wrap)` direct LE slice readers (`le_u16`/`le_u32`/`le_u64`), bulk slice-once readers (`read_vals`, `read_u8s`, `read_u16s`, `read_u32s`, `read_u64s`, `read_ranges`), extracted fixed-size record readers (`read_objs_vec`, `read_strings_vec`, `read_map_pairs_vec`, `read_dates_vec`, `read_bound_fns_vec`, `read_proxies_vec`, `read_templates_vec`, `read_promises_vec`, `read_reactions_vec`, `read_promise_closures_vec`, `read_bools_vec`, `read_microtasks_vec`, `read_typed_arrays_vec`, `read_functions_vec`, `read_ins_vec`, `read_sites_vec`, `read_site_sources_vec`, plus async/generator/regexp readers); `install_image` now calls `into_session`.
  - `experiments/blood-cljs/src/bbp/vm_direct_session.blood` (+4/-10): `from_service_image` and `RESTORE` use `install_image` instead of `decode` + `restore_into` (preserving exact error messages and `entry` refresh).
  - `experiments/blood-cljs/src/bbp/vm_runtime_cache.blood` (134): 128-bit double FNV-1a `cache_key_hex` (versioned by `FORMAT_VERSION` and `SNAPSHOT_VERSION`), `temp_cache_dir`, `image_filename`, `load_cached_image`, and atomic `save_cached_image` (`std.sys.Fs.write_atomic`).
  - `experiments/blood-cljs/src/macro_host.blood` (+193/-35): extracted `boot_base_macro_vm()` + `finalize_macro_host()`, added `mh.formatErr`, cached JS handles (`rt_val`, `mh_val`, `invoke_fn`, `err_fmt_fn`, `macros_oid`) with `handles_gc_gen`-guarded `rebind_handles()`/`ensure_handles()`, `gc_inhibit` around descriptor construction, direct `call_fn` in `expand_macro` & `format_vm_err`, direct `macros_oid` registration, `MacroHostSnapshot`, `capture_snapshot`, `fork_from_snapshot`, `from_bbps_bytes`, `boot_cached` (`"mh-v2"`/`"bridge-v2"`), `fork_worker`, and `collect_gc`. Existing public signatures unchanged.
  - `experiments/blood-cljs/src/repl_session.blood` (+145/-28): extracted `boot_base_repl_vm()` + `finalize_repl_session()` (applying `install_repl_io()` and `EvalCliOptions` post-boot/fork so one cached BBPS image serves any options), cached JS handles (`commit_fn`, `set_err_fn`, `set_ns_fn`, `make_err_fn`) with `handles_gc_gen`-guarded `rebind_handles()`/`ensure_handles()`, `gc_inhibit` around interning in `remember_synthetic_error`, direct `call_fn` for commit/`sync_vm_ns`/`remember_synthetic_error`/thrown-error formatting, `ReplRuntimeSnapshot`, `capture_base_snapshot`, `from_snapshot`, `from_bbps_bytes`, `new_cached` (`"rt-v2"`/`"repl-base-v3"`), and `collect_gc`. Existing public signatures unchanged.
  - `experiments/blood-cljs/src/bbp/stage7z_tests.blood` (192): 5 unit tests covering `SessionVm.call_fn`, zero-copy `into_session` + corruption rejection, `vm_runtime_cache`, `MacroHost` cached boot/fork/worker/GC rebind, and `ReplSession` cached boot/option isolation/GC rebind.
  - `experiments/blood-cljs/src/bbp/stage7_systems_cli.blood` (+276/-2): added `stage7z-smoke`, `stage7z-parity`, `stage7z-bench` (wiring all new public APIs; `main` now needs `{ std.sys.Env, std.sys.Fs, std.sys.Stdio }`).
  - `experiments/blood-cljs/scripts/stage7z_oracle.bb` (73): Babashka runner verifying smoke, cold-vs-cached/forked/GC parity, and benchmarks.
- **Key bug caught by Stage 7Z tests**: `__lightReplSetErr` previously checked `r.compilerExceptionMessage ? r.compilerExceptionMessage(e) : String(e)`. Because `compilerExceptionMessage` returns `undefined` for ordinary `ex-info` errors (`src/js_runtime.js:16565`), `str_as_utf8(undefined)` produced `""`. Fixed to `(r.compilerExceptionMessage && r.compilerExceptionMessage(e)) || String(e)` and bumped the cache key extra from `"repl-base-v2"` to `"repl-base-v3"`.
- **Follow-up outside Track 1 boundary**: `eval_cli.blood`, `dev_server.blood`, `dev_nrepl.blood`, and `stage7p_cli.blood` still construct cold sessions via `ReplSession.new`/`MacroHost.new`; switching them to `new_cached`/`boot_cached` lands after Track 2 merges.
- **Verification Gate**:
  - `blood check --all-errors`: `ok: check` (0 errors)
  - `blood test`: **`262/262 passed`** (`38` executed, `224` cached, 0 failed/skipped/refused)
  - `blood lint`: **`ok: 0 lint findings`**
  - Builds: `target/blood_cljs` and `target/blood_bbp_systems` ok
  - `stage7z_oracle.bb`: `stage7z-smoke ok ... mh_img=3031891 rt_img=2989449` | **`PASS stage7z-parity 11 lines, 283 bytes, 0 diffs`**
  - All 10 regression oracles PASSED (**0 diffs**):
    - `stage7u` (`10/538 B`; `js-cold-boot` `2.21×`, `js-snap-fork` `1.75×`, `rt-cold-boot` `1.06×`, `rt-snap-capture` `5.42×`, `rt-snap-fork-pure` `0.90×`, `rt-img-install` `37.586 ms` vs `6.203 ms` / `0.17×`)
    - `stage7v` (`10/317 B`; `gc-buffer-200x16k` `1.182 ms` vs `2.004 ms` / `1.70×`)
    - `stage7w` (`12/261 B`; `vm-loop-sum` `23.51×`, `vm-loop-sum-1m` `2.66×`, `vm-ta-read-sum` `3.17×`)
    - `stage7x` (`14/346 B`; `vm-fib-rec` `6.58×`, `vm-tak` `12.42×`, `vm-mutual-rec` `5.44×`, `vm-loop-in-fn` `2.37×`)
    - `stage7y` (`16/625 B`; `aot-ic-50k` `13.51×`, `direct-1000-calls` `0.89×`, `form-ops-10k` `0.96×`, `direct-rt-fork-eval` `59.633 ms` vs `10.708 ms` / `0.18×`)
    - `stage7o` (`2/131 B` + `3/382 B`; `repl-20forms` **`11.712 ms` vs `11.718 ms` / `1.00×`**)
    - `stage7p` (`10 cases / 178 B`; `macro-50x` `350.645 ms` vs `90.617 ms` / `0.26×`)
    - `stage6p` (`8 cases / 658 B`; `test-warm` **`145.160 ms` vs `182.933 ms` / `1.26×`**)
    - `stage6s` (4/4 suites; `node-test-warm-5x` `0.93×`, `config-release-warm-5x` `0.51×`)
    - `stage6t` (6/6 suites; `compile-app-warm-5x` **`7.3 ms` vs `9.3 ms` / `1.28×`**)
  - `cargo check --quiet`: exit 0; boundary `git diff --stat` empty.

### Stage 7Z Benchmarks (Blood, `rt_image_bytes=2,989,449`)

| Workload | Iterations | Total | Per-Iter | Checksum | Note |
|---|---:|---:|---:|---:|---|
| `rt-img-decode` | 5 | 27.935 ms | **5.59 ms** | 54725 | Eager full decode + FNV-1a checksum + validate |
| `rt-img-install-eval` | 5 | 31.611 ms | **6.32 ms** | 10 | `into_session` adds **+0.73 ms** over `decode` |
| `repl-cold-boot` | 2 | 216.534 ms | 108.27 ms | 4 | Full JS parse+eval of 929 KB runtime |
| `repl-cached-boot` | 5 | 60.659 ms | **12.13 ms** | 10 | **`8.92×` faster** than cold boot |
| `repl-snap-fork` | 10 | 22.142 ms | **2.21 ms** | 109510 | In-memory snapshot fork + `install_repl_io` |
| `mh-cached-boot` | 5 | 51.501 ms | **10.30 ms** | 5 | Cached BBPS load + handle bind |
| `mh-worker-fork` | 10 | 29.294 ms | **2.93 ms** | 10 | Full `MacroHost` worker snapshot fork |
| `mh-expand-50x` | 50 | **2.184 ms** | **43.7 µs** | 150 | Direct `SessionVm.call_fn` bridge |
| `repl-eval-20x` | 20 | **10.080 ms** | **0.50 ms** | 40 | Persistent session with `call_fn` commit |

### Stage 7Z Static Profiles (`blood profile --static`, 0 nested-enum tag-remap traps)

| Function | Code Size | Insns | Frame | Spills | Traps |
|---|---:|---:|---:|---:|---:|
| `bbp.vm.service_image.decode` (before) | 13,888 B | 3,472 | 0 B | 850 | 18 |
| `bbp.vm.service_image.decode` (after) | **4,288 B** (3.3% L1I) | **1,072** | 3,152 B | **326** | **0** |
| `light_cljs.macro_host.MacroHost.expand_macro` | 768 B (0.6% L1I) | 202 | 480 B | 6 | 3 |
| `bbp.vm.eval_core.SessionVm.call_fn` | 960 B (0.7% L1I) | 5 | 496 B | 0 | 1 |
