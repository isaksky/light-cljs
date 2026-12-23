# Guarded predicate calls on ARM64 (light-cljs-1299)

Keep the existing dispatcher. The trial saved 10–30 ms on AB. Medium split
two wins and two losses, and used 3,768,320 more resident bytes (+5.18%)
in every pair. The trial increased the runner's Mach-O `__TEXT` from
4,210,688 to 4,243,456 bytes. These are single-process service replays.
They do not establish application performance against V8.

## Matched release samples

B is `01f2c1a3ad278da25cf58b596405a8aca4d3c8ea`, T adds the guarded
predicate trial. After one verified warmup per binary and recording,
run BT, TB, TB, BT. Each cell lists elapsed/user/system seconds from
`/usr/bin/time -l`. Each row's maximum RSS in bytes was identical across
all four fresh processes. The runner had no child processes.

| Replay | Side | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Peak RSS |
|---|---|---|---|---|---|---:|
| AB | B | .93/.91/.01 | .93/.91/.02 | .92/.90/.01 | .92/.90/.02 | 54,099,968 |
| AB | T | .90/.88/.01 | .91/.89/.01 | .91/.89/.02 | .91/.89/.02 | 54,034,432 |
| Medium | B | 4.22/4.02/.19 | 4.22/4.03/.18 | 4.16/3.98/.17 | 4.15/3.96/.18 | 72,679,424 |
| Medium | T | 4.13/3.94/.18 | 4.21/4.00/.19 | 4.27/4.06/.20 | 4.16/3.97/.18 | 76,447,744 |

The median paired elapsed change was −1.62% on AB and approximately zero on
Medium. All runs passed the saved reply checker, including 406 HOST
and 58 EXPORT replies among 1,143 on AB and 24,666 HOST among 108,989 on
Medium. Each side produced repeatable output. The checker allows compact
representations, usage and DROP scheduling to differ. Medium issued 83
DROP events on B and 82 on T.

## Actual native execution

Separate unprofiled `-O0` diagnostic builds counted emitted bytes at publication
(including shared entries), first hits per entry including alternate paths,
and predicate count per successful path. Exclude these runs from timing.
Each diagnostic output matched
its own release SHA-256 prefix, respectively `19c46f9666b3` and
`651a3747e0ef` on AB, `eb4084376065` and `ace37dd52064` on Medium.
Native steps sum successful fragments and whole calls. Numeric JIT
iterations were zero. The denominator is the sum of completed service
jobs' steps, sampled with heap work before encoding each response.

| Replay | Side | Active/compiled | Bytes | Hits | Guard misses | Native steps / VM steps | Work |
|---|---|---:|---:|---:|---:|---:|---:|
| AB | B | 518/518 | 337,536 | 2,635,840 | 192,851 | 43,083,731 / 94,553,612 (45.57%) | 150,330,862 |
| AB | T | 552/553 | 434,828 | 2,666,223 | 212,312 | 45,520,647 / 94,553,612 (48.14%) | 150,332,448 |
| Medium | B | 1,294/1,295 | 841,244 | 9,683,704 | 1,583,069 | 150,612,162 / 427,163,782 (35.26%) | 841,979,876 |
| Medium | T | 1,375/1,377 | 1,115,656 | 9,536,165 | 1,956,802 | 161,411,306 / 427,163,816 (37.79%) | 841,834,387 |

Count native predicate answers plus successful interpreter answers in the
same `runtime_value` family excluding `RuntimeKind`. A hit can answer several
predicates. Path steps include surrounding instructions and exclude skipped
JS bodies.

| T only | Active/compiled | Bytes | Hits | Misses | Path steps | Native answers / total |
|---|---:|---:|---:|---:|---:|---:|
| AB | 70/70 | 117,300 | 210,076 | 60,958 | 5,862,377 | 319,135 / 607,877 (52.50%) |
| Medium | 228/229 | 365,104 | 1,131,541 | 577,677 | 31,106,795 | 1,875,482 / 3,335,423 (56.23%) |

Medium reached the 1,280-fragment limit (B used 1,198), growing from
53 to 71 fragment pages. Its 31.11M predicate-path steps yielded just
10.80M additional native steps across all paths.

**Equal work remains unproven.** AB job 726 of 736 charged 1,586 extra
units with equal steps. On Medium, 95 of 84,322 jobs differed in steps
(+34 total) and 3,805 in work (−145,489 total). The first difference at
job 1,169 was 11,399/19,374 steps/work on B and 11,642/20,577 on T.
The counters cannot isolate scheduling and cache effects from accounting
errors. Reply agreement alone cannot establish equivalent charging.

## Reproduction

Use the private `predlower52` manifest (SHA-256
`e01e6c9c4a6872153c646253abdcb172c221fbd74ed48194c051072f8faa55b7`).
Apply only its runtime patch to B for pricing. Preserve the completed
method reset immediately before the new revision increment in
`install_intrinsics`. In the emitter's array overflow branch reject
`op.right >= 4096` before calling `slot_value`. Keep B's recursion
checks and exact metering. A hit guards the closure and live argument
reads and pays for Call once. It creates no callee frame.

Use Goose 5c0acb3 offline standalone output from `compiler_session.goose`
with the thin main and service JS `6ec7de7f9b5c`. Train each binary
independently with the same `scripts/profile.bb` (`c181374faa60`) and
Apple clang 21.0.0, `-O2 -ffp-contract=off -fno-strict-aliasing
-Wl,-stack_size,0x4000000 -lm -pthread`. Rebuild with each matching
`-fprofile-use` and check for profile warnings. SHA-256 prefixes for
B/T profiles were `2317be78f9da`/`f916128c6044` and executables
`3c147bb04a91`/`46995cedfc48`.

Both exports produced service image `342d5f9a6605`. Replace the first
length-prefixed frame in the AB and Medium recordings (`697b3313215f`,
`70ef3e744335`) with this image.
Replay the resulting tapes (`e4e228456ec0`, `86cab0d1abbd`) on stdin
with `BBP_SNAPSHOT_WIRE=1 BBP_JIT=on BBP_JIT_CALLS=on BBP_JIT_FRAGMENTS=on
./run --application 67108864 1048576`. Check each output with the
`verify10` checker `7a17fe07bfe5` and arguments TAPE OUTPUT REFERENCE,
using references `8f5fd7c2258c` and `837533982cb2` respectively.

For correctness, port the manifest’s live predicate tests into B’s
`jit_tests.goose`. The added assertion that a fragment crossed Call failed on B.
The trial passed Goose debug with JIT off, on and verify. Tests compared
Portable to ARM64 for direct and forwarded calls, same-function closure
substitution, prototype, dictionary, array and ownership mutations, smaller
floors, reinstallation, clearing, frame and stack margins, work faults and
cancellation PCs. Both recordings also passed T in verify mode. x86-64
emission was typechecked only.
