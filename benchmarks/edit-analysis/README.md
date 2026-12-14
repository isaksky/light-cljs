# Edit-analysis compile-time scaling and work-accounting guards

This directory guards collection-edit analysis (`collection-edit-fusion`) against quadratic analysis work and compile-time / peak-memory regressions (`light-cljs-1265`). It is separate from the Node runtime benchmarks in `benchmarks/persistent-edits/`.

## Fixture shapes

Every shape is generated at doubling sizes (`N`, `2N`, `4N`, `8N`) as a three-namespace ClojureScript project (`bench.common`, `bench.stable`, `bench.workload`) covering both eligible edit chains and late failures:

1. **`nested-calls`**: nested `(assoc (assoc ...))` chains (depth-32 blocks, staying under the 128-level parser/analysis nesting limit) plus a late effectful-operand failure variant.
2. **`let-chains-unrelated-uses`**: long `let` edit chains interleaved with unrelated bindings and reads, plus a late-escape variant.
3. **`late-escapes`**: long edit chains where an early/mid intermediate escapes at the very end via return tuple or closure/atom capture.
4. **`repeated-keys`**: long `assoc`/`update`/`dissoc` chains cycling over a small repeated key set (`:a`, `:b`, `:c`, `:d`), plus a late dynamic-key failure variant.
5. **`shared-path-prefixes`**: long `assoc-in`/`update-in` chains sharing deep common prefixes (`[:root :sec :g0 :sub :leaf*]`), plus a late dynamic-path failure variant.
6. **`many-independent-chains`**: many independent short edit chains inside one function, plus a late-failing variant.
7. **`large-no-match`**: large functions with arithmetic, branching, string ops, and helper calls and zero eligible collection edits (no-match compile-overhead canary).

## Scenarios measured

- **`cold`**: `light-cljs release --no-cache --stats` (full parse, analysis, `prepare_application`, emission, and peak RSS).
- **`warm`**: `light-cljs release --cache-dir ... --stats` after warming the cache, asserting `cache.output.reused = 1` and `cache.misses = 0`.
- **`incremental`**: `light-cljs release --cache-dir ... --stats` after editing only the leaf namespace `bench.workload`, asserting `cache.hits >= 2`, `cache.misses = 1`, and `cache.output.reused = 0` (cached `bench.common` and `bench.stable`, re-analyzed `bench.workload`, full `prepare_application`).

## Deterministic work accounting (zero-noise Rust tests)

`src/edit_analysis_work.rs` provides test-only thread-local accounting (compiled out to empty inline no-ops in normal release builds; enabled under `#[cfg(test)]` or `--features edit-analysis-accounting`) for:

- `visits` (AST/IR expression node visits)
- `use_lookups` (local/global use-table lookups and def-use queries)
- `copied_or_traversed` (copied or traversed collection, binding, argument, key, or path elements)

Separate `preparation` and `edit_analysis` counters are recorded. As `light-cljs-1269`–`1275` add collection-edit analysis and fusion passes, calling `record_edit_visit`, `record_edit_use_lookup`, and `record_edit_copied_or_traversed` automatically activates near-linear bound assertions across all seven doubling-size shapes (both successes and late failures).

```sh
# Run deterministic work-accounting tests (debug or release):
cargo test --locked --lib edit_analysis_work
cargo test --locked --release --features scheduling-stress --lib edit_analysis_work

# Self-test the Babashka harness and statistical classifiers:
bb benchmarks/edit-analysis/test.bb
```

## Reproducing compile-time measurements

```sh
# Build an uninstrumented release binary:
cargo build --locked --release --bin light-cljs

# Record or refresh baseline.edn and baseline.md:
bb benchmarks/edit-analysis/run.bb --out benchmarks/edit-analysis/baseline

# Compare a candidate build against the saved baseline:
bb benchmarks/edit-analysis/run.bb --compare benchmarks/edit-analysis/baseline.edn --out /tmp/edit-analysis-cand

# Interleaved A/B comparison on the same host (A,B,B,A,... rounds):
bb benchmarks/edit-analysis/run.bb \
  --baseline-bin /path/to/light-cljs-baseline \
  --light target/release/light-cljs \
  --out /tmp/edit-analysis-ab
```

## Distinguishing timing noise from systematic regressions

Single-run wall times on small fixtures are sensitive to OS scheduling, background load, and process startup jitter. Use three independent signals together:

1. **Deterministic work counts (`cargo test --lib edit_analysis_work`)**: 0% timing noise. Any doubling ratio above `2.45x`, consecutive delta ratio above `2.55x`, or log-log slope above `1.20` is a deterministic algorithmic regression.
2. **Distribution separation and noise floor (`benchmarks/edit-analysis/run.bb --compare`)**:
   - Each metric records `median`, `min`, `max`, `IQR` (`Q3 - Q1`), `MAD`, and the 1-minute host load range.
   - `noise_band = max(abs_floor, 2 * max(baseline_IQR, candidate_IQR))` (`abs_floor` = `3.0 ms` wall, `2.0 ms` analysis/prepare, `2.0 MiB` peak RSS).
   - A change is classified as **`:noise`** when `|delta| <= abs_floor` or (for positive baselines) `|pct| < 5%` or within the IQR noise band.
   - A change is classified as **`:possible-regression-noisy`** when it exceeds `abs_floor` (and `+5%` when the baseline median is positive), but sample ranges overlap without rank separation — re-run with `--baseline-bin` (interleaved A/B rounds) on an idle host to confirm or rule out drift.
   - A change is classified as **`:systematic-regression`** only when `delta > noise_band`, `pct >= +5%` (or the baseline median is `0`, as with warm `prepare-ms`, where absolute significance and distribution separation apply), AND the sample distributions are separated (disjoint min-max ranges or Mann-Whitney U rank dominance `>= 90%` with `n >= 4`).
   - `--compare` validates baseline coverage before running builds and again during `compare-results`, failing fast if any requested `[shape size scenario]` series is missing from the baseline EDN (zero overlap or partial overlap).
3. **Cross-size scaling trend**: host load adds roughly constant or uniform-percentage jitter across sizes, whereas quadratic analysis amplifies the `candidate / baseline` ratio as `N` doubles and pushes the log-log scaling exponent for `prepare-ms` or `analysis-ms` toward `2.0`. Always inspect the scaling-exponent table alongside point deltas.

## Baseline summary notes

See [baseline.md](baseline.md) and [baseline.edn](baseline.edn) for the recorded pre-fusion baseline (`--sizes 512,1024,2048,4096 --runs 5`):

- `prepare-application-ms` (where whole-program analysis, inference, and upcoming collection-edit analysis run) scales linearly across all seven shapes (log-log exponents `0.87–0.95`, max 2x doubling ratios `1.89x–2.03x`).
- Frontend `analysis-ms` is linear on `nested-calls` (`0.99`) and has a pre-existing `1.20–1.41` baseline exponent on single giant `let` blocks (`let-chains-unrelated-uses`, `many-independent-chains`). Compare against `baseline.edn` rather than treating that pre-existing frontend exponent as an edit-analysis regression.

