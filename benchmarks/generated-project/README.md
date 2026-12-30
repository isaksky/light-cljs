# Seeded large projects

`generate.bb` creates a standalone synthetic ClojureScript project for comparing
light-cljs with shadow-cljs. It requires only Babashka. The same seed and size
options produce byte-identical files, independent of the output directory.
Generated projects need no porting, npm packages, or external application code.
The [re-frame shape](#the-re-frame-shape) is the exception: it is a runnable
re-frame app that uses reagent, re-frame and React.

To reproduce the README figures, use the
[50k and 200k three-way benchmark](../three-way-comparison.md#reproduction).
It runs these projects through light-cljs, shadow-cljs and Clojurific with
Vite, then checks each timed Node run against the independent oracle.

From the repository root:

```sh
bb benchmarks/generated-project/generate.bb /tmp/cljs-5k --seed 42 --lines 5k
bb benchmarks/generated-project/generate.bb /tmp/cljs-200k --seed 42 --lines 200k
bb benchmarks/generated-project/generate.bb /tmp/cljs-800k --seed 42 --lines 800k
```

`--lines` is approximate **nonblank, noncomment source lines** across the
canonical `.cljs` and `.cljc` sources, including deliberate waste. Code is laid
out by a small pretty printer at the usual 80 columns, so a line is an ordinary
line of Clojure. There is no padding to reach the target: the last worker
namespace can overshoot by a few hundred lines and the fixed namespaces can leave
a small undershoot. The manifest records exact nonblank and physical lines,
bytes, top-level forms, source hashes and generator hashes. Macro-loading shims
and tooling are excluded.

`--namespace-lines` (default 400, minimum 200) changes how the work is distributed:
smaller values make more namespaces, larger values make larger namespaces.
`--seed` accepts a signed 64-bit integer. The destination must be absent or empty;
the generator never replaces an existing project. Outputs belong in `/tmp` or
the gitignored `research/` directory, not in the repository's source tree.

## Build, execute, and compare

Build the current compiler first, then work in the generated directory:

```sh
blood pkg fetch
bb scripts/build_pgo.bb
export LIGHT="$PWD/target/light-cljs"
cd /tmp/cljs-5k

# Independent Babashka interpreter of the generated model:
bb oracle.bb 42 3

# Optimized light-cljs and shadow-cljs applications:
"$LIGHT" release bench
node run-light.mjs 42 3
clojure -M:shadow release bench
node out/shadow.js 42 3

# Report surviving waste markers and output sizes:
bb check-waste.bb --strict out/light/workload.main.js out/shadow.js
```

All three executions should print the same single integer. The arguments are a
runtime **input** (0 through 1,000,002, default 1) and **iterations** (1 through
1,000,000, default 1). These are independent of the generation seed. Each
iteration visits every worker and feeds its result into the next. Increasing
iterations increases runtime work without changing compilation size.

The generated `deps.edn` pins shadow-cljs **3.5.3** and allows an 8 GiB JVM heap.
Shadow needs Java, the Clojure CLI, Node, and Maven access on its first build.
Generation and the oracle need only `bb`. No npm install is required. The
generated `shadow-cljs.edn` turns off the analyzer's `:invalid-arithmetic`
warning: valid code such as `(+ (or (peek v) 3) 1)` trips its conservative nil
inference, a few times per 100k lines.

To compare other optimization levels:

```sh
"$LIGHT" release bench --optimize none
node run-light.mjs 42 3
bb check-waste.bb out/light/workload.main.js

"$LIGHT" release bench --optimize prepare
node run-light.mjs 42 3

clojure -M:shadow compile bench
node out/shadow.js 42 3
bb check-waste.bb out/shadow-dev
```

Light's generated configuration disables its persistent compiler cache and
raises macro budgets for large builds. Shadow retains its normal incremental
cache. For timing experiments distinguish warm/cold builds, JVM startup,
optimization, and execution; the generator itself makes no timing comparison.
`--stats` can be added to the light commands.

`compare.bb` times release builds of one project with both compilers, alternated
and load-gated, as a clean build, a rebuild with nothing changed and a rebuild
after a one-file edit, checks a generated project's outputs against the oracle
and the waste checker, and writes `compare-result.edn` and `compare-result.md`
into the project ([how to run it](https://github.com/isaksky/light-cljs/blob/7a729fefb1f609020e36c598264a8da059a60ed2/benchmarks/README.md#the-shadow-cljs-head-to-head),
[results](https://github.com/isaksky/light-cljs/blob/7a729fefb1f609020e36c598264a8da059a60ed2/benchmarks/generated-shadow-vs-light.md)):

```sh
bb benchmarks/generated-project/compare.bb /tmp/cljs-200k --light "$LIGHT" --leaf src/workload/babomhol.cljs --warm-jvm 4
```

With `--shadow-heaps 1g,2g,...` it instead sweeps shadow-cljs's maximum heap over
clean builds and reports its smallest adequate heap
([how](https://github.com/isaksky/light-cljs/blob/7a729fefb1f609020e36c598264a8da059a60ed2/benchmarks/README.md#the-shadow-cljs-head-to-head)).

## Workload Hunt Codes (`--code` / `--preset`)

By default (no `--code` or `--preset`), `generate.bb` preserves its exact legacy
plain-shape output for continuity with historical baselines. To model real
ClojureScript applications and isolate specific compiler or runtime bottlenecks,
pass a composable **Colorado-hunt-code-style** profile string (`--code`) or a
named preset (`--preset`).

A full hunt code has **7 positional 2-character segments** (14 characters,
optional hyphens, case-insensitive):

```text
M<0-3> D<0-3> B<0-3> P<0-3> U<0-3> G<0-3> R<0-3>
```

Partial codes (e.g. `--code P3U0` or `--code M0D3`) override only those axes on
top of the empirical baseline `M1D1B1P1U1G1R1`—or on top of `--preset NAME` when
both are supplied:

```sh
# Print the full axis matrix and all 14 presets:
bb benchmarks/generated-project/generate.bb --list-codes

# Generate calibrated presets or custom hunt-code combinations:
bb benchmarks/generated-project/generate.bb /tmp/w-penpot --lines 50k --preset spa-penpot
bb benchmarks/generated-project/generate.bb /tmp/w-custom --lines 50k --code M0-D3-B3-P0-U0-G1-R2
bb benchmarks/generated-project/generate.bb /tmp/w-overlay --lines 50k --preset spa-penpot --code M0U0
```

`--code` / `--preset` projects also include a seeded `src/workload/pipelines.cljs`
namespace executed on every iteration containing four large-collection throughput
kernels (900–2,400 elements each): a `->>` sequence chain (`range` → `map` →
`filter` → `mapcat` → `drop` → `take` → `partition-all` → `reduce`), a composed
stateless+stateful `transduce` chain (`map`, `filter`, `keep`, `mapcat`,
`dedupe`, `partition-all`, `take`), an `into` transducer + `frequencies` +
`group-by` + `reduce-kv` map-update aggregation, and a persistent vector
`assoc`/`nth` + map `update`/`assoc-in` chain. Worker `:transduce` weight is
also kept active across all behavior levels (`B0`–`B3`), and `watch-stream.bb`
includes a `:pipeline-value` mutation tier for live-editing these pipelines.

### The 7 Axes

| Axis | Meaning | `0` | `1` (baseline) | `2` | `3` |
| --- | --- | --- | --- | --- | --- |
| **`M`** | Macros | **Macro Hater**: 0 custom macros, 0 macro namespaces (`macros/` omitted) | **Macro Light**: 1 macro ns / 16 workers (~8 calls/1k LOC) | **Macro Respecter**: 1 macro ns / 6 workers + `cond+`/unroll macros (~45 calls/1k) | **Macro Maxxer**: shared macro hub + local macro ns / 4 workers + recursive tree & arity-unrolling macros (~120 calls/1k) |
| **`D`** | Data Literals | **Data Literal Vegan**: minimal map/vec/set literals; scalars & record fields | **Balanced Literals**: ~40 maps/1k (97% `<=8`-key array-maps), shallow depth | **Data Respecter**: ~90 maps/1k + depth 3–5 Hiccup/schema trees & 20-key const tables | **Data Literal Maxxer**: ~130 maps/1k, depth 4–6 trees, dynamic `>8`-key hash-maps & giant 160-key (`>1,024`-node) lazy `^:const` tables |
| **`B`** | Behavior | **Compute Maxxer**: dense `loop`/`recur`, 31-bit bitops, arithmetic, transients & mutable fields | **Balanced Mix**: blend of transforms, map ops, arithmetic & branching | **Business Logic**: chained `assoc`/`update`/`cond->` map pipelines, `(:k m)`, `:keys` destructuring & closures | **Business Logic Maxxer**: extreme map-edit chains, sibling `assoc-in` prefix tries, heavy `(:k m)` & near-zero compute |
| **`P`** | Protocols & Types | **Protocol Hater**: 0 `defprotocol`, 0 `defrecord`, 0 `deftype`, 0 `reify`, 0 `extend-*` | **Protocols Light**: 1–2 protocols & records/worker, occasional `deftype`/`extend-protocol` | **Protocol Respecter**: dense multi-protocol records, `deftype`, `reify`/`delay`, ~20% multi-arity | **Protocol & Type Maxxer**: mega-protocol records (3–5 protos each), 2 mutable `deftype`s/worker, heavy `reify`/`extend-protocol`/`satisfies?` |
| **`U`** | Multimethods | **Defmethod Hater**: 0 `defmulti`, 0 `defmethod`, 0 `derive`/`isa?` | **Multimethods Light**: ~55% of workers define a small `defmulti` (2–4 arms) | **Defmethod Respecter**: pervasive per-worker `defmulti` + cross-ns `defmethod`s & `derive` | **Defmethod Maxxer**: shared hub `workload.common/dispatch-visit` accumulating 30–150+ `defmethod` arms across workers + deep `derive` trees |
| **`G`** | Graph & File Sizes | **Flat Leaf Grid**: depth `<=2`, 0–1 deps/worker, uniform file sizes | **Layered DAG**: depth ~6–10, 2–4 deps/worker, mild 0.6×–1.6× spread | **Heavy-Tail Hub-and-Spoke**: power-law file sizes, central hubs (55% fan-in), deep spine | **Monolith + Wide Façade**: 3×–6× core monoliths (75% fan-in) + wide barrel façades |
| **`R`** | Reload & State | **Static Pure Batch**: minimal state, no `reload-plan.edn` | **Standard Interactive**: light `defonce`/atom + 5-step `reload-plan.edn` | **Stateful Reactive**: `defonce` registries, `^:dev/before+after-load` hooks + 10-step `reload-plan.edn` | **Extensive Reload Maxxer**: `defonce` + `^:dev/once` + lifecycle hooks + 20-step multi-tier `reload-plan.edn` & `reload-bench.bb` |

### Named Presets (`--preset`)

| Preset | Hunt Code | Real-World Calibration |
| --- | --- | --- |
| `calibrated` | `M1D1B1P1U1G1R1` | Empirical ecosystem median across 100+ CLJS libraries |
| `macro-hater` | `M0D1B2P0U0G1R1` | Zero custom macros, zero protocols/defmethods (`reitit-core`, `babashka/cli`, `honeysql`) |
| `macro-maxxer` | `M3D1B1P2U1G2R2` | Heavy codegen, recursive & arity-unrolling macros + macro hub (SCI, `persistent-sorted-set`, `encore`) |
| `data-vegan` | `M1D0B0P2U0G1R0` | Near-zero data literals; scalar, `deftype` & numeric focus, 0 defmethods (`cljs-bean`, `persistent-sorted-set`) |
| `data-maxxer` | `M1D3B2P1U1G1R1` | Dense array-maps, deep Hiccup/schema trees, dynamic hash-maps & giant lazy const tables (Portal, Malli, `zprint`) |
| `compute-maxxer` | `M1D0B0P3U0G3R0` | Tight `loop`/`recur`, 31-bit bitops, transients, mega-protocols/`deftype`s, 0 defmethods (`core.rrb-vector`, `cljs.core`) |
| `biz-maxxer` | `M0D2B3P0U0G1R2` | Zero macros/protocols/defmethods; map pipelines, `assoc-in` tries, `(:k m)` (`orchard`, `maestro`, `meander`) |
| `proto-maxxer` | `M1D1B1P3U0G2R1` | Mega-protocol records, mutable `deftype`s, `reify` & `extend-protocol`, 0 defmethods (`core.logic`, `transit-cljs`, `cljs.core`) |
| `defmethod-maxxer` | `M1D2B2P0U3G2R1` | Mega-fanout hub `defmulti`/`defmethod` visitors (30–150+ arms) & `derive` trees, 0 protocols/records |
| `spa-penpot` | `M2D2B2P2U3G2R3` | Penpot-calibrated SPA: macro respecter, Hiccup/array-maps, business logic, `reify` + dense `defmethod`s, hub-and-spoke DAG, extensive reloads |
| `spa-reframe` | `M0D2B3P0U0G0R3` | re-frame/TodoMVC app-calibrated: 0 macros/protocols/defmethods, Hiccup + small maps, pure business logic + closures, flat app, extensive reloads |
| `dsl-malli` | `M2D3B2P2U3G2R1` | Malli/Reitit/SCI DSL-calibrated: deep nested schemas + giant tables, `reify`/`delay` protocols + mega-`defmethod` visitors, central hub |
| `engine-datascript` | `M2D0B0P3U0G2R1` | DataScript-calibrated DB engine: perf macros, data vegan, `loop`/`recur` + transients, dense records/`deftype`s, 0 defmethods, hub DAG |
| `reload-storm` | `M2D1B2P1U1G2R3` | Extensive hot-reload & incremental-cache torture: macro + hub-and-spoke DAG + 20-step multi-tier edit storm |
| `watch-chaos` | `M2D2B2P2U2G2R3` | Live watch-mode chaos stream: balanced macros/data/protocols/defmethods + 25 semantic, burst, revert & error-recovery edits |

### Empirical Calibration

The axes and presets were calibrated by AST-scanning 6 real Clojure/ClojureScript
codebases plus a 100-library census from local Maven (`~/.m2`) and Gitlibs
(`~/.gitlibs`) caches (>490k LOC total):

| Source | Scale | Key Structural Measurements |
| --- | --- | --- |
| **Penpot** | 194,056 LOC, 859 files | p50=119 / p90=556 / max=2,471 LOC; depth-60 DAG, hubs up to fan-in 407; 15k+ custom macro calls; 93.7% maps `<=8` keys; 136 vecs/1k (57% Hiccup, depth up to 12); `(:k m)` 62.2/1k; closures > `defn`s; 20 `defmulti` / 438 `defmethod` |
| **ClojureScript** | 41,643 LOC, 84 files | Heavy-tail sizes (median 130, max 11,216); 313 `defmacro`s; 87 `deftype`s implementing 20–28 protocols (33.6% `^:mutable`); 0 `defmethod` in `core.cljs` vs 157 in compiler; 97.3% `<=8`-key maps; `(:k m)` 9.4× `get`; 23.9% multi-arity |
| **SCI** | 13,946 LOC, 46 files | 40 `defmacro`s, 57 custom macro calls/1k (42-arity unrollers, `copy-core-var`); giant 255–287-key literal maps; `deftype`/`instance?` + `volatile!` (5:1 over `atom`) |
| **Malli + Reitit** | 9,734 LOC, 48 files | `malli/core.cljc` 2,823 LOC (37% of lib); 97.9% `<=8`-key maps, nesting depth up to 11; 65 `reify` + 42 `delay`; **421 `defmethod`s** across 8 `defmulti`s (94–113 arms/visitor); 20.4% multi-arity; Reitit has 0 `defmacro` |
| **DataScript** | 6,063 LOC, 17 files | 18 `defmacro`s, 40.2 custom macro calls/1k (`cond+`, `deftrecord`, `combine-cmp`); 43 records + 8 `deftype`s + 16 protocols; **0 `defmulti`/`defmethod`**; 10.7 transients/1k; 4:1 `recur:loop` |
| **re-frame + Reagent + TodoMVC** | 6,895 LOC | Framework is hub-heavy with `deftype`/`defprotocol`; app code has **0 `defmacro`**, **0 `loop`/`recur`**, **0 protocols/records/defmethods**, 581 keywords/1k, 265 vecs/1k (Hiccup), 93 maps/1k (100% `<=8` keys), 128 closures/1k (2× `defn`s), `defonce` + `^:dev/after-load` |
| **`.m2` + `.gitlibs` Census** | 226,682 SLOC, 100 libs, 1,152 files | 97.8% of maps have `<=8` keys; real extremes: `persistent-sorted-set` (143 custom macro calls/1k) vs `reitit-core`/`bb-cli`/`honeysql` (0); `portal` (233 data lits/1k) vs `cljs-bean` (1.2/1k); `core.rrb-vector` (399 compute/1k) vs `orchard`/`maestro`/`meander` (64–113 map ops/1k); `core.logic`/`transit-cljs` (30–35 proto+types/1k) |

### Reload, Watch-Stream & Multi-Profile Sweep Tooling

Projects generated with `R1`–`R3` include `reload-plan.edn` and `reload-bench.bb`,
which replay isolated single-tier edits (`leaf-comment`, `leaf-body`,
`leaf-new-defn`, `mid-body`, `hub-body`, `macro-edit`, `multi-file`) against a
clean warm cache snapshot and restore all files and mtimes on exit or interrupt:

```sh
cd /tmp/w-reload
bb reload-bench.bb --light "$LIGHT" --mode release --jobs 8 --rounds 2 --verify-node
bb reload-bench.bb --light "$LIGHT" --mode dev --jobs 8 --rounds 2
```

#### Live Watch-Mode Mutation Stream & Harness (`--watch-steps` / `watch-bench.bb`)

Pass `--watch-steps N` (with optional `--watch-seed S` and `--watch-errors`) to
any profile—or use `--preset watch-chaos` (defaults to 25 steps with error
injection + recovery)—to generate `watch-stream.edn` and `watch-bench.bb`.
Initial project files stay byte-identical; `watch-stream.edn` records a seeded
stream of surgical semantic mutations (`leaf-value`, `mid-value`, `hub-value`,
`macro-salt`, `protocol-value`, `defmethod-value`, `const-table-value`,
`new-helper`, `noop-comment`, `multi-file-burst`, `revert`, plus optional
`syntax-error` + `error-recovery`) together with exact `oracle.bb` expected
answers for two independent inputs (`[42 1]` and `[0 1]`) after every step.

`watch-bench.bb` spawns a live `light-cljs watch bench` daemon, connects a
persistent Node.js SSE hot-reload client to its dev server, applies each edit
atomically, and verifies **both** the live hot-reloaded VM and fresh disk ESM
imports (`out/light/index.mjs`) against the exact oracle answers while tracking
per-tier compiler time, detect overhead, end-to-end watch delay, live hot-reload
delivery delay, and watcher RSS drift:

```sh
bb benchmarks/generated-project/generate.bb /tmp/w-watch --lines 25k --preset watch-chaos
cd /tmp/w-watch
bb watch-bench.bb --light "$LIGHT" --poll-ms 25
# Combine with any hunt code or preset:
bb benchmarks/generated-project/generate.bb /tmp/w-m3 --lines 8k --preset macro-maxxer --watch-steps 20 --watch-errors
cd /tmp/w-m3 && bb watch-bench.bb --light "$LIGHT" --poll-ms 25 --verify-disk sample
```

**Sample live watch-mode runs** (Apple Silicon, `--poll-ms 25`, live SSE
hot-reload + disk verification, seed 42):

| Profile | Scale | Steps | Result | Single-file Comp / Hot med | Macro-salt Comp / Hot med | Error detect / Recovery | Watch RSS (start → peak) |
| --- | --- | ---: | --- | ---: | ---: | ---: | ---: |
| `macro-hater` (`M0D1B2P0U0G1R1`) | 8k LOC | 15 | **15/15** | 4–6 ms / 24–35 ms | — | 23 ms / 28 ms | 39.7 → 93.8 MB |
| `defmethod-maxxer` (`M1D2B2P0U3G2R1`) | 8k LOC | 15 | **15/15** | 10–15 ms / 37–51 ms | 126 ms / 179 ms (17 ns) | — | 58.0 → 185.8 MB |
| `macro-maxxer` (`M3D1B1P2U1G2R2`) | 8k LOC | 15 | **15/15** | 50–211 ms / 80–261 ms | 830 ms / 881 ms (10.5 ns) | — | 179.9 → 508.8 MB |
| `watch-chaos` (`M2D2B2P2U2G2R3`) | 25k LOC | 20 | **20/20** | 25–39 ms / 43–86 ms | 170 ms / 211 ms (6 ns) | 35 ms / 103 ms | 166.8 → 455.8 MB |

`profile-sweep.bb` sweeps any set of presets or hunt codes at a chosen line
count, measuring clean builds (`--jobs 1` and `--jobs N`), peak RSS, gzip size,
strict waste elimination, Node.js startup & steady-state per-iteration runtime
(verified against `oracle.bb`), and optional `--reload` tier latency:

```sh
bb benchmarks/generated-project/profile-sweep.bb \
  --light "$LIGHT" --lines 50k --seed 42 --jobs 8 --runs 3 --runtime-iters 20 --reload
```

**Sample 50k LOC 14-preset sweep** (Apple Silicon, `--jobs 8`, 3 runs, Node.js
v26, seed 42; every preset verified against `oracle.bb` and `check-waste.bb --strict`):

| Profile | Hunt Code | LOC | Clean `j=1` (ms) | Clean `j=8` (ms) | Speedup | Peak RSS `j=8` (MB) | Gzip (KB) | Node 1-iter (ms) | Node /iter (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `calibrated` | `M1D1B1P1U1G1R1` | 49,750 | 500 | 228 | 2.19x | 393.2 | 266.0 | 140.8 | 6.52 |
| `macro-hater` | `M0D1B2P0U0G1R1` | 49,897 | 315 | 110 | 2.86x | 180.5 | 198.7 | 124.5 | 6.68 |
| `macro-maxxer` | `M3D1B1P2U1G2R2` | 50,122 | 3,871 | 1,080 | 3.59x | 668.1 | 244.8 | 128.4 | 4.56 |
| `data-vegan` | `M1D0B0P2U0G1R0` | 49,799 | 423 | 202 | 2.10x | 397.3 | 210.7 | 115.7 | 4.86 |
| `data-maxxer` | `M1D3B2P1U1G1R1` | 50,161 | 312 | 181 | 1.72x | 339.8 | 277.9 | 114.6 | 2.75 |
| `compute-maxxer` | `M1D0B0P3U0G3R0` | 50,082 | 408 | 203 | 2.01x | 399.8 | 183.8 | 100.7 | 2.98 |
| `biz-maxxer` | `M0D2B3P0U0G1R2` | 49,727 | 240 | 89 | 2.70x | 166.1 | 195.1 | 112.3 | 4.93 |
| `proto-maxxer` | `M1D1B1P3U0G2R1` | 50,014 | 459 | 230 | 2.00x | 408.8 | 235.9 | 104.2 | 3.14 |
| `defmethod-maxxer` | `M1D2B2P0U3G2R1` | 49,709 | 329 | 173 | 1.90x | 341.4 | 234.6 | 117.8 | 5.16 |
| `spa-penpot` | `M2D2B2P2U3G2R3` | 49,827 | 641 | 336 | 1.91x | 483.9 | 225.1 | 106.5 | 2.70 |
| `spa-reframe` | `M0D2B3P0U0G0R3` | 49,817 | 244 | 88 | 2.79x | 162.4 | 191.3 | 109.5 | 4.49 |
| `dsl-malli` | `M2D3B2P2U3G2R1` | 50,332 | 528 | 271 | 1.95x | 473.2 | 289.2 | 124.1 | 3.44 |
| `engine-datascript` | `M2D0B0P3U0G2R1` | 50,777 | 809 | 374 | 2.16x | 496.1 | 186.0 | 108.1 | 3.34 |
| `reload-storm` | `M2D1B2P1U1G2R3` | 50,308 | 785 | 396 | 1.98x | 499.9 | 211.0 | 113.6 | 4.15 |

Reload tiers from the same 50k LOC sweep (release mode, `--jobs 8`, median ms):

| Profile | Hunt Code | Cold | Warm-0 | Leaf comment | Leaf body | Mid body | Hub body | Macro edit |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `calibrated` | `M1D1B1P1U1G1R1` | 343 | 29 | 180 | 421 | 478 | 494 | — |
| `macro-hater` | `M0D1B2P0U0G1R1` | 171 | 22 | 50 | 44 | 175 | 186 | — |
| `macro-maxxer` | `M3D1B1P2U1G2R2` | 1,567 | 34 | 211 | 1,059 | 2,862 | 3,821 | 3,077 |
| `data-maxxer` | `M1D3B2P1U1G1R1` | 266 | 23 | 164 | 295 | 328 | 359 | — |
| `biz-maxxer` | `M0D2B3P0U0G1R2` | 151 | 22 | 41 | 41 | 70 | 191 | — |
| `proto-maxxer` | `M1D1B1P3U0G2R1` | 321 | 23 | 163 | 290 | 408 | 457 | — |
| `defmethod-maxxer` | `M1D2B2P0U3G2R1` | 256 | 22 | 160 | 300 | 360 | 421 | — |
| `spa-penpot` | `M2D2B2P2U3G2R3` | 468 | 25 | 166 | 218 | 543 | 708 | 501 |
| `spa-reframe` | `M0D2B3P0U0G0R3` | 144 | 20 | 49 | 49 | 48 | 147 | — |
| `dsl-malli` | `M2D3B2P2U3G2R1` | 383 | 24 | 163 | 156 | 475 | 568 | — |
| `engine-datascript` | `M2D0B0P3U0G2R1` | 504 | 26 | 176 | 168 | 697 | 780 | — |
| `reload-storm` | `M2D1B2P1U1G2R3` | 594 | 27 | 181 | 333 | 690 | 850 | 405 |

## The re-frame shape

`--shape re-frame` makes a project shaped like a real re-frame app, so that both
compilers expand reagent's and re-frame's own macros and run their runtime and
React. Same seed and size options; the output is byte-identical for the same
options and library sources (`manifest.edn` records their hashes).

```sh
# Once: the vendored library sources (needs Java, the Clojure CLI, Node and npm,
# research/re-frame and the porter in research/shadow-port-tool):
bb benchmarks/generated-project/re-frame-libs.bb      # -> research/shadow-credibility/re-frame-libs

bb benchmarks/generated-project/generate.bb /tmp/rf-5k --seed 42 --lines 5k --shape re-frame
cd /tmp/rf-5k && npm install
bb oracle.bb 42 3                                     # 317532 191053
"$LIGHT" release bench && node run-light.mjs 42 3
clojure -M:shadow release bench && node out/shadow.js 42 3
bb check-waste.bb --strict out/light/workload.main.js out/shadow.js
```

**What it contains.** About 40% of the lines are the plain shape's worker
namespaces, kept as the app's utility code: protocols, records, multimethods,
macros, varied arities and destructuring, and every waste marker. The rest are
features. Each feature has four namespaces:

- `db`: the slice's default value and its spec, a predicate per key;
- `events`: `reg-event-db` and `reg-event-fx` handlers behind `path`, `trim-v`,
  `inject-cofx`, an `after` spec check, an `enrich` that keeps a derived total, and a
  custom `->interceptor` that counts events; effects through `:fx` and a `reg-fx`;
  one handler calls a worker's `run`;
- `subs`: layered `reg-sub`s, with `:<-` signals, a signal function, and a
  subscription to an earlier feature's;
- `views`: hiccup with keyed lists, form-2 components, `r/with-let`, a form-3
  `create-class` with `:component-did-mount`, and an unused view with a waste
  marker.

Seeded choices vary the number of fields, events and items and the spelling of
handlers, classes and conditionals. `app.core` registers the boot event and the
root view; `workload.main/main` mounts the app with `react-dom/client`,
dispatches `3 x ITERATIONS x features` events chosen by a seeded generator from
INPUT and ITERATIONS, renders with `flushSync` after each round, and prints a
checksum of `app-db` and one of the rendered markup. Under Node without a DOM,
`main` makes one with jsdom; `run-light.mjs` makes it before loading the
light-cljs output and supplies React through `globalThis.lightCljsPackages`.

**The oracle.** `oracle.bb` (`re-frame-oracle.bb` in this directory) replays the
same event sequence on a model of `app-db` and renders the markup as React's
`innerHTML` shows it, from `model.edn` alone; worker calls go to the plain
oracle, copied as `workload-oracle.bb`.

**Libraries.** As in re-frame's examples, reagent 1.2.0 and React 18.2.0;
re-frame is the `research/re-frame` checkout (`lib/libs.edn` names the commit).
shadow-cljs compiles re-frame's own sources (`lib/shadow`) with reagent from
Maven. light-cljs compiles the porter's port of both (`lib/light`), made from a
small probe app that uses the same library API as the generated apps; its compat
shims are the TodoMVC port's. `re-frame-libs.bb` then makes four edits, listed
with their causes in `libs.edn`:

| File | Edit | Cause |
| --- | --- | --- |
| `vendor/reagent/core.cljs` | `ra/with-let` to `reagent.ratom/with-let` | The spliced `with-let` macro names the alias `ra` of `reagent/core.clj`, which `core.cljs` lacks |
| `vendor/reagent/ratom.cljs` | `d/error` to `reagent.debug/error` | Same, for the alias `d` of `reagent/ratom.clj` |
| `compat/goog.cljs` | `typeOf` | The shim called `js/typeof` as a function, a `ReferenceError`; reagent calls `goog/typeOf` while rendering |
| `compat/goog/async/nextTick.cljs` | new | `re-frame.interop` reads `goog.async.nextTick` as a JavaScript global; light-cljs has no Closure Library |

The compiler has nothing reagent- or re-frame-specific. Building these apps
found one general defect, fixed with this shape: at advanced, an `and`/`or`
whose second operand recurs to an enclosing `loop` (reagent's `arr-eq`)
panicked the emitter.

**Smoke row, November 13, 2026** (unreserved machine: another worker and an
outside job were running, load average 9.5 to 34.6 before the runs; a smoke check,
not a baseline). Seed 42, `--lines 200k`: 202,053 lines, 8,211,436 bytes, 700
features (2,800 feature namespaces) and 180 worker namespaces. Master's
`compare.bb --runs 3` drove it unchanged, with light-cljs built from `4d2669bc`
(the commit with the emitter fix; master's `627b9ed5` panics on this app) and
shadow-cljs 3.5.3. Both outputs printed the oracle's `714878 117718` for
(42, 3) and passed `check-waste.bb --strict`. Medians with ranges; `compare.bb`
records wall and user CPU time and peak memory, not system CPU time, and runs
all light-cljs samples before shadow-cljs's rather than alternating; light-cljs-968
rewrites `compare.bb` for both, so a careful row needs that version.

| | Nothing cached | Cached | Output (gzip) |
| --- | --- | --- | --- |
| light-cljs advanced | 8.59 s (8.51–9.75), 8.7 s user, 1.39 GB | 1.86 s (1.80–2.60), 0.68 GB | 6,223,230 (1,108,990) |
| shadow-cljs release | 76.88 s (74.52–79.76), 160.3 s user, 3.91 GB | 61.94 s (56.44–65.28), 3.25 GB | 6,963,411 (1,172,447) |

Neither output includes React, which both get from `node_modules` at run time.
At 5k lines (seed 42) light none/prepare/advanced and shadow dev/release all
matched the oracle for (0, 1), (1, 1), (42, 3), (1000002, 2) and (7, 5).

## How a project is made

The generator first builds a **model**: seeded expression trees plus the
protocols, records, types, multimethods, dynamic vars and macros they use. It
then renders the model to ClojureScript, choosing among equivalent spellings
(`(:k m d)`, `(get m :k d)` or `(m :k d)`; `reduce`, an atom with `doseq`, a
volatile with `run!`, or `loop` over `seq`; `(fn [x] ...)`, `#(...)` or a named
`fn`). `model.edn` is the model; `oracle.bb` interprets it. The renderer's
choices never reach the oracle.

Expressions are typed (integers, vectors, keyword maps, strings, keywords,
records, and unary/binary function values) and composed from about 100 node
kinds, so trees nest any operation inside any other of a fitting type. Every
identifier is a seeded pronounceable word, unique within its namespace, never a
`clojure.core` name or a JavaScript reserved word. At 200k lines about 74% of
nonblank lines are distinct even with numbers and indentation ignored, compared
with 244 distinct lines for the earlier fixed-template generator. The manifest
reports `:distinct-normalized-lines` and `:distinct-line-ratio`.

### What a worker namespace contains

Each worker namespace requires `clojure.string`, `clojure.set`, the common
namespace, one macro namespace, and up to three earlier workers, all under
seeded aliases. It defines, in varying numbers and shapes:

- One or two protocols with one to three methods of one or two arities, some
  through a macro that expands to `defprotocol`.
- One or two records with one to four fields, implementing their own protocols
  and protocols from dependencies inline, sometimes `IFn` too, some through a
  macro that expands to `defrecord`.
- Sometimes a `deftype` with a `^:mutable` field updated by `set!`, implementing
  `IFn`, `ICounted` and `ILookup`.
- Sometimes a multimethod (plain or macro-defined `defmulti`) over namespaced
  keywords with a `derive` hierarchy and a `:default` method.
- Sometimes a `^:dynamic` var, rebound with `binding` by this and later namespaces.
- `extend-protocol`/`extend-type` of dependency protocols to `number`, `string`
  and `default`, and of visible protocols to dependency records.
- `defmethod`s on dependency multimethods, including methods for new keywords
  that `derive` from the dependency's (`::alias/tag` or fully qualified).
- Private helpers (`defn-`) that may call later helpers through `declare`.
- Public functions with one arity, defaulting multiple arities, or `& rest`,
  some defined by a macro that expands to `defn`, and `def` aliases of
  dependency functions.
- Kernels, which call all of the above across namespaces, pass functions as
  values (`partial`, `comp`, `juxt`), construct dependency records with `->R`,
  `map->R` and `new`, and dispatch on numbers, strings and records.

Expression nodes cover arithmetic; map construction, lookup with defaults,
`assoc`/`dissoc`/`update`/`update-in`/`merge`/`merge-with`/`select-keys`/
`zipmap`, maps past the 8-entry array-map limit and transients; vectors with
`conj`, `assoc`, `take`, `drop`, `peek`, `last`, `sort`/`sort-by`,
`distinct`, `interleave`, `partition-all`, `map-indexed`, `mapcat`, `keep`,
`reductions`, `iterate`, a common `lazy-seq` generator, sets and `clojure.set`;
`group-by` and `frequencies`; `reduce`, `reduce-kv` over sorted maps, early
`reduced`, transducers via `transduce`, `sequence` and `into`; `for` with `:let`
and `:when`; `let`, vector and map destructuring (`:keys`, `:or`, `:as`, `&`),
`if`/`if-not`/`cond`/`case` on integers, keywords and strings/`condp`/`cond->`/
`some->`/`if-some`/`when-let`/`if-let`; `loop`/`recur` and mutually recursive
`letfn`; atoms with watches, volatiles, `delay`, `binding`; `try` with `ex-info`,
`ex-data`, `ex-message` and `finally`; metadata; `satisfies?` and `isa?`;
`clojure.string` and `name`/`keyword`/`str` reduced to integers through `count`,
`index-of` and `compare`.

### Macros

Each group of eight workers shares a seeded `.cljc` macro namespace. Its macros
use syntax quote, auto-gensyms, destructured macro arguments, `&form` (an argument
count), `&env` (`(contains? (:locals &env) sym)`), nested syntax quote, a
compile-time helper function, a macro that expands to itself until its arguments
are used up, and macros that expand to `defn`, `defprotocol`, `defrecord` and
`defmulti`. Both compilers read identical macro bodies.

Shadow additionally reads tiny `.cljs` files under `shadow-support/` that
self-require their corresponding macro namespace. This enables upstream macro
inference from ordinary runtime `:require` aliases. Light loads macros directly
through those ordinary requires and excludes `shadow-support/` from its source
roots. There are no compiler-specific computation branches or implementations.

### Runtime stays linear

Bodies that run once per element add an iteration level; calling a user
function, protocol method or multimethod costs one level. Kernels allow two
levels and every other body one, and protocol, multimethod and type bodies
call no user functions. Helpers only call later helpers, once. So each kernel
does a bounded amount of work and total runtime grows linearly with project
size. Dependency edges from worker `n` only point into the first half of earlier
workers.

Every integer expression stays in `[0, 1000003)`; products of two such values
stay far below JavaScript's exact-integer limit. Hash-ordered iteration only
feeds commutative sums, ordered folds use sorted maps, and `compare` results are
normalized. Floating point, platform hashes and JVM-only semantics never reach
the result.

## Waste is always generated

There is no switch that disables unused code. Every payload carries a unique
string sentinel recorded in `manifest.edn` with its category and what an
optimizer may legally do with it:

| Category | Where | Expectation |
| --- | --- | --- |
| `helper` | Unreferenced `def` table and function in each worker | `:removable` |
| `kernel` | Unreferenced functions over full expression trees, calling live code | `:removable` |
| `record` | Unreferenced `defrecord` | `:removable` |
| `chain` | Unused function calling the previous one in a dependency, a waste-only function and live code | `:removable` |
| `waste-only` | Ordinary-looking function reached only from `chain` | `:removable` |
| `common` | Unused functions in the common namespace | `:removable` |
| `idle` | Namespace required by each group but never called | `:removable` |
| `arity` | Extra arity of a function that is called with other arities | `:best-effort` |
| `protocol-impl` | Live record implementing a protocol nothing calls | `:best-effort` |
| `extension` | `extend-protocol` of that protocol to `string` | `:best-effort` |
| `defmethod` | Method for a keyword nothing dispatches on | `:retained` |
| `macro` | Macros nobody invokes | `:compile-time` |
| `orphan` | Namespace outside the require graph | `:never-loaded` |

A `:best-effort` payload is legal to drop but needs arity or property analysis:
a multi-arity function's dispatcher refers to every arity, and protocol methods
are prototype properties. A `defmethod` mutates a live multimethod when the
namespace loads; a compiler cannot know the keyword is never dispatched, so
both compilers keep it. Macro bodies never reach JavaScript.

`check-waste.bb` scans a JS file or a directory recursively (ignoring source
maps) and reports survivors per category. It exits nonzero if an orphan marker
appears; `--strict` also fails for any surviving `:removable` marker. An
unoptimized build should retain every `:removable`, `:best-effort` and
`:retained` marker; an advanced build should keep no `:removable` one.

String sentinels let us measure payload elimination, but their absence does
**not** prove that every associated instruction disappeared. Compare emitted
sizes and inspect generated code when investigating an optimizer regression.

## Reference model and tests

`oracle.bb` interprets `model.edn` node by node with ClojureScript semantics
where they differ from the JVM: `compare` returns -1, 0 or 1, and `satisfies?`
also counts a `default` extension. Function values receive the caller's
dynamic bindings. The oracle never reads generated source or compiler output,
and neither model nor oracle is loaded by the compiled application. The checksum
can collide, so test several seeds and inputs and treat agreement as evidence,
not proof.

```sh
# Determinism, size, line variety, readable sources (edamame), every node kind
# live at 30k lines, graph bounds, unique classified markers, output protection,
# standalone oracle, and waste-checker positive/negative controls:
bb benchmarks/generated-project/test.bb

# Also compile two seeds at light none/prepare/advanced and shadow dev/release,
# compare four input/iteration pairs against the oracle, check waste
# expectations, and fail on shadow warnings:
bb benchmarks/generated-project/test.bb --light target/light-cljs --shadow
```

The re-frame shape has its own tests in a separate region of `test.bb`:
determinism, the 5k line target, every re-frame and reagent construct in every
feature, unique markers, readable sources and a frozen oracle checksum; with the
library sources present, a standalone project and its oracle; and with
`--light`/`--shadow`, two seeds at light none/advanced and shadow dev/release
against the oracle for three input/iteration pairs (this runs `npm install`).
Without the library sources those tests print `SKIP` and pass.

The end-to-end checks use fresh temporary projects and remove them on exit.
Compiler regressions fail the test; the generator does not silently change its
language subset to make a failing compiler pass.

Local validation on October 21, 2026 (Apple Silicon, 32 GB; light-cljs release
binary built from `ac88cb2`; cold shadow builds, wall time including JVM start,
with shadow's own build time in parentheses):

| Seed | Requested | Code lines | Bytes | Workers | Distinct lines | Checksum (42, 3) |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| 42 | 5k | 5,046 | 256,252 | 11 | 3,915 (0.776) | `305050`: oracle, light none/prepare/advanced, shadow dev/release |
| 42 | 200k | 199,129 | 9,966,430 | 450 | 147,512 (0.741) | `484264`: oracle, light advanced, shadow release |
| 20261021 | 800k | 795,632 | 39,712,538 | 1,814 | 586,737 (0.737) | `255125`: oracle, light advanced |

| Size | Generate | Oracle | Light advanced | Shadow release | Light output (gzip) | Shadow output (gzip) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5k | 0.24 s | 0.04 s | 0.39 s, 0.14 GB | 10.1 s (5.0 s), 1.45 GB | 214,145 (66,729) | 263,193 (58,203) |
| 200k | 7.2 s | 0.68 s | 25.4 s, 1.19 GB | 40.7 s (35.5 s), 3.44 GB | 4,097,518 (1,269,750) | 4,067,637 (1,013,132) |
| 800k | 30 s | 2.7 s | 267.7 s, 6.18 GB | not run | 16,104,527 (4,945,555) | — |

Both advanced builds removed every `:removable` marker at 5k and 200k; light did
at 800k. At 200k light kept 86 and shadow 51 of 204 unused arities, both removed
all unused protocol implementations and string extensions, and both kept all
406 unreachable `defmethod`s. Twenty further seeds (12 at 8k lines, 8 at 50k)
matched the oracle at light none and advanced. These are correctness and
elimination checks, not a controlled performance comparison.
