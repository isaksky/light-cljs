# Blood Port Progress Dashboard — `crates/bbp-vm` Systems Layers (Stage 7U+)

Branch: `feat/blood-bbp-systems` (branched from `feat/blood-lexer-parser` at `536947a10`)
Toolchain: `blood 0.0.22` | Scripts: Babashka (`bb`) | CLI: `experiments/blood-cljs/target/blood_bbp_systems`

## Stage Status

| Stage | Scope | Status | Modules Ported | Blood LOC | Rust LOC | Oracle Cases | Diffs | Commit |
|---|---|---|---|---:|---:|---:|---:|---|
| 7U | Heap snapshot, BBPS v1 binary service image & sub-ms fast fork (`snapshot.rs`, `service_image.rs`) | Done | 2 core + tests + systems CLI (4 new files) | 3,865 | 6,845 | 10 lines / 538 B + 4 unit tests | 0 | (this commit) |
| 7V | GC & memory reclamation (`reclaim.rs`, `cells.rs`) | Pending | — | — | 3,251 | — | — | — |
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
