# B+ follow-up on sorted sets and map traversal

**Recommendation.** Keep the revised B+ set for application-level checks.
The targeted small-set operations now beat the original red-black set.
A successful lookup among 32 keys took 17.72 ns, down from 27.45 in the
first B+ build and 20.26 in red-black. The 100-key deletion fell from
189.84 to 92.32 ns, below red-black's 111.01. Ordinary map walks returned
to within a few percent of their original cost. Keep the red-black map.

This run compares the built-ins in three light release builds and Shadow.
The [first B+ report](../integrated/README.md) and [original baseline](../README.md)
retain their measurements. The tables here use fresh, interleaved runs on
December 15, 2026, on an Apple M3 Ultra (Virtual), macOS 15.7.3, Node 26.12.1,
V8 14.6.202.34-node.40 and shadow-cljs 3.5.3. Lower is better.

## The reported regressions

Timings are median ns for a whole map walk, conversion or single removal,
or per hit for the 32-key set. The two changes compare the revised build
with each of its predecessors. Small differences can be JIT or machine noise.

| Operation | Red-black | First B+ | Revised | Shadow | vs RB | vs first B+ |
|---|---:|---:|---:|---:|---:|---:|
| keys-small | 59.74 | 68.92 | 59.42 | 67.40 | -1% | -14% |
| vals-small | 48.47 | 51.86 | 48.72 | 90.04 | +1% | -6% |
| keys-hash100 | 985.92 | 1212.52 | 997.39 | 5533.89 | +1% | -18% |
| vals-hash100 | 1172.77 | 1367.90 | 1199.44 | 5302.17 | +2% | -12% |
| into-vec-keys-small | 93.25 | 97.26 | 91.03 | 316.95 | -2% | -6% |
| disj-sorted-set-100 | 111.01 | 189.84 | 92.32 | 215.63 | -17% | -51% |
| 32-key lookup | 20.26 | 27.45 | 17.72 | 28.28 | -13% | -35% |

All five map medians improved over the first B+ build and landed within
2.4% of the red-black baseline. The ranges of the five processes overlap
the old ranges for each operation. The 100-key deletion is 51% cheaper
than the first B+ implementation and 17% cheaper than red-black. One
revised hash-key walk process took 1,753 ns against a 997 ns median. The
samples retain that outlier.

### What changed

- **Map projections.** The first B+ cursor shared generic stepping code
  with projections of array maps and hash maps. That made the map walk
  inspect both storage layouts and dispatch through the backing sequence.
  The hot `first` and `next` slots now read pairs or nodes on separate
  paths and keep the protocol checks. A direct call to the existing
  generic steppers alone recovered only part of the loss in local trials.
  The reduction loop uses the existing `hostExt.seq` flag and checks the
  entry slots and cache after callbacks. A sequence extension, an escaped
  dispatcher or a direct slot write can make this guard conservative,
  so code with extensions may take the general sequence path more often.
- **Persistent deletion.** Splitting 33 items into 16 and 17 left each
  finished page in an ascending build at its minimum occupancy. Removing
  one item from any such page required merging or redistributing siblings.
  Reusing the original root paid that cost each time. The extra item now
  stays on the completed side for either direction of monotone insertion.
  At 100 keys the old leaf lengths were 16, 16, 16, 16, 16, 20. The new
  lengths are 17, 17, 17, 17, 32. A single deletion touches just one leaf.
  The minimum occupancy remains 16. When both children of a root merge,
  the merged page becomes the root directly.
- **Lookup.** Lower-bound search previously continued past an exact match,
  then checked equality at the leaf. Binary search now returns the match
  or the complemented insertion index. A bound is the actual maximum key
  of its child, so lookup can immediately return that representative.
  Default numeric comparisons use the same ordering directly. Other types
  and custom comparators still call the comparator. The call count changes.

## Boundaries and large sets

The [boundary test](boundaries.cjs) uses the same release functions with
ascending insertion and 32,768 seeded random hits per size. It repeatedly
deletes one key from the original set with a reused one-element input to the
compiled removal loop and counts the result. This includes JS call overhead.
The control above uses a compiled loop over cyclic keys. The integer suite
below shuffles construction and progressively removes half the set.

