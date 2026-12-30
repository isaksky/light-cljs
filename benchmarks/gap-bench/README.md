# Gap Benchmark (`benchmarks/gap-bench`)

Unified Babashka benchmark suite for closing the remaining gaps between `light-cljs` and `shadow-cljs` across compiler speed, cold/warm cache behavior, build memory, scaling, watch/hot-reload, output size, startup breakdown, and runtime speed/memory — designed to complete in **≤ 8 minutes** (full head-to-head) or **~2.5–3 minutes** (fast `--reuse-shadow` loop).

## Quick start

```sh
# 1. Build a release binary (or point --light at an immutable binary)
blood build light_cljs.cli.main -o target/light-cljs

# 2. First run: builds & caches the shadow-cljs baseline, runs full head-to-head (~6–7 min)
bb benchmarks/gap-bench/run.bb --fresh-shadow --light target/light-cljs

# 3. Fast iteration loop: reuses cached shadow compiles/watch/size while STILL running
#    live alternated runtime benchmarks against saved shadow JS artifacts (~2.5–3 min)
bb benchmarks/gap-bench/run.bb --light target/light-cljs \
  --baseline benchmarks/gap-bench/out/gap-bench-PREV_SHA.edn

# 4. Run a single slice for tight inner-loop work (10s–85s)
bb benchmarks/gap-bench/run.bb --only compile --light target/light-cljs
bb benchmarks/gap-bench/run.bb --only watch   --light target/light-cljs
bb benchmarks/gap-bench/run.bb --only size    --light target/light-cljs
bb benchmarks/gap-bench/run.bb --only runtime --light target/light-cljs

# 5. For standalone runtime micro-benchmarks (core-ops, extend-ops, persistent-edits)
#    with paired gating, use benchmarks/runtime-micro.bb:
bb benchmarks/runtime-micro.bb quick --reuse-shadow

# 6. Run unit tests for parsers, math, scorecard & gap ranking
bb benchmarks/gap-bench/test.bb
```

## What each slice measures

1. **`compile` — Compiler performance, cold/warm cache, build memory & scaling canary**
   - `re-frame-200k` (200k lines, seed 42):
     - Clean build (`--no-cache --stats`, repeated + SHA-256 determinism check, oracle checksum, `check-waste.bb --strict`)
     - Cold cache-fill (`--cache-dir .gap-cache --stats`, cache-fill overhead vs clean, cache disk size)
     - Warm unchanged rebuild
     - Warm leaf-body edit (`src/workload/besmeik.cljs`, unused `defn`)
     - Warm declaration edit (`src/workload/besmeik.cljs`, unused `defprotocol`)
     - `--stats` phase breakdown (`resolve-parse`, `analysis`, `deferred-units`, `prepare-application`, `emission`, `write`)
   - `re-frame-50k` clean build → `50k → 200k` log-log scaling exponent canary (wall, CPU, peak RSS).
   - `shadow-cljs` capped at its smallest adequate heap (`-J-Xmx1536m`, configurable via `--shadow-heap`): clean, warm unchanged, warm leaf edit.

2. **`watch` — Watch & hot-reload in headless Chromium**
   - `re-frame-200k` via [`benchmarks/watch-vs-shadow.mjs`](../watch-vs-shadow.mjs):
     - Watch startup to first build, startup CPU, Chromium dev page load, startup/steady peak RSS, 0 console errors.
     - 3 edit scenarios with jittered pauses (`250–650 ms`): view leaf (`app.baga.views`), widely required (`workload.common`), and macro (`workload.sobis/hainfoulvei`).
     - End-to-end save→running time plus stage breakdown (noticing, tool step, output→message, message→running) and CPU/edit.

3. **`size` — Output size, runtime slice & ES2015 lowering**
   - `simple`, `todomvc`, `flow`, and `re-frame-200k`: raw, `gzip -9`, `brotli -q 11`, whole bundle (with React) vs app-only (subtracting React-only builds).
   - `todomvc` ES2015-lowered size (`esbuild --target=es2015`).
   - `light-cljs --size-report` runtime slice (kept/total units, runtime bytes, constant pool).

