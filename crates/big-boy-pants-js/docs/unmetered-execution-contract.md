# Unmetered Application Execution Contract

This document defines the execution and verification contract for BBP
**unmetered application sessions** (`source::unlimited_application(heap)`), and
the boundary separating them from **metered/sandboxed sessions**.

Later interpreter, allocator/GC, IPC, AOT, and whole-function JIT work in
`bbp-10x-speedup` (`light-cljs-1314` through `light-cljs-1321`) should optimize
freely within the unmetered contract below without being blocked by non-observable
`work`-tick or GC-boundary drift (such as the rejection of `light-cljs-1305` in
`evidence/fragment-allocation.md`), while keeping metered execution strictly
unchanged.

## 1. Execution Mode Classification

BBP distinguishes unmetered application sessions from metered/sandboxed sessions
by the `source::Limits` installed on `source::Heap`:

| Execution path | Entry points | `Limits.work` / `Limits.steps` | `unlimited_application(heap)` | Dispatch instantiation |
| --- | --- | --- | :---: | --- |
| **Unmetered application session** (full-JS macros, `-e`, `-m`, `repl`, `test`, `EvalSession`) | `application::embedded`, `application::serve` → `application::dispatch` (`src/application.goose`) | `0x7fffffffffffffff` / `0x7fffffffffffffff` (`application::limits`) | **`true`** | `run_unlimited_application` → `dispatch<jit::Cache, false>` (`UnlimitedOnly`) |
| **Metered form-graph compiler session** (`bbp_forms::eligible()` builds, e.g. `generated-200k`) | `compiler_session.goose` (`run_worker`, `prepare_definition`, `leaf`) | `10_000_000` / `1_000_000` (default `Limits`) | `false` | `source::run` → `dispatch<Portable, true>` |
| **Standalone metered runner** (`execute FILE [--outcome]`) | `execute.goose` | `10_000_000` / `1_000_000` (default `Limits`) | `false` | `jit::evaluate` → `run_application` (`AnyLimit`, `dispatch<jit::Cache, true>`, `inline_calls = false`) |
| **Conformance runner** (`conformance.bb`, `smoke.bb`) | `conformance.goose` | `1 << 62` / `1 << 62` (`unbounded`, strictly `< i64::MAX`) | `false` | `jit::evaluate` → `run_application` (`AnyLimit`, `dispatch<jit::Cache, true>`) |

**Invariant on mode separation**: Any optimization that relaxes per-instruction
`work` or `steps` metering or GC-trigger boundaries MUST be gated on
`source::unlimited_application(heap)` (or compile-time `!Metered` inside
`dispatch<Backend, false>` / unmetered application paths) so metered sessions
cannot observe it.

---

## 2. Hard Invariants (MUST Hold in Unmetered Application Sessions)

Every interpreter, allocator, IPC, AOT, or JIT change in unmetered application
sessions MUST preserve all of the following:

1. **Exact JavaScript semantics**:
   - Identical ECMAScript observable behavior: IEEE-754 numbers including `-0`
     and `NaN`, UTF-16 strings (preserving lone surrogates), closures and TDZ,
     property descriptors / getters / setters / prototypes / `Proxy`, arrays
     (holes vs `undefined`, `length`, bitmap compaction), `Map`/`Set`/`WeakMap`/
     `WeakSet` ephemerons, `RegExp`, `Date`, `JSON`, exceptions and `finally`
     unwinding, promises/microtask draining, and tagged template site identity.
2. **Byte-identical emitted ClojureScript output vs V8**:
   - Every compiler build (Penpot `app.render` and `app.main` at `--optimize none`
     and `advanced`, Malli, HoneySQL, `generated-200k`, Logseq when staged) MUST
     produce the exact same output SHA-256 as the V8 build across `--jobs 1` and
     `--jobs N`.
   - Every `compare-eval.bb` (`--all`) expression MUST return the exact expected
     value.
3. **Memory-limit and stack-limit enforcement**:
   - All table row limits (`nodes`, `values`, `units`, `properties`, `shapes`,
     `conts`, `buffer_bytes`) and session byte budgets (`grant`, `GROW`, `limit`
     in `application.goose`) remain strictly enforced.
   - Exceeding `limit` MUST terminate the session cleanly with `MEMORY`
     (`ExecutionControl::memory_exhausted`), never OOM-abort or silently bypass
     the grant.
   - Exceeding `frames` or `stack` MUST raise terminal `Fault.StackLimit`
     (uncatchable by JS `try/catch`).
   - Any new caches, IC tables, nursery regions, or executable JIT mappings MUST
     be charged against `grant` and trimmed/reclaimed before requesting `GROW`
     or reporting `MEMORY`.
