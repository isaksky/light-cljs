# Persistent B+ sorted maps in the light-cljs runtime

The storage benefit depends on which API reads the map. At 32,768 integer keys, keeping only the latest version used **32.3 bytes/key** with B+ pages versus **160.0** with the baseline. Retaining every 32nd update reduced that advantage to 781.3 versus 1,137.6 bytes/key. After one range scan the candidate held both representations and used **192.3 bytes/key**.

For all three large key types, bulk construction took 33–44% less time, successful lookup took 21–33% less, and reduce-kv took 51–56% less. Incremental insertion took 21–38% more time, and overwriting existing keys took 3–19% more. Deletion was close for large strings and keywords. The first bounded scan on a fresh large version took 0.94–1.10 ms with the prototype versus 12–25 µs with the baseline. Repeating the scan on the same version took about 7–8 µs on both. Frequent scans after edits therefore change both the time and heap tradeoff.

The generated map application grew by 954 gzip bytes (0.37%) and 922 Brotli bytes (0.47%). The unchanged control also grew by 924 gzip bytes. Median time to the map application's first result was 109.8 ms at baseline and 111.9 ms with B+ pages. These startup samples and this single generated application support a narrower conclusion than the direct heap and scan measurements.

[Raw operation, heap and probe startup samples](samples.json) · [Generated application sizes and startup samples](application.json) · [Verification and bundle hashes](verification.txt)

## What the prototype changes

Built-in `sorted-map` and `sorted-map-by` store keys and values in separate arrays in leaves of up to 32 entries. Branches store the maximum key of each child. Association copies the search path and splits overfull pages. Deletion merges or redistributes underfull neighbors and collapses a one-child root. Bulk construction stably sorts input indices, groups comparator-equivalent keys and distributes entries evenly over leaves. It keeps the first key object, preserves the previous value object when an update compares equal, and uses nil for a missing final value. The implementation follows [the standalone B+ tree](../bplus-tree/tree.mjs) and reuses the [integrated sorted set](../sorted-set-comparison/integrated/README.md)'s binary search.

Lookup and ordered, early-terminating `reduce-kv` read the pages directly. Operations that expose entries or nodes, including `find`, `seq`, `rseq`, `.-tree` and range scans, build a balanced red-black tree in O(n) on first use. Each version caches its view. A subsequent scan seeks in that cached tree, and metadata copies share the view. A public `PersistentTreeMap.` retains its supplied comparator, tree, count, metadata and hash and continues to use the existing red-black paths.

The prototype preserves a node's identity between a map's sequence and its lookup by `find`. Its projected tree can have a different root, coloring and child topology from the baseline's insertion-shaped tree. An edited map builds its own projection, so callers that observe node sharing between versions can see a difference. Comparator invocation order/count changes for bulk construction, search and updates. Comparators with observable side effects or unstable ordering can distinguish the implementations.

## Measurement method

Both compiler binaries were built from baseline `4cab6e6a8b490984f890a46d2d9d7840965cfb04` with Cargo's release profile and default BBP macro host. The candidate includes this commit's runtime changes. Both compile the same [ClojureScript](src/sorted/maps.cljs) with release's advanced optimization, cache disabled. Measurements execute the resulting JavaScript on Node 26.12.1, V8 14.6.202.34-node.40, arm64, Apple M3 Ultra (Virtual), macOS 15.7.3 (24G419), rustc 1.101.0. Compiler time is outside the measurements.

The [driver](run.cjs) reuses the sorted-set benchmark's Fisher–Yates shuffle (seed 421). Integer, fixed-width string and interned keyword keys have the same order and are prepared before timing. The value is the insertion index. Each variant, key kind and size runs in its own process. Build starts empty, bulk uses `(apply sorted-map pairs)`, get hits every key, assoc updates every value, dissoc removes every other key, and reduce-kv sums all values. The bounded scan starts at the midpoint and visits up to 32 entries. Warm scans reuse a single projected version. Cold scans time the first query of each freshly built map. Construction is outside the scan timer.

