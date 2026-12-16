# Sorted-set lookup after the first B+ split

**Recommendation.** Keep the new lookup and the current page size.
In the [compiled loop](pages.txt), a shuffled 33-key hit took **14.0 ns**,
down from **27.6 ns** with the previous B+ runtime and **16.0 ns** with
red-black. The new build had the lowest median for hits and for the 50%
miss mix at all 13 sizes in both insertion orders. The second page still
costs something. The 32-key shuffled hit took 9.4 ns. Both sides of the
boundary improved without changing when a page splits.

## What changed

A two-child root contains two upper bounds. The previous lookup started
with the second one, the maximum of the entire set. Almost every hit
then required another comparison to select a child. The search also
checked the comparator and both operand types at each comparison and
returned an encoded index to its caller per page.

For numeric queries with the default comparator, the new lookup checks
the query and comparator once, probes the lower middle first, and
returns the stored key directly. The lower middle of two bounds separates
the two children. The same loop works at every depth. A nonnumeric pivot,
including nil, resumes generic search on that page. NaN queries keep the
old probe order because NaN compares equal to any number under the
default comparator. Signed zero preserves the stored sign. All custom
comparators, including numeric ones, take the usual path.

Edits and seeks use the ordinary comparator throughout. The runtime
shares the existing entry search for sets constructed over ordinary maps,
installs the three-argument lookup directly as a built-in slot, and
reuses the cursor index calculation. There are no new fields or caches.
The 16–32 occupancy rule, 17/16 append split, persistent path copying,
map projection loops and red-black sorted maps are unchanged.

## Compiled lookup and deletion

Median nanoseconds per operation. Each group gives **red-black / prior
B+ / new B+**. The [original program](../tuned/verify/pages.cljs) runs
the entire query loop in compiled ClojureScript. The
[unchanged driver](../tuned/pages.cjs) rotates five processes per build,
with two warmups and five timed batches per case, then takes the median
of the process medians. Seed 421 supplies the insertion permutations and
4,096 random queries, repeated 24 times for lookup or six for deletion.
Deletion always starts from the same root. The driver checks each batch
checksum and verifies the original set after all operations.

| Keys | Ascending hits | Shuffled hits | Shuffled 50% misses | Shuffled deletion |
|---:|---:|---:|---:|---:|
| 32 | 25.1 / 15.3 / 9.5 | 16.9 / 15.8 / 9.4 | 19.4 / 19.5 / 14.4 | 110.7 / 66.5 / 73.8 |
| 33 | 25.2 / 28.2 / 16.9 | 16.0 / 27.6 / 14.0 | 19.7 / 28.5 / 17.5 | 104.6 / 125.9 / 119.8 |
| 48 | 19.7 / 26.9 / 16.2 | 17.7 / 27.9 / 15.7 | 22.7 / 30.7 / 20.9 | 110.5 / 91.5 / 92.0 |
| 64 | 22.4 / 26.0 / 17.5 | 20.0 / 23.8 / 16.1 | 24.8 / 28.1 / 20.2 | 118.9 / 92.7 / 94.4 |
| 100 | 23.5 / 28.0 / 19.3 | 23.4 / 28.7 / 17.8 | 28.4 / 30.0 / 24.0 | 128.7 / 118.6 / 118.9 |
| 128 | 24.0 / 29.5 / 18.8 | 24.5 / 28.7 / 19.0 | 27.7 / 34.9 / 25.4 | 138.4 / 102.4 / 104.9 |
| 4096 | 81.9 / 59.5 / 46.5 | 78.0 / 56.8 / 45.6 | 91.1 / 61.7 / 50.2 | 291.1 / 182.0 / 177.5 |

[Full medians](pages.txt) and [process samples](pages.json) include
both orders. Removing one key from a 33-key tree can merge its two
children. That remains more expensive than red-black in both orders.
The new lookup specializes reads alone. The more compact edit search
trades some deletion speed for code size. The new build took longer
than prior B+ for 18 of 26 deletion medians but beat red-black in 24.
Shuffled single-leaf deletions cost 10–12% more than prior B+.
At 100 keys the ascending deletion was 102.9 ns versus 101.1 previously
and 149.5 for red-black. At 4,096 it was 169.1 versus 165.2 and 262.7.

### Neighbors and pure misses

[gaps.cjs](gaps.cjs) uses the same compiled functions, warmups, seed and
process rotation. It draws misses uniformly from odd integers between
and just outside the even members. It uses a different sequence of sizes
and queries, so its hit timings are a separate replication. The first
split is still at 33. For ascending input the next leaf splits at 50
and the root gains another level at 560. Shuffled input varies.

