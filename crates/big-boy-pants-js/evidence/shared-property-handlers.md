# Sharing own and inherited property lookups on ARM64 (light-cljs-1304)

Reject this layout. It saved 156 KiB per admitted heap and 176 KiB of
peak RSS on both recordings. Penpot Medium slowed in three of four pairs
(median paired change +45 ms). AB timings were mixed. Moving own probes
to the smaller shape table saved millions of parent decodes but increased
shape-chain walks. The measurements are standalone service replays.
They do not establish an application speedup or a comparison with V8.

## What changed

Start at `2aee9e8b774f23d0a3d91d9d68ef87795ebb4ac4` (B). The maps51
proposal predates completed-demand reuse in `01f2c1a3a`. That change
already uses folded watch bits for selectors and methods inside
the 16 KiB name allowance. Keep those guards, the existing prototype
bitmap and epochs, primitive wrapper proofs, native plans, field sites
and dictionary hints. In particular, completed methods still depend
on the operation, descriptor, arity, lexical state and actual parent.
Even a dictionary receiver needs watches on the prototypes visited.

Goose packs the three tables into **508 KiB** on B, below the proposed
544 KiB estimate. Collection clears shape and field sites and advances
the prototype epoch. It does not ordinarily clear the prototype table.

| Table | B rows × bytes | T rows × bytes |
|---|---:|---:|
| FieldSite | 8,192 × 31 | 8,192 × 31 |
| ShapeSite | 4,096 × 17 | 4,096 × 14 |
| ProtoSite | 8,192 × 24 | 2,048 × 24 |
| All fixed tables at admission, bytes | 668,800 | 509,056 |

To reproduce the trial (T), change only the two runtime modules below.

1. In `source_vm.goose` narrow ShapeSite.count to u8. In shape_find
   publish a positive result only when e.count fits (shaped nodes cap
   at 64). Keep the full i64 key_word, u32 shape, attributes and zero
   count for absence. Set proto_sites_len to 2048. Keep both hashes.
2. In `compiler_intrinsics.goose` extract the kind and lazy-closure
   checks at the top of data_slot_slow into an inline predicate. Admit
   Object, Array, Collection, Builtin and Closure with the original
   virtual-key exclusions. Check this before any cached result.
3. For string keys and object receivers, require both full tables,
   no pending fault and a shaped receiver. Move the shaped own probe
   from data_slot_slow to data_slot before computing parent_tag.
   Shape zero proves absence. Otherwise probe shape_index(shape, sid),
   comparing both fields and falling back to shape_find on collision.
   For a positive count read shaped_value from the live receiver at
   count minus one and return a hole for accessors.
4. On own absence use proto_index(0, parent_tag, sid). Check the key,
   proto_epoch, parent tag and proto_meta(0, mode, receiver.kind) for
   Inherited or Absent. Leave primitive_lacks keyed by wrapper shape.
   Drop Own publication. On a miss keep the original four-hop loop,
   skipping just the receiver's own lookup for nonnegative indices.
   Use find_own on every remaining node after the predicate and watch
   checks. Publish only on a valid index, cacheable edge and successful
   watches. Keep the negative-index path starting at the receiver.
   Do not alter admission, retention accounting, clearing or restore.

## Measured work

Use separate unprofiled `-O0` diagnostic builds of the standalone C
output. Count data_slot entries, parent_tag evaluations inside that
function, returns from the inherited/absent hit branch and calls to
data_slot_slow. In shape_find count entries to the cache-miss loop and
nonzero rows examined in that loop across **all** callers. Count
bump_proto_epoch and rewrite_job entries separately. Read cumulative
counters at the last job report. Compare job.steps and heap.work
before reply encoding on every job.

| Replay | Side | Calls | Parent tags | Parent hits | Slow calls | Shape walks | Rows | Epoch bumps | Rewrites |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| AB | B | 13,217,445 | 12,708,374 | 5,260,940 | 514,952 | 37,412 | 521,394 | 48 | 11 |
| AB | T | 13,217,445 | 5,264,306 | 5,232,411 | 540,860 | 289,487 | 2,294,215 | 48 | 11 |
| Medium | B | 34,024,425 | 33,308,361 | 15,567,275 | 771,665 | 310,297 | 3,097,586 | 195 | 121 |
| Medium | T | 34,024,425 | 15,594,420 | 15,483,145 | 826,863 | 708,116 | 5,283,108 | 195 | 121 |

