# Pants build collector measurements

The MMTk comparison is pending. This report fixes the original-collector
measurement protocol before production MMTk changes. The implementation and
measurements in this campaign are macOS only.

## Frozen baseline and matrix

The untouched starting source is `48fc4f4d99de349ed37eb787050db505e0b44bf6`.
The reproducible measurement source is
`454209c19a47be3b21bf1dd014ce194354171400`, its direct child: it adds an opt-in
GC diagnostic stream and parameterizes the existing engine benchmark, without
changing tracing, allocation, sweeping, roots or collection policy in production.
Both measured binaries come from that checkpoint. This is the original collector,
not the experimental MMTk probe. Preserve this revision for configuration A in
the final A original / B final existing / C final MMTk comparison.

The named **pants-mmtk-v1** matrix is frozen before collecting results:

| Workload | Parameters | Threads |
|---|---|---|
| compiler-startup | Fresh Pants process, `--help` | 1 |
| startup | Existing engine benchmark, 20,000 identity tasks | 1 |
| gc | Allocation churn, 40,000 arrays per worker, threshold 1,024 objects | 1, 4, 8 |
| memory | Existing shared-input benchmark: 1,000 entries, 1/10/100/1,000/10,000 consumers; frame and native-fold continuations | 1 |
| park | Existing benchmark, 100,000 dependency suspension/resumption cycles | 1 |
| 200k | Generated seed-42 project, clean advanced compilation | 1, 4, 8 |
| 800k | Generated seed-42 project, clean advanced compilation | 1, 4, 8 |
| penpot | Existing port's supported `app.render`, optimization `none` | 1, 4, 8 |

There are 16 cells per configuration. Each gets one discarded fresh-process
warmup and five measured fresh processes. Engine internal warmups are disabled;
its result assertions remain active. `memory` deliberately includes the existing
counting allocator and all its subrows; compare it only to the same workload.
Every runtime used by these engine rows accounts against a 4,000,000,000-byte
budget. Compiler rows explicitly use the port macro core and that same aggregate
byte limit, 3,600,000-ms macro deadline and 1,000,000,000,000 poll budget.
The process deadline is 180 seconds: a timed-out row remains visible and is
ineligible, rather than silently reducing its fixture. Existing GC uses one
collecting thread; compiler/executor threads are independent of GC workers.

The compiler artifact cache is disabled with `--no-cache`; OS file caches are
warm and are not flushed. No compilation of the Rust binaries, tests or other
benchmark processes may overlap accepted timing. Configuration order reverses
every repetition when comparing multiple binaries. Ordinary desktop activity is
not suppressed: raw records include load before/after each attempt, and the
manifest includes an initial process inventory. Warmups, failures and diagnostic
runs remain identifiable in raw records.

## Reproduce and inspect

Use Rust/Cargo versions recorded in the manifest, at the baseline source above:

```sh
CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 cargo build --locked --release --no-default-features --features bbp-macros --bin light-cljs
CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 cargo build --locked --release -p big-boy-pants-js --example bench
bb benchmarks/generated-project/generate.bb target/mmtk-fixtures/200k --seed 42 --lines 200k
bb benchmarks/generated-project/generate.bb target/mmtk-fixtures/800k --seed 42 --lines 800k
```

Use the current `benchmarks/mmtk-compare.bb` runner with these preserved binaries.
Its `--help` documents selectors, thread counts, repetitions and output paths.
`--configs FILE` reads a JSON array; paths must be absolute. A baseline-only file is:

```json
[{"name":"original","collector":"existing",
  "revision":"454209c19a47be3b21bf1dd014ce194354171400",
  "binary":"/absolute/path/to/light-cljs","bench":"/absolute/path/to/bench",
  "features":"--no-default-features --features bbp-macros",
  "build_commands":["CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 cargo build --locked --release --no-default-features --features bbp-macros --bin light-cljs",
                    "CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 cargo build --locked --release -p big-boy-pants-js --example bench"]}]
```

Add B/C entries to alternate configurations. `collector` records the selected
collector; it does not change a binary. Use that backend's actual supported
selection through `env`, `compiler_args` and `bench_args` in its entry. Explicitly
request matching GC workers with `--gc-threads`; the existing collector refuses
values other than 1. An MMTk configuration must pass its actual GC worker option
through its backend selector as well. Do not label the feasibility probe a build.

