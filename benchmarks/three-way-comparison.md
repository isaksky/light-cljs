# Three-way benchmark: light-cljs vs shadow-cljs vs clojurific (50 KLOC and 200 KLOC)

We measured release builds, peak memory, bundle size, startup and runtime on
two [generated ClojureScript projects](generated-project/README.md). All three
compilers built the same `.cljs` and `.cljc` sources. For JVM macro inference,
shadow-cljs and Clojurific also used the generated `shadow-support/` shims.
All 144 timed Node runs matched the independent
[Babashka model](generated-project/oracle.bb).

## Setup and versions

We ran the [three-way harness](generated-project/compare-three-way.bb) on
**December 28, 2026** (local time). The [individual samples](results/three-way-2026-12-28.edn)
include the load averages, timings, memory measurements and output checks.

- **Machine** — Apple M3 Ultra (Virtual) (`VirtualMac2,1`), 24 CPUs, 32 GiB RAM,
  macOS 15.7.3. The VM was unreserved (`--max-load 1000`). Builds ran one at
  a time without waiting for the one-minute load average to fall.
- **light-cljs** — Commit `9aaf5af724ad03653bc5842a448788d1df563c50`,
  compiled with Blood `0.0.26` using [LLVM profile-guided optimization](../scripts/build_pgo.bb)
  (`--opt 3 --lto thin`). The 26,192,273-byte native binary embeds
  **big-boy-pants-js (BBP)**. Its SHA-256 is
  `d5d590609fd3171b9f2a71af450194b8bc325d63907202fddcd7d5ede8061a96`.
  The build script merged eight training profiles with `llvm-profdata`.
  Blood reported zero stale functions and 13,864 unprofiled live functions.
  `release bench` uses `:advanced`, `:target :esm`, no source maps and the
  default single job. The parallel table reports `--jobs 8` and `--jobs 16`
  separately.
- **shadow-cljs** — `3.5.3` (`clojure -M:shadow release bench`, `-Xmx8g`,
  Closure `:advanced`, `:target :node-script`, `:source-map false`,
  `:warnings {:invalid-arithmetic false}`).
