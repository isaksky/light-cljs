# Persistent collection edit benchmarks

Repeatable Node benchmarks for persistent collection edit chains (short and long)
against handwritten variadics, transients, and `shadow-cljs` (`light-cljs-1264`,
`collection-edit-fusion` group).

One portable ClojureScript source, `src/persistent_edits/main.cljs`, defines 68
cases across:
- **Array maps (`<= 8` entries):** 3-step and 6-step `assoc` chains, 6->10 key
  promotion, 3-key `dissoc`, mixed `assoc`/`dissoc`/`update` (rotating input
  and inline literal), single-use `let` chains, `cond->` (mixed, mostly-taken,
  and mostly-skipped), and repeated-key updates. Use `--cases amap-repeat-key`
  for the rotating input and four increments on a private literal alongside
  equivalent variadic and transient edits. Use `--cases amap-scalar` for
  one to eight numeric edits and the five-pair chain, transient, metadata
  and string controls. Use `--cases amap-remove` for one to six numeric
  removals, misses, metadata, strings, a chain and transients.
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
blood build light_cljs.cli.main -o target/light-cljs

# Full head-to-head run (light-cljs vs shadow-cljs + separate instrumentation)
bb benchmarks/persistent-edits/run.bb --light target/light-cljs

# Compare a branch binary against the recorded baseline
bb benchmarks/persistent-edits/run.bb --light target/light-cljs \
  --baseline benchmarks/persistent-edits/baseline.edn

# Quick subset check (light-only, scaled iterations)
bb benchmarks/persistent-edits/run.bb --light target/light-cljs \
  --cases amap-assoc-3,hamt-assoc-8 --runs 3 --rounds 3 --scale 0.25 --skip-shadow

# Unified runtime micro-benchmark entrypoint (core-ops, extend-ops, persistent-edits)
bb benchmarks/runtime-micro.bb full --suite persistent-edits --instrument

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
the same 46-case source. Build each with `blood build -o target/light-cljs`,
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
(V8 14.6), compare `671a18633` with `11f10676f`. Build each with
`blood build -o target/light-cljs`. Run the following
on both revisions. Run shadow-cljs 3.5.3 alongside the base and use
`--skip-shadow` on the candidate. Limit Java to three CPUs with
`JAVA_TOOL_OPTIONS=-XX:ActiveProcessorCount=3`.

```sh
bb benchmarks/persistent-edits/run.bb --light target/light-cljs \
  --cases hamt-assoc --runs 5 --rounds 5 --startup-runs 9
```

For the tagged run replace `make-hamt-64` in the `make-rot4` calls with
`(fn [seed] (with-meta (make-hamt-64 seed) {:tag seed}))`. Median ns/op
on the tagged 64-key maps were as follows.

| Pairs | Base variadic | Batched | Chain | Transient | shadow variadic |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 555 | 442 | 562 | 214 | 301 |
| 8 | 1,418 | 1,021 | 1,386 | 446 | 700 |

The three-pair run used one map cell and four slices, down from three
cells and six slices. Eight pairs used one cell and eight slices, down
from eight cells and sixteen slices. The allocation proxy fell from
3,490 to 2,387 and from 10,074 to 5,841 bytes/op. The five process
medians ranged from 531–573 to 426–534 ns for three pairs and from
1,410–1,474 to 989–1,071 ns for eight. Startup medians were 72.8 and
62.8 ms. The base had a 166 ms outlier.

With the unchanged fixture, the initial five-run comparison showed an
11% slowdown on plain three-pair variadics. To reduce run-order effects,
alternate revisions for eleven rounds of `node run-light.mjs time 7 5
hamt-assoc-3-chain,hamt-assoc-3-variadic,hamt-assoc-8-chain,hamt-assoc-8-variadic,hamt-mixed-chain 1`,
reversing the order each round. Plain three- and eight-pair variadics
still paid about 3% for dispatch (231 to 238 and 542 to 558 ns). The
corresponding single-pair chains went from 257 to 249 and 574 to 569 ns.
The mixed edit chain went from 273 to 275 ns. All checksums agreed.

For a separate full-runtime probe, evaluate each revision's
`runtime/js_runtime.js` in Node. Build maps with 12, 64, 1,024 and 4,096
keyword keys starting at `:k0`. Use fixed-arity calls on the same input,
varying integer values. Update the first keys, insert absent keys, or
choose keys sharing the low five hash bits of `:k0`. Use a fresh Node
process for each metadata mode, alternating revisions for three warmups
and seven samples of 20,000 calls per case. For mixed calls alternate
tagged and plain inputs at the same site. Repeat with arities reversed.
The table shows the median percentage change in time across the twelve
cases in each order. Negative values mean less time.

| Input | 1 pair | 2 pairs | 3 pairs | 4 pairs | 8 pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tagged, ascending | −2.5 | −3.2 | −5.6 | −8.1 | −13.5 |
| Tagged, descending | +1.6 | +2.8 | −10.6 | −13.6 | −22.0 |
| Plain, ascending | −2.8 | −3.6 | −1.3 | −1.0 | −2.4 |
| Plain, descending | −0.7 | −5.7 | −0.9 | −2.8 | −1.6 |
| Mixed, ascending | −3.9 | −3.2 | +1.7 | +1.8 | −3.3 |
| Mixed, descending | +5.3 | +4.3 | −2.0 | −2.7 | −6.8 |

The speedup held in both orders for tagged batches of at least three
pairs. Single and two-pair results varied with run order, as did mixed
three- and four-pair results. One and two pairs stay on ordinary dispatch.
A private field per hash map lets the longer calls reject untagged inputs
without triggering Proxy traps. The guard checks the original cell
prototype by identity before inspecting it and respects custom `.call`
properties on the protocol methods.

### Size and build time

Measure `:advanced` output with `gzip -9cn` and `brotli -q 11 -c`.
Generate the two projects with `bb benchmarks/generated-project/generate.bb
DIR --seed 42 --lines SIZE`, then run `light-cljs release bench --no-cache
--jobs 1 --stats` and `node run-light.mjs 42 3` in each. The checksums
were 183853 and 484264 for both revisions. For Penpot use `light-cljs
compile --warnings --esm --entry app.main --source-paths PORT/src --source-paths
PORT/vendor --source-paths PORT/compat --macro-memory-limit 4000000000
--optimize advanced --elide-asserts --jobs 1 --no-cache --stats`
with `PORT` set to `research/penpot-port`. Both builds need `--warnings`
for the vendored libraries.

| Project | Base gzip | Gzip change | Base Brotli | Brotli change |
| --- | ---: | ---: | ---: | ---: |
| No edits | 5,362 | 0 | 4,831 | 0 |
| 50k | 265,019 | +881 | 198,082 | +799 |
| 200k | 873,097 | +809 | 607,709 | +1,112 |
| Penpot | 2,111,949 | +862 | 1,603,765 | +2,210 |
| Three large apps | 3,250,065 | +2,552 | 2,409,556 | +4,121 |

The combined increase was 0.08% gzip and 0.17% Brotli. The plain
persistent-edits fixture grew by 825 and 753 bytes respectively.
Of 63 size fixtures, 45 advanced slices stayed the same size. The
readable runtime grew by 6,077 bytes.

