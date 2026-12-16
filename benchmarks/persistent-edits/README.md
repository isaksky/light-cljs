# Persistent collection edit benchmarks

Repeatable Node benchmarks for persistent collection edit chains (short and long)
against handwritten variadics, transients, and `shadow-cljs` (`light-cljs-1264`,
`collection-edit-fusion` group).

One portable ClojureScript source, `src/persistent_edits/main.cljs`, defines 46
cases across:
- **Array maps (`<= 8` entries):** 3-step and 6-step `assoc` chains, 6->10 key
  promotion, 3-key `dissoc`, mixed `assoc`/`dissoc`/`update` (rotating input
  and inline literal), single-use `let` chains, `cond->` (mixed, mostly-taken,
  and mostly-skipped), and repeated-key updates. Use `--cases amap-repeat-key`
  for the rotating input and four increments on a private literal alongside
  equivalent variadic and transient edits.
- **Persistent HAMTs (64 keys):** 3-pair and 8-pair `assoc`, 4-key `dissoc`,
  and mixed `assoc`/`dissoc`/`update`.
- **Nested maps:** sibling `assoc-in` paths on rotating inputs, an inline
  literal, a single-use `let` chain with intervening bindings, and conditional
  `cond->` `assoc-in` (mostly-taken and mostly-skipped). Use
  `--cases assoc-in-sibling-3` or `--cases assoc-in-cond-3`.
- **Persistent vectors:** 3-item (in-tail) and 8-item (crossing 32-element tail)
  `conj`, plus 4-index `assoc` across trie and tail.

A companion canary, `src/persistent_edits/no_edits.cljs`, contains no eligible
edit chains so runtime slicing overhead is tracked directly in raw, gzip, and
Brotli bytes.

For conditional edits, `amap-cond-4-chain` rotates through existing maps and
serves as a control. The mostly-taken and mostly-skipped cases construct a
fresh input per iteration. All guards pass on seven of eight iterations or
one of eight, respectively. The flat cases use a map literal with dynamic
values. The nested cases use `array-map` at every level so a skipped result
cannot expose a pooled ancestor to a later iteration.

## Commands

```sh
# Build release binary first
cargo build --locked --release --bin light-cljs

# Full head-to-head run (light-cljs vs shadow-cljs + separate instrumentation)
bb benchmarks/persistent-edits/run.bb --light target/release/light-cljs

# Compare a branch binary against the recorded baseline
bb benchmarks/persistent-edits/run.bb --light target/release/light-cljs \
  --baseline benchmarks/persistent-edits/baseline.edn

# Quick subset check (light-only, scaled iterations)
bb benchmarks/persistent-edits/run.bb --light target/release/light-cljs \
  --cases amap-assoc-3,hamt-assoc-8 --runs 3 --rounds 3 --scale 0.25 --skip-shadow

# Runner unit tests (no builds)
bb benchmarks/persistent-edits/test.bb
```

## Method

- **Observable results:** every case folds edited values and counts into a
  numeric checksum. `run.bb` fails if any run, compiler, or instrumentation pass
  disagrees on a checksum.
- **Separation of timing and instrumentation:** timed runs execute unmodified
  `:advanced` outputs (`run-light.mjs` / `out/shadow.js`) with zero hooks.
  Allocation bytes/op (`measure-alloc.mjs` under `node --expose-gc
  --max-semi-space-size=128`) and structural copy counts (`measure-copies.mjs`
  on a temporary copy of light-cljs `:profile`) run in separate Node processes
  using finite differences `(M(2K) - M(K)) / K` so outside-the-loop fixture setup
  cancels out.
- **Recorded baseline:** see [`baseline.md`](baseline.md) and [`baseline.edn`](baseline.edn).

## Repeated-key updates (light-cljs-1274)

On December 16, 2026, we compared release builds of `323eb2ad1` and
`486100ac1` on a virtual Apple M3 Ultra with 24 CPUs and 32 GiB of RAM,
macOS 15.7.3, Node 26.12.1 and shadow-cljs 3.5.3. Both compilers used
the same 46-case source. Build each with `cargo build --locked --release`,
save the binaries as `$BASE` and `$NEW`, then run from the newer checkout.

```sh
bb benchmarks/persistent-edits/run.bb --light "$BASE" --light-commit 323eb2ad1 \
  --cases amap-repeat-key --skip-shadow --out target/repeat-base
bb benchmarks/persistent-edits/run.bb --light "$NEW" --light-commit 486100ac1 \
  --cases amap-repeat-key --baseline target/repeat-base.edn --out target/repeat-fast
bb benchmarks/edit-analysis/run.bb --baseline-bin "$BASE" --light "$NEW" \
  --shapes repeated-keys,large-no-match --sizes 1024,2048,4096 --runs 5 --out target/edit-fast
```

Four increments on a private literal took 39.9 ns/op (37.8–42.4) versus
105.0 (103.5–106.6) before fusion. The handwritten variadic and transient
versions took 86.1 and 57.3 ns/op. The shadow-cljs chain took 113.1 ns/op.
All checksums matched across five runs of five rounds. The allocation proxy
fell from 640 to 128 B/op. The instrumented build counted one array map
and zero backing slices, down from five maps and four slices. Median startup
over nine processes was 59.0 ms for both builds.