4. **Timeouts and cancellation**:
   - Host-side `ExecutionControl::poll()` (5 ms read timeout on the session pipe
     and `bbp-project-write` watchdog in `src/goose/application.rs`) MUST remain
     able to terminate runaway JS loops, allocations, or callbacks promptly and
     report terminal `cancelled` / `deadline` errors even when JS catches
     exceptions.
   - Native/AOT/JIT code MUST never block indefinitely on uninterruptible host
     locks or corrupt parent state when the child process is killed.
5. **Snapshot and fork validity (`FORK` / `RESTORE` and service images)**:
   - `FORK` (`application_fork.goose`) MUST still collect to `floor`, validate
     all heap/code/template invariants (`forks::compatible`), and produce a flat
     snapshot containing **no native code pointers, executable pages, inline
     caches, or disposable lookup tables**.
   - `RESTORE` MUST validate the incoming image against `base`, `grant`, and
     `Limits` before installing state, and reset/invalidate any JIT, AOT IC,
     loop, or lookup caches tied to the old realm.
   - Embedded service images (`freeze` / `services::install`) MUST remain
     deterministic and validatable.
6. **Zero fallback to V8 and explicit failure on unsupported ops**:
   - A BBP build (`#[cfg(light_bbp)]`) never links or falls back to V8.
   - Unsupported operations or internal invariant violations MUST fail explicitly
     (`FAULT` / `Fault.Unsupported`) rather than silently miscomputing.
