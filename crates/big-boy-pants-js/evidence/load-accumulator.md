# A local accumulator after BBP's JIT (light-cljs-1301)

Keep the current interpreter. Reusing the Load lookahead removed 1.03%
of residual switches on AB and 1.63% on Medium. Median paired elapsed
changes were −1.09% and +0.62% respectively. Medium split two wins and
two losses. Peak RSS increased by 16 KiB on AB and 32 KiB on Medium in
every pair. Mach-O `__TEXT` grew by 16 KiB. These single-process service
replays establish no application result against V8.

## Matched releases

B is `2424dccd7`, T adds the accumulator. After a warmup each, run BT,
TB, TB, BT in fresh processes. Cells are elapsed/user/system seconds
from `/usr/bin/time -l`. Peak RSS in bytes was constant per row.
The runner had no children. No compilation overlapped timing.

| Tape | Side | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Peak RSS |
|---|---|---|---|---|---|---:|
| AB | B | .94/.92/.01 | .89/.87/.01 | .92/.90/.01 | .89/.87/.01 | 54,099,968 |
| AB | T | .90/.89/.01 | .90/.88/.01 | .90/.89/.01 | .89/.87/.01 | 54,116,352 |
| Medium | B | 4.14/3.96/.17 | 4.17/3.96/.19 | 4.04/3.88/.16 | 4.08/3.91/.17 | 72,679,424 |
| Medium | T | 4.22/4.01/.18 | 4.12/3.95/.16 | 4.11/3.92/.17 | 4.06/3.89/.17 | 72,712,192 |

Every run passed the saved checker. AB had 1,143 replies (406 HOST, 58
EXPORT), Medium 108,989 (24,666 HOST, no EXPORT). With JIT on or in stats mode, outputs matched
byte for byte across both sides and diagnostics, including usage and
DROP events (SHA-256 prefixes `19c46f9666b3`, `eb4084376065`).
AB also matched within off and verify modes. All JIT stats lines matched. Separate diagnostics agreed on each job's
steps and heap work just before reply encoding.

## Selection after fusion and native execution

The observer marked disjoint groups in validated v20 bodies at load,
install and thaw, stopping before incoming targets. It left dispatch and
depths intact. Each plan keeps the lower stack, consumes up to four new
words and four computations in at most 16 instructions, then stores,
returns, branches or publishes a call suffix. Fields require a live
ordinary own-shape hit. Counts below are visits after native probes.
Rows count actual interpreter switches. Ops estimate register instructions.
Writes count operand values in the matched prefix, excluding result
delivery. Publish counts words still required at the call.

| Tape | Group | Marked | Admitted | Rows | Ops | Writes | Publish |
|---|---|---:|---:|---:|---:|---:|---:|
| AB | Pure | 1,543,276 | 1,342,297 | 2,776,952 | 1,473,556 | 1,719,958 | 0 |
| AB | Field | 483,571 | 98,506 | 230,439 | 130,810 | 131,933 | 0 |
| AB | Call | 1,328,604 | 1,286,892 | 2,967,594 | 1,286,939 | 2,694,916 | 2,694,834 |
| AB | Both | 665,897 | 167,414 | 662,024 | 341,356 | 565,549 | 558,361 |
| Medium | Pure | 8,574,063 | 6,684,925 | 14,114,636 | 7,254,027 | 8,997,086 | 0 |
| Medium | Field | 2,103,859 | 767,500 | 2,039,024 | 917,077 | 1,271,526 | 0 |
| Medium | Call | 6,508,562 | 6,090,716 | 13,611,840 | 6,095,742 | 12,279,193 | 12,274,007 |
| Medium | Both | 3,353,726 | 418,638 | 1,578,228 | 848,691 | 1,350,912 | 1,342,840 |

Even with free misses, subtracting ops and one entry per admitted pure
group from rows leaves −38,901 switches on AB and +175,684 on Medium.
With all extensions, 12,998,173 / 62,320,515 producer checks (excluding
covered interiors) leave 509,239 / 2,266,412 net switches. Of
those checks 4,021,348 / 20,540,210 find a head and 1,126,239 /
6,578,431 then decline, including 713,882 / 3,334,533 field misses.
No span drift. These estimates explain the choice to reuse Load's
existing lookahead.