| Operation | Red-black | First B+ | Revised | Shadow | vs RB | vs first B+ |
|---|---:|---:|---:|---:|---:|---:|
| 32 hit | 36.85 | 30.87 | 21.18 | 35.24 | -43% | -31% |
| 32 disj | 119.39 | 87.63 | 83.20 | 184.30 | -30% | -5% |
| 33 hit | 37.68 | 39.33 | 31.63 | 36.10 | -16% | -20% |
| 33 disj | 126.88 | 158.48 | 133.73 | 187.26 | +5% | -16% |
| 34 hit | 30.77 | 39.49 | 31.86 | 35.94 | +4% | -19% |
| 34 disj | 129.62 | 155.82 | 95.79 | 177.81 | -26% | -39% |
| 64 hit | 31.74 | 43.99 | 34.97 | 44.24 | +10% | -21% |
| 64 disj | 125.77 | 163.63 | 103.30 | 199.36 | -18% | -37% |
| 100 hit | 34.60 | 47.27 | 38.00 | 48.71 | +10% | -20% |
| 100 disj | 160.59 | 201.66 | 106.23 | 236.78 | -34% | -47% |
| 4096 hit | 95.07 | 80.50 | 70.68 | 105.31 | -26% | -12% |
| 4096 disj | 273.30 | 481.18 | 167.18 | 403.83 | -39% | -65% |

All 18 sampled sizes improved over the first B+ build on both operations.
At 4,096 keys, one deletion fell from 481 to 167 ns, below the original 273.
The first split is a remaining exception against red-black. With 33 keys,
one of the two pages must have exactly 16 keys. Deleting from that page
forces a merge, and the median was 5% above red-black. At 34 through 128
keys randomized hits still cost roughly 4–12% more than red-black in this
sweep. The extra level of the tree matters for these short searches.

### Shuffled integer sets

Units are ns per operation or element, except retained bytes per live key.
The workload forces two GCs at each boundary and retains five independently
built sets over existing keys. This excludes key storage and temporary allocation.

| Operation | Red-black | First B+ | Revised | Shadow | vs RB | vs first B+ |
|---|---:|---:|---:|---:|---:|---:|
| 4096 build | 296.50 | 225.52 | 231.77 | 384.19 | -22% | +3% |
| 4096 bulk | 309.82 | 152.66 | 154.57 | 355.60 | -50% | +1% |
| 4096 duplicates | 155.30 | 118.32 | 122.98 | 253.70 | -21% | +4% |
| 4096 repeat | 83.19 | 54.24 | 49.99 | 108.61 | -40% | -8% |
| 4096 get | 116.00 | 76.15 | 80.30 | 102.47 | -31% | +5% |
| 4096 remove | 329.46 | 186.94 | 185.30 | 424.76 | -44% | -1% |
| 4096 seq | 24.49 | 13.45 | 15.63 | 34.52 | -36% | +16% |
| 4096 reduce | 31.17 | 12.62 | 13.84 | 26.13 | -56% | +10% |
| 4096 seek | 570.15 | 439.45 | 427.08 | 529.46 | -25% | -3% |
| 65536 build | 604.81 | 276.49 | 286.47 | 633.24 | -53% | +4% |
| 65536 bulk | 611.61 | 223.66 | 216.71 | 638.45 | -65% | -3% |
| 65536 duplicates | 365.86 | 195.75 | 188.30 | 470.02 | -49% | -4% |
| 65536 repeat | 192.76 | 81.35 | 75.68 | 219.33 | -61% | -7% |
| 65536 get | 330.94 | 129.36 | 123.62 | 202.25 | -63% | -4% |
| 65536 remove | 921.12 | 322.42 | 311.87 | 958.26 | -66% | -3% |
| 65536 seq | 39.79 | 10.26 | 9.63 | 43.81 | -76% | -6% |
| 65536 reduce | 44.94 | 10.64 | 11.68 | 37.38 | -74% | +10% |
| 65536 seek | 769.21 | 436.78 | 428.08 | 614.23 | -44% | -2% |
| 65536 heap | 159.60 | 12.75 | 12.73 | 80.01 | -92% | 0% |

At 65,536 keys, the revised set retained 12.73 bytes per key against
12.75 in the first B+ version and 159.60 in the red-black version. It
beat both red-black implementations on every timed operation at that
size. Relative to the first B+ version, lookup and scan improved by 4%
and 6%, while insertion and reduction took 4% and 10% longer. The new
projection slots also cost more for some shorter B+ walks. Sequence scans
took 25% longer at 32 and 16% longer at 4,096 versus the first B+ build,
still taking 63% and 36% less time respectively than red-black.

### Side effects