The rotating input retained all four slices. Its initial result was 94.9 vs
87.3 ns/op, with higher host load on the second build. In nine further
rounds alternating the two bundles, the rotating case took 87.3 vs 87.8
ns/op and the private chain took 38.0 vs 104.2. The handwritten variadic
case took 80.7 vs 75.1 and the transient took 55.9 on both. To repeat,
save each build’s `out/light` under a different name, alternate those paths
in `PERSISTENT_EDITS_LIGHT_OUT` relative to this directory and run

```sh
node run-light.mjs time 7 5 amap-repeat-key-chain,amap-repeat-key-literal-chain,amap-repeat-key-literal-variadic,amap-repeat-key-literal-transient 1.0
```

The compile benchmark alternates binaries and checks cache reuse. None of
the 18 series showed a systematic regression. Its repeated-key fixture
starts from an unknown receiver, so we also measured 7,200 eligible functions
in a 50,401-line namespace. Generate that input with Babashka.

```sh
mkdir -p target/eligible
bb -e '(println "(ns eligible)")
       (doseq [i (range 7200)]
         (println (str "(defn f" i " [x]\n  (-> {:a x :b " i "}"
                       (apply str (repeat 4 "\n      (update :a inc)"))
                       "))\n(set! (.-f" i " js/globalThis) f" i ")")))' \
  > target/eligible/eligible.cljs
echo '(ns runner (:require [eligible])) (js/console.log 0)' > target/eligible/runner.cljs
"$NEW" compile --esm --entry runner --source-paths target/eligible --optimize advanced \
  --elide-asserts --stats --cache-dir target/new-cache > target/runner.js
```

Use separate caches for each binary. Prime each cache once, then alternate
order for five rounds. Each round runs cold (`--no-cache`), warm and after
changing only the number in `runner.cljs`. All warm builds reused output
and each incremental build had one cache miss.

| Median, base → candidate | Wall ms (IQR) | Preparation ms | Peak MiB |
| --- | ---: | ---: | ---: |
| Cold | 3239 (163) → 3089 (53) | 80.9 → 85.8 | 401.1 → 402.0 |
| Warm | 90.5 (3.2) → 89.2 (2.4) | 0 → 0 | 151.1 → 150.7 |
| Incremental | 231 (10) → 204 (13) | 65.8 → 65.0 | 171.5 → 173.8 |

Both compilers slowed down in the final round. Cold ranges overlapped
(3052–3618 vs 2959–4879 ms). Incremental builds were faster in all five
pairs. The first attempt peaked at 189 MiB incrementally and bypassed
observable `.call` lookups. Keeping a compiler local per intermediate
result at `0dc9395a6` raised the median to 197 MiB over seven rounds.
The final version keeps the original nested calls for analysis and emits
a loop that reads `.call` each time and writes one final value.

| Advanced output | gzip bytes, base → candidate | Brotli bytes, base → candidate |
| --- | ---: | ---: |
| Penpot port | 2,110,761 → 2,110,761 | 1,602,811 → 1,602,811 |
| Generated 200k | 872,475 → 872,509 | 607,283 → 606,796 |
| Eligible 50k | 95,688 → 78,411 | 46,305 → 33,017 |
| Persistent edits | 35,507 → 35,541 | 31,117 → 31,101 |
| No edits | 5,244 → 5,244 | 4,723 → 4,723 |
| Total | 3,119,675 → 3,102,466 | 2,292,239 → 2,278,448 |

For the first three rows, use `compile --esm --optimize advanced --elide-asserts
--no-cache --stats` and compress stdout with `gzip -9nc` and `brotli -q 11 -c`.
Use `--entry eligible --source-paths target/eligible` for the synthetic case.
For the other two add `--macro-memory-limit 4000000000` and one
`--source-paths` per root. Penpot uses `--entry app.main` and
`research/penpot-port/{src,vendor,compat}` with `--warnings` on both builds
because of undeclared Vars in vendored libraries. Its output was byte-identical.

Generate the other app with
`bb benchmarks/generated-project/generate.bb target/generated --seed 42 --lines 200k`.
Use roots `target/generated/src` and `target/generated/macros` and pass
`--entry workload.main --export default=workload.main/main`. The export keeps
the workload live. Both builds printed 530807 for arguments 1 and 1, matching
the generated oracle.

Across five alternating cold builds of this generated app, median wall time
was 5257 → 5478 ms (IQR 455 → 449 ms), preparation was 740 → 814 ms
(IQR 97 → 119 ms) and peak memory was 880 → 891 MiB. Both timing changes
were smaller than the respective interquartile ranges.

## Persistent HAMT assoc (light-cljs-1277)

