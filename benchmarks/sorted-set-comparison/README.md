# Sorted sets under two ClojureScript compilers

A companion experiment for light-cljs-1284. Both compilers build the same
ClojureScript workload for their own built-in sorted set and for
[persistent-sorted-set 0.3.1](https://github.com/tonsky/persistent-sorted-set/blob/0.3.1/src-clojure/me/tonsky/persistent_sorted_set.cljs)
(PSS), a B+ tree with arrays of up to 32 keys.

The [follow-up measurements](tuned/README.md) compare all three light
implementations and Shadow. The [first integrated results](integrated/README.md)
include application size and startup. This page preserves the red-black baseline
and describes the common harness. Running it uses the selected compiler's
current implementation.

**Baseline decision.** There is a strong case for compact storage and direct traversal
for large sorted collections. Keep the current default while testing a runtime
implementation against medium-size updates, comparator behavior, protocol
extensions, startup and compressed release size. PSS itself lacks some of
the built-in semantics, including support for nil keys and ISorted.

## Run

From this directory, with Babashka, Clojure CLI, a JDK, unzip, Node and the
release compiler built in the checkout, run

```sh
bb run.bb                 # both timing experiments
bb run.bb bench           # integer workloads only
bb run.bb keys            # alternate keys and comparators
bb run.bb profile         # V8 CPU profiles of PSS lookup and repeated removal
```

Set LIGHT to an absolute executable path to use another build. The first
run resolves the pinned dependencies. Generated files go under out/.
The checked-in captured/ directory holds the original run. JSON records
one median per process, in nanoseconds per operation or bytes per live key.
The key comparison arrays hold [build, hit, bytes] in that order.

## Observations

On 2026-12-15, Apple M3 Ultra (Virtual), macOS 15.7.3, Node 26.12.1,
V8 14.6.202.34-node.40. Local release executable at checkout b45191af9
and shadow-cljs 3.5.3. Both release builds use advanced optimization.

| 65,536 integer keys | light core | light PSS | shadow core | shadow PSS |
|---|---:|---:|---:|---:|
| Insert one at a time | 501.4 | 472.9 | 572.4 | 414.1 |
| Constructor via apply | 530.0 | 176.8 | 564.0 | 169.1 |
| Lookup hit | 275.8 | 260.6 | 185.8 | 195.6 |
| Delete half | 823.3 | 752.4 | 890.3 | 572.1 |
| Scan via seq | 35.2 | 9.6 | 42.5 | 13.5 |
| Reduce | 41.8 | 6.8 | 39.2 | 6.9 |
| First element from lower bound | 653.2 | 257.8 | 575.0 | 288.6 |
| Retained heap, bytes per key | 160.0 | 12.6 | 80.0 | 12.6 |

The same PSS implementation has similar retained size under both compilers.
The larger footprint of light's built-in set is consistent with storing
each red-black node as a map entry with a separate key/value array. Bulk
construction combines algorithm and layout differences. PSS sorts, removes
duplicates and builds leaves, while the built-in constructor inserts each
key. PSS also has a specialized reduce path. These gains cannot all be
attributed to the tree shape.

At 4,096 entries the light PSS incremental build, lookup and deletion cost
431, 183 and 513 ns per key against 275, 88 and 318 for light core. At 32
entries the lookup costs were 55 and 21 ns. See [all sizes](captured/medians.txt).
In a separate [key experiment](captured/keys.txt), large-set heap savings
also held for strings and objects. Changing from the default comparator to a
numeric subtraction function did little for PSS hits on light (241 to 247 ns).
This experiment counts identity matches, whereas the main one sums found keys.

The original report's 4.4x aggregate slowdown has not been reproduced in
these isolated operations. The largest light/shadow PSS ratio here is about
1.6x. The [CPU profiles](captured/profiles.txt) put roughly half the lookup
samples in compareKeys on light and a similar share in compare and defaultCompare
together on shadow. Repeated removals also spend time in array copying and
binary search. A hot comparator alone does not explain the compiler gap.

## Method and limits

- Seed 421, shuffled distinct integers. Duplicate inserts fold the range in
  half. Removal skips every other index. Repeated removal visits the full
  key set four times, with the final three passes hitting an empty set.
  Seeks read the first item at or above every sixteenth shuffled key.
- Each compiler and collection combination runs in a separate Node process.
  Rotate the starting combination per round. Use five processes per combination
  for the main suite and three per key type in the key experiment. In each
  process warm up twice and take the median of five batches. Report the median
  across processes. Small sizes repeat the operation within a batch. Machine
  load and JIT behavior can affect small differences.
- Keep data generation and result checks outside the timers. Validate sorted
  contents after both builds and removals, including persistence of the source.
  Check timed counts or sums and key identity for the alternate inputs.
- Measure heapUsed before and after retaining five independently constructed
  sets over the same existing keys, forcing GC twice at each boundary.
  This estimates live structure overhead. It excludes the keys themselves,
  peak construction memory, compiler memory and RSS.
- The library port in port.bb selects the JS array macro expansions, uses
  Array.isArray, inlines the hash cache and compares finite sequences as
  vectors in its equality shim. Neither shim is on the timed path. Shadow
  uses the original jar. The profile builds use readable names and include
  setup before a 3.5-second loop for the selected operation.
- This isolates operations inspired by the library stress tests. It omits
  the full randomized suite, four-million-element overflow case, retained
  historical versions and end-to-end DataScript workloads.

For map behavior and the cost of keeping earlier versions alive, see the
[standalone JS prototype](../bplus-tree/README.md). Its lookup test mixes
hits and misses. The two experiments use different sizes and call paths.
