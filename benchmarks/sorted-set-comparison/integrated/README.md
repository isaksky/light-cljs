# Built-in B+ sorted sets on V8

These results cover the first B+ implementation at `5612d05a6`. See the
[follow-up comparison](../tuned/README.md) for the changes to projection
traversal, lookup and deletion.

**Recommendation.** Keep the integrated set implementation on this branch for
application testing. The large-set wins justify the change for data-heavy
workloads. Check the small-set and shared map traversal costs below before
adopting it across applications. Keep the red-black sorted map. It has different
entry, update and history costs, and this study targets sets.

At 65,536 integer keys the B+ set retained 12.8 bytes per key, down from
160.0. Lookup took 129.1 ns against 275.8 for the old light set and 189.6 for
shadow core. Deleting half the keys took 301.1 ns per removal against 823.3
and 875.6 respectively. PSS still won bulk build, reduce and seek at that size.

The [runtime](../../../src/js_runtime.js) now builds a tree of up to 32 keys
per leaf for `sorted-set` and `sorted-set-by`. It copies paths on edit, packs
bulk input after a stable sort and walks leaves in either direction. The
[layout notes](../../../docs/value-layout.md#sorted-set-storage) describe the
public constructor, comparator, metadata, map view and protocol fallbacks.
Bulk construction changes comparator invocation order and frequency. Reading
`.-tree-map` incurs a one-time O(n) cost and keeps a red-black map alongside
the B+ store. The measured workloads leave that view unrealized.

## Release results

The [captured baseline](../captured/medians.txt) used light-cljs `b45191af9`.
The source under `src/` is identical at `253da5a4b`, the parent of this
implementation and the compiler used for the size and control baselines.
The other columns come from the new run on December 15, 2026 with Node
26.12.1, V8 14.6.202.34-node.40, Apple M3 Ultra (Virtual), macOS 15.7.3,
shadow-cljs 3.5.3 and persistent-sorted-set (PSS) 0.3.1.

All timings are median ns per operation or element. Heap is retained bytes
per live key. Lower is better. The last column compares the two light built-ins.

| 65,536 integers | Old light | B+ light | Shadow core | Light PSS | Shadow PSS | Change |
|---|---:|---:|---:|---:|---:|---:|
| Insert | 501.4 | 270.0 | 588.9 | 483.4 | 409.5 | -46% |
| Bulk build | 530.0 | 212.9 | 569.2 | 176.8 | 169.4 | -60% |
| Insert duplicates | 328.3 | 185.8 | 443.1 | 311.7 | 271.6 | -43% |
| Repeated delete | 178.8 | 77.8 | 203.9 | 182.4 | 136.9 | -56% |
| Lookup | 275.8 | 129.1 | 189.6 | 264.2 | 196.7 | -53% |
| Delete half | 823.3 | 301.1 | 875.6 | 752.9 | 594.2 | -63% |
| Sequence scan | 35.2 | 10.2 | 42.4 | 9.9 | 13.4 | -71% |
| Reduce | 41.8 | 10.5 | 33.1 | 6.7 | 6.9 | -75% |
| Lower-bound seek | 653.2 | 432.1 | 555.4 | 256.4 | 298.9 | -34% |
| Heap, bytes/key | 160.0 | 12.8 | 80.0 | 12.6 | 12.6 | -92% |

| Smaller integer sets | Old light | B+ light | Shadow core | Light PSS | Shadow PSS | Change |
|---|---:|---:|---:|---:|---:|---:|
| 32 insert | 112.5 | 74.2 | 174.7 | 108.4 | 109.2 | -34% |
| 32 bulk build | 86.3 | 64.8 | 136.4 | 77.3 | 69.5 | -25% |
| 32 lookup | 21.2 | 30.4 | 28.1 | 56.7 | 41.1 | 43% |
| 32 delete half | 89.5 | 55.1 | 164.5 | 107.7 | 90.0 | -38% |
| 32 sequence scan | 53.0 | 14.7 | 44.2 | 16.0 | 21.9 | -72% |
| 32 reduce | 43.2 | 25.0 | 34.1 | 10.1 | 7.3 | -42% |
| 32 lower-bound seek | 526.5 | 475.0 | 583.4 | 121.9 | 127.4 | -10% |
| 4,096 insert | 274.9 | 222.6 | 357.6 | 430.1 | 376.6 | -19% |
| 4,096 bulk build | 281.5 | 155.8 | 348.6 | 136.6 | 123.5 | -45% |
| 4,096 lookup | 88.3 | 76.0 | 102.5 | 186.4 | 126.2 | -14% |
| 4,096 delete half | 317.6 | 180.7 | 414.5 | 497.7 | 372.8 | -43% |
| 4,096 sequence scan | 24.0 | 13.3 | 32.4 | 12.2 | 18.4 | -45% |
| 4,096 reduce | 31.3 | 13.6 | 26.3 | 7.4 | 7.6 | -57% |
| 4,096 lower-bound seek | 555.0 | 440.7 | 505.9 | 226.8 | 287.0 | -21% |

At 4,096 keys the new built-in improved across the suite. At 32 keys lookup
rose from 21.2 to 30.4 ns, also above shadow core's 28.1 ns. Most builds and
edits improved even at 32 keys. A single leaf avoids splitting for this input.

The PSS constructor, specialized reduction and `slice` have different call
paths from the built-ins. The seek benchmark reads one hit at a lower bound
with `subseq` on core. Reverse traversal and bounded windows have correctness
tests. There is no reverse timing in this suite.

### Other keys at 65,536 entries

This suite checks the identity of the result, while integer lookup above
sums the hits. Numeric uses subtraction, string uses the default comparator
and object compares an integer field.

| Key | Old build | B+ build | Shadow build | Old hit | B+ hit | Shadow hit | B+ bytes/key |
|---|---:|---:|---:|---:|---:|---:|---:|
| default | 536.5 | 283.2 | 591.6 | 305.6 | 127.4 | 198.6 | 13.1 |
| numeric | 650.2 | 347.6 | 645.4 | 400.3 | 209.0 | 216.8 | 13.1 |
| string | 775.5 | 442.5 | 822.8 | 551.2 | 271.5 | 399.2 | 13.0 |
| object | 754.1 | 392.1 | 680.6 | 502.4 | 275.5 | 290.0 | 13.1 |

See [all medians](medians.txt), [alternate keys](keys.txt), [process samples](results.json)
and [key samples](keys.json). The [common method](../README.md#method-and-limits)
uses seed 421, rotates process order and checks contents and results. Each
combination gets five Node processes for integers or three for alternate keys,
with two warmups and five measured rounds each. Heap uses two forced GCs at
each boundary and five independent sets over existing keys. It excludes
temporary allocations, key storage and retained historical versions. The
old and new light runs took place separately. Machine load, JIT and GC
make small deltas uncertain.

## Advanced output

The [size script](../sizes.cjs) runs the same two release builds and four
small expressions through both light compilers. Each row is a separate program.
Deltas are bytes after minus before. See [raw and compressed sizes](sizes.tsv).

| Program | gzip -9 before | After | Delta | Brotli 11 before | After | Delta |
|---|---:|---:|---:|---:|---:|---:|
| probe | 51449 | 50421 | -1028 | 44634 | 43835 | -799 |
| keys | 48588 | 47763 | -825 | 42135 | 41661 | -474 |
| sorted-set | 32213 | 31250 | -963 | 28083 | 27386 | -697 |
| exposed-map | 22746 | 23442 | 696 | 20176 | 20774 | 598 |
| sorted-map | 21163 | 20986 | -177 | 18806 | 18687 | -119 |
| hash-set | 17175 | 17195 | 20 | 15369 | 15377 | 8 |

The main release was 1,028 bytes smaller with gzip and 799 bytes smaller
with Brotli. The map-view example grew by 696 and 598 bytes respectively.
The compatibility path needs both tree implementations when code reads
the map. Other programs can omit units for that view, deletion repair or
seeking. The totals also reflect changes to shared sequence code.
See the [application results](#application-size-startup-and-saved-versions)
for a larger workload.

Shadow's release bundles were smaller. Its probe used 29,333 gzip bytes
and 24,725 Brotli bytes. Its keys bundle used 25,659 and 21,712. Each
compiler's bundle includes its own runtime and the PSS code, so this
comparison covers more than the built-in sorted set.

## Controls

The set cursor inherits the key sequence slots. To stay within existing size
ceilings, the implementation shares stepping and reduction logic for key
and value projections. Array and hash projections retain direct steps and
guarded loops. Other projections use sequence reduction. To check the wider
effect, we ran [core-ops](../../core-ops/README.md) under the two light
compilers. These medians are ns per whole operation with five processes
per version, five measured rounds, seed 7 and matching checksums.
[Per-process results](controls.tsv) list build, operation, ns and checksum.

| Operation | Old light | B+ branch | Change |
|---|---:|---:|---:|
| keys-small | 58.61 | 67.66 | 15% |
| vals-small | 48.26 | 51.21 | 6% |
| keys-hash100 | 980.82 | 1204.99 | 23% |
| vals-hash100 | 1160.27 | 1351.39 | 16% |
| sorted-map-assoc-100 | 95.26 | 94.45 | -1% |
| str-sorted-map-20 | 6057.96 | 6015.37 | -1% |
| into-vec-keys-small | 92.23 | 95.26 | 3% |
| disj-sorted-set-100 | 110.23 | 185.55 | 68% |
| into-sorted-map-small | 435.24 | 438.77 | 1% |

The three sorted-map controls moved about 1%. Walking ordinary map keys
and values cost 6–23% more. Recovering that performance without growing
the runtime is the main issue for applications that rarely use sorted sets.

The 100-key test takes one key out of the same ascending-built source
each time. Several leaves are at minimum occupancy, so deleting one key
from those leaves must repair a page on every trial. That workload cost
68% more. The main benchmark progressively removes half of a shuffled set,
allowing later edits to benefit from previous repairs.

The selected compiler tests passed (286 passed, four opt-in checks skipped),
including the existing size ceilings and the sorted fixtures in Node and
the embedded engine. The JS tests also passed. They check page occupancy,
equal leaf depth, child maxima, structural sharing, retained roots and cursors,
custom comparators and representative identity. The full repository suite
was outside this focused run.

## Application size, startup and saved versions

Run `bb integrated/extra/run.bb` from `benchmarks/sorted-set-comparison` with
the two compiler paths from the reproduction instructions below. It creates
a fresh output directory under `out/`. Measurements use the same machine and
Node version as above, the original local release at checkout `b45191af9`
and the B+ release at `5612d05a6`.

The [generator](../../generated-project/README.md) produced 50,073 nonblank
lines at seed 42. The second variant adds a sorted-set workload to the entry
point. It builds 1,536 members, edits and reduces the set, uses a descending
comparator and seeks in both directions. All three builds produced the same
output for input 42 and three iterations.

| Advanced JavaScript, gzip -9n bytes | Old light | B+ light | Change | Shadow |
|---|---:|---:|---:|---:|
| Generated application | 264,813 | 264,381 | −432 | — |
| With sorted sets | 266,191 | 266,999 | +808 | 281,994 |

The small probe shrank, while the application using sorted sets grew 0.30%.
The two programs retain different parts of the runtime. The B+ application
was 5.3% smaller than the corresponding shadow-cljs build.

Across 21 fresh Node processes per light build, alternating order after one
warm-up each, the median import time moved from 30.9 to 31.0 ms. Median time
from the start of import through the first printed result moved from 114.2
to 113.6 ms. The middle halves overlapped (111.8–115.8 and 112.5–116.2 ms).
These [timings](load.json) exclude process launch and use the version with
sets. They provide no clear evidence of a startup change.

The [history workload](extra/verify/history.cljs) starts with 100,000 shuffled
even integers, then replaces each of the first 8,192 keys with its odd
neighbor and keeps every resulting set. Over seven alternating fresh
processes per build, median cost per remove/add pair fell from 1,736 to
631 ns. Each saved version retained 1,744 additional bytes, down from
2,016 (13%). This is a smaller saving than retaining only the final set.
The [samples](versions.json) are pairs of ns and bytes. Each process warms
up once, forces two GCs before and after the timed loop, and checks the
original, intermediate and final sums outside the timer.

## Reproduce

Use the prerequisites in the [harness instructions](../README.md#run).
Set `BEFORE_LIGHT` to an absolute path to a saved `cargo build --locked --release`
binary from `253da5a4b`. Start at this branch's repository root.

```sh
cargo build --locked --release
export LIGHT="$PWD/target/release/light-cljs"
node tests/support/js_runtime.test.js
node benchmarks/bplus-tree/check.mjs
cargo test --locked --test compiler -- builtin_types:: runtime_slicing:: \
  sorted_contracts:: size_ratchet:: runtime_manifest:: core_factories:: \
  sorted_collections:: map_entries:: reduce_kv_entries:: runtime_map_traversal:: \
  runtime_set_traversal:: sequence_contracts:: sequences:: sequence_object_equiv:: \
  public_protocols:: --test-threads=8
cd benchmarks/sorted-set-comparison
LIGHT="$LIGHT" bb run.bb bench keys
BEFORE_LIGHT="$BEFORE_LIGHT" LIGHT="$LIGHT" node sizes.cjs
```

For the controls, from the same benchmark directory with a fresh core-ops
output directory, run

```sh
cd ../core-ops
"$BEFORE_LIGHT" release bench
mv out/light out/before
"$LIGHT" release bench
ops=keys-small,vals-small,keys-hash100,vals-hash100,into-vec-keys-small,sorted-map-assoc-100,str-sorted-map-20,into-sorted-map-small,disj-sorted-set-100
for name in before light light before before light light before before light; do
  CORE_OPS_LIGHT_OUT=out/$name node run-light.mjs 7 5 "$ops" 1 |
    awk -v name=$name '{print name "\t" $0}'
done
```