Across four more cold 200k builds per revision (ABBA twice), median
wall time went from 5,969 to 6,127 ms, preparation from 766 to 784 ms
and peak RSS from 939 to 936 MB (`--stats`). Wall times ranged
from 5,846 to 7,206 ms on the base and 6,012 to 6,153 ms on the branch.
All eight outputs matched their respective first builds byte for byte.

```sh
bb benchmarks/edit-analysis/run.bb --baseline-bin target/bin-a/light-cljs \
  --light target/bin-b/light-cljs --shapes nested-calls,large-no-match \
  --sizes 2048,4096,8192 --runs 5 --jobs 1 --out target/equal
```

The harness found no systematic regression across the 18 cold, warm
and incremental series. At 8,192, cold wall time changed by −0.5% for
both shapes. Incremental wall time changed by +0.6% for nested calls and
+3.9% for the no-match case, and incremental peak RSS by −0.1% and +0.4%.
One noisy warm no-match result (+14.7%) prompted a repeat with
`--shapes large-no-match --sizes 4096,8192 --scenarios warm --runs 15`.
Warm times changed by −1.4% and −0.7% in that run. No compiler pass
was added.

## Variadic vector appends (light-cljs-1268)

On December 16, 2026, we compared `f3d5e437b` with `470591d50` on an
Apple M3 Ultra (Virtual), macOS 15.7.3, Node 26.12.1. Build with
`blood build -o target/light-cljs`. Both revisions ran the same expanded
fixture. The runtime assumes standard JavaScript built-ins and checks
for overrides on application objects, including the method's own
`.call`. It no longer examines the source text of built-ins at startup.

### Where batching pays

To find the crossover, temporarily lower the guard to two items in
`runtime/js_runtime.js`. Evaluate each runtime in Node without the three
`hostExt.p0 = hostExt.p1 = -1` initializers, as in the sliced test.
Use fixed-arity calls on four rotating vectors, append consecutive
integers starting at the loop index and sum the result counts and last
items. Alternate revisions for four warmups and seven samples of 25,000
calls, then repeat with arities in reverse order.

On ten-item vectors, forcing two appends through the guard cost 88–94 ns
versus 57–59 ns on the base. Three cost 89–95 versus 73–74 ns. Five
already helped at that length, but on empty vectors five lost and six
only broke even (88–90 versus 90–91 ns). Seven won in both orders even
from empty (89–92 versus 102–109 ns). The release cutoff is seven.

### Compiled results

In a temporary copy of this fixture, repeat `b-vec-conj-3-variadic` for
1, 2, 6, 7, 9, 12, 16 and 22 items on the same ten-item vectors. Use
100,000 iterations for each new case. Repeat seven with a chain,
transients, and separate variadics on lengths 0, 25, 28 and 32. Mixed
cases rotate lengths 1, 10, 16 and 29. Keep the original three-item
and eight-item cases unchanged. Run `BIN release bench --jobs 1`,
`BIN release profile --jobs 1` and `clojure -M:shadow release bench`.
Use the wrappers and allocation commands above with seed 7, five
rounds, scale 1 and just the vector append cases. Alternate the order
of the two light-cljs builds for seven processes each. Run three
shadow-cljs 3.5.3 processes. All checksums agreed.

Median ns/op and process ranges for the light-cljs builds follow.
The last column gives the shadow-cljs median.

| Items and input | Base | Batch | shadow-cljs |
| --- | ---: | ---: | ---: |
| 1 | 31.9 (30–33) | 31.6 (30–32) | 29.4 |
| 2 | 63.5 (63–65) | 62.9 (58–64) | 77.0 |
| 3 | 59.2 (56–61) | 61.3 (58–63) | 243.9 |
| 6 | 144.7 (139–150) | 142.9 (138–146) | 443.3 |
| 7 | 152.1 (150–155) | 94.3 (89–96) | 537.2 |
| 7, chain | 154.8 (149–165) | 162.3 (157–171) | 433.2 |
| 7, transient | 67.7 (62–69) | 74.4 (70–80) | 279.8 |
| 7, empty | 95.2 (93–96) | 84.6 (80–87) | 377.7 |
| 7, exact fill | 226.0 (220–231) | 104.9 (101–108) | 688.6 |
| 7, overflow | 236.5 (231–250) | 268.3 (252–271) | 536.2 |
| 7, full | 161.5 (150–172) | 170.9 (166–176) | 389.9 |
| 7, mixed | 161.2 (154–165) | 144.6 (138–149) | 500.5 |
| 8, overflow | 243.1 (241–259) | 263.9 (259–272) | 568.9 |
| 16 | 397.0 (392–428) | 110.5 (107–121) | 1,153.2 |
| 16, mixed | 365.1 (356–370) | 178.0 (172–180) | 1,075.9 |
| 22 | 603.4 (598–611) | 123.2 (117–124) | 1,666.6 |

Run order mattered. In seven alternating repeats of `node run-light.mjs
time 7 7 vec-conj-7-overflow,vec-conj-8-variadic,vec-conj-7-full,vec-conj-7-variadic 1`,
overflow changed from 260 to 265 ns and 271 to 266 ns. Both still
take one step per item. Full tails took 170 ns on both builds. Repeating
with just 1, 2, 3 and the 7-item chain, transient and mixed controls
gave 31 to 30, 51 to 55, 63 to 68, 163 to 164, 68 to 65 and 171 to
134 ns respectively. Short variadics can pay a few ns for the arity check.

At seven items, `measure-copies.mjs` counted one vector cell per hit,
seven on overflow and 2.5 on mixed inputs. `measure-alloc.mjs` estimated
1,624 to 560 B/op on hits, 2,353 to 2,465 on overflow and 2,386 to
980 on mixed inputs. Nine fresh processes per build measured startup
at 61.8 (59–69) and 61.4 (58–64) ms.

### Vector bundle sizes and build time

