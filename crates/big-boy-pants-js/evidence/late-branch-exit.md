# Late Boolean exits on ARM64 (light-cljs-1303)

Reject the trial. Peak RSS rose 32 KiB on AB, 64 KiB on Medium and
16 KiB on Logseq. AB slowed in both orders. At equal work, recovery on
Logseq cost 20 ms in one order and saved 90 ms in reverse. Two pairs
cannot resolve small differences. These standalone service replays
establish no application result against V8.

## Native exits

Tag a primary's first proven Boolean `CheckWord` after eight pure forward
steps. An eight-byte stub returns a map index plus two. Preserve ordinary
alternate learning, probing and disabling. Only on fallback, copy up to
eight still-rooted entry words in parallel, restore depth, debit helper
work and return the opposite PC and pending steps. No helper runs again.
Charge up to 64 session-owned 30-byte maps plus code and tail growth.
Drop maps with the cache.

The private `maglev51` study inferred a third path from independent
counts. We observed **24,706** recoveries in Logseq function 1858
from relative PC 4 to 51, skipping ten steps of dispatch after a call.
All sites together saved 0.074% of remaining Logseq switches.

| Recording | Maps / after call | Tagged full hits | Guard exits | Alternate hits kept | Blocked | Recovered / after call | Steps recovered | Switches saved / original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| AB | 6 / 3 | 27,924 | 3,013 | 2,819 | 0 | 194 / 194 | 1,966 | 1,219 / 37,140,881 |
| Medium | 10 / 4 | 199,681 | 2,254 | 1,963 | 1 | 290 / 198 | 2,938 | 1,983 / 182,768,939 |
| Logseq | 10 / 4 | 184,635 | 32,862 | 3,017 | 6 | 29,839 / 24,849 | 293,273 | 144,352 / 196,308,229 |

“After call” classifies the preceding opcode. The table counts actual
returns, including 24,694 recoveries after a second miss on Logseq
(zero on AB and Medium). Count dispatches at `at = pc; ran += 1` for
native backends and subtract commit from observe. Full fragment hits
stayed at 2,418,702 / 9,292,693 / 8,258,285 across off, observe and
commit. Executable pages stayed at 21 / 53 / 47. Maximum JIT bytes at
job reports rose by 180 / 300 / 300.

Compare job steps and heap work before reply encoding. Observe and
commit matched every job and produced byte-identical streams. Off to
commit steps matched throughout (94,553,612 / 427,163,782 / 426,094,200).
Work changed on 0 of 736, 170 of 84,322 and 7 of 66,862 jobs
(150,330,862 unchanged, 841,979,876 to 841,979,865 and 747,661,525 to
747,661,522). Those differences were already present with publication
alone. Use P versus T below to isolate recovery at equal work.

## Release cost

B is base. T enables recovery. P runs the same binary as T with
`BBP_PUBLISH_ONLY=1` read at cache open to skip only the final
`resume_branch` call. After a warmup per side, run BT then TB,
separately PT then TP. Cells show elapsed/user/system seconds
from Darwin `/usr/bin/time -l`. Each process ran alone without children,
so its peak resident bytes equal both tree peak and sum of peaks.
Mach-O `__TEXT` grew from 4,210,688 to 4,227,072 bytes.

| Recording | Side | First pair | Reverse pair | Peak RSS |
|---|---|---|---|---:|
| AB | B | 0.92/0.90/0.01 | 0.93/0.92/0.01 | 54,099,968 |
| AB | T vs B | 0.94/0.92/0.01 | 0.96/0.94/0.01 | 54,132,736 |
| AB | P | 0.90/0.88/0.01 | 0.93/0.91/0.01 | 54,132,736 |
| AB | T vs P | 0.92/0.90/0.01 | 0.92/0.90/0.01 | 54,132,736 |
| Medium | B | 4.32/4.12/0.19 | 4.24/4.05/0.19 | 72,679,424 |
| Medium | T vs B | 4.23/4.04/0.19 | 4.28/4.08/0.20 | 72,744,960 |
| Medium | P | 4.26/4.06/0.19 | 4.24/4.03/0.19 | 72,744,960 |
| Medium | T vs P | 4.22/4.03/0.19 | 4.24/4.05/0.18 | 72,744,960 |
| Logseq | B | 3.87/3.72/0.15 | 3.93/3.78/0.15 | 75,677,696 |
| Logseq | T vs B | 3.87/3.73/0.14 | 3.87/3.73/0.14 | 75,694,080 |
| Logseq | P | 3.83/3.68/0.14 | 3.94/3.80/0.14 | 75,694,080 |
| Logseq | T vs P | 3.85/3.71/0.14 | 3.85/3.70/0.14 | 75,694,080 |