```sh
bb benchmarks/mmtk-compare.bb --configs configs.json --penpot /absolute/penpot-light --output benchmarks/results/mmtk/RUN
bb benchmarks/mmtk-compare.bb --configs configs.json --penpot /absolute/penpot-light --output benchmarks/results/mmtk/RUN-diagnostic --diagnostic
bb benchmarks/mmtk-compare.bb --report benchmarks/results/mmtk/RUN
```

The output directory must not already exist. `manifest.json` freezes sources,
Cargo.lock and binary hashes, recipes, toolchain, hardware, limits, selected cells
and every fixture file's hash. Generated fixtures are reproduced by the existing
generator; Penpot is an external read-only input, so retain the exact port whose
file hashes are listed. `raw.jsonl` stores exact commands, environment overrides,
exit codes, time, user/system CPU, peak RSS, output hashes, validation, aggregate
compiler/engine counters and diagnostic collection events. Compressed stderr
preserves **every** original stats line without duplicating per-macro counters in
JSON; its compressed and uncompressed hashes are recorded. Engine stdout is also
retained. Generated JS is checked against the existing generator's numeric
oracle (`42 3`), source maps are parsed, and Node checks emitted syntax. Penpot's
browser entry receives syntax/source-map validation, not a browser behavior test.
JavaScript and source-map hashes must match across repetitions, thread counts and
collectors before those compiler rows are performance-eligible. Reports can be
regenerated without executing workloads or rewriting the raw data.

## Meaning of the metrics

Process wall time includes startup, work, stats output and teardown. CPU and peak
RSS come from macOS `/usr/bin/time -l`; sub-10-ms startup CPU is below its useful
resolution. `managed_bytes`, `live_bytes` and `admitted_bytes` are runtime budget
accounting, not allocator traffic or total process memory. Live bytes are a
post-collection observation and may include concurrent allocations. Each memory
subrow creates a separate runtime; its ten heap snapshots must not be mistaken
for a single cumulative runtime. Compiler aggregate counters are `macro.gc.*`;
per-macro `macro.gc.N.*` can overlap on multiple threads and must not be summed.

`--diagnostic` enables `BBP_GC_DIAGNOSTICS=1` in separate processes. The engine
emits each collection's stop-the-world pause and the time destroying reclaimed
Rust bodies/retired values/source references after releasing the stopped world.
That destruction excludes observer delivery and later regex housekeeping.
Diagnostics also carry cumulative rendezvous and summed stopped-thread waits,
plus post-observer byte snapshots. Those snapshots can see overlapping or
reentrant collections. Their heap address is process-local and can be reused
between sequential runtimes; it is not a durable runtime identifier. Per-event
pause/destruction durations remain valid. Never sum overlapping stopped-thread
waits into a wall-time claim. Pause samples support median and maximum; p95 is
only reported for at least 20 samples. There is no isolated GC CPU counter;
process user CPU includes both mutator and collector work. Diagnostic formatting,
locking and writes change scheduling, so their wall/CPU numbers are excluded
from speed comparisons. Disabled diagnostics cost one cached flag read per
collection, not per allocation.

## Prospective adoption criteria

Correctness, supported workload coverage, independent runtime destruction and
budget enforcement come first. No default change follows from a faster
microbenchmark alone. For a candidate default, require no new failed matrix rows,
no repeatable compilation or startup median regression above 5%, no peak-memory
regression above 10%, and no diagnostic p95 pause regression above 10%. A useful
throughput claim requires a repeatable improvement of at least 5% on at least one
large compiler workload with the other supported compiler rows within those
bounds. These are prospective decision gates, not promises of MMTk performance.

Treat a median difference as inconclusive unless it exceeds both 3% and the
larger configuration's observed `(max-min)/median` spread. Borderline or
contradictory cells need a fresh alternating campaign with more repetitions.
Five observations describe variability; they do not establish statistical
significance. Keep absolute results, ranges, failed rows and regressions visible.
The final report must compare A original, B final existing and C final MMTk on
this same host and protocol, even if MMTk is slower.

## Baseline results

Measurements are being captured; this section will contain the accepted campaign
links, results and limitations. The MMTk comparison remains pending.