| Operation | Red-black | First B+ | Revised | Shadow | vs RB | vs first B+ |
|---|---:|---:|---:|---:|---:|---:|
| sorted-map-assoc-100 | 96.62 | 95.37 | 98.42 | 207.60 | +2% | +3% |
| str-sorted-map-20 | 6229.33 | 6175.96 | 6503.73 | 20849.13 | +4% | +5% |
| into-sorted-map-small | 442.72 | 445.43 | 446.43 | 771.85 | +1% | 0% |
| 32 build | 116.28 | 72.49 | 66.60 | 177.61 | -43% | -8% |
| 32 bulk | 86.07 | 65.04 | 72.06 | 134.53 | -16% | +11% |
| 32 duplicates | 45.28 | 31.39 | 27.87 | 84.88 | -38% | -11% |
| 32 repeat | 28.69 | 16.73 | 14.84 | 48.70 | -48% | -11% |
| 32 remove | 93.01 | 55.46 | 54.40 | 151.18 | -42% | -2% |
| 32 seq | 51.60 | 15.08 | 18.88 | 46.67 | -63% | +25% |
| 32 reduce | 47.35 | 25.72 | 27.10 | 35.20 | -43% | +5% |
| 32 seek | 582.60 | 472.66 | 500.33 | 638.92 | -14% | +6% |
| default build | 602.57 | 294.51 | 293.95 | 672.29 | -51% | 0% |
| default hit | 318.36 | 128.20 | 124.72 | 227.21 | -61% | -3% |
| numeric build | 741.09 | 367.62 | 368.04 | 720.17 | -50% | 0% |
| numeric hit | 431.53 | 212.14 | 193.19 | 251.68 | -55% | -9% |
| string build | 737.69 | 474.86 | 474.64 | 903.59 | -36% | 0% |
| string hit | 470.36 | 290.25 | 265.32 | 422.62 | -44% | -9% |
| object build | 777.15 | 422.56 | 427.28 | 751.11 | -45% | +1% |
| object hit | 531.75 | 276.36 | 243.36 | 312.42 | -54% | -12% |

The sorted-map controls moved by 1–4% relative to red-black, with the
largest difference in string conversion. The alternate-key suite uses
65,536 keys and checks lookup identity. Default and string use the built-in
comparator, numeric uses subtraction, and object compares an integer field.
All four lookup medians improved versus both previous light builds. The
B+ store stayed near 13 bytes per key. Sorting, metadata, hash, equality
and other public semantics have regression tests. These timings cover only
the specified call paths.

## Advanced output

These are gzip level 9 bytes for the benchmark programs and smaller expressions.
See the size comparisons with [red-black](sizes-vs-redblack.tsv) and the
[first B+ version](sizes-vs-bplus.tsv) for raw bytes, Brotli 11 and Shadow.
The sizes include shared runtime code. The set compatibility example forces
the lazy red-black map view, which the timed operations leave unrealized.

| Program | Red-black | First B+ | Revised | vs RB | vs first B+ |
|---|---:|---:|---:|---:|---:|
| probe | 51449 | 50421 | 50448 | -1001 | 27 |
| keys | 48588 | 47763 | 47749 | -839 | -14 |
| sorted-set | 32213 | 31250 | 31259 | -954 | 9 |
| exposed-map | 22746 | 23442 | 23582 | 836 | 140 |
| sorted-map | 21163 | 20986 | 21092 | -71 | 106 |
| hash-set | 17175 | 17195 | 17195 | 20 | 0 |

The probe added 27 gzip bytes and saved 10 Brotli bytes versus the first
B+ build. It saved 1,001 gzip bytes and 809 Brotli bytes versus red-black.
Code using the public map view grew by 140 gzip bytes versus the first
B+ build. The editor chunk is 17,183 bytes against its existing 17,200-byte
ceiling.

## Independent checks

### Compiled lookup loop

The [compiled loop](verify/pages.cljs) repeats 4,096 random queries in
ClojureScript. This changes both the query stream and the call pattern
from the boundary test above. In two runs, revised B+ improved on the
first B+ lookup time at every sampled size in both insertion orders.
Compared with red-black, hits were consistently slower at the sampled
sizes from 33 to 128. At 33 shuffled keys, just after the first page
split, they took 58–61% longer. At 4,096 keys they took 21–23% less
time with shuffled insertion. The magnitude depends on the workload.

Median ns per successful lookup, in the [initial run](pages-initial.txt)
and [repeat](pages-repeat.txt), respectively.

