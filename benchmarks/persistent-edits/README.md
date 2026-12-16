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
(V8 14.6), compare `671a18633` with `11f10676f`. Build each with
`cargo build --locked --release --bin light-cljs`. Run the following
on both revisions. Run shadow-cljs 3.5.3 alongside the base and use
`--skip-shadow` on the candidate. Limit Java to three CPUs with
`JAVA_TOOL_OPTIONS=-XX:ActiveProcessorCount=3`.

```sh
bb benchmarks/persistent-edits/run.bb --light target/release/light-cljs \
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
`src/js_runtime.js` in Node. Build maps with 12, 64, 1,024 and 4,096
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

## Variadic vector appends (light-cljs-1268, 2026-12-16)

On Node 26.12.1, Apple M3 Ultra (Virtual), macOS 15.7.3, compare
`323eb2ad1` with `c3175694e` (release binary SHA-256 prefixes
`9ea1e8fe5b719729` and `a5e2b5cfa4ad292e`). Build each with
`cargo build --locked --release --bin light-cljs`. Use
`bb benchmarks/persistent-edits/run.bb --light BIN --cases vec-conj
--runs 5 --rounds 4 --startup-runs 9 --skip-shadow --out PREFIX`.
Temporarily repeat the 3-item variadic with 1, 2, 12, 15, 16, 20 and 22
items, using 100,000 iterations for all eight variadics. Keep the four
rotating 10-item inputs and append `i` through `(+ i (dec n-items))`.
The table gives median ns/op across processes and the observed range.
The shadow column retains the medians from the earlier sweep with
`--skip-shadow` omitted and chains and transients included at 16.

| Items | Baseline | Candidate | shadow-cljs 3.5.3 |
| ---: | ---: | ---: | ---: |
| 1 | 25.4 (25–27) | 24.9 (25–26) | 31.9 |
| 2 | 50.5 (49–52) | 50.3 (49–51) | 74.8 |
| 3 | 70.6 (69–71) | 69.9 (69–71) | 233.3 |
| 12 | 262.8 (261–268) | 259.6 (259–265) | 834.8 |
| 15 | 344.1 (342–348) | 339.9 (339–345) | 1,080 |
| 16 | 374.0 (370–377) | 297.5 (296–303) | 1,088 |
| 20 | 498.4 (493–505) | 312.1 (307–312) | 1,396 |
| 22 | 560.3 (555–566) | 320.3 (313–325) | 1,572 |

The guard costs more than the copies on short tails with few new items.
An earlier direct V8 sweep with the guard enabled measured 288 ns for 12
items on a 10-item tail versus 252 ns for sequential dispatch. Batching
starts at 16. At that point the variadic fell from 16 cells and 4,289 B/op
to one cell and 512 B/op. Adding the chain and transient and running
`--cases vec-conj-16` separately gave 320 ns for the variadic, 411 ns for
the chain and 107 ns for the transient. Startup was 58.9 (57–61) and
59.3 (57–61) ms. The no-edits canary stayed at 18,692 bytes, 5,244 gzip
and 4,723 Brotli.

The 8-item overflow variadic slowed from 237 to 257 ns in the full sweep.
Repeating with `node run-light.mjs time 7 7
vec-conj-8-chain,vec-conj-8-variadic,vec-conj-16-variadic 1` in five
interleaved processes per build gave 251 (248–252) and 260 (254–263) ns
for overflow. Both take eight sequential steps. The 16-item case took
392 (384–413) and 297 (293–304) ns in that run.

For `benchmarks/generated-project/generate.bb DIR --seed 42 --lines SIZE`,
run `BIN release bench` in each project. The cumulative gzip -9n / Brotli
-q 11 deltas for the runtime change against the same baseline were +881 /
+764 bytes at 50k lines, +829 / +768 for 55k with `--shape re-frame`
(55,596 nonblank lines), and +858 / +732 at 200k. The largest increase
was 0.39%. Both local Penpot ports failed on the baseline compiler.

`bb benchmarks/edit-analysis/run.bb --baseline-bin BASE --light BIN
--shapes large-no-match --sizes 2048,4096,8192 --runs 4 --jobs 1 --out PREFIX`
flagged one noisy incremental result at 8192 (+24%, IQR 148 ms).
Repeating with `--sizes 8192 --runs 8` gave cold, warm and incremental
medians of 423, 25 and 276 ms (IQR 7, 0.1 and 6 ms), within 1% of
baseline. Preparation took 29, 0 and 29 ms and peak RSS was 129, 49
and 125 MiB (within 0.4% of baseline). The change adds no compiler pass.
