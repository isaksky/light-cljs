# Benchmarks

## Primary Comparison Suites

### 1. Real-world open-source apps (`oss-apps/`)
Head-to-head compile, size, and steady-state runtime comparison of **Athens Research**, **Logseq**, and **Calva** against `shadow-cljs 3.5.15`, staged offline from pinned commits with matched single-bundle release configs, no release source maps, external JS, real production-code leaf edits, Node JS syntax/module parsing, Calva's runnable 509-test `:node-test` suite, and 15 checksum-verified steady-state Node workloads (`runtime.bb`). See [benchmarks/oss-apps/README.md](oss-apps/README.md).

```sh
bb benchmarks/oss-apps/compare.bb stage --cache target/oss-apps-work/suite-cache --work target/oss-apps-work/smoke --fetch
bb benchmarks/oss-apps/compare.bb check --work target/oss-apps-work/smoke --light target/light-cljs
bb benchmarks/oss-apps/compare.bb run athens logseq calva \
  --work target/oss-apps-work/smoke --light target/light-cljs --out target/oss-apps-work/results \
  --runs 3 --jobs 1 --warm-jvm 2 --stats --verify-tests
bb benchmarks/oss-apps/runtime.bb check --work target/oss-apps-work/smoke --light target/light-cljs --scale 0.1
bb benchmarks/oss-apps/runtime.bb run athens logseq calva \
  --work target/oss-apps-work/smoke --light target/light-cljs --out target/oss-apps-work/runtime-results
```

Pass `--jobs N` to match concurrency across both compilers (`--jobs N` on `light-cljs`, `-J-XX:ActiveProcessorCount=N` on `shadow-cljs`).

### 2. Synthetic 50k & 200k three-way comparison (`three-way-comparison.md`, `generated-project/`)
Reproducible seeded applications ([generated-project/README.md](generated-project/README.md)) comparing `light-cljs`, `shadow-cljs`, and Clojurific across clean builds, cached rebuilds, peak memory, dead-code elimination (`check-waste.bb --strict`), bundle size, startup, and Node steady-state runtime. See [three-way-comparison.md](three-way-comparison.md) and [results/three-way-2026-12-28.edn](results/three-way-2026-12-28.edn).

`generated-project/generate.bb` also generates the training workload for `scripts/build_pgo.bb` (alongside `benchmarks/fixtures/bbp-libraries/`) and supports repeated watch-stream stress tests (`--preset watch-chaos --watch-steps N`).

### 3. Watch edit-to-reload loop (`watch-vs-shadow.bb`)
Times `light-cljs watch` against `shadow-cljs watch` across repeated real edits (warm-up + N saves of leaf, utility, and macro files) in headless Chromium: from file save to output written, reload message received (SSE / WebSocket), and new code running in the page, with sampled process-tree CPU and peak RSS. See [watch-vs-shadow.md](watch-vs-shadow.md).

```sh
bb benchmarks/watch-vs-shadow.bb prepare re-frame-200k
bb benchmarks/watch-vs-shadow.bb run re-frame-200k --tools shadow,light --edits 5 --raw /tmp/watch.edn --light target/light-cljs
bb benchmarks/watch-vs-shadow.bb report /tmp/watch.edn
```

---

## Runtime Micro-Benchmarks & Specialized Guards

- **Unified runtime micro-benchmarks ([runtime-micro.bb](runtime-micro.bb), [runtime-micro/README.md](runtime-micro/README.md)):** Single Babashka runner with paired sampling, independent manifest/ceilings, focused rechecks, and mock unit tests (`bb benchmarks/runtime-micro/test.bb`) unifying:
  - `core-ops` ([core-ops/](core-ops/)) — 80 core runtime operations (`light-cljs` vs `shadow-cljs` in Node)
  - `extend-ops` ([gap-bench/extend-ops/](gap-bench/extend-ops/)) — 16 `extend-type`-active micro-ops
  - `persistent-edits` ([persistent-edits/](persistent-edits/)) — 68 persistent collection edit-chain / variadic / transient cases + optional V8 allocation & copy-count instrumentation
- **Unified gap scorecard ([gap-bench/README.md](gap-bench/README.md)):** Cross-axis scorecard combining compile, watch, size, startup, and runtime ops (`bb benchmarks/gap-bench/run.bb`, tests: `bb benchmarks/gap-bench/test.bb`).
- **Collection-edit compile-time scaling ([edit-analysis/README.md](edit-analysis/README.md)):** Doubling-size fixtures guarding `collection-edit-fusion` against super-linear compile time (`bb benchmarks/edit-analysis/run.bb`, tests: `bb benchmarks/edit-analysis/test.bb`).
- **Standard library cost:** [cljs-pprint/](cljs-pprint/) ([cljs-pprint.md](cljs-pprint.md)) and [standard-namespaces/](standard-namespaces/) ([standard-namespaces.md](standard-namespaces.md)) measure compile, cache, bundle size, and Node load cost of bundled libraries.
- **Historical runtime studies (archived for reference links):** [runtime-vs-shadow.md](runtime-vs-shadow.md), [bplus-tree/](bplus-tree/), [sorted-map-comparison/](sorted-map-comparison/), and [sorted-set-comparison/](sorted-set-comparison/).