| Insertion order and size | Red-black | First B+ | Revised |
|---|---:|---:|---:|
| Ascending 32 | 23.5 / 22.9 | 26.0 / 25.0 | 14.7 / 14.2 |
| Shuffled 32 | 15.1 / 15.7 | 25.2 / 25.9 | 16.8 / 16.1 |
| Shuffled 33 | 16.3 / 16.0 | 32.1 / 33.7 | 25.8 / 25.7 |
| Shuffled 100 | 22.3 / 23.0 | 37.0 / 39.2 | 27.7 / 30.6 |
| Shuffled 4096 | 72.0 / 77.0 | 62.8 / 65.9 | 55.6 / 60.8 |

The [driver](pages.cjs) rotates the builds across five processes per
build. Each process takes the median of five trials after two warmups,
checks the sums and verifies the original set after deletion. The logs
also include half-miss queries and deletion from a fixed root. Run the
following from the same directory with the variables in Reproduce set.

```sh
mkdir -p out/pages
for pair in "redblack:$REDBLACK" "bplus:$BPLUS" "optimized:$LIGHT"; do
  "${pair#*:}" release --entry verify.pages --source-paths tuned --no-cache > "out/pages/${pair%%:*}.js"
done
(cd out/pages && node ../../tuned/pages.cjs)
```

### Application size, startup and retained versions

The [generated application and history benchmarks](../integrated/extra/run.bb)
used the same three binaries, rotating the starting build each round.
To reproduce pairwise against the revised build, run
`BEFORE_LIGHT="$REDBLACK" bb integrated/extra/run.bb` and repeat with
`BEFORE_LIGHT="$BPLUS"`. These measurements cover Node on V8 only.

| Measurement | Red-black | First B+ | Revised |
|---|---:|---:|---:|
| Generated 50,073 lines, gzip bytes | 264813 | 264381 | 264312 |
| With explicit sorted sets, gzip bytes | 266191 | 266999 | 267061 |
| Import with sets, ms | 33.3 | 33.3 | 33.4 |
| Through first result with sets, ms | 125.6 | 125.3 | 125.2 |
| Retained bytes per delete/insert pair | 2016 | 1744 | 1744 |
| Time per delete/insert pair, ns | 1982 | 729 | 668 |

With sorted sets the revised app grew 870 gzip bytes (0.33%) versus
red-black and remained below Shadow's 281,994 bytes. Startup quartiles
overlapped across 21 fresh processes per build. The retained-version test
keeps 8,192 successive versions of a 100,000-key set alive. Across seven
processes the median incremental heap cost fell 13.5% versus red-black.
This measures shared history separately from the single-set footprint.

## Reproduce

Use the [benchmark prerequisites](../README.md#run) with saved release
executables for the original red-black version (`b45191af9` or `253da5a4b`
with identical runtime sources) and the first B+ version (`5612d05a6`).
From the repository root, run

```sh
cargo build --locked --release
export LIGHT="$PWD/target/release/light-cljs"
export REDBLACK=/absolute/path/to/redblack
export BPLUS=/absolute/path/to/bplus
cd benchmarks/sorted-set-comparison
node tuned/compare.cjs
```

The measurements used binaries with the following SHA-256 digests.

| Build | SHA-256 |
|---|---|
| Red-black | `31579b3e2f11ab41eea46f129ad4d32541070f54d1dffffd4d032f6b9888d779` |
| First B+ | `45cfd9d326047f59583de10b68f10512399b817d7dbe4cd9d3d1483658ed1134` |
| Revised | `e60472db0c9d9f46a7c67fef04155fec64b5cfa436a6e7ead97df6097633563f` |

The [runner](compare.cjs) accepts `prepare`, `compile` and `measure` separately.
It writes to `out/tuned/` and the existing ignored build directories. It
uses the original [integer](../run.cjs), [key](../keys.cjs) and
[core-ops](../../core-ops/README.md) harnesses. The four builds rotate
starting position each round, with a fresh Node process per build. Results
are medians of five process medians, three for alternate keys. Each process
times five rounds after warmup. Controls use the original nine-operation
selection, seed 7 and scale 1, with equal checksums across processes.
Integer and key experiments use seed 421 and two warmups. Boundaries use
seed 421 and three warmups. See [all medians](medians.tsv) and
[per-process samples](samples.json).

The focused regression run passed 287 compiler tests with four opt-in tests
skipped. Both JavaScript checks passed. It includes manifest and unchanged
size guards, minimal cursor slices, overrides installed during reduction,
stored representatives and shared pages in both insertion directions.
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