4. **`runtime` — Runtime speed, startup phase breakdown & runtime memory** (always live-alternated against shadow)
   - **`re-frame-200k` startup probe** ([`startup-probe.mjs`](startup-probe.mjs)): V8 parse/compile, runtime units init, top-level defs, module load total, first iteration, total, oracle checksum.
   - **`re-frame-200k` Node throughput & peak RSS**: 1 and 6 iterations (first output, wall, steady-state ms/iter, CPU, peak RSS, oracle checksums).
   - **TodoMVC in headless Chromium**: 9/9 behavior checks + 0 console errors ([`re-frame-browser.mjs`](../re-frame-browser.mjs)) and 1,000-todo load/add/toggleAll/edit/clearCompleted + CDP script ms & JS heap ([`re-frame-runtime.mjs`](../re-frame-runtime.mjs)).
   - **`core-ops` (80 microbenchmarks)** ([`benchmarks/core-ops/`](../core-ops/)): all 80 checksums verified, geometric mean, median, parity count (≤1.05×), per-group breakdown, top slower ops.
   - **`extend-ops` (16 `extend-type`-active microbenchmarks)** ([`extend-ops/`](extend-ops/)): companion to `core-ops` with `extend-type` active on `Atom`, `js/RegExp`, and `default` to cover real-app protocol dispatch paths.
   - *(Note: [`benchmarks/runtime-micro.bb`](../runtime-micro.bb) provides the unified standalone runner and `--gate` driver for `core-ops`, `extend-ops`, and `persistent-edits`.)*

## Worktree isolation & shadow baseline

- Auto-detects `research/` from the current checkout or the main git checkout (`git rev-parse --git-common-dir`), treating `research/` strictly **read-only**.
- Stages mutable copies, npm tools (`esbuild`, `playwright-core`), cached `shadow-baseline.edn`, and saved `shadow-artifacts/` into gitignored `benchmarks/gap-bench/work/`.
- Outputs `PREFIX.edn` (full raw data for `--baseline` diffs) and `PREFIX.md` (Executive Scorecard + Ranked Remaining Gaps >1.05× + detailed tables) into `benchmarks/gap-bench/out/`.

## Reassessing the release branch after collection edits (light-cljs-1278)

On December 16, 2026, we compared master `37a3604ac` with the same source
plus the candidate at `4aa473ce0`. The original `perf/re-frame-200k-release`
was still `e13c6c006`, one commit past `c24906a78` and 46 commits behind
master. Neither that commit nor its entire patch was on master. These results
supersede the measurements in the two cherry-picked commits from `74bbe92d2`.

Master included the repeated-key loop from light-cljs-1274, conditional
edits and sibling path fusion. Light-cljs-1266 through 1269 and 1277 failed
review at the worker limit. Light-cljs-1270 depends on the absent batching.
We included none of those branches. This measures what the release changes
add to the compiler now. Reassess the interaction if batching lands later.

We kept master's projection reducer, `arrayIndex` and variadic `assoc`.
The proposed `assocSite5` copied vectors twice. The new `updateSite3` and
`updateSite4` apply only to calls left after fusion. They preserve lookup
before the updater's `.call` getter. The candidate also leaves callback
traversal on the ordinary sequence paths, respects reducer getters on nil,
and keeps dispatch live under argument sequence extensions and escaped
protocol tables.

### Reproduction

The unreserved host was a virtual Apple M3 Ultra with 24 CPUs and 32 GiB,
macOS 15.7.3, Node 26.12.1, bb 1.13.230, OpenJDK 25.0.2 and shadow-cljs
3.5.3. Build each revision with `blood build -o target/light-cljs`, saving
the binaries as `$BASE` and `$NEW`. Use the same re-frame libraries for both.