Use the [HAMT comparison](#size-and-build-time) commands above for
generated projects and Penpot, including `--jobs 1 --no-cache --stats`.
Generated checksums again matched 183853 and 484264. The no-edits
bundle was byte-identical. Of 63 advanced fixtures, 43 stayed the same
size, one shrank and 19 grew. No new compiler pass runs.

| Project | Base gzip | Change | Base Brotli | Change |
| --- | ---: | ---: | ---: | ---: |
| No edits | 5,333 | 0 | 4,831 | 0 |
| 50k | 265,900 | +461 | 198,881 | +377 |
| 200k | 873,906 | +444 | 608,821 | −66 |
| Penpot | 2,112,811 | +474 | 1,605,975 | −373 |
| Three large apps | 3,252,617 | +1,379 | 2,413,677 | −62 |

Four more cold 200k builds per revision (ABBA twice) gave median
wall times of 5,711 (5,574–5,896) and 5,656 (5,575–5,685) ms. Median
preparation took 777 and 740 ms and peak RSS was 929 and 918 MB.
Every repeat reproduced the corresponding bundle byte for byte.

`bb benchmarks/edit-analysis/run.bb --baseline-bin BASE --light BIN
--shapes large-no-match --sizes 2048,4096,8192 --runs 5 --jobs 1 --out PREFIX`
found no systematic regression. Across doubled sizes, preparation took
at most 2.03 times as long. At 8,192, cold, warm and incremental wall
times were 443, 25 and 285 ms (IQR 0.3, 1.1 and 3.5 ms), changes of
+0.9%, +0.8% and −1.4%. Peak RSS changed by at most 0.2% at that size.

## Vector appends with IMeta active (light-cljs-1293)

On December 16, 2026 we compared `445cb6878` and `420a03c73` on a
virtual Apple M3 Ultra (24 CPUs, 32 GiB), macOS 15.7.3, Node 26.12.1.
Build both with `blood build -o target/light-cljs`. In a temporary copy
of this fixture, define `(def active-meta (with-meta [] js/undefined))`
and read its count in `main` before running the benchmarks. This enables
metadata dispatch without changing the vectors in the loop. Use `[]`
instead for the control. Repeat `b-vec-conj-3-variadic` for the item counts
and starting lengths below at 100,000 iterations, appending consecutive
integers from `i`. Set the starting length for all three eight-item cases
to ten.

Run `BIN release bench --jobs 1`, `BIN release profile --jobs 1` and
`clojure -M:shadow release bench` (shadow-cljs 3.5.3). Alternate the
two light-cljs bundles over seven processes each with
`node run-light.mjs time 7 5 CASES 1` and run three processes with
`node out/shadow.js time 7 5 CASES 1`. Select just the cases below.
All checksums agreed. Times are medians in ns/op, with process ranges
for the two light-cljs releases. The hash map control exercises the
other user of the shared guard.

| Appends and input length | Base | IMeta batching | shadow-cljs |
| --- | ---: | ---: | ---: |
| 3 to 10 | 66 (64–67) | 74 (73–77) | 76 |
| 7 to 0 | 92 (91–96) | 95 (93–97) | 127 |
| 7 to 10 | 139 (136–143) | 105 (102–110) | 181 |
| 7 to 25 | 232 (227–239) | 119 (112–124) | 269 |
| 7 to 28 | 265 (250–269) | 265 (259–271) | 266 |
| 7 to 32 | 172 (166–177) | 165 (160–178) | 178 |
| 8 to 10 | 188 (181–192) | 104 (100–108) | 205 |
| 8 to 10, chain | 178 (173–179) | 180 (174–185) | 180 |
| 8 to 10, transient | 69 (67–72) | 69 (65–73) | 297 |
| 16 to 10 | 419 (406–428) | 117 (115–124) | 454 |
| 22 to 10 | 624 (621–632) | 133 (128–136) | 684 |
| HAMT, 8 pairs | 651 (641–674) | 664 (643–677) | 787 |

`measure-copies.mjs` counted one cell per fitting variadic call at
seven or more items, down from one per item. Both overflow cases
still built seven cells. The allocation tests also counted one tail
per hit. Median startup over eleven alternating runs of
`node run-light.mjs startup` went from 60 ms (59–63) to 61 ms (59–63).

Run order influenced short calls. In nine alternating repeats with
seven rounds, running just `vec-conj-3-variadic` gave 81 vs 80 ns.
Running only the empty and length-28 seven-item cases together gave
120 vs 107 ns and 273 vs 278 ns. With IMeta off, seven appends to
length ten took 105 vs 99 ns in the full vector run. Overflow at
length 28 cost more with IMeta off in both orders (266 vs 281 ns
in the vector run, 267 vs 279 ns in the repeat). The seven-item
cutoff keeps the copy savings and gains on fitting nonempty tails.

### Compressed size and compile time

Repeat the [HAMT size comparison](#size-and-build-time) with
`--no-cache --jobs 1 --stats`. Both generated checksums matched
(183853 and 484264). The no-edits bundle was byte-identical, and all
existing size ceilings held. The vector and hash map paths now share
the method and metadata checks. Both ordinary and fallback `conj`
use the same loop for remaining items.

| Project | Base gzip | Change | Base Brotli | Change |
| --- | ---: | ---: | ---: | ---: |
| No edits | 5,333 | 0 | 4,831 | 0 |
| 50k | 266,361 | −5 | 199,258 | +34 |
| 200k | 874,350 | −11 | 608,755 | −220 |
| Penpot | 2,113,285 | −4 | 1,605,602 | +12 |
| Three large apps | 3,253,996 | −20 | 2,413,615 | −174 |

Four more cold 200k builds per revision (ABBA twice) took a median
5,671 ms (5,617–5,699) vs 5,631 ms (5,597–5,669). Preparation took
743 vs 753 ms and peak RSS was 936 vs 930 MB. Every repeat reproduced
its revision's bundle byte for byte.

`bb benchmarks/edit-analysis/run.bb --baseline-bin BASE --light BIN
--shapes large-no-match --sizes 2048,4096,8192 --runs 5 --jobs 1 --out target/scale`
found no systematic regression. At 8,192, cold, warm and incremental
wall times were 439, 26 and 288 ms (IQR 3.1, 0.2 and 3.4 ms), changes
of −1.1%, −3.3% and +0.1%. Peak RSS changed by at most 0.3% there.
No compiler pass changed. The 14 `blood test --all-reaching`
tests passed, including doubled inputs with late failures.

## Binary vector dispatch (light-cljs-1294)

On December 16, 2026 we compared `c72e348b3` and `2a6371c8e` on the
same virtual M3 Ultra (24 CPUs, 32 GiB, macOS 15.7.3, Node 26.12.1).
Build with `blood build -o target/light-cljs` and repeat the
[HAMT size comparison](#size-and-build-time). Both generated projects
returned the expected checksums, 183853 and 484264. Penpot and the
no-edits canary were byte-identical across revisions.

| Project | Base gzip | Change | Base Brotli | Change |
| --- | ---: | ---: | ---: | ---: |
| 50k | 266,356 | +5 | 199,292 | +3 |
| 200k | 874,339 | +16 | 608,535 | +154 |
| Penpot | 2,113,281 | 0 | 1,605,614 | 0 |
| Three large apps | 3,253,976 | +21 | 2,413,441 | +157 |

Each generated bundle grew by 15 uncompressed bytes for the shared
`conjSite` method lookup and `.call`. Since the pre-HAMT baseline
`671a18633`, the three apps grew by 3,932 bytes gzip (0.12%) and
4,042 bytes Brotli (0.17%). The binary-only slice still drops batching.

Run the unmodified fixture with `BIN release bench --jobs 1` and
`node run-light.mjs time 7 5 CASES 1` for the six `vec-conj-` cases.
Alternate five processes per revision, plus three runs with
`node out/shadow.js` (shadow-cljs 3.5.3). Median ns/op follow.
All checksums matched. `measure-copies.mjs` on the profile builds
gave identical counts, including three and eight cells per chain.
Median startup was 61 ms on both builds (58–61 ms, eleven alternating
runs of `node run-light.mjs startup` each).

| Appends | Base | With method.call | shadow-cljs |
| --- | ---: | ---: | ---: |
| 3, chain | 81 | 82 | 87 |
| 3, variadic | 69 | 69 | 91 |
| 3, transient | 58 | 57 | 124 |
| 8, chain | 276 | 292 | 248 |
| 8, variadic | 293 | 295 | 568 |
| 8, transient | 130 | 136 | 157 |

The eight-append chain pays for the observable lookup on each call.
Repeating just `vec-conj-8-chain` with seven rounds and seven processes
per revision gave 280 ns (278–285) and 294 ns (286–299), about 5% slower.

Four more cold 200k builds per revision (ABBA twice) reproduced each
bundle byte for byte. Median wall time was 5,625 ms (5,586–5,687) and
5,639 ms (5,608–5,668), preparation 743 and 741 ms, peak RSS 929 and
924 MB. No compiler pass changed. Repeating the IMeta section's
`large-no-match` command found no systematic regression across nine
series. At 8,192, cold, warm and incremental medians were 447, 26 and
286 ms (IQR 5.3, 1.2 and 1.7 ms), changes of +0.3%, +3.1% and +0.2%.
All 14 work-count tests passed, including doubled rejected inputs.

## Variadic array-map assoc (light-cljs-1266)

Compare `9e638e032` with the insertion fix (rebased as `8565427df`)
on the same virtual Apple M3 Ultra
(24 CPUs, 32 GiB, macOS 15.7.3, Node 26.12.1, V8 14.6, babashka 1.13.230).
Build each with `blood build -o target/light-cljs`.
Save the binaries as `$BASE` and `$NEW` and use the newer 57-case fixture
for both runs.

```sh
cases=amap-scalar,amap-assoc-3,amap-assoc-6,amap-promote-4-variadic
JAVA_TOOL_OPTIONS=-XX:ActiveProcessorCount=3 bb benchmarks/persistent-edits/run.bb \
  --light "$BASE" --light-commit 9e638e032 --cases "$cases" --runs 3 --rounds 5 \
  --startup-runs 7 --out target/before
cp -R benchmarks/persistent-edits/out/light benchmarks/persistent-edits/out/light-before
bb benchmarks/persistent-edits/run.bb --light "$NEW" --light-commit 8565427df \
  --cases "$cases" --runs 3 --rounds 5 --startup-runs 7 --skip-shadow \
  --baseline target/before.edn --out target/after
```

### Choosing the cutoff

For the initial cutoff probe at `f89083392`, change `arity >= 10` to
`arity >= 4` in the array-map branch of `assocOf`. Evaluate each runtime source in Node,
both as written and with the lines starting `hostExt.p0 = hostExt.p1 = -1;`
removed to model sliced programs without host extensions. Use a separate
process per runtime, key type and arity order. Rotate through four
two-entry maps, overwrite their first keys, then insert successive keys
up to eight. Call `assoc` at fixed arities with value `i + j` for iteration
`i` and pair `j`, and sum the last edited value. Alternate revisions for
three rounds of four warmups and seven samples of 50,000 calls each.

Each cell below is the median change in ns/op across processes, in
ascending / descending arity order. Negative numbers mean less time.

| Pairs | Numeric, full | Numeric, extensions off | String, full | String, extensions off |
| --- | ---: | ---: | ---: | ---: |
| 2 | +121% / +155% | +125% / +52% | +96% / +144% | +117% / +52% |
| 3 | +58% / +46% | +25% / +32% | +52% / +42% | +27% / +26% |
| 4 | +12% / +1% | −12% / −6% | +9% / +2% | −5% / −7% |
| 5 | −12% / −19% | −29% / −26% | −9% / −13% | −20% / −21% |
| 6 | −28% / −32% | −40% / −38% | −19% / −23% | −28% / −29% |
| 8 | −44% / −53% | −57% / −54% | −31% / −36% | −39% / −36% |

Five pairs was the first consistent win. Only the first key can require
user equality. Later non-scalar keys and the ninth distinct insertion
resume ordinary dispatch. An initial guard passed four keys to an
eligibility method, adding 5.7% to six-keyword calls in a mixed run.
The final guard stops at the first ineligible key.

After optimizing single insertions, repeat the mixed run below with just
the arity threshold in the emitted bundle changed from 10 to 8 or 12.
Over five alternating processes each, batching four pairs cost 94.5 ns
against 80.1 ns for ordinary edits. At five pairs it took 97.9 vs 107.5 ns,
and 143.1 vs 171.5 ns with string keys. Keep the cutoff at five.

### Release timings and allocations

For the light-cljs timings below, alternate `PERSISTENT_EDITS_LIGHT_OUT`
between `out/light-before` and `out/light` from this directory, reversing
order every other round. Run `node run-light.mjs time 7 7 CASES 1` in
nine fresh processes per revision with the exact case names in the table,
comma-separated and prefixed with `amap-`. Report median ns/op (min–max).
The shadow-cljs 3.5.3 column uses the three runs above. Keep the variadic
warmup in the same process as the five-call chain.

```sh
cases=amap-assoc-3-chain,amap-assoc-3-variadic,amap-assoc-6-variadic
cases=$cases,amap-scalar-1,amap-scalar-2,amap-scalar-3,amap-scalar-4,amap-scalar-5
cases=$cases,amap-scalar-6,amap-scalar-8,amap-scalar-5-chain,amap-scalar-5-transient
cases=$cases,amap-scalar-5-tagged,amap-scalar-5-string,amap-promote-4-variadic
PERSISTENT_EDITS_LIGHT_OUT="$dir" node run-light.mjs time 7 7 "$cases" 1
```

| Case | Base | Batch | Change | shadow-cljs |
| --- | ---: | ---: | ---: | ---: |
| assoc-3-chain | 117.0 (115.8–118.5) | 115.3 (113.5–125.5) | −1.5% | 115.6 |
| assoc-3-variadic | 105.6 (104.1–110.0) | 105.7 (102.9–116.0) | +0.1% | 127.6 |
| assoc-6-variadic | 252.2 (245.4–266.9) | 237.4 (233.3–246.7) | −5.9% | 291.9 |
| scalar-1 | 19.1 (18.4–20.7) | 18.4 (17.6–53.3) | −3.6% | 22.9 |
| scalar-2 | 38.1 (37.6–42.1) | 38.8 (37.8–74.1) | +1.9% | 58.9 |
| scalar-3 | 65.6 (63.4–70.7) | 57.4 (56.1–70.5) | −12.5% | 90.8 |
| scalar-4 | 98.6 (96.2–105.4) | 81.8 (78.5–90.8) | −17.0% | 124.6 |
| scalar-5 | 128.3 (126.1–138.3) | 98.4 (96.8–104.7) | −23.3% | 167.1 |
| scalar-6 | 152.0 (149.0–162.7) | 108.2 (105.3–114.2) | −28.9% | 206.3 |
| scalar-8 | 210.4 (208.5–225.9) | 122.8 (120.0–129.9) | −41.7% | 278.1 |
| scalar-5-chain | 108.7 (106.3–112.7) | 98.9 (96.0–107.7) | −9.0% | 106.4 |
| scalar-5-transient | 71.9 (71.1–73.5) | 79.8 (67.0–84.9) | +11.1% | 90.1 |
| scalar-5-tagged | 589.4 (581.1–597.4) | 195.7 (189.5–200.8) | −66.8% | 149.6 |
| scalar-5-string | 164.2 (161.4–176.1) | 144.3 (142.4–150.6) | −12.1% | 172.2 |
| promote-4-variadic | 470.9 (466.0–481.8) | 490.1 (474.3–497.8) | +4.1% | 703.1 |

The first batch implementation (`6e6ac91bd` after rebase) slowed the five-call chain
by 10.3%. Nine more mixed runs reproduced it at 110.7 (107.5–114.8)
vs 122.5 (119.9–124.0) ns. In a separate `node --trace-gc-nvp` run,
the base grew its young generation from 2 to 4 MiB in `scalar-6`. With
fewer allocations, the batch build grew it partway through the chain.
Running the same sequence five times with `--min-semi-space-size=2
--max-semi-space-size=2` gave 120.4 vs 118.5 ns. At 4 MiB the medians
were 109.4 and 109.3 ns.

Ordinary insertions now copy into an array with room for the new pair.
This avoids growing a fresh slice. The five-call chain won all nine
default mixed runs above and took 111.0 vs 96.9 ns in five mixed runs at
4 MiB. The transient and promotion controls were slower in the default
mix. At 4 MiB they took 74.4 vs 78.4 and 487.7 vs 493.6 ns. In seven
processes per build running `node run-light.mjs time 7 9 CASE 1` for each
case alone, the chain took 119.7 vs 108.2 ns and the transient 70.1 vs 69.3 ns.

Rebuilding on `e4189975d` reproduced both timing bundles byte for byte.
In nine more alternating mixed runs the chain took 111.2 (109.6–112.6)
vs 100.7 (98.3–108.7) ns. The five-, six- and eight-pair variadics
saved 26.8%, 31.8% and 44.6%. The single overwrite ranged from 18.5
to 20.5 vs 18.0 to 21.1 ns. The transient and promotion slowdowns
recurred at 10.6% and 4.1%.

Checksums matched. Median startup over eleven alternating invocations
of `node run-light.mjs startup` was 64.9 ms (63.2–99.0) vs 65.0 ms
(61.0–70.7). The six-keyword case retained six cells and fell from
2,819 to 1,840 B/op in the mixed allocation run.

The allocation proxy comes from separate runs of `measure-alloc.mjs`
with `--expose-gc --min-semi-space-size=64 --max-semi-space-size=64`.
In the instrumented profile build, a growing batch built the first cell
before reading metadata and a second cell with its final count. Both
shared one new backing array. The runtime test counts distinct arrays
and freezes the input. No transient or HAMT edit code ran.

| Case | Slices | Array map cells | Base B/op | Batch B/op | shadow-cljs B/op |
| --- | ---: | ---: | ---: | ---: | ---: |
| scalar-1 | 1 → 1 | 1 → 1 | 128 | 128 | 152 |
| scalar-5-chain | 5 → 2 | 5 → 5 | 1,409 | 736 | 856 |
| scalar-5 | 5 → 0 | 5 → 2 | 1,409 | 608 | 1,758 |
| scalar-6 | 6 → 0 | 6 → 2 | 1,872 | 624 | 2,177 |
| scalar-8 | 8 → 0 | 8 → 2 | 2,921 | 472 | 3,074 |
| scalar-5-tagged | 5 → 0 | 5 → 2 | 2,282 | 809 | 1,751 |
| scalar-5-string | 5 → 0 | 5 → 2 | 2,041 | 744 | 1,754 |

### Size and build costs

Repeat the [HAMT size commands](#size-and-build-time) with
`--no-cache --jobs 1 --stats`. Both generated workloads printed the same
checksums, 183853 and 484264. The no-edits canary was byte-identical.

| Project | Base gzip | Change | Base Brotli | Change |
| --- | ---: | ---: | ---: | ---: |
| No edits | 5,333 | 0 | 4,831 | 0 |
| Persistent edits | 35,664 | +644 | 31,250 | +533 |
| Generated 50k | 266,361 | +627 | 199,295 | +389 |
| Generated 200k | 874,355 | +551 | 608,689 | +204 |
| Penpot port | 2,113,281 | +584 | 1,605,614 | +897 |
| Three large apps | 3,253,997 | +1,762 | 2,413,598 | +1,490 |

The combined change was +0.05% gzip and +0.06% Brotli. Since the
pre-HAMT baseline `671a18633`, the three apps grew by 5,694 bytes gzip
(0.18%) and 5,532 bytes Brotli (0.23%). The readable runtime grew by
4,890 bytes locally. Fourteen advanced size fixtures needed more room.

Four more cold 200k builds per revision (ABBA twice) reproduced each
revision's bundle byte for byte. Median wall time went from 6,058 ms
(5,725–6,483) to 5,999 ms (5,810–6,116), preparation from 874 ms
(819–965) to 879 ms (830–939) and peak RSS from 933 MB (920–950) to
934 MB (927–938). All ranges overlapped. No compiler pass changed.

```sh
bb benchmarks/edit-analysis/run.bb --baseline-bin "$BASE" --light "$NEW" \
  --shapes large-no-match --sizes 2048,4096,8192 --runs 5 --jobs 1 --out target/nomatch
```

The no-match benchmark found no systematic regression in nine series.
At 8,192, cold, warm and incremental medians were 429.2, 25.7 and
293.0 ms (IQR 4.5, 3.0 and 4.6 ms), changes of +0.5%, −0.4% and −1.2%.
Peak RSS changed by −1.2%, −0.2% and −0.1% respectively.

## Variadic array-map dissoc (light-cljs-1267)

The first comparison used `79b7919d9` and `e27a1c084` on a virtual Apple M3 Ultra
(24 CPUs, 32 GiB, macOS 15.7.3, Node 26.12.1, V8 14.6, babashka 1.13.230).
The [first-miss follow-up](#short-runs-starting-with-a-miss) below
measures the final cutoff and the cost of the changed dispatch.
Build each with `blood build -o target/light-cljs`, save the binaries as
`$BASE` and `$NEW`, and run both against the newer 68-case fixture.

```sh
cases=amap-remove,amap-dissoc-3,hamt-dissoc-4-variadic
JAVA_TOOL_OPTIONS=-XX:ActiveProcessorCount=3 bb benchmarks/persistent-edits/run.bb \
  --light "$BASE" --light-commit 79b7919d9 --cases "$cases" --runs 3 --rounds 5 \
  --startup-runs 7 --out target/before
cp -R benchmarks/persistent-edits/out/light benchmarks/persistent-edits/out/light-base
bb benchmarks/persistent-edits/run.bb --light "$NEW" --light-commit e27a1c084 \
  --cases "$cases" --runs 3 --rounds 5 --startup-runs 7 --skip-shadow \
  --baseline target/before.edn --out target/after
```

### Removal cutoff

To probe smaller maps, evaluate each runtime in Node with the lines
starting `hostExt.p0 = hostExt.p1 = -1;` removed, as in a slice without
escaped protocol dispatchers. Rotate four array maps with integer keys
from zero and values equal to key plus rotation index. In a fixed-arity
call remove prefixes of `1 2 3 0 4 5`, summing result counts. Sweep one
to six keys in that order on maps of one through six and eight entries.
Use three warmups and seven samples of 50,000 calls per case. Alternate
revisions over three processes each, reversing order on the second pass.
For the trial allow two keys by testing only the second key in
`dissocOf` and drop the minimum remaining length check. All probes use
numeric keys.

Median ns/op for removing three keys, with ranges for `e27a1c084`,
were as follows.

| Entries | Base | Trial | `e27a1c084` |
| ---: | ---: | ---: | ---: |
| 1 | 46.2 | 68.9 | 54.5 (54.3–54.5) |
| 2 | 56.1 | 74.4 | 58.0 (57.3–58.5) |
| 3 | 72.8 | 82.1 | 74.3 (74.3–74.5) |
| 4 | 93.3 | 92.5 | 94.4 (92.8–94.6) |
| 5 | 107.9 | 98.5 | 100.5 (100.0–102.7) |
| 6 | 125.2 | 108.3 | 109.5 (107.5–111.6) |
| 8 | 152.7 | 125.2 | 125.0 (121.8–125.9) |

Two keys still lost on eight entries (112.7 vs 111.1 ns), so batching
starts at three keys. After the first removal the runtime checks for at
least three remaining entries or metadata. Four-entry inputs broke even
at three keys and improved from 118.7 to 107.7 ns at six keys. Smaller
untagged maps still pay for entering the helper. The one-entry row is all
misses, including the first key, which has to check for a custom slice.

Repeat just three and six keys on one through four and eight entries
with metadata `true` on each input. Even at one entry, preserving
metadata once cut three removals from 307.9 (301.8–312.2) to 159.8
(156.9–161.4) ns. At eight entries the same call fell from 427.7
(427.0–461.4) to 220.8 (218.5–222.2) ns.

The first implementation extracted the filter from the single-key
operation. In five isolated processes per build the three-keyword chain
slowed from 128.8 to 142.8 ns. Keeping the loop inline lets the batch
request the retained pairs after reading the source array once.

### Release results

For the light-cljs columns, repeat `node run-light.mjs time 7 5 CASES 1`
from the benchmark directory. Use the exact names in the table, joined
with commas. Alternate `PERSISTENT_EDITS_LIGHT_OUT` between `out/light-base`
and `out/light` for seven rounds, reversing order each round. Values
are median ns/op (min–max). The shadow-cljs 3.5.3 column and allocation
estimates come from the three-run commands above. B/op compares the
two light-cljs builds in separate processes with a 64 MiB semi-space.

| Case | Base | Batch | shadow-cljs | B/op |
| --- | ---: | ---: | ---: | ---: |
| amap-remove-1 | 79.2 (75.9–85.1) | 76.9 (76.8–80.8) | 145.2 | 253 → 248 |
| amap-remove-2 | 140.1 (138.0–141.5) | 141.4 (140.3–142.7) | 273.3 | 768 → 768 |
| amap-remove-3 | 193.0 (190.3–199.4) | 143.9 (141.3–147.6) | 388.1 | 824 → 648 |
| amap-remove-4 | 225.0 (223.1–225.8) | 154.8 (150.8–156.3) | 516.0 | 1080 → 576 |
| amap-remove-5 | 262.6 (261.0–266.2) | 161.5 (159.2–163.0) | 564.4 | 1240 → 584 |
| amap-remove-6 | 297.1 (295.4–299.7) | 163.6 (161.1–166.5) | 633.1 | 1488 → 488 |
| amap-remove-6-chain | 310.3 (294.2–311.8) | 297.4 (293.8–312.6) | 547.2 | 1488 → 1488 |
| amap-remove-6-transient | 211.4 (204.9–213.2) | 211.6 (204.3–218.1) | 120.5 | 939 → 990 |
| amap-remove-6-misses | 116.9 (116.0–120.7) | 114.5 (111.9–115.1) | 194.1 | 1344 → 424 |
| amap-remove-6-tagged | 906.1 (896.2–918.5) | 253.4 (248.9–257.7) | 622.6 | 2430 → 642 |
| amap-remove-6-string | 451.1 (443.5–453.2) | 250.6 (249.6–254.9) | 737.8 | 2046 → 590 |
| amap-dissoc-3-chain | 182.1 (179.2–183.8) | 181.3 (179.3–184.8) | 263.7 | 696 → 696 |
| amap-dissoc-3-variadic | 189.4 (187.0–191.9) | 183.0 (181.8–187.1) | 287.7 | 695 → 696 |
| amap-dissoc-3-transient | 155.3 (154.3–157.8) | 155.8 (154.6–157.6) | 94.5 | 567 → 552 |
| hamt-dissoc-4-variadic | 325.9 (316.6–334.0) | 345.1 (338.0–359.7) | 370.0 | 3681 → 3679 |

All checksums agreed. Six numeric removals took 45% less time and the
allocation proxy fell 67%. On these hits the instrumented profile counted
two array-map cells, down from six. The first cell must exist before
metadata access. When the count changes, a second cell wraps the same
private array. The runtime test counts distinct backing arrays, freezes
the original and checks that eligible calls use one fresh array. Six
misses built one cell and took no slices, down from six of each.

The HAMT control took 5.9% longer in the mix. Running only that case
in seven alternating processes per build with `time 7 7
hamt-dissoc-4-variadic 1` gave 304.7 (299.1–316.9) vs 301.9
(300.2–305.2) ns. The slowdown did not repeat in isolation. Across
seven fresh processes per build, median startup was 57.5 (56.2–171.0)
vs 57.6 (55.5–59.1) ms. The baseline had one long startup.

### Removal size and compile costs

Repeat the [HAMT size commands](#size-and-build-time), including
`--jobs 1 --no-cache --stats` and seed 42. Both generated projects
printed the same checksums across builds, 183853 and 484264. The
no-edits canary was byte-identical. Only two advanced size fixtures
exceeded their ceilings. The readable runtime grew by 4,032 bytes.

| Project | Base gzip | Change | Base Brotli | Change |
| --- | ---: | ---: | ---: | ---: |
| No edits | 5,362 | 0 | 4,831 | 0 |
| Persistent edits | 36,642 | +470 | 31,981 | +424 |
| Generated 50k | 266,988 | +430 | 199,684 | +513 |
| Generated 200k | 874,906 | +440 | 608,893 | +919 |
| Penpot port | 2,113,865 | +497 | 1,606,511 | −150 |
| Three large apps | 3,255,759 | +1,367 | 2,415,088 | +1,282 |

The three large apps grew by 0.04% gzip and 0.05% Brotli combined.
Since the pre-HAMT baseline `671a18633` the increases total 7,061
gzip bytes (0.22%) and 6,814 Brotli bytes (0.28%).

Four more cold 200k builds per revision (ABBA twice) reproduced each
bundle byte for byte. Median wall time was 5,440 (5,375–5,501) vs 5,395
(5,381–5,411) ms. Application preparation took 775 (752–799) vs 776
(760–829) ms, with peak RSS of 934 (908–943) vs 932 (917–936) MB.
No compiler pass changed.

```sh
bb benchmarks/edit-analysis/run.bb --baseline-bin "$BASE" --light "$NEW" \
  --shapes large-no-match --sizes 2048,4096,8192 --runs 5 --jobs 1 --out target/nomatch
```

The no-match benchmark found no systematic regressions in nine series.
At 8,192 the cold, warm and incremental medians were 416.4, 24.6 and
271.5 ms (IQR 6.3, 0.3 and 5.4 ms), changes of −0.3%, +0.4% and
+0.9%. Peak RSS at that size changed by at most 0.3%.

### Short runs starting with a miss

On the same machine, repeat the removal sweep with `d789746bc` (base),
`cdba0d0db` (first batch) and `3c28e9a0a` (revised). Read the result's
`cnt$LKEY` directly. Run in that order, then reverse, then forward.
Three misses on one entry took 48.5 (47.8–48.5), 58.7 (58.5–59.4)
and 48.5 (48.4–48.6) ns respectively. Forwarding the arguments once
and using the ordinary slice for short runs removed that penalty.
Three hits on eight entries took 156.1, 129.9 and 125.7 ns. The
two- and three-entry mixed cases still cost 4–5 ns more than the base.

To find the first-miss cutoff, repeat on one and eight entries with
prefixes of `9 10 11 12 13 14` (all misses). The table gives median
nanoseconds per call on eight entries.

| Keys | Base | First batch | Revised |
| ---: | ---: | ---: | ---: |
| 3 | 60.8 | 93.1 | 60.3 |
| 4 | 75.6 | 100.0 | 73.6 |
| 5 | 94.9 | 105.5 | 94.3 |
| 6 | 113.2 | 107.2 | 103.7 |

The runtime must choose how to copy before it reads metadata. A getter
could observe the order. A first-key miss therefore uses separate edits
below six keys even on tagged maps. With metadata `true` and 20,000
calls per sample, three misses on one entry took 306.8, 160.0 and
309.1 ns. Six took 602.3, 171.1 and 174.6 ns. A first-key hit still
allows batching from three keys.

Repeat the seven alternating release runs above with the base and
revised versions. All 15 checksums matched. One, two, three and six
numeric removals took 77.0, 140.1, 193.1 and 299.5 ns on the base
and 76.9, 140.3, 138.9 and 159.3 ns after the change. Six misses fell
from 117.0 to 111.5 ns. The HAMT control again slowed in the mix
(319.0 to 340.0 ns), with overlapping ranges in isolation (303.2,
300.4–304.8 vs 305.4, 301.3–311.2 ns).

The revised release reproduced the timed JS byte for byte. Repeating
the size commands above gave 4,356 bytes of readable runtime growth.
The no-edits canary was still 5,362 gzip and 4,831 Brotli bytes using
the benchmark runner's flags. Persistent edits grew by 498 and 403
bytes. Both generated checksums matched. The large builds used
`gzip -9cn` and `brotli -q 11 -c`.

| Project | Revised gzip | Change | Revised Brotli | Change |
| --- | ---: | ---: | ---: | ---: |
| Generated 50k | 267,461 | +473 | 200,026 | +342 |
| Generated 200k | 875,397 | +491 | 609,409 | +516 |
| Penpot port | 2,114,410 | +545 | 1,606,152 | −359 |
| Three large apps | 3,257,268 | +1,509 | 2,415,587 | +499 |

Combined growth was 0.05% gzip and 0.02% Brotli. Since `671a18633`
the increases total 7,203 gzip bytes (0.22%) and 6,031 Brotli bytes
(0.25%).

## Nested keyword assoc (light-cljs-1270)

On December 20, 2026 we compared `d789746bc` with `a544ed4fd` on a virtual
Apple M3 Ultra (24 CPUs, 32 GiB, macOS 15.7.3, Rust 1.99.1, Node 26.12.1,
shadow-cljs 3.5.3). Build with `blood build -o target/light-cljs` and save the
binaries as `$BASE` and `$NEW`. For the final compile measurements use
`6537f99d6` for `$NEW`. Its earlier rejection of ineligible candidates
kept the timing bundle byte-identical.

The regular fixture uses rotating inputs, computed JS access and a raw
JavaScript string splitter. Those programs keep the original dispatch.
For a positive comparison we changed the same four sets of chain,
variadic and transient cases in a disposable copy for both compilers.
All use inline map literals and the same local value per pair. Leave
`amap-promote-4-chain` on its rotating input to measure a miss. The
compiler emits no guard on that path.

```sh
cp -R benchmarks/persistent-edits target/pe
bb -e '
(require (quote [clojure.string :as s]))
(let [p "target/pe/src/persistent_edits/main.cljs"
      edit (fn [[text shape n]]
             (let [base (case shape
                          "amap" (if (= n "3") "{:a s :b i :c 3}" "{:a s :b i}")
                          "hamt" "{:a s :b i :c 3 :d 4 :e 5 :f 6 :g 7 :h 8 :i 9}")]
               (-> text (s/replace "(aget ms (bit-and i 3))" base)
                   (s/replace #"\(\+ i [1-7]\)" "i"))))]
  (spit p (-> (slurp p)
    (s/replace #"(?s)\(defn b-(amap|hamt)-assoc-(3|6|8)-.*?acc\)\)\)\)" edit)
    (s/replace "(aget " "(.at ")
    (s/replace "(str/split only #\",\")" "(.split only \",\")")
    (s/replace "(not (str/blank? only))" "(pos? (.-length only))")
    (s/replace #"(?s)\(defn register-bench!.*?\(defn main"
      "(defn register-bench! [] (doseq [[label f n] benches] (js/registerBench label f n)))\n(defn main"))))'
cat >target/pe/register.cjs <<'JS'
globalThis.__peBench = {names:[], byName:{}};
globalThis.registerBench = (k,fn,baseN) => { __peBench.names.push(k); __peBench.byName[k] = {fn,baseN}; };
JS
export NODE_OPTIONS="--require=$PWD/target/pe/register.cjs" JAVA_TOOL_OPTIONS=-XX:ActiveProcessorCount=3
cases=amap-assoc-3,amap-assoc-6,hamt-assoc-3,hamt-assoc-8,amap-promote-4-chain
bb target/pe/run.bb --cases "$cases" --runs 5 --rounds 5 --startup-runs 9 \
  --light "$BASE" --light-commit d789746bc --out target/before
bb target/pe/run.bb --cases "$cases" --runs 5 --rounds 5 --startup-runs 9 \
  --light "$NEW" --light-commit a544ed4fd --skip-shadow --baseline target/before.edn --out target/after
unset NODE_OPTIONS JAVA_TOOL_OPTIONS
```

The preload registers cases for instrumentation only. The readable
candidate contained four calls to `rt$assocKeywords`. All checksums
matched. Median ns/op (range across processes) follow. The variadic
and transient columns use the candidate compiler.

| Case | Base chain | Fused | Variadic | Transient | Shadow chain |
| --- | ---: | ---: | ---: | ---: | ---: |
| Array 3 | 116.9 (115–126) | 87.1 (86–88) | 107.5 | 91.8 | 109.9 |
| Array 6 | 221.5 (219–242) | 127.6 (126–129) | 251.0 | 146.6 | 232.6 |
| HAMT 3 | 698.9 (698–707) | 684.7 (672–692) | 721.8 | 715.3 | 516.3 |
| HAMT 8 | 1,010 (991–1,018) | 876.0 (873–908) | 1,033 | 832.0 | 896.9 |
| Rotating miss | 495.5 (494–503) | 495.9 (491–498) | | | 665.8 |

For two calls, remove the middle `(assoc :d i)` and `(assoc :k19 i)`
from the three-call functions. Rebuild each `bench` and alternate their
output directories via `PERSISTENT_EDITS_LIGHT_OUT` for nine rounds of
`node run-light.mjs time 7 7 amap-assoc-3-chain,hamt-assoc-3-chain 1`
from `target/pe`, reversing order each round. The medians fell from
69.4 to 61.7 ns/op on arrays (ranges 68–72 and 61–63) and from 691.6
to 663.0 on HAMTs (670–707 and 631–679). Keep two-call fusion enabled.

| Case | Map cells including input | Trie nodes | Allocation proxy B/op |
| --- | ---: | ---: | ---: |
| Array 3 | 4 → 2 | 0 | 624 → 521 |
| Array 6 | 7 → 2 | 0 | 1,232 → 472 |
| HAMT 3 | 4 → 2 | 3 → 1 | 3,905 → 3,241 |
| HAMT 8 | 9 → 2 | 12 → 3 | 8,122 → 4,890 |
| Rotating miss | 4 → 4 | 6 → 6 | 3,761 → 3,761 |

An array insertion can copy directly without calling `slice`. Both fused
array cases took one backing slice each. HAMT slices fell from 3 and 10
to one each. None used a transient. Startup was 61.6 (58.5–114.4) versus
60.6 (59.7–65.1) ms. The fixture grew by 201 gzip and 100 Brotli bytes.
The no-edit canary stayed at 5,362 and 4,831 bytes respectively.

### Compile costs and output size

Repeat the [large project commands](#size-and-build-time) with one job.
Penpot, generated 50k and generated 200k were byte-identical across
revisions. The generated checksums were 183853 and 484264. Combined
sizes stayed at 3,255,759 gzip and 2,415,088 Brotli bytes, up 5,694
and 5,532 bytes cumulatively since `671a18633`. The full readable
runtime grew by 1,284 bytes.

On generated 200k the first version raised median cold preparation from
822 to 862 ms and incremental wall time from 1,716 to 1,794 ms. It
built the use index just to reject a program containing opaque JS.
The compiler now screens calls in the existing program scan, discards
candidates on raw JS and checks operand shapes before indexing uses.

For cold builds run five rounds per binary (ABBA twice, then AB) with
the same release command. For warm and incremental builds prime a
separate cache per binary from the generated project directory.

```sh
"$NEW" compile --esm --entry workload.main --source-paths src --source-paths macros \
  --export default=workload.main/main --macro-memory-limit 4000000000 --jobs 1 \
  --optimize advanced --elide-asserts --cache-dir ../new-generated-cache --stats >../new.mjs
```

Alternate order over five rounds. In each round build warm, then
increment the default input string after `(first args)` in
`src/workload/main.cljs` before both incremental builds. All 569
namespaces hit on warm builds. Each edit missed once. Each pair
produced identical output.

| Generated 200k, base → candidate | Wall ms (IQR) | Preparation ms (IQR) | Peak MiB |
| --- | ---: | ---: | ---: |
| Cold | 5502 (28) → 5514 (37) | 816.3 (9.1) → 816.6 (13.5) | 884.9 → 877.1 |
| Warm | 631.6 (2.2) → 628.8 (2.9) | 0 → 0 | 346.6 → 349.5 |
| Incremental | 1685.0 (9.0) → 1694.1 (10.6) | 665.6 (4.1) → 668.8 (6.3) | 699.4 → 700.2 |

```sh
bb benchmarks/edit-analysis/run.bb --baseline-bin "$BASE" --light "$NEW" \
  --shapes nested-calls,large-no-match --sizes 2048,4096,8192 --runs 5 --jobs 1 \
  --work-dir target/scale-fixtures --out target/scale
```

All 18 series were within noise. For 8,192 nested edits on unknown
receivers the cold, warm and incremental time changes were +0.5%,
−0.7% and −0.4%. For the no-match control they were +0.2%, +2.5% and
+0.3%. Peak RSS changed by at most 0.2% at that size. The unit test
`keyword_batches_visit_each_chain_once_including_late_rejections`
checks work counts as accepted and late-duplicate chains double from
8 to 64 calls.

For a 50,401-line positive case, generate 6,300 eligible functions.

```sh
mkdir -p target/eligible
bb -e '(println "(ns eligible)")
(doseq [i (range 6300)]
  (println (str "(defn f" i " [x]\n  (-> {:a x :b " i "}"
    (apply str (for [k ["c" "d" "e" "f" "g" "h"]] (str "\n      (assoc :" k " x)")))
    ")) (js/consume f" i ")")))' >target/eligible/eligible.cljs
echo '(ns runner (:require [eligible])) (js/console.log 0)' >target/eligible/runner.cljs
"$NEW" compile --esm --entry runner --source-paths target/eligible --optimize advanced \
  --elide-asserts --jobs 1 --stats --cache-dir target/cache-new >target/new.js
```

Use separate caches. Prime once, then run five rounds in alternating
order. Compare cold (`--no-cache`), warm, then increment only the
number in `runner.cljs` before both incremental builds. Each warm build
hit twice and each edit missed once. Preparation took 7–9 ms longer
on these matches. End-to-end times overlapped.

| Median, base → candidate | Wall ms (IQR) | Preparation ms (IQR) | Peak MiB |
| --- | ---: | ---: | ---: |
| Cold | 2866 (63) → 2852 (71) | 81.5 (5.3) → 90.5 (3.5) | 345.9 → 347.3 |
| Warm | 85.8 (1.0) → 85.0 (1.4) | 0 → 0 | 153.8 → 153.5 |
| Incremental | 233.7 (2.2) → 229.4 (3.5) | 74.9 (2.6) → 82.3 (0.5) | 198.8 → 176.6 |

Compress stdout with `gzip -9cn` and `brotli -q 11 -c`. Repeating the
same six keys everywhere saved 93,983 raw bytes but grew from 67,547
to 67,760 gzip and 37,943 to 38,881 Brotli bytes. To vary the keys,
make a `java.util.ArrayList` of `(range 64)` and a `java.util.Random`
seeded with 42 before the loop. Shuffle that list with
`java.util.Collections/shuffle` and the same RNG before each function,
using its first six numbers as `:fieldN` keywords. That case saved
93,983 raw bytes, 3,671 gzip (131,459 → 127,788) and 1,988 Brotli
(96,235 → 94,247). A Node `globalThis.consume` calling each function
with 1 counted 6,300 calls for all four builds.