7. **Host wire protocol soundness**:
   - `HOST` callbacks execute in exact JS evaluation order with exact arguments
     and full reentrancy (suspended VM stack preserved across nested compiler
     reentry).
   - `DROP` releases only unreachable provenance token IDs (never a live token
     still reachable from descriptors, values, or weak provenance tables; every
     dropped ID must exist in the host's `borrowed` map).
   - `OK`, `EXPORT`, `ERROR`, `GROW`, `MEMORY`, `FAULT`, `FORK`, `REFUSE`
     framing and reply semantics remain valid for `src/goose/application.rs`.
8. **W^X executable memory hygiene (for JIT tiers)**:
   - Executable pages are never writable and executable at the same time
     (`PROT_READ | PROT_EXEC` after `memcpy` + icache invalidation via
     `src/goose/jit.h`), are private to the session process, and are unmapped on
     trim/teardown. Mutable IC/data tables live in ordinary non-executable RW
     memory.

---

## 3. Explicitly Relaxed Non-Invariants (Unmetered Application Sessions Only)

Inside `source::unlimited_application(heap)`, optimizations do **NOT** need
byte-for-byte parity with the portable metered interpreter on:

1. **Exact per-instruction `heap.work` tick counts and `job.steps` counts**:
   - `application.goose` resets `heap.work = 0` on every outer request and sets
     `limits.work = limits.steps = i64::MAX`, so neither counter is exposed on
     the application wire protocol or reachable by normal execution.
   - Unmetered dispatch, fast paths, AOT functions, and whole-function JIT code
     may omit per-instruction `work`/`steps` increments, `meter_probe`, and
     `charge()` work accounting (while still honoring `reclaim`, `frames`,
     `stack`, and memory-limit checks).
   - *Migration note for `crates/big-boy-pants-js/src/jit_tests.goose`*:
     `named_miss` currently sets `Limits { work: i64::MAX, steps: i64::MAX }`
     and artificially pre-loads `h.work = h.limits.work - 5` to test `WorkLimit`
     under `run_application`. When P4 removes `work` checks from the unmetered
     loop (`dispatch<Backend, false>`), migrate `named_miss` to a finite metered
     `Limits` so it tests the metered path where `WorkLimit` actually applies.
2. **Exact GC-trigger job boundaries and `DROP` batching timing**:
   - Because `application.goose` triggers `reclaim(job)` when
     `table_bytes + templates + jit::memory > min(grant, next_collection)`, any
     change in cache footprint, allocator strategy (e.g., nursery GC), or code
     representation legitimately shifts which request triggers collection and
     when unreachable provenance tokens are flushed via `DROP`.
   - Replay or differential harnesses for unmetered sessions MUST compare
     **observable JS results, HOST effect sequences, compiler outputs (SHA-256),
     and final live/validity invariants**, NOT per-job `work`, per-job `steps`,
     or exact per-job GC/DROP boundaries.
3. **Internal non-observable runtime representations**:
   - Dispatch structure (switch vs direct-threaded vs checkfree), dictionary
     indexing (linear vs hash-backed), allocation strategy (bump nursery vs
     single arena), AOT-compiled service routines, and native call-frame layouts
     may diverge freely from the portable interpreter as long as GC root
     scanning, exception/stack traces, `HOST` suspension/resumption, and
     `FORK`/`RESTORE` snapshots see valid canonical heap state at every boundary.

---

## 4. Metered / Sandboxed Preservation Rules (Strictly Unchanged)

The following MUST remain completely unchanged in semantics, metering, and test
coverage:

- **Form-graph compiler sessions** (`compiler_session.goose`, `src/bbp_forms.rs`):
  finite `Limits`, `dispatch<Portable, true>`, exact `WorkLimit` /
  `InstructionLimit` / `MemoryLimit` enforcement, deterministic worker
  truncation (`BBP_RESET_CHECK=1`), and zero regression on `generated-200k`.
- **Standalone metered runner** (`execute.goose`, including `--outcome` and
  `scripts/jit.bb` loop checks): finite `Limits`, exact `InstructionLimit` /
  `WorkLimit` faults, and write-log observation.
- **Conformance runner** (`conformance.goose`, `scripts/conformance.bb`,
  `scripts/smoke.bb`): `Limits { steps: 1 << 62, work: 1 << 62 }`, exact
  `:steps` counts checked by `smoke.bb` on `corpus/serial/*.gsp`.
- **Metered unit tests**: `serial_tests.goose`, `bridge_tests.goose`,
  `macro_tests.goose`, `scheduler_tests.goose`, `snapshot_tests.goose`,
  `cache_limits_tests.goose`, `bitmap_array_tests.goose`,
  `collection_direct_tests.goose`, `collection_probe_tests.goose`,
  `slot_tests.goose`, `completed_demand_tests.goose`, `node_layout_tests.goose`.

---

## 5. Validation Checklist for Downstream Pellets (P3–P10)

Every performance pellet modifying BBP execution, GC, IPC, AOT, or JIT MUST run
and record the applicable checks below before landing:

### Fast iteration checks (during development)
- [ ] `goose format --check <changed .goose files>`
- [ ] `goose check --stacks crates/big-boy-pants-js/src/compiler_session.goose`
- [ ] `bb crates/big-boy-pants-js/scripts/regenerate.bb --check` (if bytecode/schema changed)
- [ ] Targeted Goose debug tests:
  - `goose --offline --debug crates/big-boy-pants-js/src/node_layout_tests.goose`
  - `goose build --offline --debug crates/big-boy-pants-js/src/bitmap_array_tests.goose -o target/bbp-bitmap && target/bbp-bitmap`
  - `goose build --offline --debug crates/big-boy-pants-js/src/jit_tests.goose -o target/bbp-jit && BBP_JIT=verify target/bbp-jit` (for JIT/dispatch changes)
- [ ] Targeted Rust tests:
  - `cargo test --locked --lib goose::application::` (cancellation, timeouts, memory limits, `FORK`/`RESTORE`, `DROP` tokens)
  - `cargo test --locked --test evaluation evaluator::` (semantic parity, limits, cancellation, GC callbacks)

### Full correctness & semantic parity gates (before hand-back)
- [ ] `bb crates/big-boy-pants-js/scripts/smoke.bb` (all Goose format/check/debug/native tests, threaded worker tests, metered `execute`, `conformance` `:steps` checks, `jit.bb`)
- [ ] `bb crates/big-boy-pants-js/scripts/conformance.bb --check` (JS semantics vs Node & QuickJS)
- [ ] `bb crates/big-boy-pants-js/scripts/jit.bb <bbp-runner> --fragments <bbp-services.gsp> --require-native` (if fragment/call JIT active)
- [ ] `cargo test --locked` (Rust compiler, macro bridge, evaluation, and BBP integration suites)

### Matched performance & output-identity gates
- [ ] Build matched release binaries and state `LIGHT_CLJS_BBP_PGO=on|off` explicitly.
- [ ] Verify byte-identical SHA-256 vs V8 and baseline (`evidence/bbp-vs-v8-baselines.md`) on:
  - Penpot `app.render` (`--optimize none`, `--jobs 1,4`) + `node --check`
  - Penpot `app.main` (`--optimize none` and `--optimize advanced`, `--jobs 1,4`) + `node --check`
  - Malli & HoneySQL (`benchmarks/compare-bbp-libraries.bb`) + Node oracle execution
  - `generated-200k` (`benchmarks/generated-project/compare-bbp.bb`) + `oracle.bb` + `check-waste.bb --strict`
  - `benchmarks/compare-eval.bb --all` (all 27 standard + `--large` + `--jit` cases)
  - Logseq (`benchmarks/logseq/compare.bb`, if staged)
- [ ] Report wall time, aggregate CPU time (`user + sys`), `trace.engine-ms`,
      peak-sum RSS, and concurrent sampled process-tree RSS in balanced
      interleaved rounds (separate from `BBP_JIT=stats` / instrumented runs).