The synthetic hit loop used offline release `goose build` without
profile training. Use the first post-call state in tests.patch, reset local
0 to the callee and PC to 3 and call `hot_fragment` with 64 fuel
50 million times. Check 12 steps, PC 15 and the returned minus zero
every time. B and T both recorded 600M steps and 950,000,248 work
including setup. After one warmup each, BT/TB/TB/BT took
0.51/0.54, 0.52/0.53, 0.51/0.55, 0.52/0.55 seconds (B/T).
Median paired cost was +0.6 ns per hit. The leaf grew from 160 to
168 bytes. JIT bytes rose from 49,435 to 49,473 and peak RSS from
2,424,832 to 2,441,216. This includes host checks and code layout.

## Reproduction and verification

Start at `797c02e8559a8f21565e3a4c788b7edecf46cd1d` with private
`sideexit52` manifest SHA-256
`a6be4c042bcdeeeb9ce1e34b98d98c958c145bdfc48d7bd2e6a6b51f3dc51fcf`.
Apply runtime.patch, dropping the obsolete metered argument in the
backedge context. Reserve selected steps plus fixed and live spelling
work in both modes. Current dispatch clamps the remaining window.
Keep current installed-call checks and method reuse.

For the pilot with 32-byte maps, apply tests.patch and give early null
19 fuel (the original 16 leaves
nine and bypasses the twelve-step primary). Assert alternate hit,
completion in 17 and work 25. Offline Goose debug with JIT verify,
calls and fragments on checked exact and short limits, variable typeof
charges, fault PC, saved arguments, two commits after alternate misses
and three competing hits. Verification retraces to selected PC **and**
step count and checks every reconstructed word and debit.

For an independent check, wrap the caller with a live operand below it
and replace identity with a closure incrementing a captured cell before
returning its argument. Train each late direction, learn early null,
then substitute negative zero and closure references. Compare separate
native and portable heaps across first slices 1–33, alternating cancel
and resume. Both directions committed 15 times each. At step 29 the
second frame resumed at 15 or 16 with one live operand above base 1.
Frame cursors, bases, locals, operands, results, faults, steps and work
agreed. The cell advanced once per executed write, including across
cancellation at recovery.

Use `BBP_JIT=stats` with `BBP_JIT_EXIT52` off, observe and commit
only for counters. In both diagnostics and timings drop map fields
`rows` and `post`. Count tagged primary hits by owner and log function
and relative PCs when the preceding opcode is Call or CallMethod.
For timings strip counters, row estimate and mode selector. Keep the
same eligibility and skip memo-active backedges.

Use [the baseline build and AB/Medium replay recipe](baseline-tier.md#reproduction)
with Goose 5c0acb3 and Apple clang 21. Train B and T independently
with the same synthetic trainer. For Logseq use replay33 input
`3305f94490ed`, limit 134217728 instead of 67108864, checker
`84fac50d6e37` with reference `60284884d007` before candidate output.
All timings used the same exported service `342d5f9a6605`. Check every
run against the reference and its own diagnostic output. AB and Medium
passed 1,143 and 108,989 replies. Logseq passed 76,957 deliveries
including 5,391 EXPORT and 10,094 HOST.
B/T profile SHA-256 prefixes were `d7f09342b0eb` / `222c5168b55d`
and executable prefixes `728792994c86` / `2a6899d48386`.
With `BBP_JIT=verify`, diagnostic and release recovery reproduced the
timed outputs byte for byte. B/T output prefixes were
`19c46f9666b3` / `36d6fe9106f2`, `eb4084376065` / `de4a3643ab79`
and `bf3789b9a2ff` / `93797a12308e`.