On an Apple M3 Ultra VM (24 CPUs, 32 GiB, macOS 15.7.3), Node 26.12.1
(V8 14.6), compare `22b628907` with `448cc5915`. Build each with
`cargo build --locked --release --bin light-cljs`. Run the following
on both revisions. The December 16 rerun used `--skip-shadow` and
retained the earlier shadow measurements on the same fixture.

```sh
bb benchmarks/persistent-edits/run.bb --light target/release/light-cljs \
  --cases hamt-assoc --runs 5 --rounds 5 --startup-runs 9
```

For the tagged run replace `make-hamt-64` in the `make-rot4` calls with
`(fn [seed] (with-meta (make-hamt-64 seed) {:tag seed}))`. Median ns/op
on the tagged 64-key maps were as follows.

| Pairs | Base variadic | Batched | Chain | Transient | shadow variadic |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 533 | 450 | 538 | 206 | 279 |
| 8 | 1,392 | 1,096 | 1,355 | 426 | 678 |

The three-pair run used one map cell and four slices, down from three
cells and six slices. Eight pairs used one cell and eight slices, down
from eight cells and sixteen slices. The allocation proxy fell from
3,504 to 2,576 and from 9,689 to 6,634 bytes/op. Startup medians were
63.1 and 59.4 ms with overlapping ranges. Untagged variadics took
224 and 557 ns on the base, 228 and 557 ns on the branch.

For a separate full-runtime probe, evaluate each revision's
`src/js_runtime.js` in Node. Build maps with 12, 64, 1,024 and 4,096
keyword keys starting at `:k0`. Use fixed-arity calls on the same input,
varying integer values. Update the first keys, insert absent keys, or
choose keys sharing the low five hash bits of `:k0`. Use a fresh Node
process for each metadata mode, alternating revisions for three warmups
and seven samples of 25,000 calls per case. Repeat with arities reversed.
The table shows the median percentage change in time across the twelve
cases in each order. Negative values mean less time.

| Input | 1 pair | 2 pairs | 3 pairs | 4 pairs | 8 pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tagged, ascending | −2.3 | +3.3 | −2.6 | −6.1 | −12.0 |
| Tagged, descending | +4.8 | +5.2 | −5.1 | −7.8 | −14.4 |
| Plain, ascending | −1.3 | −1.8 | +3.1 | +0.9 | +0.4 |
| Plain, descending | +0.5 | −1.4 | +3.1 | +1.6 | +0.2 |
| Plain after metadata write, ascending | +1.6 | −2.3 | +3.5 | +2.2 | −0.6 |
| Plain after metadata write, descending | +0.7 | −1.1 | +3.0 | +1.6 | −0.5 |

On `8fd645487` tagged single edits cost 6–9% more, and plain batches
after an unrelated metadata write cost 14–21% more. The new path keeps
single edits separate and checks the input cell for metadata without
invoking a Proxy trap. It pays for a private field per hash map. One
and two pairs stay on ordinary dispatch. For longer tagged batches,
the guard checks inherited `.call` once for both protocol slots after
each potentially observable edit.

### Size and build time

Measure `:advanced` output with `gzip -9cn` and `brotli -q 11 -c`.
Generate the two projects with `bb benchmarks/generated-project/generate.bb
DIR --seed 42 --lines SIZE`, then run `light-cljs release bench --no-cache
--jobs 1 --stats` and `node run-light.mjs 42 3` in each. The checksums
were 183853 and 484264 for both revisions. For Penpot use `light-cljs
compile --esm --entry app.main --source-paths PORT/src --source-paths
PORT/vendor --source-paths PORT/compat --macro-memory-limit 4000000000
--optimize advanced --elide-asserts --jobs 1 --no-cache --stats`
with `PORT` set to the Penpot port directory.

| Project | Base gzip | Gzip change | Base Brotli | Brotli change |
| --- | ---: | ---: | ---: | ---: |
| No edits | 5,244 | 0 | 4,723 | 0 |
| 50k | 264,312 | +892 | 197,693 | +666 |
| 200k | 872,475 | +806 | 607,283 | +930 |
| Penpot | 2,110,764 | +743 | 1,603,467 | +891 |

Across six cold 200k builds per revision (ABBAAB, then BAABBA), median
wall time went from 6,624 to 6,467 ms, preparation from 899 to 900 ms
and peak RSS from 928 to 933 MB (`/usr/bin/time -l`). Wall times ranged
from 5,701 to 8,313 ms on the base and 5,752 to 7,049 ms on the branch.
The overlapping ranges make the wall-time difference inconclusive.

```sh
bb benchmarks/edit-analysis/run.bb --baseline-bin target/bin-a/light-cljs \
  --light target/bin-b/light-cljs --shapes nested-calls,large-no-match \
  --sizes 2048,4096,8192 --runs 5 --jobs 1 --out target/equal
```

The harness found no systematic regression across the 18 cold, warm
and incremental series. At 8,192, cold wall time changed by −0.5% for
nested calls and −0.7% for the no-match case. Incremental wall time
changed by +2.3% and −0.4%, and incremental peak RSS by −0.1% and
+0.5%. These changes were within the noise band. No compiler pass
was added.