| Order | Keys | Hits, red-black / prior / new | Misses, red-black / prior / new |
|---|---:|---:|---:|
| Shuffled | 32 | 15.5 / 16.0 / 10.1 | 26.2 / 23.6 / 15.9 |
| Shuffled | 33 | 18.1 / 26.2 / 15.3 | 25.3 / 31.8 / 22.6 |
| Shuffled | 34 | 17.0 / 26.2 / 16.1 | 26.0 / 33.3 / 25.7 |
| Shuffled | 49 | 17.9 / 30.9 / 21.0 | 29.2 / 35.4 / 27.3 |
| Shuffled | 50 | 17.7 / 29.7 / 18.2 | 27.0 / 34.8 / 27.0 |
| Shuffled | 51 | 20.0 / 29.6 / 22.6 | 27.7 / 36.3 / 25.9 |
| Ascending | 33 | 28.5 / 27.6 / 16.0 | 36.4 / 34.5 / 31.5 |
| Ascending | 50 | 18.7 / 26.0 / 18.6 | 27.2 / 34.1 / 24.0 |
| Ascending | 559 | 38.2 / 43.4 / 26.8 | 53.0 / 48.8 / 39.9 |
| Ascending | 560 | 35.2 / 49.9 / 37.0 | 48.8 / 61.4 / 49.6 |
| Ascending | 561 | 36.4 / 48.2 / 38.7 | 58.2 / 57.8 / 44.0 |

Every [supplemental median](gaps.txt) improved on prior B+. The new
build beat red-black in 28 of 34 hit and 31 of 34 miss cases. Red-black
still won some comparisons, including shuffled hits at 49–51 keys and
ascending hits at 560–561. At 560 the extra page level cost about
10 ns for both hits and misses. The [individual runs](gaps.json) show
substantial variation on this shared machine. For example, the five
red-black processes ranged from 29.9 to 105.5 ns for 560-key ascending
hits. Small differences here are uncertain.

## Standard controls

The [standard runner](../tuned/compare.cjs) rotates red-black, previous
B+, new B+ and Shadow in fresh processes. It checks the core-ops
checksums for the nine controls, using seed 7 and scale 1. The set and
alternate key suites use seed 421. Each number is the median of five
process medians, three for alternate key types. Each process takes five
timings after warmup. These are separate workloads from the compiled
loop above.

Machine contention affected the first full run. Red-black keys-small
varied from 50.55 to 176.97 ns across its five processes. I repeated
the entire standard suite with the same binaries and used that repeat
throughout this section. It ranged from 60.01 to 75.67 ns for that
control. Both the [initial medians](initial-medians.tsv) and
[samples](initial-samples.json) are preserved alongside the
[repeat medians](medians.tsv) and [samples](samples.json).

Median ns per walk, conversion, or single removal. All five projection
medians were within 6% of red-black. The core-ops removal uses its own
query loop and set construction, so compare builds within a row.

| Control | Red-black | Prior B+ | New B+ | Shadow |
|---|---:|---:|---:|---:|
| keys-small | 61.29 | 60.82 | 60.33 | 68.70 |
| vals-small | 49.51 | 49.35 | 49.59 | 91.85 |
| keys-hash100 | 1021.88 | 1069.29 | 1013.06 | 5615.16 |
| vals-hash100 | 1196.52 | 1256.07 | 1201.03 | 5625.29 |
| into-vec-keys-small | 95.55 | 92.43 | 90.35 | 327.09 |
| disj-sorted-set-100 | 115.02 | 92.17 | 84.37 | 228.31 |

The separate [ascending sweep](../tuned/boundaries.cjs) measured 26.48 ns
per 33-key hit, versus 31.46 previously and 29.21 for red-black. At 100
keys, deletion through the JavaScript driver took 104.18 ns versus 108.85
and 165.98. That path also calls the exported removal and count functions
from JavaScript for every query.

## Integer workloads and memory

The standard integer suite shuffles input and runs the same operations
on each built-in set. Timings are ns per key, removal or seek. Heap is
retained V8 heap bytes per key, using five additional live builds of
65,536 keys with two forced GCs on each side and checksums afterward.
This measures one live version per build and excludes allocation churn.

| Keys and operation | Red-black | Prior B+ | New B+ | Shadow |
|---|---:|---:|---:|---:|
| 32 incremental build | 116.43 | 65.95 | 74.98 | 189.54 |
| 32 hit | 22.82 | 18.08 | 11.57 | 28.82 |
| 32 remove | 95.57 | 53.66 | 57.97 | 164.47 |
| 4096 hit | 114.28 | 83.36 | 62.02 | 101.75 |
| 4096 remove | 383.20 | 194.41 | 192.95 | 435.38 |
| 65536 incremental build | 588.22 | 290.71 | 289.09 | 677.03 |
| 65536 bulk | 659.03 | 221.60 | 224.09 | 662.06 |
| 65536 hit | 347.34 | 123.18 | 111.36 | 228.78 |
| 65536 remove | 954.02 | 332.93 | 314.56 | 1010.54 |
| 65536 seq | 37.28 | 9.35 | 9.25 | 47.33 |
| 65536 seek | 853.34 | 405.67 | 403.02 | 658.50 |
| 65536 heap | 160.00 | 12.73 | 12.74 | 80.01 |

