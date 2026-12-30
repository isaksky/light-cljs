# Persistent B+ trees versus light-cljs sorted collections on V8

The [runtime integration](../sorted-set-comparison/integrated/README.md)
now tests the set recommendation below. This page records the earlier
standalone experiment. On the integrated branch the red-black set adapter
passes an explicit sorted map to the positional set constructor.

**Original recommendation.** Test a runtime-integrated B+ set first
if large sorted collections matter in applications. At 100,000
entries the prototype won every timed operation. Map and set lookups
took 169 and 154 ns versus 449 and 440 ns. Retaining the latest tree
cost 41 and 22 bytes per entry versus 160 for either red-black tree.
Sets can omit the map wrapper and value storage entirely.

The tradeoff changes with size and history. At 32 entries incremental
map construction took 158 versus 77 ns per entry, and at 4,096 it was
still 26% slower. At 100,000, retaining each additional map version
cost 2,400 versus 1,926 bytes per remove/add pair. Sets were about even
on that measure. Copying wide arrays can offset the smaller live tree.

Before switching, repeat with the runtime's entry and sequence contracts,
real comparator and key distributions, and measure compressed release
size and startup. As a separate low-risk experiment, compare sorting and
packing via the existing red-black builder for known pure comparators.
Sorting changes comparator call order, which can be observable.

## Median B+ cost relative to red-black

Lower is better. A ratio of 1.00 means equal time or retained bytes.

| Operation | Map 32 | Map 4,096 | Map 100k | Set 32 | Set 4,096 | Set 100k |
|---|---:|---:|---:|---:|---:|---:|
| incremental | 2.06 | 1.26 | 0.64 | 1.27 | 0.90 | 0.50 |
| bulk | 0.99 | 0.69 | 0.35 | 1.09 | 0.66 | 0.30 |
| pack | 0.24 | 0.21 | 0.16 | 0.18 | 0.15 | 0.15 |
| lookup | 1.15 | 0.75 | 0.38 | 1.04 | 0.78 | 0.35 |
| replace | 0.73 | 0.95 | 0.44 | — | — | — |
| churn | 1.83 | 1.02 | 0.57 | 1.07 | 0.79 | 0.44 |
| remove | 1.23 | 0.95 | 0.40 | 0.80 | 0.79 | 0.33 |
| traverse | 0.59 | 0.67 | 0.48 | 0.37 | 0.43 | 0.36 |
| seek16 | 0.61 | 0.61 | 0.28 | 0.53 | 0.50 | 0.23 |
| retained B/entry | 0.24 | 0.25 | 0.26 | 0.13 | 0.14 | 0.14 |
| history B/edit | 1.65 | 1.24 | 1.25 | 0.86 | 0.90 | 0.99 |

This was one process on a shared virtual Mac, one seed per size, one
fanout and one Node version. Some short trials vary substantially with
V8 optimization and GC. Treat small differences as inconclusive. The
timings cover integer keys and values only. No compiler, library,
browser or application performance is inferred.

## Reproduce

Run from the repository root with Node. No packages, compiler build or
changes to the runtime are needed.

```sh
node benchmarks/bplus-tree/check.mjs
node --expose-gc benchmarks/bplus-tree/run.mjs > /tmp/bplus.tsv
cut -f1-6 /tmp/bplus.tsv
```

[Recorded samples](results.tsv) use the runtime at `b45191af9` on an Apple
M3 Ultra (Virtual), macOS 15.7.3 arm64, Node 26.12.1, V8 14.6.202.34-node.40.
The TSV gives medians, their ratio (B+ divided by red-black), the common
checksum and each implementation's samples in trial order.

## What is measured

[tree.mjs](tree.mjs) uses binary search over up to 32 keys per leaf or
32 child maxima per branch. Only leaves hold map values. Sets omit the
values array. Edits copy the search path, splitting on overflow and merging
or redistributing siblings on underflow. The forward cursor shares an
immutable path to the next sibling. The small size fits exactly one leaf.

[collections.mjs](collections.mjs) evaluates the checkout's
[js_runtime.js](../../runtime/js_runtime.js) with additional exports in memory.
Both use the runtime's default comparator. Lookup and edits call tree
functions directly, including the runtime set's actual conj slot and
disjoin function. The runtime set wraps a tree map and still dispatches
its edits through that map. Both scan via persistent cursors, reading fields
directly. The runtime uses its actual `sortedSeqFrom` and `treeSeqNext` on
the underlying map for both collections, skipping the set's lazy key
projection. The prototype skips runtime metadata, structural value equality,
protocol extensions, foreign constructors, hashing, map-entry objects,
reverse sequences and general ClojureScript seq behavior. Its comparator
must return a number. These differences affect time and space.

[run.mjs](run.mjs) shuffles even integer keys with xorshift32 seeded by
`0x5eed1234 ^ n`. Map values are `3*k+1`. Input construction is untimed.
All operations after construction use incrementally built trees.

- **Incremental** builds from empty via persistent inserts. **Bulk** takes
  the same shuffled keys or flat pairs through the runtime's
  original `buildSortedSet` / `buildSortedMap` (repeated tree insertion) and B+'s
  stable index sort, deduplication and packing. Both avoid variadic call
  limits. **Pack** isolates building from identical sorted unique flat
  pairs, including null set values, via the existing internal `treeOfPairs`
  and B+'s bottom-up builder. Bulk gains include the algorithm change.
- **Lookup** probes uniformly in [0, 2n), about half hits. **Replace**
  negates values for half the map keys in shuffled order. **Remove**
  deletes half the keys. **Churn** removes each of those keys and inserts
  its missing odd neighbor, preserving size. Each trial starts fresh.
- **Traverse** walks from zero through the last entry. **Seek16** starts at
  a random inclusive lower bound and reads up to 16 entries, stopping at
  the end. Each sample repeats 4,096 bounds eight times.
- Timing units are ns per input entry, query, replacement, removal,
  remove/add pair, traversed entry or whole seek window respectively.
  Each operation gets two warmups and seven measured trials, alternating
  which implementation runs first. Short jobs repeat within each sample.
  Forced GC precedes each sample outside the timer. Natural GC during
  timing counts. Reads hash consumed data inside the timer. Builds and
  edits check the last result's count and ordered digest after timing.
  Every checksum must agree across both trees and all trials.
- **Retained** measures the V8 heap delta per entry for independent
  incremental builds retaining only the final roots (at least 32,768
  entries total). **History** measures extra bytes per saved churn result
  with the original tree already live. It holds 2,048 successive roots,
  restarting from the original when the edit list runs out. Reference
  arrays are allocated before the baseline. Both readings use two forced
  GCs, one warmup trial and seven alternating measured trials. These
  deltas exclude discarded versions and temporary allocations. They
  measure neither peak memory nor allocation rate.

[check.mjs](check.mjs) checks both implementations against a sorted JS
Map model, rechecks retained versions after edits, drains packed and
incremental trees, checks B+ occupancy, child maxima and equal leaf depth,
and covers descending order and comparator-equivalent object keys. Equal
keys retain the first representative and maps take the last value.

## Related experiment

[Sorted sets under two compilers](../sorted-set-comparison/README.md)
compares each compiler's built-ins with the same ClojureScript B+ tree
library. It also tests string and object keys. The workloads differ,
so compare implementations within each experiment.