- **[Clojurific](https://github.com/WhimsicalCode/clojurific)** — Commit
  `10171dd17e5d47db1e2de67485d29e0fb5b28336` (package `0.12.17`). This fork
  of ClojureScript 1.12.145 emits ES modules. Vite `8.4.5` with Rolldown
  `1.5.1` and oxc bundles and minifies the result. We used `vite build`,
  `-Xmx8g`, `:parallel-build true`, `:optimize-constants true`,
  `:static-fns true`, `:source-map false`, `:esm-dts false`, `prune: true`,
  `sourcemap: false`, `:warnings {:invalid-arithmetic false}` and the default
  JavaScript prune workers.
- **Runtime and tools** — Node `v26.12.1` (V8 `14.6.202.34-node.40`) for Vite
  and all three outputs, OpenJDK `25.0.2`, Clojure CLI `1.12.7.1681` and
  Babashka `1.13.230`.
- **Workloads** — [Generator](generated-project/generate.bb), default plain
  shape, seed 42. Both projects have the same sources as the December 26 run.
  - **50 KLOC** — 50,073 nonblank lines (53,778 physical, 2,500,573 bytes),
    112 worker namespaces (149 source namespaces), distinct normalized line
    ratio 0.7475. The leaf file is `src/workload/daigroulhe.cljs`.
  - **200 KLOC** — 199,128 nonblank lines (213,982 physical, 9,966,424 bytes),
    450 worker namespaces (596 source namespaces), distinct normalized line
    ratio 0.7408. The leaf file is `src/workload/jourklijo.cljs`.

## Methodology

We report medians and min–max ranges. Ratios and percentage differences use
unrounded values. A build speedup divides the other compiler’s time by
light-cljs’s time. Runtime percentages compare **time per iteration**. KB, MB
and GB are decimal. Peak RSS is the maximum resident set size reported by
`/usr/bin/time -l`, which does not sum concurrent processes.

### Release builds

Each timed command ran in a fresh process. We timed wall clock with
`System/nanoTime` and CPU time and peak RSS with `/usr/bin/time -l`.
The harness rotates compiler order each round, with **5 rounds at 50 KLOC**
and **3 at 200 KLOC** for each scenario.

1. **Clean** — light-cljs ran with `--no-cache` after clearing its project caches
   and output. For shadow-cljs the harness removed `.shadow-cljs/` and
   `out/shadow.js`, keeping Maven and `.cpcache`. For Clojurific it removed
   `out-esm/` and `dist/`, keeping the prewarmed compiler classes and
   `cljs.core` in `CLJF_CACHE_DIR`. We also report separate runs with that
   directory empty.
2. **Cached, no change** — One untimed build per compiler filled the project
   cache. For light-cljs, `--cache-dir .compare-cache` enables caching even
   though the generated project defaults to `:cache-level :off`.
3. **Cached, one-file edit** — Each round replaced the original leaf file with
   its contents plus a fresh unused `(defn compare-leaf-edit-N [] N)`. The
   harness checked the last edited outputs against the oracle, restored
   the source and rebuilt before the runtime measurements. This tests a
   release rebuild after an edit that leaves application behavior unchanged.
4. **Warm JVM** — Four consecutive `shadow.cljs.devtools.api/release` calls ran
   in one JVM. The summary gives the fastest call. Both detail sections
   list all four in order.

### Node runtime

Each iteration count had **9 rounds at 50 KLOC** or **7 at 200 KLOC** with
rotating compiler order. The harness checked stdout against `oracle.bb` for
input 42 and the requested iteration count.

- **First output** measures the time from starting the process to the first
  byte on stdout, including Node startup, parsing, initialization and the
  workload. **Wall time** runs through process exit.
- **Steady state** estimates time per iteration from the slope between the
  median wall times at 1 and 80 iterations (50 KLOC) or 1 and 40 (200 KLOC).
  The derived startup intercept subtracts one such iteration from the
  one-iteration median. It includes cold JIT overhead.
- **Direct ES module load** measures `await import(bundle)` inside a fresh
  Node process with zero workload iterations. The empty baseline measures
  Node startup separately. The shadow-cljs `:node-script` output calls `main`
  on load, so only light-cljs and Clojurific have a separate import time.

---

## Executive summary

| Metric | Workload | light-cljs (BBP) | shadow-cljs | clojurific (Vite 8) | light vs shadow | light vs clojurific |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Clean build wall | 50 KLOC | **0.47 s** | 16.43 s | 5.24 s | 35.0× faster | 11.1× faster |
| Clean build wall | 200 KLOC | **1.89 s** | 43.02 s | 10.24 s | 22.7× faster | 5.4× faster |
| Clean build peak RSS | 50 KLOC | **0.288 GB** | 2.706 GB | 1.910 GB | 89% less RAM | 85% less RAM |
| Clean build peak RSS | 200 KLOC | **0.961 GB** | 4.045 GB | 3.301 GB | 76% less RAM | 71% less RAM |
| Cached rebuild (no change) | 50 KLOC | **0.071 s** | 13.96 s (6.09 s best warm JVM) | 2.95 s | 195× faster (85× warm) | 41× faster |
| Cached rebuild (no change) | 200 KLOC | **0.26 s** | 35.07 s (26.35 s best warm JVM) | 6.66 s | 134× faster (100× warm) | 25× faster |
| Cached rebuild (1-file edit) | 50 KLOC | **0.27 s** | 14.07 s | 3.19 s | 53.0× faster | 12.0× faster |
| Cached rebuild (1-file edit) | 200 KLOC | **1.05 s** | 35.09 s | 6.88 s | 33.4× faster | 6.5× faster |
| Output size (`gzip -9`) | 50 KLOC | **219 KB** | 281 KB | 372 KB | -22.1% | -41.1% |
| Output size (`gzip -9`) | 200 KLOC | **699 KB** | 1,003 KB | 1,295 KB | -30.3% | -46.0% |
| Pure ESM `await import()` | 50 KLOC | **24.6 ms** | — | 75.3 ms | — | 3.1× faster |
| Pure ESM `await import()` | 200 KLOC | **72.3 ms** | — | 255.4 ms | — | 3.5× faster |
| First output (1 iter, Node) | 50 KLOC | **124 ms** | 127 ms | 146 ms | 2.8% less time | 15.1% less time |
| First output (1 iter, Node) | 200 KLOC | **283 ms** | 311 ms | 374 ms | 9.0% less time | 24.5% less time |
| Steady state (ms / iter) | 50 KLOC | **4.60 ms** | 5.38 ms | 4.92 ms | 14.5% less time | 6.5% less time |
| Steady state (ms / iter) | 200 KLOC | **20.04 ms** | 24.17 ms | 22.12 ms | 17.1% less time | 9.4% less time |
| Runtime peak RSS | 50 KLOC (80 iters) | **0.123 GB** | 0.193 GB | 0.228 GB | 36% less RAM | 46% less RAM |
| Runtime peak RSS | 200 KLOC (40 iters) | **0.224 GB** | 0.268 GB | 0.399 GB | 16% less RAM | 44% less RAM |

### Parallel builds

The main table uses one light-cljs job. These separate measurements alternate
8 and 16 jobs on the same sources, with three timed runs per combination.
Each job count uses its own cache. Parentheses show median peak RSS.

| Workload | Jobs | Clean build | Cached (no change) | Cached (1-file edit) |
| --- | ---: | ---: | ---: | ---: |
| 50 KLOC | `--jobs 8` | 0.19 s (0.433 GB) | 0.025 s (0.126 GB) | 0.12 s (0.200 GB) |
| 50 KLOC | `--jobs 16` | 0.18 s (0.480 GB) | 0.025 s (0.129 GB) | 0.12 s (0.197 GB) |
| 200 KLOC | `--jobs 8` | 0.63 s (1.058 GB) | 0.083 s (0.462 GB) | 0.37 s (0.658 GB) |
| 200 KLOC | `--jobs 16` | 0.60 s (1.133 GB) | 0.075 s (0.468 GB) | 0.33 s (0.640 GB) |

At 200 KLOC with `--jobs 16`, a clean release took **0.60 s**, a 72× speedup
over shadow-cljs and 17.1× over Clojurific. The unedited bundles matched the
single-job output byte for byte. Each edited pair also matched across job counts.

---

## Detailed results: 50 KLOC (`50,073` lines, `112` workers, seed 42)

### Build times and peak memory (5 rounds)

| Scenario | Compiler | Wall time | User CPU | System CPU | Peak RSS | 1-min load |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Clean build | light-cljs | 0.47 s (0.46–0.47) | 0.43 s (0.42–0.43) | 0.03 s (0.03–0.03) | 0.288 GB (0.260–0.300) | 10.20–11.84 |
| Clean build | shadow-cljs | 16.43 s (16.34–17.12) | 71.65 s (70.48–73.33) | 29.45 s (28.49–33.16) | 2.706 GB (2.606–2.746) | 9.95–12.53 |
| Clean build | clojurific (Vite 8) | 5.24 s (5.23–5.53) | 28.19 s (27.29–28.87) | 12.78 s (11.53–16.09) | 1.910 GB (1.779–2.293) | 9.77–11.91 |
| Clean build (empty `CLJF_CACHE_DIR`, 2 runs) | clojurific (Vite 8) | 7.26 s (7.23–7.30) | 37.25 s (37.24–37.26) | 16.98 s (16.52–17.44) | 2.132 GB (2.070–2.195) | 8.53–8.81 |
| Cached rebuild (no change) | light-cljs | 0.071 s (0.068–0.072) | 0.05 s (0.05–0.05) | 0.01 s (0.01–0.01) | 0.119 GB (0.119–0.119) | 10.09–13.47 |
| Cached rebuild (no change) | shadow-cljs | 13.96 s (13.64–14.11) | 65.13 s (64.03–65.85) | 8.52 s (7.06–9.01) | 1.730 GB (1.537–2.567) | 10.09–13.47 |
| Cached rebuild (no change) | clojurific (Vite 8) | 2.95 s (2.94–3.03) | 8.83 s (8.60–8.93) | 3.99 s (3.82–4.48) | 1.179 GB (1.157–1.237) | 10.09–12.40 |
| Cached rebuild (one-file edit) | light-cljs | 0.27 s (0.26–0.29) | 0.23 s (0.23–0.24) | 0.02 s (0.02–0.03) | 0.179 GB (0.156–0.186) | 8.30–10.45 |
| Cached rebuild (one-file edit) | shadow-cljs | 14.07 s (13.96–14.28) | 66.26 s (66.01–68.25) | 8.30 s (7.84–9.02) | 1.992 GB (1.758–2.226) | 8.58–9.93 |
| Cached rebuild (one-file edit) | clojurific (Vite 8) | 3.19 s (3.13–3.23) | 10.19 s (10.11–10.78) | 4.49 s (4.27–4.97) | 1.223 GB (1.152–1.235) | 8.30–9.25 |

#### Clojurific stage medians

| Scenario | JVM compile | Vite total | Prune | oxc minify |
| --- | ---: | ---: | ---: | ---: |
| Clean build | 3.74 s | 1.33 s | 0.72 s | 0.21 s |
| Cached (no change) | 1.38 s | 1.33 s | 0.75 s | 0.21 s |
| Cached (one-file edit) | 1.59 s | 1.34 s | 0.74 s | 0.21 s |

Vite totals include pruning and minification.

In one JVM, four consecutive shadow-cljs releases took `10.36 s`, `6.83 s`, `6.09 s` and `6.26 s`. Peak RSS for the process was 2.326 GB.

### Output size and dead-code elimination (50 KLOC)

| Compiler | Raw bytes | gzip -9 bytes | gzip vs shadow | Oracle (42, 3) | Waste markers retained (`1,130` total) | Strict waste check |
| --- | ---: | ---: | ---: | --- | --- | --- |
| light-cljs | 792,741 | 218,994 | **-22.1%** | `183853` | 100 (0 removable, 14/51 arity, 0/112 proto-impl, 86/102 defmethod) | PASS |
| shadow-cljs | 1,167,005 | 280,970 | 0.0% | `183853` | 116 (0 removable, 14/51 arity, 0/112 proto-impl, 102/102 defmethod) | PASS |
| clojurific (Vite 8) | 1,811,275 | 372,003 | +32.4% | `183853` | 327 (119 removable, 20/51 arity, 86/112 proto-impl, 102/102 defmethod) | FAIL |

### Time to load and runtime performance (50 KLOC, Node `v26.12.1`, 9 rounds)

| Iterations | Compiler | First output | Wall time | User CPU | System CPU | Peak RSS | 1-min load |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | light-cljs | 0.124 s (0.122–0.129) | 0.127 s (0.125–0.132) | 0.13 s (0.13–0.13) | 0.01 s (0.01–0.01) | 0.069 GB (0.067–0.070) | 6.84–7.09 |
| 1 | shadow-cljs | 0.127 s (0.126–0.130) | 0.130 s (0.128–0.133) | 0.13 s (0.13–0.13) | 0.01 s (0.01–0.01) | 0.066 GB (0.065–0.067) | 6.84–7.09 |
| 1 | clojurific (Vite 8) | 0.146 s (0.144–0.148) | 0.149 s (0.147–0.151) | 0.14 s (0.14–0.15) | 0.01 s (0.01–0.01) | 0.104 GB (0.103–0.105) | 6.84–7.09 |
| 20 | light-cljs | 0.243 s (0.236–0.270) | 0.249 s (0.242–0.276) | 0.35 s (0.34–0.39) | 0.03 s (0.03–0.04) | 0.085 GB (0.084–0.088) | 6.84–7.02 |
| 20 | shadow-cljs | 0.258 s (0.250–0.272) | 0.263 s (0.254–0.277) | 0.37 s (0.36–0.39) | 0.03 s (0.03–0.04) | 0.117 GB (0.116–0.120) | 6.84–7.02 |
| 20 | clojurific (Vite 8) | 0.269 s (0.261–0.276) | 0.273 s (0.266–0.281) | 0.39 s (0.38–0.40) | 0.03 s (0.03–0.04) | 0.153 GB (0.149–0.156) | 6.84–7.02 |
| 80 | light-cljs | 0.486 s (0.473–0.495) | 0.490 s (0.478–0.499) | 0.73 s (0.71–0.74) | 0.04 s (0.04–0.05) | 0.123 GB (0.121–0.126) | 6.71–7.02 |
| 80 | shadow-cljs | 0.544 s (0.538–0.553) | 0.555 s (0.548–0.562) | 0.84 s (0.83–0.86) | 0.05 s (0.05–0.06) | 0.193 GB (0.191–0.195) | 6.71–7.01 |
| 80 | clojurific (Vite 8) | 0.525 s (0.512–0.528) | 0.537 s (0.523–0.540) | 0.86 s (0.84–0.87) | 0.06 s (0.05–0.06) | 0.228 GB (0.221–0.230) | 6.71–7.01 |

#### Estimated startup and steady state (1 to 80 iterations)

| Compiler | Derived startup | Time per iteration | Time vs shadow-cljs |
| --- | ---: | ---: | ---: |
| light-cljs | 121.9 ms | 4.60 ms | 0.86× |
| shadow-cljs | 124.5 ms | 5.38 ms | 1.00× |
| clojurific (Vite 8) | 143.8 ms | 4.92 ms | 0.91× |

#### Direct ES module load (9 rounds in fresh Node processes)

| Target | In-process `await import()` | Total process wall time |
| --- | ---: | ---: |
| Node baseline (no import) | 0.0 ms (0.0–0.0) | 51.6 ms (51.0–54.4) |
| light-cljs | 24.6 ms (24.4–25.8) | 77.3 ms (76.5–78.2) |
| clojurific (Vite 8) | 75.3 ms (74.2–76.6) | 128.5 ms (125.5–132.6) |

---

## Detailed results: 200 KLOC (`199,128` lines, `450` workers, seed 42)

### Build times and peak memory (3 rounds)

| Scenario | Compiler | Wall time | User CPU | System CPU | Peak RSS | 1-min load |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Clean build | light-cljs | 1.89 s (1.85–1.99) | 1.71 s (1.71–1.80) | 0.17 s (0.12–0.17) | 0.961 GB (0.936–1.023) | 6.25–14.20 |
| Clean build | shadow-cljs | 43.02 s (42.15–43.53) | 129.11 s (128.63–129.62) | 115.81 s (112.41–119.78) | 4.045 GB (3.976–4.093) | 6.25–14.20 |
| Clean build | clojurific (Vite 8) | 10.24 s (10.20–10.29) | 60.25 s (59.97–61.95) | 24.33 s (23.42–26.33) | 3.301 GB (3.236–3.320) | 8.58–11.77 |
| Clean build (empty `CLJF_CACHE_DIR`, 1 run) | clojurific (Vite 8) | 12.09 s | 66.33 s | 27.33 s | 3.232 GB | 7.98 |
| Cached rebuild (no change) | light-cljs | 0.26 s (0.26–0.32) | 0.18 s (0.18–0.19) | 0.06 s (0.06–0.07) | 0.434 GB (0.434–0.439) | 8.73–14.31 |
| Cached rebuild (no change) | shadow-cljs | 35.07 s (34.77–35.90) | 104.34 s (101.53–108.45) | 12.76 s (12.23–14.37) | 3.254 GB (2.924–3.466) | 8.73–14.31 |
| Cached rebuild (no change) | clojurific (Vite 8) | 6.66 s (6.61–6.84) | 16.30 s (16.20–16.64) | 6.99 s (6.94–7.54) | 3.313 GB (3.248–3.342) | 9.15–12.93 |
| Cached rebuild (one-file edit) | light-cljs | 1.05 s (1.05–1.19) | 0.93 s (0.93–0.94) | 0.11 s (0.10–0.13) | 0.544 GB (0.529–0.624) | 7.39–8.85 |
| Cached rebuild (one-file edit) | shadow-cljs | 35.09 s (34.94–35.31) | 103.27 s (101.06–107.31) | 11.05 s (10.50–12.51) | 3.443 GB (2.989–4.067) | 7.99–8.85 |
| Cached rebuild (one-file edit) | clojurific (Vite 8) | 6.88 s (6.78–6.88) | 17.67 s (17.39–17.81) | 7.15 s (6.98–7.28) | 3.237 GB (3.235–3.312) | 7.39–8.99 |

#### Clojurific stage medians

| Scenario | JVM compile | Vite total | Prune | oxc minify |
| --- | ---: | ---: | ---: | ---: |
| Clean build | 5.50 s | 4.49 s | 2.61 s | 0.76 s |
| Cached (no change) | 1.90 s | 4.50 s | 2.63 s | 0.75 s |
| Cached (one-file edit) | 2.06 s | 4.49 s | 2.66 s | 0.77 s |

Vite totals include pruning and minification.

In one JVM, four consecutive shadow-cljs releases took `32.61 s`, `26.47 s`, `26.35 s` and `26.78 s`. Peak RSS for the process was 4.745 GB.

### Output size and dead-code elimination (200 KLOC)

| Compiler | Raw bytes | gzip -9 bytes | gzip vs shadow | Oracle (42, 3) | Waste markers retained (`4,526` total) | Strict waste check |
| --- | ---: | ---: | ---: | --- | --- | --- |
| light-cljs | 2,574,798 | 699,104 | **-30.3%** | `484264` | 418 (0 removable, 49/204 arity, 0/450 proto-impl, 369/406 defmethod) | PASS |
| shadow-cljs | 4,067,637 | 1,002,909 | 0.0% | `484264` | 457 (0 removable, 51/204 arity, 0/450 proto-impl, 406/406 defmethod) | PASS |
| clojurific (Vite 8) | 6,206,989 | 1,294,921 | +29.1% | `484264` | 1,307 (479 removable, 81/204 arity, 341/450 proto-impl, 406/406 defmethod) | FAIL |

### Time to load and runtime performance (200 KLOC, Node `v26.12.1`, 7 rounds)

| Iterations | Compiler | First output | Wall time | User CPU | System CPU | Peak RSS | 1-min load |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | light-cljs | 0.283 s (0.276–0.291) | 0.287 s (0.280–0.295) | 0.34 s (0.33–0.35) | 0.02 s (0.02–0.03) | 0.121 GB (0.118–0.122) | 5.72–5.79 |
| 1 | shadow-cljs | 0.311 s (0.307–0.324) | 0.315 s (0.310–0.328) | 0.36 s (0.35–0.37) | 0.02 s (0.02–0.03) | 0.121 GB (0.120–0.121) | 5.72–5.79 |
| 1 | clojurific (Vite 8) | 0.374 s (0.373–0.395) | 0.380 s (0.379–0.401) | 0.43 s (0.43–0.46) | 0.03 s (0.03–0.04) | 0.251 GB (0.250–0.260) | 5.72–5.79 |
| 10 | light-cljs | 0.507 s (0.500–0.532) | 0.512 s (0.505–0.538) | 0.73 s (0.73–0.77) | 0.05 s (0.04–0.05) | 0.170 GB (0.165–0.175) | 5.76–5.90 |
| 10 | shadow-cljs | 0.570 s (0.563–0.620) | 0.576 s (0.569–0.627) | 0.78 s (0.77–0.84) | 0.05 s (0.05–0.06) | 0.206 GB (0.196–0.207) | 5.76–5.90 |
| 10 | clojurific (Vite 8) | 0.620 s (0.618–0.644) | 0.629 s (0.626–0.652) | 0.87 s (0.86–0.89) | 0.06 s (0.06–0.07) | 0.331 GB (0.255–0.338) | 5.76–5.90 |
| 40 | light-cljs | 1.061 s (1.034–1.087) | 1.068 s (1.041–1.095) | 1.46 s (1.42–1.50) | 0.07 s (0.07–0.08) | 0.224 GB (0.222–0.232) | 5.56–5.94 |
| 40 | shadow-cljs | 1.248 s (1.219–1.300) | 1.257 s (1.227–1.310) | 1.76 s (1.72–1.84) | 0.09 s (0.08–0.10) | 0.268 GB (0.262–0.278) | 5.56–5.94 |
| 40 | clojurific (Vite 8) | 1.231 s (1.215–1.284) | 1.242 s (1.226–1.295) | 1.75 s (1.73–1.82) | 0.10 s (0.10–0.11) | 0.399 GB (0.338–0.412) | 5.56–5.94 |

#### Estimated startup and steady state (1 to 40 iterations)

| Compiler | Derived startup | Time per iteration | Time vs shadow-cljs |
| --- | ---: | ---: | ---: |
| light-cljs | 266.6 ms | 20.04 ms | 0.83× |
| shadow-cljs | 290.3 ms | 24.17 ms | 1.00× |
| clojurific (Vite 8) | 357.5 ms | 22.12 ms | 0.92× |

#### Direct ES module load (7 rounds in fresh Node processes)

| Target | In-process `await import()` | Total process wall time |
| --- | ---: | ---: |
| Node baseline (no import) | 0.0 ms (0.0–0.0) | 50.1 ms (48.6–53.7) |
| light-cljs | 72.3 ms (69.9–75.1) | 124.3 ms (120.2–130.0) |
| clojurific (Vite 8) | 255.4 ms (252.2–261.2) | 308.8 ms (303.8–317.8) |

---

## Findings

- **Clean releases.** With one job, light-cljs built the 50 KLOC and 200 KLOC
  projects 35.0× and 22.7× faster than shadow-cljs. At 200 KLOC, a cached
  release took 0.26 s without changes and 1.05 s after a leaf edit. The
  corresponding shadow-cljs times in fresh processes were 35.07 s and 35.09 s.
- **Parallel builds.** At 200 KLOC, using 16 jobs brought the clean build
  down from 1.89 s to 0.60 s and raised median peak RSS from 0.961 GB to
  1.133 GB. At 50 KLOC, eight and 16 jobs both took about 25 ms to rebuild
  unchanged sources.
- **Output.** At 50 and 200 KLOC, light-cljs bundles were 22.1% and 30.3%
  smaller after gzip than shadow-cljs bundles. Both compilers removed every marker
  the generator classifies as removable. Clojurific retained 119 and 479
  of those markers, respectively. It failed the strict dead-code check
  at both sizes and passed every runtime checksum.
- **Node.** At 50 KLOC, the first-output medians were close (124 ms for
  light-cljs and 127 ms for shadow-cljs) and the ranges overlapped. At
  200 KLOC the medians were 283 ms and 311 ms. In steady state, light-cljs
  used 14.5% and 17.1% less time per iteration at 50 and 200 KLOC.

### Comparison with the previous light-cljs binary

We rebuilt the cached releases with the binary from the
[December 26 report](https://github.com/isaksky/light-cljs/blob/9aaf5af724ad03653bc5842a448788d1df563c50/benchmarks/three-way-comparison.md).
Both bundles matched the previous outputs byte for byte. With the current
binary, the clean and cached builds produced identical JavaScript.

| Workload | Previous gzip bytes | Current gzip bytes | Reduction |
| --- | ---: | ---: | ---: |
| 50 KLOC | 260,157 | 218,994 | 15.8% |
| 200 KLOC | 847,974 | 699,104 | 17.6% |

We ran six extra pairs of single-job `release bench --no-cache` builds on
the same 200 KLOC sources, alternating which binary ran first. We verified
both binary hashes and removed the output before each build. All 12 bundles
returned `484264` for input 42 and three iterations. These samples are
separate from the three-way results above.

| Binary | Wall time (median and range) | Peak RSS (median and range) |
| --- | ---: | ---: |
| `c4b96fbb9` (December 26 report) | 2.00 s (1.94–2.08) | 0.698 GB (0.690–0.815) |
| `9aaf5af72` (this report) | 1.92 s (1.87–1.96) | 0.997 GB (0.908–1.041) |

Median peak RSS **increased 42.8%** across the two binaries. The time
ranges overlapped, with a 4.0% lower median for the current binary. These
measurements cover the generated plain workload on one unreserved VM.
They cannot isolate the effect of a particular compiler change or predict
the same differences for other applications.

## Reproduction

Use Blood 0.0.26, a matching `llvm-profdata`, Babashka and the Clojure CLI.
Check that `java -version` selects OpenJDK 25 and `node --version` selects
Node 26 in the shell running the benchmark. The PGO script trained on its
default seed-1 generated projects, the local TodoMVC port and HoneySQL 2.8.85.
The latter two are optional inputs to the script. The measured projects use
seed 42.

```sh
# From the light-cljs checkout at the revision above
work=$(mktemp -d)
rev=$(git rev-parse HEAD)
light="$work/light-cljs-$(git rev-parse --short=9 HEAD)"
blood pkg fetch
bb scripts/build_pgo.bb --out "$light"

git clone https://github.com/WhimsicalCode/clojurific "$work/clojurific"
git -C "$work/clojurific" checkout 10171dd17e5d47db1e2de67485d29e0fb5b28336

for size in 50k 200k; do
  bb benchmarks/generated-project/generate.bb "$work/$size" --seed 42 --lines "$size"
  (cd "$work/$size" && clojure -P -M:shadow)
  mkdir "$work/$size/cljf-run"
  (cd "$work/$size/cljf-run" && npm install --prefix . --no-audit --no-fund --save-exact vite@8.4.5 rolldown@1.5.1)
done

bb benchmarks/generated-project/compare-three-way.bb "$work/50k" \
  --light "$light" --light-commit "$rev" --clojurific-dir "$work/clojurific" \
  --build-runs 5 --runtime-runs 9 --import-runs 9 --cold-cljf-runs 2 --warm-jvm 4 \
  --runtime 1,20,80 --out "$work/50k-result"

bb benchmarks/generated-project/compare-three-way.bb "$work/200k" \
  --light "$light" --light-commit "$rev" --clojurific-dir "$work/clojurific" \
  --build-runs 3 --runtime-runs 7 --import-runs 7 --cold-cljf-runs 1 --warm-jvm 4 \
  --runtime 1,10,40 --out "$work/200k-result"
```

For the separate parallel table, use a fresh copy of each project. Run
`"$light" release bench --jobs "$j" --no-cache` three times per job count,
removing the output before each build. Alternate `j=8` and `j=16`, reversing
their order in round two. Replace `--no-cache` with
`--cache-dir ".jobs-cache-$j"` for an untimed cache fill, three unchanged
rounds and three edit rounds. For each edit, append
`(defn compare-leaf-edit-N [] N)` to the original leaf named above, replacing
both occurrences of `N` with 0, 1 or 2. Run both job counts on the same edit
before moving on. Restore the original file and rebuild. Check every output
with `node run-light.mjs 42 3` against `bb oracle.bb 42 3` outside the timer.