The 32-key incremental build and progressive removal cost 14% and 8%
more than prior B+ in the repeat, still well under red-black. At 65,536
keys, the lookup win over prior B+ was about 10% in both runs. Retained
heap was practically unchanged. At this size the initial and repeat runs
disagreed on seek cost relative to prior B+ (+10% and -1%).

The [alternate-key suite](../keys.cjs) tests identity of each stored
key for 65,536 hits. Its numeric comparator is a subtraction function,
and its object comparator orders by ID. Both go through the general
search. String keys use default comparison. The main improvement was
specific to default numeric keys. String construction took 4% longer
than previous B+ in this repeat and 18% longer initially.

| Key type, ns per hit | Red-black | Prior B+ | New B+ | Shadow |
|---|---:|---:|---:|---:|
| Default number | 336.76 | 127.30 | 112.40 | 218.54 |
| Custom number | 384.94 | 195.46 | 190.45 | 239.61 |
| String | 577.46 | 280.56 | 276.84 | 430.87 |
| Object by ID | 501.04 | 259.39 | 250.62 | 293.56 |

## Advanced output

Bytes relative to the previous B+ compiler, using [sizes.cjs](../sizes.cjs).
The simple sorted-set expression is 13 bytes smaller raw and costs an
extra 59 bytes gzip and 90 bytes Brotli. The result varies with
compression and generated property names. Both full programs and the
sorted-set expression are smaller compressed than red-black. Exposing
the backing map still brings in the adapter for a real red-black map.

| Program | Raw | gzip 9 | Brotli 11 | gzip vs red-black | Brotli vs red-black |
|---|---:|---:|---:|---:|---:|
| Integer probe | -13 | +50 | -16 | -951 | -825 |
| Key probe | -14 | +40 | +88 | -799 | -485 |
| Sorted-set expression | -13 | +59 | +90 | -895 | -625 |
| Exposed map | -13 | +45 | +12 | +881 | +764 |
| Sorted map | 0 | 0 | 0 | -71 | -37 |
| Hash set | 0 | 0 | 0 | +20 | +8 |

[Compared with prior B+](sizes-vs-bplus.tsv) and
[compared with red-black](sizes-vs-redblack.tsv). The features editor
chunk was 17,177 bytes against its unchanged 17,200-byte ceiling.

## Reproduce

Run on the same machine with saved release binaries for the red-black
runtime (`253da5a4b`, identical runtime to `b45191af9`) and previous B+
(`7cce0709f`). The benchmark inputs are from `91a049575`. Use the
[prerequisites](../README.md#run). The earlier [B+ results](../tuned/README.md)
are unchanged. From the repository root run

```sh
cargo build --locked --release
export REDBLACK=/absolute/path/to/redblack
export BPLUS=/absolute/path/to/previous-bplus
export LIGHT="$PWD/target/release/light-cljs"
cd benchmarks/sorted-set-comparison
mkdir -p out/pages
for pair in "redblack:$REDBLACK" "bplus:$BPLUS" "optimized:$LIGHT"; do
  "${pair#*:}" release --entry verify.pages --source-paths tuned --no-cache > "out/pages/${pair%%:*}.js"
done
node tuned/compare.cjs prepare compile
(cd out/pages && node ../../tuned/pages.cjs >pages.txt)
node tuned/compare.cjs measure
(cd out/pages && node ../../split/gaps.cjs >gaps.txt)
# Save the first standard run before repeating it.
cp -R out/tuned out/initial-split
node tuned/compare.cjs measure
```

The measured run reused the prepared Shadow releases and port. Driver
names in these **new files** follow the original scripts. In `out/pages`,
`bplus` is the previous B+ and `optimized` is this change. In `out/tuned`,
`bplus` is the same previous build and `tuned` is this change. Results use
Node 26.12.1, V8 14.6.202.34-node.40, macOS 15.7.3, Apple M3 Ultra
(Virtual), Shadow 3.5.3, December 15, 2026. SHA-256 of the compilers follows.

| Build | Digest |
|---|---|
| Red-black | `31579b3e2f11ab41eea46f129ad4d32541070f54d1dffffd4d032f6b9888d779` |
| Prior B+ | `e60472db0c9d9f46a7c67fef04155fec64b5cfa436a6e7ead97df6097633563f` |
| New B+ | `02754368f66b875be94cc6493437345f157770289b4a0205acb64a80a8467d04` |

Both JavaScript checks passed. The compiler suite passed 288 tests with
four opt-in tests ignored. It includes the unchanged size guards, runtime
manifest, sliced programs, sorted constructors, representative lookup,
saved versions, custom comparators, and sequence protocol overrides.
Run from the repository root with

```sh
node tests/support/js_runtime.test.js
node benchmarks/bplus-tree/check.mjs
cargo test --locked --test compiler -- builtin_types:: runtime_slicing:: \
  sorted_contracts:: size_ratchet:: runtime_manifest:: core_factories:: \
  sorted_collections:: map_entries:: reduce_kv_entries:: runtime_map_traversal:: \
  runtime_set_traversal:: sequence_contracts:: sequences:: sequence_object_equiv:: \
  public_protocols:: --test-threads=8
```
