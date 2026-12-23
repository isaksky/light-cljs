# Allocation in ARM64 fragments (light-cljs-1305)

Reject the trial. It avoided 3.06% of AB dispatches and 3.50% on
Penpot Medium, but **work changed in 1 of 736 and 2,237 of 84,322 jobs**.
Medium also changed instruction counts in 49 jobs. Both recordings used
more peak memory. The lower elapsed times compare unequal work.

## Where parity failed

Count jobs from one at the application report before encoding the reply.
B is the control and T stages fresh references in Goose's argument bank.

| Tape | Steps B → T | Work B → T | First different work B → T |
|---|---:|---:|---|
| AB | 94,553,612 → 94,553,612 | 150,330,862 → 150,330,835 | #726 148,262,732 → 148,262,705 |
| Medium | 427,163,782 → 427,164,377 | 841,979,876 → 841,739,293 | #5,285 1,146 → 1,239 |

On Medium subtract each job's `jit::memory` from its OK usage, omitting
the initial OK, HOST and DROP frames. The remainders match through job
5,278. At 5,279 cache bytes are 297,709 / 298,990. Total usage changes
by +1,920 / −6,210,398 bytes. B drops 6,216,400 bytes at 5,285 instead.
Both spend 316 steps there. The first step mismatch is job 19,740
(2,989,548 / 2,989,682). This is consistent with a shifted collection
boundary in `application.goose`, which includes cache bytes in its test.
It does not isolate every discrepancy. No budget or schedule was adjusted.

## Native coverage

Use separate unprofiled -O0 diagnostics with `BBP_JIT=stats`. Count
nonportable dispatches at `at = pc; ran += 1`, hits and misses at each
allocating leaf return, and node kinds on commit. Sum the leaf's emitted
exit count on each attempt. Straight-line hits execute all these guards.
Miss totals are upper bounds. There were zero allocation preflight refusals
after the common fragment checks. These counts include existing guards.

| Metric | AB | Medium |
|---|---:|---:|
| Dispatches B → T | 37,140,881 → 36,003,448 | 182,768,939 → 176,366,780 |
| Allocation hits / misses | 93,715 / 681 | 689,665 / 59,702 |
| Guards on hits / maximum on misses | 2,422,201 / 8,853 | 13,962,143 / 699,787 |
| Closure / rest / other array / binding nodes | 19,356 / 51,565 / 24,198 / 0 | 253,449 / 196,323 / 287,333 / 213,573 |
| Allocating fragment steps | 1,666,761 | 11,870,720 |
| All fragment steps B → T | 40,720,378 → 42,258,475 | 145,114,491 → 153,026,165 |
| Emitted fragment bytes B → T | 327,816 → 333,996 | 823,296 → 848,336 |
| Recipe bytes T | 945 | 6,300 |
| Peak job-end JIT bytes B → T | 866,214 → 868,474 | 1,467,965 → 1,486,288 |

## Matched release runs

One checked warmup each, then BT, TB, TB, BT serially with JIT, calls,
fragments and snapshot wire on. Each cell gives wall/user/system seconds
from Darwin `/usr/bin/time -l`. Peak tree RSS in bytes equaled the sole
process peak throughout each row. Median paired elapsed changes were
−10 ms and −60 ms. This standalone replay establishes no win against V8.

| Tape | Side | 1 | 2 | 3 | 4 | Peak RSS |
|---|---|---|---|---|---|---:|
| AB | B | 0.92/0.90/0.01 | 0.92/0.89/0.02 | 0.91/0.89/0.01 | 0.94/0.92/0.01 | 54099968 |
| AB | T | 0.90/0.88/0.01 | 0.91/0.89/0.02 | 0.90/0.88/0.01 | 0.95/0.93/0.01 | 54116352 |
| Medium | B | 4.26/4.07/0.19 | 4.21/4.00/0.19 | 4.22/4.03/0.19 | 4.27/4.07/0.19 | 72679424 |
| Medium | T | 4.19/4.00/0.19 | 4.16/3.96/0.19 | 4.27/4.06/0.20 | 4.18/3.99/0.19 | 72777728 |

Every run passed the saved checkers for 1,143 and 108,989 replies,
including 406 and 24,666 HOST effects and 58 AB exports. Medium retired
384,822 / 385,572 provenance IDs. Diagnostic outputs matched each side's
release bytes, as did T with verify on. Output SHA-256 prefixes B/T were
`19c46f9666b3` / `862b47563adf` and `eb4084376065` / `f1b26531efc3`.
Profiles were `9c5b89b999c0` / `d5909556913a` and release binaries
`eccb36ffc21a` / `2efa3c397ec9`.

## Reproduction

Start with B at `298e3dc77b9b0ad2e62120296037c80cb69fabf7`. Follow the
[standalone build and tape recipe](baseline-tier.md#reproduction) for
both sides. Goose 5c0acb3, Apple clang 21, arm64 Darwin. Train each
side independently. Main, trainer and exported service SHA-256 prefixes
are `e4ff9f9e705a`, `c181374faa60` and `342d5f9a6605`.

To reconstruct T, use stage50 (manifest `1c662246fe71`) for the
allocation rules only. Keep B's installed-target and recursion checks,
fuel clamp, dispatch, service and thresholds.

* In jit_calls_plan, let only the outer Inline frame plan up to four
  fresh nodes, 16 fixed bank slots and one Rest of 0–16 actuals.
  Rest must be first. Track the live length as a numeric input, add
  it to variable work and reload it from argc minus skip (floor zero).
  Use `input` for **each fresh reference**, never a literal or emitted
  instruction. Reject out-of-heap object samples in type_test.
* Match by producer row. Allow ordinary non-class Function with
  captures, all three new binding modes with legal init/set/get,
  NewArray, tail-only AppendElement, length and literal dense reads.
  Forward the last binding row. Stop before unsupported writes.
  Each node, capture and append costs one extra work unit, length six.
  In jit_calls_emit add uses of payload and initialized binding rows
  so their last saves survive. Leave machine code generation unchanged.
* In jit, use u8 entry and exit depths and a one-based u16 recipe
  index. Charge and clear the recipe array with the fragment cache.
  In jit_fragments reject insufficient fuel, work, saved actuals,
  ownership, physical or logical row room including omissions and slack,
  pending fault or collection. For array growth require the shape cache,
  no prospective prototype watch and node top at least completed_end.
  Fill the private bank with object(node top + ordinal) and rest length.
  Only on success append saved actuals via add_values, fixed payloads in
  order and typed headers via append_node before returning to dispatch.
  Keep zero-capture starts. No helper can reclaim during commit.

Each 63-byte recipe stores four bounded 10-byte nodes (kind, producer,
flags, u32 function or mode, start, count, binding row), 16 u8 slot
indices, i8 rest index, u16 skip, u8 length row and a growth flag.
Verify retraces the recipe, checks live bank payloads and heap tops.
The focused offline debug JIT tests passed with verify, calls and
fragments on. Use callmeter51's allocation cases on independent heaps,
including moving collection, slack, limits, arity and late numeric miss.
Add repeated aliases and warm `[f=>[1,2,3,f(null)],v=>void 0]` with an
ordinary closure. Substitute an installed CellOf of the same function.
Require a nested allocating hit then a guard miss at fuel 256. Compare
frames, results, nodes, values, work, steps and cancellation faults at
cuts 8 through 15. These small tests did not predict replay parity.