## Executed accumulator

In the unguarded inline Load arm, keep a non-hole local through
NotBranch, a non-BigInt null test (including inversion), or Const,
StrictEq, JumpUnless. Require unlimited mode and the existing three
spare steps, four for the inverted null test. The frame's validated
depth and maximum height guard remain in force. Keep every interior PC
executable. A direct jump there bypasses the optimization. Commit through
StrictEq before calling equal once, with the base’s work settlement and
clamp. Publish the boolean if the branch cannot run. There is no new
metadata, wire change or separate register interpreter.

| Counter | AB | Medium |
|---|---:|---:|
| Load lookaheads | 6,524,936 | 34,367,807 |
| Const / followed by StrictEq | 976,421 / 451,254 | 6,851,097 / 3,764,253 |
| Strict / null / negated hits | 170,925 / 131,920 / 79,322 | 1,928,581 / 712,379 / 339,241 |
| Lookaheads without a new hit | 6,142,769 | 31,387,606 |
| Switches before / after | 37,140,881 / 36,758,618 | 182,768,939 / 179,788,348 |
| Operand writes avoided | 553,188 | 4,909,172 |
| Jobs / steps / work | 736 / 94,553,612 / 150,330,862 | 84,322 / 427,163,782 / 841,979,876 |

Each hit saved one switch and one write, plus a second write for strict
equality. With exactly three steps after Load, 48 / 195 null tests saved
two more switches and writes each because the original ConstTest fell
back. No strict faults or cuts in these recordings. The trial can take
charged comparisons and wide indices outside the observer's pure plans.

## Reproduction

Verify the private `register52` manifest (SHA-256
`3760d90a036f705cbd73d1868a39c204084037ecbdf2ef61ef4fee02d3c3b15d`).
Apply only `runtime.patch` to B for T. Immediately before `equal`, insert
`if meter_probe(heap, left) { left -= ran; settle(job, ran, used); }`
as required by B's strict equality accounting.

Use Goose 5c0acb3 offline standalone `compiler_session.goose` with the
thin main, service JS `6ec7de7f9b5c` and Apple clang 21 on Darwin arm64.
Train each with `scripts/profile.bb` (`c181374faa60`) and rebuild with
its own `-fprofile-use` using `-O2 -ffp-contract=off -fno-strict-aliasing
-Wl,-stack_size,0x4000000 -lm -pthread`. B/T profiles were
`8724e9290ed4` / `b869dddc5594` and executables `af72b06a597f` /
`c90cbffef086`. Replace the first frame in recordings `697b3313215f`
and `70ef3e744335` with exported service `342d5f9a6605` to obtain
`e4e228456ec0` and `86cab0d1abbd`. Feed each to
`BBP_SNAPSHOT_WIRE=1 BBP_JIT=on BBP_JIT_CALLS=on BBP_JIT_FRAGMENTS=on
./run --application 67108864 1048576`. Run `verify10/check TAPE OUT REF`
(`7a17fe07bfe5`) with references `8f5fd7c2258c`, `837533982cb2`.

For counters use separate unprofiled `-O1` builds with `BBP_JIT=stats`.
Apply `observer.patch` alone to B and `counts.patch` to T, keeping B's
fragment signature and GetNamed guard. Log job.steps and heap.work at
the application report and count null hits with `left - ran == 3`.
Feed stderr to `bb --config empty.edn read.bb`. Compare JIT lines with
the releases in stats mode.

For focused debug runs, insert the functions from `tests.patch` before
`jit_tests.goose`'s main and run `register_conditions()` with JIT off
and verify. Compare every first cut with Portable single steps, including
frames, operands and work. The counted trial confirmed strict faults and
cuts at 5 and 9 remaining work units, and fallback with one stack word
free. Extra cases checked both paths of `x=>(x?3:x)===3?1:2` (observer
rejected the group crossing the target) and `x=>{let y=x*2;return
10+(y===6?1:2)}`. All four calls with 3, 5, 3, 4 hit the latter test
after lazy service install and agreed with a restored snapshot.
