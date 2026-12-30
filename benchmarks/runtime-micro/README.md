# Runtime micro-benchmark suite (`benchmarks/runtime-micro.bb`)

Unified Node runtime micro-benchmark runner and performance gate covering
`light-cljs` against an optional baseline `light-cljs` binary (or saved EDN)
and `shadow-cljs`.

For full application compile/size/browser comparisons see
[`benchmarks/oss-apps/`](../oss-apps/README.md) and
[`benchmarks/gap-bench/`](../gap-bench/README.md). For watch edit-to-reload
loops see [`benchmarks/watch-vs-shadow.bb`](../watch-vs-shadow.bb).

## Suites

The inventory lives in [`manifest.edn`](manifest.edn) (no wall-clock numbers).
All three standalone suite runners remain intact and usable directly.

| Suite | Directory | Cases | Notes |
| --- | --- | ---: | --- |
| `core-ops` | [`benchmarks/core-ops/`](../core-ops/) | 80 | Maps, vectors, seqs, records, protocols, atoms, calls, loop baselines |
| `extend-ops` | [`benchmarks/gap-bench/extend-ops/`](../gap-bench/extend-ops/) | 16 | `extend-type` active on `Atom`, `js/RegExp`, and `default` |
| `persistent-edits` | [`benchmarks/persistent-edits/`](../persistent-edits/) | 68 | Persistent edit chains vs variadics & transients + `no-edits` slicing canary + optional `--instrument` |

## Modes and commands

Build `light-cljs` first with `blood build light_cljs.cli.main -o target/light-cljs`, or pass
`--light BIN` (or `LIGHT_CLJS_BINARY`).

| Command | Coverage |
| --- | --- |
| `bb benchmarks/runtime-micro.bb quick` | All 3 suites: 3 paired runs, 3 rounds/process, `scale 0.25` |
| `bb benchmarks/runtime-micro.bb full` | All 3 suites: 5 paired runs, 5 rounds/process, `scale 1.0` |
| `bb benchmarks/runtime-micro.bb --suite ... --case ...` | Custom selection (defaults: 5 runs, 5 rounds, `scale 1.0`) |

Inspect selections without building or launching Node:

```sh
bb benchmarks/runtime-micro.bb --list
bb benchmarks/runtime-micro.bb quick --suite core-ops,extend-ops --list
bb benchmarks/runtime-micro.bb --case assoc-small,amap-assoc-3 --list
```

Common workflows:

```sh
# Fast head-to-head check against cached shadow artifacts
bb benchmarks/runtime-micro.bb quick --reuse-shadow

# Paired A/B gate between two light-cljs binaries + shadow
bb benchmarks/runtime-micro.bb full --gate \
  --baseline-bin /path/to/light-cljs-base \
  --light target/light-cljs \
  --out benchmarks/runtime-micro/out/ab-check

# Compare against an earlier EDN report (light-only)
bb benchmarks/runtime-micro.bb full --gate --skip-shadow \
  --baseline benchmarks/runtime-micro/out/before.edn \
  --out benchmarks/runtime-micro/out/after

# Persistent-edits with separate untimed V8 alloc/copy passes
bb benchmarks/runtime-micro.bb full --suite persistent-edits --instrument

# CPU-profile a single operation with node --cpu-prof
bb benchmarks/runtime-micro.bb --profile kw-small

# Run fast mock-based unit tests (no compiler or Node invoked)
bb benchmarks/runtime-micro/test.bb
```

## Flags

| Flag | Meaning |
| --- | --- |
| `--light BIN` | Candidate `light-cljs` binary (`$LIGHT_CLJS_BINARY`, default `target/light-cljs`) |
| `--baseline-bin BIN` | Second `light-cljs` binary for live paired baseline comparison |
| `--baseline FILE.edn` | Earlier `runtime-micro` EDN report to compare against |
| `--skip-shadow` | Skip `shadow-cljs` builds and runs |
| `--reuse-shadow` | Require and reuse cached `shadow-cljs` JS artifacts under `work/shadow-cache/` |
| `--fresh-shadow` | Rebuild `shadow-cljs` artifacts fresh and refresh `work/shadow-cache/` |
| `--suite S1,S2` | Subset of `core-ops`, `extend-ops`, `persistent-edits` |
| `--case C1,C2` | Exact case name, `suite/case`, or hyphen-delimited prefix (`assoc-small`, `amap-assoc-3`) |
| `--runs N` | Paired Node processes per tool (overrides mode default) |
| `--rounds N` | Timed rounds per case inside each Node process (overrides mode default) |
| `--scale X` | Iteration count multiplier (overrides mode default) |
| `--instrument` | Run separate untimed `measure-alloc.mjs` and `measure-copies.mjs` passes (`persistent-edits`) |
| `--profile OP` | Profile one operation under `node --cpu-prof` and print top self-time functions |
| `--gate` | Enforce independent ceilings with focused recheck and gate exit codes |
| `--out PREFIX` | Atomically write `PREFIX.edn` and `PREFIX.md` |
| `--list` | Statically list selected suites and cases from `manifest.edn` |
| `-h`, `--help` | Print CLI usage |

## Decision rules, ceilings, and allowances

All ratios are `candidate / reference` (smaller is better). Default ceilings
live in [`manifest.edn`](manifest.edn) (`:budgets`):

- **Warn vs baseline:** `1.07x`
- **Fail vs baseline:** `1.15x`
- **Fail vs shadow:** `1.25x`

Key guarantees:

- **Paired ordering:** Process execution order reverses every pair and rotates
  starting roles across pairs (`policy/orders`). Each role's score is the
  median of per-round medians.
- **Independent ceilings:** A lead over `shadow-cljs` cannot hide a slowdown
  against the baseline `light-cljs`, and matching the baseline cannot hide a
  breach of the `shadow-cljs` ceiling.
- **Focused recheck (`--gate`):** Only flagged cases are re-measured, and only
  against the offending reference(s). A single-run spike that recovers is
  recorded as `:noise` (exit `0`). Only a repeat breach of the **same** ceiling
  on the **same** row is a confirmed `:fail` (exit `1`).
- **Fail-closed validation:** Missing/unexpected cases, non-positive or
  non-finite (`NaN`/`Inf`) samples, or any checksum divergence across runs,
  compilers, or instrumentation passes abort immediately with exit `2`.
- **Atomic reports & lockfile:** `PREFIX.edn` and `PREFIX.md` are written via
  sibling temp files and atomic moves. A per-user lockfile prevents concurrent
  benchmark runs from interfering with each other.
- **Scoped allowances (`:accept`):** To accept a specific reviewed tradeoff
  against baseline, add one map to `:accept` in [`manifest.edn`](manifest.edn)
  with an exact `<suite>/<case>` `:row` (no wildcards), a `:max-ratio` above
  `:fail-ratio`, and a non-blank `:reason`:

  ```clojure
  {:row "core-ops/kw-small"
   :max-ratio 1.22
   :reason "PR #123: explain measured benefit"}
  ```

  Allowances widen only the baseline ceiling for that exact row. They cannot
  waive the shadow ceiling or checksum validation. Duplicate, wildcard,
  non-widening, or stale row entries fail validation immediately.

## Exit codes

- **`0`**: Pass (`:pass`, `:warn`, `:noise`, `:accepted`, `--list`, `--help`,
  or non-`--gate` runs with no errors).
- **`1`**: Confirmed performance regression in `--gate` mode.
- **`2`**: Invalid arguments, stale/invalid manifest allowance, build error,
  invalid sample, or checksum mismatch.
