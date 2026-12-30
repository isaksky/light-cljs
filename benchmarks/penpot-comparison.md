# Penpot build times and JavaScript size

On December 28, 2026, the light-cljs port built a release in **11.29 s**
with caching disabled and **13.89 s** when populating an empty cache.
Upstream Penpot took **65.13 s** with shadow-cljs, including cache writes.
With warm caches and no changes, the port took **0.37 s** and upstream
took **41.19 s**. Each figure is the median of three fresh processes.

The compilers build different versions of the frontend.

- **light-cljs** compiles `app.main` from `research/penpot-light` into a single
  ES module. The port rewrites application and library code, supplies shims
  and includes lazily loaded UI namespaces in that module.
- **shadow-cljs** runs Penpot's unmodified
  [`:main` build](https://github.com/penpot/penpot/blob/10955f17e27943429a10e90360d0404e3f56e27c/frontend/shadow-cljs.edn#L8-L91)
  from `research/penpot/frontend`. Its ten modules also cover the plugin API,
  renderer, rasterizer and code highlighting. It generates release source maps.
  We excluded the separate `:worker` build.

These times describe the work a developer runs in each checkout. For a
comparison on identical application sources, see the
[generated 50k and 200k projects](three-way-comparison.md).

## Build times

Wall time includes compiler startup and a new JVM for each shadow-cljs
command. Parentheses show the fastest and slowest runs. User CPU time and peak
resident memory (RSS) are independent medians. GB means 1,000,000,000 bytes.

### Release

| Build | Compiler | Wall (s) | User CPU (s) | Peak RSS (GB) |
| --- | --- | ---: | ---: | ---: |
| Clean | light-cljs | 11.29 (11.26–11.69) | 10.66 | 1.580 |
| Populate | light-cljs | 13.89 (12.43–14.50) | 11.99 | 1.567 |
| Clean | shadow-cljs | 65.13 (61.66–65.47) | 152.22 | 4.887 |
| Unchanged | light-cljs | 0.37 (0.35–0.39) | 0.20 | 0.401 |
| Unchanged | shadow-cljs | 41.19 (41.15–41.62) | 109.05 | 4.447 |
| Comment edit | light-cljs | 1.83 (1.80–1.84) | 1.50 | 0.741 |
| Comment edit | shadow-cljs | 41.29 (40.28–42.37) | 115.72 | 3.852 |

### Development

| Build | Compiler | Wall (s) | User CPU (s) | Peak RSS (GB) |
| --- | --- | ---: | ---: | ---: |
| Clean | light-cljs | 10.27 (10.07–10.51) | 9.51 | 1.497 |
| Populate | light-cljs | 11.39 (11.20–11.58) | 10.13 | 1.491 |
| Clean | shadow-cljs | 32.82 (32.58–38.36) | 97.64 | 2.373 |
| Unchanged | light-cljs | 0.38 (0.36–0.39) | 0.20 | 0.395 |
| Unchanged | shadow-cljs | 13.05 (13.03–13.10) | 43.27 | 2.123 |
| Comment edit | light-cljs | 0.88 (0.86–0.89) | 0.58 | 0.697 |
| Comment edit | shadow-cljs | 13.24 (12.98–13.30) | 44.50 | 2.331 |
| `app.render` only | light-cljs | 1.07 (1.06–1.28) | 0.91 | 0.685 |

For **clean** builds, light-cljs used `--no-cache`. Shadow started without
its compiler cache or previous JavaScript and wrote its cache during the
build. **Populate** measures the closer equivalent on light-cljs, a build
with caching enabled and an empty cache directory.

**Unchanged** reuses the populated cache. For the **comment edit**, we then
appended one comment to `app.main.ui.workspace.palette` in both copies.
The runner restored each file after the build. This measures invalidation
after a small source change. A change to a public definition can affect
more namespaces.

The port compiled 922 namespaces in both modes. Each unchanged build reused
the complete output and ran no macros. Each edit hit 921 cache entries,
missed one and ran 71 macros. Shadow reported 916, 0 and 2 files compiled
for clean, unchanged and edited releases, respectively. For development the
counts were 1,189, 5 and 7. Even with zero files recompiled, a shadow-cljs
release still runs Closure optimization.

## JavaScript output

| Build | Compiler | JS files | Raw bytes | Gzip bytes |
| --- | --- | ---: | ---: | ---: |
| Release | light-cljs | 1 | 22,457,633 | 2,720,745 |
| Release | shadow-cljs | 10 | 32,917,452 | 3,564,422 |
| Development | light-cljs | 1 | 31,958,545 | 3,175,569 |
| Development | shadow-cljs | 1,220 | 34,376,230 | 4,497,709 |
| Standalone `app.render` | light-cljs | 1 | 12,500,107 | 1,299,229 |

Each size is the median across the three clean builds. Both releases kept
pseudo-names, which increase the size of the JavaScript. We counted each
emitted `.js` file once and compressed files separately at gzip level 9.
The totals exclude source maps, external npm packages, the shadow-cljs
external index and other assets. They cover all emitted modules, including
ones loaded on demand. An initial page load may use only a subset.

Node parsed every emitted module outside the timer. For each light-cljs mode,
the cache population, unchanged build and edited build produced identical
bytes. Comparing the uncached and cached files showed different generated
loop names and runtime identifiers. The files matched after renaming those
identifiers. Shadow also generated different local names across builds.
All reported sizes and hashes use the original files. We did not run the
frontend in a browser or test whether the two builds behave identically.

## Reproduction

We ran the [comparison runner](penpot-comparison.bb) on an unreserved Apple
M3 Ultra VM (24 CPUs, 32 GiB RAM, macOS 15.7.3). It runs one build at a time
through [penpot.bb](penpot.bb) and measures each with `/usr/bin/time -l`.
Rounds one and three started with light-cljs and ran release before development.
Round two reversed both orders. Each round ended with a separate uncached
`app.render` build on light-cljs.

- **light-cljs** at `797bbaa38` used Blood 0.0.26, LLVM profile-guided
  optimization (`--opt 3 --lto thin`), embedded BBP and the default one job.
  The [PGO build](../scripts/build_pgo.bb) trained on the generated 50k and
  200k projects, TodoMVC and HoneySQL.
  We used `--esm --stats --macro-memory-limit 4000000000` with `--optimize none`
  for development and `--optimize advanced --pseudo-names --elide-asserts`
  for release.
- **shadow-cljs 3.5.3** used `clojure -M:dev:shadow-cljs compile main` and
  `clojure -M:dev:shadow-cljs release main` with Penpot's JVM settings.
  Both releases used advanced optimization, pseudo-names and elided assertions.
  We prepared the Clojure classpath before timing.
- The machine used OpenJDK 25.0.2, Clojure CLI 1.12.7.1681, Babashka 1.13.230
  and Node 26.12.1.

The [individual samples](results/penpot-2026-12-28.edn) include load averages,
timings, peak RSS in bytes, cache counters, file counts, sizes and SHA-256
digests. Each light-cljs digest covers one file. Each shadow-cljs digest
covers the sorted relative paths, decimal lengths and bytes of all JavaScript
files, with NUL after each path and length. Temporary paths can affect output
sizes and hashes across runs.

To reproduce on macOS with an APFS temporary directory, use the upstream
[Penpot checkout](https://github.com/penpot/penpot/tree/10955f17e27943429a10e90360d0404e3f56e27c)
at `research/penpot` and the prepared local port at `research/penpot-light`.
Both are outside this repository's tracked files. The runner needs the
frontend's dependencies, including access to the Clojure dependency cache.
Run from the light-cljs repository root.

```sh
blood pkg fetch
work=$(mktemp -d)
bb scripts/build_pgo.bb --out "$work/light-cljs"
LIGHT_CLJS_BINARY="$work/light-cljs" bb benchmarks/penpot-comparison.bb "$work/results" 3
```

The runner writes one EDN map per build to `$work/results/samples.edn`.
It copies the upstream frontend and common code, then stages the port with
the [application benchmark helper](compare-bbp-apps.bb). Three shims replace
vendor sources in the temporary copy only, for `malli.generator`, `malli.sci`
and `me.flowthing.pp`. The sample file in this repository records fingerprints
of the port before and after staging. For each file in sorted relative-path
order, we hashed the path, NUL, file contents and NUL.

## Compiler compatibility

The previous compiler reported a dependency cycle when a `defmethod` body
expanded another macro while its method registration was pending. Commit
[`797bbaa38`](https://github.com/isaksky/light-cljs/commit/797bbaa38a32ed37f996154f5ef5235ac9a2392a)
defers that registration until its dependency is ready.
The comparison above uses that fix and one light-cljs job.

## Parallel builds

Penpot also exposed a separate bug in the parallel analyzer. In
`cognitect.transit` a worker analyzed `WithMetaHandler`, which uses
`t/tagged`, then `writer`, which uses `t/writer`. The worker switched to a
new program but kept the first program’s JavaScript global IDs. Reusing
an ID could index an empty table or silently select an unrelated global.
[`34a4470aa`](https://github.com/isaksky/light-cljs/commit/34a4470aa6539719757517a47df2e40f32b8f042)
clears the index when the worker finishes an isolated definition.

We repeated the clean builds on the same machine with one PGO binary
at `131dab6dd`. The [12 additional samples](results/penpot-jobs-2026-12-28.edn)
cover three rounds per mode and job count. Each round used the same
temporary source tree. We reversed job order in the second round.
Both job counts produced byte-identical JavaScript within each mode,
across all 922 namespaces.

| Build | Jobs | Wall (s) | User CPU (s) | Peak RSS (GB) |
| --- | ---: | ---: | ---: | ---: |
| Release | 1 | 10.59 (10.35–10.71) | 10.24 | 1.491 |
| Release | 8 | 11.72 (11.15–11.85) | 16.35 | 2.737 |
| Development | 1 | 9.65 (9.28–9.71) | 9.31 | 1.493 |
| Development | 8 | 10.83 (10.75–11.18) | 14.70 | 2.717 |

Eight jobs took longer in all six pairs. For releases, the median time to
prepare the application and emit JavaScript fell from 1.22 s to 0.50 s.
Analysis, including deferred definitions, rose from 9.19 s to 11.03 s.
We summed each pair of phase counters per build before taking the median.

In separate cache checks at eight jobs, the unchanged build reused all
922 namespaces. Appending the same comment as above caused one cache
miss. The edited output differed only in generated loop names and
runtime identifiers.

We also built the release with source maps at each job count from one
through eight and at 16. The JavaScript matched byte for byte. All
1,183,637 mappings agreed on generated and original positions. The
maps differed in name table order and in the name of one temporary
variable generated by `js-obj` in `app.main.ui.cursors`.

To repeat the [jobs benchmark](jobs.bb), use the PGO binary built from
the fixed revision and a fresh copy of the port.

```sh
mkdir "$work/port"
bb -e '(load-file "benchmarks/compare-bbp-apps.bb")
       (benchmarks.compare-bbp-apps/stage-penpot! (first *command-line-args*))' "$work/port"
PENPOT_PORT="$work/port" bb benchmarks/jobs.bb "$work/jobs" \
  --candidate "$work/light-cljs" --jobs 1,8 --rounds 3 --stats main-advanced main-none
```