Raw operation samples are ns per inserted, looked-up, updated, removed or reduced entry. Range samples are ns per whole query. The driver warms each path twice, then takes five samples (five fresh versions for cold ranges). It checks returned counts and sums outside the timed region. Heap uses three double-GC measurements per cell, in bytes per final live key, with input keys already allocated. Each copy starts fully built and undergoes n value replacements. Latest keeps the final map, retained keeps every 32nd edit plus the final map, and projected keeps the final map after one range scan. For n=32, retained holds two maps. Heap deltas and small timing differences reflect VM noise.

Startup uses 15 alternating fresh processes per variant with Node's compile cache disabled. The timer starts inside Node before loading the compiled module. The second endpoint includes the first checked result. The [application fixture](application.bb) uses the repository's seed-42, 50,073-nonblank-line generator, both unchanged and with a map workload added to main. The application driver checks for identical output on every run. Compressed sizes count only the advanced JavaScript bundle, using gzip level 9 and Brotli quality 11.

## Reproduction

From the repository root, build the parent and candidate in separate checkouts. Both use `cargo build --release --bin light-cljs`. Set `BASE` and `CANDIDATE` to the absolute executable paths.

```sh
D=$(mktemp -d)
B=benchmarks/sorted-map-comparison
"$BASE" release --init-fn sorted.maps/main --source-paths "$B/src" --no-cache > "$D/base.cjs"
"$CANDIDATE" release --init-fn sorted.maps/main --source-paths "$B/src" --no-cache > "$D/candidate.cjs"
bb "$B/fixtures.bb" "$BASE"
bb "$B/fixtures.bb" "$CANDIDATE"
node "$B/run.cjs" "$D/base.cjs" "$D/candidate.cjs" > "$D/samples.json"
bb "$B/application.bb" "$BASE" "$CANDIDATE" "$D/generated"
node "$B/application.cjs" "$D/generated" > "$D/application.json"
```

## Verification

The [verification log](verification.txt) records the following runs. The compiled API probe also checks 2,049 shuffled inserts and deletes against a JavaScript Map oracle, rechecking every key in historical snapshots. The bulk-build checks delete all entries in descending order at 12 sizes spanning leaf and branch boundaries. Comparator-equivalent keys are exercised both in a bulk constructor and inside a 1,100-entry descending map.

The public-constructor probe checks a supplied JavaScript node by identity, a deliberately supplied count of 9 for one node, a cached hash of 17, and the count after an edit. The sequence probe reconstructs a public tree-map sequence from its stack. The comparison found the baseline exposes key 1 at the root for ascending input 1, 2, while the candidate exposes key 2. In a seven-key map, replacing key 7 preserves the baseline entry object for key 1. The candidate returns a new entry for key 1 in the edited version.

```sh
cargo test --test compiler sorted_ -- --test-threads=1
cargo test --test compiler runtime_manifest::
node benchmarks/bplus-tree/check.mjs
```

The sorted suite passed 12 active tests, including the upstream bodies on BBP and Node. The manifest suite passed 21 active tests. The pinned-reference comparison and unit-size printer are ignored by those suites. The standalone tree check passed. Both release compilers separately ran all 18 repository sorted-collection fixtures on Node with assertions explicitly enabled.

## Medians

Each cell gives baseline / candidate. Timing columns through reduce-kv use ns per entry. Scan columns use µs per complete query.