```sh
for n in 50k 200k; do
  dir="$R/shadow-credibility/projects/re-frame-${n}-seed42"
  bb benchmarks/generated-project/generate.bb "$dir" --seed 42 --lines "$n" \
    --shape re-frame --libs "$LIBS"
  (cd "$dir" && npm install --offline --no-audit --no-fund)
done
bb benchmarks/gap-bench/run.bb --only compile --compile-runs 2 \
  --research-dir "$R" --light "$BASE" --fresh-shadow --out target/setup
bb benchmarks/edit-analysis/run.bb --shapes large-no-match --sizes 4096,8192 \
  --runs 5 --baseline-bin "$BASE" --light "$NEW" --out target/no-match
```

Repeat the compile command with `--reuse-shadow`, changing the binary and
output prefix each time. Exclude the setup run from light timings because
it overlapped Rust builds. Save the restored clean `out/light/workload.main.js`
from both staged projects after each revision. In the 200k directory, swap
the clean bundles into that path and use the same `out/shadow.js` throughout.
For seven rounds, reverse the order of master, candidate and shadow each
round. Run the following for each compiler, checking each result against
`bb oracle.bb 42 N`. Time the last two commands using `timed-checked` from
`benchmarks/generated-project/compare.bb`, as in `run-node-200k!`.

```sh
node "$GAP/startup-probe.mjs" --tool "$tool" --file "$bundle" --project-dir "$PWD" --seed 42
node "$runner" 42 1
node "$runner" 42 6
```

Here `$GAP` is this directory, `$tool` is `light` or `shadow`, and `$runner`
is `run-light.mjs` or `out/shadow.js` respectively. Use absolute bundle paths.

### Runtime

The startup probe and one-iteration run returned `42597 642853`. The
six-iteration run returned `776026 16270` for all three compilers in every
round. One-minute load ranged from 4.07 to 7.69. The table gives medians
with wall ranges. Steady time is the difference of the six- and one-iteration
wall medians divided by five. RSS is peak resident memory in decimal MB.

| Build | Module load ms | First iteration ms | One iteration s | Six iterations s | Steady ms/iteration | RSS one / six |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Master | 259 | 1083 | 1.578 (1.451–1.770) | 3.249 (2.913–3.557) | 334 | 464 / 622 |
| Candidate | 255 | 1062 | 1.520 (1.479–1.619) | 3.051 (2.958–3.093) | 306 | 465 / 621 |
| Shadow | 236 | 1033 | 1.517 (1.442–1.659) | 2.943 (2.824–3.482) | 285 | 468 / 635 |

Wall ranges overlap. The candidate beat master in six of seven pairs at
each iteration count and in six of seven paired steady estimates. The
6.1% lower six-iteration median and 8.4% lower steady estimate are useful
even though the exact margin varies. The candidate still took 7.3% longer
per steady iteration than shadow. Module load and RSS changes are within
the observed variation.

A separate Node check loaded each revision's `runtime/js_runtime.js`, counted
`Array.prototype.slice` calls and result lengths during 4,096 single-item
queue pushes followed by 4,096 peeks and pops, and verified FIFO order and
the version saved at 2,048 items. Master made 12,288 slices containing
25,163,776 items. The candidate made zero. This counter measures array copying.
The candidate allocates list nodes and still builds
an array when asked for a queue's seq.

### Compressed release size