The extra shape walks exceeded the number of additional slow calls.
The old own and inherited hits could both skip shape_find altogether.
T has to establish absence even on a parent hit. The counters show
more work in that lookup, without establishing its exact timing cost.
Rewrites are included in epoch bumps. The two sides matched job by
job on AB (736 jobs, 94,553,612 steps, 150,330,862 work) and Medium
(84,322 jobs, 427,163,782 steps, 841,979,876 work). Each diagnostic
output was byte-identical to the corresponding release output.

## Matched release replays

Train each release independently with the same synthetic trainer using
[the baseline build and replay recipe](baseline-tier.md#reproduction).
Use Goose 5c0acb3 (runtime 792e0c2989de), Apple clang 21.0.0,
arm64 Darwin, main `e4ff9f9e705a`, service JS `6ec7de7f9b5c` and
trainer `c181374faa60`. Profile SHA-256 prefixes B/T were
`1e53f0a00a0c` / `315394112cfa`, executable prefixes
`5dfe3950b494` / `f0ef27aa5d85`. Both exported service `342d5f9a6605`.
Replace frame one to get AB `e4e228456ec0` and Medium `86cab0d1abbd`.
Run with snapshot wire, JIT, calls and fragments on and
`--application 67108864 1048576`. After one warmup each run BT, TB,
TB, BT. Each cell shows elapsed/user/system seconds from Darwin
`/usr/bin/time -l`. No child processes ran, so peak tree RSS and
the sum of process peaks coincide. RSS was constant per measured row.

| Recording | Side | 1 | 2 | 3 | 4 | Peak RSS bytes |
|---|---|---|---|---|---|---:|
| AB | B | .92/.90/.02 | .91/.89/.02 | .91/.89/.02 | .92/.90/.02 | 54,099,968 |
| AB | T | .91/.89/.02 | .92/.89/.02 | .93/.90/.02 | .92/.90/.02 | 53,919,744 |
| Medium | B | 4.22/4.03/.18 | 4.24/4.05/.18 | 4.24/4.04/.19 | 4.15/3.97/.17 | 72,679,424 |
| Medium | T | 4.26/4.07/.19 | 4.30/4.08/.20 | 4.23/4.04/.19 | 4.20/4.01/.18 | 72,499,200 |

Check each output with verify10/check `7a17fe07bfe5` against AB
`8f5fd7c2258c` and Medium `837533982cb2`. AB passed 1,143 replies
(406 HOST, 58 EXPORT), Medium 108,989 (24,666 HOST). Compare B and T
by hashing frame ordinal, kind, length and body, including usage except
on OK and EXPORT. All matched including the 1 and 83 DROP frames.
Every OK and EXPORT reported exactly 159,744 fewer bytes on T. Raw
output SHA-256 prefixes B/T were `19c46f9666b3` / `de05333adefc` and
`eb4084376065` / `8f03ac1d6a30`.

## Focused checks on the discarded trial

Repeat both recordings with `BBP_JIT=verify`. Both sides reproduced
their timed outputs with 2,418,702 AB and 9,292,693 Medium fragment
hits. The field plans and their charges stayed unchanged.

Use offline Goose check and debug builds with JIT verification, calls
and fragments on. In slot_tests give two ordinary objects the same
parent holding k = 1. Give only the second an unrelated x field. Warm
k on the first, replace just the cached result with 42 and read k on
the second. B returned 1 and failed the marker assertion. T returned
42, then returned its own 2 after shadowing. Change the parent to 3,
delete the shadow and reintroduce k = 1 on the dictionary receiver.
Check the parent write invalidated the marker on the first receiver
and the second read 3 then 1. Inspect actual ShapeSite entries for own
hits and zero-shape ProtoSite entries for parent hits. Exercise stale
parent tags, epoch wrap, live accessor replacement, proxy refusal,
symbol attributes, the fourth slot shared between an indexed and a
plain object, and all four finite-work cuts.

In cache_limits_tests add data_slot assertions beside the fork_cache
field reads of 41 before collection, 77 after mutation, 41 after worker
restore and 42 after a watched write. Exercise admission and eviction,
relocation, lazy-function and array-length charges, and the existing
finite cuts. Run completed_demand_tests unchanged for the overlapping
method guards. These focused checks passed. The trial and test edits
were discarded together.