| Keys | n | Insert | Bulk | Get | Assoc | Dissoc | Reduce-kv | Warm scan | Cold scan |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| integer | 32 | 122.7 / 179.6 | 98.2 / 75.2 | 25.6 / 22.7 | 99.9 / 59.8 | 142.8 / 114.7 | 13.3 / 9.7 | 4.6 / 4.8 | 3.6 / 8.9 |
| string | 32 | 163.6 / 228.3 | 149.1 / 119.1 | 61.0 / 54.4 | 125.1 / 101.4 | 162.8 / 139.3 | 13.2 / 10.9 | 4.9 / 4.7 | 3.9 / 9.2 |
| keyword | 32 | 184.5 / 245.6 | 150.5 / 157.2 | 85.3 / 80.1 | 147.8 / 125.3 | 187.7 / 162.9 | 17.9 / 9.6 | 5.1 / 4.9 | 3.8 / 9.3 |
| integer | 4096 | 298.7 / 470.7 | 306.5 / 172.6 | 46.8 / 45.6 | 269.9 / 274.8 | 394.7 / 358.4 | 11.8 / 6.4 | 6.9 / 7.6 | 7.5 / 160.2 |
| string | 4096 | 482.2 / 654.1 | 446.1 / 325.8 | 222.0 / 205.8 | 406.2 / 435.7 | 515.4 / 552.3 | 12.9 / 6.4 | 7.7 / 8.4 | 11.6 / 510.6 |
| keyword | 4096 | 614.9 / 655.3 | 468.7 / 381.6 | 336.5 / 265.5 | 452.5 / 478.6 | 617.0 / 604.5 | 12.4 / 6.6 | 8.1 / 9.0 | 11.1 / 285.9 |
| integer | 32768 | 401.7 / 554.4 | 393.4 / 220.5 | 163.8 / 110.1 | 389.4 / 464.3 | 529.2 / 479.8 | 14.0 / 6.1 | 7.2 / 6.8 | 12.4 / 1013.0 |
| string | 32768 | 628.6 / 813.9 | 633.4 / 426.2 | 394.0 / 312.7 | 637.2 / 698.7 | 767.4 / 761.8 | 14.2 / 6.3 | 7.6 / 7.0 | 19.8 / 938.6 |
| keyword | 32768 | 745.4 / 901.3 | 747.4 / 481.1 | 521.7 / 409.0 | 766.1 / 792.8 | 902.1 / 882.6 | 13.4 / 6.5 | 7.6 / 7.7 | 24.5 / 1103.9 |

Median retained bytes per final live key.

| Keys | n | Latest | Every 32nd edit | Latest after scan |
| --- | --- | --- | --- | --- |
| integer | 32 | 161.2 / 32.4 | 318.6 / 46.2 | 161.9 / 191.8 |
| string | 32 | 162.9 / 32.4 | 318.6 / 46.2 | 161.9 / 207.8 |
| keyword | 32 | 162.9 / 32.4 | 318.6 / 46.1 | 163.1 / 207.8 |
| integer | 4096 | 160.1 / 32.5 | 842.8 / 438.3 | 160.1 / 193.0 |
| string | 4096 | 160.1 / 32.5 | 842.8 / 438.2 | 160.0 / 208.7 |
| keyword | 4096 | 160.1 / 32.5 | 842.8 / 438.2 | 160.0 / 208.9 |
| integer | 32768 | 160.0 / 32.3 | 1137.6 / 781.3 | 160.0 / 192.3 |
| string | 32768 | 160.0 / 32.3 | 1137.6 / 781.3 | 160.0 / 197.3 |
| keyword | 32768 | 160.1 / 32.3 | 1137.6 / 781.3 | 160.0 / 197.4 |

Bundle sizes in bytes and fresh-process startup in ms.

| Fixture | Variant | JS | Gzip | Brotli | Load | First result |
| --- | --- | --- | --- | --- | --- | --- |
| API probe | base | 132299 | 36620 | 32121 | 4.0 | 4.2 |
| API probe | candidate | 134689 | 37446 | 32958 | 4.0 | 4.3 |
| control | base | 1034606 | 260499 | 195605 | 27.7 | 103.8 |
| control | candidate | 1037013 | 261423 | 196350 | 27.9 | 102.8 |
| maps | base | 1037418 | 261357 | 196221 | 28.7 | 109.8 |
| maps | candidate | 1039817 | 262311 | 197143 | 28.9 | 111.9 |