Each cell gives master → candidate in bytes. Use `compressed-sizes` on the
re-frame outputs (gzip -9, Brotli quality 11). For the generated project
and Penpot, repeat the [light-cljs-1274 commands](../persistent-edits/README.md#repeated-key-updates-light-cljs-1274).
Both generated bundles printed the expected `530807` for arguments 1 and 1.

| Workload | Raw | gzip | Brotli |
| --- | ---: | ---: | ---: |
| re-frame 50,650 lines | 1,604,145 → 1,607,819 | 324,516 → 325,491 | 251,200 → 251,288 |
| re-frame 202,053 lines | 5,648,068 → 5,651,126 | 1,064,245 → 1,064,355 | 786,839 → 785,527 |
| Generated 199,128 lines | 3,636,028 → 3,634,366 | 872,509 → 873,089 | 606,796 → 607,734 |
| Penpot port | 8,865,325 → 8,868,758 | 2,110,761 → 2,111,201 | 1,602,811 → 1,604,327 |
| Total compressed | | 4,372,031 → 4,374,136 | 3,247,646 → 3,248,876 |

The largest increase was 0.30% for gzip at 50k. Across all four workloads
gzip grew 0.048% and Brotli 0.038%. Including light-cljs-1274, the two
workloads shared with that comparison (generated and Penpot) grew by
1,054 gzip and 1,967 Brotli bytes since `323eb2ad1`. The 200k shadow
bundle was 6,963,453 bytes raw, 1,172,419 gzip and 866,574 Brotli.

The five-round interleaved no-match run doubled from 8,222 to 16,414
nonblank lines. Cold preparation took 14.7 then 28.7 ms on the candidate,
incremental preparation 13.9 then 28.2 ms. At the larger size the median
cold, warm and incremental wall changes were −0.6%, −8.4% and −0.1%.
The harness classified all six series as noise. The larger cold output
grew from 300,877 to 300,915 bytes (+8 gzip, +1 Brotli). It retains shared
invalidation flags but drops unused queue and update helpers. The
`edit_analysis_work` tests cover doubled rejected chains. Predicate tracking
uses the existing facts scan and a set of predicate operands.

### Builds and decision

The run order was candidate/master/master/candidate followed by
master/candidate/candidate/master. All eight compile runs passed strict
waste checks, determinism and the seed-42 three-iteration oracle
(`714878 117718`). Shadow passed the same oracle and waste checks. Its
one clean build took 78.70 s and peaked at 2.255 GB, and its leaf edit
took 54.10 s with `-Xmx1536m`.

Medians below compare master → candidate, with ranges for wall time.
There were eight samples per binary for clean and warm unchanged, four
for the other rows. One-minute load ranged from 4.33 to 41.42 during
measured builds. The last pair includes a host load spike.

| Build | Wall s (range) | Prepare ms | Emit ms | Peak GB |
| --- | ---: | ---: | ---: | ---: |
| Clean 200k | 7.170 (6.69–9.03) → 6.675 (6.00–7.08) | 1336 → 1245 | 637 → 624 | 1.214 → 1.195 |
| Cold cache fill | 9.515 (9.31–13.36) → 8.915 (8.48–9.78) | 1300 → 1238 | 634 → 627 | 1.202 → 1.186 |
| Warm unchanged | 1.020 (0.98–1.54) → 1.005 (0.92–1.58) | 0 → 0 | 0 → 0 | 0.437 → 0.437 |
| Leaf edit | 2.915 (2.86–3.12) → 3.020 (2.93–3.32) | 1047 → 1088 | 609 → 617 | 0.965 → 0.978 |
| Declaration edit | 5.815 (5.67–6.44) → 6.195 (5.87–10.34) | 1190 → 1272 | 630 → 638 | 1.172 → 1.189 |
| Clean 50k | 1.670 (1.65–1.91) → 1.730 (1.62–2.76) | 263 → 285 | 161 → 163 | 0.429 → 0.425 |

Both edits were slower on the candidate in the four compile pairs. To
check that signal, we primed separate caches using `release bench --stats
--cache-dir DIR`. In five further rounds we cloned each primed directory
with `cp -cR`, applied the same leaf and declaration edits in that order
and alternated which binary ran first after each edit. Every leaf build
missed four namespaces and every declaration build missed 898. One-minute
load was 17.72–39.78.

| Edit | Median wall s | CPU s | Prepare ms | Peak GB |
| --- | ---: | ---: | ---: | ---: |
| Leaf | 4.78 → 4.57 | 3.65 → 3.58 | 1161 → 1161 | 0.951 → 0.963 |
| Declaration | 7.19 → 7.32 | 7.09 → 7.41 | 1350 → 1326 | 1.194 → 1.182 |

The candidate was faster in three of five leaf pairs and two of five
declaration pairs. A small declaration cost remains possible. The direction
and size of the wall differences varied across runs and the preparation
pass showed no consistent penalty in the closer pairs.

Keep the reduced candidate for review. The measured six-iteration saving,
lower queue copy count and small compressed changes justify the extra queue
representation and guarded calls. Keep the original performance branch
intact. The integration revision belongs to the orchestrator after review.
